# Записи 506001–507000

[По модулям](README.md) · [Предыдущий том](symbols-0506.md) · [Следующий том](symbols-0508.md)

<a id="sym-506001"></a>

## UE::MetaHuman::Private::FromMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 68 · function

```
FMetaHumanData UE::MetaHuman::Private::FromMetaHuman(const FSourceMetaHuman & MetaHuman)
```

AST · строки 68–71

```
70 Возвращает {FText::FromString(MetaHuman.GetName()), FText::FromString(UEVersionFromMhVersion(MetaHuman.GetVersion()))}
```

<a id="sym-506002"></a>

## UE::MetaHuman::Private::FromMetaHumanUpgrade

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 73 · function

```
FMetaHumanData UE::MetaHuman::Private::FromMetaHumanUpgrade(const FInstalledMetaHuman & Old,bool bIsUpgradeable,FString TargetUpgradeVersion)
```

AST · строки 73–76

```
75 Возвращает {FText::FromString(Old.GetName()), bIsUpgradeable ? FText::FromString(TargetUpgradeVersion) : VersionUnavailable, FText::FromString(UEVersionFromMhVersion(Old.GetVersion()))}
```

<a id="sym-506003"></a>

## UE::MetaHuman::Private::OnBrowserLinkClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 78 · function

```
void UE::MetaHuman::Private::OnBrowserLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 78–86

```
80 Объявляет — const FString* URL = Metadata.Find(TEXT("href"));
82 Если (URL)
84   Вызывает FPlatformProcess::LaunchURL(**URL, nullptr, nullptr)
```

<a id="sym-506004"></a>

## UE::MetaHuman::Private::SReleaseNoteDataRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 93 · function

```
UE::MetaHuman::Private::SReleaseNoteDataRow::SLATE_BEGIN_ARGS(SReleaseNoteDataRow)
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-506005"></a>

## UE::MetaHuman::Private::SReleaseNoteDataRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 96 · function

```
UE::MetaHuman::Private::SReleaseNoteDataRow::SLATE_ARGUMENT(TSharedPtr<FReleaseNoteData>,Item)
```

Границы Ctags · строки 96–108

```
101 Записывает в RowData значение Args._Item
103 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .Padding(5.0f), OwnerTableView )
```

<a id="sym-506006"></a>

## UE::MetaHuman::Private::SReleaseNoteDataRow::GenerateWidgetForColumn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 111 · function

```
TSharedRef<SWidget> UE::MetaHuman::Private::SReleaseNoteDataRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 111–133

```
113 Объявляет — TSharedRef<SRichTextBlock> TextBlock = SNew(SRichTextBlock) + SRichTextBlock::HyperlinkDecorator(TEXT("browser"), FSlateHyperlinkRun::FOnClick::CreateStatic(&OnBrowserLinkClicked));
115 Если (ColumnName == OverwriteDialogColumns::ReleaseNoteTitleColumnName)
117   Вызывает TextBlock->SetText(RowData->Title)
118   Возвращает TextBlock
120 Если (ColumnName == OverwriteDialogColumns::ReleaseNoteColumnName)
122   Вызывает TextBlock->SetText(RowData->Note)
123   Вызывает TextBlock->SetAutoWrapText(true)
124   Возвращает TextBlock
126 Если (ColumnName == OverwriteDialogColumns::VersionColumnName)
128   Вызывает TextBlock->SetText(FText::FromString(UEVersionFromMhVersion(RowData->Version)))
129   Возвращает TextBlock
132 Возвращает SNullWidget::NullWidget
```

<a id="sym-506007"></a>

## UE::MetaHuman::Private::SMetaHumanDataRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 143 · function

```
UE::MetaHuman::Private::SMetaHumanDataRow::SLATE_BEGIN_ARGS(SMetaHumanDataRow)
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-506008"></a>

## UE::MetaHuman::Private::SMetaHumanDataRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 146 · function

```
UE::MetaHuman::Private::SMetaHumanDataRow::SLATE_ARGUMENT(TSharedPtr<FMetaHumanData>,Item)
```

Границы Ctags · строки 146–158

```
151 Записывает в RowData значение Args._Item
153 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-506009"></a>

## UE::MetaHuman::Private::SMetaHumanDataRow::GenerateWidgetForColumn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 161 · function

```
TSharedRef<SWidget> UE::MetaHuman::Private::SMetaHumanDataRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 161–185

```
163 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock);
164 Если (RowData->Version.IdenticalTo(VersionUnavailable))
166   Вызывает TextBlock->SetColorAndOpacity(FLinearColor(1.0f, 0.2f, 0.2f))
168 Если (ColumnName == OverwriteDialogColumns::MetaHumanColumnName)
170   Вызывает TextBlock->SetText(RowData->Name)
171   Возвращает TextBlock
173 Если (ColumnName == OverwriteDialogColumns::VersionColumnName || ColumnName == OverwriteDialogColumns::NewVersionColumnName)
175   Вызывает TextBlock->SetText(RowData->Version)
176   Возвращает TextBlock
178 Если (ColumnName == OverwriteDialogColumns::OldVersionColumnName)
180   Вызывает TextBlock->SetText(RowData->OldVersion)
181   Возвращает TextBlock
184 Возвращает SNullWidget::NullWidget
```

<a id="sym-506010"></a>

## UE::MetaHuman::Private::SFileChangeDataRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 195 · function

```
UE::MetaHuman::Private::SFileChangeDataRow::SLATE_BEGIN_ARGS(SFileChangeDataRow)
```

AST · строки 195–197

```
196 Пустое тело функции.
```

<a id="sym-506011"></a>

## UE::MetaHuman::Private::SFileChangeDataRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 198 · function

```
UE::MetaHuman::Private::SFileChangeDataRow::SLATE_ARGUMENT(TSharedPtr<FFileChangeData>,Item)
```

Границы Ctags · строки 198–210

```
203 Записывает в RowData значение Args._Item
205 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
```

<a id="sym-506012"></a>

## UE::MetaHuman::Private::SFileChangeDataRow::GenerateWidgetForColumn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 213 · function

```
TSharedRef<SWidget> UE::MetaHuman::Private::SFileChangeDataRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 213–243

```
215 Если (ColumnName == OverwriteDialogColumns::IconColumnName)
217   Объявляет — TSharedRef<SImage> Icon = SNew(SImage).Image(FAppStyle::GetBrush("Icons.WarningWithColor"));
218   Если (RowData->UpgradeReason.NewVersion.Major && !RowData->UpgradeReason.IsBreakingChange())
220     Записывает в Icon значение SNew(SImage).Image(FAppStyle::GetBrush("Icons.InfoWithColor"))
222   Возвращает Icon
225 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock);
226 Если (ColumnName == OverwriteDialogColumns::FileNameColumnName)
228   Вызывает TextBlock->SetText(RowData->Filename)
229   Возвращает TextBlock
231 Если (ColumnName == OverwriteDialogColumns::OldVersionColumnName)
233   Вызывает TextBlock->SetText(FText::FromString(RowData->UpgradeReason.OldVersion.AsString()))
234   Возвращает TextBlock
236 Если (ColumnName == OverwriteDialogColumns::NewVersionColumnName)
238   Вызывает TextBlock->SetText(FText::FromString(RowData->UpgradeReason.NewVersion.AsString()))
239   Возвращает TextBlock
242 Возвращает SNullWidget::NullWidget
```

<a id="sym-506013"></a>

## UE::MetaHuman::Private::SBatchImportDialog::OnGenerateWidgetForMetaHumanList

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 252 · function

```
TSharedRef<ITableRow> UE::MetaHuman::Private::SBatchImportDialog::OnGenerateWidgetForMetaHumanList(TSharedRef<FMetaHumanData> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 252–256

```
254 Возвращает SNew(SMetaHumanDataRow, OwnerTable) .Item(InItem)
```

<a id="sym-506014"></a>

## UE::MetaHuman::Private::SBatchImportDialog::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 259 · function

```
UE::MetaHuman::Private::SBatchImportDialog::SLATE_BEGIN_ARGS(SBatchImportDialog)
```

AST · строки 259–261

```
260 Пустое тело функции.
```

<a id="sym-506015"></a>

## UE::MetaHuman::Private::SBatchImportDialog::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 263 · function

```
UE::MetaHuman::Private::SBatchImportDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

Границы Ctags · строки 263–345

```
269 Записывает в ParentWindow значение InArgs._ParentWindow
270 Записывает в MetaHumanUpgrades значение InArgs._MetaHumanUpgrades
272 Объявляет — const TSharedRef<SHeaderRow> MetaHumanHeader = SNew(SHeaderRow) + SHeaderRow::Column(OverwriteDialogColumns::MetaHumanColumnName).DefaultLabel(LOCTEXT("MetaHumanName", "MetaHuman Name")).FillWidth(1.0f) + SHeaderRow::Column(OverwriteDialogColumns::OldVersionColumnName).DefaultLabel(LOCTEXT("CurrentVersion", "Current Version")).FixedWidth(120.0f).HAlignCell(HAlign_Right) + SHeaderRow::Column(OverwriteDialogColumns::NewVersionColumnName).DefaultLabel(LOCTEXT("EngineVersion", "Engine Version")).FixedWidth(120.0f).HAlignCell(HAlign_Right);
277 Объявляет — bool bHasMissingMetaHumans = false;
278 Перебор — for (const TSharedRef<FMetaHumanData>& MetaHuman : MetaHumanUpgrades)
280   Если (MetaHuman->Version.IdenticalTo(VersionUnavailable))
282     Записывает в bHasMissingMetaHumans значение true
283     Выходит из ближайшего цикла или switch — break;
287 Операция — ChildSlot [ SNew(SVerticalBox) // Upgradeable MetaHumans List + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(DefaultPadding) [ SNew(SListView< TSharedRef<FMetaHumanData> >) .ListItemsSource(&MetaHumanUpgrades) .OnGenerateRow(this, &SBatchImportDialog::OnGenerateWidgetForMetaHumanList) .HeaderRow(MetaHumanHeader) .SelectionMode(ESelectionMode::None) ] // Main body text + SVerticalBox::Slot() .AutoHeight() .Padding(DefaultPadding) [ SAssignNew(MissingItemWarning, SHorizontalBox) .Visibility(bHasMissingMetaHumans ? EVisibility::Visible : EVisibility::Collapsed) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(DefaultPadding) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(DefaultPadding) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("UpgradeWarning", "WARNING: Only previously downloaded MetaHumans with the correct version will be updated as part of this process. MetaHumans that are the correct version will be automatically downloaded. Any MetaHumans showing as not available in the above table will either need to be upgraded in MetaHuman Creator, or are not linked to your current Epic account and will not be updated.")) ] ] // Export all Button + SVerticalBox::Slot() .AutoHeight() .Padding(DefaultPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Continue", "Continue")) .HAlign(HAlign_Center) .OnClicked(this, &SBatchImportDialog::HandleOk) ] ] ]
```

<a id="sym-506016"></a>

## UE::MetaHuman::Private::SBatchImportDialog::GetShouldContinue

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 347 · function

```
bool UE::MetaHuman::Private::SBatchImportDialog::GetShouldContinue() const
```

AST · строки 347–350

```
349 Возвращает bShouldContinue
```

<a id="sym-506017"></a>

## UE::MetaHuman::Private::SBatchImportDialog::HandleOk

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 358 · function

```
FReply UE::MetaHuman::Private::SBatchImportDialog::HandleOk()
```

AST · строки 358–368

```
360 Объявляет — const FText Title = LOCTEXT("BulkImportWarningTitle", "Proceed with import?");
361 Объявляет — const FText Message = LOCTEXT("BulkImportWarningBody", "Batch updating all MetaHumans in your project will take some time, and will also overwrite any local files that you have changed.\n\n" "Clicking OK will import the current MetaHuman and then select and download the remaining MetaHumans. Once the download has completed, add the selected MetaHumans to your project by clicking the \"Add\" Button. Please do not close Bridge until this process has completed.");
364 Объявляет — const EAppReturnType::Type UpdateAssetsDialog = FMessageDialog::Open(EAppMsgType::OkCancel, Message, Title);
365 Записывает в bShouldContinue значение UpdateAssetsDialog == EAppReturnType::Ok
366 Вызывает ParentWindow->RequestDestroyWindow()
367 Возвращает FReply::Handled()
```

<a id="sym-506018"></a>

## UE::MetaHuman::Private::SOverwriteDialog::OnGenerateWidgetForFileList

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 374 · function

```
TSharedRef<ITableRow> UE::MetaHuman::Private::SOverwriteDialog::OnGenerateWidgetForFileList(TSharedRef<FFileChangeData> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 374–379

```
376 Возвращает SNew(SFileChangeDataRow, OwnerTable) .Item(InItem) .ToolTipText(InItem->Filename)
```

<a id="sym-506019"></a>

## UE::MetaHuman::Private::SOverwriteDialog::OnGenerateWidgetForReleaseNoteList

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 381 · function

```
TSharedRef<ITableRow> UE::MetaHuman::Private::SOverwriteDialog::OnGenerateWidgetForReleaseNoteList(TSharedRef<FReleaseNoteData> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 381–386

```
383 Возвращает SNew(SReleaseNoteDataRow, OwnerTable) .Item(InItem) .ToolTipText(InItem->Detail)
```

<a id="sym-506020"></a>

## UE::MetaHuman::Private::SOverwriteDialog::OnGenerateWidgetForMetaHumanList

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 388 · function

```
TSharedRef<ITableRow> UE::MetaHuman::Private::SOverwriteDialog::OnGenerateWidgetForMetaHumanList(TSharedRef<FMetaHumanData> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 388–392

```
390 Возвращает SNew(SMetaHumanDataRow, OwnerTable) .Item(InItem)
```

<a id="sym-506021"></a>

## UE::MetaHuman::Private::SOverwriteDialog::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 395 · function

```
UE::MetaHuman::Private::SOverwriteDialog::SLATE_BEGIN_ARGS(SOverwriteDialog)
```

AST · строки 395–397

```
396 Пустое тело функции.
```

<a id="sym-506022"></a>

## UE::MetaHuman::Private::SOverwriteDialog::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 399 · function

```
UE::MetaHuman::Private::SOverwriteDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

Границы Ctags · строки 399–608

```
409 Записывает в ParentWindow значение InArgs._ParentWindow
410 Записывает в UpdatedFiles значение InArgs._UpdatedFiles
411 Записывает в IncomingMetaHumans значение InArgs._IncomingMetaHumans
412 Записывает в ExistingMetaHumans значение InArgs._ExistingMetaHumans
413 Записывает в ReleaseNotes значение InArgs._ReleaseNotes
415 Объявляет — const TSharedRef<SHeaderRow> ReleaseNotesHeader = SNew(SHeaderRow) + SHeaderRow::Column(OverwriteDialogColumns::ReleaseNoteTitleColumnName) .DefaultLabel(LOCTEXT("ReleaseNoteTitleHeader", "Update")) .FillWidth(0.3f) + SHeaderRow::Column(OverwriteDialogColumns::ReleaseNoteColumnName) .DefaultLabel(LOCTEXT("ReleaseNoteHeader", "Items Affected")) .FillWidth(0.7f) + SHeaderRow::Column(OverwriteDialogColumns::VersionColumnName) .DefaultLabel(LOCTEXT("VersionHeader", "Version")) .FixedWidth(120.0f) .HAlignCell(HAlign_Right);
427 Объявляет — const TSharedRef<SHeaderRow> IncomingMetaHumanHeader = SNew(SHeaderRow) + SHeaderRow::Column(OverwriteDialogColumns::MetaHumanColumnName) .DefaultLabel(LOCTEXT("MetaHumanImportHeader", "MetaHuman Selected for Import")) .DefaultTooltip(LOCTEXT("MetaHumanImportHeaderTooltip", "The MetaHuman currently selected for import")) .FillWidth(1.0f) + SHeaderRow::Column(OverwriteDialogColumns::VersionColumnName) .DefaultLabel(LOCTEXT("VersionHeader", "Version")) .FixedWidth(120.0f) .HAlignCell(HAlign_Right);
437 Объявляет — const TSharedRef<SHeaderRow> ExistingMetaHumanHeader = SNew(SHeaderRow) + SHeaderRow::Column(OverwriteDialogColumns::MetaHumanColumnName) .DefaultLabel(LOCTEXT("MetaHumanUpdateHeader", "MetaHumans That Should be Updated")) .DefaultTooltip(LOCTEXT("MetaHumanUpdateHeaderTooltip", "These MetaHumans will potentially be broken by this import operation and should also be updated")) .FillWidth(1.0f) + SHeaderRow::Column(OverwriteDialogColumns::VersionColumnName) .DefaultLabel(LOCTEXT("VersionHeader", "Version")) .FixedWidth(120.0f) .HAlignCell(HAlign_Right);
447 Объявляет — const TSharedRef<SHeaderRow> UpdateHeader = SNew(SHeaderRow) + SHeaderRow::Column(OverwriteDialogColumns::IconColumnName) .DefaultLabel(FText()) .FixedWidth(20.0f) + SHeaderRow::Column(OverwriteDialogColumns::FileNameColumnName) .DefaultLabel(LOCTEXT("FileNameHeader", "File Name")) .FillWidth(1.0f) + SHeaderRow::Column(OverwriteDialogColumns::OldVersionColumnName) .DefaultLabel(LOCTEXT("OldVersionHeader", "Previous Version")) .FixedWidth(120.0f) .HAlignCell(HAlign_Right) + SHeaderRow::Column(OverwriteDialogColumns::NewVersionColumnName) .DefaultLabel(LOCTEXT("NewVersionHeader", "New Version")) .FixedWidth(120.0f) .HAlignCell(HAlign_Right);
463 Объявляет — const FText ContinueButtonLabel = ExistingMetaHumans.Num() == 1 ? LOCTEXT("ContinueButtonSingleUpgrade", "Continue With Import") : LOCTEXT("ContinueButton", "Continue With Single Import");
464 Объявляет — const FButtonStyle* ContinueButtonStyle = &FAppStyle::Get().GetWidgetStyle<FButtonStyle>(ExistingMetaHumans.Num() == 1 ? "PrimaryButton" : "Button");
465 Объявляет — const EVisibility UpdateButtonVisibility = ExistingMetaHumans.Num() == 1 ? EVisibility::Collapsed : EVisibility::Visible;
467 Операция — ChildSlot [ SNew(SVerticalBox) // Main body text + SVerticalBox::Slot() .AutoHeight() .Padding(DefaultPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(DefaultPadding) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) ] + SHorizontalBox::Slot() .Padding(DefaultPadding) .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .AutoWrapText(true) .Text(InArgs._Header) ] ] // Export all Button + SVerticalBox::Slot() .AutoHeight() .Padding(DefaultPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SPrimaryButton) .Text(LOCTEXT("UpdateButton", "Update All MetaHumans in Project...")) .OnClicked(this, &SOverwriteDialog::HandleExportAll) .Visibility(UpdateButtonVisibility) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoWidth() .Padding(DefaultPadding, 0.0f) [ SNew(SButton) .ButtonStyle(ContinueButtonStyle) .ForegroundColor(FSlateColor::UseStyle()) .Text(ContinueButtonLabel) .HAlign(HAlign_Center) .OnClicked(this, &SOverwriteDialog::HandleYes) ] ] // Release Note List + SVerticalBox::Slot() .AutoHeight() .MaxHeight(200.0f) .Padding(DefaultPadding) [ // Release Note Collapse UI SNew(SExpandableArea) .AreaTitle(LOCTEXT("ConflictDetails", "Conflict information details")) .InitiallyCollapsed(true) .BodyContent() [ SNew(SListView< TSharedRef<FReleaseNoteData> >) .ListItemsSource(&ReleaseNotes) .OnGenerateRow(this, &SOverwriteDialog::OnGenerateWidgetForReleaseNoteList) .HeaderRow(ReleaseNotesHeader) .SelectionMode(ESelectionMode::None) ] ] // Incoming MetaHumans List + SVerticalBox::Slot() .AutoHeight() .Padding(DefaultPadding) [ SNew(SListView< TSharedRef<FMetaHumanData> >) .ListItemsSource(&IncomingMetaHumans) .OnGenerateRow(this, &SOverwriteDialog::OnGenerateWidgetForMetaHumanList) .HeaderRow(IncomingMetaHumanHeader) .SelectionMode(ESelectionMode::None) ] // Existing MetaHumans List + SVerticalBox::Slot() .AutoHeight() .MaxHeight(140.f) .Padding(DefaultPadding) [ SNew(SListView< TSharedRef<FMetaHumanData> >) .ListItemsSource(&ExistingMetaHumans) .OnGenerateRow(this, &SOverwriteDialog::OnGenerateWidgetForMetaHumanList) .HeaderRow(ExistingMetaHumanHeader) .SelectionMode(ESelectionMode::None) ] // File Details + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(DefaultPadding) [ // Release Note Collapse UI SNew(SExpandableArea) .AreaTitle(LOCTEXT("DetailsTitle", "Detailed asset overwrite info")) .InitiallyCollapsed(true) .BodyContent() [ SNew(SListView< TSharedRef<FFileChangeData> >) .ListItemsSource(&UpdatedFiles) .OnGenerateRow(this, &SOverwriteDialog::OnGenerateWidgetForFileList) .HeaderRow(UpdateHeader) .SelectionMode(ESelectionMode::None) ] ] //Padding + SVerticalBox::Slot() .FillHeight(0.01f) //Yes, No Buttons + SVerticalBox::Slot() .AutoHeight() .Padding(DefaultPadding) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .HAlign(HAlign_Center) .OnClicked(this, &SOverwriteDialog::HandleNo) ] ] ]
```

<a id="sym-506023"></a>

## UE::MetaHuman::Private::SOverwriteDialog::GetShouldContinue

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 610 · function

```
bool UE::MetaHuman::Private::SOverwriteDialog::GetShouldContinue() const
```

AST · строки 610–613

```
612 Возвращает bShouldContinue
```

<a id="sym-506024"></a>

## UE::MetaHuman::Private::SOverwriteDialog::GetShouldImportAll

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 615 · function

```
bool UE::MetaHuman::Private::SOverwriteDialog::GetShouldImportAll() const
```

AST · строки 615–618

```
617 Возвращает bShouldImportAll
```

<a id="sym-506025"></a>

## UE::MetaHuman::Private::SOverwriteDialog::HandleYes

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 629 · function

```
FReply UE::MetaHuman::Private::SOverwriteDialog::HandleYes()
```

AST · строки 629–638

```
631 Объявляет — const FText Title = LOCTEXT("ImportWarningTitle", "Proceed with import?");
632 Объявляет — const FText Message = LOCTEXT("ImportWarningBody", "Importing this MetaHuman will overwrite the common assets listed in the Asset overwrite details rollout. \n\n Any local changes you have made to these assets will be lost.");
634 Объявляет — const EAppReturnType::Type UpdateAssetsDialog = FMessageDialog::Open(EAppMsgType::OkCancel, Message, Title);
635 Записывает в bShouldContinue значение UpdateAssetsDialog == EAppReturnType::Ok
636 Вызывает ParentWindow->RequestDestroyWindow()
637 Возвращает FReply::Handled()
```

<a id="sym-506026"></a>

## UE::MetaHuman::Private::SOverwriteDialog::HandleNo

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 640 · function

```
FReply UE::MetaHuman::Private::SOverwriteDialog::HandleNo() const
```

AST · строки 640–644

```
642 Вызывает ParentWindow->RequestDestroyWindow()
643 Возвращает FReply::Handled()
```

<a id="sym-506027"></a>

## UE::MetaHuman::Private::SOverwriteDialog::HandleExportAll

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 646 · function

```
FReply UE::MetaHuman::Private::SOverwriteDialog::HandleExportAll()
```

AST · строки 646–652

```
648 Записывает в bShouldImportAll значение true
649 Записывает в bShouldContinue значение true
650 Вызывает ParentWindow->RequestDestroyWindow()
651 Возвращает FReply::Handled()
```

<a id="sym-506028"></a>

## UE::MetaHuman::DisplayUpgradeWarning

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 656 · function

```
EImportOperationUserResponse UE::MetaHuman::DisplayUpgradeWarning(const FSourceMetaHuman & SourceMetaHuman,const TSet<FString> & IncompatibleCharacters,const TArray<FInstalledMetaHuman> & InstalledMetaHumans,const TSet<FString> & AvailableMetaHumans,const FAssetOperations & AssetOperations)
```

AST · строки 656–746

```
658 Объявляет — using namespace UE::MetaHuman::Private;
660 Объявляет — FMetaHumanVersion TargetMetaHumanCurrentVersion{0, 5, 0};
661 Объявляет — TArray<TSharedRef<FMetaHumanData>> IncomingMetaHumans = {MakeShared<FMetaHumanData>(FromMetaHuman(SourceMetaHuman))};
662 Объявляет — TArray<TSharedRef<FMetaHumanData>> ExistingMetaHumans;
663 Перебор — for (const FInstalledMetaHuman& MetaHuman : InstalledMetaHumans)
665   Если (MetaHuman.GetName() == SourceMetaHuman.GetName())
667     Записывает в TargetMetaHumanCurrentVersion значение MetaHuman.GetVersion()
669   Если (IncompatibleCharacters.Contains(MetaHuman.GetName()))
671     Вызывает ExistingMetaHumans.Add(MakeShared<FMetaHumanData>(FromMetaHuman(MetaHuman)))
675 Вызывает AnalyticsEvent(TEXT("ImportConflictUIShown"), {{TEXT("IncomingMHVersion"), UEVersionFromMhVersion(SourceMetaHuman.GetVersion())}, {TEXT("ExistingMHVersion"), TargetMetaHumanCurrentVersion.AsString()}})
678 Объявляет — TArray<TSharedRef<FReleaseNoteData>> ReleaseNotes = GetReleaseNotesForVersionUpgrade(TargetMetaHumanCurrentVersion, SourceMetaHuman.GetVersion());
680 Объявляет — TArray<TSharedRef<FMetaHumanData>> MetaHumanUpgrades;
681 Перебор — for (const FInstalledMetaHuman& MetaHuman : InstalledMetaHumans)
683   Вызывает MetaHumanUpgrades.Add(MakeShared<FMetaHumanData>(FromMetaHumanUpgrade(MetaHuman, AvailableMetaHumans.Contains(MetaHuman.GetName()), UEVersionFromMhVersion(SourceMetaHuman.GetVersion()))))
687 Объявляет — const FText Header = IncompatibleCharacters.Num() == 1 ? LOCTEXT("MainDialogTextSingleUpgrade", "You are importing a MetaHuman that has a Major version mismatch with the existing MetaHuman in your project.") : LOCTEXT("MainDialogText", "You are importing a MetaHuman that has a Major version mismatch with existing MetaHumans in your project. Continuing import will break functionality on these existing MetaHumans unless you update all MetaHumans in the project.");
688 Объявляет — TArray<TSharedRef<FFileChangeData>> UpdateList;
689 Цикл — for (int i = 0; i < AssetOperations.Update.Num(); i++)
691   Вызывает UpdateList.Add(MakeShared<FFileChangeData>(FFileChangeData{ FText::FromString(AssetOperations.Update[i].SourceFile), AssetOperations.UpdateReasons[i] }))
698 Объявляет — const TSharedRef<SWindow> ModalWindow = SNew(SWindow) .Title(LOCTEXT("ImportWarningWindowTitle", "MetaHuman Import Warning")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(700, 700)) .AutoCenter(EAutoCenter::PreferredWorkArea) .HasCloseButton(true) .SupportsMinimize(false) .SupportsMaximize(false);
707 Объявляет — const TSharedRef<SOverwriteDialog> OverwriteDialog = SNew(SOverwriteDialog) .ParentWindow(ModalWindow) .Header(Header) .ReleaseNotes(ReleaseNotes) .IncomingMetaHumans(IncomingMetaHumans) .ExistingMetaHumans(ExistingMetaHumans) .UpdatedFiles(UpdateList);
715 Вызывает ModalWindow->SetContent(OverwriteDialog)
717 Вызывает GEditor->EditorAddModalWindow(ModalWindow)
719 Если (OverwriteDialog->GetShouldContinue())
721   Если (OverwriteDialog->GetShouldImportAll())
724     Объявляет — const TSharedRef<SWindow> InnerModalWindow = SNew(SWindow) .Title(LOCTEXT("MainDialogTitle", "Quixel MetaHuman Update Dialog")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(600, 250)) .AutoCenter(EAutoCenter::PreferredWorkArea) .HasCloseButton(true) .SupportsMinimize(false) .SupportsMaximize(false);
733     Объявляет — const TSharedRef<SBatchImportDialog> BatchImportDialog = SNew(SBatchImportDialog) .ParentWindow(InnerModalWindow) .MetaHumanUpgrades(MetaHumanUpgrades);
737     Вызывает InnerModalWindow->SetContent(BatchImportDialog)
739     Вызывает GEditor->EditorAddModalWindow(InnerModalWindow)
741     Возвращает BatchImportDialog->GetShouldContinue() ? EImportOperationUserResponse::BulkImport : EImportOperationUserResponse::Cancel
743   Возвращает EImportOperationUserResponse::OK
745 Возвращает EImportOperationUserResponse::Cancel
```

<a id="sym-506029"></a>

## UE::MetaHuman::GetValueAsText

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 748 · function

```
FText UE::MetaHuman::GetValueAsText(EMetaHumanQualityLevel Level)
```

AST · строки 748–763

```
750 Если (Level == EMetaHumanQualityLevel::Cinematic)
752   Возвращает LOCTEXT("EQualityLevel::Cinematic", "Cinematic")
754 Если (Level == EMetaHumanQualityLevel::High)
756   Возвращает LOCTEXT("EQualityLevel:High", "High")
758 Если (Level == EMetaHumanQualityLevel::Medium)
760   Возвращает LOCTEXT("EQualityLevel:Medium", "Medium")
762 Возвращает LOCTEXT("EQualityLevel:Low", "Low")
```

<a id="sym-506030"></a>

## UE::MetaHuman::DisplayQualityLevelChangeWarning

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.cpp, строка 765 · function

```
bool UE::MetaHuman::DisplayQualityLevelChangeWarning(EMetaHumanQualityLevel Source,EMetaHumanQualityLevel Target)
```

AST · строки 765–772

```
767 Объявляет — const FText Title = LOCTEXT("QualityLevelWarningTitle", "Proceed with import?");
768 Объявляет — const FText Message = FText::Format(LOCTEXT("QualityLevelWarningBody", "You are about to import a MetaHuman at the \"{0}\" quality level, over an existing MetaHuman at the \"{1}\" quality level."), GetValueAsText(Source), GetValueAsText(Target));
770 Объявляет — const EAppReturnType::Type UpdateAssetsDialog = FMessageDialog::Open(EAppMsgType::OkCancel, Message, Title);
771 Возвращает UpdateAssetsDialog == EAppReturnType::Ok
```

<a id="sym-506031"></a>

## UE::MetaHuman::FAssetUpdateReason::IsBreakingChange

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.h, строка 21 · function

```
bool UE::MetaHuman::FAssetUpdateReason::IsBreakingChange() const
```

Результат определяет оператор != для левого операнда NewVersion.Major и правого операнда OldVersion.Major.

AST · строки 21–24

```
23 Возвращает NewVersion.Major != OldVersion.Major
```

<a id="sym-506032"></a>

## UE::MetaHuman::DisplayUpgradeWarning

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.h, строка 58 · prototype

```
EImportOperationUserResponse UE::MetaHuman::DisplayUpgradeWarning(const FSourceMetaHuman & SourceMetaHuman,const TSet<FString> & IncompatibleCharacters,const TArray<FInstalledMetaHuman> & InstalledMetaHumans,const TSet<FString> & AvailableMetaHumans,const FAssetOperations & AssetOperations)
```

[Разбор связанной реализации](symbols-0507.md#sym-506028)

Комментарий исходника

```
Display a warning dialog informing the user that upgrade may impact upon incompatible MetaHumans in the project
@param SourceMetaHuman The MetaHuman being imported
@param IncompatibleCharacters MetaHumans in the project that are incompatible with the proposed import
@param InstalledMetaHumans All MetaHumans installed in the project
```

<a id="sym-506033"></a>

## UE::MetaHuman::DisplayQualityLevelChangeWarning

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanImportUI.h, строка 60 · prototype

```
bool UE::MetaHuman::DisplayQualityLevelChangeWarning(EMetaHumanQualityLevel Source,EMetaHumanQualityLevel Target)
```

[Разбор связанной реализации](symbols-0507.md#sym-506030)

<a id="sym-506034"></a>

## UMetaHumanPackageFactory::UMetaHumanPackageFactory

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.cpp, строка 29 · function

```
UMetaHumanPackageFactory::UMetaHumanPackageFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–38

```
30 Инициализирует — : Super(ObjectInitializer)
32 Записывает в bCreateNew значение false
33 Записывает в bEditorImport значение true
34 Записывает в bEditAfterNew значение false
35 Записывает в bText значение false
36 Записывает в SupportedClass значение UObject::StaticClass()
37 Вызывает Formats.Add(TEXT("mhpkg;MetaHuman Package file"))
```

<a id="sym-506035"></a>

## UMetaHumanPackageFactory::GetToolTip

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.cpp, строка 40 · function

```
FText UMetaHumanPackageFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanPackageDescription", "A package containing MetaHuman assets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("MetaHumanPackageDescription", "A package containing MetaHuman assets")
```

<a id="sym-506036"></a>

## UMetaHumanPackageFactory::FactoryCanImport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.cpp, строка 45 · function

```
bool UMetaHumanPackageFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 45–48

```
47 Возвращает FPaths::GetExtension(Filename) == TEXT("mhpkg")
```

<a id="sym-506037"></a>

## UMetaHumanPackageFactory::ImportObject

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.cpp, строка 50 · function

```
UObject * UMetaHumanPackageFactory::ImportObject(UClass * InClass,UObject * InOuter,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & OutCanceled)
```

AST с фрагментами · строки 50–322

```
52 Объявляет — using namespace UE::MetaHuman;
53 Вызывает AdditionalImportedObjects.Empty()
54 Записывает в MainObject значение nullptr
56 Если (!IsValid(InOuter))
58   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "The import destination provided is not valid")
59   Возвращает nullptr
62 Объявляет — TStrongObjectPtr<UObject> Destination(InOuter);
65 Объявляет — IFileHandle* ArchiveFile = FPlatformFileManager::Get().GetPlatformFile().OpenRead(*Filename);
67 Если (!ArchiveFile)
69   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Can not open the requested archive file {0}", Filename)
70   Возвращает nullptr
73 Объявляет — TSharedPtr<FZipArchiveReader> ZipReader = MakeShared<FZipArchiveReader>(ArchiveFile);
74 Объявляет — TSet<FString> UnProcessedFiles(ZipReader->GetFileNames());
76 Объявляет — TArray<uint8> FileContents;
77 Объявляет — FMetaHumanMultiArchiveDescription ArchiveContents;
79 Если (ZipReader->TryReadFile(TEXT("ArchiveContents.json"), FileContents))
81   Объявляет — FString ReadData;
82   Вызывает FFileHelper::BufferToString(ReadData, FileContents.GetData(), FileContents.Num())
83   Вызывает FJsonObjectConverter::JsonObjectStringToUStruct(ReadData, &ArchiveContents)
84   Вызывает UnProcessedFiles.Remove(TEXT("ArchiveContents.json"))
86   Вызывает UnProcessedFiles.Remove(TEXT("Manifest.json"))
88 Иначе
90   Вызывает ArchiveContents.ContainedArchives.Add(TEXT(""))
93 Объявляет — FFormatNamedArguments Args;
94 Объявляет — TArray<TSharedPtr<FImportResult>> ImportResults;
96 Если (ZipReader->GetFileNames().ContainsByPredicate([](const FString& PackageName) { return FPaths::GetBaseFilename(PackageName).StartsWith(TEXT("WI_")); }) && !FModuleManager::Get().IsModuleLoaded(TEXT("MetaHumanCharacterEditor")))
98   Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> Report(NewObject<UMetaHumanAssetReport>());
99   Вызывает Report->AddError({LOCTEXT("WardrobeItemPluginsNotLoaded", "This package contains a MetaHuman Wardrobe Item and can not be imported without the MetaHuman Creator plugin enabled. Open the Plugin Editor and enable the \"MetaHuman Creator\" plugin to allow the import of this asset.")})
100   Вызывает UnProcessedFiles.Empty()
101   Вызывает ArchiveContents.ContainedArchives.Empty()
102   Вызывает ImportResults.Add({MakeShared<FImportResult>(Report, TStrongObjectPtr<UObject>(nullptr))})
105 Объявляет — bool bIsFirst = true;
106 Перебор — for (const FString& FileRoot : ArchiveContents.ContainedArchives)
109   Если (!FileRoot.IsEmpty() && FPaths::GetCleanFilename(FileRoot) != FileRoot)
111     Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> Report(NewObject<UMetaHumanAssetReport>());
112     Вызывает Args.Add(TEXT("FileRoot"), FText::FromString(FileRoot))
113     Вызывает Report->AddError({FText::Format(LOCTEXT("InvalidArchiveSubFolder", "The archive contains an invalid subfolder name: '{FileRoot}'"), Args)})
114     Вызывает ImportResults.Add({MakeShared<FImportResult>(Report, TStrongObjectPtr<UObject>(nullptr))})
115     Вызывает UnProcessedFiles.Empty()
116     Выходит из ближайшего цикла или switch — break;
119   Объявляет — UObject* CurrentObject = nullptr;
120   Объявляет — FMetaHumanAssetDescription SourceDescription;
121   Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> Report(NewObject<UMetaHumanAssetReport>());
122   Операция — ON_SCOPE_EXIT { ImportResults.Add({MakeShared<FImportResult>(Report, TStrongObjectPtr<UObject>(CurrentObject))}); }
127   Объявляет — TArray<uint8> ManifestFileContents;
128   Вызывает Args.Add(TEXT("ManifestPath"), FText::FromString(FileRoot / TEXT("Manifest.json")))
129   Если (!ZipReader->TryReadFile(FileRoot / TEXT("Manifest.json"), ManifestFileContents))
131     Вызывает Report->AddError({FText::Format(LOCTEXT("MissingManifest", "The package does not contain a valid manifest at {ManifestPath}"), Args)})
132     Переходит к следующей итерации — continue;
135   Вызывает UnProcessedFiles.Remove(FileRoot / TEXT("Manifest.json"))
136   Объявляет — FString ReadData;
137   Вызывает FFileHelper::BufferToString(ReadData, ManifestFileContents.GetData(), ManifestFileContents.Num())
140   Объявляет — FJsonObjectConverter::CustomImportCallback IgnoreVerificationReport = FJsonObjectConverter::CustomImportCallback::CreateLambda([](const TSharedPtr<FJsonValue>& JsonValue, FProperty* Property, void* Value) -> bool { if (Property->GetName() == TEXT("VerificationReport")) { return true; } return false; });
149   Если (!FJsonObjectConverter::JsonObjectStringToUStruct(ReadData, &SourceDescription,0, 0, false, nullptr, &IgnoreVerificationReport))
151     Вызывает Report->AddError({FText::Format(LOCTEXT("InvalidManifest", "The manifest at {ManifestPath} can not be parsed"), Args)})
152     Переходит к следующей итерации — continue;
156   Объявляет — const FString NameStr = SourceDescription.Name.ToString();
157   Если (!NameStr.IsEmpty() && FPaths::GetCleanFilename(NameStr) != NameStr)
159     Вызывает Args.Add(TEXT("AssetName"), FText::FromString(NameStr))
160     Вызывает Report->AddError({FText::Format(LOCTEXT("InvalidAssetName", "The archive contains an invalid asset name: '{AssetName}'"), Args)})
161     Вызывает UnProcessedFiles.Empty()
162     Выходит из ближайшего цикла или switch — break;
165   Если (bIsFirst)
167     Вызывает AnalyticsEvent(TEXT("ArchiveImport"), { {TEXT("AssetType"), UEnum::GetDisplayValueAsText(SourceDescription.AssetType).ToString()}, {TEXT("NumAssets"), ArchiveContents.ContainedArchives.Num()}, })
172   Записывает в bIsFirst значение false
175   Если (SourceDescription.AssetType == EMetaHumanAssetType::Character && !FModuleManager::Get().IsModuleLoaded(TEXT("MetaHumanCharacterEditor")))
177     Вызывает Report->AddError({LOCTEXT("CharacterPluginsNotLoaded", "MetaHuman Characters can not be imported without the MetaHuman Creator plugin enabled. Open the Plugin Editor and enable the \"MetaHuman Creator\" plugin to allow the import of this asset.")})
178     Вызывает UnProcessedFiles.Empty()
179     Выходит из ближайшего цикла или switch — break;
182   Если (SourceDescription.AssetType == EMetaHumanAssetType::CharacterAssembly && !FModuleManager::Get().IsModuleLoaded(TEXT("LiveLink")))
184     Вызывает Report->AddError({LOCTEXT("AssemblyPluginsNotLoaded", "MetaHuman Assemblies can not be imported without the Live Link plugin enabled. Open the Plugin Editor and enable the \"Live Link\" plugin to allow the import of this asset.")})
185     Вызывает UnProcessedFiles.Empty()
186     Выходит из ближайшего цикла или switch — break;
189   Если (SourceDescription.AssetType == EMetaHumanAssetType::OutfitClothing && !FModuleManager::Get().IsModuleLoaded(TEXT("ChaosOutfitAssetEditor")))
191     Вызывает Report->AddError({LOCTEXT("OutfitPluginsNotLoaded", "Outfit Assets can not be imported without the Chaos Outfit Asset plugin enabled. Open the Plugin Editor and enable the \"Chaos Outfit Asset\" plugin to allow the import of this asset.")})
192     Вызывает UnProcessedFiles.Empty()
193     Выходит из ближайшего цикла или switch — break;
196   Если (SourceDescription.Details.NumSubstrateMaterials != 0 && !Substrate::IsSubstrateEnabled())
198     Вызывает Report->AddWarning({LOCTEXT("SubstrateNotEnabled", "This package uses Substrate materials, however the current project does not have Substrate material support enabled. Please enable Substrate material support in the project settings, otherwise some materials will not display correctly.")})
201   Если (SourceDescription.Details.NumVirtualTextures != 0 && !UTexture::IsVirtualTexturingEnabled())
203     Вызывает Report->AddWarning({LOCTEXT("VirtualTexturesNotEnabled", "This package uses Virtual Textures, however the current project does not have Virtual Texture support enabled. Please enable Virtual Texture support in the project settings, otherwise some textures may not display correctly.")})
206   Если (SourceDescription.AssetType == EMetaHumanAssetType::CharacterAssembly)
208     Вызывает check(FileRoot.IsEmpty())
209     Объявляет — FString SourcePath = FPaths::GetPath(FPaths::GetPath(SourceDescription.DependentPackages[0].ToString()));
210     Объявляет — FMetaHumanImportDescription ImportParams{ SourceDescription.Name.ToString(), TEXT("Common"), SourceDescription.Name.ToString(), "", false, SourcePath, FMetaHumanImportDescription::DefaultDestinationPath, {}, false, false, ZipReader, Report.Get(), SourceDescription.PackageRedirects };
226     Если (TOptional<UObject*> Result = FMetaHumanImport::Get()->ImportMetaHuman(ImportParams))
228       Записывает в CurrentObject значение Result.GetValue()
231   Иначе
233     Объявляет — FAssetGroupImportDescription ImportParams{ SourceDescription.Name.ToString(), FPaths::GetPath(Destination->GetPathName()), FPaths::GetPath(SourceDescription.DependentPackages[0].ToString()), {ZipReader, FileRoot}, Report.Get(), SourceDescription.PackageRedirects };
242     Если (TOptional<UObject*> Result = FMetaHumanImport::Get()->ImportAssetGroup(ImportParams))
244       Записывает в CurrentObject значение Result.GetValue()
248   Объявляет — TArray<uint8> FileListFileContents;
249   Вызывает Args.Add(TEXT("FileListPath"), FText::FromString(FileRoot / TEXT("FileList.json")))
250   Если (!ZipReader->TryReadFile(FileRoot / TEXT("FileList.json"), FileListFileContents))
252     Вызывает Report->AddError({FText::Format(LOCTEXT("MissingFileList", "The package does not contain a valid FileList at {FileListPath}"), Args)})
253     Переходит к следующей итерации — continue;
255   Вызывает UnProcessedFiles.Remove(FileRoot / TEXT("FileList.json"))
257   Объявляет — FMetaHumanArchiveContents FilesList;
258   Объявляет — FString FileListReadData;
259   Вызывает FFileHelper::BufferToString(FileListReadData, FileListFileContents.GetData(), FileListFileContents.Num())
260   Если (!FJsonObjectConverter::JsonObjectStringToUStruct(FileListReadData, &FilesList))
262     Вызывает Report->AddError({FText::Format(LOCTEXT("InvalidFileList", "The FileList at {FileListPath} can not be parsed"), Args)})
263     Переходит к следующей итерации — continue;
267   Перебор — for (const FMetaHumanArchiveEntry& Entry : FilesList.Files)
269     Вызывает UnProcessedFiles.Remove(FileRoot / Entry.Path)
272   Если (!MainObject)
274     Записывает в MainObject значение CurrentObject
276   Иначе
278     Вызывает AdditionalImportedObjects.Add(CurrentObject)
282 Если (ArchiveContents.ContainedArchives.IsEmpty())
285   Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> Report(NewObject<UMetaHumanAssetReport>());
286   Вызывает Report->AddError({LOCTEXT("MissingItems", "The package does not contain any importable items.")})
287   Вызывает ImportResults.Add({MakeShared<FImportResult>(Report, TStrongObjectPtr<UObject>(nullptr))})
290 Если (!UnProcessedFiles.IsEmpty())
292   Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> Report(NewObject<UMetaHumanAssetReport>());
293   Перебор — for (const FString& FileName : UnProcessedFiles)
295     Вызывает Args.Add(TEXT("FileName"), FText::FromString(FileName))
296     Вызывает Report->AddError({FText::Format(LOCTEXT("UnprocessedItem", "The package contains the file {FileName} which was not used during the import process."), Args)})
298   Вызывает ImportResults.Add({MakeShared<FImportResult>(Report, TStrongObjectPtr<UObject>(nullptr))})
301 Если (FSlateApplication::IsInitialized())
303   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
304   Объявляет — TSharedRef<SImportSummary> ReportView = SNew(UE::MetaHuman::SImportSummary).ImportResults(ImportResults);
306   Если (MainFrameModule.GetParentWindow().IsValid())
308     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ReportView, MainFrameModule.GetParentWindow().ToSharedRef())
310   Иначе
312     Вызывает FSlateApplication::Get().AddWindow(ReportView)
316 Если (!MainObject)
318   Записывает в OutCanceled значение true
321 Возвращает MainObject
```

<a id="sym-506038"></a>

## UMetaHumanPackageFactory::ImportObject::__anonf15e42770102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.cpp, строка 96 · function

```
UMetaHumanPackageFactory::ImportObject::__anonf15e42770102(const FString& PackageName)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Возвращает FPaths::GetBaseFilename(PackageName).StartsWith(TEXT("WI_"))
```

<a id="sym-506039"></a>

## UMetaHumanPackageFactory::ImportObject::__anonf15e42770202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.cpp, строка 141 · function

```
bool UMetaHumanPackageFactory::ImportObject::__anonf15e42770202(const TSharedPtr<FJsonValue>& JsonValue, FProperty* Property, void* Value)
```

Лямбда AST · строки 141–147

```
140 Захват лямбды — []
142 Если (Property->GetName() == TEXT("VerificationReport"))
144   Возвращает true
146 Возвращает false
```

<a id="sym-506040"></a>

## UMetaHumanPackageFactory::CleanUp

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.cpp, строка 324 · function

```
void UMetaHumanPackageFactory::CleanUp()
```

AST · строки 324–337

```
326 Если (MainObject)
329   Объявляет — UPackage* ResultPackage = MainObject->GetPackage();
330   Если (IsValid(ResultPackage) && ResultPackage->HasAnyPackageFlags(PKG_NewlyCreated) && FPackageName::DoesPackageExist(ResultPackage->GetName()))
332     Вызывает ResultPackage->ClearPackageFlags(PKG_NewlyCreated)
335 Записывает в MainObject значение nullptr
336 Вызывает Super::CleanUp()
```

<a id="sym-506041"></a>

## UMetaHumanPackageFactory::DoesSupportClass

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.cpp, строка 339 · function

```
bool UMetaHumanPackageFactory::DoesSupportClass(UClass * Class)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 339–346

```
345 Возвращает true
```

<a id="sym-506042"></a>

## UMetaHumanPackageFactory::GetToolTip

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.h, строка 14 · prototype

```
FText UMetaHumanPackageFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506035)

Комментарий исходника

```
UFactory interface
```

<a id="sym-506043"></a>

## UMetaHumanPackageFactory::FactoryCanImport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.h, строка 15 · prototype

```
bool UMetaHumanPackageFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0507.md#sym-506036)

<a id="sym-506044"></a>

## UMetaHumanPackageFactory::ImportObject

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.h, строка 16 · prototype

```
UObject * UMetaHumanPackageFactory::ImportObject(UClass * InClass,UObject * InOuter,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,bool & OutCanceled)
```

[Разбор связанной реализации](symbols-0507.md#sym-506037)

<a id="sym-506045"></a>

## UMetaHumanPackageFactory::CleanUp

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.h, строка 17 · prototype

```
void UMetaHumanPackageFactory::CleanUp()
```

[Разбор связанной реализации](symbols-0507.md#sym-506040)

<a id="sym-506046"></a>

## UMetaHumanPackageFactory::DoesSupportClass

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Import/MetaHumanPackageFactory.h, строка 18 · prototype

```
bool UMetaHumanPackageFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0507.md#sym-506041)

<a id="sym-506047"></a>

## UMetaHumanAssetReport::SetSubject

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 15 · function

```
void UMetaHumanAssetReport::SetSubject(const FString & InSubject)
```

Выполняет присваивание Subject из InSubject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Subject значение InSubject
```

<a id="sym-506048"></a>

## UMetaHumanAssetReport::AddVerbose

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 20 · function

```
void UMetaHumanAssetReport::AddVerbose(const FMetaHumanAssetReportItem & Message)
```

AST · строки 20–26

```
22 Если (bVerbose)
24   Вызывает Infos.Add(Message)
```

<a id="sym-506049"></a>

## UMetaHumanAssetReport::AddInfo

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 28 · function

```
void UMetaHumanAssetReport::AddInfo(const FMetaHumanAssetReportItem & Message)
```

AST · строки 28–35

```
30 Вызывает Infos.Add(Message)
31 Если (!bSilent)
33   Вызывает UE_LOGFMT(LogMetaHumanSDK, Display, "{Message}", Message.Message.ToString())
```

<a id="sym-506050"></a>

## UMetaHumanAssetReport::AddWarning

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 37 · function

```
void UMetaHumanAssetReport::AddWarning(const FMetaHumanAssetReportItem & Message)
```

AST · строки 37–51

```
39 Если (bWarningsAsErrors)
41   Возвращает AddError(Message)
43 Иначе
45   Вызывает Warnings.Add(Message)
46   Если (!bSilent)
48     Вызывает UE_LOGFMT(LogMetaHumanSDK, Warning, "{Message}", Message.Message.ToString())
```

<a id="sym-506051"></a>

## UMetaHumanAssetReport::AddError

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 53 · function

```
void UMetaHumanAssetReport::AddError(const FMetaHumanAssetReportItem & Message)
```

AST · строки 53–60

```
55 Вызывает Errors.Add(Message)
56 Если (!bSilent)
58   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "{Message}", Message.Message.ToString())
```

<a id="sym-506052"></a>

## FormatAsHTML

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 62 · function

```
FString FormatAsHTML(const FMetaHumanAssetReportItem & Item)
```

AST · строки 62–79

```
64 Объявляет — TStringBuilder<1024> ItemString;
65 Объявляет — bool bHasFileLink = !Item.SourceItem.IsEmpty();
66 Если (bHasFileLink)
68   Операция — ItemString << TEXT("<a href=\"") << Item.SourceItem << TEXT("\">")
71 Операция — ItemString << Item.Message.ToString()
73 Если (bHasFileLink)
75   Операция — ItemString << TEXT("</a>")
78 Возвращает ItemString.ToString()
```

<a id="sym-506053"></a>

## FormatAsRichText

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 81 · function

```
FText FormatAsRichText(const FMetaHumanAssetReportItem & Item)
```

AST · строки 81–110

```
83 Объявляет — FFormatNamedArguments Args;
84 Вызывает Args.Add(TEXT("Message"), Item.Message)
87 Объявляет — FText FormatString = LOCTEXT("StandardMessage", "• <RichTextBlock.Italic>{Message}</>");
88 Объявляет — FText LinkFormatString = LOCTEXT("LinkMessage", "• <a id=\"{LinkType}\" href=\"{Href}\">{Message}</>");
89 Если (Item.ProjectItem)
91   Вызывает Args.Add(TEXT("LinkType"), FText::FromString(TEXT("asset")))
92   Вызывает Args.Add(TEXT("Href"), FText::FromString(Item.ProjectItem->GetPathName()))
93   Записывает в FormatString значение LinkFormatString
95 Иначе
95   Если (!Item.SourceItem.IsEmpty())
97     Если (Item.SourceItem.StartsWith("http"))
99       Вызывает Args.Add(TEXT("LinkType"), FText::FromString(TEXT("browser")))
100       Вызывает Args.Add(TEXT("Href"), FText::FromString(Item.SourceItem))
102     Иначе
104       Вызывает Args.Add(TEXT("LinkType"), FText::FromString(TEXT("file")))
105       Вызывает Args.Add(TEXT("Href"), FText::FromString(Item.SourceItem))
107     Записывает в FormatString значение LinkFormatString
109 Возвращает FText::Format(FormatString, Args)
```

<a id="sym-506054"></a>

## UMetaHumanAssetReport::GenerateHtmlReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 112 · function

```
FString UMetaHumanAssetReport::GenerateHtmlReport() const
```

AST · строки 112–168

```
114 Объявляет — TStringBuilder<1024> HtmlReport;
115 Операция — HtmlReport << TEXT("<html>\n") << TEXT("<head>\n") << TEXT("<title>Report for ") << Subject << TEXT("</title>\n") << TEXT("<style>\n") << TEXT("li.info::marker { color: #0070E0FF; }\n") << TEXT("li.warning::marker { color: #FFB800FF; }\n") << TEXT("li.error::marker { color: #EF3535FF; }\n") << TEXT("body { background: #2f2f2f; color: white; padding: 20px; font-family: sans-serif }\n") << TEXT("h1 { background: #808080; padding: 20px; border-radius: 8px 8px 0 0; margin-bottom: 0}\n") << TEXT("div { background: #1A1A1A; padding: 20px; border-radius: 0 0 8px 8px; margin-top: 0 }\n") << TEXT("</style>\n") << TEXT("</head>\n") << TEXT("<body>\n") << TEXT("<h1>Report for ") << Subject << TEXT("</h1>\n") << TEXT("<div>\n")
130 Если (Errors.Num())
132   Операция — HtmlReport << TEXT("<h2>Errors</h2>\n") << TEXT("<ul>\n")
134   Перебор — for (const FMetaHumanAssetReportItem& Error : Errors)
136     Операция — HtmlReport << TEXT("<li class=\"error\">") << FormatAsHTML(Error) << TEXT("</li>\n")
138   Операция — HtmlReport << TEXT("</ul>\n")
140 Если (Warnings.Num())
142   Операция — HtmlReport << TEXT("<h2>Warnings</h2>\n") << TEXT("<ul>\n")
144   Перебор — for (const FMetaHumanAssetReportItem& Warning : Warnings)
146     Операция — HtmlReport << TEXT("<li class=\"warning\">") << FormatAsHTML(Warning) << TEXT("</li>\n")
148   Операция — HtmlReport << TEXT("</ul>\n")
150 Если (Infos.Num())
152   Операция — HtmlReport << TEXT("<h2>Infos</h2>\n") << TEXT("<ul>\n")
154   Перебор — for (const FMetaHumanAssetReportItem& Info : Infos)
156     Операция — HtmlReport << TEXT("<li class=\"info\">") << FormatAsHTML(Info) << TEXT("</li>\n")
158   Операция — HtmlReport << TEXT("</ul>\n")
160 Если (Errors.Num() + Warnings.Num() + Infos.Num() == 0)
162   Операция — HtmlReport << TEXT("<h2>Operation succeeded with no messages</h2>\n")
164 Операция — HtmlReport << TEXT("</div>\n") << TEXT("</body>\n") << TEXT("</html>\n")
167 Возвращает HtmlReport.ToString()
```

<a id="sym-506055"></a>

## UMetaHumanAssetReport::GenerateRichTextReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 169 · function

```
FText UMetaHumanAssetReport::GenerateRichTextReport() const
```

AST · строки 169–192

```
171 Объявляет — FTextBuilder RichTextReport;
172 Вызывает RichTextReport.AppendLineFormat(LOCTEXT("ReportSubject", "<LargeText>Report for {0}</>"), FText::FromString(Subject))
173 Вызывает RichTextReport.AppendLine()
174 Вызывает RichTextReport.AppendLine(LOCTEXT("ErrorsHeading", "<LargeText>Errors:</>"))
175 Перебор — for (const FMetaHumanAssetReportItem& Error : Errors)
177   Вызывает RichTextReport.AppendLine(FormatAsRichText(Error))
179 Вызывает RichTextReport.AppendLine()
180 Вызывает RichTextReport.AppendLine(LOCTEXT("WarningsHeading", "<LargeText>Warnings:</>"))
181 Перебор — for (const FMetaHumanAssetReportItem& Warning : Warnings)
183   Вызывает RichTextReport.AppendLine(FormatAsRichText(Warning))
185 Вызывает RichTextReport.AppendLine()
186 Вызывает RichTextReport.AppendLine(LOCTEXT("InfosHeading", "<LargeText>Infos:</>"))
187 Перебор — for (const FMetaHumanAssetReportItem& Info : Infos)
189   Вызывает RichTextReport.AppendLine(FormatAsRichText(Info))
191 Возвращает RichTextReport.ToText()
```

<a id="sym-506056"></a>

## UMetaHumanAssetReport::GenerateTokenizedMessageReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 194 · function

```
TArray<TSharedRef<FTokenizedMessage>> UMetaHumanAssetReport::GenerateTokenizedMessageReport() const
```

AST · строки 194–231

```
196 Объявляет — TArray<TSharedRef<FTokenizedMessage>> TokenizedMessages;
198 Объявляет — auto AddTokenizedMessage = [&TokenizedMessages](EMessageSeverity::Type Severity, const FMetaHumanAssetReportItem& ReportItem) { TSharedRef<FTokenizedMessage> Message = TokenizedMessages.Add_GetRef(FTokenizedMessage::Create(Severity)); if (IsValid(ReportItem.ProjectItem)) { Message->AddToken(FUObjectToken::Create(ReportItem.ProjectItem)); } Message->AddText(ReportItem.Message); if (!ReportItem.SourceItem.IsEmpty()) { Message->AddText(FText::FromString(ReportItem.SourceItem)); } };
215 Перебор — for (const FMetaHumanAssetReportItem& ReportItem : Infos)
217   Вызывает AddTokenizedMessage(EMessageSeverity::Info, ReportItem)
220 Перебор — for (const FMetaHumanAssetReportItem& ReportItem : Errors)
222   Вызывает AddTokenizedMessage(EMessageSeverity::Error, ReportItem)
225 Перебор — for (const FMetaHumanAssetReportItem& ReportItem : Warnings)
227   Вызывает AddTokenizedMessage(EMessageSeverity::Warning, ReportItem)
230 Возвращает TokenizedMessages
```

<a id="sym-506057"></a>

## UMetaHumanAssetReport::GenerateTokenizedMessageReport::__anon635e0c450102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 199 · function

```
UMetaHumanAssetReport::GenerateTokenizedMessageReport::__anon635e0c450102(EMessageSeverity::Type Severity, const FMetaHumanAssetReportItem& ReportItem)
```

Лямбда AST · строки 199–213

```
198 Захват лямбды — [&TokenizedMessages]
200 Объявляет — TSharedRef<FTokenizedMessage> Message = TokenizedMessages.Add_GetRef(FTokenizedMessage::Create(Severity));
202 Если (IsValid(ReportItem.ProjectItem))
204   Вызывает Message->AddToken(FUObjectToken::Create(ReportItem.ProjectItem))
207 Вызывает Message->AddText(ReportItem.Message)
209 Если (!ReportItem.SourceItem.IsEmpty())
211   Вызывает Message->AddText(FText::FromString(ReportItem.SourceItem))
```

<a id="sym-506058"></a>

## UMetaHumanAssetReport::GenerateJsonReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 233 · function

```
FString UMetaHumanAssetReport::GenerateJsonReport() const
```

AST · строки 233–238

```
235 Объявляет — FString JsonReport;
236 Вызывает FJsonObjectConverter::UStructToJsonObjectString(StaticClass(), this, JsonReport)
237 Возвращает JsonReport
```

<a id="sym-506059"></a>

## UMetaHumanAssetReport::GenerateRawReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 240 · function

```
FString UMetaHumanAssetReport::GenerateRawReport() const
```

AST · строки 240–269

```
242 Объявляет — TStringBuilder<1024> RawReport;
243 Операция — RawReport << TEXT("Subject: ") << Subject << TEXT("\n")
244 Перебор — for (const FMetaHumanAssetReportItem& Error : Errors)
246   Операция — RawReport << TEXT("Error: ") << Error.Message.ToString() << TEXT("\n")
247   Если (!Error.SourceItem.IsEmpty())
249     Операция — RawReport << TEXT("Refers to file: ") << Error.SourceItem << TEXT("\n")
252 Перебор — for (const FMetaHumanAssetReportItem& Warning : Warnings)
254   Операция — RawReport << TEXT("Warning: ") << Warning.Message.ToString() << TEXT("\n")
255   Если (!Warning.SourceItem.IsEmpty())
257     Операция — RawReport << TEXT("Refers to file: ") << Warning.SourceItem << TEXT("\n")
260 Перебор — for (const FMetaHumanAssetReportItem& Info : Infos)
262   Операция — RawReport << TEXT("Info: ") << Info.Message.ToString() << TEXT("\n")
263   Если (!Info.SourceItem.IsEmpty())
265     Операция — RawReport << TEXT("Refers to file: ") << Info.SourceItem << TEXT("\n")
268 Возвращает RawReport.ToString()
```

<a id="sym-506060"></a>

## UMetaHumanAssetReport::GetReportResult

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 271 · function

```
EMetaHumanOperationResult UMetaHumanAssetReport::GetReportResult() const
```

AST · строки 271–274

```
273 Возвращает Errors.Num() ? EMetaHumanOperationResult::Failure : EMetaHumanOperationResult::Success
```

<a id="sym-506061"></a>

## UMetaHumanAssetReport::HasWarnings

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 276 · function

```
bool UMetaHumanAssetReport::HasWarnings() const
```

AST · строки 276–279

```
278 Возвращает (Errors.Num() + Warnings.Num()) != 0
```

<a id="sym-506062"></a>

## UMetaHumanAssetReport::SetWarningsAsErrors

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 280 · function

```
void UMetaHumanAssetReport::SetWarningsAsErrors(const bool Value)
```

Выполняет присваивание bWarningsAsErrors из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–283

```
282 Записывает в bWarningsAsErrors значение Value
```

<a id="sym-506063"></a>

## UMetaHumanAssetReport::SetVerbose

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 285 · function

```
void UMetaHumanAssetReport::SetVerbose(const bool Value)
```

Выполняет присваивание bVerbose из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–288

```
287 Записывает в bVerbose значение Value
```

<a id="sym-506064"></a>

## UMetaHumanAssetReport::SetSilent

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanAssetReport.cpp, строка 290 · function

```
void UMetaHumanAssetReport::SetSilent(const bool Value)
```

Выполняет присваивание bSilent из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–293

```
292 Записывает в bSilent значение Value
```

<a id="sym-506065"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanSDKEditor.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanSDK)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-506066"></a>

## UE::MetaHuman::FMetaHumanSDKEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanSDKEditor.cpp, строка 28 · function

```
void UE::MetaHuman::FMetaHumanSDKEditorModule::StartupModule()
```

AST · строки 28–43

```
30 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
32   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "MetaHumanSDK", LOCTEXT("SectionName", "MetaHuman SDK"), LOCTEXT("SectionDescription", "Settings for the MetaHuman SDK"), GetMutableDefault<UMetaHumanSDKSettings>() )
41 Вызывает ServiceAuthentication::InitialiseAuthEnvironment({})
42 Вызывает FMetaHumanManager::Initialize()
```

<a id="sym-506067"></a>

## UE::MetaHuman::FMetaHumanSDKEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanSDKEditor.cpp, строка 45 · function

```
void UE::MetaHuman::FMetaHumanSDKEditorModule::ShutdownModule()
```

AST · строки 45–55

```
47 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
49   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "MetaHumanSDK")
52 Вызывает ServiceAuthentication::ShutdownAuthEnvironment()
53 Вызывает FMetaHumanAssetUpdateHandler::Shutdown()
54 Вызывает FMetaHumanManager::Shutdown()
```

<a id="sym-506068"></a>

## UE::MetaHuman::IMPLEMENT_MODULE

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanSDKEditor.cpp, строка 58 · prototype

```
UE::MetaHuman::IMPLEMENT_MODULE(FMetaHumanSDKEditorModule,MetaHumanSDKEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-506069"></a>

## UE::MetaHuman::AnalyticsEvent

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanSDKEditor.cpp, строка 60 · function

```
void UE::MetaHuman::AnalyticsEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 60–66

```
62 Если (FEngineAnalytics::IsAvailable())
64   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.MetaHumanSdk.") + EventName, Attributes)
```

<a id="sym-506070"></a>

## UE::MetaHuman::FImportPaths::FImportPaths

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 16 · function

```
UE::MetaHuman::FImportPaths::FImportPaths(const FString & InSourceRootFilePath,const FString & InSourceAssetPath,const FString & InDestinationCommonAssetPath,const FString & InDestinationCharacterAssetPath)
```

AST · строки 16–34

```
19 Записывает в SourceRootFilePath значение FPaths::GetPath(InSourceRootFilePath)
22 Записывает в SourceRootAssetPath значение InSourceAssetPath
25 Записывает в DestinationCommonAssetPath значение InDestinationCommonAssetPath
26 Записывает в DestinationCharacterAssetPath значение InDestinationCharacterAssetPath
29 Записывает в DestinationCommonFilePath значение FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(DestinationCommonAssetPath))
30 Записывает в DestinationCharacterFilePath значение FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(DestinationCharacterAssetPath))
33 Записывает в DestinationCharacterRootFilePath значение FPaths::GetPath(DestinationCharacterFilePath)
```

<a id="sym-506071"></a>

## UE::MetaHuman::FImportPaths::FilenameToAssetName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 37 · function

```
FString UE::MetaHuman::FImportPaths::FilenameToAssetName(const FString & Filename)
```

AST · строки 37–40

```
39 Возвращает FString::Format(TEXT("{0}.{0}"), {FPaths::GetBaseFilename(Filename)})
```

<a id="sym-506072"></a>

## UE::MetaHuman::FImportPaths::AssetNameToFilename

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 42 · function

```
FString UE::MetaHuman::FImportPaths::AssetNameToFilename(const FString & AssetName)
```

AST · строки 42–45

```
44 Возвращает FString::Format(TEXT("{0}{1}"), {AssetName, FPackageName::GetAssetPackageExtension()})
```

<a id="sym-506073"></a>

## UE::MetaHuman::FImportPaths::CharacterNameToBlueprintAssetPath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 47 · function

```
FString UE::MetaHuman::FImportPaths::CharacterNameToBlueprintAssetPath(const FString & CharacterName) const
```

AST · строки 47–50

```
49 Возвращает DestinationCharacterAssetPath / FString::Format(TEXT("BP_{0}.BP_{0}"), {CharacterName})
```

<a id="sym-506074"></a>

## UE::MetaHuman::FImportPaths::GetSourceFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 53 · function

```
FString UE::MetaHuman::FImportPaths::GetSourceFile(const FString & RelativeFilePath) const
```

Возвращает результат FPaths::Combine с аргументами SourceRootFilePath, RelativeFilePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FPaths::Combine(SourceRootFilePath, RelativeFilePath)
```

<a id="sym-506075"></a>

## UE::MetaHuman::FImportPaths::GetDestinationFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 59 · function

```
FString UE::MetaHuman::FImportPaths::GetDestinationFile(const FString & RelativeFilePath) const
```

AST · строки 59–66

```
61 Объявляет — FString RootPath;
62 Объявляет — FString ChildPath;
63 Вызывает RelativeFilePath.Split(TEXT("/"), &RootPath, &ChildPath)
64 Объявляет — const FString DestinationRoot = RootPath == CommonFolderName ? DestinationCommonFilePath : DestinationCharacterFilePath;
65 Возвращает DestinationRoot / ChildPath
```

<a id="sym-506076"></a>

## UE::MetaHuman::FImportPaths::GetDestinationPackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 69 · function

```
FString UE::MetaHuman::FImportPaths::GetDestinationPackage(const FString & RelativeFilePath) const
```

AST · строки 69–76

```
71 Объявляет — FString RootPath;
72 Объявляет — FString ChildPath;
73 Вызывает FPaths::GetBaseFilename(RelativeFilePath, false).Split(TEXT("/"), &RootPath, &ChildPath)
74 Объявляет — const FString DestinationRoot = RootPath == CommonFolderName ? DestinationCommonAssetPath : DestinationCharacterAssetPath;
75 Возвращает DestinationRoot / ChildPath
```

<a id="sym-506077"></a>

## UE::MetaHuman::FImportPaths::GetSourcePackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 79 · function

```
FString UE::MetaHuman::FImportPaths::GetSourcePackage(const FString & RelativeFilePath) const
```

AST · строки 79–82

```
81 Возвращает SourceRootAssetPath / FPaths::GetBaseFilename(RelativeFilePath, false)
```

<a id="sym-506078"></a>

## UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 85 · function

```
UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion(const int InMajor,const int InMinor,const int InRevision)
```

AST · строки 85–90

```
86 Инициализирует — : Major(InMajor) , Minor(InMinor) , Revision(InRevision)
89 Пустое тело функции.
```

<a id="sym-506079"></a>

## UE::MetaHuman::operator <

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 93 · function

```
bool UE::MetaHuman::operator <(const FMetaHumanVersion & Left,const FMetaHumanVersion & Right)
```

AST · строки 93–96

```
95 Возвращает Left.Major < Right.Major || (Left.Major == Right.Major && (Left.Minor < Right.Minor || (Left.Minor == Right.Minor && Left.Revision < Right.Revision)))
```

<a id="sym-506080"></a>

## UE::MetaHuman::operator >

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 98 · function

```
bool UE::MetaHuman::operator >(const FMetaHumanVersion & Left,const FMetaHumanVersion & Right)
```

Результат определяет оператор < для левого операнда Right и правого операнда Left.

AST · строки 98–101

```
100 Возвращает Right < Left
```

<a id="sym-506081"></a>

## UE::MetaHuman::operator <=

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 103 · function

```
bool UE::MetaHuman::operator <=(const FMetaHumanVersion & Left,const FMetaHumanVersion & Right)
```

AST · строки 103–106

```
105 Возвращает !(Left > Right)
```

<a id="sym-506082"></a>

## UE::MetaHuman::operator >=

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 108 · function

```
bool UE::MetaHuman::operator >=(const FMetaHumanVersion & Left,const FMetaHumanVersion & Right)
```

AST · строки 108–111

```
110 Возвращает !(Left < Right)
```

<a id="sym-506083"></a>

## UE::MetaHuman::operator ==

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 113 · function

```
bool UE::MetaHuman::operator ==(const FMetaHumanVersion & Left,const FMetaHumanVersion & Right)
```

AST · строки 113–116

```
115 Возвращает Right.Major == Left.Major && Right.Minor == Left.Minor && Right.Revision == Left.Revision
```

<a id="sym-506084"></a>

## UE::MetaHuman::operator !=

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 118 · function

```
bool UE::MetaHuman::operator !=(const FMetaHumanVersion & Left,const FMetaHumanVersion & Right)
```

AST · строки 118–121

```
120 Возвращает !(Left == Right)
```

<a id="sym-506085"></a>

## UE::MetaHuman::GetTypeHash

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 124 · function

```
uint32 UE::MetaHuman::GetTypeHash(FMetaHumanVersion Version)
```

AST · строки 124–127

```
126 Возвращает (Version.Major << 20) + (Version.Minor << 10) + Version.Revision
```

<a id="sym-506086"></a>

## UE::MetaHuman::FMetaHumanVersion::IsCompatible

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 131 · function

```
bool UE::MetaHuman::FMetaHumanVersion::IsCompatible(const FMetaHumanVersion & Other) const
```

AST · строки 131–134

```
133 Возвращает (Major || Minor) && Major == Other.Major
```

<a id="sym-506087"></a>

## UE::MetaHuman::FMetaHumanVersion::AsString

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 136 · function

```
FString UE::MetaHuman::FMetaHumanVersion::AsString() const
```

AST · строки 136–139

```
138 Возвращает FString::Format(TEXT("{0}.{1}.{2}"), {Major, Minor, Revision})
```

<a id="sym-506088"></a>

## UE::MetaHuman::FMetaHumanVersion::ReadFromFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 141 · function

```
FMetaHumanVersion UE::MetaHuman::FMetaHumanVersion::ReadFromFile(const FString & VersionFilePath)
```

AST · строки 141–160

```
144 Если (!IFileManager::Get().FileExists(*VersionFilePath))
146   Возвращает FMetaHumanVersion(TEXT("0.5.1"))
148 Объявляет — const FString VersionTag = TEXT("MetaHumanVersion");
149 Объявляет — FString VersionInfoString;
150 Если (FFileHelper::LoadFileToString(VersionInfoString, *VersionFilePath))
152   Объявляет — TSharedPtr<FJsonObject> VersionInfoObject;
153   Если (FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(VersionInfoString), VersionInfoObject))
155     Возвращает FMetaHumanVersion(VersionInfoObject->GetStringField(VersionTag))
159 Возвращает {}
```

<a id="sym-506089"></a>

## UE::MetaHuman::FMetaHumanVersion::ReadFromArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 162 · function

```
FMetaHumanVersion UE::MetaHuman::FMetaHumanVersion::ReadFromArchive(const FString & VersionFilePath,FZipArchiveReader * Archive)
```

AST · строки 162–178

```
164 Объявляет — TArray<uint8> FileContents;
166 Если (!Archive->TryReadFile(VersionFilePath, FileContents))
168   Возвращает FMetaHumanVersion(TEXT("0.5.1"))
170 Объявляет — FString VersionInfoString(FileContents.Num(), reinterpret_cast<ANSICHAR*>(FileContents.GetData()));
171 Объявляет — TSharedPtr<FJsonObject> VersionInfoObject;
172 Если (FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(VersionInfoString), VersionInfoObject))
174   Возвращает FMetaHumanVersion(VersionInfoObject->GetStringField(TEXT("MetaHumanVersion")))
177 Возвращает {}
```

<a id="sym-506090"></a>

## UE::MetaHuman::FMetaHumanAssetVersion::FMetaHumanAssetVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 180 · function

```
UE::MetaHuman::FMetaHumanAssetVersion::FMetaHumanAssetVersion(const FString & VersionString)
```

AST · строки 180–187

```
182 Объявляет — FString MajorPart;
183 Объявляет — FString MinorPart;
184 Вызывает VersionString.Split(TEXT("."), &MajorPart, &MinorPart)
185 Записывает в Major значение FCString::Atoi(*MajorPart)
186 Записывает в Minor значение FCString::Atoi(*MinorPart)
```

<a id="sym-506091"></a>

## UE::MetaHuman::FMetaHumanAssetVersion::FMetaHumanAssetVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 189 · function

```
UE::MetaHuman::FMetaHumanAssetVersion::FMetaHumanAssetVersion(const int InMajor,const int InMinor)
```

AST · строки 189–193

```
189 Инициализирует — : Major(InMajor), Minor(InMinor)
192 Пустое тело функции.
```

<a id="sym-506092"></a>

## UE::MetaHuman::operator <

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 195 · function

```
bool UE::MetaHuman::operator <(const FMetaHumanAssetVersion & Left,const FMetaHumanAssetVersion & Right)
```

AST · строки 195–198

```
197 Возвращает Left.Major < Right.Major || (Left.Major == Right.Major && Left.Minor < Right.Minor)
```

<a id="sym-506093"></a>

## UE::MetaHuman::operator >

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 200 · function

```
bool UE::MetaHuman::operator >(const FMetaHumanAssetVersion & Left,const FMetaHumanAssetVersion & Right)
```

Результат определяет оператор < для левого операнда Right и правого операнда Left.

AST · строки 200–203

```
202 Возвращает Right < Left
```

<a id="sym-506094"></a>

## UE::MetaHuman::operator <=

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 205 · function

```
bool UE::MetaHuman::operator <=(const FMetaHumanAssetVersion & Left,const FMetaHumanAssetVersion & Right)
```

AST · строки 205–208

```
207 Возвращает !(Left > Right)
```

<a id="sym-506095"></a>

## UE::MetaHuman::operator >=

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 210 · function

```
bool UE::MetaHuman::operator >=(const FMetaHumanAssetVersion & Left,const FMetaHumanAssetVersion & Right)
```

AST · строки 210–213

```
212 Возвращает !(Left < Right)
```

<a id="sym-506096"></a>

## UE::MetaHuman::operator ==

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 215 · function

```
bool UE::MetaHuman::operator ==(const FMetaHumanAssetVersion & Left,const FMetaHumanAssetVersion & Right)
```

AST · строки 215–218

```
217 Возвращает Right.Major == Left.Major && Right.Minor == Left.Minor
```

<a id="sym-506097"></a>

## UE::MetaHuman::operator !=

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 220 · function

```
bool UE::MetaHuman::operator !=(const FMetaHumanAssetVersion & Left,const FMetaHumanAssetVersion & Right)
```

AST · строки 220–223

```
222 Возвращает !(Left == Right)
```

<a id="sym-506098"></a>

## UE::MetaHuman::GetTypeHash

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 225 · function

```
uint32 UE::MetaHuman::GetTypeHash(FMetaHumanAssetVersion Version)
```

AST · строки 225–228

```
227 Возвращает (Version.Major << 16) + Version.Minor
```

<a id="sym-506099"></a>

## UE::MetaHuman::FMetaHumanAssetVersion::AsString

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 230 · function

```
FString UE::MetaHuman::FMetaHumanAssetVersion::AsString() const
```

AST · строки 230–233

```
232 Возвращает FString::Format(TEXT("{0}.{1}"), {Major, Minor})
```

<a id="sym-506100"></a>

## UE::MetaHuman::FSourceMetaHuman::FSourceMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 236 · function

```
UE::MetaHuman::FSourceMetaHuman::FSourceMetaHuman(const FString & InCharacterPath,const FString & InCommonPath,const FString & InName)
```

AST · строки 236–265

```
237 Инициализирует — : CharacterPath(FPaths::ConvertRelativePathToFull(InCharacterPath)) , CommonPath(FPaths::ConvertRelativePathToFull(InCommonPath)) , Name(InName)
243 Записывает в bIsUEFN значение InCharacterPath.Contains(TEXT("asset_uefn"))
244 Если (CharacterPath.Contains(TEXT("Tier0")))
247   Записывает в QualityLevel значение IsUEFN() ? EMetaHumanQualityLevel::High : EMetaHumanQualityLevel::Cinematic
249 Иначе
249   Если (CharacterPath.Contains(TEXT("Tier1")))
252     Записывает в QualityLevel значение EMetaHumanQualityLevel::High
254   Иначе
254     Если (CharacterPath.Contains(TEXT("Tier2")))
256       Записывает в QualityLevel значение EMetaHumanQualityLevel::Medium
258     Иначе
260       Записывает в QualityLevel значение EMetaHumanQualityLevel::Low
263 Объявляет — const FString VersionFilePath = CharacterPath / TEXT("VersionInfo.txt");
264 Записывает в Version значение FMetaHumanVersion::ReadFromFile(VersionFilePath)
```

<a id="sym-506101"></a>

## UE::MetaHuman::FSourceMetaHuman::FSourceMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 267 · function

```
UE::MetaHuman::FSourceMetaHuman::FSourceMetaHuman(FZipArchiveReader * Reader)
```

AST · строки 267–286

```
269 Объявляет — TArray<uint8> FileContents;
270 Вызывает Reader->TryReadFile(TEXT("Manifest.json"), FileContents)
271 Объявляет — FString ReadData(FileContents.Num(), reinterpret_cast<ANSICHAR*>(FileContents.GetData()));
273 Объявляет — FMetaHumanAssetDescription SourceDescription;
274 Вызывает FJsonObjectConverter::JsonObjectStringToUStruct(ReadData, &SourceDescription)
277 Записывает в Name значение SourceDescription.Name.ToString()
278 Записывает в CommonPath значение "Common"
279 Записывает в CharacterPath значение Name
281 Записывает в bIsUEFN значение false
282 Записывает в QualityLevel значение SourceDescription.Details.PlatformsIncluded.Num() ? SourceDescription.Details.PlatformsIncluded[0] : EMetaHumanQualityLevel::Cinematic
284 Объявляет — const FString VersionFilePath = CharacterPath / TEXT("VersionInfo.txt");
285 Записывает в Version значение FMetaHumanVersion::ReadFromArchive(VersionFilePath, Reader)
```

<a id="sym-506102"></a>

## UE::MetaHuman::FSourceMetaHuman::GetSourceAssetsPath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 289 · function

```
const FString UE::MetaHuman::FSourceMetaHuman::GetSourceAssetsPath() const
```

AST · строки 289–296

```
291 Если (CharacterPath.StartsWith("::"))
293   Возвращает Name / TEXT("SourceAssets")
295 Возвращает CharacterPath / TEXT("SourceAssets")
```

<a id="sym-506103"></a>

## UE::MetaHuman::FSourceMetaHuman::GetName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 298 · function

```
const FString & UE::MetaHuman::FSourceMetaHuman::GetName() const
```

Границы Ctags · строки 298–301

```
300 Возвращает Name
```

<a id="sym-506104"></a>

## UE::MetaHuman::FSourceMetaHuman::GetVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 303 · function

```
const FMetaHumanVersion & UE::MetaHuman::FSourceMetaHuman::GetVersion() const
```

Границы Ctags · строки 303–306

```
305 Возвращает Version
```

<a id="sym-506105"></a>

## UE::MetaHuman::FSourceMetaHuman::IsUEFN

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 308 · function

```
bool UE::MetaHuman::FSourceMetaHuman::IsUEFN() const
```

AST · строки 308–311

```
310 Возвращает bIsUEFN
```

<a id="sym-506106"></a>

## UE::MetaHuman::FSourceMetaHuman::GetQualityLevel

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanTypesEditor.cpp, строка 313 · function

```
EMetaHumanQualityLevel UE::MetaHuman::FSourceMetaHuman::GetQualityLevel() const
```

AST · строки 313–316

```
315 Возвращает QualityLevel
```

<a id="sym-506107"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::UEVersionFromMhVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 21 · function

```
const FString & UE::MetaHuman::Private::FMetaHumanVersionServiceClient::UEVersionFromMhVersion(const FMetaHumanVersion & Version)
```

Границы Ctags · строки 21–30

```
23 Объявляет — static const FString UnknownVersion = TEXT("Unknown Version");
24 Вызывает AwaitRequest(VersionInfoRequest)
25 Если (const FString *UeVersion = VersionMapping.Find(Version))
27   Возвращает *UeVersion
29 Возвращает UnknownVersion
```

<a id="sym-506108"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::GetReleaseNotesForVersionUpgrade

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 32 · function

```
TArray<TSharedRef<FReleaseNoteData>> UE::MetaHuman::Private::FMetaHumanVersionServiceClient::GetReleaseNotesForVersionUpgrade(const FMetaHumanVersion & FromVersion,const FMetaHumanVersion & ToVersion)
```

AST · строки 32–48

```
34 Вызывает AwaitRequest(ReleaseNotesRequest)
36 Объявляет — TArray<TSharedRef<FReleaseNoteData>> ToReturn = ReleaseNotes;
39 Вызывает ToReturn.SetNum(Algo::RemoveIf(ToReturn, [&FromVersion, &ToVersion](const TSharedRef<FReleaseNoteData>& Item) { return Item->Version <= FromVersion || Item->Version > ToVersion; }))
45 Вызывает ToReturn.Sort([](const TSharedRef<FReleaseNoteData>& A, const TSharedRef<FReleaseNoteData>& B) { return A->Version > B->Version; })
47 Возвращает ToReturn
```

<a id="sym-506109"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::GetReleaseNotesForVersionUpgrade::__anonf2dd7ba00102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 40 · function

```
UE::MetaHuman::Private::FMetaHumanVersionServiceClient::GetReleaseNotesForVersionUpgrade::__anonf2dd7ba00102(const TSharedRef<FReleaseNoteData>& Item)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [&FromVersion, &ToVersion]
41 Возвращает Item->Version <= FromVersion || Item->Version > ToVersion
```

<a id="sym-506110"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::GetReleaseNotesForVersionUpgrade::__anonf2dd7ba00202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 45 · function

```
UE::MetaHuman::Private::FMetaHumanVersionServiceClient::GetReleaseNotesForVersionUpgrade::__anonf2dd7ba00202(const TSharedRef<FReleaseNoteData>& A, const TSharedRef<FReleaseNoteData>& B)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает A->Version > B->Version
```

<a id="sym-506111"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::Get

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 50 · function

```
TSharedPtr<FMetaHumanVersionServiceClient> UE::MetaHuman::Private::FMetaHumanVersionServiceClient::Get()
```

AST · строки 50–57

```
52 Если (!MetaHumanVersionServiceClientInst.IsValid())
54   Записывает в MetaHumanVersionServiceClientInst значение MakeShareable(new FMetaHumanVersionServiceClient)
56 Возвращает MetaHumanVersionServiceClientInst
```

<a id="sym-506112"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::OverrideServiceUrl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 59 · function

```
void UE::MetaHuman::Private::FMetaHumanVersionServiceClient::OverrideServiceUrl(const FString & OverrideUrl)
```

Передаёт управление FetchDataFromVersionService с аргументами OverrideUrl. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает FetchDataFromVersionService(OverrideUrl)
```

<a id="sym-506113"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::~FMetaHumanVersionServiceClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 64 · function

```
UE::MetaHuman::Private::FMetaHumanVersionServiceClient::~FMetaHumanVersionServiceClient()
```

AST · строки 64–68

```
66 Вызывает TerminateRequest(VersionInfoRequest)
67 Вызывает TerminateRequest(ReleaseNotesRequest)
```

<a id="sym-506114"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::FMetaHumanVersionServiceClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 71 · function

```
UE::MetaHuman::Private::FMetaHumanVersionServiceClient::FMetaHumanVersionServiceClient()
```

AST · строки 71–75

```
73 Объявляет — const UMetaHumanSDKSettings* Settings = GetDefault<UMetaHumanSDKSettings>();
74 Вызывает FetchDataFromVersionService(Settings->VersionServiceBaseUrl)
```

<a id="sym-506115"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::ParseVersionInfoFromJson

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 77 · function

```
void UE::MetaHuman::Private::FMetaHumanVersionServiceClient::ParseVersionInfoFromJson(const FJsonValue * Data)
```

AST · строки 77–92

```
79 Вызывает VersionMapping.Reset()
80 Перебор — for (const TSharedPtr<FJsonValue>& VersionInfoEntry : Data->AsArray())
82   Объявляет — FString UEVersion = VersionInfoEntry->AsObject()->GetStringField(TEXT("ueVersion"));
83   Объявляет — const TArray<TSharedPtr<FJsonValue>>& MHCVersions = VersionInfoEntry->AsObject()->GetArrayField(TEXT("all"));
84   Перебор — for (const TSharedPtr<FJsonValue>& Version : MHCVersions)
89     Вызывает VersionMapping.Add(FMetaHumanVersion{Version->AsString()}, UEVersion)
```

<a id="sym-506116"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::ParseReleaseNotesFromJson

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 94 · function

```
void UE::MetaHuman::Private::FMetaHumanVersionServiceClient::ParseReleaseNotesFromJson(const FJsonValue * Data)
```

AST · строки 94–108

```
96 Вызывает ReleaseNotes.Reset()
97 Перебор — for (const TTuple<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& ReleaseNoteEntry : Data->AsObject()->Values)
99   Объявляет — const FString MHCVersion(ReleaseNoteEntry.Key);
100   Объявляет — const TSharedPtr<FJsonObject>& ReleaseNote = ReleaseNoteEntry.Value->AsObject();
101   Вызывает ReleaseNotes.Add(MakeShared<FReleaseNoteData>(FReleaseNoteData{ FText::FromString(ReleaseNote->GetStringField(TEXT("title"))), FMetaHumanVersion(MHCVersion), FText::FromString(ReleaseNote->GetStringField(TEXT("description"))), FText::FromString(ReleaseNote->GetStringField(TEXT("details"))), }))
```

<a id="sym-506117"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::InitiateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 111 · function

```
FHttpRequestPtr UE::MetaHuman::Private::FMetaHumanVersionServiceClient::InitiateRequest(const FString & RequestUrl,const FString & RequestName,const TFunction<void (const FJsonValue *)> & OnComplete) const
```

AST · строки 111–142

```
113 Объявляет — FHttpRequestPtr HttpRequest = FHttpModule::Get().CreateRequest();
114 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda( [this, OnComplete, RequestName](FHttpRequestPtr Unused, FHttpResponsePtr HttpResponse, bool bSucceeded) { if (!bSucceeded || !HttpResponse.IsValid()) { UE_LOGF(LogMetaHumanVersionService, Warning, "%ls: No response", *RequestName); return; } FString ResponseStr = HttpResponse->GetContentAsString(); TSharedPtr<FJsonValue> Data; if (!EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()) || !FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(ResponseStr), Data)) { UE_LOGF(LogMetaHumanVersionService, Warning, "%ls", *FString::Format(TEXT("{0}: Invalid response. code={1} response={2}"), {RequestName, HttpResponse->GetResponseCode(), ResponseStr})); return; } OnComplete(Data.Get()); })
136 Вызывает HttpRequest->SetURL(RequestUrl)
137 Вызывает HttpRequest->SetVerb(TEXT("GET"))
139 Вызывает HttpRequest->SetTimeout(10)
140 Вызывает HttpRequest->ProcessRequest()
141 Возвращает HttpRequest
```

<a id="sym-506118"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::InitiateRequest::__anonf2dd7ba00302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 116 · function

```
UE::MetaHuman::Private::FMetaHumanVersionServiceClient::InitiateRequest::__anonf2dd7ba00302(FHttpRequestPtr Unused, FHttpResponsePtr HttpResponse, bool bSucceeded)
```

Лямбда AST · строки 116–132

```
115 Захват лямбды — [this, OnComplete, RequestName]
117 Если (!bSucceeded || !HttpResponse.IsValid())
119   Вызывает UE_LOGF(LogMetaHumanVersionService, Warning, "%ls: No response", *RequestName)
120   Завершает вызов без значения
123 Объявляет — FString ResponseStr = HttpResponse->GetContentAsString();
124 Объявляет — TSharedPtr<FJsonValue> Data;
125 Если (!EHttpResponseCodes::IsOk(HttpResponse->GetResponseCode()) || !FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(ResponseStr), Data))
127   Вызывает UE_LOGF(LogMetaHumanVersionService, Warning, "%ls", *FString::Format(TEXT("{0}: Invalid response. code={1} response={2}"), {RequestName, HttpResponse->GetResponseCode(), ResponseStr}))
128   Завершает вызов без значения
131 Вызывает OnComplete(Data.Get())
```

<a id="sym-506119"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::AwaitRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 145 · function

```
void UE::MetaHuman::Private::FMetaHumanVersionServiceClient::AwaitRequest(FHttpRequestPtr & Request)
```

AST · строки 145–155

```
148 Цикл с условием — while (Request.IsValid() && !IsFinished(Request->GetStatus()))
150   Вызывает FPlatformProcess::Sleep(0.1f)
151   Вызывает FHttpModule::Get().GetHttpManager().Tick(0.1f)
154 Вызывает TerminateRequest(Request)
```

<a id="sym-506120"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::TerminateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 158 · function

```
void UE::MetaHuman::Private::FMetaHumanVersionServiceClient::TerminateRequest(FHttpRequestPtr & Request)
```

AST · строки 158–169

```
160 Если (Request.IsValid())
162   Вызывает Request->OnProcessRequestComplete().Unbind()
163   Если (!IsFinished(Request->GetStatus()))
165     Вызывает Request->CancelRequest()
167   Вызывает Request.Reset()
```

<a id="sym-506121"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::FetchDataFromVersionService

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 203 · function

```
void UE::MetaHuman::Private::FMetaHumanVersionServiceClient::FetchDataFromVersionService(const FString & VersionServiceUrl)
```

AST · строки 203–220

```
206 Вызывает TerminateRequest(VersionInfoRequest)
207 Вызывает TerminateRequest(ReleaseNotesRequest)
210 Записывает в VersionInfoRequest значение InitiateRequest(FString::Format(TEXT("{0}/api/v1/versions"), {VersionServiceUrl}), TEXT("Fetch Version Info"), [this](const FJsonValue* Data) { ParseVersionInfoFromJson(Data); })
215 Записывает в ReleaseNotesRequest значение InitiateRequest(FString::Format(TEXT("{0}/api/v1/release-notes"), {VersionServiceUrl}), TEXT("Fetch Release Notes"), [this](const FJsonValue* Data) { ParseReleaseNotesFromJson(Data); })
```

<a id="sym-506122"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::FetchDataFromVersionService::__anonf2dd7ba00402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 211 · function

```
UE::MetaHuman::Private::FMetaHumanVersionServiceClient::FetchDataFromVersionService::__anonf2dd7ba00402(const FJsonValue* Data)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this]
212 Вызывает ParseVersionInfoFromJson(Data)
```

<a id="sym-506123"></a>

## UE::MetaHuman::Private::FMetaHumanVersionServiceClient::FetchDataFromVersionService::__anonf2dd7ba00502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 216 · function

```
UE::MetaHuman::Private::FMetaHumanVersionServiceClient::FetchDataFromVersionService::__anonf2dd7ba00502(const FJsonValue* Data)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [this]
217 Вызывает ParseReleaseNotesFromJson(Data)
```

<a id="sym-506124"></a>

## UE::MetaHuman::UEVersionFromMhVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 230 · function

```
const FString & UE::MetaHuman::UEVersionFromMhVersion(const FMetaHumanVersion & Version)
```

Границы Ctags · строки 230–233

```
232 Возвращает Private::FMetaHumanVersionServiceClient::Get()->UEVersionFromMhVersion(Version)
```

<a id="sym-506125"></a>

## UE::MetaHuman::GetReleaseNotesForVersionUpgrade

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 235 · function

```
TArray<TSharedRef<FReleaseNoteData>> UE::MetaHuman::GetReleaseNotesForVersionUpgrade(const FMetaHumanVersion & FromVersion,const FMetaHumanVersion & ToVersion)
```

AST · строки 235–238

```
237 Возвращает Private::FMetaHumanVersionServiceClient::Get()->GetReleaseNotesForVersionUpgrade(FromVersion, ToVersion)
```

<a id="sym-506126"></a>

## UE::MetaHuman::SetServiceUrl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 240 · function

```
void UE::MetaHuman::SetServiceUrl(const FString & ServiceUrl)
```

AST · строки 240–243

```
242 Вызывает Private::FMetaHumanVersionServiceClient::Get()->OverrideServiceUrl(ServiceUrl)
```

<a id="sym-506127"></a>

## UE::MetaHuman::Init

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.cpp, строка 245 · function

```
void UE::MetaHuman::Init()
```

Передаёт управление Private::FMetaHumanVersionServiceClient::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает Private::FMetaHumanVersionServiceClient::Get()
```

<a id="sym-506128"></a>

## UE::MetaHuman::UEVersionFromMhVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.h, строка 20 · prototype

```
const FString & UE::MetaHuman::UEVersionFromMhVersion(const FMetaHumanVersion & Version)
```

[Разбор связанной реализации](symbols-0507.md#sym-506124)

Комментарий исходника

```
Given a MHC release, give the UE version it relates to as a simple FString i.e. 1.2.0 => "5.0"
```

<a id="sym-506129"></a>

## UE::MetaHuman::GetReleaseNotesForVersionUpgrade

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.h, строка 23 · prototype

```
TArray<TSharedRef<FReleaseNoteData>> UE::MetaHuman::GetReleaseNotesForVersionUpgrade(const FMetaHumanVersion & FromVersion,const FMetaHumanVersion & ToVersion)
```

[Разбор связанной реализации](symbols-0507.md#sym-506125)

Комментарий исходника

```
Returns all ReleaseNotes
```

<a id="sym-506130"></a>

## UE::MetaHuman::SetServiceUrl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.h, строка 26 · prototype

```
void UE::MetaHuman::SetServiceUrl(const FString & ServiceUrl)
```

[Разбор связанной реализации](symbols-0507.md#sym-506126)

Комментарий исходника

```
Override the URL to use to connect to the version service.
```

<a id="sym-506131"></a>

## UE::MetaHuman::Init

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/MetaHumanVersionService.h, строка 29 · prototype

```
void UE::MetaHuman::Init()
```

[Разбор связанной реализации](symbols-0507.md#sym-506127)

Комментарий исходника

```
Starts asynchronous retrieval of cloud data
```

<a id="sym-506132"></a>

## UE::MetaHuman::Private::GetFilename

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 42 · function

```
FString UE::MetaHuman::Private::GetFilename(const FString & PackageName)
```

AST · строки 42–47

```
44 Объявляет — FString Filename;
45 Вызывает FPackageName::TryConvertLongPackageNameToFilename(PackageName, Filename, FPackageName::GetAssetPackageExtension())
46 Возвращает Filename
```

<a id="sym-506133"></a>

## UE::MetaHuman::Private::WriteToArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 49 · function

```
FMetaHumanArchiveEntry UE::MetaHuman::Private::WriteToArchive(const FString & Filename,const FString & RootPackagePath,FZipArchiveWriter & ArchiveWriter,FString Version,FString ArchiveSubFolder)
```

AST · строки 49–57

```
51 Объявляет — TArray<uint8> Data;
52 Вызывает FFileHelper::LoadFileToArray(Data, *Filename)
53 Объявляет — FString RelativeFilename = Filename;
54 Вызывает FPaths::MakePathRelativeTo(RelativeFilename, *RootPackagePath)
55 Вызывает ArchiveWriter.AddFile(ArchiveSubFolder / RelativeFilename, Data, FDateTime::Now())
56 Возвращает {RelativeFilename, Version}
```

<a id="sym-506134"></a>

## UE::MetaHuman::Private::WriteUAssetToArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 59 · function

```
void UE::MetaHuman::Private::WriteUAssetToArchive(const FString & Package,const FString & RootPackagePath,FZipArchiveWriter & ArchiveWriter,FMetaHumanArchiveContents & Contents,FString ArchiveSubFolder)
```

AST · строки 59–80

```
61 Объявляет — FString Version = TEXT("0.0");
62 Объявляет — FString MainAssetName = FPaths::GetPath(Package) / FString::Format(TEXT("{0}.{0}"), {FPaths::GetBaseFilename(Package)});
63 Если (const UObject* Asset = LoadObject<UObject>(nullptr, *MainAssetName))
65   Если (const TMap<FName, FString>* Metadata = FMetaData::GetMapForObject(Asset))
67     Если (const FString* VersionMetaData = Metadata->Find(TEXT("MHAssetVersion")))
69       Записывает в Version значение *VersionMetaData
74 Объявляет — FString PackageFilename = GetFilename(Package);
76 Если (IFileManager::Get().FileExists(*PackageFilename))
78   Вызывает Contents.Files.Add(WriteToArchive(PackageFilename, RootPackagePath, ArchiveWriter, Version, ArchiveSubFolder))
```

<a id="sym-506135"></a>

## UE::MetaHuman::Private::WriteUAssetToArchiveAt

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 83 · function

```
void UE::MetaHuman::Private::WriteUAssetToArchiveAt(const FString & Package,const FString & ArchiveRelativePath,FZipArchiveWriter & ArchiveWriter,FMetaHumanArchiveContents & Contents,const FString & ArchiveSubFolder)
```

AST · строки 83–106

```
85 Объявляет — FString Version = TEXT("0.0");
86 Объявляет — FString MainAssetName = FPaths::GetPath(Package) / FString::Format(TEXT("{0}.{0}"), {FPaths::GetBaseFilename(Package)});
87 Если (const UObject* Asset = LoadObject<UObject>(nullptr, *MainAssetName))
89   Если (const TMap<FName, FString>* Metadata = FMetaData::GetMapForObject(Asset))
91     Если (const FString* VersionMetaData = Metadata->Find(TEXT("MHAssetVersion")))
93       Записывает в Version значение *VersionMetaData
98 Объявляет — FString PackageFilename = GetFilename(Package);
99 Если (IFileManager::Get().FileExists(*PackageFilename))
101   Объявляет — TArray<uint8> Data;
102   Вызывает FFileHelper::LoadFileToArray(Data, *PackageFilename)
103   Вызывает ArchiveWriter.AddFile(ArchiveSubFolder / ArchiveRelativePath, Data, FDateTime::Now())
104   Вызывает Contents.Files.Add({ArchiveRelativePath, Version})
```

<a id="sym-506136"></a>

## UE::MetaHuman::Private::AddJsonToArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 109 · function

```
void UE::MetaHuman::Private::AddJsonToArchive(const T & StructReference,FString Filename,FZipArchiveWriter & ArchiveWriter)
```

AST · строки 109–133

```
111 Объявляет — FString JsonString;
112 Объявляет — FJsonObjectConverter::CustomExportCallback EmbedVerificationReport = FJsonObjectConverter::CustomExportCallback::CreateLambda([](FProperty* Property, const void* Value) -> TSharedPtr<FJsonValue> { if (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property)) { if (ObjectProperty->GetName() == TEXT("VerificationReport")) { if (const UMetaHumanAssetReport* Report = Cast<UMetaHumanAssetReport>(ObjectProperty->GetObjectPropertyValue(Value))) { TSharedRef<FJsonObject> Out = MakeShared<FJsonObject>(); FJsonObjectConverter::UStructToJsonObject(UMetaHumanAssetReport::StaticClass(), Report, Out); return MakeShared<FJsonValueObject>(Out); } } } // Returning nullptr will fall-through to default serialisation handling return nullptr; });
129 Вызывает FJsonObjectConverter::UStructToJsonObjectString(StructReference, JsonString, 0, 0, 0, &EmbedVerificationReport)
130 Объявляет — TStringConversion<TStringConvert<TCHAR, char>> Convert = StringCast<ANSICHAR>(*JsonString);
131 Объявляет — const TConstArrayView<uint8> JsonView(reinterpret_cast<const uint8*>(Convert.Get()), Convert.Length());
132 Вызывает ArchiveWriter.AddFile(Filename, JsonView, FDateTime::Now())
```

<a id="sym-506137"></a>

## UE::MetaHuman::Private::AddJsonToArchive::__anon9e2c21660102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 113 · function

```
TSharedPtr<FJsonValue> UE::MetaHuman::Private::AddJsonToArchive::__anon9e2c21660102(FProperty* Property, const void* Value)
```

Лямбда AST · строки 113–128

```
112 Захват лямбды — []
114 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
116   Если (ObjectProperty->GetName() == TEXT("VerificationReport"))
118     Если (const UMetaHumanAssetReport* Report = Cast<UMetaHumanAssetReport>(ObjectProperty->GetObjectPropertyValue(Value)))
120       Объявляет — TSharedRef<FJsonObject> Out = MakeShared<FJsonObject>();
121       Вызывает FJsonObjectConverter::UStructToJsonObject(UMetaHumanAssetReport::StaticClass(), Report, Out)
122       Возвращает MakeShared<FJsonValueObject>(Out)
127 Возвращает nullptr
```

<a id="sym-506138"></a>

## UE::MetaHuman::Private::AddCompatibilityDetails

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 135 · function

```
void UE::MetaHuman::Private::AddCompatibilityDetails(const FAssetData & AssetData,FMetaHumanAssetDescription & Asset)
```

AST · строки 135–164

```
137 Если (const UClass* AssetClass = AssetData.GetClass())
139   Если (AssetClass->IsChildOf<UTexture>())
141     Если (UTexture* Texture = Cast<UTexture>(AssetData.GetSoftObjectPath().TryLoad()))
144       Если (Texture->VirtualTextureStreaming && !AssetData.GetObjectPathString().Contains(TEXT("/Common/Lookdev_UHM/Common/Textures/Placeholders/")))
147         Обновляет Asset.Details.NumVirtualTextures операцией += с 1
151   Иначе
151     Если (AssetClass->IsChildOf<UMaterial>())
153       Если (UMaterial* Material = Cast<UMaterial>(AssetData.GetSoftObjectPath().TryLoad()))
155         Объявляет — const UMaterialEditorOnlyData* EditorOnlyData = Material->GetEditorOnlyData();
156         Если (EditorOnlyData && EditorOnlyData->FrontMaterial.IsConnected())
159           Обновляет Asset.Details.NumSubstrateMaterials операцией += с 1
```

<a id="sym-506139"></a>

## UE::MetaHuman::Private::AddGroomDetails

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 166 · function

```
void UE::MetaHuman::Private::AddGroomDetails(FMetaHumanAssetDescription & Asset)
```

AST · строки 166–239

```
168 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
169 Перебор — for (const FName& Package : Asset.DependentPackages)
171   Объявляет — TArray<FAssetData> PackagedAssets;
172   Вызывает AssetRegistry.GetAssetsByPackageName(Package, PackagedAssets)
173   Перебор — for (const FAssetData& AssetData : PackagedAssets)
175     Вызывает AddCompatibilityDetails(AssetData, Asset)
176     Если (const UClass* AssetClass = AssetData.GetClass())
178       Если (AssetClass->IsChildOf<UGroomBindingAsset>())
180         Если (UGroomBindingAsset* GroomBindingAsset = Cast<UGroomBindingAsset>(AssetData.GetSoftObjectPath().TryLoad()))
182           Если (UGroomAsset* GroomAsset = GroomBindingAsset->GetGroom())
184             Обновляет Asset.Details.NumUniqueGrooms операцией += с 1
185             Обновляет Asset.Details.StrandsCount операцией += с GroomAsset->GetHairDescription().GetNumStrands()
186             Обновляет Asset.Details.StrandsPointCount операцией += с GroomAsset->GetHairDescription().GetNumVertices()
188             Записывает в Asset.Details.bPhysics значение GroomAsset->GetHairGroupsPhysics().Num() != 0
189             Записывает в Asset.Details.bHasLods значение GroomAsset->GetLODCount() != 1
191             Перебор — for (const FHairGroupsCardsSourceDescription& Cards : GroomAsset->GetHairGroupsCards())
193               Если (Cards.ImportedMesh)
195                 Обновляет Asset.Details.CardMeshCount операцией += с 1
196                 Если (Cards.ImportedMesh->GetNumLODs())
198                   Обновляет Asset.Details.CardMeshVertices операцией += с Cards.ImportedMesh->GetNumVertices(0)
200                 Перебор — for (const TObjectPtr<UTexture2D>& Texture : Cards.Textures.Textures)
202                   Если (Texture)
204                     Записывает в Asset.Details.CardMeshTextureResolution.X значение TMathUtil<int32>::Max(Asset.Details.CardMeshTextureResolution.X, Texture->GetSizeX())
205                     Записывает в Asset.Details.CardMeshTextureResolution.Y значение TMathUtil<int32>::Max(Asset.Details.CardMeshTextureResolution.Y, Texture->GetSizeY())
210             Перебор — for (const FHairGroupsMeshesSourceDescription& Meshes : GroomAsset->GetHairGroupsMeshes())
212               Если (Meshes.ImportedMesh)
214                 Обновляет Asset.Details.VolumeMeshCount операцией += с 1
215                 Если (Meshes.ImportedMesh->GetNumLODs())
217                   Обновляет Asset.Details.VolumeMeshVertices операцией += с Meshes.ImportedMesh->GetNumVertices(0)
219                 Перебор — for (const TObjectPtr<UTexture2D>& Texture : Meshes.Textures.Textures)
221                   Если (Texture)
223                     Записывает в Asset.Details.VolumeMeshTextureResolution.X значение TMathUtil<int32>::Max(Asset.Details.VolumeMeshTextureResolution.X, Texture->GetSizeX())
224                     Записывает в Asset.Details.VolumeMeshTextureResolution.Y значение TMathUtil<int32>::Max(Asset.Details.VolumeMeshTextureResolution.Y, Texture->GetSizeY())
232       Иначе
232         Если (AssetClass->IsChildOf<UMaterial>())
234           Обновляет Asset.Details.NumMaterials операцией += с 1
```

<a id="sym-506140"></a>

## UE::MetaHuman::Private::AddClothingDetails

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 241 · function

```
void UE::MetaHuman::Private::AddClothingDetails(FMetaHumanAssetDescription & Asset)
```

AST · строки 241–273

```
243 Обновляет Asset.Details.NumUniqueClothingItems операцией += с 1
245 Объявляет — FClothingAssetDetails ClothingDetails = FMetaHumanCharacterVerification::Get().GetDetailsForClothingAsset(Asset.AssetData.GetAsset());
246 Записывает в Asset.Details.bResizesWithBlendableBodies значение ClothingDetails.bResizesWithBlendableBodies
247 Записывает в Asset.Details.bHasClothingMask значение ClothingDetails.bHasClothingMask
249 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
250 Перебор — for (const FName& Package : Asset.DependentPackages)
252   Объявляет — TArray<FAssetData> PackagedAssets;
253   Вызывает AssetRegistry.GetAssetsByPackageName(Package, PackagedAssets)
254   Перебор — for (const FAssetData& AssetData : PackagedAssets)
256     Вызывает AddCompatibilityDetails(AssetData, Asset)
257     Если (const UClass* AssetClass = AssetData.GetClass())
259       Если (AssetClass->IsChildOf<USkeletalMesh>())
261         Если (USkeletalMesh* SkelMeshAsset = Cast<USkeletalMesh>(AssetData.GetSoftObjectPath().TryLoad()))
263           Записывает в Asset.Details.IncludedLods значение SkelMeshAsset->GetLODNum()
264           Если (Asset.Details.IncludedLods)
266             Записывает в Asset.Details.Lod0VertCount значение SkelMeshAsset->GetMeshDescription(0)->Vertices().Num()
```

<a id="sym-506141"></a>

## UE::MetaHuman::Private::AddCharacterDetails

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 275 · function

```
void UE::MetaHuman::Private::AddCharacterDetails(FMetaHumanAssetDescription & Asset)
```

AST · строки 275–335

```
277 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
278 Перебор — for (const FName& Package : Asset.DependentPackages)
280   Объявляет — TArray<FAssetData> PackagedAssets;
281   Вызывает AssetRegistry.GetAssetsByPackageName(Package, PackagedAssets)
282   Перебор — for (const FAssetData& AssetData : PackagedAssets)
284     Вызывает AddCompatibilityDetails(AssetData, Asset)
285     Если (const UClass* AssetClass = AssetData.GetClass())
287       Если (AssetClass->IsChildOf<UGroomBindingAsset>())
289         Записывает в Asset.Details.bContainsGrooms значение true
291       Иначе
291         Если (AssetClass->IsChildOf<USkeletalMesh>())
293           Если (!AssetData.GetFullName().EndsWith("_FaceMesh") && !AssetData.GetFullName().EndsWith("_body"))
295             Записывает в Asset.Details.bContainsClothing значение true
298         Иначе
298           Если (FMetaHumanCharacterVerification::Get().IsOutfitAsset(AssetData.GetAsset()))
300             Записывает в Asset.Details.bContainsClothing значение true
302       Если (AssetClass->IsChildOf<UBlueprint>())
304         Объявляет — static const FName MetaHumanAssetQualityLevelKey = TEXT("MHExportQuality");
305         Если (const UObject* BluePrint = AssetData.GetSoftObjectPath().TryLoad())
307           Если (const TMap<FName, FString>* Metadata = FMetaData::GetMapForObject(BluePrint))
309             Если (const FString* AssetQualityMetaData = Metadata->Find(MetaHumanAssetQualityLevelKey))
311               Объявляет — const int64 ParsedValue = StaticEnum<EMetaHumanQualityLevel>()->GetValueByName(FName(*AssetQualityMetaData));
312               Если (ParsedValue != INDEX_NONE)
314                 Вызывает Asset.Details.PlatformsIncluded.Add(static_cast<EMetaHumanQualityLevel>(ParsedValue))
325 Записывает в Asset.Details.bIsEditableCharacter значение FMetaHumanCharacterVerification::Get().IsCharacterAsset(Asset.AssetData.GetAsset())
327 Если (Asset.Details.PlatformsIncluded.IsEmpty() && !Asset.Details.bIsEditableCharacter)
330   Вызывает Asset.Details.PlatformsIncluded.Add(EMetaHumanQualityLevel::Cinematic)
334 Записывает в Asset.Details.NumUniqueCharacters значение 1
```

<a id="sym-506142"></a>

## UE::MetaHuman::Private::IsSkeletonCompatible

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 337 · function

```
bool UE::MetaHuman::Private::IsSkeletonCompatible(const USkeleton * ToTest,const TMap<FName,FName> & TestHierarchy)
```

AST · строки 337–381

```
339 Объявляет — FReferenceSkeleton ReferenceSkeleton = ToTest->GetReferenceSkeleton();
340 Объявляет — int FoundMHBones = 0;
341 Цикл — for (int BoneIndex = 1; BoneIndex < ReferenceSkeleton.GetNum(); BoneIndex++)
343   Объявляет — FName BoneName = ReferenceSkeleton.GetBoneName(BoneIndex);
347   Если (TestHierarchy.Contains(BoneName))
349     Обновляет FoundMHBones операцией += с 1
350     Объявляет — bool FoundParent = false;
351     Объявляет — FName ExpectedParent = TestHierarchy[ReferenceSkeleton.GetBoneName(BoneIndex)];
352     Объявляет — int ParentIndex = BoneIndex;
353     Тело цикла — do
355       Если (ParentIndex == 0)
358         Возвращает false
360       Записывает в ParentIndex значение ReferenceSkeleton.GetParentIndex(ParentIndex)
361       Объявляет — FName ParentBone = ReferenceSkeleton.GetBoneName(ParentIndex);
362       Если (ExpectedParent == ParentBone)
364         Записывает в FoundParent значение true
366       Иначе
366         Если (TestHierarchy.Contains(ParentBone))
369           Возвращает false
353     Условие продолжения — (!FoundParent)
379 Объявляет — static constexpr int RequiredMHBoneMatches = 4;
380 Возвращает FoundMHBones > RequiredMHBoneMatches
```

<a id="sym-506143"></a>

## FMetaHumanAssetDescription::FMetaHumanAssetDescription

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 384 · function

```
FMetaHumanAssetDescription::FMetaHumanAssetDescription(const FAssetData & InAssetData,EMetaHumanAssetType InAssetType,const FName & DisplayName)
```

AST · строки 384–390

```
384 Инициализирует — : Name(DisplayName.IsNone() ? InAssetData.AssetName : DisplayName), AssetData(InAssetData), AssetType(InAssetType)
389 Вызывает UMetaHumanAssetManager::UpdateAssetDependencies(*this)
```

<a id="sym-506144"></a>

## UMetaHumanAssetManager::CreateArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 392 · function

```
bool UMetaHumanAssetManager::CreateArchive(const TArray<FMetaHumanAssetDescription> & Assets,const FString & ArchivePath)
```

AST · строки 392–504

```
394 Объявляет — using namespace UE::MetaHuman;
397 Объявляет — IFileHandle* ArchiveFile = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*ArchivePath);
398 Если (!ArchiveFile)
400   Возвращает false
404 Объявляет — FZipArchiveWriter ArchiveWriter(ArchiveFile);
406 Объявляет — bool bMultiAssetArchive = Assets.Num() > 1;
407 Объявляет — bool bFirstAsset = true;
408 Объявляет — FMetaHumanMultiArchiveDescription ArchiveDescription;
410 Перебор — for (const FMetaHumanAssetDescription& Asset : Assets)
412   Объявляет — FMetaHumanArchiveContents Contents;
413   Объявляет — FString ArchiveSubFolder = bMultiAssetArchive ? Asset.Name.ToString() : TEXT("");
414   Вызывает ArchiveDescription.ContainedArchives.Add(ArchiveSubFolder)
415   Объявляет — const FString RootPackage = Asset.AssetData.PackageName.ToString();
416   Объявляет — FString RootPackagePath = Private::GetFilename(RootPackage);
418   Если (Asset.AssetType == EMetaHumanAssetType::CharacterAssembly)
421     Записывает в RootPackagePath значение FPaths::GetPath(RootPackagePath)
424   Объявляет — FString RootPackageFolder = FPaths::GetPath(RootPackagePath);
427   Объявляет — FString RootPackageName = Asset.AssetData.PackagePath.ToString();
428   Если (Asset.AssetType == EMetaHumanAssetType::CharacterAssembly)
430     Записывает в RootPackageName значение FPaths::GetPath(RootPackageName)
434   Объявляет — FMetaHumanAssetDescription MutableAsset = Asset;
436   Перебор — for (const FName& Dependency : Asset.DependentPackages)
438     Объявляет — const FString DependencyStr = Dependency.ToString();
439     Если (FPaths::IsUnderDirectory(DependencyStr, RootPackageName))
442       Вызывает Private::WriteUAssetToArchive(DependencyStr, RootPackagePath, ArchiveWriter, Contents, ArchiveSubFolder)
444     Иначе
448       Объявляет — FString ExternalRelativePath = DependencyStr;
449       Вызывает ExternalRelativePath.RemoveFromStart(TEXT("/Game/"))
450       Объявляет — const FString ArchiveRelativePath = Asset.Name.ToString() / ExternalRelativePath + FPackageName::GetAssetPackageExtension();
452       Вызывает Private::WriteUAssetToArchiveAt(DependencyStr, ArchiveRelativePath, ArchiveWriter, Contents, ArchiveSubFolder)
457       Объявляет — const FString ArchiveRelativePackage = Asset.Name.ToString() / ExternalRelativePath;
458       Вызывает MutableAsset.PackageRedirects.Add(ArchiveRelativePackage, DependencyStr)
463   Если (Asset.AssetType == EMetaHumanAssetType::CharacterAssembly)
465     Объявляет — const FString VersionFile = RootPackageFolder / Asset.Name.ToString() / TEXT("VersionInfo.txt");
466     Если (IFileManager::Get().FileExists(*VersionFile))
468       Вызывает Contents.Files.Add(Private::WriteToArchive(VersionFile, RootPackagePath, ArchiveWriter, TEXT("0.0"), ArchiveSubFolder))
470     Объявляет — const FString DnaFile = RootPackageFolder / Asset.Name.ToString() / TEXT("SourceAssets") / Asset.Name.ToString() + TEXT(".dna");
471     Если (IFileManager::Get().FileExists(*DnaFile))
473       Вызывает Contents.Files.Add(Private::WriteToArchive(DnaFile, RootPackagePath, ArchiveWriter, TEXT("0.0"), ArchiveSubFolder))
475     Объявляет — const FString CommonVersionFile = RootPackageFolder / TEXT("Common") / TEXT("VersionInfo.txt");
476     Если (IFileManager::Get().FileExists(*CommonVersionFile))
478       Вызывает Contents.Files.Add(Private::WriteToArchive(CommonVersionFile, RootPackagePath, ArchiveWriter, TEXT("0.0"), ArchiveSubFolder))
481   Вызывает Private::AddJsonToArchive(MutableAsset, ArchiveSubFolder / TEXT("Manifest.json"), ArchiveWriter)
482   Вызывает Private::AddJsonToArchive(Contents, ArchiveSubFolder / TEXT("FileList.json"), ArchiveWriter)
483   Если (bMultiAssetArchive && bFirstAsset)
485     Вызывает Private::AddJsonToArchive(MutableAsset, TEXT("Manifest.json"), ArchiveWriter)
488   Если (bFirstAsset)
490     Вызывает AnalyticsEvent(TEXT("ArchiveCreated"), { {TEXT("AssetType"), UEnum::GetDisplayValueAsText(Asset.AssetType).ToString()}, {TEXT("NumAssets"), Assets.Num()} })
495   Записывает в bFirstAsset значение false
498 Если (bMultiAssetArchive)
500   Вызывает Private::AddJsonToArchive(ArchiveDescription, TEXT("ArchiveContents.json"), ArchiveWriter)
503 Возвращает true
```

<a id="sym-506145"></a>

## UMetaHumanAssetManager::UpdateAssetDependencies

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 506 · function

```
FMetaHumanAssetDescription & UMetaHumanAssetManager::UpdateAssetDependencies(FMetaHumanAssetDescription & Asset)
```

Границы Ctags · строки 506–560

```
508 Объявляет — using namespace UE::MetaHuman::DependencyWalker;
511 Вызывает Asset.DependentPackages.Reset()
515 Объявляет — TArray<FName> Seeds;
516 Вызывает Seeds.Add(Asset.AssetData.PackageName)
517 Вызывает Asset.DependentPackages.Add(Asset.AssetData.PackageName)
520 Если (Asset.AssetType == EMetaHumanAssetType::OutfitClothing || Asset.AssetType == EMetaHumanAssetType::SkeletalClothing || Asset.AssetType == EMetaHumanAssetType::Groom)
522   Объявляет — const FName WardrobeItem = GetWardrobeItemPackage(Asset.AssetData.PackageName);
523   Если (!WardrobeItem.IsNone())
525     Вызывает Seeds.Add(WardrobeItem)
526     Вызывает Asset.DependentPackages.Add(WardrobeItem)
530 Объявляет — FString RootPath = Asset.AssetData.PackagePath.ToString();
531 Если (Asset.AssetType == EMetaHumanAssetType::CharacterAssembly)
534   Записывает в RootPath значение FPaths::GetPath(RootPath)
536 Иначе
539   Записывает в RootPath значение TEXT("/Game")
542 Вызывает WalkDependencies(Seeds, [&Asset, &RootPath](const FName& /*Source*/, const FName& Dependency) -> EVisitResult { // Skip excluded sub-asset roots and their entire dependency subtrees. if (Asset.ExcludedSubAssetRoots.Contains(Dependency)) { return EVisitResult::Skip; } // Exclude dependencies outside the allowed root. For CharacterAssembly this is // the parent folder (to include Common/); for other types it is /Game/. if (!FPaths::IsUnderDirectory(Dependency.ToString(), RootPath)) { return EVisitResult::Skip; } Asset.DependentPackages.Add(Dependency); return EVisitResult::Follow; })
559 Возвращает Asset
```

<a id="sym-506146"></a>

## UMetaHumanAssetManager::UpdateAssetDependencies::__anon9e2c21660202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 543 · function

```
EVisitResult UMetaHumanAssetManager::UpdateAssetDependencies::__anon9e2c21660202(const FName& , const FName& Dependency)
```

Лямбда AST · строки 543–557

```
542 Захват лямбды — [&Asset, &RootPath]
545 Если (Asset.ExcludedSubAssetRoots.Contains(Dependency))
547   Возвращает EVisitResult::Skip
551 Если (!FPaths::IsUnderDirectory(Dependency.ToString(), RootPath))
553   Возвращает EVisitResult::Skip
555 Вызывает Asset.DependentPackages.Add(Dependency)
556 Возвращает EVisitResult::Follow
```

<a id="sym-506147"></a>

## UMetaHumanAssetManager::UpdateAssetDetails

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 562 · function

```
FMetaHumanAssetDescription & UMetaHumanAssetManager::UpdateAssetDetails(FMetaHumanAssetDescription & Asset)
```

Границы Ctags · строки 562–595

```
564 Объявляет — using namespace UE::MetaHuman::Private;
567 Записывает в Asset.TotalSize значение 0
569 Перебор — for (const FName& Package : Asset.DependentPackages)
571   Объявляет — FString FileName = FPackageName::LongPackageNameToFilename(Package.ToString(), FPackageName::GetAssetPackageExtension());
572   Обновляет Asset.TotalSize операцией += с IFileManager::Get().FileSize(*FileName)
576 Записывает в Asset.Details значение {}
577 Если (Asset.AssetType == EMetaHumanAssetType::Groom)
579   Вызывает AddGroomDetails(Asset)
582 Если (Asset.AssetType == EMetaHumanAssetType::SkeletalClothing || Asset.AssetType == EMetaHumanAssetType::OutfitClothing)
584   Вызывает AddClothingDetails(Asset)
587 Если (Asset.AssetType == EMetaHumanAssetType::CharacterAssembly || Asset.AssetType == EMetaHumanAssetType::Character)
589   Вызывает AddCharacterDetails(Asset)
592 Записывает в Asset.Details.EngineVersion значение FEngineVersion::Current().ToString(EVersionComponent::Minor)
594 Возвращает Asset
```

<a id="sym-506148"></a>

## UMetaHumanAssetManager::GetPackagingFolderForAssetType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 597 · function

```
FString UMetaHumanAssetManager::GetPackagingFolderForAssetType(const EMetaHumanAssetType AssetType)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает FString()
```

<a id="sym-506149"></a>

## UMetaHumanAssetManager::GetMainAssetClassPathForAssetType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 602 · function

```
FTopLevelAssetPath UMetaHumanAssetManager::GetMainAssetClassPathForAssetType(const EMetaHumanAssetType AssetType)
```

AST · строки 602–623

```
604 Если (AssetType == EMetaHumanAssetType::Groom)
606   Возвращает UGroomBindingAsset::StaticClass()->GetClassPathName()
608 Если (AssetType == EMetaHumanAssetType::SkeletalClothing)
610   Возвращает USkeletalMesh::StaticClass()->GetClassPathName()
612 Если (AssetType == EMetaHumanAssetType::OutfitClothing)
615   Возвращает FTopLevelAssetPath(FName("/Script/ChaosOutfitAssetEngine"), FName("ChaosOutfitAsset"))
617 Если (AssetType == EMetaHumanAssetType::Character)
620   Возвращает FTopLevelAssetPath(FName("/Script/MetaHumanCharacter"), FName("MetaHumanCharacter"))
622 Возвращает UBlueprint::StaticClass()->GetClassPathName()
```

<a id="sym-506150"></a>

## UMetaHumanAssetManager::GetWardrobeItemPackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 625 · function

```
FName UMetaHumanAssetManager::GetWardrobeItemPackage(FName MainAssetPackage)
```

AST · строки 625–642

```
627 Объявляет — using namespace UE::MetaHuman::Private;
629 Объявляет — FString RootPackageFolder = FPaths::GetPath(GetFilename(MainAssetPackage.ToString()));
630 Объявляет — TArray<FString> WardrobeItemFiles;
631 Вызывает IFileManager::Get().FindFiles(WardrobeItemFiles, *RootPackageFolder, TEXT("WI_*.*"))
632 Если (WardrobeItemFiles.Num())
634   Объявляет — FString WardrobeItemPackageName;
636   Если (FPackageName::TryConvertFilenameToLongPackageName(RootPackageFolder / WardrobeItemFiles[0], WardrobeItemPackageName))
638     Возвращает FName(WardrobeItemPackageName)
641 Возвращает FName()
```

<a id="sym-506151"></a>

## UMetaHumanAssetManager::FindAssetsForPackaging

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 644 · function

```
TArray<FMetaHumanAssetDescription> UMetaHumanAssetManager::FindAssetsForPackaging(EMetaHumanAssetType AssetType)
```

AST · строки 644–699

```
646 Объявляет — using namespace UE::MetaHuman;
648 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
649 Объявляет — TArray<FMetaHumanAssetDescription> FoundAssets;
651 Если (AssetType == EMetaHumanAssetType::CharacterAssembly)
655   Объявляет — FARFilter Filter;
656   Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
657   Вызывает Filter.PackagePaths.Add(FName(TEXT("/Game")))
658   Записывает в Filter.bRecursivePaths значение true
660   Объявляет — TArray<FAssetData> AllBlueprints;
661   Вызывает AssetRegistry.GetAssets(Filter, AllBlueprints)
662   Перебор — for (const FAssetData& AssetData : AllBlueprints)
664     Объявляет — const FString AssetName = AssetData.AssetName.ToString();
665     Если (!AssetName.StartsWith(TEXT("BP_")))
667       Переходит к следующей итерации — continue;
671     Объявляет — const FString CharacterName = AssetName.Mid(3);
672     Объявляет — const FString FolderName = FPaths::GetBaseFilename(AssetData.PackagePath.ToString());
673     Объявляет — const FString RootPath = FPaths::GetPath(AssetData.PackagePath.ToString());
674     Если (FolderName != CharacterName || !AssetRegistry.PathExists(RootPath / TEXT("Common")))
676       Переходит к следующей итерации — continue;
679     Вызывает FoundAssets.Emplace(AssetData, EMetaHumanAssetType::CharacterAssembly, FName(CharacterName))
682 Иначе
685   Объявляет — FARFilter Filter;
686   Вызывает Filter.ClassPaths.Add(GetMainAssetClassPathForAssetType(AssetType))
687   Вызывает Filter.PackagePaths.Add(FName(TEXT("/Game")))
688   Записывает в Filter.bRecursivePaths значение true
690   Объявляет — TArray<FAssetData> PotentialAssets;
691   Вызывает AssetRegistry.GetAssets(Filter, PotentialAssets)
692   Перебор — for (const FAssetData& AssetData : PotentialAssets)
694     Вызывает FoundAssets.Emplace(AssetData, AssetType)
698 Возвращает FoundAssets
```

<a id="sym-506152"></a>

## UMetaHumanAssetManager::IsAssetOfType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 701 · function

```
bool UMetaHumanAssetManager::IsAssetOfType(const FName & RootPackage,EMetaHumanAssetType AssetType)
```

AST · строки 701–712

```
704 Объявляет — TArray<FAssetData> PackageAssets;
705 Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(RootPackage, PackageAssets)
706 Если (PackageAssets.IsEmpty() || PackageAssets[0].AssetClassPath != GetMainAssetClassPathForAssetType(AssetType))
708   Возвращает false
711 Возвращает true
```

<a id="sym-506153"></a>

## UMetaHumanAssetManager::IsMetaHumanBodyCompatibleSkeleton

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 714 · function

```
bool UMetaHumanAssetManager::IsMetaHumanBodyCompatibleSkeleton(const USkeleton * ToTest)
```

AST · строки 714–718

```
716 Объявляет — using namespace UE::MetaHuman;
717 Возвращает Private::IsSkeletonCompatible(ToTest, MetaHumanBodyHierarchy)
```

<a id="sym-506154"></a>

## UMetaHumanAssetManager::IsMetaHumanFaceCompatibleSkeleton

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 720 · function

```
bool UMetaHumanAssetManager::IsMetaHumanFaceCompatibleSkeleton(const USkeleton * ToTest)
```

AST · строки 720–724

```
722 Объявляет — using namespace UE::MetaHuman;
723 Возвращает Private::IsSkeletonCompatible(ToTest, MetaHumanFacialHierarchy)
```

<a id="sym-506155"></a>

## UMetaHumanAssetManager::ImportArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 726 · function

```
TFuture<bool> UMetaHumanAssetManager::ImportArchive(const FString & ArchivePath,const FMetaHumanImportOptions & ImportOptions,UMetaHumanAssetReport * Report)
```

AST · строки 726–772

```
728 Объявляет — using namespace UE::MetaHuman;
731 Объявляет — IFileHandle* ArchiveFile = FPlatformFileManager::Get().GetPlatformFile().OpenRead(*ArchivePath);
732 Объявляет — TSharedPtr<FZipArchiveReader> ZipReader = MakeShared<FZipArchiveReader>(ArchiveFile);
733 Объявляет — TArray<uint8> FileContents;
734 Вызывает ZipReader->TryReadFile(TEXT("Manifest.json"), FileContents)
735 Объявляет — FString ReadData(FileContents.Num(), reinterpret_cast<ANSICHAR*>(FileContents.GetData()));
737 Вызывает Report->SetVerbose(ImportOptions.bVerbose)
739 Объявляет — FMetaHumanAssetDescription SourceDescription;
740 Вызывает FJsonObjectConverter::JsonObjectStringToUStruct(ReadData, &SourceDescription)
742 Если (SourceDescription.AssetType == EMetaHumanAssetType::CharacterAssembly)
744   Объявляет — FString SourcePath = FPaths::GetPath(FPaths::GetPath(SourceDescription.DependentPackages[0].ToString()));
745   Объявляет — FMetaHumanImportDescription ImportParams{ SourceDescription.Name.ToString(), TEXT("Common"), SourceDescription.Name.ToString(), "", false, SourcePath, FMetaHumanImportDescription::DefaultDestinationPath, {}, ImportOptions.bForceUpdate, false, ZipReader, Report, SourceDescription.PackageRedirects };
760   Возвращает FMetaHumanAssetUpdateHandler::Enqueue(ImportParams)
766 Объявляет — TPromise<bool> ImportResultPromise;
767 Объявляет — TFuture<bool> ImportResultFuture = ImportResultPromise.GetFuture();
768 Вызывает Report->AddError({LOCTEXT("UnsupportedImportOperation", "An attempt was made to import an unsupported archive type")})
769 Вызывает ImportResultPromise.SetValue(false)
771 Возвращает ImportResultFuture
```

<a id="sym-506156"></a>

## UMetaHumanAssetManager::FindExcludableSubAssets

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanAssetManager.cpp, строка 774 · function

```
TArray<FMetaHumanExcludableSubAsset> UMetaHumanAssetManager::FindExcludableSubAssets(const FMetaHumanAssetDescription & Asset)
```

AST · строки 774–833

```
776 Объявляет — TArray<FMetaHumanExcludableSubAsset> ExcludableSubAssets;
779 Если (Asset.AssetType != EMetaHumanAssetType::CharacterAssembly && Asset.AssetType != EMetaHumanAssetType::Character)
781   Возвращает ExcludableSubAssets
786 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
787 Перебор — for (const FName& Package : Asset.DependentPackages)
789   Объявляет — const FString PackageLeaf = FPackageName::GetShortName(Package);
790   Если (!PackageLeaf.StartsWith(TEXT("WI_")))
792     Переходит к следующей итерации — continue;
796   Объявляет — EMetaHumanAssetType SubAssetType = EMetaHumanAssetType::None;
797   Объявляет — FName DisplayName = Package;
798   Объявляет — TArray<FName> WIDeps;
799   Вызывает AssetRegistry.GetDependencies(Package, WIDeps)
800   Перебор — for (const FName& WIDep : WIDeps)
802     Объявляет — TArray<FAssetData> DepAssets;
803     Вызывает AssetRegistry.GetAssetsByPackageName(WIDep, DepAssets)
804     Перебор — for (const FAssetData& DepAsset : DepAssets)
806       Если (DepAsset.AssetClassPath == GetMainAssetClassPathForAssetType(EMetaHumanAssetType::Groom))
808         Записывает в SubAssetType значение EMetaHumanAssetType::Groom
809         Записывает в DisplayName значение DepAsset.AssetName
811       Иначе
811         Если (DepAsset.AssetClassPath == GetMainAssetClassPathForAssetType(EMetaHumanAssetType::SkeletalClothing))
813           Записывает в SubAssetType значение EMetaHumanAssetType::SkeletalClothing
814           Записывает в DisplayName значение DepAsset.AssetName
816         Иначе
816           Если (DepAsset.AssetClassPath == GetMainAssetClassPathForAssetType(EMetaHumanAssetType::OutfitClothing))
818             Записывает в SubAssetType значение EMetaHumanAssetType::OutfitClothing
819             Записывает в DisplayName значение DepAsset.AssetName
824   Объявляет — FMetaHumanExcludableSubAsset SubAsset;
825   Записывает в SubAsset.Name значение DisplayName
826   Записывает в SubAsset.AssetType значение SubAssetType
827   Записывает в SubAsset.RootPackage значение Package
828   Записывает в SubAsset.bIncluded значение !Asset.ExcludedSubAssetRoots.Contains(Package)
829   Вызывает ExcludableSubAssets.Add(MoveTemp(SubAsset))
832 Возвращает ExcludableSubAssets
```

<a id="sym-506157"></a>

## UE::MetaHuman::DependencyWalker::WalkDependencies

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanDependencyWalker.cpp, строка 10 · function

```
void UE::MetaHuman::DependencyWalker::WalkDependencies(TArrayView<const FName> Seeds,FVisitorFn Visitor)
```

AST · строки 10–48

```
12 Объявляет — TSet<FName> Seen;
13 Вызывает Seen.Reserve(Seeds.Num())
15 Объявляет — TQueue<FName> ToProcess;
16 Перебор — for (const FName& Seed : Seeds)
18   Объявляет — bool bAlreadySeen = false;
19   Вызывает Seen.Add(Seed, &bAlreadySeen)
20   Если (!bAlreadySeen)
22     Вызывает ToProcess.Enqueue(Seed)
26 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
27 Объявляет — FName Source;
28 Цикл с условием — while (ToProcess.Dequeue(Source))
30   Объявляет — TArray<FName> Dependencies;
31   Вызывает AssetRegistry.GetDependencies(Source, Dependencies)
32   Перебор — for (const FName& Dependency : Dependencies)
34     Объявляет — bool bAlreadySeen = false;
35     Вызывает Seen.Add(Dependency, &bAlreadySeen)
36     Если (bAlreadySeen)
38       Переходит к следующей итерации — continue;
41     Объявляет — const EVisitResult Result = Visitor(Source, Dependency);
42     Если (Result == EVisitResult::Follow)
44       Вызывает ToProcess.Enqueue(Dependency)
```

<a id="sym-506158"></a>

## UE::MetaHuman::DependencyWalker::WalkDependencies

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanDependencyWalker.h, строка 28 · prototype

```
void UE::MetaHuman::DependencyWalker::WalkDependencies(TArrayView<const FName> Seeds,FVisitorFn Visitor)
```

[Разбор связанной реализации](symbols-0507.md#sym-506157)

Комментарий исходника

```
BFS over package dependencies via IAssetRegistry::GetDependencies starting from
Seeds. Each newly-discovered dep is passed once to Visitor; already-seen deps
are not revisited and the visitor cannot "undo" a previous Follow.
```

<a id="sym-506159"></a>

## UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 22 · function

```
UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion(const FString & VersionString)
```

AST · строки 22–33

```
24 Объявляет — TArray<FString> ParsedVersionString;
25 Объявляет — const int32 NumSections = VersionString.ParseIntoArray(ParsedVersionString, TEXT("."));
26 Вызывает verify(NumSections == 3)
27 Если (NumSections == 3)
29   Записывает в Major значение FCString::Atoi(*ParsedVersionString[0])
30   Записывает в Minor значение FCString::Atoi(*ParsedVersionString[1])
31   Записывает в Revision значение FCString::Atoi(*ParsedVersionString[2])
```

<a id="sym-506160"></a>

## UE::MetaHuman::FInstalledMetaHuman::FInstalledMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 35 · function

```
UE::MetaHuman::FInstalledMetaHuman::FInstalledMetaHuman(const FString & InName,const FString & InCharacterFilePath,const FString & InCommonFilePath)
```

AST · строки 35–42

```
36 Инициализирует — : Name(InName) , CharacterFilePath(InCharacterFilePath) , CommonFilePath(InCommonFilePath) , CharacterAssetPath(FPackageName::FilenameToLongPackageName(InCharacterFilePath)) , CommonAssetPath(FPackageName::FilenameToLongPackageName(InCommonFilePath))
41 Пустое тело функции.
```

<a id="sym-506161"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetRootAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 44 · function

```
FString UE::MetaHuman::FInstalledMetaHuman::GetRootAsset() const
```

AST · строки 44–47

```
46 Возвращает CharacterAssetPath / FString::Format(TEXT("BP_{0}.BP_{0}"), {Name})
```

<a id="sym-506162"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetRootPackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 49 · function

```
FName UE::MetaHuman::FInstalledMetaHuman::GetRootPackage() const
```

AST · строки 49–52

```
51 Возвращает FName(CharacterAssetPath / FString::Format(TEXT("BP_{0}"), {Name}))
```

<a id="sym-506163"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetQualityLevel

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 54 · function

```
EMetaHumanQualityLevel UE::MetaHuman::FInstalledMetaHuman::GetQualityLevel() const
```

AST · строки 54–79

```
56 Объявляет — static const FName MetaHumanAssetQualityLevelKey = TEXT("MHExportQuality");
57 Если (const UObject* Asset = LoadObject<UObject>(nullptr, *GetRootAsset()))
59   Если (const TMap<FName, FString>* Metadata = FMetaData::GetMapForObject(Asset))
61     Если (const FString* AssetQualityMetaData = Metadata->Find(MetaHumanAssetQualityLevelKey))
63       Если (*AssetQualityMetaData == TEXT("Cinematic"))
65         Возвращает EMetaHumanQualityLevel::Cinematic
67       Если (*AssetQualityMetaData == TEXT("High"))
69         Возвращает EMetaHumanQualityLevel::High
71       Если (*AssetQualityMetaData == TEXT("Medium"))
73         Возвращает EMetaHumanQualityLevel::Medium
78 Возвращает EMetaHumanQualityLevel::Low
```

<a id="sym-506164"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetInstalledMetaHumans

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 81 · function

```
TArray<FInstalledMetaHuman> UE::MetaHuman::FInstalledMetaHuman::GetInstalledMetaHumans(const FString & CharactersFolder,const FString & CommonAssetsFolder)
```

AST · строки 81–98

```
83 Объявляет — TArray<FInstalledMetaHuman> FoundMetaHumans;
84 Объявляет — const FString ProjectMetaHumanPath = CharactersFolder / TEXT("*");
85 Объявляет — TArray<FString> DirectoryList;
86 Вызывает IFileManager::Get().FindFiles(DirectoryList, *ProjectMetaHumanPath, false, true)
88 Перебор — for (const FString& Directory : DirectoryList)
90   Объявляет — const FString CharacterName = FPaths::GetCleanFilename(Directory);
91   Объявляет — FInstalledMetaHuman FoundMetaHuman(CharacterName, CharactersFolder / CharacterName, CommonAssetsFolder);
92   Если (UEditorAssetLibrary::DoesAssetExist(FPackageName::ObjectPathToPackageName(FoundMetaHuman.GetRootAsset())))
94     Вызывает FoundMetaHumans.Emplace(std::move(FoundMetaHuman))
97 Возвращает FoundMetaHumans
```

<a id="sym-506165"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 100 · function

```
FMetaHumanVersion UE::MetaHuman::FInstalledMetaHuman::GetVersion() const
```

AST · строки 100–104

```
102 Объявляет — const FString VersionFilePath = CharacterFilePath / TEXT("VersionInfo.txt");
103 Возвращает FMetaHumanVersion::ReadFromFile(VersionFilePath)
```

<a id="sym-506166"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetCommonAssetPath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 106 · function

```
FString UE::MetaHuman::FInstalledMetaHuman::GetCommonAssetPath() const
```

AST · строки 106–109

```
108 Возвращает CommonAssetPath
```

<a id="sym-506167"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::EnableAutomation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 112 · function

```
void UE::MetaHuman::FMetaHumanProjectUtilities::EnableAutomation(IMetaHumanImportAutomationHandler * Handler)
```

Границы Ctags · строки 112–115

```
114 Вызывает FMetaHumanImport::Get()->SetAutomationHandler(Handler)
```

<a id="sym-506168"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::SetBulkImportHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 117 · function

```
void UE::MetaHuman::FMetaHumanProjectUtilities::SetBulkImportHandler(IMetaHumanBulkImportHandler * Handler)
```

Границы Ctags · строки 117–120

```
119 Вызывает FMetaHumanImport::Get()->SetBulkImportHandler(Handler)
```

<a id="sym-506169"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::ImportMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 122 · function

```
void UE::MetaHuman::FMetaHumanProjectUtilities::ImportMetaHuman(const FMetaHumanImportDescription & ImportDescription)
```

Границы Ctags · строки 122–125

```
124 Вызывает FMetaHumanImport::Get()->ImportMetaHuman(ImportDescription)
```

<a id="sym-506170"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::OverrideVersionServiceUrl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 127 · function

```
void UE::MetaHuman::FMetaHumanProjectUtilities::OverrideVersionServiceUrl(const FString & BaseUrl)
```

Передаёт управление SetServiceUrl с аргументами BaseUrl. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 127–130

```
129 Вызывает SetServiceUrl(BaseUrl)
```

<a id="sym-506171"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::GetInstalledMetaHumans

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 132 · function

```
TArray<FInstalledMetaHuman> UE::MetaHuman::FMetaHumanProjectUtilities::GetInstalledMetaHumans()
```

Границы Ctags · строки 132–166

```
134 Объявляет — TArray<FInstalledMetaHuman> InstalledMetaHumans;
136 Объявляет — const UMetaHumanSDKSettings* MetaHumanSDKSettings = GetDefault<UMetaHumanSDKSettings>();
137 Вызывает check(MetaHumanSDKSettings)
141 Объявляет — FString CommonInstallPath;
142 Если (FPackageName::TryConvertLongPackageNameToFilename(FMetaHumanImportDescription::DefaultDestinationPath / TEXT("Common"), CommonInstallPath))
145   Записывает в CommonInstallPath значение FPaths::ConvertRelativePathToFull(CommonInstallPath)
147   Объявляет — FString CinematicMetaHumansInstallPath;
148   Если (FPackageName::TryConvertLongPackageNameToFilename(MetaHumanSDKSettings->CinematicImportPath.Path, CinematicMetaHumansInstallPath))
150     Записывает в CinematicMetaHumansInstallPath значение FPaths::ConvertRelativePathToFull(CinematicMetaHumansInstallPath)
151     Обновляет InstalledMetaHumans операцией += с FInstalledMetaHuman::GetInstalledMetaHumans(CinematicMetaHumansInstallPath, CommonInstallPath)
154   Если (MetaHumanSDKSettings->CinematicImportPath.Path != MetaHumanSDKSettings->OptimizedImportPath.Path)
156     Объявляет — FString OptimizedMetaHumanInstallPath;
157     Если (FPackageName::TryConvertLongPackageNameToFilename(MetaHumanSDKSettings->OptimizedImportPath.Path, OptimizedMetaHumanInstallPath))
159       Записывает в OptimizedMetaHumanInstallPath значение FPaths::ConvertRelativePathToFull(OptimizedMetaHumanInstallPath)
160       Обновляет InstalledMetaHumans операцией += с FInstalledMetaHuman::GetInstalledMetaHumans(OptimizedMetaHumanInstallPath, CommonInstallPath)
165 Возвращает InstalledMetaHumans
```

<a id="sym-506172"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::CopyVersionMetadata

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/ProjectUtilities/MetaHumanProjectUtilities.cpp, строка 168 · function

```
void UE::MetaHuman::FMetaHumanProjectUtilities::CopyVersionMetadata(TNotNull<UObject * > InSourceObject,TNotNull<UObject * > InDestObject)
```

AST · строки 168–193

```
170 Объявляет — TNotNull<UPackage*> DestPackage = InDestObject->GetOutermost();
171 Объявляет — FMetaData& DestMetadata = DestPackage->GetMetaData();
174 Объявляет — TMap<FName, FString>* SourceMap = FMetaData::GetMapForObject(InSourceObject);
175 Если (!SourceMap)
177   Завершает вызов без значения
180 Объявляет — const FName VersionTag("MHAssetVersion");
181 Объявляет — FString* Version = SourceMap->Find(VersionTag);
182 Если (Version != nullptr)
184   Вызывает DestMetadata.SetValue(InDestObject, VersionTag, **Version)
187 Объявляет — const FName AlwaysUpdateTag("MHAlwaysUpdateOnImport");
188 Объявляет — FString* AlwaysUpdate = SourceMap->Find(AlwaysUpdateTag);
189 Если (AlwaysUpdate != nullptr)
191   Вызывает DestMetadata.SetValue(InDestObject, AlwaysUpdateTag, **AlwaysUpdate)
```

<a id="sym-506173"></a>

## FMetaHumanImportDummyTest::RunTest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanImportTest.cpp, строка 8 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetaHumanImportDummyTest,"MetaHuman.ProjectUtilities.UnitTests.DummyImportTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMetaHumanImportDummyTest::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 8–11

```
10 Возвращает true
```

<a id="sym-506174"></a>

## UE::MetaHuman::Test::CheckSourceMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanTypesEditorTests.cpp, строка 22 · function

```
void UE::MetaHuman::Test::CheckSourceMetaHuman(FSourceMetaHuman Source,const FString CharacterName,const FMetaHumanVersion Version,bool bIsUefn,EMetaHumanQualityLevel QualityLevel,const FString SourceAssetsPath)
```

AST · строки 22–48

```
24 Если (Source.GetName() != CharacterName)
26   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Name wrong seen:{seen} expected:{expected}", Source.GetName(), CharacterName)
29 Если (Source.IsUEFN() != bIsUefn)
31   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "UEFN status wrong seen:{seen} expected:{expected}", Source.IsUEFN(), bIsUefn)
34 Если (Source.GetQualityLevel() != QualityLevel)
36   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "QualityLevel wrong seen:{seen} expected:{expected}", int(Source.GetQualityLevel()), int(QualityLevel))
39 Если (Source.GetSourceAssetsPath() != SourceAssetsPath)
41   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "SourceAssetsPath wrong seen:{seen} expected:{expected}", Source.GetSourceAssetsPath(), SourceAssetsPath)
44 Если (Source.GetVersion() != Version)
46   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Version wrong seen:{seen} expected:{expected}", Source.GetVersion().AsString(), Version.AsString())
```

<a id="sym-506175"></a>

## UE::MetaHuman::Test::GenerateAndLoadSourceMetaHumanFromFiles

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanTypesEditorTests.cpp, строка 50 · function

```
void UE::MetaHuman::Test::GenerateAndLoadSourceMetaHumanFromFiles(FString Root,bool bIsUefn,EMetaHumanQualityLevel QualityLevel)
```

AST · строки 50–70

```
53 Объявляет — const FString CharacterName = TEXT("Danielle");
54 Объявляет — const FMetaHumanVersion Version(1, 2, 3);
57 Объявляет — const FString CharacterRoot = Root / TEXT("MetaHumans") / CharacterName;
58 Объявляет — const FString CommonRoot = Root / TEXT("MetaHumans/Common");
59 Объявляет — const FString SourceAssetsPath = FPaths::ConvertRelativePathToFull(CharacterRoot / TEXT("SourceAssets"));
62 Объявляет — FString VersionFile = TEXT("{ \"MetaHumanVersion\": \""+ Version.AsString() +"\" }");
63 Вызывает FFileHelper::SaveStringToFile(VersionFile, *(CharacterRoot / TEXT("VersionInfo.txt")))
66 Объявляет — FSourceMetaHuman FilesSource(CharacterRoot, CommonRoot, CharacterName);
69 Вызывает CheckSourceMetaHuman(FilesSource, CharacterName, Version, bIsUefn, QualityLevel, SourceAssetsPath)
```

<a id="sym-506176"></a>

## UE::MetaHuman::Test::GenerateAndLoadSourceMetaHumanFromArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanTypesEditorTests.cpp, строка 72 · function

```
void UE::MetaHuman::Test::GenerateAndLoadSourceMetaHumanFromArchive(FString Root,bool bIsUefn,EMetaHumanQualityLevel QualityLevel)
```

AST · строки 72–112

```
74 Объявляет — FString TestArchiveFilename = Root / TEXT("TestArchive.mhpkg");
77 Объявляет — const FString CharacterName = TEXT("Danielle");
78 Объявляет — const FMetaHumanVersion Version(1, 2, 3);
81 Объявляет — const FString SourceAssetsPath = CharacterName / TEXT("SourceAssets");
84 Вызывает FPlatformFileManager::Get().GetPlatformFile().CreateDirectoryTree(*Root)
85 Объявляет — IFileHandle* ArchiveFile = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*TestArchiveFilename);
86 Объявляет — FZipArchiveWriter ArchiveWriter(ArchiveFile);
88 Объявляет — FString VersionFile = TEXT("{ \"MetaHumanVersion\": \""+ Version.AsString() +"\" }");
89 Объявляет — TStringConversion<TStringConvert<TCHAR, char>> VersionConvert = StringCast<ANSICHAR>(*VersionFile);
90 Объявляет — const TConstArrayView<uint8> VersionData(reinterpret_cast<const uint8*>(VersionConvert.Get()), VersionConvert.Length());
91 Вызывает ArchiveWriter.AddFile(CharacterName / TEXT("VersionInfo.txt"), VersionData, FDateTime::Now())
93 Объявляет — FMetaHumanAssetDescription Asset;
94 Записывает в Asset.Name значение FName(CharacterName)
95 Вызывает Asset.Details.PlatformsIncluded.Add(QualityLevel)
96 Объявляет — FString JsonString;
97 Вызывает FJsonObjectConverter::UStructToJsonObjectString(Asset, JsonString)
98 Объявляет — TStringConversion<TStringConvert<TCHAR, char>> ManifestConvert = StringCast<ANSICHAR>(*JsonString);
99 Объявляет — const TConstArrayView<uint8> ManifestData(reinterpret_cast<const uint8*>(ManifestConvert.Get()), ManifestConvert.Length());
100 Вызывает ArchiveWriter.AddFile(TEXT("Manifest.json"), ManifestData, FDateTime::Now())
104 Объявляет — IFileHandle* ArchiveFile = FPlatformFileManager::Get().GetPlatformFile().OpenRead(*TestArchiveFilename);
105 Объявляет — FZipArchiveReader ArchiveReader(ArchiveFile);
108 Объявляет — FSourceMetaHuman ArchiveSource(&ArchiveReader);
111 Вызывает CheckSourceMetaHuman(ArchiveSource, CharacterName, Version, bIsUefn, QualityLevel, SourceAssetsPath)
```

<a id="sym-506177"></a>

## FLoadSourceMetaHumanFromFiles::RunTest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanTypesEditorTests.cpp, строка 118 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLoadSourceMetaHumanFromFiles,"MetaHumanSDK.MetaHumanTypesEditor.FSourceMetaHuman.FromFiles",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadSourceMetaHumanFromFiles::RunTest(const FString & Parameters)
```

AST · строки 118–130

```
120 Объявляет — FString TestFilesRoot = FPaths::AutomationTransientDir() / TEXT("MetaHumanSDK");
121 Вызывает Test::GenerateAndLoadSourceMetaHumanFromFiles(TestFilesRoot / TEXT("UAssets/46fwZzIM/Tier0/asset_ue"), false, EMetaHumanQualityLevel::Cinematic)
122 Вызывает Test::GenerateAndLoadSourceMetaHumanFromFiles(TestFilesRoot / TEXT("UAssets/af97ZzIm/Tier1/asset_ue"), false, EMetaHumanQualityLevel::High)
123 Вызывает Test::GenerateAndLoadSourceMetaHumanFromFiles(TestFilesRoot / TEXT("UAssets/f6ypZTTE/Tier2/asset_ue"), false, EMetaHumanQualityLevel::Medium)
124 Вызывает Test::GenerateAndLoadSourceMetaHumanFromFiles(TestFilesRoot / TEXT("UAssets/46fwZzIM/Tier3/asset_ue"), false, EMetaHumanQualityLevel::Low)
125 Вызывает Test::GenerateAndLoadSourceMetaHumanFromFiles(TestFilesRoot / TEXT("UEFNAssets/af97ZzIm/Tier0/asset_uefn"), true, EMetaHumanQualityLevel::High)
126 Вызывает Test::GenerateAndLoadSourceMetaHumanFromFiles(TestFilesRoot / TEXT("UEFNAssets/f6ypZTTE/Tier2/asset_uefn"), true, EMetaHumanQualityLevel::Medium)
127 Вызывает Test::GenerateAndLoadSourceMetaHumanFromFiles(TestFilesRoot / TEXT("UEFNAssets/46fwZzIM/Tier3/asset_uefn"), true, EMetaHumanQualityLevel::Low)
129 Возвращает true
```

<a id="sym-506178"></a>

## FLoadSourceMetaHumanFromArchive::RunTest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanTypesEditorTests.cpp, строка 135 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLoadSourceMetaHumanFromArchive,"MetaHumanSDK.MetaHumanTypesEditor.FSourceMetaHuman.FromArchive",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FLoadSourceMetaHumanFromArchive::RunTest(const FString & Parameters)
```

AST · строки 135–148

```
137 Объявляет — FString TestFilesRoot = FPaths::AutomationTransientDir() / TEXT("MetaHumanSDK");
138 Вызывает Test::GenerateAndLoadSourceMetaHumanFromArchive(TestFilesRoot, false, EMetaHumanQualityLevel::Cinematic)
139 Вызывает Test::GenerateAndLoadSourceMetaHumanFromArchive(TestFilesRoot, false, EMetaHumanQualityLevel::High)
140 Вызывает Test::GenerateAndLoadSourceMetaHumanFromArchive(TestFilesRoot, false, EMetaHumanQualityLevel::Medium)
141 Вызывает Test::GenerateAndLoadSourceMetaHumanFromArchive(TestFilesRoot, false, EMetaHumanQualityLevel::Low)
147 Возвращает true
```

<a id="sym-506179"></a>

## operator ==

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 67 · function

```
bool operator ==(const FIniStringValue & Value1,const FIniStringValue & Value2)
```

AST · строки 67–73

```
69 Возвращает Value1.Section == Value2.Section && Value1.Key == Value2.Key && Value1.Value == Value2.Value && Value1.Filename == Value2.Filename
```

<a id="sym-506180"></a>

## UE::MetaHuman::TestUtils::GetGamePath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 79 · function

```
const FString UE::MetaHuman::TestUtils::GetGamePath()
```

Возвращает результат TEXT с аргументами "/Game". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("/Game")
```

<a id="sym-506181"></a>

## UE::MetaHuman::TestUtils::GetMetaHumansPath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 84 · function

```
const FString UE::MetaHuman::TestUtils::GetMetaHumansPath()
```

AST · строки 84–87

```
86 Возвращает GetGamePath() / "MetaHumans"
```

<a id="sym-506182"></a>

## UE::MetaHuman::TestUtils::GetMetaHumanCommonPath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 89 · function

```
FString UE::MetaHuman::TestUtils::GetMetaHumanCommonPath()
```

AST · строки 89–92

```
91 Возвращает GetMetaHumansPath() / TEXT("Common")
```

<a id="sym-506183"></a>

## UE::MetaHuman::TestUtils::GetMetaHumanContentDir

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 94 · function

```
FString UE::MetaHuman::TestUtils::GetMetaHumanContentDir()
```

AST · строки 94–97

```
96 Возвращает FPaths::ProjectContentDir() / TEXT("MetaHumans")
```

<a id="sym-506184"></a>

## UE::MetaHuman::TestUtils::GetMHAssetVersionFileName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 99 · function

```
FString UE::MetaHuman::TestUtils::GetMHAssetVersionFileName()
```

Возвращает результат TEXT с аргументами "MHAssetVersions.txt". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает TEXT("MHAssetVersions.txt")
```

<a id="sym-506185"></a>

## UE::MetaHuman::TestUtils::GetMHAssetVersionFilePath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 104 · function

```
FString UE::MetaHuman::TestUtils::GetMHAssetVersionFilePath()
```

AST · строки 104–107

```
106 Возвращает GetMetaHumanContentDir() / GetMHAssetVersionFileName()
```

<a id="sym-506186"></a>

## UE::MetaHuman::TestUtils::GetExportManifestFileName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 109 · function

```
FString UE::MetaHuman::TestUtils::GetExportManifestFileName()
```

Возвращает результат TEXT с аргументами "ExportManifest.txt". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает TEXT("ExportManifest.txt")
```

<a id="sym-506187"></a>

## UE::MetaHuman::TestUtils::GetExportManifestFilePath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 114 · function

```
FString UE::MetaHuman::TestUtils::GetExportManifestFilePath()
```

AST · строки 114–117

```
116 Возвращает FPaths::ProjectContentDir() / GetExportManifestFileName()
```

<a id="sym-506188"></a>

## UE::MetaHuman::TestUtils::ParseTestName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 119 · function

```
bool UE::MetaHuman::TestUtils::ParseTestName(const FString & InTestName,FString & OutBaseTestName,FString & OutMetaHumanName)
```

AST · строки 119–130

```
121 Объявляет — int32 LastDotIndex = INDEX_NONE;
122 Если (InTestName.FindLastChar(TEXT('.'), LastDotIndex))
124   Записывает в OutBaseTestName значение InTestName.Left(LastDotIndex)
125   Записывает в OutMetaHumanName значение InTestName.RightChop(LastDotIndex + 1)
126   Возвращает true
129 Возвращает false
```

<a id="sym-506189"></a>

## UE::MetaHuman::TestUtils::ReadJsonFromFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 132 · function

```
TSharedPtr<FJsonObject> UE::MetaHuman::TestUtils::ReadJsonFromFile(const FString & InFilePath)
```

AST · строки 132–147

```
134 Объявляет — FString FileContents;
135 Если (FFileHelper::LoadFileToString(FileContents, *InFilePath))
137   Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(FileContents);
139   Объявляет — TSharedPtr<FJsonObject> RootObject;
140   Если (FJsonSerializer::Deserialize(JsonReader, RootObject))
142     Возвращает RootObject
146 Возвращает nullptr
```

<a id="sym-506190"></a>

## UE::MetaHuman::TestUtils::GetExportAssetKindValues

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 149 · function

```
const TSet<FString> & UE::MetaHuman::TestUtils::GetExportAssetKindValues()
```

Границы Ctags · строки 149–158

```
151 Объявляет — static TSet<FString> ExportAssetKindValues = { TEXT("UE"), TEXT("UEFN"), TEXT("Source") };
157 Возвращает ExportAssetKindValues
```

<a id="sym-506191"></a>

## UE::MetaHuman::TestUtils::GetExportQualityLevels

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 160 · function

```
const TSet<FString> & UE::MetaHuman::TestUtils::GetExportQualityLevels()
```

Границы Ctags · строки 160–170

```
162 Объявляет — static TSet<FString> QualityLevelValues = { TEXT("Cinematic"), TEXT("High"), TEXT("Medium"), TEXT("Low") };
169 Возвращает QualityLevelValues
```

<a id="sym-506192"></a>

## UE::MetaHuman::TestUtils::GetMetaHumanBlueprintPackageName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 172 · function

```
FString UE::MetaHuman::TestUtils::GetMetaHumanBlueprintPackageName(const FString & InMetaHumanName)
```

AST · строки 172–175

```
174 Возвращает GetMetaHumansPath() / InMetaHumanName / TEXT("BP_") + InMetaHumanName
```

<a id="sym-506193"></a>

## UE::MetaHuman::TestUtils::GetAssetByPackageName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 178 · function

```
T * UE::MetaHuman::TestUtils::GetAssetByPackageName(const FString & InPackageName)
```

AST · строки 178–189

```
180 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
181 Объявляет — TArray<FAssetData> AssetList;
182 Вызывает AssetRegistry.GetAssetsByPackageName(FName{*InPackageName}, AssetList)
183 Если (!AssetList.IsEmpty())
185   Возвращает Cast<T>(AssetList[0].GetAsset())
188 Возвращает nullptr
```

<a id="sym-506194"></a>

## UE::MetaHuman::TestUtils::GetComponentByName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 192 · function

```
T * UE::MetaHuman::TestUtils::GetComponentByName(AActor * InActor,FName InComponentName)
```

AST · строки 192–209

```
194 Если (InActor != nullptr)
196   Объявляет — TInlineComponentArray<T*> Components{InActor};
197   Объявляет — T** FoundComponent = Components.FindByPredicate([InComponentName](const T* Component) { return Component->GetFName() == InComponentName; });
202   Если (FoundComponent)
204     Возвращает *FoundComponent
208 Возвращает nullptr
```

<a id="sym-506195"></a>

## UE::MetaHuman::TestUtils::GetComponentByName::__anon42e094890102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 198 · function

```
UE::MetaHuman::TestUtils::GetComponentByName::__anon42e094890102(const T* Component)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [InComponentName]
199 Возвращает Component->GetFName() == InComponentName
```

<a id="sym-506196"></a>

## UE::MetaHuman::TestUtils::GetNumLODsForQuality

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 211 · function

```
int32 UE::MetaHuman::TestUtils::GetNumLODsForQuality(FStringView InQuality,FStringView InPartName)
```

AST · строки 211–239

```
213 Объявляет — const TSortedMap<FStringView, int32> FaceLODs = { {TEXTVIEW("Cinematic"), 8}, {TEXTVIEW("High"), 4}, {TEXTVIEW("Medium"), 3}, {TEXTVIEW("Low"), 2}, };
221 Объявляет — const TSortedMap<FStringView, int32> BodyLODs = { {TEXTVIEW("Cinematic"), 4}, {TEXTVIEW("High"), 4}, {TEXTVIEW("Medium"), 3}, {TEXTVIEW("Low"), 2}, };
229 Объявляет — static const TSortedMap<FStringView, TSortedMap<FStringView, int32>> LODsForQuality = { {TEXTVIEW("Face"), FaceLODs}, {TEXTVIEW("Body"), BodyLODs}, {TEXTVIEW("Torso"), BodyLODs}, {TEXTVIEW("Legs"), BodyLODs}, {TEXTVIEW("Feet"), BodyLODs} };
238 Возвращает LODsForQuality[InPartName][InQuality]
```

<a id="sym-506197"></a>

## UE::MetaHuman::TestUtils::GetTextureResolutionForQuality

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 241 · function

```
int32 UE::MetaHuman::TestUtils::GetTextureResolutionForQuality(FStringView InPartName,FStringView InQuality,FStringView InTextureName)
```

AST · строки 241–364

```
243 Объявляет — static const TSortedMap<FStringView, TSortedMap<FStringView, TSortedMap<FStringView, int32>>> TextureResolutions = { { TEXTVIEW("Body"), { { TEXTVIEW("High"), { {TEXTVIEW("BaseColor"), 1024}, {TEXTVIEW("Normal"), 1024}, {TEXTVIEW("Specular"), 1024} } }, { TEXTVIEW("Medium"), { {TEXTVIEW("BaseColor"), 1024}, {TEXTVIEW("Normal"), 1024}, {TEXTVIEW("Specular"), 1024} } }, { TEXTVIEW("Low"), { {TEXTVIEW("BaseColor"), 512}, {TEXTVIEW("Normal"), 512}, {TEXTVIEW("Specular"), 512} } } } }, { TEXTVIEW("Torso"), { { TEXTVIEW("High"), { {TEXTVIEW("BaseColor"), 2048}, {TEXTVIEW("Normal"), 2048}, {TEXTVIEW("Specular"), 1024} } }, { TEXTVIEW("Medium"), { {TEXTVIEW("BaseColor"), 1024}, {TEXTVIEW("Normal"), 1024}, {TEXTVIEW("Specular"), 1024} } }, { TEXTVIEW("Low"), { {TEXTVIEW("BaseColor"), 512}, {TEXTVIEW("Normal"), 512}, {TEXTVIEW("Specular"), 512} } } } }, { TEXTVIEW("Legs"), { { TEXTVIEW("High"), { {TEXTVIEW("BaseColor"), 1024}, {TEXTVIEW("Normal"), 2048}, {TEXTVIEW("Specular"), 1024} } }, { TEXTVIEW("Medium"), { {TEXTVIEW("BaseColor"), 1024}, {TEXTVIEW("Normal"), 1024}, {TEXTVIEW("Specular"), 1024} } }, { TEXTVIEW("Low"), { {TEXTVIEW("BaseColor"), 512}, {TEXTVIEW("Normal"), 512}, {TEXTVIEW("Specular"), 512} } } } }, { TEXTVIEW("Feet"), { { TEXTVIEW("High"), { {TEXTVIEW("BaseColor"), 512}, {TEXTVIEW("Normal"), 512}, {TEXTVIEW("Specular"), 512} } }, { TEXTVIEW("Medium"), { {TEXTVIEW("BaseColor"), 512}, {TEXTVIEW("Normal"), 512}, {TEXTVIEW("Specular"), 512} } }, { TEXTVIEW("Low"), { {TEXTVIEW("BaseColor"), 256}, {TEXTVIEW("Normal"), 256}, {TEXTVIEW("Specular"), 256} } } } } };
363 Возвращает TextureResolutions[InPartName][InQuality][InTextureName]
```

<a id="sym-506198"></a>

## UE::MetaHuman::TestUtils::IsUEExport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 366 · function

```
bool UE::MetaHuman::TestUtils::IsUEExport(const TArray<FString> & InExportAssetKind)
```

AST · строки 366–369

```
368 Возвращает InExportAssetKind.Contains(TEXT("UE"))
```

<a id="sym-506199"></a>

## UE::MetaHuman::TestUtils::IsUEFNExport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 371 · function

```
bool UE::MetaHuman::TestUtils::IsUEFNExport(const TArray<FString> & InExportAssetKind)
```

AST · строки 371–374

```
373 Возвращает InExportAssetKind.Contains(TEXT("UEFN"))
```

<a id="sym-506200"></a>

## UE::MetaHuman::TestUtils::IsOptimizedExport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 376 · function

```
bool UE::MetaHuman::TestUtils::IsOptimizedExport(FStringView InQuality)
```

AST · строки 376–379

```
378 Возвращает InQuality != TEXTVIEW("Cinematic")
```

<a id="sym-506201"></a>

## UE::MetaHuman::TestUtils::GetBodyMaterialName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 381 · function

```
FString UE::MetaHuman::TestUtils::GetBodyMaterialName(FStringView InQuality,FStringView InMetaHumanName)
```

AST · строки 381–386

```
383 Объявляет — FStringView MaterialNameBase = IsOptimizedExport(InQuality) ? TEXTVIEW("MI_BodySynthesized_Simplified") : TEXTVIEW("MI_BodySynthesized");
385 Возвращает FString{MaterialNameBase}
```

<a id="sym-506202"></a>

## UE::MetaHuman::TestUtils::GetLODSyncSettings

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 394 · function

```
const FLODSyncSettings & UE::MetaHuman::TestUtils::GetLODSyncSettings(FStringView InQuality)
```

Границы Ctags · строки 394–429

```
396 Объявляет — static const TSortedMap<FStringView, FLODSyncSettings> LODSyncSettings = { { TEXTVIEW("Cinematic"), FLODSyncSettings { .NumComponentsToSync = 11, .NumCustomLODMapping = 4 } }, { TEXTVIEW("High"), FLODSyncSettings { .NumComponentsToSync = 10, .NumCustomLODMapping = 5 } }, { TEXTVIEW("Medium"), FLODSyncSettings { .NumComponentsToSync = 9, .NumCustomLODMapping = 4 } }, { TEXTVIEW("Low"), FLODSyncSettings { .NumComponentsToSync = 8, .NumCustomLODMapping = 3 } } };
428 Возвращает LODSyncSettings[InQuality]
```

<a id="sym-506203"></a>

## UE::MetaHuman::TestUtils::GetFacePostProcessAnimBPSettings

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 442 · function

```
const FFacePostProcessAnimBPSettings & UE::MetaHuman::TestUtils::GetFacePostProcessAnimBPSettings(FStringView InQuality)
```

Границы Ctags · строки 442–497

```
444 Объявляет — static const TSortedMap<FStringView, FFacePostProcessAnimBPSettings> FacePostProcessAnimBPSettings = { { TEXTVIEW("Cinematic"), FFacePostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .RigLogicLODTheshold = INDEX_NONE, .bEnableNeckCorrectives = true, .NeckCorrectivesLODThreshold = INDEX_NONE, .bEnableNeckProceduralControlRig = true, .NeckProceduralControlRigLODThreshold = INDEX_NONE, .bEnableHeadMovementIK = false, } }, { TEXTVIEW("High"), FFacePostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .RigLogicLODTheshold = 2, .bEnableNeckCorrectives = true, .NeckCorrectivesLODThreshold = 0, .bEnableNeckProceduralControlRig = true, .NeckProceduralControlRigLODThreshold = 0, .bEnableHeadMovementIK = false, } }, { TEXTVIEW("Medium"), FFacePostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .RigLogicLODTheshold = 1, .bEnableNeckCorrectives = false, .NeckCorrectivesLODThreshold = INDEX_NONE, .bEnableNeckProceduralControlRig = false, .NeckProceduralControlRigLODThreshold = INDEX_NONE, .bEnableHeadMovementIK = false, } }, { TEXTVIEW("Low"), FFacePostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .RigLogicLODTheshold = 0, .bEnableNeckCorrectives = false, .NeckCorrectivesLODThreshold = INDEX_NONE, .bEnableNeckProceduralControlRig = false, .NeckProceduralControlRigLODThreshold = INDEX_NONE, .bEnableHeadMovementIK = false, } } };
496 Возвращает FacePostProcessAnimBPSettings[InQuality]
```

<a id="sym-506204"></a>

## UE::MetaHuman::TestUtils::GetBodyPostProcessAnimBPSettings

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 506 · function

```
const FBodyPostProcessAnimBPSettings UE::MetaHuman::TestUtils::GetBodyPostProcessAnimBPSettings(FStringView InQuality)
```

AST · строки 506–545

```
508 Объявляет — static const TSortedMap<FStringView, FBodyPostProcessAnimBPSettings> BodyPostProcessAnimBPSettings = { { TEXTVIEW("Cinematic"), FBodyPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableBodyCorrectives = true, .bEnableHeadMovementIK = true } }, { TEXTVIEW("High"), FBodyPostProcessAnimBPSettings { .LODThreshold = 0, .bEnableBodyCorrectives = true, .bEnableHeadMovementIK = true } }, { TEXTVIEW("Medium"), FBodyPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableBodyCorrectives = false, .bEnableHeadMovementIK = true } }, { TEXTVIEW("Low"), FBodyPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableBodyCorrectives = false, .bEnableHeadMovementIK = true } } };
544 Возвращает BodyPostProcessAnimBPSettings[InQuality]
```

<a id="sym-506205"></a>

## UE::MetaHuman::TestUtils::GetClothingPostProcessAnimBPSettings

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 563 · function

```
const FClothingPostProcessAnimBPSettings UE::MetaHuman::TestUtils::GetClothingPostProcessAnimBPSettings(FStringView InPartName,FStringView InQuality)
```

AST · строки 563–705

```
565 Объявляет — static const TSortedMap<FStringView, TSortedMap<FStringView, FClothingPostProcessAnimBPSettings>> PostProcessAnimBPSettings = { { TEXTVIEW("Torso"), { { TEXTVIEW("Cinematic"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = true, .RigidBodyLODThreshold = 1, .bEnableControlRig = true, .ControlRigLODThreshold = 3 } }, { TEXTVIEW("High"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = true, .RigidBodyLODThreshold = 1, .bEnableControlRig = true, .ControlRigLODThreshold = 0 } }, { TEXTVIEW("Medium"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = true, .RigidBodyLODThreshold = 0, .bEnableControlRig = false, .ControlRigLODThreshold = INDEX_NONE } }, { TEXTVIEW("Low"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = false, .RigidBodyLODThreshold = INDEX_NONE, .bEnableControlRig = false, .ControlRigLODThreshold = INDEX_NONE } } } }, { TEXTVIEW("Legs"), { { TEXTVIEW("Cinematic"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = true, .RigidBodyLODThreshold = 3, .bEnableControlRig = true, .ControlRigLODThreshold = 1 } }, { TEXTVIEW("High"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = true, .RigidBodyLODThreshold = 1, .bEnableControlRig = true, .ControlRigLODThreshold = 0 } }, { TEXTVIEW("Medium"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = false, .RigidBodyLODThreshold = INDEX_NONE, .bEnableControlRig = false, .ControlRigLODThreshold = INDEX_NONE } }, { TEXTVIEW("Low"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = false, .RigidBodyLODThreshold = INDEX_NONE, .bEnableControlRig = false, .ControlRigLODThreshold = INDEX_NONE } } } }, { TEXTVIEW("Feet"), { { TEXTVIEW("Cinematic"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = true, .RigidBodyLODThreshold = 1, .bEnableControlRig = true, .ControlRigLODThreshold = 3 } }, { TEXTVIEW("High"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = true, .RigidBodyLODThreshold = 1, .bEnableControlRig = true, .ControlRigLODThreshold = 0 } }, { TEXTVIEW("Medium"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = true, .RigidBodyLODThreshold = 0, .bEnableControlRig = false, .ControlRigLODThreshold = INDEX_NONE } }, { TEXTVIEW("Low"), FClothingPostProcessAnimBPSettings { .LODThreshold = INDEX_NONE, .bEnableRigidBodySimulation = false, .RigidBodyLODThreshold = INDEX_NONE, .bEnableControlRig = false, .ControlRigLODThreshold = INDEX_NONE } } } } };
704 Возвращает PostProcessAnimBPSettings[InPartName][InQuality]
```

<a id="sym-506206"></a>

## UE::MetaHuman::TestUtils::GetBodyTypeNameFromMeshName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 729 · function

```
bool UE::MetaHuman::TestUtils::GetBodyTypeNameFromMeshName(const FString & InBodyMeshName,FString & OutBodyTypeName)
```

AST · строки 729–745

```
731 Объявляет — static FRegexPattern Pattern{TEXT("^(m|f)_(med|tal|srt)_(nrw|ovw|unw)")};
732 Объявляет — FRegexMatcher Matcher{Pattern, InBodyMeshName};
733 Если (Matcher.FindNext())
735   Записывает в OutBodyTypeName значение Matcher.GetCaptureGroup(0)
741   Возвращает true
744 Возвращает false
```

<a id="sym-506207"></a>

## UE::MetaHuman::TestUtils::GetBodyTypeNameFromIndex

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 747 · function

```
FName UE::MetaHuman::TestUtils::GetBodyTypeNameFromIndex(int32 BodyTypeIndex)
```

AST · строки 747–750

```
749 Возвращает StaticEnum<EMetaHumanBodyType>()->GetNameByIndex(BodyTypeIndex)
```

<a id="sym-506208"></a>

## UE::MetaHuman::TestUtils::GetBodyTypeFromMeshName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 752 · function

```
EMetaHumanBodyType UE::MetaHuman::TestUtils::GetBodyTypeFromMeshName(const FString & InBodyMeshName)
```

AST · строки 752–767

```
754 Объявляет — EMetaHumanBodyType BodyType = EMetaHumanBodyType::Count;
756 Объявляет — FString BodyTypeName;
757 Если (GetBodyTypeNameFromMeshName(InBodyMeshName, BodyTypeName))
759   Объявляет — const int64 BodyTypeIndex = StaticEnum<EMetaHumanBodyType>()->GetValueByName(FName{BodyTypeName});
760   Если (BodyTypeIndex != INDEX_NONE)
762     Записывает в BodyType значение static_cast<EMetaHumanBodyType>(BodyTypeIndex)
766 Возвращает BodyType
```

<a id="sym-506209"></a>

## UE::MetaHuman::TestUtils::GetGenderFromIndex

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 769 · function

```
EGender UE::MetaHuman::TestUtils::GetGenderFromIndex(int32 BodyTypeIndex)
```

AST · строки 769–783

```
771 Объявляет — const FString BodyTypeName = GetBodyTypeNameFromIndex(BodyTypeIndex).ToString();
772 Если (BodyTypeName[0] == TEXT('m'))
774   Возвращает EGender::Male
777 Если (BodyTypeName[0] == TEXT('f'))
779   Возвращает EGender::Female
782 Возвращает EGender::Other
```

<a id="sym-506210"></a>

## UE::MetaHuman::TestUtils::GetPropertyValue

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 786 · function

```
bool UE::MetaHuman::TestUtils::GetPropertyValue(UObject * InObject,FStringView InPropertyName,T & OutPropertyValue)
```

AST · строки 786–795

```
788 Если (FProperty* Property = InObject->GetClass()->FindPropertyByName(FName{InPropertyName}))
790   Вызывает Property->GetValue_InContainer(InObject, &OutPropertyValue)
791   Возвращает true
794 Возвращает false
```

<a id="sym-506211"></a>

## UE::MetaHuman::TestUtils::GetStructPropertyValue

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 798 · function

```
bool UE::MetaHuman::TestUtils::GetStructPropertyValue(const StructType & InStruct,FStringView InPropertyName,PropertyType & OutPropertyValue)
```

AST · строки 798–806

```
800 Если (FProperty* Property = StructType::StaticStruct()->FindPropertyByName(FName{InPropertyName}))
802   Вызывает Property->GetValue_InContainer(&InStruct, &OutPropertyValue)
803   Возвращает true
805 Возвращает false
```

<a id="sym-506212"></a>

## UE::MetaHuman::TestUtils::FMetaHumanAssetVersion::GetPackagePath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 813 · function

```
FPackagePath UE::MetaHuman::TestUtils::FMetaHumanAssetVersion::GetPackagePath() const
```

AST · строки 813–816

```
815 Возвращает FPackagePath::FromLocalPath(FPaths::ProjectContentDir() / AssetFilePath)
```

<a id="sym-506213"></a>

## UE::MetaHuman::TestUtils::GetTextureFromMaterial

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 819 · function

```
bool UE::MetaHuman::TestUtils::GetTextureFromMaterial(UMaterialInterface * InMaterial,FName InTextureParameterName,UTexture2D * & OutTexture)
```

AST · строки 819–835

```
821 Объявляет — UTexture* Texture = nullptr;
823 Объявляет — const bool bOverridenOnly = false;
824 Если (InMaterial->GetTextureParameterValue(InTextureParameterName, Texture, bOverridenOnly))
826   Вызывает Texture->WaitForStreaming()
827   Если (UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
829     Записывает в OutTexture значение Texture2D
830     Возвращает true
834 Возвращает false
```

<a id="sym-506214"></a>

## UE::MetaHuman::TestUtils::GetTextureResolution

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 837 · function

```
int32 UE::MetaHuman::TestUtils::GetTextureResolution(UMaterialInterface * InMaterial,FName InTextureParameterName)
```

AST · строки 837–849

```
839 Объявляет — UTexture2D* Texture2D = nullptr;
840 Если (GetTextureFromMaterial(InMaterial, InTextureParameterName, Texture2D))
842   Если (Texture2D->GetImportedSize().X == Texture2D->GetImportedSize().Y)
844     Возвращает Texture2D->GetImportedSize().X
848 Возвращает INDEX_NONE
```

<a id="sym-506215"></a>

## UE::MetaHuman::TestUtils::GetStaticSwitchFromMaterial

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 851 · function

```
bool UE::MetaHuman::TestUtils::GetStaticSwitchFromMaterial(UMaterialInterface * InMaterial,FName InSwitchParameterName,bool & OutValue)
```

AST · строки 851–855

```
853 Объявляет — FGuid Guid;
854 Возвращает InMaterial->GetStaticSwitchParameterValue(InSwitchParameterName, OutValue, Guid)
```

<a id="sym-506216"></a>

## UE::MetaHuman::TestUtils::ConvertGUIHandleToControlRigAxis

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 857 · function

```
bool UE::MetaHuman::TestUtils::ConvertGUIHandleToControlRigAxis(FStringView InHandleName,ERigControlAxis & OutControlRigAxis)
```

AST · строки 857–872

```
859 Если (InHandleName == TEXTVIEW("tx"))
861   Записывает в OutControlRigAxis значение ERigControlAxis::X
862   Возвращает true
865 Если (InHandleName == TEXTVIEW("ty"))
867   Записывает в OutControlRigAxis значение ERigControlAxis::Y
868   Возвращает true
871 Возвращает false
```

<a id="sym-506217"></a>

## UE::MetaHuman::TestUtils::ToString

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 874 · function

```
FString UE::MetaHuman::TestUtils::ToString(const FName & InName)
```

Возвращает результат InName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–877

```
876 Возвращает InName.ToString()
```

<a id="sym-506218"></a>

## UE::MetaHuman::TestUtils::GetBaseTestNames

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 879 · function

```
const TArray<FStringView> & UE::MetaHuman::TestUtils::GetBaseTestNames()
```

Границы Ctags · строки 879–900

```
881 Объявляет — static TArray<FStringView> BaseTestNames = { TEXTVIEW("MetaHuman.Root"), TEXTVIEW("MetaHuman.Body"), TEXTVIEW("MetaHuman.Face"), TEXTVIEW("MetaHuman.Torso"), TEXTVIEW("MetaHuman.Legs"), TEXTVIEW("MetaHuman.Feet"), TEXTVIEW("MetaHuman.Component"), TEXTVIEW("MetaHuman.Grooms.Hair"), TEXTVIEW("MetaHuman.Grooms.Beard"), TEXTVIEW("MetaHuman.Grooms.Mustache"), TEXTVIEW("MetaHuman.Grooms.Eyelashes"), TEXTVIEW("MetaHuman.Grooms.Eyebrows"), TEXTVIEW("MetaHuman.Grooms.Fuzz"), TEXTVIEW("MetaHuman.Grooms.LODSync"), };
899 Возвращает BaseTestNames
```

<a id="sym-506219"></a>

## UE::MetaHuman::TestUtils::GenerateTestNames

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 902 · function

```
TArray<FString> UE::MetaHuman::TestUtils::GenerateTestNames(FStringView InMetaHumanName)
```

AST · строки 902–915

```
904 Объявляет — TArray<FString> TestNames = { TEXT("MHAssetVersion.Metadata"), TEXT("CommonDependencies"), TEXT("ExportManifest"), };
910 Вызывает Algo::Transform(GetBaseTestNames(), TestNames, [InMetaHumanName](FStringView BaseTestName) { return FString::Format(TEXT("{0}.{1}"), {BaseTestName, InMetaHumanName}); })
914 Возвращает TestNames
```

<a id="sym-506220"></a>

## UE::MetaHuman::TestUtils::GenerateTestNames::__anon42e094890202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 911 · function

```
UE::MetaHuman::TestUtils::GenerateTestNames::__anon42e094890202(FStringView BaseTestName)
```

Лямбда AST · строки 911–913

```
910 Захват лямбды — [InMetaHumanName]
912 Возвращает FString::Format(TEXT("{0}.{1}"), {BaseTestName, InMetaHumanName})
```

<a id="sym-506221"></a>

## UE::MetaHuman::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 918 · prototype

```
UE::MetaHuman::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FValidateMetaHumanCommand,FString,Params,FMetaHumanImportDescription,ImportDescription)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-506222"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 919 · function

```
bool UE::MetaHuman::FValidateMetaHumanCommand::Update()
```

AST с фрагментами · строки 919–2300

```
921 Объявляет — FAutomationTestFramework& TestFramework = FAutomationTestFramework::Get();
922 Объявляет — FAutomationTestBase* Test = TestFramework.GetCurrentTest();
923 Вызывает check(Test)
929 Операция — #define TEST_TRUE(What, Expr) \ if (!Test->TestTrue(What, Expr)) { return true; }
932 Операция — #define TEST_FALSE(What, Expr) \ if (!Test->TestFalse(What, Expr)) { return true; }
935 Операция — #define TEST_EQUAL(What, Actual, Expected) \ if (!Test->TestEqual(What, Actual, Expected)) { return true; }
938 Операция — #define TEST_NOT_EQUAL(What, Actual, NotExpected) \ if (!Test->TestNotEqual(What, Actual, NotExpected)) { return true; }
941 Операция — #define TEST_GREATER(What, Actual, Expected) \ if (!Test->TestGreaterThan(What, Actual, Expected)) { return true; }
944 Операция — #define TEST_GREATER_EQUAL(What, Actual, Expected) \ if (!Test->TestGreaterEqual(What, Actual, Expected)) { return true; }
947 Операция — #define TEST_NOT_NULL(What, Expr) \ if (!Test->TestNotNull(What, Expr)) { return true; }
950 Операция — #define TEST_NULL(What, Pointer) \ if (!Test->TestNull(What, Pointer)) { return true; }
953 Операция — #define TEST_SAME_PTR(What, Actual, Expected) \ if (!Test->TestSamePtr(What, Actual, Expected)) { return true; }
956 Операция — #define TEST_VALID(What, Value) \ if (!Test->TestValid(What, Value)) { return true; }
959 Операция — #define TEST_INVALID(What, Value) \ if (!Test->TestInvalid(What, Value)) { return true; }
962 Объявляет — FString ExportQuality;
964 Если (Params.StartsWith("ExportManifest"))
970   Объявляет — FString ManifestFilePath;
971   Если (ImportDescription.CharacterPath.IsEmpty())
973     Записывает в ManifestFilePath значение TestUtils::GetExportManifestFilePath()
975   Иначе
977     Записывает в ManifestFilePath значение ImportDescription.CharacterPath / TEXT("../..") / TestUtils::GetExportManifestFileName()
981   Вызывает TEST_TRUE("Manifest Exists", FPaths::FileExists(ManifestFilePath))
983   Объявляет — TSharedPtr<FJsonObject> ManifestJson = TestUtils::ReadJsonFromFile(ManifestFilePath);
984   Вызывает TEST_TRUE("Read Manifest Json", ManifestJson.IsValid())
986   Вызывает TEST_TRUE("Manifest has metaHumanNames field", ManifestJson->HasTypedField<EJson::Array>(TEXTVIEW("metaHumanNames")))
987   Вызывает TEST_TRUE("Manifest has exportToolVersion field", ManifestJson->HasTypedField<EJson::String>(TEXTVIEW("exportToolVersion")))
988   Вызывает TEST_TRUE("Manifest has exportAssetsKind field", ManifestJson->HasTypedField<EJson::Array>(TEXTVIEW("exportAssetsKind")))
989   Вызывает TEST_TRUE("Manifest has exportQuality field", ManifestJson->HasTypedField<EJson::String>(TEXTVIEW("exportQuality")))
990   Вызывает TEST_TRUE("Manifest has exportedAt field", ManifestJson->HasTypedField<EJson::String>(TEXTVIEW("exportedAt")))
993   Объявляет — const TArray<TSharedPtr<FJsonValue>> ExportAssetKindArray = ManifestJson->GetArrayField(TEXTVIEW("exportAssetsKind"));
994   Перебор — for (TSharedPtr<FJsonValue> ExportAssetKindValue : ExportAssetKindArray)
996     Объявляет — FString ExportAssetKindEntry;
997     Вызывает TEST_TRUE("Manifest Export Asset Kind Entry is String", ExportAssetKindValue->TryGetString(ExportAssetKindEntry))
998     Вызывает TEST_TRUE("Manifest Export Asset Kind is valid", TestUtils::GetExportAssetKindValues().Contains(ExportAssetKindEntry))
1002   Записывает в ExportQuality значение ManifestJson->GetStringField(TEXTVIEW("exportQuality"))
1003   Вызывает TEST_TRUE("Manifest Export Quality is valid", TestUtils::GetExportQualityLevels().Contains(ExportQuality))
1006 Если (Params.StartsWith("MHAssetVersion."))
1010   Объявляет — FString MHAssetVersionFilePath;
1011   Если (ImportDescription.CharacterName.IsEmpty())
1013     Записывает в MHAssetVersionFilePath значение TestUtils::GetMHAssetVersionFilePath()
1015   Иначе
1017     Записывает в MHAssetVersionFilePath значение ImportDescription.CharacterPath / TEXT("..") / TestUtils::GetMHAssetVersionFileName()
1021   Вызывает TEST_TRUE("MHAssetVersion exists", FPaths::FileExists(MHAssetVersionFilePath))
1023   Объявляет — TSharedPtr<FJsonObject> MHAssetVersionJson = TestUtils::ReadJsonFromFile(MHAssetVersionFilePath);
1024   Вызывает TEST_TRUE("Read MHAssetVersion json", MHAssetVersionJson.IsValid())
1026   Объявляет — const TArray<TSharedPtr<FJsonValue>>* AssetVersionArray;
1027   Операция — TEST_TRUE("MHAssetVersion has assets field", MHAssetVersionJson->TryGetArrayField(TEXTVIEW("assets"), AssetVersionArray)) TArray<TestUtils::FMetaHumanAssetVersion> MHAssetVersions
1032   Перебор — for (TSharedPtr<FJsonValue> AssetVersionValue : *AssetVersionArray)
1034     Объявляет — const TSharedPtr<FJsonObject>* AssetVersionObject;
1035     Вызывает TEST_TRUE("Asset Version is object", AssetVersionValue->TryGetObject(AssetVersionObject))
1037     Объявляет — TestUtils::FMetaHumanAssetVersion& AssetVersion = MHAssetVersions.AddDefaulted_GetRef();
1039     Вызывает TEST_TRUE("Path is valid", (*AssetVersionObject)->TryGetStringField(TEXTVIEW("path"), AssetVersion.AssetFilePath))
1040     Вызывает TEST_TRUE("Version is valid", (*AssetVersionObject)->TryGetStringField(TEXTVIEW("version"), AssetVersion.Version))
1041     Вызывает TEST_TRUE("Asset file exists", FPaths::FileExists(FPaths::ProjectContentDir() / AssetVersion.AssetFilePath))
1044   Если (Params == TEXT("MHAssetVersion.Metadata"))
1047     Перебор — for (const TestUtils::FMetaHumanAssetVersion& MHAssetVersion : MHAssetVersions)
1049       Объявляет — UObject* Asset = TestUtils::GetAssetByPackageName<UObject>(MHAssetVersion.GetPackagePath().GetPackageName());
1050       Вызывает TEST_NOT_NULL("Asset", Asset)
1052       Объявляет — const FName MHAssetVersionTagName = TEXT("MHAssetVersion");
1054       Объявляет — const TMap<FName, FString>* MetadataMap = FMetaData::GetMapForObject(Asset);
1055       Вызывает TEST_NOT_NULL("Asset Metadata", MetadataMap)
1056       Вызывает TEST_TRUE("Asset Metadata contains MHAssetVersion Tag", MetadataMap->Contains(MHAssetVersionTagName))
1058       Объявляет — const FString& MHAssetVersionTag = (*MetadataMap)[MHAssetVersionTagName];
1059       Вызывает TEST_EQUAL("MHVersion Metadata", MHAssetVersion.Version, MHAssetVersionTag)
1064 Если (Params == TEXT("CommonDependencies"))
1067   Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1069   Объявляет — TArray<FAssetData> CommonAssets;
1070   Объявляет — const bool bRecursive = true;
1071   Вызывает AssetRegistry.GetAssetsByPath(FName{*TestUtils::GetMetaHumanCommonPath()}, CommonAssets, bRecursive)
1074   Вызывает TEST_FALSE("Has common assets", CommonAssets.IsEmpty())
1076   Перебор — for (const FAssetData& CommonAssetData : CommonAssets)
1078     Объявляет — TArray<FName> DependencyNames;
1079     Вызывает AssetRegistry.GetDependencies(CommonAssetData.PackageName, DependencyNames)
1081     Объявляет — TArray<FString> Dependencies;
1082     Вызывает Dependencies.Reserve(DependencyNames.Num())
1083     Вызывает Algo::Transform(DependencyNames, Dependencies, &TestUtils::ToString)
1085     Перебор — for (const FString& DependencyName : Dependencies)
1087       Объявляет — const FString DependencyTestName = FString::Format(TEXT("Common Asset '{0}' shouldn't depend on '{1}'"), {CommonAssetData.GetFullName(), DependencyName});
1090       Если (DependencyName.StartsWith(TestUtils::GetMetaHumansPath()))
1093         Объявляет — const FString CommonDependencyTestName = FString::Format(TEXT("Common Asset '{0}' depends on '{1}'"), {CommonAssetData.GetFullName(), DependencyName});
1094         Вызывает TEST_TRUE(CommonDependencyTestName, DependencyName.StartsWith(TestUtils::GetMetaHumanCommonPath()))
1101 Объявляет — UWorld* World = GCurrentLevelEditingViewportClient->GetWorld();
1104 Вызывает TEST_NOT_NULL("World is valid", World)
1106 Если (Params.StartsWith("MetaHuman."))
1108   Объявляет — FString BaseTestName, MetaHumanName;
1109   Вызывает TEST_TRUE(TEXT("Get MetaHuman Name"), TestUtils::ParseTestName(Params, BaseTestName, MetaHumanName))
1111   Если (!ImportDescription.CharacterName.IsEmpty())
1113     Вызывает TEST_EQUAL(TEXT("MetaHuman Name"), MetaHumanName, ImportDescription.CharacterName)
1116   Объявляет — auto GetTestName = [&ExportQuality, &MetaHumanName](const FString& InTestName) { return FString::Format(TEXT("{0}: {1} {2}"), {MetaHumanName, ExportQuality, InTestName}); };
1121   Перебор — for (const FString& Quality : TestUtils::GetExportQualityLevels())
1124     Если (MetaHumanName.EndsWith(Quality))
1126       Записывает в ExportQuality значение Quality
1127       Выходит из ближайшего цикла или switch — break;
1131   Объявляет — const FString MetaHumanBlueprintPackageName = TestUtils::GetMetaHumanBlueprintPackageName(MetaHumanName);
1132   Объявляет — UBlueprint* MetaHumanBlueprint = TestUtils::GetAssetByPackageName<UBlueprint>(MetaHumanBlueprintPackageName);
1133   Вызывает TEST_NOT_NULL(GetTestName(TEXT("MetaHuman blueprint is valid")), MetaHumanBlueprint)
1136   Объявляет — UPackage* MetaHumanBlueprintPackage = MetaHumanBlueprint->GetPackage();
1137   Вызывает TEST_NOT_NULL(GetTestName(TEXT("MetaHuman blueprint package is valid")), MetaHumanBlueprintPackage)
1139   Объявляет — const TMap<FName, FString>* MetadataMap = FMetaData::GetMapForObject(MetaHumanBlueprint);
1140   Вызывает TEST_NOT_NULL(GetTestName(TEXT("MetaHuman blueprint MetaData is valid")), MetadataMap)
1142   Объявляет — const FName ExportQualityTagName = TEXT("MHExportQuality");
1143   Вызывает TEST_TRUE(GetTestName(TEXT("MetaHuman blueprint contains MHExportQuality Metadata")), MetadataMap->Contains(ExportQualityTagName))
1145   Объявляет — const FString& ExportQualityMetadataTag = (*MetadataMap)[ExportQualityTagName];
1147   Если (ExportQuality.IsEmpty())
1152     Записывает в ExportQuality значение ExportQualityMetadataTag
1155   Вызывает TEST_EQUAL(GetTestName(TEXT("MetaHuman Export Quality")), ExportQuality, ExportQualityMetadataTag)
1157   Объявляет — AActor* MetaHumanActor = World->SpawnActor<AActor>(MetaHumanBlueprint->GeneratedClass, FTransform::Identity);
1158   Вызывает TEST_NOT_NULL(GetTestName(TEXT("MetaHuman Actor")), MetaHumanActor)
1160   Операция — ON_SCOPE_EXIT { // Destroy the actor when the scope ends to get the project to its original state const bool bNetForce = false
1164   Объявляет — const bool bModifyLevel = false;
1165   Вызывает Test->TestTrue(GetTestName(TEXT("Destroy")), MetaHumanActor->Destroy(bNetForce, bModifyLevel))
1166 Операция — ;
1168 Если (BaseTestName == TEXT("MetaHumans.RootComponent"))
1170   Объявляет — USceneComponent* RootComponent = TestUtils::GetComponentByName<USceneComponent>(MetaHumanActor, TEXT("Root"));
1171   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Root Component")), RootComponent)
1173   Вызывает TEST_EQUAL(GetTestName(TEXT("Root Component Tick Group")), RootComponent->PrimaryComponentTick.TickGroup, ETickingGroup::TG_PrePhysics)
1175   Объявляет — UAssetGuideline* RootAssetGuideline = RootComponent->GetAssetUserData<UAssetGuideline>();
1176   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Root Component has Asset Guideline")), RootAssetGuideline)
1177   Вызывает TEST_EQUAL(GetTestName(TEXT("Root Component Asset Guideline Name")), RootAssetGuideline->GuidelineName, FName{ TEXT("MH_Groom") })
1178   Вызывает TEST_FALSE(GetTestName(TEXT("Root Component Asset Guideline has plugins")), RootAssetGuideline->Plugins.IsEmpty())
1179   Вызывает TEST_TRUE(GetTestName(TEXT("Root Component Asset Guideline has HairStrands Plugin")), RootAssetGuideline->Plugins.Contains(TEXT("HairStrands")))
1180   Вызывает TEST_TRUE(GetTestName(TEXT("Root Component Asset Guideline has no Project Settings")), RootAssetGuideline->ProjectSettings.IsEmpty())
1184 Объявляет — USkeletalMeshComponent* BodyComponent = TestUtils::GetComponentByName<USkeletalMeshComponent>(MetaHumanActor, TEXT("Body"));
1185 Объявляет — USkeletalMeshComponent* TorsoComponent = TestUtils::GetComponentByName<USkeletalMeshComponent>(MetaHumanActor, TEXT("Torso"));
1186 Объявляет — USkeletalMeshComponent* LegsComponent = TestUtils::GetComponentByName<USkeletalMeshComponent>(MetaHumanActor, TEXT("Legs"));
1187 Объявляет — USkeletalMeshComponent* FeetComponent = TestUtils::GetComponentByName<USkeletalMeshComponent>(MetaHumanActor, TEXT("Feet"));
1189 Если (BaseTestName == TEXT("MetaHuman.Body"))
1191   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Component")), BodyComponent)
1192   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Only Tick When Rendered")), BodyComponent->VisibilityBasedAnimTickOption, EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered)
1194   Объявляет — USkeletalMesh* BodySkeletalMesh = BodyComponent->GetSkeletalMeshAsset();
1195   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Skeletal Mesh")), BodySkeletalMesh)
1196   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Num LODs")), BodySkeletalMesh->GetLODNum(), TestUtils::GetNumLODsForQuality(ExportQuality, BodyComponent->GetName()))
1198   Объявляет — UMaterialInterface* BodyMaterial = BodyComponent->GetMaterial(0);
1199   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Material")), BodyMaterial)
1200   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Material Name")), BodyMaterial->GetName(), TestUtils::GetBodyMaterialName(ExportQuality, MetaHumanName))
1202   Объявляет — FString BodyTypeName;
1203   Вызывает TEST_TRUE(GetTestName(TEXT("Body type name")), TestUtils::GetBodyTypeNameFromMeshName(BodySkeletalMesh->GetName(), BodyTypeName))
1205   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Skeleton")), BodySkeletalMesh->GetSkeleton())
1206   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Skeleton Name")), BodySkeletalMesh->GetSkeleton()->GetName(), TEXT("metahuman_base_skel"))
1207   Вызывает TEST_FALSE(GetTestName(TEXT("Body Default Animating Rig")), BodySkeletalMesh->GetDefaultAnimatingRig().IsNull())
1208   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Default Animating Rig Name")), BodySkeletalMesh->GetDefaultAnimatingRig().GetAssetName(), TEXT("MetaHuman_ControlRig"))
1210   Объявляет — UPhysicsAsset* BodyPhysicsAsset = BodySkeletalMesh->GetPhysicsAsset();
1211   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Physics Asset")), BodyPhysicsAsset)
1212   Вызывает TEST_TRUE(GetTestName(TEXT("Body Physics Asset name")), BodyPhysicsAsset->GetName().StartsWith(BodySkeletalMesh->GetName()))
1214   Объявляет — auto GetBodySetupTestName = [&GetTestName](const FString& BaseTestName, const USkeletalBodySetup* BodySetup) { return GetTestName(FString::Format(TEXT("Body Physics Asset {0} for bone {1}"), {BaseTestName, BodySetup->BoneName.ToString()})); };
1219   Перебор — for (const USkeletalBodySetup* BodySetup : BodyPhysicsAsset->SkeletalBodySetups)
1221     Объявляет — const EPhysicsType ExpectedPhysicsType = BodySetup->BoneName == TEXT("root") ? EPhysicsType::PhysType_Kinematic : EPhysicsType::PhysType_Default;
1223     Вызывает TEST_EQUAL(GetBodySetupTestName(TEXT("Collision Complexity"), BodySetup), BodySetup->CollisionTraceFlag, ECollisionTraceFlag::CTF_UseSimpleAsComplex)
1224     Вызывает TEST_EQUAL(GetBodySetupTestName(TEXT("Physics Type"), BodySetup), BodySetup->PhysicsType, ExpectedPhysicsType)
1225     Вызывает TEST_EQUAL(GetBodySetupTestName(TEXT("Collision Response"), BodySetup), BodySetup->CollisionReponse, EBodyCollisionResponse::BodyCollision_Enabled)
1226     Вызывает TEST_NULL(GetBodySetupTestName(TEXT("Has no physics material"), BodySetup), BodySetup->PhysMaterial)
1229   Объявляет — const FString RagDollPhysicaAssetPackageName = FPaths::GetPath(BodyPhysicsAsset->GetPackage()->GetName()) / FString::Format(TEXT("{0}_ragdoll"), {BodyTypeName});
1230   Объявляет — UPhysicsAsset* RagDollPhysicsAsset = TestUtils::GetAssetByPackageName<UPhysicsAsset>(RagDollPhysicaAssetPackageName);
1231   Вызывает TEST_NOT_NULL(GetTestName("Body RagDoll Physics Asset"), RagDollPhysicsAsset)
1233   Перебор — for (const USkeletalBodySetup* RagdollBodySetup : RagDollPhysicsAsset->SkeletalBodySetups)
1235     Объявляет — EPhysicsType ExpectedPhysicsType = EPhysicsType::PhysType_Simulated;
1236     Объявляет — EBodyCollisionResponse::Type ExpectedCollisionResponse = EBodyCollisionResponse::BodyCollision_Enabled;
1237     Объявляет — float ExpectedAngularDamping = 1.0f;
1239     Если (RagdollBodySetup->BoneName == TEXT("root"))
1241       Записывает в ExpectedPhysicsType значение PhysType_Kinematic
1242       Записывает в ExpectedCollisionResponse значение EBodyCollisionResponse::BodyCollision_Disabled
1243       Записывает в ExpectedAngularDamping значение 0.0f
1246     Вызывает TEST_EQUAL(GetBodySetupTestName(TEXT("Ragdoll Collision Complexity"), RagdollBodySetup), RagdollBodySetup->CollisionTraceFlag, ECollisionTraceFlag::CTF_UseSimpleAsComplex)
1247     Вызывает TEST_EQUAL(GetBodySetupTestName(TEXT("Ragdoll Physics Type"), RagdollBodySetup), RagdollBodySetup->PhysicsType, ExpectedPhysicsType)
1248     Вызывает TEST_EQUAL(GetBodySetupTestName(TEXT("Ragdoll Physics Collision Response"), RagdollBodySetup), RagdollBodySetup->CollisionReponse, ExpectedCollisionResponse)
1249     Вызывает TEST_EQUAL(GetBodySetupTestName(TEXT("Ragdoll Angular Damping"), RagdollBodySetup), RagdollBodySetup->DefaultInstance.AngularDamping, ExpectedAngularDamping)
1251     Объявляет — UPhysicalMaterial* PhysMaterial = RagdollBodySetup->PhysMaterial;
1252     Объявляет — UPhysicalMaterial* PhysMaterialOverride = nullptr;
1254     Вызывает TEST_TRUE(GetBodySetupTestName(TEXT("Ragdoll Get PhysMaterialOverride"), RagdollBodySetup), TestUtils::GetStructPropertyValue(RagdollBodySetup->DefaultInstance, TEXTVIEW("PhysMaterialOverride"), PhysMaterialOverride))
1256     Если (ExpectedCollisionResponse == EBodyCollisionResponse::BodyCollision_Disabled)
1258       Вызывает TEST_NULL(GetBodySetupTestName(TEXT("Ragdoll PhysMaterial is valid"), RagdollBodySetup), PhysMaterial)
1260     Иначе
1262       Вызывает TEST_NOT_NULL(GetBodySetupTestName(TEXT("Ragdoll PhysMaterial is valid"), RagdollBodySetup), PhysMaterial)
1263       Вызывает TEST_SAME_PTR(GetBodySetupTestName(TEXT("Ragdoll PhysMaterial is same as PhysMaterialOverride"), RagdollBodySetup), PhysMaterial, PhysMaterialOverride)
1267   Объявляет — const TestUtils::FBodyPostProcessAnimBPSettings& BodyPostProcessAnimBPSettings = TestUtils::GetBodyPostProcessAnimBPSettings(ExportQuality);
1269   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Post Process Anim Graph LOD Threshold")), BodySkeletalMesh->GetPostProcessAnimGraphLODThreshold(), BodyPostProcessAnimBPSettings.LODThreshold)
1271   Объявляет — USkeletalMeshLODSettings* BodyLODSettings = BodySkeletalMesh->GetLODSettings();
1272   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body LOD Settings")), BodyLODSettings)
1274   Вызывает TEST_TRUE("Body LOD Settings Name Has Export Quality Suffix", BodyLODSettings->GetName().EndsWith(ExportQuality))
1276   Вызывает TEST_TRUE(GetTestName(TEXT("Body LOD Settings Has Valid Settings")), BodyLODSettings->HasValidSettings())
1277   Вызывает TEST_EQUAL(GetTestName(TEXT("Body LOD Settings Num Settings")), BodyLODSettings->GetNumberOfSettings(), BodySkeletalMesh->GetLODNum())
1279   Вызывает TEST_TRUE("Body Asset Import Data is Empty", BodySkeletalMesh->GetAssetImportData()->SourceData.SourceFiles.IsEmpty())
1281   Объявляет — TSubclassOf<UAnimInstance> BodyPostProcessAnimBPClass = BodySkeletalMesh->GetPostProcessAnimBlueprint();
1282   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Post Process AnimBP Class")), BodyPostProcessAnimBPClass.Get())
1284   Объявляет — UAnimBlueprint* BodyPostProcessAnimBP = Cast<UAnimBlueprint>(BodyPostProcessAnimBPClass->ClassGeneratedBy);
1285   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Post Process AnimBP")), BodyPostProcessAnimBP)
1286   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Post Process AnimBP name")), BodyPostProcessAnimBP->GetName(), FString::Format(TEXT("{0}_animbp_{1}"), { BodyTypeName, ExportQuality }))
1287   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Post Process AnimBP Target Skeleton")), BodyPostProcessAnimBP->TargetSkeleton.Get())
1288   Вызывает TEST_SAME_PTR(GetTestName(TEXT("Body Post Process AnimBP Target Skeleton is same as Body Skeleton")), BodyPostProcessAnimBP->TargetSkeleton.Get(), BodySkeletalMesh->GetSkeleton())
1290   Объявляет — UAnimInstance* BodyPostProcessAnimInstance = BodyPostProcessAnimBPClass->GetDefaultObject<UAnimInstance>();
1291   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Post Process Anim Instance")), BodyPostProcessAnimInstance)
1293   Объявляет — bool bEnableBodyCorrectives = false;
1294   Вызывает TEST_TRUE(GetTestName(TEXT("Body Post Process AnimBP Enable Body Correctives Property")), TestUtils::GetPropertyValue(BodyPostProcessAnimInstance, TEXT("Enable Body Correctives"), bEnableBodyCorrectives))
1295   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Post Process AnimBP Enable Body Correctives")), bEnableBodyCorrectives, BodyPostProcessAnimBPSettings.bEnableBodyCorrectives)
1297   Объявляет — bool bEnableHeadMovementIK = false;
1298   Вызывает TEST_TRUE(GetTestName(TEXT("Body Post Process AnimBP Enable Head Movement IK Property")), TestUtils::GetPropertyValue(BodyPostProcessAnimInstance, TEXT("Enable Head Movement IK"), bEnableHeadMovementIK))
1299   Вызывает TEST_EQUAL(GetTestName(TEXT("Body Post Process AnimBP Enable Head Movement IK")), bEnableHeadMovementIK, BodyPostProcessAnimBPSettings.bEnableHeadMovementIK)
1301   Если (TestUtils::IsOptimizedExport(ExportQuality))
1303     Вызывает TEST_EQUAL(GetTestName(TEXT("Body BaseColor")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("BaseColor")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Body"), ExportQuality, TEXTVIEW("BaseColor")))
1304     Вызывает TEST_EQUAL(GetTestName(TEXT("Body Normal")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("Normal")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Body"), ExportQuality, TEXTVIEW("Normal")))
1305     Вызывает TEST_EQUAL(GetTestName(TEXT("Body Specular")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("Specular")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Body"), ExportQuality, TEXTVIEW("Specular")))
1307   Иначе
1309     Вызывает TEST_EQUAL(GetTestName(TEXT("Body Color_MAIN Resolution")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("Color_MAIN")), 4096)
1310     Вызывает TEST_EQUAL(GetTestName(TEXT("Body Color_UNDERWEAR")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("Color_UNDERWEAR")), 8192)
1311     Вызывает TEST_EQUAL(GetTestName(TEXT("Body UnderwearMask")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("UnderwearMask")), 8192)
1312     Вызывает TEST_EQUAL(GetTestName(TEXT("Body Normal_MAIN")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("Normal_MAIN")), 8192)
1313     Вызывает TEST_EQUAL(GetTestName(TEXT("Body Roughness_MAIN")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("Roughness_MAIN")), 8192)
1314     Вызывает TEST_EQUAL(GetTestName(TEXT("Body Cavity_MAIN")), TestUtils::GetTextureResolution(BodyMaterial, TEXT("Cavity_MAIN")), 8192)
1318 Если (BaseTestName == TEXT("MetaHuman.Face"))
1320   Объявляет — USkeletalMeshComponent* FaceComponent = TestUtils::GetComponentByName<USkeletalMeshComponent>(MetaHumanActor, TEXT("Face"));
1321   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Component is valid")), FaceComponent)
1322   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Only Tick when Rendered")), FaceComponent->VisibilityBasedAnimTickOption, EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered)
1323   Вызывает TEST_EQUAL(GetTestName(TEXT("Face is a child of Body")), FaceComponent->GetAttachParent()->GetName(), TEXT("Body"))
1324   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Anim Class")), FaceComponent->AnimClass.Get())
1325   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Anim Class Name")), FaceComponent->AnimClass->GetName(), TEXT("Face_AnimBP_C"))
1327   Объявляет — bool bEnableMaterialParameterCaching = false;
1328   Вызывает TEST_TRUE(GetTestName(TEXT("Face Enable Material Parameter Caching Property")), TestUtils::GetPropertyValue(FaceComponent, TEXT("bEnableMaterialParameterCaching"), bEnableMaterialParameterCaching))
1330   Вызывает TEST_TRUE(GetTestName(TEXT("Enable Material Parameter Caching is enabled in Face")), bEnableMaterialParameterCaching)
1333   Объявляет — USkeletalMesh* FaceSkelMesh = FaceComponent->GetSkeletalMeshAsset();
1334   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Skeletal Mesh is valid")), FaceSkelMesh)
1336   Объявляет — USkeleton* FaceSkeleton = FaceSkelMesh->GetSkeleton();
1337   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Skeleton")), FaceSkeleton)
1338   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Skeleton Name")), FaceSkeleton->GetName(), TEXT("Face_Archetype_Skeleton"))
1340   Вызывает TEST_FALSE(GetTestName(TEXT("Face Default Animating Rig")), FaceSkelMesh->GetDefaultAnimatingRig().IsNull())
1342   Объявляет — UControlRigBlueprint* FaceBoardControlRigBlueprint = Cast<UControlRigBlueprint>(FaceSkelMesh->GetDefaultAnimatingRig().LoadSynchronous());
1343   Вызывает TEST_NOT_NULL(GetTestName("Face Default Animating Rig is a ControlRig Blueprint"), FaceBoardControlRigBlueprint)
1344   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Default Animating Rig name")), FaceBoardControlRigBlueprint->GetName(), TEXT("Face_ControlBoard_CtrlRig"))
1346   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Physics Asset")), FaceSkelMesh->GetPhysicsAsset())
1347   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Physics Asset Name")), FaceSkelMesh->GetPhysicsAsset()->GetName(), TEXT("Face_Archetype_Physics"))
1348   Вызывает TEST_TRUE(GetTestName(TEXT("Face Asset Import Data is Empty")), FaceSkelMesh->GetAssetImportData()->SourceData.SourceFiles.IsEmpty())
1349   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Num LODs")), FaceSkelMesh->GetLODNum(), TestUtils::GetNumLODsForQuality(ExportQuality, FaceComponent->GetName()))
1353   Объявляет — UDNA* DNAAsset = USkelMeshDNAUtils::GetMeshDNAAsset(FaceSkelMesh);
1354   Вызывает TEST_NOT_NULL(GetTestName(TEXT("DNA Asset")), DNAAsset)
1355   Вызывает TEST_NULL(GetTestName(TEXT("DNA Asset Asset Import Data")), DNAAsset->AssetImportData.Get())
1356   Вызывает TEST_FALSE(GetTestName(TEXT("DNA Asset bKeepDNAAfterInitialization")), DNAAsset->bKeepDNAAfterInitialization)
1357   Вызывает TEST_TRUE(GetTestName(TEXT("DNA Asset Has Body Type Index")), DNAAsset->MetaData.Contains(TEXT("BodyTypeIndex")))
1359   Объявляет — const int32 BodyTypeIndex = FCString::Atoi(*DNAAsset->MetaData[TEXT("BodyTypeIndex")]);
1361   Объявляет — TSharedPtr<IDNAReader> DNAReader = DNAAsset->GetDNAReader();
1364   Вызывает TEST_EQUAL(GetTestName(TEXT("DNA Asset Descriptor Name")), DNAReader->GetName(), MetaHumanName)
1365   Вызывает TEST_EQUAL(GetTestName(TEXT("DNA Asset Descriptor Age")), DNAReader->GetAge(), 0)
1366   Вызывает TEST_EQUAL(GetTestName(TEXT("DNA Asset Descriptor Archetype")), DNAReader->GetArchetype(), EArchetype::Other)
1367   Вызывает TEST_EQUAL(GetTestName(TEXT("DNA Asset Descriptor Gender")), DNAReader->GetGender(), TestUtils::GetGenderFromIndex(BodyTypeIndex))
1368   Вызывает TEST_EQUAL(GetTestName(TEXT("DNA Asset Descriptor")), DNAReader->GetMetaDataCount(), 0)
1371   Вызывает TEST_NOT_NULL(GetTestName(TEXT("DNA Asset")), DNAReader.Get())
1373   Вызывает TEST_EQUAL(GetTestName(TEXT("DNA Asset Num LODs")), DNAReader->GetLODCount(), FaceSkelMesh->GetLODNum())
1375   Вызывает TEST_EQUAL(GetTestName(TEXT("DNA Asset File Generation")), DNAReader->GetFileFormatGeneration(), 2)
1376   Вызывает TEST_EQUAL(GetTestName(TEXT("DNA Asset File Version")), DNAReader->GetFileFormatVersion(), 1)
1379   Объявляет — const TArray<UMorphTarget*>& FaceSkelMeshMorphTargets = FaceSkelMesh->GetMorphTargets();
1380   Вызывает TEST_GREATER_EQUAL(GetTestName(TEXT("DNA Asset File Blend Shapes")), DNAReader->GetMeshBlendShapeChannelMappingCount(), FaceSkelMeshMorphTargets.Num())
1382   Если (!FaceSkelMeshMorphTargets.IsEmpty())
1387     Объявляет — TSet<FString> DNABlendShapes;
1388     Цикл — for (uint16 BlendShapeMappingIndex = 0; BlendShapeMappingIndex < DNAReader->GetMeshBlendShapeChannelMappingCount(); ++BlendShapeMappingIndex)
1390       Объявляет — const FMeshBlendShapeChannelMapping BlendShapeChannelMapping = DNAReader->GetMeshBlendShapeChannelMapping(BlendShapeMappingIndex);
1391       Объявляет — const FString MeshName = DNAReader->GetMeshName(BlendShapeChannelMapping.MeshIndex);
1392       Объявляет — const FString BlendShapeName = DNAReader->GetBlendShapeChannelName(BlendShapeChannelMapping.BlendShapeChannelIndex);
1393       Вызывает DNABlendShapes.Add(FString::Format(TEXT("{0}__{1}"), {MeshName, BlendShapeName}))
1397     Перебор — for (UMorphTarget* MorphTarget : FaceSkelMeshMorphTargets)
1399       Объявляет — const FString MorphTargetTestName = FString::Format(TEXT("Morph Target '{0}' is in DNA"), {MorphTarget->GetName()});
1400       Вызывает TEST_TRUE(GetTestName(MorphTargetTestName), DNABlendShapes.Contains(MorphTarget->GetName()))
1402       Объявляет — auto GetMorphTargetTestName = [&GetTestName, FaceSkeleton, MorphTarget](const FString& InBaseTestName) { return FString::Format(TEXT("Face Skeleton '{0}' Morph Target '{1}' {2}"), {FaceSkeleton->GetName(), MorphTarget->GetName(), InBaseTestName}); };
1408       Объявляет — const FCurveMetaData* FaceSkeletonCurveMetadata = FaceSkeleton->GetCurveMetaData(MorphTarget->GetFName());
1409       Вызывает TEST_NOT_NULL(GetMorphTargetTestName(TEXT("Has Curve Metadata")), FaceSkeletonCurveMetadata)
1410       Вызывает TEST_FALSE(GetMorphTargetTestName(TEXT("Curve is not of Material Type")), FaceSkeletonCurveMetadata->Type.bMaterial)
1411       Вызывает TEST_TRUE(GetMorphTargetTestName(TEXT("Curve is of Morph Target Type")), FaceSkeletonCurveMetadata->Type.bMorphtarget)
1417   Вызывает TEST_GREATER(GetTestName(TEXT("DNA has GUI Controls")), DNAReader->GetGUIControlCount(), 0)
1418   Вызывает TEST_GREATER(GetTestName(TEXT("DNA has Raw Controls")), DNAReader->GetRawControlCount(), 0)
1420   Цикл — for (uint16 RawControlIndex = 0; RawControlIndex < DNAReader->GetRawControlCount(); ++RawControlIndex)
1422     Объявляет — FString RawControlName = DNAReader->GetRawControlName(RawControlIndex);
1423     Вызывает RawControlName.ReplaceCharInline(TEXT('.'), TEXT('_'))
1425     Объявляет — auto GetRawControlTestName = [&GetTestName, FaceSkeleton, &RawControlName](const FString& InBaseTestName) { return GetTestName(FString::Format(TEXT("Face Skeleton '{0}' Raw Control '{1}' {2}"), {FaceSkeleton->GetName(), RawControlName, InBaseTestName})); };
1430     Объявляет — const FCurveMetaData* FaceSkeletonCurveMetadata = FaceSkeleton->GetCurveMetaData(FName{*RawControlName});
1431     Вызывает TEST_NOT_NULL(GetRawControlTestName("Has Curve Metadata"), FaceSkeletonCurveMetadata)
1432     Вызывает TEST_FALSE(GetRawControlTestName(TEXT("Curve is not of Material Type")), FaceSkeletonCurveMetadata->Type.bMaterial)
1433     Вызывает TEST_FALSE(GetRawControlTestName(TEXT("Curve is not of Morph Target Type")), FaceSkeletonCurveMetadata->Type.bMorphtarget)
1436   Объявляет — UControlRig* FaceBoardControlRig = FaceBoardControlRigBlueprint->CreateControlRig();
1437   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Board ControlRig is valid")), FaceBoardControlRig)
1439   Объявляет — URigHierarchy* FaceBoardRigHierarchy = FaceBoardControlRig->GetHierarchy();
1440   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Board ControlRig RigHierarchy is valid")), FaceBoardRigHierarchy)
1442   Объявляет — const TArray<FRigControlElement*> FaceBoardControls = FaceBoardRigHierarchy->GetControls();
1443   Вызывает TEST_FALSE(GetTestName(TEXT("Face Board ControlRig has controls")), FaceBoardControls.IsEmpty())
1445   Объявляет — TSet<FString> GUIControls;
1446   Цикл — for (uint16 GUIControlIndex = 0; GUIControlIndex < DNAReader->GetGUIControlCount(); ++GUIControlIndex)
1448     Вызывает GUIControls.Add(DNAReader->GetGUIControlName(GUIControlIndex))
1451   Цикл — for (uint16 GUIControlIndex = 0; GUIControlIndex < DNAReader->GetGUIControlCount(); ++GUIControlIndex)
1453     Объявляет — FString GUIControlFullName = DNAReader->GetGUIControlName(GUIControlIndex);
1455     Объявляет — FString GUIControlName;
1456     Объявляет — FString GUIControlHandle;
1457     Объявляет — auto GetControlTestName = [&GetTestName, &GUIControlName](const FString& ControlTestName) { return GetTestName(FString::Format(TEXT("Face Board ControlRig Control '{0}' {1}"), {GUIControlName, ControlTestName})); };
1462     Вызывает TEST_TRUE(GetControlTestName(TEXT("Split GUIControlFullName")), GUIControlFullName.Split(TEXT("."), &GUIControlName, &GUIControlHandle))
1464     Объявляет — const FRigControlElement* const* FoundControlElement = FaceBoardControls.FindByPredicate([&GUIControlName](const FRigControlElement* CandidateControl) { return CandidateControl->GetName() == GUIControlName; });
1468     Объявляет — const FString FoundControlInControlRigTestName = FString::Format(TEXT("Face Board ControlRig has DNA Control '{0}'"), {GUIControlName});
1469     Вызывает TEST_NOT_NULL(GetControlTestName(TEXT("Has DNA Control")), FoundControlElement)
1471     Объявляет — ERigControlAxis ExpectedPrimaryAxis;
1472     Объявляет — const FString PrimaryAxisTestName = FString::Format(TEXT("Face Board Control Rig Convert Primary Axis for Control '{0}'"), {GUIControlName});
1473     Вызывает TEST_TRUE(GetControlTestName(TEXT("Convert Primary Axis")), TestUtils::ConvertGUIHandleToControlRigAxis(GUIControlHandle, ExpectedPrimaryAxis))
1475     Объявляет — const FRigControlElement* RigControlElement = *FoundControlElement;
1476     Если (RigControlElement->Settings.ControlType == ERigControlType::Float)
1478       Вызывает TEST_EQUAL(GetControlTestName(TEXT("Primary Axis for Float Control")), ExpectedPrimaryAxis, RigControlElement->Settings.PrimaryAxis)
1480     Иначе
1480       Если (RigControlElement->Settings.ControlType == ERigControlType::Vector2D)
1482         Вызывает TEST_EQUAL(GetControlTestName(TEXT("Primary Axis for Vector2D Control")), RigControlElement->Settings.PrimaryAxis, ERigControlAxis::Z)
1485         Объявляет — const FString NextGUIControlFullName = FString::Format(TEXT("{0}.tx"), {GUIControlName});
1486         Вызывает TEST_TRUE(GetControlTestName(FString::Format(TEXT("DNA has Next GUI Control '{0}'"), { NextGUIControlFullName })), GUIControls.Contains(NextGUIControlFullName))
1488       Иначе
1491         Вызывает TEST_TRUE(GetTestName(TEXT("Invalid Control Type")), false)
1495   Цикл — for (uint16 AnimatedMapIndex = 0; AnimatedMapIndex < DNAReader->GetAnimatedMapCount(); ++AnimatedMapIndex)
1497     Объявляет — FString AnimatedMapName = DNAReader->GetAnimatedMapName(AnimatedMapIndex);
1498     Вызывает AnimatedMapName.ReplaceCharInline(TEXT('.'), TEXT('_'))
1500     Объявляет — auto GetAnimatedMapTestName = [&GetTestName, FaceSkeleton, &AnimatedMapName](const FString& InBaseTestName) { return GetTestName(FString::Format(TEXT("Face Skeleton '{0}' Animated Map '{1}' {2}"), {FaceSkeleton->GetName(), AnimatedMapName, InBaseTestName})); };
1505     Объявляет — const FCurveMetaData* FaceSkeletonCurveMetadata = FaceSkeleton->GetCurveMetaData(FName{*AnimatedMapName});
1506     Вызывает TEST_NOT_NULL(GetAnimatedMapTestName(TEXT("Has Curve Metadata")), FaceSkeletonCurveMetadata)
1507     Вызывает TEST_TRUE(GetAnimatedMapTestName(TEXT("Curve is of Material Type")), FaceSkeletonCurveMetadata->Type.bMaterial)
1508     Вызывает TEST_FALSE(GetAnimatedMapTestName(TEXT("Curve is not of type Morph Target")), FaceSkeletonCurveMetadata->Type.bMorphtarget)
1511   Цикл — for (uint16 JointIndex = 0; JointIndex < DNAReader->GetJointCount(); ++JointIndex)
1513     Объявляет — const uint16 ParentJointIndex = DNAReader->GetJointParentIndex(JointIndex);
1515     Объявляет — const FString JointName = DNAReader->GetJointName(JointIndex);
1516     Объявляет — const FString ParentJointName = DNAReader->GetJointName(ParentJointIndex);
1518     Объявляет — const FReferenceSkeleton& RefSkeleton = FaceSkeleton->GetReferenceSkeleton();
1519     Объявляет — const TArray<FMeshBoneInfo>& RawMeshBoneInfo = RefSkeleton.GetRawRefBoneInfo();
1521     Объявляет — const FMeshBoneInfo* FoundMeshBoneInfo = RawMeshBoneInfo.FindByPredicate([&JointName](const FMeshBoneInfo& CandidateMeshBoneInfo) { return CandidateMeshBoneInfo.Name.ToString() == JointName; });
1526     Объявляет — auto GetJointTestName = [&GetTestName, FaceSkeleton, &JointName](const FString& InBaseTestName) { return FString::Format(TEXT("Face Skeleton '{0}' Bone Name '{1}' {2}"), {FaceSkeleton->GetName(), JointName, InBaseTestName}); };
1531     Вызывает TEST_NOT_NULL(GetJointTestName(TEXT("Found Bone in Skeleton")), FoundMeshBoneInfo)
1534     Если (ParentJointIndex != JointIndex)
1536       Вызывает TEST_EQUAL(GetJointTestName(TEXT("Parent Bone")), RawMeshBoneInfo[FoundMeshBoneInfo->ParentIndex].Name.ToString(), ParentJointName)
1540   Объявляет — const TestUtils::FFacePostProcessAnimBPSettings& FacePostProcessAnimBPSettings = TestUtils::GetFacePostProcessAnimBPSettings(ExportQuality);
1542   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Post Process Anim Graph LOD Threshold")), FaceSkelMesh->GetPostProcessAnimGraphLODThreshold(), FacePostProcessAnimBPSettings.LODThreshold)
1544   Объявляет — TSubclassOf<UAnimInstance> FacePostProcessAnimBPClass = FaceSkelMesh->GetPostProcessAnimBlueprint();
1545   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Post Process AnimBP Class")), FacePostProcessAnimBPClass.Get())
1547   Объявляет — UAnimBlueprint* FacePostProcessAnimBP = Cast<UAnimBlueprint>(FacePostProcessAnimBPClass->ClassGeneratedBy);
1548   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Post Process AnimBP")), FacePostProcessAnimBP)
1549   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Post Process Anim name")), FacePostProcessAnimBP->GetName(), FString::Format(TEXT("ABP_{0}_FaceMesh_PostProcess"), { MetaHumanName }))
1550   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Post Process AnimBP Parent Class")), UAnimBlueprint::GetParentAnimBlueprint(FacePostProcessAnimBP)->GetName(), TEXT("Face_PostProcess_AnimBP"))
1551   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Post Process AnimBP Target Skeleton")), FacePostProcessAnimBP->TargetSkeleton.Get())
1552   Вызывает TEST_SAME_PTR(GetTestName(TEXT("Face Post Process AnimBP Target Skeleton is same as Face Skeleton")), FacePostProcessAnimBP->TargetSkeleton.Get(), FaceSkelMesh->GetSkeleton())
1554   Объявляет — UAnimInstance* FacePostProcessAnimInstance = FacePostProcessAnimBPClass->GetDefaultObject<UAnimInstance>();
1555   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Post Process Anim Instance")), FacePostProcessAnimInstance)
1557   Объявляет — int32 RigLogicLODThreshold = INDEX_NONE;
1558   Вызывает TEST_TRUE(GetTestName(TEXT("Rig Logic LOD Threshold Property")), TestUtils::GetPropertyValue(FacePostProcessAnimInstance, TEXT("Rig Logic LOD Threshold"), RigLogicLODThreshold))
1559   Вызывает TEST_EQUAL(GetTestName(TEXT("Rig Logic LOD Threshold")), RigLogicLODThreshold, FacePostProcessAnimBPSettings.RigLogicLODTheshold)
1561   Объявляет — bool bEnableNeckCorrectives = false;
1562   Вызывает TEST_TRUE(GetTestName(TEXT("Enable Neck Correctives Property")), TestUtils::GetPropertyValue(FacePostProcessAnimInstance, TEXT("Enable Neck Correctives"), bEnableNeckCorrectives))
1563   Вызывает TEST_EQUAL(GetTestName(TEXT("Enable Neck Correctives")), bEnableNeckCorrectives, FacePostProcessAnimBPSettings.bEnableNeckCorrectives)
1565   Объявляет — int32 NeckCorrectivesLODThreshold = INDEX_NONE;
1566   Вызывает TEST_TRUE(GetTestName(TEXT("Neck Correctives LOD Threshold Property")), TestUtils::GetPropertyValue(FacePostProcessAnimInstance, TEXT("Neck Correctives LOD Threshold"), NeckCorrectivesLODThreshold))
1567   Вызывает TEST_EQUAL(GetTestName(TEXT("Neck Correctives LOD Threshold")), NeckCorrectivesLODThreshold, FacePostProcessAnimBPSettings.NeckCorrectivesLODThreshold)
1569   Объявляет — bool bEnableNeckProceduralControlRig = false;
1570   Вызывает TEST_TRUE(GetTestName(TEXT("Enable Neck Procedural Control Rig Property")), TestUtils::GetPropertyValue(FacePostProcessAnimInstance, TEXT("Enable Neck Procedural Control Rig"), bEnableNeckProceduralControlRig))
1571   Вызывает TEST_EQUAL(GetTestName(TEXT("Enable Neck Procedural Control Rig")), bEnableNeckProceduralControlRig, FacePostProcessAnimBPSettings.bEnableNeckProceduralControlRig)
1573   Объявляет — int32 NeckProceduralControlRigLODThreshold = INDEX_NONE;
1574   Вызывает TEST_TRUE(GetTestName(TEXT("Neck Procedural Control Rig LOD Threshold Property")), TestUtils::GetPropertyValue(FacePostProcessAnimInstance, TEXT("Neck Procedural Control Rig LOD Threshold"), NeckProceduralControlRigLODThreshold))
1575   Вызывает TEST_EQUAL(GetTestName(TEXT("Neck Procedural Control Rig LOD Threshold")), NeckProceduralControlRigLODThreshold, FacePostProcessAnimBPSettings.NeckProceduralControlRigLODThreshold)
1577   Если (bEnableNeckCorrectives)
1580     Объявляет — UPoseAsset* NeckCorrectivePoseAsset = nullptr;
1581     Вызывает TEST_TRUE(GetTestName(TEXT("Neck Corrective Pose Asset Property")), TestUtils::GetPropertyValue(FacePostProcessAnimInstance, TEXT("Neck Corrective Pose Asset"), NeckCorrectivePoseAsset))
1582     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Neck Corrective Pose Asset")), NeckCorrectivePoseAsset)
1583     Вызывает TEST_EQUAL(GetTestName(TEXT("Neck Corrective Pose Asset Name")), NeckCorrectivePoseAsset->GetName(), FString::Format(TEXT("neckCorr_{0}_RBFSolver_pose"), { TestUtils::GetBodyTypeNameFromIndex(BodyTypeIndex).ToString() }))
1586   Цикл — for (int32 LODInfoIndex = 0; LODInfoIndex < FaceSkelMesh->GetLODNum(); ++LODInfoIndex)
1588     Объявляет — const FSkeletalMeshLODInfo* LODInfo = FaceSkelMesh->GetLODInfo(LODInfoIndex);
1589     Вызывает TEST_NOT_NULL(GetTestName(FString::Format(TEXT("LOD {0}"), { LODInfoIndex })), LODInfo)
1590     Вызывает TEST_EQUAL(GetTestName(FString::Format(TEXT("LOD {0} has Skin Cache Enabled"), { LODInfoIndex })), LODInfo->SkinCacheUsage, ESkinCacheUsage::Enabled)
1593   Объявляет — USkeletalMeshLODSettings* FaceLODSettings = FaceSkelMesh->GetLODSettings();
1594   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face LOD Settings")), FaceLODSettings)
1596   Вызывает TEST_TRUE("Face LOD Settings Name Has Export Quality Suffix", FaceLODSettings->GetName().EndsWith(ExportQuality))
1598   Вызывает TEST_TRUE(GetTestName(TEXT("Face LOD Settings Has Valid Settings")), FaceLODSettings->HasValidSettings())
1599   Вызывает TEST_EQUAL(GetTestName(TEXT("Face LOD Settings Num Settings")), FaceLODSettings->GetNumberOfSettings(), FaceSkelMesh->GetLODNum())
1602   Объявляет — UAssetGuideline* AssetGuideline = FaceSkelMesh->GetAssetUserData<UAssetGuideline>();
1603   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline")), AssetGuideline)
1604   Вызывает TEST_EQUAL(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline Name")), AssetGuideline->GuidelineName, FName{ TEXT("MH_LOD_012_SkelMesh") })
1605   Вызывает TEST_FALSE(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline has plugins")), AssetGuideline->Plugins.IsEmpty())
1606   Вызывает TEST_TRUE(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline has RigLogic plugin")), AssetGuideline->Plugins.Contains(TEXT("RigLogic")))
1607   Вызывает TEST_GREATER_EQUAL(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline has Project Settings")), AssetGuideline->ProjectSettings.Num(), 5)
1609   Объявляет — const FIniStringValue Support16BitBoneIndexGuideline = { .Section = TEXT("/Script/Engine.RendererSettings"), .Key = TEXT("r.GPUSkin.Support16BitBoneIndex"), .Value = TEXT("True"), .Filename = TEXT("/Config/DefaultEngine.ini") };
1617   Объявляет — const FIniStringValue UnlimitedBoneInfluencesGuideline = { .Section = TEXT("/Script/Engine.RendererSettings"), .Key = TEXT("r.GPUSkin.UnlimitedBoneInfluences"), .Value = TEXT("True"), .Filename = TEXT("/Config/DefaultEngine.ini") };
1625   Объявляет — const FIniStringValue BlendUsingVertexColorForRecomputeTangentsGuideline = { .Section = TEXT("/Script/Engine.RendererSettings"), .Key = TEXT("r.SkinCache.BlendUsingVertexColorForRecomputeTangents"), .Value = TEXT("2"), .Filename = TEXT("/Config/DefaultEngine.ini") };
1633   Объявляет — const FIniStringValue SkinCacheCompileShadersGuideline = { .Section = TEXT("/Script/Engine.RendererSettings"), .Key = TEXT("r.SkinCache.CompileShaders"), .Value = TEXT("True"), .Filename = TEXT("/Config/DefaultEngine.ini") };
1641   Объявляет — const FIniStringValue UseExperimentalChunkingGuideline = { .Section = TEXT("/Script/Engine.RendererSettings"), .Key = TEXT("SkeletalMesh.UseExperimentalChunking"), .Value = TEXT("1"), .Filename = TEXT("/Config/DefaultEngine.ini") };
1649   Вызывает TEST_TRUE(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline has r.GPUSkin.Support16BitBoneIndex")), AssetGuideline->ProjectSettings.Contains(Support16BitBoneIndexGuideline))
1650   Вызывает TEST_TRUE(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline has r.GPUSkin.UnlimitedBoneInfluences")), AssetGuideline->ProjectSettings.Contains(UnlimitedBoneInfluencesGuideline))
1651   Вызывает TEST_TRUE(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline has r.SkinCache.BlendUsingVertexColorForRecomputeTangents")), AssetGuideline->ProjectSettings.Contains(BlendUsingVertexColorForRecomputeTangentsGuideline))
1652   Вызывает TEST_TRUE(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline has r.SkinCache.CompileShaers")), AssetGuideline->ProjectSettings.Contains(SkinCacheCompileShadersGuideline))
1653   Вызывает TEST_TRUE(GetTestName(TEXT("Face Skeletal Mesh Asset Guideline has SkeletalMesh.UseExperimentalChuncking")), AssetGuideline->ProjectSettings.Contains(UseExperimentalChunkingGuideline))
1656   Если (TestUtils::IsOptimizedExport(ExportQuality))
1658     Если (ExportQuality == TEXT("High"))
1660       Объявляет — UMaterialInterface* HeadMaterialLOD1 = FaceComponent->GetMaterialByName(TEXT("head_LOD1_shader_shader"));
1661       Вызывает TEST_NOT_NULL(GetTestName(TEXT("Head LOD1 Material")), HeadMaterialLOD1)
1663       Объявляет — bool bUseAnimatedBaseColor = false;
1664       Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 bUseAnimatedBaseColor Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD1, TEXT("bUseAnimatedBaseColor"), bUseAnimatedBaseColor))
1665       Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 bUseAnimatedBaseColor")), bUseAnimatedBaseColor)
1667       Объявляет — bool bUseAnimatedNormals = false;
1668       Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 bUseAnimatedNormals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD1, TEXT("bUseAnimatedNormals"), bUseAnimatedNormals))
1669       Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 bUseAnimatedNormals")), bUseAnimatedNormals)
1671       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 BaseColor Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("BaseColor")), 1024)
1672       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 BaseColor_CM1 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("BaseColor_CM1")), 512)
1673       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 BaseColor_CM2 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("BaseColor_CM2")), 512)
1674       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 BaseColor_CM3 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("BaseColor_CM3")), 512)
1675       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal")), 2048)
1676       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal_WM1 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal_WM1")), 512)
1677       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal_WM2 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal_WM2")), 512)
1678       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal_WM3 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal_WM3")), 512)
1679       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Specular Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Specular")), 1024)
1682     Если (ExportQuality == TEXT("High") || ExportQuality == TEXT("Medium"))
1684       Объявляет — UMaterialInterface* HeadMaterialLOD3 = FaceComponent->GetMaterialByName(TEXT("head_LOD3_shader_shader"));
1685       Вызывает TEST_NOT_NULL(GetTestName(TEXT("Head LOD3 Material")), HeadMaterialLOD3)
1687       Объявляет — bool bUseAnimatedBaseColor = false;
1688       Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD3 bUseAnimatedBaseColor Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD3, TEXT("bUseAnimatedBaseColor"), bUseAnimatedBaseColor))
1689       Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD3 bUseAnimatedBaseColor")), bUseAnimatedBaseColor)
1691       Объявляет — bool bUseAnimatedNormals = false;
1692       Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD3 bUseAnimatedNormals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD3, TEXT("bUseAnimatedNormals"), bUseAnimatedNormals))
1693       Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD3 bUseAnimatedNormals")), bUseAnimatedNormals)
1695       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD3 BaseColor Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD3, TEXT("BaseColor")), 1024)
1696       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD3 Normal Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD3, TEXT("Normal")), 1024)
1697       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD3 Specular Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD3, TEXT("Specular")), 1024)
1700     Если (ExportQuality == TEXT("High") || ExportQuality == TEXT("Medium") || ExportQuality == TEXT("Low"))
1702       Объявляет — UMaterialInterface* HeadMaterialLOD5 = FaceComponent->GetMaterialByName(TEXT("head_LOD57_shader_shader"));
1703       Вызывает TEST_NOT_NULL(GetTestName(TEXT("Head LOD57 Material")), HeadMaterialLOD5)
1705       Объявляет — bool bUseAnimatedBaseColor = false;
1706       Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD57 bUseAnimatedBaseColor Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD5, TEXT("bUseAnimatedBaseColor"), bUseAnimatedBaseColor))
1707       Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD57 bUseAnimatedBaseColor")), bUseAnimatedBaseColor)
1709       Объявляет — bool bUseAnimatedNormals = false;
1710       Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD57 bUseAnimatedNormals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD5, TEXT("bUseAnimatedNormals"), bUseAnimatedNormals))
1711       Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD57 bUseAnimatedNormals")), bUseAnimatedNormals)
1713       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD57 BaseColor Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD5, TEXT("BaseColor")), 512)
1714       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD57 Normal Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD5, TEXT("Normal")), 512)
1715       Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD57 Specular Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD5, TEXT("Specular")), 512)
1718   Иначе
1721     Объявляет — UMaterialInterface* HeadMaterialLOD0 = FaceComponent->GetMaterialByName(TEXT("head_shader_shader"));
1722     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Head LOD0 Material")), HeadMaterialLOD0)
1724     Объявляет — bool bAnimatedAlbedo = false;
1725     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD0 Animated Albedo Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD0, TEXT("Animated Albedo"), bAnimatedAlbedo))
1726     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD0 Animated Albedo")), bAnimatedAlbedo)
1728     Объявляет — bool bAnimatedNormals = false;
1729     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD0 Animated Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD0, TEXT("Animated Normals"), bAnimatedNormals))
1730     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD0 Animated Normals")), bAnimatedNormals)
1732     Объявляет — bool bDetailNormals = false;
1733     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD0 Detail Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD0, TEXT("Detail Normals"), bDetailNormals))
1734     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD0 Detail Normals")), bDetailNormals)
1736     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Color_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Color_MAIN")), 2048)
1737     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Color_CM1 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Color_CM1")), 2048)
1738     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Color_CM2 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Color_CM2")), 2048)
1739     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Color_CM3 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Color_CM3")), 2048)
1740     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Normal_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Normal_MAIN")), 8192)
1741     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Normal_WM1 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Normal_WM1")), 8192)
1742     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Normal_WM2 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Normal_WM2")), 8192)
1743     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Normal_WM3 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Normal_WM3")), 8192)
1744     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Normal_BAKED Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Normal_BAKED")), 256)
1745     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Normal_MICRO Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Normal_MICRO")), 1024)
1746     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Roughness_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Roughness_MAIN")), 4096)
1747     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD0 Cavity_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD0, TEXT("Cavity_MAIN")), 8192)
1751     Объявляет — UMaterialInterface* HeadMaterialLOD1 = FaceComponent->GetMaterialByName(TEXT("head_LOD1_shader_shader"));
1752     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Head LOD1 Material")), HeadMaterialLOD1)
1754     Объявляет — bool bAnimatedAlbedo = false;
1755     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 Animated Albedo Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD1, TEXT("Animated Albedo"), bAnimatedAlbedo))
1756     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 Animated Albedo")), bAnimatedAlbedo)
1758     Объявляет — bool bAnimatedNormals = false;
1759     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 Animated Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD1, TEXT("Animated Normals"), bAnimatedNormals))
1760     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 Animated Normals")), bAnimatedNormals)
1762     Объявляет — bool bDetailNormals = false;
1763     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD1 Detail Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD1, TEXT("Detail Normals"), bDetailNormals))
1764     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD1 Detail Normals")), bDetailNormals)
1766     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Color_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Color_MAIN")), 2048)
1767     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Color_CM1 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Color_CM1")), 2048)
1768     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Color_CM2 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Color_CM2")), 2048)
1769     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Color_CM3 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Color_CM3")), 2048)
1770     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal_MAIN")), 8192)
1771     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal_WM1 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal_WM1")), 8192)
1772     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal_WM2 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal_WM2")), 8192)
1773     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal_WM3 Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal_WM3")), 8192)
1774     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Normal_BAKED Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Normal_BAKED")), 256)
1775     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Roughness_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Roughness_MAIN")), 4096)
1776     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD1 Cavity_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD1, TEXT("Cavity_MAIN")), 8192)
1780     Объявляет — UMaterialInterface* HeadMaterialLOD2 = FaceComponent->GetMaterialByName(TEXT("head_LOD2_shader_shader"));
1781     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Head LOD2 Material")), HeadMaterialLOD2)
1783     Объявляет — bool bAnimatedAlbedo = false;
1784     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD2 Animated Albedo Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD2, TEXT("Animated Albedo"), bAnimatedAlbedo))
1785     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD2 Animated Albedo")), bAnimatedAlbedo)
1787     Объявляет — bool bAnimatedNormals = false;
1788     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD2 Animated Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD2, TEXT("Animated Normals"), bAnimatedNormals))
1789     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD2 Animated Normals")), bAnimatedNormals)
1791     Объявляет — bool bDetailNormals = false;
1792     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD2 Detail Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD2, TEXT("Detail Normals"), bDetailNormals))
1793     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD2 Detail Normals")), bDetailNormals)
1795     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD2 Color_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD2, TEXT("Color_MAIN")), 2048)
1796     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD2 Normal_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD2, TEXT("Normal_MAIN")), 8192)
1797     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD2 Normal_BAKED Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD2, TEXT("Normal_BAKED")), 256)
1798     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD2 Roughness_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD2, TEXT("Roughness_MAIN")), 4096)
1799     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD2 Cavity_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD2, TEXT("Cavity_MAIN")), 8192)
1803     Объявляет — UMaterialInterface* HeadMaterialLOD3 = FaceComponent->GetMaterialByName(TEXT("head_LOD3_shader_shader"));
1804     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Cinematic Head LOD3 Material")), HeadMaterialLOD3)
1806     Объявляет — bool bAnimatedAlbedo = false;
1807     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD 0 Animated Albedo Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD3, TEXT("Animated Albedo"), bAnimatedAlbedo))
1808     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD 0 Animated Albedo")), bAnimatedAlbedo)
1810     Объявляет — bool bAnimatedNormals = false;
1811     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD 0 Animated Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD3, TEXT("Animated Normals"), bAnimatedNormals))
1812     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD 0 Animated Normals")), bAnimatedNormals)
1814     Объявляет — bool bDetailNormals = false;
1815     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD 0 Detail Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD3, TEXT("Detail Normals"), bDetailNormals))
1816     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD 0 Detail Normals")), bDetailNormals)
1818     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD3 Color_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD3, TEXT("Color_MAIN")), 2048)
1819     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD3 Normal_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD3, TEXT("Normal_MAIN")), 8192)
1820     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD3 Normal_BAKED Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD3, TEXT("Normal_BAKED")), 256)
1821     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD3 Roughness_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD3, TEXT("Roughness_MAIN")), 4096)
1822     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD3 Cavity_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD3, TEXT("Cavity_MAIN")), 8192)
1826     Объявляет — UMaterialInterface* HeadMaterialLOD4 = FaceComponent->GetMaterialByName(TEXT("head_LOD3_shader_shader"));
1827     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Head LOD4 Material")), HeadMaterialLOD4)
1829     Объявляет — bool bAnimatedAlbedo = false;
1830     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD4 Animated Albedo Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD4, TEXT("Animated Albedo"), bAnimatedAlbedo))
1831     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD4 Animated Albedo")), bAnimatedAlbedo)
1833     Объявляет — bool bAnimatedNormals = false;
1834     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD4 Animated Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD4, TEXT("Animated Normals"), bAnimatedNormals))
1835     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD4 Animated Normals")), bAnimatedNormals)
1837     Объявляет — bool bDetailNormals = false;
1838     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD4 Detail Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD4, TEXT("Detail Normals"), bDetailNormals))
1839     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD4 Detail Normals")), bDetailNormals)
1841     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD4 Color_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD4, TEXT("Color_MAIN")), 2048)
1842     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD4 Normal_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD4, TEXT("Normal_MAIN")), 8192)
1843     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD4 Normal_BAKED Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD4, TEXT("Normal_BAKED")), 256)
1844     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD4 Roughness_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD4, TEXT("Roughness_MAIN")), 4096)
1845     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD4 Cavity_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD4, TEXT("Cavity_MAIN")), 8192)
1849     Объявляет — UMaterialInterface* HeadMaterialLOD57 = FaceComponent->GetMaterialByName(TEXT("head_LOD57_shader_shader"));
1850     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Head LOD57 Material")), HeadMaterialLOD57)
1852     Объявляет — bool bAnimatedAlbedo = false;
1853     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD57 Animated Albedo Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD57, TEXT("Animated Albedo"), bAnimatedAlbedo))
1854     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD57 Animated Albedo")), bAnimatedAlbedo)
1856     Объявляет — bool bAnimatedNormals = false;
1857     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD57 Animated Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD57, TEXT("Animated Normals"), bAnimatedNormals))
1858     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD57 Animated Normals")), bAnimatedNormals)
1860     Объявляет — bool bDetailNormals = false;
1861     Вызывает TEST_TRUE(GetTestName(TEXT("Head LOD57 Detail Normals Parameter")), TestUtils::GetStaticSwitchFromMaterial(HeadMaterialLOD57, TEXT("Detail Normals"), bDetailNormals))
1862     Вызывает TEST_FALSE(GetTestName(TEXT("Head LOD57 Detail Normals")), bDetailNormals)
1864     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD57 Color_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD57, TEXT("Color_MAIN")), 2048)
1865     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD57 Normal_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD57, TEXT("Normal_MAIN")), 8192)
1866     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD57 Normal_BAKED Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD57, TEXT("Normal_BAKED")), 256)
1867     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD57 Roughness_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD57, TEXT("Roughness_MAIN")), 4096)
1868     Вызывает TEST_EQUAL(GetTestName(TEXT("Head LOD57 Cavity_MAIN Resolution")), TestUtils::GetTextureResolution(HeadMaterialLOD57, TEXT("Cavity_MAIN")), 8192)
1873 Объявляет — auto TestClothingPostProcessAnimBP = [this, Test, &ExportQuality, &GetTestName](USkeletalMesh* InSkeletalMesh, FStringView InPartName, const TestUtils::FClothingPostProcessAnimBPSettings& PostProcessAnimBPSettings) { auto GetPostProcessTestName = [InPartName, &GetTestName](const FString& InTest) { return GetTestName(FString::Format(TEXT("{0} Post Process AnimBP {1}"), {InPartName, InTest})); }; TEST_EQUAL(GetPostProcessTestName(TEXT("LOD Threshold")), InSkeletalMesh->GetPostProcessAnimGraphLODThreshold(), PostProcessAnimBPSettings.LODThreshold); if (TSubclassOf<UAnimInstance> PostProcessAnimBPClass = InSkeletalMesh->GetPostProcessAnimBlueprint()) { // This is an optional asset so only test if its set UAnimBlueprint* PostProcessAnimBP = Cast<UAnimBlueprint>(PostProcessAnimBPClass->ClassGeneratedBy); TEST_NOT_NULL(GetPostProcessTestName(TEXT("Valid")), PostProcessAnimBP); FString BodyTypeName; TEST_TRUE(GetPostProcessTestName(TEXT("Get Body Type Name")), TestUtils::GetBodyTypeNameFromMeshName(InSkeletalMesh->GetName(), BodyTypeName)); TEST_EQUAL(GetPostProcessTestName(TEXT("Parent Class")), UAnimBlueprint::GetParentAnimBlueprint(PostProcessAnimBP)->GetName(), TEXT("ABP_Clothing_PostProcess")); TEST_NOT_NULL(GetPostProcessTestName(TEXT("Target Skeleton ")), PostProcessAnimBP->TargetSkeleton.Get()); TEST_SAME_PTR(GetPostProcessTestName(TEXT("Target Skeleton is same as Skeleton")), PostProcessAnimBP->TargetSkeleton.Get(), InSkeletalMesh->GetSkeleton()); UAnimInstance* PostProcessAnimInstance = PostProcessAnimBPClass->GetDefaultObject<UAnimInstance>(); TEST_NOT_NULL(GetPostProcessTestName(TEXT("Instance")), PostProcessAnimInstance); bool bEnableRigidBodySimulation = false; TEST_TRUE(GetPostProcessTestName(TEXT("Enable Rigid Body Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::bEnableRigidBodySimulationPropertyName, bEnableRigidBodySimulation)); TEST_EQUAL(GetPostProcessTestName(TEXT("Enable Rigid Body")), bEnableRigidBodySimulation, PostProcessAnimBPSettings.bEnableRigidBodySimulation); int32 RigidBodyLODThreshold = INDEX_NONE; TEST_TRUE(GetPostProcessTestName(TEXT("Rigid Body LOD Threshold Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::RigidBodyLODThresholdPropertyName, RigidBodyLODThreshold)); TEST_EQUAL(GetPostProcessTestName(TEXT("Rigid Body LOD Threshold")), RigidBodyLODThreshold, PostProcessAnimBPSettings.RigidBodyLODThreshold); bool bEnableControlRig = false; TEST_TRUE(GetPostProcessTestName(TEXT("Enable Control Rig Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::bEnableControlRigPropertyName, bEnableControlRig)); TEST_EQUAL(GetPostProcessTestName(TEXT("Enable Control Rig")), bEnableControlRig, PostProcessAnimBPSettings.bEnableControlRig); int32 ControlRigLODThreshold = INDEX_NONE; TEST_TRUE(GetPostProcessTestName(TEXT("Control Rig LOD Threshold Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::ControlRigLODThresholdPropertyName, ControlRigLODThreshold)); TEST_EQUAL(GetPostProcessTestName(TEXT("Control Rig LOD Threshold")), ControlRigLODThreshold, PostProcessAnimBPSettings.ControlRigLODThreshold); TSubclassOf<UControlRig> ControlRigClass = nullptr; TEST_TRUE(GetPostProcessTestName(TEXT("Control Rig Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::ControlRigClassPropertyName, ControlRigClass)); UPhysicsAsset* OverridePhysicsAsset = nullptr; TEST_TRUE(GetPostProcessTestName(TEXT("Override Physics Asset Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::OverridePhysicsAssetPropertyName, OverridePhysicsAsset)); if (ControlRigClass != nullptr) { // A ControlRig is optional, so only test if there is one TEST_TRUE(GetPostProcessTestName(TEXT("Control Rig Class Name Suffix")), ControlRigClass->GetName().EndsWith(TEXT("_CtrlRig_C"))); } if (OverridePhysicsAsset != nullptr) { // A physics asset is optional, so only test if there is one TEST_TRUE(GetPostProcessTestName(TEXT("Override Physics Asset Name Prefix")), OverridePhysicsAsset->GetName().StartsWith(BodyTypeName)); TEST_TRUE(GetPostProcessTestName(TEXT("Override Physics Asset Name Suffix")), OverridePhysicsAsset->GetName().EndsWith(TEXT("_Physics"))); } } return true; };
1938 Если (BaseTestName == TEXT("MetaHuman.Torso"))
1940   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Torso Component")), TorsoComponent)
1941   Вызывает TEST_EQUAL(GetTestName(TEXT("Torso Component Only Tick when Rendered")), TorsoComponent->VisibilityBasedAnimTickOption, EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered)
1942   Вызывает TEST_EQUAL(GetTestName(TEXT("Torso Component is a child of Body")), TorsoComponent->GetAttachParent()->GetName(), TEXT("Body"))
1944   Если (USkeletalMesh* TorsoSkelMesh = TorsoComponent->GetSkeletalMeshAsset())
1947     Вызывает TEST_EQUAL(GetTestName(TEXT("Torso Skeletal Mesh Num LODs")), TorsoSkelMesh->GetLODNum(), TestUtils::GetNumLODsForQuality(ExportQuality, TorsoComponent->GetName()))
1948     Вызывает TEST_NULL(GetTestName(TEXT("Torso Skeletal Mesh Default Animating Rig")), TorsoSkelMesh->GetDefaultAnimatingRig().Get())
1950     Вызывает TEST_TRUE(GetTestName(TEXT("Torso Post Process AnimBP")), TestClothingPostProcessAnimBP(TorsoSkelMesh, TEXTVIEW("Torso"), TestUtils::GetClothingPostProcessAnimBPSettings(TEXTVIEW("Torso"), ExportQuality)))
1952     Если (TorsoSkelMesh->GetPostProcessAnimBlueprint() == nullptr && TorsoComponent->GetAnimClass() == nullptr)
1955       Вызывает TEST_VALID(GetTestName(TEXT("Torso Leader Pose Component is valid")), TorsoComponent->LeaderPoseComponent)
1956       Вызывает TEST_SAME_PTR(GetTestName(TEXT("Torso Component follows Body")), TorsoComponent->LeaderPoseComponent.Get(), Cast<USkinnedMeshComponent>(BodyComponent))
1958     Иначе
1960       Вызывает TEST_INVALID(GetTestName(TEXT("Torso Leader Pose Component is not set")), TorsoComponent->LeaderPoseComponent)
1963     Объявляет — UMaterialInterface* TorsoMaterial = TorsoComponent->GetMaterial(0);
1964     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Torso Material")), TorsoMaterial)
1966     Если (TestUtils::IsOptimizedExport(ExportQuality))
1968       Вызывает TEST_EQUAL(GetTestName(TEXT("Torso BaseColor")), TestUtils::GetTextureResolution(TorsoMaterial, TEXT("BaseColor")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Torso"), ExportQuality, TEXTVIEW("BaseColor")))
1969       Вызывает TEST_EQUAL(GetTestName(TEXT("Torso Normal")), TestUtils::GetTextureResolution(TorsoMaterial, TEXT("Normal")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Torso"), ExportQuality, TEXTVIEW("Normal")))
1970       Вызывает TEST_EQUAL(GetTestName(TEXT("Torso Specular")), TestUtils::GetTextureResolution(TorsoMaterial, TEXT("Specular")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Torso"), ExportQuality, TEXTVIEW("Specular")))
1972     Иначе
1974       Вызывает TEST_GREATER_EQUAL(GetTestName(TEXT("Torso AO Resolution")), TestUtils::GetTextureResolution(TorsoMaterial, TEXT("AO")), 2048)
1975       Вызывает TEST_GREATER_EQUAL(GetTestName(TEXT("Torso Masks Resolution")), TestUtils::GetTextureResolution(TorsoMaterial, TEXT("Masks")), 1024)
1976       Вызывает TEST_GREATER_EQUAL(GetTestName(TEXT("Torso normalmap Resolution")), TestUtils::GetTextureResolution(TorsoMaterial, TEXT("normalmap")), 4096)
1981 Если (BaseTestName == TEXT("MetaHuman.Legs"))
1983   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Legs Component")), LegsComponent)
1984   Вызывает TEST_EQUAL(GetTestName(TEXT("Legs Only Tick when Rendered")), LegsComponent->VisibilityBasedAnimTickOption, EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered)
1985   Вызывает TEST_EQUAL(GetTestName(TEXT("Legs are child of Body")), LegsComponent->GetAttachParent()->GetName(), TEXT("Body"))
1987   Если (USkeletalMesh* LegsSkelMesh = LegsComponent->GetSkeletalMeshAsset())
1990     Вызывает TEST_EQUAL(GetTestName(TEXT("Legs Skeletal Mesh Num LODs")), LegsSkelMesh->GetLODNum(), TestUtils::GetNumLODsForQuality(ExportQuality, LegsComponent->GetName()))
1991     Вызывает TEST_NULL(GetTestName(TEXT("Legs Skeletal Mesh Default Animating Rig")), LegsSkelMesh->GetDefaultAnimatingRig().Get())
1993     Вызывает TEST_TRUE(GetTestName(TEXT("Legs Post Process AnimBP")), TestClothingPostProcessAnimBP(LegsSkelMesh, TEXTVIEW("Legs"), TestUtils::GetClothingPostProcessAnimBPSettings(TEXTVIEW("Legs"), ExportQuality)))
1995     Если (LegsSkelMesh->GetPostProcessAnimBlueprint() == nullptr && LegsComponent->GetAnimClass() == nullptr)
1998       Вызывает TEST_VALID(GetTestName(TEXT("Legs Leader Pose Component is valid")), LegsComponent->LeaderPoseComponent)
1999       Вызывает TEST_SAME_PTR(GetTestName(TEXT("Legs Component follows Body")), LegsComponent->LeaderPoseComponent.Get(), Cast<USkinnedMeshComponent>(BodyComponent))
2001     Иначе
2003       Вызывает TEST_INVALID(GetTestName(TEXT("Legs Leader Pose Component is not set")), LegsComponent->LeaderPoseComponent)
2006     Объявляет — UMaterialInterface* LegsMaterial = LegsComponent->GetMaterial(0);
2007     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Legs Material")), LegsMaterial)
2009     Если (TestUtils::IsOptimizedExport(ExportQuality))
2011       Вызывает TEST_EQUAL(GetTestName(TEXT("Legs BaseColor")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("BaseColor")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Legs"), ExportQuality, TEXTVIEW("BaseColor")))
2012       Вызывает TEST_EQUAL(GetTestName(TEXT("Legs Normal")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("Normal")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Legs"), ExportQuality, TEXTVIEW("Normal")))
2013       Вызывает TEST_EQUAL(GetTestName(TEXT("Legs Specular")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("Specular")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Legs"), ExportQuality, TEXTVIEW("Specular")))
2015     Иначе
2017       Если (LegsMaterial->GetName() == TEXT("M_btm_jeans_nrm"))
2019         Вызывает TEST_EQUAL(GetTestName(TEXT("Legs Diffuse Resolution")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("Diffuse")), 4096)
2020         Вызывает TEST_EQUAL(GetTestName(TEXT("Legs AO Resolution")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("AO")), 2048)
2021         Вызывает TEST_EQUAL(GetTestName(TEXT("Legs Mask Resolution")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("Mask")), 4096)
2022         Вызывает TEST_EQUAL(GetTestName(TEXT("Legs Normal Resolution")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("Normals")), 4096)
2024       Иначе
2026         Вызывает TEST_EQUAL(GetTestName(TEXT("Legs AO Resolution")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("AO")), 2048)
2027         Вызывает TEST_EQUAL(GetTestName(TEXT("Legs Masks Resolution")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("Masks")), 4096)
2028         Вызывает TEST_EQUAL(GetTestName(TEXT("Legs normalmap Resolution")), TestUtils::GetTextureResolution(LegsMaterial, TEXT("normalmap")), 8192)
2034 Если (BaseTestName == TEXT("MetaHuman.Feet"))
2036   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Feet Component is valid")), FeetComponent)
2037   Вызывает TEST_EQUAL(GetTestName(TEXT("Feet Only Tick when Rendered")), FeetComponent->VisibilityBasedAnimTickOption, EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered)
2038   Вызывает TEST_EQUAL(GetTestName(TEXT("Feet is a child of Body")), FeetComponent->GetAttachParent()->GetName(), TEXT("Body"))
2040   Если (USkeletalMesh* FeetSkelMesh = FeetComponent->GetSkeletalMeshAsset())
2043     Вызывает TEST_EQUAL(GetTestName(TEXT("Feet Num LODs")), FeetSkelMesh->GetLODNum(), TestUtils::GetNumLODsForQuality(ExportQuality, FeetComponent->GetName()))
2044     Вызывает TEST_NULL(GetTestName(TEXT("Feet Skeletal Mesh Default Animating Rig")), FeetSkelMesh->GetDefaultAnimatingRig().Get())
2046     Вызывает TEST_TRUE(GetTestName(TEXT("Feet Post Process AnimBP")), TestClothingPostProcessAnimBP(FeetSkelMesh, TEXTVIEW("Feet"), TestUtils::GetClothingPostProcessAnimBPSettings(TEXTVIEW("Feet"), ExportQuality)))
2048     Если (FeetSkelMesh->GetPostProcessAnimBlueprint() == nullptr && FeetComponent->GetAnimClass() == nullptr)
2051       Вызывает TEST_VALID(GetTestName(TEXT("Feet Leader Pose Component is valid")), FeetComponent->LeaderPoseComponent)
2052       Вызывает TEST_SAME_PTR(GetTestName(TEXT("Feet Component follows Body")), FeetComponent->LeaderPoseComponent.Get(), Cast<USkinnedMeshComponent>(BodyComponent))
2054     Иначе
2056       Вызывает TEST_INVALID(GetTestName(TEXT("Legs Leader Pose Component is not set")), FeetComponent->LeaderPoseComponent)
2059     Объявляет — UMaterialInterface* FeetMaterial = FeetComponent->GetMaterial(0);
2060     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Feet Material")), FeetMaterial)
2062     Если (TestUtils::IsOptimizedExport(ExportQuality))
2064       Вызывает TEST_EQUAL(GetTestName(TEXT("Feet BaseColor Resolution")), TestUtils::GetTextureResolution(FeetMaterial, TEXT("BaseColor")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Feet"), ExportQuality, TEXTVIEW("BaseColor")))
2065       Вызывает TEST_EQUAL(GetTestName(TEXT("Feet Normal Resolution")), TestUtils::GetTextureResolution(FeetMaterial, TEXT("Normal")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Feet"), ExportQuality, TEXTVIEW("Normal")))
2066       Вызывает TEST_EQUAL(GetTestName(TEXT("Feet Specular Resolution")), TestUtils::GetTextureResolution(FeetMaterial, TEXT("Specular")), TestUtils::GetTextureResolutionForQuality(TEXTVIEW("Feet"), ExportQuality, TEXTVIEW("Specular")))
2068     Иначе
2070       Вызывает TEST_EQUAL(GetTestName(TEXT("Feet AO Resolution")), TestUtils::GetTextureResolution(FeetMaterial, TEXT("AO")), 2048)
2071       Вызывает TEST_GREATER_EQUAL(GetTestName(TEXT("Feet Masks Resolution")), TestUtils::GetTextureResolution(FeetMaterial, TEXT("Masks")), 2048)
2072       Вызывает TEST_GREATER_EQUAL(GetTestName(TEXT("Feet normalmap Resolution")), TestUtils::GetTextureResolution(FeetMaterial, TEXT("normalmap")), 2048)
2077 Если (BaseTestName == TEXT("MetaHumans.Grooms.Hair"))
2079   Объявляет — UGroomComponent* HairComponent = TestUtils::GetComponentByName<UGroomComponent>(MetaHumanActor, TEXT("Hair"));
2080   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Hair Component")), HairComponent)
2081   Вызывает TEST_EQUAL(GetTestName(TEXT("Hair Component is child of Face")), HairComponent->GetAttachParent()->GetName(), TEXT("Face"))
2082   Вызывает TEST_EQUAL(GetTestName(TEXT("Hair Component Tick Group")), HairComponent->PrimaryComponentTick.TickGroup, ETickingGroup::TG_PrePhysics)
2083   Вызывает TEST_EQUAL(GetTestName(TEXT("Hair Component Local Bone")), HairComponent->SimulationSettings.SimulationSetup.LocalBone, TEXT("head"))
2084   Вызывает TEST_EQUAL(GetTestName(TEXT("Hair Component Attachment Name")), HairComponent->AttachmentName, TEXT("FACIAL_C_FacialRoot"))
2086   Если (HairComponent->GroomAsset || HairComponent->BindingAsset)
2088     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Hair GroomAsset")), HairComponent->GroomAsset.Get())
2089     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Hair BindingAsset")), HairComponent->BindingAsset.Get())
2090     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Hair Groom Binding")), HairComponent->BindingAsset.Get())
2091     Вызывает TEST_TRUE(GetTestName(TEXT("Hair Groom Binding name")), HairComponent->BindingAsset->GetName().StartsWith(HairComponent->GroomAsset->GetName()))
2095 Если (BaseTestName == TEXT("MetaHuman.Grooms.Beard"))
2097   Объявляет — UGroomComponent* BeardComponent = TestUtils::GetComponentByName<UGroomComponent>(MetaHumanActor, TEXT("Beard"));
2098   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Beard Component")), BeardComponent)
2099   Вызывает TEST_EQUAL(GetTestName(TEXT("Beard Component is child of Face")), BeardComponent->GetAttachParent()->GetName(), TEXT("Face"))
2100   Вызывает TEST_EQUAL(GetTestName(TEXT("Beard Component Tick Group")), BeardComponent->PrimaryComponentTick.TickGroup, ETickingGroup::TG_PrePhysics)
2101   Вызывает TEST_EQUAL(GetTestName(TEXT("Beard Component Local Bone")), BeardComponent->SimulationSettings.SimulationSetup.LocalBone, TEXT("head"))
2102   Вызывает TEST_EQUAL(GetTestName(TEXT("Beard Component Attachment Name")), BeardComponent->AttachmentName, TEXT("Facial_C_JAW"))
2104   Если (BeardComponent->GroomAsset || BeardComponent->BindingAsset)
2106     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Beard GroomAsset is valid")), BeardComponent->GroomAsset.Get())
2107     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Beard BindingAsset is valid")), BeardComponent->BindingAsset.Get())
2108     Вызывает TEST_TRUE("Beard Groom Binding name", BeardComponent->BindingAsset->GetName().StartsWith(BeardComponent->GroomAsset->GetName()))
2112 Если (BaseTestName == TEXT("MetaHumans.Grooms.Eyebrows"))
2114   Объявляет — UGroomComponent* EyebrowsComponent = TestUtils::GetComponentByName<UGroomComponent>(MetaHumanActor, TEXT("Eyebrows"));
2115   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Eyebrows Component")), EyebrowsComponent)
2116   Вызывает TEST_EQUAL(GetTestName(TEXT("Eyebrows Component is child of Face")), EyebrowsComponent->GetAttachParent()->GetName(), TEXT("Face"))
2117   Вызывает TEST_EQUAL(GetTestName(TEXT("Eyebrows Component Tick Group")), EyebrowsComponent->PrimaryComponentTick.TickGroup, ETickingGroup::TG_PrePhysics)
2118   Вызывает TEST_EQUAL(GetTestName(TEXT("Eyebrows Component Local Bone")), EyebrowsComponent->SimulationSettings.SimulationSetup.LocalBone, TEXT("root"))
2119   Вызывает TEST_EQUAL(GetTestName(TEXT("Eyebrows Component Attachment Name")), EyebrowsComponent->AttachmentName, TEXT("FACIAL_C_FacialRoot"))
2121   Если (EyebrowsComponent->GroomAsset || EyebrowsComponent->BindingAsset)
2123     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Eyebrows GroomAsset")), EyebrowsComponent->GroomAsset.Get())
2124     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Eyebrows BindingAsset is valid")), EyebrowsComponent->BindingAsset.Get())
2125     Вызывает TEST_TRUE(GetTestName(TEXT("Eyebrows Groom Binding name")), EyebrowsComponent->BindingAsset->GetName().StartsWith(EyebrowsComponent->GroomAsset->GetName()))
2129 Если (BaseTestName == TEXT("MetaHuman.Grooms.Eyelahes"))
2131   Объявляет — UGroomComponent* EyelashesComponent = TestUtils::GetComponentByName<UGroomComponent>(MetaHumanActor, TEXT("Eyelashes"));
2132   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Eyelashes Component")), EyelashesComponent)
2133   Вызывает TEST_EQUAL(GetTestName(TEXT("Eyelashes Component is child of Face")), EyelashesComponent->GetAttachParent()->GetName(), TEXT("Face"))
2134   Вызывает TEST_EQUAL(GetTestName(TEXT("Eyelashes Component Tick Group")), EyelashesComponent->PrimaryComponentTick.TickGroup, ETickingGroup::TG_PrePhysics)
2135   Вызывает TEST_EQUAL(GetTestName(TEXT("Eyelashes Component Local Bone")), EyelashesComponent->SimulationSettings.SimulationSetup.LocalBone, TEXT("root"))
2136   Вызывает TEST_EQUAL(GetTestName(TEXT("Eyelashes Component Attachment Name")), EyelashesComponent->AttachmentName, TEXT("FACIAL_C_FacialRoot"))
2138   Если (EyelashesComponent->GroomAsset || EyelashesComponent->BindingAsset)
2140     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Eyelashes GroomAsset")), EyelashesComponent->GroomAsset.Get())
2141     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Eyelashes BindingAsset")), EyelashesComponent->BindingAsset.Get())
2142     Вызывает TEST_TRUE(GetTestName(TEXT("Eyelashes Groom Binding name")), EyelashesComponent->BindingAsset->GetName().StartsWith(EyelashesComponent->GroomAsset->GetName()))
2146 Если (BaseTestName == TEXT("MetaHuman.Grooms.Mustache"))
2148   Объявляет — UGroomComponent* MustacheComponent = TestUtils::GetComponentByName<UGroomComponent>(MetaHumanActor, TEXT("Mustache"));
2149   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Mustache Component")), MustacheComponent)
2150   Вызывает TEST_EQUAL(GetTestName(TEXT("Mustache Component is child of Face")), MustacheComponent->GetAttachParent()->GetName(), TEXT("Face"))
2151   Вызывает TEST_EQUAL(GetTestName(TEXT("Mustache Component Tick Group")), MustacheComponent->PrimaryComponentTick.TickGroup, ETickingGroup::TG_PrePhysics)
2152   Вызывает TEST_EQUAL(GetTestName(TEXT("Mustache Component Local Bone")), MustacheComponent->SimulationSettings.SimulationSetup.LocalBone, TEXT("head"))
2153   Вызывает TEST_EQUAL(GetTestName(TEXT("Mustache Component Attachment Name")), MustacheComponent->AttachmentName, TEXT("FACIAL_C_LipUpper"))
2155   Если (MustacheComponent->GroomAsset || MustacheComponent->BindingAsset)
2157     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Mustache GroomAsset")), MustacheComponent->GroomAsset.Get())
2158     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Mustache BindingAsset")), MustacheComponent->BindingAsset.Get())
2159     Вызывает TEST_TRUE(GetTestName(TEXT("Mustache Groom Binding Name")), MustacheComponent->BindingAsset->GetName().StartsWith(MustacheComponent->GroomAsset->GetName()))
2163 Если (BaseTestName == TEXT("MetaHuman.Grooms.Fuzz"))
2165   Объявляет — UGroomComponent* FuzzComponent = TestUtils::GetComponentByName<UGroomComponent>(MetaHumanActor, TEXT("Fuzz"));
2166   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Fuzz Component is valid")), FuzzComponent)
2167   Вызывает TEST_EQUAL(GetTestName(TEXT("Fuzz Component is child of Face")), FuzzComponent->GetAttachParent()->GetName(), TEXT("Face"))
2168   Вызывает TEST_EQUAL(GetTestName(TEXT("Fuzz Component Tick Group")), FuzzComponent->PrimaryComponentTick.TickGroup, ETickingGroup::TG_PrePhysics)
2169   Вызывает TEST_EQUAL(GetTestName(TEXT("Fuzz Component Local Bone")), FuzzComponent->SimulationSettings.SimulationSetup.LocalBone, TEXT("root"))
2170   Вызывает TEST_EQUAL(GetTestName(TEXT("Fuzz Component Attachment Name")), FuzzComponent->AttachmentName, TEXT("FACIAL_C_FacialRoot"))
2172   Если (FuzzComponent->GroomAsset || FuzzComponent->BindingAsset)
2174     Вызывает TEST_FALSE(GetTestName(TEXT("Fuzz should not be in Optimized MetaHuman")), TestUtils::IsOptimizedExport(ExportQuality))
2175     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Fuzz GroomAsset")), FuzzComponent->GroomAsset.Get())
2176     Вызывает TEST_NOT_NULL(GetTestName(TEXT("Fuzz BindingAsset")), FuzzComponent->BindingAsset.Get())
2177     Вызывает TEST_TRUE(GetTestName(TEXT("Fuzz Groom Binding Name")), FuzzComponent->BindingAsset->GetName().StartsWith(FuzzComponent->GroomAsset->GetName()))
2181 Если (BaseTestName == TEXT("MetaHuman.LODSync"))
2183   Объявляет — ULODSyncComponent* LODSyncComponent = MetaHumanActor->FindComponentByClass<ULODSyncComponent>();
2184   Вызывает TEST_NOT_NULL(GetTestName(TEXT("LOD Sync Component is valid")), LODSyncComponent)
2186   Объявляет — const TestUtils::FLODSyncSettings& LODSyncSettings = TestUtils::GetLODSyncSettings(ExportQuality);
2189   Вызывает TEST_EQUAL(GetTestName(TEXT("LOD Sync Num LODs")), LODSyncComponent->NumLODs, TestUtils::GetNumLODsForQuality(ExportQuality, TEXT("Face")))
2190   Вызывает TEST_EQUAL(GetTestName(TEXT("LOD Sync Forced LOD")), LODSyncComponent->ForcedLOD, INDEX_NONE)
2191   Вызывает TEST_EQUAL(GetTestName(TEXT("LOD Sync Min LOD")), LODSyncComponent->MinLOD, 0)
2192   Вызывает TEST_EQUAL(GetTestName(TEXT("LOD Sync Num Component to Sync")), LODSyncComponent->ComponentsToSync.Num(), LODSyncSettings.NumComponentsToSync)
2193   Вызывает TEST_EQUAL(GetTestName(TEXT("LOD Sync Num Custom Mapping")), LODSyncComponent->CustomLODMapping.Num(), LODSyncSettings.NumCustomLODMapping)
2195   Перебор — for (const FComponentSync& CompSync : LODSyncComponent->ComponentsToSync)
2197     Объявляет — UActorComponent* Component = TestUtils::GetComponentByName<UActorComponent>(MetaHumanActor, CompSync.Name);
2198     Вызывает TEST_NOT_NULL(GetTestName(TEXT("LOD Sync Component to sync is valid")), Component)
2200     Объявляет — ESyncOption SyncOption = ESyncOption::Passive;
2201     Если (Component->GetName() == TEXT("Face") || Component->GetName() == TEXT("Body"))
2203       Записывает в SyncOption значение ESyncOption::Drive
2206     Вызывает TEST_EQUAL(GetTestName(TEXT("LOD Sync Option")), CompSync.SyncOption, SyncOption)
2210 Если (BaseTestName == TEXT("MetaHuman.Component"))
2212   Объявляет — UMetaHumanComponentUE* MetaHumanComponent = MetaHumanActor->FindComponentByClass<UMetaHumanComponentUE>();
2213   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Is valid")), MetaHumanComponent)
2216   Объявляет — auto GetComponentPropertyTestName = [GetTestName](FStringView PropertyName, FStringView TestName = TEXTVIEW("")) { return GetTestName(FString::Format(TEXT("MetaHuman Component {0} {1}"), {PropertyName, TestName})); };
2221   Объявляет — auto TestComponentProperty = [GetComponentPropertyTestName, MetaHumanComponent, Test]<typename PropertyType>(FStringView PropertyName, const PropertyType& ExpectedValue) { PropertyType PropertyValue; TEST_TRUE(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Property")), TestUtils::GetPropertyValue(MetaHumanComponent, PropertyName, PropertyValue)); TEST_EQUAL(GetComponentPropertyTestName(PropertyName), PropertyValue, ExpectedValue); return true; };
2231   Объявляет — auto TestComponentBodyPartProperty = [GetComponentPropertyTestName, MetaHumanComponent, Test](FStringView PropertyName, USkeletalMeshComponent* SkelMeshComp, const TestUtils::FClothingPostProcessAnimBPSettings& ExpectedSettings) { FMetaHumanCustomizableBodyPart BodyPartProperty; TEST_TRUE(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Property")), TestUtils::GetPropertyValue(MetaHumanComponent, PropertyName, BodyPartProperty)); TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Component Name")), BodyPartProperty.ComponentName, FString{ PropertyName }); TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("ControlRigLODThreshold")), BodyPartProperty.ControlRigLODThreshold, ExpectedSettings.ControlRigLODThreshold); TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("RigidBodyLODThreshold")), BodyPartProperty.RigidBodyLODThreshold, ExpectedSettings.RigidBodyLODThreshold); // Sanity check on the SkelMeshComponent and the SkeletalMesh TEST_NOT_NULL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Skel Mesh Component is valid")), SkelMeshComp); // The Body Part Skeletal Meshes are optional, so only test assets if the mesh is set if (USkeletalMesh* SkelMesh = SkelMeshComp->GetSkeletalMeshAsset()) { if (TSubclassOf<UAnimInstance> PostProcessAnimBPClass = SkelMesh->GetPostProcessAnimBlueprint()) { UAnimInstance* PostProcessAnimInstance = PostProcessAnimBPClass->GetDefaultObject<UAnimInstance>(); TEST_NOT_NULL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Post Process AnimBP")), PostProcessAnimInstance); UPhysicsAsset* OverridePhysicsAsset = nullptr; TEST_TRUE(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Override Physics Asset Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::OverridePhysicsAssetPropertyName, OverridePhysicsAsset)); TSubclassOf<UControlRig> ControlRigClass = nullptr; TEST_TRUE(GetComponentPropertyTestName(PropertyName, TEXT("Control Rig Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::ControlRigClassPropertyName, ControlRigClass)); TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("PhsyicsAsset")), BodyPartProperty.PhysicsAsset.Get(), OverridePhysicsAsset); TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("ControlRigClass")), BodyPartProperty.ControlRigClass, ControlRigClass); } } else { TEST_NULL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("ControlRigClass")), BodyPartProperty.ControlRigClass); TEST_NULL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("PhysicsAsset")), BodyPartProperty.PhysicsAsset); } return true; };
2270   Объявляет — USkeletalMesh* BodySkeletalMesh = BodyComponent->GetSkeletalMeshAsset();
2271   Вызывает TEST_NOT_NULL(GetTestName(TEXT("Body Skeletal Mesh is valid")), BodySkeletalMesh)
2273   Объявляет — TSoftClassPtr<UAnimInstance> BodyPartsPostProcessAnimBP;
2274   Вызывает TEST_TRUE(GetComponentPropertyTestName(TEXTVIEW("PostProcessAnimBP")), TestUtils::GetPropertyValue(MetaHumanComponent, TestUtils::FMetaHumanComponentPropertyNames::PostProcessAnimBP, BodyPartsPostProcessAnimBP))
2275   Вызывает TEST_EQUAL(GetComponentPropertyTestName(TEXTVIEW("PostProcessAnimBP"), TEXTVIEW("Has Correct Name")), BodyPartsPostProcessAnimBP.GetAssetName(), FString{ TEXT("ABP_Clothing_PostProcess_C") })
2277   Объявляет — const TestUtils::FFacePostProcessAnimBPSettings& FacePostProcessAnimBPSettings = TestUtils::GetFacePostProcessAnimBPSettings(ExportQuality);
2278   Объявляет — const TestUtils::FBodyPostProcessAnimBPSettings& BodyPostProcessAnimBPSettings = TestUtils::GetBodyPostProcessAnimBPSettings(ExportQuality);
2280   Вызывает TestComponentProperty(TestUtils::FMetaHumanComponentPropertyNames::BodyType, TestUtils::GetBodyTypeFromMeshName(BodySkeletalMesh->GetName()))
2281   Вызывает TestComponentProperty(TestUtils::FMetaHumanComponentPropertyNames::EnableBodyCorrectives, BodyPostProcessAnimBPSettings.bEnableBodyCorrectives)
2282   Вызывает TestComponentProperty(TestUtils::FMetaHumanComponentPropertyNames::FaceComponentName, FString{TEXT("Face")})
2283   Вызывает TestComponentProperty(TestUtils::FMetaHumanComponentPropertyNames::RigLogicThreshold, FacePostProcessAnimBPSettings.RigLogicLODTheshold)
2284   Вызывает TestComponentProperty(TestUtils::FMetaHumanComponentPropertyNames::EnableNeckCorrectives, FacePostProcessAnimBPSettings.bEnableNeckCorrectives)
2285   Вызывает TestComponentProperty(TestUtils::FMetaHumanComponentPropertyNames::NeckCorrectivesLODThreshold, FacePostProcessAnimBPSettings.NeckCorrectivesLODThreshold)
2286   Вызывает TestComponentProperty(TestUtils::FMetaHumanComponentPropertyNames::EnableNeckProcControlRig, FacePostProcessAnimBPSettings.bEnableNeckProceduralControlRig)
2287   Вызывает TestComponentProperty(TestUtils::FMetaHumanComponentPropertyNames::NeckProcControlRigLODThreshold, FacePostProcessAnimBPSettings.NeckProceduralControlRigLODThreshold)
2289   Объявляет — const TestUtils::FClothingPostProcessAnimBPSettings TorsoPostProcessAnimBPSettings = TestUtils::GetClothingPostProcessAnimBPSettings(TestUtils::FMetaHumanComponentPropertyNames::Torso, ExportQuality);
2290   Объявляет — const TestUtils::FClothingPostProcessAnimBPSettings LegsPostProcessAnimBPSettings = TestUtils::GetClothingPostProcessAnimBPSettings(TestUtils::FMetaHumanComponentPropertyNames::Legs, ExportQuality);
2291   Объявляет — const TestUtils::FClothingPostProcessAnimBPSettings FeetPostProcessAnimBPSettings = TestUtils::GetClothingPostProcessAnimBPSettings(TestUtils::FMetaHumanComponentPropertyNames::Feet, ExportQuality);
2293   Вызывает TestComponentBodyPartProperty(TestUtils::FMetaHumanComponentPropertyNames::Torso, TorsoComponent, TorsoPostProcessAnimBPSettings)
2294   Вызывает TestComponentBodyPartProperty(TestUtils::FMetaHumanComponentPropertyNames::Legs, LegsComponent, LegsPostProcessAnimBPSettings)
2295   Вызывает TestComponentBodyPartProperty(TestUtils::FMetaHumanComponentPropertyNames::Feet, FeetComponent, FeetPostProcessAnimBPSettings)
```

<a id="sym-506223"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1117 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890302(const FString& InTestName)
```

Лямбда AST · строки 1117–1119

```
1116 Захват лямбды — [&ExportQuality, &MetaHumanName]
1118 Возвращает FString::Format(TEXT("{0}: {1} {2}"), {MetaHumanName, ExportQuality, InTestName})
```

<a id="sym-506224"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1215 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890402(const FString& BaseTestName, const USkeletalBodySetup* BodySetup)
```

Лямбда AST · строки 1215–1217

```
1214 Захват лямбды — [&GetTestName]
1216 Возвращает GetTestName(FString::Format(TEXT("Body Physics Asset {0} for bone {1}"), {BaseTestName, BodySetup->BoneName.ToString()}))
```

<a id="sym-506225"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1403 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890502(const FString& InBaseTestName)
```

Лямбда AST · строки 1403–1405

```
1402 Захват лямбды — [&GetTestName, FaceSkeleton, MorphTarget]
1404 Возвращает FString::Format(TEXT("Face Skeleton '{0}' Morph Target '{1}' {2}"), {FaceSkeleton->GetName(), MorphTarget->GetName(), InBaseTestName})
```

<a id="sym-506226"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890602

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1426 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890602(const FString& InBaseTestName)
```

Лямбда AST · строки 1426–1428

```
1425 Захват лямбды — [&GetTestName, FaceSkeleton, &RawControlName]
1427 Возвращает GetTestName(FString::Format(TEXT("Face Skeleton '{0}' Raw Control '{1}' {2}"), {FaceSkeleton->GetName(), RawControlName, InBaseTestName}))
```

<a id="sym-506227"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890702

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1458 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890702(const FString& ControlTestName)
```

Лямбда AST · строки 1458–1460

```
1457 Захват лямбды — [&GetTestName, &GUIControlName]
1459 Возвращает GetTestName(FString::Format(TEXT("Face Board ControlRig Control '{0}' {1}"), {GUIControlName, ControlTestName}))
```

<a id="sym-506228"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890802

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1465 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890802(const FRigControlElement* CandidateControl)
```

Лямбда AST · строки 1465–1467

```
1464 Захват лямбды — [&GUIControlName]
1466 Возвращает CandidateControl->GetName() == GUIControlName
```

<a id="sym-506229"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890902

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1501 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890902(const FString& InBaseTestName)
```

Лямбда AST · строки 1501–1503

```
1500 Захват лямбды — [&GetTestName, FaceSkeleton, &AnimatedMapName]
1502 Возвращает GetTestName(FString::Format(TEXT("Face Skeleton '{0}' Animated Map '{1}' {2}"), {FaceSkeleton->GetName(), AnimatedMapName, InBaseTestName}))
```

<a id="sym-506230"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890a02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1522 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890a02(const FMeshBoneInfo& CandidateMeshBoneInfo)
```

Лямбда AST · строки 1522–1524

```
1521 Захват лямбды — [&JointName]
1523 Возвращает CandidateMeshBoneInfo.Name.ToString() == JointName
```

<a id="sym-506231"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890b02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1527 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890b02(const FString& InBaseTestName)
```

Лямбда AST · строки 1527–1529

```
1526 Захват лямбды — [&GetTestName, FaceSkeleton, &JointName]
1528 Возвращает FString::Format(TEXT("Face Skeleton '{0}' Bone Name '{1}' {2}"), {FaceSkeleton->GetName(), JointName, InBaseTestName})
```

<a id="sym-506232"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890c02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1874 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890c02(USkeletalMesh* InSkeletalMesh, FStringView InPartName, const TestUtils::FClothingPostProcessAnimBPSettings& PostProcessAnimBPSettings)
```

Лямбда AST · строки 1874–1936

```
1873 Захват лямбды — [this, Test, &ExportQuality, &GetTestName]
1875 Объявляет — auto GetPostProcessTestName = [InPartName, &GetTestName](const FString& InTest) { return GetTestName(FString::Format(TEXT("{0} Post Process AnimBP {1}"), {InPartName, InTest})); };
1880 Вызывает TEST_EQUAL(GetPostProcessTestName(TEXT("LOD Threshold")), InSkeletalMesh->GetPostProcessAnimGraphLODThreshold(), PostProcessAnimBPSettings.LODThreshold)
1882 Если (TSubclassOf<UAnimInstance> PostProcessAnimBPClass = InSkeletalMesh->GetPostProcessAnimBlueprint())
1885   Объявляет — UAnimBlueprint* PostProcessAnimBP = Cast<UAnimBlueprint>(PostProcessAnimBPClass->ClassGeneratedBy);
1886   Вызывает TEST_NOT_NULL(GetPostProcessTestName(TEXT("Valid")), PostProcessAnimBP)
1888   Объявляет — FString BodyTypeName;
1889   Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Get Body Type Name")), TestUtils::GetBodyTypeNameFromMeshName(InSkeletalMesh->GetName(), BodyTypeName))
1891   Вызывает TEST_EQUAL(GetPostProcessTestName(TEXT("Parent Class")), UAnimBlueprint::GetParentAnimBlueprint(PostProcessAnimBP)->GetName(), TEXT("ABP_Clothing_PostProcess"))
1893   Вызывает TEST_NOT_NULL(GetPostProcessTestName(TEXT("Target Skeleton ")), PostProcessAnimBP->TargetSkeleton.Get())
1894   Вызывает TEST_SAME_PTR(GetPostProcessTestName(TEXT("Target Skeleton is same as Skeleton")), PostProcessAnimBP->TargetSkeleton.Get(), InSkeletalMesh->GetSkeleton())
1896   Объявляет — UAnimInstance* PostProcessAnimInstance = PostProcessAnimBPClass->GetDefaultObject<UAnimInstance>();
1897   Вызывает TEST_NOT_NULL(GetPostProcessTestName(TEXT("Instance")), PostProcessAnimInstance)
1899   Объявляет — bool bEnableRigidBodySimulation = false;
1900   Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Enable Rigid Body Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::bEnableRigidBodySimulationPropertyName, bEnableRigidBodySimulation))
1901   Вызывает TEST_EQUAL(GetPostProcessTestName(TEXT("Enable Rigid Body")), bEnableRigidBodySimulation, PostProcessAnimBPSettings.bEnableRigidBodySimulation)
1903   Объявляет — int32 RigidBodyLODThreshold = INDEX_NONE;
1904   Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Rigid Body LOD Threshold Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::RigidBodyLODThresholdPropertyName, RigidBodyLODThreshold))
1905   Вызывает TEST_EQUAL(GetPostProcessTestName(TEXT("Rigid Body LOD Threshold")), RigidBodyLODThreshold, PostProcessAnimBPSettings.RigidBodyLODThreshold)
1907   Объявляет — bool bEnableControlRig = false;
1908   Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Enable Control Rig Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::bEnableControlRigPropertyName, bEnableControlRig))
1909   Вызывает TEST_EQUAL(GetPostProcessTestName(TEXT("Enable Control Rig")), bEnableControlRig, PostProcessAnimBPSettings.bEnableControlRig)
1911   Объявляет — int32 ControlRigLODThreshold = INDEX_NONE;
1912   Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Control Rig LOD Threshold Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::ControlRigLODThresholdPropertyName, ControlRigLODThreshold))
1913   Вызывает TEST_EQUAL(GetPostProcessTestName(TEXT("Control Rig LOD Threshold")), ControlRigLODThreshold, PostProcessAnimBPSettings.ControlRigLODThreshold)
1915   Объявляет — TSubclassOf<UControlRig> ControlRigClass = nullptr;
1916   Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Control Rig Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::ControlRigClassPropertyName, ControlRigClass))
1918   Объявляет — UPhysicsAsset* OverridePhysicsAsset = nullptr;
1919   Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Override Physics Asset Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::OverridePhysicsAssetPropertyName, OverridePhysicsAsset))
1921   Если (ControlRigClass != nullptr)
1924     Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Control Rig Class Name Suffix")), ControlRigClass->GetName().EndsWith(TEXT("_CtrlRig_C")))
1927   Если (OverridePhysicsAsset != nullptr)
1930     Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Override Physics Asset Name Prefix")), OverridePhysicsAsset->GetName().StartsWith(BodyTypeName))
1931     Вызывает TEST_TRUE(GetPostProcessTestName(TEXT("Override Physics Asset Name Suffix")), OverridePhysicsAsset->GetName().EndsWith(TEXT("_Physics")))
1935 Возвращает true
```

<a id="sym-506233"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890c02::__anon42e094890d02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 1876 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890c02::__anon42e094890d02(const FString& InTest)
```

Лямбда AST · строки 1876–1878

```
1875 Захват лямбды — [InPartName, &GetTestName]
1877 Возвращает GetTestName(FString::Format(TEXT("{0} Post Process AnimBP {1}"), {InPartName, InTest}))
```

<a id="sym-506234"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890e02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 2217 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890e02(FStringView PropertyName, FStringView TestName = TEXTVIEW(""))
```

Лямбда AST · строки 2217–2219

```
2216 Захват лямбды — [GetTestName]
2218 Возвращает GetTestName(FString::Format(TEXT("MetaHuman Component {0} {1}"), {PropertyName, TestName}))
```

<a id="sym-506235"></a>

## UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890f02

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 2232 · function

```
UE::MetaHuman::FValidateMetaHumanCommand::Update::__anon42e094890f02(FStringView PropertyName, USkeletalMeshComponent* SkelMeshComp, const TestUtils::FClothingPostProcessAnimBPSettings& ExpectedSettings)
```

Лямбда AST · строки 2232–2268

```
2231 Захват лямбды — [GetComponentPropertyTestName, MetaHumanComponent, Test]
2233 Объявляет — FMetaHumanCustomizableBodyPart BodyPartProperty;
2234 Вызывает TEST_TRUE(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Property")), TestUtils::GetPropertyValue(MetaHumanComponent, PropertyName, BodyPartProperty))
2236 Вызывает TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Component Name")), BodyPartProperty.ComponentName, FString{ PropertyName })
2237 Вызывает TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("ControlRigLODThreshold")), BodyPartProperty.ControlRigLODThreshold, ExpectedSettings.ControlRigLODThreshold)
2238 Вызывает TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("RigidBodyLODThreshold")), BodyPartProperty.RigidBodyLODThreshold, ExpectedSettings.RigidBodyLODThreshold)
2241 Вызывает TEST_NOT_NULL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Skel Mesh Component is valid")), SkelMeshComp)
2244 Если (USkeletalMesh* SkelMesh = SkelMeshComp->GetSkeletalMeshAsset())
2246   Если (TSubclassOf<UAnimInstance> PostProcessAnimBPClass = SkelMesh->GetPostProcessAnimBlueprint())
2248     Объявляет — UAnimInstance* PostProcessAnimInstance = PostProcessAnimBPClass->GetDefaultObject<UAnimInstance>();
2249     Вызывает TEST_NOT_NULL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Post Process AnimBP")), PostProcessAnimInstance)
2251     Объявляет — UPhysicsAsset* OverridePhysicsAsset = nullptr;
2252     Вызывает TEST_TRUE(GetComponentPropertyTestName(PropertyName, TEXTVIEW("Override Physics Asset Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::OverridePhysicsAssetPropertyName, OverridePhysicsAsset))
2254     Объявляет — TSubclassOf<UControlRig> ControlRigClass = nullptr;
2255     Вызывает TEST_TRUE(GetComponentPropertyTestName(PropertyName, TEXT("Control Rig Property")), TestUtils::GetPropertyValue(PostProcessAnimInstance, TestUtils::FClothingPostProcessAnimBPSettings::ControlRigClassPropertyName, ControlRigClass))
2257     Вызывает TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("PhsyicsAsset")), BodyPartProperty.PhysicsAsset.Get(), OverridePhysicsAsset)
2258     Вызывает TEST_EQUAL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("ControlRigClass")), BodyPartProperty.ControlRigClass, ControlRigClass)
2261 Иначе
2263   Вызывает TEST_NULL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("ControlRigClass")), BodyPartProperty.ControlRigClass)
2264   Вызывает TEST_NULL(GetComponentPropertyTestName(PropertyName, TEXTVIEW("PhysicsAsset")), BodyPartProperty.PhysicsAsset)
2267 Возвращает true
```

<a id="sym-506236"></a>

## UE::MetaHuman::TestUtils::AddValidateMetaHumanLatentCommands

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 2304 · function

```
void UE::MetaHuman::TestUtils::AddValidateMetaHumanLatentCommands(const FMetaHumanImportDescription & InImportDescription)
```

AST · строки 2304–2310

```
2306 Перебор — for (const FString& TestName : GenerateTestNames(InImportDescription.CharacterName))
2308   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FValidateMetaHumanCommand(TestName, InImportDescription))
```

<a id="sym-506237"></a>

## UE::MetaHuman::FMetaHumanProjectUtilsExporterTest::GetTests

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 2314 · function

```
void UE::MetaHuman::FMetaHumanProjectUtilsExporterTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 2314–2323

```
2316 Объявляет — const TArray<FInstalledMetaHuman> InstalledMetaHumans = FMetaHumanProjectUtilities::GetInstalledMetaHumans();
2317 Перебор — for (const FInstalledMetaHuman& InstalledMetaHuman : InstalledMetaHumans)
2319   Обновляет OutTestCommands операцией += с TestUtils::GenerateTestNames(InstalledMetaHuman.GetName())
2322 Записывает в OutBeautifiedNames значение OutTestCommands
```

<a id="sym-506238"></a>

## UE::MetaHuman::FMetaHumanProjectUtilsExporterTest::RunTest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/MetaHumanValidationTests.cpp, строка 2325 · function

```
bool UE::MetaHuman::FMetaHumanProjectUtilsExporterTest::RunTest(const FString & InParams)
```

AST · строки 2325–2330

```
2328 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FValidateMetaHumanCommand(InParams, FMetaHumanImportDescription{}))
2329 Возвращает true
```

<a id="sym-506239"></a>

## UE::MetaHuman::Test::GenerateReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 24 · function

```
UMetaHumanAssetReport * UE::MetaHuman::Test::GenerateReport()
```

AST · строки 24–29

```
26 Объявляет — UMetaHumanAssetReport* Report = NewObject<UMetaHumanAssetReport>();
27 Вызывает Report->SetSilent(true)
28 Возвращает Report
```

<a id="sym-506240"></a>

## UE::MetaHuman::Test::GenerateRootObject

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 31 · function

```
USkeletalMesh * UE::MetaHuman::Test::GenerateRootObject()
```

AST · строки 31–38

```
33 Объявляет — UPackage* TestSkelMeshPackage = NewObject<UPackage>(nullptr, TEXT("/Test/Clothing/TestClothingItem/TestClothingItem"));
34 Операция — USkeletalMesh* SkelMesh(NewObject<USkeletalMesh>(TestSkelMeshPackage, FName(TEXT("TestClothingItem")), RF_Public | RF_Standalone))
36 Вызывает IAssetRegistry::Get()->AddPath(TEXT("/Test/Clothing/TestClothingItem/TestClothingItem"))
37 Возвращает SkelMesh
```

<a id="sym-506241"></a>

## UE::MetaHuman::Test::GenerateSkelMesh

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 40 · function

```
USkeletalMesh * UE::MetaHuman::Test::GenerateSkelMesh(FString Name)
```

AST · строки 40–45

```
42 Объявляет — UPackage* TestSkelMeshPackage = NewObject<UPackage>(nullptr, *(FString(TEXT("/Test/Clothing/TestClothingItem/TestClothingItem")) / Name));
43 Операция — USkeletalMesh* SkelMesh(NewObject<USkeletalMesh>(TestSkelMeshPackage, FName(Name), RF_Public | RF_Standalone))
44 Возвращает SkelMesh
```

<a id="sym-506242"></a>

## UE::MetaHuman::Test::GenerateStaticMesh

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 47 · function

```
UStaticMesh * UE::MetaHuman::Test::GenerateStaticMesh(FString Name)
```

AST · строки 47–52

```
49 Объявляет — UPackage* TestSkelMeshPackage = NewObject<UPackage>(nullptr, *(FString(TEXT("/Test/Clothing/TestClothingItem/TestClothingItem")) / Name));
50 Операция — UStaticMesh* StaticMesh(NewObject<UStaticMesh>(TestSkelMeshPackage, FName(Name), RF_Public | RF_Standalone))
51 Возвращает StaticMesh
```

<a id="sym-506243"></a>

## UE::MetaHuman::Test::GenerateMaterial

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 54 · function

```
UMaterialInterface * UE::MetaHuman::Test::GenerateMaterial(FString Name)
```

AST · строки 54–59

```
56 Объявляет — UPackage* TestMaterialPackage = NewObject<UPackage>(nullptr, *(FString(TEXT("/Test/Clothing/TestClothingItem/TestClothingItem")) / Name));
57 Операция — UMaterial* Material(NewObject<UMaterial>(TestMaterialPackage, FName(Name), RF_Public | RF_Standalone))
58 Возвращает Material
```

<a id="sym-506244"></a>

## FTestClothingMaterialsMissing::RunTest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 67 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestClothingMaterialsMissing,"MetaHumanSDK.VerifyMetaHumanSkeletalClothing.Materials.Missing",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FTestClothingMaterialsMissing::RunTest(const FString & Parameters)
```

AST · строки 67–105

```
69 Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> Report(Test::GenerateReport());
70 Объявляет — TStrongObjectPtr<USkeletalMesh> RootItem(Test::GenerateRootObject());
71 Объявляет — TStrongObjectPtr<USkeletalMesh> SkelMeshPart(Test::GenerateSkelMesh(TEXT("SK_TestSkelMesh")));
72 Объявляет — TStrongObjectPtr<UStaticMesh> StaticMeshPart(Test::GenerateStaticMesh(TEXT("SM_TestStaticMesh")));
73 Объявляет — TStrongObjectPtr<USkeletalMesh> ResizingSourcePart(Test::GenerateSkelMesh(TEXT("BodyA_CombinedSkelMesh")));
76 Вызывает SkelMeshPart->SetMaterials({})
77 Вызывает StaticMeshPart->SetStaticMaterials({})
78 Вызывает ResizingSourcePart->SetMaterials({})
79 Вызывает UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets(RootItem.Get(), Report.Get())
81 Если (Algo::AllOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() != TEXT("SK_TestSkelMesh has not got any Materials assigned"); }))
86   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Expected to find missing materials warning for Skeletal Mesh, but none was emitted")
89 Если (Algo::AllOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() != TEXT("SM_TestStaticMesh has not got any Materials assigned"); }))
94   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Expected to find missing materials warning for Static Mesh, but none was emitted")
97 Если (Algo::AnyOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() == TEXT("BodyA_CombinedSkelMesh has not got any Materials assigned"); }))
102   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Unexpected missing materials warning emitted for resizing source mesh")
104 Возвращает true
```

<a id="sym-506245"></a>

## FTestClothingMaterialsMissing::RunTest::__anonce42cc400102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 82 · function

```
FTestClothingMaterialsMissing::RunTest::__anonce42cc400102(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — []
83 Возвращает Item.Message.ToString() != TEXT("SK_TestSkelMesh has not got any Materials assigned")
```

<a id="sym-506246"></a>

## FTestClothingMaterialsMissing::RunTest::__anonce42cc400202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 90 · function

```
FTestClothingMaterialsMissing::RunTest::__anonce42cc400202(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — []
91 Возвращает Item.Message.ToString() != TEXT("SM_TestStaticMesh has not got any Materials assigned")
```

<a id="sym-506247"></a>

## FTestClothingMaterialsMissing::RunTest::__anonce42cc400302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 98 · function

```
FTestClothingMaterialsMissing::RunTest::__anonce42cc400302(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает Item.Message.ToString() == TEXT("BodyA_CombinedSkelMesh has not got any Materials assigned")
```

<a id="sym-506248"></a>

## FTestClothingMaterialsUnset::RunTest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 110 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestClothingMaterialsUnset,"MetaHumanSDK.VerifyMetaHumanSkeletalClothing.Materials.Unset",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FTestClothingMaterialsUnset::RunTest(const FString & Parameters)
```

AST · строки 110–152

```
112 Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> Report(Test::GenerateReport());
113 Объявляет — TStrongObjectPtr<USkeletalMesh> RootItem(Test::GenerateRootObject());
114 Объявляет — TStrongObjectPtr<USkeletalMesh> SkelMeshPart(Test::GenerateSkelMesh(TEXT("SK_TestSkelMesh")));
115 Объявляет — TStrongObjectPtr<UStaticMesh> StaticMeshPart(Test::GenerateStaticMesh(TEXT("SM_TestStaticMesh")));
116 Объявляет — TStrongObjectPtr<USkeletalMesh> ResizingSourcePart(Test::GenerateSkelMesh(TEXT("BodyA_CombinedSkelMesh")));
119 Объявляет — TArray<FSkeletalMaterial> SkelMeshMaterials;
120 Вызывает SkelMeshMaterials.Add({nullptr, FName(TEXT("EmptyMaterialSlot"))})
121 Вызывает SkelMeshPart->SetMaterials(SkelMeshMaterials)
122 Объявляет — TArray<FStaticMaterial> StaticMaterials;
123 Вызывает StaticMaterials.Add({nullptr, FName(TEXT("EmptyMaterialSlot"))})
124 Вызывает StaticMeshPart->SetStaticMaterials(StaticMaterials)
125 Вызывает ResizingSourcePart->SetMaterials(SkelMeshMaterials)
126 Вызывает UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets(RootItem.Get(), Report.Get())
128 Если (Algo::AllOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() != TEXT("SK_TestSkelMesh has not got any Materials assigned"); }))
133   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Expected to find missing materials warning for Skeletal Mesh, but none was emitted")
136 Если (Algo::AllOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() != TEXT("SM_TestStaticMesh has not got any Materials assigned"); }))
141   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Expected to find missing materials warning for Static Mesh, but none was emitted")
144 Если (Algo::AnyOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() == TEXT("BodyA_CombinedSkelMesh has not got any Materials assigned"); }))
149   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Unexpected missing materials warning emitted for resizing source mesh")
151 Возвращает true
```

<a id="sym-506249"></a>

## FTestClothingMaterialsUnset::RunTest::__anonce42cc400402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 129 · function

```
FTestClothingMaterialsUnset::RunTest::__anonce42cc400402(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — []
130 Возвращает Item.Message.ToString() != TEXT("SK_TestSkelMesh has not got any Materials assigned")
```

<a id="sym-506250"></a>

## FTestClothingMaterialsUnset::RunTest::__anonce42cc400502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 137 · function

```
FTestClothingMaterialsUnset::RunTest::__anonce42cc400502(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — []
138 Возвращает Item.Message.ToString() != TEXT("SM_TestStaticMesh has not got any Materials assigned")
```

<a id="sym-506251"></a>

## FTestClothingMaterialsUnset::RunTest::__anonce42cc400602

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 145 · function

```
FTestClothingMaterialsUnset::RunTest::__anonce42cc400602(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — []
146 Возвращает Item.Message.ToString() == TEXT("BodyA_CombinedSkelMesh has not got any Materials assigned")
```

<a id="sym-506252"></a>

## FTestClothingMaterialsPresent::RunTest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 157 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestClothingMaterialsPresent,"MetaHumanSDK.VerifyMetaHumanSkeletalClothing.Materials.Present",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FTestClothingMaterialsPresent::RunTest(const FString & Parameters)
```

AST · строки 157–199

```
159 Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> Report(Test::GenerateReport());
160 Объявляет — TStrongObjectPtr<USkeletalMesh> RootItem(Test::GenerateRootObject());
161 Объявляет — TStrongObjectPtr<USkeletalMesh> SkelMeshPart(Test::GenerateSkelMesh(TEXT("SK_TestSkelMesh")));
162 Объявляет — TStrongObjectPtr<UStaticMesh> StaticMeshPart(Test::GenerateStaticMesh(TEXT("SM_TestStaticMesh")));
163 Объявляет — TStrongObjectPtr<USkeletalMesh> ResizingSourcePart(Test::GenerateSkelMesh(TEXT("BodyA_CombinedSkelMesh")));
166 Объявляет — TArray<FSkeletalMaterial> SkelMeshMaterials;
167 Вызывает SkelMeshMaterials.Add({Test::GenerateMaterial(TEXT("M_SkelMeshMaterial")), FName(TEXT("TestMaterialSlot"))})
168 Вызывает SkelMeshPart->SetMaterials(SkelMeshMaterials)
169 Объявляет — TArray<FStaticMaterial> StaticMaterials;
170 Вызывает StaticMaterials.Add({Test::GenerateMaterial(TEXT("M_StaticMeshMaterial")), FName(TEXT("TestMaterialSlot"))})
171 Вызывает StaticMeshPart->SetStaticMaterials(StaticMaterials)
172 Вызывает ResizingSourcePart->SetMaterials(SkelMeshMaterials)
173 Вызывает UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets(RootItem.Get(), Report.Get())
175 Если (Algo::AnyOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() == TEXT("SK_TestSkelMesh has not got any Materials assigned"); }))
180   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Unexpected missing materials warning emitted for  Skeletal Mesh")
183 Если (Algo::AnyOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() == TEXT("SM_TestStaticMesh has not got any Materials assigned"); }))
188   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Unexpected missing materials warning emitted for Static Mesh")
191 Если (Algo::AnyOf(Report->Warnings, [](const FMetaHumanAssetReportItem& Item) { return Item.Message.ToString() == TEXT("BodyA_CombinedSkelMesh has not got any Materials assigned"); }))
196   Вызывает UE_LOGFMT(LogMetaHumanSDK, Error, "Unexpected missing materials warning emitted for resizing source mesh")
198 Возвращает true
```

<a id="sym-506253"></a>

## FTestClothingMaterialsPresent::RunTest::__anonce42cc400702

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 176 · function

```
FTestClothingMaterialsPresent::RunTest::__anonce42cc400702(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — []
177 Возвращает Item.Message.ToString() == TEXT("SK_TestSkelMesh has not got any Materials assigned")
```

<a id="sym-506254"></a>

## FTestClothingMaterialsPresent::RunTest::__anonce42cc400802

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 184 · function

```
FTestClothingMaterialsPresent::RunTest::__anonce42cc400802(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — []
185 Возвращает Item.Message.ToString() == TEXT("SM_TestStaticMesh has not got any Materials assigned")
```

<a id="sym-506255"></a>

## FTestClothingMaterialsPresent::RunTest::__anonce42cc400902

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Tests/VerifyMetaHumanSkeletalClothingTests.cpp, строка 192 · function

```
FTestClothingMaterialsPresent::RunTest::__anonce42cc400902(const FMetaHumanAssetReportItem& Item)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — []
193 Возвращает Item.Message.ToString() == TEXT("BodyA_CombinedSkelMesh has not got any Materials assigned")
```

<a id="sym-506256"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 51 · function

```
UE::MetaHuman::SMetaHumanManagerWindow::SLATE_BEGIN_ARGS(SMetaHumanManagerWindow)
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-506257"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 54 · function

```
UE::MetaHuman::SMetaHumanManagerWindow::SLATE_END_ARGS()
```

Границы Ctags · строки 54–107

```
58 Вызывает AnalyticsEvent(TEXT("ManagerShown"))
60 Вызывает SWindow::Construct( SWindow::FArguments() .Title(LOCTEXT("MetaHumanManagerTitle", "MetaHuman Manager")) .SupportsMinimize(true) .SupportsMaximize(true) .ClientSize(FMetaHumanStyleSet::Get().GetVector("MetaHumanManager.WindowSize")) .MinWidth(FMetaHumanStyleSet::Get().GetFloat("MetaHumanManager.WindowMinWidth")) .MinHeight(FMetaHumanStyleSet::Get().GetFloat("MetaHumanManager.WindowMinHeight")) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SMetaHumanManagerWindow::GetMainSwitcherIndex) + SWidgetSwitcher::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SPackagingInstructions) ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MinWidth(FMetaHumanStyleSet::Get().GetFloat("MetaHumanManager.NavigationWidth")) [ SAssignNew(Navigation, SAssetGroupNavigation) .OnNavigate(FOnNavigate::CreateSP(this, &SMetaHumanManagerWindow::OnNavigationChanged)) ] + SHorizontalBox::Slot() .AutoWidth() .FillContentWidth(1) .Padding(FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.ItemViewPadding")) [ SAssignNew(ItemView, SAssetGroupItemView) .EnablePackageButton(this, &SMetaHumanManagerWindow::EnablePackageButton) .VerifyButtonText(this, &SMetaHumanManagerWindow::GetVerifyButtonText) .PackageButtonText(this, &SMetaHumanManagerWindow::GetPackageButtonText) .OnVerify(FOnVerify::CreateSP(this, &SMetaHumanManagerWindow::VerifyItems)) .OnPackage(FOnPackage::CreateSP(this, &SMetaHumanManagerWindow::PackageItems)) ] ] ] )
106 Вызывает Refresh()
```

<a id="sym-506258"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::OnIsActiveChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 109 · function

```
bool UE::MetaHuman::SMetaHumanManagerWindow::OnIsActiveChanged(const FWindowActivateEvent & ActivateEvent)
```

AST · строки 109–118

```
113 Если (!IsActive() && ActivateEvent.GetActivationType() != FWindowActivateEvent::EA_Deactivate)
115   Вызывает Refresh()
117 Возвращает SWindow::OnIsActiveChanged(ActivateEvent)
```

<a id="sym-506259"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::SelectAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 126 · function

```
void UE::MetaHuman::SMetaHumanManagerWindow::SelectAsset(const FAssetData & Asset)
```

AST · строки 126–133

```
128 Вызывает Refresh()
129 Если (Navigation.IsValid() && Asset.IsValid())
131   Вызывает Navigation->SelectAsset(Asset)
```

<a id="sym-506260"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::GetMainSwitcherIndex

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 136 · function

```
int UE::MetaHuman::SMetaHumanManagerWindow::GetMainSwitcherIndex() const
```

Выбирает возвращаемое выражение по условию bHasItems. При истинном условии вычисляется 1, при ложном — 0.

AST · строки 136–139

```
138 Возвращает bHasItems ? 1 : 0
```

<a id="sym-506261"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::EnablePackageButton

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 141 · function

```
bool UE::MetaHuman::SMetaHumanManagerWindow::EnablePackageButton() const
```

AST · строки 141–147

```
143 Возвращает !MultiSelectItems.IsEmpty() && Algo::AllOf(MultiSelectItems, [](const TSharedRef<FMetaHumanAssetDescription>& Item) { return IsValid(Item->VerificationReport) && Item->VerificationReport->GetReportResult() == EMetaHumanOperationResult::Success; })
```

<a id="sym-506262"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::EnablePackageButton::__anon3f1bac110102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 144 · function

```
UE::MetaHuman::SMetaHumanManagerWindow::EnablePackageButton::__anon3f1bac110102(const TSharedRef<FMetaHumanAssetDescription>& Item)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает IsValid(Item->VerificationReport) && Item->VerificationReport->GetReportResult() == EMetaHumanOperationResult::Success
```

<a id="sym-506263"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::GetVerifyButtonText

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 149 · function

```
FText UE::MetaHuman::SMetaHumanManagerWindow::GetVerifyButtonText() const
```

AST · строки 149–157

```
151 Объявляет — const int32 Count = MultiSelectItems.Num();
152 Если (Count > 1)
154   Возвращает FText::Format(LOCTEXT("VerifyItemsButtonFmt", "Verify {0} Items"), Count)
156 Возвращает LOCTEXT("VerifyButtonText", "Verify")
```

<a id="sym-506264"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::GetPackageButtonText

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 159 · function

```
FText UE::MetaHuman::SMetaHumanManagerWindow::GetPackageButtonText() const
```

AST · строки 159–167

```
161 Объявляет — const int32 Count = MultiSelectItems.Num();
162 Если (Count > 1)
164   Возвращает FText::Format(LOCTEXT("PackageItemsButtonFmt", "Package {0} Items..."), Count)
166 Возвращает LOCTEXT("PackageButtonText", "Package...")
```

<a id="sym-506265"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::Refresh

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 169 · function

```
void UE::MetaHuman::SMetaHumanManagerWindow::Refresh()
```

AST · строки 169–173

```
171 Вызывает Navigation->Refresh()
172 Вызывает RefreshItemView()
```

<a id="sym-506266"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::RefreshItemView

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 175 · function

```
void UE::MetaHuman::SMetaHumanManagerWindow::RefreshItemView()
```

AST · строки 175–187

```
177 Если (ItemView.IsValid())
180   Объявляет — const TSharedPtr<FMetaHumanAssetDescription> DetailItem = DetailSelection.IsValid() ? DetailSelection : nullptr;
184   Объявляет — const int32 OtherCount = MultiSelectItems.Num() > 1 ? MultiSelectItems.Num() - 1 : 0;
185   Вызывает ItemView->SetItem(DetailItem, OtherCount)
```

<a id="sym-506267"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::OnNavigationChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 190 · function

```
void UE::MetaHuman::SMetaHumanManagerWindow::OnNavigationChanged(const FNavigatePayload & Payload)
```

AST · строки 190–201

```
192 Записывает в bHasItems значение true
194 Записывает в DetailSelection значение Payload.DetailItems.IsEmpty() ? nullptr : Payload.DetailItems[0].ToSharedPtr()
195 Записывает в MultiSelectItems значение Payload.MultiSelectItems
200 Вызывает RefreshItemView()
```

<a id="sym-506268"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::VerifyItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 203 · function

```
void UE::MetaHuman::SMetaHumanManagerWindow::VerifyItems()
```

AST · строки 203–287

```
205 Если (MultiSelectItems.IsEmpty())
207   Завершает вызов без значения
213 Объявляет — constexpr bool bPromptUserToSave = true;
214 Объявляет — constexpr bool bSaveMapPackages = false;
215 Объявляет — constexpr bool bSaveContentPackages = true;
216 Объявляет — constexpr bool bFastSave = false;
217 Объявляет — constexpr bool bNotifyNoPackagesSaved = false;
218 Объявляет — constexpr bool bCanBeDeclined = false;
219 Объявляет — bool bOutPackagesNeededSaving = false;
220 Если (!FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, &bOutPackagesNeededSaving))
222   Завершает вызов без значения
225 Объявляет — FScopedSlowTask VerifyingTask((MultiSelectItems.Num() * 2) + 1, LOCTEXT("VerificationProgressMessage", "Verifying assets..."));
226 Вызывает VerifyingTask.MakeDialog()
228 Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& SelectedItem : MultiSelectItems)
230   Если (bOutPackagesNeededSaving)
232     Объявляет — constexpr bool bForceRescan = true;
233     Вызывает IAssetRegistry::GetChecked().ScanPathsSynchronous({SelectedItem->AssetData.PackagePath.ToString()}, bForceRescan)
234     Вызывает UMetaHumanAssetManager::UpdateAssetDependencies(SelectedItem.Get())
237   Вызывает VerifyingTask.EnterProgressFrame(1, FText::Format(LOCTEXT("LoadingMessage", "Loading {0}."), FText::FromName(SelectedItem->Name)))
239   Объявляет — UMetaHumanVerificationRuleCollection* VerificationCollection = NewObject<UMetaHumanVerificationRuleCollection>();
242   Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyObjectValid>())
243   Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyMetaHumanPackageSource>())
248   Если (SelectedItem->AssetType == EMetaHumanAssetType::CharacterAssembly)
250     Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyMetaHumanCharacter>())
252   Если (SelectedItem->AssetType == EMetaHumanAssetType::SkeletalClothing)
254     Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyMetaHumanSkeletalClothing>())
256   Если (SelectedItem->AssetType == EMetaHumanAssetType::OutfitClothing)
258     Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyMetaHumanOutfitClothing>())
260   Если (SelectedItem->AssetType == EMetaHumanAssetType::Groom)
262     Вызывает VerificationCollection->AddVerificationRule(NewObject<UVerifyMetaHumanGroom>())
266   Объявляет — FMetaHumanVerificationOptions VerificationOptions{ false, // bVerbose false // bTreatWarningsAsErrors };
271   Объявляет — TStrongObjectPtr<UMetaHumanAssetReport> LifetimeManager;
272   Вызывает LifetimeManager.Reset(NewObject<UMetaHumanAssetReport>())
273   Объявляет — TStrongObjectPtr<UObject> Asset(SelectedItem->AssetData.GetAsset());
274   Вызывает VerifyingTask.EnterProgressFrame(1, FText::Format(LOCTEXT("VerifyingMessage", "Verifying {0}."), FText::FromName(SelectedItem->Name)))
275   Вызывает VerificationCollection->ApplyAllRules(Asset.Get(), LifetimeManager.Get(), VerificationOptions)
276   Записывает в SelectedItem->VerificationReport значение LifetimeManager.Get()
279   Вызывает Reports.Add(LifetimeManager)
283 Вызывает VerifyingTask.EnterProgressFrame()
286 Вызывает RefreshItemView()
```

<a id="sym-506269"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::PackageItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 289 · function

```
void UE::MetaHuman::SMetaHumanManagerWindow::PackageItems()
```

AST · строки 289–354

```
291 Если (MultiSelectItems.IsEmpty())
293   Завершает вызов без значения
297 Если (MultiSelectItems.Num() == 1)
299   Вызывает PackageCombined()
300   Завершает вызов без значения
309 Объявляет — EPackageDestinationMode ChosenMode = EPackageDestinationMode::Cancelled;
311 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(FText::Format( LOCTEXT("PackageDialogTitle", "Package {0} Assets"), MultiSelectItems.Num())) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::Autosized) .IsTopmostWindow(true) [ SNew(SPackageDestinationDialog) .AssetCount(MultiSelectItems.Num()) .OnModeSelected_Lambda([&ChosenMode](EPackageDestinationMode Mode) { ChosenMode = Mode; }) ];
331 Вызывает DialogWindow->SetOnWindowClosed(FOnWindowClosed::CreateLambda([&ChosenMode](const TSharedRef<SWindow>&) { if (ChosenMode == EPackageDestinationMode::Cancelled) { // Already Cancelled — either the Cancel button was clicked or no choice was made. // Either way, no further action needed; the value is already correct. } // If a choice was made before the window closed (e.g. button click fires delegate // then RequestDestroyWindow), ChosenMode is already set — do not overwrite it. }))
343 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, AsShared())
345 Если (ChosenMode == EPackageDestinationMode::CombinedArchive)
347   Вызывает PackageCombined()
349 Иначе
349   Если (ChosenMode == EPackageDestinationMode::SeparateArchives)
351     Вызывает PackageSeparate()
```

<a id="sym-506270"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::PackageItems::__anon3f1bac110202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 323 · function

```
UE::MetaHuman::SMetaHumanManagerWindow::PackageItems::__anon3f1bac110202(EPackageDestinationMode Mode)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [&ChosenMode]
324 Записывает в ChosenMode значение Mode
```

<a id="sym-506271"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::PackageItems::__anon3f1bac110302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 332 · function

```
UE::MetaHuman::SMetaHumanManagerWindow::PackageItems::__anon3f1bac110302(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 332–340

```
331 Захват лямбды — [&ChosenMode]
333 Если (ChosenMode == EPackageDestinationMode::Cancelled)
```

<a id="sym-506272"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::PackageCombined

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 357 · function

```
void UE::MetaHuman::SMetaHumanManagerWindow::PackageCombined()
```

AST · строки 357–395

```
359 Объявляет — IDesktopPlatform* DesktopPlatformModule = FDesktopPlatformModule::Get();
360 Объявляет — TArray<FString> SelectedFilenames;
362 Объявляет — const FString DefaultName = MultiSelectItems.IsEmpty() ? TEXT("") : MultiSelectItems[0]->Name.ToString();
363 Если (!DesktopPlatformModule || !DesktopPlatformModule->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), TEXT("Save as MetaHuman Package file..."), TEXT(""), DefaultName, TEXT("MetaHuman Package file (*.mhpkg)|*.mhpkg"), EFileDialogFlags::None, SelectedFilenames))
372   Завершает вызов без значения
375 Если (SelectedFilenames.IsEmpty())
377   Завершает вызов без значения
380 Объявляет — FScopedSlowTask PackagingTask(1, LOCTEXT("PackagingProgressMessage", "Packaging Assets..."));
381 Вызывает PackagingTask.MakeDialog()
382 Вызывает PackagingTask.EnterProgressFrame()
384 Объявляет — TArray<FMetaHumanAssetDescription> ToPackage;
385 Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& SelectedItem : MultiSelectItems)
387   Объявляет — FMetaHumanAssetDescription Item = SelectedItem.Get();
388   Вызывает UMetaHumanAssetManager::UpdateAssetDependencies(Item)
389   Вызывает UMetaHumanAssetManager::UpdateAssetDetails(Item)
390   Вызывает ToPackage.Add(Item)
393 Вызывает UMetaHumanAssetManager::CreateArchive(ToPackage, SelectedFilenames[0])
394 Вызывает FPlatformProcess::ExploreFolder(*SelectedFilenames[0])
```

<a id="sym-506273"></a>

## UE::MetaHuman::SMetaHumanManagerWindow::PackageSeparate

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 398 · function

```
void UE::MetaHuman::SMetaHumanManagerWindow::PackageSeparate()
```

AST · строки 398–451

```
400 Объявляет — IDesktopPlatform* DesktopPlatformModule = FDesktopPlatformModule::Get();
401 Объявляет — FString SelectedFolder;
402 Если (!DesktopPlatformModule || !DesktopPlatformModule->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), TEXT("Choose a folder to save MetaHuman Package files into..."), TEXT(""), SelectedFolder))
408   Завершает вызов без значения
411 Объявляет — FScopedSlowTask PackagingTask(static_cast<float>(MultiSelectItems.Num()), LOCTEXT("PackagingSeparateProgressMessage", "Packaging Assets..."));
413 Вызывает PackagingTask.MakeDialog()
415 Объявляет — FString LastOutputPath;
416 Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& SelectedItem : MultiSelectItems)
418   Вызывает PackagingTask.EnterProgressFrame(1, FText::Format( LOCTEXT("PackagingSeparateItemMessage", "Packaging {0}..."), FText::FromName(SelectedItem->Name)))
422   Объявляет — FMetaHumanAssetDescription Item = SelectedItem.Get();
423   Вызывает UMetaHumanAssetManager::UpdateAssetDependencies(Item)
424   Вызывает UMetaHumanAssetManager::UpdateAssetDetails(Item)
427   Объявляет — const FString ArchiveFilename = FPackageName::GetShortName(Item.AssetData.PackageName) + TEXT(".mhpkg");
428   Записывает в LastOutputPath значение FPaths::Combine(SelectedFolder, ArchiveFilename)
432   Если (FPaths::FileExists(LastOutputPath))
434     Объявляет — const FText WarningMessage = FText::Format( LOCTEXT("OverwriteWarning", "The file \"{0}\" already exists in the output folder.\n\n" "Continuing will overwrite it. Do you want to proceed?"), FText::FromString(ArchiveFilename));
440     Если (FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage) != EAppReturnType::Yes)
442       Переходит к следующей итерации — continue;
446   Вызывает UMetaHumanAssetManager::CreateArchive({Item}, LastOutputPath)
450 Вызывает FPlatformProcess::ExploreFolder(*SelectedFolder)
```

<a id="sym-506274"></a>

## UE::MetaHuman::Private::IsAssetSupportedByMetaHumanManager

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 475 · function

```
bool UE::MetaHuman::Private::IsAssetSupportedByMetaHumanManager(const FAssetData & AssetData)
```

AST · строки 475–490

```
482 Объявляет — static const FTopLevelAssetPath OutfitClassPath(FName("/Script/ChaosOutfitAssetEngine"), FName("ChaosOutfitAsset"));
483 Объявляет — static const FTopLevelAssetPath CharacterClassPath(FName("/Script/MetaHumanCharacter"), FName("MetaHumanCharacter"));
485 Возвращает AssetData.IsValid() && (AssetData.AssetClassPath == USkeletalMesh::StaticClass()->GetClassPathName() || AssetData.AssetClassPath == UGroomBindingAsset::StaticClass()->GetClassPathName() || AssetData.AssetClassPath == OutfitClassPath || AssetData.AssetClassPath == CharacterClassPath)
```

<a id="sym-506275"></a>

## UE::MetaHuman::Private::ResolveSelectionTarget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 507 · function

```
FAssetData UE::MetaHuman::Private::ResolveSelectionTarget(const FAssetData & AssetData)
```

AST · строки 507–560

```
509 Объявляет — static const FTopLevelAssetPath WardrobeItemClassPath(FName("/Script/MetaHumanCharacterPalette"), FName("MetaHumanWardrobeItem"));
511 Если (IsAssetSupportedByMetaHumanManager(AssetData))
513   Возвращает AssetData
516 Если (AssetData.AssetClassPath != WardrobeItemClassPath)
518   Возвращает FAssetData()
521 Объявляет — UObject* Loaded = AssetData.GetAsset();
522 Если (!Loaded)
524   Возвращает FAssetData()
527 Объявляет — FStructProperty* PrincipalAssetStructProp = CastField<FStructProperty>(Loaded->GetClass()->FindPropertyByName(TEXT("PrincipalAsset")));
528 Если (!PrincipalAssetStructProp || !PrincipalAssetStructProp->Struct || PrincipalAssetStructProp->Struct->GetFName() != TEXT("EditorOnlyAssetReference"))
534   Возвращает FAssetData()
537 Объявляет — FStructProperty* IdentifierStructProp = CastField<FStructProperty>(PrincipalAssetStructProp->Struct->FindPropertyByName(TEXT("AssetIdentifier")));
538 Если (!IdentifierStructProp || IdentifierStructProp->Struct != TBaseStructure<FSoftObjectPath>::Get())
543   Возвращает FAssetData()
546 Объявляет — void* PrincipalAssetPtr = PrincipalAssetStructProp->ContainerPtrToValuePtr<void>(Loaded);
547 Если (!PrincipalAssetPtr)
549   Возвращает FAssetData()
552 Объявляет — const FSoftObjectPath* PathPtr = IdentifierStructProp->ContainerPtrToValuePtr<FSoftObjectPath>(PrincipalAssetPtr);
553 Если (!PathPtr || PathPtr->IsNull())
555   Возвращает FAssetData()
558 Объявляет — const FAssetData PrincipalAssetData = IAssetRegistry::GetChecked().GetAssetByObjectPath(*PathPtr);
559 Возвращает IsAssetSupportedByMetaHumanManager(PrincipalAssetData) ? PrincipalAssetData : FAssetData()
```

<a id="sym-506276"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::RegisterMenuItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 565 · function

```
void UE::MetaHuman::FMetaHumanManagerImpl::RegisterMenuItems()
```

AST · строки 565–581

```
568 Если (UToolMenu* WindowMenu = UToolMenus::Get()->ExtendMenu(TEXT("LevelEditor.MainMenu.Window")))
570   Вызывает WindowMenu->FindOrAddSection("MetaHuman", LOCTEXT("MetaHumanSection", "MetaHuman"), {TEXT("Log"), EToolMenuInsertType::Before}) .AddMenuEntry( MetaHumanManagerMenuItemName, MetaHumanManagerName, MetaHumanManagerToolTip, FSlateIcon(FMetaHumanStyleSet::Get().GetStyleSetName(), "MenuIcon"), FUIAction( FExecuteAction::CreateStatic(&FMetaHumanManager::CreateWindow) ) )
```

<a id="sym-506277"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::RegisterContentBrowserMenus

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 583 · function

```
void UE::MetaHuman::FMetaHumanManagerImpl::RegisterContentBrowserMenus()
```

AST · строки 583–629

```
590 Объявляет — const FName ContextMenuPaths[] = { TEXT("ContentBrowser.AssetContextMenu.MetaHumanCharacter"), TEXT("ContentBrowser.AssetContextMenu.MetaHumanWardrobeItem"), };
595 Перебор — for (const FName MenuPath : ContextMenuPaths)
597   Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuPath);
598   Если (!Menu)
600     Переходит к следующей итерации — continue;
603   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
604   Вызывает Section.AddDynamicEntry( ContentBrowserMenuEntryName, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // Use the FAssetData from the context — never trigger a load just to render the menu. const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>(); if (!Context || Context->SelectedAssets.IsEmpty()) { return; } const FAssetData AssetForAction = Context->SelectedAssets[0]; InSection.AddMenuEntry( ContentBrowserMenuEntryName, LOCTEXT("OpenInMHM_Label", "Open in MetaHuman Manager"), LOCTEXT("OpenInMHM_Tooltip", "Open the MetaHuman Manager window with this asset selected."), FSlateIcon(FMetaHumanStyleSet::Get().GetStyleSetName(), "MenuIcon"), FUIAction(FExecuteAction::CreateLambda([AssetForAction]() { FMetaHumanManager::OpenAndSelectAsset(AssetForAction); })) ); }) )
```

<a id="sym-506278"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::RegisterContentBrowserMenus::__anon3f1bac110402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 607 · function

```
UE::MetaHuman::FMetaHumanManagerImpl::RegisterContentBrowserMenus::__anon3f1bac110402(FToolMenuSection& InSection)
```

Лямбда AST · строки 607–626

```
606 Захват лямбды — []
609 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>();
610 Если (!Context || Context->SelectedAssets.IsEmpty())
612   Завершает вызов без значения
615 Объявляет — const FAssetData AssetForAction = Context->SelectedAssets[0];
616 Вызывает InSection.AddMenuEntry( ContentBrowserMenuEntryName, LOCTEXT("OpenInMHM_Label", "Open in MetaHuman Manager"), LOCTEXT("OpenInMHM_Tooltip", "Open the MetaHuman Manager window with this asset selected."), FSlateIcon(FMetaHumanStyleSet::Get().GetStyleSetName(), "MenuIcon"), FUIAction(FExecuteAction::CreateLambda([AssetForAction]() { FMetaHumanManager::OpenAndSelectAsset(AssetForAction); })) )
```

<a id="sym-506279"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::RegisterContentBrowserMenus::__anon3f1bac110402::__anon3f1bac110502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 622 · function

```
UE::MetaHuman::FMetaHumanManagerImpl::RegisterContentBrowserMenus::__anon3f1bac110402::__anon3f1bac110502()
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — [AssetForAction]
623 Вызывает FMetaHumanManager::OpenAndSelectAsset(AssetForAction)
```

<a id="sym-506280"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::InitializeStyle

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 632 · function

```
void UE::MetaHuman::FMetaHumanManagerImpl::InitializeStyle()
```

AST · строки 632–636

```
634 Вызывает FSlateStyleRegistry::RegisterSlateStyle(FMetaHumanStyleSet::Get())
635 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-506281"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::DestroyStyle

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 638 · function

```
void UE::MetaHuman::FMetaHumanManagerImpl::DestroyStyle()
```

AST · строки 638–641

```
640 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(FMetaHumanStyleSet::Get())
```

<a id="sym-506282"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::Initialize

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 655 · function

```
void UE::MetaHuman::FMetaHumanManagerImpl::Initialize()
```

AST · строки 655–664

```
657 Если (FSlateApplicationBase::IsInitialized() && IPluginManager::Get().FindEnabledPlugin(TEXT("MetaHumanCharacter")))
660   Вызывает InitializeStyle()
661   Вызывает RegisterMenuItems()
662   Вызывает RegisterContentBrowserMenus()
```

<a id="sym-506283"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::Shutdown

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 666 · function

```
void UE::MetaHuman::FMetaHumanManagerImpl::Shutdown()
```

AST · строки 666–673

```
668 Если (FSlateApplicationBase::IsInitialized())
671   Вызывает DestroyStyle()
```

<a id="sym-506284"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::CreateWindow

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 675 · function

```
void UE::MetaHuman::FMetaHumanManagerImpl::CreateWindow()
```

AST · строки 675–696

```
677 Объявляет — TSharedPtr<SWindow> CurrentWindow = MaybeCurrentWindow.Pin();
678 Если (CurrentWindow.IsValid())
680   Вызывает CurrentWindow->BringToFront()
682 Иначе
684   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
685   Объявляет — TSharedRef<SWindow> NewWindow = SNew(SMetaHumanManagerWindow);
686   Если (MainFrameModule.GetParentWindow().IsValid())
688     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, MainFrameModule.GetParentWindow().ToSharedRef())
690   Иначе
692     Вызывает FSlateApplication::Get().AddWindow(NewWindow)
694   Записывает в MaybeCurrentWindow значение NewWindow.ToWeakPtr()
```

<a id="sym-506285"></a>

## UE::MetaHuman::FMetaHumanManagerImpl::OpenAndSelectAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 698 · function

```
void UE::MetaHuman::FMetaHumanManagerImpl::OpenAndSelectAsset(const FAssetData & Asset)
```

AST · строки 698–715

```
702 Объявляет — const FAssetData Target = Private::ResolveSelectionTarget(Asset);
704 Вызывает CreateWindow()
706 Объявляет — const TSharedPtr<SWindow> Window = MaybeCurrentWindow.Pin();
707 Если (!Window.IsValid())
709   Завершает вызов без значения
713 Объявляет — const TSharedPtr<SMetaHumanManagerWindow> ManagerWindow = StaticCastSharedPtr<SMetaHumanManagerWindow>(Window);
714 Вызывает ManagerWindow->SelectAsset(Target)
```

<a id="sym-506286"></a>

## UE::MetaHuman::FMetaHumanManager::Initialize

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 728 · function

```
void UE::MetaHuman::FMetaHumanManager::Initialize()
```

AST · строки 728–735

```
730 Если (!Instance.IsValid())
732   Записывает в Instance значение MakeUnique<FMetaHumanManagerImpl>()
734 Вызывает Instance->Initialize()
```

<a id="sym-506287"></a>

## UE::MetaHuman::FMetaHumanManager::Shutdown

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 737 · function

```
void UE::MetaHuman::FMetaHumanManager::Shutdown()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 737–740

```
739 Вызывает Instance.Reset()
```

<a id="sym-506288"></a>

## UE::MetaHuman::FMetaHumanManager::CreateWindow

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 742 · function

```
void UE::MetaHuman::FMetaHumanManager::CreateWindow()
```

AST · строки 742–748

```
744 Если (Instance.IsValid())
746   Вызывает Instance->CreateWindow()
```

<a id="sym-506289"></a>

## UE::MetaHuman::FMetaHumanManager::OpenAndSelectAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.cpp, строка 750 · function

```
void UE::MetaHuman::FMetaHumanManager::OpenAndSelectAsset(const FAssetData & Asset)
```

AST · строки 750–756

```
752 Если (Instance.IsValid())
754   Вызывает Instance->OpenAndSelectAsset(Asset)
```

<a id="sym-506290"></a>

## UE::MetaHuman::FMetaHumanManager::Initialize

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.h, строка 21 · prototype

```
void UE::MetaHuman::FMetaHumanManager::Initialize()
```

[Разбор связанной реализации](symbols-0507.md#sym-506286)

Комментарий исходника

```
Initializes the manager and registers the UI with the editor
```

<a id="sym-506291"></a>

## UE::MetaHuman::FMetaHumanManager::Shutdown

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.h, строка 22 · prototype

```
void UE::MetaHuman::FMetaHumanManager::Shutdown()
```

[Разбор связанной реализации](symbols-0507.md#sym-506287)

<a id="sym-506292"></a>

## UE::MetaHuman::FMetaHumanManager::CreateWindow

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.h, строка 23 · prototype

```
void UE::MetaHuman::FMetaHumanManager::CreateWindow()
```

[Разбор связанной реализации](symbols-0507.md#sym-506288)

<a id="sym-506293"></a>

## UE::MetaHuman::FMetaHumanManager::OpenAndSelectAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.h, строка 31 · prototype

```
void UE::MetaHuman::FMetaHumanManager::OpenAndSelectAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-0507.md#sym-506289)

Комментарий исходника

```
Opens the MetaHuman Manager window and attempts to select the supplied asset in the
navigation pane. If the asset cannot be matched to an item in the navigation (e.g. the
asset isn't packageable, or the navigation hasn't surfaced it for any reason) the window
still opens — selection just defaults to the first item as usual.
```

<a id="sym-506294"></a>

## UE::MetaHuman::FMetaHumanManager::FMetaHumanManager

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanManager.h, строка 34 · prototype

```
UE::MetaHuman::FMetaHumanManager::FMetaHumanManager()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506295"></a>

## UE::MetaHuman::FMetaHumanStyleSet::Get

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanStyleSet.cpp, строка 12 · function

```
FMetaHumanStyleSet & UE::MetaHuman::FMetaHumanStyleSet::Get()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FMetaHumanStyleSet TheInstance;
15 Возвращает TheInstance
```

<a id="sym-506296"></a>

## UE::MetaHuman::FMetaHumanStyleSet::FMetaHumanStyleSet

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanStyleSet.cpp, строка 18 · function

```
UE::MetaHuman::FMetaHumanStyleSet::FMetaHumanStyleSet()
```

AST · строки 18–150

```
19 Инициализирует — : FSlateStyleSet(TEXT("FMetaHumanStyleSet"))
21 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
22 Вызывает FSlateStyleSet::SetContentRoot(IPluginManager::Get().FindPlugin("MetaHumanSDK")->GetContentDir())
24 Объявляет — constexpr float CornerRadius = 4.f;
27 Объявляет — FSlateRoundedBoxBrush RoundedHeaderBrush = FSlateRoundedBoxBrush(FStyleColors::Dropdown, CornerRadius);
28 Объявляет — FSlateRoundedBoxBrush RoundedBackgroundBrush = FSlateRoundedBoxBrush(FStyleColors::Recessed, CornerRadius);
29 Объявляет — FSlateRoundedBoxBrush HalfRoundedHeaderBrush = FSlateRoundedBoxBrush(FStyleColors::Dropdown, FVector4(CornerRadius, CornerRadius, 0.f, 0.f));
30 Объявляет — FSlateRoundedBoxBrush HalfRoundedBackgroundBrush = FSlateRoundedBoxBrush(FStyleColors::Recessed, FVector4(0.f, 0.f, CornerRadius, CornerRadius));
32 Объявляет — FTableViewStyle TreeViewStyle = FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("TreeView");
36 Вызывает TreeViewStyle.SetBackgroundBrush(RoundedHeaderBrush)
38 Объявляет — FTableViewStyle ListViewStyle = FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("ListView");
39 Вызывает ListViewStyle.SetBackgroundBrush(RoundedBackgroundBrush)
41 Объявляет — FHeaderRowStyle ListHeaderRowStyle = FAppStyle::Get().GetWidgetStyle<FHeaderRowStyle>("TableView.Header");
42 Вызывает ListHeaderRowStyle.SetBackgroundBrush(HalfRoundedHeaderBrush)
43 Вызывает ListHeaderRowStyle.ColumnStyle.SetNormalBrush(HalfRoundedHeaderBrush)
44 Вызывает ListHeaderRowStyle.LastColumnStyle.SetNormalBrush(HalfRoundedHeaderBrush)
46 Объявляет — FHeaderRowStyle TreeHeaderRowStyle = FAppStyle::Get().GetWidgetStyle<FHeaderRowStyle>("TableView.Header");
47 Вызывает TreeHeaderRowStyle.SetHorizontalSeparatorThickness(0)
48 Вызывает TreeHeaderRowStyle.SetHorizontalSeparatorBrush(FSlateNoResource())
49 Вызывает TreeHeaderRowStyle.SetBackgroundBrush(RoundedHeaderBrush)
50 Вызывает TreeHeaderRowStyle.ColumnStyle.SetNormalBrush(RoundedHeaderBrush)
51 Вызывает TreeHeaderRowStyle.LastColumnStyle.SetNormalBrush(RoundedHeaderBrush)
53 Объявляет — FTableRowStyle TreeViewItemStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
54 Вызывает TreeViewItemStyle.SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::Recessed))
55 Вызывает TreeViewItemStyle.SetOddRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::Recessed))
56 Вызывает TreeViewItemStyle.SetActiveBrush(FSlateColorBrush(FStyleColors::Recessed))
57 Вызывает TreeViewItemStyle.SetActiveHoveredBrush(FSlateColorBrush(FStyleColors::Recessed))
58 Вызывает TreeViewItemStyle.SetInactiveBrush(FSlateColorBrush(FStyleColors::Recessed))
59 Вызывает TreeViewItemStyle.SetInactiveHoveredBrush(FSlateColorBrush(FStyleColors::Recessed))
62 Вызывает Set("MenuIcon", new IMAGE_BRUSH_SVG(TEXT("MetaHuman"), CoreStyleConstants::Icon16x16))
63 Вызывает Set("UserIcon", new IMAGE_BRUSH_SVG(TEXT("User"), CoreStyleConstants::Icon128x128))
66 Вызывает Set("MetaHumanManager.TreeViewStyle", TreeViewStyle)
67 Вызывает Set("MetaHumanManager.ListViewStyle", ListViewStyle)
68 Вызывает Set("MetaHumanManager.ListHeaderRowStyle", ListHeaderRowStyle)
69 Вызывает Set("MetaHumanManager.TreeHeaderRowStyle", TreeHeaderRowStyle)
70 Вызывает Set("MetaHumanManager.TreeViewItemStyle", TreeViewItemStyle)
71 Вызывает Set("MetaHumanManager.RoundedBorder", new FSlateRoundedBoxBrush(FStyleColors::Panel, 4.f))
72 Вызывает Set("MetaHumanManager.IconMargin", FMargin{0.f, 0.f, 4.f, 0.f})
73 Вызывает Set("MetaHumanManager.NoIconMargin", FMargin{0.f, 0.f, 20.f, 0.f})
76 Вызывает Set("MetaHumanManager.WindowSize", FVector2D(670, 770))
77 Вызывает Set("MetaHumanManager.WindowMinHeight", 300.f)
78 Вызывает Set("MetaHumanManager.WindowMinWidth", 300.f)
79 Вызывает Set("MetaHumanManager.NavigationWidth", 192.f)
80 Вызывает Set("MetaHumanManager.ItemViewPadding", FMargin{2.f, 0.f, 0.f, 0.f})
83 Вызывает Set("ItemNavigation.BorderPadding", 1.f)
84 Вызывает Set("ItemNavigation.HeaderPadding", 8.f)
85 Вызывает Set("ItemNavigation.HeaderFont", FCoreStyle::GetDefaultFontStyle("Bold", 10))
86 Вызывает Set("ItemNavigation.ListItemFont", FCoreStyle::GetDefaultFontStyle("Normal", 10))
87 Вызывает Set("ItemNavigation.ListItemMargin", FMargin{6.f, 2.f, 2.f, 2.f})
90 Вызывает Set("ItemDetails.MaximizeIcon", new IMAGE_BRUSH_SVG(TEXT("ThumbnailMaximize"), CoreStyleConstants::Icon16x16))
91 Вызывает Set("ItemDetails.MinimizeIcon", new IMAGE_BRUSH_SVG(TEXT("ThumbnailMinimize"), CoreStyleConstants::Icon16x16))
92 Вызывает Set("ItemDetails.CharacterIcon", new IMAGE_BRUSH_SVG(TEXT("Character"), CoreStyleConstants::Icon16x16))
93 Вызывает Set("ItemDetails.ClothingIcon", new IMAGE_BRUSH_SVG(TEXT("Clothing"), CoreStyleConstants::Icon16x16))
94 Вызывает Set("ItemDetails.GroomIcon", new IMAGE_BRUSH_SVG(TEXT("Groom"), CoreStyleConstants::Icon16x16))
95 Вызывает Set("ItemDetails.DefaultIcon", new IMAGE_BRUSH_SVG(TEXT("MetaHuman"), CoreStyleConstants::Icon16x16))
96 Вызывает Set("ItemDetails.DetailFileIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/file", CoreStyleConstants::Icon16x16))
97 Вызывает Set("ItemDetails.ThumbnailBorder", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 2.f))
98 Вызывает Set("ItemDetails.ThumbnailInnerBorder", new FSlateRoundedBoxBrush(FStyleColors::Background, 2.f))
99 Вызывает Set("ItemDetails.Padding", FMargin{12.f, 12.f, 12.f, 0.f})
100 Вызывает Set("ItemDetails.ResizeButtonMargin", 6.f)
101 Вызывает Set("ItemDetails.ResizeButtonPadding", 2.f)
102 Вызывает Set("ItemDetails.SmallThumbnailSize", 200.f)
103 Вызывает Set("ItemDetails.LargeThumbnailSize", 450.f)
104 Вызывает Set("ItemDetails.DetailsSectionMargin", FMargin{0.f, 0.f, 0.f, 12.f})
105 Вызывает Set("ItemDetails.TitleFont", FCoreStyle::GetDefaultFontStyle("Bold", 12))
106 Вызывает Set("ItemDetails.DetailsTextFont", FCoreStyle::GetDefaultFontStyle("Normal", 10))
107 Вызывает Set("ItemDetails.DetailsEmphasisFont", FCoreStyle::GetDefaultFontStyle("Bold", 10))
108 Вызывает Set("ItemDetails.TitleTextMargin", FMargin{0.f, 2.f})
109 Вызывает Set("ItemDetails.TitleIconMargin", FMargin{0.f, 0.f, 6.f, 0.f})
110 Вызывает Set("ItemDetails.DetailRowPadding", 6.f)
111 Вызывает Set("ItemDetails.DetailsTextMargin", FMargin{0.f, 0.f, 0.f, 6.f})
112 Вызывает Set("ItemDetails.DetailColumnMargin", FMargin{8.f, 0.f, 8.f, 0.f})
113 Вызывает Set("ItemDetails.DetailEntryFont", FCoreStyle::GetDefaultFontStyle("Normal", 10))
114 Вызывает Set("ItemDetails.PackageButtonPadding", FMargin{0.f, 6.f, 4.f, 6.f})
115 Вызывает Set("ItemDetails.VerifyButtonPadding", FMargin{4.f, 6.f, 0.f, 6.f})
118 Вызывает Set("ReportView.NoReportIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/x-circle", CoreStyleConstants::Icon16x16, FStyleColors::AccentGray))
119 Вызывает Set("ReportView.ErrorIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/x-circle", CoreStyleConstants::Icon16x16, FStyleColors::Error))
120 Вызывает Set("ReportView.WarningIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check-circle-solid", CoreStyleConstants::Icon16x16, FStyleColors::Warning))
121 Вызывает Set("ReportView.SuccessIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/check-circle-solid", CoreStyleConstants::Icon16x16, FStyleColors::Success))
122 Вызывает Set("ReportView.BulletIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/bullet-point16", CoreStyleConstants::Icon16x16))
123 Вызывает Set("ReportView.HeaderPadding", FMargin(6.f))
124 Вызывает Set("ReportView.HeaderFont", FCoreStyle::GetDefaultFontStyle("Normal", 10))
125 Вызывает Set("ReportView.EntryFont", FCoreStyle::GetDefaultFontStyle("Normal", 10))
126 Вызывает Set("ReportView.SectionPadding", FMargin{5.f})
127 Вызывает Set("ReportView.EntryPadding", FMargin{10.f, 2.f, 2.f, 2.f})
130 Вызывает Set("Instructions.PagePadding", 10.f)
131 Вызывает Set("Instructions.ItemPadding", 6.f)
132 Вызывает Set("Instructions.TitleFont", FCoreStyle::GetDefaultFontStyle("Bold", 12))
133 Вызывает Set("Instructions.DefaultFont", FCoreStyle::GetDefaultFontStyle("Normal", 10))
134 Вызывает Set("Instructions.InstructionFont", FCoreStyle::GetDefaultFontStyle("Bold", 10))
135 Вызывает Set("Instructions.NumberIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/filled-circle", CoreStyleConstants::Icon20x20, FStyleColors::AccentPurple))
136 Вызывает Set("Instructions.ItemBackground", new FSlateRoundedBoxBrush(RoundedHeaderBrush))
137 Вызывает Set("Instructions.ImageBackground", new FSlateRoundedBoxBrush(HalfRoundedBackgroundBrush))
138 Вызывает Set("Instructions.Background", new FSlateColorBrush(FStyleColors::Panel))
139 Вызывает Set("Instructions.Intro_1", new IMAGE_BRUSH("Intro_1", FVector2f(258, 220)))
140 Вызывает Set("Instructions.Intro_2", new IMAGE_BRUSH("Intro_2", FVector2f(532, 98)))
143 Вызывает Set("MetaHumanSDKEditor.AuthenticationMenuFont", FCoreStyle::GetDefaultFontStyle("Bold", 8))
145 Объявляет — FButtonStyle AuthenticationMenuButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("MetaHumanAuthenticationMenu"));
146 Вызывает AuthenticationMenuButtonStyle.SetNormal(FSlateRoundedBoxBrush(FLinearColor::Transparent, 8.f))
147 Вызывает AuthenticationMenuButtonStyle.SetHovered(FSlateRoundedBoxBrush(FLinearColor(.02f, .02f, .02f, 1.f), 8.f))
148 Вызывает AuthenticationMenuButtonStyle.SetPressed(FSlateRoundedBoxBrush(FLinearColor(.02f, .02f, .02f, 1.f), 8.f))
149 Вызывает Set("MetaHumanSDKEditor.AuthenticationMenuButton", AuthenticationMenuButtonStyle)
```

<a id="sym-506297"></a>

## UE::MetaHuman::FMetaHumanStyleSet::Get

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanStyleSet.h, строка 15 · prototype

```
FMetaHumanStyleSet & UE::MetaHuman::FMetaHumanStyleSet::Get()
```

[Разбор связанной реализации](symbols-0507.md#sym-506295)

Комментарий исходника

```
Management
```

<a id="sym-506298"></a>

## UE::MetaHuman::FMetaHumanStyleSet::FMetaHumanStyleSet

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/MetaHumanStyleSet.h, строка 18 · prototype

```
UE::MetaHuman::FMetaHumanStyleSet::FMetaHumanStyleSet()
```

[Разбор связанной реализации](symbols-0507.md#sym-506296)

<a id="sym-506299"></a>

## UE::MetaHuman::SAssetGroupItemPreview::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 38 · function

```
UE::MetaHuman::SAssetGroupItemPreview::SLATE_BEGIN_ARGS(SAssetGroupItemPreview)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-506300"></a>

## UE::MetaHuman::SAssetGroupItemPreview::SLATE_DEFAULT_SLOT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 41 · function

```
UE::MetaHuman::SAssetGroupItemPreview::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 41–85

```
48 Объявляет — const TSharedRef<SWidget>& AssetThumbnail = InArgs._Content.Widget;
49 Операция — ChildSlot [ // The actual light border SNew(SBorder) .BorderImage(FMetaHumanStyleSet::Get().GetBrush("ItemDetails.ThumbnailBorder")) [ // AssetWidgets don't have a background, so use another border to set the background color SNew(SBorder) .BorderImage(FMetaHumanStyleSet::Get().GetBrush("ItemDetails.ThumbnailInnerBorder")) [ SNew(SOverlay) + SOverlay::Slot() [ AssetThumbnail ] + SOverlay::Slot() [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(FMetaHumanStyleSet::Get().GetFloat("ItemDetails.ResizeButtonMargin")) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleRoundButton") .ButtonColorAndOpacity(FStyleColors::Panel) .ContentPadding(FMetaHumanStyleSet::Get().GetFloat("ItemDetails.ResizeButtonPadding")) .OnPressed(InArgs._OnChangeMaximized) [ SNew(SImage) .Image(FMetaHumanStyleSet::Get().GetBrush(InArgs._IsMaximized ? "ItemDetails.MinimizeIcon" : "ItemDetails.MaximizeIcon")) ] ] ] ] ] ]
```

<a id="sym-506301"></a>

## UE::MetaHuman::FAssetDetails::FAssetDetails

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 92 · function

```
UE::MetaHuman::FAssetDetails::FAssetDetails(const FName & InPackageName)
```

AST · строки 92–114

```
94 Записывает в PackageName значение InPackageName
95 Записывает в Name значение FPaths::GetBaseFilename(InPackageName.ToString())
98 Объявляет — const FString Filename = FPackageName::LongPackageNameToFilename(PackageName.ToString(), FPackageName::GetAssetPackageExtension());
99 Записывает в Size значение IFileManager::Get().FileSize(*Filename)
101 Объявляет — TArray<FAssetData> PackagedAssets;
102 Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(PackageName, PackagedAssets)
103 Если (PackagedAssets.Num())
105   Если (const UAssetDefinitionRegistry* AssetDefinitionRegistry = UAssetDefinitionRegistry::Get())
107     Если (const UAssetDefinition* AssetDefinition = AssetDefinitionRegistry->GetAssetDefinitionForAsset(PackagedAssets[0]))
109       Записывает в Type значение AssetDefinition->GetAssetDisplayName()
110       Записывает в TypeColor значение AssetDefinition->GetAssetColor()
```

<a id="sym-506302"></a>

## UE::MetaHuman::SAssetDetailsRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 127 · function

```
UE::MetaHuman::SAssetDetailsRow::SLATE_BEGIN_ARGS(SAssetDetailsRow)
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-506303"></a>

## UE::MetaHuman::SAssetDetailsRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 130 · function

```
UE::MetaHuman::SAssetDetailsRow::SLATE_ARGUMENT(TSharedPtr<FAssetDetails>,Item)
```

Границы Ctags · строки 130–142

```
135 Записывает в RowData значение Args._Item
137 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .Padding(FMetaHumanStyleSet::Get().GetFloat("ItemDetails.DetailRowPadding")), OwnerTableView )
```

<a id="sym-506304"></a>

## UE::MetaHuman::SAssetDetailsRow::GenerateWidgetForColumn

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 144 · function

```
TSharedRef<SWidget> UE::MetaHuman::SAssetDetailsRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 144–186

```
146 Если (ColumnName == NameColumn)
148   Возвращает SNew(SBox) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailColumnMargin")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.IconMargin")) .AutoWidth() [ SNew(SImage) .Image(FMetaHumanStyleSet::Get().GetBrush("ItemDetails.DetailFileIcon")) .ColorAndOpacity(RowData->TypeColor) ] + SHorizontalBox::Slot() .FillContentWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailEntryFont")) .Text(FText::FromString(RowData->Name)) ] ]
170 Если (ColumnName == TypeColumn)
172   Возвращает SNew(STextBlock) .Margin(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailColumnMargin")) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailEntryFont")) .Text(RowData->Type)
177 Если (ColumnName == SizeColumn)
179   Возвращает SNew(STextBlock) .Margin(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailColumnMargin")) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailEntryFont")) .Text(FText::AsMemory(RowData->Size))
185 Возвращает SNullWidget::NullWidget
```

<a id="sym-506305"></a>

## UE::MetaHuman::SAssetGroupItemDetails::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 203 · function

```
UE::MetaHuman::SAssetGroupItemDetails::SLATE_BEGIN_ARGS(SAssetGroupItemDetails)
```

AST · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-506306"></a>

## UE::MetaHuman::SAssetGroupItemDetails::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 206 · function

```
UE::MetaHuman::SAssetGroupItemDetails::SLATE_END_ARGS()
```

Границы Ctags · строки 206–398

```
210 Объявляет — const float SmallThumbnailSize = FMetaHumanStyleSet::Get().GetFloat("ItemDetails.SmallThumbnailSize");
211 Объявляет — const float LargeThumbnailSize = FMetaHumanStyleSet::Get().GetFloat("ItemDetails.LargeThumbnailSize");
214 Объявляет — FAssetThumbnailConfig Config;
215 Записывает в Config.ShowAssetColor значение false
216 Записывает в ThumbnailPool значение MakeShared<FAssetThumbnailPool>(256)
217 Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(FAssetData(), SmallThumbnailSize, SmallThumbnailSize, ThumbnailPool)
218 Записывает в LargeAssetThumbnail значение MakeShared<FAssetThumbnail>(FAssetData(), LargeThumbnailSize, LargeThumbnailSize, ThumbnailPool)
220 Операция — ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SAssetGroupItemDetails::GetPreviewSwitcherIndex) + SWidgetSwitcher::Slot() [ SNew(SAssetGroupItemPreview) .OnChangeMaximized(this, &SAssetGroupItemDetails::ToggleMaximizePreview) .IsMaximized(true) [ LargeAssetThumbnail->MakeThumbnailWidget(Config) ] ] + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) // The Asset Preview + SVerticalBox::Slot() .MinHeight(SmallThumbnailSize) .MaxHeight(SmallThumbnailSize) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsSectionMargin")) [ SNew(SAssetGroupItemPreview) .OnChangeMaximized(this, &SAssetGroupItemDetails::ToggleMaximizePreview) .IsMaximized(false) [ AssetThumbnail->MakeThumbnailWidget(Config) ] ] // Asset Title + SVerticalBox::Slot() .AutoHeight() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsSectionMargin")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.TitleTextMargin")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.TitleIconMargin")) [ SNew(SImage) .Image(this, &SAssetGroupItemDetails::GetItemAssetTypeIcon) ] + SHorizontalBox::Slot() .FillContentWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.TitleFont")) .Text(this, &SAssetGroupItemDetails::GetItemName) ] ] + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.TitleTextMargin")) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsTextFont")) .Text(this, &SAssetGroupItemDetails::GetItemAssetTypeName) ] // Multi-select subtitle — only visible when other items are also selected + SVerticalBox::Slot() .AutoHeight() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.TitleTextMargin")) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsTextFont")) .Text(this, &SAssetGroupItemDetails::GetOtherSelectedText) .ColorAndOpacity(FStyleColors::AccentGreen) .Visibility(this, &SAssetGroupItemDetails::GetOtherSelectedVisibility) ] ] // Verification report + SVerticalBox::Slot() .AutoHeight() .MaxHeight(200.f) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsSectionMargin")) [ SAssignNew(ReportView, SMetaHumanAssetReportView) ] // Sub-asset exclusion panel — scrolls if more than ~7 lines of checkboxes. + SVerticalBox::Slot() .AutoHeight() .MaxHeight(130.f) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsSectionMargin")) [ SNew(SScrollBox) .ScrollBarAlwaysVisible(false) + SScrollBox::Slot() [ SAssignNew(ExclusionPanel, SVerticalBox) ] ] // Asset Details section + SVerticalBox::Slot() .AutoHeight() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsSectionMargin")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsTextMargin")) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsEmphasisFont")) .Text(LOCTEXT("AssetDetailsTitle", "Asset Details")) .ColorAndOpacity(FStyleColors::White) ] + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsTextMargin")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsTextFont")) .Text(LOCTEXT("TotalSizeHeading", "Total Size:")) ] + SHorizontalBox::Slot() .FillContentWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsEmphasisFont")) .Text(this, &SAssetGroupItemDetails::GetItemTotalSize) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsTextFont")) .Text(LOCTEXT("NumAssetsHeading", "Number of referenced assets:")) ] + SHorizontalBox::Slot() .FillContentWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsEmphasisFont")) .Text(this, &SAssetGroupItemDetails::GetItemNumAssets) ] ] ] // Dependent-packages list — takes remaining space, scrolls internally. + SVerticalBox::Slot() .FillContentHeight(1) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsSectionMargin")) [ SAssignNew(ListView, SListView<TSharedPtr<FAssetDetails>>) .ListViewStyle(&FMetaHumanStyleSet::Get().GetWidgetStyle<FTableViewStyle>("MetaHumanManager.ListViewStyle")) .HeaderRow(SNew(SHeaderRow) .Style(&FMetaHumanStyleSet::Get().GetWidgetStyle<FHeaderRowStyle>("MetaHumanManager.ListHeaderRowStyle")) + SHeaderRow::Column(SAssetDetailsRow::NameColumn).DefaultLabel(LOCTEXT("AssetNameHeader", "Name")).FillWidth(1.0f) + SHeaderRow::Column(SAssetDetailsRow::TypeColumn).DefaultLabel(LOCTEXT("AssetTypeHeader", "Type")).FillWidth(0.6f) + SHeaderRow::Column(SAssetDetailsRow::SizeColumn).DefaultLabel(LOCTEXT("AssetSizeHeader", "Disk Size")).FillWidth(0.6f) ) .ListItemsSource(&AssetDetails) .OnGenerateRow(this, &SAssetGroupItemDetails::GetDetailsRowForItem) .OnMouseButtonDoubleClick_Lambda([](TSharedPtr<FAssetDetails> Item) { if (Item.IsValid()) { TArray<FAssetData> Assets; IAssetRegistry::GetChecked().GetAssetsByPackageName(Item->PackageName, Assets); if (!Assets.IsEmpty()) { FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); ContentBrowserModule.Get().SyncBrowserToAssets({Assets[0]}); } } }) ] ] ]
```

<a id="sym-506307"></a>

## UE::MetaHuman::SAssetGroupItemDetails::SLATE_END_ARGS::__anonaa0cfb600102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 383 · function

```
UE::MetaHuman::SAssetGroupItemDetails::SLATE_END_ARGS::__anonaa0cfb600102(TSharedPtr<FAssetDetails> Item)
```

Лямбда AST · строки 383–394

```
382 Захват лямбды — []
384 Если (Item.IsValid())
386   Объявляет — TArray<FAssetData> Assets;
387   Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(Item->PackageName, Assets)
388   Если (!Assets.IsEmpty())
390     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
391     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets({Assets[0]})
```

<a id="sym-506308"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 400 · function

```
TSharedPtr<FMetaHumanAssetDescription> UE::MetaHuman::SAssetGroupItemDetails::GetItem()
```

AST · строки 400–403

```
402 Возвращает CurrentAssetGroup
```

<a id="sym-506309"></a>

## UE::MetaHuman::SAssetGroupItemDetails::SetItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 405 · function

```
void UE::MetaHuman::SAssetGroupItemDetails::SetItem(const TSharedPtr<FMetaHumanAssetDescription> AssetDescription,int32 InOtherSelectedCount)
```

AST · строки 405–533

```
407 Если (CurrentAssetGroup == AssetDescription)
409   Если (CurrentAssetGroup.IsValid())
412     Вызывает ReportView->SetReport(CurrentAssetGroup->VerificationReport)
414   Записывает в OtherSelectedCount значение InOtherSelectedCount
415   Завершает вызов без значения
418 Записывает в CurrentAssetGroup значение AssetDescription
419 Записывает в OtherSelectedCount значение InOtherSelectedCount
420 Записывает в bIsPreviewMaximized значение false
421 Вызывает AssetDetails.Reset()
423 Если (CurrentAssetGroup.IsValid())
426   Объявляет — FScopedSlowTask LoadingTask(1, LOCTEXT("UpdatingAssetTask", "Updating asset details..."));
427   Объявляет — constexpr float Delay = 2.0f;
428   Вызывает LoadingTask.MakeDialogDelayed(Delay)
429   Вызывает LoadingTask.EnterProgressFrame()
430   Вызывает UMetaHumanAssetManager::UpdateAssetDependencies(*AssetDescription)
432   Вызывает AssetThumbnail->SetAsset(CurrentAssetGroup->AssetData)
433   Вызывает LargeAssetThumbnail->SetAsset(CurrentAssetGroup->AssetData)
434   Вызывает ReportView->SetReport(CurrentAssetGroup->VerificationReport)
437   Вызывает ExclusionPanel->ClearChildren()
438   Объявляет — TArray<FMetaHumanExcludableSubAsset> Excludables = UMetaHumanAssetManager::FindExcludableSubAssets(*AssetDescription);
439   Если (!Excludables.IsEmpty())
441     Операция — ExclusionPanel->AddSlot() .AutoHeight() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsTextMargin")) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsEmphasisFont")) .Text(LOCTEXT("SubAssetExclusionTitle", "Include in Package")) .ColorAndOpacity(FStyleColors::White) ]
451     Объявляет — TSharedPtr<FMetaHumanAssetDescription> AssetPtr = AssetDescription;
452     Перебор — for (const FMetaHumanExcludableSubAsset& SubAsset : Excludables)
454       Объявляет — const FName SubAssetRoot = SubAsset.RootPackage;
455       Объявляет — const bool bCurrentlyExcluded = AssetDescription->ExcludedSubAssetRoots.Contains(SubAssetRoot);
457       Объявляет — FText TypeLabel;
458       Выбор ветви — switch (SubAsset.AssetType)
460         Ветка EMetaHumanAssetType::Groom
460           Записывает в TypeLabel значение LOCTEXT("ExclGroomType", "Groom")
460           Выходит из ближайшего цикла или switch — break;
461         Ветка EMetaHumanAssetType::SkeletalClothing
461           Записывает в TypeLabel значение LOCTEXT("ExclSkeletalType", "Skeletal Clothing")
461           Выходит из ближайшего цикла или switch — break;
462         Ветка EMetaHumanAssetType::OutfitClothing
462           Записывает в TypeLabel значение LOCTEXT("ExclOutfitType", "Outfit Clothing")
462           Выходит из ближайшего цикла или switch — break;
463         Ветка default
463           Записывает в TypeLabel значение LOCTEXT("ExclUnknownType", "Asset")
463           Выходит из ближайшего цикла или switch — break;
466       Объявляет — const FText Label = FText::Format( LOCTEXT("SubAssetCheckboxFmt", "{0}: {1}"), TypeLabel, FText::FromName(SubAsset.Name));
471       Операция — ExclusionPanel->AddSlot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SCheckBox) .IsChecked(bCurrentlyExcluded ? ECheckBoxState::Unchecked : ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([AssetPtr, SubAssetRoot, this](ECheckBoxState NewState) { if (AssetPtr.IsValid()) { if (NewState == ECheckBoxState::Checked) { AssetPtr->ExcludedSubAssetRoots.Remove(SubAssetRoot); } else { AssetPtr->ExcludedSubAssetRoots.Add(SubAssetRoot); } // Re-walk dependencies and rebuild the details list. UMetaHumanAssetManager::UpdateAssetDependencies(*AssetPtr); AssetDetails.Reset(); for (const FName& Package : AssetPtr->DependentPackages) { AssetDetails.Emplace(MakeShared<FAssetDetails>(Package)); } ListView->RebuildList(); } }) [ SNew(STextBlock) .Text(Label) ] ]
508   Перебор — for (const FName& Package : AssetDescription->DependentPackages)
510     Вызывает AssetDetails.Emplace(MakeShared<FAssetDetails>(Package))
514   Вызывает AssetDetails.Sort([](const TSharedPtr<FAssetDetails>& A, const TSharedPtr<FAssetDetails>& B) { // We can assume types have consistent capitalisation const int Comp = A->Type.ToString().Compare(B->Type.ToString()); if (Comp == 0) { return A->Name.ToLower().Compare(B->Name.ToLower()) < 0; } return Comp < 0; })
525 Иначе
527   Вызывает AssetThumbnail->SetAsset({})
528   Вызывает LargeAssetThumbnail->SetAsset({})
529   Вызывает ReportView->SetReport(nullptr)
530   Вызывает ExclusionPanel->ClearChildren()
532 Вызывает ListView->RebuildList()
```

<a id="sym-506310"></a>

## UE::MetaHuman::SAssetGroupItemDetails::SetItem::__anonaa0cfb600202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 478 · function

```
UE::MetaHuman::SAssetGroupItemDetails::SetItem::__anonaa0cfb600202(ECheckBoxState NewState)
```

Лямбда AST · строки 478–499

```
477 Захват лямбды — [AssetPtr, SubAssetRoot, this]
479 Если (AssetPtr.IsValid())
481   Если (NewState == ECheckBoxState::Checked)
483     Вызывает AssetPtr->ExcludedSubAssetRoots.Remove(SubAssetRoot)
485   Иначе
487     Вызывает AssetPtr->ExcludedSubAssetRoots.Add(SubAssetRoot)
491   Вызывает UMetaHumanAssetManager::UpdateAssetDependencies(*AssetPtr)
492   Вызывает AssetDetails.Reset()
493   Перебор — for (const FName& Package : AssetPtr->DependentPackages)
495     Вызывает AssetDetails.Emplace(MakeShared<FAssetDetails>(Package))
497   Вызывает ListView->RebuildList()
```

<a id="sym-506311"></a>

## UE::MetaHuman::SAssetGroupItemDetails::SetItem::__anonaa0cfb600302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 515 · function

```
UE::MetaHuman::SAssetGroupItemDetails::SetItem::__anonaa0cfb600302(const TSharedPtr<FAssetDetails>& A, const TSharedPtr<FAssetDetails>& B)
```

Лямбда AST · строки 515–523

```
514 Захват лямбды — []
517 Объявляет — const int Comp = A->Type.ToString().Compare(B->Type.ToString());
518 Если (Comp == 0)
520   Возвращает A->Name.ToLower().Compare(B->Name.ToLower()) < 0
522 Возвращает Comp < 0
```

<a id="sym-506312"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetDetailsRowForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 536 · function

```
TSharedRef<ITableRow> UE::MetaHuman::SAssetGroupItemDetails::GetDetailsRowForItem(TSharedPtr<FAssetDetails> DetailsItem,const TSharedRef<STableViewBase> & Owner)
```

AST · строки 536–540

```
538 Возвращает SNew(SAssetDetailsRow, Owner) .Item(DetailsItem)
```

<a id="sym-506313"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetPreviewSwitcherIndex

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 542 · function

```
int32 UE::MetaHuman::SAssetGroupItemDetails::GetPreviewSwitcherIndex() const
```

Выбирает возвращаемое выражение по условию bIsPreviewMaximized. При истинном условии вычисляется 0, при ложном — 1.

AST · строки 542–545

```
544 Возвращает bIsPreviewMaximized ? 0 : 1
```

<a id="sym-506314"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetItemName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 547 · function

```
FText UE::MetaHuman::SAssetGroupItemDetails::GetItemName() const
```

AST · строки 547–554

```
549 Если (CurrentAssetGroup.IsValid())
551   Возвращает FText::FromName(CurrentAssetGroup->Name)
553 Возвращает LOCTEXT("NoNameAvailable", "None")
```

<a id="sym-506315"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetItemAssetTypeName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 556 · function

```
FText UE::MetaHuman::SAssetGroupItemDetails::GetItemAssetTypeName() const
```

AST · строки 556–582

```
558 Если (CurrentAssetGroup.IsValid())
560   Если (CurrentAssetGroup->AssetType == EMetaHumanAssetType::Groom)
562     Возвращает LOCTEXT("GroomAssetType", "Groom")
564   Если (CurrentAssetGroup->AssetType == EMetaHumanAssetType::SkeletalClothing)
566     Возвращает LOCTEXT("SkeletalClothingAssetType", "Skeletal Clothing")
568   Если (CurrentAssetGroup->AssetType == EMetaHumanAssetType::OutfitClothing)
570     Возвращает LOCTEXT("OutfitClothingAssetType", "Outfit")
572   Если (CurrentAssetGroup->AssetType == EMetaHumanAssetType::CharacterAssembly)
574     Возвращает LOCTEXT("CharacterAssemblyAssetType", "MetaHuman Assembly")
576   Если (CurrentAssetGroup->AssetType == EMetaHumanAssetType::Character)
578     Возвращает LOCTEXT("CharacterAssetType", "MetaHuman Character")
581 Возвращает LOCTEXT("UnknownAssetType", "Unknown")
```

<a id="sym-506316"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetOtherSelectedText

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 584 · function

```
FText UE::MetaHuman::SAssetGroupItemDetails::GetOtherSelectedText() const
```

AST · строки 584–589

```
586 Возвращает FText::Format( LOCTEXT("OtherSelectedFmt", "(+ {0} {0}|plural(one=other,other=others) selected)"), OtherSelectedCount)
```

<a id="sym-506317"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetOtherSelectedVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 591 · function

```
EVisibility UE::MetaHuman::SAssetGroupItemDetails::GetOtherSelectedVisibility() const
```

AST · строки 591–594

```
593 Возвращает OtherSelectedCount > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-506318"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetItemTotalSize

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 596 · function

```
FText UE::MetaHuman::SAssetGroupItemDetails::GetItemTotalSize() const
```

AST · строки 596–600

```
598 Объявляет — const int Size = CurrentAssetGroup.IsValid() ? CurrentAssetGroup->TotalSize : 0;
599 Возвращает FText::AsMemory(Size)
```

<a id="sym-506319"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetItemNumAssets

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 602 · function

```
FText UE::MetaHuman::SAssetGroupItemDetails::GetItemNumAssets() const
```

AST · строки 602–606

```
604 Объявляет — const int NumAssets = CurrentAssetGroup.IsValid() ? CurrentAssetGroup->DependentPackages.Num() : 0;
605 Возвращает FText::AsNumber(NumAssets)
```

<a id="sym-506320"></a>

## UE::MetaHuman::SAssetGroupItemDetails::GetItemAssetTypeIcon

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 608 · function

```
const FSlateBrush * UE::MetaHuman::SAssetGroupItemDetails::GetItemAssetTypeIcon() const
```

AST · строки 608–628

```
610 Если (CurrentAssetGroup.IsValid())
612   Если (CurrentAssetGroup->AssetType == EMetaHumanAssetType::Groom)
614     Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.GroomIcon")
616   Если (CurrentAssetGroup->AssetType == EMetaHumanAssetType::SkeletalClothing || CurrentAssetGroup->AssetType == EMetaHumanAssetType::OutfitClothing)
619     Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.ClothingIcon")
621   Если (CurrentAssetGroup->AssetType == EMetaHumanAssetType::CharacterAssembly || CurrentAssetGroup->AssetType == EMetaHumanAssetType::Character)
624     Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.CharacterIcon")
627 Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.DefaultIcon")
```

<a id="sym-506321"></a>

## UE::MetaHuman::SAssetGroupItemDetails::ToggleMaximizePreview

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 630 · function

```
void UE::MetaHuman::SAssetGroupItemDetails::ToggleMaximizePreview()
```

AST · строки 630–633

```
632 Записывает в bIsPreviewMaximized значение !bIsPreviewMaximized
```

<a id="sym-506322"></a>

## UE::MetaHuman::SAssetGroupItemView::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 655 · function

```
void UE::MetaHuman::SAssetGroupItemView::Construct(const FArguments & InArgs)
```

AST · строки 655–700

```
657 Записывает в OnVerifyCallback значение InArgs._OnVerify
658 Записывает в OnPackageCallback значение InArgs._OnPackage
660 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FMetaHumanStyleSet::Get().GetBrush("MetaHumanManager.RoundedBorder")) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.Padding")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillContentHeight(1) [ SAssignNew(ItemDetails, SAssetGroupItemDetails) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.PackageButtonPadding")) [ SNew(SButton) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .Text(InArgs._PackageButtonText) .IsEnabled(InArgs._EnablePackageButton) .OnClicked(FOnClicked::CreateSP(this, &SAssetGroupItemView::OnPackage)) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.VerifyButtonPadding")) [ SNew(SButton) .HAlign(HAlign_Center) .Text(InArgs._VerifyButtonText) .IsEnabled(this, &SAssetGroupItemView::EnableVerifyButton) .OnClicked(FOnClicked::CreateSP(this, &SAssetGroupItemView::OnVerify)) ] ] ] ]
```

<a id="sym-506323"></a>

## UE::MetaHuman::SAssetGroupItemView::SetItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 702 · function

```
void UE::MetaHuman::SAssetGroupItemView::SetItem(TSharedPtr<FMetaHumanAssetDescription> AssetDescription,int32 OtherSelectedCount)
```

Передаёт управление ItemDetails->SetItem с аргументами AssetDescription, OtherSelectedCount. Сам вызов записан как отдельная инструкция.

AST · строки 702–705

```
704 Вызывает ItemDetails->SetItem(AssetDescription, OtherSelectedCount)
```

<a id="sym-506324"></a>

## UE::MetaHuman::SAssetGroupItemView::OnVerify

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 707 · function

```
FReply UE::MetaHuman::SAssetGroupItemView::OnVerify() const
```

AST · строки 707–711

```
709 Вызывает OnVerifyCallback.ExecuteIfBound()
710 Возвращает FReply::Handled()
```

<a id="sym-506325"></a>

## UE::MetaHuman::SAssetGroupItemView::OnPackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 713 · function

```
FReply UE::MetaHuman::SAssetGroupItemView::OnPackage() const
```

AST · строки 713–717

```
715 Вызывает OnPackageCallback.ExecuteIfBound()
716 Возвращает FReply::Handled()
```

<a id="sym-506326"></a>

## UE::MetaHuman::SAssetGroupItemView::EnableVerifyButton

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.cpp, строка 719 · function

```
bool UE::MetaHuman::SAssetGroupItemView::EnableVerifyButton() const
```

AST · строки 719–722

```
721 Возвращает ItemDetails->GetItem().IsValid()
```

<a id="sym-506327"></a>

## UE::MetaHuman::DECLARE_DELEGATE

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.h, строка 14 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE(FOnVerify)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVerify). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-506328"></a>

## UE::MetaHuman::DECLARE_DELEGATE

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.h, строка 15 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE(FOnPackage)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPackage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-506329"></a>

## UE::MetaHuman::SAssetGroupItemView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.h, строка 21 · function

```
UE::MetaHuman::SAssetGroupItemView::SLATE_BEGIN_ARGS(SAssetGroupItemView)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-506330"></a>

## UE::MetaHuman::SAssetGroupItemView::SLATE_EVENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.h, строка 24 · prototype

```
UE::MetaHuman::SAssetGroupItemView::SLATE_EVENT(FOnVerify,OnVerify)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-506331"></a>

## UE::MetaHuman::SAssetGroupItemView::SetItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.h, строка 40 · prototype

```
void UE::MetaHuman::SAssetGroupItemView::SetItem(TSharedPtr<FMetaHumanAssetDescription> AssetDescription,int32 OtherSelectedCount=0)
```

[Разбор связанной реализации](symbols-0507.md#sym-506323)

Комментарий исходника

```
Set the item whose details are shown in the right pane.
@param AssetDescription  The item to display (may be null to clear).
@param OtherSelectedCount  Number of additional items selected alongside this one (0 = only item).
```

<a id="sym-506332"></a>

## UE::MetaHuman::SAssetGroupItemView::OnVerify

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.h, строка 43 · prototype

```
FReply UE::MetaHuman::SAssetGroupItemView::OnVerify() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506324)

<a id="sym-506333"></a>

## UE::MetaHuman::SAssetGroupItemView::OnPackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.h, строка 44 · prototype

```
FReply UE::MetaHuman::SAssetGroupItemView::OnPackage() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506325)

<a id="sym-506334"></a>

## UE::MetaHuman::SAssetGroupItemView::EnableVerifyButton

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupItemView.h, строка 46 · prototype

```
bool UE::MetaHuman::SAssetGroupItemView::EnableVerifyButton() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506326)

<a id="sym-506335"></a>

## UE::MetaHuman::SNavigationEntry::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 44 · function

```
void UE::MetaHuman::SNavigationEntry::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & Owner)
```

AST · строки 44–107

```
46 Записывает в RowData значение Args._Item
47 Записывает в IsMultiSelectModeAttr значение Args._IsMultiSelectMode
48 Записывает в IsCheckedAttr значение Args._IsChecked
49 Записывает в IsDisabledByRuleAttr значение Args._IsDisabledByRule
50 Записывает в OnCheckChangedCallback значение Args._OnCheckChanged
52 Вызывает STableRow::Construct( STableRow::FArguments() .Content() [ // Wrap the row content in an SBox whose IsEnabled mirrors IsContentEnabled. // This dims the icon / name / checkbox and blocks input on the checkbox when // the row is disabled by the Assembly multi-select rule, while leaving the // STableRow itself enabled so plain (non-Ctrl) row clicks still propagate. SNew(SBox) .IsEnabled(this, &SNavigationEntry::IsContentEnabled) [ SNew(SHorizontalBox) // Checkbox — only visible in multi-select mode + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 2.f, 0.f)) [ SNew(SCheckBox) .Visibility(this, &SNavigationEntry::GetCheckBoxVisibility) .IsChecked_Lambda([this]() { return IsCheckedAttr.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState) { OnCheckChangedCallback.ExecuteIfBound(); }) ] // Verification status icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(TAttribute<FMargin>::CreateSP(this, &SNavigationEntry::GetMarginForItem)) .AutoWidth() [ SNew(SImage) .Image(this, &SNavigationEntry::GetIconForItem) ] // Asset name + SHorizontalBox::Slot() .FillWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemNavigation.ListItemFont")) .Text(FText::FromString(RowData->Name.ToString())) .ToolTipText(this, &SNavigationEntry::GetItemTooltip) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ], Owner )
```

<a id="sym-506336"></a>

## UE::MetaHuman::SNavigationEntry::Construct::__anonab6164260102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 74 · function

```
UE::MetaHuman::SNavigationEntry::Construct::__anonab6164260102()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this]
75 Возвращает IsCheckedAttr.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-506337"></a>

## UE::MetaHuman::SNavigationEntry::Construct::__anonab6164260202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 78 · function

```
UE::MetaHuman::SNavigationEntry::Construct::__anonab6164260202(ECheckBoxState)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this]
79 Вызывает OnCheckChangedCallback.ExecuteIfBound()
```

<a id="sym-506338"></a>

## UE::MetaHuman::SNavigationEntry::IsContentEnabled

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 109 · function

```
bool UE::MetaHuman::SNavigationEntry::IsContentEnabled() const
```

AST · строки 109–112

```
111 Возвращает !IsDisabledByRuleAttr.Get()
```

<a id="sym-506339"></a>

## UE::MetaHuman::SNavigationEntry::GetItemTooltip

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 114 · function

```
FText UE::MetaHuman::SNavigationEntry::GetItemTooltip() const
```

AST · строки 114–122

```
116 Если (IsDisabledByRuleAttr.Get())
118   Возвращает LOCTEXT("AssemblyMultiSelectNotAllowedTooltip", "Multi-item packages are not supported for MetaHuman Assemblies.")
121 Возвращает RowData.IsValid() ? FText::FromName(RowData->Name) : FText::GetEmpty()
```

<a id="sym-506340"></a>

## UE::MetaHuman::SNavigationEntry::GetIconForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 124 · function

```
const FSlateBrush * UE::MetaHuman::SNavigationEntry::GetIconForItem() const
```

AST · строки 124–139

```
126 Если (RowData.IsValid() && IsValid(RowData->VerificationReport))
128   Если (RowData->VerificationReport->GetReportResult() == EMetaHumanOperationResult::Failure)
130     Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.ErrorIcon")
132   Если (RowData->VerificationReport->HasWarnings())
134     Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.WarningIcon")
136   Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.SuccessIcon")
138 Возвращает nullptr
```

<a id="sym-506341"></a>

## UE::MetaHuman::SNavigationEntry::GetMarginForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 141 · function

```
FMargin UE::MetaHuman::SNavigationEntry::GetMarginForItem() const
```

AST · строки 141–148

```
143 Если (RowData.IsValid() && IsValid(RowData->VerificationReport))
145   Возвращает FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.IconMargin")
147 Возвращает FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.NoIconMargin")
```

<a id="sym-506342"></a>

## UE::MetaHuman::SNavigationEntry::GetCheckBoxVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 150 · function

```
EVisibility UE::MetaHuman::SNavigationEntry::GetCheckBoxVisibility() const
```

AST · строки 150–155

```
154 Возвращает IsMultiSelectModeAttr.Get() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-506343"></a>

## UE::MetaHuman::FSectionItem::FSectionItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 159 · function

```
UE::MetaHuman::FSectionItem::FSectionItem(const EMetaHumanAssetType InType)
```

AST · строки 159–162

```
159 Инициализирует — : Type(InType)
161 Пустое тело функции.
```

<a id="sym-506344"></a>

## UE::MetaHuman::FSectionItem::SetItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 164 · function

```
void UE::MetaHuman::FSectionItem::SetItems(const TArray<FMetaHumanAssetDescription> & SourceItems)
```

AST с фрагментами · строки 164–217

```
166 Объявляет — bool bNeedsUpdate = false;
167 Объявляет — TArray<TSharedRef<FMetaHumanAssetDescription>> NewItems;
168 Перебор — for (const FMetaHumanAssetDescription& Source : SourceItems)
171   Вызывает NewItems.Emplace(MakeShared<FMetaHumanAssetDescription>(Source))
174 Вызывает NewItems.Sort([](const TSharedPtr<FMetaHumanAssetDescription>& A, const TSharedPtr<FMetaHumanAssetDescription>& B) { return A->Name.Compare(B->Name) < 0; })
179 Вызывает check(!NewItems.IsEmpty())
181 Цикл — for (int32 Cursor = 0; Cursor < NewItems.Num();)
183   Объявляет — FString PathA = Cursor < Items.Num() ? Items[Cursor]->AssetData.GetObjectPathString() : TEXT("");
184   Объявляет — FString PathB = NewItems[Cursor]->AssetData.GetObjectPathString();
185   Если (PathA == PathB)
187     Операция — Cursor++
189   Иначе
191     Записывает в bNeedsUpdate значение true
192     Объявляет — FName NameA = Cursor < Items.Num() ? Items[Cursor]->Name : NAME_None;
193     Объявляет — FName NameB = NewItems[Cursor]->Name;
194     Если (NameA.IsNone() || NameA.Compare(NameB) > 0)
196       Вызывает Items.Insert(NewItems[Cursor], Cursor)
197       Операция — Cursor++
199     Иначе
201       Вызывает Items.RemoveAt(Cursor)
207 Если (NewItems.Num() < Items.Num())
209   Записывает в bNeedsUpdate значение true
210   Вызывает Items.RemoveAt(NewItems.Num(), Items.Num() - NewItems.Num())
213 Если (bNeedsUpdate)
215   Вызывает OnUpdateItems.ExecuteIfBound()
```

<a id="sym-506345"></a>

## UE::MetaHuman::FSectionItem::SetItems::__anonab6164260302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 175 · function

```
UE::MetaHuman::FSectionItem::SetItems::__anonab6164260302(const TSharedPtr<FMetaHumanAssetDescription>& A, const TSharedPtr<FMetaHumanAssetDescription>& B)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Возвращает A->Name.Compare(B->Name) < 0
```

<a id="sym-506346"></a>

## UE::MetaHuman::FSectionItem::GetItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 219 · function

```
const TArray<TSharedRef<FMetaHumanAssetDescription>> & UE::MetaHuman::FSectionItem::GetItems() const
```

Границы Ctags · строки 219–222

```
221 Возвращает Items
```

<a id="sym-506347"></a>

## UE::MetaHuman::FSectionItem::GetType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 224 · function

```
const EMetaHumanAssetType UE::MetaHuman::FSectionItem::GetType() const
```

AST · строки 224–227

```
226 Возвращает Type
```

<a id="sym-506348"></a>

## UE::MetaHuman::FSectionItem::GetName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 229 · function

```
const FText & UE::MetaHuman::FSectionItem::GetName() const
```

Возвращает результат индексирования Private::SectionNames значением Type. Проверка допустимости индекса внутри оператора [] зависит от типа Private::SectionNames.

Границы Ctags · строки 229–232

```
231 Возвращает Private::SectionNames[Type]
```

<a id="sym-506349"></a>

## UE::MetaHuman::FSectionItem::SetOnUpdateItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 234 · function

```
void UE::MetaHuman::FSectionItem::SetOnUpdateItems(const FOnUpdateItems & Callback)
```

Выполняет присваивание OnUpdateItems из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в OnUpdateItems значение Callback
```

<a id="sym-506350"></a>

## UE::MetaHuman::SNavigationSection::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 241 · function

```
void UE::MetaHuman::SNavigationSection::Construct(const FArguments & InArgs)
```

AST · строки 241–335

```
243 Записывает в SectionItem значение InArgs._SectionItem
244 Записывает в ExpansionCallback значение InArgs._OnExpand
245 Записывает в NavigateCallback значение InArgs._OnNavigate
246 Записывает в IsMultiSelectModeAttr значение InArgs._IsMultiSelectMode
247 Записывает в CheckedItems значение InArgs._CheckedItems
248 Записывает в IsItemDisabledByRuleCallback значение InArgs._IsItemDisabledByRule
250 Вызывает RebuildDisplayedItems()
252 Операция — ChildSlot [ SAssignNew(ExpandableArea, SExpandableArea) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(SectionItem->GetName()) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemNavigation.HeaderFont")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .Text(this, &SNavigationSection::GetSelectionBadgeText) .Visibility(this, &SNavigationSection::GetSelectionBadgeVisibility) .ColorAndOpacity(FSlateColor(FLinearColor(0.5f, 0.8f, 1.0f))) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.f, 0.f, 2.f, 0.f)) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(FMargin(2.f)) .Visibility(this, &SNavigationSection::GetFolderFilterButtonVisibility) .IsEnabled(this, &SNavigationSection::IsFolderFilterPathConfigured) .IsChecked(this, &SNavigationSection::GetFolderFilterButtonCheckedState) .OnCheckStateChanged(this, &SNavigationSection::OnFolderFilterButtonCheckChanged) .ToolTipText(this, &SNavigationSection::GetFolderFilterButtonTooltip) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(12.f, 12.f)) ] ] ] .HeaderPadding(FMetaHumanStyleSet::Get().GetFloat("ItemNavigation.HeaderPadding")) .OnAreaExpansionChanged(FOnBooleanValueChanged::CreateSP(this, &SNavigationSection::OnExpansionChanged)) .InitiallyCollapsed(InArgs._InitiallyCollapsed) .Padding(0) .BodyContent() [ // Wrap the list so wide asset names don't push the column's desired width // past what the section headers want; the column sizes to the headers. SNew(SBox) .MaxDesiredWidth(0.0f) [ SAssignNew(ItemsList, SListView<TSharedRef<FMetaHumanAssetDescription>>) .ListItemsSource(&DisplayedItems) .OnGenerateRow(this, &SNavigationSection::OnGenerateWidgetForItem) // Multi-select is handled manually via Ctrl+click; we use Single here so that // a plain click on the SListView does not steal focus from our custom logic. .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(SListView<TSharedRef<FMetaHumanAssetDescription>>::FOnSelectionChanged::CreateSP( this, &SNavigationSection::OnSelectionChanged)) ] ] ]
320 Вызывает SectionItem->SetOnUpdateItems(FOnUpdateItems::CreateSP(this, &SNavigationSection::OnSectionItemsChanged))
322 Если (!InArgs._InitiallyCollapsed && !DisplayedItems.IsEmpty())
324   Вызывает ItemsList->SetSelection(DisplayedItems[0])
330   Объявляет — FNavigatePayload InitialPayload;
331   Записывает в InitialPayload.DetailItems значение {DisplayedItems[0]}
332   Записывает в InitialPayload.MultiSelectItems значение {DisplayedItems[0]}
333   Вызывает NavigateCallback.ExecuteIfBound(InitialPayload)
```

<a id="sym-506351"></a>

## UE::MetaHuman::SNavigationSection::OnGenerateWidgetForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 337 · function

```
TSharedRef<ITableRow> UE::MetaHuman::SNavigationSection::OnGenerateWidgetForItem(TSharedRef<FMetaHumanAssetDescription> Item,const TSharedRef<STableViewBase> & Owner)
```

AST · строки 337–360

```
341 Объявляет — const FName ItemKey = Item->AssetData.PackageName;
343 Возвращает SNew(SNavigationEntry, Owner) .Item(Item) .IsMultiSelectMode(IsMultiSelectModeAttr) .IsChecked_Lambda([this, ItemKey]() { return CheckedItems != nullptr && CheckedItems->Contains(ItemKey); }) .IsDisabledByRule_Lambda([this, Item]() { // Visual dim is gated on multi-select mode: in single-select mode rows look // normal; the disabled appearance + tooltip only appear once the user has // expressed multi-select intent (Ctrl+click). return IsMultiSelectModeAttr.Get() && IsItemDisabledByRuleCallback.IsBound() && IsItemDisabledByRuleCallback.Execute(Item); }) .OnCheckChanged(FSimpleDelegate::CreateSP(this, &SNavigationSection::ToggleChecked, Item))
```

<a id="sym-506352"></a>

## UE::MetaHuman::SNavigationSection::OnGenerateWidgetForItem::__anonab6164260402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 347 · function

```
UE::MetaHuman::SNavigationSection::OnGenerateWidgetForItem::__anonab6164260402()
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this, ItemKey]
348 Возвращает CheckedItems != nullptr && CheckedItems->Contains(ItemKey)
```

<a id="sym-506353"></a>

## UE::MetaHuman::SNavigationSection::OnGenerateWidgetForItem::__anonab6164260502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 351 · function

```
UE::MetaHuman::SNavigationSection::OnGenerateWidgetForItem::__anonab6164260502()
```

Лямбда AST · строки 351–358

```
350 Захват лямбды — [this, Item]
355 Возвращает IsMultiSelectModeAttr.Get() && IsItemDisabledByRuleCallback.IsBound() && IsItemDisabledByRuleCallback.Execute(Item)
```

<a id="sym-506354"></a>

## UE::MetaHuman::SNavigationSection::ToggleChecked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 362 · function

```
void UE::MetaHuman::SNavigationSection::ToggleChecked(TSharedRef<FMetaHumanAssetDescription> Item)
```

AST · строки 362–371

```
366 Объявляет — FNavigatePayload Payload;
367 Записывает в Payload.DetailItems значение {Item}
368 Записывает в Payload.MultiSelectItems значение {Item}
369 Записывает в Payload.bIsCtrlClick значение true
370 Вызывает NavigateCallback.ExecuteIfBound(Payload)
```

<a id="sym-506355"></a>

## UE::MetaHuman::SNavigationSection::OnSelectionChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 373 · function

```
void UE::MetaHuman::SNavigationSection::OnSelectionChanged(TSharedPtr<FMetaHumanAssetDescription> Item,ESelectInfo::Type SelectType) const
```

AST · строки 373–404

```
376 Если (!ExpandableArea->IsExpanded() || !Item.IsValid())
378   Завершает вызов без значения
384 Если (SelectType == ESelectInfo::Direct || SelectType == ESelectInfo::OnNavigation)
386   Завершает вызов без значения
390 Объявляет — const bool bCtrlHeld = FSlateApplication::Get().GetModifierKeys().IsControlDown();
398 Объявляет — FNavigatePayload Payload;
399 Записывает в Payload.DetailItems значение {Item.ToSharedRef()}
400 Записывает в Payload.bIsCtrlClick значение bCtrlHeld
403 Вызывает NavigateCallback.ExecuteIfBound(Payload)
```

<a id="sym-506356"></a>

## UE::MetaHuman::SNavigationSection::OnExpansionChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 406 · function

```
void UE::MetaHuman::SNavigationSection::OnExpansionChanged(bool bIsExpanded) const
```

AST · строки 406–429

```
408 Вызывает ExpansionCallback.ExecuteIfBound(SectionItem, bIsExpanded)
409 Если (bIsExpanded && !DisplayedItems.IsEmpty())
411   Вызывает ItemsList->SetSelection(DisplayedItems[0])
421   Если (!IsMultiSelectModeAttr.Get())
423     Объявляет — FNavigatePayload Payload;
424     Записывает в Payload.DetailItems значение {DisplayedItems[0]}
425     Записывает в Payload.MultiSelectItems значение {DisplayedItems[0]}
426     Вызывает NavigateCallback.ExecuteIfBound(Payload)
```

<a id="sym-506357"></a>

## UE::MetaHuman::SNavigationSection::Collapse

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 431 · function

```
void UE::MetaHuman::SNavigationSection::Collapse()
```

AST · строки 431–440

```
435 Объявляет — const FOnExpansionChanged OldExpansionCallback = ExpansionCallback;
436 Записывает в ExpansionCallback значение {}
437 Вызывает ExpandableArea->SetExpanded(false)
438 Вызывает ItemsList->ClearSelection()
439 Записывает в ExpansionCallback значение OldExpansionCallback
```

<a id="sym-506358"></a>

## UE::MetaHuman::SNavigationSection::RefreshList

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 442 · function

```
void UE::MetaHuman::SNavigationSection::RefreshList()
```

AST · строки 442–448

```
444 Если (ItemsList.IsValid())
446   Вызывает ItemsList->RebuildList()
```

<a id="sym-506359"></a>

## UE::MetaHuman::SNavigationSection::Expand

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 450 · function

```
void UE::MetaHuman::SNavigationSection::Expand()
```

AST · строки 450–458

```
452 Если (ExpandableArea.IsValid())
456   Вызывает ExpandableArea->SetExpanded(true)
```

<a id="sym-506360"></a>

## UE::MetaHuman::SNavigationSection::SelectAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 460 · function

```
bool UE::MetaHuman::SNavigationSection::SelectAsset(const FAssetData & Asset)
```

AST · строки 460–486

```
462 Если (!SectionItem.IsValid() || !ItemsList.IsValid())
464   Возвращает false
467 Объявляет — const FName TargetPackage = Asset.PackageName;
468 Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& Item : DisplayedItems)
470   Если (Item->AssetData.PackageName == TargetPackage)
472     Вызывает ItemsList->SetSelection(Item)
477     Объявляет — FNavigatePayload Payload;
478     Записывает в Payload.DetailItems значение {Item}
479     Записывает в Payload.MultiSelectItems значение {Item}
480     Вызывает NavigateCallback.ExecuteIfBound(Payload)
481     Возвращает true
485 Возвращает false
```

<a id="sym-506361"></a>

## UE::MetaHuman::SNavigationSection::GetCheckedCountInSection

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 488 · function

```
int32 UE::MetaHuman::SNavigationSection::GetCheckedCountInSection() const
```

AST · строки 488–504

```
490 Если (CheckedItems == nullptr || CheckedItems->IsEmpty() || !SectionItem.IsValid())
492   Возвращает 0
495 Объявляет — int32 Count = 0;
496 Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& Item : SectionItem->GetItems())
498   Если (CheckedItems->Contains(Item->AssetData.PackageName))
500     Операция — Count++
503 Возвращает Count
```

<a id="sym-506362"></a>

## UE::MetaHuman::SNavigationSection::GetSelectionBadgeText

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 506 · function

```
FText UE::MetaHuman::SNavigationSection::GetSelectionBadgeText() const
```

AST · строки 506–514

```
508 Объявляет — const int32 Count = GetCheckedCountInSection();
509 Если (Count > 0)
511   Возвращает FText::Format(LOCTEXT("SelectionBadge", "({0} selected)"), Count)
513 Возвращает FText::GetEmpty()
```

<a id="sym-506363"></a>

## UE::MetaHuman::SNavigationSection::GetSelectionBadgeVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 516 · function

```
EVisibility UE::MetaHuman::SNavigationSection::GetSelectionBadgeVisibility() const
```

AST · строки 516–525

```
520 Если (IsMultiSelectModeAttr.Get() && GetCheckedCountInSection() > 0)
522   Возвращает EVisibility::Visible
524 Возвращает EVisibility::Collapsed
```

<a id="sym-506364"></a>

## UE::MetaHuman::SNavigationSection::IsFolderFilterApplicable

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 527 · function

```
bool UE::MetaHuman::SNavigationSection::IsFolderFilterApplicable() const
```

AST · строки 527–530

```
529 Возвращает SectionItem.IsValid() && SectionItem->GetType() == EMetaHumanAssetType::SkeletalClothing
```

<a id="sym-506365"></a>

## UE::MetaHuman::SNavigationSection::IsFolderFilterPathConfigured

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 532 · function

```
bool UE::MetaHuman::SNavigationSection::IsFolderFilterPathConfigured() const
```

AST · строки 532–536

```
534 Объявляет — const UMetaHumanSDKSettings* Settings = GetDefault<UMetaHumanSDKSettings>();
535 Возвращает Settings && !Settings->SkeletalClothingPackagingPath.Path.IsEmpty()
```

<a id="sym-506366"></a>

## UE::MetaHuman::SNavigationSection::GetFolderFilterButtonVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 538 · function

```
EVisibility UE::MetaHuman::SNavigationSection::GetFolderFilterButtonVisibility() const
```

AST · строки 538–541

```
540 Возвращает IsFolderFilterApplicable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-506367"></a>

## UE::MetaHuman::SNavigationSection::GetFolderFilterButtonCheckedState

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 543 · function

```
ECheckBoxState UE::MetaHuman::SNavigationSection::GetFolderFilterButtonCheckedState() const
```

Выбирает возвращаемое выражение по условию bFolderFilterActive. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 543–546

```
545 Возвращает bFolderFilterActive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-506368"></a>

## UE::MetaHuman::SNavigationSection::OnFolderFilterButtonCheckChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 548 · function

```
void UE::MetaHuman::SNavigationSection::OnFolderFilterButtonCheckChanged(ECheckBoxState NewState)
```

AST · строки 548–562

```
550 Объявляет — const bool bWasActive = bFolderFilterActive;
551 Записывает в bFolderFilterActive значение (NewState == ECheckBoxState::Checked)
552 Если (bWasActive == bFolderFilterActive)
554   Завершает вызов без значения
557 Вызывает RebuildDisplayedItems()
558 Если (ItemsList.IsValid())
560   Вызывает ItemsList->RebuildList()
```

<a id="sym-506369"></a>

## UE::MetaHuman::SNavigationSection::GetFolderFilterButtonTooltip

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 564 · function

```
FText UE::MetaHuman::SNavigationSection::GetFolderFilterButtonTooltip() const
```

AST · строки 564–579

```
566 Объявляет — const UMetaHumanSDKSettings* Settings = GetDefault<UMetaHumanSDKSettings>();
567 Объявляет — const FString CurrentFolder = Settings ? Settings->SkeletalClothingPackagingPath.Path : FString();
568 Если (CurrentFolder.IsEmpty())
570   Возвращает LOCTEXT("FolderFilterTooltipUnconfigured", "No Skeletal Clothing filter path set.\n" "Configure this folder in Project Settings → MetaHuman SDK → Skeletal Clothing.")
574 Возвращает FText::Format( LOCTEXT("FolderFilterTooltipFmt", "Show only Skeletal Clothing assets located under \"{0}\".\n" "Configure this folder in Project Settings → MetaHuman SDK → Skeletal Clothing."), FText::FromString(CurrentFolder))
```

<a id="sym-506370"></a>

## UE::MetaHuman::SNavigationSection::RebuildDisplayedItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 581 · function

```
void UE::MetaHuman::SNavigationSection::RebuildDisplayedItems()
```

AST · строки 581–613

```
583 Вызывает DisplayedItems.Reset()
584 Если (!SectionItem.IsValid())
586   Завершает вызов без значения
589 Объявляет — const TArray<TSharedRef<FMetaHumanAssetDescription>>& Source = SectionItem->GetItems();
591 Если (!bFolderFilterActive || !IsFolderFilterApplicable())
593   Записывает в DisplayedItems значение Source
594   Завершает вызов без значения
597 Объявляет — const UMetaHumanSDKSettings* Settings = GetDefault<UMetaHumanSDKSettings>();
598 Если (!Settings)
600   Записывает в DisplayedItems значение Source
601   Завершает вызов без значения
604 Объявляет — const FString& FilterRoot = Settings->SkeletalClothingPackagingPath.Path;
605 Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& Item : Source)
607   Объявляет — const FString PackagePath = Item->AssetData.PackagePath.ToString();
608   Если (FPathViews::IsParentPathOf(FilterRoot, PackagePath))
610     Вызывает DisplayedItems.Add(Item)
```

<a id="sym-506371"></a>

## UE::MetaHuman::SNavigationSection::OnSectionItemsChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 615 · function

```
void UE::MetaHuman::SNavigationSection::OnSectionItemsChanged()
```

AST · строки 615–622

```
617 Вызывает RebuildDisplayedItems()
618 Если (ItemsList.IsValid())
620   Вызывает ItemsList->RebuildList()
```

<a id="sym-506372"></a>

## UE::MetaHuman::SAssetGroupNavigation::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 626 · function

```
void UE::MetaHuman::SAssetGroupNavigation::Construct(const FArguments & InArgs)
```

AST · строки 626–642

```
628 Записывает в NavigateCallback значение InArgs._OnNavigate
630 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ExpandableArea.Border")) .BorderBackgroundColor(FLinearColor::White) .Padding(FMetaHumanStyleSet::Get().GetFloat("ItemNavigation.BorderPadding")) [ SAssignNew(SectionsSplitter, SSplitter) .PhysicalSplitterHandleSize(2) .Orientation(Orient_Vertical) ] ]
```

<a id="sym-506373"></a>

## UE::MetaHuman::SAssetGroupNavigation::Refresh

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 644 · function

```
void UE::MetaHuman::SAssetGroupNavigation::Refresh()
```

AST · строки 644–683

```
646 Объявляет — int32 InsertionCursor = 0;
647 Записывает в InsertionCursor значение UpdateSection(InsertionCursor, EMetaHumanAssetType::Character)
648 Записывает в InsertionCursor значение UpdateSection(InsertionCursor, EMetaHumanAssetType::CharacterAssembly)
649 Записывает в InsertionCursor значение UpdateSection(InsertionCursor, EMetaHumanAssetType::SkeletalClothing)
650 Записывает в InsertionCursor значение UpdateSection(InsertionCursor, EMetaHumanAssetType::OutfitClothing)
651 Вызывает UpdateSection(InsertionCursor, EMetaHumanAssetType::Groom)
654 Вызывает AllItems.Reset()
655 Перебор — for (const TSharedRef<FSectionItem>& Section : Sections)
657   Вызывает AllItems.Append(Section->GetItems())
661 Если (bMultiSelectMode)
663   Объявляет — TSet<FName> ValidKeys;
664   Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& Item : AllItems)
666     Вызывает ValidKeys.Add(Item->AssetData.PackageName)
669   Объявляет — const int32 CountBefore = CheckedItems.Num();
670   Записывает в CheckedItems значение CheckedItems.Intersect(ValidKeys)
672   Если (CheckedItems.IsEmpty())
674     Записывает в bMultiSelectMode значение false
675     Записывает в LastSingleClickItem значение nullptr
678   Если (CheckedItems.Num() != CountBefore)
680     Вызывает RefreshAllSectionLists()
```

<a id="sym-506374"></a>

## UE::MetaHuman::SAssetGroupNavigation::UpdateSection

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 685 · function

```
int32 UE::MetaHuman::SAssetGroupNavigation::UpdateSection(int32 InsertionCursor,EMetaHumanAssetType Type)
```

AST · строки 685–743

```
687 Объявляет — bool bHasSection = Sections.Num() > InsertionCursor && Sections[InsertionCursor]->GetType() == Type;
688 Объявляет — const TArray<FMetaHumanAssetDescription> Assets = UMetaHumanAssetManager::FindAssetsForPackaging(Type);
689 Если (Assets.IsEmpty())
691   Если (bHasSection)
694     Если (SectionsSplitter->SlotAt(InsertionCursor).GetSizingRule() == SSplitter::FractionOfParent)
696       Вызывает NavigateCallback.ExecuteIfBound(FNavigatePayload{})
698     Вызывает Sections.RemoveAt(InsertionCursor)
699     Вызывает SectionWidgets.RemoveAt(InsertionCursor)
700     Вызывает SectionsSplitter->RemoveAt(InsertionCursor)
703   Возвращает InsertionCursor
706 Если (!bHasSection)
708   Вызывает Sections.Insert(MakeShared<FSectionItem>(Type), InsertionCursor)
709   Вызывает Sections[InsertionCursor]->SetItems(Assets)
711   Объявляет — TSharedRef<SNavigationSection> NewSection = SNew(SNavigationSection) .OnNavigate_Lambda([this](const FNavigatePayload& InPayload) { if (InPayload.DetailItems.IsEmpty()) { return; } OnItemClicked(InPayload.DetailItems[0], InPayload.bIsCtrlClick); }) .OnExpand(FOnExpansionChanged::CreateSP(this, &SAssetGroupNavigation::OnExpansionChanged)) .SectionItem(Sections[InsertionCursor]) .InitiallyCollapsed(Sections.Num() > 1) .IsMultiSelectMode_Lambda([this]() { return bMultiSelectMode; }) .CheckedItems(&CheckedItems) .IsItemDisabledByRule(FOnIsItemDisabled::CreateSP(this, &SAssetGroupNavigation::IsRowDisabledByAssemblyRule));
727   Вызывает SectionWidgets.Insert(NewSection, InsertionCursor)
729   Операция — SectionsSplitter->AddSlot(InsertionCursor) .SizeRule(SSplitter::SizeToContent) .Resizable(false) [ NewSection ]
736 Иначе
738   Вызывает Sections[InsertionCursor]->SetItems(Assets)
742 Возвращает InsertionCursor + 1
```

<a id="sym-506375"></a>

## UE::MetaHuman::SAssetGroupNavigation::UpdateSection::__anonab6164260602

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 713 · function

```
UE::MetaHuman::SAssetGroupNavigation::UpdateSection::__anonab6164260602(const FNavigatePayload& InPayload)
```

Лямбда AST · строки 713–719

```
712 Захват лямбды — [this]
714 Если (InPayload.DetailItems.IsEmpty())
716   Завершает вызов без значения
718 Вызывает OnItemClicked(InPayload.DetailItems[0], InPayload.bIsCtrlClick)
```

<a id="sym-506376"></a>

## UE::MetaHuman::SAssetGroupNavigation::UpdateSection::__anonab6164260702

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 723 · function

```
UE::MetaHuman::SAssetGroupNavigation::UpdateSection::__anonab6164260702()
```

Лямбда AST · строки 723–723

```
723 Захват лямбды — [this]
723 Возвращает bMultiSelectMode
```

<a id="sym-506377"></a>

## UE::MetaHuman::SAssetGroupNavigation::OnItemClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 745 · function

```
void UE::MetaHuman::SAssetGroupNavigation::OnItemClicked(TSharedRef<FMetaHumanAssetDescription> Item,bool bIsCtrlHeld)
```

AST · строки 745–823

```
747 Если (bIsCtrlHeld)
754   Объявляет — const bool bWasMultiSelect = bMultiSelectMode;
755   Если (!bMultiSelectMode)
757     Записывает в bMultiSelectMode значение true
760     Если (LastSingleClickItem.IsValid())
762       Вызывает CheckedItems.Add(LastSingleClickItem->AssetData.PackageName)
771   Если (IsRowDisabledByAssemblyRule(Item))
773     Если (!bWasMultiSelect)
775       Вызывает RefreshAllSectionLists()
776       Если (LastSingleClickItem.IsValid())
778         Вызывает FireNavigateCallback(LastSingleClickItem.ToSharedRef())
781     Завершает вызов без значения
785   Объявляет — const FName Key = Item->AssetData.PackageName;
786   Если (CheckedItems.Contains(Key))
788     Вызывает CheckedItems.Remove(Key)
790     Если (CheckedItems.IsEmpty())
792       Записывает в bMultiSelectMode значение false
793       Записывает в LastSingleClickItem значение nullptr
794       Вызывает RefreshAllSectionLists()
796       Вызывает NavigateCallback.ExecuteIfBound(FNavigatePayload{})
797       Завершает вызов без значения
800   Иначе
802     Вызывает CheckedItems.Add(Key)
805   Вызывает RefreshAllSectionLists()
806   Вызывает FireNavigateCallback(Item)
808 Иначе
811   Записывает в bMultiSelectMode значение false
812   Вызывает CheckedItems.Reset()
813   Записывает в LastSingleClickItem значение Item
815   Вызывает RefreshAllSectionLists()
818   Объявляет — FNavigatePayload SinglePayload;
819   Записывает в SinglePayload.DetailItems значение {Item}
820   Записывает в SinglePayload.MultiSelectItems значение {Item}
821   Вызывает NavigateCallback.ExecuteIfBound(SinglePayload)
```

<a id="sym-506378"></a>

## UE::MetaHuman::SAssetGroupNavigation::FireNavigateCallback

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 825 · function

```
void UE::MetaHuman::SAssetGroupNavigation::FireNavigateCallback(TSharedRef<FMetaHumanAssetDescription> DetailItem)
```

AST · строки 825–840

```
828 Объявляет — TArray<TSharedRef<FMetaHumanAssetDescription>> MultiItems;
829 Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& Candidate : AllItems)
831   Если (CheckedItems.Contains(Candidate->AssetData.PackageName))
833     Вызывает MultiItems.Add(Candidate)
836 Объявляет — FNavigatePayload Payload;
837 Записывает в Payload.DetailItems значение {DetailItem}
838 Записывает в Payload.MultiSelectItems значение MultiItems
839 Вызывает NavigateCallback.ExecuteIfBound(Payload)
```

<a id="sym-506379"></a>

## UE::MetaHuman::SAssetGroupNavigation::RefreshAllSectionLists

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 842 · function

```
void UE::MetaHuman::SAssetGroupNavigation::RefreshAllSectionLists()
```

AST · строки 842–848

```
844 Перебор — for (const TSharedRef<SNavigationSection>& Section : SectionWidgets)
846   Вызывает Section->RefreshList()
```

<a id="sym-506380"></a>

## UE::MetaHuman::SAssetGroupNavigation::IsRowDisabledByAssemblyRule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 850 · function

```
bool UE::MetaHuman::SAssetGroupNavigation::IsRowDisabledByAssemblyRule(const TSharedPtr<FMetaHumanAssetDescription> & Item) const
```

AST · строки 850–906

```
852 Если (!Item.IsValid())
854   Возвращает false
857 Объявляет — const FName ItemKey = Item->AssetData.PackageName;
861 Если (bMultiSelectMode)
863   Если (CheckedItems.Contains(ItemKey))
865     Возвращает false
868 Иначе
868   Если (LastSingleClickItem.IsValid() && LastSingleClickItem->AssetData.PackageName == ItemKey)
870     Возвращает false
875 Объявляет — const bool bOperativeSetNonEmpty = bMultiSelectMode ? !CheckedItems.IsEmpty() : LastSingleClickItem.IsValid();
878 Если (!bOperativeSetNonEmpty)
880   Возвращает false
884 Если (Item->AssetType == EMetaHumanAssetType::CharacterAssembly)
886   Возвращает true
889 Если (bMultiSelectMode)
894   Перебор — for (const TSharedRef<FMetaHumanAssetDescription>& Candidate : AllItems)
896     Если (CheckedItems.Contains(Candidate->AssetData.PackageName) && Candidate->AssetType == EMetaHumanAssetType::CharacterAssembly)
899       Возвращает true
902   Возвращает false
905 Возвращает LastSingleClickItem->AssetType == EMetaHumanAssetType::CharacterAssembly
```

<a id="sym-506381"></a>

## UE::MetaHuman::SAssetGroupNavigation::SelectAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 908 · function

```
void UE::MetaHuman::SAssetGroupNavigation::SelectAsset(const FAssetData & Asset)
```

AST · строки 908–929

```
910 Если (!Asset.IsValid())
912   Завершает вызов без значения
915 Перебор — for (const TSharedRef<SNavigationSection>& Section : SectionWidgets)
919   Вызывает Section->Expand()
920   Если (Section->SelectAsset(Asset))
922     Завершает вызов без значения
927   Вызывает Section->Collapse()
```

<a id="sym-506382"></a>

## UE::MetaHuman::SAssetGroupNavigation::OnExpansionChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.cpp, строка 931 · function

```
void UE::MetaHuman::SAssetGroupNavigation::OnExpansionChanged(TSharedPtr<FSectionItem> ExpandedSection,bool bIsExpanded)
```

AST · строки 931–947

```
933 Цикл — for (int i = 0; i < SectionsSplitter->GetChildren()->Num(); i++)
935   Если (Sections[i] != ExpandedSection || !bIsExpanded)
937     Объявляет — TSharedRef<SWidget> Item = SectionsSplitter->GetChildren()->GetChildAt(i);
938     Объявляет — TSharedRef<SNavigationSection> NavigationSection = StaticCastSharedRef<SNavigationSection>(Item);
939     Вызывает NavigationSection->Collapse()
940     Вызывает SectionsSplitter->SlotAt(i).SetSizingRule(SSplitter::SizeToContent)
942   Иначе
944     Вызывает SectionsSplitter->SlotAt(i).SetSizingRule(SSplitter::FractionOfParent)
```

<a id="sym-506383"></a>

## UE::MetaHuman::SNavigationEntry::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 22 · function

```
UE::MetaHuman::SNavigationEntry::SLATE_BEGIN_ARGS(SNavigationEntry)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-506384"></a>

## UE::MetaHuman::SNavigationEntry::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 25 · prototype

```
UE::MetaHuman::SNavigationEntry::SLATE_ARGUMENT(TSharedPtr<FMetaHumanAssetDescription>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-506385"></a>

## UE::MetaHuman::SNavigationEntry::GetIconForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 41 · prototype

```
const FSlateBrush * UE::MetaHuman::SNavigationEntry::GetIconForItem() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506340)

<a id="sym-506386"></a>

## UE::MetaHuman::SNavigationEntry::GetMarginForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 42 · prototype

```
FMargin UE::MetaHuman::SNavigationEntry::GetMarginForItem() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506341)

<a id="sym-506387"></a>

## UE::MetaHuman::SNavigationEntry::GetCheckBoxVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 45 · prototype

```
EVisibility UE::MetaHuman::SNavigationEntry::GetCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506342)

Комментарий исходника

```
Checkbox visibility — only shown in multi-select mode.
```

<a id="sym-506388"></a>

## UE::MetaHuman::SNavigationEntry::IsContentEnabled

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 49 · prototype

```
bool UE::MetaHuman::SNavigationEntry::IsContentEnabled() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506338)

Комментарий исходника

```
Inverse of IsDisabledByRuleAttr — bound to the content wrapper's IsEnabled so the row's
 inner widgets dim and the checkbox blocks input, but plain row clicks still propagate.
```

<a id="sym-506389"></a>

## UE::MetaHuman::SNavigationEntry::GetItemTooltip

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 53 · prototype

```
FText UE::MetaHuman::SNavigationEntry::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506339)

Комментарий исходника

```
Returns the Assembly-restriction message when disabled, else the asset name (which also
 serves as the ellipsis-overflow tooltip on the text block).
```

<a id="sym-506390"></a>

## UE::MetaHuman::DECLARE_DELEGATE

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 61 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE(FOnUpdateItems)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateItems). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-506391"></a>

## UE::MetaHuman::FSectionItem::FSectionItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 67 · prototype

```
UE::MetaHuman::FSectionItem::FSectionItem()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506392"></a>

## UE::MetaHuman::FSectionItem::FSectionItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 68 · prototype

```
UE::MetaHuman::FSectionItem::FSectionItem(const EMetaHumanAssetType Type)
```

[Разбор связанной реализации](symbols-0507.md#sym-506343)

<a id="sym-506393"></a>

## UE::MetaHuman::FSectionItem::SetItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 69 · prototype

```
void UE::MetaHuman::FSectionItem::SetItems(const TArray<FMetaHumanAssetDescription> & SourceItems)
```

[Разбор связанной реализации](symbols-0507.md#sym-506344)

<a id="sym-506394"></a>

## UE::MetaHuman::FSectionItem::GetItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 70 · prototype

```
const TArray<TSharedRef<FMetaHumanAssetDescription>> & UE::MetaHuman::FSectionItem::GetItems() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506346)

<a id="sym-506395"></a>

## UE::MetaHuman::FSectionItem::GetType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 71 · prototype

```
const EMetaHumanAssetType UE::MetaHuman::FSectionItem::GetType() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506347)

<a id="sym-506396"></a>

## UE::MetaHuman::FSectionItem::GetName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 72 · prototype

```
const FText & UE::MetaHuman::FSectionItem::GetName() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506348)

<a id="sym-506397"></a>

## UE::MetaHuman::FSectionItem::SetOnUpdateItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 73 · prototype

```
void UE::MetaHuman::FSectionItem::SetOnUpdateItems(const FOnUpdateItems & Callback)
```

[Разбор связанной реализации](symbols-0507.md#sym-506349)

<a id="sym-506398"></a>

## UE::MetaHuman::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 103 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_OneParam(FOnNavigate,const FNavigatePayload &)
```

Явное объявление · строки 103–103

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNavigate,const FNavigatePayload &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506399"></a>

## UE::MetaHuman::DECLARE_DELEGATE_TwoParams

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 105 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_TwoParams(FOnExpansionChanged,TSharedPtr<FSectionItem>,bool)
```

Явное объявление · строки 105–105

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExpansionChanged,TSharedPtr<FSectionItem>,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-506400"></a>

## UE::MetaHuman::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 110 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnIsItemDisabled,const TSharedPtr<FMetaHumanAssetDescription> &)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsItemDisabled,const TSharedPtr<FMetaHumanAssetDescription> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-506401"></a>

## UE::MetaHuman::SNavigationSection::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 116 · function

```
UE::MetaHuman::SNavigationSection::SLATE_BEGIN_ARGS(SNavigationSection)
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-506402"></a>

## UE::MetaHuman::SNavigationSection::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 119 · prototype

```
UE::MetaHuman::SNavigationSection::SLATE_ARGUMENT(TSharedPtr<FSectionItem>,SectionItem)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-506403"></a>

## UE::MetaHuman::SNavigationSection::Collapse

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 131 · prototype

```
void UE::MetaHuman::SNavigationSection::Collapse()
```

[Разбор связанной реализации](symbols-0507.md#sym-506357)

<a id="sym-506404"></a>

## UE::MetaHuman::SNavigationSection::Expand

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 134 · prototype

```
void UE::MetaHuman::SNavigationSection::Expand()
```

[Разбор связанной реализации](symbols-0507.md#sym-506359)

Комментарий исходника

```
Programmatically expand this section. The parent SAssetGroupNavigation collapses other sections automatically.
```

<a id="sym-506405"></a>

## UE::MetaHuman::SNavigationSection::RefreshList

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 137 · prototype

```
void UE::MetaHuman::SNavigationSection::RefreshList()
```

[Разбор связанной реализации](symbols-0507.md#sym-506358)

Комментарий исходника

```
Rebuild the list so checkbox widgets re-query their state.
```

<a id="sym-506406"></a>

## UE::MetaHuman::SNavigationSection::SelectAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 144 · prototype

```
bool UE::MetaHuman::SNavigationSection::SelectAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-0507.md#sym-506360)

Комментарий исходника

```
If this section currently displays an item with the supplied asset data, select it on
the SListView and fire the navigate callback. Returns true if a matching item was
found and selected, false otherwise.
```

<a id="sym-506407"></a>

## UE::MetaHuman::SNavigationSection::OnGenerateWidgetForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 147 · prototype

```
TSharedRef<ITableRow> UE::MetaHuman::SNavigationSection::OnGenerateWidgetForItem(TSharedRef<FMetaHumanAssetDescription> Item,const TSharedRef<STableViewBase> & Owner)
```

[Разбор связанной реализации](symbols-0507.md#sym-506351)

<a id="sym-506408"></a>

## UE::MetaHuman::SNavigationSection::OnSelectionChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 149 · prototype

```
void UE::MetaHuman::SNavigationSection::OnSelectionChanged(const TSharedPtr<FMetaHumanAssetDescription> Item,ESelectInfo::Type Type) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506355)

<a id="sym-506409"></a>

## UE::MetaHuman::SNavigationSection::OnExpansionChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 150 · prototype

```
void UE::MetaHuman::SNavigationSection::OnExpansionChanged(bool bIsExpanded) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506356)

<a id="sym-506410"></a>

## UE::MetaHuman::SNavigationSection::ToggleChecked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 153 · prototype

```
void UE::MetaHuman::SNavigationSection::ToggleChecked(TSharedRef<FMetaHumanAssetDescription> Item)
```

[Разбор связанной реализации](symbols-0507.md#sym-506354)

Комментарий исходника

```
Toggle the checked state of an item and notify the parent navigation.
```

<a id="sym-506411"></a>

## UE::MetaHuman::SNavigationSection::GetCheckedCountInSection

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 156 · prototype

```
int32 UE::MetaHuman::SNavigationSection::GetCheckedCountInSection() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506361)

Комментарий исходника

```
Returns the number of items in this section that are currently checked.
```

<a id="sym-506412"></a>

## UE::MetaHuman::SNavigationSection::GetSelectionBadgeText

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 159 · prototype

```
FText UE::MetaHuman::SNavigationSection::GetSelectionBadgeText() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506362)

Комментарий исходника

```
Builds the display text for the selection badge (e.g. "(2 selected)").
```

<a id="sym-506413"></a>

## UE::MetaHuman::SNavigationSection::GetSelectionBadgeVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 162 · prototype

```
EVisibility UE::MetaHuman::SNavigationSection::GetSelectionBadgeVisibility() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506363)

Комментарий исходника

```
Badge is visible in multi-select mode when this section has checked items.
```

<a id="sym-506414"></a>

## UE::MetaHuman::SNavigationSection::IsFolderFilterApplicable

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 165 · prototype

```
bool UE::MetaHuman::SNavigationSection::IsFolderFilterApplicable() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506364)

Комментарий исходника

```
True when this section supports the configured-folder filter (currently SkeletalClothing only).
```

<a id="sym-506415"></a>

## UE::MetaHuman::SNavigationSection::IsFolderFilterPathConfigured

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 168 · prototype

```
bool UE::MetaHuman::SNavigationSection::IsFolderFilterPathConfigured() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506365)

Комментарий исходника

```
True when the configured Skeletal Clothing folder is non-empty — drives the filter button's enabled state.
```

<a id="sym-506416"></a>

## UE::MetaHuman::SNavigationSection::GetFolderFilterButtonVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 171 · prototype

```
EVisibility UE::MetaHuman::SNavigationSection::GetFolderFilterButtonVisibility() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506366)

Комментарий исходника

```
Folder filter button is visible only when IsFolderFilterApplicable() is true.
```

<a id="sym-506417"></a>

## UE::MetaHuman::SNavigationSection::GetFolderFilterButtonCheckedState

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 173 · prototype

```
ECheckBoxState UE::MetaHuman::SNavigationSection::GetFolderFilterButtonCheckedState() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506367)

<a id="sym-506418"></a>

## UE::MetaHuman::SNavigationSection::OnFolderFilterButtonCheckChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 174 · prototype

```
void UE::MetaHuman::SNavigationSection::OnFolderFilterButtonCheckChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0507.md#sym-506368)

<a id="sym-506419"></a>

## UE::MetaHuman::SNavigationSection::GetFolderFilterButtonTooltip

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 175 · prototype

```
FText UE::MetaHuman::SNavigationSection::GetFolderFilterButtonTooltip() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506369)

<a id="sym-506420"></a>

## UE::MetaHuman::SNavigationSection::RebuildDisplayedItems

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 178 · prototype

```
void UE::MetaHuman::SNavigationSection::RebuildDisplayedItems()
```

[Разбор связанной реализации](symbols-0507.md#sym-506370)

Комментарий исходника

```
Repopulates DisplayedItems from SectionItem according to the current filter state.
```

<a id="sym-506421"></a>

## UE::MetaHuman::SNavigationSection::OnSectionItemsChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 181 · prototype

```
void UE::MetaHuman::SNavigationSection::OnSectionItemsChanged()
```

[Разбор связанной реализации](symbols-0507.md#sym-506371)

Комментарий исходника

```
Called when SectionItem's underlying item list changes.
```

<a id="sym-506422"></a>

## UE::MetaHuman::SAssetGroupNavigation::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 210 · function

```
UE::MetaHuman::SAssetGroupNavigation::SLATE_BEGIN_ARGS(SAssetGroupNavigation)
```

AST · строки 210–212

```
211 Пустое тело функции.
```

<a id="sym-506423"></a>

## UE::MetaHuman::SAssetGroupNavigation::SLATE_EVENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 213 · prototype

```
UE::MetaHuman::SAssetGroupNavigation::SLATE_EVENT(FOnNavigate,OnNavigate)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-506424"></a>

## UE::MetaHuman::SAssetGroupNavigation::OnExpansionChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 217 · prototype

```
void UE::MetaHuman::SAssetGroupNavigation::OnExpansionChanged(TSharedPtr<FSectionItem> Section,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0507.md#sym-506382)

<a id="sym-506425"></a>

## UE::MetaHuman::SAssetGroupNavigation::Refresh

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 218 · prototype

```
void UE::MetaHuman::SAssetGroupNavigation::Refresh()
```

[Разбор связанной реализации](symbols-0507.md#sym-506373)

<a id="sym-506426"></a>

## UE::MetaHuman::SAssetGroupNavigation::SelectAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 225 · prototype

```
void UE::MetaHuman::SAssetGroupNavigation::SelectAsset(const FAssetData & Asset)
```

[Разбор связанной реализации](symbols-0507.md#sym-506381)

Комментарий исходника

```
Locate the section containing the supplied asset, expand it, and select the matching
item. Does nothing if no section currently lists the asset (e.g. it is not a packageable
MetaHuman type, or the navigation has not been refreshed since the asset was created).
```

<a id="sym-506427"></a>

## UE::MetaHuman::SAssetGroupNavigation::UpdateSection

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 228 · prototype

```
int32 UE::MetaHuman::SAssetGroupNavigation::UpdateSection(int32 DesiredIndex,EMetaHumanAssetType Type)
```

[Разбор связанной реализации](symbols-0507.md#sym-506374)

<a id="sym-506428"></a>

## UE::MetaHuman::SAssetGroupNavigation::OnItemClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 235 · prototype

```
void UE::MetaHuman::SAssetGroupNavigation::OnItemClicked(TSharedRef<FMetaHumanAssetDescription> Item,bool bIsCtrlHeld)
```

[Разбор связанной реализации](symbols-0507.md#sym-506377)

Комментарий исходника

```
Called by a section when a list item is clicked.
Handles both normal clicks (exit multi-select, set single detail item) and
Ctrl+clicks (enter/extend multi-select, toggle the clicked item's checked state).
```

<a id="sym-506429"></a>

## UE::MetaHuman::SAssetGroupNavigation::RefreshAllSectionLists

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 238 · prototype

```
void UE::MetaHuman::SAssetGroupNavigation::RefreshAllSectionLists()
```

[Разбор связанной реализации](symbols-0507.md#sym-506379)

Комментарий исходника

```
Rebuild all section lists so checkbox visibility/state is refreshed.
```

<a id="sym-506430"></a>

## UE::MetaHuman::SAssetGroupNavigation::FireNavigateCallback

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 241 · prototype

```
void UE::MetaHuman::SAssetGroupNavigation::FireNavigateCallback(TSharedRef<FMetaHumanAssetDescription> DetailItem)
```

[Разбор связанной реализации](symbols-0507.md#sym-506378)

Комментарий исходника

```
Build the multi-select array from CheckedItems and fire NavigateCallback.
```

<a id="sym-506431"></a>

## UE::MetaHuman::SAssetGroupNavigation::IsRowDisabledByAssemblyRule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SAssetGroupNavigation.h, строка 252 · prototype

```
bool UE::MetaHuman::SAssetGroupNavigation::IsRowDisabledByAssemblyRule(const TSharedPtr<FMetaHumanAssetDescription> & Item) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506380)

Комментарий исходника

```
Returns true if Item should be disabled because adding it to the current selection
would create a multi-item set containing a MetaHuman Assembly. Rule:
  * Item not already in the operative set, AND
  * the operative set is non-empty, AND
  * the operative set contains a CharacterAssembly OR Item is a CharacterAssembly.
The operative set is CheckedItems (resolved to descriptions) in multi-select mode,
or {LastSingleClickItem} in single-select mode.
```

<a id="sym-506432"></a>

## UE::MetaHuman::SImportItemView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 26 · function

```
UE::MetaHuman::SImportItemView::SLATE_BEGIN_ARGS(SImportItemView)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-506433"></a>

## UE::MetaHuman::SImportItemView::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 29 · function

```
UE::MetaHuman::SImportItemView::SLATE_END_ARGS()
```

Границы Ctags · строки 29–87

```
33 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FMetaHumanStyleSet::Get().GetBrush("MetaHumanManager.RoundedBorder")) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.Padding")) [ SNew(SVerticalBox) // Asset Title + SVerticalBox::Slot() .AutoHeight() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.DetailsSectionMargin")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.TitleTextMargin")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.TitleIconMargin")) [ SNew(SImage) .Image(this, &SImportItemView::GetItemAssetTypeIcon) ] + SHorizontalBox::Slot() .FillContentWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.TitleFont")) .Text(this, &SImportItemView::GetItemName) .ColorAndOpacity(FStyleColors::White) ] ] + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemDetails.TitleTextMargin")) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.DetailsTextFont")) .Text(this, &SImportItemView::GetItemAssetType) ] ] + SVerticalBox::Slot() .FillContentHeight(1) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(ReportView, SMetaHumanAssetReportView) .ReportType(SMetaHumanAssetReportView::EReportType::Import) ] ] ] ]
```

<a id="sym-506434"></a>

## UE::MetaHuman::SImportItemView::SetImportResult

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 89 · function

```
void UE::MetaHuman::SImportItemView::SetImportResult(TSharedPtr<FImportResult> Item)
```

AST · строки 89–96

```
91 Если (Item)
93   Записывает в CurrentItem значение Item
94   Вызывает ReportView->SetReport(Item->Report.Get())
```

<a id="sym-506435"></a>

## UE::MetaHuman::SImportItemView::GetItemName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 98 · function

```
FText UE::MetaHuman::SImportItemView::GetItemName() const
```

AST · строки 98–105

```
100 Если (CurrentItem.IsValid() && CurrentItem->Target.IsValid())
102   Возвращает FText::FromName(CurrentItem->Target->GetFName())
104 Возвращает LOCTEXT("NoNameAvailable", "None")
```

<a id="sym-506436"></a>

## UE::MetaHuman::SImportItemView::GetItemAssetType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 107 · function

```
FText UE::MetaHuman::SImportItemView::GetItemAssetType() const
```

AST · строки 107–133

```
109 Если (CurrentItem.IsValid() && CurrentItem->Target.IsValid())
111   Если (Cast<UGroomBindingAsset>(CurrentItem->Target.Get()))
113     Возвращает LOCTEXT("GroomAssetType", "Groom")
115   Если (Cast<USkeletalMesh>(CurrentItem->Target.Get()))
117     Возвращает LOCTEXT("ClothingAssetType", "Clothing")
119   Если (Cast<UBlueprint>(CurrentItem->Target.Get()))
121     Возвращает LOCTEXT("MetaHumanAssetType", "MetaHuman")
123   Если (FMetaHumanCharacterVerification::Get().IsCharacterAsset(CurrentItem->Target.Get()))
125     Возвращает LOCTEXT("MetaHumanAssetType", "MetaHuman")
127   Если (FMetaHumanCharacterVerification::Get().IsOutfitAsset(CurrentItem->Target.Get()))
129     Возвращает LOCTEXT("ClothingAssetType", "Clothing")
132 Возвращает LOCTEXT("UnknownAssetType", "Unknown")
```

<a id="sym-506437"></a>

## UE::MetaHuman::SImportItemView::GetItemAssetTypeIcon

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 135 · function

```
const FSlateBrush * UE::MetaHuman::SImportItemView::GetItemAssetTypeIcon() const
```

AST · строки 135–161

```
137 Если (CurrentItem.IsValid() && CurrentItem->Target.IsValid())
139   Если (Cast<UGroomBindingAsset>(CurrentItem->Target.Get()))
141     Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.GroomIcon")
143   Если (Cast<USkeletalMesh>(CurrentItem->Target.Get()))
145     Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.ClothingIcon")
147   Если (Cast<UBlueprint>(CurrentItem->Target.Get()))
149     Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.CharacterIcon")
151   Если (FMetaHumanCharacterVerification::Get().IsCharacterAsset(CurrentItem->Target.Get()))
153     Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.CharacterIcon")
155   Если (FMetaHumanCharacterVerification::Get().IsOutfitAsset(CurrentItem->Target.Get()))
157     Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.ClothingIcon")
160 Возвращает FMetaHumanStyleSet::Get().GetBrush("ItemDetails.DefaultIcon")
```

<a id="sym-506438"></a>

## UE::MetaHuman::SImportItemEntry::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 171 · function

```
UE::MetaHuman::SImportItemEntry::SLATE_BEGIN_ARGS(SImportItemEntry)
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-506439"></a>

## UE::MetaHuman::SImportItemEntry::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 174 · function

```
UE::MetaHuman::SImportItemEntry::SLATE_ARGUMENT(TSharedPtr<FImportResult>,Item)
```

Границы Ctags · строки 174–208

```
179 Записывает в RowData значение Args._Item
181 Вызывает STableRow::Construct( STableRow::FArguments() .Content() [ SNew(SBox) .Padding(FMetaHumanStyleSet::Get().GetMargin("ItemNavigation.ListItemMargin")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.IconMargin")) .AutoWidth() [ SNew(SImage) .Image(this, &SImportItemEntry::GetIconForReport) ] + SHorizontalBox::Slot() .FillContentWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ItemDetails.ListItemFont")) .Text(this, &SImportItemEntry::GetTextForItem) ] ] ], OwnerTableView )
```

<a id="sym-506440"></a>

## UE::MetaHuman::SImportItemEntry::GetIconForReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 210 · function

```
const FSlateBrush * UE::MetaHuman::SImportItemEntry::GetIconForReport() const
```

AST · строки 210–225

```
212 Если (RowData.IsValid() && RowData->Report.IsValid())
214   Если (RowData->Report->GetReportResult() == EMetaHumanOperationResult::Failure)
216     Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.ErrorIcon")
218   Если (RowData->Report->HasWarnings())
220     Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.WarningIcon")
222   Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.SuccessIcon")
224 Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.NoReportIcon")
```

<a id="sym-506441"></a>

## UE::MetaHuman::SImportItemEntry::GetTextForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 227 · function

```
FText UE::MetaHuman::SImportItemEntry::GetTextForItem() const
```

AST · строки 227–234

```
229 Если (RowData.IsValid() && RowData->Target.IsValid())
231   Возвращает FText::FromString(RowData->Target->GetName())
233 Возвращает LOCTEXT("ImportFailedEntry", "Import Failed")
```

<a id="sym-506442"></a>

## UE::MetaHuman::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 240 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_OneParam(FOnNavigateImportedItem,TSharedPtr<FImportResult>)
```

Явное объявление · строки 240–240

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNavigateImportedItem,TSharedPtr<FImportResult>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506443"></a>

## UE::MetaHuman::SImportedItemsList::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 245 · function

```
UE::MetaHuman::SImportedItemsList::SLATE_BEGIN_ARGS(SImportedItemsList)
```

AST · строки 245–247

```
246 Пустое тело функции.
```

<a id="sym-506444"></a>

## UE::MetaHuman::SImportedItemsList::SLATE_EVENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 248 · function

```
UE::MetaHuman::SImportedItemsList::SLATE_EVENT(FOnNavigateImportedItem,OnNavigate)
```

Границы Ctags · строки 248–278

```
254 Записывает в NavigateCallback значение InArgs._OnNavigate
255 Записывает в Items значение InArgs._Items
256 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ExpandableArea.Border")) .BorderBackgroundColor(FLinearColor::White) .Padding(FMetaHumanStyleSet::Get().GetFloat("ItemNavigation.BorderPadding")) [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("ImportedAssetsTitle", "Imported Assets")) .AreaTitleFont(FMetaHumanStyleSet::Get().GetFontStyle("ItemNavigation.HeaderFont")) .HeaderPadding(FMetaHumanStyleSet::Get().GetFloat("ItemNavigation.HeaderPadding")) .InitiallyCollapsed(false) .Padding(0) .BodyContent() [ SNew(SListView<TSharedPtr<FImportResult>>) .ListItemsSource(&Items) .OnGenerateRow(this, &SImportedItemsList::OnGenerateWidgetForItem) .OnSelectionChanged(this, &SImportedItemsList::OnSelectionChanged) ] ] ]
```

<a id="sym-506445"></a>

## UE::MetaHuman::SImportedItemsList::OnSelectionChanged

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 280 · function

```
void UE::MetaHuman::SImportedItemsList::OnSelectionChanged(TSharedPtr<FImportResult> SelectedItem,ESelectInfo::Type Type) const
```

Передаёт управление NavigateCallback.ExecuteIfBound с аргументами SelectedItem. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает NavigateCallback.ExecuteIfBound(SelectedItem)
```

<a id="sym-506446"></a>

## UE::MetaHuman::SImportedItemsList::OnGenerateWidgetForItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 285 · function

```
TSharedRef<ITableRow> UE::MetaHuman::SImportedItemsList::OnGenerateWidgetForItem(TSharedPtr<FImportResult> Item,const TSharedRef<STableViewBase> & Owner)
```

AST · строки 285–289

```
287 Возвращает SNew(SImportItemEntry, Owner) .Item(Item)
```

<a id="sym-506447"></a>

## UE::MetaHuman::SImportSummary::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 296 · function

```
void UE::MetaHuman::SImportSummary::Construct(const FArguments & InArgs)
```

AST · строки 296–331

```
298 Записывает в ImportResults значение InArgs._ImportResults
300 Вызывает SWindow::Construct( SWindow::FArguments() .Title(LOCTEXT("ImportSummaryTitle", "Import Summary")) .SupportsMinimize(true) .SupportsMaximize(true) .ClientSize(FMetaHumanStyleSet::Get().GetVector("MetaHumanManager.WindowSize")) .MinWidth(FMetaHumanStyleSet::Get().GetFloat("MetaHumanManager.WindowMinWidth")) .MinHeight(FMetaHumanStyleSet::Get().GetFloat("MetaHumanManager.WindowMinHeight")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(FMetaHumanStyleSet::Get().GetFloat("MetaHumanManager.NavigationWidth")) .MaxWidth(FMetaHumanStyleSet::Get().GetFloat("MetaHumanManager.NavigationWidth")) .FillContentWidth(0) .VAlign(VAlign_Fill) [ SNew(SImportedItemsList) .Items(ImportResults) .OnNavigate(this, &SImportSummary::ChangeSelection) ] + SHorizontalBox::Slot() .AutoWidth() .FillContentWidth(1) .VAlign(VAlign_Fill) .Padding(FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.ItemViewPadding")) [ SAssignNew(ItemView, SImportItemView) ] ])
330 Вызывает ItemView->SetImportResult(ImportResults[0])
```

<a id="sym-506448"></a>

## UE::MetaHuman::SImportSummary::ChangeSelection

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.cpp, строка 333 · function

```
void UE::MetaHuman::SImportSummary::ChangeSelection(TSharedPtr<FImportResult> Item)
```

Передаёт управление ItemView->SetImportResult с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает ItemView->SetImportResult(Item)
```

<a id="sym-506449"></a>

## UE::MetaHuman::SImportSummary::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.h, строка 22 · function

```
UE::MetaHuman::SImportSummary::SLATE_BEGIN_ARGS(SImportSummary)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-506450"></a>

## UE::MetaHuman::SImportSummary::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.h, строка 25 · prototype

```
UE::MetaHuman::SImportSummary::SLATE_ARGUMENT(TArray<TSharedPtr<FImportResult>>,ImportResults)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-506451"></a>

## UE::MetaHuman::SImportSummary::ChangeSelection

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SImportSummary.h, строка 31 · prototype

```
void UE::MetaHuman::SImportSummary::ChangeSelection(TSharedPtr<FImportResult> Item)
```

[Разбор связанной реализации](symbols-0507.md#sym-506448)

<a id="sym-506452"></a>

## UE::MetaHuman::SReportDataItem::GetChildren

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 37 · function

```
void UE::MetaHuman::SReportDataItem::GetChildren(TSharedPtr<SReportDataItem> Item,TArray<TSharedPtr<SReportDataItem>> & ToPopulate)
```

Выполняет присваивание ToPopulate из Item->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в ToPopulate значение Item->Children
```

<a id="sym-506453"></a>

## UE::MetaHuman::SReportDataItem::GenerateRow

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 42 · prototype

```
TSharedRef<ITableRow> UE::MetaHuman::SReportDataItem::GenerateRow(TSharedPtr<SReportDataItem> Item,const TSharedRef<STableViewBase> & Owner)
```

[Разбор связанной реализации](symbols-0507.md#sym-506457)

<a id="sym-506454"></a>

## UE::MetaHuman::SReportItemRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 48 · function

```
UE::MetaHuman::SReportItemRow::SLATE_BEGIN_ARGS(SReportItemRow)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-506455"></a>

## UE::MetaHuman::SReportItemRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 51 · function

```
UE::MetaHuman::SReportItemRow::SLATE_ARGUMENT(TSharedPtr<SReportDataItem>,Item)
```

Границы Ctags · строки 51–87

```
56 Записывает в Item значение InArgs._Item
59 Вызывает ConstructInternal( STableRow::FArguments().Style(&FMetaHumanStyleSet::Get().GetWidgetStyle<FTableRowStyle>("MetaHumanManager.TreeViewItemStyle")), OwnerTableView )
65 Операция — ChildSlot .Padding(FMetaHumanStyleSet::Get().GetMargin(Item->Children.Num() ? "ReportView.SectionPadding" : "ReportView.EntryPadding")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .Padding(FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.IconMargin")) .AutoWidth() [ SNew(SImage) .Image(this, &SReportItemRow::GetIconForRow) .ColorAndOpacity(Item->Color) ] + SHorizontalBox::Slot() .FillContentWidth(1) [ SNew(STextBlock) .Text(Item->Name) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ReportView.EntryFont")) .AutoWrapText(true) ] ]
```

<a id="sym-506456"></a>

## UE::MetaHuman::SReportItemRow::GetIconForRow

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 89 · function

```
const FSlateBrush * UE::MetaHuman::SReportItemRow::GetIconForRow() const
```

AST · строки 89–97

```
91 Если (Item->Children.Num())
93   Возвращает IsItemExpanded() ? FAppStyle::Get().GetBrush("TreeArrow_Expanded") : FAppStyle::Get().GetBrush("TreeArrow_Collapsed")
96 Возвращает Item->Icon
```

<a id="sym-506457"></a>

## UE::MetaHuman::SReportDataItem::GenerateRow

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 102 · function

```
TSharedRef<ITableRow> UE::MetaHuman::SReportDataItem::GenerateRow(TSharedPtr<SReportDataItem> Item,const TSharedRef<STableViewBase> & Owner)
```

AST · строки 102–106

```
104 Возвращает SNew(SReportItemRow, Owner) .Item(Item)
```

<a id="sym-506458"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 108 · function

```
void UE::MetaHuman::SMetaHumanAssetReportView::Construct(const FArguments & InArgs)
```

AST · строки 108–155

```
110 Записывает в ReportType значение InArgs._ReportType
111 Операция — ChildSlot [ SAssignNew(ReportItemsTreeView, STreeView<TSharedPtr<SReportDataItem>>) .TreeViewStyle(&FMetaHumanStyleSet::Get().GetWidgetStyle<FTableViewStyle>("MetaHumanManager.TreeViewStyle")) .TreeItemsSource(&ReportData) .OnGetChildren_Static(SReportDataItem::GetChildren) .OnGenerateRow_Static(SReportDataItem::GenerateRow) .OnMouseButtonClick(this, &SMetaHumanAssetReportView::OnClickItem) .OnContextMenuOpening(this, &SMetaHumanAssetReportView::OnContextMenu) .HeaderRow(SNew(SHeaderRow) .Style(&FMetaHumanStyleSet::Get().GetWidgetStyle<FHeaderRowStyle>("MetaHumanManager.TreeHeaderRowStyle")) + SHeaderRow::Column("") .HeaderContentPadding(FMetaHumanStyleSet::Get().GetMargin("ReportView.HeaderPadding")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.IconMargin")) .AutoWidth() [ SNew(SImage) .Image(this, &SMetaHumanAssetReportView::GetIconForHeader) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillContentWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("ReportView.HeaderFont")) .Text(this, &SMetaHumanAssetReportView::GetTextForHeader) .ColorAndOpacity(FLinearColor::White) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .Visibility(this, &SMetaHumanAssetReportView::GetSaveButtonVisibility) .OnClicked(this, &SMetaHumanAssetReportView::OnSaveButtonClicked) .Text(LOCTEXT("SaveButtonText", "Save Report...")) ] ] ) ]
```

<a id="sym-506459"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnClickItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 157 · function

```
void UE::MetaHuman::SMetaHumanAssetReportView::OnClickItem(TSharedPtr<SReportDataItem> Item) const
```

AST · строки 157–169

```
159 Если (Item->Children.Num())
161   Вызывает ReportItemsTreeView->SetItemExpansion(Item, !ReportItemsTreeView->IsItemExpanded(Item))
163 Иначе
163   Если (Item->ItemTarget)
165     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
167     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(TArray{const_cast<UObject*>(Item->ItemTarget)})
```

<a id="sym-506460"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 171 · function

```
TSharedPtr<SWidget> UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu() const
```

AST · строки 171–219

```
173 Объявляет — const TArray<TSharedPtr<SReportDataItem>>& SelectedItems = ReportItemsTreeView->GetSelectedItems();
174 Если (Algo::AllOf(SelectedItems, [](const TSharedPtr<SReportDataItem>& Item) { return Item->Children.Num() != 0; }))
177   Возвращает nullptr
180 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
181 Вызывает MenuBuilder.BeginSection(TEXT("Selection"), LOCTEXT("Selection", "Selection"))
184 Если (Algo::AnyOf(SelectedItems, [](const TSharedPtr<SReportDataItem>& Item) { return Item->ItemTarget != nullptr; }))
186   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BrowseToAssets", "Browse To Asset(s)"), LOCTEXT("BrowseToAssetsTooltip", "Browse to the selected assets in the Content Browser."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.BrowseContent"), FUIAction( FExecuteAction::CreateSPLambda(this, [SelectedItems]() { FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); TArray<UObject*> ToSync; Algo::TransformIf(SelectedItems, ToSync, [](const TSharedPtr<SReportDataItem>& Item) { return Item->ItemTarget != nullptr; }, // Temporarily cast away const as SyncBrowserToAssets does not take const UObjects [](const TSharedPtr<SReportDataItem>& Item) { return const_cast<UObject*>(Item->ItemTarget); }); ContentBrowserModule.Get().SyncBrowserToAssets(ToSync); }) ) )
206 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyItemText", "Copy Selected Message(s) Text"), LOCTEXT("CopyItemTextTooltip", "Copy the selected message(s) text to the clipboard"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSPLambda(this, [SelectedItems]() { FString AllMessages = FString::JoinBy(SelectedItems, TEXT("\n"), [](const TSharedPtr<SReportDataItem>& Item) { return Item->Name.ToString(); }); FPlatformApplicationMisc::ClipboardCopy(*AllMessages); }) ) )
218 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-506461"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 174 · function

```
UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00102(const TSharedPtr<SReportDataItem>& Item)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — []
174 Возвращает Item->Children.Num() != 0
```

<a id="sym-506462"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 184 · function

```
UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00202(const TSharedPtr<SReportDataItem>& Item)
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — []
184 Возвращает Item->ItemTarget != nullptr
```

<a id="sym-506463"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 192 · function

```
UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00302()
```

Лямбда AST · строки 192–200

```
191 Захват лямбды — [SelectedItems]
193 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
194 Объявляет — TArray<UObject*> ToSync;
195 Вызывает Algo::TransformIf(SelectedItems, ToSync, [](const TSharedPtr<SReportDataItem>& Item) { return Item->ItemTarget != nullptr; }, // Temporarily cast away const as SyncBrowserToAssets does not take const UObjects [](const TSharedPtr<SReportDataItem>& Item) { return const_cast<UObject*>(Item->ItemTarget); })
199 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(ToSync)
```

<a id="sym-506464"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00302::__anondaa025a00402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 196 · function

```
UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00302::__anondaa025a00402(const TSharedPtr<SReportDataItem>& Item)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Возвращает Item->ItemTarget != nullptr
```

<a id="sym-506465"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00302::__anondaa025a00502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 198 · function

```
UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00302::__anondaa025a00502(const TSharedPtr<SReportDataItem>& Item)
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — []
198 Возвращает const_cast<UObject*>(Item->ItemTarget)
```

<a id="sym-506466"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00602

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 212 · function

```
UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00602()
```

Лямбда AST · строки 212–215

```
211 Захват лямбды — [SelectedItems]
213 Объявляет — FString AllMessages = FString::JoinBy(SelectedItems, TEXT("\n"), [](const TSharedPtr<SReportDataItem>& Item) { return Item->Name.ToString(); });
214 Вызывает FPlatformApplicationMisc::ClipboardCopy(*AllMessages)
```

<a id="sym-506467"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00602::__anondaa025a00702

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 213 · function

```
UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu::__anondaa025a00602::__anondaa025a00702(const TSharedPtr<SReportDataItem>& Item)
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — []
213 Возвращает Item->Name.ToString()
```

<a id="sym-506468"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::GetSaveButtonVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 221 · function

```
EVisibility UE::MetaHuman::SMetaHumanAssetReportView::GetSaveButtonVisibility() const
```

AST · строки 221–224

```
223 Возвращает Report.IsValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-506469"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnSaveButtonClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 226 · function

```
FReply UE::MetaHuman::SMetaHumanAssetReportView::OnSaveButtonClicked()
```

AST · строки 226–245

```
228 Объявляет — TArray<FString> SelectedFilenames;
229 Если (FDesktopPlatformModule::Get()->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), TEXT("Save as html file..."), TEXT(""), TEXT(""), TEXT("HTML file (*.html)|*.html"), EFileDialogFlags::None, SelectedFilenames))
238   Если (!SelectedFilenames.IsEmpty())
240     Вызывает FFileHelper::SaveStringToFile(Report->GenerateHtmlReport(), *SelectedFilenames[0])
244 Возвращает FReply::Handled()
```

<a id="sym-506470"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::GetIconForHeader

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 247 · function

```
const FSlateBrush * UE::MetaHuman::SMetaHumanAssetReportView::GetIconForHeader() const
```

AST · строки 247–262

```
249 Если (Report.IsValid())
251   Если (Report->GetReportResult() == EMetaHumanOperationResult::Failure)
253     Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.ErrorIcon")
255   Если (Report->HasWarnings())
257     Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.WarningIcon")
259   Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.SuccessIcon")
261 Возвращает FMetaHumanStyleSet::Get().GetBrush("ReportView.NoReportIcon")
```

<a id="sym-506471"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::GetTextForHeader

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 264 · function

```
FText UE::MetaHuman::SMetaHumanAssetReportView::GetTextForHeader() const
```

AST · строки 264–312

```
266 Если (Report.IsValid())
268   Если (Report->GetReportResult() == EMetaHumanOperationResult::Success)
270     Если (Report->HasWarnings())
272       Если (ReportType == EReportType::Verification)
274         Возвращает FText::Format(LOCTEXT("ReportTitleWarnings", "Asset has been verified with {0} {0}|plural(one=warning,other=warnings)"), Report->Warnings.Num())
276       Иначе
278         Возвращает FText::Format(LOCTEXT("ReportTitleImportWarnings", "Asset has been imported with {0} {0}|plural(one=warning,other=warnings)"), Report->Warnings.Num())
281     Если (Report->Infos.Num())
283       Если (ReportType == EReportType::Verification)
285         Возвращает FText::Format(LOCTEXT("ReportTitleInfo", "Asset has been verified with {0} {0}|plural(one=message,other=messages)"), Report->Warnings.Num())
287       Иначе
289         Возвращает FText::Format(LOCTEXT("ReportTitleImportInfo", "Asset has been imported with {0} {0}|plural(one=message,other=messages)"), Report->Warnings.Num())
292     Если (ReportType == EReportType::Verification)
294       Возвращает LOCTEXT("ReportTitleClean", "Asset has been verified with no messages")
296     Иначе
298       Возвращает LOCTEXT("ReportTitleImportClean", "Asset has been imported with no messages")
301   Если (ReportType == EReportType::Verification)
303     Возвращает FText::Format(LOCTEXT("ReportTitleErrors", "Asset has failed verification with {0} {0}|plural(one=error,other=errors)"), Report->Errors.Num())
305   Иначе
307     Возвращает FText::Format(LOCTEXT("ReportTitleImportErrors", "Asset has not been imported due to {0} {0}|plural(one=error,other=errors)"), Report->Errors.Num())
311 Возвращает LOCTEXT("VerificationTileNoVerification", "Asset has not been verified")
```

<a id="sym-506472"></a>

## UE::MetaHuman::CreateSection

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 314 · function

```
TSharedPtr<SReportDataItem> UE::MetaHuman::CreateSection(FText Title,const TArray<FMetaHumanAssetReportItem> & Source,FSlateColor Color)
```

AST · строки 314–327

```
316 Объявляет — TArray<TSharedPtr<SReportDataItem>> Items;
317 Перебор — for (const FMetaHumanAssetReportItem& Item : Source)
319   Вызывает Items.Add(MakeShared<SReportDataItem>( Item.Message, TArray<TSharedPtr<SReportDataItem>>{}, FMetaHumanStyleSet::Get().GetBrush("ReportView.BulletIcon"), Color, Item.ProjectItem))
326 Возвращает MakeShared<SReportDataItem>(Title, Items)
```

<a id="sym-506473"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::SetReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.cpp, строка 329 · function

```
void UE::MetaHuman::SMetaHumanAssetReportView::SetReport(UMetaHumanAssetReport * ReportToDisplay)
```

AST · строки 329–354

```
331 Вызывает Report.Reset(ReportToDisplay)
332 Вызывает ReportData.Reset()
333 Если (Report.IsValid())
335   Если (Report->Errors.Num())
337     Вызывает ReportData.Add(CreateSection(LOCTEXT("ErrorsSectionTitle", "Errors"), Report->Errors, FStyleColors::Error))
339   Если (Report->Warnings.Num())
341     Вызывает ReportData.Add(CreateSection(LOCTEXT("WarningsSectionTitle", "Warnings"), Report->Warnings, FStyleColors::Warning))
343   Если (Report->Infos.Num())
345     Вызывает ReportData.Add(CreateSection(LOCTEXT("InfoSectionTitle", "Info"), Report->Infos, FStyleColors::AccentBlue))
348 Вызывает ReportItemsTreeView->RebuildList()
350 Если (Report.IsValid() && Report->Errors.Num())
352   Вызывает ReportItemsTreeView->SetItemExpansion(ReportItemsTreeView->GetRootItems()[0], true)
```

<a id="sym-506474"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 23 · function

```
UE::MetaHuman::SMetaHumanAssetReportView::SLATE_BEGIN_ARGS(SMetaHumanAssetReportView)
```

AST · строки 23–26

```
24 Инициализирует — : _ReportType(EReportType::Verification)
25 Пустое тело функции.
```

<a id="sym-506475"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 27 · prototype

```
UE::MetaHuman::SMetaHumanAssetReportView::SLATE_ARGUMENT(EReportType,ReportType)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-506476"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::SetReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 31 · prototype

```
void UE::MetaHuman::SMetaHumanAssetReportView::SetReport(UMetaHumanAssetReport * ReportToDisplay)
```

[Разбор связанной реализации](symbols-0507.md#sym-506473)

<a id="sym-506477"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnClickItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 34 · prototype

```
void UE::MetaHuman::SMetaHumanAssetReportView::OnClickItem(TSharedPtr<SReportDataItem> Item) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506459)

<a id="sym-506478"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 35 · prototype

```
TSharedPtr<SWidget> UE::MetaHuman::SMetaHumanAssetReportView::OnContextMenu() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506460)

<a id="sym-506479"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::GetSaveButtonVisibility

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 36 · prototype

```
EVisibility UE::MetaHuman::SMetaHumanAssetReportView::GetSaveButtonVisibility() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506468)

<a id="sym-506480"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::OnSaveButtonClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 37 · prototype

```
FReply UE::MetaHuman::SMetaHumanAssetReportView::OnSaveButtonClicked()
```

[Разбор связанной реализации](symbols-0507.md#sym-506469)

<a id="sym-506481"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::GetIconForHeader

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 38 · prototype

```
const FSlateBrush * UE::MetaHuman::SMetaHumanAssetReportView::GetIconForHeader() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506470)

<a id="sym-506482"></a>

## UE::MetaHuman::SMetaHumanAssetReportView::GetTextForHeader

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAssetReportView.h, строка 39 · prototype

```
FText UE::MetaHuman::SMetaHumanAssetReportView::GetTextForHeader() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506471)

<a id="sym-506483"></a>

## SMetaHumanAuthenticationMenuButton::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 34 · function

```
void SMetaHumanAuthenticationMenuButton::Construct(const FArguments & InArgs)
```

AST · строки 34–63

```
36 Объявляет — using namespace UE::MetaHuman::Private;
37 Записывает в CachedAccountUsernameText значение NoUserSignedInText
38 Записывает в CachedAccountIDText значение NoUserIDText
40 Операция — ChildSlot [ SNew(SBox) .WidthOverride(MenuButtonSize) .HeightOverride(MenuButtonSize) [ SNew(SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), TEXT("HoverHintOnly")) .OnGetMenuContent(this, &SMetaHumanAuthenticationMenuButton::MakeAuthenticationMenuOptionsWidget) .ToolTipText(LOCTEXT("AuthenticationMenuButton_ToolTipText", "Open the Authentication menu")) .ButtonContent() [ SNew(SBox) .WidthOverride(MenuButtonSize) .HeightOverride(MenuButtonSize) [ SNew(SImage) .Image(UE::MetaHuman::FMetaHumanStyleSet::Get().GetBrush("UserIcon")) ] ] ] ]
```

<a id="sym-506484"></a>

## SMetaHumanAuthenticationMenuButton::MakeAuthenticationMenuOptionsWidget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 65 · function

```
TSharedRef<SWidget> SMetaHumanAuthenticationMenuButton::MakeAuthenticationMenuOptionsWidget()
```

AST · строки 65–117

```
67 Объявляет — using namespace UE::MetaHuman::ServiceAuthentication;
68 Объявляет — using namespace UE::MetaHuman::Private;
70 Вызывает CheckHasLoggedInUserAsync(FOnCheckHasLoggedInUserCompleteDelegate::CreateLambda( [](bool bSignedIn, FString InAccountIdString, FString InAccountUserName) { CachedAccountUsernameText = bSignedIn ? FText::FromString(InAccountUserName).ToUpper() : UE::MetaHuman::Private::NoUserSignedInText; CachedAccountIDText = bSignedIn ? FText::FromString(InAccountIdString).ToUpper() : UE::MetaHuman::Private::NoUserIDText; }))
77 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
78 Если (!ToolMenus->IsMenuRegistered(AuthenticationMenuName))
80   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(AuthenticationMenuName);
81   Объявляет — FToolMenuSection& Section = Menu->AddSection("Authentication", FText::GetEmpty());
82   Вызывает Section.AddEntry ( FToolMenuEntry::InitWidget ( TEXT("AccountUsernameText"), MakeAccountUsernameTextWidget(), FText::GetEmpty() ) )
92   Вызывает Section.AddEntry ( FToolMenuEntry::InitWidget ( TEXT("AccountIDText"), MakeAccountIDTextWidget(), FText::GetEmpty() ) )
102   Вызывает Section.AddSeparator(NAME_None)
104   Вызывает Section.AddEntry ( FToolMenuEntry::InitWidget ( TEXT("SignOutButton"), MakeSignOutButtonWidget(), FText::GetEmpty() ) )
115 Объявляет — FToolMenuContext Context;
116 Возвращает ToolMenus->GenerateWidget(AuthenticationMenuName, Context)
```

<a id="sym-506485"></a>

## SMetaHumanAuthenticationMenuButton::MakeAuthenticationMenuOptionsWidget::__anona13b93ba0102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 72 · function

```
SMetaHumanAuthenticationMenuButton::MakeAuthenticationMenuOptionsWidget::__anona13b93ba0102(bool bSignedIn, FString InAccountIdString, FString InAccountUserName)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — []
73 Записывает в CachedAccountUsernameText значение bSignedIn ? FText::FromString(InAccountUserName).ToUpper() : UE::MetaHuman::Private::NoUserSignedInText
74 Записывает в CachedAccountIDText значение bSignedIn ? FText::FromString(InAccountIdString).ToUpper() : UE::MetaHuman::Private::NoUserIDText
```

<a id="sym-506486"></a>

## SMetaHumanAuthenticationMenuButton::MakeAccountUsernameTextWidget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 119 · function

```
TSharedRef<SWidget> SMetaHumanAuthenticationMenuButton::MakeAccountUsernameTextWidget() const
```

AST · строки 119–143

```
121 Объявляет — using namespace UE::MetaHuman::Private;
123 Возвращает SNew(SBox) .HAlign(HAlign_Center) .Padding(8.f, 8.f, 8.f, 4.f) [ SNew(STextBlock) .Font(UE::MetaHuman::FMetaHumanStyleSet::Get().GetFontStyle(TEXT("MetaHumanSDKEditor.AuthenticationMenuFont"))) .ColorAndOpacity(FStyleColors::AccentGray) .Text_Lambda([](){ return CachedAccountUsernameText; }) .ToolTipText_Lambda([]() { const FText UsernameText = CachedAccountUsernameText.ToString() != NoUserSignedInText.ToString() ? CachedAccountUsernameText : NoUserSignedInToolTipText; return FText::Format(LOCTEXT("AccountUsernameTextBlock_ToolTipText", "Account Username: {0}"), UsernameText); }) ]
```

<a id="sym-506487"></a>

## SMetaHumanAuthenticationMenuButton::MakeAccountUsernameTextWidget::__anona13b93ba0202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 131 · function

```
SMetaHumanAuthenticationMenuButton::MakeAccountUsernameTextWidget::__anona13b93ba0202()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — []
131 Возвращает CachedAccountUsernameText
```

<a id="sym-506488"></a>

## SMetaHumanAuthenticationMenuButton::MakeAccountUsernameTextWidget::__anona13b93ba0302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 133 · function

```
SMetaHumanAuthenticationMenuButton::MakeAccountUsernameTextWidget::__anona13b93ba0302()
```

Лямбда AST · строки 133–141

```
132 Захват лямбды — []
134 Объявляет — const FText UsernameText = CachedAccountUsernameText.ToString() != NoUserSignedInText.ToString() ? CachedAccountUsernameText : NoUserSignedInToolTipText;
139 Возвращает FText::Format(LOCTEXT("AccountUsernameTextBlock_ToolTipText", "Account Username: {0}"), UsernameText)
```

<a id="sym-506489"></a>

## SMetaHumanAuthenticationMenuButton::MakeAccountIDTextWidget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 145 · function

```
TSharedRef<SWidget> SMetaHumanAuthenticationMenuButton::MakeAccountIDTextWidget() const
```

AST · строки 145–169

```
147 Объявляет — using namespace UE::MetaHuman::Private;
149 Возвращает SNew(SBox) .HAlign(HAlign_Center) .Padding(8.f, 4.f, 8.f, 8.f) [ SNew(STextBlock) .Font(UE::MetaHuman::FMetaHumanStyleSet::Get().GetFontStyle(TEXT("MetaHumanSDKEditor.AuthenticationMenuFont"))) .ColorAndOpacity(FStyleColors::AccentGray) .Text_Lambda([]() { return CachedAccountIDText; }) .ToolTipText_Lambda([]() { const FText IDText = CachedAccountIDText.ToString() != NoUserIDText.ToString() ? CachedAccountIDText : NoUserSignedInToolTipText; return FText::Format(LOCTEXT("AccountIDTextBlock_ToolTipText", "Account ID: {0}"), IDText); }) ]
```

<a id="sym-506490"></a>

## SMetaHumanAuthenticationMenuButton::MakeAccountIDTextWidget::__anona13b93ba0402

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 157 · function

```
SMetaHumanAuthenticationMenuButton::MakeAccountIDTextWidget::__anona13b93ba0402()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — []
157 Возвращает CachedAccountIDText
```

<a id="sym-506491"></a>

## SMetaHumanAuthenticationMenuButton::MakeAccountIDTextWidget::__anona13b93ba0502

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 159 · function

```
SMetaHumanAuthenticationMenuButton::MakeAccountIDTextWidget::__anona13b93ba0502()
```

Лямбда AST · строки 159–167

```
158 Захват лямбды — []
160 Объявляет — const FText IDText = CachedAccountIDText.ToString() != NoUserIDText.ToString() ? CachedAccountIDText : NoUserSignedInToolTipText;
165 Возвращает FText::Format(LOCTEXT("AccountIDTextBlock_ToolTipText", "Account ID: {0}"), IDText)
```

<a id="sym-506492"></a>

## SMetaHumanAuthenticationMenuButton::MakeSignOutButtonWidget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 171 · function

```
TSharedRef<SWidget> SMetaHumanAuthenticationMenuButton::MakeSignOutButtonWidget() const
```

AST · строки 171–193

```
173 Возвращает SNew(SBox) .Padding(8.f, 4.f) .MinDesiredWidth(240.f) [ SNew(SButton) .ButtonStyle(UE::MetaHuman::FMetaHumanStyleSet::Get(), TEXT("MetaHumanSDKEditor.AuthenticationMenuButton")) .ToolTipText(LOCTEXT("SignOutButton_ToolTipText", "Sign out of your account")) .ForegroundColor(FStyleColors::AccentWhite) .OnClicked(this, &SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked) .IsEnabled(this, &SMetaHumanAuthenticationMenuButton::IsSignOutButtonEnabled) [ SNew(SBox) .Padding(FMargin(4.f, 6.f)) [ SNew(STextBlock) .Text(LOCTEXT("SignOutButton_Label", "Sign Out")) ] ] ]
```

<a id="sym-506493"></a>

## SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 195 · function

```
FReply SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked() const
```

AST · строки 195–223

```
197 Объявляет — using namespace UE::MetaHuman::ServiceAuthentication;
198 Вызывает CheckHasLoggedInUserAsync(FOnCheckHasLoggedInUserCompleteDelegate::CreateLambda( [](bool bSignedIn, FString InAccountIdString, FString InAccountUserName) { using namespace UE::MetaHuman::Private; if (bSignedIn) { EAppReturnType::Type Result = UEditorDialogLibrary::ShowMessage(WindowTitle, FText::Format(LOCTEXT("MetaHuman.Cloud.Authentication.SignedIn", "{0} (ID {1}) is signed in\nSign out?"), FText::FromString(InAccountUserName), FText::FromString(InAccountIdString)), EAppMsgType::OkCancel); if (Result == EAppReturnType::Ok) { LogoutFromAuthEnvironment(FOnLogoutCompleteDelegate::CreateLambda( [InAccountIdString] { UEditorDialogLibrary::ShowMessage(WindowTitle, FText::Format(LOCTEXT("MetaHuman.Cloud.Authentication.SignedOut", "Account ID {0} signed out"), FText::FromString(InAccountIdString)), EAppMsgType::Ok); })); } } else { UEditorDialogLibrary::ShowMessage(WindowTitle, NoUserSignedInToolTipText, EAppMsgType::Ok); } }))
222 Возвращает FReply::Handled()
```

<a id="sym-506494"></a>

## SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked::__anona13b93ba0602

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 200 · function

```
SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked::__anona13b93ba0602(bool bSignedIn, FString InAccountIdString, FString InAccountUserName)
```

Лямбда AST · строки 200–220

```
199 Захват лямбды — []
201 Объявляет — using namespace UE::MetaHuman::Private;
202 Если (bSignedIn)
204   Объявляет — EAppReturnType::Type Result = UEditorDialogLibrary::ShowMessage(WindowTitle, FText::Format(LOCTEXT("MetaHuman.Cloud.Authentication.SignedIn", "{0} (ID {1}) is signed in\nSign out?"), FText::FromString(InAccountUserName), FText::FromString(InAccountIdString)), EAppMsgType::OkCancel);
206   Если (Result == EAppReturnType::Ok)
208     Вызывает LogoutFromAuthEnvironment(FOnLogoutCompleteDelegate::CreateLambda( [InAccountIdString] { UEditorDialogLibrary::ShowMessage(WindowTitle, FText::Format(LOCTEXT("MetaHuman.Cloud.Authentication.SignedOut", "Account ID {0} signed out"), FText::FromString(InAccountIdString)), EAppMsgType::Ok); }))
216 Иначе
218   Вызывает UEditorDialogLibrary::ShowMessage(WindowTitle, NoUserSignedInToolTipText, EAppMsgType::Ok)
```

<a id="sym-506495"></a>

## SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked::__anona13b93ba0602::__anona13b93ba0702

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 210 · function

```
SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked::__anona13b93ba0602::__anona13b93ba0702
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [InAccountIdString]
211 Вызывает UEditorDialogLibrary::ShowMessage(WindowTitle, FText::Format(LOCTEXT("MetaHuman.Cloud.Authentication.SignedOut", "Account ID {0} signed out"), FText::FromString(InAccountIdString)), EAppMsgType::Ok)
```

<a id="sym-506496"></a>

## SMetaHumanAuthenticationMenuButton::IsSignOutButtonEnabled

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SMetaHumanAuthenticationMenuButton.cpp, строка 225 · function

```
bool SMetaHumanAuthenticationMenuButton::IsSignOutButtonEnabled() const
```

AST · строки 225–233

```
227 Объявляет — using namespace UE::MetaHuman::Private;
228 Объявляет — const bool bIsUserSignedOut = CachedAccountUsernameText.ToString() == NoUserSignedInText.ToString() && CachedAccountIDText.ToString() == NoUserIDText.ToString();
232 Возвращает !bIsUserSignedOut
```

<a id="sym-506497"></a>

## UE::MetaHuman::SPackageDestinationDialog::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.cpp, строка 19 · function

```
void UE::MetaHuman::SPackageDestinationDialog::Construct(const FArguments & InArgs)
```

AST · строки 19–158

```
21 Записывает в OnModeSelectedCallback значение InArgs._OnModeSelected
23 Объявляет — const int32 AssetCount = InArgs._AssetCount;
26 Вызывает check(AssetCount > 1)
28 Объявляет — const FText DescriptionText = FText::Format( LOCTEXT("DialogDescription", "How would you like to package these {0} assets?"), AssetCount);
32 Операция — ChildSlot [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMetaHumanStyleSet::Get().GetFloat("Instructions.PagePadding")) .BorderImage(FMetaHumanStyleSet::Get().GetBrush("Instructions.Background")) [ SNew(SBox) .MinDesiredWidth(420.f) [ SNew(SVerticalBox) // Description + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 0.f, 12.f)) [ SNew(STextBlock) .Text(DescriptionText) .AutoWrapText(true) .Font(FMetaHumanStyleSet::Get().GetFontStyle("Instructions.DefaultFont")) ] // ── Option 1: Combined archive ──────────────────────────────── + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 0.f, 8.f)) [ SNew(SBorder) .BorderImage(FMetaHumanStyleSet::Get().GetBrush("Instructions.ItemBackground")) .Padding(FMetaHumanStyleSet::Get().GetFloat("Instructions.ItemPadding")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("CombinedTitle", "Package as one archive")) .Font(FMetaHumanStyleSet::Get().GetFontStyle("Instructions.InstructionFont")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 6.f, 0.f, 0.f)) [ SNew(STextBlock) .Text(LOCTEXT("CombinedDesc", "Combines all selected assets into a single .mhpkg file. " "You will choose where to save it.")) .AutoWrapText(true) .Font(FMetaHumanStyleSet::Get().GetFontStyle("Instructions.DefaultFont")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(FMargin(0.f, 10.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .Text(LOCTEXT("CombinedButton", "Save to one file...")) .OnClicked(this, &SPackageDestinationDialog::OnCombinedClicked) ] ] ] // ── Option 2: Separate archives ─────────────────────────────── + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 0.f, 0.f, 8.f)) [ SNew(SBorder) .BorderImage(FMetaHumanStyleSet::Get().GetBrush("Instructions.ItemBackground")) .Padding(FMetaHumanStyleSet::Get().GetFloat("Instructions.ItemPadding")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SeparateTitle", "Package as separate archives")) .Font(FMetaHumanStyleSet::Get().GetFontStyle("Instructions.InstructionFont")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 6.f, 0.f, 0.f)) [ SNew(STextBlock) .Text(LOCTEXT("SeparateDesc", "Saves each asset as its own .mhpkg file named after the asset. " "You will choose a folder to save them into.")) .AutoWrapText(true) .Font(FMetaHumanStyleSet::Get().GetFontStyle("Instructions.DefaultFont")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(FMargin(0.f, 10.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .Text(LOCTEXT("SeparateButton", "Save to a folder...")) .OnClicked(this, &SPackageDestinationDialog::OnSeparateClicked) ] ] ] // ── Cancel ──────────────────────────────────────────────────── + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(FMargin(0.f, 4.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SPackageDestinationDialog::OnCancelClicked) ] ] ] ]
```

<a id="sym-506498"></a>

## UE::MetaHuman::SPackageDestinationDialog::OnCombinedClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.cpp, строка 160 · function

```
FReply UE::MetaHuman::SPackageDestinationDialog::OnCombinedClicked()
```

AST · строки 160–165

```
162 Вызывает OnModeSelectedCallback.ExecuteIfBound(EPackageDestinationMode::CombinedArchive)
163 Вызывает CloseParentWindow()
164 Возвращает FReply::Handled()
```

<a id="sym-506499"></a>

## UE::MetaHuman::SPackageDestinationDialog::OnSeparateClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.cpp, строка 167 · function

```
FReply UE::MetaHuman::SPackageDestinationDialog::OnSeparateClicked()
```

AST · строки 167–172

```
169 Вызывает OnModeSelectedCallback.ExecuteIfBound(EPackageDestinationMode::SeparateArchives)
170 Вызывает CloseParentWindow()
171 Возвращает FReply::Handled()
```

<a id="sym-506500"></a>

## UE::MetaHuman::SPackageDestinationDialog::OnCancelClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.cpp, строка 174 · function

```
FReply UE::MetaHuman::SPackageDestinationDialog::OnCancelClicked()
```

AST · строки 174–179

```
176 Вызывает OnModeSelectedCallback.ExecuteIfBound(EPackageDestinationMode::Cancelled)
177 Вызывает CloseParentWindow()
178 Возвращает FReply::Handled()
```

<a id="sym-506501"></a>

## UE::MetaHuman::SPackageDestinationDialog::CloseParentWindow

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.cpp, строка 181 · function

```
void UE::MetaHuman::SPackageDestinationDialog::CloseParentWindow()
```

AST · строки 181–188

```
183 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
184 Если (ParentWindow.IsValid())
186   Вызывает ParentWindow->RequestDestroyWindow()
```

<a id="sym-506502"></a>

## UE::MetaHuman::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.h, строка 20 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_OneParam(FOnPackageDestinationModeSelected,EPackageDestinationMode)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPackageDestinationModeSelected,EPackageDestinationMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506503"></a>

## UE::MetaHuman::SPackageDestinationDialog::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.h, строка 29 · function

```
UE::MetaHuman::SPackageDestinationDialog::SLATE_BEGIN_ARGS(SPackageDestinationDialog)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-506504"></a>

## UE::MetaHuman::SPackageDestinationDialog::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.h, строка 33 · prototype

```
UE::MetaHuman::SPackageDestinationDialog::SLATE_ARGUMENT(int32,AssetCount)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Number of assets being packaged — used in the dialog title/description.
```

<a id="sym-506505"></a>

## UE::MetaHuman::SPackageDestinationDialog::OnCombinedClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.h, строка 41 · prototype

```
FReply UE::MetaHuman::SPackageDestinationDialog::OnCombinedClicked()
```

[Разбор связанной реализации](symbols-0507.md#sym-506498)

<a id="sym-506506"></a>

## UE::MetaHuman::SPackageDestinationDialog::OnSeparateClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.h, строка 42 · prototype

```
FReply UE::MetaHuman::SPackageDestinationDialog::OnSeparateClicked()
```

[Разбор связанной реализации](symbols-0507.md#sym-506499)

<a id="sym-506507"></a>

## UE::MetaHuman::SPackageDestinationDialog::OnCancelClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.h, строка 43 · prototype

```
FReply UE::MetaHuman::SPackageDestinationDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0507.md#sym-506500)

<a id="sym-506508"></a>

## UE::MetaHuman::SPackageDestinationDialog::CloseParentWindow

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackageDestinationDialog.h, строка 45 · prototype

```
void UE::MetaHuman::SPackageDestinationDialog::CloseParentWindow()
```

[Разбор связанной реализации](symbols-0507.md#sym-506501)

<a id="sym-506509"></a>

## UE::MetaHuman::SPackagingInstructions::Construct

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackagingInstructions.cpp, строка 18 · function

```
void UE::MetaHuman::SPackagingInstructions::Construct(const FArguments & InArgs)
```

AST · строки 18–76

```
20 Операция — ChildSlot [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMetaHumanStyleSet::Get().GetFloat("Instructions.PagePadding")) .BorderImage(FMetaHumanStyleSet::Get().GetBrush("Instructions.Background")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetFloat("Instructions.ItemPadding")) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMetaHumanStyleSet::Get().GetMargin("MetaHumanManager.IconMargin")) .AutoWidth() [ SNew(SImage) .Image(FMetaHumanStyleSet::Get().GetBrush("ItemDetails.DefaultIcon")) ] + SHorizontalBox::Slot() .FillContentWidth(1) [ SNew(STextBlock) .Font(FMetaHumanStyleSet::Get().GetFontStyle("Instructions.TitleFont")) .Text(LOCTEXT("NoAssetHeader", "MetaHuman Manager")) .ColorAndOpacity(FLinearColor::White) ] ] + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetFloat("Instructions.ItemPadding")) .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Font(FMetaHumanStyleSet::Get().GetFontStyle("Instructions.DefaultFont")) .Text(LOCTEXT("NoAssetIntro", "Use MetaHuman Manager to verify and package MetaHuman assets to upload and distribute on the Fab Marketplace.")) ] + SVerticalBox::Slot() .Padding(FMetaHumanStyleSet::Get().GetFloat("Instructions.ItemPadding")) .FillContentHeight(1) .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SButton) .OnClicked_Lambda([]() { FPlatformProcess::LaunchURL(TEXT("https://dev.epicgames.com/documentation/en-us/metahuman/metahumans-on-fab"), nullptr, nullptr); return FReply::Handled(); }) .Text(LOCTEXT("LearnMoreButton", "Learn more.")) ] ] ]
```

<a id="sym-506510"></a>

## UE::MetaHuman::SPackagingInstructions::Construct::__anon4994f1230102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackagingInstructions.cpp, строка 68 · function

```
UE::MetaHuman::SPackagingInstructions::Construct::__anon4994f1230102()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — []
69 Вызывает FPlatformProcess::LaunchURL(TEXT("https://dev.epicgames.com/documentation/en-us/metahuman/metahumans-on-fab"), nullptr, nullptr)
70 Возвращает FReply::Handled()
```

<a id="sym-506511"></a>

## UE::MetaHuman::SPackagingInstructions::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackagingInstructions.h, строка 13 · function

```
UE::MetaHuman::SPackagingInstructions::SLATE_BEGIN_ARGS(SPackagingInstructions)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-506512"></a>

## UE::MetaHuman::SPackagingInstructions::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/UI/SPackagingInstructions.h, строка 16 · prototype

```
UE::MetaHuman::SPackagingInstructions::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-506513"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::FMetaHumanCharacterVerification

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 12 · function

```
UE::MetaHuman::FMetaHumanCharacterVerification::FMetaHumanCharacterVerification()
```

AST · строки 12–25

```
14 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
16   Если (!(*ClassIt)->IsChildOf(UMetaHumanCharacterTypesVerificationExtensionBase::StaticClass()) || ((*ClassIt)->HasAnyClassFlags(CLASS_Abstract)))
18     Переходит к следующей итерации — continue;
22   Вызывает Extension.Reset(Cast<UMetaHumanCharacterTypesVerificationExtensionBase>((*ClassIt)->GetDefaultObject()))
23   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-506514"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifyGroomWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 27 · function

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifyGroomWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > GroomBindingAsset,UMetaHumanAssetReport * Report) const
```

AST · строки 27–33

```
29 Если (Extension)
31   Вызывает Extension->VerifyGroomWardrobeItem(Target, GroomBindingAsset, Report)
```

<a id="sym-506515"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifySkelMeshClothingWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 34 · function

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifySkelMeshClothingWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > SkeletalMesh,UMetaHumanAssetReport * Report) const
```

AST · строки 34–40

```
36 Если (Extension)
38   Вызывает Extension->VerifySkelMeshClothingWardrobeItem(Target, SkeletalMesh, Report)
```

<a id="sym-506516"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifyOutfitWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 42 · function

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifyOutfitWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > OutfitAsset,UMetaHumanAssetReport * Report) const
```

AST · строки 42–48

```
44 Если (Extension)
46   Вызывает Extension->VerifyOutfitWardrobeItem(Target, OutfitAsset, Report)
```

<a id="sym-506517"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifyOutfitAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 50 · function

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifyOutfitAsset(const TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report) const
```

AST · строки 50–56

```
52 Если (Extension)
54   Вызывает Extension->VerifyOutfitAsset(Target, Report)
```

<a id="sym-506518"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifyMetaHumanCharacterAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 58 · function

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifyMetaHumanCharacterAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report) const
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-506519"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::GetDetailsForClothingAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 62 · function

```
FClothingAssetDetails UE::MetaHuman::FMetaHumanCharacterVerification::GetDetailsForClothingAsset(TNotNull<const UObject * > Target) const
```

AST · строки 62–69

```
64 Если (Extension)
66   Возвращает Extension->GetDetailsForClothingAsset(Target)
68 Возвращает {}
```

<a id="sym-506520"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::IsWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 72 · function

```
bool UE::MetaHuman::FMetaHumanCharacterVerification::IsWardrobeItem(TNotNull<const UObject * > Target)
```

AST · строки 72–75

```
74 Возвращает Target->GetClass()->GetClassPathName() == FTopLevelAssetPath(FName("/Script/MetaHumanCharacterPalette"), FName("MetaHumanWardrobeItem"))
```

<a id="sym-506521"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::IsCharacterAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 77 · function

```
bool UE::MetaHuman::FMetaHumanCharacterVerification::IsCharacterAsset(TNotNull<const UObject * > Target)
```

AST · строки 77–80

```
79 Возвращает Target->GetClass()->GetClassPathName() == FTopLevelAssetPath(FName("/Script/MetaHumanCharacter"), FName("MetaHumanCharacter"))
```

<a id="sym-506522"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::IsOutfitAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 82 · function

```
bool UE::MetaHuman::FMetaHumanCharacterVerification::IsOutfitAsset(TNotNull<const UObject * > Target)
```

AST · строки 82–85

```
84 Возвращает Target->GetClass()->GetClassPathName() == FTopLevelAssetPath(FName("/Script/ChaosOutfitAssetEngine"), FName("ChaosOutfitAsset"))
```

<a id="sym-506523"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::Get

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.cpp, строка 87 · function

```
FMetaHumanCharacterVerification & UE::MetaHuman::FMetaHumanCharacterVerification::Get()
```

Границы Ctags · строки 87–91

```
89 Объявляет — static FMetaHumanCharacterVerification TheInstance;
90 Возвращает TheInstance
```

<a id="sym-506524"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::FMetaHumanCharacterVerification

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 19 · prototype

```
UE::MetaHuman::FMetaHumanCharacterVerification::FMetaHumanCharacterVerification()
```

[Разбор связанной реализации](symbols-0507.md#sym-506513)

<a id="sym-506525"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifyGroomWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 22 · prototype

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifyGroomWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > GroomBindingAsset,UMetaHumanAssetReport * Report) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506514)

Комментарий исходника

```
WardrobeItem verification
```

<a id="sym-506526"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifySkelMeshClothingWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 23 · prototype

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifySkelMeshClothingWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > SkeletalMesh,UMetaHumanAssetReport * Report) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506515)

<a id="sym-506527"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifyOutfitWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 24 · prototype

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifyOutfitWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > OutfitAsset,UMetaHumanAssetReport * Report) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506516)

<a id="sym-506528"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifyOutfitAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 27 · prototype

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifyOutfitAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report) const
```

Комментарий исходника

```
Custom verification for individual types
```

<a id="sym-506529"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::VerifyMetaHumanCharacterAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 28 · prototype

```
void UE::MetaHuman::FMetaHumanCharacterVerification::VerifyMetaHumanCharacterAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506518)

<a id="sym-506530"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::GetDetailsForClothingAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 31 · prototype

```
FClothingAssetDetails UE::MetaHuman::FMetaHumanCharacterVerification::GetDetailsForClothingAsset(TNotNull<const UObject * > Target) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506519)

Комментарий исходника

```
Technical details fro individual types
```

<a id="sym-506531"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::IsWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 34 · prototype

```
bool UE::MetaHuman::FMetaHumanCharacterVerification::IsWardrobeItem(TNotNull<const UObject * > Target)
```

[Разбор связанной реализации](symbols-0507.md#sym-506520)

Комментарий исходника

```
Lightweight type checks
```

<a id="sym-506532"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::IsCharacterAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 35 · prototype

```
bool UE::MetaHuman::FMetaHumanCharacterVerification::IsCharacterAsset(TNotNull<const UObject * > Target)
```

[Разбор связанной реализации](symbols-0507.md#sym-506521)

<a id="sym-506533"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::IsOutfitAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 36 · prototype

```
bool UE::MetaHuman::FMetaHumanCharacterVerification::IsOutfitAsset(TNotNull<const UObject * > Target)
```

[Разбор связанной реализации](symbols-0507.md#sym-506522)

<a id="sym-506534"></a>

## UE::MetaHuman::FMetaHumanCharacterVerification::Get

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanCharacterVerification.h, строка 38 · prototype

```
FMetaHumanCharacterVerification & UE::MetaHuman::FMetaHumanCharacterVerification::Get()
```

[Разбор связанной реализации](symbols-0507.md#sym-506523)

<a id="sym-506535"></a>

## UMetaHumanVerificationRuleCollection::AddVerificationRule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanVerificationRuleCollection.cpp, строка 16 · function

```
void UMetaHumanVerificationRuleCollection::AddVerificationRule(UMetaHumanVerificationRuleBase * Rule)
```

AST · строки 16–22

```
18 Если (ensureAsRuntimeWarning(Rule))
20   Вызывает Rules.Add(Rule)
```

<a id="sym-506536"></a>

## UMetaHumanVerificationRuleCollection::ApplyAllRules

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/MetaHumanVerificationRuleCollection.cpp, строка 24 · function

```
UMetaHumanAssetReport * UMetaHumanVerificationRuleCollection::ApplyAllRules(const UObject * Target,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

AST · строки 24–58

```
26 Если (ensureAsRuntimeWarning(Report))
28   Вызывает Report->SetVerbose(Options.bVerbose)
29   Вызывает Report->SetWarningsAsErrors(Options.bTreatWarningsAsErrors)
30   Если (Target)
32     Объявляет — FScopedSlowTask RulesTask(Rules.Num(), LOCTEXT("RulesProgressMessage", "Applying verification rules."));
33     Объявляет — const float Delay = 2.0f;
34     Вызывает RulesTask.MakeDialogDelayed(Delay)
35     Вызывает Report->SetSubject(Target->GetName())
36     Перебор — for (const TObjectPtr<UMetaHumanVerificationRuleBase>& Rule : Rules)
38       Вызывает RulesTask.EnterProgressFrame(1, FText::Format(LOCTEXT("RuleMessage", "Applying verification rule \"{0}\"."), Rule.GetClass()->GetDisplayNameText()))
39       Вызывает Rule->Verify(Target, Report, Options)
42   Иначе
44     Если (!FModuleManager::Get().IsModuleLoaded(TEXT("MetaHumanCharacterEditor")))
46       Вызывает Report->AddError({LOCTEXT("ModuleNotLoaded", "Unable to load asset for verification. Please ensure the MetaHumanCharacter plugin is loaded in the plugin manager")})
48     Иначе
50       Вызывает Report->AddError({LOCTEXT("AssetNotLoadable", "Unable to load asset for verification. Please ensure all required plugins are loaded in the plugin manager")})
54   Вызывает UE::MetaHuman::AnalyticsEvent(TEXT("AssetGroupVerified"), {{TEXT("VerificationResult"), UEnum::GetDisplayValueAsText(Report->GetReportResult()).ToString()}})
57 Возвращает Report
```

<a id="sym-506537"></a>

## UE::MetaHuman::Private::GetFdsCurves

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanCharacter.cpp, строка 31 · function

```
const TSet<FName> & UE::MetaHuman::Private::GetFdsCurves()
```

Границы Ctags · строки 31–288

```
33 Объявляет — static const TSet<FName> FdsCurves = { FName(TEXT("CTRL_expressions_browDownL")), FName(TEXT("CTRL_expressions_browDownR")), FName(TEXT("CTRL_expressions_browLateralL")), FName(TEXT("CTRL_expressions_browLateralR")), FName(TEXT("CTRL_expressions_browRaiseInL")), FName(TEXT("CTRL_expressions_browRaiseInR")), FName(TEXT("CTRL_expressions_browRaiseOuterL")), FName(TEXT("CTRL_expressions_browRaiseOuterR")), FName(TEXT("CTRL_expressions_earUpL")), FName(TEXT("CTRL_expressions_earUpR")), FName(TEXT("CTRL_expressions_eyeBlinkL")), FName(TEXT("CTRL_expressions_eyeBlinkR")), FName(TEXT("CTRL_expressions_eyeCheekRaiseL")), FName(TEXT("CTRL_expressions_eyeCheekRaiseR")), FName(TEXT("CTRL_expressions_eyeFaceScrunchL")), FName(TEXT("CTRL_expressions_eyeFaceScrunchR")), FName(TEXT("CTRL_expressions_eyeLidPressL")), FName(TEXT("CTRL_expressions_eyeLidPressR")), FName(TEXT("CTRL_expressions_eyeLookDownL")), FName(TEXT("CTRL_expressions_eyeLookDownR")), FName(TEXT("CTRL_expressions_eyeLookLeftL")), FName(TEXT("CTRL_expressions_eyeLookLeftR")), FName(TEXT("CTRL_expressions_eyeLookRightL")), FName(TEXT("CTRL_expressions_eyeLookRightR")), FName(TEXT("CTRL_expressions_eyeLookUpL")), FName(TEXT("CTRL_expressions_eyeLookUpR")), FName(TEXT("CTRL_expressions_eyeLowerLidDownL")), FName(TEXT("CTRL_expressions_eyeLowerLidDownR")), FName(TEXT("CTRL_expressions_eyeLowerLidUpL")), FName(TEXT("CTRL_expressions_eyeLowerLidUpR")), FName(TEXT("CTRL_expressions_eyeParallelLookDirection")), FName(TEXT("CTRL_expressions_eyePupilNarrowL")), FName(TEXT("CTRL_expressions_eyePupilNarrowR")), FName(TEXT("CTRL_expressions_eyePupilWideL")), FName(TEXT("CTRL_expressions_eyePupilWideR")), FName(TEXT("CTRL_expressions_eyeRelaxL")), FName(TEXT("CTRL_expressions_eyeRelaxR")), FName(TEXT("CTRL_expressions_eyeSquintInnerL")), FName(TEXT("CTRL_expressions_eyeSquintInnerR")), FName(TEXT("CTRL_expressions_eyeUpperLidUpL")), FName(TEXT("CTRL_expressions_eyeUpperLidUpR")), FName(TEXT("CTRL_expressions_eyeWidenL")), FName(TEXT("CTRL_expressions_eyeWidenR")), FName(TEXT("CTRL_expressions_eyelashesDownINL")), FName(TEXT("CTRL_expressions_eyelashesDownINR")), FName(TEXT("CTRL_expressions_eyelashesDownOUTL")), FName(TEXT("CTRL_expressions_eyelashesDownOUTR")), FName(TEXT("CTRL_expressions_eyelashesUpINL")), FName(TEXT("CTRL_expressions_eyelashesUpINR")), FName(TEXT("CTRL_expressions_eyelashesUpOUTL")), FName(TEXT("CTRL_expressions_eyelashesUpOUTR")), FName(TEXT("CTRL_expressions_jawBack")), FName(TEXT("CTRL_expressions_jawChinCompressL")), FName(TEXT("CTRL_expressions_jawChinCompressR")), FName(TEXT("CTRL_expressions_jawChinRaiseDL")), FName(TEXT("CTRL_expressions_jawChinRaiseDR")), FName(TEXT("CTRL_expressions_jawChinRaiseUL")), FName(TEXT("CTRL_expressions_jawChinRaiseUR")), FName(TEXT("CTRL_expressions_jawClenchL")), FName(TEXT("CTRL_expressions_jawClenchR")), FName(TEXT("CTRL_expressions_jawFwd")), FName(TEXT("CTRL_expressions_jawLeft")), FName(TEXT("CTRL_expressions_jawOpen")), FName(TEXT("CTRL_expressions_jawOpenExtreme")), FName(TEXT("CTRL_expressions_jawRight")), FName(TEXT("CTRL_expressions_mouthCheekBlowL")), FName(TEXT("CTRL_expressions_mouthCheekBlowR")), FName(TEXT("CTRL_expressions_mouthCheekSuckL")), FName(TEXT("CTRL_expressions_mouthCheekSuckR")), FName(TEXT("CTRL_expressions_mouthCornerDepressL")), FName(TEXT("CTRL_expressions_mouthCornerDepressR")), FName(TEXT("CTRL_expressions_mouthCornerDownL")), FName(TEXT("CTRL_expressions_mouthCornerDownR")), FName(TEXT("CTRL_expressions_mouthCornerNarrowL")), FName(TEXT("CTRL_expressions_mouthCornerNarrowR")), FName(TEXT("CTRL_expressions_mouthCornerPullL")), FName(TEXT("CTRL_expressions_mouthCornerPullR")), FName(TEXT("CTRL_expressions_mouthCornerRounderDL")), FName(TEXT("CTRL_expressions_mouthCornerRounderDR")), FName(TEXT("CTRL_expressions_mouthCornerRounderUL")), FName(TEXT("CTRL_expressions_mouthCornerRounderUR")), FName(TEXT("CTRL_expressions_mouthCornerSharpenDL")), FName(TEXT("CTRL_expressions_mouthCornerSharpenDR")), FName(TEXT("CTRL_expressions_mouthCornerSharpenUL")), FName(TEXT("CTRL_expressions_mouthCornerSharpenUR")), FName(TEXT("CTRL_expressions_mouthCornerUpL")), FName(TEXT("CTRL_expressions_mouthCornerUpR")), FName(TEXT("CTRL_expressions_mouthCornerWideL")), FName(TEXT("CTRL_expressions_mouthCornerWideR")), FName(TEXT("CTRL_expressions_mouthDimpleL")), FName(TEXT("CTRL_expressions_mouthDimpleR")), FName(TEXT("CTRL_expressions_mouthDown")), FName(TEXT("CTRL_expressions_mouthFunnelDL")), FName(TEXT("CTRL_expressions_mouthFunnelDR")), FName(TEXT("CTRL_expressions_mouthFunnelUL")), FName(TEXT("CTRL_expressions_mouthFunnelUR")), FName(TEXT("CTRL_expressions_mouthLeft")), FName(TEXT("CTRL_expressions_mouthLipsBlowL")), FName(TEXT("CTRL_expressions_mouthLipsBlowR")), FName(TEXT("CTRL_expressions_mouthLipsPressL")), FName(TEXT("CTRL_expressions_mouthLipsPressR")), FName(TEXT("CTRL_expressions_mouthLipsPullDL")), FName(TEXT("CTRL_expressions_mouthLipsPullDR")), FName(TEXT("CTRL_expressions_mouthLipsPullUL")), FName(TEXT("CTRL_expressions_mouthLipsPullUR")), FName(TEXT("CTRL_expressions_mouthLipsPurseDL")), FName(TEXT("CTRL_expressions_mouthLipsPurseDR")), FName(TEXT("CTRL_expressions_mouthLipsPurseUL")), FName(TEXT("CTRL_expressions_mouthLipsPurseUR")), FName(TEXT("CTRL_expressions_mouthLipsPushDL")), FName(TEXT("CTRL_expressions_mouthLipsPushDR")), FName(TEXT("CTRL_expressions_mouthLipsPushUL")), FName(TEXT("CTRL_expressions_mouthLipsPushUR")), FName(TEXT("CTRL_expressions_mouthLipsStickyLPh1")), FName(TEXT("CTRL_expressions_mouthLipsStickyLPh2")), FName(TEXT("CTRL_expressions_mouthLipsStickyLPh3")), FName(TEXT("CTRL_expressions_mouthLipsStickyRPh1")), FName(TEXT("CTRL_expressions_mouthLipsStickyRPh2")), FName(TEXT("CTRL_expressions_mouthLipsStickyRPh3")), FName(TEXT("CTRL_expressions_mouthLipsThickDL")), FName(TEXT("CTRL_expressions_mouthLipsThickDR")), FName(TEXT("CTRL_expressions_mouthLipsThickInwardDL")), FName(TEXT("CTRL_expressions_mouthLipsThickInwardDR")), FName(TEXT("CTRL_expressions_mouthLipsThickInwardUL")), FName(TEXT("CTRL_expressions_mouthLipsThickInwardUR")), FName(TEXT("CTRL_expressions_mouthLipsThickUL")), FName(TEXT("CTRL_expressions_mouthLipsThickUR")), FName(TEXT("CTRL_expressions_mouthLipsThinDL")), FName(TEXT("CTRL_expressions_mouthLipsThinDR")), FName(TEXT("CTRL_expressions_mouthLipsThinInwardDL")), FName(TEXT("CTRL_expressions_mouthLipsThinInwardDR")), FName(TEXT("CTRL_expressions_mouthLipsThinInwardUL")), FName(TEXT("CTRL_expressions_mouthLipsThinInwardUR")), FName(TEXT("CTRL_expressions_mouthLipsThinUL")), FName(TEXT("CTRL_expressions_mouthLipsThinUR")), FName(TEXT("CTRL_expressions_mouthLipsTightenDL")), FName(TEXT("CTRL_expressions_mouthLipsTightenDR")), FName(TEXT("CTRL_expressions_mouthLipsTightenUL")), FName(TEXT("CTRL_expressions_mouthLipsTightenUR")), FName(TEXT("CTRL_expressions_mouthLipsTogetherDL")), FName(TEXT("CTRL_expressions_mouthLipsTogetherDR")), FName(TEXT("CTRL_expressions_mouthLipsTogetherUL")), FName(TEXT("CTRL_expressions_mouthLipsTogetherUR")), FName(TEXT("CTRL_expressions_mouthLipsTowardsDL")), FName(TEXT("CTRL_expressions_mouthLipsTowardsDR")), FName(TEXT("CTRL_expressions_mouthLipsTowardsUL")), FName(TEXT("CTRL_expressions_mouthLipsTowardsUR")), FName(TEXT("CTRL_expressions_mouthLowerLipBiteL")), FName(TEXT("CTRL_expressions_mouthLowerLipBiteR")), FName(TEXT("CTRL_expressions_mouthLowerLipDepressL")), FName(TEXT("CTRL_expressions_mouthLowerLipDepressR")), FName(TEXT("CTRL_expressions_mouthLowerLipRollInL")), FName(TEXT("CTRL_expressions_mouthLowerLipRollInR")), FName(TEXT("CTRL_expressions_mouthLowerLipRollOutL")), FName(TEXT("CTRL_expressions_mouthLowerLipRollOutR")), FName(TEXT("CTRL_expressions_mouthLowerLipShiftLeft")), FName(TEXT("CTRL_expressions_mouthLowerLipShiftRight")), FName(TEXT("CTRL_expressions_mouthLowerLipTowardsTeethL")), FName(TEXT("CTRL_expressions_mouthLowerLipTowardsTeethR")), FName(TEXT("CTRL_expressions_mouthPressDL")), FName(TEXT("CTRL_expressions_mouthPressDR")), FName(TEXT("CTRL_expressions_mouthPressUL")), FName(TEXT("CTRL_expressions_mouthPressUR")), FName(TEXT("CTRL_expressions_mouthRight")), FName(TEXT("CTRL_expressions_mouthSharpCornerPullL")), FName(TEXT("CTRL_expressions_mouthSharpCornerPullR")), FName(TEXT("CTRL_expressions_mouthStickyDC")), FName(TEXT("CTRL_expressions_mouthStickyDINL")), FName(TEXT("CTRL_expressions_mouthStickyDINR")), FName(TEXT("CTRL_expressions_mouthStickyDOUTL")), FName(TEXT("CTRL_expressions_mouthStickyDOUTR")), FName(TEXT("CTRL_expressions_mouthStickyUC")), FName(TEXT("CTRL_expressions_mouthStickyUINL")), FName(TEXT("CTRL_expressions_mouthStickyUINR")), FName(TEXT("CTRL_expressions_mouthStickyUOUTL")), FName(TEXT("CTRL_expressions_mouthStickyUOUTR")), FName(TEXT("CTRL_expressions_mouthStretchL")), FName(TEXT("CTRL_expressions_mouthStretchLipsCloseL")), FName(TEXT("CTRL_expressions_mouthStretchLipsCloseR")), FName(TEXT("CTRL_expressions_mouthStretchR")), FName(TEXT("CTRL_expressions_mouthUp")), FName(TEXT("CTRL_expressions_mouthUpperLipBiteL")), FName(TEXT("CTRL_expressions_mouthUpperLipBiteR")), FName(TEXT("CTRL_expressions_mouthUpperLipRaiseL")), FName(TEXT("CTRL_expressions_mouthUpperLipRaiseR")), FName(TEXT("CTRL_expressions_mouthUpperLipRollInL")), FName(TEXT("CTRL_expressions_mouthUpperLipRollInR")), FName(TEXT("CTRL_expressions_mouthUpperLipRollOutL")), FName(TEXT("CTRL_expressions_mouthUpperLipRollOutR")), FName(TEXT("CTRL_expressions_mouthUpperLipShiftLeft")), FName(TEXT("CTRL_expressions_mouthUpperLipShiftRight")), FName(TEXT("CTRL_expressions_mouthUpperLipTowardsTeethL")), FName(TEXT("CTRL_expressions_mouthUpperLipTowardsTeethR")), FName(TEXT("CTRL_expressions_neckDigastricDown")), FName(TEXT("CTRL_expressions_neckDigastricUp")), FName(TEXT("CTRL_expressions_neckMastoidContractL")), FName(TEXT("CTRL_expressions_neckMastoidContractR")), FName(TEXT("CTRL_expressions_neckStretchL")), FName(TEXT("CTRL_expressions_neckStretchR")), FName(TEXT("CTRL_expressions_neckSwallowPh1")), FName(TEXT("CTRL_expressions_neckSwallowPh2")), FName(TEXT("CTRL_expressions_neckSwallowPh3")), FName(TEXT("CTRL_expressions_neckSwallowPh4")), FName(TEXT("CTRL_expressions_neckThroatDown")), FName(TEXT("CTRL_expressions_neckThroatExhale")), FName(TEXT("CTRL_expressions_neckThroatInhale")), FName(TEXT("CTRL_expressions_neckThroatUp")), FName(TEXT("CTRL_expressions_noseNasolabialDeepenL")), FName(TEXT("CTRL_expressions_noseNasolabialDeepenR")), FName(TEXT("CTRL_expressions_noseNostrilCompressL")), FName(TEXT("CTRL_expressions_noseNostrilCompressR")), FName(TEXT("CTRL_expressions_noseNostrilDepressL")), FName(TEXT("CTRL_expressions_noseNostrilDepressR")), FName(TEXT("CTRL_expressions_noseNostrilDilateL")), FName(TEXT("CTRL_expressions_noseNostrilDilateR")), FName(TEXT("CTRL_expressions_noseWrinkleL")), FName(TEXT("CTRL_expressions_noseWrinkleR")), FName(TEXT("CTRL_expressions_noseWrinkleUpperL")), FName(TEXT("CTRL_expressions_noseWrinkleUpperR")), FName(TEXT("CTRL_expressions_teethBackD")), FName(TEXT("CTRL_expressions_teethBackU")), FName(TEXT("CTRL_expressions_teethDownD")), FName(TEXT("CTRL_expressions_teethDownU")), FName(TEXT("CTRL_expressions_teethFwdD")), FName(TEXT("CTRL_expressions_teethFwdU")), FName(TEXT("CTRL_expressions_teethLeftD")), FName(TEXT("CTRL_expressions_teethLeftU")), FName(TEXT("CTRL_expressions_teethRightD")), FName(TEXT("CTRL_expressions_teethRightU")), FName(TEXT("CTRL_expressions_teethUpD")), FName(TEXT("CTRL_expressions_teethUpU")), FName(TEXT("CTRL_expressions_tongueBendDown")), FName(TEXT("CTRL_expressions_tongueBendUp")), FName(TEXT("CTRL_expressions_tongueDown")), FName(TEXT("CTRL_expressions_tongueIn")), FName(TEXT("CTRL_expressions_tongueLeft")), FName(TEXT("CTRL_expressions_tongueNarrow")), FName(TEXT("CTRL_expressions_tongueOut")), FName(TEXT("CTRL_expressions_tonguePress")), FName(TEXT("CTRL_expressions_tongueRight")), FName(TEXT("CTRL_expressions_tongueRoll")), FName(TEXT("CTRL_expressions_tongueThick")), FName(TEXT("CTRL_expressions_tongueThin")), FName(TEXT("CTRL_expressions_tongueTipDown")), FName(TEXT("CTRL_expressions_tongueTipLeft")), FName(TEXT("CTRL_expressions_tongueTipRight")), FName(TEXT("CTRL_expressions_tongueTipUp")), FName(TEXT("CTRL_expressions_tongueTwistLeft")), FName(TEXT("CTRL_expressions_tongueTwistRight")), FName(TEXT("CTRL_expressions_tongueUp")), FName(TEXT("CTRL_expressions_tongueWide")) };
287 Возвращает FdsCurves
```

<a id="sym-506538"></a>

## UVerifyMetaHumanCharacter::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanCharacter.cpp, строка 292 · function

```
void UVerifyMetaHumanCharacter::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

AST · строки 292–551

```
294 Объявляет — using namespace UE::MetaHuman::Private;
296 Если (!ensureAsRuntimeWarning(ToVerify) || !ensureAsRuntimeWarning(Report))
298   Завершает вызов без значения
301 Объявляет — FFormatNamedArguments Args;
302 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(ToVerify->GetName()))
305 Объявляет — const UBlueprint* MainBP = Cast<UBlueprint>(ToVerify);
306 Если (!MainBP)
308   Вызывает Report->AddError({FText::Format(LOCTEXT("MissingBlueprint", "The Asset {AssetName} is not a MetaHuman Blueprint"), Args), ToVerify})
309   Завершает вызов без значения
312 Объявляет — USkeletalMeshComponent* BodyComponent = Cast<USkeletalMeshComponent>(MainBP->FindTemplateByName(TEXT("Body")));
313 Если (USCS_Node* Node = MainBP->SimpleConstructionScript->FindSCSNode("Body"))
315   Записывает в BodyComponent значение Cast<USkeletalMeshComponent>(Node->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(MainBP->GeneratedClass)))
317 Если (BodyComponent != nullptr)
319   Если (BodyComponent->GetPhysicsAsset() == nullptr)
322     Вызывает Report->AddWarning({FText::Format(LOCTEXT("MissingBodyPhysics", "The Asset {AssetName} has no physics asset assigned for the Body component"), Args), ToVerify})
325   Если (USkeletalMesh* BodySkelMesh = BodyComponent->GetSkeletalMeshAsset())
327     Вызывает Args.Add(TEXT("BodySkelMeshName"), FText::FromString(BodySkelMesh->GetName()))
328     Если (USkeleton* BodySkeleton = BodySkelMesh->GetSkeleton())
330       Вызывает Args.Add(TEXT("SkeletonName"), FText::FromString(BodySkeleton->GetName()))
331       Если (BodySkeleton->GetName() != "metahuman_base_skel")
334         Вызывает Report->AddError({FText::Format(LOCTEXT("BadBodySkeletonName", "The Skeleton {SkeletonName} should be called \"metahuman_base_skel\""), Args), ToVerify})
338       Если (!UMetaHumanAssetManager::IsMetaHumanBodyCompatibleSkeleton(BodySkeleton))
340         Вызывает Report->AddWarning({FText::Format(LOCTEXT("BadBodySkeleton", "The Skeleton {SkeletonName} is not compatible with the MetaHuman Body skeleton"), Args), ToVerify})
343     Иначе
346       Вызывает Report->AddError({FText::Format(LOCTEXT("MissingBodySkeleton", "The SkelMesh {BodySkelMeshName} does not have a skeleton assigned"), Args), ToVerify})
349     Если (!BodySkelMesh->GetPostProcessAnimBlueprint())
352       Вызывает Report->AddError({FText::Format(LOCTEXT("MissingBodyAnimBP", "The SkelMesh {BodySkelMeshName} does not have a post-process AnimBP and will not animate correctly"), Args), ToVerify})
356     Если (BodySkelMesh->GetDefaultAnimatingRig().IsNull() || !BodySkelMesh->GetDefaultAnimatingRig().GetLongPackageName().EndsWith(TEXT("MetaHuman_ControlRig")))
358       Вызывает Report->AddWarning({FText::Format(LOCTEXT("MissingBodyControlRig", "The SkelMesh {BodySkelMeshName} does not have a control rig."), Args), BodySkelMesh})
361   Иначе
363     Вызывает Report->AddError({FText::Format(LOCTEXT("MissingBodySkelMesh", "The Asset {AssetName} has no skeletal mesh assigned to the Body component"), Args), ToVerify})
366 Иначе
369   Вызывает Report->AddError({FText::Format(LOCTEXT("MissingBodyComponent", "The Asset {AssetName} has no skeletal mesh component named \"Body\""), Args), ToVerify})
372 Объявляет — USkeletalMeshComponent* FaceComponent = Cast<USkeletalMeshComponent>(MainBP->FindTemplateByName(TEXT("Face")));
373 Если (USCS_Node* Node = MainBP->SimpleConstructionScript->FindSCSNode("Face"))
375   Записывает в FaceComponent значение Cast<USkeletalMeshComponent>(Node->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(MainBP->GeneratedClass)))
377 Если (FaceComponent != nullptr)
379   Если (FaceComponent->GetPhysicsAsset() == nullptr)
382     Вызывает Report->AddWarning({FText::Format(LOCTEXT("MissingFacePhysics", "The Asset {AssetName} has no physics asset assigned for the Face component"), Args), ToVerify})
385   Если (USkeletalMesh* FaceSkelMesh = FaceComponent->GetSkeletalMeshAsset())
387     Вызывает Args.Add(TEXT("FaceSkelMeshName"), FText::FromString(FaceSkelMesh->GetName()))
388     Если (USkeleton* FaceSkeleton = FaceSkelMesh->GetSkeleton())
390       Вызывает Args.Add(TEXT("SkeletonName"), FText::FromString(FaceSkeleton->GetName()))
391       Если (FaceSkeleton->GetName() != "Face_Archetype_Skeleton")
394         Вызывает Report->AddError({FText::Format(LOCTEXT("BadFaceSkeletonName", "The Skeleton {SkeletonName} should be called \"Face_Archetype_Skeleton\""), Args), FaceSkeleton})
398       Если (!UMetaHumanAssetManager::IsMetaHumanFaceCompatibleSkeleton(FaceSkeleton))
400         Вызывает Report->AddWarning({FText::Format(LOCTEXT("BadFaceSkeleton", "The Skeleton {SkeletonName} is not compatible with the MetaHuman Face skeleton"), Args), FaceSkeleton})
404       Объявляет — TArray<FName> CurveNames;
405       Вызывает FaceSkeleton->GetCurveMetaDataNames(CurveNames)
406       Объявляет — TSet<FName> MissingCurves = GetFdsCurves().Difference(TSet<FName>(CurveNames));
407       Если (!MissingCurves.IsEmpty())
409         Объявляет — TArray<FString> MissingCurveStrings;
410         Вызывает Algo::Transform(MissingCurves, MissingCurveStrings, [](const FName& Name) { return Name.ToString(); })
411         Вызывает Args.Add("MissingCurveNames", FText::FromString(FString::Join(MissingCurveStrings, TEXT(", "))))
412         Вызывает Report->AddError({FText::Format(LOCTEXT("BadFaceSkeletonCurves", "The animation curves on Skeleton {SkeletonName} are not compatible with the MetaHuman facial description standard. The character will not animate with MetaHuman Animator. Missing curves are: {MissingCurveNames}"), Args), FaceSkeleton})
415     Иначе
418       Вызывает Report->AddError({FText::Format(LOCTEXT("MissingFaceSkeleton", "The SkelMesh {FaceSkelMeshName} does not have a skeleton assigned"), Args), FaceSkelMesh})
421     Если (TSubclassOf<UAnimInstance> GeneratedAnimInstance = FaceSkelMesh->GetPostProcessAnimBlueprint())
423       Если (UAnimBlueprint* FaceAnimBP = Cast<UAnimBlueprint>(GeneratedAnimInstance->ClassGeneratedBy))
425         Объявляет — bool bFoundRigLogic = false;
426         Цикл с условием — while (!bFoundRigLogic && FaceAnimBP)
428           Перебор — for (const UEdGraph* FunctionGraph : FaceAnimBP->FunctionGraphs)
430             Если (FunctionGraph->GetName() == "AnimGraph")
432               Перебор — for (const UEdGraphNode* Node : FunctionGraph->Nodes)
434                 Если (Cast<UAnimGraphNode_RigLogic>(Node))
436                   Записывает в bFoundRigLogic значение true
437                   Выходит из ближайшего цикла или switch — break;
440               Выходит из ближайшего цикла или switch — break;
443           Записывает в FaceAnimBP значение UAnimBlueprint::GetParentAnimBlueprint(FaceAnimBP)
445         Если (!bFoundRigLogic)
448           Вызывает Report->AddWarning({FText::Format(LOCTEXT("MissingRigLogicNode", "The SkelMesh {FaceSkelMeshName} does not use RigLogic in its post-process AnimBP and may not animate correctly"), Args), FaceSkelMesh})
452     Иначе
455       Вызывает Report->AddError({FText::Format(LOCTEXT("MissingFaceAnimBP", "The SkelMesh {FaceSkelMeshName} does not have a post-process AnimBP and will not animate correctly"), Args), FaceSkelMesh})
459     Если (FaceSkelMesh->GetDefaultAnimatingRig().IsNull() || !FaceSkelMesh->GetDefaultAnimatingRig().GetLongPackageName().EndsWith(TEXT("Face_ControlBoard_CtrlRig")))
461       Вызывает Report->AddWarning({FText::Format(LOCTEXT("MissingFaceBoard", "The SkelMesh {FaceSkelMeshName} does not have a Face board, animation will have to be baked to face bones."), Args), FaceSkelMesh})
464   Иначе
466     Вызывает Report->AddError({FText::Format(LOCTEXT("MissingFaceSkelMesh", "The Asset {AssetName} has no skeletal mesh assigned to the Face component"), Args), ToVerify})
469 Иначе
472   Вызывает Report->AddError({FText::Format(LOCTEXT("MissingFaceComponent", "The Asset {AssetName} has no skeletal mesh component named \"Face\""), Args), ToVerify})
475 Объявляет — bool bCallsSetLeaderPose = false;
476 Объявляет — bool bFoundLiveLinkSetup = false;
477 Объявляет — const FName LeaderPoseFunctionName = GET_FUNCTION_NAME_CHECKED(USkeletalMeshComponent, SetLeaderPoseComponent);
478 Перебор — for (const TObjectPtr<UEdGraph>& Graph : MainBP->FunctionGraphs)
480   Если (Graph.GetName() == TEXT("LiveLinkSetup"))
482     Записывает в bFoundLiveLinkSetup значение true
484   Перебор — for (const TObjectPtr<UEdGraphNode>& Node : Graph->Nodes)
486     Если (UK2Node_CallFunction* CallNode = Cast<UK2Node_CallFunction>(Node))
488       Если (CallNode->GetFunctionName() == LeaderPoseFunctionName)
490         Записывает в bCallsSetLeaderPose значение true
491         Выходит из ближайшего цикла или switch — break;
495   Если (bCallsSetLeaderPose && bFoundLiveLinkSetup)
497     Выходит из ближайшего цикла или switch — break;
502 Если (!bCallsSetLeaderPose)
504   Вызывает Report->AddWarning({FText::Format(LOCTEXT("NoLeaderPoseConstruction", "The Blueprint {AssetName} does not have a construction script that calls SetLeaderPoseComponent. The Face and Body components may not move together when animated."), Args), ToVerify})
508 Если (!bFoundLiveLinkSetup)
510   Вызывает Report->AddWarning({FText::Format(LOCTEXT("NoLiveLinkSetup", "No Live Link Setup functionality detected in the Blueprint {AssetName}."), Args), ToVerify})
513 Объявляет — FString RootFolder = FPaths::GetPath(FPaths::GetPath(ToVerify->GetPathName()));
516 Объявляет — TArray<FAssetData> HeadIkControlRigAssets;
517 Объявляет — FString HeadIkControlRigPath = RootFolder / TEXT("Common") / TEXT("Face") / TEXT("HeadMovementIK_Proc_CtrlRig");
518 Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(FName(HeadIkControlRigPath), HeadIkControlRigAssets)
519 Если (HeadIkControlRigAssets.IsEmpty())
521   Записывает в HeadIkControlRigPath значение RootFolder / TEXT("Common") / TEXT("Face") / TEXT("CR_MetaHuman_HeadMovement_IK_Proc")
522   Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(FName(HeadIkControlRigPath), HeadIkControlRigAssets)
524 Если (HeadIkControlRigAssets.IsEmpty())
526   Вызывает Args.Add(TEXT("HeadIkControlRigPath"), FText::FromString(HeadIkControlRigPath))
527   Вызывает Report->AddWarning({FText::Format(LOCTEXT("NoProceduralHeadRig", "No procedural face control rig found. Expected to find \"{HeadIkControlRigPath}\"."), Args), ToVerify})
531 Объявляет — ULODSyncComponent* LodSyncComponent = Cast<ULODSyncComponent>(MainBP->FindTemplateByName(TEXT("LODSync")));
532 Если (USCS_Node* Node = MainBP->SimpleConstructionScript->FindSCSNode("LODSync"))
534   Записывает в LodSyncComponent значение Cast<ULODSyncComponent>(Node->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(MainBP->GeneratedClass)))
536 Если (LodSyncComponent == nullptr)
538   Вызывает Report->AddWarning({FText::Format(LOCTEXT("MissingLodSyncComponent", "The Asset {AssetName} has no Lod Sync Component named \"LodSync\""), Args), ToVerify})
542 Объявляет — UMetaHumanComponentUE* MetaHumanComponent = Cast<UMetaHumanComponentUE>(MainBP->FindTemplateByName(TEXT("MetaHuman")));
543 Если (USCS_Node* Node = MainBP->SimpleConstructionScript->FindSCSNode("MetaHuman"))
545   Записывает в MetaHumanComponent значение Cast<UMetaHumanComponentUE>(Node->GetActualComponentTemplate(Cast<UBlueprintGeneratedClass>(MainBP->GeneratedClass)))
547 Если (MetaHumanComponent == nullptr)
549   Вызывает Report->AddWarning({FText::Format(LOCTEXT("MetaHumanComponent", "The Asset {AssetName} has no MetaHuman Component named \"MetaHuman\""), Args), ToVerify})
```

<a id="sym-506539"></a>

## UVerifyMetaHumanCharacter::Verify_Implementation::__anon659f63bd0102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanCharacter.cpp, строка 410 · function

```
UVerifyMetaHumanCharacter::Verify_Implementation::__anon659f63bd0102(const FName& Name)
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — []
410 Возвращает Name.ToString()
```

<a id="sym-506540"></a>

## UE::MetaHuman::Private::GetStrandsCombinedBoundingBox

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 30 · function

```
FBox UE::MetaHuman::Private::GetStrandsCombinedBoundingBox(const TNotNull<const UGroomAsset * > GroomAsset)
```

AST · строки 30–41

```
32 Объявляет — FHairStrandsDatas StrandsData;
33 Объявляет — FHairStrandsDatas UnusedGuidesData;
34 Объявляет — FBox StrandsBounds;
35 Цикл — for (int32 StrandsGroupIndex = 0; StrandsGroupIndex < GroomAsset->GetNumHairGroups(); StrandsGroupIndex++)
37   Вызывает GroomAsset->GetHairStrandsDatas(StrandsGroupIndex, StrandsData, UnusedGuidesData)
38   Обновляет StrandsBounds операцией += с FBox(StrandsData.BoundingBox)
40 Возвращает StrandsBounds
```

<a id="sym-506541"></a>

## UE::MetaHuman::Private::VerifyMeshUVs

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 43 · function

```
bool UE::MetaHuman::Private::VerifyMeshUVs(const UStaticMesh * Mesh)
```

AST · строки 43–62

```
46 Объявляет — constexpr uint32 LodIndexZero = 0;
47 Если (Mesh->GetNumLODs() && Mesh->GetNumUVChannels(LodIndexZero))
50   Объявляет — const FStaticMeshVertexBuffer& Buffer = Mesh->GetRenderData()->LODResources[LodIndexZero].VertexBuffers.StaticMeshVertexBuffer;
51   Цикл — for (uint32 UVIndex = 0; UVIndex < Buffer.GetNumVertices(); UVIndex++)
53     Объявляет — constexpr uint32 UvChannelIndexZero = 0;
54     Объявляет — const FVector2f& UVValue = Buffer.GetVertexUV(UVIndex, UvChannelIndexZero);
55     Если (UVValue.X || UVValue.Y)
57       Возвращает true
61 Возвращает false
```

<a id="sym-506542"></a>

## UE::MetaHuman::Private::VerifyGroomToMeshAlignment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 64 · function

```
void UE::MetaHuman::Private::VerifyGroomToMeshAlignment(TNotNull<const UGroomAsset * > GroomAsset,TNotNull<const USkeletalMesh * > GroomMesh,const int GroupIndex,FFormatNamedArguments & Args,TNotNull<UMetaHumanAssetReport * > Report)
```

AST · строки 64–216

```
67 Объявляет — FHairStrandsDatas StrandsData;
68 Объявляет — FHairStrandsDatas UnusedGuidesData;
69 Вызывает GroomAsset->GetHairStrandsDatas(GroupIndex, StrandsData, UnusedGuidesData)
72 Объявляет — constexpr uint32 LodIndexZero = 0;
73 Объявляет — constexpr uint32 UVIndexZero = 0;
74 Объявляет — const FMeshDescription* MeshDescription = GroomMesh->GetMeshDescription(LodIndexZero);
75 Вызывает check(MeshDescription)
78 Объявляет — bool bCheckUVs = true;
79 Объявляет — const TVertexInstanceAttributesConstRef<FVector2f> UVs = MeshDescription->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
80 Если (UVs.GetNumChannels() == 0)
83   Вызывает Report->AddError({ FText::Format(LOCTEXT("MeshUVNotPresent", "Source Mesh for Groom Asset {AssetName} does not have valid UVs"), Args), GroomAsset })
87   Записывает в bCheckUVs значение false
90 Если (StrandsData.StrandsCurves.CurvesRootUV.Num() == 0)
93   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("StrandsUVNotPresent", "Group {GroupIndex} on Groom Asset {AssetName} does not have strands with valid UVs"), Args), GroomAsset })
97   Записывает в bCheckUVs значение false
101 Объявляет — TMap<uint32, TArray<FBox2d>> UVRegions;
102 Объявляет — TMap<uint32, uint32> IndexRemap;
103 Объявляет — Geometry::FDynamicMesh3 MeshData;
104 Перебор — for (const FVertexID VertexIndex : MeshDescription->Vertices().GetElementIDs())
106   Объявляет — const uint32 NewIndex = MeshData.AppendVertex(FVector3d(MeshDescription->GetVertexPosition(VertexIndex)));
107   Вызывает IndexRemap.Add(VertexIndex, NewIndex)
110 Перебор — for (const FTriangleID TriangleIndex : MeshDescription->Triangles().GetElementIDs())
113   Объявляет — const TArrayView<const FVertexID> Triangle = MeshDescription->GetTriangleVertices(TriangleIndex);
114   Объявляет — const uint32 NewTriangleIndex = MeshData.AppendTriangle(IndexRemap[Triangle[0]], IndexRemap[Triangle[1]], IndexRemap[Triangle[2]]);
115   Если (bCheckUVs)
117     Если (NewTriangleIndex != Geometry::FDynamicMesh3::InvalidID && NewTriangleIndex != Geometry::FDynamicMesh3::NonManifoldID && NewTriangleIndex != Geometry::FDynamicMesh3::DuplicateTriangleID)
119       Объявляет — const TArrayView<const FVertexInstanceID> TriangleVertexInstances = MeshDescription->GetTriangleVertexInstances(TriangleIndex);
121       Объявляет — FBox2d UVRange({ FVector2d(UVs.Get(TriangleVertexInstances[0], UVIndexZero)), FVector2d(UVs.Get(TriangleVertexInstances[1], UVIndexZero)), FVector2d(UVs.Get(TriangleVertexInstances[2], UVIndexZero)) });
129       Записывает в UVRange значение UVRange.ExpandBy(UVRange.GetExtent() * 2)
130       Записывает в UVRange значение UVRange.Overlap({{0., 0.}, {1., 1.}})
131       Вызывает UVRegions.Add(NewTriangleIndex, {UVRange})
136 Если (bCheckUVs)
141   Перебор — for (const uint32 TriangleIndex : MeshData.TriangleIndicesItr())
143     Объявляет — const Geometry::FIndex3i Neighbours = MeshData.GetTriNeighbourTris(TriangleIndex);
144     Объявляет — constexpr int OriginalTriangleIndex = 0;
145     Если (Neighbours.A != IndexConstants::InvalidID)
147       Вызывает UVRegions[TriangleIndex].Add(UVRegions[Neighbours.A][OriginalTriangleIndex])
149     Если (Neighbours.B != IndexConstants::InvalidID)
151       Вызывает UVRegions[TriangleIndex].Add(UVRegions[Neighbours.B][OriginalTriangleIndex])
153     Если (Neighbours.C != IndexConstants::InvalidID)
155       Вызывает UVRegions[TriangleIndex].Add(UVRegions[Neighbours.C][OriginalTriangleIndex])
160 Объявляет — Geometry::TMeshAABBTree3<Geometry::FDynamicMesh3> Tree(&MeshData);
161 Вызывает Tree.Build()
163 Объявляет — bool bBadVerts = false;
164 Объявляет — bool bBadUVs = false;
166 Цикл — for (uint32 CurveIndex = 0; CurveIndex < StrandsData.StrandsCurves.Num(); CurveIndex++)
169   Объявляет — const uint32 RootIndex = StrandsData.StrandsCurves.CurvesOffset[CurveIndex];
170   Вызывает check(RootIndex < static_cast<uint32>(StrandsData.StrandsPoints.PointsPosition.Num()))
171   Объявляет — const FVector3d RootPos = FVector3d(StrandsData.StrandsPoints.PointsPosition[RootIndex]);
174   Объявляет — double SquareDistance{0};
175   Объявляет — uint32 ClosestTriangleIndex = Tree.FindNearestTriangle(RootPos, SquareDistance);
176   Объявляет — bool PositionMatch = ClosestTriangleIndex != IndexConstants::InvalidID && SquareDistance < 0.16;
177   Записывает в bBadVerts значение bBadVerts || !PositionMatch
180   Если (bCheckUVs && !bBadUVs && PositionMatch)
182     Вызывает check(CurveIndex < static_cast<uint32>(StrandsData.StrandsCurves.CurvesRootUV.Num()))
183     Объявляет — FVector2d RootUV = FVector2d(StrandsData.StrandsCurves.CurvesRootUV[CurveIndex]);
186     Записывает в RootUV.Y значение 1.f - RootUV.Y
188     Объявляет — bool UVMatch = Algo::AnyOf(UVRegions[ClosestTriangleIndex], [RootUV](const FBox2d& Region) { return Region.IsInsideOrOn(RootUV); });
189     Записывает в bBadUVs значение bBadUVs || !UVMatch
192   Если (bBadVerts && (bBadUVs || !bCheckUVs))
195     Выходит из ближайшего цикла или switch — break;
199 Если (bBadVerts)
202   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("StrandRootsNotCloseToSourceMesh", "Group {GroupIndex} on Groom Asset {AssetName} has strand roots that do not lie on the surface of the source mesh"), Args), GroomAsset })
208 Если (bBadUVs)
211   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("StrandRootUVsDoNotMatch", "Group {GroupIndex} on Groom Asset {AssetName} has strand roots with UVs that do not match the source mesh"), Args), GroomAsset })
```

<a id="sym-506543"></a>

## UE::MetaHuman::Private::VerifyGroomToMeshAlignment::__anon78fcecd40102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 188 · function

```
UE::MetaHuman::Private::VerifyGroomToMeshAlignment::__anon78fcecd40102(const FBox2d& Region)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — [RootUV]
188 Возвращает Region.IsInsideOrOn(RootUV)
```

<a id="sym-506544"></a>

## UE::MetaHuman::Private::GetTemplateHeadMesh

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 218 · function

```
UStaticMesh * UE::MetaHuman::Private::GetTemplateHeadMesh()
```

AST · строки 218–232

```
221 Если (UStaticMesh* Template = Cast<UStaticMesh>(FSoftObjectPath(TEXT("/MetaHumanSDK/TemplateAssets/SM_MH_Head.SM_MH_Head")).TryLoad()))
223   Объявляет — constexpr uint32 LodIndexZero = 0;
225   Объявляет — FMeshDescription* MeshDescription = Template->GetMeshDescription(LodIndexZero);
226   Если (MeshDescription && MeshDescription->GetNumUVElementChannels())
228     Возвращает Template
231 Возвращает nullptr
```

<a id="sym-506545"></a>

## UE::MetaHuman::Private::VerifyGroomingMesh

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 234 · function

```
USkeletalMesh * UE::MetaHuman::Private::VerifyGroomingMesh(const UGroomBindingAsset * GroomBindingAsset,FFormatNamedArguments Args,UMetaHumanAssetReport * Report,bool bDetailedVerification)
```

AST · строки 234–394

```
236 Объявляет — USkeletalMesh* SourceGroomingMesh = GroomBindingAsset->GetSourceSkeletalMesh();
238 Если (!SourceGroomingMesh)
241   Вызывает Report->AddError({ FText::Format(LOCTEXT("MissingSourceMesh", "Groom Binding {AssetName} does not have an associated source mesh."), Args), GroomBindingAsset })
247 Если (!GroomBindingAsset->GetTargetSkeletalMesh())
250   Вызывает Report->AddError({ FText::Format(LOCTEXT("MissingTargetMesh", "Groom Binding {AssetName} does not have an associated target mesh."), Args), GroomBindingAsset })
257 Если (!SourceGroomingMesh)
259   Возвращает nullptr
262 Вызывает Args.Add(TEXT("SourceSkelMesh"), FText::FromString(SourceGroomingMesh->GetName()))
263 Вызывает Report->AddVerbose({ FText::Format(LOCTEXT("FoundSourceMesh", "Found {SourceSkelMesh}, using as source mesh for {AssetName}"), Args), GroomBindingAsset })
268 Объявляет — const FBoxSphereBounds& SourceMeshBounds = SourceGroomingMesh->GetBounds();
269 Объявляет — UGroomAsset* GroomAsset = GroomBindingAsset->GetGroom();
270 Вызывает check(GroomAsset)
271 Объявляет — const FBoxSphereBounds& GroomBounds = FBoxSphereBounds(GroomAsset->GetHairDescriptionGroups().Bounds);
273 Если (!SourceMeshBounds.SphereRadius || !FBoxSphereBounds::BoxesIntersect(SourceMeshBounds, GroomBounds))
276   Вызывает Report->AddError({ FText::Format(LOCTEXT("SourceMeshNotInCorrectLocation", "{AssetName} does not overlap spatially with {SourceSkelMesh} and so it can not be used as a source mesh."), Args), GroomAsset })
284 Если (!bDetailedVerification)
286   Возвращает SourceGroomingMesh
289 Объявляет — constexpr uint32 LodIndexZero = 0;
290 Объявляет — constexpr uint32 UVIndexZero = 0;
293 Объявляет — const TStrongObjectPtr<UStaticMesh> TemplateMesh(GetTemplateHeadMesh());
294 Если (!TemplateMesh)
297   Вызывает Report->AddError({LOCTEXT("InternalErrorLoadingTemplate", "Internal error. Failed to load a valid template mesh for topology checks.")})
298   Возвращает nullptr
300 Объявляет — const FMeshDescription* TemplateMeshDescription = TemplateMesh->GetMeshDescription(LodIndexZero);
301 Вызывает check(TemplateMeshDescription)
304 Объявляет — constexpr double DistanceThreshold = 0.001;
305 Объявляет — constexpr int32 QuantizationConstant = 1.0 / DistanceThreshold;
308 Объявляет — TMap<FInt32Vector2, TArray<FVector2f>> QuantizedUVLookup;
309 Объявляет — const TVertexInstanceAttributesConstRef<FVector2f> TemplateUVs = TemplateMeshDescription->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
312 Перебор — for (const FVertexInstanceID VertexInstanceIndex : TemplateMeshDescription->VertexInstances().GetElementIDs())
314   Объявляет — FVector2f TemplateUV = TemplateUVs.Get(VertexInstanceIndex, UVIndexZero);
315   Объявляет — FInt32Vector2 QuantizedUV = {static_cast<int32>(TemplateUV.X * QuantizationConstant), static_cast<int32>(TemplateUV.Y * QuantizationConstant)};
316   Цикл — for (FInt32Vector2 Offset(-1, -1); Offset.X < 2; Offset.X++)
318     Цикл — for (Offset.Y = -1; Offset.Y < 2; Offset.Y++)
320       Вызывает QuantizedUVLookup.FindOrAdd(QuantizedUV + Offset).Add(TemplateUV)
326 Объявляет — const FMeshDescription* MeshDescription = SourceGroomingMesh->GetMeshDescription(LodIndexZero);
327 Если (!MeshDescription)
330   Вызывает Report->AddError({ FText::Format(LOCTEXT("SourceMeshMissingLod0", "{SourceSkelMesh} does not have LOD0 which is used for groom binding."), Args), SourceGroomingMesh })
334   Возвращает nullptr
337 Объявляет — const TVertexInstanceAttributesConstRef<FVector2f> TargetUVs = MeshDescription->VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
338 Если (!TargetUVs.GetNumChannels())
341   Вызывает Report->AddError({ FText::Format(LOCTEXT("SourceMeshMissingUVs", "{SourceSkelMesh} does not have any UVs which are required to use as a binding mesh."), Args), SourceGroomingMesh })
345   Возвращает nullptr
348 Объявляет — TSet<FVertexInstanceID> VerticesToCheck;
351 Объявляет — constexpr uint32 SkinPolygonGroup = 0;
352 Перебор — for (const FTriangleID TriangleIndex : MeshDescription->GetPolygonGroupTriangles(SkinPolygonGroup))
354   Перебор — for (FVertexInstanceID VertexIndex : MeshDescription->GetTriangleVertexInstances(TriangleIndex))
356     Вызывает VerticesToCheck.Add(VertexIndex)
361 Объявляет — uint32 MismatchCount = 0;
362 Перебор — for (FVertexInstanceID VertexIndex : VerticesToCheck)
364   Объявляет — FVector2f TargetUV = TargetUVs.Get(VertexIndex, UVIndexZero);
365   Если (TArray<FVector2f>* PotentialMatches = QuantizedUVLookup.Find({static_cast<int>(TargetUV.X * QuantizationConstant), static_cast<int>(TargetUV.Y * QuantizationConstant)}))
367     Объявляет — const auto CloseEnoughToTemplate = [TargetUV](const FVector2f& TemplateUV) { return FVector2f::Distance(TargetUV, TemplateUV) < DistanceThreshold; };
372     Если (!Algo::AnyOf(*PotentialMatches, CloseEnoughToTemplate))
374       Операция — MismatchCount++
377   Иначе
380     Операция — MismatchCount++
384 Если (MismatchCount != 0)
386   Вызывает Args.Add(TEXT("MismatchedVertexCount"), MismatchCount)
388   Вызывает Report->AddError({ FText::Format(LOCTEXT("SourceMeshIncorrectUVs", "{SourceSkelMesh} does not match the standard MetaHuman topology. {MismatchedVertexCount} vertices detected with incorrect UVs"), Args), SourceGroomingMesh })
393 Возвращает SourceGroomingMesh
```

<a id="sym-506546"></a>

## UE::MetaHuman::Private::VerifyGroomingMesh::__anon78fcecd40202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 368 · function

```
UE::MetaHuman::Private::VerifyGroomingMesh::__anon78fcecd40202(const FVector2f& TemplateUV)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [TargetUV]
369 Возвращает FVector2f::Distance(TargetUV, TemplateUV) < DistanceThreshold
```

<a id="sym-506547"></a>

## UE::MetaHuman::Private::VerifyGlobalStrandsInfoValid

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 396 · function

```
void UE::MetaHuman::Private::VerifyGlobalStrandsInfoValid(const UGroomAsset * GroomAsset,FFormatNamedArguments Args,UMetaHumanAssetReport * Report)
```

AST · строки 396–419

```
400 Объявляет — const FHairDescription HairDescription = GroomAsset->GetHairDescription();
403 Если (!HairDescription.HasAttribute(EHairAttribute::Width))
405   Вызывает Report->AddInfo({ FText::Format(LOCTEXT("MissingHairWidth", "The groom_width attribute was missing from the Alembic file used to generate Groom Asset {AssetName}"), Args), GroomAsset })
412 Если (!HairDescription.HasAttribute(EHairAttribute::RootUV))
414   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("MissingRootUV", "The root_uv attribute was missing from the Alembic file used to generate Groom Asset {AssetName}"), Args), GroomAsset })
```

<a id="sym-506548"></a>

## UE::MetaHuman::Private::VerifyGroupsStrandsInfoValid

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 421 · function

```
void UE::MetaHuman::Private::VerifyGroupsStrandsInfoValid(TNotNull<const UGroomAsset * > GroomAsset,const FHairGroupInfoWithVisibility & GroupInfo,FFormatNamedArguments Args,TNotNull<UMetaHumanAssetReport * > Report,TNotNull<const USkeletalMesh * > GroomMesh,bool bVerifyGroomToMeshAlignment)
```

AST · строки 421–479

```
423 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyGroupsStrandsInfoValid)
425 Вызывает Args.Add(TEXT("GroupIndex"), GroupInfo.GroupIndex)
429 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyGroupsStrandsInfoValid_StrandsBoundsIntersect)
431 Объявляет — const FBox& StrandsBounds = GroomAsset->GetHairGroupsPlatformData()[GroupInfo.GroupIndex].Strands.GetBounds();
432 Объявляет — const FBox& GroomMeshBounds = GroomMesh->GetBounds().GetBox();
433 Если (GroomMeshBounds.IsValid && !GroomMeshBounds.Intersect(StrandsBounds))
435   Вызывает Report->AddError({ FText::Format(LOCTEXT("StrandsNotAlignedToSourceMesh", "Group {GroupIndex} on Groom Asset {AssetName} does not have strands aligned with the source mesh"), Args), GroomAsset })
442 Если (bVerifyGroomToMeshAlignment)
444   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyGroupsStrandsInfoValid_VerifyGroomToMeshAlignment)
445   Вызывает VerifyGroomToMeshAlignment(GroomAsset, GroomMesh, GroupInfo.GroupIndex, Args, Report)
449 Объявляет — const FHairGroupPlatformData& PlatformData = GroomAsset->GetHairGroupsPlatformData()[GroupInfo.GroupIndex];
450 Объявляет — const uint32 StrandsFlags = PlatformData.Strands.BulkData.Header.Flags;
451 Объявляет — const uint32 GuidesFlags = PlatformData.Guides.BulkData.Header.Flags;
452 Если (StrandsFlags & FHairStrandsBulkData::DataFlags_HasTrimmedPoint || GuidesFlags & FHairStrandsBulkData::DataFlags_HasTrimmedPoint)
454   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("TooManyVerticesPerCurve", "Group {GroupIndex} on Groom Asset {AssetName} has more than 255 vertices per curve"), Args), GroomAsset })
461 Вызывает Args.Add(TEXT("MaxNumPoints"), HAIR_MAX_NUM_POINT_PER_GROUP)
462 Если (GroupInfo.NumCurveVertices + GroupInfo.NumGuideVertices > HAIR_MAX_NUM_POINT_PER_GROUP)
464   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("TooManyVertices", "Strands for Group {GroupIndex} on Groom Asset {AssetName} have more than {MaxNumPoints} vertices"), Args), GroomAsset })
471 Вызывает Args.Add(TEXT("MaxNumCurves"), HAIR_MAX_NUM_CURVE_PER_GROUP)
472 Если (GroupInfo.NumCurves + GroupInfo.NumGuides > HAIR_MAX_NUM_CURVE_PER_GROUP)
474   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("TooManyCurves", "Strands for Group {GroupIndex} on Groom Asset {AssetName} have more than {MaxNumCurves} curves"), Args), GroomAsset })
```

<a id="sym-506549"></a>

## UE::MetaHuman::Private::VerifyCardsInfoValid

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 481 · function

```
void UE::MetaHuman::Private::VerifyCardsInfoValid(const UGroomAsset * GroomAsset,const FHairGroupsCardsSourceDescription & CardsDescription,FFormatNamedArguments Args,UMetaHumanAssetReport * Report,bool bVerifyStrandsAlignment)
```

AST · строки 481–527

```
483 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyCardsInfoValid)
485 Вызывает Args.Add(TEXT("LodIndex"), CardsDescription.LODIndex)
486 Вызывает Args.Add(TEXT("GroupIndex"), CardsDescription.GroupIndex)
488 Объявляет — const UStaticMesh* Mesh = CardsDescription.GetMesh();
490 Если (!IsValid(Mesh))
492   Завершает вызов без значения
494 Вызывает Args.Add(TEXT("CardsMesh"), FText::FromName(Mesh->GetFName()))
497 Если (bVerifyStrandsAlignment)
499   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyCardsInfoValid_StrandsAlignment)
501   Объявляет — const FBox StrandsBounds = GetStrandsCombinedBoundingBox(GroomAsset);
502   Объявляет — const FBox CardsBounds = Mesh->GetBoundingBox();
503   Объявляет — const double MeshesVolume = CardsBounds.GetVolume();
504   Объявляет — const double StrandsVolume = StrandsBounds.GetVolume();
505   Объявляет — const double OverlapVolume = StrandsBounds.Overlap(CardsBounds).GetVolume();
506   Если (OverlapVolume < FMath::Min(MeshesVolume, StrandsVolume) * 0.7)
508     Вызывает Report->AddError({ FText::Format(LOCTEXT("CardsNotAlignedToStrands", "{CardsMesh} Assigned to LOD {LodIndex} of Group {GroupIndex} on Groom Asset {AssetName} does not have cards aligned with the strands"), Args), Mesh })
517 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyCardsInfoValid_VerifyMeshUVs)
519 Если (!VerifyMeshUVs(Mesh))
521   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("MissingCardUVs", "{CardsMesh} Assigned to LOD {LodIndex} of Group {GroupIndex} on Groom Asset {AssetName} does not have valid UVs."), Args), Mesh })
```

<a id="sym-506550"></a>

## UE::MetaHuman::Private::VerifyMeshesInfoValid

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 529 · function

```
void UE::MetaHuman::Private::VerifyMeshesInfoValid(const UGroomAsset * GroomAsset,const FHairGroupsMeshesSourceDescription & MeshesDescription,FFormatNamedArguments Args,UMetaHumanAssetReport * Report,bool bVerifyStrandsAlignment)
```

AST · строки 529–576

```
531 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyMeshesInfoValid)
533 Вызывает Args.Add(TEXT("LodIndex"), MeshesDescription.LODIndex)
534 Вызывает Args.Add(TEXT("GroupIndex"), MeshesDescription.GroupIndex)
537 Если (!MeshesDescription.ImportedMesh)
539   Завершает вызов без значения
542 Объявляет — const TObjectPtr<class UStaticMesh>& HairMesh = MeshesDescription.ImportedMesh;
543 Вызывает Args.Add(TEXT("MeshName"), FText::FromName(HairMesh.GetFName()))
546 Если (bVerifyStrandsAlignment)
548   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyMeshesInfoValid_StrandsAlignment)
550   Объявляет — const FBox StrandsBounds = GetStrandsCombinedBoundingBox(GroomAsset);
551   Объявляет — const FBox MeshesBounds = HairMesh->GetBoundingBox();
552   Объявляет — const double MeshesVolume = MeshesBounds.GetVolume();
553   Объявляет — const double StrandsVolume = StrandsBounds.GetVolume();
554   Объявляет — const double OverlapVolume = StrandsBounds.Overlap(MeshesBounds).GetVolume();
555   Если (OverlapVolume < FMath::Min(MeshesVolume, StrandsVolume) * 0.7)
557     Вызывает Report->AddError({ FText::Format(LOCTEXT("MeshesNotAlignedToStrands", "{MeshName} assigned to LOD {LodIndex} of Group {GroupIndex} on Groom Asset {AssetName} is not aligned with the strands"), Args), HairMesh })
566 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyMeshesInfoValid_VerifyMeshUVs)
568 Если (!VerifyMeshUVs(HairMesh))
570   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("MeshesMissingUVs", "{MeshName} assigned to LOD {LodIndex} of Group {GroupIndex} on Groom Asset {AssetName} is missing UVs"), Args), HairMesh })
```

<a id="sym-506551"></a>

## UE::MetaHuman::Private::VerifyWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 578 · function

```
void UE::MetaHuman::Private::VerifyWardrobeItem(const UGroomBindingAsset * GroomBindingAsset,UMetaHumanAssetReport * Report)
```

AST · строки 578–610

```
580 Объявляет — FString RootFolder = FPaths::GetPath(GroomBindingAsset->GetPathName());
582 Объявляет — TArray<FAssetData> TopLevelItems;
583 Вызывает IAssetRegistry::GetChecked().GetAssetsByPath(FName(RootFolder), TopLevelItems)
585 Объявляет — bool bWardrobeItemFound = false;
586 Объявляет — const bool bMetaHumanCharacterEditorLoaded = FModuleManager::Get().IsModuleLoaded(TEXT("MetaHumanCharacterEditor"));
588 Перебор — for (const FAssetData& Item : TopLevelItems)
590   Если (FPaths::GetBaseFilename(Item.PackageName.ToString()).StartsWith(TEXT("WI_")))
592     Записывает в bWardrobeItemFound значение true
593     Если (bMetaHumanCharacterEditorLoaded)
595       Вызывает FMetaHumanCharacterVerification::Get().VerifyGroomWardrobeItem(Item.GetAsset(), GroomBindingAsset, Report)
600 Если (bWardrobeItemFound && !bMetaHumanCharacterEditorLoaded)
602   Вызывает Report->AddError({LOCTEXT("WardrobeItemPluginsNotLoaded", "Wardrobe Items can not be verified without the MetaHuman Creator plugin enabled. Open the Plugin Editor and enable the \"MetaHuman Creator\" plugin to allow verification of this asset.")})
606 Если (!bWardrobeItemFound)
608   Вызывает Report->AddWarning({LOCTEXT("MissingWardrobeItem", "The package does not contain a Wardrobe Item. Certain features will not work or will be at default values")})
```

<a id="sym-506552"></a>

## UVerifyMetaHumanGroom::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanGroom.cpp, строка 613 · function

```
void UVerifyMetaHumanGroom::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

AST · строки 613–742

```
615 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::Verify_Implementation)
617 Объявляет — using namespace UE::MetaHuman::Private;
619 Если (!ensureAsRuntimeWarning(ToVerify) || !ensureAsRuntimeWarning(Report))
621   Завершает вызов без значения
624 Объявляет — FFormatNamedArguments Args;
625 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(ToVerify->GetName()))
626 Объявляет — const UGroomBindingAsset* GroomBindingAsset = Cast<UGroomBindingAsset>(ToVerify);
627 Если (!GroomBindingAsset)
629   Завершает вызов без значения
633 Объявляет — const UGroomAsset* GroomAsset = GroomBindingAsset->GetGroom();
636 Если (!GroomAsset)
638   Вызывает Report->AddError({ FText::Format(LOCTEXT("MissingGroom", "The Groom Binding {AssetName} does not have a valid Groom assigned"), Args), GroomBindingAsset })
642   Завершает вызов без значения
646 Если (!GroomAsset->IsValid())
648   Вызывает Report->AddError({ FText::Format(LOCTEXT("GroomNotValid", "The Groom Asset {AssetName} is not a valid Groom"), Args), GroomAsset })
652   Завершает вызов без значения
656 Если (!GroomAsset->AreGroupsValid())
658   Вызывает Report->AddError({ FText::Format(LOCTEXT("GroomGroupsNotValid", "The Groom Asset {AssetName} does not have valid Groups"), Args), GroomAsset })
667 Объявляет — USkeletalMesh* GroomMesh = nullptr;
669 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyGroomingMesh)
670 Записывает в GroomMesh значение VerifyGroomingMesh(GroomBindingAsset, Args, Report, bDetailedGroomingMeshVerification)
672 Если (!GroomMesh)
674   Завершает вызов без значения
677 Если (Options.bVerifyPackagingRules)
679   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyWardrobeItem)
681   Вызывает VerifyWardrobeItem(GroomBindingAsset, Report)
686 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyGlobalStrandsInfoValid)
687 Вызывает VerifyGlobalStrandsInfoValid(GroomAsset, Args, Report)
691 Объявляет — uint32 TotalGuideCount = 0;
693 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyGroupsStrandsInfoValid)
694 Перебор — for (const FHairGroupInfoWithVisibility& GroupInfo : GroomAsset->GetHairGroupsInfo())
697   Вызывает VerifyGroupsStrandsInfoValid(GroomAsset, GroupInfo, Args, Report, GroomMesh, bVerifyGroomToMeshAlignment)
698   Обновляет TotalGuideCount операцией += с GroupInfo.NumGuides
702 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyCardsInfoValid)
703 Перебор — for (const FHairGroupsCardsSourceDescription& Cards : GroomAsset->GetHairGroupsCards())
706   Вызывает VerifyCardsInfoValid(GroomAsset, Cards, Args, Report, bVerifyCardsStrandsAlignment)
710 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UVerifyMetaHumanGroom::VerifyMeshesInfoValid)
711 Перебор — for (const FHairGroupsMeshesSourceDescription& Meshes : GroomAsset->GetHairGroupsMeshes())
714   Вызывает VerifyMeshesInfoValid(GroomAsset, Meshes, Args, Report, bVerifyMeshesStrandsAlignment)
718 Объявляет — const TArray<FHairGroupsMaterial>& Materials = GroomAsset->GetHairGroupsMaterials();
719 Цикл — for (int MaterialIndex = 0; MaterialIndex < Materials.Num(); MaterialIndex++)
721   Если (!Materials[MaterialIndex].Material)
723     Вызывает Args.Add(TEXT("MaterialIndex"), MaterialIndex)
725     Вызывает Report->AddWarning({ FText::Format(LOCTEXT("MissingMaterial", "The Material {MaterialIndex} on Groom Asset {AssetName} has not got a material set"), Args), GroomAsset })
733 Если (TotalGuideCount > 2000)
735   Вызывает Report->AddWarning({ FText::Format(LOCTEXT("UEFNStrandCountExceeded", "Groom Asset {AssetName} has more than 2000 guide curves making it unsuitable for use in UEFN"), Args), GroomAsset })
```

<a id="sym-506553"></a>

## UE::MetaHuman::Private::VerifyWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanOutfitClothing.cpp, строка 21 · function

```
void UE::MetaHuman::Private::VerifyWardrobeItem(const UObject * OutfitAsset,UMetaHumanAssetReport * Report)
```

AST · строки 21–53

```
23 Объявляет — FString RootFolder = FPaths::GetPath(OutfitAsset->GetPathName());
25 Объявляет — TArray<FAssetData> TopLevelItems;
26 Вызывает IAssetRegistry::GetChecked().GetAssetsByPath(FName(RootFolder), TopLevelItems)
28 Объявляет — bool bWardrobeItemFound = false;
29 Объявляет — const bool bMetaHumanCharacterEditorLoaded = FModuleManager::Get().IsModuleLoaded(TEXT("MetaHumanCharacterEditor"));
31 Перебор — for (const FAssetData& Item : TopLevelItems)
33   Если (FPaths::GetBaseFilename(Item.PackageName.ToString()).StartsWith(TEXT("WI_")))
35     Записывает в bWardrobeItemFound значение true
36     Если (bMetaHumanCharacterEditorLoaded)
38       Вызывает FMetaHumanCharacterVerification::Get().VerifyOutfitWardrobeItem(Item.GetAsset(), OutfitAsset, Report)
43 Если (bWardrobeItemFound && !bMetaHumanCharacterEditorLoaded)
45   Вызывает Report->AddError({LOCTEXT("WardrobeItemPluginsNotLoaded", "Wardrobe Items can not be verified without the MetaHuman Creator plugin enabled. Open the Plugin Editor and enable the \"MetaHuman Creator\" plugin to allow verification of this asset.")})
49 Если (!bWardrobeItemFound)
51   Вызывает Report->AddWarning({LOCTEXT("MissingWardrobeItem", "The package does not contain a Wardrobe Item. Certain features will not work or will be at default values")})
```

<a id="sym-506554"></a>

## UVerifyMetaHumanOutfitClothing::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanOutfitClothing.cpp, строка 56 · function

```
void UVerifyMetaHumanOutfitClothing::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

AST · строки 56–75

```
58 Объявляет — using namespace UE::MetaHuman::Private;
59 Если (!ensureAsRuntimeWarning(ToVerify) || !ensureAsRuntimeWarning(Report))
61   Завершает вызов без значения
65 Вызывает UE::MetaHuman::FMetaHumanCharacterVerification::Get().VerifyOutfitAsset(ToVerify, Report)
67 Если (Options.bVerifyPackagingRules)
70   Вызывает VerifyWardrobeItem(ToVerify, Report)
73   Вызывает UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets(ToVerify, Report)
```

<a id="sym-506555"></a>

## IsDependencyAllowed

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanPackageSource.cpp, строка 28 · function

```
EDependencyState IsDependencyAllowed(const FString & Dependency)
```

AST · строки 28–125

```
30 Объявляет — static TArray<FString> AllowedPaths = { //Content "/Game", // Core Engine Assets "/Engine", "/Script/Engine", "/Script/CoreUObject", // Commonly used engine types "/Script/AnimGraph", "/Script/AnimGraphRuntime", "/Script/AnimationCore", "/Script/AnimationData", "/Script/AnimationModifiers", "/Script/BlueprintGraph", "/Script/Chaos", "/Script/ChaosCloth", "/Script/ChaosOutfitAssetDataflowNodes", "/Script/ChaosClothAssetEngine", "/Script/ClothingSystemRuntimeInterface", "/Script/ClothingSystemRuntimeNv", "/Script/ClothingSystemRuntimeCommon", "/Script/DataflowEditor", "/Script/DataflowEngine", "/Script/IKRig", "/Script/IKRigDeveloper", "/Script/InterchangeCore", "/Script/InterchangeEngine", "/Script/InterchangeImport", "/Script/InterchangePipelines", "/Script/LiveLink", "/Script/LiveLinkAnimationCore", "/Script/LiveLinkGraphNode", "/Script/LiveLinkInterface", "/Script/MeshDescription", "/Script/MetaHumanSDKRuntime", "/Script/MovieScene", "/Script/MovieSceneTracks", "/Script/NavigationSystem", "/Script/PBIK", "/Script/PhysicsCore", "/Script/RigLogicDeveloper", "/Script/RigLogicModule", "/Script/RigVM", "/Script/RigVMDeveloper", "/Script/UnrealEd", "/Script/USDClasses", // Hair-strands plugin "/HairStrands", "/Script/HairStrands", "/Script/HairStrandsCore", // Interchange plugin "/InterchangeAssets", // Niagara plugin "/Niagara", "/Script/Niagara", "/Script/NiagaraCore", "/Script/NiagaraEditor", "/Script/NiagaraShader", // ControlRig plugin "/ControlRig", "/Script/ControlRig", "/Script/ControlRigDeveloper", "/Script/ControlRigSpline", // MetaHumanCharacter plugin "/MetaHumanCharacter", "/Script/MetaHumanCharacter", "/Script/MetaHumanCharacterPalette", "/Script/MetaHumanDefaultPipeline", "/Script/MetaHumanDefaultEditorPipeline", "/Script/DataHierarchyEditor", // ChaosClothAsset plugin "/ChaosClothAsset", // ChaosOutfitAsset plugin "/ChaosOutfitAsset", "/Script/ChaosOutfitAssetEngine" };
116 Перебор — for (const FString& RootPath : AllowedPaths)
118   Если (FPaths::IsUnderDirectory(Dependency, RootPath))
120     Возвращает EDependencyState::AllowedDoNotFollow
124 Возвращает EDependencyState::Forbidden
```

<a id="sym-506556"></a>

## GetMainObjectFromPackageName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanPackageSource.cpp, строка 127 · function

```
UObject * GetMainObjectFromPackageName(const FName & PackageName)
```

AST · строки 127–137

```
129 Объявляет — TArray<FAssetData> Assets;
130 Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(PackageName, Assets)
131 Если (Assets.Num())
133   Возвращает Assets[0].GetAsset()
136 Возвращает nullptr
```

<a id="sym-506557"></a>

## UVerifyMetaHumanPackageSource::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanPackageSource.cpp, строка 139 · function

```
void UVerifyMetaHumanPackageSource::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

AST · строки 139–243

```
141 Если (!ensureAsRuntimeWarning(ToVerify) || !ensureAsRuntimeWarning(Report))
143   Завершает вызов без значения
146 Объявляет — FFormatNamedArguments Args;
147 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(ToVerify->GetName()))
149 Объявляет — const UPackage* RootPackage = ToVerify->GetPackage();
150 Объявляет — FName ThisPackage(RootPackage->GetFName());
152 Объявляет — TArray<FName> Seeds;
153 Вызывает Seeds.Add(ThisPackage)
155 Если (UMetaHumanAssetManager::IsAssetOfType(ThisPackage, EMetaHumanAssetType::OutfitClothing) || UMetaHumanAssetManager::IsAssetOfType(ThisPackage, EMetaHumanAssetType::SkeletalClothing) || UMetaHumanAssetManager::IsAssetOfType(ThisPackage, EMetaHumanAssetType::Groom))
157   Объявляет — const FName WardrobeItemPackage = UMetaHumanAssetManager::GetWardrobeItemPackage(ThisPackage);
158   Если (!WardrobeItemPackage.IsNone())
161     Вызывает Seeds.Add(WardrobeItemPackage)
165 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
167 Вызывает UE::MetaHuman::DependencyWalker::WalkDependencies(Seeds, [ToVerify, Report, &Args, &AssetRegistry] (const FName& SourcePackage, const FName& Dependency) -> UE::MetaHuman::DependencyWalker::EVisitResult { using EVisitResult = UE::MetaHuman::DependencyWalker::EVisitResult; Args.Add(TEXT("SourceName"), FText::FromName(SourcePackage)); Args.Add(TEXT("DependencyName"), FText::FromName(Dependency)); Args.Add(TEXT("ShortDependencyName"), FText::FromString(FPaths::GetCleanFilename(Dependency.ToString()))); const EDependencyState AllowState = IsDependencyAllowed(Dependency.ToString()); if (AllowState == EDependencyState::Forbidden) { UObject* SourceObject = GetMainObjectFromPackageName(SourcePackage); Report->AddError({FText::Format(LOCTEXT("DependencyOutOfTree", "The Asset {SourceName} is attempting to reference {DependencyName} which is not in the correct folder to be included in the package"), Args), SourceObject}); return EVisitResult::Skip; } if (AllowState == EDependencyState::AllowedDoNotFollow) { // Engine/plugin leaf: accepted, but its deps aren't our concern.
			return EVisitResult::Skip;
		}

		// Check that referenced asset files actually exist.
		FString DependencyFilename;
		FPackageName::TryConvertLongPackageNameToFilename(Dependency.ToString(), DependencyFilename, FPackageName::GetAssetPackageExtension());
		if (!IFileManager::Get().FileExists(*DependencyFilename))
		{
			Args.Add(TEXT("DependencyFileName"), FText::FromString(DependencyFilename));
			Report->AddError({FText::Format(LOCTEXT("DependencyOnMissingAsset", "The Asset {SourceName} is attempting to reference {DependencyName} which does not seem to be a file on disk ({DependencyFileName} is missing)."), Args), ToVerify});
		}

		// Check for any asset types that need warning about among the dependencies.
		TArray<FAssetData> PackagedAssets;
		AssetRegistry.GetAssetsByPackageName(Dependency, PackagedAssets);
		for (const FAssetData& AssetData : PackagedAssets)
		{
			const UClass* AssetClass = AssetData.GetClass();
			if (!AssetClass)
			{
				continue;
			}

			if (AssetClass->IsChildOf<UTexture>())
			{
				if (UTexture* Texture = Cast<UTexture>(AssetData.GetAsset()))
				{
					// Ignore the default placeholder textures in Assemblies
					if (Texture->VirtualTextureStreaming && !AssetData.GetObjectPathString().Contains(TEXT("/Common/Lookdev_UHM/Common/Textures/Placeholders/")))
					{
						// Count all textures using VT
						Report->AddWarning({FText::Format(LOCTEXT("ItemUsesVirtualTexturesWarning", "The Texture {ShortDependencyName} uses Virtual Texture Streaming. This may not work correctly in projects which do not have Virtual Texture support enabled."), Args), Texture});
					}
				}
			}
			else if (AssetClass->IsChildOf<UMaterial>())
			{
				// Only check Materials directly defined in the package. MIs that use these
				// don't need additional warnings, and MIs that use Materials from approved // packages are not the package author's responsibility. if (UMaterial* Material = Cast<UMaterial>(AssetData.GetAsset())) { const UMaterialEditorOnlyData* EditorOnlyData = Material->GetEditorOnlyData(); if (EditorOnlyData && EditorOnlyData->FrontMaterial.IsConnected()) { // Count all materials that require substrate enabled Report->AddWarning({FText::Format(LOCTEXT("ItemUsesSubstrateMaterialsWarning", "The Material {ShortDependencyName} uses Substrate. This will not work correctly in projects which do not have Substrate support enabled."), Args), Material}); } } } } return EVisitResult::Follow; })
```

<a id="sym-506558"></a>

## UVerifyMetaHumanPackageSource::Verify_Implementation::__anon28766c0d0102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanPackageSource.cpp, строка 171 · function

```
UE::MetaHuman::DependencyWalker::EVisitResult UVerifyMetaHumanPackageSource::Verify_Implementation::__anon28766c0d0102(const FName& SourcePackage, const FName& Dependency)
```

Лямбда AST · строки 171–242

```
168 Захват лямбды — [ToVerify, Report, &Args, &AssetRegistry]
172 Операция — using EVisitResult = UE::MetaHuman::DependencyWalker::EVisitResult;
174 Вызывает Args.Add(TEXT("SourceName"), FText::FromName(SourcePackage))
175 Вызывает Args.Add(TEXT("DependencyName"), FText::FromName(Dependency))
176 Вызывает Args.Add(TEXT("ShortDependencyName"), FText::FromString(FPaths::GetCleanFilename(Dependency.ToString())))
178 Объявляет — const EDependencyState AllowState = IsDependencyAllowed(Dependency.ToString());
179 Если (AllowState == EDependencyState::Forbidden)
181   Объявляет — UObject* SourceObject = GetMainObjectFromPackageName(SourcePackage);
182   Вызывает Report->AddError({FText::Format(LOCTEXT("DependencyOutOfTree", "The Asset {SourceName} is attempting to reference {DependencyName} which is not in the correct folder to be included in the package"), Args), SourceObject})
183   Возвращает EVisitResult::Skip
186 Если (AllowState == EDependencyState::AllowedDoNotFollow)
189   Возвращает EVisitResult::Skip
193 Объявляет — FString DependencyFilename;
194 Вызывает FPackageName::TryConvertLongPackageNameToFilename(Dependency.ToString(), DependencyFilename, FPackageName::GetAssetPackageExtension())
195 Если (!IFileManager::Get().FileExists(*DependencyFilename))
197   Вызывает Args.Add(TEXT("DependencyFileName"), FText::FromString(DependencyFilename))
198   Вызывает Report->AddError({FText::Format(LOCTEXT("DependencyOnMissingAsset", "The Asset {SourceName} is attempting to reference {DependencyName} which does not seem to be a file on disk ({DependencyFileName} is missing)."), Args), ToVerify})
202 Объявляет — TArray<FAssetData> PackagedAssets;
203 Вызывает AssetRegistry.GetAssetsByPackageName(Dependency, PackagedAssets)
204 Перебор — for (const FAssetData& AssetData : PackagedAssets)
206   Объявляет — const UClass* AssetClass = AssetData.GetClass();
207   Если (!AssetClass)
209     Переходит к следующей итерации — continue;
212   Если (AssetClass->IsChildOf<UTexture>())
214     Если (UTexture* Texture = Cast<UTexture>(AssetData.GetAsset()))
217       Если (Texture->VirtualTextureStreaming && !AssetData.GetObjectPathString().Contains(TEXT("/Common/Lookdev_UHM/Common/Textures/Placeholders/")))
220         Вызывает Report->AddWarning({FText::Format(LOCTEXT("ItemUsesVirtualTexturesWarning", "The Texture {ShortDependencyName} uses Virtual Texture Streaming. This may not work correctly in projects which do not have Virtual Texture support enabled."), Args), Texture})
224   Иначе
224     Если (AssetClass->IsChildOf<UMaterial>())
229       Если (UMaterial* Material = Cast<UMaterial>(AssetData.GetAsset()))
231         Объявляет — const UMaterialEditorOnlyData* EditorOnlyData = Material->GetEditorOnlyData();
232         Если (EditorOnlyData && EditorOnlyData->FrontMaterial.IsConnected())
235           Вызывает Report->AddWarning({FText::Format(LOCTEXT("ItemUsesSubstrateMaterialsWarning", "The Material {ShortDependencyName} uses Substrate. This will not work correctly in projects which do not have Substrate support enabled."), Args), Material})
241 Возвращает EVisitResult::Follow
```

<a id="sym-506559"></a>

## UE::MetaHuman::Private::VerifyWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanSkeletalClothing.cpp, строка 28 · function

```
void UE::MetaHuman::Private::VerifyWardrobeItem(const USkeletalMesh * SkeletalMeshAsset,UMetaHumanAssetReport * Report)
```

AST · строки 28–60

```
30 Объявляет — FString RootFolder = FPaths::GetPath(SkeletalMeshAsset->GetPathName());
32 Объявляет — TArray<FAssetData> TopLevelItems;
33 Вызывает IAssetRegistry::GetChecked().GetAssetsByPath(FName(RootFolder), TopLevelItems)
35 Объявляет — bool bWardrobeItemFound = false;
36 Объявляет — const bool bMetaHumanCharacterEditorLoaded = FModuleManager::Get().IsModuleLoaded(TEXT("MetaHumanCharacterEditor"));
38 Перебор — for (const FAssetData& Item : TopLevelItems)
40   Если (FPaths::GetBaseFilename(Item.PackageName.ToString()).StartsWith(TEXT("WI_")))
42     Записывает в bWardrobeItemFound значение true
43     Если (bMetaHumanCharacterEditorLoaded)
45       Вызывает FMetaHumanCharacterVerification::Get().VerifySkelMeshClothingWardrobeItem(Item.GetAsset(), SkeletalMeshAsset, Report)
50 Если (bWardrobeItemFound && !bMetaHumanCharacterEditorLoaded)
52   Вызывает Report->AddError({LOCTEXT("WardrobeItemPluginsNotLoaded", "Wardrobe Items can not be verified without the MetaHuman Creator plugin enabled. Open the Plugin Editor and enable the \"MetaHuman Creator\" plugin to allow verification of this asset.")})
56 Если (!bWardrobeItemFound)
58   Вызывает Report->AddWarning({LOCTEXT("MissingWardrobeItem", "The package does not contain a Wardrobe Item. Certain features will not work or will be at default values")})
```

<a id="sym-506560"></a>

## UE::MetaHuman::Private::VerifySkeletalMeshClothing

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanSkeletalClothing.cpp, строка 62 · function

```
void UE::MetaHuman::Private::VerifySkeletalMeshClothing(TNotNull<const USkeletalMesh * > InSkeletalMesh,TNotNull<UMetaHumanAssetReport * > InReport)
```

AST · строки 62–105

```
64 Объявляет — FFormatNamedArguments Args;
65 Вызывает Args.Add(TEXT("SkelMeshName"), FText::FromName(InSkeletalMesh->GetFName()))
70 Если (InSkeletalMesh->GetLODNum() < 4)
72   Вызывает InReport->AddWarning(FMetaHumanAssetReportItem{ FText::Format(LOCTEXT("SkelMeshMissingLods", "{SkelMeshName} does not have at least 4 levels of detail"), Args), InSkeletalMesh })
76 Если (const USkeleton* TargetSkeleton = InSkeletalMesh->GetSkeleton())
78   Вызывает Args.Add(TEXT("SkeletonName"), FText::FromName(TargetSkeleton->GetFName()))
79   Если (!UMetaHumanAssetManager::IsMetaHumanBodyCompatibleSkeleton(TargetSkeleton))
81     Вызывает InReport->AddError(FMetaHumanAssetReportItem{ FText::Format(LOCTEXT("SkeletonMissmatch", "The Skeleton {SkeletonName} used by {SkelMeshName} is not compatible with the MetaHuman Body Skeleton"), Args), InSkeletalMesh })
84 Иначе
86   Вызывает InReport->AddError(FMetaHumanAssetReportItem{ FText::Format(LOCTEXT("SkeletonMissing", "The SkelMesh {SkelMeshName} does not have a skeleton correctly assigned"), Args), InSkeletalMesh })
90 Если (InSkeletalMesh->GetLODNum() && InSkeletalMesh->GetMeshDescription(0)->Vertices().Num() > 100000)
92   Вызывает InReport->AddWarning({ FText::Format(LOCTEXT("SkelMeshVertexCountHigh", "{SkelMeshName} has more than 100000 vertices"), Args), InSkeletalMesh })
97 Объявляет — const UMaterialInterface* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
98 Если (Algo::AllOf(InSkeletalMesh->GetMaterials(), [DefaultMaterial](const FSkeletalMaterial& Material) { return Material.MaterialInterface == nullptr || Material.MaterialInterface == DefaultMaterial; }))
103   Вызывает InReport->AddWarning({ FText::Format(LOCTEXT("SkelMeshMissingMaterials", "{SkelMeshName} has not got any Materials assigned"), Args), InSkeletalMesh })
```

<a id="sym-506561"></a>

## UE::MetaHuman::Private::VerifySkeletalMeshClothing::__anon5418347d0102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanSkeletalClothing.cpp, строка 99 · function

```
UE::MetaHuman::Private::VerifySkeletalMeshClothing::__anon5418347d0102(const FSkeletalMaterial& Material)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [DefaultMaterial]
100 Возвращает Material.MaterialInterface == nullptr || Material.MaterialInterface == DefaultMaterial
```

<a id="sym-506562"></a>

## UE::MetaHuman::Private::VerifyStaticMeshClothing

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanSkeletalClothing.cpp, строка 107 · function

```
void UE::MetaHuman::Private::VerifyStaticMeshClothing(TNotNull<const UStaticMesh * > InStaticMesh,TNotNull<UMetaHumanAssetReport * > InReport)
```

AST · строки 107–135

```
109 Объявляет — FFormatNamedArguments Args;
110 Вызывает Args.Add(TEXT("StaticMeshName"), FText::FromName(InStaticMesh->GetFName()))
115 Если (InStaticMesh->GetNumLODs() < 4)
117   Вызывает InReport->AddWarning(FMetaHumanAssetReportItem{ FText::Format(LOCTEXT("StaticMeshMissingLods", "{StaticMeshName} does not have at least 4 levels of detail"), Args), InStaticMesh })
121 Если (InStaticMesh->GetNumLODs() && InStaticMesh->GetMeshDescription(0)->Vertices().Num() > 100000)
123   Вызывает InReport->AddWarning(FMetaHumanAssetReportItem{ FText::Format(LOCTEXT("StaticMeshVertexCountHigh", "{StaticMeshName} has more than 100000 vertices"), Args), InStaticMesh })
127 Объявляет — const UMaterialInterface* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
128 Если (Algo::AllOf(InStaticMesh->GetStaticMaterials(), [DefaultMaterial](const FStaticMaterial& Material) { return Material.MaterialInterface == nullptr || Material.MaterialInterface == DefaultMaterial; }))
133   Вызывает InReport->AddWarning(FMetaHumanAssetReportItem{ FText::Format(LOCTEXT("StaticMeshMissingMaterials", "{StaticMeshName} has not got any Materials assigned"), Args), InStaticMesh })
```

<a id="sym-506563"></a>

## UE::MetaHuman::Private::VerifyStaticMeshClothing::__anon5418347d0202

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanSkeletalClothing.cpp, строка 129 · function

```
UE::MetaHuman::Private::VerifyStaticMeshClothing::__anon5418347d0202(const FStaticMaterial& Material)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [DefaultMaterial]
130 Возвращает Material.MaterialInterface == nullptr || Material.MaterialInterface == DefaultMaterial
```

<a id="sym-506564"></a>

## UVerifyMetaHumanSkeletalClothing::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanSkeletalClothing.cpp, строка 139 · function

```
void UVerifyMetaHumanSkeletalClothing::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

AST · строки 139–166

```
141 Объявляет — using namespace UE::MetaHuman::Private;
143 Если (!ensureAsRuntimeWarning(ToVerify) || !ensureAsRuntimeWarning(Report))
145   Завершает вызов без значения
148 Объявляет — FFormatNamedArguments Args;
149 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(ToVerify->GetName()))
150 Объявляет — const USkeletalMesh* SkeletalMeshAsset = Cast<USkeletalMesh>(ToVerify);
151 Если (!SkeletalMeshAsset)
153   Завершает вызов без значения
156 Если (Options.bVerifyPackagingRules)
159   Вызывает VerifyWardrobeItem(SkeletalMeshAsset, Report)
162   Вызывает VerifyClothingCompatibleAssets(ToVerify, Report)
165 Вызывает VerifySkeletalMeshClothing(SkeletalMeshAsset, Report)
```

<a id="sym-506565"></a>

## UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanSkeletalClothing.cpp, строка 168 · function

```
void UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets(const UObject * ToVerify,UMetaHumanAssetReport * Report)
```

AST · строки 168–260

```
170 Объявляет — FFormatNamedArguments Args;
171 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(ToVerify->GetName()))
173 Объявляет — const UPackage* RootPackage = ToVerify->GetPackage();
174 Объявляет — const FName RootPackageName(RootPackage->GetFName());
176 Объявляет — TArray<FName> Seeds;
177 Вызывает Seeds.Add(RootPackageName)
178 Объявляет — const FName WardrobeItemPackage = UMetaHumanAssetManager::GetWardrobeItemPackage(RootPackageName);
179 Если (!WardrobeItemPackage.IsNone())
181   Вызывает Seeds.Add(WardrobeItemPackage)
184 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
188 Объявляет — TArray<UTexture2D*> CandidateTextures;
190 Вызывает UE::MetaHuman::DependencyWalker::WalkDependencies(Seeds, [&AssetRegistry, Report, &CandidateTextures] (const FName& /*SourcePackage*/, const FName& Dependency) -> UE::MetaHuman::DependencyWalker::EVisitResult { using EVisitResult = UE::MetaHuman::DependencyWalker::EVisitResult; // Project content only. Engine/plugin packages are not the clothing author's // responsibility (VerifyMetaHumanPackageSource handles those) and descending // would walk the whole engine dep graph. if (!FPaths::IsUnderDirectory(Dependency.ToString(), TEXT("/Game"))) { return EVisitResult::Skip; } TArray<FAssetData> PackagedAssets; AssetRegistry.GetAssetsByPackageName(Dependency, PackagedAssets); for (const FAssetData& AssetData : PackagedAssets) { const FString AssetName = AssetData.AssetName.ToString(); if (AssetName.EndsWith(TEXT("CombinedSkelMesh")) || AssetName.Contains(TEXT("bodyShape"))) { // Body-resize meshes used by outfit assets, not the clothing itself. continue; } UObject* Asset = AssetData.GetSoftObjectPath().TryLoad(); if (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(Asset)) { UE::MetaHuman::Private::VerifySkeletalMeshClothing(SkelMesh, Report); } else if (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Asset)) { UE::MetaHuman::Private::VerifyStaticMeshClothing(StaticMesh, Report); } else if (UTexture2D* Texture = Cast<UTexture2D>(Asset)) { CandidateTextures.Add(Texture); } } return EVisitResult::Follow; })
236 Если (!CandidateTextures.IsEmpty())
238   Объявляет — TArray<UTexture*> TexturesAwaitingCompile;
239   Вызывает TexturesAwaitingCompile.Reserve(CandidateTextures.Num())
240   Перебор — for (UTexture2D* Texture : CandidateTextures)
242     Вызывает TexturesAwaitingCompile.Add(Texture)
244   Вызывает FTextureCompilingManager::Get().FinishCompilation(TexturesAwaitingCompile)
247 Перебор — for (const UTexture2D* Texture : CandidateTextures)
249   Объявляет — static constexpr int32 MaxDim = 4096;
250   Вызывает Args.Add(TEXT("TextureName"), FText::FromName(Texture->GetFName()))
252   Если (Texture->GetSizeX() > MaxDim || Texture->GetSizeY() > MaxDim)
254     Вызывает Args.Add(TEXT("MaxDim"), MaxDim)
255     Вызывает Args.Add(TEXT("SizeX"), Texture->GetSizeX())
256     Вызывает Args.Add(TEXT("SizeY"), Texture->GetSizeY())
257     Вызывает Report->AddWarning({FText::Format(LOCTEXT("TextureSizeHigh", "{TextureName} has a dimension greater than {MaxDim} ({SizeX} x {SizeY}). This may result in very large file sizes and poor performance"), Args), Texture})
```

<a id="sym-506566"></a>

## UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets::__anon5418347d0302

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyMetaHumanSkeletalClothing.cpp, строка 193 · function

```
UE::MetaHuman::DependencyWalker::EVisitResult UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets::__anon5418347d0302(const FName& , const FName& Dependency)
```

Лямбда AST · строки 193–231

```
191 Захват лямбды — [&AssetRegistry, Report, &CandidateTextures]
194 Операция — using EVisitResult = UE::MetaHuman::DependencyWalker::EVisitResult;
199 Если (!FPaths::IsUnderDirectory(Dependency.ToString(), TEXT("/Game")))
201   Возвращает EVisitResult::Skip
204 Объявляет — TArray<FAssetData> PackagedAssets;
205 Вызывает AssetRegistry.GetAssetsByPackageName(Dependency, PackagedAssets)
206 Перебор — for (const FAssetData& AssetData : PackagedAssets)
208   Объявляет — const FString AssetName = AssetData.AssetName.ToString();
209   Если (AssetName.EndsWith(TEXT("CombinedSkelMesh")) || AssetName.Contains(TEXT("bodyShape")))
212     Переходит к следующей итерации — continue;
215   Объявляет — UObject* Asset = AssetData.GetSoftObjectPath().TryLoad();
216   Если (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(Asset))
218     Вызывает UE::MetaHuman::Private::VerifySkeletalMeshClothing(SkelMesh, Report)
220   Иначе
220     Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Asset))
222       Вызывает UE::MetaHuman::Private::VerifyStaticMeshClothing(StaticMesh, Report)
224     Иначе
224       Если (UTexture2D* Texture = Cast<UTexture2D>(Asset))
226         Вызывает CandidateTextures.Add(Texture)
230 Возвращает EVisitResult::Follow
```

<a id="sym-506567"></a>

## UVerifyObjectValid::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Private/Verification/VerifyObjectValid.cpp, строка 14 · function

```
void UVerifyObjectValid::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

AST · строки 14–60

```
16 Если (!ensureAsRuntimeWarning(ToVerify) || !ensureAsRuntimeWarning(Report))
18   Завершает вызов без значения
21 Объявляет — FFormatNamedArguments Args;
22 Вызывает Args.Add(TEXT("AssetName"), FText::FromString(ToVerify->GetName()))
23 Объявляет — FMetaHumanAssetReportItem Item;
24 Записывает в Item.ProjectItem значение ToVerify
25 Если (!ToVerify->IsAsset())
27   Записывает в Item.Message значение FText::Format(LOCTEXT("ObjectNotAnAsset", "The UObject {AssetName} is not an asset"), Args)
28   Вызывает Report->AddError(Item)
30 Иначе
32   Записывает в Item.Message значение FText::Format(LOCTEXT("ObjectIsAnAsset", "Verifying the asset {AssetName}"), Args)
33   Вызывает Report->AddVerbose(Item)
36 Объявляет — FDataValidationContext Context(false, EDataValidationUsecase::Script, {});
37 Если (ToVerify->IsDataValid(Context) == EDataValidationResult::Invalid)
39   Записывает в Item.Message значение FText::Format(LOCTEXT("ObjectFailedDataValidation", "{AssetName} has failed UE Data Validation"), Args)
40   Вызывает Report->AddError(Item)
43 Перебор — for (const FDataValidationContext::FIssue& Issue : Context.GetIssues())
45   Вызывает Args.Add(TEXT("InnerMessage"), Issue.Message)
46   Записывает в Item.Message значение FText::Format(LOCTEXT("WrappedUeDataValidationMessage", "{AssetName} Data Validation: {InnerMessage}"), Args)
47   Если (Issue.Severity == EMessageSeverity::Error)
49     Вызывает Report->AddError(Item)
51   Если (Issue.Severity == EMessageSeverity::Warning || Issue.Severity == EMessageSeverity::PerformanceWarning)
53     Вызывает Report->AddWarning(Item)
55   Если (Issue.Severity == EMessageSeverity::Info)
57     Вызывает Report->AddInfo(Item)
```

<a id="sym-506568"></a>

## UE::MetaHuman::FTargetSolveParameters::FTargetSolveParameters

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 31 · prototype

```
UE::MetaHuman::FTargetSolveParameters::FTargetSolveParameters()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506569"></a>

## UE::MetaHuman::FAutorigResponse::FAutorigResponse

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 56 · function

```
UE::MetaHuman::FAutorigResponse::FAutorigResponse(const TArray<uint8> & Content)
```

AST · строки 56–60

```
57 Инициализирует — : Payload(Content)
59 Записывает в bValid значение ReadDna()
```

<a id="sym-506570"></a>

## UE::MetaHuman::FAutorigResponse::IsValid

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 62 · function

```
bool UE::MetaHuman::FAutorigResponse::IsValid() const
```

AST · строки 62–65

```
64 Возвращает bValid
```

<a id="sym-506571"></a>

## UE::MetaHuman::FAutorigResponse::ReadDna

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 74 · prototype

```
UE_API bool UE::MetaHuman::FAutorigResponse::ReadDna()
```

[Разбор связанной реализации](symbols-0506.md#sym-505795)

<a id="sym-506572"></a>

## UE::MetaHuman::FAutoRigServiceRequest::FAutoRigServiceRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 90 · prototype

```
UE::MetaHuman::FAutoRigServiceRequest::FAutoRigServiceRequest()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506573"></a>

## UE::MetaHuman::FAutoRigServiceRequest::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 92 · prototype

```
UE::MetaHuman::FAutoRigServiceRequest::DECLARE_DELEGATE_OneParam(FAutorigRequestCompleteDelegate,const FAutorigResponse & Response)
```

Явное объявление · строки 92–92

```
Объявляет одноадресный делегат. Аргументы объявления — (FAutorigRequestCompleteDelegate,const FAutorigResponse & Response). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506574"></a>

## UE::MetaHuman::FAutoRigServiceRequest::CreateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 96 · prototype

```
UE_API TSharedRef<FAutoRigServiceRequest> UE::MetaHuman::FAutoRigServiceRequest::CreateRequest(const FTargetSolveParameters & InSolveParams)
```

[Разбор связанной реализации](symbols-0506.md#sym-505792)

Комментарий исходника

```
create a new autorig service request for a mesh
```

<a id="sym-506575"></a>

## UE::MetaHuman::FAutoRigServiceRequest::RequestSolveAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 98 · prototype

```
UE_API void UE::MetaHuman::FAutoRigServiceRequest::RequestSolveAsync()
```

[Разбор связанной реализации](symbols-0506.md#sym-505790)

Комментарий исходника

```
execute the solve request asynchronously
```

<a id="sym-506576"></a>

## UE::MetaHuman::FAutoRigServiceRequest::DoBuildRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 101 · prototype

```
UE_API bool UE::MetaHuman::FAutoRigServiceRequest::DoBuildRequest(TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505793)

<a id="sym-506577"></a>

## UE::MetaHuman::FAutoRigServiceRequest::OnRequestCompleted

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanARServiceRequest.h, строка 102 · prototype

```
UE_API void UE::MetaHuman::FAutoRigServiceRequest::OnRequestCompleted(const TArray<uint8> & Content,FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505794)

<a id="sym-506578"></a>

## UE::MetaHuman::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 38 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_OneParam(FMetaHumanServiceRequestFailedDelegate,EMetaHumanServiceRequestResult RequestResult)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanServiceRequestFailedDelegate,EMetaHumanServiceRequestResult RequestResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506579"></a>

## UE::MetaHuman::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 40 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_OneParam(FMetaHumanServiceRequestProgressDelegate,float Percentage)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanServiceRequestProgressDelegate,float Percentage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506580"></a>

## UE::MetaHuman::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 42 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_OneParam(FMetaHumanServiceRequestFinishedDelegate,const TArray<uint8> & ServiceResponse)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanServiceRequestFinishedDelegate,const TArray<uint8> & ServiceResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506581"></a>

## UE::MetaHuman::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 44 · prototype

```
UE::MetaHuman::DECLARE_DELEGATE_OneParam(FMetaHumanServiceUserEulaAcceptedCheck,bool Accepted)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FMetaHumanServiceUserEulaAcceptedCheck,bool Accepted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506582"></a>

## UE::MetaHuman::FRequestContextBase::FRequestContextBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 52 · prototype

```
UE::MetaHuman::FRequestContextBase::FRequestContextBase()
```

[Разбор связанной реализации](symbols-0506.md#sym-505866)

<a id="sym-506583"></a>

## UE::MetaHuman::FRequestContextBase::~FRequestContextBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 53 · prototype

```
UE::MetaHuman::FRequestContextBase::~FRequestContextBase()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506584"></a>

## UE::MetaHuman::FRequestContextBase::FRequestContextBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 55 · prototype

```
UE::MetaHuman::FRequestContextBase::FRequestContextBase(TSharedRef<FMetaHumanServiceRequestBase> Owner)
```

[Разбор связанной реализации](symbols-0506.md#sym-505867)

<a id="sym-506585"></a>

## UE::MetaHuman::ServiceAuthentication::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 65 · prototype

```
UE::MetaHuman::ServiceAuthentication::DECLARE_DELEGATE_OneParam(FOnLoginCompleteDelegate,FString)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLoginCompleteDelegate,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506586"></a>

## UE::MetaHuman::ServiceAuthentication::DECLARE_DELEGATE_ThreeParams

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 72 · prototype

```
UE::MetaHuman::ServiceAuthentication::DECLARE_DELEGATE_ThreeParams(FOnCheckHasLoggedInUserCompleteDelegate,bool,FString,FString)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCheckHasLoggedInUserCompleteDelegate,bool,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-506587"></a>

## UE::MetaHuman::ServiceAuthentication::DECLARE_DELEGATE

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 73 · prototype

```
UE::MetaHuman::ServiceAuthentication::DECLARE_DELEGATE(FOnLoginFailedDelegate)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLoginFailedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-506588"></a>

## UE::MetaHuman::ServiceAuthentication::DECLARE_DELEGATE

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 74 · prototype

```
UE::MetaHuman::ServiceAuthentication::DECLARE_DELEGATE(FOnLogoutCompleteDelegate)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLogoutCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-506589"></a>

## UE::MetaHuman::ServiceAuthentication::InitialiseAuthEnvironment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 77 · prototype

```
void UE::MetaHuman::ServiceAuthentication::InitialiseAuthEnvironment(TSharedPtr<TArray<uint8>> EnvData)
```

[Разбор связанной реализации](symbols-0506.md#sym-505870)

Комментарий исходника

```
initialise auth services environment and (if needed) extra data
```

<a id="sym-506590"></a>

## UE::MetaHuman::ServiceAuthentication::ShutdownAuthEnvironment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 79 · prototype

```
void UE::MetaHuman::ServiceAuthentication::ShutdownAuthEnvironment()
```

[Разбор связанной реализации](symbols-0506.md#sym-505871)

Комментарий исходника

```
shut down the auth environment cleanly (can only be called *once*)
```

<a id="sym-506591"></a>

## UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 81 · prototype

```
void UE::MetaHuman::ServiceAuthentication::CheckHasLoggedInUserAsync(FOnCheckHasLoggedInUserCompleteDelegate && OnCheckHasLoggedInUserCompleteDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505872)

Комментарий исходника

```
checks if a user is logged in
```

<a id="sym-506592"></a>

## UE::MetaHuman::ServiceAuthentication::LoginToAuthEnvironment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 83 · prototype

```
void UE::MetaHuman::ServiceAuthentication::LoginToAuthEnvironment(FOnLoginCompleteDelegate && OnLoginCompleteDelegate,FOnLoginFailedDelegate && OnLoginFailedDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505878)

Комментарий исходника

```
log in to the active service auth environment - this function is intended for test purposes
```

<a id="sym-506593"></a>

## UE::MetaHuman::ServiceAuthentication::LogoutFromAuthEnvironment

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 85 · prototype

```
void UE::MetaHuman::ServiceAuthentication::LogoutFromAuthEnvironment(FOnLogoutCompleteDelegate && OnLogoutCompleteDelegate)
```

[Разбор связанной реализации](symbols-0506.md#sym-505876)

Комментарий исходника

```
log out of the active service auth environment - this function is intended for test purposes
```

<a id="sym-506594"></a>

## UE::MetaHuman::ServiceAuthentication::TickAuthClient

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 87 · prototype

```
void UE::MetaHuman::ServiceAuthentication::TickAuthClient()
```

[Разбор связанной реализации](symbols-0506.md#sym-505882)

Комментарий исходника

```
tick the authentication client to ensure the login callbacks are triggered. This is only needed for blocking calls that require waiting on cloud requests
```

<a id="sym-506595"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::~FMetaHumanServiceRequestBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 103 · prototype

```
UE::MetaHuman::FMetaHumanServiceRequestBase::~FMetaHumanServiceRequestBase()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506596"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::FMetaHumanServiceRequestBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 110 · prototype

```
UE::MetaHuman::FMetaHumanServiceRequestBase::FMetaHumanServiceRequestBase()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506597"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::DoBuildRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 115 · prototype

```
bool UE::MetaHuman::FMetaHumanServiceRequestBase::DoBuildRequest(TSharedRef<IHttpRequest> Request,FRequestContextBasePtr MaybeContext)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-506598"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::OnRequestCompleted

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 118 · prototype

```
void UE::MetaHuman::FMetaHumanServiceRequestBase::OnRequestCompleted(const TArray<uint8> & Response,FRequestContextBasePtr MaybeContext)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-506599"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 120 · prototype

```
UE_API TSharedPtr<IHttpRequest> UE::MetaHuman::FMetaHumanServiceRequestBase::CreateRequest(FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505888)

Комментарий исходника

```
create a request, but don't start executing it
```

<a id="sym-506600"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::ExecuteRequestAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 122 · prototype

```
UE_API void UE::MetaHuman::FMetaHumanServiceRequestBase::ExecuteRequestAsync(FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505887)

Комментарий исходника

```
Create and execute a request directly
```

<a id="sym-506601"></a>

## UE::MetaHuman::FMetaHumanServiceRequestBase::OnRequestFailed

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanServiceRequest.h, строка 125 · function

```
void UE::MetaHuman::FMetaHumanServiceRequestBase::OnRequestFailed(EMetaHumanServiceRequestResult Result,FRequestContextBasePtr MaybeContext)
```

AST · строки 125–129

```
127 Операция — (void)MaybeContext
128 Вызывает OnMetaHumanServiceRequestFailedDelegate.ExecuteIfBound(Result)
```

<a id="sym-506602"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanTDSUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-506603"></a>

## UE::MetaHuman::TDSUtils::AcquireAccount

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 32 · prototype

```
UE_API TFuture<FTdsAcquireAccountResult> UE::MetaHuman::TDSUtils::AcquireAccount(const FString & InTemplateHost,const FString & InTemplateName)
```

[Разбор связанной реализации](symbols-0506.md#sym-505908)

<a id="sym-506604"></a>

## UE::MetaHuman::TDSUtils::GetExchangeCode

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 35 · prototype

```
UE_API TFuture<FTdsGetExchangeCodeResult> UE::MetaHuman::TDSUtils::GetExchangeCode(const FString & InTemplateHost,const FString & InAccountId,const FString & InClientId)
```

[Разбор связанной реализации](symbols-0506.md#sym-505910)

<a id="sym-506605"></a>

## UE::MetaHuman::TDSUtils::ReleaseAccount

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 38 · prototype

```
UE_API TFuture<FTdsReleaseAccountResult> UE::MetaHuman::TDSUtils::ReleaseAccount(const FString & InTemplateHost,const FString & InAccountId)
```

[Разбор связанной реализации](symbols-0506.md#sym-505912)

<a id="sym-506606"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FExchangeCodeHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 50 · prototype

```
UE_API UE::MetaHuman::TDSUtils::FExchangeCodeHandler::FExchangeCodeHandler(const FString & InTemplateHost,const FString & InTemplateName,const FString & InClientId)
```

[Разбор связанной реализации](symbols-0506.md#sym-505919)

<a id="sym-506607"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::~FExchangeCodeHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 51 · prototype

```
UE_API UE::MetaHuman::TDSUtils::FExchangeCodeHandler::~FExchangeCodeHandler()
```

[Разбор связанной реализации](symbols-0506.md#sym-505920)

<a id="sym-506608"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::Acquire

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 57 · prototype

```
UE_API void UE::MetaHuman::TDSUtils::FExchangeCodeHandler::Acquire()
```

[Разбор связанной реализации](symbols-0506.md#sym-505921)

Комментарий исходника

```
Locks in the first available TDS account to use for authentication. Next, it will obtain
exchange code and store it, so exchange code authentication after that point should be possible.
```

<a id="sym-506609"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::HasExchangeCode

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 62 · prototype

```
UE_API bool UE::MetaHuman::TDSUtils::FExchangeCodeHandler::HasExchangeCode() const
```

[Разбор связанной реализации](symbols-0506.md#sym-505923)

Комментарий исходника

```
Returns true if exchange code was set successfully, otherwise false.
```

<a id="sym-506610"></a>

## UE::MetaHuman::TDSUtils::FExchangeCodeHandler::Release

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 67 · prototype

```
UE_API void UE::MetaHuman::TDSUtils::FExchangeCodeHandler::Release()
```

[Разбор связанной реализации](symbols-0506.md#sym-505922)

Комментарий исходника

```
Returns the acquired TDS account back to the pool and clears the exchange code.
```

<a id="sym-506611"></a>

## UE::MetaHuman::TDSUtils::FScopedExchangeCodeHandler::FScopedExchangeCodeHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 80 · prototype

```
UE_API UE::MetaHuman::TDSUtils::FScopedExchangeCodeHandler::FScopedExchangeCodeHandler(const FString & InTemplateHost,const FString & InTemplateName,const FString & InClientId)
```

[Разбор связанной реализации](symbols-0506.md#sym-505896)

<a id="sym-506612"></a>

## UE::MetaHuman::TDSUtils::FScopedExchangeCodeHandler::~FScopedExchangeCodeHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 81 · prototype

```
UE_API UE::MetaHuman::TDSUtils::FScopedExchangeCodeHandler::~FScopedExchangeCodeHandler()
```

[Разбор связанной реализации](symbols-0506.md#sym-505897)

<a id="sym-506613"></a>

## UMetaHumanTDSUtils::AcquireTdsAccount

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 103 · prototype

```
FString UMetaHumanTDSUtils::AcquireTdsAccount(const FString & InTemplateHost,const FString & InTemplateName,const FString & InClientId=FString (TEXT ("")))
```

[Разбор связанной реализации](symbols-0506.md#sym-505924)

Комментарий исходника

```
Acquires a TDS account and sets the exchange code to be used for authentication.

@param InTemplateHost	Address of the TDS service
@param InTemplateName	Template name of the TDS account
@param InClientId	Service application ID to target. Set to empty to use the default
@return	Accound ID of acquired TDS account.
```

<a id="sym-506614"></a>

## UMetaHumanTDSUtils::ReleaseTdsAccount

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTDSUtils.h, строка 113 · prototype

```
bool UMetaHumanTDSUtils::ReleaseTdsAccount(const FString & InTemplateHost,const FString & InAccountId)
```

[Разбор связанной реализации](symbols-0506.md#sym-505925)

Комментарий исходника

```
Releases the account back to the pool.

@param InTemplateHost	Address of the TDS service
@param InAccountId	Account ID to release
@return True if account was released, false otherwise
```

<a id="sym-506615"></a>

## UE::MetaHuman::THighFrequencyData::THighFrequencyData

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 21 · function

```
UE::MetaHuman::THighFrequencyData::THighFrequencyData()
```

Передаёт управление FMemory::Memset с аргументами HighFrequencyDataArray, 0. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FMemory::Memset(HighFrequencyDataArray, 0)
```

<a id="sym-506616"></a>

## UE::MetaHuman::THighFrequencyData::operator []

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 25 · function

```
TConstArrayView<uint8> UE::MetaHuman::THighFrequencyData::operator [](EnumType Type) const
```

AST · строки 25–29

```
27 Объявляет — const TArray<uint8>& Data = HighFrequencyDataArray[static_cast<size_t>(Type)];
28 Возвращает MakeConstArrayView<uint8>(Data.GetData(), Data.Num())
```

<a id="sym-506617"></a>

## UE::MetaHuman::THighFrequencyData::GetMutable

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 30 · function

```
TArray<uint8> & UE::MetaHuman::THighFrequencyData::GetMutable(EnumType Type)
```

Границы Ctags · строки 30–33

```
32 Возвращает HighFrequencyDataArray[static_cast<size_t>(Type)]
```

<a id="sym-506618"></a>

## UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::CreateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 73 · prototype

```
UE_API TSharedRef<FFaceTextureSynthesisServiceRequest> UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::CreateRequest(const FFaceTextureRequestCreateParams & Params)
```

Комментарий исходника

```
create a request instance that can live for long enough
```

<a id="sym-506619"></a>

## UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::CreateRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 75 · prototype

```
UE_API TSharedRef<FBodyTextureSynthesisServiceRequest> UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::CreateRequest(const FBodyTextureRequestCreateParams & Params)
```

Комментарий исходника

```
create a request instance that can live for long enough
```

<a id="sym-506620"></a>

## UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::FTextureSynthesisServiceRequestBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 77 · prototype

```
UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::FTextureSynthesisServiceRequestBase()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506621"></a>

## UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::CheckCanRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 81 · prototype

```
UE_API bool UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::CheckCanRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-506622"></a>

## UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::DoBuildRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 83 · prototype

```
UE_API bool UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::DoBuildRequest(TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-506623"></a>

## UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::DoBuildRequestImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 84 · prototype

```
bool UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::DoBuildRequestImpl(FString & InOutRequestUrl,TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-506624"></a>

## UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::OnRequestFailed

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 85 · prototype

```
UE_API void UE::MetaHuman::detail::FTextureSynthesisServiceRequestBase::OnRequestFailed(EMetaHumanServiceRequestResult Result,FRequestContextBasePtr MaybeContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-506625"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::FFaceTextureSynthesisServiceRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 96 · prototype

```
UE::MetaHuman::FFaceTextureSynthesisServiceRequest::FFaceTextureSynthesisServiceRequest()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506626"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 99 · prototype

```
UE::MetaHuman::FFaceTextureSynthesisServiceRequest::DECLARE_DELEGATE_OneParam(FFaceTextureSynthesisRequestCompleteDelegate,TSharedPtr<FFaceHighFrequencyData> FaceHighFrequencyData)
```

Явное объявление · строки 99–99

```
Объявляет одноадресный делегат. Аргументы объявления — (FFaceTextureSynthesisRequestCompleteDelegate,TSharedPtr<FFaceHighFrequencyData> FaceHighFrequencyData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506627"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 104 · prototype

```
UE_API void UE::MetaHuman::FFaceTextureSynthesisServiceRequest::RequestTexturesAsync(TConstArrayView<FFaceTextureRequestParams> TexturesToRequestParams)
```

[Разбор связанной реализации](symbols-0506.md#sym-505948)

Комментарий исходника

```
Issue requests for the given list of texture types
NOTE that only ONE success OR ONE failure callback will be invoked
```

<a id="sym-506628"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::OnRequestCompleted

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 107 · prototype

```
UE_API void UE::MetaHuman::FFaceTextureSynthesisServiceRequest::OnRequestCompleted(const TArray<uint8> & Response,FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505953)

<a id="sym-506629"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::DoBuildRequestImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 108 · prototype

```
UE_API bool UE::MetaHuman::FFaceTextureSynthesisServiceRequest::DoBuildRequestImpl(FString & InOutRequestUrl,TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505952)

<a id="sym-506630"></a>

## UE::MetaHuman::FFaceTextureSynthesisServiceRequest::UpdateHighFrequencyFaceTextureCacheAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 110 · prototype

```
UE_API void UE::MetaHuman::FFaceTextureSynthesisServiceRequest::UpdateHighFrequencyFaceTextureCacheAsync(FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505947)

<a id="sym-506631"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::FBodyTextureSynthesisServiceRequest

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 120 · prototype

```
UE::MetaHuman::FBodyTextureSynthesisServiceRequest::FBodyTextureSynthesisServiceRequest()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506632"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 123 · prototype

```
UE::MetaHuman::FBodyTextureSynthesisServiceRequest::DECLARE_DELEGATE_OneParam(FBodyTextureSynthesisRequestCompleteDelegate,TSharedPtr<FBodyHighFrequencyData> BodyHighFrequencyData)
```

Явное объявление · строки 123–123

```
Объявляет одноадресный делегат. Аргументы объявления — (FBodyTextureSynthesisRequestCompleteDelegate,TSharedPtr<FBodyHighFrequencyData> BodyHighFrequencyData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506633"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 128 · prototype

```
UE_API void UE::MetaHuman::FBodyTextureSynthesisServiceRequest::RequestTexturesAsync(TConstArrayView<FBodyTextureRequestParams> TexturesToRequestParams)
```

[Разбор связанной реализации](symbols-0506.md#sym-505954)

Комментарий исходника

```
Issue requests for the given list of texture types
NOTE that only ONE success OR ONE failure callback will be invoked
```

<a id="sym-506634"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::OnRequestCompleted

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 131 · prototype

```
UE_API void UE::MetaHuman::FBodyTextureSynthesisServiceRequest::OnRequestCompleted(const TArray<uint8> & Response,FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505960)

<a id="sym-506635"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::DoBuildRequestImpl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 132 · prototype

```
UE_API bool UE::MetaHuman::FBodyTextureSynthesisServiceRequest::DoBuildRequestImpl(FString & InOutRequestUrl,TSharedRef<IHttpRequest> HttpRequest,FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505958)

<a id="sym-506636"></a>

## UE::MetaHuman::FBodyTextureSynthesisServiceRequest::UpdateHighFrequencyBodyTextureCacheAsync

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Cloud/MetaHumanTextureSynthesisServiceRequest.h, строка 134 · prototype

```
UE_API void UE::MetaHuman::FBodyTextureSynthesisServiceRequest::UpdateHighFrequencyBodyTextureCacheAsync(FRequestContextBasePtr Context)
```

[Разбор связанной реализации](symbols-0506.md#sym-505959)

<a id="sym-506637"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandler::Enqueue

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanAssetUpdateHandler.h, строка 26 · prototype

```
UE_API TFuture<bool> UE::MetaHuman::FMetaHumanAssetUpdateHandler::Enqueue(const FMetaHumanImportDescription & ImportDescription)
```

[Разбор связанной реализации](symbols-0506.md#sym-505974)

Комментарий исходника

```
Enqueues an import operation to occur on the main game thread during the correct tick phase
@param ImportDescription The parameters for the import operation
@param Report The Asset Report to use for this operation. Lifetime must be handled by the caller
```

<a id="sym-506638"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandler::Shutdown

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanAssetUpdateHandler.h, строка 31 · prototype

```
UE_API void UE::MetaHuman::FMetaHumanAssetUpdateHandler::Shutdown()
```

[Разбор связанной реализации](symbols-0506.md#sym-505975)

Комментарий исходника

```
Shuts down the queue cancelling any in-flight requests
```

<a id="sym-506639"></a>

## UE::MetaHuman::FMetaHumanAssetUpdateHandler::FMetaHumanAssetUpdateHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanAssetUpdateHandler.h, строка 34 · prototype

```
UE::MetaHuman::FMetaHumanAssetUpdateHandler::FMetaHumanAssetUpdateHandler()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506640"></a>

## UE::MetaHuman::IMetaHumanImportAutomationHandler::~IMetaHumanImportAutomationHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 30 · prototype

```
UE::MetaHuman::IMetaHumanImportAutomationHandler::~IMetaHumanImportAutomationHandler()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506641"></a>

## UE::MetaHuman::IMetaHumanImportAutomationHandler::ShouldContinueWithBreakingMetaHumans

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 38 · prototype

```
bool UE::MetaHuman::IMetaHumanImportAutomationHandler::ShouldContinueWithBreakingMetaHumans(const TArray<FString> & IncompatibleMetaHumans,const TArray<FString> & UpdatedFiles)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-506642"></a>

## UE::MetaHuman::IMetaHumanBulkImportHandler::~IMetaHumanBulkImportHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 48 · prototype

```
UE::MetaHuman::IMetaHumanBulkImportHandler::~IMetaHumanBulkImportHandler()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506643"></a>

## UE::MetaHuman::IMetaHumanBulkImportHandler::DoBulkImport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 55 · prototype

```
void UE::MetaHuman::IMetaHumanBulkImportHandler::DoBulkImport(const TArray<FString> & MetaHumanIds)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-506644"></a>

## UE::MetaHuman::FFileSource::FFileSource

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 107 · prototype

```
UE::MetaHuman::FFileSource::FFileSource(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0506.md#sym-505976)

Комментарий исходника

```
Constructs a FileSource that is a local folder on disk
@param FilePath The file path to use to resolve relative paths to source files
```

<a id="sym-506645"></a>

## UE::MetaHuman::FFileSource::FFileSource

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 113 · prototype

```
UE::MetaHuman::FFileSource::FFileSource(const TSharedPtr<FZipArchiveReader> & Archive,const FString & FilePath=TEXT (""))
```

[Разбор связанной реализации](symbols-0506.md#sym-505977)

Комментарий исходника

```
Constructs a FileSource that is a zip file
@param Archive The zip archive containing files
```

<a id="sym-506646"></a>

## UE::MetaHuman::FFileSource::CopySingleFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 120 · prototype

```
ECopyResult UE::MetaHuman::FFileSource::CopySingleFile(const FString & SourceFilePath,const FString & DestinationFilePath) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505978)

Комментарий исходника

```
@param SourceFilePath The relative path to the source file
@param DestinationFilePath The absolute path to copy the source file to
@return The status of the copy operation
```

<a id="sym-506647"></a>

## UE::MetaHuman::FFileSource::ReadJson

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 127 · prototype

```
TSharedPtr<FJsonObject> UE::MetaHuman::FFileSource::ReadJson(const FString & SourceFilePath) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505979)

Комментарий исходника

```
@param SourceFilePath The relative path to the JSON file
@return The JsonObject if loaded correctly, nullptr otherwise
```

<a id="sym-506648"></a>

## UE::MetaHuman::FMetaHumanImport::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 155 · prototype

```
UE::MetaHuman::FMetaHumanImport::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnImportStarted,const FSourceMetaHuman & InSourceMetaHuman)
```

Явное объявление · строки 155–155

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnImportStarted,const FSourceMetaHuman & InSourceMetaHuman). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-506649"></a>

## UE::MetaHuman::FMetaHumanImport::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 159 · prototype

```
UE::MetaHuman::FMetaHumanImport::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnShouldImportAssetOrFile,const FSourceMetaHuman & InSourceMetaHuman,const FString & InDestPath,bool bInIsFile)
```

Явное объявление · строки 159–159

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldImportAssetOrFile,const FSourceMetaHuman & InSourceMetaHuman,const FString & InDestPath,bool bInIsFile). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-506650"></a>

## UE::MetaHuman::FMetaHumanImport::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 163 · prototype

```
UE::MetaHuman::FMetaHumanImport::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnImportEnded,const FSourceMetaHuman & InSourceMetaHuman,const FInstalledMetaHuman & InTargetMetaHuman)
```

Явное объявление · строки 163–163

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnImportEnded,const FSourceMetaHuman & InSourceMetaHuman,const FInstalledMetaHuman & InTargetMetaHuman). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-506651"></a>

## UE::MetaHuman::FMetaHumanImport::ImportMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 173 · prototype

```
UE_API TOptional<UObject * > UE::MetaHuman::FMetaHumanImport::ImportMetaHuman(const FMetaHumanImportDescription & ImportDescription) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505998)

Комментарий исходника

```
This method imports a MetaHuman into a project, handling asset unloading and re-loading and warning the
user of any asset-version mismatches for assets shared by multiple MetaHumans in the project.

@param ImportDescription the parameters for the import
@return The main asset for the imported item
```

<a id="sym-506652"></a>

## UE::MetaHuman::FMetaHumanImport::ImportAssetGroup

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 182 · prototype

```
UE_API TOptional<UObject * > UE::MetaHuman::FMetaHumanImport::ImportAssetGroup(const FAssetGroupImportDescription ImportDescription) const
```

[Разбор связанной реализации](symbols-0506.md#sym-505999)

Комментарий исходника

```
This method imports an AssetGroup into a project, handling asset unloading and re-loading.

@param ImportDescription the parameters for the import
@return The main asset for the imported item
```

<a id="sym-506653"></a>

## UE::MetaHuman::FMetaHumanImport::SetAutomationHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 188 · prototype

```
UE_API void UE::MetaHuman::FMetaHumanImport::SetAutomationHandler(IMetaHumanImportAutomationHandler * Handler)
```

[Разбор связанной реализации](symbols-0506.md#sym-505996)

Комментарий исходника

```
@param Handler the automation handler to be used for subsequent calls to ImportMetaHuman
```

<a id="sym-506654"></a>

## UE::MetaHuman::FMetaHumanImport::SetBulkImportHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 195 · prototype

```
UE_API void UE::MetaHuman::FMetaHumanImport::SetBulkImportHandler(IMetaHumanBulkImportHandler * Handler)
```

[Разбор связанной реализации](symbols-0506.md#sym-505997)

Комментарий исходника

```
@param Handler bulk import handler to be used if a version conflict requiring the bulk import of multiple
MetaHumans is required.
```

<a id="sym-506655"></a>

## UE::MetaHuman::FMetaHumanImport::Get

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 201 · prototype

```
UE_API TSharedPtr<FMetaHumanImport> UE::MetaHuman::FMetaHumanImport::Get()
```

[Разбор связанной реализации](symbols-0506.md#sym-505995)

Комментарий исходника

```
@return Get the singleton instance of this class
```

<a id="sym-506656"></a>

## UE::MetaHuman::FMetaHumanImport::FMetaHumanImport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Import/MetaHumanImport.h, строка 204 · prototype

```
UE::MetaHuman::FMetaHumanImport::FMetaHumanImport()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506657"></a>

## UMetaHumanAssetReport::SetSubject

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 51 · prototype

```
UE_API void UMetaHumanAssetReport::SetSubject(const FString & InSubject)
```

[Разбор связанной реализации](symbols-0507.md#sym-506047)

Комментарий исходника

```
Set the subject for the report, typically the name of the asset being tested or imported

@param InSubject The Name to appear in the title of the report
```

<a id="sym-506658"></a>

## UMetaHumanAssetReport::AddVerbose

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 60 · prototype

```
UE_API void UMetaHumanAssetReport::AddVerbose(const FMetaHumanAssetReportItem & Message)
```

[Разбор связанной реализации](symbols-0507.md#sym-506048)

Комментарий исходника

```
Adds a user-facing message to appear in the report. This will not flag the report as containing warnings or as
having failed and will be discarded if SetVerbose is not called with a value of true

@param Message The localized informational message
```

<a id="sym-506659"></a>

## UMetaHumanAssetReport::AddInfo

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 69 · prototype

```
UE_API void UMetaHumanAssetReport::AddInfo(const FMetaHumanAssetReportItem & Message)
```

[Разбор связанной реализации](symbols-0507.md#sym-506049)

Комментарий исходника

```
Adds a user-facing message to appear in the report. This will not flag the report as containing warnings or as
having failed.

@param Message The localized informational message
```

<a id="sym-506660"></a>

## UMetaHumanAssetReport::AddWarning

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 78 · prototype

```
UE_API void UMetaHumanAssetReport::AddWarning(const FMetaHumanAssetReportItem & Message)
```

[Разбор связанной реализации](symbols-0507.md#sym-506050)

Комментарий исходника

```
Adds a user-facing message to appear in the report. This will flag the report as containing warnings but will
not flag it as having failed.

@param Message The localized warning message
```

<a id="sym-506661"></a>

## UMetaHumanAssetReport::AddError

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 87 · prototype

```
UE_API void UMetaHumanAssetReport::AddError(const FMetaHumanAssetReportItem & Message)
```

[Разбор связанной реализации](symbols-0507.md#sym-506051)

Комментарий исходника

```
Adds a user-facing message to appear in the report. This will flag the report as containing warnings and as
having failed.

@param Message The localized error message
```

<a id="sym-506662"></a>

## UMetaHumanAssetReport::GenerateHtmlReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 91 · prototype

```
UE_API FString UMetaHumanAssetReport::GenerateHtmlReport() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506054)

Комментарий исходника

```
Generates an HTML representation of the report
```

<a id="sym-506663"></a>

## UMetaHumanAssetReport::GenerateJsonReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 95 · prototype

```
UE_API FString UMetaHumanAssetReport::GenerateJsonReport() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506058)

Комментарий исходника

```
Generates a JSON representation of the report
```

<a id="sym-506664"></a>

## UMetaHumanAssetReport::GenerateRawReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 99 · prototype

```
UE_API FString UMetaHumanAssetReport::GenerateRawReport() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506059)

Комментарий исходника

```
Generates a plain text representation of the report
```

<a id="sym-506665"></a>

## UMetaHumanAssetReport::GenerateRichTextReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 103 · prototype

```
UE_API FText UMetaHumanAssetReport::GenerateRichTextReport() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506055)

Комментарий исходника

```
Generates a representation of the report suitable for use in an SRichText control
```

<a id="sym-506666"></a>

## UMetaHumanAssetReport::GenerateTokenizedMessageReport

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 106 · prototype

```
UE_API TArray<TSharedRef<class FTokenizedMessage>> UMetaHumanAssetReport::GenerateTokenizedMessageReport() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506056)

Комментарий исходника

```
Generates a representation of the report suitable for use with the MessageLog
```

<a id="sym-506667"></a>

## UMetaHumanAssetReport::GetReportResult

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 110 · prototype

```
UE_API EMetaHumanOperationResult UMetaHumanAssetReport::GetReportResult() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506060)

Комментарий исходника

```
Determine whether the report represents a successful operation or not
```

<a id="sym-506668"></a>

## UMetaHumanAssetReport::HasWarnings

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 114 · prototype

```
UE_API bool UMetaHumanAssetReport::HasWarnings() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506061)

Комментарий исходника

```
Determine whether the report contains non-informational messages
```

<a id="sym-506669"></a>

## UMetaHumanAssetReport::SetWarningsAsErrors

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 120 · prototype

```
UE_API void UMetaHumanAssetReport::SetWarningsAsErrors(const bool Value)
```

[Разбор связанной реализации](symbols-0507.md#sym-506062)

Комментарий исходника

```
Set whether warnings should be reported as errors
```

<a id="sym-506670"></a>

## UMetaHumanAssetReport::SetVerbose

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 126 · prototype

```
UE_API void UMetaHumanAssetReport::SetVerbose(const bool Value)
```

[Разбор связанной реализации](symbols-0507.md#sym-506063)

Комментарий исходника

```
Set whether to include verbose items in the report
```

<a id="sym-506671"></a>

## UMetaHumanAssetReport::SetSilent

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanAssetReport.h, строка 132 · prototype

```
UE_API void UMetaHumanAssetReport::SetSilent(const bool Value)
```

[Разбор связанной реализации](symbols-0507.md#sym-506064)

Комментарий исходника

```
Suppress logging of messages from the report
```

<a id="sym-506672"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanSDKEditor.h, строка 5 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanSDK,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-506673"></a>

## UE::MetaHuman::AnalyticsEvent

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanSDKEditor.h, строка 12 · prototype

```
void UE::MetaHuman::AnalyticsEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-0507.md#sym-506069)

<a id="sym-506674"></a>

## UE::MetaHuman::FImportPaths::FImportPaths

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 22 · prototype

```
UE_API UE::MetaHuman::FImportPaths::FImportPaths(const FString & InSourceRootFilePath,const FString & InSourceAssetPath,const FString & InDestinationCommonAssetPath,const FString & InDestinationCharacterAssetPath)
```

[Разбор связанной реализации](symbols-0507.md#sym-506070)

Комментарий исходника

```
Construction
```

<a id="sym-506675"></a>

## UE::MetaHuman::FImportPaths::FilenameToAssetName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 28 · prototype

```
UE_API FString UE::MetaHuman::FImportPaths::FilenameToAssetName(const FString & Filename)
```

[Разбор связанной реализации](symbols-0507.md#sym-506071)

Комментарий исходника

```
@param Filename The name of a file containing an asset that is part of a MetaHuman asset group
@return The default name of the asset contained in that file
```

<a id="sym-506676"></a>

## UE::MetaHuman::FImportPaths::AssetNameToFilename

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 34 · prototype

```
UE_API FString UE::MetaHuman::FImportPaths::AssetNameToFilename(const FString & AssetName)
```

[Разбор связанной реализации](symbols-0507.md#sym-506072)

Комментарий исходника

```
@param AssetName The name an asset that is part of a MetaHuman asset group
@return The default name of the file containing that asset
```

<a id="sym-506677"></a>

## UE::MetaHuman::FImportPaths::CharacterNameToBlueprintAssetPath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 41 · prototype

```
UE_API FString UE::MetaHuman::FImportPaths::CharacterNameToBlueprintAssetPath(const FString & CharacterName) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506073)

Комментарий исходника

```
Convert from the name of the MetaHuman to the default name for the main Blueprint Asset
@param CharacterName The MetaHuman Name to convert
@return The name of the default blueprint asset
```

<a id="sym-506678"></a>

## UE::MetaHuman::FImportPaths::GetSourceFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 48 · prototype

```
UE_API FString UE::MetaHuman::FImportPaths::GetSourceFile(const FString & RelativeFilePath) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506074)

Комментарий исходника

```
Given a relative path from the manifest, calculate the full path to the corresponding source file.
@param RelativeFilePath The path relative to the root
@return The full path to the source file
```

<a id="sym-506679"></a>

## UE::MetaHuman::FImportPaths::GetDestinationFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 55 · prototype

```
UE_API FString UE::MetaHuman::FImportPaths::GetDestinationFile(const FString & RelativeFilePath) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506075)

Комментарий исходника

```
Given a relative path from the manifest, calculate the full path to the corresponding destination file.
@param RelativeFilePath The path relative to the root
@return The full path to the destination file
```

<a id="sym-506680"></a>

## UE::MetaHuman::FImportPaths::GetDestinationPackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 62 · prototype

```
UE_API FString UE::MetaHuman::FImportPaths::GetDestinationPackage(const FString & RelativeFilePath) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506076)

Комментарий исходника

```
Given a relative path from the manifest, calculate the full asset path to the corresponding destination package.
@param RelativeFilePath The path relative to the root
@return The full asset path to the destination package
```

<a id="sym-506681"></a>

## UE::MetaHuman::FImportPaths::GetSourcePackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 69 · prototype

```
UE_API FString UE::MetaHuman::FImportPaths::GetSourcePackage(const FString & RelativeFilePath) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506077)

Комментарий исходника

```
Given a relative path from the manifest, calculate the full asset path to the corresponding source package.
@param RelativeFilePath The path relative to the root
@return The full asset path to the source package
```

<a id="sym-506682"></a>

## UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 86 · prototype

```
UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506683"></a>

## UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 89 · prototype

```
UE_API UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion(const FString & VersionString)
```

[Разбор связанной реализации](symbols-0507.md#sym-506159)

Комментарий исходника

```
Construction
```

<a id="sym-506684"></a>

## UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 90 · prototype

```
UE_API UE::MetaHuman::FMetaHumanVersion::FMetaHumanVersion(const int InMajor,const int InMinor,const int InRevision)
```

[Разбор связанной реализации](symbols-0507.md#sym-506078)

<a id="sym-506685"></a>

## UE::MetaHuman::FMetaHumanVersion::IsCompatible

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 107 · prototype

```
UE_API bool UE::MetaHuman::FMetaHumanVersion::IsCompatible(const FMetaHumanVersion & Other) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506086)

Комментарий исходника

```
Check for asset compatibility (major version matches) between two MetaHumans
@param Other The other MetaHuman to compare against
```

<a id="sym-506686"></a>

## UE::MetaHuman::FMetaHumanVersion::AsString

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 113 · prototype

```
UE_API FString UE::MetaHuman::FMetaHumanVersion::AsString() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506087)

Комментарий исходника

```
Converts the Version to a string.
@return The canonical string representation of the MetaHuman version.
```

<a id="sym-506687"></a>

## UE::MetaHuman::FMetaHumanVersion::ReadFromFile

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 120 · prototype

```
UE_API FMetaHumanVersion UE::MetaHuman::FMetaHumanVersion::ReadFromFile(const FString & VersionFilePath)
```

[Разбор связанной реализации](symbols-0507.md#sym-506088)

Комментарий исходника

```
Reads the MetaHuman Version from the file that comes with an exported MetaHuman
@param VersionFilePath Path to the VersionInfo.txt file that is part of an exported MetaHuman
@return The MetaHumanVersion contained in the file
```

<a id="sym-506688"></a>

## UE::MetaHuman::FMetaHumanVersion::ReadFromArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 127 · prototype

```
UE_API FMetaHumanVersion UE::MetaHuman::FMetaHumanVersion::ReadFromArchive(const FString & VersionFilePath,FZipArchiveReader * Archive)
```

[Разбор связанной реализации](symbols-0507.md#sym-506089)

Комментарий исходника

```
Reads the MetaHuman Version from the file that comes with a MetaHuman that is packaged in a MetaHuman archive
@param VersionFilePath Path to the VersionInfo.txt file that is part of a MetaHuman package
@return The MetaHumanVersion contained in the file
```

<a id="sym-506689"></a>

## UE::MetaHuman::FMetaHumanAssetVersion::FMetaHumanAssetVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 140 · prototype

```
UE_API UE::MetaHuman::FMetaHumanAssetVersion::FMetaHumanAssetVersion(const FString & VersionString)
```

[Разбор связанной реализации](symbols-0507.md#sym-506090)

Комментарий исходника

```
Construction
```

<a id="sym-506690"></a>

## UE::MetaHuman::FMetaHumanAssetVersion::FMetaHumanAssetVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 141 · prototype

```
UE_API UE::MetaHuman::FMetaHumanAssetVersion::FMetaHumanAssetVersion(const int InMajor,const int InMinor)
```

[Разбор связанной реализации](symbols-0507.md#sym-506091)

<a id="sym-506691"></a>

## UE::MetaHuman::FMetaHumanAssetVersion::AsString

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 158 · prototype

```
UE_API FString UE::MetaHuman::FMetaHumanAssetVersion::AsString() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506099)

Комментарий исходника

```
Converts the Version to a string.
@return The canonical string representation of the MetaHuman Asset version.
```

<a id="sym-506692"></a>

## UE::MetaHuman::FSourceMetaHuman::FSourceMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 169 · prototype

```
UE_API UE::MetaHuman::FSourceMetaHuman::FSourceMetaHuman(const FString & InCharacterPath,const FString & InCommonPath,const FString & InName)
```

[Разбор связанной реализации](symbols-0507.md#sym-506100)

<a id="sym-506693"></a>

## UE::MetaHuman::FSourceMetaHuman::FSourceMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 170 · prototype

```
UE_API UE::MetaHuman::FSourceMetaHuman::FSourceMetaHuman(FZipArchiveReader * Reader)
```

[Разбор связанной реализации](symbols-0507.md#sym-506101)

<a id="sym-506694"></a>

## UE::MetaHuman::FSourceMetaHuman::GetSourceAssetsPath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 175 · prototype

```
UE_API const FString UE::MetaHuman::FSourceMetaHuman::GetSourceAssetsPath() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506102)

Комментарий исходника

```
@return The path to the source assets (i.e. DNA files) for this MetaHuman
```

<a id="sym-506695"></a>

## UE::MetaHuman::FSourceMetaHuman::GetName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 180 · prototype

```
UE_API const FString & UE::MetaHuman::FSourceMetaHuman::GetName() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506103)

Комментарий исходника

```
@return The name of the MetaHuman
```

<a id="sym-506696"></a>

## UE::MetaHuman::FSourceMetaHuman::GetVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 185 · prototype

```
UE_API const FMetaHumanVersion & UE::MetaHuman::FSourceMetaHuman::GetVersion() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506104)

Комментарий исходника

```
@return The MetaHuman version of this MetaHuman
```

<a id="sym-506697"></a>

## UE::MetaHuman::FSourceMetaHuman::IsUEFN

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 190 · prototype

```
UE_API bool UE::MetaHuman::FSourceMetaHuman::IsUEFN() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506105)

Комментарий исходника

```
@return Is this MetaHuman exported for use in UEFN
```

<a id="sym-506698"></a>

## UE::MetaHuman::FSourceMetaHuman::GetQualityLevel

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/MetaHumanTypesEditor.h, строка 195 · prototype

```
UE_API EMetaHumanQualityLevel UE::MetaHuman::FSourceMetaHuman::GetQualityLevel() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506106)

Комментарий исходника

```
@return The MetaHuman quality level that this MetaHuman was generated at
```

<a id="sym-506699"></a>

## FMetaHumanAssetDescription::FMetaHumanAssetDescription

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 224 · prototype

```
FMetaHumanAssetDescription::FMetaHumanAssetDescription()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-506700"></a>

## FMetaHumanAssetDescription::FMetaHumanAssetDescription

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 225 · prototype

```
UE_API FMetaHumanAssetDescription::FMetaHumanAssetDescription(const FAssetData & InAssetData,EMetaHumanAssetType InAssetType,const FName & DisplayName=FName ())
```

[Разбор связанной реализации](symbols-0507.md#sym-506143)

<a id="sym-506701"></a>

## UMetaHumanAssetManager::FindAssetsForPackaging

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 366 · prototype

```
UE_API TArray<FMetaHumanAssetDescription> UMetaHumanAssetManager::FindAssetsForPackaging(EMetaHumanAssetType AssetType)
```

[Разбор связанной реализации](symbols-0507.md#sym-506151)

Комментарий исходника

```
Finds all assets in the project that ore of the correct type and in the correct location to be packaged

@param AssetType The type of asset to find
@return The found assets
```

<a id="sym-506702"></a>

## UMetaHumanAssetManager::IsAssetOfType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 377 · prototype

```
UE_API bool UMetaHumanAssetManager::IsAssetOfType(const FName & RootPackage,EMetaHumanAssetType AssetType)
```

[Разбор связанной реализации](symbols-0507.md#sym-506152)

Комментарий исходника

```
Performs some simple tests to see if an asset is of the correct type and in the correct location to be
a Root Asset of the given type of MetaHuman Asset.

@param RootPackage The Root Package of the asset to be tested
@param AssetType The type of asset to be tested against
@return Whether the asset is a packageable asset of the given type
```

<a id="sym-506703"></a>

## UMetaHumanAssetManager::IsMetaHumanBodyCompatibleSkeleton

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 386 · prototype

```
UE_API bool UMetaHumanAssetManager::IsMetaHumanBodyCompatibleSkeleton(const USkeleton * ToTest)
```

[Разбор связанной реализации](symbols-0507.md#sym-506153)

Комментарий исходника

```
Tests whether the joint names and hierarchy in a skeleton match with those in the standard MetaHuman body skeleton

@param ToTest The Skeleton to test
@return whether ToTest is MetaHuman compatible
```

<a id="sym-506704"></a>

## UMetaHumanAssetManager::IsMetaHumanFaceCompatibleSkeleton

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 394 · prototype

```
UE_API bool UMetaHumanAssetManager::IsMetaHumanFaceCompatibleSkeleton(const USkeleton * ToTest)
```

[Разбор связанной реализации](symbols-0507.md#sym-506154)

Комментарий исходника

```
Tests whether the joint names and hierarchy in a skeleton match with those in the standard MetaHuman face skeleton

@param ToTest The Skeleton to test
@return whether ToTest is MetaHuman compatible
```

<a id="sym-506705"></a>

## UMetaHumanAssetManager::CreateArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 404 · prototype

```
UE_API bool UMetaHumanAssetManager::CreateArchive(const TArray<FMetaHumanAssetDescription> & Assets,const FString & ArchivePath)
```

[Разбор связанной реализации](symbols-0507.md#sym-506144)

Комментарий исходника

```
Packages up the described MetaHuman Asset (including dependencies) into a zip file

@param Assets The MetaHuman Assets to be packaged
@param ArchivePath The file to package up to
@return Whether the archive was successfully created
```

<a id="sym-506706"></a>

## UMetaHumanAssetManager::UpdateAssetDependencies

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 413 · prototype

```
UE_API FMetaHumanAssetDescription & UMetaHumanAssetManager::UpdateAssetDependencies(FMetaHumanAssetDescription & Asset)
```

[Разбор связанной реализации](symbols-0507.md#sym-506145)

Комментарий исходника

```
Updates the stored package dependencies for a MetaHuman Asset

@param Asset The MetaHuman Asset to update
```

<a id="sym-506707"></a>

## UMetaHumanAssetManager::UpdateAssetDetails

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 423 · prototype

```
UE_API FMetaHumanAssetDescription & UMetaHumanAssetManager::UpdateAssetDetails(FMetaHumanAssetDescription & Asset)
```

[Разбор связанной реализации](symbols-0507.md#sym-506147)

Комментарий исходника

```
Updates the stored asset details for a MetaHuman Asset

@param Asset The MetaHuman Asset to update
```

<a id="sym-506708"></a>

## UMetaHumanAssetManager::ImportArchive

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 434 · prototype

```
UE_API TFuture<bool> UMetaHumanAssetManager::ImportArchive(const FString & ArchivePath,const FMetaHumanImportOptions & ImportOptions,UMetaHumanAssetReport * Report)
```

[Разбор связанной реализации](symbols-0507.md#sym-506155)

Комментарий исходника

```
Asynchronously imports a MetaHuman Asset in to a project

@param ArchivePath The file to import
@param ImportOptions Options such as whether to ignore version information
@param Report A report to fill out with the information about the import operation
@return a Future which will complete with the import status when the import is completed
```

<a id="sym-506709"></a>

## UMetaHumanAssetManager::GetPackagingFolderForAssetType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 442 · prototype

```
UE_API FString UMetaHumanAssetManager::GetPackagingFolderForAssetType(const EMetaHumanAssetType AssetType)
```

[Разбор связанной реализации](symbols-0507.md#sym-506148)

Комментарий исходника

```
Gives the root folder to use for discovering packageable Asset Groups
@param AssetType The type of asset to get the folder for
@return The root folder to use for discovering packageable Asset Groups of this type
```

<a id="sym-506710"></a>

## UMetaHumanAssetManager::GetMainAssetClassPathForAssetType

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 449 · prototype

```
UE_API FTopLevelAssetPath UMetaHumanAssetManager::GetMainAssetClassPathForAssetType(const EMetaHumanAssetType AssetType)
```

[Разбор связанной реализации](symbols-0507.md#sym-506149)

Комментарий исходника

```
Gives the UCLass corresponding to the main asset for an AssetGroup
@param AssetType The type of asset to get the Class for
@return The UCLass corresponding to the main asset for an AssetGroup of this type
```

<a id="sym-506711"></a>

## UMetaHumanAssetManager::GetWardrobeItemPackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 457 · prototype

```
UE_API FName UMetaHumanAssetManager::GetWardrobeItemPackage(FName MainAssetPackage)
```

[Разбор связанной реализации](symbols-0507.md#sym-506150)

Комментарий исходника

```
Given a main asset from an Asset Group, find the package containing the relevant Wardrobe Item if it exists

@param MainAssetPackage The main asset to use to look for a wardrobe item
@return The package containing the wardrobe Item or FName::None
```

<a id="sym-506712"></a>

## UMetaHumanAssetManager::FindExcludableSubAssets

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanAssetManager.h, строка 466 · prototype

```
UE_API TArray<FMetaHumanExcludableSubAsset> UMetaHumanAssetManager::FindExcludableSubAssets(const FMetaHumanAssetDescription & Asset)
```

[Разбор связанной реализации](symbols-0507.md#sym-506156)

Комментарий исходника

```
Identifies excludable sub-assets (Grooms, Clothing) within the dependency tree of a parent asset.
Must be called after UpdateAssetDependencies.

@param Asset The parent asset whose dependencies have been computed
@return Array of excludable sub-assets found in the dependency tree
```

<a id="sym-506713"></a>

## UE::MetaHuman::FInstalledMetaHuman::FInstalledMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 25 · prototype

```
UE_API UE::MetaHuman::FInstalledMetaHuman::FInstalledMetaHuman(const FString & InName,const FString & InCharacterFilePath,const FString & InCommonFilePath)
```

[Разбор связанной реализации](symbols-0507.md#sym-506160)

<a id="sym-506714"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 27 · function

```
const FString & UE::MetaHuman::FInstalledMetaHuman::GetName() const
```

Границы Ctags · строки 27–30

```
29 Возвращает Name
```

<a id="sym-506715"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetRootAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 32 · prototype

```
UE_API FString UE::MetaHuman::FInstalledMetaHuman::GetRootAsset() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506161)

<a id="sym-506716"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetRootPackage

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 34 · prototype

```
UE_API FName UE::MetaHuman::FInstalledMetaHuman::GetRootPackage() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506162)

<a id="sym-506717"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetVersion

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 36 · prototype

```
UE_API FMetaHumanVersion UE::MetaHuman::FInstalledMetaHuman::GetVersion() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506165)

<a id="sym-506718"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetQualityLevel

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 38 · prototype

```
UE_API EMetaHumanQualityLevel UE::MetaHuman::FInstalledMetaHuman::GetQualityLevel() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506163)

<a id="sym-506719"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetCommonAssetPath

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 40 · prototype

```
UE_API FString UE::MetaHuman::FInstalledMetaHuman::GetCommonAssetPath() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506166)

<a id="sym-506720"></a>

## UE::MetaHuman::FInstalledMetaHuman::GetInstalledMetaHumans

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 43 · prototype

```
UE_API TArray<FInstalledMetaHuman> UE::MetaHuman::FInstalledMetaHuman::GetInstalledMetaHumans(const FString & CharactersFolder,const FString & CommonAssetsFolder)
```

[Разбор связанной реализации](symbols-0507.md#sym-506164)

Комментарий исходника

```
Finds MetaHumans in the destination of a given import
```

<a id="sym-506721"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::EnableAutomation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 57 · prototype

```
void UE::MetaHuman::FMetaHumanProjectUtilities::EnableAutomation(IMetaHumanImportAutomationHandler * Handler)
```

[Разбор связанной реализации](symbols-0507.md#sym-506167)

Комментарий исходника

```
Disable UI and enable automation of user input for headless testing
```

<a id="sym-506722"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::SetBulkImportHandler

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 60 · prototype

```
void UE::MetaHuman::FMetaHumanProjectUtilities::SetBulkImportHandler(IMetaHumanBulkImportHandler * Handler)
```

[Разбор связанной реализации](symbols-0507.md#sym-506168)

Комментарий исходника

```
Disable UI and enable automation of user input for headless testing
```

<a id="sym-506723"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::ImportMetaHuman

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 63 · prototype

```
void UE::MetaHuman::FMetaHumanProjectUtilities::ImportMetaHuman(const FMetaHumanImportDescription & AssetImportDescription)
```

[Разбор связанной реализации](symbols-0507.md#sym-506169)

Комментарий исходника

```
Main entry-point used by Quixel Bridge
```

<a id="sym-506724"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::OverrideVersionServiceUrl

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 66 · prototype

```
void UE::MetaHuman::FMetaHumanProjectUtilities::OverrideVersionServiceUrl(const FString & BaseUrl)
```

[Разбор связанной реализации](symbols-0507.md#sym-506170)

Комментарий исходника

```
Provide the Url for the versioning service to use
```

<a id="sym-506725"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::GetInstalledMetaHumans

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 69 · prototype

```
TArray<FInstalledMetaHuman> UE::MetaHuman::FMetaHumanProjectUtilities::GetInstalledMetaHumans()
```

[Разбор связанной реализации](symbols-0507.md#sym-506171)

Комментарий исходника

```
Returns a list of all MetaHumans in the project
```

<a id="sym-506726"></a>

## UE::MetaHuman::FMetaHumanProjectUtilities::CopyVersionMetadata

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/ProjectUtilities/MetaHumanProjectUtilities.h, строка 72 · prototype

```
void UE::MetaHuman::FMetaHumanProjectUtilities::CopyVersionMetadata(TNotNull<class UObject * > InSourceObject,TNotNull<class UObject * > InDestObject)
```

[Разбор связанной реализации](symbols-0507.md#sym-506172)

Комментарий исходника

```
Copy the MetaHuman version metadata from the Source Object to the Destination Object
```

<a id="sym-506727"></a>

## UE::MetaHuman::TestUtils::AddValidateMetaHumanLatentCommands

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Tests/MetaHumanValidationTests.h, строка 19 · prototype

```
void UE::MetaHuman::TestUtils::AddValidateMetaHumanLatentCommands(const FMetaHumanImportDescription & InImportDescription)
```

[Разбор связанной реализации](symbols-0507.md#sym-506236)

Комментарий исходника

```
Add the necessary latent commands to validate a MetaHuman of the given name
@param InImportDescription an import description describing the MetaHuman to be validate
```

<a id="sym-506728"></a>

## SMetaHumanAuthenticationMenuButton::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/UI/SMetaHumanAuthenticationMenuButton.h, строка 11 · function

```
SMetaHumanAuthenticationMenuButton::SLATE_BEGIN_ARGS(SMetaHumanAuthenticationMenuButton)
```

AST · строки 11–12

```
12 Пустое тело функции.
```

<a id="sym-506729"></a>

## SMetaHumanAuthenticationMenuButton::SLATE_END_ARGS

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/UI/SMetaHumanAuthenticationMenuButton.h, строка 14 · prototype

```
SMetaHumanAuthenticationMenuButton::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-506730"></a>

## SMetaHumanAuthenticationMenuButton::MakeAuthenticationMenuOptionsWidget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/UI/SMetaHumanAuthenticationMenuButton.h, строка 21 · prototype

```
TSharedRef<SWidget> SMetaHumanAuthenticationMenuButton::MakeAuthenticationMenuOptionsWidget()
```

[Разбор связанной реализации](symbols-0507.md#sym-506484)

Комментарий исходника

```
Makes the authentication menu options widget.
```

<a id="sym-506731"></a>

## SMetaHumanAuthenticationMenuButton::MakeAccountUsernameTextWidget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/UI/SMetaHumanAuthenticationMenuButton.h, строка 24 · prototype

```
TSharedRef<SWidget> SMetaHumanAuthenticationMenuButton::MakeAccountUsernameTextWidget() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506486)

Комментарий исходника

```
Makes the account username text label widget. .
```

<a id="sym-506732"></a>

## SMetaHumanAuthenticationMenuButton::MakeAccountIDTextWidget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/UI/SMetaHumanAuthenticationMenuButton.h, строка 27 · prototype

```
TSharedRef<SWidget> SMetaHumanAuthenticationMenuButton::MakeAccountIDTextWidget() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506489)

Комментарий исходника

```
Makes the account id text label widget. .
```

<a id="sym-506733"></a>

## SMetaHumanAuthenticationMenuButton::MakeSignOutButtonWidget

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/UI/SMetaHumanAuthenticationMenuButton.h, строка 30 · prototype

```
TSharedRef<SWidget> SMetaHumanAuthenticationMenuButton::MakeSignOutButtonWidget() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506492)

Комментарий исходника

```
Makes the sign out button widget.
```

<a id="sym-506734"></a>

## SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/UI/SMetaHumanAuthenticationMenuButton.h, строка 33 · prototype

```
FReply SMetaHumanAuthenticationMenuButton::OnSignOutButtonClicked() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506493)

Комментарий исходника

```
Called when the sign out but is clicked.
```

<a id="sym-506735"></a>

## SMetaHumanAuthenticationMenuButton::IsSignOutButtonEnabled

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/UI/SMetaHumanAuthenticationMenuButton.h, строка 36 · prototype

```
bool SMetaHumanAuthenticationMenuButton::IsSignOutButtonEnabled() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506496)

Комментарий исходника

```
True if the sign out but is enabled.
```

<a id="sym-506736"></a>

## UMetaHumanCharacterTypesVerificationExtensionBase::VerifyGroomWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanCharacterTypesVerificationExtensionBase.h, строка 30 · prototype

```
void UMetaHumanCharacterTypesVerificationExtensionBase::VerifyGroomWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > GroomBindingAsset,UMetaHumanAssetReport * Report)
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-506737"></a>

## UMetaHumanCharacterTypesVerificationExtensionBase::VerifySkelMeshClothingWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanCharacterTypesVerificationExtensionBase.h, строка 31 · prototype

```
void UMetaHumanCharacterTypesVerificationExtensionBase::VerifySkelMeshClothingWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > SkeletalMesh,UMetaHumanAssetReport * Report)
```

Явное объявление · строки 31–31

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-506738"></a>

## UMetaHumanCharacterTypesVerificationExtensionBase::VerifyOutfitWardrobeItem

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanCharacterTypesVerificationExtensionBase.h, строка 32 · prototype

```
void UMetaHumanCharacterTypesVerificationExtensionBase::VerifyOutfitWardrobeItem(TNotNull<const UObject * > Target,TNotNull<const UObject * > OutfitAsset,UMetaHumanAssetReport * Report)
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-506739"></a>

## UMetaHumanCharacterTypesVerificationExtensionBase::VerifyOutfitAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanCharacterTypesVerificationExtensionBase.h, строка 35 · prototype

```
void UMetaHumanCharacterTypesVerificationExtensionBase::VerifyOutfitAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report)
```

Явное объявление · строки 35–35

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-506740"></a>

## UMetaHumanCharacterTypesVerificationExtensionBase::VerifyMetaHumanCharacterAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanCharacterTypesVerificationExtensionBase.h, строка 36 · prototype

```
void UMetaHumanCharacterTypesVerificationExtensionBase::VerifyMetaHumanCharacterAsset(TNotNull<const UObject * > Target,UMetaHumanAssetReport * Report)
```

Явное объявление · строки 36–36

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-506741"></a>

## UMetaHumanCharacterTypesVerificationExtensionBase::GetDetailsForClothingAsset

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanCharacterTypesVerificationExtensionBase.h, строка 39 · prototype

```
FClothingAssetDetails UMetaHumanCharacterTypesVerificationExtensionBase::GetDetailsForClothingAsset(TNotNull<const UObject * > Target)
```

Явное объявление · строки 39–39

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-506742"></a>

## UMetaHumanVerificationRuleBase::Verify

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanVerificationRuleCollection.h, строка 49 · prototype

```
UE_API void UMetaHumanVerificationRuleBase::Verify(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options)
```

Явное объявление · строки 49–49

```
49 Событие UMetaHumanVerificationRuleBase::Verify допускает переопределение в Blueprint. Нативная точка реализации — Verify_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-506743"></a>

## UMetaHumanVerificationRuleBase::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanVerificationRuleCollection.h, строка 51 · prototype

```
void UMetaHumanVerificationRuleBase::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

Явное объявление · строки 51–51

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-506744"></a>

## UMetaHumanVerificationRuleCollection::AddVerificationRule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanVerificationRuleCollection.h, строка 66 · prototype

```
UE_API void UMetaHumanVerificationRuleCollection::AddVerificationRule(UMetaHumanVerificationRuleBase * Rule)
```

[Разбор связанной реализации](symbols-0507.md#sym-506535)

Комментарий исходника

```
Adds a rule to this collection
```

<a id="sym-506745"></a>

## UMetaHumanVerificationRuleCollection::ApplyAllRules

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/MetaHumanVerificationRuleCollection.h, строка 76 · prototype

```
UE_API UMetaHumanAssetReport * UMetaHumanVerificationRuleCollection::ApplyAllRules(const UObject * Target,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506536)

Комментарий исходника

```
Runs all registered rules against the Target. Compiles the results in OutReport.

@param Target The root UObject of the asset that is being verified
@param Report The report which should be updated with the results of the tests
@param Options The options struct which may contain relevant options for the verification rule
```

<a id="sym-506746"></a>

## UVerifyMetaHumanCharacter::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/VerifyMetaHumanCharacter.h, строка 20 · prototype

```
UE_API void UVerifyMetaHumanCharacter::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506538)

Комментарий исходника

```
UMetaHumanVerificationRuleBase overrides
```

<a id="sym-506747"></a>

## UVerifyMetaHumanGroom::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/VerifyMetaHumanGroom.h, строка 20 · prototype

```
UE_API void UVerifyMetaHumanGroom::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506552)

Комментарий исходника

```
UMetaHumanVerificationRuleBase overrides
```

<a id="sym-506748"></a>

## UVerifyMetaHumanOutfitClothing::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/VerifyMetaHumanOutfitClothing.h, строка 17 · prototype

```
UE_API void UVerifyMetaHumanOutfitClothing::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506554)

<a id="sym-506749"></a>

## UVerifyMetaHumanPackageSource::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/VerifyMetaHumanPackageSource.h, строка 21 · prototype

```
UE_API void UVerifyMetaHumanPackageSource::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506557)

Комментарий исходника

```
UMetaHumanVerificationRuleBase overrides
```

<a id="sym-506750"></a>

## UVerifyMetaHumanSkeletalClothing::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/VerifyMetaHumanSkeletalClothing.h, строка 19 · prototype

```
UE_API void UVerifyMetaHumanSkeletalClothing::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506564)

<a id="sym-506751"></a>

## UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/VerifyMetaHumanSkeletalClothing.h, строка 21 · prototype

```
UE_API void UVerifyMetaHumanSkeletalClothing::VerifyClothingCompatibleAssets(const UObject * ToVerify,UMetaHumanAssetReport * Report)
```

[Разбор связанной реализации](symbols-0507.md#sym-506565)

<a id="sym-506752"></a>

## UVerifyObjectValid::Verify_Implementation

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKEditor/Public/Verification/VerifyObjectValid.h, строка 20 · prototype

```
UE_API void UVerifyObjectValid::Verify_Implementation(const UObject * ToVerify,UMetaHumanAssetReport * Report,const FMetaHumanVerificationOptions & Options) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506567)

Комментарий исходника

```
UMetaHumanVerificationRuleBase overrides
```

<a id="sym-506753"></a>

## UMetaHumanComponentBase::UMetaHumanComponentBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 14 · function

```
UMetaHumanComponentBase::UMetaHumanComponentBase()
```

AST · строки 14–20

```
15 Инициализирует — : UActorComponent()
17 Записывает в Torso.ComponentName значение "Torso"
18 Записывает в Legs.ComponentName значение "Legs"
19 Записывает в Feet.ComponentName значение "Feet"
```

<a id="sym-506754"></a>

## UMetaHumanComponentBase::GetSkelMeshComponentByName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 22 · function

```
USkeletalMeshComponent * UMetaHumanComponentBase::GetSkelMeshComponentByName(const FString & ComponentName) const
```

AST · строки 22–35

```
24 Объявляет — AActor* Owner = GetOwner();
25 Объявляет — const TInlineComponentArray<USkeletalMeshComponent*, 5> SkelMeshComponents(Owner);
27 Объявляет — const int32 NumSkelMeshComponents = SkelMeshComponents.Num();
28 Цикл — for (int32 i = 0; i < NumSkelMeshComponents; ++i)
30   Если (SkelMeshComponents[i]->GetFName() == ComponentName)
31     Возвращает SkelMeshComponents[i]
34 Возвращает nullptr
```

<a id="sym-506755"></a>

## UMetaHumanComponentBase::GetBodySkelMeshComponent

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 37 · function

```
USkeletalMeshComponent * UMetaHumanComponentBase::GetBodySkelMeshComponent() const
```

AST · строки 37–57

```
39 Если (USkeletalMeshComponent* BodySkelMeshComponent = GetSkelMeshComponentByName(BodyComponentName))
41   Возвращает BodySkelMeshComponent
47 Объявляет — USkeletalMeshComponent* FaceSkelMeshComponent = GetSkelMeshComponentByName(FaceComponentName);
48 Если (FaceSkelMeshComponent)
50   Если (USkeletalMeshComponent* ParentComponent = Cast<USkeletalMeshComponent>(FaceSkelMeshComponent->GetAttachParent()))
52     Возвращает ParentComponent
56 Возвращает nullptr
```

<a id="sym-506756"></a>

## UMetaHumanComponentBase::SetFollowBody

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 59 · function

```
void UMetaHumanComponentBase::SetFollowBody(USkeletalMeshComponent * SkelMeshComponent) const
```

AST · строки 59–65

```
61 Если (SkelMeshComponent)
63   Вызывает SkelMeshComponent->SetLeaderPoseComponent(GetBodySkelMeshComponent())
```

<a id="sym-506757"></a>

## UMetaHumanComponentBase::RunAndInitPostAnimBP

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 67 · function

```
void UMetaHumanComponentBase::RunAndInitPostAnimBP(USkeletalMeshComponent * SkelMeshComponent,TSubclassOf<UAnimInstance> AnimInstance,bool bRunAsOverridePostAnimBP,bool bReinitAnimInstances) const
```

AST · строки 67–86

```
69 Если (USkeletalMesh* SkeletalMesh = SkelMeshComponent->GetSkeletalMeshAsset(); IsValid(SkeletalMesh))
71   Если (bRunAsOverridePostAnimBP)
75     Вызывает SkelMeshComponent->SetOverridePostProcessAnimBP(AnimInstance, bReinitAnimInstances)
77   Иначе
79     Вызывает SkeletalMesh->SetPostProcessAnimBlueprint(AnimInstance)
83     Вызывает SkelMeshComponent->InitializeAnimScriptInstance()
```

<a id="sym-506758"></a>

## UMetaHumanComponentBase::LoadAndRunAnimBP

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 88 · function

```
void UMetaHumanComponentBase::LoadAndRunAnimBP(TSoftClassPtr<UAnimInstance> AnimBlueprint,TWeakObjectPtr<USkeletalMeshComponent> SkelMeshComponent,bool bIsPostProcessingAnimBP,bool bRunAsOverridePostAnimBP)
```

AST · строки 88–140

```
90 Если (!SkelMeshComponent.IsValid())
92   Завершает вызов без значения
96 Если (AnimBlueprint.IsNull())
98   Если (bIsPostProcessingAnimBP)
100     Вызывает RunAndInitPostAnimBP(SkelMeshComponent.Get(), nullptr, bRunAsOverridePostAnimBP)
102   Иначе
104     Вызывает SkelMeshComponent->SetAnimInstanceClass(nullptr)
106   Завершает вызов без значения
110 Объявляет — const FSoftObjectPath& AssetPath = AnimBlueprint.ToSoftObjectPath();
111 Объявляет — TWeakObjectPtr<UMetaHumanComponentBase> WeakThis(this);
112 Вызывает UAssetManager::GetStreamableManager().RequestAsyncLoad( AssetPath, [WeakThis, AnimBlueprint, SkelMeshComponent, bIsPostProcessingAnimBP, bRunAsOverridePostAnimBP]() { UMetaHumanComponentBase* MetaHumanComponent = WeakThis.Get(); if (MetaHumanComponent && SkelMeshComponent.IsValid()) { if (USkeletalMesh* SkeletalMesh = SkelMeshComponent->GetSkeletalMeshAsset(); IsValid(SkeletalMesh)) { if (USkeleton* Skeleton = SkeletalMesh->GetSkeleton()) { if (bIsPostProcessingAnimBP) { MetaHumanComponent->RunAndInitPostAnimBP(SkelMeshComponent.Get(), AnimBlueprint.Get(), bRunAsOverridePostAnimBP); MetaHumanComponent->PostInitAnimBP(SkelMeshComponent.Get(), SkelMeshComponent->GetPostProcessInstance()); } else { SkelMeshComponent->SetAnimInstanceClass(AnimBlueprint.Get()); // Feed the right values to the AnimBP variables. MetaHumanComponent->PostInitAnimBP(SkelMeshComponent.Get(), SkelMeshComponent->GetAnimInstance()); } } } } }, FStreamableManager::DefaultAsyncLoadPriority)
```

<a id="sym-506759"></a>

## UMetaHumanComponentBase::LoadAndRunAnimBP::__anon90ecb5b40102

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 115 · function

```
UMetaHumanComponentBase::LoadAndRunAnimBP::__anon90ecb5b40102()
```

Лямбда AST · строки 115–138

```
114 Захват лямбды — [WeakThis, AnimBlueprint, SkelMeshComponent, bIsPostProcessingAnimBP, bRunAsOverridePostAnimBP]
116 Объявляет — UMetaHumanComponentBase* MetaHumanComponent = WeakThis.Get();
117 Если (MetaHumanComponent && SkelMeshComponent.IsValid())
119   Если (USkeletalMesh* SkeletalMesh = SkelMeshComponent->GetSkeletalMeshAsset(); IsValid(SkeletalMesh))
121     Если (USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
123       Если (bIsPostProcessingAnimBP)
125         Вызывает MetaHumanComponent->RunAndInitPostAnimBP(SkelMeshComponent.Get(), AnimBlueprint.Get(), bRunAsOverridePostAnimBP)
126         Вызывает MetaHumanComponent->PostInitAnimBP(SkelMeshComponent.Get(), SkelMeshComponent->GetPostProcessInstance())
128       Иначе
130         Вызывает SkelMeshComponent->SetAnimInstanceClass(AnimBlueprint.Get())
133         Вызывает MetaHumanComponent->PostInitAnimBP(SkelMeshComponent.Get(), SkelMeshComponent->GetAnimInstance())
```

<a id="sym-506760"></a>

## UMetaHumanComponentBase::PostInitAnimBP

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 142 · function

```
void UMetaHumanComponentBase::PostInitAnimBP(USkeletalMeshComponent * SkeletalMeshComponent,UAnimInstance * AnimInstance) const
```

AST · строки 142–169

```
144 Если (!AnimInstance)
146   Завершает вызов без значения
150 Объявляет — USkeletalMeshComponent* FaceSkelMeshComponent = GetSkelMeshComponentByName(FaceComponentName);
151 Если (FaceSkelMeshComponent && FaceSkelMeshComponent == SkeletalMeshComponent)
153   Вызывает MetaHumanComponentHelpers::ConnectVariable<FIntProperty, int32>(AnimInstance, TEXT("BodyTypeIndex"), static_cast<int32>(BodyType))
154   Вызывает MetaHumanComponentHelpers::ConnectVariable<FIntProperty, int32>(AnimInstance, TEXT("Rig Logic LOD Threshold"), static_cast<int32>(RigLogicLODThreshold))
156   Если (BodyType != EMetaHumanBodyType::BlendableBody)
158     Вызывает MetaHumanComponentHelpers::ConnectVariable<FBoolProperty, bool>(AnimInstance, TEXT("Enable Neck Correctives"), bEnableNeckCorrectives)
159     Вызывает MetaHumanComponentHelpers::ConnectVariable<FIntProperty, int32>(AnimInstance, TEXT("Neck Correctives LOD Threshold"), static_cast<int32>(NeckCorrectivesLODThreshold))
160     Вызывает MetaHumanComponentHelpers::ConnectVariable<FBoolProperty, bool>(AnimInstance, TEXT("Enable Neck Procedural Control Rig"), bEnableNeckProcControlRig)
161     Вызывает MetaHumanComponentHelpers::ConnectVariable<FIntProperty, int32>(AnimInstance, TEXT("Neck Procedural Control Rig LOD Threshold"), static_cast<int32>(NeckProcControlRigLODThreshold))
163   Иначе
165     Вызывает MetaHumanComponentHelpers::ConnectVariable<FBoolProperty, bool>(AnimInstance, TEXT("Enable Neck Correctives"), false)
166     Вызывает MetaHumanComponentHelpers::ConnectVariable<FBoolProperty, bool>(AnimInstance, TEXT("Enable Neck Procedural Control Rig"), false)
```

<a id="sym-506761"></a>

## UMetaHumanComponentBase::PostConnectAnimBPVariables

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentBase.cpp, строка 171 · function

```
void UMetaHumanComponentBase::PostConnectAnimBPVariables(const FMetaHumanCustomizableBodyPart & BodyPart,USkeletalMeshComponent * SkeletalMeshComponent,UAnimInstance * AnimInstance) const
```

AST · строки 171–195

```
173 Если (!AnimInstance)
175   Завершает вызов без значения
178 Объявляет — USkeletalMeshComponent* BodyPartSkelMeshComponent = GetSkelMeshComponentByName(BodyPart.ComponentName);
179 Если (BodyPartSkelMeshComponent && BodyPartSkelMeshComponent == SkeletalMeshComponent)
181   Вызывает MetaHumanComponentHelpers::ConnectVariable<FBoolProperty, bool>(AnimInstance, TEXT("Enable Control Rig"), (BodyPart.ControlRigClass.Get() != nullptr))
182   Если (BodyPart.ControlRigClass)
184     Вызывает MetaHumanComponentHelpers::ConnectVariable<FObjectProperty, TSubclassOf<UControlRig>>(AnimInstance, TEXT("Control Rig Class"), BodyPart.ControlRigClass)
185     Вызывает MetaHumanComponentHelpers::ConnectVariable<FIntProperty, int32>(AnimInstance, TEXT("Control Rig LOD Threshold"), BodyPart.ControlRigLODThreshold)
188   Вызывает MetaHumanComponentHelpers::ConnectVariable<FBoolProperty, bool>(AnimInstance, TEXT("Enable Rigid Body Simulation"), (BodyPart.PhysicsAsset.Get() != nullptr))
189   Если (BodyPart.PhysicsAsset)
191     Вызывает MetaHumanComponentHelpers::ConnectVariable<FObjectProperty, TObjectPtr<UPhysicsAsset>>(AnimInstance, TEXT("Override Physics Asset"), BodyPart.PhysicsAsset)
192     Вызывает MetaHumanComponentHelpers::ConnectVariable<FIntProperty, int32>(AnimInstance, TEXT("Rigid Body LOD Threshold"), BodyPart.RigidBodyLODThreshold)
```

<a id="sym-506762"></a>

## UMetaHumanComponentUE::OnRegister

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentUE.cpp, строка 14 · function

```
void UMetaHumanComponentUE::OnRegister()
```

Передаёт управление Super::OnRegister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Super::OnRegister()
```

<a id="sym-506763"></a>

## UMetaHumanComponentUE::BeginPlay

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentUE.cpp, строка 19 · function

```
void UMetaHumanComponentUE::BeginPlay()
```

AST · строки 19–40

```
21 Вызывает Super::BeginPlay()
23 Вызывает SetupCustomizableBodyPart(Torso)
24 Вызывает SetupCustomizableBodyPart(Legs)
25 Вызывает SetupCustomizableBodyPart(Feet)
27 Если (USkeletalMeshComponent* FaceSkelMeshComponent = GetSkelMeshComponentByName(FaceComponentName))
29   Вызывает PostInitAnimBP(FaceSkelMeshComponent, FaceSkelMeshComponent->GetPostProcessInstance())
32 Если (USkeletalMeshComponent* BodySkelMeshComponent = GetBodySkelMeshComponent())
34   Объявляет — UAnimInstance* AnimInstance = BodySkelMeshComponent->GetPostProcessInstance();
35   Если (AnimInstance)
37     Вызывает MetaHumanComponentHelpers::ConnectVariable<FBoolProperty, bool>(AnimInstance, TEXT("Enable Body Correctives"), bEnableBodyCorrectives)
```

<a id="sym-506764"></a>

## UMetaHumanComponentUE::OnUnregister

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentUE.cpp, строка 42 · function

```
void UMetaHumanComponentUE::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Super::OnUnregister()
```

<a id="sym-506765"></a>

## UMetaHumanComponentUE::SetupCustomizableBodyPart

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentUE.cpp, строка 47 · function

```
void UMetaHumanComponentUE::SetupCustomizableBodyPart(FMetaHumanCustomizableBodyPart & BodyPart)
```

AST · строки 47–102

```
49 Объявляет — USkeletalMeshComponent* BodyPartSkelMeshComponent = GetSkelMeshComponentByName(BodyPart.ComponentName);
50 Если (!BodyPartSkelMeshComponent)
52   Завершает вызов без значения
55 Записывает в BodyPartSkelMeshComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered
58 Объявляет — UPhysicsAsset* SkelMeshPhysicsAsset = nullptr;
59 Объявляет — TSubclassOf<UControlRig> SkelMeshControlRigClass = nullptr;
60 Если (USkeletalMesh* SkeletalMeshAsset = BodyPartSkelMeshComponent->GetSkeletalMeshAsset())
62   Если (TSubclassOf<UAnimInstance> PostProcessAnimBPClass = SkeletalMeshAsset->GetPostProcessAnimBlueprint())
64     Если (UAnimInstance* DefaultAnimBP = PostProcessAnimBPClass.GetDefaultObject())
66       Объявляет — static constexpr FStringView OverridePhysicsAssetPropertyName = TEXTVIEW("Override Physics Asset");
67       Вызывает MetaHumanComponentHelpers::GetPropertyValue(DefaultAnimBP, OverridePhysicsAssetPropertyName, SkelMeshPhysicsAsset)
69       Объявляет — static constexpr FStringView ControlRigClassPropertyName = TEXTVIEW("Control Rig Class");
70       Вызывает MetaHumanComponentHelpers::GetPropertyValue(DefaultAnimBP, ControlRigClassPropertyName, SkelMeshControlRigClass)
75 Объявляет — bool ShouldEvalInstancePostProcessAnimBP = (PostProcessAnimBP && (BodyPart.ControlRigClass || BodyPart.PhysicsAsset) && (BodyPart.PhysicsAsset != SkelMeshPhysicsAsset || BodyPart.ControlRigClass != SkelMeshControlRigClass));
76 Если (ShouldEvalInstancePostProcessAnimBP)
79   Вызывает LoadAndRunAnimBP(PostProcessAnimBP, BodyPartSkelMeshComponent, /*IsPostProcessingAnimBP*/true, /*RunAsOverridePostAnimBP*/true)
83   Вызывает BodyPartSkelMeshComponent->SetLeaderPoseComponent(nullptr)
85 Иначе
87   Если (SkelMeshPhysicsAsset || SkelMeshControlRigClass)
90     Вызывает PostConnectAnimBPVariables(BodyPart, BodyPartSkelMeshComponent, BodyPartSkelMeshComponent->GetPostProcessInstance())
93   Если (USkeletalMesh* SkeletalMesh = BodyPartSkelMeshComponent->GetSkeletalMeshAsset(); IsValid(SkeletalMesh))
95     Если (!SkeletalMesh->GetPostProcessAnimBlueprint() && !BodyPartSkelMeshComponent->GetAnimInstance())
98       Вызывает SetFollowBody(BodyPartSkelMeshComponent)
```

<a id="sym-506766"></a>

## UMetaHumanComponentUE::PostInitAnimBP

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanComponentUE.cpp, строка 104 · function

```
void UMetaHumanComponentUE::PostInitAnimBP(USkeletalMeshComponent * SkeletalMeshComponent,UAnimInstance * AnimInstance) const
```

AST · строки 104–123

```
106 Если (!AnimInstance)
108   Завершает вызов без значения
111 Вызывает UMetaHumanComponentBase::PostInitAnimBP(SkeletalMeshComponent, AnimInstance)
113 Вызывает PostConnectAnimBPVariables(Torso, SkeletalMeshComponent, AnimInstance)
114 Вызывает PostConnectAnimBPVariables(Legs, SkeletalMeshComponent, AnimInstance)
115 Вызывает PostConnectAnimBPVariables(Feet, SkeletalMeshComponent, AnimInstance)
119 Вызывает SkeletalMeshComponent->TickAnimation(0.0f, false /*bNeedsValidRootMotion*/)
120 Вызывает SkeletalMeshComponent->TickComponent(0.0f, ELevelTick::LEVELTICK_All, nullptr)
121 Вызывает SkeletalMeshComponent->RefreshBoneTransforms(nullptr /*TickFunction*/)
122 Вызывает SkeletalMeshComponent->RefreshFollowerComponents()
```

<a id="sym-506767"></a>

## FMetaHumanSDKRuntimeModule::StartupModule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanSDKRuntime.cpp, строка 7 · function

```
void FMetaHumanSDKRuntimeModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-506768"></a>

## FMetaHumanSDKRuntimeModule::ShutdownModule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Private/MetaHumanSDKRuntime.cpp, строка 12 · function

```
void FMetaHumanSDKRuntimeModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-506769"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanBodyType.h, строка 33 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanBodyType,EMetaHumanBodyType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-506770"></a>

## MetaHumanComponentHelpers::ConnectVariable

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 22 · function

```
void MetaHumanComponentHelpers::ConnectVariable(UAnimInstance * AnimInstance,const FName & InIdentifier,const PropertyVarType & InVar)
```

AST · строки 22–32

```
24 Объявляет — FProperty* BlueprintProperty = AnimInstance->GetClass()->FindPropertyByName(InIdentifier);
25 Если (BlueprintProperty)
27   Если (PropertyBPType* BlueprintObjectProperty = CastFieldChecked<PropertyBPType>(BlueprintProperty))
29     Вызывает BlueprintObjectProperty->SetPropertyValue_InContainer(AnimInstance, InVar)
```

<a id="sym-506771"></a>

## MetaHumanComponentHelpers::GetPropertyValue

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 35 · function

```
bool MetaHumanComponentHelpers::GetPropertyValue(UObject * InObject,FStringView InPropertyName,T & OutPropertyValue)
```

AST · строки 35–43

```
37 Если (FProperty* Property = InObject->GetClass()->FindPropertyByName(FName{ InPropertyName }))
39   Вызывает Property->GetValue_InContainer(InObject, &OutPropertyValue)
40   Возвращает true
42 Возвращает false
```

<a id="sym-506772"></a>

## UMetaHumanComponentBase::UMetaHumanComponentBase

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 84 · prototype

```
UE_API UMetaHumanComponentBase::UMetaHumanComponentBase()
```

[Разбор связанной реализации](symbols-0507.md#sym-506753)

<a id="sym-506773"></a>

## UMetaHumanComponentBase::GetSkelMeshComponentByName

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 87 · prototype

```
UE_API USkeletalMeshComponent * UMetaHumanComponentBase::GetSkelMeshComponentByName(const FString & ComponentName) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506754)

Комментарий исходника

```
Get the first skeletal mesh component with the given name from the owning actor.
```

<a id="sym-506774"></a>

## UMetaHumanComponentBase::GetBodySkelMeshComponent

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 90 · prototype

```
UE_API USkeletalMeshComponent * UMetaHumanComponentBase::GetBodySkelMeshComponent() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506755)

Комментарий исходника

```
Get skeletal mesh component for the Body (based on the specified name) of the owning actor.
```

<a id="sym-506775"></a>

## UMetaHumanComponentBase::RunAndInitPostAnimBP

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 93 · prototype

```
UE_API void UMetaHumanComponentBase::RunAndInitPostAnimBP(USkeletalMeshComponent * SkelMeshComponent,TSubclassOf<UAnimInstance> AnimInstance,bool bRunAsOverridePostAnimBP,bool bReinitAnimInstances=true) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506757)

Комментарий исходника

```
Run the given AnimBP either on the skeletal mesh asset or on the instance, the component and initialize it afterwards.
```

<a id="sym-506776"></a>

## UMetaHumanComponentBase::LoadAndRunAnimBP

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 96 · prototype

```
UE_API void UMetaHumanComponentBase::LoadAndRunAnimBP(TSoftClassPtr<UAnimInstance> AnimBlueprint,TWeakObjectPtr<USkeletalMeshComponent> SkelMeshComponent,bool bIsPostProcessingAnimBP,bool bRunAsOverridePostAnimBP=false)
```

[Разбор связанной реализации](symbols-0507.md#sym-506758)

Комментарий исходника

```
Load and run AnimBP on the given skeletal mesh component.
```

<a id="sym-506777"></a>

## UMetaHumanComponentBase::PostInitAnimBP

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 99 · prototype

```
UE_API void UMetaHumanComponentBase::PostInitAnimBP(USkeletalMeshComponent * SkeletalMeshComponent,UAnimInstance * AnimInstance) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506760)

Комментарий исходника

```
Post-loading callback to be used to connect AnimBP variables.
```

<a id="sym-506778"></a>

## UMetaHumanComponentBase::PostConnectAnimBPVariables

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 101 · prototype

```
UE_API void UMetaHumanComponentBase::PostConnectAnimBPVariables(const FMetaHumanCustomizableBodyPart & BodyPart,USkeletalMeshComponent * SkeletalMeshComponent,UAnimInstance * AnimInstance) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506761)

<a id="sym-506779"></a>

## UMetaHumanComponentBase::SetFollowBody

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentBase.h, строка 106 · prototype

```
UE_API void UMetaHumanComponentBase::SetFollowBody(USkeletalMeshComponent * SkelMeshComponent) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506756)

Комментарий исходника

```

Body
```

<a id="sym-506780"></a>

## UMetaHumanComponentUE::OnRegister

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentUE.h, строка 19 · prototype

```
UE_API void UMetaHumanComponentUE::OnRegister()
```

[Разбор связанной реализации](symbols-0507.md#sym-506762)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-506781"></a>

## UMetaHumanComponentUE::OnUnregister

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentUE.h, строка 20 · prototype

```
UE_API void UMetaHumanComponentUE::OnUnregister()
```

[Разбор связанной реализации](symbols-0507.md#sym-506764)

<a id="sym-506782"></a>

## UMetaHumanComponentUE::BeginPlay

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentUE.h, строка 21 · prototype

```
UE_API void UMetaHumanComponentUE::BeginPlay()
```

[Разбор связанной реализации](symbols-0507.md#sym-506763)

<a id="sym-506783"></a>

## UMetaHumanComponentUE::SetupCustomizableBodyPart

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentUE.h, строка 25 · prototype

```
void UMetaHumanComponentUE::SetupCustomizableBodyPart(FMetaHumanCustomizableBodyPart & BodyPart)
```

[Разбор связанной реализации](symbols-0507.md#sym-506765)

<a id="sym-506784"></a>

## UMetaHumanComponentUE::PostInitAnimBP

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanComponentUE.h, строка 26 · prototype

```
UE_API void UMetaHumanComponentUE::PostInitAnimBP(USkeletalMeshComponent * SkeletalMeshComponent,UAnimInstance * AnimInstance) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506766)

<a id="sym-506785"></a>

## FMetaHumanSDKRuntimeModule::StartupModule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanSDKRuntime.h, строка 13 · prototype

```
void FMetaHumanSDKRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0507.md#sym-506767)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-506786"></a>

## FMetaHumanSDKRuntimeModule::ShutdownModule

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanSDKRuntime.h, строка 14 · prototype

```
void FMetaHumanSDKRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0507.md#sym-506768)

<a id="sym-506787"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanTypes.h, строка 31 · prototype

```
ENUM_RANGE_BY_COUNT(EFaceTextureType,EFaceTextureType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-506788"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanTypes.h, строка 50 · prototype

```
ENUM_RANGE_BY_COUNT(EBodyTextureType,EBodyTextureType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-506789"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanSDK/Source/MetaHumanSDKRuntime/Public/MetaHumanTypes.h, строка 62 · prototype

```
ENUM_RANGE_BY_COUNT(EMetaHumanQualityLevel,EMetaHumanQualityLevel::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-506790"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ActorSequence)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-506791"></a>

## UActorSequence::UActorSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 44 · function

```
UActorSequence::UActorSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–55

```
45 Инициализирует — : Super(ObjectInitializer) , MovieScene(nullptr) #if WITH_EDITORONLY_DATA , bHasBeenInitialized(false)
51 Записывает в bParentContextsAreSignificant значение true
53 Записывает в MovieScene значение ObjectInitializer.CreateDefaultSubobject<UMovieScene>(this, "MovieScene")
54 Вызывает MovieScene->SetFlags(RF_Transactional)
```

<a id="sym-506792"></a>

## UActorSequence::IsEditable

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 57 · function

```
bool UActorSequence::IsEditable() const
```

AST · строки 57–67

```
59 Объявляет — UObject* Template = GetArchetype();
61 Если (Template == GetDefault<UActorSequence>())
63   Возвращает false
66 Возвращает !Template || Template->GetTypedOuter<UActorSequenceComponent>() == GetDefault<UActorSequenceComponent>()
```

<a id="sym-506793"></a>

## UActorSequence::GetParentBlueprint

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 70 · function

```
UBlueprint * UActorSequence::GetParentBlueprint() const
```

AST · строки 70–77

```
72 Если (UBlueprintGeneratedClass* GeneratedClass = GetTypedOuter<UBlueprintGeneratedClass>())
74   Возвращает Cast<UBlueprint>(GeneratedClass->ClassGeneratedBy)
76 Возвращает nullptr
```

<a id="sym-506794"></a>

## UActorSequence::PostInitProperties

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 80 · function

```
void UActorSequence::PostInitProperties()
```

AST · строки 80–113

```
82 Ветка препроцессора — #if WITH_EDITOR && WITH_EDITORONLY_DATA
85   Объявляет — EObjectFlags ExcludeFlags = RF_ClassDefaultObject | RF_NeedLoad | RF_NeedPostLoad | RF_NeedPostLoadSubobjects | RF_WasLoaded;
87   Объявляет — UActorComponent* OwnerComponent = Cast<UActorComponent>(GetOuter());
88   Если (!bHasBeenInitialized && !HasAnyFlags(ExcludeFlags) && OwnerComponent && !OwnerComponent->HasAnyFlags(ExcludeFlags))
90     Объявляет — AActor* Actor = Cast<AActor>(OwnerComponent->GetOuter());
92     Объявляет — FGuid BindingID = MovieScene->AddPossessable(Actor ? Actor->GetActorLabel() : TEXT("Owner"), Actor ? Actor->GetClass() : AActor::StaticClass());
93     Вызывает ObjectReferences.CreateBinding(BindingID, FActorSequenceObjectReference::CreateForContextActor())
95     Объявляет — const bool bFrameLocked = CVarDefaultEvaluationType.GetValueOnGameThread() != 0;
97     Вызывает MovieScene->SetEvaluationType( bFrameLocked ? EMovieSceneEvaluationType::FrameLocked : EMovieSceneEvaluationType::WithSubFrames )
99     Объявляет — FFrameRate TickResolution(60000, 1);
100     Вызывает TryParseString(TickResolution, *CVarDefaultTickResolution.GetValueOnGameThread())
101     Вызывает MovieScene->SetTickResolutionDirectly(TickResolution)
103     Объявляет — FFrameRate DisplayRate(30, 1);
104     Вызывает TryParseString(DisplayRate, *CVarDefaultDisplayRate.GetValueOnGameThread())
105     Вызывает MovieScene->SetDisplayRate(DisplayRate)
107     Вызывает OnInitializeSequenceEvent.Broadcast(this)
108     Записывает в bHasBeenInitialized значение true
112 Вызывает Super::PostInitProperties()
```

<a id="sym-506795"></a>

## UActorSequence::BindPossessableObject

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 115 · function

```
void UActorSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 115–127

```
117 Объявляет — AActor* ActorContext = CastChecked<AActor>(Context);
119 Если (UActorComponent* Component = Cast<UActorComponent>(&PossessedObject))
121   Вызывает ObjectReferences.CreateBinding(ObjectId, FActorSequenceObjectReference::CreateForComponent(Component))
123 Иначе
123   Если (AActor* Actor = Cast<AActor>(&PossessedObject))
125     Вызывает ObjectReferences.CreateBinding(ObjectId, FActorSequenceObjectReference::CreateForActor(Actor, ActorContext))
```

<a id="sym-506796"></a>

## UActorSequence::CanPossessObject

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 129 · function

```
bool UActorSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

AST · строки 129–147

```
131 Если (InPlaybackContext == nullptr)
133   Возвращает false
136 Объявляет — AActor* ActorContext = CastChecked<AActor>(InPlaybackContext);
138 Если (AActor* Actor = Cast<AActor>(&Object))
140   Возвращает Actor == InPlaybackContext || Actor->GetLevel() == ActorContext->GetLevel()
142 Иначе
142   Если (UActorComponent* Component = Cast<UActorComponent>(&Object))
144     Возвращает Component->GetOwner() ? Component->GetOwner()->GetLevel() == ActorContext->GetLevel() : false
146 Возвращает false
```

<a id="sym-506797"></a>

## UActorSequence::LocateBoundObjects

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 149 · function

```
void UActorSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 149–155

```
151 Если (Context)
153   Вызывает ObjectReferences.ResolveBinding(ObjectId, CastChecked<AActor>(Context), OutObjects)
```

<a id="sym-506798"></a>

## UActorSequence::GetMovieScene

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 157 · function

```
UMovieScene * UActorSequence::GetMovieScene() const
```

AST · строки 157–160

```
159 Возвращает MovieScene
```

<a id="sym-506799"></a>

## UActorSequence::GetParentObject

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 162 · function

```
UObject * UActorSequence::GetParentObject(UObject * Object) const
```

AST · строки 162–170

```
164 Если (UActorComponent* Component = Cast<UActorComponent>(Object))
166   Возвращает Component->GetOwner()
169 Возвращает nullptr
```

<a id="sym-506800"></a>

## UActorSequence::UnbindPossessableObjects

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 172 · function

```
void UActorSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

Передаёт управление ObjectReferences.RemoveBinding с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает ObjectReferences.RemoveBinding(ObjectId)
```

<a id="sym-506801"></a>

## UActorSequence::CreateDirectorInstance

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 177 · function

```
UObject * UActorSequence::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

AST · строки 177–193

```
179 Объявляет — AActor* Actor = CastChecked<AActor>(SharedPlaybackState->GetPlaybackContext(), ECastCheckedType::NullAllowed);
180 Если (!Actor)
182   Возвращает nullptr
186 Если (GetTypedOuter<UBlueprintGeneratedClass>() || GetTypedOuter<UActorSequenceComponent>()->GetArchetype() != GetDefault<UActorSequenceComponent>())
188   Возвращает Actor
192 Возвращает Actor->GetLevel()->GetLevelScriptActor()
```

<a id="sym-506802"></a>

## UActorSequence::GetDisplayName

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 196 · function

```
FText UActorSequence::GetDisplayName() const
```

AST · строки 196–219

```
198 Объявляет — UActorSequenceComponent* Component = GetTypedOuter<UActorSequenceComponent>();
200 Если (Component)
202   Объявляет — FString OwnerName;
204   Если (UBlueprint* Blueprint = GetParentBlueprint())
206     Записывает в OwnerName значение Blueprint->GetName()
208   Иначе
208     Если (AActor* Owner = Component->GetOwner())
210       Записывает в OwnerName значение Owner->GetActorLabel()
213   Возвращает OwnerName.IsEmpty() ? FText::FromName(Component->GetFName()) : FText::Format(NSLOCTEXT("ActorSequence", "DisplayName", "{0} ({1})"), FText::FromName(Component->GetFName()), FText::FromString(OwnerName))
218 Возвращает UMovieSceneSequence::GetDisplayName()
```

<a id="sym-506803"></a>

## UActorSequence::IsTrackSupportedImpl

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequence.cpp, строка 222 · function

```
ETrackSupport UActorSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 222–234

```
224 Если (InTrackClass == UMovieSceneAudioTrack::StaticClass() || InTrackClass == UMovieSceneEventTrack::StaticClass() || InTrackClass == UMovieSceneMaterialParameterCollectionTrack::StaticClass() || InTrackClass == UMovieSceneSkeletalAnimationTrack::StaticClass() || InTrackClass == UMovieSceneTimeWarpTrack::StaticClass())
230   Возвращает ETrackSupport::Supported
233 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-506804"></a>

## UActorSequenceComponent::UActorSequenceComponent

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 9 · function

```
UActorSequenceComponent::UActorSequenceComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–19

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в PrimaryComponentTick.bCanEverTick значение true
14 Если (HasAnyFlags(RF_ClassDefaultObject) || GetArchetype() == GetDefault<UActorSequenceComponent>())
16   Записывает в Sequence значение ObjectInitializer.CreateDefaultSubobject<UActorSequence>(this, "Sequence")
17   Вызывает Sequence->SetFlags(RF_Public | RF_Transactional)
```

<a id="sym-506805"></a>

## UActorSequenceComponent::PlaySequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 21 · function

```
void UActorSequenceComponent::PlaySequence()
```

AST · строки 21–27

```
23 Если (SequencePlayer != nullptr)
25   Вызывает SequencePlayer->Play()
```

<a id="sym-506806"></a>

## UActorSequenceComponent::PlaySequenceReverse

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 29 · function

```
void UActorSequenceComponent::PlaySequenceReverse()
```

AST · строки 29–35

```
31 Если (SequencePlayer != nullptr)
33   Вызывает SequencePlayer->PlayReverse()
```

<a id="sym-506807"></a>

## UActorSequenceComponent::PauseSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 37 · function

```
void UActorSequenceComponent::PauseSequence()
```

AST · строки 37–43

```
39 Если (SequencePlayer != nullptr)
41   Вызывает SequencePlayer->Pause()
```

<a id="sym-506808"></a>

## UActorSequenceComponent::StopSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 45 · function

```
void UActorSequenceComponent::StopSequence()
```

AST · строки 45–51

```
47 Если (SequencePlayer != nullptr)
49   Вызывает SequencePlayer->Stop()
```

<a id="sym-506809"></a>

## UActorSequenceComponent::PostInitProperties

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 53 · function

```
void UActorSequenceComponent::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Super::PostInitProperties()
```

<a id="sym-506810"></a>

## UActorSequenceComponent::BeginPlay

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 58 · function

```
void UActorSequenceComponent::BeginPlay()
```

AST · строки 58–79

```
60 Вызывает Super::BeginPlay()
62 Если (Sequence != nullptr)
64   Записывает в SequencePlayer значение NewObject<UActorSequencePlayer>(this, "SequencePlayer")
66   Вызывает SequencePlayer->SetPlaybackClient(this)
70   Вызывает SequencePlayer->InitializeForTick(this)
72   Вызывает SequencePlayer->Initialize(Sequence, PlaybackSettings)
74   Если (PlaybackSettings.bAutoPlay)
76     Вызывает SequencePlayer->Play()
```

<a id="sym-506811"></a>

## UActorSequenceComponent::EndPlay

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 81 · function

```
void UActorSequenceComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 81–92

```
83 Если (SequencePlayer)
87   Вызывает SequencePlayer->Stop()
88   Вызывает SequencePlayer->TearDown()
91 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-506812"></a>

## UActorSequenceComponent::TickComponent

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 94 · function

```
void UActorSequenceComponent::TickComponent(float DeltaSeconds,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

Передаёт управление Super::TickComponent с аргументами DeltaSeconds, TickType, ThisTickFunction. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Super::TickComponent(DeltaSeconds, TickType, ThisTickFunction)
```

<a id="sym-506813"></a>

## UActorSequenceComponent::PostLoad

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceComponent.cpp, строка 99 · function

```
void UActorSequenceComponent::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–103

```
101 Вызывает Super::PostLoad()
```

<a id="sym-506814"></a>

## FActorSequenceObjectReference::CreateForComponent

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceObjectReference.cpp, строка 9 · function

```
FActorSequenceObjectReference FActorSequenceObjectReference::CreateForComponent(UActorComponent * InComponent)
```

AST · строки 9–44

```
11 Вызывает check(InComponent)
13 Объявляет — FActorSequenceObjectReference NewReference;
14 Записывает в NewReference.Type значение EActorSequenceObjectReferenceType::Component
16 Объявляет — AActor* Actor = InComponent->GetOwner();
17 Если (Actor)
19   Записывает в NewReference.PathToComponent значение InComponent->GetPathName(Actor)
20   Возвращает NewReference
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Объявляет — UBlueprintGeneratedClass* GeneratedClass = InComponent->GetTypedOuter<UBlueprintGeneratedClass>();
25   Если (GeneratedClass && GeneratedClass->SimpleConstructionScript)
27     Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(GeneratedClass->ClassGeneratedBy);
28     Если (Blueprint)
30       Перебор — for (USCS_Node* Node : GeneratedClass->SimpleConstructionScript->GetAllNodes())
32         Если (Node->ComponentTemplate == InComponent)
34           Записывает в NewReference.PathToComponent значение Node->GetVariableName().ToString()
35           Возвращает NewReference
42 Вызывает ensureMsgf(false, TEXT("Unable to find parent actor for component. Reference will be unresolvable."))
43 Возвращает NewReference
```

<a id="sym-506815"></a>

## FActorSequenceObjectReference::CreateForActor

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceObjectReference.cpp, строка 46 · function

```
FActorSequenceObjectReference FActorSequenceObjectReference::CreateForActor(AActor * InActor,AActor * ContextActor)
```

AST · строки 46–59

```
48 Если (InActor == ContextActor)
50   Возвращает CreateForContextActor()
53 Объявляет — FActorSequenceObjectReference NewReference;
54 Вызывает check(InActor && ContextActor && InActor->GetLevel() == ContextActor->GetLevel())
56 Записывает в NewReference.Type значение EActorSequenceObjectReferenceType::ExternalActor
57 Записывает в NewReference.ActorId значение FLazyObjectPtr(InActor).GetUniqueID().GetGuid()
58 Возвращает NewReference
```

<a id="sym-506816"></a>

## FActorSequenceObjectReference::CreateForContextActor

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceObjectReference.cpp, строка 61 · function

```
FActorSequenceObjectReference FActorSequenceObjectReference::CreateForContextActor()
```

AST · строки 61–66

```
63 Объявляет — FActorSequenceObjectReference NewReference;
64 Записывает в NewReference.Type значение EActorSequenceObjectReferenceType::ContextActor
65 Возвращает NewReference
```

<a id="sym-506817"></a>

## FActorSequenceObjectReference::Resolve

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceObjectReference.cpp, строка 68 · function

```
UObject * FActorSequenceObjectReference::Resolve(AActor * SourceActor) const
```

AST · строки 68–110

```
70 Вызывает check(SourceActor)
72 Выбор ветви — switch(Type)
74   Ветка EActorSequenceObjectReferenceType::ContextActor
75     Возвращает SourceActor
77   Ветка EActorSequenceObjectReferenceType::ExternalActor
78     Если (ActorId.IsValid())
81       Объявляет — int32 PIEInstanceID = SourceActor->GetOutermost()->GetPIEInstanceID();
82       Объявляет — FUniqueObjectGuid FixedUpId(ActorId);
83       Если (PIEInstanceID != -1)
85         Записывает в FixedUpId значение FixedUpId.FixupForPIE(PIEInstanceID)
88       Объявляет — FLazyObjectPtr LazyPtr;
89       Записывает в LazyPtr значение FixedUpId
91       Если (AActor* FoundActor = Cast<AActor>(LazyPtr.Get()))
93         Если (FoundActor->GetLevel() == SourceActor->GetLevel())
95           Возвращает FoundActor
99     Выходит из ближайшего цикла или switch — break;
101   Ветка EActorSequenceObjectReferenceType::Component
102     Если (!PathToComponent.IsEmpty())
104       Возвращает FindObject<UActorComponent>(SourceActor, *PathToComponent)
106     Выходит из ближайшего цикла или switch — break;
109 Возвращает nullptr
```

<a id="sym-506818"></a>

## FActorSequenceObjectReferenceMap::HasBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceObjectReference.cpp, строка 112 · function

```
bool FActorSequenceObjectReferenceMap::HasBinding(const FGuid & ObjectId) const
```

Возвращает результат BindingIds.Contains с аргументами ObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает BindingIds.Contains(ObjectId)
```

<a id="sym-506819"></a>

## FActorSequenceObjectReferenceMap::RemoveBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceObjectReference.cpp, строка 117 · function

```
void FActorSequenceObjectReferenceMap::RemoveBinding(const FGuid & ObjectId)
```

AST · строки 117–125

```
119 Объявляет — int32 Index = BindingIds.IndexOfByKey(ObjectId);
120 Если (Index != INDEX_NONE)
122   Вызывает BindingIds.RemoveAtSwap(Index, EAllowShrinking::No)
123   Вызывает References.RemoveAtSwap(Index, EAllowShrinking::No)
```

<a id="sym-506820"></a>

## FActorSequenceObjectReferenceMap::CreateBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceObjectReference.cpp, строка 127 · function

```
void FActorSequenceObjectReferenceMap::CreateBinding(const FGuid & ObjectId,const FActorSequenceObjectReference & ObjectReference)
```

AST · строки 127–139

```
129 Объявляет — int32 ExistingIndex = BindingIds.IndexOfByKey(ObjectId);
130 Если (ExistingIndex == INDEX_NONE)
132   Записывает в ExistingIndex значение BindingIds.Num()
134   Вызывает BindingIds.Add(ObjectId)
135   Вызывает References.AddDefaulted()
138 Вызывает References[ExistingIndex].Array.AddUnique(ObjectReference)
```

<a id="sym-506821"></a>

## FActorSequenceObjectReferenceMap::ResolveBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequenceObjectReference.cpp, строка 141 · function

```
void FActorSequenceObjectReferenceMap::ResolveBinding(const FGuid & ObjectId,AActor * SourceActor,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 141–156

```
143 Объявляет — int32 Index = BindingIds.IndexOfByKey(ObjectId);
144 Если (Index == INDEX_NONE)
146   Завершает вызов без значения
149 Перебор — for (const FActorSequenceObjectReference& Reference : References[Index].Array)
151   Если (UObject* Object = Reference.Resolve(SourceActor))
153     Вызывает OutObjects.Add(Object)
```

<a id="sym-506822"></a>

## UActorSequencePlayer::GetPlaybackContext

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequencePlayer.cpp, строка 11 · function

```
UObject * UActorSequencePlayer::GetPlaybackContext() const
```

AST · строки 11–29

```
13 Объявляет — UActorSequence* ActorSequence = CastChecked<UActorSequence>(Sequence);
14 Если (ActorSequence)
16   Если (AActor* Actor = ActorSequence->GetTypedOuter<AActor>())
18     Возвращает Actor
20   Ветка препроцессора — #if WITH_EDITOR
21     Вложенное определение — else if (UBlueprintGeneratedClass* GeneratedClass = ActorSequence->GetTypedOuter<UBlueprintGeneratedClass>())
28 Возвращает nullptr
```

<a id="sym-506823"></a>

## UActorSequencePlayer::GetEventContexts

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Private/ActorSequencePlayer.cpp, строка 31 · function

```
TArray<UObject * > UActorSequencePlayer::GetEventContexts() const
```

AST · строки 31–39

```
33 Объявляет — TArray<UObject*> Contexts;
34 Если (UObject* PlaybackContext = GetPlaybackContext())
36   Вызывает Contexts.Add(PlaybackContext)
38 Возвращает Contexts
```

<a id="sym-506824"></a>

## UActorSequence::UActorSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 22 · prototype

```
UE_API UActorSequence::UActorSequence(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0507.md#sym-506791)

<a id="sym-506825"></a>

## UActorSequence::BindPossessableObject

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 25 · prototype

```
UE_API void UActorSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-0507.md#sym-506795)

Комментарий исходника

```
~ UMovieSceneSequence interface
```

<a id="sym-506826"></a>

## UActorSequence::CanPossessObject

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 26 · prototype

```
UE_API bool UActorSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506796)

<a id="sym-506827"></a>

## UActorSequence::LocateBoundObjects

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 27 · prototype

```
UE_API void UActorSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506797)

<a id="sym-506828"></a>

## UActorSequence::GetMovieScene

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 28 · prototype

```
UE_API UMovieScene * UActorSequence::GetMovieScene() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506798)

<a id="sym-506829"></a>

## UActorSequence::GetParentObject

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 29 · prototype

```
UE_API UObject * UActorSequence::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506799)

<a id="sym-506830"></a>

## UActorSequence::UnbindPossessableObjects

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 30 · prototype

```
UE_API void UActorSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0507.md#sym-506800)

<a id="sym-506831"></a>

## UActorSequence::UnbindObjects

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 31 · function

```
void UActorSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-506832"></a>

## UActorSequence::UnbindInvalidObjects

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 32 · function

```
void UActorSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-506833"></a>

## UActorSequence::CreateDirectorInstance

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 33 · prototype

```
UE_API UObject * UActorSequence::CreateDirectorInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-0507.md#sym-506801)

<a id="sym-506834"></a>

## UActorSequence::GetDisplayName

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 36 · prototype

```
UE_API FText UActorSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506802)

<a id="sym-506835"></a>

## UActorSequence::IsTrackSupportedImpl

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 37 · prototype

```
UE_API ETrackSupport UActorSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506803)

<a id="sym-506836"></a>

## UActorSequence::GetParentBlueprint

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 41 · prototype

```
UE_API UBlueprint * UActorSequence::GetParentBlueprint() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506793)

<a id="sym-506837"></a>

## UActorSequence::IsEditable

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 44 · prototype

```
UE_API bool UActorSequence::IsEditable() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506792)

<a id="sym-506838"></a>

## UActorSequence::PostInitProperties

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 49 · prototype

```
UE_API void UActorSequence::PostInitProperties()
```

[Разбор связанной реализации](symbols-0507.md#sym-506794)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-506839"></a>

## UActorSequence::DECLARE_EVENT_OneParam

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequence.h, строка 65 · function

```
UActorSequence::DECLARE_EVENT_OneParam(UActorSequence,FOnInitialize,UActorSequence *)
```

Границы Ctags · строки 65–66

```
66 Возвращает OnInitializeSequenceEvent
```

<a id="sym-506840"></a>

## UActorSequenceComponent::UActorSequenceComponent

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 26 · prototype

```
UE_API UActorSequenceComponent::UActorSequenceComponent(const FObjectInitializer & Init)
```

[Разбор связанной реализации](symbols-0507.md#sym-506804)

<a id="sym-506841"></a>

## UActorSequenceComponent::GetSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 28 · function

```
UActorSequence * UActorSequenceComponent::GetSequence() const
```

AST · строки 28–31

```
30 Возвращает Sequence
```

<a id="sym-506842"></a>

## UActorSequenceComponent::GetSequencePlayer

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 33 · function

```
UActorSequencePlayer * UActorSequenceComponent::GetSequencePlayer() const
```

AST · строки 33–36

```
35 Возвращает SequencePlayer
```

<a id="sym-506843"></a>

## UActorSequenceComponent::PlaySequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 40 · prototype

```
UE_API void UActorSequenceComponent::PlaySequence()
```

[Разбор связанной реализации](symbols-0507.md#sym-506805)

Комментарий исходника

```
Calls the Play function on the SequencePlayer if its valid.
```

<a id="sym-506844"></a>

## UActorSequenceComponent::PlaySequenceReverse

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 44 · prototype

```
UE_API void UActorSequenceComponent::PlaySequenceReverse()
```

[Разбор связанной реализации](symbols-0507.md#sym-506806)

Комментарий исходника

```
Calls the PlayReverse function on the SequencePlayer if its valid.
```

<a id="sym-506845"></a>

## UActorSequenceComponent::PauseSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 48 · prototype

```
UE_API void UActorSequenceComponent::PauseSequence()
```

[Разбор связанной реализации](symbols-0507.md#sym-506807)

Комментарий исходника

```
Calls the Pause function on the SequencePlayer if its valid.
```

<a id="sym-506846"></a>

## UActorSequenceComponent::StopSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 52 · prototype

```
UE_API void UActorSequenceComponent::StopSequence()
```

[Разбор связанной реализации](symbols-0507.md#sym-506808)

Комментарий исходника

```
Calls the Stop function on the SequencePlayer if its valid.
```

<a id="sym-506847"></a>

## UActorSequenceComponent::PostInitProperties

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 55 · prototype

```
UE_API void UActorSequenceComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0507.md#sym-506809)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-506848"></a>

## UActorSequenceComponent::BeginPlay

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 56 · prototype

```
UE_API void UActorSequenceComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0507.md#sym-506810)

<a id="sym-506849"></a>

## UActorSequenceComponent::EndPlay

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 57 · prototype

```
UE_API void UActorSequenceComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0507.md#sym-506811)

<a id="sym-506850"></a>

## UActorSequenceComponent::TickComponent

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 58 · prototype

```
UE_API void UActorSequenceComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0507.md#sym-506812)

<a id="sym-506851"></a>

## UActorSequenceComponent::PostLoad

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceComponent.h, строка 61 · prototype

```
UE_API void UActorSequenceComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0507.md#sym-506813)

Комментарий исходника

```
UObject interface
```

<a id="sym-506852"></a>

## FActorSequenceObjectReference::FActorSequenceObjectReference

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 32 · function

```
FActorSequenceObjectReference::FActorSequenceObjectReference()
```

AST · строки 32–34

```
33 Инициализирует — : Type(EActorSequenceObjectReferenceType::ContextActor)
34 Пустое тело функции.
```

<a id="sym-506853"></a>

## FActorSequenceObjectReference::CreateForComponent

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 41 · prototype

```
FActorSequenceObjectReference FActorSequenceObjectReference::CreateForComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0507.md#sym-506814)

Комментарий исходника

```
Generates a new reference to an object within a given context.

@param InComponent The component to create a reference for
```

<a id="sym-506854"></a>

## FActorSequenceObjectReference::CreateForActor

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 48 · prototype

```
FActorSequenceObjectReference FActorSequenceObjectReference::CreateForActor(AActor * InActor,AActor * ResolutionContext)
```

[Разбор связанной реализации](symbols-0507.md#sym-506815)

Комментарий исходника

```
Generates a new reference to an object within a given context.

@param InActor The actor to create a reference for
```

<a id="sym-506855"></a>

## FActorSequenceObjectReference::CreateForContextActor

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 53 · prototype

```
FActorSequenceObjectReference FActorSequenceObjectReference::CreateForContextActor()
```

[Разбор связанной реализации](symbols-0507.md#sym-506816)

Комментарий исходника

```
Generates a new reference to the root actor.
```

<a id="sym-506856"></a>

## FActorSequenceObjectReference::IsValid

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 58 · function

```
bool FActorSequenceObjectReference::IsValid() const
```

AST · строки 58–61

```
60 Возвращает ActorId.IsValid() || !PathToComponent.IsEmpty()
```

<a id="sym-506857"></a>

## FActorSequenceObjectReference::Resolve

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 68 · prototype

```
UObject * FActorSequenceObjectReference::Resolve(AActor * SourceActor) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506817)

Комментарий исходника

```
Resolve this reference from the specified source actor

@return The object
```

<a id="sym-506858"></a>

## operator ==

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 73 · function

```
bool operator ==(const FActorSequenceObjectReference & A,const FActorSequenceObjectReference & B)
```

AST · строки 73–76

```
75 Возвращает A.ActorId == B.ActorId && A.PathToComponent == B.PathToComponent
```

<a id="sym-506859"></a>

## FActorSequenceObjectReferenceMap::HasBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 111 · prototype

```
bool FActorSequenceObjectReferenceMap::HasBinding(const FGuid & ObjectId) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506818)

Комментарий исходника

```
Check whether this map has a binding for the specified object id
@return true if this map contains a binding for the id, false otherwise
```

<a id="sym-506860"></a>

## FActorSequenceObjectReferenceMap::RemoveBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 118 · prototype

```
void FActorSequenceObjectReferenceMap::RemoveBinding(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0507.md#sym-506819)

Комментарий исходника

```
Remove a binding for the specified ID

@param ObjectId	The ID to remove
```

<a id="sym-506861"></a>

## FActorSequenceObjectReferenceMap::CreateBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 126 · prototype

```
void FActorSequenceObjectReferenceMap::CreateBinding(const FGuid & ObjectId,const FActorSequenceObjectReference & ObjectReference)
```

[Разбор связанной реализации](symbols-0507.md#sym-506820)

Комментарий исходника

```
Create a binding for the specified ID

@param ObjectId				The ID to associate the component with
@param ObjectReference	The component reference to bind
```

<a id="sym-506862"></a>

## FActorSequenceObjectReferenceMap::ResolveBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequenceObjectReference.h, строка 135 · prototype

```
void FActorSequenceObjectReferenceMap::ResolveBinding(const FGuid & ObjectId,AActor * ParentActor,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506821)

Комментарий исходника

```
Resolve a binding for the specified ID using a given context

@param ObjectId		The ID to associate the object with
@param ParentActor	The parent actor to resolve within
@param OutObjects	Container to populate with bound components
```

<a id="sym-506863"></a>

## UActorSequencePlayer::GetPlaybackContext

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequencePlayer.h, строка 25 · prototype

```
UE_API UObject * UActorSequencePlayer::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506822)

Комментарий исходника

```
~ IMovieScenePlayer interface
```

<a id="sym-506864"></a>

## UActorSequencePlayer::GetEventContexts

Plugins/MovieScene/ActorSequence/Source/ActorSequence/Public/ActorSequencePlayer.h, строка 26 · prototype

```
UE_API TArray<UObject * > UActorSequencePlayer::GetEventContexts() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506823)

<a id="sym-506865"></a>

## SActorSequenceEditorWidgetWrapper::~SActorSequenceEditorWidgetWrapper

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 24 · function

```
SActorSequenceEditorWidgetWrapper::~SActorSequenceEditorWidgetWrapper()
```

Передаёт управление FCoreUObjectDelegates::OnObjectsReplaced.Remove с аргументами OnObjectsReplacedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove(OnObjectsReplacedHandle)
```

<a id="sym-506866"></a>

## SActorSequenceEditorWidgetWrapper::Construct

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 29 · function

```
void SActorSequenceEditorWidgetWrapper::Construct(const FArguments & InArgs,TWeakObjectPtr<UActorSequenceComponent> InSequenceComponent)
```

AST · строки 29–37

```
31 Вызывает SActorSequenceEditorWidget::Construct(InArgs, nullptr)
33 Записывает в WeakSequenceComponent значение InSequenceComponent
34 Вызывает AssignSequence(GetActorSequence())
36 Записывает в OnObjectsReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &SActorSequenceEditorWidgetWrapper::OnObjectsReplaced)
```

<a id="sym-506867"></a>

## SActorSequenceEditorWidgetWrapper::GetActorSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 41 · function

```
UActorSequence * SActorSequenceEditorWidgetWrapper::GetActorSequence() const
```

AST · строки 41–45

```
43 Объявляет — UActorSequenceComponent* SequenceComponent = WeakSequenceComponent.Get();
44 Возвращает SequenceComponent ? SequenceComponent->GetSequence() : nullptr
```

<a id="sym-506868"></a>

## SActorSequenceEditorWidgetWrapper::OnObjectsReplaced

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 47 · function

```
void SActorSequenceEditorWidgetWrapper::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 47–57

```
49 Объявляет — UActorSequenceComponent* Component = WeakSequenceComponent.Get(true);
51 Объявляет — UActorSequenceComponent* NewSequenceComponent = Component ? Cast<UActorSequenceComponent>(ReplacementMap.FindRef(Component)) : nullptr;
52 Если (NewSequenceComponent)
54   Записывает в WeakSequenceComponent значение NewSequenceComponent
55   Вызывает AssignSequence(GetActorSequence())
```

<a id="sym-506869"></a>

## FActorSequenceComponentCustomization::MakeInstance

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 65 · function

```
TSharedRef<IDetailCustomization> FActorSequenceComponentCustomization::MakeInstance()
```

AST · строки 65–68

```
67 Возвращает MakeShared<FActorSequenceComponentCustomization>()
```

<a id="sym-506870"></a>

## FActorSequenceComponentCustomization::CustomizeDetails

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 70 · function

```
void FActorSequenceComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 70–146

```
72 Записывает в PropertyUtilities значение DetailBuilder.GetPropertyUtilities()
74 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
75 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
76 Если (Objects.Num() != 1)
79   Завершает вызов без значения
82 Записывает в WeakSequenceComponent значение Cast<UActorSequenceComponent>(Objects[0].Get())
83 Если (!WeakSequenceComponent.Get())
85   Завершает вызов без значения
88 Объявляет — TSharedPtr<FTabManager> HostTabManager;
89 Если (TSharedPtr<const IDetailsView> DetailsView = DetailBuilder.GetDetailsViewSharedPtr())
91   Записывает в HostTabManager значение DetailsView->GetHostTabManager()
94 Вызывает DetailBuilder.HideProperty("Sequence")
96 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Sequence", FText(), ECategoryPriority::Important);
98 Объявляет — bool bIsExternalTabAlreadyOpened = false;
100 Если (HostTabManager.IsValid() && HostTabManager->HasTabSpawner(SequenceTabId))
102   Записывает в WeakTabManager значение HostTabManager
104   Объявляет — TSharedPtr<SDockTab> ExistingTab = HostTabManager->FindExistingLiveTab(SequenceTabId);
105   Если (ExistingTab.IsValid())
107     Объявляет — UActorSequence* ThisSequence = GetActorSequence();
109     Объявляет — auto SequencerWidget = StaticCastSharedRef<SActorSequenceEditorWidget>(ExistingTab->GetContent());
110     Записывает в bIsExternalTabAlreadyOpened значение ThisSequence && SequencerWidget->GetSequence() == ThisSequence
113   Операция — Category.AddCustomRow(FText()) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("SequenceValueText", "Sequence")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SButton) .OnClicked(this, &FActorSequenceComponentCustomization::InvokeSequencer) [ SNew(STextBlock) .Text(bIsExternalTabAlreadyOpened ? LOCTEXT("FocusSequenceTabButtonText", "Focus Tab") : LOCTEXT("OpenSequenceTabButtonText", "Open in Tab")) .Font(DetailBuilder.GetDetailFont()) ] ]
133 Если (GetActorSequence() && !GetActorSequence()->GetParentBlueprint() && !bIsExternalTabAlreadyOpened)
135   Операция — Category.AddCustomRow(FText()) .WholeRowContent() .MaxDesiredWidth(TOptional<float>()) [ SAssignNew(InlineSequencer, SBox) .HeightOverride(300) [ SNew(SActorSequenceEditorWidgetWrapper, WeakSequenceComponent) ] ]
```

<a id="sym-506871"></a>

## FActorSequenceComponentCustomization::InvokeSequencer

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 148 · function

```
FReply FActorSequenceComponentCustomization::InvokeSequencer()
```

AST · строки 148–187

```
150 Объявляет — TSharedPtr<FTabManager> TabManager = WeakTabManager.Pin();
151 Если (TabManager.IsValid() && TabManager->HasTabSpawner(SequenceTabId))
153   Если (TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(SequenceTabId))
157     Объявляет — TWeakPtr<IPropertyUtilities> WeakUtilities = PropertyUtilities;
158     Объявляет — auto OnClosed = [WeakUtilities](TSharedRef<SDockTab>) { TSharedPtr<IPropertyUtilities> PinnedPropertyUtilities = WeakUtilities.Pin(); if (PinnedPropertyUtilities.IsValid()) { PinnedPropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(PinnedPropertyUtilities.ToSharedRef(), &IPropertyUtilities::ForceRefresh)); } };
167     Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda(OnClosed))
171     Если (InlineSequencer.IsValid())
173       Вызывает Tab->SetContent(InlineSequencer->GetChildren()->GetChildAt(0))
174       Вызывает InlineSequencer->SetContent(SNullWidget::NullWidget)
175       Вызывает InlineSequencer->SetVisibility(EVisibility::Collapsed)
177     Иначе
179       Вызывает StaticCastSharedRef<SActorSequenceEditorWidget>(Tab->GetContent())->AssignSequence(GetActorSequence())
184 Вызывает PropertyUtilities->ForceRefresh()
186 Возвращает FReply::Handled()
```

<a id="sym-506872"></a>

## FActorSequenceComponentCustomization::InvokeSequencer::__anond11f24150102

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 159 · function

```
FActorSequenceComponentCustomization::InvokeSequencer::__anond11f24150102(TSharedRef<SDockTab>)
```

Лямбда AST · строки 159–165

```
158 Захват лямбды — [WeakUtilities]
160 Объявляет — TSharedPtr<IPropertyUtilities> PinnedPropertyUtilities = WeakUtilities.Pin();
161 Если (PinnedPropertyUtilities.IsValid())
163   Вызывает PinnedPropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(PinnedPropertyUtilities.ToSharedRef(), &IPropertyUtilities::ForceRefresh))
```

<a id="sym-506873"></a>

## FActorSequenceComponentCustomization::GetActorSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.cpp, строка 189 · function

```
UActorSequence * FActorSequenceComponentCustomization::GetActorSequence() const
```

AST · строки 189–193

```
191 Объявляет — UActorSequenceComponent* SequenceComponent = WeakSequenceComponent.Get();
192 Возвращает SequenceComponent ? SequenceComponent->GetSequence() : nullptr
```

<a id="sym-506874"></a>

## FActorSequenceComponentCustomization::MakeInstance

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FActorSequenceComponentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0507.md#sym-506869)

<a id="sym-506875"></a>

## FActorSequenceComponentCustomization::CustomizeDetails

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.h, строка 24 · prototype

```
void FActorSequenceComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0507.md#sym-506870)

<a id="sym-506876"></a>

## FActorSequenceComponentCustomization::InvokeSequencer

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.h, строка 28 · prototype

```
FReply FActorSequenceComponentCustomization::InvokeSequencer()
```

[Разбор связанной реализации](symbols-0507.md#sym-506871)

<a id="sym-506877"></a>

## FActorSequenceComponentCustomization::GetActorSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceComponentCustomization.h, строка 29 · prototype

```
UActorSequence * FActorSequenceComponentCustomization::GetActorSequence() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506873)

<a id="sym-506878"></a>

## FActorSequenceEditorTabBinding::FActorSequenceEditorTabBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 30 · function

```
FActorSequenceEditorTabBinding::FActorSequenceEditorTabBinding()
```

AST · строки 30–39

```
32 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
33 Записывает в BlueprintEditorTabSpawnerHandle значение BlueprintEditorModule.OnRegisterTabsForEditor().AddRaw(this, &FActorSequenceEditorTabBinding::RegisterBlueprintEditorTab)
34 Записывает в BlueprintEditorLayoutExtensionHandle значение BlueprintEditorModule.OnRegisterLayoutExtensions().AddRaw(this, &FActorSequenceEditorTabBinding::RegisterBlueprintEditorLayout)
36 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
37 Записывает в LevelEditorTabSpawnerHandle значение LevelEditor.OnRegisterTabs().AddRaw(this, &FActorSequenceEditorTabBinding::RegisterLevelEditorTab)
38 Записывает в LevelEditorLayoutExtensionHandle значение LevelEditor.OnRegisterLayoutExtensions().AddRaw(this, &FActorSequenceEditorTabBinding::RegisterLevelEditorLayout)
```

<a id="sym-506879"></a>

## FActorSequenceEditorTabBinding::RegisterLevelEditorLayout

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 41 · function

```
void FActorSequenceEditorTabBinding::RegisterLevelEditorLayout(FLayoutExtender & Extender)
```

AST · строки 41–44

```
43 Вызывает Extender.ExtendLayout(FTabId("ContentBrowserTab1"), ELayoutExtensionPosition::Before, FTabManager::FTab(FName("EmbeddedSequenceID"), ETabState::ClosedTab))
```

<a id="sym-506880"></a>

## FActorSequenceEditorTabBinding::RegisterBlueprintEditorLayout

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 46 · function

```
void FActorSequenceEditorTabBinding::RegisterBlueprintEditorLayout(FLayoutExtender & Extender)
```

AST · строки 46–49

```
48 Вызывает Extender.ExtendLayout(FBlueprintEditorTabs::CompilerResultsID, ELayoutExtensionPosition::Before, FTabManager::FTab(FName("EmbeddedSequenceID"), ETabState::ClosedTab))
```

<a id="sym-506881"></a>

## FActorSequenceEditorTabBinding::RegisterBlueprintEditorTab

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 51 · function

```
void FActorSequenceEditorTabBinding::RegisterBlueprintEditorTab(FWorkflowAllowedTabSet & TabFactories,FName InModeName,TSharedPtr<FBlueprintEditor> BlueprintEditor)
```

AST · строки 51–54

```
53 Вызывает TabFactories.RegisterFactory(MakeShared<FActorSequenceEditorSummoner>(BlueprintEditor))
```

<a id="sym-506882"></a>

## FActorSequenceEditorTabBinding::RegisterLevelEditorTab

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 56 · function

```
void FActorSequenceEditorTabBinding::RegisterLevelEditorTab(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 56–72

```
58 Объявляет — auto SpawnTab = [](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { TSharedRef<SActorSequenceEditorWidget> Widget = SNew(SActorSequenceEditorWidget, nullptr); return SNew(SDockTab) .Label(&Widget.Get(), &SActorSequenceEditorWidget::GetDisplayLabel) [ Widget ]; };
69 Вызывает InTabManager->RegisterTabSpawner("EmbeddedSequenceID", FOnSpawnTab::CreateStatic(SpawnTab)) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetAutoGenerateMenuEntry(false)
```

<a id="sym-506883"></a>

## FActorSequenceEditorTabBinding::RegisterLevelEditorTab::__anone59ed6900102

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 59 · function

```
TSharedRef<SDockTab> FActorSequenceEditorTabBinding::RegisterLevelEditorTab::__anone59ed6900102(const FSpawnTabArgs&)
```

Лямбда AST · строки 59–67

```
58 Захват лямбды — []
60 Объявляет — TSharedRef<SActorSequenceEditorWidget> Widget = SNew(SActorSequenceEditorWidget, nullptr);
62 Возвращает SNew(SDockTab) .Label(&Widget.Get(), &SActorSequenceEditorWidget::GetDisplayLabel) [ Widget ]
```

<a id="sym-506884"></a>

## FActorSequenceEditorTabBinding::~FActorSequenceEditorTabBinding

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 74 · function

```
FActorSequenceEditorTabBinding::~FActorSequenceEditorTabBinding()
```

AST · строки 74–89

```
76 Объявляет — FBlueprintEditorModule* BlueprintEditorModule = FModuleManager::GetModulePtr<FBlueprintEditorModule>("Kismet");
77 Если (BlueprintEditorModule)
79   Вызывает BlueprintEditorModule->OnRegisterTabsForEditor().Remove(BlueprintEditorTabSpawnerHandle)
80   Вызывает BlueprintEditorModule->OnRegisterLayoutExtensions().Remove(BlueprintEditorLayoutExtensionHandle)
83 Объявляет — FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
84 Если (LevelEditor)
86   Вызывает LevelEditor->OnRegisterTabs().Remove(LevelEditorTabSpawnerHandle)
87   Вызывает LevelEditor->OnRegisterLayoutExtensions().Remove(LevelEditorLayoutExtensionHandle)
```

<a id="sym-506885"></a>

## FActorSequenceEditorModule::FActorSequenceEditorModule

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 107 · function

```
FActorSequenceEditorModule::FActorSequenceEditorModule()
```

AST · строки 107–110

```
108 Инициализирует — : Settings(nullptr)
109 Пустое тело функции.
```

<a id="sym-506886"></a>

## FActorSequenceEditorModule::StartupModule

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 112 · function

```
void FActorSequenceEditorModule::StartupModule()
```

AST · строки 112–124

```
115 Вызывает FActorSequenceEditorStyle::Get()
117 Записывает в BlueprintEditorTabBinding значение MakeShared<FActorSequenceEditorTabBinding>()
118 Вызывает RegisterCustomizations()
119 Вызывает RegisterSettings()
120 Записывает в OnInitializeSequenceHandle значение UActorSequence::OnInitializeSequence().AddStatic(FActorSequenceEditorModule::OnInitializeSequence)
122 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
123 Записывает в SequenceEditorHandle значение SequencerModule.RegisterSequenceEditor(UActorSequence::StaticClass(), MakeUnique<FMovieSceneSequenceEditor_ActorSequence>())
```

<a id="sym-506887"></a>

## FActorSequenceEditorModule::ShutdownModule

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 126 · function

```
void FActorSequenceEditorModule::ShutdownModule()
```

AST · строки 126–139

```
128 Вызывает UActorSequence::OnInitializeSequence().Remove(OnInitializeSequenceHandle)
129 Вызывает UnregisterCustomizations()
130 Вызывает UnregisterSettings()
132 Объявляет — ISequencerModule* SequencerModule = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
133 Если (SequencerModule)
135   Вызывает SequencerModule->UnregisterSequenceEditor(SequenceEditorHandle)
138 Записывает в BlueprintEditorTabBinding значение nullptr
```

<a id="sym-506888"></a>

## FActorSequenceEditorModule::OnInitializeSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 141 · function

```
void FActorSequenceEditorModule::OnInitializeSequence(UActorSequence * Sequence)
```

AST · строки 141–150

```
143 Объявляет — auto* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
144 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
146 Объявляет — FFrameNumber StartFrame = (ProjectSettings->DefaultStartTime * MovieScene->GetTickResolution()).RoundToFrame();
147 Объявляет — int32 Duration = (ProjectSettings->DefaultDuration * MovieScene->GetTickResolution()).RoundToFrame().Value;
149 Вызывает MovieScene->SetPlaybackRange(StartFrame, Duration)
```

<a id="sym-506889"></a>

## FActorSequenceEditorModule::RegisterCustomizations

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 153 · function

```
void FActorSequenceEditorModule::RegisterCustomizations()
```

AST · строки 153–158

```
155 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
156 Записывает в ActorSequenceComponentName значение UActorSequenceComponent::StaticClass()->GetFName()
157 Вызывает PropertyModule.RegisterCustomClassLayout("ActorSequenceComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FActorSequenceComponentCustomization::MakeInstance))
```

<a id="sym-506890"></a>

## FActorSequenceEditorModule::UnregisterCustomizations

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 161 · function

```
void FActorSequenceEditorModule::UnregisterCustomizations()
```

AST · строки 161–168

```
163 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
164 Если (PropertyModule)
166   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(ActorSequenceComponentName)
```

<a id="sym-506891"></a>

## FActorSequenceEditorModule::RegisterSettings

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 171 · function

```
void FActorSequenceEditorModule::RegisterSettings()
```

AST · строки 171–184

```
173 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
175 Если (SettingsModule != nullptr)
177   Записывает в Settings значение USequencerSettingsContainer::GetOrCreate<USequencerSettings>(TEXT("EmbeddedActorSequenceEditor"))
179   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "EmbeddedActorSequenceEditor", LOCTEXT("EmbeddedActorSequenceEditorSettingsName", "Embedded Actor Sequence Editor"), LOCTEXT("EmbeddedActorSequenceEditorSettingsDescription", "Configure the look and feel of the Embedded Actor Sequence Editor."), Settings)
```

<a id="sym-506892"></a>

## FActorSequenceEditorModule::UnregisterSettings

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 187 · function

```
void FActorSequenceEditorModule::UnregisterSettings()
```

AST · строки 187–195

```
189 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
191 Если (SettingsModule != nullptr)
193   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "EmbeddedActorSequenceEditor")
```

<a id="sym-506893"></a>

## FActorSequenceEditorModule::AddReferencedObjects

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 198 · function

```
void FActorSequenceEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 198–204

```
200 Если (Settings)
202   Вызывает Collector.AddReferencedObject(Settings)
```

<a id="sym-506894"></a>

## FActorSequenceEditorModule::GetReferencerName

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 205 · function

```
FString FActorSequenceEditorModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FActorSequenceEditorModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает TEXT("FActorSequenceEditorModule")
```

<a id="sym-506895"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditor.cpp, строка 217 · prototype

```
IMPLEMENT_MODULE(FActorSequenceEditorModule,ActorSequenceEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-506896"></a>

## FActorSequenceEditorStyle::FActorSequenceEditorStyle

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorStyle.h, строка 15 · function

```
FActorSequenceEditorStyle::FActorSequenceEditorStyle()
```

AST · строки 15–25

```
16 Инициализирует — : FSlateStyleSet("ActorSequenceEditorStyle")
18 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
19 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("MovieScene/ActorSequence/Content"))
21 Вызывает Set("ClassIcon.ActorSequence", new FSlateImageBrush(RootToContentDir(TEXT("ActorSequence_16x.png")), Icon16x16))
22 Вызывает Set("ClassIcon.ActorSequenceComponent", new FSlateImageBrush(RootToContentDir(TEXT("ActorSequence_16x.png")), Icon16x16))
24 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-506897"></a>

## FActorSequenceEditorStyle::Get

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorStyle.h, строка 27 · function

```
FActorSequenceEditorStyle & FActorSequenceEditorStyle::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FActorSequenceEditorStyle Inst;
30 Возвращает Inst
```

<a id="sym-506898"></a>

## FActorSequenceEditorStyle::~FActorSequenceEditorStyle

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorStyle.h, строка 33 · function

```
FActorSequenceEditorStyle::~FActorSequenceEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-506899"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FOnComponentSelected,TSharedPtr<FSCSEditorTreeNode>)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComponentSelected,TSharedPtr<FSCSEditorTreeNode>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-506900"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 32 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FIsComponentValid,UActorComponent *)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsComponentValid,UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-506901"></a>

## UE::ActorSequenceEditor::Private::CreateToggleViewportSelectionEntry

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 38 · function

```
FToolMenuEntry UE::ActorSequenceEditor::Private::CreateToggleViewportSelectionEntry(TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 38–68

```
40 Возвращает FToolMenuEntry::InitDynamicEntry( "DynamicToggleViewportSelection", FNewToolMenuSectionDelegate::CreateLambda( [InWeakSequencer](FToolMenuSection& InDynamicSection) { // First attempt to use the non-context Sequencer. TSharedPtr<ISequencer> Sequencer = InWeakSequencer.Pin(); if (!Sequencer) { return; } if (!Sequencer->GetHostCapabilities().bSupportsViewportSelectability) { return; } const TSharedPtr<FUICommandList> CommandList = Sequencer->GetCommandBindings(ESequencerCommandBindings::Sequencer); FToolMenuEntry& Entry = InDynamicSection.AddMenuEntryWithCommandList( FSequencerCommands::Get().ToggleLimitViewportSelection, CommandList ); Entry.InsertPosition.Position = EToolMenuInsertType::Last; Entry.SetShowInToolbarTopLevel(true); } ) )
```

<a id="sym-506902"></a>

## UE::ActorSequenceEditor::Private::CreateToggleViewportSelectionEntry::__anonffd660fd0102

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 44 · function

```
UE::ActorSequenceEditor::Private::CreateToggleViewportSelectionEntry::__anonffd660fd0102(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 44–65

```
43 Захват лямбды — [InWeakSequencer]
46 Объявляет — TSharedPtr<ISequencer> Sequencer = InWeakSequencer.Pin();
47 Если (!Sequencer)
49   Завершает вызов без значения
52 Если (!Sequencer->GetHostCapabilities().bSupportsViewportSelectability)
54   Завершает вызов без значения
57 Объявляет — const TSharedPtr<FUICommandList> CommandList = Sequencer->GetCommandBindings(ESequencerCommandBindings::Sequencer);
60 Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddMenuEntryWithCommandList( FSequencerCommands::Get().ToggleLimitViewportSelection, CommandList );
63 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::Last
64 Вызывает Entry.SetShowInToolbarTopLevel(true)
```

<a id="sym-506903"></a>

## SComponentSelectionTree::SLATE_BEGIN_ARGS

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 76 · function

```
SComponentSelectionTree::SLATE_BEGIN_ARGS(SComponentSelectionTree)
```

AST · строки 76–76

```
76 Инициализирует — : _IsInEditMode(false)
76 Пустое тело функции.
```

<a id="sym-506904"></a>

## SComponentSelectionTree::SLATE_EVENT

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 78 · function

```
SComponentSelectionTree::SLATE_EVENT(FOnComponentSelected,OnComponentSelected)
```

Границы Ctags · строки 78–114

```
86 Записывает в bIsInEditMode значение InArgs._IsInEditMode
87 Записывает в OnComponentSelected значение InArgs._OnComponentSelected
88 Записывает в IsComponentValid значение InArgs._IsComponentValid
90 Операция — ChildSlot [ SAssignNew(TreeView, STreeView<TSharedPtr<FSCSEditorTreeNode>>) .TreeItemsSource(&RootNodes) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SComponentSelectionTree::GenerateRow) .OnGetChildren(this, &SComponentSelectionTree::OnGetChildNodes) .OnSelectionChanged(this, &SComponentSelectionTree::OnSelectionChanged) ]
100 Вызывает BuildTree(InPreviewActor)
102 Если (RootNodes.Num() == 0)
104   Операция — ChildSlot [ SNew(SBox) .Padding(FMargin(5.f)) [ SNew(STextBlock) .Text(LOCTEXT("NoValidComponentsFound", "No valid components available")) ] ]
```

<a id="sym-506905"></a>

## SComponentSelectionTree::BuildTree

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 116 · function

```
void SComponentSelectionTree::BuildTree(AActor * Actor)
```

AST · строки 116–128

```
118 Вызывает RootNodes.Reset()
119 Вызывает ObjectToNode.Reset()
121 Перебор — for (UActorComponent* Component : TInlineComponentArray<UActorComponent*>(Actor))
123   Если (IsComponentVisibleInTree(Component))
125     Вызывает FindOrAddNodeForComponent(Component)
```

<a id="sym-506906"></a>

## SComponentSelectionTree::OnSelectionChanged

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 132 · function

```
void SComponentSelectionTree::OnSelectionChanged(TSharedPtr<FSCSEditorTreeNode> InNode,ESelectInfo::Type SelectInfo)
```

Передаёт управление OnComponentSelected.ExecuteIfBound с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает OnComponentSelected.ExecuteIfBound(InNode)
```

<a id="sym-506907"></a>

## SComponentSelectionTree::OnGetChildNodes

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 137 · function

```
void SComponentSelectionTree::OnGetChildNodes(TSharedPtr<FSCSEditorTreeNode> InNodePtr,TArray<TSharedPtr<FSCSEditorTreeNode>> & OutChildren)
```

AST · строки 137–140

```
139 Записывает в OutChildren значение InNodePtr->GetChildren()
```

<a id="sym-506908"></a>

## SComponentSelectionTree::GenerateRow

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 142 · function

```
TSharedRef<ITableRow> SComponentSelectionTree::GenerateRow(TSharedPtr<FSCSEditorTreeNode> InNodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 142–176

```
144 Объявляет — const FSlateBrush* ComponentIcon = FAppStyle::GetBrush("SCS.NativeComponent");
145 Если (InNodePtr->GetComponentTemplate() != NULL)
147   Записывает в ComponentIcon значение FSlateIconFinder::FindIconBrushForClass( InNodePtr->GetComponentTemplate()->GetClass(), TEXT("SCS.Component") )
150 Объявляет — FText Label = InNodePtr->IsInheritedComponent() && !bIsInEditMode ? FText::Format(LOCTEXT("NativeComponentFormatString","{0} (Inherited)"), FText::FromString(InNodePtr->GetDisplayString())) : FText::FromString(InNodePtr->GetDisplayString());
154 Объявляет — TSharedRef<STableRow<FSCSEditorTreeNodePtrType>> Row = SNew(STableRow<FSCSEditorTreeNodePtrType>, OwnerTable).Padding(FMargin(0.f, 0.f, 0.f, 4.f));
155 Вызывает Row->SetContent( SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(ComponentIcon) .ColorAndOpacity(FSCSEditorTreeNode::GetColorTintForIcon(InNodePtr)) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2, 0, 0, 0) [ SNew(STextBlock) .Text(Label) ])
175 Возвращает Row
```

<a id="sym-506909"></a>

## SComponentSelectionTree::IsComponentVisibleInTree

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 178 · function

```
bool SComponentSelectionTree::IsComponentVisibleInTree(UActorComponent * ActorComponent) const
```

AST · строки 178–181

```
180 Возвращает !IsComponentValid.IsBound() || IsComponentValid.Execute(ActorComponent)
```

<a id="sym-506910"></a>

## SComponentSelectionTree::FindOrAddNodeForComponent

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 183 · function

```
TSharedPtr<FSCSEditorTreeNode> SComponentSelectionTree::FindOrAddNodeForComponent(UActorComponent * ActorComponent)
```

AST · строки 183–221

```
185 Если (ActorComponent->IsEditorOnly())
187   Возвращает nullptr
190 Если (TSharedPtr<FSCSEditorTreeNode>* Existing = ObjectToNode.Find(ActorComponent))
192   Возвращает *Existing
194 Иначе
194   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent))
196     Если (UActorComponent* Parent = SceneComponent->GetAttachParent())
198       Объявляет — TSharedPtr<FSCSEditorTreeNode> ParentNode = FindOrAddNodeForComponent(Parent);
200       Если (!ParentNode.IsValid())
202         Возвращает nullptr
205       Вызывает TreeView->SetItemExpansion(ParentNode, true)
207       Объявляет — TSharedPtr<FSCSEditorTreeNode> ChildNode = ParentNode->AddChildFromComponent(ActorComponent);
208       Вызывает ObjectToNode.Add(ActorComponent, ChildNode)
210       Возвращает ChildNode
214 Объявляет — TSharedPtr<FSCSEditorTreeNode> RootNode = FSCSEditorTreeNode::FactoryNodeFromComponent(ActorComponent);
215 Вызывает RootNodes.Add(RootNode)
216 Вызывает ObjectToNode.Add(ActorComponent, RootNode)
218 Вызывает TreeView->SetItemExpansion(RootNode, true)
220 Возвращает RootNode
```

<a id="sym-506911"></a>

## SActorSequenceEditorWidgetImpl::SLATE_BEGIN_ARGS

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 236 · function

```
SActorSequenceEditorWidgetImpl::SLATE_BEGIN_ARGS(SActorSequenceEditorWidgetImpl)
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-506912"></a>

## SActorSequenceEditorWidgetImpl::SLATE_END_ARGS

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 237 · prototype

```
SActorSequenceEditorWidgetImpl::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-506913"></a>

## SActorSequenceEditorWidgetImpl::Close

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 239 · function

```
void SActorSequenceEditorWidgetImpl::Close()
```

AST · строки 239–299

```
241 Если (Sequencer.IsValid())
243   Если (OnGlobalTimeChangedHandle.IsValid())
245     Вызывает Sequencer->OnGlobalTimeChanged().Remove(OnGlobalTimeChangedHandle)
247   Если (OnSelectionChangedHandle.IsValid())
249     Вызывает Sequencer->GetSelectionChangedObjectGuids().Remove(OnSelectionChangedHandle)
251   Если (OnSelectionLimitedChangedHandle.IsValid())
253     Вызывает Sequencer->OnViewportSelectionLimitedChanged().Remove(OnSelectionLimitedChangedHandle)
257   Вызывает Sequencer->SetViewportSelectionLimited(false)
259   Вызывает FLevelEditorSequencerIntegration::Get().RemoveSequencer(Sequencer.ToSharedRef())
260   Вызывает Sequencer->Close()
261   Записывает в Sequencer значение nullptr
264 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
266   Вызывает LevelEditorModule->OnMapChanged().RemoveAll(this)
269 Если (Content)
271   Вызывает Content->SetContent(SNew(STextBlock).Text(LOCTEXT("NothingSelected", "Select a sequence")))
274 Если (const TSharedPtr<FBlueprintEditor> BlueprintEditor = WeakBlueprintEditor.Pin())
276   Если (BlueprintEditor->IsHosted())
278     Объявляет — const FName CurveEditorTabName = FName(TEXT("SequencerGraphEditor"));
279     Объявляет — TSharedPtr<SDockTab> ExistingTab = WeakBlueprintEditor.Pin()->GetToolkitHost()->GetTabManager()->FindExistingLiveTab(CurveEditorTabName);
280     Если (ExistingTab)
282       Вызывает ExistingTab->RequestCloseTab()
286   Если (FEditorViewportSelectabilityBridge* SelectabilityBridge = BlueprintEditor->GetViewportSelectabilityBridge())
288     Вызывает SelectabilityBridge->OnIsViewportSelectionLimited().Unbind()
289     Вызывает SelectabilityBridge->OnGetIsObjectSelectableInViewport().Unbind()
293   Вызывает UToolMenus::Get()->UnregisterOwnerByName(UE::ActorSequenceEditor::Private::ViewportToolbarOwnerName)
296 Вызывает GEditor->UnregisterForUndo(this)
297 Вызывает GEditor->OnBlueprintPreCompile().Remove(OnBlueprintPreCompileHandle)
298 Вызывает FCoreUObjectDelegates::OnObjectPreSave.Remove(OnObjectSavedHandle)
```

<a id="sym-506914"></a>

## SActorSequenceEditorWidgetImpl::~SActorSequenceEditorWidgetImpl

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 301 · function

```
SActorSequenceEditorWidgetImpl::~SActorSequenceEditorWidgetImpl()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает Close()
```

<a id="sym-506915"></a>

## SActorSequenceEditorWidgetImpl::SpawnCurveEditorTab

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 306 · function

```
TSharedRef<SDockTab> SActorSequenceEditorWidgetImpl::SpawnCurveEditorTab(const FSpawnTabArgs &)
```

AST · строки 306–313

```
308 Возвращает SNew(SDockTab) .Label(NSLOCTEXT("Sequencer", "SequencerMainGraphEditorTitle", "Sequencer Curves")) [ SNullWidget::NullWidget ]
```

<a id="sym-506916"></a>

## SActorSequenceEditorWidgetImpl::Construct

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 315 · function

```
void SActorSequenceEditorWidgetImpl::Construct(const FArguments &,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 315–342

```
317 Записывает в OnBlueprintPreCompileHandle значение GEditor->OnBlueprintPreCompile().AddSP(this, &SActorSequenceEditorWidgetImpl::OnBlueprintPreCompile)
318 Записывает в OnObjectSavedHandle значение FCoreUObjectDelegates::OnObjectPreSave.AddSP(this, &SActorSequenceEditorWidgetImpl::OnObjectPreSave)
320 Записывает в WeakBlueprintEditor значение InBlueprintEditor
323 Объявляет — const FName CurveEditorTabName = FName(TEXT("SequencerGraphEditor"));
324 Объявляет — const FSlateIcon SequencerGraphIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCurveEditor.TabIcon");
325 Если (WeakBlueprintEditor.IsValid() && !WeakBlueprintEditor.Pin()->GetTabManager()->HasTabSpawner(CurveEditorTabName))
328   Вызывает WeakBlueprintEditor.Pin()->GetTabManager()->RegisterTabSpawner(CurveEditorTabName, FOnSpawnTab::CreateSP(this, &SActorSequenceEditorWidgetImpl::SpawnCurveEditorTab)) .SetMenuType(ETabSpawnerMenuType::Type::Hidden) .SetIcon(SequencerGraphIcon)
335 Операция — ChildSlot [ SAssignNew(Content, SBox) .MinDesiredHeight(200) ]
341 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-506917"></a>

## SActorSequenceEditorWidgetImpl::PostUndo

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 345 · function

```
void SActorSequenceEditorWidgetImpl::PostUndo(bool bSuccess)
```

AST · строки 345–351

```
347 Если (!GetActorSequence())
349   Вызывает Close()
```

<a id="sym-506918"></a>

## SActorSequenceEditorWidgetImpl::GetDisplayLabel

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 353 · function

```
FText SActorSequenceEditorWidgetImpl::GetDisplayLabel() const
```

AST · строки 353–357

```
355 Объявляет — UActorSequence* Sequence = WeakSequence.Get();
356 Возвращает Sequence ? Sequence->GetDisplayName() : LOCTEXT("DefaultSequencerLabel", "Sequencer")
```

<a id="sym-506919"></a>

## SActorSequenceEditorWidgetImpl::GetActorSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 359 · function

```
UActorSequence * SActorSequenceEditorWidgetImpl::GetActorSequence() const
```

Возвращает результат WeakSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает WeakSequence.Get()
```

<a id="sym-506920"></a>

## SActorSequenceEditorWidgetImpl::GetPlaybackContext

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 364 · function

```
UObject * SActorSequenceEditorWidgetImpl::GetPlaybackContext() const
```

AST · строки 364–383

```
366 Объявляет — UActorSequence* LocalActorSequence = GetActorSequence();
367 Если (LocalActorSequence)
369   Если (AActor* Actor = LocalActorSequence->GetTypedOuter<AActor>())
371     Возвращает Actor
373   Иначе
373     Если (UBlueprintGeneratedClass* GeneratedClass = LocalActorSequence->GetTypedOuter<UBlueprintGeneratedClass>())
375       Если (GeneratedClass->SimpleConstructionScript)
377         Возвращает GeneratedClass->SimpleConstructionScript->GetComponentEditorActorInstance()
382 Возвращает nullptr
```

<a id="sym-506921"></a>

## SActorSequenceEditorWidgetImpl::GetEventContexts

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 385 · function

```
TArray<UObject * > SActorSequenceEditorWidgetImpl::GetEventContexts() const
```

AST · строки 385–393

```
387 Объявляет — TArray<UObject*> Contexts;
388 Если (auto* Context = GetPlaybackContext())
390   Вызывает Contexts.Add(Context)
392 Возвращает Contexts
```

<a id="sym-506922"></a>

## SActorSequenceEditorWidgetImpl::SetActorSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 395 · function

```
void SActorSequenceEditorWidgetImpl::SetActorSequence(UActorSequence * NewSequence)
```

AST · строки 395–513

```
397 Вызывает Unlink()
399 Записывает в WeakSequence значение NewSequence
401 Если (NewSequence)
403   Вызывает NewSequence->EventHandlers.Link(this)
407 Если (Sequencer.IsValid() && NewSequence)
409   Если (Sequencer->GetRootMovieSceneSequence() != NewSequence)
411     Вызывает Sequencer->ResetToNewRootSequence(*NewSequence)
413   Завершает вызов без значения
417 Если (!NewSequence)
419   Если (Sequencer.IsValid())
421     Вызывает FLevelEditorSequencerIntegration::Get().RemoveSequencer(Sequencer.ToSharedRef())
422     Вызывает Sequencer->Close()
423     Записывает в Sequencer значение nullptr
426   Вызывает Content->SetContent(SNew(STextBlock).Text(LOCTEXT("NothingSelected", "Select a sequence")))
427   Завершает вызов без значения
431 Объявляет — FSequencerInitParams SequencerInitParams;
433 Объявляет — TWeakObjectPtr<UActorSequence> LocalWeakSequence = NewSequence;
435 Записывает в SequencerInitParams.RootSequence значение NewSequence
436 Записывает в SequencerInitParams.EventContexts значение TAttribute<TArray<UObject*>>(this, &SActorSequenceEditorWidgetImpl::GetEventContexts)
437 Записывает в SequencerInitParams.PlaybackContext значение TAttribute<UObject*>(this, &SActorSequenceEditorWidgetImpl::GetPlaybackContext)
439 Если (WeakBlueprintEditor.IsValid())
441   Записывает в SequencerInitParams.ToolkitHost значение WeakBlueprintEditor.Pin()->GetToolkitHost()
442   Записывает в SequencerInitParams.HostCapabilities.bSupportsCurveEditor значение true
443   Записывает в SequencerInitParams.HostCapabilities.bSupportsSidebar значение true
444   Записывает в SequencerInitParams.HostCapabilities.bSupportsViewportSelectability значение true
447 Объявляет — TSharedRef<FExtender> AddMenuExtender = MakeShareable(new FExtender);
449 Вызывает AddMenuExtender->AddMenuExtension("AddTracks", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder){ MenuBuilder.AddSubMenu( LOCTEXT("AddComponent_Label", "Component"), LOCTEXT("AddComponent_ToolTip", "Add a binding to one of this actor's components and allow it to be animated by Sequencer"), FNewMenuDelegate::CreateRaw(this, &SActorSequenceEditorWidgetImpl::AddPossessComponentMenuExtensions), false /*bInOpenSubMenuOnClick*/, FSlateIcon()//"LevelSequenceEditorStyle", "LevelSequenceEditor.PossessNewActor") ); }) )
463 Записывает в SequencerInitParams.ViewParams.bReadOnly значение !WeakBlueprintEditor.IsValid() && !NewSequence->IsEditable()
464 Записывает в SequencerInitParams.bEditWithinLevelEditor значение false
465 Записывает в SequencerInitParams.ViewParams.AddMenuExtender значение AddMenuExtender
466 Записывает в SequencerInitParams.ViewParams.UniqueName значение "EmbeddedActorSequenceEditor"
467 Записывает в SequencerInitParams.ViewParams.ScrubberStyle значение ESequencerScrubberStyle::FrameBlock
468 Вызывает SequencerInitParams.ViewParams.OnReceivedFocus.BindRaw(this, &SActorSequenceEditorWidgetImpl::OnSequencerReceivedFocus)
471 Записывает в Sequencer значение FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer").CreateSequencer(SequencerInitParams)
472 Вызывает Content->SetContent(Sequencer->GetSequencerWidget())
474 Записывает в OnGlobalTimeChangedHandle значение Sequencer->OnGlobalTimeChanged().AddSP(this, &SActorSequenceEditorWidgetImpl::OnGlobalTimeChanged)
475 Записывает в OnSelectionChangedHandle значение Sequencer->GetSelectionChangedObjectGuids().AddSP(this, &SActorSequenceEditorWidgetImpl::OnSelectionChanged)
476 Записывает в OnSelectionLimitedChangedHandle значение Sequencer->OnViewportSelectionLimitedChanged().AddSP(this, &SActorSequenceEditorWidgetImpl::OnViewportSelectionLimitedChanged)
478 Объявляет — FLevelEditorSequencerIntegrationOptions Options;
479 Записывает в Options.bRequiresLevelEvents значение true
480 Записывает в Options.bRequiresActorEvents значение false
481 Записывает в Options.bForceRefreshDetails значение false
483 Вызывает FLevelEditorSequencerIntegration::Get().AddSequencer(Sequencer.ToSharedRef(), Options)
485 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
486 Вызывает LevelEditorModule.OnMapChanged().AddRaw(this, &SActorSequenceEditorWidgetImpl::HandleMapChanged)
488 Если (const TSharedPtr<FBlueprintEditor> BlueprintEditor = WeakBlueprintEditor.Pin())
490   Если (FEditorViewportSelectabilityBridge* SelectabilityBridge = BlueprintEditor->GetViewportSelectabilityBridge())
492     Вызывает SelectabilityBridge->OnIsViewportSelectionLimited().BindSP(this, &SActorSequenceEditorWidgetImpl::IsViewportSelectionLimited)
493     Вызывает SelectabilityBridge->OnGetIsObjectSelectableInViewport().BindSP(this, &SActorSequenceEditorWidgetImpl::IsObjectSelectableInViewport)
499 Объявляет — FToolMenuOwnerScoped ScopeOwner(UE::ActorSequenceEditor::Private::ViewportToolbarOwnerName);
501 Объявляет — const FName TransformMenu = "SCSEditor.ViewportToolbar.Transform";
502 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(TransformMenu);
504 Объявляет — FToolMenuSection& SelectionSection = Menu->FindOrAddSection("Selection");
507 Объявляет — FToolMenuEntry Entry = UE::ActorSequenceEditor::Private::CreateToggleViewportSelectionEntry(Sequencer.ToWeakPtr());
508 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::Last
510 Вызывает SelectionSection.AddEntry(Entry)
```

<a id="sym-506923"></a>

## SActorSequenceEditorWidgetImpl::SetActorSequence::__anonffd660fd0202

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 450 · function

```
SActorSequenceEditorWidgetImpl::SetActorSequence::__anonffd660fd0202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 450–460

```
450 Захват лямбды — [this]
452 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddComponent_Label", "Component"), LOCTEXT("AddComponent_ToolTip", "Add a binding to one of this actor's components and allow it to be animated by Sequencer"), FNewMenuDelegate::CreateRaw(this, &SActorSequenceEditorWidgetImpl::AddPossessComponentMenuExtensions), false /*bInOpenSubMenuOnClick*/, FSlateIcon()//"LevelSequenceEditorStyle", "LevelSequenceEditor.PossessNewActor") )
```

<a id="sym-506924"></a>

## SActorSequenceEditorWidgetImpl::HandleMapChanged

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 515 · function

```
void SActorSequenceEditorWidgetImpl::HandleMapChanged(UWorld * NewWorld,EMapChangeType MapChangeType)
```

AST · строки 515–521

```
517 Если ((MapChangeType == EMapChangeType::LoadMap || MapChangeType == EMapChangeType::NewMap || MapChangeType == EMapChangeType::TearDownWorld))
519   Вызывает Close()
```

<a id="sym-506925"></a>

## SActorSequenceEditorWidgetImpl::Refresh

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 523 · function

```
void SActorSequenceEditorWidgetImpl::Refresh()
```

AST · строки 523–572

```
525 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = WeakBlueprintEditor.Pin();
526 Если (!BlueprintEditor.IsValid() || !BlueprintEditor->GetSubobjectViewport().IsValid() || !BlueprintEditor->GetSubobjectEditor().IsValid())
528   Завершает вызов без значения
531 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
532 Если (!MovieScene)
534   Завершает вызов без значения
537 Объявляет — AActor* PreviewActor = GetPreviewActor();
539 Объявляет — bool bNeedsUpdate = false;
540 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
542   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
543   Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(Possessable.GetGuid(), Sequencer->GetFocusedTemplateID()))
545     Если (UObject* Object = WeakObject.Get())
547       Объявляет — FSubobjectEditorTreeNodePtrType TreeNode = BlueprintEditor->GetSubobjectEditor()->FindSlateNodeForObject(Object);
549       Если (TreeNode.IsValid())
551         Объявляет — const FSubobjectData* Data = TreeNode->GetDataSource();
553         Объявляет — const USceneComponent* Instance = Cast<USceneComponent>(Data->FindComponentInstanceInActor(PreviewActor));
554         Объявляет — USceneComponent* Template = const_cast<USceneComponent*>(Cast<USceneComponent>(Data->GetObject()));
556         Если (Instance && Template)
558           Вызывает Template->SetRelativeLocation_Direct(Instance->GetRelativeLocation())
559           Вызывает Template->SetRelativeRotation_Direct(Instance->GetRelativeRotation())
560           Вызывает Template->SetRelativeScale3D_Direct(Instance->GetRelativeScale3D())
561           Записывает в bNeedsUpdate значение true
568 Если (bNeedsUpdate)
570   Вызывает BlueprintEditor->UpdateSubobjectPreview(true)
```

<a id="sym-506926"></a>

## SActorSequenceEditorWidgetImpl::OnSelectionChanged

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 574 · function

```
void SActorSequenceEditorWidgetImpl::OnSelectionChanged(TArray<FGuid> GuidsChanged)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает Refresh()
```

<a id="sym-506927"></a>

## SActorSequenceEditorWidgetImpl::OnGlobalTimeChanged

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 579 · function

```
void SActorSequenceEditorWidgetImpl::OnGlobalTimeChanged()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 579–582

```
581 Вызывает Refresh()
```

<a id="sym-506928"></a>

## SActorSequenceEditorWidgetImpl::OnSequencerReceivedFocus

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 584 · function

```
void SActorSequenceEditorWidgetImpl::OnSequencerReceivedFocus()
```

AST · строки 584–590

```
586 Если (Sequencer.IsValid())
588   Вызывает FLevelEditorSequencerIntegration::Get().OnSequencerReceivedFocus(Sequencer.ToSharedRef())
```

<a id="sym-506929"></a>

## SActorSequenceEditorWidgetImpl::OnObjectPreSave

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 592 · function

```
void SActorSequenceEditorWidgetImpl::OnObjectPreSave(UObject * InObject,FObjectPreSaveContext SaveContext)
```

AST · строки 592–599

```
594 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = WeakBlueprintEditor.Pin();
595 Если (Sequencer.IsValid() && BlueprintEditor.IsValid() && InObject && InObject == BlueprintEditor->GetBlueprintObj())
597   Вызывает Sequencer->RestorePreAnimatedState()
```

<a id="sym-506930"></a>

## SActorSequenceEditorWidgetImpl::OnBlueprintPreCompile

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 601 · function

```
void SActorSequenceEditorWidgetImpl::OnBlueprintPreCompile(UBlueprint * InBlueprint)
```

AST · строки 601–608

```
603 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = WeakBlueprintEditor.Pin();
604 Если (Sequencer.IsValid() && BlueprintEditor.IsValid() && InBlueprint && InBlueprint == BlueprintEditor->GetBlueprintObj())
606   Вызывает Sequencer->RestorePreAnimatedState()
```

<a id="sym-506931"></a>

## SActorSequenceEditorWidgetImpl::OnSelectionUpdated

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 610 · function

```
void SActorSequenceEditorWidgetImpl::OnSelectionUpdated(TSharedPtr<FSCSEditorTreeNode> SelectedNode)
```

AST · строки 610–640

```
612 Если (SelectedNode->GetNodeType() != FSCSEditorTreeNode::ComponentNode)
614   Завершает вызов без значения
617 Объявляет — UActorComponent* EditingComponent = nullptr;
619 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = WeakBlueprintEditor.Pin();
620 Если (BlueprintEditor.IsValid())
622   Объявляет — UBlueprint* Blueprint = BlueprintEditor->GetBlueprintObj();
623   Если (Blueprint)
625     Записывает в EditingComponent значение SelectedNode->GetOrCreateEditableComponentTemplate(Blueprint)
628 Иначе
628   Если (AActor* Actor = GetPreviewActor())
630     Записывает в EditingComponent значение SelectedNode->FindComponentInstanceInActor(Actor)
633 Если (EditingComponent)
635   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddComponentToSequencer", "Add component to Sequencer"));
636   Вызывает Sequencer->GetHandleToObject(EditingComponent, true)
639 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-506932"></a>

## SActorSequenceEditorWidgetImpl::AddPossessComponentMenuExtensions

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 642 · function

```
void SActorSequenceEditorWidgetImpl::AddPossessComponentMenuExtensions(FMenuBuilder & MenuBuilder)
```

AST · строки 642–681

```
644 Объявляет — AActor* Actor = GetPreviewActor();
645 Если (!Actor)
647   Завершает вызов без значения
650 Вызывает Sequencer->GetEvaluationState()->ClearObjectCaches(*Sequencer)
651 Объявляет — TSet<UObject*> AllBoundObjects;
653 Вызывает AllBoundObjects.Add(GetOwnerComponent())
655 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
656 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
658   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
659   Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(Possessable.GetGuid(), Sequencer->GetFocusedTemplateID()))
661     Если (UObject* Object = WeakObject.Get())
663       Вызывает AllBoundObjects.Add(Object)
668 Объявляет — bool bIdent = false;
669 Вызывает MenuBuilder.AddWidget( SNew(SComponentSelectionTree, Actor) .IsInEditMode(WeakBlueprintEditor.Pin().IsValid()) .OnComponentSelected(this, &SActorSequenceEditorWidgetImpl::OnSelectionUpdated) .IsComponentValid_Lambda( [AllBoundObjects](UActorComponent* Component) { return !AllBoundObjects.Contains(Component); } ) , FText(), !bIdent )
```

<a id="sym-506933"></a>

## SActorSequenceEditorWidgetImpl::AddPossessComponentMenuExtensions::__anonffd660fd0302

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 675 · function

```
SActorSequenceEditorWidgetImpl::AddPossessComponentMenuExtensions::__anonffd660fd0302(UActorComponent* Component)
```

Лямбда AST · строки 675–677

```
674 Захват лямбды — [AllBoundObjects]
676 Возвращает !AllBoundObjects.Contains(Component)
```

<a id="sym-506934"></a>

## SActorSequenceEditorWidgetImpl::GetPreviewActor

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 683 · function

```
AActor * SActorSequenceEditorWidgetImpl::GetPreviewActor() const
```

AST · строки 683–695

```
685 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = WeakBlueprintEditor.Pin();
686 Если (BlueprintEditor.IsValid())
688   Возвращает BlueprintEditor->GetPreviewActor()
690 Если (UActorSequence* Sequence = WeakSequence.Get())
692   Возвращает Sequence->GetTypedOuter<AActor>()
694 Возвращает nullptr
```

<a id="sym-506935"></a>

## SActorSequenceEditorWidgetImpl::GetOwnerComponent

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 697 · function

```
UActorComponent * SActorSequenceEditorWidgetImpl::GetOwnerComponent() const
```

AST · строки 697–703

```
699 Объявляет — UActorSequence* ActorSequence = WeakSequence.Get();
700 Объявляет — AActor* Actor = ActorSequence ? GetPreviewActor() : nullptr;
702 Возвращает Actor ? FindObject<UActorComponent>(Actor, *ActorSequence->GetOuter()->GetName()) : nullptr
```

<a id="sym-506936"></a>

## SActorSequenceEditorWidgetImpl::OnModifiedIndirectly

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 705 · function

```
void SActorSequenceEditorWidgetImpl::OnModifiedIndirectly(UMovieSceneSignedObject *)
```

AST · строки 705–714

```
707 Объявляет — UActorSequence* ActorSequence = WeakSequence.Get();
708 Объявляет — UBlueprint* Blueprint = ActorSequence ? ActorSequence->GetParentBlueprint() : nullptr;
710 Если (Blueprint)
712   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-506937"></a>

## SActorSequenceEditorWidgetImpl::OnModifiedDirectly

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 715 · function

```
void SActorSequenceEditorWidgetImpl::OnModifiedDirectly(UMovieSceneSignedObject * Object)
```

Передаёт управление OnModifiedIndirectly с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает OnModifiedIndirectly(Object)
```

<a id="sym-506938"></a>

## SActorSequenceEditorWidgetImpl::IsViewportSelectionLimited

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 720 · function

```
bool SActorSequenceEditorWidgetImpl::IsViewportSelectionLimited() const
```

AST · строки 720–727

```
722 Если (Sequencer.IsValid())
724   Возвращает Sequencer->IsViewportSelectionLimited()
726 Возвращает true
```

<a id="sym-506939"></a>

## SActorSequenceEditorWidgetImpl::IsObjectSelectableInViewport

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 729 · function

```
bool SActorSequenceEditorWidgetImpl::IsObjectSelectableInViewport(UObject * const InObject) const
```

AST · строки 729–736

```
731 Если (Sequencer.IsValid())
733   Возвращает Sequencer->IsObjectSelectableInViewport(InObject)
735 Возвращает true
```

<a id="sym-506940"></a>

## SActorSequenceEditorWidgetImpl::OnViewportSelectionLimitedChanged

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 738 · function

```
void SActorSequenceEditorWidgetImpl::OnViewportSelectionLimitedChanged(const bool bInSelectionLimited)
```

AST · строки 738–776

```
740 Объявляет — const TSharedPtr<FBlueprintEditor> BlueprintEditor = WeakBlueprintEditor.Pin();
741 Если (!BlueprintEditor.IsValid())
743   Завершает вызов без значения
746 Объявляет — const TSharedPtr<SSubobjectEditor> SubojectEditor = BlueprintEditor->GetSubobjectEditor();
747 Если (!SubojectEditor.IsValid())
749   Завершает вызов без значения
752 Если (FEditorViewportSelectabilityBridge* SelectabilityBridge = BlueprintEditor->GetViewportSelectabilityBridge())
754   Если (SelectabilityBridge->IsViewportSelectionLimited())
757     Объявляет — TSet<FSubobjectEditorTreeNodePtrType> NewSelectedNodes;
758     Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubojectEditor->GetSelectedNodes())
760       Объявляет — const FSubobjectData* const Data = Node->GetDataSource();
761       Объявляет — const UActorComponent* const Component = Data ? Data->FindComponentInstanceInActor(GetPreviewActor()) : nullptr;
762       Если (IsValid(Component) && IsObjectSelectableInViewport(const_cast<UActorComponent*>(Component)))
764         Вызывает NewSelectedNodes.Add(Node)
769     Вызывает SubojectEditor->ClearSelection()
770     Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : NewSelectedNodes)
772       Вызывает SubojectEditor->SelectNode(Node, false)
```

<a id="sym-506941"></a>

## SActorSequenceEditorWidget::Construct

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 794 · function

```
void SActorSequenceEditorWidget::Construct(const FArguments &,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

AST · строки 794–800

```
796 Операция — ChildSlot [ SAssignNew(Impl, SActorSequenceEditorWidgetImpl, InBlueprintEditor) ]
```

<a id="sym-506942"></a>

## SActorSequenceEditorWidget::GetDisplayLabel

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 802 · function

```
FText SActorSequenceEditorWidget::GetDisplayLabel() const
```

AST · строки 802–805

```
804 Возвращает Impl.Pin()->GetDisplayLabel()
```

<a id="sym-506943"></a>

## SActorSequenceEditorWidget::AssignSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 807 · function

```
void SActorSequenceEditorWidget::AssignSequence(UActorSequence * NewActorSequence)
```

AST · строки 807–810

```
809 Вызывает Impl.Pin()->SetActorSequence(NewActorSequence)
```

<a id="sym-506944"></a>

## SActorSequenceEditorWidget::GetSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 812 · function

```
UActorSequence * SActorSequenceEditorWidget::GetSequence() const
```

AST · строки 812–815

```
814 Возвращает Impl.Pin()->GetActorSequence()
```

<a id="sym-506945"></a>

## FActorSequenceEditorSummoner::FActorSequenceEditorSummoner

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 817 · function

```
FActorSequenceEditorSummoner::FActorSequenceEditorSummoner(TSharedPtr<FBlueprintEditor> BlueprintEditor)
```

AST · строки 817–825

```
818 Инициализирует — : FWorkflowTabFactory("EmbeddedSequenceID", BlueprintEditor) , WeakBlueprintEditor(BlueprintEditor)
821 Записывает в bIsSingleton значение true
823 Записывает в TabLabel значение LOCTEXT("SequencerTabName", "Sequencer")
824 Записывает в TabIcon значение FSlateIcon(FActorSequenceEditorStyle::Get().GetStyleSetName(), "ClassIcon.ActorSequence")
```

<a id="sym-506946"></a>

## FActorSequenceEditorSummoner::CreateTabBody

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.cpp, строка 827 · function

```
TSharedRef<SWidget> FActorSequenceEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат SNew с аргументами SActorSequenceEditorWidget, WeakBlueprintEditor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает SNew(SActorSequenceEditorWidget, WeakBlueprintEditor)
```

<a id="sym-506947"></a>

## SActorSequenceEditorWidget::SLATE_BEGIN_ARGS

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.h, строка 20 · function

```
SActorSequenceEditorWidget::SLATE_BEGIN_ARGS(SActorSequenceEditorWidget)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-506948"></a>

## SActorSequenceEditorWidget::SLATE_END_ARGS

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.h, строка 21 · prototype

```
SActorSequenceEditorWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-506949"></a>

## SActorSequenceEditorWidget::Construct

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.h, строка 23 · prototype

```
void SActorSequenceEditorWidget::Construct(const FArguments &,TWeakPtr<FBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0507.md#sym-506941)

<a id="sym-506950"></a>

## SActorSequenceEditorWidget::AssignSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.h, строка 24 · prototype

```
void SActorSequenceEditorWidget::AssignSequence(UActorSequence * NewActorSequence)
```

[Разбор связанной реализации](symbols-0507.md#sym-506943)

<a id="sym-506951"></a>

## SActorSequenceEditorWidget::GetSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.h, строка 25 · prototype

```
UActorSequence * SActorSequenceEditorWidget::GetSequence() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506944)

<a id="sym-506952"></a>

## SActorSequenceEditorWidget::GetDisplayLabel

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.h, строка 26 · prototype

```
FText SActorSequenceEditorWidget::GetDisplayLabel() const
```

[Разбор связанной реализации](symbols-0507.md#sym-506942)

<a id="sym-506953"></a>

## FActorSequenceEditorSummoner::FActorSequenceEditorSummoner

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.h, строка 37 · prototype

```
FActorSequenceEditorSummoner::FActorSequenceEditorSummoner(TSharedPtr<FBlueprintEditor> BlueprintEditor)
```

[Разбор связанной реализации](symbols-0507.md#sym-506945)

<a id="sym-506954"></a>

## FActorSequenceEditorSummoner::CreateTabBody

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/ActorSequenceEditorTabSummoner.h, строка 39 · prototype

```
TSharedRef<SWidget> FActorSequenceEditorSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0507.md#sym-506946)

<a id="sym-506955"></a>

## FMovieSceneSequenceEditor_ActorSequence::CanCreateEvents

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/MovieSceneSequenceEditor_ActorSequence.h, строка 16 · function

```
bool FMovieSceneSequenceEditor_ActorSequence::CanCreateEvents(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-506956"></a>

## FMovieSceneSequenceEditor_ActorSequence::CanCreateDirectorBlueprint

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/MovieSceneSequenceEditor_ActorSequence.h, строка 21 · function

```
bool FMovieSceneSequenceEditor_ActorSequence::CanCreateDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

AST · строки 21–35

```
23 Ветка препроцессора — #if WITH_EDITOR
24   Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
25   Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
26   Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
27   Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
29   Если (GlobalClassFilter.IsValid())
31     Возвращает GlobalClassFilter->IsClassAllowed(ClassViewerOptions, UBlueprint::StaticClass(), ClassFilterFuncs)
34 Возвращает true
```

<a id="sym-506957"></a>

## FMovieSceneSequenceEditor_ActorSequence::GetBlueprintForSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/MovieSceneSequenceEditor_ActorSequence.h, строка 37 · function

```
UBlueprint * FMovieSceneSequenceEditor_ActorSequence::GetBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 37–50

```
39 Объявляет — UActorSequence* ActorSequence = CastChecked<UActorSequence>(InSequence);
40 Если (UBlueprint* Blueprint = ActorSequence->GetParentBlueprint())
42   Возвращает Blueprint
45 Объявляет — UActorSequenceComponent* Component = ActorSequence->GetTypedOuter<UActorSequenceComponent>();
46 Объявляет — ULevel* Level = (Component && Component->GetOwner()) ? Component->GetOwner()->GetLevel() : nullptr;
48 Объявляет — bool bDontCreateNewBlueprint = true;
49 Возвращает Level ? Level->GetLevelScriptBlueprint(bDontCreateNewBlueprint) : nullptr
```

<a id="sym-506958"></a>

## FMovieSceneSequenceEditor_ActorSequence::CreateBlueprintForSequence

Plugins/MovieScene/ActorSequence/Source/ActorSequenceEditor/Private/MovieSceneSequenceEditor_ActorSequence.h, строка 52 · function

```
UBlueprint * FMovieSceneSequenceEditor_ActorSequence::CreateBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 52–62

```
54 Объявляет — UActorSequence* ActorSequence = CastChecked<UActorSequence>(InSequence);
55 Вызывает check(!ActorSequence->GetParentBlueprint())
57 Объявляет — UActorSequenceComponent* Component = ActorSequence->GetTypedOuter<UActorSequenceComponent>();
58 Объявляет — ULevel* Level = (Component && Component->GetOwner()) ? Component->GetOwner()->GetLevel() : nullptr;
60 Объявляет — bool bDontCreateNewBlueprint = false;
61 Возвращает Level ? Level->GetLevelScriptBlueprint(bDontCreateNewBlueprint) : nullptr
```

<a id="sym-506959"></a>

## UCinePrestreamingData::PostLoad

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/CinePrestreamingData.cpp, строка 12 · function

```
void UCinePrestreamingData::PostLoad()
```

AST · строки 12–44

```
14 Вызывает Super::PostLoad()
16 Объявляет — bool bReportDeprecatedData = false;
17 Перебор — for (FCinePrestreamingVTData& Data : VirtualTextureDatas)
19   Если (Data.PageIds_DEPRECATED.Num() != 0 && Data.RequestData.Num() == 0)
21     Записывает в bReportDeprecatedData значение true
22     Ветка препроцессора — #if WITH_EDITOR
24       Объявляет — TMap<uint64, uint32> CopiedRequests;
25       Перебор — for (uint64 PageId : Data.PageIds_DEPRECATED)
27         Объявляет — const uint64 ModifiedPageId = (PageId & 0xffffffff00000000) | ((PageId & 0xf0000000) >> 4) | ((PageId & 0x0f000000) << 4) | (PageId & 0x00ffffff);
28         Объявляет — const uint32 AssumedPriority = 0xffff;
29         Записывает в CopiedRequests.FindOrAdd(ModifiedPageId) значение AssumedPriority
32       Вызывает GetRendererModule().PackVirtualTextureRequestsToStream(CopiedRequests, Data.RequestData)
36 Если (bReportDeprecatedData)
38   Ветка препроцессора — #if WITH_EDITOR
39     Вызывает UE_LOGF(LogCinePrestreaming, Log, "CinePrestreamingData '%ls' data is being updated on PostLoad. Re-record to fix.", *GetName())
40     Ветка препроцессора — #else
41       Вызывает UE_LOGF(LogCinePrestreaming, Log, "CinePrestreamingData '%ls' data is not available in cooked build. Re-record to fix.", *GetName())
```

<a id="sym-506960"></a>

## UCinePrestreamingData::GetResourceSizeEx

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/CinePrestreamingData.cpp, строка 46 · function

```
void UCinePrestreamingData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 46–65

```
48 Объявляет — int32 Size = sizeof(UCinePrestreamingData);
49 Обновляет Size операцией += с Times.GetAllocatedSize()
51 Обновляет Size операцией += с VirtualTextureDatas.GetAllocatedSize()
52 Перебор — for (FCinePrestreamingVTData const& Data : VirtualTextureDatas)
54   Обновляет Size операцией += с Data.RequestData.GetAllocatedSize()
57 Обновляет Size операцией += с NaniteDatas.GetAllocatedSize()
58 Перебор — for (FCinePrestreamingNaniteData const& Data : NaniteDatas)
60   Обновляет Size операцией += с Data.RequestData.GetAllocatedSize()
63 Объявляет — static FName TagName(TEXT("CinePrestreaming Data"));
64 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(TagName, Size)
```

<a id="sym-506961"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/CinePrestreamingLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCinePrestreaming,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-506962"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/CinePrestreamingModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,CinematicPrestreaming)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-506963"></a>

## DEFINE_LOG_CATEGORY

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/CinePrestreamingModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogCinePrestreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-506964"></a>

## UMovieSceneCinePrestreamingSection::UMovieSceneCinePrestreamingSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Sections/MovieSceneCinePrestreamingSection.cpp, строка 11 · function

```
UMovieSceneCinePrestreamingSection::UMovieSceneCinePrestreamingSection(const FObjectInitializer & ObjInit)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjInit)
14 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::RestoreState)
```

<a id="sym-506965"></a>

## UMovieSceneCinePrestreamingSection::Serialize

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Sections/MovieSceneCinePrestreamingSection.cpp, строка 17 · function

```
void UMovieSceneCinePrestreamingSection::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 17–40

```
19 Ветка препроцессора — #if WITH_EDITOR
21   Если (Ar.IsCooking() && Ar.IsSaving() && bUseAsyncLoading)
23     Объявляет — TObjectPtr<UCinePrestreamingData> PrestreamingAssetBackup = PrestreamingAsset;
25     Объявляет — TSoftObjectPtr<UCinePrestreamingData> SoftPrestreamingAssetBackup = SoftPrestreamingAsset;
27     Записывает в SoftPrestreamingAsset значение PrestreamingAsset
28     Записывает в PrestreamingAsset значение nullptr
30     Вызывает Super::Serialize(Ar)
32     Записывает в PrestreamingAsset значение PrestreamingAssetBackup
33     Записывает в SoftPrestreamingAsset значение SoftPrestreamingAssetBackup
35   Фрагмент с неоднозначным синтаксисом — else
38 Вызывает Super::Serialize(Ar)
```

<a id="sym-506966"></a>

## UMovieSceneCinePrestreamingSection::ImportEntityImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Sections/MovieSceneCinePrestreamingSection.cpp, строка 42 · function

```
void UMovieSceneCinePrestreamingSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST с фрагментами · строки 42–53

```
44 Объявляет — using namespace UE::MovieScene;
46 Вложенное определение — FMovieSceneTrackInstanceComponent TrackInstance{ decltype(FMovieSceneTrackInstanceComponent::Owner)(this), UMovieSceneCinePrestreamingTrackInstance::StaticClass() }
46 Операция — ;
48 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddTag(FBuiltInComponentTypes::Get()->Tags.Root) .Add(FBuiltInComponentTypes::Get()->TrackInstance, TrackInstance) )
```

<a id="sym-506967"></a>

## UMovieSceneCinePrestreamingSection::AsyncStreamingAddRef

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Sections/MovieSceneCinePrestreamingSection.cpp, строка 55 · function

```
void UMovieSceneCinePrestreamingSection::AsyncStreamingAddRef()
```

AST · строки 55–76

```
57 Если (!bUseAsyncLoading || SoftPrestreamingAsset.IsNull())
59   Завершает вызов без значения
62 Если (AsyncLoadingRefCount++ > 0)
64   Завершает вызов без значения
67 Объявляет — FStreamableManager& StreamableManager = UAssetManager::GetStreamableManager();
68 Объявляет — TWeakObjectPtr<UMovieSceneCinePrestreamingSection> WeakThis = this;
69 Записывает в AsyncLoadHandle значение StreamableManager.RequestAsyncLoad(SoftPrestreamingAsset.ToSoftObjectPath(), [WeakThis]() { if (UMovieSceneCinePrestreamingSection* HardThis = WeakThis.Get()) { HardThis->PrestreamingAsset = HardThis->SoftPrestreamingAsset.Get(); } })
```

<a id="sym-506968"></a>

## UMovieSceneCinePrestreamingSection::AsyncStreamingAddRef::__anonc7bb3b920102

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Sections/MovieSceneCinePrestreamingSection.cpp, строка 70 · function

```
UMovieSceneCinePrestreamingSection::AsyncStreamingAddRef::__anonc7bb3b920102()
```

Лямбда AST · строки 70–75

```
69 Захват лямбды — [WeakThis]
71 Если (UMovieSceneCinePrestreamingSection* HardThis = WeakThis.Get())
73   Записывает в HardThis->PrestreamingAsset значение HardThis->SoftPrestreamingAsset.Get()
```

<a id="sym-506969"></a>

## UMovieSceneCinePrestreamingSection::AsyncStreamingReleaseRef

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Sections/MovieSceneCinePrestreamingSection.cpp, строка 78 · function

```
void UMovieSceneCinePrestreamingSection::AsyncStreamingReleaseRef()
```

AST · строки 78–96

```
80 Если (!bUseAsyncLoading || SoftPrestreamingAsset.IsNull())
82   Завершает вызов без значения
85 Если (AsyncLoadingRefCount == 0 || --AsyncLoadingRefCount > 0)
87   Завершает вызов без значения
90 Если (AsyncLoadHandle.IsValid())
92   Вызывает AsyncLoadHandle->CancelHandle()
93   Вызывает AsyncLoadHandle.Reset()
95 Записывает в PrestreamingAsset значение nullptr
```

<a id="sym-506970"></a>

## SupportSectionQualityLevel

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/TrackInstances/MovieSceneCinePrestreamingTrackInstance.cpp, строка 21 · function

```
bool SupportSectionQualityLevel(UMovieSceneCinePrestreamingSection const * InSection)
```

AST · строки 21–24

```
23 Возвращает CVarCinematicPreStreamQualityLevel.GetValueOnGameThread() >= InSection->GetQualityLevel()
```

<a id="sym-506971"></a>

## UMovieSceneCinePrestreamingTrackInstance::OnInputAdded

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/TrackInstances/MovieSceneCinePrestreamingTrackInstance.cpp, строка 26 · function

```
void UMovieSceneCinePrestreamingTrackInstance::OnInputAdded(const FMovieSceneTrackInstanceInput & InInput)
```

AST · строки 26–36

```
28 Если (UMovieSceneCinePrestreamingSection* Section = Cast<UMovieSceneCinePrestreamingSection>(InInput.Section))
30   Если (SupportSectionQualityLevel(Section))
33     Вызывает Section->AsyncStreamingAddRef()
```

<a id="sym-506972"></a>

## UMovieSceneCinePrestreamingTrackInstance::OnInputRemoved

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/TrackInstances/MovieSceneCinePrestreamingTrackInstance.cpp, строка 38 · function

```
void UMovieSceneCinePrestreamingTrackInstance::OnInputRemoved(const FMovieSceneTrackInstanceInput & InInput)
```

AST · строки 38–48

```
40 Если (UMovieSceneCinePrestreamingSection* Section = Cast<UMovieSceneCinePrestreamingSection>(InInput.Section))
42   Если (SupportSectionQualityLevel(Section))
45     Вызывает Section->AsyncStreamingReleaseRef()
```

<a id="sym-506973"></a>

## UMovieSceneCinePrestreamingTrackInstance::OnAnimate

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/TrackInstances/MovieSceneCinePrestreamingTrackInstance.cpp, строка 50 · function

```
void UMovieSceneCinePrestreamingTrackInstance::OnAnimate()
```

AST · строки 50–158

```
52 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_CinePrestreamingTrack_Animate)
54 Объявляет — using namespace UE::MovieScene;
56 Объявляет — const FInstanceRegistry* InstanceRegistry = GetLinker()->GetInstanceRegistry();
59 Объявляет — FCinePrestreamingVTData AccumulatedVirtualTextureData;
60 Объявляет — FCinePrestreamingNaniteData AccumulatedNaniteData;
61 Объявляет — FIntPoint RecordedResolution = FIntPoint::ZeroValue;
63 Перебор — for (const FMovieSceneTrackInstanceInput& Input : GetInputs())
65   Объявляет — UMovieSceneCinePrestreamingSection* Section = Cast<UMovieSceneCinePrestreamingSection>(Input.Section);
66   Если (Section == nullptr)
68     Переходит к следующей итерации — continue;
72   Если (!SupportSectionQualityLevel(Section))
74     Переходит к следующей итерации — continue;
77   Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(Input.InstanceHandle);
78   Объявляет — const FMovieSceneContext& Context = SequenceInstance.GetContext();
81   Объявляет — const TRange<FFrameNumber> SectionRange(Input.Section->GetTrueRange());
82   Объявляет — const FFrameNumber LocalStartTime = SectionRange.HasLowerBound() ? SectionRange.GetLowerBoundValue() : FFrameNumber(-MAX_int32);
83   Объявляет — const FFrameNumber LocalEndTime = SectionRange.HasUpperBound() ? SectionRange.GetUpperBoundValue() : FFrameNumber(MAX_int32);
86   Объявляет — const FFrameTime LocalContextTime = Context.GetTime();
87   Объявляет — const FFrameNumber LocalEvalFrame = LocalContextTime.FloorToFrame().Value - LocalStartTime;
90   Объявляет — const int32 OffsetTime = Input.Section->GetOffsetTime().Get(0).GetFrame().Value;
91   Объявляет — const FFrameRate DisplayRate = Input.Section->GetTypedOuter<UMovieScene>()->GetDisplayRate();
92   Объявляет — const int32 OffsetTimeFrames = FFrameRate::TransformTime(FFrameTime(OffsetTime), DisplayRate, Context.GetFrameRate()).FloorToFrame().Value;
93   Объявляет — const int32 PreRollFrames = Input.Section->GetPreRollFrames();
94   Объявляет — const FFrameNumber StartOffsetFrames = FMath::Clamp(OffsetTimeFrames, 0, PreRollFrames);
98   Если ((LocalEvalFrame + StartOffsetFrames).Value < 0 || (LocalEvalFrame + StartOffsetFrames) > (LocalEndTime - LocalStartTime))
100     Переходит к следующей итерации — continue;
103   Объявляет — UCinePrestreamingData* PrestreamingData = Section->GetPrestreamingAsset();
104   Если (PrestreamingData == nullptr)
107     Переходит к следующей итерации — continue;
111   Объявляет — const int32 ItemCount = PrestreamingData->Times.Num();
112   Если (ItemCount == 0 || ItemCount != PrestreamingData->VirtualTextureDatas.Num() || ItemCount != PrestreamingData->NaniteDatas.Num())
114     Переходит к следующей итерации — continue;
118   Объявляет — const FFrameNumber DataOffsetFrames = PrestreamingData->Times[0];
121   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(PrestreamingData->Times, (LocalEvalFrame + StartOffsetFrames + DataOffsetFrames).Value) - 1);
124   Объявляет — int32 VirtualTextureDataIndex = Index;
125   Цикл с условием — while (VirtualTextureDataIndex > 0 && PrestreamingData->VirtualTextureDatas[VirtualTextureDataIndex].RequestData.Num() == 0)
127     Операция — VirtualTextureDataIndex--
129   Вызывает AccumulatedVirtualTextureData.RequestData.Append(PrestreamingData->VirtualTextureDatas[VirtualTextureDataIndex].RequestData)
131   Объявляет — int32 NaniteIndex = Index;
132   Цикл с условием — while (NaniteIndex > 0 && PrestreamingData->NaniteDatas[NaniteIndex].RequestData.Num() == 0)
134     Операция — NaniteIndex--
136   Вызывает AccumulatedNaniteData.RequestData.Append(PrestreamingData->NaniteDatas[NaniteIndex].RequestData)
139   Вызывает ensure(RecordedResolution == FIntPoint::ZeroValue || RecordedResolution == PrestreamingData->RecordedResolution)
140   Записывает в RecordedResolution значение PrestreamingData->RecordedResolution
144 Если (AccumulatedVirtualTextureData.RequestData.Num() > 0 || AccumulatedNaniteData.RequestData.Num() > 0)
146   Вызывает ENQUEUE_RENDER_COMMAND(RequestData)([RecordedResolution, VirtualTextureRequestData = MoveTemp(AccumulatedVirtualTextureData.RequestData), NaniteRequestData = MoveTemp(AccumulatedNaniteData.RequestData)](FRHICommandListImmediate& RHICmdList) mutable { if (VirtualTextureRequestData.Num()) { GetRendererModule().RequestVirtualTextureTiles(MoveTemp(VirtualTextureRequestData), RecordedResolution); } if (NaniteRequestData.Num()) { GetRendererModule().RequestNanitePages(MoveTemp(NaniteRequestData)); } })
```

<a id="sym-506974"></a>

## UMovieSceneCinePrestreamingTrackInstance::OnAnimate::__anonf45dc3dc0102

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/TrackInstances/MovieSceneCinePrestreamingTrackInstance.cpp, строка 147 · function

```
UMovieSceneCinePrestreamingTrackInstance::OnAnimate::__anonf45dc3dc0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 147–156

```
146 Захват лямбды — [RecordedResolution, VirtualTextureRequestData = MoveTemp(AccumulatedVirtualTextureData.RequestData), NaniteRequestData = MoveTemp(AccumulatedNaniteData.RequestData)]
148 Если (VirtualTextureRequestData.Num())
150   Вызывает GetRendererModule().RequestVirtualTextureTiles(MoveTemp(VirtualTextureRequestData), RecordedResolution)
152 Если (NaniteRequestData.Num())
154   Вызывает GetRendererModule().RequestNanitePages(MoveTemp(NaniteRequestData))
```

<a id="sym-506975"></a>

## UMovieSceneCinePrestreamingTrackInstance::OnInputAdded

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/TrackInstances/MovieSceneCinePrestreamingTrackInstance.h, строка 15 · prototype

```
void UMovieSceneCinePrestreamingTrackInstance::OnInputAdded(const FMovieSceneTrackInstanceInput & InInput)
```

[Разбор связанной реализации](symbols-0507.md#sym-506971)

Комментарий исходника

```
UMovieSceneTrackInstance interface
```

<a id="sym-506976"></a>

## UMovieSceneCinePrestreamingTrackInstance::OnInputRemoved

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/TrackInstances/MovieSceneCinePrestreamingTrackInstance.h, строка 16 · prototype

```
void UMovieSceneCinePrestreamingTrackInstance::OnInputRemoved(const FMovieSceneTrackInstanceInput & InInput)
```

[Разбор связанной реализации](symbols-0507.md#sym-506972)

<a id="sym-506977"></a>

## UMovieSceneCinePrestreamingTrackInstance::OnAnimate

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/TrackInstances/MovieSceneCinePrestreamingTrackInstance.h, строка 17 · prototype

```
void UMovieSceneCinePrestreamingTrackInstance::OnAnimate()
```

[Разбор связанной реализации](symbols-0507.md#sym-506973)

<a id="sym-506978"></a>

## UMovieSceneCinePrestreamingTrack::UMovieSceneCinePrestreamingTrack

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 8 · function

```
UMovieSceneCinePrestreamingTrack::UMovieSceneCinePrestreamingTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в EvalOptions.bEvaluateInPreroll значение EvalOptions.bEvaluateInPostroll = true
```

<a id="sym-506979"></a>

## UMovieSceneCinePrestreamingTrack::IsEmpty

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 14 · function

```
bool UMovieSceneCinePrestreamingTrack::IsEmpty() const
```

AST · строки 14–17

```
16 Возвращает Sections.Num() == 0
```

<a id="sym-506980"></a>

## UMovieSceneCinePrestreamingTrack::AddSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 19 · function

```
void UMovieSceneCinePrestreamingTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Sections.Add(&Section)
```

<a id="sym-506981"></a>

## UMovieSceneCinePrestreamingTrack::RemoveSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 24 · function

```
void UMovieSceneCinePrestreamingTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление Sections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Sections.Remove(&Section)
```

<a id="sym-506982"></a>

## UMovieSceneCinePrestreamingTrack::RemoveSectionAt

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 29 · function

```
void UMovieSceneCinePrestreamingTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление Sections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Sections.RemoveAt(SectionIndex)
```

<a id="sym-506983"></a>

## UMovieSceneCinePrestreamingTrack::SupportsType

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 34 · function

```
bool UMovieSceneCinePrestreamingTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 34–37

```
36 Возвращает SectionClass == UMovieSceneCinePrestreamingSection::StaticClass()
```

<a id="sym-506984"></a>

## UMovieSceneCinePrestreamingTrack::CreateNewSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 39 · function

```
UMovieSceneSection * UMovieSceneCinePrestreamingTrack::CreateNewSection()
```

AST · строки 39–42

```
41 Возвращает NewObject<UMovieSceneCinePrestreamingSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-506985"></a>

## UMovieSceneCinePrestreamingTrack::GetAllSections

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 44 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneCinePrestreamingTrack::GetAllSections() const
```

Границы Ctags · строки 44–47

```
46 Возвращает Sections
```

<a id="sym-506986"></a>

## UMovieSceneCinePrestreamingTrack::HasSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 49 · function

```
bool UMovieSceneCinePrestreamingTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат Sections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает Sections.Contains(&Section)
```

<a id="sym-506987"></a>

## UMovieSceneCinePrestreamingTrack::GetDefaultDisplayName

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Private/Tracks/MovieSceneCinePrestreamingTrack.cpp, строка 55 · function

```
FText UMovieSceneCinePrestreamingTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Cinematic Prestreaming". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("DisplayName", "Cinematic Prestreaming")
```

<a id="sym-506988"></a>

## UCinePrestreamingData::PostLoad

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/CinePrestreamingData.h, строка 42 · prototype

```
void UCinePrestreamingData::PostLoad()
```

[Разбор связанной реализации](symbols-0507.md#sym-506959)

Комментарий исходника

```
UObject Interface
```

<a id="sym-506989"></a>

## UCinePrestreamingData::GetResourceSizeEx

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/CinePrestreamingData.h, строка 43 · prototype

```
void UCinePrestreamingData::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0507.md#sym-506960)

<a id="sym-506990"></a>

## UMovieSceneCinePrestreamingSection::UMovieSceneCinePrestreamingSection

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 22 · prototype

```
UMovieSceneCinePrestreamingSection::UMovieSceneCinePrestreamingSection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0507.md#sym-506964)

<a id="sym-506991"></a>

## UMovieSceneCinePrestreamingSection::GetPrestreamingAsset

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 26 · function

```
UCinePrestreamingData * UMovieSceneCinePrestreamingSection::GetPrestreamingAsset() const
```

AST · строки 26–26

```
26 Возвращает PrestreamingAsset
```

<a id="sym-506992"></a>

## UMovieSceneCinePrestreamingSection::SetPrestreamingAsset

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 29 · function

```
void UMovieSceneCinePrestreamingSection::SetPrestreamingAsset(UCinePrestreamingData * InData)
```

Выполняет присваивание PrestreamingAsset из InData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в PrestreamingAsset значение InData
```

<a id="sym-506993"></a>

## UMovieSceneCinePrestreamingSection::GetQualityLevel

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 33 · function

```
int32 UMovieSceneCinePrestreamingSection::GetQualityLevel() const
```

AST · строки 33–33

```
33 Возвращает QualityLevel
```

<a id="sym-506994"></a>

## UMovieSceneCinePrestreamingSection::SetQualityLevel

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 36 · function

```
void UMovieSceneCinePrestreamingSection::SetQualityLevel(const int32 InLevel)
```

Выполняет присваивание QualityLevel из InLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в QualityLevel значение InLevel
```

<a id="sym-506995"></a>

## UMovieSceneCinePrestreamingSection::SetStartFrameOffset

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 39 · function

```
void UMovieSceneCinePrestreamingSection::SetStartFrameOffset(const int32 InOffset)
```

Выполняет присваивание StartFrameOffset из InOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в StartFrameOffset значение InOffset
```

<a id="sym-506996"></a>

## UMovieSceneCinePrestreamingSection::AsyncStreamingAddRef

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 42 · prototype

```
void UMovieSceneCinePrestreamingSection::AsyncStreamingAddRef()
```

[Разбор связанной реализации](symbols-0507.md#sym-506967)

Комментарий исходника

```
Add a reference to the async loader. When the ref count is non-zero the prestreaming asset should be loaded or loading.
```

<a id="sym-506997"></a>

## UMovieSceneCinePrestreamingSection::AsyncStreamingReleaseRef

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 45 · prototype

```
void UMovieSceneCinePrestreamingSection::AsyncStreamingReleaseRef()
```

[Разбор связанной реализации](symbols-0507.md#sym-506969)

Комментарий исходника

```
Release the reference to the async loader. When the ref count is zero the prestreaming asset can be unloaded.
```

<a id="sym-506998"></a>

## UMovieSceneCinePrestreamingSection::GetOffsetTime

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 48 · function

```
TOptional<FFrameTime> UMovieSceneCinePrestreamingSection::GetOffsetTime() const
```

AST · строки 48–48

```
48 Возвращает TOptional<FFrameTime>(StartFrameOffset)
```

<a id="sym-506999"></a>

## UMovieSceneCinePrestreamingSection::Serialize

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 52 · prototype

```
void UMovieSceneCinePrestreamingSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0507.md#sym-506965)

Комментарий исходника

```
UObject interface
```

<a id="sym-507000"></a>

## UMovieSceneCinePrestreamingSection::ImportEntityImpl

Plugins/MovieScene/CinematicPrestreaming/Source/CinematicPrestreaming/Public/Sections/MovieSceneCinePrestreamingSection.h, строка 55 · prototype

```
void UMovieSceneCinePrestreamingSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0507.md#sym-506966)

Комментарий исходника

```
IMovieSceneEntityProvider interface
```


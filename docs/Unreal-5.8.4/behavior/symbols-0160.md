# Записи 159001–160000

[По модулям](README.md) · [Предыдущий том](symbols-0159.md) · [Следующий том](symbols-0161.md)

<a id="sym-159001"></a>

## UE::SandboxedEditing::SActiveSandboxToolbar::MakeNameWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxToolbar.cpp, строка 87 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SActiveSandboxToolbar::MakeNameWidget() const
```

AST · строки 87–98

```
89 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .ColorAndOpacity(FLinearColor(0.75f, 0.75f, 0.75f)) .Padding(FMargin(0.0f, 4.0f, 6.0f, 4.0f)) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("BoldFont")) .Text_Lambda([this]{ return FText::AsCultureInvariant(ActiveSandboxViewModel->GetSandboxName()); }) ]
```

<a id="sym-159002"></a>

## UE::SandboxedEditing::SActiveSandboxToolbar::MakeNameWidget::__anon0d038af90102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxToolbar.cpp, строка 96 · function

```
UE::SandboxedEditing::SActiveSandboxToolbar::MakeNameWidget::__anon0d038af90102
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Возвращает FText::AsCultureInvariant(ActiveSandboxViewModel->GetSandboxName())
```

<a id="sym-159003"></a>

## UE::SandboxedEditing::SActiveSandboxToolbar::GetLeaveButtonToolTipText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxToolbar.cpp, строка 100 · function

```
FText UE::SandboxedEditing::SActiveSandboxToolbar::GetLeaveButtonToolTipText() const
```

AST · строки 100–106

```
102 Объявляет — FText Reason;
103 Возвращает ActiveSandboxViewModel->CanLeaveSandbox(&Reason) ? FBrowserCommands::Get().LeaveSandbox->GetDescription() : Reason
```

<a id="sym-159004"></a>

## UE::SandboxedEditing::SActiveSandboxToolbar::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxToolbar.h, строка 19 · function

```
UE::SandboxedEditing::SActiveSandboxToolbar::SLATE_BEGIN_ARGS(SActiveSandboxToolbar)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-159005"></a>

## UE::SandboxedEditing::SActiveSandboxToolbar::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxToolbar.h, строка 21 · prototype

```
UE::SandboxedEditing::SActiveSandboxToolbar::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The command list to bind commands to.
```

<a id="sym-159006"></a>

## UE::SandboxedEditing::SActiveSandboxToolbar::MakeNameWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxToolbar.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SActiveSandboxToolbar::MakeNameWidget() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159001)

Комментарий исходника

```
@return Widget displaying the active sandbox name.
```

<a id="sym-159007"></a>

## UE::SandboxedEditing::SActiveSandboxToolbar::GetLeaveButtonToolTipText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SActiveSandboxToolbar.h, строка 35 · prototype

```
FText UE::SandboxedEditing::SActiveSandboxToolbar::GetLeaveButtonToolTipText() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159003)

Комментарий исходника

```
@return Tooltip text to display for the leave button
```

<a id="sym-159008"></a>

## UE::SandboxedEditing::SPersistOperationWidget::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.cpp, строка 23 · function

```
void UE::SandboxedEditing::SPersistOperationWidget::Construct(const FArguments & InArgs,const TSharedRef<FPersistOperationViewModel> & InViewModel)
```

AST · строки 23–59

```
25 Записывает в ViewModel значение InViewModel
27 Объявляет — const FFileStateColumnRegistry Columns = GetColumnsForPersist(ViewModel.ToSharedRef());
28 Объявляет — const TSharedRef<FFilterFileStateViewModel> FilterViewModel = MakeShared<FFilterFileStateViewModel>(Columns.ToBehaviorArray());
29 Объявляет — const TSharedRef<FStaticFileStateViewModel> FileStateViewModel = MakeShared<FStaticFileStateViewModel>( Columns.ColumnBehaviors, MakeItemsFromFileChanges(ViewModel->GetPersistableFiles()), FilterViewModel );
35 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5.f) [ SNew(SFilterableFileStateListView, FileStateViewModel, FilterViewModel) .ColumnFactories(Columns.ColumnFactories) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(5.f) [ MakeButtonArea() ] ] ]
```

<a id="sym-159009"></a>

## UE::SandboxedEditing::SPersistOperationWidget::MakeButtonArea

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.cpp, строка 61 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SPersistOperationWidget::MakeButtonArea()
```

AST · строки 61–82

```
63 Возвращает SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SPositiveActionButton) .Text(LOCTEXT("PersistButton", "Persist")) .IsEnabled(this, &SPersistOperationWidget::IsPersistButtonEnabled) .OnClicked(this, &SPersistOperationWidget::OnClickPersist) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SPersistOperationWidget::OnClickCancel) ]
```

<a id="sym-159010"></a>

## UE::SandboxedEditing::SPersistOperationWidget::IsPersistButtonEnabled

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.cpp, строка 84 · function

```
bool UE::SandboxedEditing::SPersistOperationWidget::IsPersistButtonEnabled() const
```

Возвращает результат ViewModel->AreAnyFilesMarkedForPersist без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает ViewModel->AreAnyFilesMarkedForPersist()
```

<a id="sym-159011"></a>

## UE::SandboxedEditing::SPersistOperationWidget::OnClickPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.cpp, строка 89 · function

```
FReply UE::SandboxedEditing::SPersistOperationWidget::OnClickPersist() const
```

AST · строки 89–93

```
91 Вызывает ViewModel->ConfirmPersist()
92 Возвращает FReply::Handled()
```

<a id="sym-159012"></a>

## UE::SandboxedEditing::SPersistOperationWidget::OnClickCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.cpp, строка 95 · function

```
FReply UE::SandboxedEditing::SPersistOperationWidget::OnClickCancel() const
```

AST · строки 95–99

```
97 Вызывает ViewModel->CancelPersist()
98 Возвращает FReply::Handled()
```

<a id="sym-159013"></a>

## UE::SandboxedEditing::SPersistOperationWidget::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.h, строка 18 · function

```
UE::SandboxedEditing::SPersistOperationWidget::SLATE_BEGIN_ARGS(SPersistOperationWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-159014"></a>

## UE::SandboxedEditing::SPersistOperationWidget::SLATE_END_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.h, строка 19 · prototype

```
UE::SandboxedEditing::SPersistOperationWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-159015"></a>

## UE::SandboxedEditing::SPersistOperationWidget::IsPersistButtonEnabled

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.h, строка 28 · prototype

```
bool UE::SandboxedEditing::SPersistOperationWidget::IsPersistButtonEnabled() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159010)

<a id="sym-159016"></a>

## UE::SandboxedEditing::SPersistOperationWidget::MakeButtonArea

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SPersistOperationWidget::MakeButtonArea()
```

[Разбор связанной реализации](symbols-0160.md#sym-159009)

<a id="sym-159017"></a>

## UE::SandboxedEditing::SPersistOperationWidget::OnClickPersist

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.h, строка 31 · prototype

```
FReply UE::SandboxedEditing::SPersistOperationWidget::OnClickPersist() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159011)

<a id="sym-159018"></a>

## UE::SandboxedEditing::SPersistOperationWidget::OnClickCancel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Sandboxed/SPersistOperationWidget.h, строка 32 · prototype

```
FReply UE::SandboxedEditing::SPersistOperationWidget::OnClickCancel() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159012)

<a id="sym-159019"></a>

## UE::SandboxedEditing::FileActionDetail::GetActionBrush

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.cpp, строка 19 · function

```
const FSlateBrush * UE::SandboxedEditing::FileActionDetail::GetActionBrush(FileSandboxCore::ESandboxFileChange InChange)
```

AST · строки 19–29

```
21 Выбор ветви — switch (InChange)
23   Ветка FileSandboxCore::ESandboxFileChange::Added
23     Возвращает FRevisionControlStyleManager::Get().GetBrush("RevisionControl.OpenForAdd")
24   Ветка FileSandboxCore::ESandboxFileChange::Removed
24     Возвращает FRevisionControlStyleManager::Get().GetBrush("RevisionControl.MarkedForDelete")
25   Ветка FileSandboxCore::ESandboxFileChange::Edited
25     Возвращает FRevisionControlStyleManager::Get().GetBrush("RevisionControl.CheckedOut")
26   Ветка FileSandboxCore::ESandboxFileChange::None
26     Операция — [[fallthrough]];
27   Ветка default
27     Возвращает nullptr
```

<a id="sym-159020"></a>

## UE::SandboxedEditing::FileActionDetail::GetActionToolTipText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.cpp, строка 31 · function

```
FText UE::SandboxedEditing::FileActionDetail::GetActionToolTipText(FileSandboxCore::ESandboxFileChange InChange)
```

AST · строки 31–41

```
33 Выбор ветви — switch (InChange)
35   Ветка FileSandboxCore::ESandboxFileChange::Added
35     Возвращает LOCTEXT("Added", "Marked for add")
36   Ветка FileSandboxCore::ESandboxFileChange::Removed
36     Возвращает LOCTEXT("Removed", "Marked for delete")
37   Ветка FileSandboxCore::ESandboxFileChange::Edited
37     Возвращает LOCTEXT("Edited", "File is edited")
38   Ветка FileSandboxCore::ESandboxFileChange::None
38     Операция — [[fallthrough]];
39   Ветка default
39     Возвращает FText::GetEmpty()
```

<a id="sym-159021"></a>

## UE::SandboxedEditing::FActionFileStateColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.cpp, строка 44 · function

```
void UE::SandboxedEditing::FActionFileStateColumn::PopulateSearchTerms(const TSharedPtr<FFileStateItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

AST · строки 44–61

```
46 Выбор ветви — switch (InRowData->Action)
48   Ветка FileSandboxCore::ESandboxFileChange::Added
49     Вызывает OutSearchTerms.Add(TEXT("add"))
50     Выходит из ближайшего цикла или switch — break;
51   Ветка FileSandboxCore::ESandboxFileChange::Removed
52     Вызывает OutSearchTerms.Add(TEXT("remove"))
53     Вызывает OutSearchTerms.Add(TEXT("delete"))
54     Выходит из ближайшего цикла или switch — break;
55   Ветка FileSandboxCore::ESandboxFileChange::Edited
56     Вызывает OutSearchTerms.Add(TEXT("edit"))
57     Вызывает OutSearchTerms.Add(TEXT("modify"))
58     Выходит из ближайшего цикла или switch — break;
59   Ветка default
59     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-159022"></a>

## UE::SandboxedEditing::FActionFileStateColumn::SortBy

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.cpp, строка 63 · function

```
bool UE::SandboxedEditing::FActionFileStateColumn::SortBy(const TSharedPtr<FFileStateItem> & Lhs,const TSharedPtr<FFileStateItem> & Rhs,EColumnSortMode::Type SortMode) const
```

AST · строки 63–69

```
66 Возвращает SortMode == EColumnSortMode::Ascending ? static_cast<uint8>(Lhs->Action) < static_cast<uint8>(Rhs->Action) : static_cast<uint8>(Lhs->Action) > static_cast<uint8>(Rhs->Action)
```

<a id="sym-159023"></a>

## UE::SandboxedEditing::FActionFileStateColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.cpp, строка 71 · function

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FActionFileStateColumn::MakeColumnArguments()
```

AST · строки 71–82

```
73 Возвращает SHeaderRow::FColumn::FArguments() .ColumnId(FileActionColumn) .DefaultLabel(FText::GetEmpty()) .ToolTipText(LOCTEXT("ToolTip", "The action that was performed on the file")) .FixedWidth(FSandboxedEditingStyle::Get().GetFloat("SandboxedEditing.FileActions.FileActionColumn.FixedWidth")) .ShouldGenerateWidget(true) [ SNullWidget::NullWidget ]
```

<a id="sym-159024"></a>

## UE::SandboxedEditing::FActionFileStateColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.cpp, строка 84 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FActionFileStateColumn::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

AST · строки 84–95

```
86 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.FileActions.FileActionColumn.Padding")) [ SNew(SImage) .Image(FileActionDetail::GetActionBrush(InArgs.RowData->Action)) .ToolTipText(FileActionDetail::GetActionToolTipText(InArgs.RowData->Action)) ]
```

<a id="sym-159025"></a>

## UE::SandboxedEditing::FActionFileStateColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.h, строка 15 · prototype

```
void UE::SandboxedEditing::FActionFileStateColumn::PopulateSearchTerms(const TSharedPtr<FFileStateItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159021)

Комментарий исходника

```
~ Begin IFileStateColumnBehavior Interface
```

<a id="sym-159026"></a>

## UE::SandboxedEditing::FActionFileStateColumn::CanSort

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.h, строка 16 · function

```
bool UE::SandboxedEditing::FActionFileStateColumn::CanSort() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-159027"></a>

## UE::SandboxedEditing::FActionFileStateColumn::SortBy

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.h, строка 17 · prototype

```
bool UE::SandboxedEditing::FActionFileStateColumn::SortBy(const TSharedPtr<FFileStateItem> & Lhs,const TSharedPtr<FFileStateItem> & Rhs,EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159022)

<a id="sym-159028"></a>

## UE::SandboxedEditing::FActionFileStateColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.h, строка 21 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FActionFileStateColumn::MakeColumnArguments()
```

[Разбор связанной реализации](symbols-0160.md#sym-159023)

Комментарий исходника

```
~ Begin IFileStateWidgetFactory Interface
```

<a id="sym-159029"></a>

## UE::SandboxedEditing::FActionFileStateColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/ActionFileStateColumn.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FActionFileStateColumn::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159024)

<a id="sym-159030"></a>

## UE::SandboxedEditing::PathFileColumnDetail::MakeProjectRelative

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.cpp, строка 18 · function

```
FString UE::SandboxedEditing::PathFileColumnDetail::MakeProjectRelative(const FString & InPath)
```

AST · строки 18–38

```
20 Объявляет — const FString AbsPath = FPaths::ConvertRelativePathToFull(InPath);
23 Объявляет — FString Result = AbsPath;
24 Если (FPaths::MakePathRelativeTo(Result, *FPaths::ProjectContentDir()))
26   Возвращает Result
30 Записывает в Result значение AbsPath
31 Если (FPaths::MakePathRelativeTo(Result, *FPaths::ProjectDir()))
33   Возвращает Result
37 Возвращает AbsPath
```

<a id="sym-159031"></a>

## UE::SandboxedEditing::FPathFileStateColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.cpp, строка 41 · function

```
void UE::SandboxedEditing::FPathFileStateColumn::PopulateSearchTerms(const TSharedPtr<FFileStateItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

AST · строки 41–46

```
43 Вызывает OutSearchTerms.Add( PathFileColumnDetail::MakeProjectRelative(InRowData->NonSandboxFile) )
```

<a id="sym-159032"></a>

## UE::SandboxedEditing::FPathFileStateColumn::SortBy

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.cpp, строка 48 · function

```
bool UE::SandboxedEditing::FPathFileStateColumn::SortBy(const TSharedPtr<FFileStateItem> & Lhs,const TSharedPtr<FFileStateItem> & Rhs,EColumnSortMode::Type SortMode) const
```

AST · строки 48–53

```
50 Объявляет — const FString LhsPath = PathFileColumnDetail::MakeProjectRelative(Lhs->NonSandboxFile);
51 Объявляет — const FString RhsPath = PathFileColumnDetail::MakeProjectRelative(Rhs->NonSandboxFile);
52 Возвращает SortMode == EColumnSortMode::Ascending ? LhsPath < RhsPath : LhsPath > RhsPath
```

<a id="sym-159033"></a>

## UE::SandboxedEditing::FPathFileStateColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.cpp, строка 55 · function

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FPathFileStateColumn::MakeColumnArguments()
```

AST · строки 55–63

```
57 Возвращает SHeaderRow::FColumn::FArguments() .ColumnId(FilePathColumn) .FillWidth(FSandboxedEditingStyle::Get().GetFloat("SandboxedEditing.FileActions.PathColumn.FillWidth")) .DefaultLabel(LOCTEXT("Name.Label", "Path")) .ToolTipText(LOCTEXT("Name.Description", "The absolute file path to the file")) .ShouldGenerateWidget(true)
```

<a id="sym-159034"></a>

## UE::SandboxedEditing::FPathFileStateColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.cpp, строка 65 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FPathFileStateColumn::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

AST · строки 65–83

```
67 Объявляет — const FText DisplayText = FText::AsCultureInvariant( PathFileColumnDetail::MakeProjectRelative(InArgs.RowData->NonSandboxFile) );
70 Объявляет — const FText AbsPath = FText::AsCultureInvariant( FPaths::ConvertRelativePathToFull(InArgs.RowData->NonSandboxFile) );
73 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.FileActions.PathColumn.Padding")) [ SNew(STextBlock) .Text(DisplayText) .ToolTipText(AbsPath) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .HighlightText(InArgs.HighlightText) ]
```

<a id="sym-159035"></a>

## UE::SandboxedEditing::FPathFileStateColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.h, строка 16 · prototype

```
void UE::SandboxedEditing::FPathFileStateColumn::PopulateSearchTerms(const TSharedPtr<FFileStateItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159031)

Комментарий исходника

```
~ Begin IFileStateColumnBehavior Interface
```

<a id="sym-159036"></a>

## UE::SandboxedEditing::FPathFileStateColumn::CanSort

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.h, строка 17 · function

```
bool UE::SandboxedEditing::FPathFileStateColumn::CanSort() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-159037"></a>

## UE::SandboxedEditing::FPathFileStateColumn::SortBy

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.h, строка 18 · prototype

```
bool UE::SandboxedEditing::FPathFileStateColumn::SortBy(const TSharedPtr<FFileStateItem> & Lhs,const TSharedPtr<FFileStateItem> & Rhs,EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159032)

<a id="sym-159038"></a>

## UE::SandboxedEditing::FPathFileStateColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.h, строка 22 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FPathFileStateColumn::MakeColumnArguments()
```

[Разбор связанной реализации](symbols-0160.md#sym-159033)

Комментарий исходника

```
~ Begin IFileStateWidgetFactory Interface
```

<a id="sym-159039"></a>

## UE::SandboxedEditing::FPathFileStateColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PathFileStateColumn.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FPathFileStateColumn::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159034)

<a id="sym-159040"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::FPersistFileStateColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.cpp, строка 16 · function

```
UE::SandboxedEditing::FPersistFileStateColumn::FPersistFileStateColumn(const TSharedRef<FPersistOperationViewModel> & InPersistViewModel)
```

AST · строки 16–20

```
19 Инициализирует — : PersistViewModel(InPersistViewModel)
20 Пустое тело функции.
```

<a id="sym-159041"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.cpp, строка 22 · function

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FPersistFileStateColumn::MakeColumnArguments()
```

AST · строки 22–33

```
24 Возвращает SHeaderRow::FColumn::FArguments() .ColumnId(PersistCheckboxColumn) .FixedWidth(FSandboxedEditingStyle::Get().GetFloat("SandboxedEditing.FileActions.PersistCheckbox.FixedWidth")) .ShouldGenerateWidget(true) [ SNew(SCheckBox) .IsChecked_Raw(this, &FPersistFileStateColumn::GetToggleRootSelectedState) .OnCheckStateChanged_Raw(this, &FPersistFileStateColumn::OnToggleRootSelectedCheckBox) ]
```

<a id="sym-159042"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.cpp, строка 35 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FPersistFileStateColumn::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

AST · строки 35–51

```
37 Объявляет — const int32 Index = PersistViewModel->GetPersistableFiles().NonSandboxPaths.IndexOfByKey(InArgs.RowData->NonSandboxFile);
38 Если (Index == INDEX_NONE)
40   Возвращает SNullWidget::NullWidget
43 Возвращает SNew(SBox) .HAlign(HAlign_Center) .Padding(FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.FileActions.PersistCheckbox.Padding")) [ SNew(SCheckBox) .IsChecked_Raw(this, &FPersistFileStateColumn::GetItemCheckBoxState, Index) .OnCheckStateChanged_Raw(this, &FPersistFileStateColumn::SetItemCheckBoxState, Index) ]
```

<a id="sym-159043"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::GetToggleRootSelectedState

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.cpp, строка 53 · function

```
ECheckBoxState UE::SandboxedEditing::FPersistFileStateColumn::GetToggleRootSelectedState() const
```

AST · строки 53–56

```
55 Возвращает PersistViewModel->AreAllFilesMarkedForPersist() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-159044"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::OnToggleRootSelectedCheckBox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.cpp, строка 58 · function

```
void UE::SandboxedEditing::FPersistFileStateColumn::OnToggleRootSelectedCheckBox(ECheckBoxState InNewState) const
```

Передаёт управление PersistViewModel->SetAllFilesPersisted с аргументами InNewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает PersistViewModel->SetAllFilesPersisted(InNewState == ECheckBoxState::Checked)
```

<a id="sym-159045"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::GetItemCheckBoxState

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.cpp, строка 63 · function

```
ECheckBoxState UE::SandboxedEditing::FPersistFileStateColumn::GetItemCheckBoxState(int32 InIndex) const
```

AST · строки 63–68

```
65 Возвращает PersistViewModel->IsFileMarkedForPersist(InIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-159046"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::SetItemCheckBoxState

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.cpp, строка 70 · function

```
void UE::SandboxedEditing::FPersistFileStateColumn::SetItemCheckBoxState(ECheckBoxState InNewState,int32 InIndex) const
```

Передаёт управление PersistViewModel->SetFilePersisted с аргументами InIndex, InNewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает PersistViewModel->SetFilePersisted(InIndex, InNewState == ECheckBoxState::Checked)
```

<a id="sym-159047"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::FPersistFileStateColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 16 · prototype

```
UE::SandboxedEditing::FPersistFileStateColumn::FPersistFileStateColumn(const TSharedRef<FPersistOperationViewModel> & InPersistViewModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159040)

<a id="sym-159048"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 19 · function

```
void UE::SandboxedEditing::FPersistFileStateColumn::PopulateSearchTerms(const TSharedPtr<FFileStateItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-159049"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::CanSort

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 20 · function

```
bool UE::SandboxedEditing::FPersistFileStateColumn::CanSort() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-159050"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::SortBy

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 21 · function

```
bool UE::SandboxedEditing::FPersistFileStateColumn::SortBy(const TSharedPtr<FFileStateItem> & Lhs,const TSharedPtr<FFileStateItem> & Rhs,EColumnSortMode::Type SortMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-159051"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 25 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FPersistFileStateColumn::MakeColumnArguments()
```

[Разбор связанной реализации](symbols-0160.md#sym-159041)

Комментарий исходника

```
~ Begin IFileStateWidgetFactory Interface
```

<a id="sym-159052"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 26 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FPersistFileStateColumn::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159042)

<a id="sym-159053"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::GetToggleRootSelectedState

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 34 · prototype

```
ECheckBoxState UE::SandboxedEditing::FPersistFileStateColumn::GetToggleRootSelectedState() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159043)

<a id="sym-159054"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::OnToggleRootSelectedCheckBox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 35 · prototype

```
void UE::SandboxedEditing::FPersistFileStateColumn::OnToggleRootSelectedCheckBox(ECheckBoxState InNewState) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159044)

<a id="sym-159055"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::GetItemCheckBoxState

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 37 · prototype

```
ECheckBoxState UE::SandboxedEditing::FPersistFileStateColumn::GetItemCheckBoxState(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159045)

<a id="sym-159056"></a>

## UE::SandboxedEditing::FPersistFileStateColumn::SetItemCheckBoxState

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/PersistFileStateColumn.h, строка 38 · prototype

```
void UE::SandboxedEditing::FPersistFileStateColumn::SetItemCheckBoxState(ECheckBoxState InNewState,int32 InIndex) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159046)

<a id="sym-159057"></a>

## UE::SandboxedEditing::TimestampDetail::FormatRelativeTime

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.cpp, строка 17 · function

```
FText UE::SandboxedEditing::TimestampDetail::FormatRelativeTime(const FDateTime & EventTime,const FDateTime * CurrTime=nullptr)
```

AST · строки 17–53

```
19 Объявляет — FDateTime BaseTime = CurrTime ? *CurrTime : FDateTime::UtcNow();
21 Объявляет — FTimespan TimeSpan = BaseTime - EventTime;
22 Объявляет — int32 Days = TimeSpan.GetDays();
23 Объявляет — int32 Hours = TimeSpan.GetHours();
25 Если (Days >= 1)
27   Возвращает Hours > 0 ? FText::Format(LOCTEXT("DaysHours", "{0} {0}|plural(one=Day,other=Days), {1} {1}|plural(one=Hour,other=Hours) Ago"), Days, Hours) : FText::Format(LOCTEXT("Days", "{0} {0}|plural(one=Day,other=Days) Ago"), Days)
32 Объявляет — int32 Minutes = TimeSpan.GetMinutes();
33 Если (Hours >= 1)
35   Возвращает Minutes > 0 ? FText::Format(LOCTEXT("HoursMins", "{0} {0}|plural(one=Hour,other=Hours), {1} {1}|plural(one=Minute,other=Minutes) Ago"), Hours, Minutes) : FText::Format(LOCTEXT("Hours", "{0} {0}|plural(one=Hour,other=Hours) Ago"), Hours)
40 Объявляет — int32 Seconds = TimeSpan.GetSeconds();
41 Если (Minutes >= 1)
43   Возвращает Seconds > 0 ? FText::Format(LOCTEXT("MinsSecs", "{0} {0}|plural(one=Minute,other=Minutes), {1} {1}|plural(one=Second,other=Seconds) Ago"), Minutes, Seconds) : FText::Format(LOCTEXT("Mins", "{0} {0}|plural(one=Minute,other=Minutes) Ago"), Minutes, Seconds)
48 Если (Seconds >= 1)
50   Возвращает FText::Format(LOCTEXT("Secs", "{0} {0}|plural(one=Second,other=Seconds) Ago"), Seconds)
52 Возвращает LOCTEXT("Now", "Now")
```

<a id="sym-159058"></a>

## UE::SandboxedEditing::TimestampDetail::GetRelativeTimestamp

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.cpp, строка 55 · function

```
FText UE::SandboxedEditing::TimestampDetail::GetRelativeTimestamp(const FFileStateItem & InItem)
```

AST · строки 55–60

```
57 Возвращает InItem.HasValidTimestamp() ? FormatRelativeTime(InItem.Timestamp) : LOCTEXT("NotApplicable", "n/a")
```

<a id="sym-159059"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.cpp, строка 63 · function

```
void UE::SandboxedEditing::FTimestampFileStateColumn::PopulateSearchTerms(const TSharedPtr<FFileStateItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

AST · строки 63–68

```
65 Вызывает OutSearchTerms.Add( TimestampDetail::GetRelativeTimestamp(*InRowData).ToString() )
```

<a id="sym-159060"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::SortBy

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.cpp, строка 70 · function

```
bool UE::SandboxedEditing::FTimestampFileStateColumn::SortBy(const TSharedPtr<FFileStateItem> & Lhs,const TSharedPtr<FFileStateItem> & Rhs,EColumnSortMode::Type SortMode) const
```

AST · строки 70–76

```
73 Возвращает SortMode == EColumnSortMode::Ascending ? Lhs->Timestamp < Rhs->Timestamp : Lhs->Timestamp > Rhs->Timestamp
```

<a id="sym-159061"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.cpp, строка 78 · function

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnArguments()
```

AST · строки 78–85

```
80 Возвращает SHeaderRow::FColumn::FArguments() .ColumnId(FileTimestampColumn) .FixedWidth(FSandboxedEditingStyle::Get().GetFloat("SandboxedEditing.FileActions.TimestampColumn.FillWidth")) .DefaultLabel(LOCTEXT("Name.Label", "Time")) .ToolTipText(LOCTEXT("Name.Description", "Indicates when this action was performed"))
```

<a id="sym-159062"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.cpp, строка 87 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

AST · строки 87–98

```
89 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.FileActions.TimestampColumn.Padding")) [ SNew(STextBlock) .Text_Lambda([Item = InArgs.RowData] { return TimestampDetail::GetRelativeTimestamp(*Item); }) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .HighlightText(InArgs.HighlightText) ]
```

<a id="sym-159063"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnWidget::__anon1dcdc46a0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.cpp, строка 94 · function

```
UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnWidget::__anon1dcdc46a0102
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [Item = InArgs.RowData]
94 Возвращает TimestampDetail::GetRelativeTimestamp(*Item)
```

<a id="sym-159064"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.h, строка 16 · prototype

```
void UE::SandboxedEditing::FTimestampFileStateColumn::PopulateSearchTerms(const TSharedPtr<FFileStateItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159059)

Комментарий исходника

```
~ Begin IFileStateColumnBehavior Interface
```

<a id="sym-159065"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::CanSort

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.h, строка 17 · function

```
bool UE::SandboxedEditing::FTimestampFileStateColumn::CanSort() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-159066"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::SortBy

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.h, строка 18 · prototype

```
bool UE::SandboxedEditing::FTimestampFileStateColumn::SortBy(const TSharedPtr<FFileStateItem> & Lhs,const TSharedPtr<FFileStateItem> & Rhs,EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159060)

<a id="sym-159067"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.h, строка 22 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnArguments()
```

[Разбор связанной реализации](symbols-0160.md#sym-159061)

Комментарий исходника

```
~ Begin IFileStateWidgetFactory Interface
```

<a id="sym-159068"></a>

## UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/Columns/TimestampFileStateColumn.h, строка 23 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FTimestampFileStateColumn::MakeColumnWidget(const FMakeFileStateColumnWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159062)

<a id="sym-159069"></a>

## UE::SandboxedEditing::SFileStateFilters::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateFilters.cpp, строка 12 · function

```
void UE::SandboxedEditing::SFileStateFilters::Construct(const FArguments & InArgs,const TSharedRef<FFilterFileStateViewModel> & InFilterModel)
```

AST · строки 12–24

```
14 Записывает в FilterViewModel значение InFilterModel
16 Операция — ChildSlot [ SNew(SSearchBox) .HintText(LOCTEXT("SearchHint", "Search file states")) .OnTextChanged(this, &SFileStateFilters::OnSearchTextChanged) .OnTextCommitted(this, &SFileStateFilters::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true) ]
```

<a id="sym-159070"></a>

## UE::SandboxedEditing::SFileStateFilters::OnSearchTextChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateFilters.cpp, строка 26 · function

```
void UE::SandboxedEditing::SFileStateFilters::OnSearchTextChanged(const FText & Text) const
```

Передаёт управление FilterViewModel->SetSearchText с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FilterViewModel->SetSearchText(Text)
```

<a id="sym-159071"></a>

## UE::SandboxedEditing::SFileStateFilters::OnSearchTextCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateFilters.cpp, строка 31 · function

```
void UE::SandboxedEditing::SFileStateFilters::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type Arg)
```

AST · строки 31–37

```
33 Если (!InFilterText.EqualTo(FilterViewModel->GetSearchText()))
35   Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-159072"></a>

## UE::SandboxedEditing::SFileStateFilters::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateFilters.h, строка 17 · function

```
UE::SandboxedEditing::SFileStateFilters::SLATE_BEGIN_ARGS(SFileStateFilters)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-159073"></a>

## UE::SandboxedEditing::SFileStateFilters::SLATE_END_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateFilters.h, строка 18 · prototype

```
UE::SandboxedEditing::SFileStateFilters::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-159074"></a>

## UE::SandboxedEditing::SFileStateFilters::OnSearchTextChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateFilters.h, строка 27 · prototype

```
void UE::SandboxedEditing::SFileStateFilters::OnSearchTextChanged(const FText & Text) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159070)

<a id="sym-159075"></a>

## UE::SandboxedEditing::SFileStateFilters::OnSearchTextCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateFilters.h, строка 28 · prototype

```
void UE::SandboxedEditing::SFileStateFilters::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type Arg)
```

[Разбор связанной реализации](symbols-0160.md#sym-159071)

<a id="sym-159076"></a>

## UE::SandboxedEditing::SFileStateListRow::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListRow.cpp, строка 9 · function

```
void UE::SandboxedEditing::SFileStateListRow::Construct(const FArguments & InArgs,const TSharedRef<FFileStateItem> & InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 9–19

```
11 Записывает в Item значение InItem
12 Записывает в ColumnFactoryMap значение InArgs._ColumnFactories
13 Записывает в HighlightText значение InArgs._HighlightText
15 Вызывает SMultiColumnTableRow::Construct( SMultiColumnTableRow::FArguments().Padding(InArgs._Padding), InOwnerTable )
```

<a id="sym-159077"></a>

## UE::SandboxedEditing::SFileStateListRow::GenerateWidgetForColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListRow.cpp, строка 21 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SFileStateListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 21–32

```
23 Если (TSharedRef<IFileStateColumnWidgetFactory>* Factory = ColumnFactoryMap.Find(InColumnName))
25   Возвращает Factory->Get().MakeColumnWidget( FMakeFileStateColumnWidgetArgs(Item, HighlightText) )
30 Вызывает checkNoEntry()
31 Возвращает SNullWidget::NullWidget
```

<a id="sym-159078"></a>

## UE::SandboxedEditing::SFileStateListRow::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListRow.h, строка 19 · function

```
UE::SandboxedEditing::SFileStateListRow::SLATE_BEGIN_ARGS(SFileStateListRow)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-159079"></a>

## UE::SandboxedEditing::SFileStateListRow::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListRow.h, строка 21 · prototype

```
UE::SandboxedEditing::SFileStateListRow::SLATE_ARGUMENT(FFileStateColumnFactoryMap,ColumnFactories)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Used to build the columns.
```

<a id="sym-159080"></a>

## UE::SandboxedEditing::SFileStateListRow::GenerateWidgetForColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListRow.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SFileStateListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159077)

Комментарий исходника

```
~ Begin SMultiColumnTableRow Interface
```

<a id="sym-159081"></a>

## UE::SandboxedEditing::SFileStateListView::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.cpp, строка 17 · function

```
void UE::SandboxedEditing::SFileStateListView::Construct(const FArguments & InArgs,const TSharedRef<IFileStateViewModel> & InViewModel)
```

AST · строки 17–55

```
19 Записывает в ViewModel значение InViewModel
20 Записывает в ColumnFactories значение InArgs._ColumnFactories
21 Записывает в HighlightText значение InArgs._HighlightText
22 Записывает в OverrideOverlayText значение InArgs._OverrideOverlayText
23 Записывает в NoChangesText значение InArgs._NoChangesText.IsEmpty() ? LOCTEXT("NoItemsDefault", "No file changes have been made in the sandbox.") : InArgs._NoChangesText
26 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<FFileStateItem>>) .ListItemsSource(&ViewModel->GetItems()) .OnGenerateRow(this, &SFileStateListView::OnGenerateRow) .SelectionMode(ESelectionMode::Multi) .HeaderRow(MakeHeaderRow()) .OnContextMenuOpening(InArgs._OnContextMenuOpening) ] +SOverlay::Slot() .Padding(0, 20, 0, 0) // To ensure the panel is below the row header. [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SFileStateListView::GetOverlayText) .Visibility(this, &SFileStateListView::GetOverlayTextVisibility) ] ] ]
54 Вызывает ViewModel->OnItemsChanged().AddSP(ListView.ToSharedRef(), &SListView<TSharedPtr<FFileStateItem>>::RequestListRefresh)
```

<a id="sym-159082"></a>

## UE::SandboxedEditing::SFileStateListView::GetSelectedFiles

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.cpp, строка 57 · function

```
TArray<TSharedPtr<FFileStateItem>> UE::SandboxedEditing::SFileStateListView::GetSelectedFiles() const
```

Возвращает результат ListView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает ListView->GetSelectedItems()
```

<a id="sym-159083"></a>

## UE::SandboxedEditing::SFileStateListView::MakeHeaderRow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.cpp, строка 62 · function

```
TSharedRef<SHeaderRow> UE::SandboxedEditing::SFileStateListView::MakeHeaderRow()
```

AST · строки 62–80

```
64 Объявляет — const TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow);
66 Перебор — for (FName ColumnId : ViewModel->GetDisplayedColumns())
68   Если (const TSharedRef<IFileStateColumnWidgetFactory>* Factory = ColumnFactories.Find(ColumnId))
70     Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs = Factory->Get().MakeColumnArguments();
71     Вызывает ColumnArgs .SortMode(ViewModel.ToSharedRef(), &IFileStateViewModel::GetColumnSortMode, ColumnId) .SortPriority(ViewModel.ToSharedRef(), &IFileStateViewModel::GetColumnSortPriority, ColumnId) .OnSort(ViewModel.ToSharedRef(), &IFileStateViewModel::OnColumnSortModeChanged)
75     Вызывает HeaderRow->AddColumn(ColumnArgs)
79 Возвращает HeaderRow
```

<a id="sym-159084"></a>

## UE::SandboxedEditing::SFileStateListView::OnGenerateRow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.cpp, строка 82 · function

```
TSharedRef<ITableRow> UE::SandboxedEditing::SFileStateListView::OnGenerateRow(TSharedPtr<FFileStateItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 82–91

```
84 Вызывает check(InItem)
85 Объявляет — const FMargin Padding = FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.FileActions.RowPadding");
87 Возвращает SNew(SFileStateListRow, InItem.ToSharedRef(), InOwnerTable) .ColumnFactories(ColumnFactories) .Padding(Padding) .HighlightText(HighlightText)
```

<a id="sym-159085"></a>

## UE::SandboxedEditing::SFileStateListView::GetOverlayText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.cpp, строка 93 · function

```
FText UE::SandboxedEditing::SFileStateListView::GetOverlayText() const
```

AST · строки 93–104

```
95 Объявляет — const FText Override = OverrideOverlayText.IsBound() || OverrideOverlayText.IsSet() ? OverrideOverlayText.Get() : FText::GetEmpty();
96 Если (!Override.IsEmpty())
98   Возвращает Override
101 Возвращает ViewModel->GetItems().IsEmpty() ? NoChangesText : FText::GetEmpty()
```

<a id="sym-159086"></a>

## UE::SandboxedEditing::SFileStateListView::GetOverlayTextVisibility

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.cpp, строка 106 · function

```
EVisibility UE::SandboxedEditing::SFileStateListView::GetOverlayTextVisibility() const
```

AST · строки 106–109

```
108 Возвращает GetOverlayText().IsEmpty() ? EVisibility::Collapsed : EVisibility::HitTestInvisible
```

<a id="sym-159087"></a>

## UE::SandboxedEditing::SFileStateListView::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.h, строка 24 · function

```
UE::SandboxedEditing::SFileStateListView::SLATE_BEGIN_ARGS(SFileStateListView)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-159088"></a>

## UE::SandboxedEditing::SFileStateListView::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.h, строка 27 · prototype

```
UE::SandboxedEditing::SFileStateListView::SLATE_ARGUMENT(FFileStateColumnFactoryMap,ColumnFactories)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Used to build the columns.
```

<a id="sym-159089"></a>

## UE::SandboxedEditing::SFileStateListView::GetSelectedFiles

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.h, строка 47 · prototype

```
TArray<TSharedPtr<FFileStateItem>> UE::SandboxedEditing::SFileStateListView::GetSelectedFiles() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159082)

Комментарий исходника

```
@return Selected items.
```

<a id="sym-159090"></a>

## UE::SandboxedEditing::SFileStateListView::MakeHeaderRow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.h, строка 68 · prototype

```
TSharedRef<SHeaderRow> UE::SandboxedEditing::SFileStateListView::MakeHeaderRow()
```

[Разбор связанной реализации](symbols-0160.md#sym-159083)

Комментарий исходника

```
@return The header row to display at the top of the table
```

<a id="sym-159091"></a>

## UE::SandboxedEditing::SFileStateListView::OnGenerateRow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.h, строка 71 · prototype

```
TSharedRef<ITableRow> UE::SandboxedEditing::SFileStateListView::OnGenerateRow(TSharedPtr<FFileStateItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159084)

Комментарий исходника

```
@return Widget for the items
```

<a id="sym-159092"></a>

## UE::SandboxedEditing::SFileStateListView::GetOverlayText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.h, строка 74 · prototype

```
FText UE::SandboxedEditing::SFileStateListView::GetOverlayText() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159085)

Комментарий исходника

```
@return Text to display in the content, e.g. when there's no items.
```

<a id="sym-159093"></a>

## UE::SandboxedEditing::SFileStateListView::GetOverlayTextVisibility

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFileStateListView.h, строка 76 · prototype

```
EVisibility UE::SandboxedEditing::SFileStateListView::GetOverlayTextVisibility() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159086)

Комментарий исходника

```
@return The visibility of the overlay text
```

<a id="sym-159094"></a>

## UE::SandboxedEditing::SFilterableFileStateListView::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFilterableFileStateListView.cpp, строка 15 · function

```
void UE::SandboxedEditing::SFilterableFileStateListView::Construct(const FArguments & InArgs,const TSharedRef<IFileStateViewModel> & InFileActionsViewModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel)
```

AST · строки 15–50

```
21 Записывает в FileActionViewModel значение InFileActionsViewModel
22 Записывает в FilterViewModel значение InFilterViewModel
24 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(1.f) [ SNew(SFileStateFilters, InFilterViewModel) ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(1.f) [ SNew(SBorder) [ SAssignNew(FileStateWidget, SFileStateListView, InFileActionsViewModel) .ColumnFactories(InArgs._ColumnFactories) .HighlightText_Lambda([InFilterViewModel]{ return InFilterViewModel->GetSearchText(); }) .OverrideOverlayText(this, &SFilterableFileStateListView::GetOverrideOverlayText) .NoChangesText(InArgs._NoChangesText) .OnContextMenuOpening(InArgs._OnContextMenuOpening) ] ] ]
```

<a id="sym-159095"></a>

## UE::SandboxedEditing::SFilterableFileStateListView::Construct::__anon263c99dc0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFilterableFileStateListView.cpp, строка 43 · function

```
UE::SandboxedEditing::SFilterableFileStateListView::Construct::__anon263c99dc0102
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [InFilterViewModel]
43 Возвращает InFilterViewModel->GetSearchText()
```

<a id="sym-159096"></a>

## UE::SandboxedEditing::SFilterableFileStateListView::GetOverrideOverlayText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFilterableFileStateListView.cpp, строка 52 · function

```
FText UE::SandboxedEditing::SFilterableFileStateListView::GetOverrideOverlayText() const
```

AST · строки 52–58

```
54 Объявляет — const bool bAllFilteredOut = FilterViewModel->AreAnyFiltersActive() && FileActionViewModel->GetItems().IsEmpty();
55 Возвращает bAllFilteredOut ? LOCTEXT("AllFiltered", "All file actions are filtered.") : FText::GetEmpty()
```

<a id="sym-159097"></a>

## UE::SandboxedEditing::SFilterableFileStateListView::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFilterableFileStateListView.h, строка 24 · function

```
UE::SandboxedEditing::SFilterableFileStateListView::SLATE_BEGIN_ARGS(SFilterableFileStateListView)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-159098"></a>

## UE::SandboxedEditing::SFilterableFileStateListView::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFilterableFileStateListView.h, строка 27 · prototype

```
UE::SandboxedEditing::SFilterableFileStateListView::SLATE_ARGUMENT(FFileStateColumnFactoryMap,ColumnFactories)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Used to build the columns.
```

<a id="sym-159099"></a>

## UE::SandboxedEditing::SFilterableFileStateListView::GetListView

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFilterableFileStateListView.h, строка 46 · function

```
const TSharedPtr<SFileStateListView> & UE::SandboxedEditing::SFilterableFileStateListView::GetListView() const
```

Границы Ctags · строки 46–46

```
46 Возвращает FileStateWidget
```

<a id="sym-159100"></a>

## UE::SandboxedEditing::SFilterableFileStateListView::GetOverrideOverlayText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/FileState/SFilterableFileStateListView.h, строка 59 · prototype

```
FText UE::SandboxedEditing::SFilterableFileStateListView::GetOverrideOverlayText() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159096)

Комментарий исходника

```
@return Text indicating that all items are filtered out, or empty.
```

<a id="sym-159101"></a>

## UE::SandboxedEditing::SSandboxDescription::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/SSandboxDescription.cpp, строка 17 · function

```
void UE::SandboxedEditing::SSandboxDescription::Construct(const FArguments & InArgs,const TSharedRef<FSandboxMetaDataViewModel> & InMetaDataViewModel)
```

AST · строки 17–33

```
19 Записывает в MetaDataViewModel значение InMetaDataViewModel
20 Записывает в SandboxPathAttr значение InArgs._SandboxPath
22 Операция — ChildSlot [ SAssignNew(DescriptionTextCtrl, SMultiLineEditableTextBox) .SelectAllTextWhenFocused(true) .ModiferKeyForNewLine(EModifierKey::Shift) .AutoWrapText(true) .RevertTextOnEscape(true) .HintText(LOCTEXT("Description.Hint", "Enter a description...")) .Text(this, &SSandboxDescription::GetDescription) .OnTextCommitted(this, &SSandboxDescription::OnDescriptionCommitted) ]
```

<a id="sym-159102"></a>

## UE::SandboxedEditing::SSandboxDescription::GetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/SSandboxDescription.cpp, строка 35 · function

```
FText UE::SandboxedEditing::SSandboxDescription::GetDescription() const
```

AST · строки 35–45

```
37 Объявляет — const TOptional<FString> SandboxPath = SandboxPathAttr.Get();
38 Если (!SandboxPath)
40   Возвращает FText::GetEmpty()
43 Объявляет — const TOptional<FString> Description = MetaDataViewModel->GetDescription(*SandboxPath);
44 Возвращает Description ? FText::AsCultureInvariant(*Description) : FText::GetEmpty()
```

<a id="sym-159103"></a>

## UE::SandboxedEditing::SSandboxDescription::OnDescriptionCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/SSandboxDescription.cpp, строка 47 · function

```
void UE::SandboxedEditing::SSandboxDescription::OnDescriptionCommitted(const FText & InNewDescription,ETextCommit::Type InType) const
```

AST · строки 47–72

```
49 Объявляет — const TOptional<FString> SandboxPath = SandboxPathAttr.Get();
50 Если (!SandboxPath)
52   Завершает вызов без значения
55 Объявляет — const FString NewDescription = InNewDescription.ToString();
56 Объявляет — const TOptional<FString> CurrentDescription = MetaDataViewModel->GetDescription(*SandboxPath);
57 Если (!CurrentDescription || NewDescription == *CurrentDescription)
59   Завершает вызов без значения
62 Вызывает MetaDataViewModel->SetDescription(*SandboxPath, InNewDescription.ToString())
66 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
67 Объявляет — FNotificationInfo Info(LOCTEXT("DescriptionEdited", "Description updated"));
68 Записывает в Info.bFireAndForget значение true
69 Записывает в Info.ExpireDuration значение 4.f
70 Объявляет — const TSharedPtr<SNotificationItem> Notification = NotificationManager.AddNotification(Info);
71 Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-159104"></a>

## UE::SandboxedEditing::SSandboxDescription::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/SSandboxDescription.h, строка 21 · function

```
UE::SandboxedEditing::SSandboxDescription::SLATE_BEGIN_ARGS(SSandboxDescription)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-159105"></a>

## UE::SandboxedEditing::SSandboxDescription::SLATE_ATTRIBUTE

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/SSandboxDescription.h, строка 23 · prototype

```
UE::SandboxedEditing::SSandboxDescription::SLATE_ATTRIBUTE(TOptional<FString>,SandboxPath)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Path to the sandbox for which the description is being edited. Returning unset disables the edit box.
```

<a id="sym-159106"></a>

## UE::SandboxedEditing::SSandboxDescription::GetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/SSandboxDescription.h, строка 39 · prototype

```
FText UE::SandboxedEditing::SSandboxDescription::GetDescription() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159102)

<a id="sym-159107"></a>

## UE::SandboxedEditing::SSandboxDescription::OnDescriptionCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Shared/SSandboxDescription.h, строка 40 · prototype

```
void UE::SandboxedEditing::SSandboxDescription::OnDescriptionCommitted(const FText & InNewDescription,ETextCommit::Type InType) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159103)

<a id="sym-159108"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.cpp, строка 19 · function

```
void UE::SandboxedEditing::SSessionBrowserFrame::Construct(const FArguments & InArgs)
```

AST · строки 19–30

```
21 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(1.0f, 2.0f)) [ CreateContent(InArgs) ] ]
```

<a id="sym-159109"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::CreateContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.cpp, строка 32 · function

```
TSharedRef<SVerticalBox> UE::SandboxedEditing::SSessionBrowserFrame::CreateContent(const FArguments & InArgs)
```

AST · строки 32–61

```
34 Объявляет — const TSharedRef<SVerticalBox> Content = SNew(SVerticalBox);
36 Вызывает AppendControlWidget(InArgs, Content)
37 Вызывает AppendSearchWidget(InArgs, Content)
39 Объявляет — const TSharedRef<SSplitter> Splitter = SNew(SSplitter) .Orientation(Orient_Vertical) .MinimumSlotHeight(80.0f) // Prevent widgets from overlapping. +SSplitter::Slot() .Value(0.6) [ InArgs._SessionContent.Widget ];
50 Вызывает checkf(InArgs._SessionContent.Widget != SNullWidget::NullWidget, TEXT("This is a required argument."))
51 Операция — Content->AddSlot() .FillHeight(1.0f) .Padding(1.0f, 2.0f) [ Splitter ]
58 Вызывает AppendDetailsWidget(InArgs, Splitter)
60 Возвращает Content
```

<a id="sym-159110"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::AppendControlWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.cpp, строка 63 · function

```
void UE::SandboxedEditing::SSessionBrowserFrame::AppendControlWidget(const FArguments & InArgs,const TSharedRef<SVerticalBox> & Content)
```

AST · строки 63–82

```
65 Объявляет — const bool bHasControlWidget = InArgs._ControlContent.Widget != SNullWidget::NullWidget;
66 Если (bHasControlWidget)
68   Операция — Content->AddSlot() .AutoHeight() [ InArgs._ControlContent.Widget ]
74   Операция — Content->AddSlot() .AutoHeight() [ SNew(SSeparator) .Thickness(FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar").SeparatorThickness) .SeparatorImage(&FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>("ToolBar").SeparatorBrush) ]
```

<a id="sym-159111"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::AppendSearchWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.cpp, строка 84 · function

```
void UE::SandboxedEditing::SSessionBrowserFrame::AppendSearchWidget(const FArguments & InArgs,const TSharedRef<SVerticalBox> & Content)
```

AST · строки 84–96

```
86 Объявляет — const bool bHasSearchWidget = InArgs._SearchContent.Widget != SNullWidget::NullWidget;
87 Если (bHasSearchWidget)
89   Операция — Content->AddSlot() .AutoHeight() .Padding(0.f, 4.f, 0.f, 4.f) [ InArgs._SearchContent.Widget ]
```

<a id="sym-159112"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::AppendDetailsWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.cpp, строка 98 · function

```
void UE::SandboxedEditing::SSessionBrowserFrame::AppendDetailsWidget(const FArguments & InArgs,const TSharedRef<SSplitter> & Content)
```

AST · строки 98–113

```
100 Объявляет — const bool bHasDetailsWidget = InArgs._DetailsContent.Widget != SNullWidget::NullWidget;
101 Если (bHasDetailsWidget)
103   Операция — Content->AddSlot() .Value(0.4) [ SNew(SBox) .Padding(FMargin(2.0f, 0.0f)) [ InArgs._DetailsContent.Widget ] ]
```

<a id="sym-159113"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.h, строка 30 · function

```
UE::SandboxedEditing::SSessionBrowserFrame::SLATE_BEGIN_ARGS(SSessionBrowserFrame)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-159114"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::SLATE_NAMED_SLOT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.h, строка 31 · prototype

```
UE::SandboxedEditing::SSessionBrowserFrame::SLATE_NAMED_SLOT(FArguments,ControlContent)
```

[Одноимённые определения макроса](macros.md#macro-1812)

<a id="sym-159115"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::CreateContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.h, строка 42 · prototype

```
TSharedRef<SVerticalBox> UE::SandboxedEditing::SSessionBrowserFrame::CreateContent(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159109)

Комментарий исходника

```
Creates the layout
```

<a id="sym-159116"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::AppendControlWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.h, строка 45 · prototype

```
void UE::SandboxedEditing::SSessionBrowserFrame::AppendControlWidget(const FArguments & InArgs,const TSharedRef<SVerticalBox> & Content)
```

[Разбор связанной реализации](symbols-0160.md#sym-159110)

Комментарий исходника

```
Optionally adds the controls (above search), if specified by args.
```

<a id="sym-159117"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::AppendSearchWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.h, строка 47 · prototype

```
void UE::SandboxedEditing::SSessionBrowserFrame::AppendSearchWidget(const FArguments & InArgs,const TSharedRef<SVerticalBox> & Content)
```

[Разбор связанной реализации](symbols-0160.md#sym-159111)

Комментарий исходника

```
Optionally adds the search widget (above session content), if specified by args.
```

<a id="sym-159118"></a>

## UE::SandboxedEditing::SSessionBrowserFrame::AppendDetailsWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/GenericBrowser/SSessionBrowserFrame.h, строка 49 · prototype

```
void UE::SandboxedEditing::SSessionBrowserFrame::AppendDetailsWidget(const FArguments & InArgs,const TSharedRef<SSplitter> & Content)
```

[Разбор связанной реализации](symbols-0160.md#sym-159112)

Комментарий исходника

```
Optionally adds the controls (below session content), if specified by args.
```

<a id="sym-159119"></a>

## UE::SandboxedEditing::DescriptionDetail::FormatDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/DescriptionSandboxColumn.cpp, строка 19 · function

```
FText UE::SandboxedEditing::DescriptionDetail::FormatDescription(const FSandboxInfo & InRowData)
```

Возвращает результат FText::AsCultureInvariant с аргументами InRowData.Description. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FText::AsCultureInvariant(InRowData.Description)
```

<a id="sym-159120"></a>

## UE::SandboxedEditing::FDescriptionSandboxColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/DescriptionSandboxColumn.cpp, строка 25 · function

```
void UE::SandboxedEditing::FDescriptionSandboxColumn::PopulateSearchTerms(const TSharedPtr<FSandboxListItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

AST · строки 25–30

```
27 Вызывает OutSearchTerms.Add( DescriptionDetail::FormatDescription(InRowData->SandboxInfo).ToString() )
```

<a id="sym-159121"></a>

## UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/DescriptionSandboxColumn.cpp, строка 32 · function

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnArguments()
```

AST · строки 32–39

```
34 Возвращает SHeaderRow::FColumn::FArguments() .ColumnId(DescriptionSandboxColumn) .FillWidth(FSandboxedEditingStyle::Get().GetFloat("SandboxedEditing.Browser.DescriptionColumn.FillWidth")) .DefaultLabel(LOCTEXT("Description.Label", "Description")) .ToolTipText(LOCTEXT("Description.ToolTip", "The sandbox description"))
```

<a id="sym-159122"></a>

## UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/DescriptionSandboxColumn.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

AST · строки 41–52

```
43 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.Browser.DescriptionColumn.Padding")) [ SNew(STextBlock) .Text_Lambda([RowData = InArgs.RowData](){ return DescriptionDetail::FormatDescription(RowData->SandboxInfo); }) .HighlightText(InArgs.HighlightText) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ]
```

<a id="sym-159123"></a>

## UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnWidget::__anone7d4f2e70102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/DescriptionSandboxColumn.cpp, строка 48 · function

```
UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnWidget::__anone7d4f2e70102()
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [RowData = InArgs.RowData]
48 Возвращает DescriptionDetail::FormatDescription(RowData->SandboxInfo)
```

<a id="sym-159124"></a>

## UE::SandboxedEditing::FDescriptionSandboxColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/DescriptionSandboxColumn.h, строка 16 · prototype

```
void UE::SandboxedEditing::FDescriptionSandboxColumn::PopulateSearchTerms(const TSharedPtr<FSandboxListItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159120)

Комментарий исходника

```
~ Begin ISandboxColumnBehavior Interface
```

<a id="sym-159125"></a>

## UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/DescriptionSandboxColumn.h, строка 20 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnArguments()
```

[Разбор связанной реализации](symbols-0160.md#sym-159121)

Комментарий исходника

```
~ Begin ISandboxWidgetFactory Interface
```

<a id="sym-159126"></a>

## UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/DescriptionSandboxColumn.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FDescriptionSandboxColumn::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159122)

<a id="sym-159127"></a>

## UE::SandboxedEditing::LastModifiedDetail::FormatLastModified

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/LastModifiedSandboxColumn.cpp, строка 19 · function

```
FText UE::SandboxedEditing::LastModifiedDetail::FormatLastModified(const FSandboxInfo & InRowData)
```

AST · строки 19–23

```
22 Возвращает FText::AsDateTime(InRowData.LastModified, EDateTimeStyle::Default, EDateTimeStyle::Default, FText::GetInvariantTimeZone())
```

<a id="sym-159128"></a>

## UE::SandboxedEditing::FLastModifiedSandboxColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/LastModifiedSandboxColumn.cpp, строка 25 · function

```
void UE::SandboxedEditing::FLastModifiedSandboxColumn::PopulateSearchTerms(const TSharedPtr<FSandboxListItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

AST · строки 25–30

```
27 Вызывает OutSearchTerms.Add( LastModifiedDetail::FormatLastModified(InRowData->SandboxInfo).ToString() )
```

<a id="sym-159129"></a>

## UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/LastModifiedSandboxColumn.cpp, строка 32 · function

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnArguments()
```

AST · строки 32–39

```
34 Возвращает SHeaderRow::FColumn::FArguments() .ColumnId(LastModifiedSandboxColumn) .FillWidth(FSandboxedEditingStyle::Get().GetFloat("SandboxedEditing.Browser.LastModifiedColumn.FillWidth")) .DefaultLabel(LOCTEXT("LastModified.Label", "Last Modified")) .ToolTipText(LOCTEXT("LastModified.Description", "When this sandbox was last modified"))
```

<a id="sym-159130"></a>

## UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/LastModifiedSandboxColumn.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

AST · строки 41–51

```
43 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.Browser.LastModifiedColumn.Padding")) [ SNew(STextBlock) .Text_Lambda([RowData = InArgs.RowData](){ return LastModifiedDetail::FormatLastModified(RowData->SandboxInfo); }) .HighlightText(InArgs.HighlightText) ]
```

<a id="sym-159131"></a>

## UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnWidget::__anon03aa10b80102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/LastModifiedSandboxColumn.cpp, строка 48 · function

```
UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnWidget::__anon03aa10b80102()
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [RowData = InArgs.RowData]
48 Возвращает LastModifiedDetail::FormatLastModified(RowData->SandboxInfo)
```

<a id="sym-159132"></a>

## UE::SandboxedEditing::FLastModifiedSandboxColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/LastModifiedSandboxColumn.h, строка 16 · prototype

```
void UE::SandboxedEditing::FLastModifiedSandboxColumn::PopulateSearchTerms(const TSharedPtr<FSandboxListItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159128)

Комментарий исходника

```
~ Begin ISandboxColumnBehavior Interface
```

<a id="sym-159133"></a>

## UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/LastModifiedSandboxColumn.h, строка 20 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnArguments()
```

[Разбор связанной реализации](symbols-0160.md#sym-159129)

Комментарий исходника

```
~ Begin ISandboxWidgetFactory Interface
```

<a id="sym-159134"></a>

## UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/LastModifiedSandboxColumn.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FLastModifiedSandboxColumn::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159130)

<a id="sym-159135"></a>

## UE::SandboxedEditing::SSandboxNameWidget::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 23 · function

```
UE::SandboxedEditing::SSandboxNameWidget::SLATE_BEGIN_ARGS(SSandboxNameWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-159136"></a>

## UE::SandboxedEditing::SSandboxNameWidget::SLATE_END_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 24 · function

```
UE::SandboxedEditing::SSandboxNameWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 24–57

```
32 Записывает в RenameViewModel значение InRenameViewModel
33 Записывает в Item значение InColumnsArgs.RowData
35 Операция — ChildSlot [ SAssignNew(EditWidget, SInlineEditableTextBlock) .Text_Lambda([this] { return FText::AsCultureInvariant(Item->SandboxInfo.Name); }) .ToolTipText_Lambda([this] { const FString& Description = Item->SandboxInfo.Description; return !Description.IsEmpty() ? FText::AsCultureInvariant(Description) : LOCTEXT("NoDescription", "This sandbox has no user-provided description"); }) .HintText(LOCTEXT("NameHint", "Enter name")) .HighlightText(InColumnsArgs.HighlightText) .OnTextCommitted(this, &SSandboxNameWidget::OnNameCommitted) .IsReadOnly(false) .IsSelected(InColumnsArgs.IsSelectedDelegate) .OnVerifyTextChanged(this, &SSandboxNameWidget::OnValidateName) .OnBeginTextEdit(this, &SSandboxNameWidget::OnBeginTextEdit) .OnExitEditingMode(this, &SSandboxNameWidget::OnExitTextEdit) ]
56 Вызывает RenameViewModel->OnRenameWorkflowStarted().AddSP(this, &SSandboxNameWidget::OnRenameWorkflowStarted)
```

<a id="sym-159137"></a>

## UE::SandboxedEditing::SSandboxNameWidget::SLATE_END_ARGS::__anonfd6f43440102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 38 · function

```
UE::SandboxedEditing::SSandboxNameWidget::SLATE_END_ARGS::__anonfd6f43440102
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [this]
38 Возвращает FText::AsCultureInvariant(Item->SandboxInfo.Name)
```

<a id="sym-159138"></a>

## UE::SandboxedEditing::SSandboxNameWidget::SLATE_END_ARGS::__anonfd6f43440202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 40 · function

```
UE::SandboxedEditing::SSandboxNameWidget::SLATE_END_ARGS::__anonfd6f43440202
```

Лямбда AST · строки 40–45

```
39 Захват лямбды — [this]
41 Объявляет — const FString& Description = Item->SandboxInfo.Description;
42 Возвращает !Description.IsEmpty() ? FText::AsCultureInvariant(Description) : LOCTEXT("NoDescription", "This sandbox has no user-provided description")
```

<a id="sym-159139"></a>

## UE::SandboxedEditing::SSandboxNameWidget::OnRenameWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 72 · function

```
void UE::SandboxedEditing::SSandboxNameWidget::OnRenameWorkflowStarted(FRenameSandboxWorkflow & InWorkflow)
```

AST · строки 72–82

```
74 Объявляет — const bool bPathSameAsItem = FPaths::IsSamePath(InWorkflow.GetRenamedSandboxRoot(), Item->SandboxInfo.SandboxRoot);
75 Если (bPathSameAsItem && !EditWidget->IsInEditMode() && !bIsExplicitlyStartingEditOp)
79   Объявляет — TGuardValue Guard(bIsExplicitlyStartingEditOp, true);
80   Вызывает EditWidget->EnterEditingMode()
```

<a id="sym-159140"></a>

## UE::SandboxedEditing::SSandboxNameWidget::OnBeginTextEdit

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 84 · function

```
void UE::SandboxedEditing::SSandboxNameWidget::OnBeginTextEdit(const FText & Text)
```

AST · строки 84–91

```
86 Если (!bIsExplicitlyStartingEditOp)
88   Объявляет — TGuardValue Guard(bIsExplicitlyStartingEditOp, true);
89   Вызывает RenameViewModel->StartRenameWorkflow(Item->SandboxInfo.SandboxRoot)
```

<a id="sym-159141"></a>

## UE::SandboxedEditing::SSandboxNameWidget::OnExitTextEdit

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 93 · function

```
void UE::SandboxedEditing::SSandboxNameWidget::OnExitTextEdit()
```

AST · строки 93–106

```
97 Вызывает ExecuteOnGameThread(TEXT("SSandboxNameWidget"), [WeakModel = RenameViewModel.ToWeakPtr()] { const TSharedPtr<FSandboxControlsViewModel> ModelPin = WeakModel.Pin(); FRenameSandboxWorkflow* Workflow = ModelPin ? ModelPin->GetCurrentRenameWorkflow() : nullptr; if (Workflow) { Workflow->Cancel(); } })
```

<a id="sym-159142"></a>

## UE::SandboxedEditing::SSandboxNameWidget::OnExitTextEdit::__anonfd6f43440302

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 98 · function

```
UE::SandboxedEditing::SSandboxNameWidget::OnExitTextEdit::__anonfd6f43440302
```

Лямбда AST · строки 98–105

```
97 Захват лямбды — [WeakModel = RenameViewModel.ToWeakPtr()]
99 Объявляет — const TSharedPtr<FSandboxControlsViewModel> ModelPin = WeakModel.Pin();
100 Объявляет — FRenameSandboxWorkflow* Workflow = ModelPin ? ModelPin->GetCurrentRenameWorkflow() : nullptr;
101 Если (Workflow)
103   Вызывает Workflow->Cancel()
```

<a id="sym-159143"></a>

## UE::SandboxedEditing::SSandboxNameWidget::OnNameCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 108 · function

```
void UE::SandboxedEditing::SSandboxNameWidget::OnNameCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 108–129

```
110 Объявляет — FRenameSandboxWorkflow* Workflow = RenameViewModel->GetCurrentRenameWorkflow();
111 Если (!Workflow)
113   Завершает вызов без значения
116 Вызывает Workflow->SetName(InNewText.ToString())
117 Выбор ветви — switch (InCommitType)
119   Ветка ETextCommit::Default
119     Операция — [[fallthrough]];
120   Ветка ETextCommit::OnEnter
121   Ветка ETextCommit::OnUserMovedFocus
123     Вызывает Workflow->Confirm()
124     Выходит из ближайшего цикла или switch — break;
125   Ветка ETextCommit::OnCleared
126     Вызывает Workflow->Cancel()
127     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-159144"></a>

## UE::SandboxedEditing::SSandboxNameWidget::OnValidateName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 131 · function

```
bool UE::SandboxedEditing::SSandboxNameWidget::OnValidateName(const FText & InNewText,FText & OutError) const
```

AST · строки 131–140

```
133 Если (FRenameSandboxWorkflow* Workflow = RenameViewModel->GetCurrentRenameWorkflow())
135   Вызывает Workflow->SetName(InNewText.ToString())
136   Возвращает Workflow->IsNameValid(&OutError)
139 Возвращает false
```

<a id="sym-159145"></a>

## UE::SandboxedEditing::FNameSandboxColumn::FNameSandboxColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 143 · function

```
UE::SandboxedEditing::FNameSandboxColumn::FNameSandboxColumn(const TSharedRef<FSandboxControlsViewModel> & InRenameViewModel)
```

AST · строки 143–145

```
144 Инициализирует — : RenameViewModel(InRenameViewModel)
145 Пустое тело функции.
```

<a id="sym-159146"></a>

## UE::SandboxedEditing::FNameSandboxColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 147 · function

```
void UE::SandboxedEditing::FNameSandboxColumn::PopulateSearchTerms(const TSharedPtr<FSandboxListItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

Передаёт управление OutSearchTerms.Add с аргументами InRowData->SandboxInfo.Name. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает OutSearchTerms.Add(InRowData->SandboxInfo.Name)
```

<a id="sym-159147"></a>

## UE::SandboxedEditing::FNameSandboxColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 152 · function

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FNameSandboxColumn::MakeColumnArguments()
```

AST · строки 152–160

```
154 Возвращает SHeaderRow::FColumn::FArguments() .ColumnId(NameSandboxColumn) .FillWidth(FSandboxedEditingStyle::Get().GetFloat("SandboxedEditing.Browser.NameColumn.FillWidth")) .DefaultLabel(LOCTEXT("Name.Label", "Sandbox")) .ToolTipText(LOCTEXT("Name.Description", "The name of this sandbox")) .ShouldGenerateWidget(true)
```

<a id="sym-159148"></a>

## UE::SandboxedEditing::FNameSandboxColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.cpp, строка 162 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FNameSandboxColumn::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

AST · строки 162–170

```
164 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.Browser.NameColumn.Padding")) [ SNew(SSandboxNameWidget, RenameViewModel, InArgs) ]
```

<a id="sym-159149"></a>

## UE::SandboxedEditing::FNameSandboxColumn::FNameSandboxColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.h, строка 17 · prototype

```
UE::SandboxedEditing::FNameSandboxColumn::FNameSandboxColumn(const TSharedRef<FSandboxControlsViewModel> & InRenameViewModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159145)

<a id="sym-159150"></a>

## UE::SandboxedEditing::FNameSandboxColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.h, строка 20 · prototype

```
void UE::SandboxedEditing::FNameSandboxColumn::PopulateSearchTerms(const TSharedPtr<FSandboxListItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159146)

Комментарий исходника

```
~ Begin ISandboxColumnBehavior Interface
```

<a id="sym-159151"></a>

## UE::SandboxedEditing::FNameSandboxColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.h, строка 24 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FNameSandboxColumn::MakeColumnArguments()
```

[Разбор связанной реализации](symbols-0160.md#sym-159147)

Комментарий исходника

```
~ Begin ISandboxWidgetFactory Interface
```

<a id="sym-159152"></a>

## UE::SandboxedEditing::FNameSandboxColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/NameSandboxColumn.h, строка 25 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FNameSandboxColumn::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159148)

<a id="sym-159153"></a>

## UE::SandboxedEditing::VersionDetail::FormatVersion

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/VersionSandboxColumn.cpp, строка 19 · function

```
FText UE::SandboxedEditing::VersionDetail::FormatVersion(const FSandboxInfo & InRowData)
```

AST · строки 19–22

```
21 Возвращает FText::AsCultureInvariant(InRowData.EngineVersion.ToString())
```

<a id="sym-159154"></a>

## UE::SandboxedEditing::FVersionSandboxColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/VersionSandboxColumn.cpp, строка 24 · function

```
void UE::SandboxedEditing::FVersionSandboxColumn::PopulateSearchTerms(const TSharedPtr<FSandboxListItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

AST · строки 24–29

```
26 Вызывает OutSearchTerms.Add( VersionDetail::FormatVersion(InRowData->SandboxInfo).ToString() )
```

<a id="sym-159155"></a>

## UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/VersionSandboxColumn.cpp, строка 31 · function

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnArguments()
```

AST · строки 31–38

```
33 Возвращает SHeaderRow::FColumn::FArguments() .ColumnId(VersionSandboxNameColumn) .FillWidth(FSandboxedEditingStyle::Get().GetFloat("SandboxedEditing.Browser.VersionColumn.FillWidth")) .DefaultLabel(LOCTEXT("Version.Label", "Engine Version")) .ToolTipText(LOCTEXT("Version.Description", "The engine version this sandbox had when it was created."))
```

<a id="sym-159156"></a>

## UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/VersionSandboxColumn.cpp, строка 40 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

AST · строки 40–50

```
42 Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.Browser.VersionColumn.Padding")) [ SNew(STextBlock) .Text_Lambda([RowData = InArgs.RowData](){ return VersionDetail::FormatVersion(RowData->SandboxInfo); }) .HighlightText(InArgs.HighlightText) ]
```

<a id="sym-159157"></a>

## UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnWidget::__anonde30cbe90102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/VersionSandboxColumn.cpp, строка 47 · function

```
UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnWidget::__anonde30cbe90102()
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [RowData = InArgs.RowData]
47 Возвращает VersionDetail::FormatVersion(RowData->SandboxInfo)
```

<a id="sym-159158"></a>

## UE::SandboxedEditing::FVersionSandboxColumn::PopulateSearchTerms

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/VersionSandboxColumn.h, строка 16 · prototype

```
void UE::SandboxedEditing::FVersionSandboxColumn::PopulateSearchTerms(const TSharedPtr<FSandboxListItem> & InRowData,TArray<FString> & OutSearchTerms) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159154)

Комментарий исходника

```
~ Begin ISandboxColumnBehavior Interface
```

<a id="sym-159159"></a>

## UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnArguments

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/VersionSandboxColumn.h, строка 20 · prototype

```
SHeaderRow::FColumn::FArguments UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnArguments()
```

[Разбор связанной реализации](symbols-0160.md#sym-159155)

Комментарий исходника

```
~ Begin ISandboxWidgetFactory Interface
```

<a id="sym-159160"></a>

## UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/Columns/VersionSandboxColumn.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FVersionSandboxColumn::MakeColumnWidget(const FMakeSandboxColumnWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159156)

<a id="sym-159161"></a>

## UE::SandboxedEditing::FDummySandboxItemInfo::FDummySandboxItemInfo

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/DummySandboxItem.h, строка 27 · function

```
UE::SandboxedEditing::FDummySandboxItemInfo::FDummySandboxItemInfo(const TSharedRef<FSandboxListItem> & InItem,EDummySandboxItemType InType)
```

AST · строки 27–30

```
28 Инициализирует — : Item(InItem) , Type(InType)
30 Пустое тело функции.
```

<a id="sym-159162"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 17 · function

```
void UE::SandboxedEditing::SCreateSandboxListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 17–25

```
19 Записывает в WorkflowAttr значение InArgs._Workflow
21 Вызывает SMultiColumnTableRow::Construct( SMultiColumnTableRow::FArguments().Padding(InArgs._Padding), InOwnerTable )
```

<a id="sym-159163"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::Tick

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 27 · function

```
void UE::SandboxedEditing::SCreateSandboxListRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 27–35

```
29 Вызывает SMultiColumnTableRow<TSharedPtr<FSandboxListItem>>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
31 Если (NameWidget && !bHasTakenInitialFocus)
33   Записывает в bHasTakenInitialFocus значение FSlateApplication::Get().SetKeyboardFocus(NameWidget.ToSharedRef())
```

<a id="sym-159164"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::GenerateWidgetForColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 37 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateSandboxListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 37–68

```
39 Если (InColumnName == NameSandboxColumn)
41   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(1.f, 1.f, 4.f, 1.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] +SHorizontalBox::Slot() [ CreateNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .HAlign(HAlign_Left) [ CreateButtons() ]
67 Возвращает SNullWidget::NullWidget
```

<a id="sym-159165"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::CreateNameWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 70 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateSandboxListRow::CreateNameWidget()
```

AST · строки 70–77

```
72 Возвращает SAssignNew(NameWidget, SEditableTextBox) .HintText(LOCTEXT("EnterSessionNameHint", "Enter sandbox name")) .OnTextCommitted(this, &SCreateSandboxListRow::OnSandboxNameCommitted) .OnKeyDownHandler(this, &SCreateSandboxListRow::OnKeyDownHandler) .OnTextChanged(this, &SCreateSandboxListRow::OnSandboxNameChanged)
```

<a id="sym-159166"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 79 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons()
```

AST · строки 79–121

```
81 Возвращает SNew(SUniformGridPanel) .SlotPadding(FMargin(1.0f, 0.0f)) // 'Accept' button +SUniformGridPanel::Slot(0, 0) [ MakePositiveActionButton( FAppStyle::GetBrush("Icons.Check"), LOCTEXT("CreateCheckIconTooltip", "Create the session"), TAttribute<bool>::Create([this] { const FSandboxCreationWorkflow* Workflow = GetWorkflow(); return Workflow && Workflow->CanConfirm(); }), FOnClicked::CreateLambda([this] { if (FSandboxCreationWorkflow* Workflow = GetWorkflow()) { Workflow->Confirm(); } return FReply::Handled(); })) ] // 'Decline' button +SUniformGridPanel::Slot(1, 0) [ MakeNegativeActionButton( FAppStyle::GetBrush("Icons.X"), LOCTEXT("CancelIconTooltip", "Cancel"), true, // Always enabled. FOnClicked::CreateLambda([this] { if (FSandboxCreationWorkflow* Workflow = GetWorkflow()) { Workflow->Cancel(); } return FReply::Handled(); })) ]
```

<a id="sym-159167"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons::__anonf27c35000102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 91 · function

```
UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons::__anonf27c35000102
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — [this]
92 Объявляет — const FSandboxCreationWorkflow* Workflow = GetWorkflow();
93 Возвращает Workflow && Workflow->CanConfirm()
```

<a id="sym-159168"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons::__anonf27c35000202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 96 · function

```
UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons::__anonf27c35000202
```

Лямбда AST · строки 96–102

```
95 Захват лямбды — [this]
97 Если (FSandboxCreationWorkflow* Workflow = GetWorkflow())
99   Вызывает Workflow->Confirm()
101 Возвращает FReply::Handled()
```

<a id="sym-159169"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons::__anonf27c35000302

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 113 · function

```
UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons::__anonf27c35000302
```

Лямбда AST · строки 113–119

```
112 Захват лямбды — [this]
114 Если (FSandboxCreationWorkflow* Workflow = GetWorkflow())
116   Вызывает Workflow->Cancel()
118 Возвращает FReply::Handled()
```

<a id="sym-159170"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::OnSandboxNameCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 123 · function

```
void UE::SandboxedEditing::SCreateSandboxListRow::OnSandboxNameCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 123–136

```
125 Объявляет — FSandboxCreationWorkflow* Workflow = GetWorkflow();
126 Если (!Workflow)
128   Завершает вызов без значения
131 Вызывает Workflow->SetName(InNewText.ToString())
132 Если (Workflow->CanConfirm() && InCommitType == ETextCommit::OnEnter)
134   Вызывает Workflow->Confirm()
```

<a id="sym-159171"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::OnKeyDownHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 138 · function

```
FReply UE::SandboxedEditing::SCreateSandboxListRow::OnKeyDownHandler(const FGeometry &,const FKeyEvent & InKeyEvent)
```

AST · строки 138–147

```
140 Объявляет — FSandboxCreationWorkflow* Workflow = GetWorkflow();
141 Если (InKeyEvent.GetKey() == EKeys::Escape && Workflow)
143   Вызывает Workflow->Cancel()
144   Возвращает FReply::Handled()
146 Возвращает FReply::Unhandled()
```

<a id="sym-159172"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::OnSandboxNameChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.cpp, строка 149 · function

```
void UE::SandboxedEditing::SCreateSandboxListRow::OnSandboxNameChanged(const FText & InNewText)
```

AST · строки 149–160

```
151 Если (FSandboxCreationWorkflow* Workflow = GetWorkflow())
153   Объявляет — const FString Name = InNewText.ToString();
154   Вызывает Workflow->SetName(Name)
156   Объявляет — FText Error = FText::GetEmpty();
157   Вызывает Workflow->IsValidName(Name, &Error)
158   Вызывает NameWidget->SetError(Error)
```

<a id="sym-159173"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 21 · function

```
UE::SandboxedEditing::SCreateSandboxListRow::SLATE_BEGIN_ARGS(SCreateSandboxListRow)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-159174"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::SLATE_ATTRIBUTE

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 23 · prototype

```
UE::SandboxedEditing::SCreateSandboxListRow::SLATE_ATTRIBUTE(FSandboxCreationWorkflow *,Workflow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Gets the creation workflow this widget displays.
```

<a id="sym-159175"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::Tick

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 31 · prototype

```
void UE::SandboxedEditing::SCreateSandboxListRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0160.md#sym-159163)

<a id="sym-159176"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::GenerateWidgetForColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 34 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateSandboxListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159164)

Комментарий исходника

```
~ Begin  SMultiColumnTableRow Interface
```

<a id="sym-159177"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::CreateNameWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateSandboxListRow::CreateNameWidget()
```

[Разбор связанной реализации](symbols-0160.md#sym-159165)

Комментарий исходника

```
@return The widget for editing the name.
```

<a id="sym-159178"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateSandboxListRow::CreateButtons()
```

[Разбор связанной реализации](symbols-0160.md#sym-159166)

Комментарий исходника

```
@return Confirm and cancel buttons.
```

<a id="sym-159179"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::OnSandboxNameCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 54 · prototype

```
void UE::SandboxedEditing::SCreateSandboxListRow::OnSandboxNameCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0160.md#sym-159170)

Комментарий исходника

```
Creates the sandbox if enter is pressed.
```

<a id="sym-159180"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::OnKeyDownHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 56 · prototype

```
FReply UE::SandboxedEditing::SCreateSandboxListRow::OnKeyDownHandler(const FGeometry & Geometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0160.md#sym-159171)

Комментарий исходника

```
Handles cancelling when esc is pressed.
```

<a id="sym-159181"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::OnSandboxNameChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 58 · prototype

```
void UE::SandboxedEditing::SCreateSandboxListRow::OnSandboxNameChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0160.md#sym-159172)

Комментарий исходника

```
Handles displaying an error.
```

<a id="sym-159182"></a>

## UE::SandboxedEditing::SCreateSandboxListRow::GetWorkflow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SCreateSandboxListRow.h, строка 61 · function

```
FSandboxCreationWorkflow * UE::SandboxedEditing::SCreateSandboxListRow::GetWorkflow() const
```

Возвращает результат WorkflowAttr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает WorkflowAttr.Get()
```

<a id="sym-159183"></a>

## UE::SandboxedEditing::SSandboxListRow::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListRow.cpp, строка 10 · function

```
void UE::SandboxedEditing::SSandboxListRow::Construct(const FArguments & InArgs,const TSharedRef<FSandboxListItem> & InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 10–22

```
12 Записывает в Item значение InItem
13 Записывает в ColumnFactoryMap значение InArgs._ColumnFactories
15 Записывает в HighlightTextAttr значение InArgs._HighlightText
16 Записывает в IsSelectedAttr значение InArgs._IsSelected
18 Вызывает SMultiColumnTableRow::Construct( SMultiColumnTableRow::FArguments().Padding(InArgs._Padding), InOwnerTable )
```

<a id="sym-159184"></a>

## UE::SandboxedEditing::SSandboxListRow::GenerateWidgetForColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListRow.cpp, строка 24 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SSandboxListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 24–38

```
26 Если (TSharedRef<ISandboxColumnWidgetFactory>* Factory = ColumnFactoryMap.Find(InColumnName))
28   Возвращает Factory->Get().MakeColumnWidget( FMakeSandboxColumnWidgetArgs( Item.ToSharedRef(), HighlightTextAttr, FIsSelected::CreateLambda([this]{ return IsSelectedAttr.Get(); }) ) )
36 Вызывает checkNoEntry()
37 Возвращает SNullWidget::NullWidget
```

<a id="sym-159185"></a>

## UE::SandboxedEditing::SSandboxListRow::GenerateWidgetForColumn::__anon220c842c0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListRow.cpp, строка 31 · function

```
UE::SandboxedEditing::SSandboxListRow::GenerateWidgetForColumn::__anon220c842c0102
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [this]
31 Возвращает IsSelectedAttr.Get()
```

<a id="sym-159186"></a>

## UE::SandboxedEditing::SSandboxListRow::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListRow.h, строка 20 · function

```
UE::SandboxedEditing::SSandboxListRow::SLATE_BEGIN_ARGS(SSandboxListRow)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-159187"></a>

## UE::SandboxedEditing::SSandboxListRow::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListRow.h, строка 22 · prototype

```
UE::SandboxedEditing::SSandboxListRow::SLATE_ARGUMENT(FSandboxColumnFactoryMap,ColumnFactories)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The columns we know about
```

<a id="sym-159188"></a>

## UE::SandboxedEditing::SSandboxListRow::GenerateWidgetForColumn

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListRow.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SSandboxListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159184)

Комментарий исходника

```
~ Begin  SMultiColumnTableRow Interface
```

<a id="sym-159189"></a>

## UE::SandboxedEditing::SSandboxListView::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 28 · function

```
void UE::SandboxedEditing::SSandboxListView::Construct(const FArguments & InArgs,const FViewModels & InViewModels)
```

AST · строки 28–78

```
30 Записывает в ListViewModel значение InViewModels.ListViewModel
31 Записывает в ControlsViewModel значение InViewModels.ControlsViewModel
32 Записывает в HighlightTextAttr значение InArgs._HighlightText
33 Записывает в ColumnFactoryMap значение InArgs._ColumnFactories
34 Записывает в ContextMenuCommandList значение InArgs._ContextMenuCommandList
35 Записывает в OnSelectedSandboxChangedDelegate значение InArgs._OnSelectedSandboxChanged
37 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<FSandboxListItem>>) .ListItemsSource(&Items) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SSandboxListView::OnGenerateRow) .OnMouseButtonDoubleClick(this, &SSandboxListView::OnItemDoubleClicked) .HeaderRow(MakeHeaderRow()) .OnSelectionChanged(this, &SSandboxListView::OnSelectionChanged) .OnContextMenuOpening(this, &SSandboxListView::OnContextMenuOpening) ] +SOverlay::Slot() .Padding(0, 20, 0, 0) // To ensure the panel is below the row header. [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoSandboxes", "Sandboxes you create appear here.")) .Visibility(this, &SSandboxListView::GetOverlayTextVisibility) ] ] ]
67 Вызывает ControlsViewModel->OnCreationWorkflowStarted().AddSP(this, &SSandboxListView::OnCreationWorkflowStarted)
68 Вызывает ControlsViewModel->OnCreationWorkflowEnded().AddSP(this, &SSandboxListView::OnCreationWorkflowEnded)
69 Если (FSandboxCreationWorkflow* CurrentWorkflow = ControlsViewModel->GetCurrentCreationWorkflow())
71   Вызывает OnCreationWorkflowStarted(*CurrentWorkflow)
74 Вызывает ListViewModel->OnItemsChanged().AddSP(this, &SSandboxListView::OnItemsChanged)
77 Вызывает OnItemsChanged()
```

<a id="sym-159190"></a>

## UE::SandboxedEditing::SSandboxListView::ForEachSelectedItem

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 80 · function

```
void UE::SandboxedEditing::SSandboxListView::ForEachSelectedItem(TFunctionRef<EBreakBehavior (const FString & InRootPath)> InCallback) const
```

AST · строки 80–95

```
83 Если (DummyItem)
85   Завершает вызов без значения
88 Перебор — for (const TSharedPtr<FSandboxListItem>& Item : ListView->GetSelectedItems())
90   Если (InCallback(Item->SandboxInfo.SandboxRoot) == EBreakBehavior::Break)
92     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-159191"></a>

## UE::SandboxedEditing::SSandboxListView::GetSelectedSandboxRootPaths

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 97 · function

```
TArray<FString> UE::SandboxedEditing::SSandboxListView::GetSelectedSandboxRootPaths() const
```

AST · строки 97–105

```
99 Объявляет — TArray<FString> Result;
100 Вызывает Algo::Transform(ListView->GetSelectedItems(), Result, [](const TSharedPtr<FSandboxListItem>& Item) { return Item->SandboxInfo.SandboxRoot; })
104 Возвращает Result
```

<a id="sym-159192"></a>

## UE::SandboxedEditing::SSandboxListView::GetSelectedSandboxRootPaths::__anon21d5cb2f0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 101 · function

```
UE::SandboxedEditing::SSandboxListView::GetSelectedSandboxRootPaths::__anon21d5cb2f0102(const TSharedPtr<FSandboxListItem>& Item)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — []
102 Возвращает Item->SandboxInfo.SandboxRoot
```

<a id="sym-159193"></a>

## UE::SandboxedEditing::SSandboxListView::GetSelectedItem

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 107 · function

```
TOptional<FString> UE::SandboxedEditing::SSandboxListView::GetSelectedItem() const
```

AST · строки 107–110

```
109 Возвращает NumSelected() == 1 ? ListView->GetSelectedItems()[0]->SandboxInfo.SandboxRoot : TOptional<FString>{}
```

<a id="sym-159194"></a>

## UE::SandboxedEditing::SSandboxListView::NumSelected

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 112 · function

```
int32 UE::SandboxedEditing::SSandboxListView::NumSelected() const
```

AST · строки 112–115

```
114 Возвращает DummyItem ? 0 : ListView->GetNumItemsSelected()
```

<a id="sym-159195"></a>

## UE::SandboxedEditing::SSandboxListView::MakeHeaderRow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 117 · function

```
TSharedRef<SHeaderRow> UE::SandboxedEditing::SSandboxListView::MakeHeaderRow()
```

AST · строки 117–131

```
119 Объявляет — const TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) .CanSelectGeneratedColumn(true);
122 Перебор — for (FName ColumnId : ListViewModel->GetDisplayedColumns())
124   Если (const TSharedRef<ISandboxColumnWidgetFactory>* Factory = ColumnFactoryMap.Find(ColumnId))
126     Вызывает HeaderRow->AddColumn(Factory->Get().MakeColumnArguments())
130 Возвращает HeaderRow
```

<a id="sym-159196"></a>

## UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 133 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu()
```

AST · строки 133–176

```
135 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
137 Вызывает MenuBuilder.BeginSection(TEXT("Columns"), LOCTEXT("Columns", "Columns"))
140 Перебор — for (const auto& Pair : ColumnFactoryMap)
142   Объявляет — const FName ColumnId = Pair.Key;
145   Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs = Pair.Value->MakeColumnArguments();
146   Объявляет — const FText ColumnLabel = ColumnArgs._DefaultLabel.Get();
148   Вызывает MenuBuilder.AddMenuEntry( ColumnLabel, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ColumnId]() { const bool bIsVisible = ListViewModel->IsColumnVisible(ColumnId); ListViewModel->SetColumnVisibility(ColumnId, !bIsVisible); }), FCanExecuteAction::CreateLambda([ColumnId]() { // Name column cannot be hidden return ColumnId != NameSandboxColumn; }), FIsActionChecked::CreateLambda([this, ColumnId]() { return ListViewModel->IsColumnVisible(ColumnId); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
173 Вызывает MenuBuilder.EndSection()
175 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-159197"></a>

## UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu::__anon21d5cb2f0202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 154 · function

```
UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu::__anon21d5cb2f0202()
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [this, ColumnId]
155 Объявляет — const bool bIsVisible = ListViewModel->IsColumnVisible(ColumnId);
156 Вызывает ListViewModel->SetColumnVisibility(ColumnId, !bIsVisible)
```

<a id="sym-159198"></a>

## UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu::__anon21d5cb2f0302

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 159 · function

```
UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu::__anon21d5cb2f0302()
```

Лямбда AST · строки 159–162

```
158 Захват лямбды — [ColumnId]
161 Возвращает ColumnId != NameSandboxColumn
```

<a id="sym-159199"></a>

## UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu::__anon21d5cb2f0402

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 164 · function

```
UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu::__anon21d5cb2f0402()
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [this, ColumnId]
165 Возвращает ListViewModel->IsColumnVisible(ColumnId)
```

<a id="sym-159200"></a>

## UE::SandboxedEditing::SSandboxListView::OnGenerateRow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 178 · function

```
TSharedRef<ITableRow> UE::SandboxedEditing::SSandboxListView::OnGenerateRow(TSharedPtr<FSandboxListItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 178–200

```
180 Вызывает check(InItem)
181 Объявляет — const FMargin Padding = FSandboxedEditingStyle::Get().GetMargin("SandboxedEditing.Browser.RowPadding");
183 Объявляет — const bool bIsDummyItem = DummyItem && InItem == DummyItem->Item;
184 Если (bIsDummyItem)
186   Выбор ветви — switch (DummyItem->Type)
188     Ветка EDummySandboxItemType::CreateSandbox
188       Возвращает SNew(SCreateSandboxListRow, InOwnerTable) .Padding(Padding) .Workflow_Lambda([this]{ return ControlsViewModel->GetCurrentCreationWorkflow(); })
191     Ветка default
191       Выходит из ближайшего цикла или switch — break;
195 Возвращает SNew(SSandboxListRow, InItem.ToSharedRef(), InOwnerTable) .ColumnFactories(ColumnFactoryMap) .Padding(Padding) .IsSelected_Lambda([this, InItem]{ return ListView->IsItemSelected(InItem); }) .HighlightText(HighlightTextAttr)
```

<a id="sym-159201"></a>

## UE::SandboxedEditing::SSandboxListView::OnGenerateRow::__anon21d5cb2f0502

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 190 · function

```
UE::SandboxedEditing::SSandboxListView::OnGenerateRow::__anon21d5cb2f0502
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Возвращает ControlsViewModel->GetCurrentCreationWorkflow()
```

<a id="sym-159202"></a>

## UE::SandboxedEditing::SSandboxListView::OnGenerateRow::__anon21d5cb2f0602

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 198 · function

```
UE::SandboxedEditing::SSandboxListView::OnGenerateRow::__anon21d5cb2f0602
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [this, InItem]
198 Возвращает ListView->IsItemSelected(InItem)
```

<a id="sym-159203"></a>

## UE::SandboxedEditing::SSandboxListView::OnItemDoubleClicked

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 202 · function

```
void UE::SandboxedEditing::SSandboxListView::OnItemDoubleClicked(TSharedPtr<FSandboxListItem> InItem)
```

AST · строки 202–210

```
204 Если (DummyItem && DummyItem->Item == InItem)
206   Завершает вызов без значения
209 Вызывает ControlsViewModel->LoadSandbox(InItem->SandboxInfo.SandboxRoot)
```

<a id="sym-159204"></a>

## UE::SandboxedEditing::SSandboxListView::OnContextMenuOpening

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 212 · function

```
TSharedPtr<SWidget> UE::SandboxedEditing::SSandboxListView::OnContextMenuOpening()
```

AST · строки 212–240

```
214 Объявляет — FMenuBuilder MenuBuilder(true, ContextMenuCommandList);
216 Объявляет — TArray<TSharedPtr<FSandboxListItem>> Selection = ListView->GetSelectedItems();
217 Вызывает MenuBuilder.BeginSection(TEXT("Sandbox"), LOCTEXT("Sandbox", "Sandbox"))
219 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
221 Если (Selection.Num() == 1)
223   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
226 Вызывает MenuBuilder.EndSection()
228 Вызывает MenuBuilder.BeginSection(TEXT("Transfer"), LOCTEXT("Transfer", "Transfer"))
230 Объявляет — FBrowserCommands& BrowserCommands = FBrowserCommands::Get();
231 Если (!Selection.IsEmpty())
233   Вызывает MenuBuilder.AddMenuEntry(BrowserCommands.ExportSandboxes)
235 Вызывает MenuBuilder.AddMenuEntry(BrowserCommands.ImportSandboxes)
237 Вызывает MenuBuilder.EndSection()
239 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-159205"></a>

## UE::SandboxedEditing::SSandboxListView::OnItemsChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 242 · function

```
void UE::SandboxedEditing::SSandboxListView::OnItemsChanged()
```

AST · строки 242–255

```
244 Объявляет — const TArray<TSharedPtr<FSandboxListItem>>& NewItems = ListViewModel->GetItems();
245 Объявляет — const bool bHasDummyItem = DummyItem.IsSet();
247 Вызывает Items.Empty(NewItems.Num() + static_cast<int32>(bHasDummyItem))
248 Если (bHasDummyItem)
250   Вызывает Items.Add(DummyItem->Item)
252 Вызывает Items.Append(NewItems)
254 Вызывает ListView->RequestListRefresh()
```

<a id="sym-159206"></a>

## UE::SandboxedEditing::SSandboxListView::OnCreationWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 257 · function

```
void UE::SandboxedEditing::SSandboxListView::OnCreationWorkflowStarted(FSandboxCreationWorkflow & InWorkflow)
```

AST · строки 257–265

```
259 Если (ensure(!DummyItem))
261   Вызывает DummyItem.Emplace(MakeShared<FSandboxListItem>(FSandboxInfo{}), EDummySandboxItemType::CreateSandbox)
262   Вызывает Items.Insert(DummyItem->Item, 0)
263   Вызывает ListView->RequestListRefresh()
```

<a id="sym-159207"></a>

## UE::SandboxedEditing::SSandboxListView::OnCreationWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 267 · function

```
void UE::SandboxedEditing::SSandboxListView::OnCreationWorkflowEnded()
```

AST · строки 267–275

```
269 Если (ensure(DummyItem))
271   Вызывает Items.RemoveSingle(DummyItem->Item)
272   Вызывает DummyItem.Reset()
273   Вызывает ListView->RequestListRefresh()
```

<a id="sym-159208"></a>

## UE::SandboxedEditing::SSandboxListView::OnSelectionChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 277 · function

```
void UE::SandboxedEditing::SSandboxListView::OnSelectionChanged(TSharedPtr<FSandboxListItem> InItem,ESelectInfo::Type) const
```

AST · строки 277–282

```
279 Вызывает OnSelectedSandboxChangedDelegate.ExecuteIfBound( InItem ? TOptional<FString>(InItem->SandboxInfo.SandboxRoot) : TOptional<FString>() )
```

<a id="sym-159209"></a>

## UE::SandboxedEditing::SSandboxListView::GetOverlayTextVisibility

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.cpp, строка 284 · function

```
EVisibility UE::SandboxedEditing::SSandboxListView::GetOverlayTextVisibility() const
```

AST · строки 284–287

```
286 Возвращает ListViewModel->GetItems().IsEmpty() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-159210"></a>

## UE::SandboxedEditing::DECLARE_DELEGATE_OneParam

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 24 · prototype

```
UE::SandboxedEditing::DECLARE_DELEGATE_OneParam(FSandboxDelegate,TOptional<FString>)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FSandboxDelegate,TOptional<FString>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-159211"></a>

## UE::SandboxedEditing::SSandboxListView::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 37 · function

```
UE::SandboxedEditing::SSandboxListView::SLATE_BEGIN_ARGS(SSandboxListView)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-159212"></a>

## UE::SandboxedEditing::SSandboxListView::SLATE_ATTRIBUTE

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 39 · prototype

```
UE::SandboxedEditing::SSandboxListView::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text to highlight in the columns.
```

<a id="sym-159213"></a>

## UE::SandboxedEditing::SSandboxListView::ForEachSelectedItem

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 54 · prototype

```
void UE::SandboxedEditing::SSandboxListView::ForEachSelectedItem(TFunctionRef<EBreakBehavior (const FString & InRootPath)> InCallback) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159190)

Комментарий исходника

```
Enumerates every selected sandbox.
```

<a id="sym-159214"></a>

## UE::SandboxedEditing::SSandboxListView::GetSelectedSandboxRootPaths

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 56 · prototype

```
TArray<FString> UE::SandboxedEditing::SSandboxListView::GetSelectedSandboxRootPaths() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159191)

Комментарий исходника

```
@return Array containing the root path of every sandboxed selected in the list view.
```

<a id="sym-159215"></a>

## UE::SandboxedEditing::SSandboxListView::GetSelectedItem

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 59 · prototype

```
TOptional<FString> UE::SandboxedEditing::SSandboxListView::GetSelectedItem() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159193)

Комментарий исходника

```
@return The sandbox that is selected if exactly one item is selected.
```

<a id="sym-159216"></a>

## UE::SandboxedEditing::SSandboxListView::NumSelected

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 62 · prototype

```
int32 UE::SandboxedEditing::SSandboxListView::NumSelected() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159194)

Комментарий исходника

```
@return Number of items selected
```

<a id="sym-159217"></a>

## UE::SandboxedEditing::SSandboxListView::MakeHeaderRow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 93 · prototype

```
TSharedRef<SHeaderRow> UE::SandboxedEditing::SSandboxListView::MakeHeaderRow()
```

[Разбор связанной реализации](symbols-0160.md#sym-159195)

Комментарий исходника

```
@return The header row to display at the top of the table
```

<a id="sym-159218"></a>

## UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 96 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SSandboxListView::MakeColumnVisibilityMenu()
```

[Разбор связанной реализации](symbols-0160.md#sym-159196)

Комментарий исходника

```
@return Column visibility menu content
```

<a id="sym-159219"></a>

## UE::SandboxedEditing::SSandboxListView::OnGenerateRow

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 99 · prototype

```
TSharedRef<ITableRow> UE::SandboxedEditing::SSandboxListView::OnGenerateRow(TSharedPtr<FSandboxListItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0160.md#sym-159200)

Комментарий исходника

```
@return Widget for the items
```

<a id="sym-159220"></a>

## UE::SandboxedEditing::SSandboxListView::OnItemDoubleClicked

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 101 · prototype

```
void UE::SandboxedEditing::SSandboxListView::OnItemDoubleClicked(TSharedPtr<FSandboxListItem> InItem)
```

[Разбор связанной реализации](symbols-0160.md#sym-159203)

Комментарий исходника

```
Loads the clicked sandbox
```

<a id="sym-159221"></a>

## UE::SandboxedEditing::SSandboxListView::OnContextMenuOpening

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 103 · prototype

```
TSharedPtr<SWidget> UE::SandboxedEditing::SSandboxListView::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0160.md#sym-159204)

Комментарий исходника

```
@return Context menu to show
```

<a id="sym-159222"></a>

## UE::SandboxedEditing::SSandboxListView::OnItemsChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 106 · prototype

```
void UE::SandboxedEditing::SSandboxListView::OnItemsChanged()
```

[Разбор связанной реализации](symbols-0160.md#sym-159205)

Комментарий исходника

```
Invoked when the list needs to be regenerated.
```

<a id="sym-159223"></a>

## UE::SandboxedEditing::SSandboxListView::OnCreationWorkflowStarted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 108 · prototype

```
void UE::SandboxedEditing::SSandboxListView::OnCreationWorkflowStarted(FSandboxCreationWorkflow & InWorkflow)
```

[Разбор связанной реализации](symbols-0160.md#sym-159206)

<a id="sym-159224"></a>

## UE::SandboxedEditing::SSandboxListView::OnCreationWorkflowEnded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 109 · prototype

```
void UE::SandboxedEditing::SSandboxListView::OnCreationWorkflowEnded()
```

[Разбор связанной реализации](symbols-0160.md#sym-159207)

<a id="sym-159225"></a>

## UE::SandboxedEditing::SSandboxListView::OnSelectionChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 111 · prototype

```
void UE::SandboxedEditing::SSandboxListView::OnSelectionChanged(TSharedPtr<FSandboxListItem> InItem,ESelectInfo::Type) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159208)

<a id="sym-159226"></a>

## UE::SandboxedEditing::SSandboxListView::GetOverlayTextVisibility

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/List/SSandboxListView.h, строка 113 · prototype

```
EVisibility UE::SandboxedEditing::SSandboxListView::GetOverlayTextVisibility() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159209)

<a id="sym-159227"></a>

## UE::SandboxedEditing::SBrowserControls::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserControls.cpp, строка 23 · function

```
void UE::SandboxedEditing::SBrowserControls::Construct(const FArguments & InArgs,const TSharedRef<FSandboxControlsViewModel> & InControlsViewModel)
```

AST · строки 23–52

```
25 Записывает в ControlsViewModel значение InControlsViewModel
27 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ BuildButtonBar(InArgs) ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.f) [ CreateOpenSettingsButton() ] ]
```

<a id="sym-159228"></a>

## UE::SandboxedEditing::SBrowserControls::BuildButtonBar

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserControls.cpp, строка 54 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SBrowserControls::BuildButtonBar(const FArguments & InArgs)
```

AST · строки 54–93

```
56 Объявляет — FToolBarBuilder RowBuilder(nullptr, FMultiBoxCustomization::None);
58 Объявляет — const TSharedPtr<FUICommandList>& CommandList = InArgs._CommandList;
59 Объявляет — FGenericCommands& GenericCommands = FGenericCommands::Get();
60 Объявляет — FBrowserCommands& Commands = FBrowserCommands::Get();
62 Вызывает RowBuilder.AddWidget( MakeIconButtonByCommand( FSandboxedEditingStyle::Get().GetBrush("SandboxedEditing.Browser.NewSandbox"), CommandList, Commands.CreateNewSandbox, LOCTEXT("CreateNew", "Create a new sandbox") ))
69 Вызывает RowBuilder.AddSeparator()
71 Вызывает RowBuilder.AddWidget( MakeIconButtonByCommand( FSandboxedEditingStyle::Get().GetBrush("SandboxedEditing.Browser.DeleteSandbox"), CommandList, GenericCommands.Delete, LOCTEXT("Delete", "Delete sandbox") ))
78 Объявляет — FBrowserCommands& BrowserCommands = FBrowserCommands::Get();
79 Вызывает RowBuilder.AddWidget( MakeIconButtonByCommand( FSandboxedEditingStyle::Get().GetBrush("SandboxedEditing.Browser.ExportSandboxes"), CommandList, BrowserCommands.ExportSandboxes ))
85 Вызывает RowBuilder.AddWidget( MakeIconButtonByCommand( FSandboxedEditingStyle::Get().GetBrush("SandboxedEditing.Browser.ImportSandboxes"), CommandList, BrowserCommands.ImportSandboxes ))
92 Возвращает RowBuilder.MakeWidget()
```

<a id="sym-159229"></a>

## UE::SandboxedEditing::SBrowserControls::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserControls.h, строка 22 · function

```
UE::SandboxedEditing::SBrowserControls::SLATE_BEGIN_ARGS(SBrowserControls)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-159230"></a>

## UE::SandboxedEditing::SBrowserControls::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserControls.h, строка 24 · prototype

```
UE::SandboxedEditing::SBrowserControls::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The command list to bind selection-based commands to.
```

<a id="sym-159231"></a>

## UE::SandboxedEditing::SBrowserControls::BuildButtonBar

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserControls.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SBrowserControls::BuildButtonBar(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159228)

Комментарий исходника

```
Builds the button bar
```

<a id="sym-159232"></a>

## UE::SandboxedEditing::SBrowserFilters::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserFilters.cpp, строка 13 · function

```
void UE::SandboxedEditing::SBrowserFilters::Construct(const FArguments & InArgs,const TSharedRef<FFilterSandboxViewModel> & InFilterSandboxViewModel)
```

AST · строки 13–25

```
15 Записывает в FilterSandboxViewModel значение InFilterSandboxViewModel
17 Операция — ChildSlot [ SNew(SSearchBox) .HintText(LOCTEXT("SearchHint", "Search sandboxes")) .OnTextChanged(this, &SBrowserFilters::OnSearchTextChanged) .OnTextCommitted(this, &SBrowserFilters::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true) ]
```

<a id="sym-159233"></a>

## UE::SandboxedEditing::SBrowserFilters::OnSearchTextChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserFilters.cpp, строка 27 · function

```
void UE::SandboxedEditing::SBrowserFilters::OnSearchTextChanged(const FText & Text) const
```

Передаёт управление FilterSandboxViewModel->SetSearchText с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FilterSandboxViewModel->SetSearchText(Text)
```

<a id="sym-159234"></a>

## UE::SandboxedEditing::SBrowserFilters::OnSearchTextCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserFilters.cpp, строка 32 · function

```
void UE::SandboxedEditing::SBrowserFilters::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type)
```

AST · строки 32–38

```
34 Если (!InFilterText.EqualTo(FilterSandboxViewModel->GetSearchText()))
36   Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-159235"></a>

## UE::SandboxedEditing::SBrowserFilters::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserFilters.h, строка 16 · function

```
UE::SandboxedEditing::SBrowserFilters::SLATE_BEGIN_ARGS(SBrowserFilters)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-159236"></a>

## UE::SandboxedEditing::SBrowserFilters::SLATE_END_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserFilters.h, строка 17 · prototype

```
UE::SandboxedEditing::SBrowserFilters::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-159237"></a>

## UE::SandboxedEditing::SBrowserFilters::OnSearchTextChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserFilters.h, строка 26 · prototype

```
void UE::SandboxedEditing::SBrowserFilters::OnSearchTextChanged(const FText & Text) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159233)

<a id="sym-159238"></a>

## UE::SandboxedEditing::SBrowserFilters::OnSearchTextCommitted

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserFilters.h, строка 27 · prototype

```
void UE::SandboxedEditing::SBrowserFilters::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type Arg)
```

[Разбор связанной реализации](symbols-0160.md#sym-159234)

<a id="sym-159239"></a>

## UE::SandboxedEditing::SandboxDetails::MakeMessageWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SandboxDetails::MakeMessageWidget(TAttribute<FText> InMessageAttr)
```

AST · строки 25–36

```
27 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(STextBlock) .Text(InMessageAttr) .Justification(ETextJustify::Center) ]
```

<a id="sym-159240"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.cpp, строка 38 · function

```
void UE::SandboxedEditing::SBrowserSandboxDetails::Construct(const FArguments & InArgs,const TSharedRef<FSandboxMetaDataViewModel> & InMetaDataViewModel,const TSharedRef<FUnloadedSandboxFileStateViewModel> & InFileActionsViewModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel)
```

AST · строки 38–56

```
45 Записывает в NumSelectedAttr значение InArgs._NumSelected
47 Операция — ChildSlot [ MakeWidgetSwitcherContent(InArgs, InMetaDataViewModel, InFileActionsViewModel, InFilterViewModel) ]
52 Записывает в FileStateCommandBindings значение MakeUnique<FFileStateCommandBindings>( InArgs._SandboxPath, FileStateMenu::MakeSelectedFilesAttribute(FileActionsView->GetListView().ToSharedRef()) )
```

<a id="sym-159241"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::MakeWidgetSwitcherContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.cpp, строка 58 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SBrowserSandboxDetails::MakeWidgetSwitcherContent(const FArguments & InArgs,const TSharedRef<FSandboxMetaDataViewModel> & InMetaDataViewModel,const TSharedRef<FUnloadedSandboxFileStateViewModel> & InFileActionsViewModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel)
```

AST · строки 58–86

```
65 Возвращает SNew(SBox) .MinDesiredHeight(120) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SBrowserSandboxDetails::GetWidgetIndex) +SWidgetSwitcher::Slot() [ MakeDetailContent(InArgs, InMetaDataViewModel, InFileActionsViewModel, InFilterViewModel) ] +SWidgetSwitcher::Slot() [ SandboxDetails::MakeMessageWidget(LOCTEXT("NoneSelected", "Select a sandbox to view details.")) ] +SWidgetSwitcher::Slot() [ SandboxDetails::MakeMessageWidget(LOCTEXT("TooManySelected", "Select only one sandbox to view details.")) ] ]
```

<a id="sym-159242"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::MakeDetailContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.cpp, строка 88 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SBrowserSandboxDetails::MakeDetailContent(const FArguments & InArgs,const TSharedRef<FSandboxMetaDataViewModel> & InMetaDataViewModel,const TSharedRef<FUnloadedSandboxFileStateViewModel> & InFileActionsViewModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel)
```

AST · строки 88–135

```
95 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ SNew(SExpandableArea) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("Description.Label", "Description")) .ToolTipText(LOCTEXT("Description.ToolTip", "Allows you to edit the sandbox description")) ] .BodyContent() [ SNew(SSandboxDescription, InMetaDataViewModel) .SandboxPath(InArgs._SandboxPath) ] ] +SVerticalBox::Slot() .FillHeight(1.f) .Padding(5.f) [ SNew(SExpandableArea) .BodyBorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("Content.Label", "File Changes")) .ToolTipText(LOCTEXT("Content.ToolTip", "Shows the files changed by this sandbox")) ] .BodyContent() [ SAssignNew(FileActionsView, SFilterableFileStateListView, InFileActionsViewModel, InFilterViewModel) .ColumnFactories(InArgs._ColumnFactories) .OnContextMenuOpening(this, &SBrowserSandboxDetails::MakeFileChangeContextMenu) ] ]
```

<a id="sym-159243"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::GetWidgetIndex

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.cpp, строка 137 · function

```
int32 UE::SandboxedEditing::SBrowserSandboxDetails::GetWidgetIndex() const
```

AST · строки 137–160

```
139 Объявляет — constexpr int32 MainContent = 0;
140 Объявляет — constexpr int32 NoneSelected = 1;
141 Объявляет — constexpr int32 TooManySelected = 2;
143 Объявляет — const bool bIsSet = NumSelectedAttr.IsSet() || NumSelectedAttr.IsBound();
144 Если (!bIsSet)
146   Возвращает MainContent
149 Объявляет — const int32 NumSelected = NumSelectedAttr.Get();
150 Если (NumSelected == 1)
152   Возвращает MainContent
155 Если (NumSelected == 0)
157   Возвращает NoneSelected
159 Возвращает TooManySelected
```

<a id="sym-159244"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::MakeFileChangeContextMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.cpp, строка 162 · function

```
TSharedPtr<SWidget> UE::SandboxedEditing::SBrowserSandboxDetails::MakeFileChangeContextMenu()
```

AST · строки 162–169

```
164 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
166 Вызывает FileStateCommandBindings->AppendMenu(MenuBuilder)
168 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-159245"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.h, строка 22 · function

```
UE::SandboxedEditing::SBrowserSandboxDetails::SLATE_BEGIN_ARGS(SBrowserSandboxDetails)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-159246"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::SLATE_ATTRIBUTE

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.h, строка 24 · prototype

```
UE::SandboxedEditing::SBrowserSandboxDetails::SLATE_ATTRIBUTE(TOptional<FString>,SandboxPath)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Path to the selected sandbox.
```

<a id="sym-159247"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::MakeWidgetSwitcherContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SBrowserSandboxDetails::MakeWidgetSwitcherContent(const FArguments & InArgs,const TSharedRef<FSandboxMetaDataViewModel> & InMetaDataViewModel,const TSharedRef<FUnloadedSandboxFileStateViewModel> & InFileActionsViewModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159241)

Комментарий исходника

```
@return The widget switcher that switches between the different messages and actual details content.
```

<a id="sym-159248"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::MakeDetailContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SBrowserSandboxDetails::MakeDetailContent(const FArguments & InArgs,const TSharedRef<FSandboxMetaDataViewModel> & InMetaDataViewModel,const TSharedRef<FUnloadedSandboxFileStateViewModel> & InFileActionsViewModel,const TSharedRef<FFilterFileStateViewModel> & InFilterViewModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159242)

Комментарий исходника

```
@return Content to display in the widget switcher
```

<a id="sym-159249"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::GetWidgetIndex

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.h, строка 65 · prototype

```
int32 UE::SandboxedEditing::SBrowserSandboxDetails::GetWidgetIndex() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159243)

Комментарий исходника

```
@return Index for widget switcher to display. Determined by how many items are selected.
```

<a id="sym-159250"></a>

## UE::SandboxedEditing::SBrowserSandboxDetails::MakeFileChangeContextMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SBrowserSandboxDetails.h, строка 67 · prototype

```
TSharedPtr<SWidget> UE::SandboxedEditing::SBrowserSandboxDetails::MakeFileChangeContextMenu()
```

[Разбор связанной реализации](symbols-0160.md#sym-159244)

<a id="sym-159251"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 23 · function

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::Construct(const FArguments & InArgs,const FViewModels & InViewModels)
```

AST · строки 23–55

```
25 Записывает в ControlsViewModel значение InViewModels.ControlsViewModel
26 Записывает в UnloadedSandboxFileStateViewModel значение InViewModels.UnloadedSandboxFileStateViewModel
27 Записывает в CommandList значение InArgs._CommandList
29 Объявляет — const SSandboxListView::FViewModels ListViewModels { InViewModels.ListViewModel, InViewModels.ControlsViewModel };
30 Объявляет — const TSharedRef<SSandboxListView> ListViewRef = SNew(SSandboxListView, ListViewModels) .ColumnFactories(InArgs._SandboxColumnFactories) .HighlightText(InViewModels.FilterSandboxViewModel, &FFilterSandboxViewModel::GetSearchText) .ContextMenuCommandList(CommandList) .OnSelectedSandboxChanged(this, &SSandboxedEditingBrowser::OnSelectedSandboxChanged);
35 Записывает в ListView значение ListViewRef
37 Операция — ChildSlot [ SNew(SSessionBrowserFrame) .ControlContent() [ SNew(SBrowserControls, InViewModels.ControlsViewModel).CommandList(InArgs._CommandList) ] .SearchContent() [ SNew(SBrowserFilters, InViewModels.FilterSandboxViewModel)] .SessionContent() [ ListViewRef ] .DetailsContent() [ SNew(SBrowserSandboxDetails, InViewModels.MetaDataViewModel, InViewModels.UnloadedSandboxFileStateViewModel, InViewModels.FilterUnloadedSandboxFileStateViewModel ) .SandboxPath(ListViewRef, &SSandboxListView::GetSelectedItem) .NumSelected(ListViewRef, &SSandboxListView::NumSelected) .ColumnFactories(InArgs._FileActionsColumnFactories) ] ]
54 Вызывает BindCommands()
```

<a id="sym-159252"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::BindCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 57 · function

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::BindCommands()
```

AST · строки 57–82

```
59 Если (!CommandList)
61   Завершает вызов без значения
64 Объявляет — FGenericCommands& GenericCommands = FGenericCommands::Get();
65 Вызывает CommandList->MapAction( GenericCommands.Delete, FExecuteAction::CreateSP(this, &SSandboxedEditingBrowser::HandleDeleteSelection), FCanExecuteAction::CreateSP(this, &SSandboxedEditingBrowser::CanDeleteSelection) )
71 Вызывает CommandList->MapAction( GenericCommands.Rename, FExecuteAction::CreateSP(this, &SSandboxedEditingBrowser::HandleRenameSelection) )
76 Объявляет — FBrowserCommands& BrowserCommands = FBrowserCommands::Get();
77 Вызывает CommandList->MapAction(BrowserCommands.ExportSandboxes, FExecuteAction::CreateRaw(this, &SSandboxedEditingBrowser::HandleExportSandboxes), FCanExecuteAction::CreateRaw(this, &SSandboxedEditingBrowser::CanExportSandboxes) )
81 Вызывает CommandList->MapAction(BrowserCommands.ImportSandboxes, FExecuteAction::CreateRaw(this, &SSandboxedEditingBrowser::HandleImportSandboxes))
```

<a id="sym-159253"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleDeleteSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 84 · function

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::HandleDeleteSelection() const
```

AST · строки 84–104

```
86 Если (CanDeleteSelection())
88   Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNo, FText::Format(LOCTEXT("Delete.MessageFmt", "Are you sure you want to delete {0} {0}|plural(one=sandbox,other=sandboxes)?"), ListView->NumSelected()), FText::Format(LOCTEXT("Delete.TitleFmt", "Delete {0}|plural(one=sandbox,other=sandboxes)"), ListView->NumSelected()) );
93   Если (Result != EAppReturnType::Yes)
95     Завершает вызов без значения
98   Вызывает ListView->ForEachSelectedItem([this](const FString& InRootPath) { ControlsViewModel->DeleteSandbox(InRootPath); return EBreakBehavior::Continue; })
```

<a id="sym-159254"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleDeleteSelection::__anon0627435e0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 99 · function

```
UE::SandboxedEditing::SSandboxedEditingBrowser::HandleDeleteSelection::__anon0627435e0102(const FString& InRootPath)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [this]
100 Вызывает ControlsViewModel->DeleteSandbox(InRootPath)
101 Возвращает EBreakBehavior::Continue
```

<a id="sym-159255"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::CanDeleteSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 106 · function

```
bool UE::SandboxedEditing::SSandboxedEditingBrowser::CanDeleteSelection() const
```

AST · строки 106–121

```
108 Если (ListView->NumSelected() == 0)
110   Возвращает false
113 Объявляет — bool bCanDelete = true;
114 Вызывает ListView->ForEachSelectedItem([this, &bCanDelete](const FString& InRootPath) { bCanDelete &= ControlsViewModel->CanDeleteSandbox(InRootPath); return bCanDelete ? EBreakBehavior::Continue : EBreakBehavior::Break; })
120 Возвращает bCanDelete
```

<a id="sym-159256"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::CanDeleteSelection::__anon0627435e0202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 115 · function

```
UE::SandboxedEditing::SSandboxedEditingBrowser::CanDeleteSelection::__anon0627435e0202(const FString& InRootPath)
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [this, &bCanDelete]
116 Обновляет bCanDelete операцией &= с ControlsViewModel->CanDeleteSandbox(InRootPath)
117 Возвращает bCanDelete ? EBreakBehavior::Continue : EBreakBehavior::Break
```

<a id="sym-159257"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleRenameSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 123 · function

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::HandleRenameSelection() const
```

AST · строки 123–130

```
125 Если (const TOptional<FString> SandboxRoot = ListView->GetSelectedItem() ; SandboxRoot && ControlsViewModel->CanRenameSandbox(*SandboxRoot))
128   Вызывает ControlsViewModel->StartRenameWorkflow(*SandboxRoot)
```

<a id="sym-159258"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleExportSandboxes

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 132 · function

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::HandleExportSandboxes()
```

AST · строки 132–136

```
134 Объявляет — const TArray<FString> SandboxPaths = ListView->GetSelectedSandboxRootPaths();
135 Вызывает ControlsViewModel->StartExportWorkflow(SandboxPaths)
```

<a id="sym-159259"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::CanExportSandboxes

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 138 · function

```
bool UE::SandboxedEditing::SSandboxedEditingBrowser::CanExportSandboxes()
```

AST · строки 138–141

```
140 Возвращает ControlsViewModel->CanStartExportWorkflow() && !ListView->GetSelectedSandboxRootPaths().IsEmpty()
```

<a id="sym-159260"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleImportSandboxes

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 143 · function

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::HandleImportSandboxes()
```

Передаёт управление ControlsViewModel->StartImportWorkflow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает ControlsViewModel->StartImportWorkflow()
```

<a id="sym-159261"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::OnSelectedSandboxChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.cpp, строка 148 · function

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::OnSelectedSandboxChanged(TOptional<FString> InSandbox) const
```

AST · строки 148–158

```
150 Если (InSandbox)
152   Вызывает UnloadedSandboxFileStateViewModel->SetContent(*InSandbox)
154 Иначе
156   Вызывает UnloadedSandboxFileStateViewModel->ClearContent()
```

<a id="sym-159262"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 38 · function

```
UE::SandboxedEditing::SSandboxedEditingBrowser::SLATE_BEGIN_ARGS(SSandboxedEditingBrowser)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-159263"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 40 · prototype

```
UE::SandboxedEditing::SSandboxedEditingBrowser::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The command list to bind selection-based commands to.
```

<a id="sym-159264"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::BindCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 64 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::BindCommands()
```

[Разбор связанной реализации](symbols-0160.md#sym-159252)

Комментарий исходника

```
Binds the commands only possible with UI, e.g. those that perform an action on the selection.
```

<a id="sym-159265"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleDeleteSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 67 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::HandleDeleteSelection() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159253)

Комментарий исходника

```
Handles deleting the selection.
```

<a id="sym-159266"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::CanDeleteSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 69 · prototype

```
bool UE::SandboxedEditing::SSandboxedEditingBrowser::CanDeleteSelection() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159255)

Комментарий исходника

```
@return Whether the current selection can be deleted.
```

<a id="sym-159267"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleRenameSelection

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 72 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::HandleRenameSelection() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159257)

Комментарий исходника

```
Renames the currently selected. Only does anything if exactly one item is selected. No-op, otherwise.
```

<a id="sym-159268"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleExportSandboxes

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 75 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::HandleExportSandboxes()
```

[Разбор связанной реализации](symbols-0160.md#sym-159258)

Комментарий исходника

```
Handles the command for exporting sandboxes.
```

<a id="sym-159269"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::CanExportSandboxes

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 77 · prototype

```
bool UE::SandboxedEditing::SSandboxedEditingBrowser::CanExportSandboxes()
```

[Разбор связанной реализации](symbols-0160.md#sym-159259)

Комментарий исходника

```
@return Whether any sandboxes are selected in the browser.
```

<a id="sym-159270"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::HandleImportSandboxes

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 80 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::HandleImportSandboxes()
```

[Разбор связанной реализации](symbols-0160.md#sym-159260)

Комментарий исходника

```
Handles the command for importing sandboxes.
```

<a id="sym-159271"></a>

## UE::SandboxedEditing::SSandboxedEditingBrowser::OnSelectedSandboxChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/Browser/Widgets/Unsandboxed/SSandboxedEditingBrowser.h, строка 83 · prototype

```
void UE::SandboxedEditing::SSandboxedEditingBrowser::OnSelectedSandboxChanged(TOptional<FString> InSandbox) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159261)

Комментарий исходника

```
Notify the UnloadedSandboxFileStateViewModel when the selected sandbox changes.
```

<a id="sym-159272"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::FContentBrowserBadgeFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 18 · function

```
UE::SandboxedEditing::FContentBrowserBadgeFeature::FContentBrowserBadgeFeature(TSharedRef<FSandboxSystemModel> InSandboxModel)
```

AST · строки 18–30

```
19 Инициализирует — : SandboxModel(InSandboxModel)
22 Записывает в OnLoadSandboxHandle значение SandboxModel->OnLoadSandbox().AddRaw(this, &FContentBrowserBadgeFeature::OnSandboxLoaded)
23 Записывает в OnLeaveSandboxHandle значение SandboxModel->OnLeaveSandbox().AddRaw(this, &FContentBrowserBadgeFeature::OnSandboxLeft)
26 Если (SandboxModel->HasActiveSandbox())
28   Вызывает RegisterBadgeGenerators()
```

<a id="sym-159273"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::~FContentBrowserBadgeFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 32 · function

```
UE::SandboxedEditing::FContentBrowserBadgeFeature::~FContentBrowserBadgeFeature()
```

AST · строки 32–46

```
35 Вызывает UnregisterBadgeGenerators()
38 Если (OnLoadSandboxHandle.IsValid())
40   Вызывает SandboxModel->OnLoadSandbox().Remove(OnLoadSandboxHandle)
42 Если (OnLeaveSandboxHandle.IsValid())
44   Вызывает SandboxModel->OnLeaveSandbox().Remove(OnLeaveSandboxHandle)
```

<a id="sym-159274"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::RegisterBadgeGenerators

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 48 · function

```
void UE::SandboxedEditing::FContentBrowserBadgeFeature::RegisterBadgeGenerators()
```

AST · строки 48–65

```
50 Если (BadgeGeneratorHandle.IsValid())
53   Завершает вызов без значения
56 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
59 Объявляет — FAssetViewExtraStateGenerator BadgeGenerator( FOnGenerateAssetViewExtraStateIndicators::CreateRaw(this, &FContentBrowserBadgeFeature::GenerateBadgeIcon), FOnGenerateAssetViewExtraStateIndicators::CreateRaw(this, &FContentBrowserBadgeFeature::GenerateBadgeTooltip) );
64 Записывает в BadgeGeneratorHandle значение ContentBrowserModule.AddAssetViewExtraStateGenerator(BadgeGenerator)
```

<a id="sym-159275"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::UnregisterBadgeGenerators

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 67 · function

```
void UE::SandboxedEditing::FContentBrowserBadgeFeature::UnregisterBadgeGenerators()
```

AST · строки 67–77

```
69 Если (!BadgeGeneratorHandle.IsValid())
71   Завершает вызов без значения
74 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
75 Вызывает ContentBrowserModule.RemoveAssetViewExtraStateGenerator(BadgeGeneratorHandle)
76 Вызывает BadgeGeneratorHandle.Reset()
```

<a id="sym-159276"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::OnSandboxLoaded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 79 · function

```
void UE::SandboxedEditing::FContentBrowserBadgeFeature::OnSandboxLoaded()
```

Передаёт управление RegisterBadgeGenerators без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает RegisterBadgeGenerators()
```

<a id="sym-159277"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::OnSandboxLeft

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 84 · function

```
void UE::SandboxedEditing::FContentBrowserBadgeFeature::OnSandboxLeft()
```

Передаёт управление UnregisterBadgeGenerators без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает UnregisterBadgeGenerators()
```

<a id="sym-159278"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::GenerateBadgeIcon

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 89 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FContentBrowserBadgeFeature::GenerateBadgeIcon(const FAssetData & AssetData)
```

AST · строки 89–124

```
91 Объявляет — const ESandboxChangeType ChangeType = GetAssetChangeType(AssetData);
93 Если (ChangeType == ESandboxChangeType::None)
96   Возвращает SNullWidget::NullWidget
100 Объявляет — const FSlateBrush* IconBrush = nullptr;
101 Объявляет — FLinearColor BadgeColor = FLinearColor::White;
103 Выбор ветви — switch (ChangeType)
105   Ветка ESandboxChangeType::Added
106     Записывает в IconBrush значение FAppStyle::GetBrush("Icons.Plus")
107     Записывает в BadgeColor значение FLinearColor(0.2f, 0.5f, 1.0f)
108     Выходит из ближайшего цикла или switch — break;
109   Ветка ESandboxChangeType::Modified
110     Записывает в IconBrush значение FAppStyle::GetBrush("Icons.Edit")
111     Записывает в BadgeColor значение FLinearColor(0.2f, 1.0f, 0.2f)
112     Выходит из ближайшего цикла или switch — break;
113   Ветка ESandboxChangeType::Deleted
114     Записывает в IconBrush значение FAppStyle::GetBrush("Icons.Delete")
115     Записывает в BadgeColor значение FLinearColor(1.0f, 0.2f, 0.2f)
116     Выходит из ближайшего цикла или switch — break;
117   Ветка default
118     Возвращает SNullWidget::NullWidget
121 Возвращает SNew(SImage) .Image(IconBrush) .ColorAndOpacity(BadgeColor)
```

<a id="sym-159279"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::GenerateBadgeTooltip

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 126 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::FContentBrowserBadgeFeature::GenerateBadgeTooltip(const FAssetData & AssetData)
```

AST · строки 126–164

```
128 Объявляет — const ESandboxChangeType ChangeType = GetAssetChangeType(AssetData);
130 Если (ChangeType == ESandboxChangeType::None)
133   Возвращает SNullWidget::NullWidget
137 Объявляет — FText TooltipText;
138 Выбор ветви — switch (ChangeType)
140   Ветка ESandboxChangeType::Added
141     Записывает в TooltipText значение FText::Format( NSLOCTEXT("SandboxedEditing", "BadgeTooltip_Added", "Added by sandbox: {0}"), FText::FromString(SandboxModel->GetActiveSandboxName()) )
145     Выходит из ближайшего цикла или switch — break;
146   Ветка ESandboxChangeType::Modified
147     Записывает в TooltipText значение FText::Format( NSLOCTEXT("SandboxedEditing", "BadgeTooltip_Modified", "Modified by sandbox: {0}"), FText::FromString(SandboxModel->GetActiveSandboxName()) )
151     Выходит из ближайшего цикла или switch — break;
152   Ветка ESandboxChangeType::Deleted
153     Записывает в TooltipText значение FText::Format( NSLOCTEXT("SandboxedEditing", "BadgeTooltip_Deleted", "Deleted in sandbox: {0}"), FText::FromString(SandboxModel->GetActiveSandboxName()) )
157     Выходит из ближайшего цикла или switch — break;
158   Ветка default
159     Возвращает SNullWidget::NullWidget
162 Возвращает SNew(STextBlock) .Text(TooltipText)
```

<a id="sym-159280"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::GetAssetChangeType

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 166 · function

```
FContentBrowserBadgeFeature::ESandboxChangeType UE::SandboxedEditing::FContentBrowserBadgeFeature::GetAssetChangeType(const FAssetData & AssetData) const
```

AST · строки 166–214

```
168 Объявляет — using namespace FileSandboxCore;
170 Если (!SandboxModel->HasActiveSandbox())
172   Возвращает ESandboxChangeType::None
176 Объявляет — FString PackageFilePath = FPackageName::LongPackageNameToFilename( AssetData.PackageName.ToString(), FPackageName::GetAssetPackageExtension() );
182 Записывает в PackageFilePath значение FPaths::ConvertRelativePathToFull(PackageFilePath)
185 Объявляет — ESandboxChangeType ResultChangeType = ESandboxChangeType::None;
187 Вызывает SandboxModel->EnumerateFileChanges( SandboxModel->GetActiveSandboxPath(), [&PackageFilePath, &ResultChangeType](const FSandboxedFileChangeInfo& Change) -> UE::FileSandboxCore::EBreakBehavior { if (FPaths::IsSamePath(Change.Path, PackageFilePath)) { switch (Change.Action) { case ESandboxFileChange::Added: ResultChangeType = ESandboxChangeType::Added; break; case ESandboxFileChange::Edited: ResultChangeType = ESandboxChangeType::Modified; break; case ESandboxFileChange::Removed: ResultChangeType = ESandboxChangeType::Deleted; break; default: break; } return UE::FileSandboxCore::EBreakBehavior::Break; // Found the file, stop searching } return UE::FileSandboxCore::EBreakBehavior::Continue; } )
213 Возвращает ResultChangeType
```

<a id="sym-159281"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::GetAssetChangeType::__anone0f5eb670102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.cpp, строка 190 · function

```
UE::FileSandboxCore::EBreakBehavior UE::SandboxedEditing::FContentBrowserBadgeFeature::GetAssetChangeType::__anone0f5eb670102(const FSandboxedFileChangeInfo& Change)
```

Лямбда AST · строки 190–210

```
189 Захват лямбды — [&PackageFilePath, &ResultChangeType]
191 Если (FPaths::IsSamePath(Change.Path, PackageFilePath))
193   Выбор ветви — switch (Change.Action)
195     Ветка ESandboxFileChange::Added
196       Записывает в ResultChangeType значение ESandboxChangeType::Added
197       Выходит из ближайшего цикла или switch — break;
198     Ветка ESandboxFileChange::Edited
199       Записывает в ResultChangeType значение ESandboxChangeType::Modified
200       Выходит из ближайшего цикла или switch — break;
201     Ветка ESandboxFileChange::Removed
202       Записывает в ResultChangeType значение ESandboxChangeType::Deleted
203       Выходит из ближайшего цикла или switch — break;
204     Ветка default
205       Выходит из ближайшего цикла или switch — break;
207   Возвращает UE::FileSandboxCore::EBreakBehavior::Break
209 Возвращает UE::FileSandboxCore::EBreakBehavior::Continue
```

<a id="sym-159282"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::FContentBrowserBadgeFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 27 · prototype

```
UE::SandboxedEditing::FContentBrowserBadgeFeature::FContentBrowserBadgeFeature(TSharedRef<FSandboxSystemModel> InSandboxModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159272)

<a id="sym-159283"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::~FContentBrowserBadgeFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 28 · prototype

```
UE::SandboxedEditing::FContentBrowserBadgeFeature::~FContentBrowserBadgeFeature()
```

[Разбор связанной реализации](symbols-0160.md#sym-159273)

<a id="sym-159284"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::RegisterBadgeGenerators

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 32 · prototype

```
void UE::SandboxedEditing::FContentBrowserBadgeFeature::RegisterBadgeGenerators()
```

[Разбор связанной реализации](symbols-0160.md#sym-159274)

Комментарий исходника

```
Registers the badge generators with Content Browser
```

<a id="sym-159285"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::UnregisterBadgeGenerators

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 35 · prototype

```
void UE::SandboxedEditing::FContentBrowserBadgeFeature::UnregisterBadgeGenerators()
```

[Разбор связанной реализации](symbols-0160.md#sym-159275)

Комментарий исходника

```
Unregisters the badge generators from Content Browser
```

<a id="sym-159286"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::OnSandboxLoaded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 38 · prototype

```
void UE::SandboxedEditing::FContentBrowserBadgeFeature::OnSandboxLoaded()
```

[Разбор связанной реализации](symbols-0160.md#sym-159276)

Комментарий исходника

```
Called when a sandbox is loaded - registers badge generators
```

<a id="sym-159287"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::OnSandboxLeft

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 41 · prototype

```
void UE::SandboxedEditing::FContentBrowserBadgeFeature::OnSandboxLeft()
```

[Разбор связанной реализации](symbols-0160.md#sym-159277)

Комментарий исходника

```
Called when a sandbox is left - unregisters badge generators
```

<a id="sym-159288"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::GenerateBadgeIcon

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FContentBrowserBadgeFeature::GenerateBadgeIcon(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0160.md#sym-159278)

Комментарий исходника

```
Generates the badge icon widget for an asset
```

<a id="sym-159289"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::GenerateBadgeTooltip

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 47 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::FContentBrowserBadgeFeature::GenerateBadgeTooltip(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0160.md#sym-159279)

Комментарий исходника

```
Generates the badge tooltip widget for an asset
```

<a id="sym-159290"></a>

## UE::SandboxedEditing::FContentBrowserBadgeFeature::GetAssetChangeType

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/ContentBrowserBadge/ContentBrowserBadgeFeature.h, строка 57 · prototype

```
ESandboxChangeType UE::SandboxedEditing::FContentBrowserBadgeFeature::GetAssetChangeType(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159280)

<a id="sym-159291"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::FStatusBarCommandMappings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.cpp, строка 14 · function

```
UE::SandboxedEditing::FStatusBarCommandMappings::FStatusBarCommandMappings(const TSharedRef<FSandboxSystemModel> & InSandboxViewModel)
```

AST · строки 14–45

```
15 Инициализирует — : SandboxViewModel(InSandboxViewModel) , CommandList(MakeShared<FUICommandList>())
18 Вызывает FStatusBarCommands::Register()
20 Объявляет — FStatusBarCommands& Commands = FStatusBarCommands::Get();
22 Вызывает CommandList->MapAction( Commands.OpenCreateNewSandboxDialog, FExecuteAction::CreateStatic(&ShowNewSandboxModal, InSandboxViewModel.ToSharedPtr()), FCanExecuteAction::CreateSP(InSandboxViewModel, &FSandboxSystemModel::CanCreateNewSandbox) )
28 Вызывает CommandList->MapAction( Commands.LeaveSandbox, FExecuteAction::CreateRaw(this, &FStatusBarCommandMappings::HandleLeaveSandbox), FCanExecuteAction::CreateSP(InSandboxViewModel, &FSandboxSystemModel::IsAllowedToLeaveSandbox) )
34 Вызывает CommandList->MapAction( Commands.PersistAll, FExecuteAction::CreateRaw(this, &FStatusBarCommandMappings::HandlePersistAll), FCanExecuteAction::CreateSP(InSandboxViewModel, &FSandboxSystemModel::CanPersistAllChanges) )
40 Вызывает CommandList->MapAction( Commands.DiscardAll, FExecuteAction::CreateRaw(this, &FStatusBarCommandMappings::HandleDiscardAll), FCanExecuteAction::CreateSP(InSandboxViewModel, &FSandboxSystemModel::CanRevertAllChanges) )
```

<a id="sym-159292"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::~FStatusBarCommandMappings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.cpp, строка 47 · function

```
UE::SandboxedEditing::FStatusBarCommandMappings::~FStatusBarCommandMappings()
```

Передаёт управление FStatusBarCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FStatusBarCommands::Unregister()
```

<a id="sym-159293"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::HandleLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.cpp, строка 52 · function

```
void UE::SandboxedEditing::FStatusBarCommandMappings::HandleLeaveSandbox()
```

AST · строки 52–67

```
54 Если (GEditor && GEditor->IsPlaySessionInProgress())
56   Вызывает ShowCannotLeaveDuringPlayMode()
57   Завершает вызов без значения
60 Объявляет — const FString SandboxName = SandboxViewModel->GetActiveSandboxName();
61 Вызывает SandboxViewModel->LeaveSandbox()
63 Если (!SandboxName.IsEmpty())
65   Вызывает ShowLeftSandbox(*SandboxName)
```

<a id="sym-159294"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::HandlePersistAll

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.cpp, строка 69 · function

```
void UE::SandboxedEditing::FStatusBarCommandMappings::HandlePersistAll()
```

Передаёт управление SandboxViewModel->PersistAllChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает SandboxViewModel->PersistAllChanges()
```

<a id="sym-159295"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::HandleDiscardAll

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.cpp, строка 74 · function

```
void UE::SandboxedEditing::FStatusBarCommandMappings::HandleDiscardAll()
```

Передаёт управление SandboxViewModel->RevertAllChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает SandboxViewModel->RevertAllChanges()
```

<a id="sym-159296"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::FStatusBarCommandMappings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.h, строка 19 · prototype

```
UE::SandboxedEditing::FStatusBarCommandMappings::FStatusBarCommandMappings(const TSharedRef<FSandboxSystemModel> & InSandboxViewModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159291)

<a id="sym-159297"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::~FStatusBarCommandMappings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.h, строка 20 · prototype

```
UE::SandboxedEditing::FStatusBarCommandMappings::~FStatusBarCommandMappings()
```

[Разбор связанной реализации](symbols-0160.md#sym-159292)

<a id="sym-159298"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::GetCommandList

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.h, строка 22 · function

```
const TSharedRef<FUICommandList> & UE::SandboxedEditing::FStatusBarCommandMappings::GetCommandList() const
```

Границы Ctags · строки 22–22

```
22 Возвращает CommandList
```

<a id="sym-159299"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::HandleLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.h, строка 32 · prototype

```
void UE::SandboxedEditing::FStatusBarCommandMappings::HandleLeaveSandbox()
```

[Разбор связанной реализации](symbols-0160.md#sym-159293)

<a id="sym-159300"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::HandlePersistAll

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.h, строка 33 · prototype

```
void UE::SandboxedEditing::FStatusBarCommandMappings::HandlePersistAll()
```

[Разбор связанной реализации](symbols-0160.md#sym-159294)

<a id="sym-159301"></a>

## UE::SandboxedEditing::FStatusBarCommandMappings::HandleDiscardAll

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommandMappings.h, строка 34 · prototype

```
void UE::SandboxedEditing::FStatusBarCommandMappings::HandleDiscardAll()
```

[Разбор связанной реализации](symbols-0160.md#sym-159295)

<a id="sym-159302"></a>

## UE::SandboxedEditing::FStatusBarCommands::FStatusBarCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommands.cpp, строка 11 · function

```
UE::SandboxedEditing::FStatusBarCommands::FStatusBarCommands()
```

AST · строки 11–19

```
12 Инициализирует — : TCommands<FStatusBarCommands> ( "SandboxedEditing.StatusBar", NSLOCTEXT("Contexts", "SandboxedEditing", "SandboxedEditing"), NAME_None, FAppStyle::GetAppStyleSetName() )
19 Пустое тело функции.
```

<a id="sym-159303"></a>

## UE::SandboxedEditing::FStatusBarCommands::RegisterCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommands.cpp, строка 21 · function

```
void UE::SandboxedEditing::FStatusBarCommands::RegisterCommands()
```

AST · строки 21–35

```
23 Вызывает UI_COMMAND(OpenCreateNewSandboxDialog, "New Sandbox", "Creates a new sandbox for asset modifications.", EUserInterfaceActionType::Button, FInputChord() )
26 Вызывает UI_COMMAND(LeaveSandbox, "Leave Sandbox", "Leaves the active sandbox without persisting.", EUserInterfaceActionType::Button, FInputChord() )
29 Вызывает UI_COMMAND(PersistAll, "Persist All", "Persists all changes.", EUserInterfaceActionType::Button, FInputChord() )
32 Вызывает UI_COMMAND(DiscardAll, "Discard All", "Discards all changes.", EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-159304"></a>

## UE::SandboxedEditing::FStatusBarCommands::FStatusBarCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommands.h, строка 13 · prototype

```
UE::SandboxedEditing::FStatusBarCommands::FStatusBarCommands()
```

[Разбор связанной реализации](symbols-0160.md#sym-159302)

<a id="sym-159305"></a>

## UE::SandboxedEditing::FStatusBarCommands::RegisterCommands

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Commands/StatusBarCommands.h, строка 16 · prototype

```
void UE::SandboxedEditing::FStatusBarCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0160.md#sym-159303)

Комментарий исходника

```
~ Begin TCommands Interface
```

<a id="sym-159306"></a>

## UE::SandboxedEditing::StatusBarDetail::CreateStatusBarWidget

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/StatusBarFeature.cpp, строка 12 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::StatusBarDetail::CreateStatusBarWidget(const TSharedRef<FSandboxSystemModel> & InViewModel,const FStatusBarCommandMappings & InCommandMappings)
```

AST · строки 12–15

```
14 Возвращает SNew(SSandboxStatusBarWidget, InViewModel, InCommandMappings.GetCommandList())
```

<a id="sym-159307"></a>

## UE::SandboxedEditing::StatusBarDetail::RegisterStatusBar

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/StatusBarFeature.cpp, строка 17 · function

```
void UE::SandboxedEditing::StatusBarDetail::RegisterStatusBar(const TSharedRef<FSandboxSystemModel> & InViewModel,const FStatusBarCommandMappings & InCommandMappings)
```

AST · строки 17–27

```
19 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(TEXT("LevelEditor.StatusBar.ToolBar"));
20 Объявляет — FToolMenuSection& AssetManagementSection = Menu->AddSection( TEXT("Asset Management"), FText::GetEmpty(), FToolMenuInsert(NAME_None, EToolMenuInsertType::First) );
24 Вызывает AssetManagementSection.AddEntry( FToolMenuEntry::InitWidget(TEXT("SandboxStatusBar"), CreateStatusBarWidget(InViewModel, InCommandMappings), FText::GetEmpty(), true, false) )
```

<a id="sym-159308"></a>

## UE::SandboxedEditing::FStatusBarFeature::FStatusBarFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/StatusBarFeature.cpp, строка 30 · function

```
UE::SandboxedEditing::FStatusBarFeature::FStatusBarFeature(const TSharedRef<FSandboxSystemModel> & InSandboxModel)
```

AST · строки 30–35

```
31 Инициализирует — : SandboxModel(InSandboxModel) , CommandMappings(SandboxModel)
34 Вызывает StatusBarDetail::RegisterStatusBar(SandboxModel, CommandMappings)
```

<a id="sym-159309"></a>

## UE::SandboxedEditing::FStatusBarFeature::FStatusBarFeature

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/StatusBarFeature.h, строка 15 · prototype

```
UE::SandboxedEditing::FStatusBarFeature::FStatusBarFeature(const TSharedRef<FSandboxSystemModel> & InSandboxModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159308)

<a id="sym-159310"></a>

## UE::SandboxedEditing::ShowNewSandboxModal

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 27 · function

```
void UE::SandboxedEditing::ShowNewSandboxModal(TSharedPtr<FSandboxSystemModel> InViewModel)
```

AST · строки 27–57

```
29 Если (!ensure(InViewModel.IsValid()))
31   Завершает вызов без значения
34 Объявляет — const TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(LOCTEXT("CreateSandbox", "Create new sandbox")) .SizingRule(ESizingRule::Autosized) .ClientSize(FVector2D(600, 600)) .SupportsMaximize(true) .SupportsMinimize(false);
41 Объявляет — const TSharedRef<SCreateNewSandbox> CreateSandbox = SNew(SCreateNewSandbox, InViewModel.ToSharedRef()).ParentWindow(NewWindow);
42 Вызывает NewWindow->SetContent( CreateSandbox )
46 Вызывает FSlateApplication::Get().AddModalWindow(NewWindow, nullptr)
47 Если (!CreateSandbox->IsDialogConfirmed())
49   Завершает вызов без значения
52 Объявляет — const FCreateSandboxArgs Args = CreateSandbox->GetArgs();
53 Если (InViewModel->CreateNewSandbox(Args))
55   Вызывает ShowCreatedSandbox(Args.Name)
```

<a id="sym-159311"></a>

## UE::SandboxedEditing::SCreateNewSandbox::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 59 · function

```
void UE::SandboxedEditing::SCreateNewSandbox::Construct(const FArguments & InArgs,const TSharedRef<FSandboxSystemModel> & InModel)
```

AST · строки 59–97

```
61 Записывает в ParentWindow значение InArgs._ParentWindow
62 Записывает в Model значение InModel
64 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.) [ SAssignNew(NameTextCtrl, SEditableTextBox) .HintText(LOCTEXT("Name.Hint", "Name")) .OnTextChanged(this, &SCreateNewSandbox::OnNameChanged) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.) [ CreateDescriptionInput() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.0f,0.0f,0.0f,5.0f) [ CreateButtonArea() ] ] ]
```

<a id="sym-159312"></a>

## UE::SandboxedEditing::SCreateNewSandbox::CreateDescriptionInput

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 99 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateNewSandbox::CreateDescriptionInput()
```

AST · строки 99–119

```
101 Возвращает SNew(SExpandableArea) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("Description.Label", "Description")) ] .BodyContent() [ SNew(SBox) .MinDesiredHeight(120) .WidthOverride(320) [ SAssignNew(DescriptionTextCtrl, SMultiLineEditableTextBox) .SelectAllTextWhenFocused(true) .AutoWrapText(true) .HintText(LOCTEXT("Description.Hint", "Optional description")) ] ]
```

<a id="sym-159313"></a>

## UE::SandboxedEditing::SCreateNewSandbox::CreateButtonArea

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 121 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateNewSandbox::CreateButtonArea()
```

AST · строки 121–141

```
123 Возвращает SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SPositiveActionButton) .IsEnabled(this, &SCreateNewSandbox::IsCreateButtonEnabled) .Text(LOCTEXT("ButtonCreate", "Create")) .ToolTipText(this, &SCreateNewSandbox::GetCreateButtonToolTipText) .OnClicked(this, &SCreateNewSandbox::OnCreateClicked) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SActionButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SCreateNewSandbox::OnCancelClicked) ]
```

<a id="sym-159314"></a>

## UE::SandboxedEditing::SCreateNewSandbox::OnKeyDown

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 143 · function

```
FReply UE::SandboxedEditing::SCreateNewSandbox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 143–152

```
146 Если (InKeyEvent.GetKey() == EKeys::Escape)
148   Возвращает OnCancelClicked()
151 Возвращает FReply::Unhandled()
```

<a id="sym-159315"></a>

## UE::SandboxedEditing::SCreateNewSandbox::GetArgs

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 154 · function

```
FCreateSandboxArgs UE::SandboxedEditing::SCreateNewSandbox::GetArgs() const
```

AST · строки 154–160

```
156 Объявляет — FCreateSandboxArgs Args;
157 Записывает в Args.Name значение NameTextCtrl->GetText().ToString()
158 Записывает в Args.Description значение DescriptionTextCtrl->GetText().ToString()
159 Возвращает Args
```

<a id="sym-159316"></a>

## UE::SandboxedEditing::SCreateNewSandbox::OnCreateClicked

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 162 · function

```
FReply UE::SandboxedEditing::SCreateNewSandbox::OnCreateClicked()
```

AST · строки 162–172

```
164 Записывает в bDialogConfirmed значение true
165 Объявляет — auto ParentWindowPin = ParentWindow.Pin();
166 Если (ParentWindowPin.IsValid())
168   Вызывает ParentWindowPin->RequestDestroyWindow()
171 Возвращает FReply::Handled()
```

<a id="sym-159317"></a>

## UE::SandboxedEditing::SCreateNewSandbox::IsCreateButtonEnabled

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 174 · function

```
bool UE::SandboxedEditing::SCreateNewSandbox::IsCreateButtonEnabled() const
```

AST · строки 174–177

```
176 Возвращает Model->CanCreateNewSandbox(NameTextCtrl->GetText().ToString())
```

<a id="sym-159318"></a>

## UE::SandboxedEditing::SCreateNewSandbox::GetCreateButtonToolTipText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 179 · function

```
FText UE::SandboxedEditing::SCreateNewSandbox::GetCreateButtonToolTipText() const
```

AST · строки 179–186

```
181 Объявляет — FText Reason;
182 Объявляет — const bool bCanCreateSandbox = Model->CanCreateNewSandbox(NameTextCtrl->GetText().ToString(), &Reason);
183 Возвращает bCanCreateSandbox ? LOCTEXT("CanCreateToolTip", "Create sandbox") : Reason
```

<a id="sym-159319"></a>

## UE::SandboxedEditing::SCreateNewSandbox::OnNameChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 188 · function

```
void UE::SandboxedEditing::SCreateNewSandbox::OnNameChanged(const FText & InNewName)
```

AST · строки 188–201

```
190 Объявляет — FText Reason;
191 Объявляет — const bool bCanCreateSandbox = Model->CanCreateNewSandbox(InNewName.ToString(), &Reason);
193 Если (bCanCreateSandbox)
195   Вызывает NameTextCtrl->SetError(FText::GetEmpty())
197 Иначе
199   Вызывает NameTextCtrl->SetError(Reason)
```

<a id="sym-159320"></a>

## UE::SandboxedEditing::SCreateNewSandbox::OnCancelClicked

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.cpp, строка 203 · function

```
FReply UE::SandboxedEditing::SCreateNewSandbox::OnCancelClicked()
```

AST · строки 203–213

```
205 Записывает в bDialogConfirmed значение false
206 Объявляет — auto ParentWindowPin = ParentWindow.Pin();
207 Если (ParentWindowPin.IsValid())
209   Вызывает ParentWindowPin->RequestDestroyWindow()
212 Возвращает FReply::Handled()
```

<a id="sym-159321"></a>

## UE::SandboxedEditing::ShowNewSandboxModal

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 18 · prototype

```
void UE::SandboxedEditing::ShowNewSandboxModal(TSharedPtr<FSandboxSystemModel> InViewModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159310)

Комментарий исходника

```
Shows a modal dialogue to the user for starting a new sandbox.
```

<a id="sym-159322"></a>

## UE::SandboxedEditing::SCreateNewSandbox::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 24 · function

```
UE::SandboxedEditing::SCreateNewSandbox::SLATE_BEGIN_ARGS(SCreateNewSandbox)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-159323"></a>

## UE::SandboxedEditing::SCreateNewSandbox::SLATE_ARGUMENT

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 26 · prototype

```
UE::SandboxedEditing::SCreateNewSandbox::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The parent window this widget is hosted in.
```

<a id="sym-159324"></a>

## UE::SandboxedEditing::SCreateNewSandbox::OnKeyDown

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 31 · prototype

```
FReply UE::SandboxedEditing::SCreateNewSandbox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0160.md#sym-159314)

<a id="sym-159325"></a>

## UE::SandboxedEditing::SCreateNewSandbox::IsDialogConfirmed

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 34 · function

```
bool UE::SandboxedEditing::SCreateNewSandbox::IsDialogConfirmed() const
```

AST · строки 34–34

```
34 Возвращает bDialogConfirmed
```

<a id="sym-159326"></a>

## UE::SandboxedEditing::SCreateNewSandbox::GetArgs

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 37 · prototype

```
FCreateSandboxArgs UE::SandboxedEditing::SCreateNewSandbox::GetArgs() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159315)

Комментарий исходника

```
Get the new sandbox command from the dialog result.
```

<a id="sym-159327"></a>

## UE::SandboxedEditing::SCreateNewSandbox::CreateDescriptionInput

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateNewSandbox::CreateDescriptionInput()
```

[Разбор связанной реализации](symbols-0160.md#sym-159312)

<a id="sym-159328"></a>

## UE::SandboxedEditing::SCreateNewSandbox::CreateButtonArea

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SCreateNewSandbox::CreateButtonArea()
```

[Разбор связанной реализации](symbols-0160.md#sym-159313)

<a id="sym-159329"></a>

## UE::SandboxedEditing::SCreateNewSandbox::OnCreateClicked

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 57 · prototype

```
FReply UE::SandboxedEditing::SCreateNewSandbox::OnCreateClicked()
```

[Разбор связанной реализации](symbols-0160.md#sym-159316)

Комментарий исходника

```
Called when the settings of the dialog are to be accepted
```

<a id="sym-159330"></a>

## UE::SandboxedEditing::SCreateNewSandbox::IsCreateButtonEnabled

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 59 · prototype

```
bool UE::SandboxedEditing::SCreateNewSandbox::IsCreateButtonEnabled() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159317)

Комментарий исходника

```
Called to check if create button is enabled or not.
```

<a id="sym-159331"></a>

## UE::SandboxedEditing::SCreateNewSandbox::GetCreateButtonToolTipText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 61 · prototype

```
FText UE::SandboxedEditing::SCreateNewSandbox::GetCreateButtonToolTipText() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159318)

Комментарий исходника

```
@return Tooltip text to show on create button
```

<a id="sym-159332"></a>

## UE::SandboxedEditing::SCreateNewSandbox::OnNameChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 64 · prototype

```
void UE::SandboxedEditing::SCreateNewSandbox::OnNameChanged(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159319)

Комментарий исходника

```
Updates the error state when the name changes.
```

<a id="sym-159333"></a>

## UE::SandboxedEditing::SCreateNewSandbox::OnCancelClicked

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SCreateNewSandbox.h, строка 67 · prototype

```
FReply UE::SandboxedEditing::SCreateNewSandbox::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0160.md#sym-159320)

Комментарий исходника

```
Called when the sandbox creation is abandoned.
```

<a id="sym-159334"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::Construct

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 22 · function

```
void UE::SandboxedEditing::SSandboxStatusBarWidget::Construct(const FArguments & InArgs,const TSharedRef<FSandboxSystemModel> & InViewModel,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 22–52

```
27 Записывает в ViewModel значение InViewModel
28 Записывает в CommandList значение InCommandList
30 Операция — ChildSlot [ SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 10, 0) [ SNew(STextBlock) .Text(this, &SSandboxStatusBarWidget::GetTitleText) .ToolTipText(LOCTEXT("AssetManagementStatusBarToolTip", "Tools for altering the state of assets.")) ] ] .OnGetMenuContent(FOnGetContent::CreateRaw(this, &SSandboxStatusBarWidget::CreateStatusBarMenu)) ]
```

<a id="sym-159335"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::GetTitleText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 54 · function

```
FText UE::SandboxedEditing::SSandboxStatusBarWidget::GetTitleText() const
```

AST · строки 54–64

```
56 Объявляет — const FString SandboxName = ViewModel->GetActiveSandboxName();
57 Если (!SandboxName.IsEmpty())
59   Объявляет — FTextBuilder TextBuilder;
60   Вызывает TextBuilder.AppendLineFormat(LOCTEXT("LoadedSandbox", "{0} (Sandbox)"), FText::FromString(*SandboxName))
61   Возвращает TextBuilder.ToText()
63 Возвращает LOCTEXT("StatusBarName", "Sandbox")
```

<a id="sym-159336"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::CreateStatusBarMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 66 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::SSandboxStatusBarWidget::CreateStatusBarMenu()
```

AST · строки 66–102

```
68 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("StatusBar.ToolBar.SandboxedEditing", NAME_None, EMultiBoxType::Menu, false);
71 Объявляет — FToolMenuSection& Section = Menu->AddSection("SandboxedEditingSection", LOCTEXT("SandboxedEditing.Sandbox", "Sandbox"));
73 Объявляет — const TAttribute<FText> LeaveToolTipOverride = TAttribute<FText>::CreateLambda([Model = ViewModel] { FText Reason; return Model->IsAllowedToLeaveSandbox(&Reason) ? FStatusBarCommands::Get().LeaveSandbox->GetDescription() : Reason; });
78 Объявляет — const TAttribute<FText> OpenNewSandboxToolTipOverride = TAttribute<FText>::CreateLambda([Model = ViewModel] { if (!Model->CanCreateNewSandbox()) { if (GEditor && GEditor->IsPlaySessionInProgress()) { return LOCTEXT("SandboxEditing.CannotCreateSandboxDuringPlay", "Cannot create a new sandbox while a play session is active."); } return LOCTEXT("SandboxEditing.CannotCreateSandbox", "Cannot create a new sandbox because some another tool is using the sandbox and has locked access."); } return LOCTEXT("SandboxEditing.CreateNewSandbox", "Create a new sandbox with dialog."); });
93 Вызывает Section.AddMenuEntry(FStatusBarCommands::Get().OpenCreateNewSandboxDialog, {}, OpenNewSandboxToolTipOverride)
94 Вызывает Section.AddMenuEntry(FStatusBarCommands::Get().LeaveSandbox, {}, LeaveToolTipOverride)
95 Вызывает Section.AddMenuEntry(FStatusBarCommands::Get().PersistAll)
96 Вызывает Section.AddMenuEntry(FStatusBarCommands::Get().DiscardAll)
98 Вызывает BuildSandboxesMenu(Menu)
101 Возвращает UToolMenus::Get()->GenerateWidget("StatusBar.ToolBar.SandboxedEditing", FToolMenuContext(CommandList))
```

<a id="sym-159337"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::CreateStatusBarMenu::__anon4bcbf7550102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 74 · function

```
UE::SandboxedEditing::SSandboxStatusBarWidget::CreateStatusBarMenu::__anon4bcbf7550102
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [Model = ViewModel]
75 Объявляет — FText Reason;
76 Возвращает Model->IsAllowedToLeaveSandbox(&Reason) ? FStatusBarCommands::Get().LeaveSandbox->GetDescription() : Reason
```

<a id="sym-159338"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::CreateStatusBarMenu::__anon4bcbf7550202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 79 · function

```
UE::SandboxedEditing::SSandboxStatusBarWidget::CreateStatusBarMenu::__anon4bcbf7550202
```

Лямбда AST · строки 79–91

```
78 Захват лямбды — [Model = ViewModel]
80 Если (!Model->CanCreateNewSandbox())
82   Если (GEditor && GEditor->IsPlaySessionInProgress())
84     Возвращает LOCTEXT("SandboxEditing.CannotCreateSandboxDuringPlay", "Cannot create a new sandbox while a play session is active.")
87   Возвращает LOCTEXT("SandboxEditing.CannotCreateSandbox", "Cannot create a new sandbox because some another tool is using the sandbox and has locked access.")
90 Возвращает LOCTEXT("SandboxEditing.CreateNewSandbox", "Create a new sandbox with dialog.")
```

<a id="sym-159339"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 104 · function

```
void UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu(UToolMenu * InMenuBuilder)
```

AST · строки 104–147

```
106 Объявляет — FToolMenuSection& Section = InMenuBuilder->AddSection("Load Sandboxes", LOCTEXT("LoadSandboxes", "Load Sandbox"));
107 Вызывает Section.AddDynamicEntry("Existing Sandboxes", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { TArray<FSandboxInfo> Sandboxes = ViewModel->GetKnownSandboxes(); // Display them in alphabetical order Sandboxes.Sort(); TArray<FString> DuplicateNameDetection; for (const FSandboxInfo& Sandbox : Sandboxes) { // Tool menus want unique names. It could happen that the user goes into the file system and manually edits the name entry in the JSON. const FName MenuName( FString::Printf(TEXT("%s_%s"),* Sandbox.Name, *FGuid::NewDeterministicGuid(Sandbox.SandboxRoot).ToString()) ); const FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( MenuName, FText::FromString(Sandbox.Name), FText::FromString(Sandbox.Description), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Sandbox] { if (ViewModel->LoadSandbox(Sandbox.SandboxRoot)) { ShowLoadedSandbox(Sandbox.Name); } else { ShowFailedToLoadSandbox(Sandbox.Name); } }), FCanExecuteAction::CreateLambda([this, Path = Sandbox.SandboxRoot]{ return ViewModel->CanLoadSandbox(Path); }), FIsActionChecked::CreateLambda([this, Path = Sandbox.SandboxRoot]{ return ViewModel->IsActiveSandbox(Path); }) ), EUserInterfaceActionType::RadioButton ); InSection.AddEntry(Entry); } }))
```

<a id="sym-159340"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu::__anon4bcbf7550302

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 109 · function

```
UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu::__anon4bcbf7550302(FToolMenuSection& InSection)
```

Лямбда AST · строки 109–146

```
108 Захват лямбды — [this]
110 Объявляет — TArray<FSandboxInfo> Sandboxes = ViewModel->GetKnownSandboxes();
112 Вызывает Sandboxes.Sort()
114 Объявляет — TArray<FString> DuplicateNameDetection;
115 Перебор — for (const FSandboxInfo& Sandbox : Sandboxes)
118   Объявляет — const FName MenuName( FString::Printf(TEXT("%s_%s"),* Sandbox.Name, *FGuid::NewDeterministicGuid(Sandbox.SandboxRoot).ToString()) );
122   Объявляет — const FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( MenuName, FText::FromString(Sandbox.Name), FText::FromString(Sandbox.Description), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Sandbox] { if (ViewModel->LoadSandbox(Sandbox.SandboxRoot)) { ShowLoadedSandbox(Sandbox.Name); } else { ShowFailedToLoadSandbox(Sandbox.Name); } }), FCanExecuteAction::CreateLambda([this, Path = Sandbox.SandboxRoot]{ return ViewModel->CanLoadSandbox(Path); }), FIsActionChecked::CreateLambda([this, Path = Sandbox.SandboxRoot]{ return ViewModel->IsActiveSandbox(Path); }) ), EUserInterfaceActionType::RadioButton );
144   Вызывает InSection.AddEntry(Entry)
```

<a id="sym-159341"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu::__anon4bcbf7550302::__anon4bcbf7550402

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 129 · function

```
UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu::__anon4bcbf7550302::__anon4bcbf7550402
```

Лямбда AST · строки 129–138

```
128 Захват лямбды — [this, Sandbox]
130 Если (ViewModel->LoadSandbox(Sandbox.SandboxRoot))
132   Вызывает ShowLoadedSandbox(Sandbox.Name)
134 Иначе
136   Вызывает ShowFailedToLoadSandbox(Sandbox.Name)
```

<a id="sym-159342"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu::__anon4bcbf7550302::__anon4bcbf7550502

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 139 · function

```
UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu::__anon4bcbf7550302::__anon4bcbf7550502
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this, Path = Sandbox.SandboxRoot]
139 Возвращает ViewModel->CanLoadSandbox(Path)
```

<a id="sym-159343"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu::__anon4bcbf7550302::__anon4bcbf7550602

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.cpp, строка 140 · function

```
UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu::__anon4bcbf7550302::__anon4bcbf7550602
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [this, Path = Sandbox.SandboxRoot]
140 Возвращает ViewModel->IsActiveSandbox(Path)
```

<a id="sym-159344"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::SLATE_BEGIN_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.h, строка 18 · function

```
UE::SandboxedEditing::SSandboxStatusBarWidget::SLATE_BEGIN_ARGS(SSandboxStatusBarWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-159345"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::SLATE_END_ARGS

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.h, строка 19 · prototype

```
UE::SandboxedEditing::SSandboxStatusBarWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-159346"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::GetTitleText

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.h, строка 31 · prototype

```
FText UE::SandboxedEditing::SSandboxStatusBarWidget::GetTitleText() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159335)

Комментарий исходника

```
@return Text to display in the combo button content
```

<a id="sym-159347"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::CreateStatusBarMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::SSandboxStatusBarWidget::CreateStatusBarMenu()
```

[Разбор связанной реализации](symbols-0160.md#sym-159336)

Комментарий исходника

```
@return Content to show when combo button is opened
```

<a id="sym-159348"></a>

## UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Features/StatusBar/Widgets/SSandboxStatusBarWidget.h, строка 36 · prototype

```
void UE::SandboxedEditing::SSandboxStatusBarWidget::BuildSandboxesMenu(UToolMenu * InMenuBuilder)
```

[Разбор связанной реализации](symbols-0160.md#sym-159339)

Комментарий исходника

```
Fills the submenu showing the available sandboxes.
```

<a id="sym-159349"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSandboxCleanup,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-159350"></a>

## UE::SandboxedEditing::FShutdownCleanupHandler::FShutdownCleanupHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.cpp, строка 17 · function

```
UE::SandboxedEditing::FShutdownCleanupHandler::FShutdownCleanupHandler(const TSharedRef<FSandboxSystemModel> & InModel)
```

AST · строки 17–22

```
18 Инициализирует — : SandboxModel(InModel)
21 Записывает в ShutdownHandle значение FCoreDelegates::OnEnginePreExit.AddRaw(this, &FShutdownCleanupHandler::OnEnginePreExit)
```

<a id="sym-159351"></a>

## UE::SandboxedEditing::FShutdownCleanupHandler::~FShutdownCleanupHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.cpp, строка 24 · function

```
UE::SandboxedEditing::FShutdownCleanupHandler::~FShutdownCleanupHandler()
```

AST · строки 24–30

```
26 Если (ShutdownHandle.IsValid())
28   Вызывает FCoreDelegates::OnEnginePreExit.Remove(ShutdownHandle)
```

<a id="sym-159352"></a>

## UE::SandboxedEditing::FShutdownCleanupHandler::OnEnginePreExit

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.cpp, строка 32 · function

```
void UE::SandboxedEditing::FShutdownCleanupHandler::OnEnginePreExit()
```

AST · строки 32–77

```
34 Объявляет — const USandboxedEditingSettings* Settings = USandboxedEditingSettings::Get();
37 Если (!Settings || !Settings->bDeleteEmptySandboxesOnExit)
39   Завершает вызов без значения
42 Вызывает UE_LOGF(LogSandboxCleanup, Log, "Starting empty sandbox cleanup on shutdown")
45 Если (SandboxModel->HasActiveSandbox())
47   Объявляет — FString ActiveSandboxPath = SandboxModel->GetActiveSandboxPath();
48   Вызывает UE_LOGF(LogSandboxCleanup, Verbose, "Leaving active sandbox to check for cleanup: %ls", *ActiveSandboxPath)
49   Вызывает SandboxModel->LeaveSandbox()
53 Объявляет — TArray<FSandboxInfo> AllSandboxes = SandboxModel->GetKnownSandboxes();
54 Объявляет — int32 DeletedCount = 0;
56 Перебор — for (const FSandboxInfo& Info : AllSandboxes)
59   Если (!HasFileChanges(Info.SandboxRoot))
61     Вызывает UE_LOGF(LogSandboxCleanup, Log, "Deleting empty sandbox: %ls (Path: %ls)", *Info.Name, *Info.SandboxRoot)
64     Вызывает SandboxModel->DeleteSandbox(Info.SandboxRoot)
65     Операция — DeletedCount++
69 Если (DeletedCount > 0)
71   Вызывает UE_LOGF(LogSandboxCleanup, Log, "Cleanup complete: Deleted %d empty sandbox(es)", DeletedCount)
73 Иначе
75   Вызывает UE_LOGF(LogSandboxCleanup, Log, "Cleanup complete: No empty sandboxes found")
```

<a id="sym-159353"></a>

## UE::SandboxedEditing::FShutdownCleanupHandler::HasFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.cpp, строка 79 · function

```
bool UE::SandboxedEditing::FShutdownCleanupHandler::HasFileChanges(const FString & SandboxRoot)
```

AST · строки 79–86

```
82 Объявляет — FileSandboxCore::FGatheredFileChanges Changes = SandboxModel->GatherFileChanges(SandboxRoot);
85 Возвращает Changes.HasChanges()
```

<a id="sym-159354"></a>

## UE::SandboxedEditing::FShutdownCleanupHandler::FShutdownCleanupHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.h, строка 23 · prototype

```
UE::SandboxedEditing::FShutdownCleanupHandler::FShutdownCleanupHandler(const TSharedRef<FSandboxSystemModel> & InModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159350)

Комментарий исходника

```
Constructor - registers for engine shutdown event
@param InModel The sandbox system model to use for operations
```

<a id="sym-159355"></a>

## UE::SandboxedEditing::FShutdownCleanupHandler::~FShutdownCleanupHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.h, строка 26 · prototype

```
UE::SandboxedEditing::FShutdownCleanupHandler::~FShutdownCleanupHandler()
```

[Разбор связанной реализации](symbols-0160.md#sym-159351)

Комментарий исходника

```
Destructor - unregisters delegates
```

<a id="sym-159356"></a>

## UE::SandboxedEditing::FShutdownCleanupHandler::OnEnginePreExit

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.h, строка 30 · prototype

```
void UE::SandboxedEditing::FShutdownCleanupHandler::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0160.md#sym-159352)

Комментарий исходника

```
Called when engine is about to shut down
```

<a id="sym-159357"></a>

## UE::SandboxedEditing::FShutdownCleanupHandler::HasFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Cleanup/ShutdownCleanupHandler.h, строка 37 · prototype

```
bool UE::SandboxedEditing::FShutdownCleanupHandler::HasFileChanges(const FString & SandboxRoot)
```

[Разбор связанной реализации](symbols-0160.md#sym-159353)

Комментарий исходника

```
Checks if a sandbox has any file changes
@param SandboxRoot The root directory of the sandbox
@return True if the sandbox has created/modified/deleted files
```

<a id="sym-159358"></a>

## UE::SandboxedEditing::FSandboxedEditingEntryPoint::SummonProviderUI

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingEntryPoint.cpp, строка 14 · function

```
void UE::SandboxedEditing::FSandboxedEditingEntryPoint::SummonProviderUI()
```

Передаёт управление OnRequestSummonUIDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает OnRequestSummonUIDelegate.Broadcast()
```

<a id="sym-159359"></a>

## UE::SandboxedEditing::FSandboxedEditingEntryPoint::GetEntryPointLabel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingEntryPoint.cpp, строка 19 · function

```
FText UE::SandboxedEditing::FSandboxedEditingEntryPoint::GetEntryPointLabel() const
```

Возвращает результат LOCTEXT с аргументами "EntryPoint", "Sandboxed Editing". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("EntryPoint", "Sandboxed Editing")
```

<a id="sym-159360"></a>

## UE::SandboxedEditing::FSandboxedEditingEntryPoint::OwnsSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingEntryPoint.cpp, строка 24 · function

```
bool UE::SandboxedEditing::FSandboxedEditingEntryPoint::OwnsSandbox(const FileSandboxCore::ISandboxInstance & InSandbox) const
```

AST · строки 24–27

```
26 Возвращает CanBeShownBySandboxedEditing(InSandbox.GetInitialMetaData())
```

<a id="sym-159361"></a>

## UE::SandboxedEditing::FSandboxedEditingEntryPoint::SummonProviderUI

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingEntryPoint.h, строка 18 · prototype

```
void UE::SandboxedEditing::FSandboxedEditingEntryPoint::SummonProviderUI()
```

[Разбор связанной реализации](symbols-0160.md#sym-159358)

Комментарий исходника

```
~ Begin ISandboxEntryPoint Interface
```

<a id="sym-159362"></a>

## UE::SandboxedEditing::FSandboxedEditingEntryPoint::GetEntryPointLabel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingEntryPoint.h, строка 19 · prototype

```
FText UE::SandboxedEditing::FSandboxedEditingEntryPoint::GetEntryPointLabel() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159359)

<a id="sym-159363"></a>

## UE::SandboxedEditing::FSandboxedEditingEntryPoint::OwnsSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingEntryPoint.h, строка 20 · prototype

```
bool UE::SandboxedEditing::FSandboxedEditingEntryPoint::OwnsSandbox(const FileSandboxCore::ISandboxInstance & InSandbox) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159360)

<a id="sym-159364"></a>

## UE::SandboxedEditing::FSandboxedEditingEntryPoint::OnRequestSummonUI

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingEntryPoint.h, строка 24 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxedEditingEntryPoint::OnRequestSummonUI()
```

Границы Ctags · строки 24–24

```
24 Возвращает OnRequestSummonUIDelegate
```

<a id="sym-159365"></a>

## UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::FSandboxedEditingSandboxIntegration

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingSandboxIntegration.cpp, строка 12 · function

```
UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::FSandboxedEditingSandboxIntegration()
```

AST · строки 12–19

```
13 Инициализирует — : EntryPoint(MakeShared<FSandboxedEditingEntryPoint>()) , ExternalSandboxViewModel(FileSandboxUI::MakeExternalSandboxActiveViewModel(EntryPoint))
16 Объявляет — using namespace UE::FileSandboxUI;
17 Объявляет — ISandboxEntryPointRegistry& Registry = IFileSandboxUIModule::Get().GetEntryPointRegistry();
18 Вызывает Registry.RegisterEntryPoint(EntryPoint)
```

<a id="sym-159366"></a>

## UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::~FSandboxedEditingSandboxIntegration

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingSandboxIntegration.cpp, строка 21 · function

```
UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::~FSandboxedEditingSandboxIntegration()
```

AST · строки 21–29

```
23 Объявляет — using namespace UE::FileSandboxUI;
24 Если (IFileSandboxUIModule::IsAvailable())
26   Объявляет — ISandboxEntryPointRegistry& Registry = IFileSandboxUIModule::Get().GetEntryPointRegistry();
27   Вызывает Registry.UnregisterEntryPoint(EntryPoint)
```

<a id="sym-159367"></a>

## UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::FSandboxedEditingSandboxIntegration

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingSandboxIntegration.h, строка 19 · prototype

```
UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::FSandboxedEditingSandboxIntegration()
```

[Разбор связанной реализации](symbols-0160.md#sym-159365)

<a id="sym-159368"></a>

## UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::~FSandboxedEditingSandboxIntegration

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingSandboxIntegration.h, строка 20 · prototype

```
UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::~FSandboxedEditingSandboxIntegration()
```

[Разбор связанной реализации](symbols-0160.md#sym-159366)

<a id="sym-159369"></a>

## UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::GetEntryPoint

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingSandboxIntegration.h, строка 22 · function

```
const TSharedRef<FSandboxedEditingEntryPoint> & UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::GetEntryPoint() const
```

Границы Ctags · строки 22–22

```
22 Возвращает EntryPoint
```

<a id="sym-159370"></a>

## UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::GetExternalSandboxViewModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/EntryPoint/SandboxedEditingSandboxIntegration.h, строка 23 · function

```
const TSharedRef<FileSandboxUI::IExternalSandboxActiveViewModel> & UE::SandboxedEditing::FSandboxedEditingSandboxIntegration::GetExternalSandboxViewModel() const
```

Границы Ctags · строки 23–23

```
23 Возвращает ExternalSandboxViewModel
```

<a id="sym-159371"></a>

## UE::SandboxedEditing::FSandboxInfo::FSandboxInfo

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxInfo.h, строка 29 · prototype

```
UE::SandboxedEditing::FSandboxInfo::FSandboxInfo()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-159372"></a>

## UE::SandboxedEditing::FSandboxInfo::FSandboxInfo

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxInfo.h, строка 30 · function

```
UE::SandboxedEditing::FSandboxInfo::FSandboxInfo(FString InName,FString InDescription,FString InDirectoryPath,const FDateTime & InLastModified,FFileSandboxCore_EngineVersionInfo InEngineVersion)
```

AST · строки 30–39

```
34 Инициализирует — : Name(MoveTemp(InName)) , Description(MoveTemp(InDescription)) , SandboxRoot(MoveTemp(InDirectoryPath)) , LastModified(InLastModified) , EngineVersion(MoveTemp(InEngineVersion))
39 Пустое тело функции.
```

<a id="sym-159373"></a>

## UE::SandboxedEditing::operator <

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxInfo.h, строка 41 · function

```
bool UE::SandboxedEditing::operator <(const FSandboxInfo & Left,const FSandboxInfo & Right)
```

Результат определяет оператор < для левого операнда Left.Name и правого операнда Right.Name.

AST · строки 41–44

```
43 Возвращает Left.Name < Right.Name
```

<a id="sym-159374"></a>

## UE::SandboxedEditing::FSandboxSystemModel::FSandboxSystemModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 40 · function

```
UE::SandboxedEditing::FSandboxSystemModel::FSandboxSystemModel()
```

AST · строки 40–54

```
42 Объявляет — using namespace FileSandboxCore;
43 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
45 Объявляет — ISandboxManager& Manager = Module.GetSandboxManager();
46 Вызывает Manager.OnPostSandboxStartup().AddRaw(this, &FSandboxSystemModel::HandleLoadSandbox)
47 Вызывает Manager.OnPostSandboxShutdown().AddRaw(this, &FSandboxSystemModel::HandleLeaveSandbox)
49 Объявляет — ISandboxRepository& Repository = Module.GetDefaultSandboxRepository();
50 Вызывает Repository.OnSandboxesChanged().AddRaw(this, &FSandboxSystemModel::HandleSandboxesChanged)
51 Вызывает Repository.OnSandboxMetaDataChanged().AddRaw(this, &FSandboxSystemModel::HandleMetaDataChanged)
53 Вызывает USandboxedEditingSettings::OnCustomDirectoryChanged.AddRaw(this, &FSandboxSystemModel::HandleCustomDirectoryChanged)
```

<a id="sym-159375"></a>

## UE::SandboxedEditing::FSandboxSystemModel::~FSandboxSystemModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 56 · function

```
UE::SandboxedEditing::FSandboxSystemModel::~FSandboxSystemModel()
```

AST · строки 56–78

```
58 Объявляет — using namespace FileSandboxCore;
60 Если (IFileSandboxCoreModule::IsAvailable())
62   Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
64   Объявляет — ISandboxManager& Manager = Module.GetSandboxManager();
65   Вызывает Manager.OnPostSandboxStartup().RemoveAll(this)
66   Вызывает Manager.OnPostSandboxShutdown().RemoveAll(this)
67   Если (ISandboxInstance* Instance = Manager.GetActiveSandboxInstance())
69     Вызывает Instance->OnSandboxedFilesChanged().RemoveAll(this)
72   Объявляет — ISandboxRepository& Repository = Module.GetDefaultSandboxRepository();
73   Вызывает Repository.OnSandboxesChanged().RemoveAll(this)
74   Вызывает Repository.OnSandboxMetaDataChanged().RemoveAll(this)
77 Вызывает USandboxedEditingSettings::OnCustomDirectoryChanged.RemoveAll(this)
```

<a id="sym-159376"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CreateNewSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 80 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CreateNewSandbox(const FCreateSandboxArgs & InArgs)
```

AST · строки 80–107

```
82 Если (!CanCreateNewSandbox(InArgs.Name))
84   Возвращает false
87 Объявляет — using namespace FileSandboxCore;
88 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
89 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
91 Если (!SandboxManager.LeaveSandbox())
93   Возвращает false
96 Объявляет — FNewSandboxArgs Args(InArgs.Name, InArgs.Description);
97 Записывает в Args.SandboxBasePath значение SandboxModel::GetBaseSandboxDirectory()
98 Вызывает MarkOwnedBySandboxedEditing(Args.MetaData)
99 Объявляет — const bool bSuccess = SandboxManager.CreateNewSandbox(Args).HasValue();
101 Если (bSuccess)
103   Вызывает NotifyIfBypassingRepository()
106 Возвращает bSuccess
```

<a id="sym-159377"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanCreateNewSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 109 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanCreateNewSandbox() const
```

AST · строки 109–118

```
111 Если (GEditor && GEditor->IsPlaySessionInProgress())
113   Возвращает false
117 Возвращает !HasLeaveLock()
```

<a id="sym-159378"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanCreateNewSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 120 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanCreateNewSandbox(const FString & InName,FText * Reason)
```

AST · строки 120–137

```
122 Объявляет — const FString BaseDir = SandboxModel::GetBaseSandboxDirectory();
123 Объявляет — FileSandboxCore::EDirectorySuitability Suitability = FileSandboxCore::DetermineDirectorySuitability(InName, BaseDir);
125 Объявляет — const bool bIsSuitable = Suitability == FileSandboxCore::EDirectorySuitability::Suitable;
126 Если (Reason && !bIsSuitable)
128   Записывает в *Reason значение FileSandboxCore::FormatDirectorySuitabilityAsReason(Suitability, InName, BaseDir)
131 Если (HasActiveSandbox() && !IsAllowedToLeaveSandbox(Reason))
133   Возвращает false
136 Возвращает bIsSuitable
```

<a id="sym-159379"></a>

## UE::SandboxedEditing::FSandboxSystemModel::LoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 139 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::LoadSandbox(const FString & InRootDirectory)
```

AST · строки 139–178

```
141 Если (CanLoadSandbox(InRootDirectory))
143   Объявляет — using namespace FileSandboxCore;
144   Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
145   Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
147   Объявляет — FLoadSandboxResult Result = SandboxManager.LoadSandbox(FLoadSandboxByDirectoryArgs{ InRootDirectory });
148   Если (Result.HasValue())
150     Возвращает true
154   Если (Result.HasError())
156     Объявляет — const FLoadSandboxError& Error = Result.GetError();
157     Если (Error.Reason == ELoadSandboxLoadErrorReason::IncompatibleVersion)
160       Объявляет — const FString SandboxName = FPaths::GetPathLeaf(InRootDirectory);
161       Объявляет — const FFileSandboxCore_VersionInfo SandboxVersion = LoadVersionInfo(InRootDirectory);
163       Объявляет — FFileSandboxCore_EngineVersionInfo CurrentVersion;
164       Вызывает CurrentVersion.Initialize(FEngineVersion::Current())
166       Вызывает ShowIncompatibleVersionError( SandboxName, SandboxVersion.EngineVersion.ToString(), CurrentVersion.ToString() )
171       Возвращает false
177 Возвращает false
```

<a id="sym-159380"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 180 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanLoadSandbox(const FString & InRootDirectory)
```

AST · строки 180–187

```
182 Если (GEditor && GEditor->IsPlaySessionInProgress())
184   Возвращает false
186 Возвращает !IsActiveSandbox(InRootDirectory) && !HasLeaveLock()
```

<a id="sym-159381"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 189 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsActiveSandbox(const FString & InRootDirectory) const
```

AST · строки 189–196

```
191 Объявляет — using namespace FileSandboxCore;
192 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
193 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
194 Объявляет — ISandboxInstance* Instance = SandboxManager.GetActiveSandboxInstance();
195 Возвращает Instance && FPaths::IsSamePath(Instance->GetRootDirectory(), InRootDirectory)
```

<a id="sym-159382"></a>

## UE::SandboxedEditing::FSandboxSystemModel::LeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 198 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::LeaveSandbox() const
```

AST · строки 198–204

```
200 Объявляет — using namespace FileSandboxCore;
201 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
202 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
203 Вызывает SandboxManager.LeaveSandbox()
```

<a id="sym-159383"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HasLeaveLock

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 208 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::HasLeaveLock(FText * OutReason) const
```

AST · строки 208–216

```
210 Объявляет — using namespace FileSandboxCore;
211 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
212 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
214 Объявляет — ISandboxLock* Lock = SandboxManager.GetActiveLock();
215 Возвращает Lock && !Lock->CanLeaveSandbox(OutReason)
```

<a id="sym-159384"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 218 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToLeaveSandbox(FText * OutReason) const
```

AST · строки 218–244

```
220 Объявляет — using namespace FileSandboxCore;
221 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
222 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
224 Если (SandboxManager.GetActiveSandboxInstance() == nullptr)
226   Вызывает SET_REASON(LOCTEXT("LeaveReason.NoSandbox", "No sandbox is active."))
227   Возвращает false
230 Если (GEditor && GEditor->IsPlaySessionInProgress())
232   Вызывает SET_REASON(LOCTEXT("LeaveReason.PlaySessionActive", "Cannot leave sandbox while a play session is active."))
233   Возвращает false
236 Если (HasLeaveLock(OutReason))
238   Вызывает SET_REASON(LOCTEXT("LeaveReason.Locked", "The engine is locked to be sandboxed."))
239   Возвращает false
242 Объявляет — const ELeaveSandboxErrorCode LeaveReason = SandboxManager.CanLeaveSandboxWithReason();
243 Возвращает LeaveReason == ELeaveSandboxErrorCode::Success
```

<a id="sym-159385"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanLeaveSandboxWithoutFurtherActions

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 247 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanLeaveSandboxWithoutFurtherActions() const
```

AST · строки 247–257

```
249 Объявляет — using namespace FileSandboxCore;
250 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
251 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
252 Объявляет — ISandboxInstance* Instance = SandboxManager.GetActiveSandboxInstance();
254 Объявляет — const bool bHasSandboxedChanges = Instance && !Instance->HasFileChanges();
255 Объявляет — const bool bHasInMemoryChanges = GetInMemoryChanges().IsEmpty();
256 Возвращает IsAllowedToLeaveSandbox() && bHasSandboxedChanges && bHasInMemoryChanges
```

<a id="sym-159386"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetInMemoryChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 259 · function

```
TArray<UPackage * > UE::SandboxedEditing::FSandboxSystemModel::GetInMemoryChanges() const
```

Возвращает результат FileSandboxCore::GetDirtyPackages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает FileSandboxCore::GetDirtyPackages()
```

<a id="sym-159387"></a>

## UE::SandboxedEditing::FSandboxSystemModel::RevertDirtyPackages

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 264 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::RevertDirtyPackages()
```

AST · строки 264–300

```
266 Объявляет — TArray<UPackage*> DirtyPackages = FileSandboxCore::GetDirtyPackages();
267 Если (DirtyPackages.IsEmpty())
269   Возвращает true
272 Объявляет — TArray<UPackage*> PackagesToReload;
273 Объявляет — TArray<FName> PackagesToPurge;
274 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
275 Перебор — for (UPackage* Package : DirtyPackages)
277   Если (FPackageName::DoesPackageExist(Package->GetName()))
279     Вызывает PackagesToReload.Add(Package)
281   Иначе
283     Вызывает PackagesToPurge.Add(Package->GetFName())
284     Если (AssetRegistry)
286       Вызывает ForEachObjectWithPackage(Package, [AssetRegistry](UObject* Object) { if (Object->IsAsset()) { AssetRegistry->AssetDeleted(Object); } return true; })
298 Вызывает FileSandboxCore::PurgePackages(PackagesToPurge)
299 Возвращает FileSandboxCore::HotReloadPackages(PackagesToReload)
```

<a id="sym-159388"></a>

## UE::SandboxedEditing::FSandboxSystemModel::RevertDirtyPackages::__anon0b17640f0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 287 · function

```
UE::SandboxedEditing::FSandboxSystemModel::RevertDirtyPackages::__anon0b17640f0102(UObject* Object)
```

Лямбда AST · строки 287–293

```
286 Захват лямбды — [AssetRegistry]
288 Если (Object->IsAsset())
290   Вызывает AssetRegistry->AssetDeleted(Object)
292 Возвращает true
```

<a id="sym-159389"></a>

## UE::SandboxedEditing::FSandboxSystemModel::SaveDirtyPackages

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 302 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::SaveDirtyPackages()
```

AST · строки 302–305

```
304 Возвращает HasActiveSandbox() && AssetViewUtils::SaveDirtyPackages()
```

<a id="sym-159390"></a>

## UE::SandboxedEditing::FSandboxSystemModel::DeleteSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 307 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::DeleteSandbox(const FString & InSandboxRoot) const
```

AST · строки 307–317

```
309 Если (CanDeleteSandbox(InSandboxRoot))
311   Объявляет — using namespace FileSandboxCore;
312   Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
313   Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
314   Вызывает SandboxManager.DeleteSandbox(FDeleteSandboxByDirectoryArgs{ InSandboxRoot })
315   Вызывает NotifyIfBypassingRepository()
```

<a id="sym-159391"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanDeleteSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 320 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanDeleteSandbox(const FString & InSandboxRoot,FText * OutReason) const
```

AST · строки 320–335

```
322 Если (IsActiveSandbox(InSandboxRoot))
324   Вызывает SET_REASON(LOCTEXT("Delete.ActiveSandbox", "Cannot delete active sandbox"))
325   Возвращает false
328 Если (!FileSandboxCore::IsRootSandboxDirectory(InSandboxRoot))
330   Вызывает SET_REASON(LOCTEXT("Delete.NotSandbox", "Directory does not contain any sandbox"))
331   Возвращает false
334 Возвращает true
```

<a id="sym-159392"></a>

## UE::SandboxedEditing::FSandboxSystemModel::PersistAllChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 338 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::PersistAllChanges() const
```

AST · строки 338–349

```
340 Объявляет — using namespace FileSandboxCore;
341 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
342 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
343 Объявляет — ISandboxInstance* Instance = SandboxManager.GetActiveSandboxInstance();
345 Если (CanPersistAllChanges() && ensure(Instance))
347   Вызывает Instance->PersistAll()
```

<a id="sym-159393"></a>

## UE::SandboxedEditing::FSandboxSystemModel::PersistFiles

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 351 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::PersistFiles(TConstArrayView<FString> InFiles,FileSandboxCore::IPersistFeedback * InFeedback) const
```

AST · строки 351–365

```
353 Объявляет — using namespace FileSandboxCore;
354 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
355 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
356 Если (ISandboxInstance* Instance = SandboxManager.GetActiveSandboxInstance())
358   Объявляет — const FPersistArgs Args { .Files = InFiles, .Feedback = InFeedback };
363   Вызывает Instance->PersistSandbox(Args)
```

<a id="sym-159394"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanPersistAllChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 367 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanPersistAllChanges() const
```

Возвращает результат HasActiveSandbox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает HasActiveSandbox()
```

<a id="sym-159395"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GatherActiveFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 372 · function

```
FileSandboxCore::FGatheredFileChanges UE::SandboxedEditing::FSandboxSystemModel::GatherActiveFileChanges() const
```

AST · строки 372–379

```
374 Объявляет — using namespace FileSandboxCore;
375 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
376 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
377 Объявляет — ISandboxInstance* Instance = SandboxManager.GetActiveSandboxInstance();
378 Возвращает Instance ? Instance->GatherChangedFiles() : FGatheredFileChanges{}
```

<a id="sym-159396"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GatherFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 381 · function

```
FileSandboxCore::FGatheredFileChanges UE::SandboxedEditing::FSandboxSystemModel::GatherFileChanges(const FString & InSandbox) const
```

AST · строки 381–396

```
383 Объявляет — using namespace FileSandboxCore;
384 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
385 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
387 Объявляет — FGatheredFileChanges Result;
388 Вызывает SandboxManager.EnumerateFileChanges(InSandbox, [&Result](const FSandboxedFileChangeInfo& InChange) { Result.NonSandboxPaths.Add(InChange.Path); Result.FileActions.Add(InChange.Action); Result.Timestamps.Add(InChange.Timestamp); return FileSandboxCore::EBreakBehavior::Continue; }, EFileEnumerationFlags::IncludeTimestamps)
395 Возвращает Result
```

<a id="sym-159397"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GatherFileChanges::__anon0b17640f0202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 389 · function

```
UE::SandboxedEditing::FSandboxSystemModel::GatherFileChanges::__anon0b17640f0202(const FSandboxedFileChangeInfo& InChange)
```

Лямбда AST · строки 389–394

```
388 Захват лямбды — [&Result]
390 Вызывает Result.NonSandboxPaths.Add(InChange.Path)
391 Вызывает Result.FileActions.Add(InChange.Action)
392 Вызывает Result.Timestamps.Add(InChange.Timestamp)
393 Возвращает FileSandboxCore::EBreakBehavior::Continue
```

<a id="sym-159398"></a>

## UE::SandboxedEditing::FSandboxSystemModel::EnumerateFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 398 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::EnumerateFileChanges(const FString & InSandbox,TFunctionRef<FileSandboxCore::EBreakBehavior (const FileSandboxCore::FSandboxedFileChangeInfo & InChange)> InCallback)
```

AST · строки 398–407

```
403 Объявляет — using namespace FileSandboxCore;
404 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
405 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
406 Вызывает SandboxManager.EnumerateFileChanges(InSandbox, InCallback)
```

<a id="sym-159399"></a>

## UE::SandboxedEditing::FSandboxSystemModel::RevertAllChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 409 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::RevertAllChanges() const
```

AST · строки 409–420

```
411 Объявляет — using namespace FileSandboxCore;
412 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
413 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
414 Объявляет — ISandboxInstance* Instance = SandboxManager.GetActiveSandboxInstance();
416 Если (CanRevertAllChanges() && ensure(Instance))
418   Вызывает Instance->RevertAll()
```

<a id="sym-159400"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanRevertAllChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 422 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanRevertAllChanges() const
```

Возвращает результат HasActiveSandbox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает HasActiveSandbox()
```

<a id="sym-159401"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetActiveSandboxPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 427 · function

```
FString UE::SandboxedEditing::FSandboxSystemModel::GetActiveSandboxPath() const
```

AST · строки 427–433

```
429 Объявляет — using namespace FileSandboxCore;
430 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
431 Объявляет — ISandboxInstance* SandboxInstance = Module.GetSandboxManager().GetActiveSandboxInstance();
432 Возвращает SandboxInstance ? SandboxInstance->GetRootDirectory() : FString()
```

<a id="sym-159402"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetActiveSandboxName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 435 · function

```
FString UE::SandboxedEditing::FSandboxSystemModel::GetActiveSandboxName() const
```

AST · строки 435–441

```
437 Объявляет — using namespace FileSandboxCore;
438 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
439 Объявляет — ISandboxInstance* Instance = Module.GetSandboxManager().GetActiveSandboxInstance();
440 Возвращает Instance && CanBeShownBySandboxedEditing(Instance->GetInitialMetaData()) ? Instance->GetInitialMetaData().Name : FString()
```

<a id="sym-159403"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HasActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 443 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::HasActiveSandbox() const
```

AST · строки 443–446

```
445 Возвращает !GetActiveSandboxName().IsEmpty()
```

<a id="sym-159404"></a>

## UE::SandboxedEditing::FSandboxSystemModel::ForEachSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 448 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::ForEachSandbox(TFunctionRef<void (const FSandboxInfo & InRoot)> InProcess) const
```

AST · строки 448–482

```
450 Объявляет — using namespace FileSandboxCore;
452 Если (IsUsingDefaultRepository())
455   Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
456   Объявляет — ISandboxRepository& Repository = Module.GetDefaultSandboxRepository();
457   Вызывает Repository.ForEachSandbox([&InProcess](const FString& InRootPath, const FSandboxMetaInfo& MetaInfo) { const FFileSandboxCore_SandboxMetaData& MetaData = MetaInfo.UserMetaData; if (CanBeShownBySandboxedEditing(MetaData)) { InProcess(FSandboxInfo(MetaData.Name, MetaData.Description, InRootPath, GetLastModified(InRootPath), MetaInfo.VersionInfo.EngineVersion)); } return FileSandboxCore::EBreakBehavior::Continue; })
467 Иначе
470   Объявляет — const FString CustomBaseDir = SandboxModel::GetBaseSandboxDirectory();
471   Вызывает FileSandboxCore::ForEachSandbox([&InProcess](const FString& InRootPath) { const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InRootPath); if (MetaData && CanBeShownBySandboxedEditing(*MetaData)) { const FFileSandboxCore_VersionInfo VersionInfo = LoadVersionInfo(InRootPath); InProcess(FSandboxInfo(MetaData->Name, MetaData->Description, InRootPath, GetLastModified(InRootPath), VersionInfo.EngineVersion)); } return FileSandboxCore::EBreakBehavior::Continue; }, CustomBaseDir)
```

<a id="sym-159405"></a>

## UE::SandboxedEditing::FSandboxSystemModel::ForEachSandbox::__anon0b17640f0302

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 458 · function

```
UE::SandboxedEditing::FSandboxSystemModel::ForEachSandbox::__anon0b17640f0302(const FString& InRootPath, const FSandboxMetaInfo& MetaInfo)
```

Лямбда AST · строки 458–465

```
457 Захват лямбды — [&InProcess]
459 Объявляет — const FFileSandboxCore_SandboxMetaData& MetaData = MetaInfo.UserMetaData;
460 Если (CanBeShownBySandboxedEditing(MetaData))
462   Вызывает InProcess(FSandboxInfo(MetaData.Name, MetaData.Description, InRootPath, GetLastModified(InRootPath), MetaInfo.VersionInfo.EngineVersion))
464 Возвращает FileSandboxCore::EBreakBehavior::Continue
```

<a id="sym-159406"></a>

## UE::SandboxedEditing::FSandboxSystemModel::ForEachSandbox::__anon0b17640f0402

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 472 · function

```
UE::SandboxedEditing::FSandboxSystemModel::ForEachSandbox::__anon0b17640f0402(const FString& InRootPath)
```

Лямбда AST · строки 472–480

```
471 Захват лямбды — [&InProcess]
473 Объявляет — const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InRootPath);
474 Если (MetaData && CanBeShownBySandboxedEditing(*MetaData))
476   Объявляет — const FFileSandboxCore_VersionInfo VersionInfo = LoadVersionInfo(InRootPath);
477   Вызывает InProcess(FSandboxInfo(MetaData->Name, MetaData->Description, InRootPath, GetLastModified(InRootPath), VersionInfo.EngineVersion))
479 Возвращает FileSandboxCore::EBreakBehavior::Continue
```

<a id="sym-159407"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetKnownSandboxes

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 484 · function

```
TArray<FSandboxInfo> UE::SandboxedEditing::FSandboxSystemModel::GetKnownSandboxes() const
```

AST · строки 484–489

```
486 Объявляет — TArray<FSandboxInfo> Result;
487 Вызывает ForEachSandbox([&Result](const FSandboxInfo& Info) { Result.Add(Info); })
488 Возвращает Result
```

<a id="sym-159408"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetKnownSandboxes::__anon0b17640f0502

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 487 · function

```
UE::SandboxedEditing::FSandboxSystemModel::GetKnownSandboxes::__anon0b17640f0502(const FSandboxInfo& Info)
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — [&Result]
487 Вызывает Result.Add(Info)
```

<a id="sym-159409"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetSandboxInfo

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 491 · function

```
TOptional<FSandboxInfo> UE::SandboxedEditing::FSandboxSystemModel::GetSandboxInfo(const FString & InSandboxRoot) const
```

AST · строки 491–523

```
493 Объявляет — using namespace FileSandboxCore;
495 Объявляет — TOptional<FSandboxInfo> Result;
497 Если (IsUsingDefaultRepository())
500   Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
501   Объявляет — ISandboxRepository& Repository = Module.GetDefaultSandboxRepository();
502   Вызывает Repository.ReadMetaData(InSandboxRoot, [&InSandboxRoot, &Result](const FSandboxMetaInfo& MetaInfo) { const FFileSandboxCore_SandboxMetaData& MetaData = MetaInfo.UserMetaData; if (CanBeShownBySandboxedEditing(MetaData)) { Result.Emplace(MetaData.Name, MetaData.Description, InSandboxRoot, MetaInfo.LastModified, MetaInfo.VersionInfo.EngineVersion); } })
511 Иначе
514   Объявляет — const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InSandboxRoot);
515   Если (MetaData && CanBeShownBySandboxedEditing(*MetaData))
517     Объявляет — const FFileSandboxCore_VersionInfo VersionInfo = LoadVersionInfo(InSandboxRoot);
518     Вызывает Result.Emplace(MetaData->Name, MetaData->Description, InSandboxRoot, GetLastModified(InSandboxRoot), VersionInfo.EngineVersion)
522 Возвращает Result
```

<a id="sym-159410"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetSandboxInfo::__anon0b17640f0602

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 503 · function

```
UE::SandboxedEditing::FSandboxSystemModel::GetSandboxInfo::__anon0b17640f0602(const FSandboxMetaInfo& MetaInfo)
```

Лямбда AST · строки 503–509

```
502 Захват лямбды — [&InSandboxRoot, &Result]
504 Объявляет — const FFileSandboxCore_SandboxMetaData& MetaData = MetaInfo.UserMetaData;
505 Если (CanBeShownBySandboxedEditing(MetaData))
507   Вызывает Result.Emplace(MetaData.Name, MetaData.Description, InSandboxRoot, MetaInfo.LastModified, MetaInfo.VersionInfo.EngineVersion)
```

<a id="sym-159411"></a>

## UE::SandboxedEditing::FSandboxSystemModel::SetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 525 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::SetDescription(const FString & InSandboxRoot,const FString & InDescription) const
```

AST · строки 525–556

```
527 Объявляет — using namespace FileSandboxCore;
529 Если (IsUsingDefaultRepository())
532   Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
533   Объявляет — ISandboxRepository& Repository = Module.GetDefaultSandboxRepository();
534   Вызывает Repository.ReadMetaData(InSandboxRoot, [&InSandboxRoot, &InDescription](const FSandboxMetaInfo& MetaInfo) { if (CanBeShownBySandboxedEditing(MetaInfo.UserMetaData)) { FFileSandboxCore_SandboxMetaData MetaData = MetaInfo.UserMetaData; MetaData.Description = InDescription; SaveMetaData(MetaData, InSandboxRoot); } })
544 Иначе
547   Объявляет — const TOptional<FFileSandboxCore_SandboxMetaData> MetaData = LoadMetaData(InSandboxRoot);
548   Если (MetaData && CanBeShownBySandboxedEditing(*MetaData))
550     Объявляет — FFileSandboxCore_SandboxMetaData UpdatedMetaData = *MetaData;
551     Записывает в UpdatedMetaData.Description значение InDescription
552     Вызывает SaveMetaData(UpdatedMetaData, InSandboxRoot)
553     Вызывает NotifyIfBypassingRepository()
```

<a id="sym-159412"></a>

## UE::SandboxedEditing::FSandboxSystemModel::SetDescription::__anon0b17640f0702

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 535 · function

```
UE::SandboxedEditing::FSandboxSystemModel::SetDescription::__anon0b17640f0702(const FSandboxMetaInfo& MetaInfo)
```

Лямбда AST · строки 535–542

```
534 Захват лямбды — [&InSandboxRoot, &InDescription]
536 Если (CanBeShownBySandboxedEditing(MetaInfo.UserMetaData))
538   Объявляет — FFileSandboxCore_SandboxMetaData MetaData = MetaInfo.UserMetaData;
539   Записывает в MetaData.Description значение InDescription
540   Вызывает SaveMetaData(MetaData, InSandboxRoot)
```

<a id="sym-159413"></a>

## UE::SandboxedEditing::FSandboxSystemModel::RenameSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 558 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::RenameSandbox(const FString & InSandboxRoot,const FString & InNewName) const
```

AST · строки 558–570

```
560 Объявляет — const FString OldSandboxName = FPaths::GetBaseFilename(InSandboxRoot);
561 Объявляет — const FString BaseDirectory = FPaths::GetPath(InSandboxRoot);
562 Объявляет — const bool bSuccess = FileSandboxCore::RenameSandboxWithDirectory(InNewName, OldSandboxName, BaseDirectory);
564 Если (bSuccess)
566   Вызывает NotifyIfBypassingRepository()
569 Возвращает bSuccess
```

<a id="sym-159414"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanRenameSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 573 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanRenameSandbox(const FString & InSandboxRoot,const FString & InNewName,FText * OutError) const
```

AST · строки 573–604

```
575 Объявляет — using namespace FileSandboxCore;
576 Объявляет — const FString OldSandboxName = FPaths::GetBaseFilename(InSandboxRoot);
577 Объявляет — const FString BaseDirectory = FPaths::GetPath(InSandboxRoot);
579 Выбор ветви — switch (CanRenameSandboxWithDirectory(InNewName, OldSandboxName, BaseDirectory))
581   Ветка ESandboxRenameSuitability::Allowed
581     Возвращает true
583   Ветка ESandboxRenameSuitability::SandboxDoesNotExist
584     Вызывает ensure(false)
585     Вызывает SET_ERROR(LOCTEXT("SandboxDoesNotExist", "Sandbox does not exist anymore."))
586     Выходит из ближайшего цикла или switch — break;
587   Ветка ESandboxRenameSuitability::ActiveSandbox
588     Вызывает SET_ERROR(LOCTEXT("ActiveSandbox.SpecifiedName", "You cannot rename the active sandbox."))
589     Выходит из ближайшего цикла или switch — break;
590   Ветка ESandboxRenameSuitability::NameIsSame
591     Вызывает SET_ERROR(LOCTEXT("ActiveSandbox.NameIsSame", "The new name must be different from the current name."))
592     Выходит из ближайшего цикла или switch — break;
593   Ветка ESandboxRenameSuitability::InvalidDirectory
594     Вызывает SET_ERROR(LOCTEXT("InvalidDirectory", "The name contains characters that aren’t allowed in directory names."))
595     Выходит из ближайшего цикла или switch — break;
596   Ветка ESandboxRenameSuitability::EmptyName
597     Вызывает SET_ERROR(LOCTEXT("EmptyName", "Name cannot be empty."))
598     Выходит из ближайшего цикла или switch — break;
599   Ветка default
600     Вызывает checkNoEntry()
603 Возвращает false
```

<a id="sym-159415"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToRenameSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 608 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToRenameSandbox(const FString & InSandboxRoot,FText * OutError) const
```

AST с фрагментами · строки 608–616

```
610 Объявляет — const bool bCanRename = FileSandboxCore::IsAllowedToRenameSandbox(InSandboxRoot);
611 Если (!bCanRename)
613   Вызывает SET_ERROR(LOCTEXT("ActiveSandbox.UnspecifiedName", "Active sandbox cannot be renamed."))
615 Возвращает bCanRename
```

<a id="sym-159416"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 619 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleLoadSandbox(FileSandboxCore::ISandboxInstance & InInstance)
```

AST · строки 619–623

```
621 Вызывает OnLoadSandboxDelegate.Broadcast()
622 Вызывает InInstance.OnSandboxedFilesChanged().AddRaw(this, &FSandboxSystemModel::HandleActiveSandboxFilesChanged)
```

<a id="sym-159417"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 625 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleLeaveSandbox()
```

Передаёт управление OnLeaveSandboxDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 625–628

```
627 Вызывает OnLeaveSandboxDelegate.Broadcast()
```

<a id="sym-159418"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleActiveSandboxFilesChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 630 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleActiveSandboxFilesChanged()
```

Передаёт управление OnSandboxFilesChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 630–633

```
632 Вызывает OnSandboxFilesChangedDelegate.Broadcast()
```

<a id="sym-159419"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsUsingDefaultRepository

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 635 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsUsingDefaultRepository() const
```

AST · строки 635–640

```
637 Объявляет — const FString CustomBaseDir = SandboxModel::GetBaseSandboxDirectory();
638 Объявляет — const FString DefaultBaseDir = FileSandboxCore::GetBaseSandboxDirectory();
639 Возвращает CustomBaseDir == DefaultBaseDir
```

<a id="sym-159420"></a>

## UE::SandboxedEditing::FSandboxSystemModel::NotifyIfBypassingRepository

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 642 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::NotifyIfBypassingRepository() const
```

AST · строки 642–648

```
644 Если (!IsUsingDefaultRepository())
646   Вызывает OnKnownSandboxesChangedDelegate.Broadcast()
```

<a id="sym-159421"></a>

## UE::SandboxedEditing::SandboxModel::GetSandboxPathFor

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 652 · function

```
TOptional<FString> UE::SandboxedEditing::SandboxModel::GetSandboxPathFor(const FString & InSandbox,const FString & InNonSandboxPath)
```

Возвращает результат FileSandboxCore::GetSandboxPathFor с аргументами InSandbox, InNonSandboxPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–655

```
654 Возвращает FileSandboxCore::GetSandboxPathFor(InSandbox, InNonSandboxPath)
```

<a id="sym-159422"></a>

## UE::SandboxedEditing::SandboxModel::GetSandboxName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 657 · function

```
TOptional<FString> UE::SandboxedEditing::SandboxModel::GetSandboxName(const FString & InSandboxDirectory)
```

Возвращает результат FileSandboxCore::GetSandboxName с аргументами InSandboxDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–660

```
659 Возвращает FileSandboxCore::GetSandboxName(InSandboxDirectory)
```

<a id="sym-159423"></a>

## UE::SandboxedEditing::SandboxModel::GetBaseSandboxDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 662 · function

```
FString UE::SandboxedEditing::SandboxModel::GetBaseSandboxDirectory()
```

AST · строки 662–686

```
666 Объявляет — const USandboxedEditingSettings* Settings = USandboxedEditingSettings::Get();
667 Если (Settings && !Settings->CustomSandboxStorageDirectory.Path.IsEmpty())
671   Объявляет — const FString CoreResult = FileSandboxCore::GetBaseSandboxDirectory();
672   Объявляет — const FString DefaultIntermediate = FPaths::ProjectIntermediateDir() / TEXT("Sandboxes");
675   Если (CoreResult != DefaultIntermediate)
677     Возвращает CoreResult
681   Возвращает Settings->CustomSandboxStorageDirectory.Path
685 Возвращает FileSandboxCore::GetBaseSandboxDirectory()
```

<a id="sym-159424"></a>

## UE::SandboxedEditing::SandboxModel::HasActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 688 · function

```
bool UE::SandboxedEditing::SandboxModel::HasActiveSandbox()
```

AST · строки 688–694

```
690 Объявляет — using namespace FileSandboxCore;
691 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
692 Объявляет — ISandboxInstance* Instance = Module.GetSandboxManager().GetActiveSandboxInstance();
693 Возвращает Instance != nullptr
```

<a id="sym-159425"></a>

## UE::SandboxedEditing::SandboxModel::RevertSpecifiedChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 696 · function

```
void UE::SandboxedEditing::SandboxModel::RevertSpecifiedChanges(TConstArrayView<FString> InFiles)
```

AST · строки 696–707

```
698 Объявляет — using namespace FileSandboxCore;
699 Объявляет — IFileSandboxCoreModule& Module = IFileSandboxCoreModule::Get();
700 Объявляет — ISandboxManager& SandboxManager = Module.GetSandboxManager();
701 Объявляет — ISandboxInstance* Instance = SandboxManager.GetActiveSandboxInstance();
703 Если (CanRevertSpecifiedChanges(InFiles) && ensure(Instance))
705   Вызывает Instance->RevertSpecified(InFiles)
```

<a id="sym-159426"></a>

## UE::SandboxedEditing::SandboxModel::CanRevertSpecifiedChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.cpp, строка 709 · function

```
bool UE::SandboxedEditing::SandboxModel::CanRevertSpecifiedChanges(TConstArrayView<FString> InFiles)
```

AST · строки 709–712

```
711 Возвращает HasActiveSandbox() && !InFiles.IsEmpty()
```

<a id="sym-159427"></a>

## UE::SandboxedEditing::FSandboxSystemModel::FSandboxSystemModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 36 · prototype

```
UE::SandboxedEditing::FSandboxSystemModel::FSandboxSystemModel()
```

[Разбор связанной реализации](symbols-0160.md#sym-159374)

<a id="sym-159428"></a>

## UE::SandboxedEditing::FSandboxSystemModel::~FSandboxSystemModel

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 37 · prototype

```
UE::SandboxedEditing::FSandboxSystemModel::~FSandboxSystemModel()
```

[Разбор связанной реализации](symbols-0160.md#sym-159375)

<a id="sym-159429"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CreateNewSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 40 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CreateNewSandbox(const FCreateSandboxArgs & InArgs)
```

[Разбор связанной реализации](symbols-0160.md#sym-159376)

Комментарий исходника

```
Creates a new sandbox with the given name.
```

<a id="sym-159430"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanCreateNewSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 42 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanCreateNewSandbox(const FString & InName,FText * Reason=nullptr)
```

[Разбор связанной реализации](symbols-0160.md#sym-159378)

Комментарий исходника

```
@return Whether it is valid to call CreateNewSandbox.
```

<a id="sym-159431"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanCreateNewSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 44 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanCreateNewSandbox() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159377)

Комментарий исходника

```
@return Whether we can create a new sandbox. This is allowed as long as there is no leave lock.
```

<a id="sym-159432"></a>

## UE::SandboxedEditing::FSandboxSystemModel::LoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 47 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::LoadSandbox(const FString & InRootDirectory)
```

[Разбор связанной реализации](symbols-0160.md#sym-159379)

Комментарий исходника

```
Loads the specified sandbox.
```

<a id="sym-159433"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 49 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanLoadSandbox(const FString & InRootDirectory)
```

[Разбор связанной реализации](symbols-0160.md#sym-159380)

Комментарий исходника

```
@return Whether the user can join this sandbox (i.e. not yet in this sandbox)
```

<a id="sym-159434"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 51 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsActiveSandbox(const FString & InRootDirectory) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159381)

Комментарий исходника

```
@return Whether this is the active sandbox.
```

<a id="sym-159435"></a>

## UE::SandboxedEditing::FSandboxSystemModel::LeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 54 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::LeaveSandbox() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159382)

Комментарий исходника

```
Leaves the current sandbox.
```

<a id="sym-159436"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 56 · function

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToLeaveSandbox() const
```

Возвращает результат IsAllowedToLeaveSandbox с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает IsAllowedToLeaveSandbox(nullptr)
```

<a id="sym-159437"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 58 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToLeaveSandbox(FText * OutReason) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159384)

Комментарий исходника

```
@return Whether the sandbox can be left (false if there is no active one).
```

<a id="sym-159438"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanLeaveSandboxWithoutFurtherActions

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 60 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanLeaveSandboxWithoutFurtherActions() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159385)

Комментарий исходника

```
@return Whether the engine is in a valid state to leave the sandbox, i.e. no other clean up actions need to be performed.
```

<a id="sym-159439"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetInMemoryChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 63 · prototype

```
TArray<UPackage * > UE::SandboxedEditing::FSandboxSystemModel::GetInMemoryChanges() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159386)

Комментарий исходника

```
@return The in-memory changes preventing the sandbox from being left.
```

<a id="sym-159440"></a>

## UE::SandboxedEditing::FSandboxSystemModel::RevertDirtyPackages

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 65 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::RevertDirtyPackages()
```

[Разбор связанной реализации](symbols-0160.md#sym-159387)

Комментарий исходника

```
Reverts in-memory changes on the given packages, and performs related actions, such as reloading the underlying asset editors, etc.
```

<a id="sym-159441"></a>

## UE::SandboxedEditing::FSandboxSystemModel::SaveDirtyPackages

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 67 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::SaveDirtyPackages()
```

[Разбор связанной реализации](symbols-0160.md#sym-159389)

Комментарий исходника

```
Saves the in-memory changes of the given packages, so the packages are no longer dirty.
```

<a id="sym-159442"></a>

## UE::SandboxedEditing::FSandboxSystemModel::DeleteSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 70 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::DeleteSandbox(const FString & InSandboxRoot) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159390)

Комментарий исходника

```
Deletes the sandbox.
```

<a id="sym-159443"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanDeleteSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 72 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanDeleteSandbox(const FString & InSandboxRoot,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159391)

Комментарий исходника

```
@return Whether the sandbox can be deleted.
```

<a id="sym-159444"></a>

## UE::SandboxedEditing::FSandboxSystemModel::PersistAllChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 75 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::PersistAllChanges() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159392)

Комментарий исходника

```
Persists all changes
```

<a id="sym-159445"></a>

## UE::SandboxedEditing::FSandboxSystemModel::PersistFiles

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 77 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::PersistFiles(TConstArrayView<FString> InFiles,FileSandboxCore::IPersistFeedback * InFeedback=nullptr) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159393)

Комментарий исходника

```
Persists given files.
```

<a id="sym-159446"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanPersistAllChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 79 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanPersistAllChanges() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159394)

Комментарий исходника

```
@return Whether all changes can be persisted
```

<a id="sym-159447"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GatherActiveFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 82 · prototype

```
FileSandboxCore::FGatheredFileChanges UE::SandboxedEditing::FSandboxSystemModel::GatherActiveFileChanges() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159395)

Комментарий исходника

```
@return The file changes that were performed by the sandbox.
```

<a id="sym-159448"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GatherFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 84 · prototype

```
FileSandboxCore::FGatheredFileChanges UE::SandboxedEditing::FSandboxSystemModel::GatherFileChanges(const FString & InSandbox) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159396)

Комментарий исходника

```
@return The file changes of the specified sandbox.
```

<a id="sym-159449"></a>

## UE::SandboxedEditing::FSandboxSystemModel::EnumerateFileChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 87 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::EnumerateFileChanges(const FString & InSandbox,TFunctionRef<FileSandboxCore::EBreakBehavior (const FileSandboxCore::FSandboxedFileChangeInfo & InChange)> InCallback)
```

[Разбор связанной реализации](symbols-0160.md#sym-159398)

Комментарий исходника

```
Invokes InCallback for each file change.
```

<a id="sym-159450"></a>

## UE::SandboxedEditing::FSandboxSystemModel::RevertAllChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 93 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::RevertAllChanges() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159399)

Комментарий исходника

```
Reverts all changes
```

<a id="sym-159451"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanRevertAllChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 95 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanRevertAllChanges() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159400)

Комментарий исходника

```
@return Whether all changes can be reverted
```

<a id="sym-159452"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetActiveSandboxPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 98 · prototype

```
FString UE::SandboxedEditing::FSandboxSystemModel::GetActiveSandboxPath() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159401)

Комментарий исходника

```
@return Path to the root directory of the active sandbox. Empty if none is active.
```

<a id="sym-159453"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetActiveSandboxName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 100 · prototype

```
FString UE::SandboxedEditing::FSandboxSystemModel::GetActiveSandboxName() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159402)

Комментарий исходника

```
@return Name of the currently active sandbox. Empty if none active.
```

<a id="sym-159454"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HasActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 102 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::HasActiveSandbox() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159403)

Комментарий исходника

```
@return Whether there is an active sandbox
```

<a id="sym-159455"></a>

## UE::SandboxedEditing::FSandboxSystemModel::ForEachSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 105 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::ForEachSandbox(TFunctionRef<void (const FSandboxInfo & InRoot)> InProcess) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159404)

Комментарий исходника

```
Enumerates all known sandboxes.
```

<a id="sym-159456"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetKnownSandboxes

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 107 · prototype

```
TArray<FSandboxInfo> UE::SandboxedEditing::FSandboxSystemModel::GetKnownSandboxes() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159407)

Комментарий исходника

```
@return The sandboxes we know of.
```

<a id="sym-159457"></a>

## UE::SandboxedEditing::FSandboxSystemModel::GetSandboxInfo

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 110 · prototype

```
TOptional<FSandboxInfo> UE::SandboxedEditing::FSandboxSystemModel::GetSandboxInfo(const FString & InSandboxRoot) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159409)

Комментарий исходника

```
@return Info about the sandbox. Unset if sandbox does not exist.
```

<a id="sym-159458"></a>

## UE::SandboxedEditing::FSandboxSystemModel::SetDescription

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 112 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::SetDescription(const FString & InSandboxRoot,const FString & InDescription) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159411)

Комментарий исходника

```
Sets the sandbox description.
```

<a id="sym-159459"></a>

## UE::SandboxedEditing::FSandboxSystemModel::RenameSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 115 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::RenameSandbox(const FString & InSandboxRoot,const FString & InNewName) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159413)

Комментарий исходника

```
Tries to rename InSandboxRoot to InNewName.
```

<a id="sym-159460"></a>

## UE::SandboxedEditing::FSandboxSystemModel::CanRenameSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 117 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::CanRenameSandbox(const FString & InSandboxRoot,const FString & InNewName,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159414)

Комментарий исходника

```
@returnWhether the sandbox at InSandboxRoot can be renamed to InNewName.
```

<a id="sym-159461"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToRenameSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 119 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsAllowedToRenameSandbox(const FString & InSandboxRoot,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159415)

Комментарий исходника

```
@return Whether it is allowd to rename the InSandboxRoot, i.e. it is not active.
```

<a id="sym-159462"></a>

## UE::SandboxedEditing::FSandboxSystemModel::OnKnownSandboxesChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 122 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxSystemModel::OnKnownSandboxesChanged()
```

Границы Ctags · строки 122–122

```
122 Возвращает OnKnownSandboxesChangedDelegate
```

<a id="sym-159463"></a>

## UE::SandboxedEditing::FSandboxSystemModel::OnLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 125 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxSystemModel::OnLoadSandbox()
```

Границы Ctags · строки 125–125

```
125 Возвращает OnLoadSandboxDelegate
```

<a id="sym-159464"></a>

## UE::SandboxedEditing::FSandboxSystemModel::OnLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 127 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxSystemModel::OnLeaveSandbox()
```

Границы Ctags · строки 127–127

```
127 Возвращает OnLeaveSandboxDelegate
```

<a id="sym-159465"></a>

## UE::SandboxedEditing::FSandboxSystemModel::OnSandboxFilesChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 130 · function

```
FSimpleMulticastDelegate & UE::SandboxedEditing::FSandboxSystemModel::OnSandboxFilesChanged()
```

Границы Ctags · строки 130–130

```
130 Возвращает OnSandboxFilesChangedDelegate
```

<a id="sym-159466"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HasLeaveLock

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 134 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::HasLeaveLock(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159383)

Комментарий исходника

```
@return true if a leave lock is currently registered.
```

<a id="sym-159467"></a>

## UE::SandboxedEditing::FSandboxSystemModel::IsUsingDefaultRepository

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 137 · prototype

```
bool UE::SandboxedEditing::FSandboxSystemModel::IsUsingDefaultRepository() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159419)

Комментарий исходника

```
@return true if using the default repository (not a custom directory).
```

<a id="sym-159468"></a>

## UE::SandboxedEditing::FSandboxSystemModel::NotifyIfBypassingRepository

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 140 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::NotifyIfBypassingRepository() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159420)

Комментарий исходника

```
Fires OnKnownSandboxesChanged event if using a custom directory (bypassing repository's directory watching).
```

<a id="sym-159469"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleSandboxesChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 153 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleSandboxesChanged(const FileSandboxCore::FRepositoryChangedEvent &) const
```

Передаёт управление OnKnownSandboxesChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает OnKnownSandboxesChangedDelegate.Broadcast()
```

<a id="sym-159470"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleMetaDataChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 154 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleMetaDataChanged(const FString &) const
```

Передаёт управление OnKnownSandboxesChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает OnKnownSandboxesChangedDelegate.Broadcast()
```

<a id="sym-159471"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleCustomDirectoryChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 155 · function

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleCustomDirectoryChanged() const
```

Передаёт управление OnKnownSandboxesChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает OnKnownSandboxesChangedDelegate.Broadcast()
```

<a id="sym-159472"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 157 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleLoadSandbox(FileSandboxCore::ISandboxInstance & InInstance)
```

[Разбор связанной реализации](symbols-0160.md#sym-159416)

<a id="sym-159473"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleLeaveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 158 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleLeaveSandbox()
```

[Разбор связанной реализации](symbols-0160.md#sym-159417)

<a id="sym-159474"></a>

## UE::SandboxedEditing::FSandboxSystemModel::HandleActiveSandboxFilesChanged

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 160 · prototype

```
void UE::SandboxedEditing::FSandboxSystemModel::HandleActiveSandboxFilesChanged()
```

[Разбор связанной реализации](symbols-0160.md#sym-159418)

Комментарий исходника

```
Invoked when the set of files touched by the active sandbox changes.
```

<a id="sym-159475"></a>

## UE::SandboxedEditing::SandboxModel::GetSandboxPathFor

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 171 · prototype

```
TOptional<FString> UE::SandboxedEditing::SandboxModel::GetSandboxPathFor(const FString & InSandbox,const FString & InNonSandboxPath)
```

[Разбор связанной реализации](symbols-0160.md#sym-159421)

Комментарий исходника

```
@return Gets the sandbox path for InNonSandboxPath.
```

<a id="sym-159476"></a>

## UE::SandboxedEditing::SandboxModel::GetSandboxName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 174 · prototype

```
TOptional<FString> UE::SandboxedEditing::SandboxModel::GetSandboxName(const FString & InSandboxDirectory)
```

[Разбор связанной реализации](symbols-0160.md#sym-159422)

Комментарий исходника

```
@return Name of the sandbox if the directory is the root of a sandbox. Unset otherwise.
```

<a id="sym-159477"></a>

## UE::SandboxedEditing::SandboxModel::GetBaseSandboxDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 177 · prototype

```
FString UE::SandboxedEditing::SandboxModel::GetBaseSandboxDirectory()
```

[Разбор связанной реализации](symbols-0160.md#sym-159423)

Комментарий исходника

```
@return The base directory in which sandboxes are placed.
```

<a id="sym-159478"></a>

## UE::SandboxedEditing::SandboxModel::HasActiveSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 180 · prototype

```
bool UE::SandboxedEditing::SandboxModel::HasActiveSandbox()
```

[Разбор связанной реализации](symbols-0160.md#sym-159424)

Комментарий исходника

```
@return Whether there is an active sandbox
```

<a id="sym-159479"></a>

## UE::SandboxedEditing::SandboxModel::RevertSpecifiedChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 183 · prototype

```
void UE::SandboxedEditing::SandboxModel::RevertSpecifiedChanges(TConstArrayView<FString> InFiles)
```

[Разбор связанной реализации](symbols-0160.md#sym-159425)

Комментарий исходника

```
Reverts the changes of the specified files.
```

<a id="sym-159480"></a>

## UE::SandboxedEditing::SandboxModel::CanRevertSpecifiedChanges

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxSystemModel.h, строка 185 · prototype

```
bool UE::SandboxedEditing::SandboxModel::CanRevertSpecifiedChanges(TConstArrayView<FString> InFiles)
```

[Разбор связанной реализации](symbols-0160.md#sym-159426)

Комментарий исходника

```
@return Whether the specified files can be reverted.
```

<a id="sym-159481"></a>

## UE::SandboxedEditing::IsOwnedBySandboxedEditing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxTagging.cpp, строка 10 · function

```
bool UE::SandboxedEditing::IsOwnedBySandboxedEditing(const FFileSandboxCore_SandboxMetaData & InMetaData)
```

AST · строки 10–13

```
12 Возвращает InMetaData.Tags.Contains(SandboxedEditingTag.Resolve())
```

<a id="sym-159482"></a>

## UE::SandboxedEditing::CanBeShownBySandboxedEditing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxTagging.cpp, строка 15 · function

```
bool UE::SandboxedEditing::CanBeShownBySandboxedEditing(const FFileSandboxCore_SandboxMetaData & InMetaData)
```

AST · строки 15–19

```
17 Возвращает IsOwnedBySandboxedEditing(InMetaData) || InMetaData.Tags.Contains(FileSandboxCore::Tag_CommandLineSandbox.Resolve())
```

<a id="sym-159483"></a>

## UE::SandboxedEditing::MarkOwnedBySandboxedEditing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxTagging.cpp, строка 21 · function

```
void UE::SandboxedEditing::MarkOwnedBySandboxedEditing(FFileSandboxCore_SandboxMetaData & InMetaData)
```

AST · строки 21–24

```
23 Вызывает InMetaData.Tags.Add(SandboxedEditingTag.Resolve())
```

<a id="sym-159484"></a>

## UE::SandboxedEditing::IsOwnedBySandboxedEditing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxTagging.h, строка 15 · prototype

```
bool UE::SandboxedEditing::IsOwnedBySandboxedEditing(const FFileSandboxCore_SandboxMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-0160.md#sym-159481)

Комментарий исходника

```
@return Whether the metadata is marked to belong to the Sandboxed Editing application.
```

<a id="sym-159485"></a>

## UE::SandboxedEditing::CanBeShownBySandboxedEditing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxTagging.h, строка 18 · prototype

```
bool UE::SandboxedEditing::CanBeShownBySandboxedEditing(const FFileSandboxCore_SandboxMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-0160.md#sym-159482)

Комментарий исходника

```
@return Whether the metadata indicates that Sandboxed Editing can interact with this sandbox.
```

<a id="sym-159486"></a>

## UE::SandboxedEditing::MarkOwnedBySandboxedEditing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Models/SandboxTagging.h, строка 21 · prototype

```
void UE::SandboxedEditing::MarkOwnedBySandboxedEditing(FFileSandboxCore_SandboxMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-0160.md#sym-159483)

Комментарий исходника

```
Modifies the metadata such that we know it belongs to Sandboxed Editing application.
```

<a id="sym-159487"></a>

## UE::SandboxedEditing::ShowCreatedSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 13 · function

```
void UE::SandboxedEditing::ShowCreatedSandbox(const FString & InSandboxName)
```

AST · строки 13–28

```
15 Если (!FSlateApplication::IsInitialized())
17   Завершает вызов без значения
20 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
21 Объявляет — FNotificationInfo Args( FText::Format(LOCTEXT("JoinedFmt", "Joined sandbox {0}"), FText::FromString(InSandboxName)) );
24 Записывает в Args.bFireAndForget значение true
25 Записывает в Args.ExpireDuration значение 2.f
27 Вызывает NotificationManager.AddNotification(Args)
```

<a id="sym-159488"></a>

## UE::SandboxedEditing::ShowLoadedSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 30 · function

```
void UE::SandboxedEditing::ShowLoadedSandbox(const FString & InSandboxName)
```

AST · строки 30–45

```
32 Если (!FSlateApplication::IsInitialized())
34   Завершает вызов без значения
37 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
38 Объявляет — FNotificationInfo Args( FText::Format(LOCTEXT("LoadedFmt", "Loaded sandbox {0}"), FText::FromString(InSandboxName)) );
41 Записывает в Args.bFireAndForget значение true
42 Записывает в Args.ExpireDuration значение 2.f
44 Вызывает NotificationManager.AddNotification(Args)
```

<a id="sym-159489"></a>

## UE::SandboxedEditing::ShowFailedToLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 47 · function

```
void UE::SandboxedEditing::ShowFailedToLoadSandbox(const FString & InSandboxName)
```

AST · строки 47–64

```
49 Если (!FSlateApplication::IsInitialized())
51   Завершает вызов без значения
54 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
55 Объявляет — FNotificationInfo Args( FText::Format(LOCTEXT("FailedToLoadFmt.Title", "Failed to load sandbox {0}"), FText::FromString(InSandboxName)) );
58 Записывает в Args.bFireAndForget значение true
59 Записывает в Args.ExpireDuration значение 2.f
61 Объявляет — const TSharedPtr<SNotificationItem> Item = NotificationManager.AddNotification(Args);
62 Вызывает Item->SetCompletionState(SNotificationItem::CS_Fail)
63 Вызывает Item->SetSubText(LOCTEXT("FailedToLoadFmt.Description", "See log for more info."))
```

<a id="sym-159490"></a>

## UE::SandboxedEditing::ShowIncompatibleVersionError

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 66 · function

```
void UE::SandboxedEditing::ShowIncompatibleVersionError(const FString & InSandboxName,const FString & InSandboxVersion,const FString & InCurrentVersion)
```

AST · строки 66–89

```
68 Если (!FSlateApplication::IsInitialized())
70   Завершает вызов без значения
73 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
74 Объявляет — FNotificationInfo Args( FText::Format(LOCTEXT("IncompatibleVersionFmt.Title", "Cannot load sandbox {0}"), FText::FromString(InSandboxName)) );
77 Записывает в Args.bFireAndForget значение true
78 Записывает в Args.ExpireDuration значение 5.f
80 Объявляет — const TSharedPtr<SNotificationItem> Item = NotificationManager.AddNotification(Args);
81 Вызывает Item->SetCompletionState(SNotificationItem::CS_Fail)
82 Вызывает Item->SetSubText( FText::Format( LOCTEXT("IncompatibleVersionFmt.Description", "Sandbox was created with version {0}, but you are running version {1}. You cannot load a sandbox created with a newer version."), FText::FromString(InSandboxVersion), FText::FromString(InCurrentVersion) ) )
```

<a id="sym-159491"></a>

## UE::SandboxedEditing::ShowLeftSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 91 · function

```
void UE::SandboxedEditing::ShowLeftSandbox(const FString & InSandboxName)
```

AST · строки 91–106

```
93 Если (!FSlateApplication::IsInitialized())
95   Завершает вызов без значения
98 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
99 Объявляет — FNotificationInfo Args( FText::Format(LOCTEXT("LeftFmt", "Left sandbox {0}"), FText::FromString(InSandboxName)) );
102 Записывает в Args.bFireAndForget значение true
103 Записывает в Args.ExpireDuration значение 2.f
105 Вызывает NotificationManager.AddNotification(Args)
```

<a id="sym-159492"></a>

## UE::SandboxedEditing::ShowCannotLeaveDuringPlayMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 108 · function

```
void UE::SandboxedEditing::ShowCannotLeaveDuringPlayMode()
```

AST · строки 108–122

```
110 Если (!FSlateApplication::IsInitialized())
112   Завершает вызов без значения
115 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
116 Объявляет — FNotificationInfo Args(LOCTEXT("CannotLeaveDuringPlay.Title", "Cannot leave sandbox during Play in Editor"));
117 Записывает в Args.bFireAndForget значение true
118 Записывает в Args.ExpireDuration значение 3.f
120 Объявляет — const TSharedPtr<SNotificationItem> Item = NotificationManager.AddNotification(Args);
121 Вызывает Item->SetSubText(LOCTEXT("CannotLeaveDuringPlay.Description", "Please stop the current play session first."))
```

<a id="sym-159493"></a>

## UE::SandboxedEditing::ShowInMemoryChangesWarning

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 124 · function

```
TSharedPtr<SNotificationItem> UE::SandboxedEditing::ShowInMemoryChangesWarning(const FString & InSandboxName,TFunction<void ()> OnDiscard,TFunction<void ()> OnCancel)
```

AST · строки 124–181

```
126 Если (!FSlateApplication::IsInitialized())
128   Возвращает nullptr
131 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
134 Объявляет — TSharedPtr<TWeakPtr<SNotificationItem>> WeakNotificationPtr = MakeShared<TWeakPtr<SNotificationItem>>();
136 Объявляет — FNotificationInfo Info( FText::Format(LOCTEXT("LoadingSandbox", "Loading {0}"), FText::FromString(InSandboxName)) );
139 Записывает в Info.SubText значение LOCTEXT("InMemoryChanges.Body", "The project has in-memory changes. Continuing will discard changes.")
140 Записывает в Info.bFireAndForget значение false
141 Записывает в Info.ExpireDuration значение 0.0f
142 Записывает в Info.ButtonDetails значение { FNotificationButtonInfo( LOCTEXT("Discard", "Discard"), LOCTEXT("Discard.ToolTip", "Discard in-memory changes and load sandbox"), FSimpleDelegate::CreateLambda([OnDiscard, WeakNotificationPtr]() { if (TSharedPtr<SNotificationItem> PinnedNotification = WeakNotificationPtr->Pin()) { PinnedNotification->ExpireAndFadeout(); } if (OnDiscard) { OnDiscard(); } }), SNotificationItem::CS_None ), FNotificationButtonInfo( LOCTEXT("Cancel", "Cancel"), LOCTEXT("Cancel.ToolTip", "Cancel loading sandbox"), FSimpleDelegate::CreateLambda([OnCancel, WeakNotificationPtr]() { if (TSharedPtr<SNotificationItem> PinnedNotification = WeakNotificationPtr->Pin()) { PinnedNotification->ExpireAndFadeout(); } if (OnCancel) { OnCancel(); } }), SNotificationItem::CS_None ) }
178 Объявляет — TSharedPtr<SNotificationItem> Notification = NotificationManager.AddNotification(Info);
179 Записывает в *WeakNotificationPtr значение Notification
180 Возвращает Notification
```

<a id="sym-159494"></a>

## UE::SandboxedEditing::ShowInMemoryChangesWarning::__anon7cd828710102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 148 · function

```
UE::SandboxedEditing::ShowInMemoryChangesWarning::__anon7cd828710102()
```

Лямбда AST · строки 148–157

```
147 Захват лямбды — [OnDiscard, WeakNotificationPtr]
149 Если (TSharedPtr<SNotificationItem> PinnedNotification = WeakNotificationPtr->Pin())
151   Вызывает PinnedNotification->ExpireAndFadeout()
153 Если (OnDiscard)
155   Вызывает OnDiscard()
```

<a id="sym-159495"></a>

## UE::SandboxedEditing::ShowInMemoryChangesWarning::__anon7cd828710202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.cpp, строка 164 · function

```
UE::SandboxedEditing::ShowInMemoryChangesWarning::__anon7cd828710202()
```

Лямбда AST · строки 164–173

```
163 Захват лямбды — [OnCancel, WeakNotificationPtr]
165 Если (TSharedPtr<SNotificationItem> PinnedNotification = WeakNotificationPtr->Pin())
167   Вызывает PinnedNotification->ExpireAndFadeout()
169 Если (OnCancel)
171   Вызывает OnCancel()
```

<a id="sym-159496"></a>

## UE::SandboxedEditing::ShowCreatedSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.h, строка 14 · prototype

```
void UE::SandboxedEditing::ShowCreatedSandbox(const FString & InSandboxName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159487)

Комментарий исходника

```
Shows a notification that the user joined a sandbox.
```

<a id="sym-159497"></a>

## UE::SandboxedEditing::ShowLoadedSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.h, строка 17 · prototype

```
void UE::SandboxedEditing::ShowLoadedSandbox(const FString & InSandboxName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159488)

Комментарий исходника

```
Shows the sandbox was loaded successfully.
```

<a id="sym-159498"></a>

## UE::SandboxedEditing::ShowFailedToLoadSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.h, строка 19 · prototype

```
void UE::SandboxedEditing::ShowFailedToLoadSandbox(const FString & InSandboxName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159489)

Комментарий исходника

```
Show that the sandbox could not be loaded.
```

<a id="sym-159499"></a>

## UE::SandboxedEditing::ShowIncompatibleVersionError

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.h, строка 21 · prototype

```
void UE::SandboxedEditing::ShowIncompatibleVersionError(const FString & InSandboxName,const FString & InSandboxVersion,const FString & InCurrentVersion)
```

[Разбор связанной реализации](symbols-0160.md#sym-159490)

Комментарий исходника

```
Show that the sandbox could not be loaded due to incompatible version.
```

<a id="sym-159500"></a>

## UE::SandboxedEditing::ShowLeftSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.h, строка 24 · prototype

```
void UE::SandboxedEditing::ShowLeftSandbox(const FString & InSandboxName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159491)

Комментарий исходника

```
Shows notification that the user left a sandbox.
```

<a id="sym-159501"></a>

## UE::SandboxedEditing::ShowCannotLeaveDuringPlayMode

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.h, строка 27 · prototype

```
void UE::SandboxedEditing::ShowCannotLeaveDuringPlayMode()
```

[Разбор связанной реализации](symbols-0160.md#sym-159492)

Комментарий исходника

```
Shows notification that the user cannot leave the sandbox while a play session is active.
```

<a id="sym-159502"></a>

## UE::SandboxedEditing::ShowInMemoryChangesWarning

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/Notifications.h, строка 36 · prototype

```
TSharedPtr<SNotificationItem> UE::SandboxedEditing::ShowInMemoryChangesWarning(const FString & InSandboxName,TFunction<void ()> OnDiscard,TFunction<void ()> OnCancel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159493)

Комментарий исходника

```
Shows a notification warning the user about in-memory changes before loading a sandbox.
@param InSandboxName The name of the sandbox being loaded
@param OnDiscard Callback invoked when user chooses to discard changes
@param OnCancel Callback invoked when user chooses to cancel
@return The notification item.
```

<a id="sym-159503"></a>

## UE::SandboxedEditing::FSandboxedEditingApp::FSandboxedEditingApp

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/SandboxedEditingApp.cpp, строка 12 · function

```
UE::SandboxedEditing::FSandboxedEditingApp::FSandboxedEditingApp()
```

AST · строки 12–22

```
13 Инициализирует — : SandboxModel(MakeShared<FSandboxSystemModel>()) , SandboxIntegration(MakeShared<FSandboxedEditingSandboxIntegration>()) , StatusBarFeature(SandboxModel) , BrowserFeature(SandboxModel, SandboxIntegration->GetExternalSandboxViewModel()) , ContentBrowserBadgeFeature(SandboxModel) , StartupBehaviorHandler(SandboxModel) , ShutdownCleanupHandler(SandboxModel)
21 Вызывает SandboxIntegration->GetEntryPoint()->OnRequestSummonUI().AddLambda([this] { BrowserFeature.SummonUI(); })
```

<a id="sym-159504"></a>

## UE::SandboxedEditing::FSandboxedEditingApp::FSandboxedEditingApp::__anoncbfe26540102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/SandboxedEditingApp.cpp, строка 21 · function

```
UE::SandboxedEditing::FSandboxedEditingApp::FSandboxedEditingApp::__anoncbfe26540102
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [this]
21 Вызывает BrowserFeature.SummonUI()
```

<a id="sym-159505"></a>

## UE::SandboxedEditing::FSandboxedEditingApp::FSandboxedEditingApp

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/SandboxedEditingApp.h, строка 26 · prototype

```
UE::SandboxedEditing::FSandboxedEditingApp::FSandboxedEditingApp()
```

[Разбор связанной реализации](symbols-0160.md#sym-159503)

<a id="sym-159506"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::FStartupBehaviorHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 25 · function

```
UE::SandboxedEditing::FStartupBehaviorHandler::FStartupBehaviorHandler(const TSharedRef<FSandboxSystemModel> & InModel)
```

AST · строки 25–35

```
26 Инициализирует — : SandboxModel(InModel)
29 Вызывает FEditorDelegates::OnEditorInitialized.AddRaw(this, &FStartupBehaviorHandler::OnEditorInitialized)
32 Записывает в LoadSandboxHandle значение SandboxModel->OnLoadSandbox().AddRaw(this, &FStartupBehaviorHandler::OnSandboxLoaded)
34 Вызывает UE_LOGF(LogSandboxedEditing, Verbose, "StartupBehaviorHandler initialized")
```

<a id="sym-159507"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::~FStartupBehaviorHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 37 · function

```
UE::SandboxedEditing::FStartupBehaviorHandler::~FStartupBehaviorHandler()
```

AST · строки 37–57

```
40 Если (CurrentNotification.IsValid())
43   Вызывает CurrentNotification->SetEnabled(false)
44   Вызывает CurrentNotification->SetCompletionState(SNotificationItem::CS_None)
45   Вызывает CurrentNotification->ExpireAndFadeout()
46   Вызывает CurrentNotification.Reset()
49 Вызывает FEditorDelegates::OnEditorInitialized.RemoveAll(this)
51 Если (LoadSandboxHandle.IsValid())
53   Вызывает SandboxModel->OnLoadSandbox().Remove(LoadSandboxHandle)
56 Вызывает UE_LOGF(LogSandboxedEditing, Verbose, "StartupBehaviorHandler destroyed")
```

<a id="sym-159508"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::OnEditorInitialized

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 59 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::OnEditorInitialized(double Duration)
```

AST · строки 59–72

```
61 Вызывает UE_LOGF(LogSandboxedEditing, Log, "Editor initialized in %.2f seconds, checking sandbox startup behavior", Duration)
64 Если (SandboxModel->HasActiveSandbox())
66   Вызывает UE_LOGF(LogSandboxedEditing, Log, "Sandbox already active (%ls), skipping startup behavior", *SandboxModel->GetActiveSandboxName())
68   Завершает вызов без значения
71 Вызывает ExecuteStartupBehavior()
```

<a id="sym-159509"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::TryGetStartupBehaviorFromCommandLine

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 74 · function

```
bool UE::SandboxedEditing::FStartupBehaviorHandler::TryGetStartupBehaviorFromCommandLine(ESandboxStartupBehavior & OutBehavior) const
```

AST · строки 74–109

```
76 Объявляет — FString BehaviorString;
77 Если (!FParse::Value(FCommandLine::Get(), TEXT("SANDBOXSTARTUP="), BehaviorString))
79   Возвращает false
82 Вызывает BehaviorString.TrimStartAndEndInline()
84 Если (BehaviorString.Equals(TEXT("DoNothing"), ESearchCase::IgnoreCase))
86   Записывает в OutBehavior значение ESandboxStartupBehavior::DoNothing
87   Возвращает true
89 Иначе
89   Если (BehaviorString.Equals(TEXT("PromptToJoin"), ESearchCase::IgnoreCase))
91     Записывает в OutBehavior значение ESandboxStartupBehavior::PromptToJoin
92     Возвращает true
94   Иначе
94     Если (BehaviorString.Equals(TEXT("CreateNewSandbox"), ESearchCase::IgnoreCase))
96       Записывает в OutBehavior значение ESandboxStartupBehavior::CreateNewSandbox
97       Возвращает true
99     Иначе
99       Если (BehaviorString.Equals(TEXT("JoinPreviousSandbox"), ESearchCase::IgnoreCase))
101         Записывает в OutBehavior значение ESandboxStartupBehavior::JoinPreviousSandbox
102         Возвращает true
104       Иначе
106         Вызывает UE_LOGF(LogSandboxedEditing, Warning, "Unknown value for -SANDBOXSTARTUP: %ls", *BehaviorString)
107         Возвращает false
```

<a id="sym-159510"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::TryGetNameTemplateFromCommandLine

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 111 · function

```
bool UE::SandboxedEditing::FStartupBehaviorHandler::TryGetNameTemplateFromCommandLine(FString & OutTemplate) const
```

AST · строки 111–119

```
113 Если (FParse::Value(FCommandLine::Get(), TEXT("SANDBOXNAMETEMPLATE="), OutTemplate))
115   Вызывает OutTemplate.TrimStartAndEndInline()
116   Возвращает !OutTemplate.IsEmpty()
118 Возвращает false
```

<a id="sym-159511"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::ExecuteStartupBehavior

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 121 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::ExecuteStartupBehavior()
```

AST · строки 121–159

```
123 Объявляет — const USandboxedEditingSettings* Settings = USandboxedEditingSettings::Get();
124 Если (!Settings)
126   Вызывает UE_LOGF(LogSandboxedEditing, Warning, "Failed to get SandboxedEditingSettings")
127   Завершает вызов без значения
131 Объявляет — ESandboxStartupBehavior Behavior = Settings->StartupBehavior;
132 Если (TryGetStartupBehaviorFromCommandLine(Behavior))
134   Вызывает UE_LOGF(LogSandboxedEditing, Log, "Using command line override for startup behavior: %d", static_cast<int32>(Behavior))
137 Выбор ветви — switch (Behavior)
139   Ветка ESandboxStartupBehavior::DoNothing
140     Вызывает HandleDoNothing()
141     Выходит из ближайшего цикла или switch — break;
143   Ветка ESandboxStartupBehavior::PromptToJoin
144     Вызывает HandlePromptToJoin()
145     Выходит из ближайшего цикла или switch — break;
147   Ветка ESandboxStartupBehavior::CreateNewSandbox
148     Вызывает HandleCreateNewSandbox()
149     Выходит из ближайшего цикла или switch — break;
151   Ветка ESandboxStartupBehavior::JoinPreviousSandbox
152     Вызывает HandleJoinPreviousSandbox()
153     Выходит из ближайшего цикла или switch — break;
155   Ветка default
156     Вызывает UE_LOGF(LogSandboxedEditing, Warning, "Unknown startup behavior: %d", static_cast<int32>(Behavior))
157     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-159512"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandleDoNothing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 161 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::HandleDoNothing()
```

Передаёт управление UE_LOGF с аргументами LogSandboxedEditing, Verbose, "Startup behavior: Do Nothing". Сам вызов записан как отдельная инструкция.

AST · строки 161–165

```
163 Вызывает UE_LOGF(LogSandboxedEditing, Verbose, "Startup behavior: Do Nothing")
```

<a id="sym-159513"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandlePromptToJoin

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 167 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::HandlePromptToJoin()
```

AST · строки 167–214

```
169 Вызывает UE_LOGF(LogSandboxedEditing, Log, "Startup behavior: Prompt to Join")
171 Если (!FSlateApplication::IsInitialized())
173   Вызывает UE_LOGF(LogSandboxedEditing, Warning, "Slate not initialized, cannot show prompt")
174   Завершает вызов без значения
177 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
179 Объявляет — FNotificationInfo Info(LOCTEXT("Prompt.Title", "Join Sandbox?"));
180 Записывает в Info.SubText значение LOCTEXT("Prompt.SubText", "Would you like to create a new sandbox or join your previous sandbox?")
181 Записывает в Info.bFireAndForget значение false
182 Записывает в Info.bUseLargeFont значение false
183 Записывает в Info.bUseSuccessFailIcons значение false
184 Записывает в Info.ButtonDetails значение { FNotificationButtonInfo( LOCTEXT("Prompt.CreateNew", "Create New"), LOCTEXT("Prompt.CreateNew.TT", "Create a new sandbox"), FSimpleDelegate::CreateRaw(this, &FStartupBehaviorHandler::HandleCreateNewSandbox), SNotificationItem::CS_None ), FNotificationButtonInfo( LOCTEXT("Prompt.JoinPrevious", "Join Previous"), LOCTEXT("Prompt.JoinPrevious.TT", "Load your most recently used sandbox"), FSimpleDelegate::CreateRaw(this, &FStartupBehaviorHandler::HandleJoinPreviousSandbox), SNotificationItem::CS_None ), FNotificationButtonInfo( LOCTEXT("Prompt.Skip", "Skip"), LOCTEXT("Prompt.Skip.TT", "Continue without a sandbox"), FSimpleDelegate::CreateLambda([this]() { if (CurrentNotification.IsValid()) { CurrentNotification->SetCompletionState(SNotificationItem::CS_None); CurrentNotification->ExpireAndFadeout(); CurrentNotification.Reset(); } UE_LOGF(LogSandboxedEditing, Log, "User chose to skip sandbox on startup"); }), SNotificationItem::CS_None ) }
213 Записывает в CurrentNotification значение NotificationManager.AddNotification(Info)
```

<a id="sym-159514"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandlePromptToJoin::__anon24620c6a0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 200 · function

```
UE::SandboxedEditing::FStartupBehaviorHandler::HandlePromptToJoin::__anon24620c6a0102()
```

Лямбда AST · строки 200–208

```
200 Захват лямбды — [this]
201 Если (CurrentNotification.IsValid())
203   Вызывает CurrentNotification->SetCompletionState(SNotificationItem::CS_None)
204   Вызывает CurrentNotification->ExpireAndFadeout()
205   Вызывает CurrentNotification.Reset()
207 Вызывает UE_LOGF(LogSandboxedEditing, Log, "User chose to skip sandbox on startup")
```

<a id="sym-159515"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandleCreateNewSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 216 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::HandleCreateNewSandbox()
```

AST · строки 216–278

```
218 Вызывает UE_LOGF(LogSandboxedEditing, Log, "Startup behavior: Create New Sandbox")
221 Если (CurrentNotification.IsValid())
223   Вызывает CurrentNotification->ExpireAndFadeout()
224   Вызывает CurrentNotification.Reset()
227 Объявляет — const USandboxedEditingSettings* Settings = USandboxedEditingSettings::Get();
228 Если (!Settings)
230   Вызывает ShowErrorNotification(LOCTEXT("Error.NoSettings", "Failed to read settings"))
231   Завершает вызов без значения
235 Объявляет — FString NameTemplate;
236 Если (TryGetNameTemplateFromCommandLine(NameTemplate))
238   Вызывает UE_LOGF(LogSandboxedEditing, Log, "Using command line override for name template: %ls", *NameTemplate)
240 Иначе
242   Записывает в NameTemplate значение Settings->DefaultSandboxNameTemplate
246 Объявляет — FString ResolvedBaseName = ResolveNamingTokens(NameTemplate);
247 Если (ResolvedBaseName.IsEmpty())
249   Записывает в ResolvedBaseName значение TEXT("Sandbox")
253 Объявляет — FString UniqueName = GenerateUniqueSandboxName(ResolvedBaseName);
254 Вызывает UE_LOGF(LogSandboxedEditing, Log, "Creating new sandbox with name: %ls", *UniqueName)
257 Объявляет — FCreateSandboxArgs Args;
258 Записывает в Args.Name значение UniqueName
259 Записывает в Args.Description значение FString::Printf(TEXT("Created automatically on startup at %s"), *FDateTime::Now().ToString())
262 Если (SandboxModel->CreateNewSandbox(Args))
264   Вызывает ShowSuccessNotification(FText::Format( LOCTEXT("Success.Created", "Created and joined sandbox '{0}'"), FText::FromString(UniqueName)))
268 Иначе
270   Объявляет — FText ErrorReason;
271   Вызывает SandboxModel->CanCreateNewSandbox(UniqueName, &ErrorReason)
272   Вызывает UE_LOGF(LogSandboxedEditing, Error, "Failed to create sandbox '%ls': %ls", *UniqueName, *ErrorReason.ToString())
274   Вызывает ShowErrorNotification(FText::Format( LOCTEXT("Error.CreateFailed", "Failed to create sandbox: {0}"), ErrorReason))
```

<a id="sym-159516"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandleJoinPreviousSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 280 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::HandleJoinPreviousSandbox()
```

AST · строки 280–341

```
282 Вызывает UE_LOGF(LogSandboxedEditing, Log, "Startup behavior: Join Previous Sandbox")
285 Если (CurrentNotification.IsValid())
287   Вызывает CurrentNotification->ExpireAndFadeout()
288   Вызывает CurrentNotification.Reset()
291 Объявляет — const USandboxedEditingSettings* Settings = USandboxedEditingSettings::Get();
292 Если (!Settings)
294   Вызывает ShowErrorNotification(LOCTEXT("Error.NoSettings", "Failed to read settings"))
295   Завершает вызов без значения
299 Если (Settings->LastUsedSandboxPath.IsEmpty())
301   Вызывает UE_LOGF(LogSandboxedEditing, Warning, "No previous sandbox found, creating new sandbox instead")
302   Вызывает HandleCreateNewSandbox()
303   Завершает вызов без значения
307 Объявляет — const TOptional<FSandboxInfo> InfoOptional = SandboxModel->GetSandboxInfo(Settings->LastUsedSandboxPath);
308 Если (!InfoOptional.IsSet())
310   Вызывает UE_LOGF(LogSandboxedEditing, Warning, "Previous sandbox no longer exists at path: %ls, creating new sandbox instead", *Settings->LastUsedSandboxPath)
314   Объявляет — USandboxedEditingSettings* MutableSettings = USandboxedEditingSettings::Get();
315   Вызывает MutableSettings->LastUsedSandboxPath.Empty()
316   Вызывает MutableSettings->SaveConfig()
319   Вызывает HandleCreateNewSandbox()
320   Завершает вызов без значения
323 Объявляет — const FSandboxInfo& Info = InfoOptional.GetValue();
324 Вызывает UE_LOGF(LogSandboxedEditing, Log, "Loading previous sandbox: %ls (path: %ls)", *Info.Name, *Info.SandboxRoot)
328 Если (SandboxModel->LoadSandbox(Info.SandboxRoot))
330   Вызывает ShowSuccessNotification(FText::Format( LOCTEXT("Success.Loaded", "Loaded previous sandbox '{0}'"), FText::FromString(Info.Name)))
334 Иначе
336   Вызывает UE_LOGF(LogSandboxedEditing, Error, "Failed to load previous sandbox: %ls, creating new sandbox instead", *Info.Name)
339   Вызывает HandleCreateNewSandbox()
```

<a id="sym-159517"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::ResolveNamingTokens

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 343 · function

```
FString UE::SandboxedEditing::FStartupBehaviorHandler::ResolveNamingTokens(const FString & Template)
```

AST · строки 343–382

```
345 Если (Template.IsEmpty())
347   Вызывает UE_LOGF(LogSandboxedEditing, Verbose, "Empty template, using fallback")
348   Возвращает FallbackToTimestamp()
352 Если (GEngine == nullptr)
354   Вызывает UE_LOGF(LogSandboxedEditing, Warning, "GEngine not available, using fallback naming")
355   Возвращает FallbackToTimestamp()
359 Объявляет — UNamingTokensEngineSubsystem* Subsystem = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>();
362 Если (Subsystem == nullptr)
364   Вызывает UE_LOGF(LogSandboxedEditing, Warning, "NamingTokens subsystem not available, using fallback naming")
365   Возвращает FallbackToTimestamp()
369 Объявляет — FNamingTokenResultData Result = Subsystem->EvaluateTokenString(Template);
370 Объявляет — FString EvaluatedName = Result.EvaluatedText.ToString();
372 Если (EvaluatedName.IsEmpty())
374   Вызывает UE_LOGF(LogSandboxedEditing, Warning, "Token evaluation resulted in empty string, using fallback")
375   Возвращает FallbackToTimestamp()
378 Вызывает UE_LOGF(LogSandboxedEditing, Verbose, "Resolved naming tokens: '%ls' -> '%ls'", *Template, *EvaluatedName)
381 Возвращает EvaluatedName
```

<a id="sym-159518"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::FallbackToTimestamp

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 384 · function

```
FString UE::SandboxedEditing::FStartupBehaviorHandler::FallbackToTimestamp()
```

AST · строки 384–393

```
386 Объявляет — FDateTime Now = FDateTime::Now();
387 Объявляет — FString Fallback = FString::Printf(TEXT("Sandbox_%04d_%02d_%02d_%02d%02d"), Now.GetYear(), Now.GetMonth(), Now.GetDay(), Now.GetHour(), Now.GetMinute());
391 Вызывает UE_LOGF(LogSandboxedEditing, Verbose, "Using fallback timestamp name: %ls", *Fallback)
392 Возвращает Fallback
```

<a id="sym-159519"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::GenerateUniqueSandboxName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 395 · function

```
FString UE::SandboxedEditing::FStartupBehaviorHandler::GenerateUniqueSandboxName(const FString & BaseName)
```

AST · строки 395–424

```
397 Объявляет — FText ErrorReason;
400 Если (SandboxModel->CanCreateNewSandbox(BaseName, &ErrorReason))
402   Возвращает BaseName
405 Вызывает UE_LOGF(LogSandboxedEditing, Log, "Base name '%ls' already exists, trying auto-increment", *BaseName)
408 Цикл — for (int32 Suffix = 1; Suffix < 1000; ++Suffix)
410   Объявляет — FString Candidate = FString::Printf(TEXT("%s_%d"), *BaseName, Suffix);
411   Если (SandboxModel->CanCreateNewSandbox(Candidate, &ErrorReason))
413     Вызывает UE_LOGF(LogSandboxedEditing, Log, "Found unique name with suffix: %ls", *Candidate)
414     Возвращает Candidate
419 Объявляет — FString Unique = FString::Printf(TEXT("%s_%s"), *BaseName, *FGuid::NewGuid().ToString(EGuidFormats::Short));
421 Вызывает UE_LOGF(LogSandboxedEditing, Warning, "Generated GUID-based name after 1000 iterations: %ls", *Unique)
423 Возвращает Unique
```

<a id="sym-159520"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::ShowSuccessNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 426 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::ShowSuccessNotification(const FText & Message)
```

AST · строки 426–444

```
428 Если (!FSlateApplication::IsInitialized())
430   Завершает вызов без значения
433 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
434 Объявляет — FNotificationInfo Info(Message);
435 Записывает в Info.bFireAndForget значение true
436 Записывает в Info.ExpireDuration значение 3.0f
437 Записывает в Info.bUseLargeFont значение false
439 Объявляет — TSharedPtr<SNotificationItem> Item = NotificationManager.AddNotification(Info);
440 Если (Item.IsValid())
442   Вызывает Item->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-159521"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::ShowErrorNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 446 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::ShowErrorNotification(const FText & Message)
```

AST · строки 446–464

```
448 Если (!FSlateApplication::IsInitialized())
450   Завершает вызов без значения
453 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
454 Объявляет — FNotificationInfo Info(Message);
455 Записывает в Info.bFireAndForget значение true
456 Записывает в Info.ExpireDuration значение 5.0f
457 Записывает в Info.bUseLargeFont значение false
459 Объявляет — TSharedPtr<SNotificationItem> Item = NotificationManager.AddNotification(Info);
460 Если (Item.IsValid())
462   Вызывает Item->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-159522"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::OnSandboxLoaded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.cpp, строка 466 · function

```
void UE::SandboxedEditing::FStartupBehaviorHandler::OnSandboxLoaded()
```

AST · строки 466–488

```
468 Если (!SandboxModel->HasActiveSandbox())
470   Завершает вызов без значения
473 Объявляет — FString CurrentPath = SandboxModel->GetActiveSandboxPath();
474 Объявляет — USandboxedEditingSettings* Settings = USandboxedEditingSettings::Get();
476 Если (!Settings)
478   Завершает вызов без значения
482 Если (Settings->LastUsedSandboxPath != CurrentPath)
484   Записывает в Settings->LastUsedSandboxPath значение CurrentPath
485   Вызывает Settings->SaveConfig()
486   Вызывает UE_LOGF(LogSandboxedEditing, Verbose, "Updated last used sandbox path: %ls", *CurrentPath)
```

<a id="sym-159523"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::FStartupBehaviorHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 27 · prototype

```
UE::SandboxedEditing::FStartupBehaviorHandler::FStartupBehaviorHandler(const TSharedRef<FSandboxSystemModel> & InModel)
```

[Разбор связанной реализации](symbols-0160.md#sym-159506)

Комментарий исходника

```
Constructor - registers for editor initialization and sandbox load events
@param InModel The sandbox system model to use for operations
```

<a id="sym-159524"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::~FStartupBehaviorHandler

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 30 · prototype

```
UE::SandboxedEditing::FStartupBehaviorHandler::~FStartupBehaviorHandler()
```

[Разбор связанной реализации](symbols-0160.md#sym-159507)

Комментарий исходника

```
Destructor - unregisters all delegates
```

<a id="sym-159525"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::OnEditorInitialized

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 35 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::OnEditorInitialized(double Duration)
```

[Разбор связанной реализации](symbols-0160.md#sym-159508)

Комментарий исходника

```
Called when the editor has fully initialized and is ready
```

<a id="sym-159526"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::ExecuteStartupBehavior

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 38 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::ExecuteStartupBehavior()
```

[Разбор связанной реализации](symbols-0160.md#sym-159511)

Комментарий исходника

```
Reads settings and executes the appropriate startup behavior
```

<a id="sym-159527"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandleDoNothing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 42 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::HandleDoNothing()
```

[Разбор связанной реализации](symbols-0160.md#sym-159512)

Комментарий исходника

```
Does nothing - default behavior
```

<a id="sym-159528"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandlePromptToJoin

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 45 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::HandlePromptToJoin()
```

[Разбор связанной реализации](symbols-0160.md#sym-159513)

Комментарий исходника

```
Shows a prompt with options to create new, join previous, or skip
```

<a id="sym-159529"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandleCreateNewSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 48 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::HandleCreateNewSandbox()
```

[Разбор связанной реализации](symbols-0160.md#sym-159515)

Комментарий исходника

```
Automatically creates a new sandbox using the template name
```

<a id="sym-159530"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::HandleJoinPreviousSandbox

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 51 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::HandleJoinPreviousSandbox()
```

[Разбор связанной реализации](symbols-0160.md#sym-159516)

Комментарий исходника

```
Automatically loads the most recently used sandbox
```

<a id="sym-159531"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::TryGetStartupBehaviorFromCommandLine

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 59 · prototype

```
bool UE::SandboxedEditing::FStartupBehaviorHandler::TryGetStartupBehaviorFromCommandLine(ESandboxStartupBehavior & OutBehavior) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159509)

Комментарий исходника

```
Parses command line override for startup behavior
@param OutBehavior If command line override is present, this will be set
@return True if command line override was found, false otherwise
```

<a id="sym-159532"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::TryGetNameTemplateFromCommandLine

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 66 · prototype

```
bool UE::SandboxedEditing::FStartupBehaviorHandler::TryGetNameTemplateFromCommandLine(FString & OutTemplate) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159510)

Комментарий исходника

```
Parses command line override for sandbox name template
@param OutTemplate If command line override is present, this will be set
@return True if command line override was found, false otherwise
```

<a id="sym-159533"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::ResolveNamingTokens

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 74 · prototype

```
FString UE::SandboxedEditing::FStartupBehaviorHandler::ResolveNamingTokens(const FString & Template)
```

[Разбор связанной реализации](symbols-0160.md#sym-159517)

Комментарий исходника

```
Resolves naming tokens in a template string using the NamingTokens plugin
@param Template The template string with tokens like {yyyy}, {mm}, {dd}, {user}
@return The resolved string with tokens replaced, or a fallback if resolution fails
```

<a id="sym-159534"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::FallbackToTimestamp

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 80 · prototype

```
FString UE::SandboxedEditing::FStartupBehaviorHandler::FallbackToTimestamp()
```

[Разбор связанной реализации](symbols-0160.md#sym-159518)

Комментарий исходника

```
Generates a fallback sandbox name using timestamp when NamingTokens fails
@return A timestamp-based sandbox name like "Sandbox_2026_03_27_1435"
```

<a id="sym-159535"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::GenerateUniqueSandboxName

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 87 · prototype

```
FString UE::SandboxedEditing::FStartupBehaviorHandler::GenerateUniqueSandboxName(const FString & BaseName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159519)

Комментарий исходника

```
Generates a unique sandbox name by auto-incrementing if the base name exists
@param BaseName The desired base name
@return A unique name (BaseName, BaseName_1, BaseName_2, etc.)
```

<a id="sym-159536"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::ShowSuccessNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 93 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::ShowSuccessNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0160.md#sym-159520)

Комментарий исходника

```
Shows a success notification
@param Message The message to display
```

<a id="sym-159537"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::ShowErrorNotification

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 99 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::ShowErrorNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0160.md#sym-159521)

Комментарий исходника

```
Shows an error notification
@param Message The error message to display
```

<a id="sym-159538"></a>

## UE::SandboxedEditing::FStartupBehaviorHandler::OnSandboxLoaded

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Framework/StartupBehavior/StartupBehaviorHandler.h, строка 106 · prototype

```
void UE::SandboxedEditing::FStartupBehaviorHandler::OnSandboxLoaded()
```

[Разбор связанной реализации](symbols-0160.md#sym-159522)

Комментарий исходника

```
Called whenever a sandbox is loaded (manual or automatic)
Updates LastUsedSandboxPath in settings
```

<a id="sym-159539"></a>

## UE::SandboxedEditing::GlobalSettingsDetail::GetDirectoryPath

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/GlobalSandboxedEditingEditorSettings.cpp, строка 10 · function

```
FString UE::SandboxedEditing::GlobalSettingsDetail::GetDirectoryPath(const FString & InPath)
```

AST · строки 10–18

```
12 Объявляет — FString NormalizedPath = InPath;
13 Вызывает FPaths::NormalizeDirectoryName(NormalizedPath)
14 Объявляет — const bool bIsDirectoryPath = FPaths::GetExtension(NormalizedPath).IsEmpty();
15 Возвращает bIsDirectoryPath ? NormalizedPath : FPaths::GetPath(NormalizedPath)
```

<a id="sym-159540"></a>

## UGlobalSandboxedEditingEditorSettings::SetDefaultExportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/GlobalSandboxedEditingEditorSettings.cpp, строка 21 · function

```
void UGlobalSandboxedEditingEditorSettings::SetDefaultExportDirectory(const FString & InPath)
```

AST · строки 21–29

```
23 Объявляет — FString DirectoryPath = UE::SandboxedEditing::GlobalSettingsDetail::GetDirectoryPath(InPath);
24 Если (DirectoryPath != DefaultExportDirectory)
26   Записывает в DefaultExportDirectory значение MoveTemp(DirectoryPath)
27   Вызывает SaveConfig()
```

<a id="sym-159541"></a>

## UGlobalSandboxedEditingEditorSettings::SetDefaultImportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/GlobalSandboxedEditingEditorSettings.cpp, строка 31 · function

```
void UGlobalSandboxedEditingEditorSettings::SetDefaultImportDirectory(const FString & InPath)
```

AST · строки 31–39

```
33 Объявляет — FString DirectoryPath = UE::SandboxedEditing::GlobalSettingsDetail::GetDirectoryPath(InPath);
34 Если (DirectoryPath != DefaultImportDirectory)
36   Записывает в DefaultImportDirectory значение MoveTemp(DirectoryPath)
37   Вызывает SaveConfig()
```

<a id="sym-159542"></a>

## UGlobalSandboxedEditingEditorSettings::Get

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/GlobalSandboxedEditingEditorSettings.h, строка 15 · function

```
UGlobalSandboxedEditingEditorSettings * UGlobalSandboxedEditingEditorSettings::Get()
```

AST · строки 15–15

```
15 Возвращает GetMutableDefault<UGlobalSandboxedEditingEditorSettings>()
```

<a id="sym-159543"></a>

## UGlobalSandboxedEditingEditorSettings::GetDefaultExportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/GlobalSandboxedEditingEditorSettings.h, строка 18 · function

```
const FString & UGlobalSandboxedEditingEditorSettings::GetDefaultExportDirectory() const
```

Границы Ctags · строки 18–18

```
18 Возвращает DefaultExportDirectory
```

<a id="sym-159544"></a>

## UGlobalSandboxedEditingEditorSettings::SetDefaultExportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/GlobalSandboxedEditingEditorSettings.h, строка 20 · prototype

```
void UGlobalSandboxedEditingEditorSettings::SetDefaultExportDirectory(const FString & InPath)
```

[Разбор связанной реализации](symbols-0160.md#sym-159540)

Комментарий исходника

```
@param InPath Path to directory or file. In case of file, the directory will be extracted and set.
```

<a id="sym-159545"></a>

## UGlobalSandboxedEditingEditorSettings::GetDefaultImportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/GlobalSandboxedEditingEditorSettings.h, строка 23 · function

```
const FString & UGlobalSandboxedEditingEditorSettings::GetDefaultImportDirectory() const
```

Границы Ctags · строки 23–23

```
23 Возвращает DefaultImportDirectory
```

<a id="sym-159546"></a>

## UGlobalSandboxedEditingEditorSettings::SetDefaultImportDirectory

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/GlobalSandboxedEditingEditorSettings.h, строка 25 · prototype

```
void UGlobalSandboxedEditingEditorSettings::SetDefaultImportDirectory(const FString & InPath)
```

[Разбор связанной реализации](symbols-0160.md#sym-159541)

Комментарий исходника

```
@param InPath Path to directory or file. In case of file, the directory will be extracted and set.
```

<a id="sym-159547"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/LogSandboxedEditing.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogSandboxedEditing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-159548"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/LogSandboxedEditing.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSandboxedEditing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-159549"></a>

## UE::SandboxedEditing::RegisterSettings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxEditingModule.cpp, строка 19 · function

```
void UE::SandboxedEditing::RegisterSettings()
```

AST · строки 19–30

```
21 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
22 Если (SettingsModule != nullptr)
24   Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings( "Project", "Plugins", "Sandbox", LOCTEXT("SandboxFileEditingSettings", "Sandbox Editing"), LOCTEXT("SandboxFileEditingSettingsDescription", "Configure the sandboxed editing settings."), USandboxedEditingSettings::Get());
```

<a id="sym-159550"></a>

## UE::SandboxedEditing::UnregisterSettings

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxEditingModule.cpp, строка 31 · function

```
void UE::SandboxedEditing::UnregisterSettings()
```

AST · строки 31–37

```
33 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
35   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Sandbox")
```

<a id="sym-159551"></a>

## UE::SandboxedEditing::FSandboxEditingModule::StartupModule

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxEditingModule.cpp, строка 39 · function

```
void UE::SandboxedEditing::FSandboxEditingModule::StartupModule()
```

AST · строки 39–54

```
41 Вызывает FSandboxedEditingStyle::Get()
43 Вызывает FBrowserCommands::Register()
44 Вызывает FFileStateCommands::Register()
46 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this] { if (FSlateApplication::IsInitialized() && GIsEditor) { EditingApp = MakeUnique<FSandboxedEditingApp>(); RegisterSettings(); } })
```

<a id="sym-159552"></a>

## UE::SandboxedEditing::FSandboxEditingModule::StartupModule::__anon094e73130102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxEditingModule.cpp, строка 47 · function

```
UE::SandboxedEditing::FSandboxEditingModule::StartupModule::__anon094e73130102
```

Лямбда AST · строки 47–53

```
46 Захват лямбды — [this]
48 Если (FSlateApplication::IsInitialized() && GIsEditor)
50   Записывает в EditingApp значение MakeUnique<FSandboxedEditingApp>()
51   Вызывает RegisterSettings()
```

<a id="sym-159553"></a>

## UE::SandboxedEditing::FSandboxEditingModule::ShutdownModule

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxEditingModule.cpp, строка 57 · function

```
void UE::SandboxedEditing::FSandboxEditingModule::ShutdownModule()
```

AST · строки 57–64

```
59 Вызывает EditingApp.Reset()
60 Вызывает UnregisterSettings()
62 Вызывает FBrowserCommands::Unregister()
63 Вызывает FFileStateCommands::Unregister()
```

<a id="sym-159554"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxEditingModule.cpp, строка 69 · prototype

```
IMPLEMENT_MODULE(UE::SandboxedEditing::FSandboxEditingModule,SandboxedEditing)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-159555"></a>

## UE::SandboxedEditing::FSandboxEditingModule::StartupModule

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxEditingModule.h, строка 15 · prototype

```
void UE::SandboxedEditing::FSandboxEditingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0160.md#sym-159551)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-159556"></a>

## UE::SandboxedEditing::FSandboxEditingModule::ShutdownModule

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxEditingModule.h, строка 16 · prototype

```
void UE::SandboxedEditing::FSandboxEditingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0160.md#sym-159553)

<a id="sym-159557"></a>

## UE::SandboxedEditing::Private::DoesPathOverlapProjectContent

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingSettings.cpp, строка 16 · function

```
bool UE::SandboxedEditing::Private::DoesPathOverlapProjectContent(const FString & InProposedPath,FString & OutNormalizedContentDir)
```

AST · строки 16–33

```
18 Объявляет — FString NormalizedProposed = InProposedPath;
19 Вызывает FPaths::NormalizeDirectoryName(NormalizedProposed)
20 Записывает в NormalizedProposed значение FPaths::ConvertRelativePathToFull(NormalizedProposed)
22 Записывает в OutNormalizedContentDir значение FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir())
23 Вызывает FPaths::NormalizeDirectoryName(OutNormalizedContentDir)
25 Если (FPaths::IsSamePath(NormalizedProposed, OutNormalizedContentDir))
27   Возвращает true
31 Возвращает FPaths::IsUnderDirectory(NormalizedProposed, OutNormalizedContentDir) || FPaths::IsUnderDirectory(OutNormalizedContentDir, NormalizedProposed)
```

<a id="sym-159558"></a>

## USandboxedEditingSettings::PostEditChangeProperty

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingSettings.cpp, строка 36 · function

```
void USandboxedEditingSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 36–70

```
38 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
40 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(USandboxedEditingSettings, CustomSandboxStorageDirectory))
42   Если (!CustomSandboxStorageDirectory.Path.IsEmpty())
44     Объявляет — FString ContentDir;
45     Если (UE::SandboxedEditing::Private::DoesPathOverlapProjectContent(CustomSandboxStorageDirectory.Path, ContentDir))
47       Вызывает UE_LOG(LogSandboxedEditing, Warning, TEXT("Rejected custom sandbox storage directory '%s' because it overlaps with the project content directory '%s'."), *CustomSandboxStorageDirectory.Path, *ContentDir)
51       Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("OverlapsContentDir", "The sandbox storage directory cannot be inside, or contain, the project's Content directory.\n\n" "Selected: {0}\nContent directory: {1}\n\n" "Please choose a directory outside of the project Content folder."), FText::FromString(CustomSandboxStorageDirectory.Path), FText::FromString(ContentDir)), LOCTEXT("InvalidSandboxStorageDirectory", "Invalid Sandbox Storage Directory"))
62       Вызывает CustomSandboxStorageDirectory.Path.Reset()
63       Вызывает SaveConfig()
64       Завершает вызов без значения
68   Вызывает OnCustomDirectoryChanged.Broadcast()
```

<a id="sym-159559"></a>

## USandboxedEditingSettings::Get

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingSettings.h, строка 39 · function

```
USandboxedEditingSettings * USandboxedEditingSettings::Get()
```

AST · строки 39–39

```
39 Возвращает GetMutableDefault<USandboxedEditingSettings>()
```

<a id="sym-159560"></a>

## USandboxedEditingSettings::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingSettings.h, строка 41 · prototype

```
USandboxedEditingSettings::DECLARE_MULTICAST_DELEGATE(FOnCustomDirectoryChanged)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCustomDirectoryChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-159561"></a>

## USandboxedEditingSettings::PostEditChangeProperty

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingSettings.h, строка 45 · prototype

```
void USandboxedEditingSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0160.md#sym-159558)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-159562"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::Get

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.cpp, строка 11 · function

```
FSandboxedEditingStyle & UE::SandboxedEditing::FSandboxedEditingStyle::Get()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FSandboxedEditingStyle Style;
14 Возвращает Style
```

<a id="sym-159563"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::FSandboxedEditingStyle

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.cpp, строка 17 · function

```
UE::SandboxedEditing::FSandboxedEditingStyle::FSandboxedEditingStyle()
```

AST · строки 17–29

```
18 Инициализирует — : FSlateStyleSet("SandboxedEditingStyle")
20 Объявляет — const FString PluginContentDir = FPaths::EnginePluginsDir() / TEXT("Developer") / TEXT("Sandbox") / TEXT("SandboxedEditing") / TEXT("Content");
21 Объявляет — const FString EngineEditorSlateDir = FPaths::EngineContentDir() / TEXT("Editor") / TEXT("Slate");
22 Вызывает SetContentRoot(PluginContentDir)
23 Вызывает SetCoreContentRoot(EngineEditorSlateDir)
25 Вызывает RegisterBrowserStyle()
26 Вызывает RegisterSharedStyle()
28 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-159564"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::~FSandboxedEditingStyle

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.cpp, строка 31 · function

```
UE::SandboxedEditing::FSandboxedEditingStyle::~FSandboxedEditingStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-159565"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::RegisterBrowserStyle

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.cpp, строка 36 · function

```
void UE::SandboxedEditing::FSandboxedEditingStyle::RegisterBrowserStyle()
```

AST · строки 36–77

```
38 Объявляет — const FLinearColor IconColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f));
39 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
42 Вызывает Set("SandboxedEditing.Browser.Icon", new IMAGE_BRUSH_SVG("SandboxBrowserIcon_24", Icon24x24, IconColorAndOpacity))
43 Вызывает Set("SandboxedEditing.Browser.NewSandbox", new IMAGE_BRUSH_SVG("NewSandbox_24", Icon24x24, IconColorAndOpacity))
44 Вызывает Set("SandboxedEditing.Browser.DeleteSandbox", new IMAGE_BRUSH("DeleteSandbox_48", Icon24x24, IconColorAndOpacity))
45 Вызывает Set("SandboxedEditing.Browser.LeaveSandbox", new IMAGE_BRUSH("LeaveSandbox_48", Icon24x24, IconColorAndOpacity))
46 Вызывает Set("SandboxedEditing.Browser.ExportSandboxes", new FSlateBrush(*FAppStyle::Get().GetBrush("Icons.Export")))
47 Вызывает Set("SandboxedEditing.Browser.ImportSandboxes", new FSlateBrush(*FAppStyle::Get().GetBrush("Icons.Import")))
50 Вызывает Set("Browser.ExportSandboxes", new FSlateBrush(*FAppStyle::Get().GetBrush("Icons.Export")))
51 Вызывает Set("Browser.ImportSandboxes", new FSlateBrush(*FAppStyle::Get().GetBrush("Icons.Import")))
53 Вызывает Set("FileState.BrowseToAsset", new FSlateBrush(*FAppStyle::Get().GetBrush("SystemWideCommands.FindInContentBrowser")))
54 Вызывает Set("FileState.ShowRootInExplorer", new FSlateBrush(*FAppStyle::Get().GetBrush("SystemWideCommands.FindInContentBrowser")))
55 Вызывает Set("FileState.ShowFileInExplorer", new FSlateBrush(*FAppStyle::Get().GetBrush("SystemWideCommands.FindInContentBrowser")))
58 Вызывает Set("SandboxedEditing.Browser.RowPadding", FMargin(0.f, 4.f))
59 Вызывает Set("SandboxedEditing.Browser.NameColumn.Padding", FMargin(16.f, 0.f, 0.f, 0.f))
60 Вызывает Set("SandboxedEditing.Browser.NameColumn.FillWidth", 2.f)
61 Вызывает Set("SandboxedEditing.Browser.DescriptionColumn.Padding", FMargin(8.f, 0.f, 0.f, 0.f))
62 Вызывает Set("SandboxedEditing.Browser.DescriptionColumn.FillWidth", 3.f)
63 Вызывает Set("SandboxedEditing.Browser.VersionColumn.Padding", FMargin(8.f, 0.f, 0.f, 0.f))
64 Вызывает Set("SandboxedEditing.Browser.VersionColumn.FillWidth", 1.f)
65 Вызывает Set("SandboxedEditing.Browser.LastModifiedColumn.Padding", FMargin(8.f, 0.f, 0.f, 0.f))
66 Вызывает Set("SandboxedEditing.Browser.LastModifiedColumn.FillWidth", 1.f)
68 Вызывает Set("SandboxedEditing.FileActions.RowPadding", FMargin(0.f, 4.f))
69 Вызывает Set("SandboxedEditing.FileActions.PathColumn.Padding", FMargin(8.f, 0.f, 0.f, 0.f))
70 Вызывает Set("SandboxedEditing.FileActions.PathColumn.FillWidth", 2.f)
71 Вызывает Set("SandboxedEditing.FileActions.PersistCheckbox.Padding", FMargin(2.f, 0.f, 0.f, 0.f))
72 Вызывает Set("SandboxedEditing.FileActions.PersistCheckbox.FixedWidth", 23.f)
73 Вызывает Set("SandboxedEditing.FileActions.FileActionColumn.Padding", FMargin(0.f, 0.f, 0.f, 0.f))
74 Вызывает Set("SandboxedEditing.FileActions.FileActionColumn.FixedWidth", 23.f)
75 Вызывает Set("SandboxedEditing.FileActions.TimestampColumn.Padding", FMargin(8.f, 0.f, 0.f, 0.f))
76 Вызывает Set("SandboxedEditing.FileActions.TimestampColumn.FillWidth", 200.f)
```

<a id="sym-159566"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::RegisterSharedStyle

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.cpp, строка 79 · function

```
void UE::SandboxedEditing::FSandboxedEditingStyle::RegisterSharedStyle()
```

AST · строки 79–82

```
80 Пустое тело функции.
```

<a id="sym-159567"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::Get

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.h, строка 17 · prototype

```
FSandboxedEditingStyle & UE::SandboxedEditing::FSandboxedEditingStyle::Get()
```

[Разбор связанной реализации](symbols-0160.md#sym-159562)

<a id="sym-159568"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::FSandboxedEditingStyle

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.h, строка 19 · prototype

```
UE::SandboxedEditing::FSandboxedEditingStyle::FSandboxedEditingStyle()
```

[Разбор связанной реализации](symbols-0160.md#sym-159563)

<a id="sym-159569"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::RegisterBrowserStyle

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.h, строка 24 · prototype

```
void UE::SandboxedEditing::FSandboxedEditingStyle::RegisterBrowserStyle()
```

[Разбор связанной реализации](symbols-0160.md#sym-159565)

<a id="sym-159570"></a>

## UE::SandboxedEditing::FSandboxedEditingStyle::RegisterSharedStyle

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/SandboxedEditingStyle.h, строка 25 · prototype

```
void UE::SandboxedEditing::FSandboxedEditingStyle::RegisterSharedStyle()
```

[Разбор связанной реализации](symbols-0160.md#sym-159566)

<a id="sym-159571"></a>

## UE::SandboxedEditing::MakeIconButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::MakeIconButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility)
```

AST · строки 22–43

```
30 Возвращает SNew(SButton) .OnClicked(OnClicked) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ToolTipText(Tooltip) .Visibility(Visibility) .IsEnabled(EnabledAttribute) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(Icon) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-159572"></a>

## UE::SandboxedEditing::MakePrimaryButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 45 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::MakePrimaryButton(const TAttribute<FText> & Label,const TAttribute<FText> & Tooltip,const TAttribute<const FSlateBrush * > & Icon,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility)
```

AST · строки 45–61

```
54 Возвращает SNew(SPrimaryButton) .Icon(Icon) .ToolTipText(Tooltip) .IsEnabled(EnabledAttribute) .OnClicked(OnClicked) .Visibility(Visibility) .Text(Label)
```

<a id="sym-159573"></a>

## UE::SandboxedEditing::MakeIconButtonByCommand

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 63 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::MakeIconButtonByCommand(const TAttribute<const FSlateBrush * > & Icon,const TSharedPtr<FUICommandList> & InCommandList,const TSharedPtr<FUICommandInfo> & InCommand,const TAttribute<FText> & OverrideTooltip,const TAttribute<EVisibility> & Visibility)
```

AST · строки 63–89

```
71 Возвращает MakeIconButton( Icon, OverrideTooltip.IsBound() || OverrideTooltip.IsSet() ? OverrideTooltip : InCommand->GetDescription(), TAttribute<bool>::CreateLambda([InCommandList, InCommand] { const FUIAction* Action = InCommandList->GetActionForCommand(InCommand); return Action && Action->CanExecute(); }), FOnClicked::CreateLambda([InCommandList, InCommand] { if (const FUIAction* Action = InCommandList->GetActionForCommand(InCommand)) { Action->Execute(); } return FReply::Handled(); }), Visibility )
```

<a id="sym-159574"></a>

## UE::SandboxedEditing::MakeIconButtonByCommand::__anon4226c00f0102

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 75 · function

```
UE::SandboxedEditing::MakeIconButtonByCommand::__anon4226c00f0102
```

Лямбда AST · строки 75–78

```
74 Захват лямбды — [InCommandList, InCommand]
76 Объявляет — const FUIAction* Action = InCommandList->GetActionForCommand(InCommand);
77 Возвращает Action && Action->CanExecute()
```

<a id="sym-159575"></a>

## UE::SandboxedEditing::MakeIconButtonByCommand::__anon4226c00f0202

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 80 · function

```
UE::SandboxedEditing::MakeIconButtonByCommand::__anon4226c00f0202
```

Лямбда AST · строки 80–86

```
79 Захват лямбды — [InCommandList, InCommand]
81 Если (const FUIAction* Action = InCommandList->GetActionForCommand(InCommand))
83   Вызывает Action->Execute()
85 Возвращает FReply::Handled()
```

<a id="sym-159576"></a>

## UE::SandboxedEditing::MakePrimaryButtonByCommand

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 91 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::MakePrimaryButtonByCommand(const TSharedPtr<FUICommandList> & InCommandList,const TSharedPtr<FUICommandInfo> & InCommand,const TAttribute<FText> & InLabel,const TAttribute<FText> & InOverrideTooltip,const TAttribute<const FSlateBrush * > & InIcon,const TAttribute<EVisibility> & Visibility)
```

AST · строки 91–119

```
100 Возвращает MakePrimaryButton( InLabel, InOverrideTooltip.IsBound() || InOverrideTooltip.IsSet() ? InOverrideTooltip : InCommand->GetDescription(), InIcon, TAttribute<bool>::CreateLambda([InCommandList, InCommand] { const FUIAction* Action = InCommandList->GetActionForCommand(InCommand); return Action && Action->CanExecute(); }), FOnClicked::CreateLambda([InCommandList, InCommand] { if (const FUIAction* Action = InCommandList->GetActionForCommand(InCommand)) { Action->Execute(); } return FReply::Handled(); }), Visibility )
```

<a id="sym-159577"></a>

## UE::SandboxedEditing::MakePrimaryButtonByCommand::__anon4226c00f0302

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 105 · function

```
UE::SandboxedEditing::MakePrimaryButtonByCommand::__anon4226c00f0302
```

Лямбда AST · строки 105–108

```
104 Захват лямбды — [InCommandList, InCommand]
106 Объявляет — const FUIAction* Action = InCommandList->GetActionForCommand(InCommand);
107 Возвращает Action && Action->CanExecute()
```

<a id="sym-159578"></a>

## UE::SandboxedEditing::MakePrimaryButtonByCommand::__anon4226c00f0402

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 110 · function

```
UE::SandboxedEditing::MakePrimaryButtonByCommand::__anon4226c00f0402
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — [InCommandList, InCommand]
111 Если (const FUIAction* Action = InCommandList->GetActionForCommand(InCommand))
113   Вызывает Action->Execute()
115 Возвращает FReply::Handled()
```

<a id="sym-159579"></a>

## UE::SandboxedEditing::MakePositiveActionButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 121 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::MakePositiveActionButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility)
```

AST · строки 121–135

```
129 Возвращает SNew(SPositiveActionButton) .OnClicked(OnClicked) .ToolTipText(Tooltip) .Visibility(Visibility) .IsEnabled(EnabledAttribute) .Icon(Icon)
```

<a id="sym-159580"></a>

## UE::SandboxedEditing::MakeNegativeActionButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 137 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::MakeNegativeActionButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility)
```

AST · строки 137–151

```
145 Возвращает SNew(SNegativeActionButton) .OnClicked(OnClicked) .ToolTipText(Tooltip) .Visibility(Visibility) .IsEnabled(EnabledAttribute) .Icon(Icon)
```

<a id="sym-159581"></a>

## UE::SandboxedEditing::CreateOpenSettingsButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 153 · function

```
TSharedRef<SWidget> UE::SandboxedEditing::CreateOpenSettingsButton()
```

AST · строки 153–168

```
155 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked_Lambda([]() { FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "Sandbox"); return FReply::Handled(); }) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) ]
```

<a id="sym-159582"></a>

## UE::SandboxedEditing::CreateOpenSettingsButton::__anon4226c00f0502

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.cpp, строка 158 · function

```
UE::SandboxedEditing::CreateOpenSettingsButton::__anon4226c00f0502()
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — []
159 Вызывает FModuleManager::GetModulePtr<ISettingsModule>("Settings")->ShowViewer("Project", "Plugins", "Sandbox")
160 Возвращает FReply::Handled()
```

<a id="sym-159583"></a>

## UE::SandboxedEditing::MakeIconButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.h, строка 19 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::MakeIconButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

[Разбор связанной реализации](symbols-0160.md#sym-159571)

Комментарий исходника

```
Makes an action button that only contains an icon.
```

<a id="sym-159584"></a>

## UE::SandboxedEditing::MakePrimaryButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::MakePrimaryButton(const TAttribute<FText> & Label,const TAttribute<FText> & Tooltip,const TAttribute<const FSlateBrush * > & Icon,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

[Разбор связанной реализации](symbols-0160.md#sym-159572)

Комментарий исходника

```
Makes primary action button with a label.
```

<a id="sym-159585"></a>

## UE::SandboxedEditing::MakeIconButtonByCommand

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::MakeIconButtonByCommand(const TAttribute<const FSlateBrush * > & Icon,const TSharedPtr<FUICommandList> & InCommandList,const TSharedPtr<FUICommandInfo> & InCommand,const TAttribute<FText> & OverrideTooltip={},const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

[Разбор связанной реализации](symbols-0160.md#sym-159573)

Комментарий исходника

```
Overload that determines the IsEnabled and OnClicked parameters from the command list.
```

<a id="sym-159586"></a>

## UE::SandboxedEditing::MakePrimaryButtonByCommand

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::MakePrimaryButtonByCommand(const TSharedPtr<FUICommandList> & InCommandList,const TSharedPtr<FUICommandInfo> & InCommand,const TAttribute<FText> & InLabel,const TAttribute<FText> & InOverrideTooltip={},const TAttribute<const FSlateBrush * > & InIcon={},const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

[Разбор связанной реализации](symbols-0160.md#sym-159576)

Комментарий исходника

```
Overload that determines the IsEnabled and OnClicked parameters from the command list.
```

<a id="sym-159587"></a>

## UE::SandboxedEditing::MakePositiveActionButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.h, строка 58 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::MakePositiveActionButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

[Разбор связанной реализации](symbols-0160.md#sym-159579)

Комментарий исходника

```
Makes a positive action button that only contains an icon
```

<a id="sym-159588"></a>

## UE::SandboxedEditing::MakeNegativeActionButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.h, строка 67 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::MakeNegativeActionButton(const TAttribute<const FSlateBrush * > & Icon,const TAttribute<FText> & Tooltip,const TAttribute<bool> & EnabledAttribute,const FOnClicked & OnClicked,const TAttribute<EVisibility> & Visibility=EVisibility::Visible)
```

[Разбор связанной реализации](symbols-0160.md#sym-159580)

Комментарий исходника

```
Makes a negative action button that only contains an icon
```

<a id="sym-159589"></a>

## UE::SandboxedEditing::CreateOpenSettingsButton

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Private/Utils/WidgetUtils.h, строка 76 · prototype

```
TSharedRef<SWidget> UE::SandboxedEditing::CreateOpenSettingsButton()
```

[Разбор связанной реализации](symbols-0160.md#sym-159581)

Комментарий исходника

```
@return A gear button that opens the plugin settings for Sandboxed Editing.
```

<a id="sym-159590"></a>

## UE::SandboxedEditing::ISandboxedEditingModule::Get

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Public/ISandboxEditingModule.h, строка 20 · function

```
ISandboxedEditingModule & UE::SandboxedEditing::ISandboxedEditingModule::Get()
```

Границы Ctags · строки 20–20

```
20 Возвращает FModuleManager::LoadModuleChecked<ISandboxedEditingModule>("SandboxedEditing")
```

<a id="sym-159591"></a>

## UE::SandboxedEditing::ISandboxedEditingModule::IsAvailable

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/Public/ISandboxEditingModule.h, строка 27 · function

```
bool UE::SandboxedEditing::ISandboxedEditingModule::IsAvailable()
```

AST · строки 27–27

```
27 Возвращает FModuleManager::Get().IsModuleLoaded("SandboxedEditing")
```

<a id="sym-159592"></a>

## UShaderAuditEditorSubsystem::Initialize

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Internal/ShaderAuditEditorSubsystem.h, строка 19 · prototype

```
void UShaderAuditEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0160.md#sym-159596)

Комментарий исходника

```
UEditorSubsystem
```

<a id="sym-159593"></a>

## UShaderAuditEditorSubsystem::Deinitialize

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Internal/ShaderAuditEditorSubsystem.h, строка 20 · prototype

```
void UShaderAuditEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0160.md#sym-159597)

<a id="sym-159594"></a>

## UShaderAuditEditorSubsystem::GetSessions

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Internal/ShaderAuditEditorSubsystem.h, строка 22 · prototype

```
const TArray<TSharedPtr<FShaderAuditSession>> & UShaderAuditEditorSubsystem::GetSessions() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159598)

<a id="sym-159595"></a>

## UShaderAuditEditorSubsystem::OnSessionLoaded

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Internal/ShaderAuditEditorSubsystem.h, строка 23 · prototype

```
FOnShaderSHKFileLoaded & UShaderAuditEditorSubsystem::OnSessionLoaded()
```

[Разбор связанной реализации](symbols-0160.md#sym-159599)

<a id="sym-159596"></a>

## UShaderAuditEditorSubsystem::Initialize

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditEditorSubsystem.cpp, строка 5 · function

```
void UShaderAuditEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление UEditorSubsystem::Initialize с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает UEditorSubsystem::Initialize(Collection)
```

<a id="sym-159597"></a>

## UShaderAuditEditorSubsystem::Deinitialize

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditEditorSubsystem.cpp, строка 10 · function

```
void UShaderAuditEditorSubsystem::Deinitialize()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-159598"></a>

## UShaderAuditEditorSubsystem::GetSessions

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditEditorSubsystem.cpp, строка 14 · function

```
const TArray<TSharedPtr<FShaderAuditSession>> & UShaderAuditEditorSubsystem::GetSessions() const
```

Возвращает результат FShaderAuditSession::GetSessions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–17

```
16 Возвращает FShaderAuditSession::GetSessions()
```

<a id="sym-159599"></a>

## UShaderAuditEditorSubsystem::OnSessionLoaded

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditEditorSubsystem.cpp, строка 19 · function

```
FOnShaderSHKFileLoaded & UShaderAuditEditorSubsystem::OnSessionLoaded()
```

Границы Ctags · строки 19–22

```
21 Возвращает OnSessionLoadedDelegate
```

<a id="sym-159600"></a>

## UE::ShaderAudit::Editor::ExtendAssetContextMenu

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 41 · function

```
void UE::ShaderAudit::Editor::ExtendAssetContextMenu(FMenuBuilder & MenuBuilder,const FString & AssetPath)
```

AST · строки 41–64

```
43 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FindSimilarInstances", "Find Similar Instances..."), LOCTEXT("FindSimilarInstancesTip", "Open the similarity browser for this material's instance hierarchy"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([AssetPath]() { FMaterialValidationModule* Module = FModuleManager::GetModulePtr<FMaterialValidationModule>("MaterialValidation"); if (!Module) { return; } FString ResolveError; UMaterialInterface* LoadedInterface = UE::ShaderAudit::Utils::ResolveMaterialPath(AssetPath, &ResolveError); if (!LoadedInterface) { UE_LOG(LogShaderAudit, Warning, TEXT("FindSimilarInstances: failed to resolve '%s': %s"), *AssetPath, *ResolveError); return; } Module->OpenSimilarityBrowser(*LoadedInterface); })) )
```

<a id="sym-159601"></a>

## UE::ShaderAudit::Editor::ExtendAssetContextMenu::__anonde334c830102

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 48 · function

```
UE::ShaderAudit::Editor::ExtendAssetContextMenu::__anonde334c830102()
```

Лямбда AST · строки 48–62

```
47 Захват лямбды — [AssetPath]
49 Объявляет — FMaterialValidationModule* Module = FModuleManager::GetModulePtr<FMaterialValidationModule>("MaterialValidation");
50 Если (!Module)
52   Завершает вызов без значения
54 Объявляет — FString ResolveError;
55 Объявляет — UMaterialInterface* LoadedInterface = UE::ShaderAudit::Utils::ResolveMaterialPath(AssetPath, &ResolveError);
56 Если (!LoadedInterface)
58   Вызывает UE_LOG(LogShaderAudit, Warning, TEXT("FindSimilarInstances: failed to resolve '%s': %s"), *AssetPath, *ResolveError)
59   Завершает вызов без значения
61 Вызывает Module->OpenSimilarityBrowser(*LoadedInterface)
```

<a id="sym-159602"></a>

## UE::ShaderAudit::Editor::OpenAssetInContentBrowser

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 66 · function

```
void UE::ShaderAudit::Editor::OpenAssetInContentBrowser(const FString & AssetPath)
```

AST · строки 66–83

```
69 Объявляет — FString PackagePath = AssetPath;
70 Объявляет — int32 DotIdx = INDEX_NONE;
71 Если (PackagePath.FindChar(TEXT('.'), DotIdx))
73   Записывает в PackagePath значение PackagePath.Left(DotIdx)
76 Объявляет — TArray<FAssetData> AssetDatas;
77 Вызывает IAssetRegistry::Get()->GetAssetsByPackageName(*PackagePath, AssetDatas)
79 Если (AssetDatas.Num() > 0)
81   Вызывает GEditor->SyncBrowserToObjects(AssetDatas)
```

<a id="sym-159603"></a>

## UE::ShaderAudit::Editor::NavigateToAsset

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 85 · function

```
void UE::ShaderAudit::Editor::NavigateToAsset(const FString & AssetPath,bool bCtrlDown)
```

AST · строки 85–97

```
87 Объявляет — const FAssetData AssetData = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>()->FindAssetData(AssetPath);
88 Если (bCtrlDown)
90   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetData.GetAsset())
92 Иначе
94   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
95   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets({ AssetData })
```

<a id="sym-159604"></a>

## UE::ShaderAudit::Editor::FetchMaterialHierarchy

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 99 · function

```
void UE::ShaderAudit::Editor::FetchMaterialHierarchy(TSharedPtr<FShaderAuditSession> Session)
```

AST · строки 99–113

```
101 Если (!Session.IsValid())
103   Завершает вызов без значения
105 Объявляет — const UE::ShaderAudit::Utils::FMaterialParentMapResult MapResult = UE::ShaderAudit::Utils::BuildMaterialParentMap(FString());
106 Объявляет — TMap<FString, FString> ParentMap;
107 Вызывает ParentMap.Reserve(MapResult.Pairs.Num())
108 Перебор — for (const UE::ShaderAudit::Utils::FMaterialParentEntry& Entry : MapResult.Pairs)
110   Вызывает ParentMap.Add(Entry.Child, Entry.Parent)
112 Вызывает Session->SetupMaterialParents(ParentMap)
```

<a id="sym-159605"></a>

## FShaderAuditEditorModule::StartupModule

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 118 · function

```
void FShaderAuditEditorModule::StartupModule()
```

AST · строки 118–126

```
120 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
121 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("ShaderAudit", FOnSpawnTab::CreateRaw(this, &FShaderAuditEditorModule::SpawnToolTab)) .SetDisplayName(LOCTEXT("ShaderAuditLabel", "Shader Audit")) .SetTooltipText(LOCTEXT("ShaderAuditTooltip", "Inspect the builds shaders to find regressions and optimize.")) .SetGroup(MenuStructure.GetToolsCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.ToggleMaterialStats.Tab"))
```

<a id="sym-159606"></a>

## FShaderAuditEditorModule::ShutdownModule

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 128 · function

```
void FShaderAuditEditorModule::ShutdownModule()
```

AST · строки 128–131

```
130 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner("ShaderAudit")
```

<a id="sym-159607"></a>

## FShaderAuditEditorModule::SpawnToolTab

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 133 · function

```
TSharedRef<SDockTab> FShaderAuditEditorModule::SpawnToolTab(const FSpawnTabArgs & Args)
```

AST · строки 133–202

```
135 Объявляет — TSharedRef<FUICommandList> CommandList = MakeShared<FUICommandList>();
136 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
138 Вызывает ToolbarBuilder.AddToolBarButton( FExecuteAction::CreateLambda([this]() { if (AuditWidget.IsValid()) { AuditWidget->ShowBrowserTab(); } }) , NAME_None , LOCTEXT("LoadSHK_Label", "Open SHK") , LOCTEXT("LoadSHK_Tooltip", "Browse NAS and cached SHK files.") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Open") )
152 Объявляет — UShaderAuditEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UShaderAuditEditorSubsystem>();
153 Вызывает check(Subsystem)
156 Объявляет — TSharedPtr<FOnSessionsChanged> SessionsChanged = MakeShared<FOnSessionsChanged>();
157 Объявляет — FDelegateHandle SessionLoadedHandle = Subsystem->OnSessionLoaded().AddLambda([SessionsChanged]() { SessionsChanged->Broadcast(); });
159 Вызывает ToolbarBuilder.AddToolBarButton( FExecuteAction::CreateLambda([this]() { if (AuditWidget.IsValid()) { AuditWidget->ShowDiffPicker(); } }) , NAME_None , LOCTEXT("Diff_Label", "Diff Sessions") , LOCTEXT("Diff_Tooltip", "Compare two loaded sessions side by side.") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Compare") )
173 Объявляет — TSharedRef<SDockTab> Tab = SNew(SDockTab).TabRole(NomadTab);
174 Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([SessionsChanged, SessionLoadedHandle](TSharedRef<SDockTab> ClosedTab) { ClosedTab->SetContent(SNullWidget::NullWidget); // destroy widget first if (UShaderAuditEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UShaderAuditEditorSubsystem>()) { Sub->OnSessionLoaded().Remove(SessionLoadedHandle); } }))
182 Вызывает Tab->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ToolbarBuilder.MakeWidget() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(AuditWidget, SShaderAuditWidget) .OnSessionsChangedEvent(SessionsChanged) .OnExtendAssetContextMenu_Static(&UE::ShaderAudit::Editor::ExtendAssetContextMenu) .OnOpenAssetInContentBrowser_Static(&UE::ShaderAudit::Editor::OpenAssetInContentBrowser) .OnNavigateToAsset_Static(&UE::ShaderAudit::Editor::NavigateToAsset) .OnFetchMaterialHierarchy_Static(&UE::ShaderAudit::Editor::FetchMaterialHierarchy) ] )
201 Возвращает Tab
```

<a id="sym-159608"></a>

## FShaderAuditEditorModule::SpawnToolTab::__anonde334c830202

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 140 · function

```
FShaderAuditEditorModule::SpawnToolTab::__anonde334c830202()
```

Лямбда AST · строки 140–145

```
139 Захват лямбды — [this]
141 Если (AuditWidget.IsValid())
143   Вызывает AuditWidget->ShowBrowserTab()
```

<a id="sym-159609"></a>

## FShaderAuditEditorModule::SpawnToolTab::__anonde334c830302

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 157 · function

```
FShaderAuditEditorModule::SpawnToolTab::__anonde334c830302()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [SessionsChanged]
157 Вызывает SessionsChanged->Broadcast()
```

<a id="sym-159610"></a>

## FShaderAuditEditorModule::SpawnToolTab::__anonde334c830402

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 161 · function

```
FShaderAuditEditorModule::SpawnToolTab::__anonde334c830402()
```

Лямбда AST · строки 161–166

```
160 Захват лямбды — [this]
162 Если (AuditWidget.IsValid())
164   Вызывает AuditWidget->ShowDiffPicker()
```

<a id="sym-159611"></a>

## FShaderAuditEditorModule::SpawnToolTab::__anonde334c830502

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditModule.cpp, строка 175 · function

```
FShaderAuditEditorModule::SpawnToolTab::__anonde334c830502(TSharedRef<SDockTab> ClosedTab)
```

Лямбда AST · строки 175–181

```
174 Захват лямбды — [SessionsChanged, SessionLoadedHandle]
176 Вызывает ClosedTab->SetContent(SNullWidget::NullWidget)
177 Если (UShaderAuditEditorSubsystem* Sub = GEditor->GetEditorSubsystem<UShaderAuditEditorSubsystem>())
179   Вызывает Sub->OnSessionLoaded().Remove(SessionLoadedHandle)
```

<a id="sym-159612"></a>

## UE::ShaderAudit::Utils::TryParseClassPath

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditUtils.cpp, строка 38 · function

```
bool UE::ShaderAudit::Utils::TryParseClassPath(const FString & ClassPath,FTopLevelAssetPath & OutPath)
```

AST · строки 38–47

```
40 Объявляет — int32 DotIdx = INDEX_NONE;
41 Если (!ClassPath.FindLastChar(TEXT('.'), DotIdx))
43   Возвращает false
45 Записывает в OutPath значение FTopLevelAssetPath(FName(ClassPath.Left(DotIdx)), FName(ClassPath.Mid(DotIdx + 1)))
46 Возвращает true
```

<a id="sym-159613"></a>

## UE::ShaderAudit::Utils::LoadMaterialResolverConfig

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditUtils.cpp, строка 49 · function

```
FMaterialResolverConfig UE::ShaderAudit::Utils::LoadMaterialResolverConfig()
```

AST · строки 49–139

```
51 Объявляет — FMaterialResolverConfig C;
52 Объявляет — const FString ConfigPath = FPaths::Combine( FPaths::ProjectDir(), TEXT("Plugins/ShaderAudit/Config/ShaderAudit.ini"));
55 Если (!FPaths::FileExists(ConfigPath))
57   Вызывает UE_LOGF(LogShaderAudit, Log, "No material resolver config at %ls (game-specific features disabled)", *ConfigPath)
59   Возвращает C
62 Объявляет — FConfigFile Config;
63 Вызывает Config.Read(ConfigPath)
66 Если (const FConfigSection* ResolverSection = Config.FindSection(TEXT("SubObjectResolver")))
68   Если (const FConfigValue* ClassVal = ResolverSection->Find(FName(TEXT("AssetUserDataClass"))))
70     Вызывает TryParseClassPath(ClassVal->GetValue(), C.AssetUserDataClassPath)
75 Если (const FConfigSection* PrimariesSection = Config.FindSection(TEXT("SubObjectPrimaries")))
77   Если (const FConfigValue* ClassVal = PrimariesSection->Find(FName(TEXT("MappingDataClass"))))
79     Вызывает TryParseClassPath(ClassVal->GetValue(), C.MappingDataClassPath)
82   Перебор — for (const TPair<FName, FConfigValue>& Pair : *PrimariesSection)
84     Если (Pair.Key != FName(TEXT("MappingDataClass")))
86       Вызывает C.SubObjectPrimaryProps.Emplace(Pair.Key.ToString(), FName(*Pair.Value.GetValue()))
92 Если (const FConfigSection* RootSection = Config.FindSection(TEXT("ShaderRootClasses")))
94   Объявляет — TArray<FString> ClassPaths;
95   Вызывает RootSection->MultiFind(FName(TEXT("Class")), ClassPaths, /*bMaintainOrder*/ true)
96   Перебор — for (const FString& ClassPath : ClassPaths)
98     Объявляет — FTopLevelAssetPath Path;
99     Если (TryParseClassPath(ClassPath, Path))
101       Вызывает C.ExtraRootClasses.Add(Path)
103     Иначе
105       Вызывает UE_LOGF(LogShaderAudit, Warning, "[ShaderRootClasses] skipping malformed class path: %ls", *ClassPath)
112 Записывает в C.bValid значение C.AssetUserDataClassPath.IsValid() || C.MappingDataClassPath.IsValid()
114 Если (C.bValid)
116   Вызывает UE_LOGF(LogShaderAudit, Display, "Loaded material resolver config from %ls", *ConfigPath)
117   Если (C.AssetUserDataClassPath.IsValid())
119     Вызывает UE_LOGF(LogShaderAudit, Display, "  SubObject resolver: %ls", *C.AssetUserDataClassPath.ToString())
122   Если (C.MappingDataClassPath.IsValid())
124     Вызывает UE_LOGF(LogShaderAudit, Display, "  SubObject primaries: %ls (%d mappings)", *C.MappingDataClassPath.ToString(), C.SubObjectPrimaryProps.Num())
127   Если (C.ExtraRootClasses.Num() > 0)
129     Вызывает UE_LOGF(LogShaderAudit, Display, "  ShaderRootClasses: %d extra class(es)", C.ExtraRootClasses.Num())
132 Иначе
134   Вызывает UE_LOGF(LogShaderAudit, Warning, "Material resolver config at %ls has no valid class paths", *ConfigPath)
138 Возвращает C
```

<a id="sym-159614"></a>

## UE::ShaderAudit::Utils::GetMaterialResolverConfig

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditUtils.cpp, строка 141 · function

```
const FMaterialResolverConfig & UE::ShaderAudit::Utils::GetMaterialResolverConfig()
```

Границы Ctags · строки 141–145

```
143 Объявляет — static FMaterialResolverConfig Instance = LoadMaterialResolverConfig();
144 Возвращает Instance
```

<a id="sym-159615"></a>

## UE::ShaderAudit::Utils::BuildMaterialParentMap

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditUtils.cpp, строка 151 · function

```
FMaterialParentMapResult UE::ShaderAudit::Utils::BuildMaterialParentMap(const FString & PathFilter)
```

AST · строки 151–322

```
153 Объявляет — FMaterialParentMapResult Result;
155 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
157 Вызывает AssetRegistry.WaitForCompletion()
161 Объявляет — TArray<FAssetData> MICAssets;
162 Вызывает AssetRegistry.GetAssetsByClass( UMaterialInstance::StaticClass()->GetClassPathName(), MICAssets, /*bSearchSubClasses*/ true)
167 Объявляет — TArray<FAssetData> RootAssets;
168 Вызывает AssetRegistry.GetAssetsByClass( UMaterial::StaticClass()->GetClassPathName(), RootAssets, /*bSearchSubClasses*/ false)
170 Перебор — for (const FTopLevelAssetPath& ExtraClass : GetMaterialResolverConfig().ExtraRootClasses)
172   Если (FindObject<UClass>(ExtraClass))
174     Вызывает AssetRegistry.GetAssetsByClass(ExtraClass, RootAssets, /*bSearchSubClasses*/ false)
178 Записывает в Result.TotalMaterialInterfaces значение MICAssets.Num() + RootAssets.Num()
179 Вызывает Result.Pairs.Reserve(Result.TotalMaterialInterfaces)
182 Объявляет — TSet<FString> KnownPackages;
183 Вызывает KnownPackages.Reserve(Result.TotalMaterialInterfaces)
185 Объявляет — static const FName ParentTagName(TEXT("Parent"));
188 Перебор — for (const FAssetData& Asset : MICAssets)
190   Объявляет — const FString PackagePath = Asset.PackageName.ToString();
192   Если (!PathFilter.IsEmpty() && !PackagePath.StartsWith(PathFilter))
194     Переходит к следующей итерации — continue;
197   Объявляет — const FAssetRegistryExportPath ParentExportPath = Asset.GetTagValueRef<FAssetRegistryExportPath>(ParentTagName);
199   Если (!ParentExportPath)
201     Операция — ++Result.MissingParentTag
202     Переходит к следующей итерации — continue;
205   Объявляет — const FString ParentPackagePath = ParentExportPath.Package.ToString();
206   Если (ParentPackagePath.IsEmpty())
208     Операция — ++Result.MissingParentTag
209     Переходит к следующей итерации — continue;
212   Объявляет — FMaterialParentEntry& Entry = Result.Pairs.AddDefaulted_GetRef();
213   Записывает в Entry.Child значение PackagePath
214   Записывает в Entry.Parent значение ParentPackagePath
215   Вызывает KnownPackages.Add(PackagePath)
216   Вызывает KnownPackages.Add(ParentPackagePath)
220 Перебор — for (const FAssetData& Asset : RootAssets)
222   Объявляет — const FString PackagePath = Asset.PackageName.ToString();
224   Если (!PathFilter.IsEmpty() && !PackagePath.StartsWith(PathFilter))
226     Переходит к следующей итерации — continue;
229   Объявляет — FMaterialParentEntry& Entry = Result.Pairs.AddDefaulted_GetRef();
230   Записывает в Entry.Child значение PackagePath
232   Вызывает KnownPackages.Add(PackagePath)
237 Объявляет — static const FName DestinationTagName(TEXT("DestinationObject"));
239 Объявляет — TArray<FAssetData> RedirectorAssets;
240 Вызывает AssetRegistry.GetAssetsByClass( UE::AssetRegistry::GetClassPathObjectRedirector(), RedirectorAssets, /*bSearchSubClasses*/ false)
243 Перебор — for (const FAssetData& Asset : RedirectorAssets)
245   Объявляет — const FString RedirectorPkg = Asset.PackageName.ToString();
247   Если (!PathFilter.IsEmpty() && !RedirectorPkg.StartsWith(PathFilter))
249     Переходит к следующей итерации — continue;
252   Объявляет — FString DestTagValue;
253   Если (!Asset.GetTagValue(DestinationTagName, DestTagValue) || DestTagValue.IsEmpty() || DestTagValue == TEXT("None"))
255     Переходит к следующей итерации — continue;
258   Объявляет — const FString CanonicalPkg = FSoftObjectPath(DestTagValue).GetLongPackageName();
259   Если (KnownPackages.Contains(CanonicalPkg))
261     Объявляет — FMaterialParentEntry& Entry = Result.Pairs.AddDefaulted_GetRef();
262     Записывает в Entry.Child значение RedirectorPkg
263     Записывает в Entry.Parent значение CanonicalPkg
269 Объявляет — const FMaterialResolverConfig& Config = GetMaterialResolverConfig();
270 Если (Config.MappingDataClassPath.IsValid())
272   Если (UClass* MappingClass = FindObject<UClass>(Config.MappingDataClassPath))
274     Объявляет — TArray<FAssetData> MappingAssets;
275     Вызывает AssetRegistry.GetAssetsByClass(Config.MappingDataClassPath, MappingAssets, /*bSearchSubClasses*/ false)
277     Объявляет — UObject* MappingInstance = MappingAssets.Num() > 0 ? MappingAssets[0].GetAsset() : nullptr;
278     Если (MappingInstance)
280       Перебор — for (const TPair<FString, FName>& PropMapping : Config.SubObjectPrimaryProps)
282         Объявляет — const FString& LeafName = PropMapping.Key;
283         Объявляет — const FName& PropName = PropMapping.Value;
285         Объявляет — FProperty* Prop = MappingClass->FindPropertyByName(PropName);
286         Объявляет — FSoftObjectProperty* SoftProp = Prop ? CastField<FSoftObjectProperty>(Prop) : nullptr;
287         Если (!SoftProp)
289           Переходит к следующей итерации — continue;
292         Объявляет — const void* ValuePtr = SoftProp->ContainerPtrToValuePtr<void>(MappingInstance);
293         Вызывает check(ValuePtr)
295         Объявляет — const FSoftObjectPath SoftPath = SoftProp->GetPropertyValue(ValuePtr).GetUniqueID();
297         Если (SoftPath.IsNull())
299           Переходит к следующей итерации — continue;
302         Объявляет — FSubObjectPrimary& Primary = Result.SubObjectPrimaries.AddDefaulted_GetRef();
303         Записывает в Primary.LeafName значение LeafName
304         Записывает в Primary.PrimaryPackagePath значение SoftPath.GetLongPackageName()
307       Если (Result.SubObjectPrimaries.Num() > 0)
309         Вызывает UE_LOGF(LogShaderAudit, Display, "BuildMaterialParentMap: found %d sub-object primary materials via reflection", Result.SubObjectPrimaries.Num())
317 Вызывает UE_LOGF(LogShaderAudit, Display, "BuildMaterialParentMap: %d entries from %d material interfaces + %d roots", Result.Pairs.Num(), MICAssets.Num(), RootAssets.Num())
321 Возвращает Result
```

<a id="sym-159616"></a>

## UE::ShaderAudit::Utils::ResolveMaterialPath

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditUtils.cpp, строка 328 · function

```
UMaterialInterface * UE::ShaderAudit::Utils::ResolveMaterialPath(const FString & MaterialPath,FString * OutError)
```

AST · строки 328–418

```
330 Вызывает check(!MaterialPath.IsEmpty())
333 Если (UMaterialInterface* Result = LoadObject<UMaterialInterface>(nullptr, *MaterialPath))
335   Возвращает Result
341 Объявляет — int32 ColonIndex = INDEX_NONE;
342 Если (!MaterialPath.FindChar(TEXT(':'), ColonIndex))
344   Если (OutError)
344     Записывает в *OutError значение TEXT("load_failed")
345   Возвращает nullptr
348 Объявляет — const FString OuterPath = MaterialPath.Left(ColonIndex);
349 Объявляет — const FString SubPath = MaterialPath.Mid(ColonIndex + 1);
352 Объявляет — FString LeafName;
353 Объявляет — int32 LastDot = INDEX_NONE;
354 Вызывает SubPath.FindLastChar(TEXT('.'), LastDot)
355 Записывает в LeafName значение (LastDot != INDEX_NONE) ? SubPath.Mid(LastDot + 1) : SubPath
357 Объявляет — UMaterialInterface* OuterMaterial = LoadObject<UMaterialInterface>(nullptr, *OuterPath);
358 Если (!OuterMaterial)
360   Если (OutError)
360     Записывает в *OutError значение FString::Printf(TEXT("outer_load_failed:%s"), *OuterPath)
361   Возвращает nullptr
364 Объявляет — const FMaterialResolverConfig& Config = GetMaterialResolverConfig();
365 Если (!Config.AssetUserDataClassPath.IsValid())
367   Если (OutError)
367     Записывает в *OutError значение TEXT("no_sub_object_resolver_configured")
368   Возвращает nullptr
371 Объявляет — UClass* UserDataClass = FindObject<UClass>(Config.AssetUserDataClassPath);
372 Если (!UserDataClass)
374   Если (OutError)
374     Записывает в *OutError значение TEXT("sub_object_resolver_class_not_found")
375   Возвращает nullptr
378 Объявляет — UAssetUserData* UserData = OuterMaterial->GetAssetUserDataOfClass(UserDataClass);
379 Если (!UserData)
381   Если (OutError)
381     Записывает в *OutError значение TEXT("no_resolver_data_on_outer")
382   Возвращает nullptr
387 Цикл — for (TFieldIterator<FObjectProperty> It(UserDataClass); It; ++It)
389   Если (!It->PropertyClass->IsChildOf(UMaterialInstanceConstant::StaticClass()))
391     Переходит к следующей итерации — continue;
394   Объявляет — FString GetterName = It->GetMetaData(TEXT("BlueprintGetter"));
395   Если (GetterName.IsEmpty())
397     Переходит к следующей итерации — continue;
400   Объявляет — FString Suffix = GetterName;
401   Вызывает Suffix.RemoveFromStart(TEXT("Get"))
403   Если (Suffix == LeafName)
405     Объявляет — UObject* Value = It->GetObjectPropertyValue_InContainer(UserData);
406     Если (UMaterialInterface* SubMaterial = Cast<UMaterialInterface>(Value))
408       Возвращает SubMaterial
413 Если (OutError)
415   Записывает в *OutError значение FString::Printf(TEXT("sub_object_material_not_found:%s"), *LeafName)
417 Возвращает nullptr
```

<a id="sym-159617"></a>

## UE::ShaderAudit::Utils::FlattenShaderStringMap

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditUtils.cpp, строка 424 · function

```
void UE::ShaderAudit::Utils::FlattenShaderStringMap(const TMap<FString,FString> & In,TArray<FHlslSection> & Out)
```

AST · строки 424–435

```
428 Вызывает Out.Reserve(In.Num())
429 Перебор — for (const TPair<FString, FString>& Pair : In)
431   Объявляет — FHlslSection& Section = Out.AddDefaulted_GetRef();
432   Записывает в Section.Name значение Pair.Key
433   Записывает в Section.Hlsl значение Pair.Value
```

<a id="sym-159618"></a>

## UE::ShaderAudit::Utils::ExtractMaterialInsights

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Private/ShaderAuditUtils.cpp, строка 437 · function

```
FMaterialInsightsResult UE::ShaderAudit::Utils::ExtractMaterialInsights(const TArray<FString> & Paths,const FString & Platform)
```

AST · строки 437–582

```
441 Объявляет — FMaterialInsightsResult Result;
443 Объявляет — static constexpr int32 MaxPaths = 10000;
444 Если (Paths.IsEmpty() || Paths.Num() > MaxPaths)
446   Объявляет — FMaterialInsightFailure& Failure = Result.Failed.AddDefaulted_GetRef();
447   Записывает в Failure.Path значение TEXT("(request)")
448   Записывает в Failure.Reason значение Paths.IsEmpty() ? TEXT("paths_array_empty") : FString::Printf(TEXT("paths_count_exceeds_limit_%d"), MaxPaths)
451   Записывает в Result.FailedCount значение 1
452   Возвращает Result
456 Объявляет — EShaderPlatform ShaderPlatform = GMaxRHIShaderPlatform;
457 Если (!Platform.IsEmpty())
459   Объявляет — const EShaderPlatform Parsed = ShaderFormatNameToShaderPlatform(FName(*Platform));
460   Если (Parsed != SP_NumPlatforms)
462     Записывает в ShaderPlatform значение Parsed
467 Объявляет — TArray<FString> UniquePaths;
468 Вызывает UniquePaths.Reserve(Paths.Num())
469 Перебор — for (const FString& Path : Paths)
471   Если (!Path.IsEmpty())
473     Вызывает UniquePaths.AddUnique(Path)
477 Вызывает UE_LOGF(LogShaderAudit, Display, "ExtractMaterialInsights: processing %d materials", UniquePaths.Num())
482 Объявляет — TArray<TPair<FString, UMaterialInterface*>> LoadedMaterials;
483 Вызывает LoadedMaterials.Reserve(UniquePaths.Num())
486 Объявляет — FScopedSlowTask SlowTask(UniquePaths.Num(), FText::Format( NSLOCTEXT("ShaderAuditUtils", "LoadingMaterialsForInsights", "Loading {0} materials for insights"), UniquePaths.Num()), GIsEditor && !IsRunningCommandlet());
491 Вызывает SlowTask.MakeDialog()
493 Перебор — for (const FString& Path : UniquePaths)
495   Вызывает SlowTask.EnterProgressFrame(1.f)
497   Объявляет — FString Error;
498   Если (UMaterialInterface* Material = ResolveMaterialPath(Path, &Error))
500     Вызывает LoadedMaterials.Emplace(Path, Material)
502   Иначе
504     Объявляет — FMaterialInsightFailure& Failure = Result.Failed.AddDefaulted_GetRef();
505     Записывает в Failure.Path значение Path
506     Записывает в Failure.Reason значение MoveTemp(Error)
512 Вызывает Result.Materials.Reserve(LoadedMaterials.Num())
515 Объявляет — FScopedSlowTask SlowTask(LoadedMaterials.Num(), FText::Format( NSLOCTEXT("ShaderAuditUtils", "TranslatingMaterials", "Translating {0} materials"), LoadedMaterials.Num()), GIsEditor && !IsRunningCommandlet());
520 Вызывает SlowTask.MakeDialog()
522 Перебор — for (const TPair<FString, UMaterialInterface*>& Entry : LoadedMaterials)
524   Вызывает SlowTask.EnterProgressFrame(1.f)
526   Объявляет — const FString& Path = Entry.Key;
527   Объявляет — UMaterialInterface* Material = Entry.Value;
529   Объявляет — FMaterialResource* Resource = Material->GetMaterialResource(ShaderPlatform);
530   Если (!Resource)
532     Объявляет — FMaterialInsightFailure& Failure = Result.Failed.AddDefaulted_GetRef();
533     Записывает в Failure.Path значение Path
534     Записывает в Failure.Reason значение TEXT("no_material_resource")
535     Переходит к следующей итерации — continue;
538   Объявляет — FString FullSource;
539   Если (!Resource->GetMaterialExpressionSource(FullSource))
541     Объявляет — FMaterialInsightFailure& Failure = Result.Failed.AddDefaulted_GetRef();
542     Записывает в Failure.Path значение Path
543     Записывает в Failure.Reason значение TEXT("translate_failed")
544     Переходит к следующей итерации — continue;
547   Объявляет — UMaterialInterface* ResourceMI = Resource->GetMaterialInterface();
548   Если (!ResourceMI)
550     Объявляет — FMaterialInsightFailure& Failure = Result.Failed.AddDefaulted_GetRef();
551     Записывает в Failure.Path значение Path
552     Записывает в Failure.Reason значение TEXT("no_material_resource_material_interface")
553     Переходит к следующей итерации — continue;
556   Объявляет — const FMaterialInsights* Insights = ResourceMI->MaterialInsight.Get();
557   Если (!Insights)
559     Объявляет — FMaterialInsightFailure& Failure = Result.Failed.AddDefaulted_GetRef();
560     Записывает в Failure.Path значение Path
561     Записывает в Failure.Reason значение TEXT("no_insights_after_translate")
562     Переходит к следующей итерации — continue;
565   Объявляет — FMaterialInsight& Out = Result.Materials.AddDefaulted_GetRef();
566   Записывает в Out.Path значение Path
567   Записывает в Out.bUsesNewGenerator значение Material->IsUsingNewHLSLGenerator()
569   Вызывает FlattenShaderStringMap(Insights->Legacy_ShaderStringParameters, Out.LegacySections)
570   Вызывает FlattenShaderStringMap(Insights->New_ShaderStringParameters, Out.NewSections)
574 Записывает в Result.Succeeded значение Result.Materials.Num()
575 Записывает в Result.FailedCount значение Result.Failed.Num()
577 Вызывает UE_LOGF(LogShaderAudit, Display, "ExtractMaterialInsights: %d succeeded, %d failed", Result.Succeeded, Result.FailedCount)
581 Возвращает Result
```

<a id="sym-159619"></a>

## FShaderAuditEditorModule::StartupModule

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Public/ShaderAuditModule.h, строка 16 · prototype

```
void FShaderAuditEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0160.md#sym-159605)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-159620"></a>

## FShaderAuditEditorModule::ShutdownModule

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Public/ShaderAuditModule.h, строка 17 · prototype

```
void FShaderAuditEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0160.md#sym-159606)

<a id="sym-159621"></a>

## FShaderAuditEditorModule::SpawnToolTab

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Public/ShaderAuditModule.h, строка 20 · prototype

```
TSharedRef<SDockTab> FShaderAuditEditorModule::SpawnToolTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0160.md#sym-159607)

<a id="sym-159622"></a>

## UE::ShaderAudit::Utils::GetMaterialResolverConfig

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Public/ShaderAuditUtils.h, строка 88 · prototype

```
const FMaterialResolverConfig & UE::ShaderAudit::Utils::GetMaterialResolverConfig()
```

[Разбор связанной реализации](symbols-0160.md#sym-159614)

Комментарий исходника

```
Returns the singleton resolver config (loaded once on first call).
```

<a id="sym-159623"></a>

## UE::ShaderAudit::Utils::ResolveMaterialPath

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Public/ShaderAuditUtils.h, строка 97 · prototype

```
UMaterialInterface * UE::ShaderAudit::Utils::ResolveMaterialPath(const FString & MaterialPath,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0160.md#sym-159616)

Комментарий исходника

```
Load a UMaterialInterface from a path string.
Handles both regular asset paths and sub-object material paths
(e.g. "/Game/Pkg/Asset.Asset:SubObject.LeafName") using the game-specific
resolver config from Plugins/ShaderAudit/Config/ShaderAudit.ini.
Returns null on failure; sets OutError (if provided) to a reason string.
```

<a id="sym-159624"></a>

## UE::ShaderAudit::Utils::BuildMaterialParentMap

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Public/ShaderAuditUtils.h, строка 105 · prototype

```
FMaterialParentMapResult UE::ShaderAudit::Utils::BuildMaterialParentMap(const FString & PathFilter=FString ())
```

[Разбор связанной реализации](symbols-0160.md#sym-159615)

Комментарий исходника

```
Walk the Asset Registry and build a material parent map.

@param PathFilter  Optional case-sensitive package-path prefix (e.g. "/Game/").
                   Empty = no filter.
```

<a id="sym-159625"></a>

## UE::ShaderAudit::Utils::ExtractMaterialInsights

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/Public/ShaderAuditUtils.h, строка 116 · prototype

```
FMaterialInsightsResult UE::ShaderAudit::Utils::ExtractMaterialInsights(const TArray<FString> & Paths,const FString & Platform=FString ())
```

[Разбор связанной реализации](symbols-0160.md#sym-159618)

Комментарий исходника

```
Load materials by path, run the HLSL translator (no shader compilation), and
return per-material ShaderStringParameters from FMaterialInsights.

@param Paths     Package paths of materials to translate. Duplicates are ignored.
                 Capped at 10000 entries per call.
@param Platform  Shader platform name (e.g. "PCD3D_SM5"). Empty = current
                 editor's max RHI platform.
```

<a id="sym-159626"></a>

## FNasSHKEntry::Parse

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 14 · function

```
bool FNasSHKEntry::Parse(const FString & Filename,FNasSHKEntry & OutEntry)
```

AST · строки 14–124

```
17 Объявляет — FString Base = FPaths::GetBaseFilename(Filename);
18 Если (Base.IsEmpty())
20   Возвращает false
32 Объявляет — TArray<FString> Tokens;
33 Вызывает Base.ParseIntoArray(Tokens, TEXT("-"), true)
36 Если (Tokens.Num() < 6)
38   Возвращает false
41 Объявляет — const int32 LastIdx = Tokens.Num() - 1;
44 Записывает в OutEntry.FormatName значение Tokens[LastIdx]
45 Записывает в OutEntry.LibraryName значение Tokens[LastIdx - 1]
49 Объявляет — int32 CLTokenIndex = INDEX_NONE;
50 Цикл — for (int32 i = LastIdx - 2; i >= 2; --i)
53   Объявляет — const FString& Token = Tokens[i];
54   Если (Token.Len() >= 5)
56     Объявляет — bool bAllDigits = true;
57     Перебор — for (const TCHAR Ch : Token)
59       Если (Ch < TEXT('0') || Ch > TEXT('9'))
61         Записывает в bAllDigits значение false
62         Выходит из ближайшего цикла или switch — break;
65     Если (bAllDigits)
67       Записывает в CLTokenIndex значение i
68       Выходит из ближайшего цикла или switch — break;
73 Если (CLTokenIndex == INDEX_NONE)
75   Возвращает false
79 Если (CLTokenIndex < 2)
81   Возвращает false
85 Объявляет — const int32 TargetTypeStart = CLTokenIndex + 1;
86 Объявляет — const int32 TargetTypeEnd = LastIdx - 2;
87 Если (TargetTypeStart > TargetTypeEnd)
89   Возвращает false
92 Если (TargetTypeStart == TargetTypeEnd)
94   Записывает в OutEntry.TargetType значение Tokens[TargetTypeStart]
96 Иначе
98   Записывает в OutEntry.TargetType значение FString::Join( TArrayView<FString>(Tokens.GetData() + TargetTypeStart, TargetTypeEnd - TargetTypeStart + 1), TEXT("-"))
106 Объявляет — int32 UnderscoreIdx;
107 Если (OutEntry.TargetType.FindChar(TEXT('_'), UnderscoreIdx))
109   Вызывает OutEntry.TargetType.LeftInline(UnderscoreIdx)
115 Записывает в OutEntry.Branch значение FString::Join(TArrayView<FString>(Tokens.GetData(), CLTokenIndex - 1), TEXT("-"))
116 Записывает в OutEntry.CL значение FCString::Atoi(*Tokens[CLTokenIndex])
118 Если (OutEntry.CL == 0)
120   Возвращает false
123 Возвращает true
```

<a id="sym-159627"></a>

## FNasBuildGroup::GetNumCachedFormats

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 130 · function

```
int32 FNasBuildGroup::GetNumCachedFormats() const
```

AST · строки 130–141

```
132 Объявляет — int32 Count = 0;
133 Перебор — for (const TPair<FString, FSessionFileInventory>& Pair : Formats)
135   Если (IsFormatCached(Pair.Key))
137     Операция — ++Count
140 Возвращает Count
```

<a id="sym-159628"></a>

## FNasBuildGroup::GetNumFormats

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 143 · function

```
int32 FNasBuildGroup::GetNumFormats() const
```

AST · строки 143–151

```
145 Объявляет — TSet<FString> BaseKeys;
146 Перебор — for (const TPair<FString, FSessionFileInventory>& Pair : Formats)
148   Вызывает BaseKeys.Add(GetBaseFormatKey(Pair.Key))
150 Возвращает BaseKeys.Num()
```

<a id="sym-159629"></a>

## FNasBuildGroup::ResolveBestFormats

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 153 · function

```
TMap<FString,FString> FNasBuildGroup::ResolveBestFormats() const
```

AST · строки 153–166

```
155 Объявляет — TMap<FString, FString> BestFormatKeys;
156 Перебор — for (const TPair<FString, FSessionFileInventory>& Pair : Formats)
158   Объявляет — const FString BaseKey = GetBaseFormatKey(Pair.Key);
159   Объявляет — FString* Existing = BestFormatKeys.Find(BaseKey);
160   Если (!Existing || IsFormatCached(Pair.Key))
162     Вызывает BestFormatKeys.Add(BaseKey, Pair.Key)
165 Возвращает BestFormatKeys
```

<a id="sym-159630"></a>

## FScanAccumulator::AddEntry

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 180 · function

```
void FScanAccumulator::AddEntry(FNasSHKEntry && Entry,const FFileStatData & StatData=FFileStatData ())
```

AST · строки 180–213

```
182 Вызывает BranchSet.Add(Entry.Branch)
184 Объявляет — const FString GroupKey = FNasBuildGroup::MakeGroupKey(Entry.Branch, Entry.CL);
185 Объявляет — const FString FormatKey = FNasBuildGroup::MakeFormatKey(Entry.TargetType, Entry.FormatName, Entry.bIsCached);
187 Если (int32* ExistingIdx = GroupKeyToIndex.Find(GroupKey))
189   Объявляет — FSessionFileInventory& Inv = Result.Groups[*ExistingIdx].Formats.FindOrAdd(FormatKey);
190   Если (StatData.FileSize > 0)
192     Обновляет Inv.SHKTotalBytes операцией += с StatData.FileSize
193     Вызывает Inv.FileStats.Add(Entry.FullPath, StatData)
195   Вызывает Inv.SHKFiles.Add(MoveTemp(Entry.FullPath))
197 Иначе
199   Объявляет — const int32 NewIdx = Result.Groups.Num();
200   Вызывает GroupKeyToIndex.Add(GroupKey, NewIdx)
201   Объявляет — FNasBuildGroup& Group = Result.Groups.AddDefaulted_GetRef();
202   Записывает в Group.Branch значение Entry.Branch
203   Записывает в Group.CL значение Entry.CL
205   Объявляет — FSessionFileInventory& Inv = Group.Formats.Add(FormatKey);
206   Если (StatData.FileSize > 0)
208     Обновляет Inv.SHKTotalBytes операцией += с StatData.FileSize
209     Вызывает Inv.FileStats.Add(Entry.FullPath, StatData)
211   Вызывает Inv.SHKFiles.Add(MoveTemp(Entry.FullPath))
```

<a id="sym-159631"></a>

## FScanAccumulator::Finalize

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 215 · function

```
FNasScanResult FScanAccumulator::Finalize()
```

AST · строки 215–221

```
217 Вызывает Result.Groups.Sort([](const FNasBuildGroup& A, const FNasBuildGroup& B) { return A.CL > B.CL; })
218 Записывает в Result.Branches значение BranchSet.Array()
219 Вызывает Result.Branches.Sort()
220 Возвращает MoveTemp(Result)
```

<a id="sym-159632"></a>

## FScanAccumulator::Finalize::__anon3a7ac50a0102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 217 · function

```
FScanAccumulator::Finalize::__anon3a7ac50a0102(const FNasBuildGroup& A, const FNasBuildGroup& B)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Возвращает A.CL > B.CL
```

<a id="sym-159633"></a>

## FNasSHKScanner::GetNasLocationFromConfig

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 228 · function

```
FString FNasSHKScanner::GetNasLocationFromConfig()
```

AST · строки 228–237

```
230 Объявляет — FString Location;
231 Вызывает GConfig->GetString( TEXT("/Script/Engine.ShaderCompilerStats"), TEXT("SHKFilesLocation"), Location, GGameIni)
236 Возвращает Location
```

<a id="sym-159634"></a>

## FNasSHKScanner::GetDefaultCacheDir

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 239 · function

```
FString FNasSHKScanner::GetDefaultCacheDir()
```

AST · строки 239–242

```
241 Возвращает FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("ShaderAuditCache"))
```

<a id="sym-159635"></a>

## FNasSHKScanner::GetBuildRootFromConfig

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 244 · function

```
FString FNasSHKScanner::GetBuildRootFromConfig()
```

AST · строки 244–265

```
246 Объявляет — const FString ConfigPath = FPaths::Combine( FPaths::ProjectDir(), TEXT("Plugins/ShaderAudit/Config/ShaderAudit.ini"));
249 Объявляет — FString BuildRoot;
250 Если (FPaths::FileExists(ConfigPath))
252   Объявляет — FConfigFile Config;
253   Вызывает Config.Read(ConfigPath)
255   Если (const FConfigSection* Section = Config.FindSection(TEXT("NASBrowser")))
257     Если (const FConfigValue* Val = Section->Find(FName(TEXT("BuildRoot"))))
259       Записывает в BuildRoot значение Val->GetValue()
264 Возвращает BuildRoot
```

<a id="sym-159636"></a>

## FNasSHKScanner::GetRelativeCacheSubDir

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 267 · function

```
FString FNasSHKScanner::GetRelativeCacheSubDir(const FNasSHKEntry & Entry)
```

AST · строки 267–273

```
269 Возвращает FPaths::Combine( FString::Printf(TEXT("%s-CL-%d"), *Entry.Branch, Entry.CL), Entry.TargetType, TEXT("Metadata"))
```

<a id="sym-159637"></a>

## FNasSHKScanner::ScanDirectory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 275 · function

```
FNasScanResult FNasSHKScanner::ScanDirectory(const FString & Directory,bool bIsCached,TFunction<void (const FNasScanResult &)> OnProgress,const std::atomic<bool> * bCancelFlag)
```

AST · строки 275–337

```
281 Если (Directory.IsEmpty())
283   Возвращает FNasScanResult()
286 Объявляет — FScanAccumulator Acc;
287 Объявляет — static constexpr int32 ProgressInterval = 5;
293 Вызывает IFileManager::Get().IterateDirectoryStat(*Directory, [&](const TCHAR* FilenameOrDir, const FFileStatData& StatData) -> bool { if (bCancelFlag && bCancelFlag->load(std::memory_order_relaxed)) { return false; // cancelled } if (StatData.bIsDirectory) { return true; // skip subdirectories } FString Filename = FPaths::GetCleanFilename(FilenameOrDir); // Fast extension check if (!Filename.EndsWith(TEXT(".shk"), ESearchCase::IgnoreCase)) { return true; } ++Acc.Result.FilesScanned; FNasSHKEntry Entry; if (!FNasSHKEntry::Parse(Filename, Entry)) { return true; } ++Acc.Result.FilesMatched; Entry.FullPath = FString(FilenameOrDir); Entry.bIsCached = bIsCached; Acc.AddEntry(MoveTemp(Entry), StatData); // Post incremental progress if (OnProgress && (Acc.Result.FilesScanned % ProgressInterval) == 0) { Acc.Result.Branches = Acc.BranchSet.Array(); OnProgress(Acc.Result); } return true; // continue iteration })
336 Возвращает Acc.Finalize()
```

<a id="sym-159638"></a>

## FNasSHKScanner::ScanDirectory::__anon3a7ac50a0202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 294 · function

```
bool FNasSHKScanner::ScanDirectory::__anon3a7ac50a0202(const TCHAR* FilenameOrDir, const FFileStatData& StatData)
```

Лямбда AST · строки 294–334

```
293 Захват лямбды — [&]
295 Если (bCancelFlag && bCancelFlag->load(std::memory_order_relaxed))
297   Возвращает false
300 Если (StatData.bIsDirectory)
302   Возвращает true
305 Объявляет — FString Filename = FPaths::GetCleanFilename(FilenameOrDir);
308 Если (!Filename.EndsWith(TEXT(".shk"), ESearchCase::IgnoreCase))
310   Возвращает true
313 Операция — ++Acc.Result.FilesScanned
315 Объявляет — FNasSHKEntry Entry;
316 Если (!FNasSHKEntry::Parse(Filename, Entry))
318   Возвращает true
321 Операция — ++Acc.Result.FilesMatched
322 Записывает в Entry.FullPath значение FString(FilenameOrDir)
323 Записывает в Entry.bIsCached значение bIsCached
324 Вызывает Acc.AddEntry(MoveTemp(Entry), StatData)
327 Если (OnProgress && (Acc.Result.FilesScanned % ProgressInterval) == 0)
329   Записывает в Acc.Result.Branches значение Acc.BranchSet.Array()
330   Вызывает OnProgress(Acc.Result)
333 Возвращает true
```

<a id="sym-159639"></a>

## FNasSHKScanner::ScanLocalCache

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 339 · function

```
FNasScanResult FNasSHKScanner::ScanLocalCache(const FString & CacheDir)
```

AST · строки 339–426

```
341 Если (CacheDir.IsEmpty() || !IFileManager::Get().DirectoryExists(*CacheDir))
343   Возвращает FNasScanResult()
346 Объявляет — FScanAccumulator Acc;
350 Вызывает IFileManager::Get().IterateDirectoryStatRecursively(*CacheDir, [&](const TCHAR* FilenameOrDir, const FFileStatData& StatData) -> bool { if (StatData.bIsDirectory) { return true; } FString Filename = FPaths::GetCleanFilename(FilenameOrDir); if (!Filename.StartsWith(TEXT("ShaderStableInfo-")) || !Filename.EndsWith(TEXT(".shk"), ESearchCase::IgnoreCase)) { return true; } // Parse format/lib from filename: ShaderStableInfo-{LibraryName}-{FormatName}.shk FString BaseName = FPaths::GetBaseFilename(Filename); FString Remainder = BaseName.Mid(FCString::Strlen(TEXT("ShaderStableInfo-"))); int32 LastHyphen = INDEX_NONE; Remainder.FindLastChar(TEXT('-'), LastHyphen); if (LastHyphen == INDEX_NONE) { return true; } FString LibraryName = Remainder.Left(LastHyphen); FString FormatName = Remainder.Mid(LastHyphen + 1); // Parse Branch, CL, TargetType from the directory path. // Walk up from PipelineCaches: .../Metadata/PipelineCaches/ -> parent is Metadata, // grandparent is TargetType, great-grandparent is {Branch}-CL-{CL} FString FullDir = FPaths::GetPath(FString(FilenameOrDir)); FString PipelineCachesDir = FPaths::GetCleanFilename(FullDir); if (PipelineCachesDir != TEXT("PipelineCaches")) { return true; // unexpected structure } FString MetadataDir = FPaths::GetPath(FullDir); if (FPaths::GetCleanFilename(MetadataDir) != TEXT("Metadata")) { return true; } FString TargetType = FPaths::GetCleanFilename(FPaths::GetPath(MetadataDir)); FString BuildDirName = FPaths::GetCleanFilename(FPaths::GetPath(FPaths::GetPath(MetadataDir))); // Parse Branch and CL from BuildDirName: "{Branch}-CL-{CL}" const FString CLMarker = TEXT("-CL-"); int32 CLPos = BuildDirName.Find(CLMarker, ESearchCase::CaseSensitive); if (CLPos == INDEX_NONE) { return true; } FString Branch = BuildDirName.Left(CLPos); FString CLStr = BuildDirName.Mid(CLPos + CLMarker.Len()); int32 CL = FCString::Atoi(*CLStr); if (CL == 0 || Branch.IsEmpty()) { return true; } FNasSHKEntry Entry; Entry.FullPath = FString(FilenameOrDir); Entry.Branch = Branch; Entry.CL = CL; Entry.TargetType = TargetType; Entry.LibraryName = LibraryName; Entry.FormatName = FormatName; Entry.bIsCached = true; Acc.AddEntry(MoveTemp(Entry), StatData); return true; })
425 Возвращает Acc.Finalize()
```

<a id="sym-159640"></a>

## FNasSHKScanner::ScanLocalCache::__anon3a7ac50a0302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 351 · function

```
bool FNasSHKScanner::ScanLocalCache::__anon3a7ac50a0302(const TCHAR* FilenameOrDir, const FFileStatData& StatData)
```

Лямбда AST · строки 351–423

```
350 Захват лямбды — [&]
352 Если (StatData.bIsDirectory)
354   Возвращает true
357 Объявляет — FString Filename = FPaths::GetCleanFilename(FilenameOrDir);
358 Если (!Filename.StartsWith(TEXT("ShaderStableInfo-")) || !Filename.EndsWith(TEXT(".shk"), ESearchCase::IgnoreCase))
360   Возвращает true
364 Объявляет — FString BaseName = FPaths::GetBaseFilename(Filename);
365 Объявляет — FString Remainder = BaseName.Mid(FCString::Strlen(TEXT("ShaderStableInfo-")));
367 Объявляет — int32 LastHyphen = INDEX_NONE;
368 Вызывает Remainder.FindLastChar(TEXT('-'), LastHyphen)
369 Если (LastHyphen == INDEX_NONE)
371   Возвращает true
374 Объявляет — FString LibraryName = Remainder.Left(LastHyphen);
375 Объявляет — FString FormatName = Remainder.Mid(LastHyphen + 1);
380 Объявляет — FString FullDir = FPaths::GetPath(FString(FilenameOrDir));
381 Объявляет — FString PipelineCachesDir = FPaths::GetCleanFilename(FullDir);
382 Если (PipelineCachesDir != TEXT("PipelineCaches"))
384   Возвращает true
387 Объявляет — FString MetadataDir = FPaths::GetPath(FullDir);
388 Если (FPaths::GetCleanFilename(MetadataDir) != TEXT("Metadata"))
390   Возвращает true
393 Объявляет — FString TargetType = FPaths::GetCleanFilename(FPaths::GetPath(MetadataDir));
394 Объявляет — FString BuildDirName = FPaths::GetCleanFilename(FPaths::GetPath(FPaths::GetPath(MetadataDir)));
397 Объявляет — const FString CLMarker = TEXT("-CL-");
398 Объявляет — int32 CLPos = BuildDirName.Find(CLMarker, ESearchCase::CaseSensitive);
399 Если (CLPos == INDEX_NONE)
401   Возвращает true
404 Объявляет — FString Branch = BuildDirName.Left(CLPos);
405 Объявляет — FString CLStr = BuildDirName.Mid(CLPos + CLMarker.Len());
406 Объявляет — int32 CL = FCString::Atoi(*CLStr);
407 Если (CL == 0 || Branch.IsEmpty())
409   Возвращает true
412 Объявляет — FNasSHKEntry Entry;
413 Записывает в Entry.FullPath значение FString(FilenameOrDir)
414 Записывает в Entry.Branch значение Branch
415 Записывает в Entry.CL значение CL
416 Записывает в Entry.TargetType значение TargetType
417 Записывает в Entry.LibraryName значение LibraryName
418 Записывает в Entry.FormatName значение FormatName
419 Записывает в Entry.bIsCached значение true
420 Вызывает Acc.AddEntry(MoveTemp(Entry), StatData)
422 Возвращает true
```

<a id="sym-159641"></a>

## FNasSHKScanner::ScanAsync

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 428 · function

```
void FNasSHKScanner::ScanAsync(const FString & NasDir,const FString & CacheDir,TFunction<void (FNasScanResult)> OnLocalComplete,TFunction<void (FNasScanResult)> OnNasProgress,TFunction<void (FNasScanResult)> OnNasComplete,TSharedPtr<std::atomic<bool>> CancelToken)
```

AST · строки 428–490

```
438 Вызывает Async(EAsyncExecution::TaskGraph, [CacheDir, OnLocalComplete]() { FNasScanResult LocalResult = ScanLocalCache(CacheDir); Async(EAsyncExecution::TaskGraphMainThread, [Result = MoveTemp(LocalResult), OnLocalComplete]() mutable { if (OnLocalComplete) { OnLocalComplete(MoveTemp(Result)); } }); })
451 Если (!NasDir.IsEmpty())
453   Вызывает Async(EAsyncExecution::Thread, [NasDir, OnNasProgress, OnNasComplete, CancelToken]() { auto PostProgress = [OnNasProgress](const FNasScanResult& Snapshot) { if (OnNasProgress) { FNasScanResult Copy = Snapshot; Async(EAsyncExecution::TaskGraphMainThread, [Result = MoveTemp(Copy), OnNasProgress]() mutable { OnNasProgress(MoveTemp(Result)); }); } }; FNasScanResult NasResult = ScanDirectory(NasDir, /*bIsCached=*/ false, PostProgress, CancelToken.Get()); Async(EAsyncExecution::TaskGraphMainThread, [Result = MoveTemp(NasResult), OnNasComplete]() mutable { if (OnNasComplete) { OnNasComplete(MoveTemp(Result)); } }); })
477 Иначе
480   Вызывает Async(EAsyncExecution::TaskGraphMainThread, [OnNasComplete]() { if (OnNasComplete) { FNasScanResult Empty; Empty.ErrorMessage = TEXT("SHKFilesLocation not configured"); OnNasComplete(MoveTemp(Empty)); } })
```

<a id="sym-159642"></a>

## FNasSHKScanner::ScanAsync::__anon3a7ac50a0402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 439 · function

```
FNasSHKScanner::ScanAsync::__anon3a7ac50a0402()
```

Лямбда AST · строки 439–448

```
438 Захват лямбды — [CacheDir, OnLocalComplete]
440 Объявляет — FNasScanResult LocalResult = ScanLocalCache(CacheDir);
441 Вызывает Async(EAsyncExecution::TaskGraphMainThread, [Result = MoveTemp(LocalResult), OnLocalComplete]() mutable { if (OnLocalComplete) { OnLocalComplete(MoveTemp(Result)); } })
```

<a id="sym-159643"></a>

## FNasSHKScanner::ScanAsync::__anon3a7ac50a0402::__anon3a7ac50a0502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 442 · function

```
FNasSHKScanner::ScanAsync::__anon3a7ac50a0402::__anon3a7ac50a0502()
```

Лямбда AST · строки 442–447

```
441 Захват лямбды — [Result = MoveTemp(LocalResult), OnLocalComplete]
443 Если (OnLocalComplete)
445   Вызывает OnLocalComplete(MoveTemp(Result))
```

<a id="sym-159644"></a>

## FNasSHKScanner::ScanAsync::__anon3a7ac50a0602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 454 · function

```
FNasSHKScanner::ScanAsync::__anon3a7ac50a0602()
```

Лямбда AST · строки 454–475

```
453 Захват лямбды — [NasDir, OnNasProgress, OnNasComplete, CancelToken]
455 Объявляет — auto PostProgress = [OnNasProgress](const FNasScanResult& Snapshot) { if (OnNasProgress) { FNasScanResult Copy = Snapshot; Async(EAsyncExecution::TaskGraphMainThread, [Result = MoveTemp(Copy), OnNasProgress]() mutable { OnNasProgress(MoveTemp(Result)); }); } };
467 Объявляет — FNasScanResult NasResult = ScanDirectory(NasDir, /*bIsCached=*/ false, PostProgress, CancelToken.Get());
468 Вызывает Async(EAsyncExecution::TaskGraphMainThread, [Result = MoveTemp(NasResult), OnNasComplete]() mutable { if (OnNasComplete) { OnNasComplete(MoveTemp(Result)); } })
```

<a id="sym-159645"></a>

## FNasSHKScanner::ScanAsync::__anon3a7ac50a0602::__anon3a7ac50a0702

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 456 · function

```
FNasSHKScanner::ScanAsync::__anon3a7ac50a0602::__anon3a7ac50a0702(const FNasScanResult& Snapshot)
```

Лямбда AST · строки 456–465

```
455 Захват лямбды — [OnNasProgress]
457 Если (OnNasProgress)
459   Объявляет — FNasScanResult Copy = Snapshot;
460   Вызывает Async(EAsyncExecution::TaskGraphMainThread, [Result = MoveTemp(Copy), OnNasProgress]() mutable { OnNasProgress(MoveTemp(Result)); })
```

<a id="sym-159646"></a>

## FNasSHKScanner::ScanAsync::__anon3a7ac50a0602::__anon3a7ac50a0702::__anon3a7ac50a0802

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 461 · function

```
FNasSHKScanner::ScanAsync::__anon3a7ac50a0602::__anon3a7ac50a0702::__anon3a7ac50a0802()
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [Result = MoveTemp(Copy), OnNasProgress]
462 Вызывает OnNasProgress(MoveTemp(Result))
```

<a id="sym-159647"></a>

## FNasSHKScanner::ScanAsync::__anon3a7ac50a0602::__anon3a7ac50a0902

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 469 · function

```
FNasSHKScanner::ScanAsync::__anon3a7ac50a0602::__anon3a7ac50a0902()
```

Лямбда AST · строки 469–474

```
468 Захват лямбды — [Result = MoveTemp(NasResult), OnNasComplete]
470 Если (OnNasComplete)
472   Вызывает OnNasComplete(MoveTemp(Result))
```

<a id="sym-159648"></a>

## FNasSHKScanner::ScanAsync::__anon3a7ac50a0a02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.cpp, строка 481 · function

```
FNasSHKScanner::ScanAsync::__anon3a7ac50a0a02()
```

Лямбда AST · строки 481–488

```
480 Захват лямбды — [OnNasComplete]
482 Если (OnNasComplete)
484   Объявляет — FNasScanResult Empty;
485   Записывает в Empty.ErrorMessage значение TEXT("SHKFilesLocation not configured")
486   Вызывает OnNasComplete(MoveTemp(Empty))
```

<a id="sym-159649"></a>

## FNasSHKEntry::Parse

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 46 · prototype

```
bool FNasSHKEntry::Parse(const FString & Filename,FNasSHKEntry & OutEntry)
```

[Разбор связанной реализации](symbols-0160.md#sym-159626)

Комментарий исходника

```
Try to parse a NAS SHK filename into its components.
Parses right-to-left: FormatName and LibraryName are the last two tokens,
CL is the rightmost pure-integer token (digits only, len >= 5),
TargetType spans between CL and LibraryName, Branch is everything before Project.
@param Filename   Just the filename (no directory), e.g. "++Project+Release-1.00-GameName-12345678-WindowsClient-GameName-PCD3D_SM6.shk"
@param OutEntry   Populated on success.
@return true if parsed successfully.
```

<a id="sym-159650"></a>

## FNasBuildGroup::MakeGroupKey

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 61 · function

```
FString FNasBuildGroup::MakeGroupKey(const FString & InBranch,int32 InCL)
```

AST · строки 61–64

```
63 Возвращает FString::Printf(TEXT("%s|%d"), *InBranch, InCL)
```

<a id="sym-159651"></a>

## FNasBuildGroup::GetGroupKey

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 67 · function

```
FString FNasBuildGroup::GetGroupKey() const
```

Возвращает результат MakeGroupKey с аргументами Branch, CL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает MakeGroupKey(Branch, CL)
```

<a id="sym-159652"></a>

## FNasBuildGroup::MakeFormatKey

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 70 · function

```
FString FNasBuildGroup::MakeFormatKey(const FString & InTargetType,const FString & InFormatName,bool bIsCached)
```

AST · строки 70–73

```
72 Возвращает FString::Printf(TEXT("%s|%s|%s"), *InTargetType, *InFormatName, bIsCached ? TEXT("Local") : TEXT("NAS"))
```

<a id="sym-159653"></a>

## FNasBuildGroup::IsFormatCached

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 76 · function

```
bool FNasBuildGroup::IsFormatCached(const FString & FormatKey)
```

AST · строки 76–79

```
78 Возвращает FormatKey.EndsWith(TEXT("|Local"))
```

<a id="sym-159654"></a>

## FNasBuildGroup::GetBaseFormatKey

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 82 · function

```
FString FNasBuildGroup::GetBaseFormatKey(const FString & FormatKey)
```

AST · строки 82–90

```
84 Объявляет — int32 LastPipe;
85 Если (FormatKey.FindLastChar(TEXT('|'), LastPipe))
87   Возвращает FormatKey.Left(LastPipe)
89 Возвращает FormatKey
```

<a id="sym-159655"></a>

## FNasBuildGroup::GetNumCachedFormats

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 100 · prototype

```
int32 FNasBuildGroup::GetNumCachedFormats() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159627)

Комментарий исходника

```
Number of formats in this group that are locally cached. Compare with GetNumFormats() for full status.
```

<a id="sym-159656"></a>

## FNasBuildGroup::GetNumFormats

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 103 · prototype

```
int32 FNasBuildGroup::GetNumFormats() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159628)

Комментарий исходника

```
Number of unique base formats (ignoring Local/NAS source).
```

<a id="sym-159657"></a>

## FNasBuildGroup::ResolveBestFormats

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 109 · prototype

```
TMap<FString,FString> FNasBuildGroup::ResolveBestFormats() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159629)

Комментарий исходника

```
Resolve the best format key per base key (Local preferred over NAS).
Returns a map of BaseKey -> best full FormatKey.
```

<a id="sym-159658"></a>

## FNasSHKScanner::GetNasLocationFromConfig

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 142 · prototype

```
FString FNasSHKScanner::GetNasLocationFromConfig()
```

[Разбор связанной реализации](symbols-0160.md#sym-159633)

Комментарий исходника

```
Read the SHKFilesLocation from engine config.
[/Script/Engine.ShaderCompilerStats] SHKFilesLocation=... (DefaultGame.ini)
```

<a id="sym-159659"></a>

## FNasSHKScanner::GetBuildRootFromConfig

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 148 · prototype

```
FString FNasSHKScanner::GetBuildRootFromConfig()
```

[Разбор связанной реализации](symbols-0160.md#sym-159635)

Комментарий исходника

```
Read the build root path from ShaderAudit.ini.
[NASBrowser] BuildRoot=... (e.g. \\server\share\Builds\Project)
```

<a id="sym-159660"></a>

## FNasSHKScanner::GetDefaultCacheDir

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 152 · prototype

```
FString FNasSHKScanner::GetDefaultCacheDir()
```

[Разбор связанной реализации](symbols-0160.md#sym-159634)

Комментарий исходника

```
Returns {Project}/Saved/ShaderAuditCache/
```

<a id="sym-159661"></a>

## FNasSHKScanner::GetRelativeCacheSubDir

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 155 · prototype

```
FString FNasSHKScanner::GetRelativeCacheSubDir(const FNasSHKEntry & Entry)
```

[Разбор связанной реализации](symbols-0160.md#sym-159636)

Комментарий исходника

```
Returns the relative cache subdirectory: {Branch}-CL-{CL}/{TargetType}/Metadata
```

<a id="sym-159662"></a>

## FNasSHKScanner::ScanDirectory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 166 · prototype

```
FNasScanResult FNasSHKScanner::ScanDirectory(const FString & Directory,bool bIsCached,TFunction<void (const FNasScanResult &)> OnProgress=nullptr,const std::atomic<bool> * bCancelFlag=nullptr)
```

[Разбор связанной реализации](symbols-0160.md#sym-159637)

Комментарий исходника

```
Scan a directory for .shk files, parse them, and group by Branch+CL.
Uses IterateDirectory for streaming enumeration.

@param Directory       The directory to scan.
@param bIsCached       If true, marks all entries as cached.
@param OnProgress      Called periodically with incremental results (may be called from any thread).
@return Grouped scan results.
```

<a id="sym-159663"></a>

## FNasSHKScanner::ScanLocalCache

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 180 · prototype

```
FNasScanResult FNasSHKScanner::ScanLocalCache(const FString & CacheDir)
```

[Разбор связанной реализации](symbols-0160.md#sym-159639)

Комментарий исходника

```
Scan a local cache directory recursively for ShaderStableInfo-*.shk files.
Extracts Branch/CL/TargetType from the directory path structure:
  {CacheDir}/{Branch}-CL-{CL}/{TargetType}/Metadata/PipelineCaches/ShaderStableInfo-{Lib}-{Format}.shk

@param CacheDir   Root cache directory to scan recursively.
@return Grouped scan results with bIsCached=true.
```

<a id="sym-159664"></a>

## FNasSHKScanner::ScanAsync

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/NasSHKScanner.h, строка 190 · prototype

```
void FNasSHKScanner::ScanAsync(const FString & NasDir,const FString & CacheDir,TFunction<void (FNasScanResult)> OnLocalComplete,TFunction<void (FNasScanResult)> OnNasProgress,TFunction<void (FNasScanResult)> OnNasComplete,TSharedPtr<std::atomic<bool>> CancelToken=nullptr)
```

[Разбор связанной реализации](symbols-0160.md#sym-159641)

Комментарий исходника

```
Launch async scans of both local cache and NAS directories.
Uses branch prefix filtering and posts incremental NAS results to the game thread.

@param OnLocalComplete   Called on game thread when local scan finishes.
@param OnNasProgress     Called on game thread as NAS entries are discovered (incremental).
@param OnNasComplete     Called on game thread when NAS scan finishes.
```

<a id="sym-159665"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditAssetRegistry.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogShaderAuditAssetRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-159666"></a>

## FShaderAuditSession::DetectSubObject

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditAssetRegistry.cpp, строка 17 · function

```
bool FShaderAuditSession::DetectSubObject(const FString & Path,FString & OutOuterPackage,FString & OutOuterLeafName,FString & OutSubObjectLeaf)
```

AST · строки 17–55

```
20 Объявляет — int32 LastDotIdx;
21 Если (!Path.FindLastChar(TEXT('.'), LastDotIdx) || LastDotIdx == 0)
23   Возвращает false
25 Объявляет — const FString LeafAfterDot = Path.Mid(LastDotIdx + 1);
26 Объявляет — const FString BeforeDot = Path.Left(LastDotIdx);
29 Объявляет — TArray<FString> Components;
30 Вызывает BeforeDot.ParseIntoArray(Components, TEXT("/"), true)
32 Цикл — for (int32 i = Components.Num() - 1; i >= 1; --i)
34   Если (Components[i] == Components[i - 1])
41     Объявляет — FString OuterPkg;
42     Цикл — for (int32 j = 0; j < i; ++j)
44       Обновляет OuterPkg операцией += с TEXT("/")
45       Обновляет OuterPkg операцией += с Components[j]
47     Записывает в OutOuterPackage значение OuterPkg
48     Записывает в OutOuterLeafName значение Components[i]
49     Записывает в OutSubObjectLeaf значение LeafAfterDot
50     Возвращает true
54 Возвращает false
```

<a id="sym-159667"></a>

## FShaderAuditSession::SetupMaterialParents

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditAssetRegistry.cpp, строка 57 · function

```
void FShaderAuditSession::SetupMaterialParents(const TMap<FString,FString> & ParentMap)
```

AST с фрагментами · строки 57–129

```
59 Объявляет — TMap<FString, int32> PackagePathToIndex;
63 Вызывает MaterialPackages.Reset()
64 Вызывает MaterialPackages.Reserve(ParentMap.Num())
65 Перебор — for (const TPair<FString, FString>& Pair : ParentMap)
67   Объявляет — const FString& ChildPkg = Pair.Key;
68   Объявляет — const FString& ParentPkg = Pair.Value;
70   Объявляет — const int32 ChildIdx = PackagePathToIndex.FindOrAdd(ChildPkg, MaterialPackages.Num());
71   Если (ChildIdx == MaterialPackages.Num())
73     Объявляет — FMaterialPackage& Pkg = MaterialPackages.AddDefaulted_GetRef();
74     Записывает в Pkg.PackagePath значение ChildPkg
77   Если (!ParentPkg.IsEmpty())
79     Объявляет — const int32 ParentIdx = PackagePathToIndex.FindOrAdd(ParentPkg, MaterialPackages.Num());
80     Если (ParentIdx == MaterialPackages.Num())
82       Объявляет — FMaterialPackage& Pkg = MaterialPackages.AddDefaulted_GetRef();
83       Записывает в Pkg.PackagePath значение ParentPkg
85     Записывает в MaterialPackages[ChildIdx].ParentIndex значение ParentIdx
89 Записывает в NumMaterialParents значение ParentMap.Num()
94 Объявляет — int32 NumMatched = 0;
96 Цикл — for (int32 MatIdx = 0; MatIdx < UniqueMaterials.Num(); ++MatIdx)
98   Объявляет — FString MaterialPackageName = FPackageName::ObjectPathToPackageName(UniqueMaterials[MatIdx].Path);
99   Объявляет — const int32* PkgIdx = PackagePathToIndex.Find(MaterialPackageName);
100   Если (PkgIdx == nullptr)
102     Объявляет — FString OuterLeaf, SubObjLeaf;
103     Если (DetectSubObject(UniqueMaterials[MatIdx].Path, MaterialPackageName, OuterLeaf, SubObjLeaf))
105       Записывает в PkgIdx значение PackagePathToIndex.Find(MaterialPackageName)
109   Если (PkgIdx)
111     Записывает в UniqueMaterials[MatIdx].PackageIndex значение *PkgIdx
112     Операция — ++NumMatched
114   Иначе
116     Вызывает UE_LOGF(LogShaderAuditAssetRegistry, Warning, "Material hierarchy: Uable to find package %ls for %ls", *MaterialPackageName, *UniqueMaterials[MatIdx].Path)
122 Объявляет — const float Pct = UniqueMaterials.Num() > 0 ? 100.f * static_cast<float>(NumMatched) / static_cast<float>(UniqueMaterials.Num()) : 0.f;
126 Вызывает UE_LOGF(LogShaderAuditAssetRegistry, Display, "Material hierarchy: %d packages, %d parent links matched (%.1f%% of %d materials)", MaterialPackages.Num(), NumMatched, Pct, UniqueMaterials.Num())
```

<a id="sym-159668"></a>

## FShaderAuditSession::BuildHierarchyPath

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditAssetRegistry.cpp, строка 131 · function

```
FString FShaderAuditSession::BuildHierarchyPath(int32 MaterialIndex) const
```

AST · строки 131–185

```
133 Вызывает check(UniqueMaterials.IsValidIndex(MaterialIndex))
135 Объявляет — const int32 PkgIdx = UniqueMaterials[MaterialIndex].PackageIndex;
136 Если (PkgIdx == INDEX_NONE)
138   Возвращает FString()
143 Объявляет — TArray<int32, TInlineAllocator<8>> Chain;
144 Объявляет — TBitArray<> Visited;
145 Вызывает Visited.Init(false, MaterialPackages.Num())
146 Объявляет — int32 Current = PkgIdx;
147 Цикл с условием — while (Current != INDEX_NONE)
149   Вызывает check(MaterialPackages.IsValidIndex(Current))
150   Если (Visited[Current])
152     Вызывает UE_LOGF(LogShaderAuditAssetRegistry, Warning, "Cyclic parent chain detected at package index %d (%ls) -- truncating hierarchy path", Current, *MaterialPackages[Current].PackagePath)
155     Выходит из ближайшего цикла или switch — break;
157   Записывает в Visited[Current] значение true
158   Вызывает Chain.Add(Current)
159   Записывает в Current значение MaterialPackages[Current].ParentIndex
163 Вызывает Algo::Reverse(Chain)
168 Объявляет — FString Result;
169 Цикл — for (int32 i = 0; i < Chain.Num(); ++i)
171   Объявляет — const FString LeafName = FPaths::GetPathLeaf(MaterialPackages[Chain[i]].PackagePath);
172   Обновляет Result операцией += с TEXT("/")
173   Обновляет Result операцией += с LeafName
174   Обновляет Result операцией += с TEXT("_")
175   Вызывает Result.AppendInt(Chain[i])
179 Обновляет Result операцией += с TEXT("/")
180 Обновляет Result операцией += с FPaths::GetPathLeaf(UniqueMaterials[MaterialIndex].Path)
181 Обновляет Result операцией += с TEXT("_")
182 Вызывает Result.AppendInt(MaterialIndex)
184 Возвращает Result
```

<a id="sym-159669"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditCoreModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogShaderAudit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-159670"></a>

## IMPLEMENT_MODULE

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditCoreModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ShaderAuditCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-159671"></a>

## ParseSizeLiteral

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 13 · function

```
bool ParseSizeLiteral(const FString & Str,int64 & OutBytes)
```

AST · строки 13–47

```
15 Объявляет — FString Upper = Str.ToUpper().TrimStartAndEnd();
16 Объявляет — double Multiplier = 1.0;
17 Объявляет — FString NumPart = Upper;
19 Если (Upper.EndsWith(TEXT("GB")))
21   Записывает в Multiplier значение 1024.0 * 1024.0 * 1024.0
22   Записывает в NumPart значение Upper.LeftChop(2)
24 Иначе
24   Если (Upper.EndsWith(TEXT("MB")))
26     Записывает в Multiplier значение 1024.0 * 1024.0
27     Записывает в NumPart значение Upper.LeftChop(2)
29   Иначе
29     Если (Upper.EndsWith(TEXT("KB")))
31       Записывает в Multiplier значение 1024.0
32       Записывает в NumPart значение Upper.LeftChop(2)
34     Иначе
34       Если (Upper.EndsWith(TEXT("B")))
36         Записывает в NumPart значение Upper.LeftChop(1)
39 Если (NumPart.IsEmpty())
41   Возвращает false
44 Объявляет — double Val = FCString::Atod(*NumPart);
45 Записывает в OutBytes значение static_cast<int64>(Val * Multiplier)
46 Возвращает true
```

<a id="sym-159672"></a>

## ParseFilterFieldName

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 49 · function

```
bool ParseFilterFieldName(FStringView Name,EShaderFilterField & OutField)
```

AST · строки 49–70

```
51 Объявляет — static const TMap<FString, EShaderFilterField> Map = { { TEXT("asset.name"), EShaderFilterField::AssetName }, { TEXT("asset.path"), EShaderFilterField::AssetPath }, { TEXT("asset.class"), EShaderFilterField::AssetClass }, { TEXT("shader.type"), EShaderFilterField::ShaderType }, { TEXT("shader.vftype"), EShaderFilterField::VFType }, { TEXT("shader.perm"), EShaderFilterField::Permutation }, { TEXT("shader.hash"), EShaderFilterField::Hash }, { TEXT("shader.refcount"), EShaderFilterField::RefCount }, { TEXT("shader.size"), EShaderFilterField::Size }, };
63 Объявляет — const EShaderFilterField* Found = Map.Find(FString(Name).ToLower());
64 Если (Found)
66   Записывает в OutField значение *Found
67   Возвращает true
69 Возвращает false
```

<a id="sym-159673"></a>

## ParseFilterOp

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 72 · function

```
bool ParseFilterOp(FStringView OpStr,EShaderFilterOp & OutOp)
```

AST · строки 72–82

```
74 Если (OpStr == TEXT("=="))
74   Записывает в OutOp значение EShaderFilterOp::Equal
74   Возвращает true
75 Если (OpStr == TEXT("!="))
75   Записывает в OutOp значение EShaderFilterOp::NotEqual
75   Возвращает true
76 Если (OpStr == TEXT("<"))
76   Записывает в OutOp значение EShaderFilterOp::LessThan
76   Возвращает true
77 Если (OpStr == TEXT(">"))
77   Записывает в OutOp значение EShaderFilterOp::GreaterThan
77   Возвращает true
78 Если (OpStr == TEXT("<="))
78   Записывает в OutOp значение EShaderFilterOp::LessEqual
78   Возвращает true
79 Если (OpStr == TEXT(">="))
79   Записывает в OutOp значение EShaderFilterOp::GreaterEqual
79   Возвращает true
80 Если (OpStr.Equals(TEXT("contains"), ESearchCase::IgnoreCase))
80   Записывает в OutOp значение EShaderFilterOp::Contains
80   Возвращает true
81 Возвращает false
```

<a id="sym-159674"></a>

## IsOperatorChar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 84 · function

```
bool IsOperatorChar(TCHAR Ch)
```

AST · строки 84–87

```
86 Возвращает Ch == '=' || Ch == '!' || Ch == '<' || Ch == '>' || Ch == '&' || Ch == '|'
```

<a id="sym-159675"></a>

## TokenizeFilterExpression

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 89 · function

```
TArray<FStringView> TokenizeFilterExpression(const FString & Input)
```

AST · строки 89–218

```
91 Операция — enum class EState : uint8 { Whitespace, Word, Operator, Quoted }
93 Объявляет — TArray<FStringView> Tokens;
94 Объявляет — const TCHAR* Data = *Input;
95 Объявляет — const int32 Len = Input.Len();
96 Объявляет — EState State = EState::Whitespace;
97 Объявляет — int32 TokenStart = 0;
98 Объявляет — TCHAR QuoteChar = 0;
100 Объявляет — auto Emit = [&](int32 Start, int32 End) { if (End > Start) { Tokens.Add(FStringView(Data + Start, End - Start)); } };
108 Цикл — for (int32 Pos = 0; Pos < Len; ++Pos)
110   Объявляет — TCHAR Ch = Data[Pos];
112   Выбор ветви — switch (State)
114     Ветка EState::Whitespace
115       Если (FChar::IsWhitespace(Ch))
119       Иначе
119         Если (Ch == '"' || Ch == '\'')
121           Записывает в QuoteChar значение Ch
122           Записывает в TokenStart значение Pos + 1
123           Записывает в State значение EState::Quoted
125         Иначе
125           Если (Ch == '(' || Ch == ')')
127             Вызывает Emit(Pos, Pos + 1)
129           Иначе
129             Если (IsOperatorChar(Ch))
131               Записывает в TokenStart значение Pos
132               Записывает в State значение EState::Operator
134             Иначе
136               Записывает в TokenStart значение Pos
137               Записывает в State значение EState::Word
139       Выходит из ближайшего цикла или switch — break;
141     Ветка EState::Word
142       Если (FChar::IsWhitespace(Ch))
144         Вызывает Emit(TokenStart, Pos)
145         Записывает в State значение EState::Whitespace
147       Иначе
147         Если (Ch == '"' || Ch == '\'')
149           Вызывает Emit(TokenStart, Pos)
150           Записывает в QuoteChar значение Ch
151           Записывает в TokenStart значение Pos + 1
152           Записывает в State значение EState::Quoted
154         Иначе
154           Если (Ch == '(' || Ch == ')')
156             Вызывает Emit(TokenStart, Pos)
157             Вызывает Emit(Pos, Pos + 1)
158             Записывает в State значение EState::Whitespace
160           Иначе
160             Если (IsOperatorChar(Ch))
162               Вызывает Emit(TokenStart, Pos)
163               Записывает в TokenStart значение Pos
164               Записывает в State значение EState::Operator
167       Выходит из ближайшего цикла или switch — break;
169     Ветка EState::Operator
170       Если (IsOperatorChar(Ch))
174       Иначе
176         Вызывает Emit(TokenStart, Pos)
177         Если (FChar::IsWhitespace(Ch))
179           Записывает в State значение EState::Whitespace
181         Иначе
181           Если (Ch == '"' || Ch == '\'')
183             Записывает в QuoteChar значение Ch
184             Записывает в TokenStart значение Pos + 1
185             Записывает в State значение EState::Quoted
187           Иначе
187             Если (Ch == '(' || Ch == ')')
189               Вызывает Emit(Pos, Pos + 1)
190               Записывает в State значение EState::Whitespace
192             Иначе
194               Записывает в TokenStart значение Pos
195               Записывает в State значение EState::Word
198       Выходит из ближайшего цикла или switch — break;
200     Ветка EState::Quoted
201       Если (Ch == QuoteChar)
203         Вызывает Emit(TokenStart, Pos)
204         Записывает в State значение EState::Whitespace
207       Выходит из ближайшего цикла или switch — break;
212 Если (State != EState::Whitespace)
214   Вызывает Emit(TokenStart, Len)
217 Возвращает Tokens
```

<a id="sym-159676"></a>

## TokenizeFilterExpression::__anon4cc71fec0102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 101 · function

```
TokenizeFilterExpression::__anon4cc71fec0102(int32 Start, int32 End)
```

Лямбда AST · строки 101–106

```
100 Захват лямбды — [&]
102 Если (End > Start)
104   Вызывает Tokens.Add(FStringView(Data + Start, End - Start))
```

<a id="sym-159677"></a>

## FFilterParser::FFilterParser

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 236 · function

```
FFilterParser::FFilterParser(const TArray<FStringView> & InTokens)
```

AST · строки 236–236

```
236 Инициализирует — : Tokens(InTokens)
236 Пустое тело функции.
```

<a id="sym-159678"></a>

## FFilterParser::AtEnd

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 238 · function

```
bool FFilterParser::AtEnd() const
```

AST · строки 238–238

```
238 Возвращает Pos >= Tokens.Num()
```

<a id="sym-159679"></a>

## FFilterParser::Peek

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 239 · function

```
FStringView FFilterParser::Peek() const
```

AST · строки 239–239

```
239 Возвращает AtEnd() ? FStringView() : Tokens[Pos]
```

<a id="sym-159680"></a>

## FFilterParser::Consume

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 240 · function

```
FStringView FFilterParser::Consume()
```

AST · строки 240–240

```
240 Возвращает AtEnd() ? FStringView() : Tokens[Pos++]
```

<a id="sym-159681"></a>

## FFilterParser::ParseExpr

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 242 · function

```
bool FFilterParser::ParseExpr(FShaderFilterNode & Out)
```

Возвращает результат ParseOr с аргументами Out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает ParseOr(Out)
```

<a id="sym-159682"></a>

## FFilterParser::ParseOr

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 247 · function

```
bool FFilterParser::ParseOr(FShaderFilterNode & Out)
```

AST · строки 247–272

```
249 Объявляет — FShaderFilterNode Left;
250 Если (!ParseAnd(Left))
250   Возвращает false
252 Если (!AtEnd() && Peek() == TEXT("||"))
254   Объявляет — FShaderFilterNode OrNode;
255   Записывает в OrNode.Type значение FShaderFilterNode::EType::Or
256   Вызывает OrNode.Children.Add(MoveTemp(Left))
258   Цикл с условием — while (!AtEnd() && Peek() == TEXT("||"))
260     Вызывает Consume()
261     Объявляет — FShaderFilterNode Right;
262     Если (!ParseAnd(Right))
262       Возвращает false
263     Вызывает OrNode.Children.Add(MoveTemp(Right))
265   Записывает в Out значение MoveTemp(OrNode)
267 Иначе
269   Записывает в Out значение MoveTemp(Left)
271 Возвращает true
```

<a id="sym-159683"></a>

## FFilterParser::ParseAnd

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 274 · function

```
bool FFilterParser::ParseAnd(FShaderFilterNode & Out)
```

AST · строки 274–299

```
276 Объявляет — FShaderFilterNode Left;
277 Если (!ParseUnary(Left))
277   Возвращает false
279 Если (!AtEnd() && Peek() == TEXT("&&"))
281   Объявляет — FShaderFilterNode AndNode;
282   Записывает в AndNode.Type значение FShaderFilterNode::EType::And
283   Вызывает AndNode.Children.Add(MoveTemp(Left))
285   Цикл с условием — while (!AtEnd() && Peek() == TEXT("&&"))
287     Вызывает Consume()
288     Объявляет — FShaderFilterNode Right;
289     Если (!ParseUnary(Right))
289       Возвращает false
290     Вызывает AndNode.Children.Add(MoveTemp(Right))
292   Записывает в Out значение MoveTemp(AndNode)
294 Иначе
296   Записывает в Out значение MoveTemp(Left)
298 Возвращает true
```

<a id="sym-159684"></a>

## FFilterParser::ParseUnary

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 301 · function

```
bool FFilterParser::ParseUnary(FShaderFilterNode & Out)
```

AST · строки 301–314

```
303 Если (!AtEnd() && Peek() == TEXT("!"))
305   Вызывает Consume()
306   Объявляет — FShaderFilterNode Inner;
307   Если (!ParseUnary(Inner))
307     Возвращает false
309   Записывает в Out.Type значение FShaderFilterNode::EType::Not
310   Вызывает Out.Children.Add(MoveTemp(Inner))
311   Возвращает true
313 Возвращает ParseAtom(Out)
```

<a id="sym-159685"></a>

## FFilterParser::ParseAtom

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 316 · function

```
bool FFilterParser::ParseAtom(FShaderFilterNode & Out)
```

AST · строки 316–371

```
318 Если (!AtEnd() && Peek() == TEXT("("))
320   Вызывает Consume()
321   Если (!ParseExpr(Out))
321     Возвращает false
322   Если (AtEnd() || Peek() != TEXT(")"))
324     Записывает в Error значение TEXT("Expected ')'")
325     Возвращает false
327   Вызывает Consume()
328   Возвращает true
332 Если (AtEnd())
334   Записывает в Error значение TEXT("Expected field name")
335   Возвращает false
338 Объявляет — FStringView FieldStr = Consume();
339 Объявляет — EShaderFilterField Field;
340 Если (!ParseFilterFieldName(FieldStr, Field))
342   Записывает в Error значение FString::Printf(TEXT("Unknown field: '%.*s'"), FieldStr.Len(), FieldStr.GetData())
343   Возвращает false
346 Если (AtEnd())
348   Записывает в Error значение TEXT("Expected operator after field name")
349   Возвращает false
352 Объявляет — FStringView OpStr = Consume();
353 Объявляет — EShaderFilterOp Op;
354 Если (!ParseFilterOp(OpStr, Op))
356   Записывает в Error значение FString::Printf(TEXT("Unknown operator: '%.*s'"), OpStr.Len(), OpStr.GetData())
357   Возвращает false
360 Если (AtEnd())
362   Записывает в Error значение TEXT("Expected value after operator")
363   Возвращает false
366 Записывает в Out.Type значение FShaderFilterNode::EType::Clause
367 Записывает в Out.Field значение Field
368 Записывает в Out.Op значение Op
369 Записывает в Out.Value значение FString(Consume())
370 Возвращает true
```

<a id="sym-159686"></a>

## FShaderFilterNode::Parse

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 374 · function

```
bool FShaderFilterNode::Parse(const FString & Expression,FShaderFilterNode & OutRoot,FString & OutError)
```

AST · строки 374–397

```
376 Объявляет — TArray<FStringView> Tokens = TokenizeFilterExpression(Expression);
377 Если (Tokens.Num() == 0)
379   Записывает в OutError значение TEXT("Empty expression")
380   Возвращает false
383 Объявляет — FFilterParser Parser(Tokens);
384 Если (!Parser.ParseExpr(OutRoot))
386   Записывает в OutError значение Parser.Error
387   Возвращает false
390 Если (!Parser.AtEnd())
392   Записывает в OutError значение FString::Printf(TEXT("Unexpected token: '%.*s'"), Parser.Peek().Len(), Parser.Peek().GetData())
393   Возвращает false
396 Возвращает true
```

<a id="sym-159687"></a>

## FShaderFilterNode::Evaluate

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 403 · function

```
bool FShaderFilterNode::Evaluate(int32 Idx,const FShaderAuditSession & Session) const
```

AST · строки 403–514

```
405 Выбор ветви — switch (Type)
407   Ветка EType::And
408     Перебор — for (const FShaderFilterNode& Child : Children)
410       Если (!Child.Evaluate(Idx, Session))
410         Возвращает false
412     Возвращает true
414   Ветка EType::Or
415     Перебор — for (const FShaderFilterNode& Child : Children)
417       Если (Child.Evaluate(Idx, Session))
417         Возвращает true
419     Возвращает false
421   Ветка EType::Not
422     Возвращает Children.Num() > 0 && !Children[0].Evaluate(Idx, Session)
424   Ветка EType::Clause
425     Выходит из ближайшего цикла или switch — break;
429 Вызывает check(Session.StableShaderKeyAndValueArray.IsValidIndex(Idx))
430 Вызывает check(Session.EntryMaterialIndex.IsValidIndex(Idx))
431 Объявляет — const FStableShaderKeyAndValue& Entry = Session.StableShaderKeyAndValueArray[Idx];
434 Объявляет — auto CompareNumeric = [this](int64 FieldVal) -> bool { int64 TestVal = 0; ParseSizeLiteral(Value, TestVal); switch (Op) { case EShaderFilterOp::Equal: return FieldVal == TestVal; case EShaderFilterOp::NotEqual: return FieldVal != TestVal; case EShaderFilterOp::LessThan: return FieldVal < TestVal; case EShaderFilterOp::GreaterThan: return FieldVal > TestVal; case EShaderFilterOp::LessEqual: return FieldVal <= TestVal; case EShaderFilterOp::GreaterEqual: return FieldVal >= TestVal; default: return false; } };
452 Объявляет — auto CompareString = [this](const FString& FieldVal) -> bool { switch (Op) { case EShaderFilterOp::Equal: return FieldVal.Equals(Value, ESearchCase::IgnoreCase); case EShaderFilterOp::NotEqual: return !FieldVal.Equals(Value, ESearchCase::IgnoreCase); case EShaderFilterOp::Contains: return FieldVal.Contains(Value, ESearchCase::IgnoreCase); case EShaderFilterOp::LessThan: return FieldVal < Value; case EShaderFilterOp::GreaterThan: return FieldVal > Value; case EShaderFilterOp::LessEqual: return FieldVal <= Value; case EShaderFilterOp::GreaterEqual: return FieldVal >= Value; default: return false; } };
467 Выбор ветви — switch (Field)
469   Ветка EShaderFilterField::AssetName
471     Объявляет — const FString& Path = Session.UniqueMaterials[Session.EntryMaterialIndex[Idx]].Path;
472     Объявляет — int32 LastSlash = INDEX_NONE;
473     Вызывает Path.FindLastChar(TEXT('/'), LastSlash)
474     Объявляет — FString Name = (LastSlash != INDEX_NONE) ? Path.Mid(LastSlash + 1) : Path;
475     Возвращает CompareString(Name)
477   Ветка EShaderFilterField::AssetPath
478     Возвращает CompareString(Session.UniqueMaterials[Session.EntryMaterialIndex[Idx]].Path)
480   Ветка EShaderFilterField::AssetClass
481     Возвращает CompareString(Session.UniqueMaterials[Session.EntryMaterialIndex[Idx]].ClassName)
483   Ветка EShaderFilterField::ShaderType
484     Возвращает CompareString(Entry.ShaderType.ToString())
486   Ветка EShaderFilterField::VFType
487     Возвращает CompareString(Entry.VFType.ToString())
489   Ветка EShaderFilterField::Permutation
490     Возвращает CompareString(Entry.PermutationId.ToString())
492   Ветка EShaderFilterField::Hash
493     Возвращает CompareString(Entry.OutputHash.ToString())
495   Ветка EShaderFilterField::RefCount
497     Возвращает CompareNumeric(Session.GetHashRefCount(Entry.OutputHash))
499   Ветка EShaderFilterField::Size
501     Объявляет — int64 Size = 0;
502     Объявляет — uint8 Frequency = 0;
503     Объявляет — uint32 CompressedSize = 0;
504     Объявляет — uint32 UncompressedSize = 0;
505     Если (Session.GetShaderBytecodeInfo(Entry.OutputHash, Frequency, CompressedSize, UncompressedSize))
507       Записывает в Size значение CompressedSize
509     Возвращает CompareNumeric(Size)
511   Ветка default
512     Возвращает false
```

<a id="sym-159688"></a>

## FShaderFilterNode::Evaluate::__anon4cc71fec0202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 435 · function

```
bool FShaderFilterNode::Evaluate::__anon4cc71fec0202(int64 FieldVal)
```

Лямбда AST · строки 435–449

```
434 Захват лямбды — [this]
436 Объявляет — int64 TestVal = 0;
437 Вызывает ParseSizeLiteral(Value, TestVal)
439 Выбор ветви — switch (Op)
441   Ветка EShaderFilterOp::Equal
441     Возвращает FieldVal == TestVal
442   Ветка EShaderFilterOp::NotEqual
442     Возвращает FieldVal != TestVal
443   Ветка EShaderFilterOp::LessThan
443     Возвращает FieldVal < TestVal
444   Ветка EShaderFilterOp::GreaterThan
444     Возвращает FieldVal > TestVal
445   Ветка EShaderFilterOp::LessEqual
445     Возвращает FieldVal <= TestVal
446   Ветка EShaderFilterOp::GreaterEqual
446     Возвращает FieldVal >= TestVal
447   Ветка default
447     Возвращает false
```

<a id="sym-159689"></a>

## FShaderFilterNode::Evaluate::__anon4cc71fec0302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 453 · function

```
bool FShaderFilterNode::Evaluate::__anon4cc71fec0302(const FString& FieldVal)
```

Лямбда AST · строки 453–465

```
452 Захват лямбды — [this]
454 Выбор ветви — switch (Op)
456   Ветка EShaderFilterOp::Equal
456     Возвращает FieldVal.Equals(Value, ESearchCase::IgnoreCase)
457   Ветка EShaderFilterOp::NotEqual
457     Возвращает !FieldVal.Equals(Value, ESearchCase::IgnoreCase)
458   Ветка EShaderFilterOp::Contains
458     Возвращает FieldVal.Contains(Value, ESearchCase::IgnoreCase)
459   Ветка EShaderFilterOp::LessThan
459     Возвращает FieldVal < Value
460   Ветка EShaderFilterOp::GreaterThan
460     Возвращает FieldVal > Value
461   Ветка EShaderFilterOp::LessEqual
461     Возвращает FieldVal <= Value
462   Ветка EShaderFilterOp::GreaterEqual
462     Возвращает FieldVal >= Value
463   Ветка default
463     Возвращает false
```

<a id="sym-159690"></a>

## CollectFieldValues

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 520 · function

```
void CollectFieldValues(const FShaderAuditSession & Session,EShaderFilterField InField,TSet<FString> & OutValues)
```

AST · строки 520–540

```
525 Объявляет — const int32 Num = Session.StableShaderKeyAndValueArray.Num();
526 Объявляет — const int32 MaxSamples = FMath::Min(Num, 50000);
527 Цикл — for (int32 Idx = 0; Idx < MaxSamples; ++Idx)
529   Объявляет — FString Val;
530   Выбор ветви — switch (InField)
532     Ветка EShaderFilterField::AssetClass
532       Записывает в Val значение Session.UniqueMaterials[Session.EntryMaterialIndex[Idx]].ClassName
532       Выходит из ближайшего цикла или switch — break;
533     Ветка EShaderFilterField::ShaderType
533       Записывает в Val значение Session.StableShaderKeyAndValueArray[Idx].ShaderType.ToString()
533       Выходит из ближайшего цикла или switch — break;
534     Ветка EShaderFilterField::VFType
534       Записывает в Val значение Session.StableShaderKeyAndValueArray[Idx].VFType.ToString()
534       Выходит из ближайшего цикла или switch — break;
535     Ветка EShaderFilterField::Permutation
535       Записывает в Val значение Session.StableShaderKeyAndValueArray[Idx].PermutationId.ToString()
535       Выходит из ближайшего цикла или switch — break;
536     Ветка default
536       Завершает вызов без значения
538   Если (!Val.IsEmpty())
538     Вызывает OutValues.Add(Val)
```

<a id="sym-159691"></a>

## ClassifyTokens

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 554 · function

```
EFilterSuggestionState ClassifyTokens(const TArray<FStringView> & Tokens,bool bTrailingWhitespace)
```

AST · строки 554–615

```
558 Если (Tokens.Num() == 0)
560   Возвращает EFilterSuggestionState::ExpectField
565 Объявляет — EFilterSuggestionState State = EFilterSuggestionState::ExpectField;
566 Объявляет — EShaderFilterField DummyField;
567 Объявляет — EShaderFilterOp DummyOp;
569 Объявляет — const int32 CommittedCount = bTrailingWhitespace ? Tokens.Num() : Tokens.Num() - 1;
570 Цикл — for (int32 i = 0; i < CommittedCount; ++i)
572   Объявляет — FStringView Token = Tokens[i];
573   Объявляет — bool bIsField = ParseFilterFieldName(Token, DummyField);
574   Объявляет — bool bIsOp = ParseFilterOp(Token, DummyOp);
575   Объявляет — bool bIsLogic = (Token == TEXTVIEW("&&") || Token == TEXTVIEW("||") || Token == TEXTVIEW("(") || Token == TEXTVIEW("!"));
578   Выбор ветви — switch (State)
580     Ветка EFilterSuggestionState::ExpectField
581       Если (bIsField)
581         Записывает в State значение EFilterSuggestionState::ExpectOperator
582       Иначе
582         Если (bIsLogic)
582           Записывает в State значение EFilterSuggestionState::ExpectField
583       Выходит из ближайшего цикла или switch — break;
584     Ветка EFilterSuggestionState::ExpectOperator
585       Если (bIsOp)
585         Записывает в State значение EFilterSuggestionState::ExpectValue
586       Выходит из ближайшего цикла или switch — break;
587     Ветка EFilterSuggestionState::ExpectValue
589       Записывает в State значение EFilterSuggestionState::ExpectLogicOp
590       Выходит из ближайшего цикла или switch — break;
591     Ветка EFilterSuggestionState::ExpectLogicOp
592       Если (bIsLogic)
592         Записывает в State значение EFilterSuggestionState::ExpectField
593       Выходит из ближайшего цикла или switch — break;
594     Ветка default
595       Выходит из ближайшего цикла или switch — break;
601 Если (bTrailingWhitespace)
603   Возвращает State
608 Выбор ветви — switch (State)
610   Ветка EFilterSuggestionState::ExpectField
610     Возвращает EFilterSuggestionState::PartialField
611   Ветка EFilterSuggestionState::ExpectOperator
611     Возвращает EFilterSuggestionState::PartialOperator
612   Ветка EFilterSuggestionState::ExpectValue
612     Возвращает EFilterSuggestionState::PartialValue
613   Ветка default
613     Возвращает State
```

<a id="sym-159692"></a>

## GetShaderFilterSuggestions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 617 · function

```
void GetShaderFilterSuggestions(const FString & Text,const FShaderAuditSession * Session,TArray<FString> & OutSuggestions)
```

AST · строки 617–735

```
622 Объявляет — static const FString FieldNames[] = { TEXT("asset.name"), TEXT("asset.path"), TEXT("asset.class"), TEXT("shader.type"), TEXT("shader.vftype"), TEXT("shader.perm"), TEXT("shader.hash"), TEXT("shader.refcount"), TEXT("shader.size") };
627 Объявляет — static const FString Operators[] = { TEXT("=="), TEXT("!="), TEXT("<"), TEXT(">"), TEXT("<="), TEXT(">="), TEXT("contains") };
630 Объявляет — static const FString LogicOps[] = { TEXT("&&"), TEXT("||") };
635 Объявляет — TArray<FStringView> Tokens = TokenizeFilterExpression(Text);
636 Если (Tokens.Num() > 0 && Text.Len() > 0)
638   Объявляет — FStringView Last = Tokens.Last();
639   Объявляет — const int32 TokenEnd = static_cast<int32>(Last.GetData() + Last.Len() - *Text);
640   Если (!FChar::IsWhitespace(Text[Text.Len() - 1]) && TokenEnd != Text.Len())
642     Завершает вызов без значения
646 Объявляет — bool bTrailingWhitespace = Text.Len() > 0 && FChar::IsWhitespace(Text[Text.Len() - 1]);
647 Объявляет — EFilterSuggestionState State = ClassifyTokens(Tokens, bTrailingWhitespace);
650 Объявляет — FString Prefix;
651 Объявляет — FStringView LastToken;
652 Если (Tokens.Num() > 0 && !bTrailingWhitespace)
654   Записывает в LastToken значение Tokens.Last()
655   Объявляет — const int32 LastTokenOffset = static_cast<int32>(LastToken.GetData() - *Text);
656   Записывает в Prefix значение Text.Left(LastTokenOffset)
658 Иначе
660   Записывает в Prefix значение Text
664 Объявляет — auto FindActiveField = [&]() -> EShaderFilterField { EShaderFilterField Field; for (int32 i = Tokens.Num() - 1; i >= 0; --i) { if (ParseFilterFieldName(Tokens[i], Field)) { return Field; } } return EShaderFilterField::AssetName; };
677 Объявляет — auto Suggest = [&](const FString& Word) { OutSuggestions.Add(Prefix + Word); };
682 Объявляет — FString Partial(LastToken);
684 Выбор ветви — switch (State)
686   Ветка EFilterSuggestionState::ExpectField
687     Перебор — for (const FString& F : FieldNames)
687       Вызывает Suggest(F)
688     Выходит из ближайшего цикла или switch — break;
690   Ветка EFilterSuggestionState::ExpectOperator
691     Перебор — for (const FString& Op : Operators)
691       Вызывает Suggest(Op)
692     Выходит из ближайшего цикла или switch — break;
694   Ветка EFilterSuggestionState::ExpectValue
695     Если (Session)
697       Объявляет — TSet<FString> Values;
698       Вызывает CollectFieldValues(*Session, FindActiveField(), Values)
699       Перебор — for (const FString& V : Values)
699         Вызывает Suggest(V)
700       Вызывает OutSuggestions.Sort()
702     Выходит из ближайшего цикла или switch — break;
704   Ветка EFilterSuggestionState::ExpectLogicOp
705     Перебор — for (const FString& L : LogicOps)
705       Вызывает Suggest(L)
706     Выходит из ближайшего цикла или switch — break;
708   Ветка EFilterSuggestionState::PartialField
709     Перебор — for (const FString& F : FieldNames)
711       Если (F.Contains(Partial, ESearchCase::IgnoreCase))
711         Вызывает Suggest(F)
713     Выходит из ближайшего цикла или switch — break;
715   Ветка EFilterSuggestionState::PartialOperator
716     Перебор — for (const FString& Op : Operators)
718       Если (Op.Contains(Partial, ESearchCase::IgnoreCase))
718         Вызывает Suggest(Op)
720     Выходит из ближайшего цикла или switch — break;
722   Ветка EFilterSuggestionState::PartialValue
723     Если (Session)
725       Объявляет — TSet<FString> Values;
726       Вызывает CollectFieldValues(*Session, FindActiveField(), Values)
727       Перебор — for (const FString& V : Values)
729         Если (V.Contains(Partial, ESearchCase::IgnoreCase))
729           Вызывает Suggest(V)
731       Вызывает OutSuggestions.Sort()
733     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-159693"></a>

## GetShaderFilterSuggestions::__anon4cc71fec0402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 665 · function

```
EShaderFilterField GetShaderFilterSuggestions::__anon4cc71fec0402()
```

Лямбда AST · строки 665–675

```
664 Захват лямбды — [&]
666 Объявляет — EShaderFilterField Field;
667 Цикл — for (int32 i = Tokens.Num() - 1; i >= 0; --i)
669   Если (ParseFilterFieldName(Tokens[i], Field))
671     Возвращает Field
674 Возвращает EShaderFilterField::AssetName
```

<a id="sym-159694"></a>

## GetShaderFilterSuggestions::__anon4cc71fec0502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 678 · function

```
GetShaderFilterSuggestions::__anon4cc71fec0502(const FString& Word)
```

Лямбда AST · строки 678–680

```
677 Захват лямбды — [&]
679 Вызывает OutSuggestions.Add(Prefix + Word)
```

<a id="sym-159695"></a>

## BuildVisibleShaders

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditFilter.cpp, строка 741 · function

```
void BuildVisibleShaders(const FShaderAuditSession & Session,const TArray<FShaderFilterNode> & Filters,int32 MaxRefCount,TBitArray<> & OutVisible)
```

AST · строки 741–775

```
747 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildVisibleShaders)
749 Объявляет — const int32 Num = Session.StableShaderKeyAndValueArray.Num();
750 Вызывает OutVisible.Init(true, Num)
752 Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
755   Если (MaxRefCount > 0)
757     Объявляет — const int32 RC = Session.GetHashRefCount(Session.StableShaderKeyAndValueArray[Idx].OutputHash);
758     Если (RC > MaxRefCount)
760       Записывает в OutVisible[Idx] значение false
761       Переходит к следующей итерации — continue;
766   Перебор — for (const FShaderFilterNode& Filter : Filters)
768     Если (!Filter.Evaluate(Idx, Session))
770       Записывает в OutVisible[Idx] значение false
771       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-159696"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogShaderAuditSession,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-159697"></a>

## FShaderAuditSession::AllocateSessionId

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 19 · function

```
int32 FShaderAuditSession::AllocateSessionId()
```

Возвращает результат GNextSessionId.fetch_add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает GNextSessionId.fetch_add(1)
```

<a id="sym-159698"></a>

## FShaderAuditSession::GetSessions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 28 · function

```
TArray<TSharedPtr<FShaderAuditSession>> & FShaderAuditSession::GetSessions()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static TArray<TSharedPtr<FShaderAuditSession>> GSessions;
31 Возвращает GSessions
```

<a id="sym-159699"></a>

## FShaderAuditSession::FindSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 34 · function

```
TSharedPtr<FShaderAuditSession> FShaderAuditSession::FindSession(int32 Id)
```

AST · строки 34–44

```
36 Перебор — for (const TSharedPtr<FShaderAuditSession>& S : GetSessions())
38   Если (S.IsValid() && S->SessionId == Id)
40     Возвращает S
43 Возвращает nullptr
```

<a id="sym-159700"></a>

## FShaderAuditSession::CloseSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 46 · function

```
bool FShaderAuditSession::CloseSession(int32 Id)
```

AST · строки 46–65

```
49 Объявляет — TArray<IShaderAuditExtension*> Extensions = IModularFeatures::Get().GetModularFeatureImplementations<IShaderAuditExtension>(IShaderAuditExtension::FeatureName);
50 Перебор — for (IShaderAuditExtension* Extension : Extensions)
52   Вызывает Extension->OnSessionClosed(Id)
55 Объявляет — TArray<TSharedPtr<FShaderAuditSession>>& Sessions = GetSessions();
56 Цикл — for (int32 i = 0; i < Sessions.Num(); ++i)
58   Если (Sessions[i].IsValid() && Sessions[i]->SessionId == Id)
60     Вызывает Sessions.RemoveAt(i)
61     Возвращает true
64 Возвращает false
```

<a id="sym-159701"></a>

## FShaderAuditSession::InitFromFullName

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 70 · function

```
void FShaderAuditSession::InitFromFullName(const FString & FullName,FString & OutPath,FString & OutClassName)
```

AST · строки 70–83

```
72 Объявляет — int32 FirstDotIndex;
73 Если (FullName.FindChar(' ', FirstDotIndex))
75   Записывает в OutClassName значение FullName.Left(FirstDotIndex)
76   Записывает в OutPath значение FullName.Mid(FirstDotIndex+1)
78 Иначе
80   Вызывает OutClassName.Reset()
81   Записывает в OutPath значение FullName
```

<a id="sym-159702"></a>

## FShaderAuditSession::BuildIndex

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 86 · function

```
void FShaderAuditSession::BuildIndex()
```

AST · строки 86–167

```
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderAuditSession::BuildIndex)
91 Вызывает UniqueMaterials.Reset()
92 Вызывает UniqueShaders.Reset()
93 Вызывает ShaderHashToIndex.Reset()
94 Вызывает EntryMaterialIndex.Reset()
96 Объявляет — const int32 Num = StableShaderKeyAndValueArray.Num();
97 Вызывает EntryMaterialIndex.SetNum(Num)
99 Объявляет — FScopedProgressTask Progress(20.f + 1.f, NSLOCTEXT("ShaderAudit", "BuildIndex", "Building index..."));
104 Объявляет — TMap<FCompactFullName, int32> MatPathToIdx;
105 Объявляет — TMap<FShaderHash, TSet<int32>> TempShaderMats;
107 Объявляет — const int32 ChunkSize = FMath::Max(1, Num / 20);
108 Объявляет — int32 NextChunk = ChunkSize;
110 Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
112   Если (Idx >= NextChunk)
114     Вызывает Progress.EnterProgressFrame(1.f, FText::Format(NSLOCTEXT("ShaderAudit", "BuildIndexProgress", "Indexing entries ({0}%)..."), FText::AsNumber((Idx * 100) / Num)))
117     Обновляет NextChunk операцией += с ChunkSize
120   Объявляет — const FStableShaderKeyAndValue& Key = StableShaderKeyAndValueArray[Idx];
123   Объявляет — int32* ExistingMatIdx = MatPathToIdx.Find(Key.ClassNameAndObjectPath);
124   Объявляет — int32 MatIdx;
125   Если (ExistingMatIdx)
127     Записывает в MatIdx значение *ExistingMatIdx
129   Иначе
131     Записывает в MatIdx значение UniqueMaterials.Num()
132     Вызывает MatPathToIdx.Add(Key.ClassNameAndObjectPath, MatIdx)
133     Объявляет — FUniqueMaterial& Mat = UniqueMaterials.AddDefaulted_GetRef();
134     Вызывает FShaderAuditSession::InitFromFullName(Key.ClassNameAndObjectPath.ToString(), Mat.Path, Mat.ClassName)
137   Вызывает UniqueMaterials[MatIdx].ShaderIndices.Add(Idx)
138   Записывает в EntryMaterialIndex[Idx] значение MatIdx
141   Объявляет — int32& ShaderID = ShaderHashToIndex.FindOrAdd(Key.OutputHash, INDEX_NONE);
142   Если (ShaderID == INDEX_NONE)
144     Записывает в ShaderID значение UniqueShaders.Num()
145     Объявляет — FUniqueShader& S = UniqueShaders.AddDefaulted_GetRef();
146     Записывает в S.FirstEntryIdx значение Idx
149   Вызывает TempShaderMats.FindOrAdd(Key.OutputHash).Add(MatIdx)
153 Вызывает Progress.EnterProgressFrame(1.f, NSLOCTEXT("ShaderAudit", "BuildIndexFinalize", "Finalizing shader indices..."))
156 Перебор — for (auto& Pair : TempShaderMats)
158   Объявляет — const int32* ShaderID = ShaderHashToIndex.Find(Pair.Key);
159   Если (ShaderID)
161     Записывает в UniqueShaders[*ShaderID].MaterialIndices значение Pair.Value.Array()
165 Вызывает UE_LOGF(LogShaderAuditSession, Display, "BuildIndex: %d entries -> %d materials, %d unique shaders", Num, UniqueMaterials.Num(), UniqueShaders.Num())
```

<a id="sym-159703"></a>

## FShaderAuditSession::HasBytecodeDatabase

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 173 · function

```
bool FShaderAuditSession::HasBytecodeDatabase() const
```

Возвращает результат BytecodeDatabase.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает BytecodeDatabase.IsValid()
```

<a id="sym-159704"></a>

## FShaderAuditSession::GetBytecodeArchiveCount

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 178 · function

```
int32 FShaderAuditSession::GetBytecodeArchiveCount() const
```

AST · строки 178–181

```
180 Возвращает BytecodeDatabase.IsValid() ? BytecodeDatabase->NumArchives() : 0
```

<a id="sym-159705"></a>

## FShaderAuditSession::GetBytecodeArchiveDirectory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 183 · function

```
FString FShaderAuditSession::GetBytecodeArchiveDirectory() const
```

AST · строки 183–190

```
185 Если (BytecodeDatabase.IsValid() && BytecodeDatabase->GetArchives().Num() > 0)
187   Возвращает FPaths::GetPath(BytecodeDatabase->GetArchives()[0].FilePath)
189 Возвращает FString()
```

<a id="sym-159706"></a>

## FShaderAuditSession::GetShaderBytecodeInfo

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 192 · function

```
bool FShaderAuditSession::GetShaderBytecodeInfo(const FShaderHash & Hash,uint8 & OutFrequency,uint32 & OutCompressedSize,uint32 & OutUncompressedSize) const
```

AST · строки 192–209

```
194 Если (!BytecodeDatabase.IsValid())
196   Возвращает false
199 Объявляет — const FShaderBytecodeInfo* Info = BytecodeDatabase->Find(Hash);
200 Если (!Info)
202   Возвращает false
205 Записывает в OutFrequency значение Info->Frequency
206 Записывает в OutCompressedSize значение Info->CompressedSize
207 Записывает в OutUncompressedSize значение Info->UncompressedSize
208 Возвращает true
```

<a id="sym-159707"></a>

## FShaderAuditSession::ReadAllCompressedShaderBlobs

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSession.cpp, строка 211 · function

```
int32 FShaderAuditSession::ReadAllCompressedShaderBlobs(TMap<FShaderHash,TArray<uint8>> & OutBlobs,std::atomic<int32> * OutArchivesDone) const
```

AST · строки 211–219

```
213 Если (!BytecodeDatabase.IsValid())
215   Возвращает 0
218 Возвращает BytecodeDatabase->ReadAllCompressedBlobs(OutBlobs, OutArchivesDone)
```

<a id="sym-159708"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogShaderAuditSessionCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-159709"></a>

## ParseSessionName

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 31 · prototype

```
FString ParseSessionName(const FString & SHKPath)
```

[Разбор связанной реализации](symbols-0160.md#sym-159729)

<a id="sym-159710"></a>

## IsNetworkPath

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 37 · function

```
bool IsNetworkPath(const FString & Path)
```

AST · строки 37–54

```
39 Ветка препроцессора — #if PLATFORM_WINDOWS
41   Если (Path.StartsWith(TEXT("\\\\")))
43     Возвращает true
47   Если (Path.Len() >= 2 && FChar::IsAlpha(Path[0]) && Path[1] == TEXT(':'))
49     Объявляет — TCHAR RootPath[4] = { Path[0], TEXT(':'), TEXT('\\'), TEXT('\0') };
50     Возвращает ::GetDriveTypeW(RootPath) == DRIVE_REMOTE
53 Возвращает false
```

<a id="sym-159711"></a>

## GatherFilesWithSizes

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 56 · function

```
void GatherFilesWithSizes(const FString & Dir,const TCHAR * Extension,const FString & SessionTag,TArray<FString> & OutFiles,int64 & OutTotalBytes,TMap<FString,FFileStatData> & OutFileStats)
```

AST · строки 56–92

```
64 Вызывает IFileManager::Get().IterateDirectoryStat(*Dir, [&](const TCHAR* Filename, const FFileStatData& StatData) -> bool { if (StatData.bIsDirectory) { return true; // skip subdirectories } FString Name = FPaths::GetCleanFilename(Filename); if (!Name.EndsWith(Extension, ESearchCase::IgnoreCase)) { return true; } if (!SessionTag.IsEmpty() && !Name.Contains(SessionTag, ESearchCase::IgnoreCase)) { return true; } if (StatData.FileSize > 0) { FString FullPath(Filename); OutFileStats.Add(FullPath, StatData); OutFiles.Add(MoveTemp(FullPath)); OutTotalBytes += StatData.FileSize; } return true; })
```

<a id="sym-159712"></a>

## GatherFilesWithSizes::__anon0b1e28de0102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 65 · function

```
bool GatherFilesWithSizes::__anon0b1e28de0102(const TCHAR* Filename, const FFileStatData& StatData)
```

Лямбда AST · строки 65–91

```
64 Захват лямбды — [&]
66 Если (StatData.bIsDirectory)
68   Возвращает true
71 Объявляет — FString Name = FPaths::GetCleanFilename(Filename);
72 Если (!Name.EndsWith(Extension, ESearchCase::IgnoreCase))
74   Возвращает true
77 Если (!SessionTag.IsEmpty() && !Name.Contains(SessionTag, ESearchCase::IgnoreCase))
79   Возвращает true
82 Если (StatData.FileSize > 0)
84   Объявляет — FString FullPath(Filename);
85   Вызывает OutFileStats.Add(FullPath, StatData)
86   Вызывает OutFiles.Add(MoveTemp(FullPath))
87   Обновляет OutTotalBytes операцией += с StatData.FileSize
90 Возвращает true
```

<a id="sym-159713"></a>

## FSessionFileInventory::FindSHKSiblings

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 93 · function

```
TArray<FString> FSessionFileInventory::FindSHKSiblings(const FString & SHKPath,bool bShowProgress)
```

AST · строки 93–129

```
95 Объявляет — const FString Dir = FPaths::GetPath(SHKPath);
96 Объявляет — const FString SessionName = ParseSessionName(SHKPath);
98 Если (SessionName.IsEmpty())
101   Возвращает { SHKPath }
104 Объявляет — FScopedProgressTask Progress(1.f, FText::Format(NSLOCTEXT("ShaderAudit", "FindingSiblings", "Discovering SHK siblings in:\n{0}"), FText::FromString(Dir)), !bShowProgress);
109 Объявляет — const FString Suffix = TEXT("-") + SessionName + TEXT(".shk");
111 Объявляет — TArray<FString> Result;
112 Объявляет — TArray<FString> AllSHK;
113 Вызывает IFileManager::Get().FindFiles(AllSHK, *Dir, TEXT(".shk"))
114 Перебор — for (const FString& F : AllSHK)
116   Если (F.EndsWith(Suffix, ESearchCase::IgnoreCase))
118     Вызывает Result.Add(FPaths::Combine(Dir, F))
123 Если (Result.Num() == 0)
125   Вызывает Result.Add(SHKPath)
128 Возвращает Result
```

<a id="sym-159714"></a>

## FSessionFileInventory::Gather

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 131 · function

```
FSessionFileInventory FSessionFileInventory::Gather(const TArrayView<const FString> & FilesToLoad,bool bShowProgress,const TMap<FString,FFileStatData> * PrecomputedStats)
```

AST · строки 131–259

```
136 Вызывает check(FilesToLoad.Num() > 0)
138 Объявляет — const FString& PrimaryPath = FilesToLoad[0];
140 Объявляет — const FString InputFilename = FPaths::GetCleanFilename(PrimaryPath);
142 Объявляет — FNasSHKEntry ManifestEntry;
144 Объявляет — FScopedProgressTask Progress(3.f, FText::Format(NSLOCTEXT("ShaderAudit", "GatherInventory", "Discovering session files in:\n{0}"), FText::FromString(FPaths::GetPath(PrimaryPath))), !bShowProgress);
149 Объявляет — FSessionFileInventory Inv;
151 Записывает в Inv.SessionName значение ParseSessionName(PrimaryPath)
154 Вызывает Progress.EnterProgressFrame(1.f, NSLOCTEXT("ShaderAudit", "GatherSHK", "Scanning SHK files..."))
159 Объявляет — const bool bIsManifestPath = !InputFilename.StartsWith(TEXT("ShaderStableInfo-")) && FNasSHKEntry::Parse(InputFilename, ManifestEntry);
163 Объявляет — FString BuildMetadataDir;
164 Если (bIsManifestPath)
166   Записывает в Inv.SessionName значение ManifestEntry.FormatName
167   Записывает в Inv.CacheSubDir значение FNasSHKScanner::GetRelativeCacheSubDir(ManifestEntry)
168   Объявляет — const FString BuildRoot = FNasSHKScanner::GetBuildRootFromConfig();
169   Записывает в BuildMetadataDir значение BuildRoot.IsEmpty() ? FString() : FPaths::Combine(BuildRoot, Inv.CacheSubDir)
171 Иначе
173   Записывает в Inv.SessionName значение ParseSessionName(PrimaryPath)
176   Объявляет — FString Dir = FPaths::GetPath(PrimaryPath);
177   Вызывает FPaths::NormalizeDirectoryName(Dir)
178   Если (FPaths::GetCleanFilename(Dir) == TEXT("PipelineCaches"))
180     Объявляет — const FString MetadataDir = FPaths::GetPath(Dir);
181     Если (FPaths::GetCleanFilename(MetadataDir) == TEXT("Metadata"))
183       Записывает в BuildMetadataDir значение MetadataDir
184       Объявляет — const FString TargetTypeDir = FPaths::GetPath(MetadataDir);
185       Объявляет — const FString TargetTypeName = FPaths::GetCleanFilename(TargetTypeDir);
186       Объявляет — const FString BuildDirName = FPaths::GetCleanFilename(FPaths::GetPath(TargetTypeDir));
187       Если (BuildDirName.Contains(TEXT("-CL-")) && !TargetTypeName.IsEmpty())
189         Записывает в Inv.CacheSubDir значение FPaths::Combine(BuildDirName, TargetTypeName, TEXT("Metadata"))
197 Перебор — for (const FString& FilePath : FilesToLoad)
199   Объявляет — FString FullPath = FilePath;
202   Объявляет — FFileStatData Stat;
203   Если (PrecomputedStats)
205     Если (const FFileStatData* Found = PrecomputedStats->Find(FullPath))
207       Записывает в Stat значение *Found
210   Если (Stat.FileSize < 0)
212     Записывает в Stat значение IFileManager::Get().GetStatData(*FullPath)
214   Если (Stat.FileSize > 0)
217     Если (bIsManifestPath)
219       Объявляет — FNasSHKEntry SibEntry;
220       Если (FNasSHKEntry::Parse(FPaths::GetCleanFilename(FilePath), SibEntry))
222         Вызывает Inv.DestFilenames.Add(FullPath, FString::Printf(TEXT("ShaderStableInfo-%s-%s.shk"), *SibEntry.LibraryName, *SibEntry.FormatName))
228     Вызывает Inv.FileStats.Add(FullPath, Stat)
229     Вызывает Inv.SHKFiles.Add(MoveTemp(FullPath))
230     Обновляет Inv.SHKTotalBytes операцией += с Stat.FileSize
234 Вызывает Progress.EnterProgressFrame(1.f, NSLOCTEXT("ShaderAudit", "GatherBytecode", "Scanning shader bytecode..."))
240 Если (!BuildMetadataDir.IsEmpty())
242   Записывает в Inv.BytecodeTotalBytes значение 0
243   Объявляет — FString ShaderLibDir = BuildMetadataDir / TEXT("ShaderLibrarySource");
244   Если (IFileManager::Get().DirectoryExists(*ShaderLibDir))
246     Объявляет — const FString SessionTag = !Inv.SessionName.IsEmpty() ? (TEXT("-") + Inv.SessionName) : FString();
250     Вызывает GatherFilesWithSizes(ShaderLibDir, TEXT(".ushaderbytecode"), SessionTag, Inv.BytecodeFiles, Inv.BytecodeTotalBytes, Inv.FileStats)
252   Иначе
254     Вызывает Progress.EnterProgressFrame(1.f)
258 Возвращает Inv
```

<a id="sym-159715"></a>

## CacheSessionFiles

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 261 · function

```
FSessionFileInventory CacheSessionFiles(const FSessionFileInventory & Inventory,const FString & DestDir,const FSessionCacheOptions & Options)
```

AST · строки 261–485

```
266 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CacheSessionFiles)
268 Вызывает check(!DestDir.IsEmpty())
270 Объявляет — FSessionFileInventory Result;
271 Записывает в Result.SessionName значение Inventory.SessionName
274 Операция — struct FFileCopyEntry { FString SrcPath; FString DstPath; int64 FileSize; }
280 Объявляет — TArray<FFileCopyEntry> FilesToCopy;
282 Объявляет — auto QueueFiles = [&](const TArray<FString>& SrcFiles, const FString& DestSubDir) { TArray<FString> LocalPaths; for (const FString& Src : SrcFiles) { const FString* RemappedName = Inventory.DestFilenames.Find(Src); FString Dst = FPaths::Combine(DestSubDir, RemappedName ? *RemappedName : FPaths::GetCleanFilename(Src)); const FFileStatData* FoundStat = Inventory.FileStats.Find(Src); const int64 SrcSize = FoundStat ? FoundStat->FileSize : 0; // Skip if already cached with matching size (local stat only) int64 DstSize = IFileManager::Get().FileSize(*Dst); if (DstSize == SrcSize && SrcSize > 0) { UE_LOGF(LogShaderAuditSessionCache, Display, "Cache hit (size match): %ls", *FPaths::GetCleanFilename(Src)); } else if (SrcSize > 0) { FilesToCopy.Add({ Src, Dst, SrcSize }); } LocalPaths.Add(MoveTemp(Dst)); } return LocalPaths; };
308 Объявляет — const FString LocalSHKDir = FPaths::Combine(DestDir, TEXT("PipelineCaches"));
309 Если (Options.bIncludeSHK)
311   Записывает в Result.SHKFiles значение QueueFiles(Inventory.SHKFiles, LocalSHKDir)
312   Записывает в Result.SHKTotalBytes значение Inventory.SHKTotalBytes
315 Объявляет — const FString LocalShaderLibDir = FPaths::Combine(DestDir, TEXT("ShaderLibrarySource"));
317 Если (Options.bIncludeBytecode)
319   Записывает в Result.BytecodeFiles значение QueueFiles(Inventory.BytecodeFiles, LocalShaderLibDir)
320   Записывает в Result.BytecodeTotalBytes значение Inventory.BytecodeTotalBytes
324 Если (FilesToCopy.IsEmpty())
326   Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "All files already cached.")
327   Возвращает Result
331 Объявляет — int64 TotalBytesToCopy = 0;
332 Перебор — for (const FFileCopyEntry& Entry : FilesToCopy)
334   Обновляет TotalBytesToCopy операцией += с Entry.FileSize
337 Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "Caching %d file(s), %.1f MB total", FilesToCopy.Num(), static_cast<double>(TotalBytesToCopy) / (1024.0 * 1024.0))
341 Если (Options.bIncludeSHK)
343   Если (!IFileManager::Get().MakeDirectory(*LocalSHKDir, true))
345     Вызывает UE_LOGF(LogShaderAuditSessionCache, Error, "Failed to create directory: %ls", *LocalSHKDir)
346     Возвращает Result
349 Если (Options.bIncludeBytecode)
351   Если (!IFileManager::Get().MakeDirectory(*LocalShaderLibDir, true))
353     Вызывает UE_LOGF(LogShaderAuditSessionCache, Error, "Failed to create directory: %ls", *LocalShaderLibDir)
354     Возвращает Result
359 Объявляет — std::atomic<int64> BytesCopied{0};
360 Объявляет — std::atomic<int32> FilesDone{0};
361 Объявляет — std::atomic<bool> bCopyDone{false};
362 Объявляет — std::atomic<bool> bCancelled{false};
365 Объявляет — const int32 NumFiles = FilesToCopy.Num();
366 Объявляет — TFuture<void> CopyTask = Async(EAsyncExecution::Thread, [&FilesToCopy, &BytesCopied, &FilesDone, &bCopyDone, &bCancelled]() { ParallelFor(FilesToCopy.Num(), [&](int32 Idx) { if (bCancelled.load(std::memory_order_relaxed)) { return; } const FFileCopyEntry& Entry = FilesToCopy[Idx]; struct FAtomicCopyProgress : FCopyProgress { std::atomic<int64>& BytesCopied; std::atomic<bool>& bCancelled; int64 FileSize; float LastFraction = 0.f; FAtomicCopyProgress(std::atomic<int64>& InBytesCopied, int64 InFileSize, std::atomic<bool>& InCancelled) : BytesCopied(InBytesCopied), bCancelled(InCancelled), FileSize(InFileSize) {} virtual bool Poll(float Fraction) override { if (bCancelled.load(std::memory_order_relaxed)) { return false; // Abort this file copy } float Delta = Fraction - LastFraction; LastFraction = Fraction; if (Delta > 0.f) { BytesCopied.fetch_add(static_cast<int64>(Delta * FileSize), std::memory_order_relaxed); } return true; } }; FAtomicCopyProgress Progress(BytesCopied, Entry.FileSize, bCancelled); uint32 CopyResult = IFileManager::Get().Copy( *Entry.DstPath, *Entry.SrcPath, true, // Replace true, // EvenIfReadOnly false, // Attributes &Progress); if (CopyResult != COPY_OK) { UE_LOGF(LogShaderAuditSessionCache, Error, "Failed to copy: %ls", *Entry.SrcPath); } FilesDone.fetch_add(1, std::memory_order_relaxed); }); bCopyDone.store(true, std::memory_order_release); });
424 Объявляет — FScopedProgressTask ProgressTask(100.f, FText::Format( NSLOCTEXT("ShaderAudit", "CachingFiles", "Caching {0} file(s) from network..."), FText::AsNumber(NumFiles)));
429 Объявляет — float LastPct = 0.f;
430 Цикл с условием — while (!bCopyDone.load(std::memory_order_acquire))
432   Вызывает FPlatformProcess::Sleep(0.5f)
434   Если (ProgressTask.ShouldCancel())
436     Вызывает bCancelled.store(true, std::memory_order_release)
439   Объявляет — int64 Copied = BytesCopied.load(std::memory_order_relaxed);
440   Объявляет — float Pct = (TotalBytesToCopy > 0) ? static_cast<float>(static_cast<double>(Copied) / static_cast<double>(TotalBytesToCopy) * 100.0) : 0.f;
443   Записывает в Pct значение FMath::Min(Pct, 99.f)
445   Объявляет — float Delta = Pct - LastPct;
446   Если (Delta > 0.f)
448     Объявляет — int32 Done = FilesDone.load(std::memory_order_relaxed);
449     Вызывает ProgressTask.EnterProgressFrame(Delta, FText::Format( NSLOCTEXT("ShaderAudit", "CacheProgress", "Copied {0}/{1} files ({2} MB / {3} MB)"), FText::AsNumber(Done), FText::AsNumber(NumFiles), FText::AsNumber(static_cast<int64>(Copied / (1024 * 1024))), FText::AsNumber(static_cast<int64>(TotalBytesToCopy / (1024 * 1024)))))
456     Записывает в LastPct значение Pct
461 Если (LastPct < 100.f)
463   Вызывает ProgressTask.EnterProgressFrame(100.f - LastPct, NSLOCTEXT("ShaderAudit", "CacheDone", "Caching complete."))
470 Вызывает CopyTask.Wait()
472 Если (bCancelled.load(std::memory_order_relaxed))
475   Перебор — for (const FFileCopyEntry& Entry : FilesToCopy)
477     Вызывает IFileManager::Get().Delete(*Entry.DstPath, false, false, true)
479   Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "Caching cancelled by user, cleaned up partial files.")
480   Возвращает FSessionFileInventory()
483 Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "Cached %d file(s) to %ls", NumFiles, *DestDir)
484 Возвращает Result
```

<a id="sym-159716"></a>

## CacheSessionFiles::__anon0b1e28de0202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 283 · function

```
CacheSessionFiles::__anon0b1e28de0202(const TArray<FString>& SrcFiles, const FString& DestSubDir)
```

Лямбда AST · строки 283–306

```
282 Захват лямбды — [&]
284 Объявляет — TArray<FString> LocalPaths;
285 Перебор — for (const FString& Src : SrcFiles)
287   Объявляет — const FString* RemappedName = Inventory.DestFilenames.Find(Src);
288   Объявляет — FString Dst = FPaths::Combine(DestSubDir, RemappedName ? *RemappedName : FPaths::GetCleanFilename(Src));
289   Объявляет — const FFileStatData* FoundStat = Inventory.FileStats.Find(Src);
290   Объявляет — const int64 SrcSize = FoundStat ? FoundStat->FileSize : 0;
293   Объявляет — int64 DstSize = IFileManager::Get().FileSize(*Dst);
294   Если (DstSize == SrcSize && SrcSize > 0)
296     Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "Cache hit (size match): %ls", *FPaths::GetCleanFilename(Src))
298   Иначе
298     Если (SrcSize > 0)
300       Вызывает FilesToCopy.Add({ Src, Dst, SrcSize })
303   Вызывает LocalPaths.Add(MoveTemp(Dst))
305 Возвращает LocalPaths
```

<a id="sym-159717"></a>

## CacheSessionFiles::__anon0b1e28de0302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 367 · function

```
CacheSessionFiles::__anon0b1e28de0302()
```

Лямбда AST · строки 367–420

```
366 Захват лямбды — [&FilesToCopy, &BytesCopied, &FilesDone, &bCopyDone, &bCancelled]
368 Вызывает ParallelFor(FilesToCopy.Num(), [&](int32 Idx) { if (bCancelled.load(std::memory_order_relaxed)) { return; } const FFileCopyEntry& Entry = FilesToCopy[Idx]; struct FAtomicCopyProgress : FCopyProgress { std::atomic<int64>& BytesCopied; std::atomic<bool>& bCancelled; int64 FileSize; float LastFraction = 0.f; FAtomicCopyProgress(std::atomic<int64>& InBytesCopied, int64 InFileSize, std::atomic<bool>& InCancelled) : BytesCopied(InBytesCopied), bCancelled(InCancelled), FileSize(InFileSize) {} virtual bool Poll(float Fraction) override { if (bCancelled.load(std::memory_order_relaxed)) { return false; // Abort this file copy } float Delta = Fraction - LastFraction; LastFraction = Fraction; if (Delta > 0.f) { BytesCopied.fetch_add(static_cast<int64>(Delta * FileSize), std::memory_order_relaxed); } return true; } }; FAtomicCopyProgress Progress(BytesCopied, Entry.FileSize, bCancelled); uint32 CopyResult = IFileManager::Get().Copy( *Entry.DstPath, *Entry.SrcPath, true, // Replace true, // EvenIfReadOnly false, // Attributes &Progress); if (CopyResult != COPY_OK) { UE_LOGF(LogShaderAuditSessionCache, Error, "Failed to copy: %ls", *Entry.SrcPath); } FilesDone.fetch_add(1, std::memory_order_relaxed); })
419 Вызывает bCopyDone.store(true, std::memory_order_release)
```

<a id="sym-159718"></a>

## CacheSessionFiles::__anon0b1e28de0302::__anon0b1e28de0402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 369 · function

```
CacheSessionFiles::__anon0b1e28de0302::__anon0b1e28de0402(int32 Idx)
```

Лямбда AST · строки 369–417

```
368 Захват лямбды — [&]
370 Если (bCancelled.load(std::memory_order_relaxed))
372   Завершает вызов без значения
375 Объявляет — const FFileCopyEntry& Entry = FilesToCopy[Idx];
377 Операция — struct FAtomicCopyProgress : FCopyProgress { std::atomic<int64>& BytesCopied; std::atomic<bool>& bCancelled; int64 FileSize; float LastFraction = 0.f; FAtomicCopyProgress(std::atomic<int64>& InBytesCopied, int64 InFileSize, std::atomic<bool>& InCancelled) : BytesCopied(InBytesCopied), bCancelled(InCancelled), FileSize(InFileSize) {} virtual bool Poll(float Fraction) override { if (bCancelled.load(std::memory_order_relaxed)) { return false; // Abort this file copy } float Delta = Fraction - LastFraction; LastFraction = Fraction; if (Delta > 0.f) { BytesCopied.fetch_add(static_cast<int64>(Delta * FileSize), std::memory_order_relaxed); } return true; } }
403 Объявляет — FAtomicCopyProgress Progress(BytesCopied, Entry.FileSize, bCancelled);
404 Объявляет — uint32 CopyResult = IFileManager::Get().Copy( *Entry.DstPath, *Entry.SrcPath, true, // Replace true, // EvenIfReadOnly false, // Attributes &Progress);
411 Если (CopyResult != COPY_OK)
413   Вызывает UE_LOGF(LogShaderAuditSessionCache, Error, "Failed to copy: %ls", *Entry.SrcPath)
416 Вызывает FilesDone.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-159719"></a>

## CacheSessionFiles::__anon0b1e28de0302::__anon0b1e28de0402::FAtomicCopyProgress::FAtomicCopyProgress

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 384 · function

```
CacheSessionFiles::__anon0b1e28de0302::__anon0b1e28de0402::FAtomicCopyProgress::FAtomicCopyProgress(std::atomic<int64> & InBytesCopied,int64 InFileSize,std::atomic<bool> & InCancelled)
```

AST · строки 384–385

```
385 Инициализирует — : BytesCopied(InBytesCopied), bCancelled(InCancelled), FileSize(InFileSize)
385 Пустое тело функции.
```

<a id="sym-159720"></a>

## CacheSessionFiles::__anon0b1e28de0302::__anon0b1e28de0402::FAtomicCopyProgress::Poll

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 387 · function

```
bool CacheSessionFiles::__anon0b1e28de0302::__anon0b1e28de0402::FAtomicCopyProgress::Poll(float Fraction)
```

AST · строки 387–400

```
389 Если (bCancelled.load(std::memory_order_relaxed))
391   Возвращает false
393 Объявляет — float Delta = Fraction - LastFraction;
394 Записывает в LastFraction значение Fraction
395 Если (Delta > 0.f)
397   Вызывает BytesCopied.fetch_add(static_cast<int64>(Delta * FileSize), std::memory_order_relaxed)
399 Возвращает true
```

<a id="sym-159721"></a>

## ShowCacheSessionDialog

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 493 · function

```
bool ShowCacheSessionDialog(const FSessionFileInventory & Inventory,FSessionCacheOptions & OutOptions,FString & OutCacheDir)
```

AST · строки 493–716

```
498 Записывает в OutOptions.bIncludeSHK значение Inventory.SHKFiles.Num() > 0
499 Если (!OutOptions.bIncludeSHK)
501   Возвращает false
504 Записывает в OutOptions.bIncludeBytecode значение Inventory.BytecodeFiles.Num() > 0
506 Объявляет — const FString CacheRoot = FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("ShaderAuditCache"));
509 Записывает в OutCacheDir значение !Inventory.CacheSubDir.IsEmpty() ? FPaths::Combine(CacheRoot, Inventory.CacheSubDir) : CacheRoot
513 Если (!FSlateApplication::IsInitialized())
515   Возвращает false
518 Объявляет — bool bResult = false;
520 Объявляет — TSharedPtr<SWindow> DialogWindow;
521 Объявляет — TSharedPtr<SEditableTextBox> CacheDirBox;
522 Объявляет — TSharedPtr<SCheckBox> CheckSHK;
523 Объявляет — TSharedPtr<SCheckBox> CheckBytecode;
525 Объявляет — auto MakeRow = [](const FText& Label, int64 Bytes, int32 FileCount, TSharedPtr<SCheckBox>& OutCheckBox, bool bEnabled, bool bChecked) -> TSharedRef<SHorizontalBox> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(OutCheckBox, SCheckBox) .IsEnabled(bEnabled) .IsChecked(bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("CacheRowFmt", "{0} ({1} file(s), {2})"), Label, FText::AsNumber(FileCount), FText::FromString(UE::ShaderAudit::Utils::FormatBytes(Bytes)))) .IsEnabled(bEnabled) ]; };
552 Записывает в DialogWindow значение SNew(SWindow) .Title(LOCTEXT("CacheDialogTitle", "Cache Session Files")) .ClientSize(FVector2D(500, 300)) .IsTopmostWindow(true) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::FixedSize) [ SNew(SVerticalBox) // Source info + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 12.f, 12.f, 4.f) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("CacheSource", "Session: {0} (network drive detected)"), FText::FromString(Inventory.SessionName))) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 8.f, 12.f, 4.f) [ SNew(SSeparator) ] // File category checkboxes + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 4.f, 12.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("CacheFilesLabel", "Files to cache:")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(20.f, 4.f, 12.f, 2.f) [ MakeRow( LOCTEXT("CacheSHK", "SHK files"), Inventory.SHKTotalBytes, Inventory.SHKFiles.Num(), CheckSHK, false, true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(20.f, 2.f, 12.f, 2.f) [ MakeRow( LOCTEXT("CacheBytecode", "Shader bytecode (.ushaderbytecode)"), Inventory.BytecodeTotalBytes, Inventory.BytecodeFiles.Num(), CheckBytecode, Inventory.BytecodeFiles.Num() > 0, Inventory.BytecodeFiles.Num() > 0) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 8.f, 12.f, 4.f) [ SNew(SSeparator) ] // Cache directory + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 4.f, 12.f, 2.f) [ SNew(STextBlock) .Text(LOCTEXT("CacheDirLabel", "Cache to:")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 2.f, 12.f, 8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(CacheDirBox, SEditableTextBox) .Text(FText::FromString(OutCacheDir)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("BrowseBtn", "...")) .OnClicked_Lambda([&CacheDirBox, &DialogWindow]() { IDesktopPlatform* Platform = FDesktopPlatformModule::Get(); if (Platform) { FString SelectedDir; if (Platform->OpenDirectoryDialog( DialogWindow.IsValid() ? DialogWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr, TEXT("Select cache directory"), CacheDirBox->GetText().ToString(), SelectedDir)) { CacheDirBox->SetText(FText::FromString(SelectedDir)); } } return FReply::Handled(); }) ] ] // Buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(12.f, 4.f, 12.f, 12.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("CacheBtn", "Cache")) .OnClicked_Lambda([&bResult, &OutOptions, &OutCacheDir, &DialogWindow, &CheckSHK, &CheckBytecode, &CacheDirBox]() { OutOptions.bIncludeSHK = true; OutOptions.bIncludeBytecode = CheckBytecode.IsValid() && CheckBytecode->IsChecked(); OutCacheDir = CacheDirBox->GetText().ToString(); if (OutCacheDir.IsEmpty()) { return FReply::Handled(); } bResult = true; DialogWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CancelBtn", "Cancel")) .OnClicked_Lambda([&DialogWindow]() { DialogWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ]
712 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow.ToSharedRef(), FSlateApplication::Get().GetActiveTopLevelRegularWindow())
715 Возвращает bResult
```

<a id="sym-159722"></a>

## ShowCacheSessionDialog::__anon0b1e28de0502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 527 · function

```
TSharedRef<SHorizontalBox> ShowCacheSessionDialog::__anon0b1e28de0502(const FText& Label, int64 Bytes, int32 FileCount, TSharedPtr<SCheckBox>& OutCheckBox, bool bEnabled, bool bChecked)
```

Лямбда AST · строки 527–550

```
525 Захват лямбды — []
528 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(OutCheckBox, SCheckBox) .IsEnabled(bEnabled) .IsChecked(bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("CacheRowFmt", "{0} ({1} file(s), {2})"), Label, FText::AsNumber(FileCount), FText::FromString(UE::ShaderAudit::Utils::FormatBytes(Bytes)))) .IsEnabled(bEnabled) ]
```

<a id="sym-159723"></a>

## ShowCacheSessionDialog::__anon0b1e28de0602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 651 · function

```
ShowCacheSessionDialog::__anon0b1e28de0602()
```

Лямбда AST · строки 651–666

```
650 Захват лямбды — [&CacheDirBox, &DialogWindow]
652 Объявляет — IDesktopPlatform* Platform = FDesktopPlatformModule::Get();
653 Если (Platform)
655   Объявляет — FString SelectedDir;
656   Если (Platform->OpenDirectoryDialog( DialogWindow.IsValid() ? DialogWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr, TEXT("Select cache directory"), CacheDirBox->GetText().ToString(), SelectedDir))
662     Вызывает CacheDirBox->SetText(FText::FromString(SelectedDir))
665 Возвращает FReply::Handled()
```

<a id="sym-159724"></a>

## ShowCacheSessionDialog::__anon0b1e28de0702

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 685 · function

```
ShowCacheSessionDialog::__anon0b1e28de0702()
```

Лямбда AST · строки 685–696

```
683 Захват лямбды — [&bResult, &OutOptions, &OutCacheDir, &DialogWindow, &CheckSHK, &CheckBytecode, &CacheDirBox]
686 Записывает в OutOptions.bIncludeSHK значение true
687 Записывает в OutOptions.bIncludeBytecode значение CheckBytecode.IsValid() && CheckBytecode->IsChecked()
688 Записывает в OutCacheDir значение CacheDirBox->GetText().ToString()
689 Если (OutCacheDir.IsEmpty())
691   Возвращает FReply::Handled()
693 Записывает в bResult значение true
694 Вызывает DialogWindow->RequestDestroyWindow()
695 Возвращает FReply::Handled()
```

<a id="sym-159725"></a>

## ShowCacheSessionDialog::__anon0b1e28de0802

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 704 · function

```
ShowCacheSessionDialog::__anon0b1e28de0802()
```

Лямбда AST · строки 704–707

```
703 Захват лямбды — [&DialogWindow]
705 Вызывает DialogWindow->RequestDestroyWindow()
706 Возвращает FReply::Handled()
```

<a id="sym-159726"></a>

## ClearCachedSessionDir

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 722 · function

```
bool ClearCachedSessionDir(const FString & DirToDelete)
```

AST · строки 722–771

```
724 Если (DirToDelete.IsEmpty() || !IFileManager::Get().DirectoryExists(*DirToDelete))
726   Возвращает false
732 Объявляет — static const TArray<FString> AllowedExtensions = { TEXT(".shk"), TEXT(".ushaderbytecode") };
734 Объявляет — IFileManager& FM = IFileManager::Get();
735 Объявляет — int32 FilesDeleted = 0;
736 Объявляет — TArray<FString> Directories;
739 Вызывает FM.IterateDirectoryRecursively(*DirToDelete, [&](const TCHAR* Path, bool bIsDir) -> bool { if (bIsDir) { Directories.Add(Path); return true; } const FStringView PathView(Path); for (const FString& Ext : AllowedExtensions) { if (PathView.EndsWith(Ext, ESearchCase::IgnoreCase)) { FM.Delete(Path, false, false, true); ++FilesDeleted; break; } } return true; })
760 Вызывает Directories.Sort([](const FString& A, const FString& B) { return A.Len() > B.Len(); })
761 Перебор — for (const FString& Dir : Directories)
763   Вызывает FM.DeleteDirectory(*Dir, false, false)
766 Вызывает FM.DeleteDirectory(*DirToDelete, false, false)
768 Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "Cleared %d cached file(s) under: %ls", FilesDeleted, *DirToDelete)
770 Возвращает FilesDeleted > 0
```

<a id="sym-159727"></a>

## ClearCachedSessionDir::__anon0b1e28de0902

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 740 · function

```
bool ClearCachedSessionDir::__anon0b1e28de0902(const TCHAR* Path, bool bIsDir)
```

Лямбда AST · строки 740–757

```
739 Захват лямбды — [&]
741 Если (bIsDir)
743   Вызывает Directories.Add(Path)
744   Возвращает true
746 Объявляет — const FStringView PathView(Path);
747 Перебор — for (const FString& Ext : AllowedExtensions)
749   Если (PathView.EndsWith(Ext, ESearchCase::IgnoreCase))
751     Вызывает FM.Delete(Path, false, false, true)
752     Операция — ++FilesDeleted
753     Выходит из ближайшего цикла или switch — break;
756 Возвращает true
```

<a id="sym-159728"></a>

## ClearCachedSessionDir::__anon0b1e28de0a02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 760 · function

```
ClearCachedSessionDir::__anon0b1e28de0a02(const FString& A, const FString& B)
```

Лямбда AST · строки 760–760

```
760 Захват лямбды — []
760 Возвращает A.Len() > B.Len()
```

<a id="sym-159729"></a>

## ParseSessionName

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 780 · function

```
FString ParseSessionName(const FString & SHKPath)
```

AST · строки 780–804

```
782 Объявляет — FString Filename = FPaths::GetBaseFilename(SHKPath);
784 Объявляет — static const FString Prefix = TEXT("ShaderStableInfo-");
785 Если (!Filename.StartsWith(Prefix))
787   Возвращает FString()
791 Объявляет — FString Remainder = Filename.Mid(Prefix.Len());
796 Объявляет — int32 HyphenIdx = INDEX_NONE;
797 Вызывает Remainder.FindLastChar(TEXT('-'), HyphenIdx)
798 Если (HyphenIdx == INDEX_NONE)
800   Возвращает FString()
803 Возвращает Remainder.Mid(HyphenIdx + 1)
```

<a id="sym-159730"></a>

## FShaderAuditSession::LoadFromInventory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 810 · function

```
TArray<TSharedPtr<FShaderAuditSession>> FShaderAuditSession::LoadFromInventory(const FSessionFileInventory & Inventory)
```

AST · строки 810–985

```
813 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderAuditSession::LoadFromInventory)
815 Если (Inventory.SHKFiles.Num() == 0)
817   Возвращает {}
821 Объявляет — TArray<FString> SHKPaths = Inventory.SHKFiles;
822 Объявляет — TArray<FString> BytecodePaths = Inventory.BytecodeFiles;
824 Если (IsNetworkPath(SHKPaths[0]))
826   Объявляет — FSessionCacheOptions CacheOptions;
827   Объявляет — FString CacheDir;
828   Если (ShowCacheSessionDialog(Inventory, CacheOptions, CacheDir))
830     Объявляет — FSessionFileInventory Cached = CacheSessionFiles(Inventory, CacheDir, CacheOptions);
831     Записывает в SHKPaths значение Cached.SHKFiles
832     Записывает в BytecodePaths значение Cached.BytecodeFiles
834   Иначе
836     Возвращает {}
840 Если (SHKPaths.Num() == 0)
842   Возвращает {}
846 Объявляет — TArray<TSharedPtr<FShaderAuditSession>> Results;
848 Объявляет — const FString& PrimaryPath = SHKPaths[0];
849 Объявляет — const FString SessionName = ParseSessionName(PrimaryPath);
851 Объявляет — FScopedProgressTask Progress(5.f, FText::Format(NSLOCTEXT("ShaderAudit", "LoadingProgress", "Loading session {0}..."), FText::FromString(SessionName)));
855 Объявляет — TSharedPtr<FShaderAuditSession> Session = MakeShared<FShaderAuditSession>();
856 Записывает в Session->Filename значение PrimaryPath
857 Записывает в Session->SessionName значение SessionName
863 Вызывает Progress.EnterProgressFrame(1.f, FText::Format(NSLOCTEXT("ShaderAudit", "LoadingParallel", "Loading session data for {0}..."), FText::FromString(SessionName)))
868 Объявляет — TFuture<TArray<TArray<FStableShaderKeyAndValue>>> SHKFuture = Async(EAsyncExecution::TaskGraph, [&SHKPaths]() { TArray<TArray<FStableShaderKeyAndValue>> LoadedChunks; LoadedChunks.SetNum(SHKPaths.Num()); ParallelFor(SHKPaths.Num(), [&](int32 ChunkIdx) { if (UE::PipelineCacheUtilities::LoadStableKeysFile(SHKPaths[ChunkIdx], LoadedChunks[ChunkIdx])) { UE_LOGF(LogShaderAuditSessionCache, Display, "  Loaded %ls (%d entries)", *FPaths::GetCleanFilename(SHKPaths[ChunkIdx]), LoadedChunks[ChunkIdx].Num()); } else { UE_LOGF(LogShaderAuditSessionCache, Error, "  Failed to load SHK: %ls", *SHKPaths[ChunkIdx]); } }); return LoadedChunks; });
891 Объявляет — TFuture<TSharedPtr<FShaderBytecodeDatabase>> ArchiveFuture = Async(EAsyncExecution::TaskGraph, [&BytecodePaths]() -> TSharedPtr<FShaderBytecodeDatabase> { if (BytecodePaths.Num() == 0) { return nullptr; } TSharedPtr<FShaderBytecodeDatabase> DB = MakeShared<FShaderBytecodeDatabase>(); for (const FString& ArchivePath : BytecodePaths) { DB->ImportShaderArchive(ArchivePath); } UE_LOGF(LogShaderAuditSessionCache, Display, "Imported %d shader archive(s)", BytecodePaths.Num()); return DB; });
915 Вызывает Progress.EnterProgressFrame(1.f, FText::Format(NSLOCTEXT("ShaderAudit", "BuildingIndex", "Building index for {0}..."), FText::FromString(SessionName)))
919 Объявляет — TArray<TArray<FStableShaderKeyAndValue>> LoadedChunks = SHKFuture.Get();
922 Объявляет — bool bAnyLoaded = false;
923 Перебор — for (const auto& Chunk : LoadedChunks)
925   Если (Chunk.Num() > 0)
925     Записывает в bAnyLoaded значение true
925     Выходит из ближайшего цикла или switch — break;
927 Если (!bAnyLoaded)
929   Вызывает Progress.EnterProgressFrame(3.f)
930   Вызывает ArchiveFuture.Get()
931   Возвращает Results
935 Объявляет — int32 TotalEntries = 0;
936 Перебор — for (const TArray<FStableShaderKeyAndValue>& Chunk : LoadedChunks)
938   Обновляет TotalEntries операцией += с Chunk.Num()
940 Вызывает Session->StableShaderKeyAndValueArray.Reserve(TotalEntries)
941 Перебор — for (TArray<FStableShaderKeyAndValue>& Chunk : LoadedChunks)
943   Вызывает Session->StableShaderKeyAndValueArray.Append(MoveTemp(Chunk))
945 Вызывает LoadedChunks.Empty()
947 Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "Session '%ls': %d total entries from %d file(s)", *SessionName, TotalEntries, SHKPaths.Num())
950 Вызывает Session->BuildIndex()
952 Вызывает Results.Add(Session)
958 Вызывает Progress.EnterProgressFrame(1.f, NSLOCTEXT("ShaderAudit", "AttachingArchives", "Attaching shader archives..."))
961 Объявляет — TSharedPtr<FShaderBytecodeDatabase> DB = ArchiveFuture.Get();
962 Если (DB.IsValid())
964   Записывает в Session->BytecodeDatabase значение DB
965   Цикл — for (int32 i = 0; i < Session->UniqueShaders.Num(); ++i)
967     Объявляет — const FShaderHash& Hash = Session->GetShaderEntry(i).OutputHash;
968     Если (const FShaderBytecodeInfo* Info = DB->Find(Hash))
970       Записывает в Session->UniqueShaders[i].CompressedSize значение Info->CompressedSize
971       Записывает в Session->UniqueShaders[i].UncompressedSize значение Info->UncompressedSize
972       Записывает в Session->UniqueShaders[i].ArchiveCount значение Info->ArchiveCount
978 Объявляет — TArray<IShaderAuditExtension*> Extensions = IModularFeatures::Get().GetModularFeatureImplementations<IShaderAuditExtension>(IShaderAuditExtension::FeatureName);
979 Перебор — for (IShaderAuditExtension* Extension : Extensions)
981   Вызывает Extension->OnSessionLoaded(Session)
984 Возвращает Results
```

<a id="sym-159731"></a>

## FShaderAuditSession::LoadFromInventory::__anon0b1e28de0b02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 870 · function

```
FShaderAuditSession::LoadFromInventory::__anon0b1e28de0b02()
```

Лямбда AST · строки 870–888

```
869 Захват лямбды — [&SHKPaths]
871 Объявляет — TArray<TArray<FStableShaderKeyAndValue>> LoadedChunks;
872 Вызывает LoadedChunks.SetNum(SHKPaths.Num())
874 Вызывает ParallelFor(SHKPaths.Num(), [&](int32 ChunkIdx) { if (UE::PipelineCacheUtilities::LoadStableKeysFile(SHKPaths[ChunkIdx], LoadedChunks[ChunkIdx])) { UE_LOGF(LogShaderAuditSessionCache, Display, "  Loaded %ls (%d entries)", *FPaths::GetCleanFilename(SHKPaths[ChunkIdx]), LoadedChunks[ChunkIdx].Num()); } else { UE_LOGF(LogShaderAuditSessionCache, Error, "  Failed to load SHK: %ls", *SHKPaths[ChunkIdx]); } })
887 Возвращает LoadedChunks
```

<a id="sym-159732"></a>

## FShaderAuditSession::LoadFromInventory::__anon0b1e28de0b02::__anon0b1e28de0c02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 875 · function

```
FShaderAuditSession::LoadFromInventory::__anon0b1e28de0b02::__anon0b1e28de0c02(int32 ChunkIdx)
```

Лямбда AST · строки 875–885

```
874 Захват лямбды — [&]
876 Если (UE::PipelineCacheUtilities::LoadStableKeysFile(SHKPaths[ChunkIdx], LoadedChunks[ChunkIdx]))
878   Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "  Loaded %ls (%d entries)", *FPaths::GetCleanFilename(SHKPaths[ChunkIdx]), LoadedChunks[ChunkIdx].Num())
881 Иначе
883   Вызывает UE_LOGF(LogShaderAuditSessionCache, Error, "  Failed to load SHK: %ls", *SHKPaths[ChunkIdx])
```

<a id="sym-159733"></a>

## FShaderAuditSession::LoadFromInventory::__anon0b1e28de0d02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditSessionCache.cpp, строка 893 · function

```
TSharedPtr<FShaderBytecodeDatabase> FShaderAuditSession::LoadFromInventory::__anon0b1e28de0d02()
```

Лямбда AST · строки 893–909

```
892 Захват лямбды — [&BytecodePaths]
894 Если (BytecodePaths.Num() == 0)
896   Возвращает nullptr
899 Объявляет — TSharedPtr<FShaderBytecodeDatabase> DB = MakeShared<FShaderBytecodeDatabase>();
900 Перебор — for (const FString& ArchivePath : BytecodePaths)
902   Вызывает DB->ImportShaderArchive(ArchivePath)
905 Вызывает UE_LOGF(LogShaderAuditSessionCache, Display, "Imported %d shader archive(s)", BytecodePaths.Num())
908 Возвращает DB
```

<a id="sym-159734"></a>

## UE::ShaderAudit::GetOrCreateFolder

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 15 · function

```
TSharedPtr<FShaderFolderNode> UE::ShaderAudit::GetOrCreateFolder(const FString & FolderPath,const TSharedRef<FShaderFolderNode> & SubtreeRoot,const FString & Prefix,TMap<FString,TSharedPtr<FShaderFolderNode>> & OutNodeMap)
```

AST · строки 15–56

```
17 Если (FolderPath.IsEmpty() || FolderPath == TEXT("/"))
19   Возвращает SubtreeRoot
22 Объявляет — FString MapKey = Prefix + FolderPath;
23 Если (TSharedPtr<FShaderFolderNode>* Existing = OutNodeMap.Find(MapKey))
25   Возвращает *Existing
28 Объявляет — TArray<FString> Parts;
29 Вызывает FolderPath.ParseIntoArray(Parts, TEXT("/"), true)
31 Объявляет — TSharedPtr<FShaderFolderNode> CurrentParent = SubtreeRoot;
32 Объявляет — FString CurrentPath = Prefix;
34 Перебор — for (const FString& Part : Parts)
36   Обновляет CurrentPath операцией += с TEXT("/")
37   Обновляет CurrentPath операцией += с Part
39   Если (TSharedPtr<FShaderFolderNode>* ExistingFolder = OutNodeMap.Find(CurrentPath))
41     Записывает в CurrentParent значение *ExistingFolder
43   Иначе
45     Объявляет — TSharedPtr<FShaderFolderNode> NewFolder = MakeShared<FShaderFolderNode>();
46     Записывает в NewFolder->Name значение Part
47     Записывает в NewFolder->FullPath значение CurrentPath
48     Записывает в NewFolder->Parent значение CurrentParent
49     Вызывает CurrentParent->Children.Add(NewFolder)
50     Вызывает OutNodeMap.Add(CurrentPath, NewFolder)
51     Записывает в CurrentParent значение NewFolder
55 Возвращает CurrentParent
```

<a id="sym-159735"></a>

## UE::ShaderAudit::PopulateFolderSubtree

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 62 · function

```
void UE::ShaderAudit::PopulateFolderSubtree(const FShaderAuditSession & Session,const TSharedRef<FShaderFolderNode> & SubtreeRoot,const TBitArray<> * VisibleShaders,bool bHierarchyMode,TMap<FString,TSharedPtr<FShaderFolderNode>> & OutNodeMap)
```

AST · строки 62–252

```
72 Объявляет — FString Prefix = SubtreeRoot->FullPath;
73 Вызывает Prefix.RemoveFromEnd(TEXT("/"))
76 Объявляет — const bool bSizeWeighted = Session.HasBytecodeDatabase();
80 Объявляет — TArray<FString> HierarchyPaths;
81 Если (bHierarchyMode)
83   Вызывает HierarchyPaths.SetNum(Session.UniqueMaterials.Num())
84   Цикл — for (int32 i = 0; i < Session.UniqueMaterials.Num(); ++i)
86     Объявляет — const FShaderAuditSession::FUniqueMaterial& Mat = Session.UniqueMaterials[i];
87     Если (Mat.PackageIndex != INDEX_NONE)
89       Записывает в HierarchyPaths[i] значение Session.BuildHierarchyPath(i)
91     Иначе
94       Записывает в HierarchyPaths[i] значение Mat.Path
99 Цикл — for (int32 i = 0; i < Session.UniqueMaterials.Num(); ++i)
101   Объявляет — const int32 MatIdx = i;
102   Объявляет — const FString& AssetPath = bHierarchyMode ? HierarchyPaths[MatIdx] : Session.UniqueMaterials[MatIdx].Path;
103   Объявляет — const TArray<int32>& ShaderIndices = Session.UniqueMaterials[MatIdx].ShaderIndices;
106   Объявляет — int32 ShaderCount = 0;
107   Объявляет — float AssetCost = 0.f;
108   Объявляет — TSet<FShaderHash> CountedHashes;
110   Перебор — for (int32 Idx : ShaderIndices)
112     Если (VisibleShaders && !(*VisibleShaders)[Idx])
114       Переходит к следующей итерации — continue;
117     Операция — ++ShaderCount
119     Объявляет — const FShaderHash& Hash = Session.StableShaderKeyAndValueArray[Idx].OutputHash;
122     Объявляет — bool bAlreadyInSet = false;
123     Вызывает CountedHashes.Add(Hash, &bAlreadyInSet)
124     Если (bAlreadyInSet)
126       Переходит к следующей итерации — continue;
129     Объявляет — const int32 RC = Session.GetHashRefCount(Hash);
130     Если (RC > 0)
132       Объявляет — float Weight = 1.f;
133       Если (bSizeWeighted)
135         Объявляет — uint8 Frequency = 0;
136         Объявляет — uint32 CompressedSize = 0;
137         Объявляет — uint32 UncompressedSize = 0;
138         Если (Session.GetShaderBytecodeInfo(Hash, Frequency, CompressedSize, UncompressedSize))
140           Записывает в Weight значение static_cast<float>(CompressedSize)
143       Обновляет AssetCost операцией += с Weight / static_cast<float>(RC)
147   Если (ShaderCount == 0)
149     Переходит к следующей итерации — continue;
153   Объявляет — int32 LastSlash = INDEX_NONE;
154   Вызывает AssetPath.FindLastChar(TEXT('/'), LastSlash)
156   Объявляет — FString FolderPath;
157   Объявляет — FString AssetName;
158   Если (LastSlash != INDEX_NONE)
160     Записывает в FolderPath значение AssetPath.Left(LastSlash)
161     Записывает в AssetName значение AssetPath.Mid(LastSlash + 1)
163   Иначе
165     Записывает в AssetName значение AssetPath
168   Объявляет — TSharedPtr<FShaderFolderNode> FolderNode = GetOrCreateFolder(FolderPath, SubtreeRoot, Prefix, OutNodeMap);
170   Объявляет — TSharedPtr<FShaderFolderNode> AssetNode = MakeShared<FShaderFolderNode>();
171   Записывает в AssetNode->Name значение AssetName
172   Записывает в AssetNode->ClassName значение Session.UniqueMaterials[MatIdx].ClassName
173   Записывает в AssetNode->bIsAsset значение true
174   Записывает в AssetNode->MaterialIndex значение MatIdx
175   Записывает в AssetNode->ShaderCount значение ShaderCount
176   Записывает в AssetNode->Cost значение AssetCost
177   Записывает в AssetNode->Parent значение FolderNode
178   Записывает в AssetNode->FullPath значение AssetPath
179   Вызывает FolderNode->Children.Add(AssetNode)
181   Вызывает OutNodeMap.Add(AssetPath, AssetNode)
185   Если (bHierarchyMode && Session.UniqueMaterials[MatIdx].PackageIndex != INDEX_NONE)
187     Объявляет — const int32 PkgIdx = Session.UniqueMaterials[MatIdx].PackageIndex;
192     Записывает в AssetNode->Name значение FPaths::GetCleanFilename(Session.UniqueMaterials[MatIdx].Path)
193     Записывает в AssetNode->TooltipText значение Session.UniqueMaterials[MatIdx].Path
196     Объявляет — FString OuterPkg, OuterLeaf, SubObjLeaf;
197     Если (FShaderAuditSession::DetectSubObject(Session.UniqueMaterials[MatIdx].Path, OuterPkg, OuterLeaf, SubObjLeaf))
199       Записывает в AssetNode->Name значение OuterLeaf + TEXT(".") + SubObjLeaf
200       Записывает в AssetNode->EditorPath значение OuterPkg + TEXT(".") + OuterLeaf
205     Объявляет — TSharedPtr<FShaderFolderNode> FolderWalk = FolderNode;
206     Объявляет — int32 PkgWalk = PkgIdx;
207     Цикл с условием — while (FolderWalk.IsValid() && FolderWalk != SubtreeRoot && PkgWalk != INDEX_NONE)
209       Если (FolderWalk->TooltipText.IsEmpty())
211         Записывает в FolderWalk->Name значение FPaths::GetCleanFilename(Session.MaterialPackages[PkgWalk].PackagePath)
212         Записывает в FolderWalk->TooltipText значение Session.MaterialPackages[PkgWalk].PackagePath
213         Записывает в FolderWalk->EditorPath значение Session.MaterialPackages[PkgWalk].PackagePath + TEXT(".") + FPaths::GetPathLeaf(Session.MaterialPackages[PkgWalk].PackagePath)
215       Записывает в FolderWalk значение FolderWalk->Parent.Pin()
216       Записывает в PkgWalk значение Session.MaterialPackages[PkgWalk].ParentIndex
222 Объявляет — TFunction<int32(TSharedPtr<FShaderFolderNode>)> RollUp = [&RollUp](TSharedPtr<FShaderFolderNode> Node) -> int32 { if (Node->Children.Num() == 0) { return Node->ShaderCount; } Node->Children.RemoveAll([&RollUp](const TSharedPtr<FShaderFolderNode>& Child) { int32 Count = RollUp(Child); return Count == 0; }); int32 Total = 0; float TotalCost = 0.f; for (const auto& Child : Node->Children) { Total += Child->ShaderCount; TotalCost += Child->Cost; } // For assets that also have children (e.g. base material in hierarchy view), // keep own shaders and add children on top. Node->ShaderCount += Total; Node->Cost += TotalCost; return Node->ShaderCount; };
251 Вызывает RollUp(SubtreeRoot)
```

<a id="sym-159736"></a>

## UE::ShaderAudit::PopulateFolderSubtree::__anon752af1140102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 224 · function

```
int32 UE::ShaderAudit::PopulateFolderSubtree::__anon752af1140102(TSharedPtr<FShaderFolderNode> Node)
```

Лямбда AST · строки 224–250

```
223 Захват лямбды — [&RollUp]
225 Если (Node->Children.Num() == 0)
227   Возвращает Node->ShaderCount
230 Вызывает Node->Children.RemoveAll([&RollUp](const TSharedPtr<FShaderFolderNode>& Child) { int32 Count = RollUp(Child); return Count == 0; })
236 Объявляет — int32 Total = 0;
237 Объявляет — float TotalCost = 0.f;
238 Перебор — for (const auto& Child : Node->Children)
240   Обновляет Total операцией += с Child->ShaderCount
241   Обновляет TotalCost операцией += с Child->Cost
246 Обновляет Node->ShaderCount операцией += с Total
247 Обновляет Node->Cost операцией += с TotalCost
249 Возвращает Node->ShaderCount
```

<a id="sym-159737"></a>

## UE::ShaderAudit::PopulateFolderSubtree::__anon752af1140102::__anon752af1140202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 231 · function

```
UE::ShaderAudit::PopulateFolderSubtree::__anon752af1140102::__anon752af1140202(const TSharedPtr<FShaderFolderNode>& Child)
```

Лямбда AST · строки 231–234

```
230 Захват лямбды — [&RollUp]
232 Объявляет — int32 Count = RollUp(Child);
233 Возвращает Count == 0
```

<a id="sym-159738"></a>

## UE::ShaderAudit::BuildFolderTree

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 258 · function

```
TSharedRef<FShaderFolderNode> UE::ShaderAudit::BuildFolderTree(const FShaderAuditSession & Session,const TBitArray<> * VisibleShaders,TMap<FString,TSharedPtr<FShaderFolderNode>> & OutNodeMap)
```

AST · строки 258–275

```
263 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildFolderTree)
265 Вызывает OutNodeMap.Empty()
267 Объявляет — TSharedRef<FShaderFolderNode> RootNode = MakeShared<FShaderFolderNode>();
268 Записывает в RootNode->Name значение TEXT("/")
269 Записывает в RootNode->FullPath значение TEXT("/")
270 Вызывает OutNodeMap.Add(TEXT("/"), RootNode)
272 Вызывает PopulateFolderSubtree(Session, RootNode, VisibleShaders, false, OutNodeMap)
274 Возвращает RootNode
```

<a id="sym-159739"></a>

## UE::ShaderAudit::BuildMaterialHierarchyTree

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 281 · function

```
TSharedRef<FShaderFolderNode> UE::ShaderAudit::BuildMaterialHierarchyTree(const FShaderAuditSession & Session,const TBitArray<> * VisibleShaders,TMap<FString,TSharedPtr<FShaderFolderNode>> & OutNodeMap)
```

AST · строки 281–297

```
286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildMaterialHierarchyTree)
288 Вызывает OutNodeMap.Empty()
290 Объявляет — TSharedRef<FShaderFolderNode> RootNode = MakeShared<FShaderFolderNode>();
291 Записывает в RootNode->Name значение TEXT("/")
292 Записывает в RootNode->FullPath значение TEXT("/")
293 Вызывает OutNodeMap.Add(TEXT("/"), RootNode)
295 Вызывает PopulateFolderSubtree(Session, RootNode, VisibleShaders, true, OutNodeMap)
296 Возвращает RootNode
```

<a id="sym-159740"></a>

## UE::ShaderAudit::FormatCostForTreeMap

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 300 · function

```
FString UE::ShaderAudit::FormatCostForTreeMap(float Cost,bool bSizeWeighted)
```

AST · строки 300–319

```
302 Если (bSizeWeighted)
304   Если (Cost < 1024.f)
306     Возвращает FString::Printf(TEXT("%.0f B"), Cost)
308   Если (Cost < 1024.f * 1024.f)
310     Возвращает FString::Printf(TEXT("%.1f KB"), Cost / 1024.f)
312   Если (Cost < 1024.f * 1024.f * 1024.f)
314     Возвращает FString::Printf(TEXT("%.1f MB"), Cost / (1024.f * 1024.f))
316   Возвращает FString::Printf(TEXT("%.2f GB"), Cost / (1024.f * 1024.f * 1024.f))
318 Возвращает FString::Printf(TEXT("%.0f"), Cost)
```

<a id="sym-159741"></a>

## UE::ShaderAudit::BuildTreeMapView

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 321 · function

```
TSharedRef<FTreeMapNodeData> UE::ShaderAudit::BuildTreeMapView(const TSharedRef<FShaderFolderNode> & Root,int32 MaxDepth,bool bSizeWeighted)
```

AST с фрагментами · строки 321–442

```
326 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildTreeMapView)
328 Операция — struct Local { static TSharedPtr<FTreeMapNodeData> Build( const TSharedPtr<FShaderFolderNode>& FolderNode, FTreeMapNodeData* ParentTM, int32 CurrentDepth, int32 MaxDepth, bool bSizeWeighted) { if (!FolderNode.IsValid() || FolderNode->Cost <= 0.f) { return nullptr; } TSharedPtr<FTreeMapNodeData> TMNode = MakeShared<FTreeMapNodeData>(); TMNode->Name = FolderNode->Name; TMNode->LogicalName = FolderNode->FullPath; TMNode->Parent = ParentTM; TMNode->Size = FolderNode->Cost; if (MaxDepth > 0 && CurrentDepth >= MaxDepth) { TMNode->CenterText = FormatCostForTreeMap(FolderNode->Cost, bSizeWeighted); //TMNode->Color = FLinearColor(0.35f, 0.45f, 0.55f, 1.0f); return TMNode; } if (FolderNode->MaterialIndex != INDEX_NONE) { if (FolderNode->Children.Num() == 0) { // Leaf asset -- no children to recurse into TMNode->CenterText = FormatCostForTreeMap(FolderNode->Cost, bSizeWeighted); TMNode->Name2 = FolderNode->ClassName; if (FolderNode->ClassName == TEXT("MaterialInstanceConstant") || FolderNode->ClassName == TEXT("MaterialInstance") || FolderNode->ClassName == TEXT("MaterialInstanceDynamic")) { //TMNode->Color = FLinearColor(0.2f, 0.6f, 0.9f, 1.0f); } else if (FolderNode->ClassName == TEXT("Material")) { //TMNode->Color = FLinearColor(0.9f, 0.3f, 0.2f, 1.0f); } else if (FolderNode->ClassName.Contains(TEXT("Landscape"))) { //TMNode->Color = FLinearColor(0.3f, 0.8f, 0.3f, 1.0f); } else { //TMNode->Color = FLinearColor(0.6f, 0.4f, 0.7f, 1.0f); } } else { // Asset with children (e.g. base Material in hierarchy view) -- recurse TMNode->Name2 = FolderNode->ClassName; //TMNode->Color = FLinearColor(0.9f, 0.3f, 0.2f, 1.0f); for (const auto& Child : FolderNode->Children) { TSharedPtr<FTreeMapNodeData> ChildTM = Build(Child, TMNode.Get(), CurrentDepth + 1, MaxDepth, bSizeWeighted); if (ChildTM.IsValid()) { TMNode->Children.Add(ChildTM); } } if (TMNode->Children.Num() == 0) { // All children were pruned -- show as leaf TMNode->CenterText = FormatCostForTreeMap(FolderNode->Cost, bSizeWeighted); } } } else { //TMNode->Color = FLinearColor(0.2f, 0.3f, 0.5f, 1.0f); for (const auto& Child : FolderNode->Children) { TSharedPtr<FTreeMapNodeData> ChildTM = Build(Child, TMNode.Get(), CurrentDepth + 1, MaxDepth, bSizeWeighted); if (ChildTM.IsValid()) { TMNode->Children.Add(ChildTM); } } if (TMNode->Children.Num() == 0 && TMNode->Size == 0.f) { return nullptr; } } return TMNode; } }
425 Объявляет — TSharedRef<FTreeMapNodeData> RootTM = MakeShared<FTreeMapNodeData>();
426 Записывает в RootTM->Name значение Root->Name
427 Записывает в RootTM->LogicalName значение Root->FullPath
428 Записывает в RootTM->Color значение FLinearColor(0.2f, 0.3f, 0.5f, 1.0f)
429 Записывает в RootTM->Size значение Root->Cost
430 Записывает в RootTM->CenterText значение FormatCostForTreeMap(Root->Cost, bSizeWeighted)
432 Перебор — for (const auto& Child : Root->Children)
434   Объявляет — TSharedPtr<FTreeMapNodeData> ChildTM = Local::Build(Child, RootTM.operator->(), 1, MaxDepth, bSizeWeighted);
435   Если (ChildTM.IsValid())
437     Вызывает RootTM->Children.Add(ChildTM)
441 Возвращает RootTM
```

<a id="sym-159742"></a>

## UE::ShaderAudit::BuildTreeMapView::Local::Build

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderAuditViews.cpp, строка 330 · function

```
TSharedPtr<FTreeMapNodeData> UE::ShaderAudit::BuildTreeMapView::Local::Build(const TSharedPtr<FShaderFolderNode> & FolderNode,FTreeMapNodeData * ParentTM,int32 CurrentDepth,int32 MaxDepth,bool bSizeWeighted)
```

AST · строки 330–422

```
337 Если (!FolderNode.IsValid() || FolderNode->Cost <= 0.f)
339   Возвращает nullptr
342 Объявляет — TSharedPtr<FTreeMapNodeData> TMNode = MakeShared<FTreeMapNodeData>();
343 Записывает в TMNode->Name значение FolderNode->Name
344 Записывает в TMNode->LogicalName значение FolderNode->FullPath
345 Записывает в TMNode->Parent значение ParentTM
346 Записывает в TMNode->Size значение FolderNode->Cost
348 Если (MaxDepth > 0 && CurrentDepth >= MaxDepth)
350   Записывает в TMNode->CenterText значение FormatCostForTreeMap(FolderNode->Cost, bSizeWeighted)
352   Возвращает TMNode
355 Если (FolderNode->MaterialIndex != INDEX_NONE)
357   Если (FolderNode->Children.Num() == 0)
360     Записывает в TMNode->CenterText значение FormatCostForTreeMap(FolderNode->Cost, bSizeWeighted)
361     Записывает в TMNode->Name2 значение FolderNode->ClassName
363     Если (FolderNode->ClassName == TEXT("MaterialInstanceConstant") || FolderNode->ClassName == TEXT("MaterialInstance") || FolderNode->ClassName == TEXT("MaterialInstanceDynamic"))
367     Иначе
367       Если (FolderNode->ClassName == TEXT("Material"))
371       Иначе
371         Если (FolderNode->ClassName.Contains(TEXT("Landscape")))
375         Иначе
380   Иначе
383     Записывает в TMNode->Name2 значение FolderNode->ClassName
386     Перебор — for (const auto& Child : FolderNode->Children)
388       Объявляет — TSharedPtr<FTreeMapNodeData> ChildTM = Build(Child, TMNode.Get(), CurrentDepth + 1, MaxDepth, bSizeWeighted);
389       Если (ChildTM.IsValid())
391         Вызывает TMNode->Children.Add(ChildTM)
395     Если (TMNode->Children.Num() == 0)
398       Записывает в TMNode->CenterText значение FormatCostForTreeMap(FolderNode->Cost, bSizeWeighted)
402 Иначе
406   Перебор — for (const auto& Child : FolderNode->Children)
408     Объявляет — TSharedPtr<FTreeMapNodeData> ChildTM = Build(Child, TMNode.Get(), CurrentDepth + 1, MaxDepth, bSizeWeighted);
409     Если (ChildTM.IsValid())
411       Вызывает TMNode->Children.Add(ChildTM)
415   Если (TMNode->Children.Num() == 0 && TMNode->Size == 0.f)
417     Возвращает nullptr
421 Возвращает TMNode
```

<a id="sym-159743"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderBytecodeDatabase.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogShaderBytecodeDatabase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-159744"></a>

## FShaderBytecodeDatabase::ImportDirectory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderBytecodeDatabase.cpp, строка 10 · function

```
int32 FShaderBytecodeDatabase::ImportDirectory(const FString & DirectoryPath)
```

AST · строки 10–38

```
12 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderBytecodeDatabase::ImportDirectory)
14 Объявляет — TArray<FString> FoundFiles;
15 Вызывает IFileManager::Get().FindFiles(FoundFiles, *DirectoryPath, TEXT(".ushaderbytecode"))
17 Если (FoundFiles.Num() == 0)
19   Вызывает UE_LOGF(LogShaderBytecodeDatabase, Warning, "No .ushaderbytecode files found in: %ls", *DirectoryPath)
20   Возвращает 0
23 Объявляет — int32 FilesLoaded = 0;
24 Перебор — for (const FString& Filename : FoundFiles)
26   Объявляет — const FString FullPath = FPaths::Combine(DirectoryPath, Filename);
27   Объявляет — const int32 NewShaders = ImportShaderArchive(FullPath);
28   Если (NewShaders >= 0)
30     Операция — ++FilesLoaded
34 Вызывает UE_LOGF(LogShaderBytecodeDatabase, Log, "Imported %d / %d archive files from %ls. Total unique shaders: %d", FilesLoaded, FoundFiles.Num(), *DirectoryPath, Entries.Num())
37 Возвращает FilesLoaded
```

<a id="sym-159745"></a>

## FShaderBytecodeDatabase::ImportShaderArchive

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderBytecodeDatabase.cpp, строка 40 · function

```
int32 FShaderBytecodeDatabase::ImportShaderArchive(const FString & FilePath)
```

AST · строки 40–123

```
42 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderBytecodeDatabase::ImportShaderArchive)
44 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*FilePath));
45 Если (!Ar)
47   Вызывает UE_LOGF(LogShaderBytecodeDatabase, Error, "Failed to open: %ls", *FilePath)
48   Возвращает -1
52 Объявляет — FSerializedShaderArchive SerializedShaders;
53 Если (!FSerializedShaderArchive::SerializeHeaderVersion(*Ar))
55   Вызывает UE_LOGF(LogShaderBytecodeDatabase, Error, "Version mismatch in: %ls", *FilePath)
56   Возвращает -1
62 Вызывает SerializedShaders.Serialize(*Ar)
65 Объявляет — const uint64 CodeBlobFileOffset = static_cast<uint64>(Ar->Tell());
68 Вызывает Ar->Close()
69 Вызывает Ar.Reset()
72 Если (Archives.Num() >= MAX_uint16)
74   Вызывает UE_LOGF(LogShaderBytecodeDatabase, Error, "Too many archives loaded (max %d)", (int32)MAX_uint16)
75   Возвращает -1
77 Объявляет — const uint16 ArchiveIdx = static_cast<uint16>(Archives.Num());
79 Объявляет — FShaderArchiveSource& Source = Archives.AddDefaulted_GetRef();
80 Записывает в Source.FilePath значение FilePath
81 Записывает в Source.CodeBlobFileOffset значение CodeBlobFileOffset
84 Объявляет — const TArrayView<const FShaderHash> ShaderHashes = SerializedShaders.GetShaderHashes();
85 Объявляет — const TArrayView<const FShaderCodeEntry> ShaderEntries = SerializedShaders.GetShaderEntries();
86 Если (ShaderHashes.Num() != ShaderEntries.Num())
88   Вызывает UE_LOGF(LogShaderBytecodeDatabase, Warning, "Mismatched hash/entry count in '%ls' (%d vs %d) -- skipping archive.", *FilePath, ShaderHashes.Num(), ShaderEntries.Num())
90   Вызывает Archives.Pop(EAllowShrinking::No)
91   Возвращает -1
94 Объявляет — int32 NewCount = 0;
95 Цикл — for (int32 Idx = 0; Idx < ShaderHashes.Num(); ++Idx)
97   Объявляет — const FShaderHash& Hash = ShaderHashes[Idx];
98   Объявляет — const FShaderCodeEntry& Entry = ShaderEntries[Idx];
102   Объявляет — FShaderBytecodeInfo* Existing = Entries.Find(Hash);
103   Если (Existing)
105     Операция — ++Existing->ArchiveCount
107   Иначе
109     Объявляет — FShaderBytecodeInfo& Info = Entries.Add(Hash);
110     Записывает в Info.CompressedSize значение Entry.Size
111     Записывает в Info.UncompressedSize значение Entry.GetUncompressedSize()
112     Записывает в Info.Frequency значение Entry.GetFrequency()
113     Записывает в Info.ArchiveIndex значение ArchiveIdx
114     Записывает в Info.OffsetInArchive значение Entry.Offset
115     Операция — ++NewCount
119 Вызывает UE_LOGF(LogShaderBytecodeDatabase, Log, "Imported %ls: %d shaders (%d new). Header ends at file offset %llu.", *FPaths::GetCleanFilename(FilePath), ShaderHashes.Num(), NewCount, CodeBlobFileOffset)
122 Возвращает NewCount
```

<a id="sym-159746"></a>

## FShaderBytecodeDatabase::Find

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderBytecodeDatabase.cpp, строка 125 · function

```
const FShaderBytecodeInfo * FShaderBytecodeDatabase::Find(const FShaderHash & Hash) const
```

Возвращает результат Entries.Find с аргументами Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Entries.Find(Hash)
```

<a id="sym-159747"></a>

## FShaderBytecodeDatabase::Reset

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderBytecodeDatabase.cpp, строка 130 · function

```
void FShaderBytecodeDatabase::Reset()
```

AST · строки 130–134

```
132 Вызывает Archives.Empty()
133 Вызывает Entries.Empty()
```

<a id="sym-159748"></a>

## FShaderBytecodeDatabase::ReadAllCompressedBlobs

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderBytecodeDatabase.cpp, строка 136 · function

```
int32 FShaderBytecodeDatabase::ReadAllCompressedBlobs(TMap<FShaderHash,TArray<uint8>> & OutBlobs,std::atomic<int32> * OutArchivesDone) const
```

AST · строки 136–198

```
138 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FShaderBytecodeDatabase::ReadAllCompressedBlobs)
140 Вызывает OutBlobs.Reserve(Entries.Num())
142 Операция — using FSortedShaderArray = TArray<TPair<uint64, const FShaderHash*>>;
143 Объявляет — TArray<FSortedShaderArray> SortedShaderArrays;
145 Вызывает SortedShaderArrays.SetNum(Archives.Num())
147 Перебор — for (const auto& [Hash, Info] : Entries)
149   Вызывает SortedShaderArrays[Info.ArchiveIndex].Add({ Info.OffsetInArchive, &Hash })
152 Перебор — for (FSortedShaderArray& Sorted : SortedShaderArrays)
154   Вызывает Sorted.Sort([](const TPair<uint64, const FShaderHash*>& A, const TPair<uint64, const FShaderHash*>& B) { return A.Key < B.Key; })
158 Цикл — for (int32 ArchiveIdx = 0; ArchiveIdx < Archives.Num(); ++ArchiveIdx)
160   Объявляет — const FShaderArchiveSource& Source = Archives[ArchiveIdx];
162   Объявляет — const FSortedShaderArray& Sorted = SortedShaderArrays[ArchiveIdx];
164   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*Source.FilePath));
165   Если (!Ar)
167     Вызывает UE_LOGF(LogShaderBytecodeDatabase, Error, "ReadAllCompressedBlobs: Failed to open archive: %ls", *Source.FilePath)
168     Переходит к следующей итерации — continue;
171   Перебор — for (const auto& [Offset, HashPtr] : Sorted)
173     Объявляет — const FShaderBytecodeInfo& Info = Entries[*HashPtr];
174     Объявляет — const int64 AbsOffset = static_cast<int64>(Source.CodeBlobFileOffset + Offset);
175     Вызывает Ar->Seek(AbsOffset)
177     Объявляет — TArray<uint8>& Blob = OutBlobs.Add(*HashPtr);
178     Вызывает Blob.SetNumUninitialized(Info.CompressedSize)
179     Вызывает Ar->Serialize(Blob.GetData(), Info.CompressedSize)
180     Если (Ar->IsError())
182       Вызывает UE_LOGF(LogShaderBytecodeDatabase, Error, "ReadAllCompressedBlobs: I/O error reading shader blob at offset %lld in '%ls'", AbsOffset, *FPaths::GetCleanFilename(Source.FilePath))
183       Вызывает OutBlobs.Remove(*HashPtr)
184       Выходит из ближайшего цикла или switch — break;
188   Вызывает UE_LOGF(LogShaderBytecodeDatabase, Log, "ReadAllCompressedBlobs: Read %d shaders from %ls", Sorted.Num(), *FPaths::GetCleanFilename(Source.FilePath))
191   Если (OutArchivesDone)
193     Вызывает OutArchivesDone->fetch_add(1, std::memory_order_relaxed)
197 Возвращает OutBlobs.Num()
```

<a id="sym-159749"></a>

## FShaderBytecodeDatabase::ReadAllCompressedBlobs::__anon994bfe730102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderBytecodeDatabase.cpp, строка 154 · function

```
FShaderBytecodeDatabase::ReadAllCompressedBlobs::__anon994bfe730102(const TPair<uint64, const FShaderHash*>& A, const TPair<uint64, const FShaderHash*>& B)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает A.Key < B.Key
```

<a id="sym-159750"></a>

## SortBySizeAndCount

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 9 · function

```
void SortBySizeAndCount(TArray<FName> & Names,const TMap<FName,uint64> & SizeMap,const TMap<FName,int32> & CountMap)
```

AST · строки 9–27

```
11 Вызывает Names.Sort([&SizeMap, &CountMap](const FName& A, const FName& B) { const uint64 SizeA = SizeMap.FindRef(A); const uint64 SizeB = SizeMap.FindRef(B); if (SizeA != SizeB) { return SizeA > SizeB; } const int32 CountA = CountMap.FindRef(A); const int32 CountB = CountMap.FindRef(B); if (CountA != CountB) { return CountA > CountB; } return FNameLexicalLess()(A, B); })
```

<a id="sym-159751"></a>

## SortBySizeAndCount::__anon6e1c560f0102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 12 · function

```
SortBySizeAndCount::__anon6e1c560f0102(const FName& A, const FName& B)
```

Лямбда AST · строки 12–26

```
11 Захват лямбды — [&SizeMap, &CountMap]
13 Объявляет — const uint64 SizeA = SizeMap.FindRef(A);
14 Объявляет — const uint64 SizeB = SizeMap.FindRef(B);
15 Если (SizeA != SizeB)
17   Возвращает SizeA > SizeB
19 Объявляет — const int32 CountA = CountMap.FindRef(A);
20 Объявляет — const int32 CountB = CountMap.FindRef(B);
21 Если (CountA != CountB)
23   Возвращает CountA > CountB
25 Возвращает FNameLexicalLess()(A, B)
```

<a id="sym-159752"></a>

## SortBySizeAndCount

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 30 · function

```
void SortBySizeAndCount(TArray<FName> & Names,const TMap<FName,TMap<FName,uint64>> & SizeMap,const TMap<FName,TMap<FName,int32>> & CountMap)
```

AST · строки 30–60

```
32 Вызывает Names.Sort([&SizeMap, &CountMap](const FName& A, const FName& B) { auto SumSizes = [&SizeMap](const FName& Key) -> uint64 { uint64 Total = 0; if (const auto* Inner = SizeMap.Find(Key)) { for (const auto& P : *Inner) { Total += P.Value; } } return Total; }; auto SumCounts = [&CountMap](const FName& Key) -> int32 { int32 Total = 0; if (const auto* Inner = CountMap.Find(Key)) { for (const auto& P : *Inner) { Total += P.Value; } } return Total; }; const uint64 SizeA = SumSizes(A); const uint64 SizeB = SumSizes(B); if (SizeA != SizeB) { return SizeA > SizeB; } const int32 CountA = SumCounts(A); const int32 CountB = SumCounts(B); if (CountA != CountB) { return CountA > CountB; } return FNameLexicalLess()(A, B); })
```

<a id="sym-159753"></a>

## SortBySizeAndCount::__anon6e1c560f0202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 33 · function

```
SortBySizeAndCount::__anon6e1c560f0202(const FName& A, const FName& B)
```

Лямбда AST · строки 33–59

```
32 Захват лямбды — [&SizeMap, &CountMap]
34 Объявляет — auto SumSizes = [&SizeMap](const FName& Key) -> uint64 { uint64 Total = 0; if (const auto* Inner = SizeMap.Find(Key)) { for (const auto& P : *Inner) { Total += P.Value; } } return Total; };
40 Объявляет — auto SumCounts = [&CountMap](const FName& Key) -> int32 { int32 Total = 0; if (const auto* Inner = CountMap.Find(Key)) { for (const auto& P : *Inner) { Total += P.Value; } } return Total; };
46 Объявляет — const uint64 SizeA = SumSizes(A);
47 Объявляет — const uint64 SizeB = SumSizes(B);
48 Если (SizeA != SizeB)
50   Возвращает SizeA > SizeB
52 Объявляет — const int32 CountA = SumCounts(A);
53 Объявляет — const int32 CountB = SumCounts(B);
54 Если (CountA != CountB)
56   Возвращает CountA > CountB
58 Возвращает FNameLexicalLess()(A, B)
```

<a id="sym-159754"></a>

## SortBySizeAndCount::__anon6e1c560f0202::__anon6e1c560f0302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 35 · function

```
uint64 SortBySizeAndCount::__anon6e1c560f0202::__anon6e1c560f0302(const FName& Key)
```

Лямбда AST · строки 35–39

```
34 Захват лямбды — [&SizeMap]
36 Объявляет — uint64 Total = 0;
37 Если (const auto* Inner = SizeMap.Find(Key))
37   Перебор — for (const auto& P : *Inner)
37     Обновляет Total операцией += с P.Value
38 Возвращает Total
```

<a id="sym-159755"></a>

## SortBySizeAndCount::__anon6e1c560f0202::__anon6e1c560f0402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 41 · function

```
int32 SortBySizeAndCount::__anon6e1c560f0202::__anon6e1c560f0402(const FName& Key)
```

Лямбда AST · строки 41–45

```
40 Захват лямбды — [&CountMap]
42 Объявляет — int32 Total = 0;
43 Если (const auto* Inner = CountMap.Find(Key))
43   Перебор — for (const auto& P : *Inner)
43     Обновляет Total операцией += с P.Value
44 Возвращает Total
```

<a id="sym-159756"></a>

## FormatCountAndSize

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 63 · function

```
FText FormatCountAndSize(int32 Count,uint64 SizeBytes)
```

AST · строки 63–90

```
65 Если (SizeBytes == 0)
67   Возвращает FText::AsNumber(Count)
70 Объявляет — FString SizeStr;
71 Если (SizeBytes >= 1024 * 1024 * 1024)
73   Записывает в SizeStr значение FString::Printf(TEXT("%.1f GB"), SizeBytes / (1024.0 * 1024.0 * 1024.0))
75 Иначе
75   Если (SizeBytes >= 1024 * 1024)
77     Записывает в SizeStr значение FString::Printf(TEXT("%.1f MB"), SizeBytes / (1024.0 * 1024.0))
79   Иначе
79     Если (SizeBytes >= 1024)
81       Записывает в SizeStr значение FString::Printf(TEXT("%.1f KB"), SizeBytes / 1024.0)
83     Иначе
85       Записывает в SizeStr значение FString::Printf(TEXT("%llu B"), SizeBytes)
88 Возвращает FText::FromString(FString::Printf(TEXT("%s (%s)"), *FText::AsNumber(Count).ToString(), *SizeStr))
```

<a id="sym-159757"></a>

## HasSizeData

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 94 · function

```
bool HasSizeData(const FShaderAuditSession & Session)
```

AST · строки 94–104

```
96 Цикл — for (int32 i = 0; i < Session.UniqueShaders.Num(); ++i)
98   Если (Session.UniqueShaders[i].CompressedSize > 0)
100     Возвращает true
103 Возвращает false
```

<a id="sym-159758"></a>

## FMaterialDomainByShaderFrequencyModel::FMaterialDomainByShaderFrequencyModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 110 · function

```
FMaterialDomainByShaderFrequencyModel::FMaterialDomainByShaderFrequencyModel(TSharedPtr<FShaderAuditSession> InSession)
```

AST · строки 110–135

```
111 Инициализирует — : Session(InSession)
113 Вызывает ShaderFrequencies.Add(TEXT("MaterialDomain"))
115 Если (Session.IsValid())
117   Объявляет — bool bHasSize = HasSizeData(*Session);
118   Цикл — for (int32 i = 0; i < Session->UniqueShaders.Num(); ++i)
120     Объявляет — const FStableShaderKeyAndValue& Entry = Session->GetShaderEntry(i);
121     Операция — Counts.FindOrAdd(Entry.MaterialDomain).FindOrAdd(Entry.TargetFrequency)++
122     Если (bHasSize)
124       Обновляет Sizes.FindOrAdd(Entry.MaterialDomain).FindOrAdd(Entry.TargetFrequency) операцией += с Session->UniqueShaders[i].CompressedSize
126     Вызывает MaterialDomains.AddUnique(Entry.MaterialDomain)
127     Вызывает ShaderFrequencies.AddUnique(Entry.TargetFrequency)
130   Вызывает SortBySizeAndCount(MaterialDomains, Sizes, Counts)
133   Вызывает Algo::Sort(TArrayView<FName>(ShaderFrequencies.GetData() + 1, ShaderFrequencies.Num() - 1), FNameLexicalLess())
```

<a id="sym-159759"></a>

## FMaterialDomainByShaderFrequencyModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 137 · function

```
TConstArrayView<FName> FMaterialDomainByShaderFrequencyModel::GetRows() const
```

AST · строки 137–140

```
139 Возвращает MaterialDomains
```

<a id="sym-159760"></a>

## FMaterialDomainByShaderFrequencyModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 142 · function

```
TConstArrayView<FName> FMaterialDomainByShaderFrequencyModel::GetColumns() const
```

AST · строки 142–145

```
144 Возвращает ShaderFrequencies
```

<a id="sym-159761"></a>

## FMaterialDomainByShaderFrequencyModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 147 · function

```
TSharedRef<SWidget> FMaterialDomainByShaderFrequencyModel::GetCellWidget(FName Row,FName Column) const
```

AST · строки 147–185

```
149 Если (!Session.IsValid())
151   Возвращает SNullWidget::NullWidget
154 Если (Column == TEXT("MaterialDomain"))
156   Возвращает SNew(STextBlock).Text(FText::FromName(Row))
159 Объявляет — FText CellText;
160 Если (const TMap<FName, int32>* FreqMap = Counts.Find(Row))
162   Если (const int32* Count = FreqMap->Find(Column))
164     Объявляет — uint64 Size = 0;
165     Если (const TMap<FName, uint64>* SizeMap = Sizes.Find(Row))
167       Если (const uint64* S = SizeMap->Find(Column))
169         Записывает в Size значение *S
172     Записывает в CellText значение FormatCountAndSize(*Count, Size)
174   Иначе
176     Записывает в CellText значение FText::FromString(TEXT("-"))
179 Иначе
181   Записывает в CellText значение FText::FromString(TEXT("-"))
184 Возвращает SNew(STextBlock).Text(CellText)
```

<a id="sym-159762"></a>

## FVertexFactoryByShaderFrequencyModel::FVertexFactoryByShaderFrequencyModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 191 · function

```
FVertexFactoryByShaderFrequencyModel::FVertexFactoryByShaderFrequencyModel(TSharedPtr<FShaderAuditSession> InSession)
```

AST · строки 191–216

```
192 Инициализирует — : Session(InSession)
194 Вызывает ShaderFrequencies.Add(TEXT("VertexFactory"))
196 Если (Session.IsValid())
198   Объявляет — bool bHasSize = HasSizeData(*Session);
199   Цикл — for (int32 i = 0; i < Session->UniqueShaders.Num(); ++i)
201     Объявляет — const FStableShaderKeyAndValue& Entry = Session->GetShaderEntry(i);
202     Операция — Counts.FindOrAdd(Entry.VFType).FindOrAdd(Entry.TargetFrequency)++
203     Если (bHasSize)
205       Обновляет Sizes.FindOrAdd(Entry.VFType).FindOrAdd(Entry.TargetFrequency) операцией += с Session->UniqueShaders[i].CompressedSize
207     Вызывает VertexFactories.AddUnique(Entry.VFType)
208     Вызывает ShaderFrequencies.AddUnique(Entry.TargetFrequency)
211   Вызывает SortBySizeAndCount(VertexFactories, Sizes, Counts)
214   Вызывает Algo::Sort(TArrayView<FName>(ShaderFrequencies.GetData() + 1, ShaderFrequencies.Num() - 1), FNameLexicalLess())
```

<a id="sym-159763"></a>

## FVertexFactoryByShaderFrequencyModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 218 · function

```
TConstArrayView<FName> FVertexFactoryByShaderFrequencyModel::GetRows() const
```

AST · строки 218–221

```
220 Возвращает VertexFactories
```

<a id="sym-159764"></a>

## FVertexFactoryByShaderFrequencyModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 223 · function

```
TConstArrayView<FName> FVertexFactoryByShaderFrequencyModel::GetColumns() const
```

AST · строки 223–226

```
225 Возвращает ShaderFrequencies
```

<a id="sym-159765"></a>

## FVertexFactoryByShaderFrequencyModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 228 · function

```
TSharedRef<SWidget> FVertexFactoryByShaderFrequencyModel::GetCellWidget(FName Row,FName Column) const
```

AST · строки 228–267

```
230 Если (!Session.IsValid())
232   Возвращает SNullWidget::NullWidget
235 Если (Column == TEXT("VertexFactory"))
237   Возвращает SNew(STextBlock).Text(FText::FromName(Row))
240 Объявляет — FText CellText;
242 Если (const TMap<FName, int32>* FreqMap = Counts.Find(Row))
244   Если (const int32* Count = FreqMap->Find(Column))
246     Объявляет — uint64 Size = 0;
247     Если (const TMap<FName, uint64>* SizeMap = Sizes.Find(Row))
249       Если (const uint64* S = SizeMap->Find(Column))
251         Записывает в Size значение *S
254     Записывает в CellText значение FormatCountAndSize(*Count, Size)
256   Иначе
258     Записывает в CellText значение FText::FromString(TEXT("-"))
261 Иначе
263   Записывает в CellText значение FText::FromString(TEXT("-"))
266 Возвращает SNew(STextBlock).Text(CellText)
```

<a id="sym-159766"></a>

## FVertexFactoryByShaderTypeModel::FVertexFactoryByShaderTypeModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 273 · function

```
FVertexFactoryByShaderTypeModel::FVertexFactoryByShaderTypeModel(TSharedPtr<FShaderAuditSession> InSession)
```

AST · строки 273–297

```
274 Инициализирует — : Session(InSession)
276 Вызывает Columns.Add(FName(TEXT("VF / ShaderType")))
277 Вызывает Columns.Add(FName(TEXT("Count")))
279 Если (Session.IsValid())
281   Объявляет — bool bHasSize = HasSizeData(*Session);
282   Цикл — for (int32 i = 0; i < Session->UniqueShaders.Num(); ++i)
284     Объявляет — const FStableShaderKeyAndValue& Entry = Session->GetShaderEntry(i);
285     Объявляет — FName ComboName(*FString::Printf(TEXT("%s / %s"), *Entry.VFType.ToString(), *Entry.ShaderType.ToString()));
286     Операция — CountPerCombo.FindOrAdd(ComboName)++
287     Если (bHasSize)
289       Обновляет SizePerCombo.FindOrAdd(ComboName) операцией += с Session->UniqueShaders[i].CompressedSize
293   Вызывает CountPerCombo.GetKeys(ComboList)
295   Вызывает SortBySizeAndCount(ComboList, SizePerCombo, CountPerCombo)
```

<a id="sym-159767"></a>

## FVertexFactoryByShaderTypeModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 299 · function

```
TConstArrayView<FName> FVertexFactoryByShaderTypeModel::GetRows() const
```

AST · строки 299–302

```
301 Возвращает ComboList
```

<a id="sym-159768"></a>

## FVertexFactoryByShaderTypeModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 304 · function

```
TConstArrayView<FName> FVertexFactoryByShaderTypeModel::GetColumns() const
```

AST · строки 304–307

```
306 Возвращает Columns
```

<a id="sym-159769"></a>

## FVertexFactoryByShaderTypeModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 309 · function

```
TSharedRef<SWidget> FVertexFactoryByShaderTypeModel::GetCellWidget(FName Row,FName Column) const
```

AST · строки 309–328

```
311 Если (!Session.IsValid())
313   Возвращает SNullWidget::NullWidget
316 Если (Column == TEXT("VF / ShaderType"))
318   Возвращает SNew(STextBlock).Text(FText::FromName(Row))
320 Иначе
320   Если (Column == TEXT("Count"))
322     Объявляет — const int32 Count = CountPerCombo.FindRef(Row);
323     Объявляет — const uint64 Size = SizePerCombo.FindRef(Row);
324     Возвращает SNew(STextBlock).Text(FormatCountAndSize(Count, Size))
327 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-159770"></a>

## FMaterialStatModel::FMaterialStatModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 334 · function

```
FMaterialStatModel::FMaterialStatModel(TSharedPtr<FShaderAuditSession> InSession)
```

AST · строки 334–384

```
335 Инициализирует — : Session(InSession)
337 Вызывает Columns.Add(FName(TEXT("Material")))
338 Вызывает Columns.Add(FName(TEXT("Total Shaders")))
340 Если (Session.IsValid())
342   Объявляет — bool bHasSize = HasSizeData(*Session);
343   Цикл — for (int32 i = 0; i < Session->UniqueMaterials.Num(); ++i)
345     Объявляет — const FShaderAuditSession::FUniqueMaterial& Mat = Session->UniqueMaterials[i];
347     Объявляет — FString LeafName;
348     Если (!Mat.Path.Split(TEXT("/"), nullptr, &LeafName, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
350       Записывает в LeafName значение Mat.Path
352     Объявляет — FName MatKey(*Mat.Path);
353     Объявляет — FName MatLabel(*LeafName);
354     Вызывает MaterialList.Add(MatKey)
355     Вызывает MaterialDisplayNames.Add(MatKey, MatLabel)
357     Объявляет — TSet<FShaderHash> AllHashes;
358     Перебор — for (int32 ShaderIdx : Mat.ShaderIndices)
360       Объявляет — const FStableShaderKeyAndValue& StableShaderKeyAndValue = Session->StableShaderKeyAndValueArray[ShaderIdx];
361       Вызывает AllHashes.Add(StableShaderKeyAndValue.OutputHash)
363     Вызывает ShaderCountPerMaterial.Add(MatKey, AllHashes.Num())
365     Если (bHasSize)
367       Объявляет — float MatSize = 0;
368       Перебор — for (const FShaderHash& ShaderHash : AllHashes)
370         Объявляет — int32* ShaderIdx = Session->ShaderHashToIndex.Find(ShaderHash);
371         Если (ShaderIdx)
373           Объявляет — int32 MatRefCount = Session->UniqueShaders[*ShaderIdx].MaterialIndices.Num();
374           Объявляет — uint32 ShaderSize = Session->UniqueShaders[*ShaderIdx].CompressedSize;
375           Обновляет MatSize операцией += с float(ShaderSize) / MatRefCount
378       Вызывает SizePerMaterial.Add(MatKey, (uint64)MatSize)
382   Вызывает SortBySizeAndCount(MaterialList, SizePerMaterial, ShaderCountPerMaterial)
```

<a id="sym-159771"></a>

## FMaterialStatModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 386 · function

```
TConstArrayView<FName> FMaterialStatModel::GetRows() const
```

AST · строки 386–389

```
388 Возвращает MaterialList
```

<a id="sym-159772"></a>

## FMaterialStatModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 391 · function

```
TConstArrayView<FName> FMaterialStatModel::GetColumns() const
```

AST · строки 391–394

```
393 Возвращает Columns
```

<a id="sym-159773"></a>

## FMaterialStatModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.cpp, строка 396 · function

```
TSharedRef<SWidget> FMaterialStatModel::GetCellWidget(FName Row,FName Column) const
```

AST · строки 396–416

```
398 Если (!Session.IsValid())
400   Возвращает SNullWidget::NullWidget
403 Если (Column == TEXT("Material"))
405   Объявляет — const FName* DisplayName = MaterialDisplayNames.Find(Row);
406   Возвращает SNew(STextBlock).Text(FText::FromName(DisplayName ? *DisplayName : Row))
408 Иначе
408   Если (Column == TEXT("Total Shaders"))
410     Объявляет — const int32 Count = ShaderCountPerMaterial.FindRef(Row);
411     Объявляет — const uint64 Size = SizePerMaterial.FindRef(Row);
412     Возвращает SNew(STextBlock).Text(FormatCountAndSize(Count, Size))
415 Возвращает SNew(STextBlock).Text(FText::GetEmpty())
```

<a id="sym-159774"></a>

## IShaderTableModel::~IShaderTableModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 13 · function

```
IShaderTableModel::~IShaderTableModel()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-159775"></a>

## IShaderTableModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 15 · prototype

```
TConstArrayView<FName> IShaderTableModel::GetRows() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-159776"></a>

## IShaderTableModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 16 · prototype

```
TConstArrayView<FName> IShaderTableModel::GetColumns() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-159777"></a>

## IShaderTableModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 17 · prototype

```
TSharedRef<SWidget> IShaderTableModel::GetCellWidget(FName Row,FName Column) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-159778"></a>

## FMaterialDomainByShaderFrequencyModel::FMaterialDomainByShaderFrequencyModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 24 · prototype

```
FMaterialDomainByShaderFrequencyModel::FMaterialDomainByShaderFrequencyModel(TSharedPtr<FShaderAuditSession> InSession)
```

[Разбор связанной реализации](symbols-0160.md#sym-159758)

<a id="sym-159779"></a>

## FMaterialDomainByShaderFrequencyModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 26 · prototype

```
TConstArrayView<FName> FMaterialDomainByShaderFrequencyModel::GetRows() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159759)

<a id="sym-159780"></a>

## FMaterialDomainByShaderFrequencyModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 27 · prototype

```
TConstArrayView<FName> FMaterialDomainByShaderFrequencyModel::GetColumns() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159760)

<a id="sym-159781"></a>

## FMaterialDomainByShaderFrequencyModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 28 · prototype

```
TSharedRef<SWidget> FMaterialDomainByShaderFrequencyModel::GetCellWidget(FName Row,FName Column) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159761)

<a id="sym-159782"></a>

## FVertexFactoryByShaderFrequencyModel::FVertexFactoryByShaderFrequencyModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 41 · prototype

```
FVertexFactoryByShaderFrequencyModel::FVertexFactoryByShaderFrequencyModel(TSharedPtr<FShaderAuditSession> InSession)
```

[Разбор связанной реализации](symbols-0160.md#sym-159762)

<a id="sym-159783"></a>

## FVertexFactoryByShaderFrequencyModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 43 · prototype

```
TConstArrayView<FName> FVertexFactoryByShaderFrequencyModel::GetRows() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159763)

<a id="sym-159784"></a>

## FVertexFactoryByShaderFrequencyModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 44 · prototype

```
TConstArrayView<FName> FVertexFactoryByShaderFrequencyModel::GetColumns() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159764)

<a id="sym-159785"></a>

## FVertexFactoryByShaderFrequencyModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 45 · prototype

```
TSharedRef<SWidget> FVertexFactoryByShaderFrequencyModel::GetCellWidget(FName Row,FName Column) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159765)

<a id="sym-159786"></a>

## FVertexFactoryByShaderTypeModel::FVertexFactoryByShaderTypeModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 58 · prototype

```
FVertexFactoryByShaderTypeModel::FVertexFactoryByShaderTypeModel(TSharedPtr<FShaderAuditSession> InSession)
```

[Разбор связанной реализации](symbols-0160.md#sym-159766)

<a id="sym-159787"></a>

## FVertexFactoryByShaderTypeModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 60 · prototype

```
TConstArrayView<FName> FVertexFactoryByShaderTypeModel::GetRows() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159767)

<a id="sym-159788"></a>

## FVertexFactoryByShaderTypeModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 61 · prototype

```
TConstArrayView<FName> FVertexFactoryByShaderTypeModel::GetColumns() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159768)

<a id="sym-159789"></a>

## FVertexFactoryByShaderTypeModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 62 · prototype

```
TSharedRef<SWidget> FVertexFactoryByShaderTypeModel::GetCellWidget(FName Row,FName Column) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159769)

<a id="sym-159790"></a>

## FMaterialStatModel::FMaterialStatModel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 75 · prototype

```
FMaterialStatModel::FMaterialStatModel(TSharedPtr<FShaderAuditSession> InSession)
```

[Разбор связанной реализации](symbols-0160.md#sym-159770)

<a id="sym-159791"></a>

## FMaterialStatModel::GetRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 77 · prototype

```
TConstArrayView<FName> FMaterialStatModel::GetRows() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159771)

<a id="sym-159792"></a>

## FMaterialStatModel::GetColumns

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 78 · prototype

```
TConstArrayView<FName> FMaterialStatModel::GetColumns() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159772)

<a id="sym-159793"></a>

## FMaterialStatModel::GetCellWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/ShaderStatsModel.h, строка 79 · prototype

```
TSharedRef<SWidget> FMaterialStatModel::GetCellWidget(FName Row,FName Column) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159773)

<a id="sym-159794"></a>

## MakeTable

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SInspectShaderSessionWidget.cpp, строка 14 · function

```
TSharedRef<SWidget> MakeTable(const TCHAR * TableName,TSharedPtr<FShaderAuditSession> InSession)
```

AST · строки 14–40

```
16 Объявляет — FSlateFontInfo TitleFont = FCoreStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle");
17 Записывает в TitleFont.Size значение 12
19 Возвращает SNew(SBorder) .Padding(8.0f) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(STextBlock) .Text(FText::FromString(TableName)) .Font(TitleFont) .ColorAndOpacity(FSlateColor(FLinearColor(0.8f, 0.8f, 0.9f))) ] + SVerticalBox::Slot().AutoHeight() [ SNew(SBox) .MaxDesiredHeight(300.0f) [ SNew(SShaderStatSpreadsheet).Model(MakeShared<WidgetType>(InSession)) ] ] ]
```

<a id="sym-159795"></a>

## SInspectShaderSessionWidget::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SInspectShaderSessionWidget.cpp, строка 42 · function

```
void SInspectShaderSessionWidget::Construct(const FArguments & InArgs)
```

AST · строки 42–46

```
44 Записывает в Session значение InArgs._Session
45 Вызывает RebuildFromSession()
```

<a id="sym-159796"></a>

## SInspectShaderSessionWidget::SetSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SInspectShaderSessionWidget.cpp, строка 48 · function

```
void SInspectShaderSessionWidget::SetSession(TSharedPtr<FShaderAuditSession> InSession)
```

AST · строки 48–52

```
50 Записывает в Session значение InSession
51 Вызывает RebuildFromSession()
```

<a id="sym-159797"></a>

## SInspectShaderSessionWidget::RebuildFromSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SInspectShaderSessionWidget.cpp, строка 54 · function

```
void SInspectShaderSessionWidget::RebuildFromSession()
```

AST · строки 54–87

```
56 Если (Session.IsValid())
58   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(SShaderAuditOverviewCard).Session(Session) ] + SVerticalBox::Slot().FillHeight(1.0f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight()[MakeTable<FMaterialDomainByShaderFrequencyModel>(TEXT("Material Domain"), Session)] + SVerticalBox::Slot().AutoHeight()[MakeTable<FVertexFactoryByShaderFrequencyModel>(TEXT("Vertex Factory by Shader Frequency"), Session)] + SVerticalBox::Slot().AutoHeight()[MakeTable<FVertexFactoryByShaderTypeModel>(TEXT("Vertex Factory by Shader Type"), Session)] + SVerticalBox::Slot().AutoHeight()[MakeTable<FMaterialStatModel>(TEXT("Materials"), Session)] ] ] ]
80 Иначе
82   Операция — ChildSlot [ SNew(STextBlock).Text(NSLOCTEXT("ShaderAudit", "PickFileHint", "Load a shader file first.")) ]
```

<a id="sym-159798"></a>

## SInspectShaderSessionWidget::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SInspectShaderSessionWidget.h, строка 13 · function

```
SInspectShaderSessionWidget::SLATE_BEGIN_ARGS(SInspectShaderSessionWidget)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-159799"></a>

## SInspectShaderSessionWidget::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SInspectShaderSessionWidget.h, строка 14 · prototype

```
SInspectShaderSessionWidget::SLATE_ARGUMENT(TSharedPtr<FShaderAuditSession>,Session)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-159800"></a>

## SInspectShaderSessionWidget::SetSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SInspectShaderSessionWidget.h, строка 18 · prototype

```
void SInspectShaderSessionWidget::SetSession(TSharedPtr<FShaderAuditSession> InSession)
```

[Разбор связанной реализации](symbols-0160.md#sym-159796)

<a id="sym-159801"></a>

## SInspectShaderSessionWidget::RebuildFromSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SInspectShaderSessionWidget.h, строка 21 · prototype

```
void SInspectShaderSessionWidget::RebuildFromSession()
```

[Разбор связанной реализации](symbols-0160.md#sym-159797)

<a id="sym-159802"></a>

## FMaterialDiffNode::FMaterialDiffNode

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 46 · function

```
FMaterialDiffNode::FMaterialDiffNode(const FString & InParentMaterial,const FString & InAssetPath,EAssetDiffStatus InStatus,int32 InShadersA,int32 InShadersB,int32 InDelta)
```

AST · строки 46–54

```
47 Инициализирует — : ParentMaterialPath(InParentMaterial), FullMaterialPath(InAssetPath), Status(InStatus), ShadersA(InShadersA), ShadersB(InShadersB), Delta(InDelta)
53 Пустое тело функции.
```

<a id="sym-159803"></a>

## GetShortName

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 59 · function

```
FString GetShortName(const FString & Path)
```

AST · строки 59–64

```
61 Объявляет — FString Name = FPackageName::ObjectPathToObjectName(Path);
62 Вызывает Name.RemoveFromEnd(TEXT("'"))
63 Возвращает Name
```

<a id="sym-159804"></a>

## SMaterialDiffRow::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 69 · function

```
SMaterialDiffRow::SLATE_BEGIN_ARGS(SMaterialDiffRow)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-159805"></a>

## SMaterialDiffRow::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 70 · function

```
SMaterialDiffRow::SLATE_ARGUMENT(FMaterialDiffNodePtr,Item)
```

Границы Ctags · строки 70–83

```
76 Записывает в Item значение InArgs._Item
77 Записывает в OnNavigate значение InArgs._OnNavigate
79 Вызывает SMultiColumnTableRow<FMaterialDiffNodePtr>::Construct( SMultiColumnTableRow<FMaterialDiffNodePtr>::FArguments() .Padding(FMargin(6.0f, 2.0f)), InOwnerTableView)
```

<a id="sym-159806"></a>

## SMaterialDiffRow::GenerateWidgetForColumn

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 85 · function

```
TSharedRef<SWidget> SMaterialDiffRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 85–208

```
87 Если (ColumnName == ColumnId_Status)
89   Объявляет — FLinearColor SwatchColor;
90   Выбор ветви — switch (Item->Status)
92     Ветка EAssetDiffStatus::New
92       Записывает в SwatchColor значение FLinearColor(0.9f, 0.3f, 0.2f)
92       Выходит из ближайшего цикла или switch — break;
93     Ветка EAssetDiffStatus::Removed
93       Записывает в SwatchColor значение FLinearColor(0.3f, 0.8f, 0.3f)
93       Выходит из ближайшего цикла или switch — break;
94     Ветка EAssetDiffStatus::Changed
94       Записывает в SwatchColor значение FLinearColor(0.9f, 0.75f, 0.2f)
94       Выходит из ближайшего цикла или switch — break;
95     Ветка default
95       Записывает в SwatchColor значение FLinearColor(0.5f, 0.5f, 0.5f)
95       Выходит из ближайшего цикла или switch — break;
98   Объявляет — auto StatusToText = [](EAssetDiffStatus InStatus) -> FText { switch (InStatus) { case EAssetDiffStatus::Changed: return FText::FromString(TEXT("Changed")); case EAssetDiffStatus::New: return FText::FromString(TEXT("New")); case EAssetDiffStatus::Removed: return FText::FromString(TEXT("Removed")); case EAssetDiffStatus::Same: default: return FText::FromString(TEXT("Same")); } };
110   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth().VAlign(VAlign_Center).Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("WhiteBrush")) .DesiredSizeOverride(FVector2D(8.0f, 8.0f)) .ColorAndOpacity(SwatchColor) ] + SHorizontalBox::Slot() .AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(StatusToText(Item->Status)) ]
126 Если (ColumnName == ColumnId_Parent)
128   Объявляет — const FString ShortParent = GetShortName(Item->ParentMaterialPath);
129   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth().VAlign(VAlign_Center).Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) .DesiredSizeOverride(FVector2D(12.0f, 12.0f)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth().VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(FText::FromString(ShortParent)) .ToolTipText(FText::FromString(Item->ParentMaterialPath)) .OnNavigate_Lambda([this]() { NavigateToAsset(Item->ParentMaterialPath); }) ]
151 Если (ColumnName == ColumnId_Asset)
153   Объявляет — const FString ShortAsset = GetShortName(Item->FullMaterialPath);
154   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth().VAlign(VAlign_Center).Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.BrowseContent")) .DesiredSizeOverride(FVector2D(12.0f, 12.0f)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth().VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(FText::FromString(ShortAsset)) .ToolTipText(FText::FromString(Item->FullMaterialPath)) .OnNavigate_Lambda([this]() { NavigateToAsset(Item->FullMaterialPath); }) ]
176 Если (ColumnName == ColumnId_B1)
178   Возвращает SNew(STextBlock).Text(FText::AsNumber(Item->ShadersA))
181 Если (ColumnName == ColumnId_B2)
183   Возвращает SNew(STextBlock).Text(FText::AsNumber(Item->ShadersB))
186 Если (ColumnName == ColumnId_Delta)
188   Объявляет — FString DeltaStr = (Item->Delta > 0) ? FString::Printf(TEXT("+%d"), Item->Delta) : FText::AsNumber(Item->Delta).ToString();
192   Объявляет — FSlateColor DeltaColor = FSlateColor::UseForeground();
193   Если (Item->Delta > 0)
195     Записывает в DeltaColor значение FSlateColor(FLinearColor(1.0f, 0.3f, 0.3f))
197   Иначе
197     Если (Item->Delta < 0)
199       Записывает в DeltaColor значение FSlateColor(FLinearColor(0.3f, 1.0f, 0.3f))
202   Возвращает SNew(STextBlock) .Text(FText::FromString(DeltaStr)) .ColorAndOpacity(DeltaColor)
207 Возвращает SNullWidget::NullWidget
```

<a id="sym-159807"></a>

## SMaterialDiffRow::GenerateWidgetForColumn::__anond9c17f810102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 99 · function

```
FText SMaterialDiffRow::GenerateWidgetForColumn::__anond9c17f810102(EAssetDiffStatus InStatus)
```

Лямбда AST · строки 99–108

```
98 Захват лямбды — []
100 Выбор ветви — switch (InStatus)
102   Ветка EAssetDiffStatus::Changed
102     Возвращает FText::FromString(TEXT("Changed"))
103   Ветка EAssetDiffStatus::New
103     Возвращает FText::FromString(TEXT("New"))
104   Ветка EAssetDiffStatus::Removed
104     Возвращает FText::FromString(TEXT("Removed"))
105   Ветка EAssetDiffStatus::Same
106   Ветка default
106     Возвращает FText::FromString(TEXT("Same"))
```

<a id="sym-159808"></a>

## SMaterialDiffRow::GenerateWidgetForColumn::__anond9c17f810202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 145 · function

```
SMaterialDiffRow::GenerateWidgetForColumn::__anond9c17f810202()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
146 Вызывает NavigateToAsset(Item->ParentMaterialPath)
```

<a id="sym-159809"></a>

## SMaterialDiffRow::GenerateWidgetForColumn::__anond9c17f810302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 170 · function

```
SMaterialDiffRow::GenerateWidgetForColumn::__anond9c17f810302()
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Вызывает NavigateToAsset(Item->FullMaterialPath)
```

<a id="sym-159810"></a>

## SMaterialDiffRow::NavigateToAsset

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 214 · function

```
void SMaterialDiffRow::NavigateToAsset(const FString & AssetPath) const
```

AST · строки 214–218

```
216 Объявляет — const bool bCtrlDown = FSlateApplication::Get().GetModifierKeys().IsControlDown();
217 Вызывает OnNavigate.ExecuteIfBound(AssetPath, bCtrlDown)
```

<a id="sym-159811"></a>

## BuildMaterialIndex

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 222 · function

```
void BuildMaterialIndex(const FShaderAuditSession & Session,TSet<FString> & OutPaths,TMap<FString,int32> & OutShaderCounts)
```

AST · строки 222–232

```
227 Перебор — for (const FShaderAuditSession::FUniqueMaterial& Mat : Session.UniqueMaterials)
229   Вызывает OutPaths.Add(Mat.Path)
230   Вызывает OutShaderCounts.Add(Mat.Path, Mat.ShaderIndices.Num())
```

<a id="sym-159812"></a>

## BuildParentIndex

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 235 · function

```
void BuildParentIndex(const FShaderAuditSession & Session,TMap<FString,FString> & OutParentMap)
```

AST · строки 235–250

```
239 Перебор — for (const FShaderAuditSession::FUniqueMaterial& Mat : Session.UniqueMaterials)
241   Если (Mat.PackageIndex != INDEX_NONE)
243     Объявляет — const int32 ParentPkgIdx = Session.MaterialPackages[Mat.PackageIndex].ParentIndex;
244     Если (ParentPkgIdx != INDEX_NONE)
246       Вызывает OutParentMap.Add(Mat.Path, Session.MaterialPackages[ParentPkgIdx].PackagePath)
```

<a id="sym-159813"></a>

## DiffSessionData

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 252 · function

```
void DiffSessionData(FShaderAuditSession * InSessionA,FShaderAuditSession * InSessionB,TArray<FMaterialDiffNodePtr> & OutItems)
```

AST · строки 252–316

```
257 Вызывает OutItems.Reset()
259 Если (!InSessionA || !InSessionB)
261   Завершает вызов без значения
264 Объявляет — TSet<FString> PathsA, PathsB;
265 Объявляет — TMap<FString, int32> CountsA, CountsB;
266 Вызывает BuildMaterialIndex(*InSessionA, PathsA, CountsA)
267 Вызывает BuildMaterialIndex(*InSessionB, PathsB, CountsB)
270 Объявляет — TMap<FString, FString> ParentsA, ParentsB;
271 Вызывает BuildParentIndex(*InSessionA, ParentsA)
272 Вызывает BuildParentIndex(*InSessionB, ParentsB)
276 Объявляет — auto FindParent = [&ParentsA, &ParentsB](const FString& AssetPath) -> FString { if (const FString* Found = ParentsB.Find(AssetPath)) { return *Found; } if (const FString* Found = ParentsA.Find(AssetPath)) { return *Found; } return TEXT("N/A"); };
290 Перебор — for (const FString& Path : PathsB)
292   Если (!PathsA.Contains(Path))
294     Объявляет — const int32 NumShaders = CountsB.FindRef(Path);
295     Вызывает OutItems.Add(MakeShared<FMaterialDiffNode>(FindParent(Path), Path, EAssetDiffStatus::New, 0, NumShaders, NumShaders))
300 Перебор — for (const FString& Path : PathsA)
302   Если (!PathsB.Contains(Path))
304     Объявляет — const int32 NumShaders = CountsA.FindRef(Path);
305     Вызывает OutItems.Add(MakeShared<FMaterialDiffNode>(FindParent(Path), Path, EAssetDiffStatus::Removed, NumShaders, 0, -NumShaders))
307   Иначе
310     Объявляет — const int32 NumShadersA = CountsA.FindRef(Path);
311     Объявляет — const int32 NumShadersB = CountsB.FindRef(Path);
312     Объявляет — const EAssetDiffStatus Status = (NumShadersA != NumShadersB) ? EAssetDiffStatus::Changed : EAssetDiffStatus::Same;
313     Вызывает OutItems.Add(MakeShared<FMaterialDiffNode>(FindParent(Path), Path, Status, NumShadersA, NumShadersB, NumShadersB - NumShadersA))
```

<a id="sym-159814"></a>

## DiffSessionData::__anond9c17f810402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 277 · function

```
FString DiffSessionData::__anond9c17f810402(const FString& AssetPath)
```

Лямбда AST · строки 277–287

```
276 Захват лямбды — [&ParentsA, &ParentsB]
278 Если (const FString* Found = ParentsB.Find(AssetPath))
280   Возвращает *Found
282 Если (const FString* Found = ParentsA.Find(AssetPath))
284   Возвращает *Found
286 Возвращает TEXT("N/A")
```

<a id="sym-159815"></a>

## SMaterialDiffTable::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 318 · function

```
void SMaterialDiffTable::Construct(const FArguments & InArgs)
```

AST · строки 318–485

```
320 Записывает в SessionA значение InArgs._SessionA
321 Записывает в SessionB значение InArgs._SessionB
322 Записывает в OnNavigateToAssetHook значение InArgs._OnNavigateToAsset
324 Вызывает DiffSessionData(SessionA.Get(), SessionB.Get(), Items)
326 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight().Padding(2.0f) [ SNew(SSearchBox) .HintText(NSLOCTEXT("MaterialDiff", "FilterHint", "Filter by asset path or material name...")) .OnTextChanged(this, &SMaterialDiffTable::OnFilterTextChanged) ] + SVerticalBox::Slot() .AutoHeight().Padding(2.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth().Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowNew ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bShowNew = (NewState == ECheckBoxState::Checked); RefreshFilteredItems(); }) [SNew(STextBlock).Text(NSLOCTEXT("MaterialDiff", "FilterNew", "New"))] ] + SHorizontalBox::Slot() .AutoWidth().Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowRemoved ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bShowRemoved = (NewState == ECheckBoxState::Checked); RefreshFilteredItems(); }) [SNew(STextBlock).Text(NSLOCTEXT("MaterialDiff", "FilterRemoved", "Removed"))] ] + SHorizontalBox::Slot() .AutoWidth().Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowChanged ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bShowChanged = (NewState == ECheckBoxState::Checked); RefreshFilteredItems(); }) [SNew(STextBlock).Text(NSLOCTEXT("MaterialDiff", "FilterChanged", "Changed"))] ] + SHorizontalBox::Slot() .AutoWidth().Padding(0.0f, 0.0f, 12.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return bShowSame ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bShowSame = (NewState == ECheckBoxState::Checked); RefreshFilteredItems(); }) [SNew(STextBlock).Text(NSLOCTEXT("MaterialDiff", "FilterSame", "Same"))] ] + SHorizontalBox::Slot() .AutoWidth().Padding(24.0f, 0.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth().VAlign(VAlign_Center).Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock).Text(NSLOCTEXT("MaterialDiff", "MinDeltaLabel", "Min Delta:")) ] + SHorizontalBox::Slot() .AutoWidth().VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(60.0f) [ SNew(SSpinBox<int32>) .MinValue(0) .MaxValue(9999) .Value_Lambda([this]() { return MinDeltaThreshold; }) .OnValueChanged_Lambda([this](int32 NewValue) { MinDeltaThreshold = NewValue; RefreshFilteredItems(); }) ] ] ] + SHorizontalBox::Slot() .AutoWidth().Padding(12.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(NSLOCTEXT("MaterialDiff", "RegressionPreset", "Regressions")) .ToolTipText(NSLOCTEXT("MaterialDiff", "RegressionPresetTooltip", "Show only New and Changed rows, sorted by Delta descending.")) .OnClicked_Lambda([this]() -> FReply { ApplyRegressionPreset(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth().Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(NSLOCTEXT("MaterialDiff", "ExportCSV", "Export CSV")) .ToolTipText(NSLOCTEXT("MaterialDiff", "ExportCSVTooltip", "Export the currently filtered rows to a CSV file.")) .OnClicked_Lambda([this]() -> FReply { ExportFilteredItemsToCSV(); return FReply::Handled(); }) ] ] + SVerticalBox::Slot() .AutoHeight().Padding(2.0f) [ SAssignNew(SummaryText, STextBlock) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ListView, SListView<FMaterialDiffNodePtr>) .ListItemsSource(&FilteredItems) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SMaterialDiffTable::OnGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ColumnId_Status) .DefaultLabel(FText::FromString(TEXT("Status"))) .ManualWidth(80.0f) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute<EColumnSortMode::Type>::FGetter::CreateSP(this, &SMaterialDiffTable::GetSortModeForColumn, ColumnId_Status))) .OnSort(FOnSortModeChanged::CreateSP(this, &SMaterialDiffTable::OnSortColumnHeader)) + SHeaderRow::Column(ColumnId_Parent) .DefaultLabel(FText::FromString(TEXT("Parent"))) .FillWidth(1.0f) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute<EColumnSortMode::Type>::FGetter::CreateSP(this, &SMaterialDiffTable::GetSortModeForColumn, ColumnId_Parent))) .OnSort(FOnSortModeChanged::CreateSP(this, &SMaterialDiffTable::OnSortColumnHeader)) + SHeaderRow::Column(ColumnId_Asset) .DefaultLabel(FText::FromString(TEXT("Asset"))) .FillWidth(1.0f) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute<EColumnSortMode::Type>::FGetter::CreateSP(this, &SMaterialDiffTable::GetSortModeForColumn, ColumnId_Asset))) .OnSort(FOnSortModeChanged::CreateSP(this, &SMaterialDiffTable::OnSortColumnHeader)) + SHeaderRow::Column(ColumnId_B1) .HeaderContent() [ SAssignNew(HeaderB1Text, STextBlock).Text(FText::FromString(TEXT("Build One"))) ] .ManualWidth(110.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute<EColumnSortMode::Type>::FGetter::CreateSP(this, &SMaterialDiffTable::GetSortModeForColumn, ColumnId_B1))) .OnSort(FOnSortModeChanged::CreateSP(this, &SMaterialDiffTable::OnSortColumnHeader)) + SHeaderRow::Column(ColumnId_B2) .HeaderContent() [ SAssignNew(HeaderB2Text, STextBlock).Text(FText::FromString(TEXT("Build Two"))) ] .ManualWidth(110.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute<EColumnSortMode::Type>::FGetter::CreateSP(this, &SMaterialDiffTable::GetSortModeForColumn, ColumnId_B2))) .OnSort(FOnSortModeChanged::CreateSP(this, &SMaterialDiffTable::OnSortColumnHeader)) + SHeaderRow::Column(ColumnId_Delta) .HeaderContent() [ SAssignNew(HeaderDeltaText, STextBlock).Text(FText::FromString(TEXT("Delta"))) ] .ManualWidth(100.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .SortMode(TAttribute<EColumnSortMode::Type>::Create(TAttribute<EColumnSortMode::Type>::FGetter::CreateSP(this, &SMaterialDiffTable::GetSortModeForColumn, ColumnId_Delta))) .OnSort(FOnSortModeChanged::CreateSP(this, &SMaterialDiffTable::OnSortColumnHeader)) ) ] ]
484 Вызывает RefreshFilteredItems()
```

<a id="sym-159816"></a>

## SMaterialDiffTable::Construct::__anond9c17f810502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 344 · function

```
SMaterialDiffTable::Construct::__anond9c17f810502()
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [this]
344 Возвращает bShowNew ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-159817"></a>

## SMaterialDiffTable::Construct::__anond9c17f810602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 345 · function

```
SMaterialDiffTable::Construct::__anond9c17f810602(ECheckBoxState NewState)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — [this]
345 Записывает в bShowNew значение (NewState == ECheckBoxState::Checked)
345 Вызывает RefreshFilteredItems()
```

<a id="sym-159818"></a>

## SMaterialDiffTable::Construct::__anond9c17f810702

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 352 · function

```
SMaterialDiffTable::Construct::__anond9c17f810702()
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [this]
352 Возвращает bShowRemoved ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-159819"></a>

## SMaterialDiffTable::Construct::__anond9c17f810802

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 353 · function

```
SMaterialDiffTable::Construct::__anond9c17f810802(ECheckBoxState NewState)
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [this]
353 Записывает в bShowRemoved значение (NewState == ECheckBoxState::Checked)
353 Вызывает RefreshFilteredItems()
```

<a id="sym-159820"></a>

## SMaterialDiffTable::Construct::__anond9c17f810902

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 360 · function

```
SMaterialDiffTable::Construct::__anond9c17f810902()
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — [this]
360 Возвращает bShowChanged ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-159821"></a>

## SMaterialDiffTable::Construct::__anond9c17f810a02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 361 · function

```
SMaterialDiffTable::Construct::__anond9c17f810a02(ECheckBoxState NewState)
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [this]
361 Записывает в bShowChanged значение (NewState == ECheckBoxState::Checked)
361 Вызывает RefreshFilteredItems()
```

<a id="sym-159822"></a>

## SMaterialDiffTable::Construct::__anond9c17f810b02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 368 · function

```
SMaterialDiffTable::Construct::__anond9c17f810b02()
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — [this]
368 Возвращает bShowSame ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-159823"></a>

## SMaterialDiffTable::Construct::__anond9c17f810c02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 369 · function

```
SMaterialDiffTable::Construct::__anond9c17f810c02(ECheckBoxState NewState)
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [this]
369 Записывает в bShowSame значение (NewState == ECheckBoxState::Checked)
369 Вызывает RefreshFilteredItems()
```

<a id="sym-159824"></a>

## SMaterialDiffTable::Construct::__anond9c17f810d02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 390 · function

```
SMaterialDiffTable::Construct::__anond9c17f810d02()
```

Лямбда AST · строки 390–390

```
390 Захват лямбды — [this]
390 Возвращает MinDeltaThreshold
```

<a id="sym-159825"></a>

## SMaterialDiffTable::Construct::__anond9c17f810e02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 391 · function

```
SMaterialDiffTable::Construct::__anond9c17f810e02(int32 NewValue)
```

Лямбда AST · строки 391–391

```
391 Захват лямбды — [this]
391 Записывает в MinDeltaThreshold значение NewValue
391 Вызывает RefreshFilteredItems()
```

<a id="sym-159826"></a>

## SMaterialDiffTable::Construct::__anond9c17f810f02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 402 · function

```
FReply SMaterialDiffTable::Construct::__anond9c17f810f02()
```

Лямбда AST · строки 402–405

```
401 Захват лямбды — [this]
403 Вызывает ApplyRegressionPreset()
404 Возвращает FReply::Handled()
```

<a id="sym-159827"></a>

## SMaterialDiffTable::Construct::__anond9c17f811002

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 414 · function

```
FReply SMaterialDiffTable::Construct::__anond9c17f811002()
```

Лямбда AST · строки 414–417

```
413 Захват лямбды — [this]
415 Вызывает ExportFilteredItemsToCSV()
416 Возвращает FReply::Handled()
```

<a id="sym-159828"></a>

## SMaterialDiffTable::DiffSessions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 487 · function

```
void SMaterialDiffTable::DiffSessions(TSharedPtr<FShaderAuditSession> InSessionA,TSharedPtr<FShaderAuditSession> InSessionB)
```

AST · строки 487–493

```
489 Записывает в SessionA значение InSessionA
490 Записывает в SessionB значение InSessionB
491 Вызывает DiffSessionData(SessionA.Get(), SessionB.Get(), Items)
492 Вызывает RefreshFilteredItems()
```

<a id="sym-159829"></a>

## SMaterialDiffTable::OnGenerateRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 495 · function

```
TSharedRef<ITableRow> SMaterialDiffTable::OnGenerateRow(FMaterialDiffNodePtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 495–500

```
497 Возвращает SNew(SMaterialDiffRow, OwnerTable) .Item(InItem) .OnNavigate(OnNavigateToAssetHook)
```

<a id="sym-159830"></a>

## SMaterialDiffTable::OnFilterTextChanged

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 502 · function

```
void SMaterialDiffTable::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 502–506

```
504 Записывает в FilterText значение InFilterText
505 Вызывает RefreshFilteredItems()
```

<a id="sym-159831"></a>

## SMaterialDiffTable::RefreshFilteredItems

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 508 · function

```
void SMaterialDiffTable::RefreshFilteredItems()
```

AST · строки 508–615

```
510 Вызывает FilteredItems.Reset()
512 Объявляет — const FString FilterString = FilterText.ToString();
514 Объявляет — int32 TotalShadersA = 0;
515 Объявляет — int32 TotalShadersB = 0;
516 Объявляет — int32 TotalDelta = 0;
517 Объявляет — int32 CountNew = 0;
518 Объявляет — int32 CountRemoved = 0;
519 Объявляет — int32 CountChanged = 0;
520 Объявляет — int32 CountSame = 0;
522 Перебор — for (const FMaterialDiffNodePtr& Item : Items)
525   Если (!FilterString.IsEmpty() && !Item->FullMaterialPath.Contains(FilterString))
527     Переходит к следующей итерации — continue;
531   Выбор ветви — switch (Item->Status)
533     Ветка EAssetDiffStatus::New
533       Если (!bShowNew)
533         Переходит к следующей итерации — continue;
533       Операция — CountNew++
533       Выходит из ближайшего цикла или switch — break;
534     Ветка EAssetDiffStatus::Removed
534       Если (!bShowRemoved)
534         Переходит к следующей итерации — continue;
534       Операция — CountRemoved++
534       Выходит из ближайшего цикла или switch — break;
535     Ветка EAssetDiffStatus::Changed
535       Если (!bShowChanged)
535         Переходит к следующей итерации — continue;
535       Операция — CountChanged++
535       Выходит из ближайшего цикла или switch — break;
536     Ветка EAssetDiffStatus::Same
536       Если (!bShowSame)
536         Переходит к следующей итерации — continue;
536       Операция — CountSame++
536       Выходит из ближайшего цикла или switch — break;
540   Если (MinDeltaThreshold > 0 && FMath::Abs(Item->Delta) < MinDeltaThreshold)
542     Переходит к следующей итерации — continue;
545   Вызывает FilteredItems.Add(Item)
547   Обновляет TotalShadersA операцией += с Item->ShadersA
548   Обновляет TotalShadersB операцией += с Item->ShadersB
549   Обновляет TotalDelta операцией += с Item->Delta
553 Если (SortMode != EColumnSortMode::None && !SortColumn.IsNone())
555   Объявляет — const bool bAscending = (SortMode == EColumnSortMode::Ascending);
556   Вызывает Algo::Sort(FilteredItems, [this, bAscending](const FMaterialDiffNodePtr& A, const FMaterialDiffNodePtr& B) -> bool { int32 Cmp = 0; if (SortColumn == ColumnId_Status) { Cmp = static_cast<int32>(A->Status) - static_cast<int32>(B->Status); } else if (SortColumn == ColumnId_Parent) { Cmp = A->ParentMaterialPath.Compare(B->ParentMaterialPath, ESearchCase::IgnoreCase); } else if (SortColumn == ColumnId_Asset) { Cmp = A->FullMaterialPath.Compare(B->FullMaterialPath, ESearchCase::IgnoreCase); } else if (SortColumn == ColumnId_B1) { Cmp = A->ShadersA - B->ShadersA; } else if (SortColumn == ColumnId_B2) { Cmp = A->ShadersB - B->ShadersB; } else if (SortColumn == ColumnId_Delta) { Cmp = A->Delta - B->Delta; } return bAscending ? (Cmp < 0) : (Cmp > 0); })
588 Вызывает SummaryText->SetText(FText::Format( NSLOCTEXT("MaterialDiff", "SummaryWithStatus", "Rows: {0}  (New: {4}  Removed: {5}  Changed: {6}  Same: {7})"), FText::AsNumber(FilteredItems.Num()), FText::AsNumber(TotalShadersA), FText::AsNumber(TotalShadersB), FText::AsNumber(TotalDelta), FText::AsNumber(CountNew), FText::AsNumber(CountRemoved), FText::AsNumber(CountChanged), FText::AsNumber(CountSame)))
601 Вызывает HeaderB1Text->SetText(FText::Format( NSLOCTEXT("MaterialDiff", "HeaderB1", "Build One ({0})"), FText::AsNumber(TotalShadersA)))
605 Вызывает HeaderB2Text->SetText(FText::Format( NSLOCTEXT("MaterialDiff", "HeaderB2", "Build Two ({0})"), FText::AsNumber(TotalShadersB)))
609 Объявляет — FString DeltaHeaderStr = (TotalDelta >= 0) ? FString::Printf(TEXT("Delta (+%d)"), TotalDelta) : FString::Printf(TEXT("Delta (%d)"), TotalDelta);
612 Вызывает HeaderDeltaText->SetText(FText::FromString(DeltaHeaderStr))
614 Вызывает ListView->RequestListRefresh()
```

<a id="sym-159832"></a>

## SMaterialDiffTable::RefreshFilteredItems::__anond9c17f811102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 557 · function

```
bool SMaterialDiffTable::RefreshFilteredItems::__anond9c17f811102(const FMaterialDiffNodePtr& A, const FMaterialDiffNodePtr& B)
```

Лямбда AST · строки 557–584

```
556 Захват лямбды — [this, bAscending]
558 Объявляет — int32 Cmp = 0;
559 Если (SortColumn == ColumnId_Status)
561   Записывает в Cmp значение static_cast<int32>(A->Status) - static_cast<int32>(B->Status)
563 Иначе
563   Если (SortColumn == ColumnId_Parent)
565     Записывает в Cmp значение A->ParentMaterialPath.Compare(B->ParentMaterialPath, ESearchCase::IgnoreCase)
567   Иначе
567     Если (SortColumn == ColumnId_Asset)
569       Записывает в Cmp значение A->FullMaterialPath.Compare(B->FullMaterialPath, ESearchCase::IgnoreCase)
571     Иначе
571       Если (SortColumn == ColumnId_B1)
573         Записывает в Cmp значение A->ShadersA - B->ShadersA
575       Иначе
575         Если (SortColumn == ColumnId_B2)
577           Записывает в Cmp значение A->ShadersB - B->ShadersB
579         Иначе
579           Если (SortColumn == ColumnId_Delta)
581             Записывает в Cmp значение A->Delta - B->Delta
583 Возвращает bAscending ? (Cmp < 0) : (Cmp > 0)
```

<a id="sym-159833"></a>

## SMaterialDiffTable::OnSortColumnHeader

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 617 · function

```
void SMaterialDiffTable::OnSortColumnHeader(EColumnSortPriority::Type Priority,const FName & Column,EColumnSortMode::Type NewSortMode)
```

AST · строки 617–638

```
619 Если (SortColumn == Column)
622   Если (SortMode == EColumnSortMode::Ascending)
624     Записывает в SortMode значение EColumnSortMode::Descending
626   Иначе
628     Записывает в SortMode значение EColumnSortMode::None
629     Записывает в SortColumn значение NAME_None
632 Иначе
634   Записывает в SortColumn значение Column
635   Записывает в SortMode значение EColumnSortMode::Ascending
637 Вызывает RefreshFilteredItems()
```

<a id="sym-159834"></a>

## SMaterialDiffTable::GetSortModeForColumn

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 640 · function

```
EColumnSortMode::Type SMaterialDiffTable::GetSortModeForColumn(FName Column) const
```

AST · строки 640–647

```
642 Если (Column == SortColumn)
644   Возвращает SortMode
646 Возвращает EColumnSortMode::None
```

<a id="sym-159835"></a>

## SMaterialDiffTable::ApplyRegressionPreset

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 649 · function

```
void SMaterialDiffTable::ApplyRegressionPreset()
```

AST · строки 649–658

```
651 Записывает в bShowNew значение true
652 Записывает в bShowRemoved значение false
653 Записывает в bShowChanged значение true
654 Записывает в bShowSame значение false
655 Записывает в SortColumn значение ColumnId_Delta
656 Записывает в SortMode значение EColumnSortMode::Descending
657 Вызывает RefreshFilteredItems()
```

<a id="sym-159836"></a>

## SMaterialDiffTable::ExportFilteredItemsToCSV

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 660 · function

```
void SMaterialDiffTable::ExportFilteredItemsToCSV()
```

AST · строки 660–714

```
662 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
663 Если (!DesktopPlatform)
665   Завершает вызов без значения
668 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
670 Объявляет — TArray<FString> OutFilePaths;
671 Вызывает DesktopPlatform->SaveFileDialog( ParentWindowHandle, TEXT("Export Material Diff to CSV"), FPaths::ProjectSavedDir(), TEXT("MaterialDiff.csv"), TEXT("CSV Files (*.csv)|*.csv"), 0, OutFilePaths)
680 Если (OutFilePaths.Num() == 0)
682   Завершает вызов без значения
685 Объявляет — const FString& FilePath = OutFilePaths[0];
687 Объявляет — auto StatusToString = [](EAssetDiffStatus InStatus) -> FString { switch (InStatus) { case EAssetDiffStatus::New: return TEXT("New"); case EAssetDiffStatus::Removed: return TEXT("Removed"); case EAssetDiffStatus::Changed: return TEXT("Changed"); case EAssetDiffStatus::Same: default: return TEXT("Same"); } };
699 Объявляет — FString CSV;
700 Обновляет CSV операцией += с TEXT("Status,Parent,Asset,Build One,Build Two,Delta\n")
702 Перебор — for (const FMaterialDiffNodePtr& Item : FilteredItems)
704   Обновляет CSV операцией += с FString::Printf(TEXT("%s,\"%s\",\"%s\",%d,%d,%d\n"), *StatusToString(Item->Status), *Item->ParentMaterialPath, *Item->FullMaterialPath, Item->ShadersA, Item->ShadersB, Item->Delta)
713 Вызывает FFileHelper::SaveStringToFile(CSV, *FilePath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
```

<a id="sym-159837"></a>

## SMaterialDiffTable::ExportFilteredItemsToCSV::__anond9c17f811202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SMaterialDiffTable.cpp, строка 688 · function

```
FString SMaterialDiffTable::ExportFilteredItemsToCSV::__anond9c17f811202(EAssetDiffStatus InStatus)
```

Лямбда AST · строки 688–697

```
687 Захват лямбды — []
689 Выбор ветви — switch (InStatus)
691   Ветка EAssetDiffStatus::New
691     Возвращает TEXT("New")
692   Ветка EAssetDiffStatus::Removed
692     Возвращает TEXT("Removed")
693   Ветка EAssetDiffStatus::Changed
693     Возвращает TEXT("Changed")
694   Ветка EAssetDiffStatus::Same
695   Ветка default
695     Возвращает TEXT("Same")
```

<a id="sym-159838"></a>

## SNasBrowserRow::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 35 · function

```
SNasBrowserRow::SLATE_BEGIN_ARGS(SNasBrowserRow)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-159839"></a>

## SNasBrowserRow::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 36 · function

```
SNasBrowserRow::SLATE_ARGUMENT(TSharedPtr<FNasBrowserItem>,Item)
```

Границы Ctags · строки 36–53

```
46 Записывает в Item значение InArgs._Item
47 Записывает в OnClearCache значение InArgs._OnClearCache
48 Записывает в OnLoad значение InArgs._OnLoad
49 Записывает в WeakPanel значение InArgs._OwnerPanel
50 Записывает в GroupKey значение InArgs._GroupKey
51 Записывает в FormatKey значение InArgs._FormatKey
52 Вызывает SMultiColumnTableRow::Construct(SMultiColumnTableRow::FArguments().Padding(FMargin(4.f, 2.f)), OwnerTable)
```

<a id="sym-159840"></a>

## SNasBrowserRow::GenerateWidgetForColumn

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 54 · function

```
TSharedRef<SWidget> SNasBrowserRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 54–323

```
56 Если (!Item.IsValid())
58   Возвращает SNullWidget::NullWidget
61 Объявляет — const bool bIsHeader = Item->Type == FNasBrowserItem::EType::GroupHeader;
64 Если (InColumnName == TEXT("Branch"))
66   Если (bIsHeader && Item->Group.IsValid())
68     Возвращает SNew(STextBlock) .Text(FText::FromString(Item->Group->Branch)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10))
72   Возвращает SNullWidget::NullWidget
76 Если (InColumnName == TEXT("CL"))
78   Если (bIsHeader && Item->Group.IsValid())
80     Возвращает SNew(STextBlock) .Text(FText::AsNumber(Item->Group->CL)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10))
85   Возвращает SNullWidget::NullWidget
89 Если (InColumnName == TEXT("Formats"))
91   Если (bIsHeader && Item->Group.IsValid())
94     Объявляет — const int32 NumFormats = Item->Group->GetNumFormats();
95     Возвращает SNew(STextBlock) .Text(FText::Format( LOCTEXT("FormatCount", "   {0} format(s)"), FText::AsNumber(NumFormats)))
100   Иначе
100     Если (const FSessionFileInventory* Inv = Item->GetInventory())
104       Объявляет — const FString BaseKey = FNasBuildGroup::GetBaseFormatKey(Item->FormatKey);
105       Объявляет — FString DisplayFormatName = BaseKey;
106       Объявляет — int32 PipeIdx;
107       Если (DisplayFormatName.FindChar(TEXT('|'), PipeIdx))
109         Записывает в DisplayFormatName значение DisplayFormatName.Mid(PipeIdx + 1)
111       Объявляет — FText DisplayText = FText::FromString(DisplayFormatName);
113       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(20.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Text(DisplayText) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text_Lambda([GroupWeak = TWeakPtr<FNasBuildGroup>(Item->Group), FKey = FormatKey]() -> FText { auto Group = GroupWeak.Pin(); const FSessionFileInventory* LiveInv = Group ? Group->Formats.Find(FKey) : nullptr; if (!LiveInv || LiveInv->SHKTotalBytes <= 0) { return FText::GetEmpty(); } const int32 SHKCount = LiveInv->SHKFiles.Num(); const FString SHKSize = UE::ShaderAudit::Utils::FormatBytes(LiveInv->SHKTotalBytes); if (LiveInv->BytecodeTotalBytes > 0) { const FString BytecodeSize = UE::ShaderAudit::Utils::FormatBytes(LiveInv->BytecodeTotalBytes); return FText::FromString(FString::Printf(TEXT("%s shk (%d) + %s bytecode (%d)"), *SHKSize, SHKCount, *BytecodeSize, LiveInv->BytecodeFiles.Num())); } return FText::FromString(FString::Printf(TEXT("%s shk (%d)"), *SHKSize, SHKCount)); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Visibility(Inv->SHKTotalBytes > 0 ? EVisibility::Visible : EVisibility::Collapsed) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SCircularThrobber) .Radius(6.f) .NumPieces(4) .Period(0.75f) .Visibility_Lambda([PanelWeak = WeakPanel, GKey = GroupKey, FKey = FormatKey]() -> EVisibility { auto Panel = PanelWeak.Pin(); return (Panel && Panel->IsFormatPending(GKey, FKey)) ? EVisibility::Visible : EVisibility::Collapsed; }) ]
164   Возвращает SNullWidget::NullWidget
168 Если (InColumnName == TEXT("Date"))
170   Если (bIsHeader && Item->Group.IsValid())
173     Возвращает SNew(STextBlock) .Text_Lambda([GroupWeak = TWeakPtr<FNasBuildGroup>(Item->Group)]() -> FText { auto Group = GroupWeak.Pin(); if (!Group) { return FText::GetEmpty(); } FDateTime Best; for (const TPair<FString, FSessionFileInventory>& Pair : Group->Formats) { const FDateTime T = Pair.Value.GetMostRecentTime(); if (T > Best) { Best = T; } } if (Best == FDateTime()) { return FText::GetEmpty(); } return FText::AsDate(Best); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10))
189   Иначе
189     Если (const FSessionFileInventory* Inv = Item->GetInventory())
191       Возвращает SNew(STextBlock) .Text_Lambda([GroupWeak = TWeakPtr<FNasBuildGroup>(Item->Group), FKey = FormatKey]() -> FText { auto Group = GroupWeak.Pin(); const FSessionFileInventory* LiveInv = Group ? Group->Formats.Find(FKey) : nullptr; if (!LiveInv) { return FText::GetEmpty(); } const FDateTime T = LiveInv->GetMostRecentTime(); if (T == FDateTime()) { return FText::GetEmpty(); } return FText::AsDate(T); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .ColorAndOpacity(FSlateColor::UseSubduedForeground())
204   Возвращает SNullWidget::NullWidget
208 Если (InColumnName == TEXT("Status"))
210   Если (bIsHeader && Item->Group.IsValid())
213     Объявляет — const int32 NumCached = Item->Group->GetNumCachedFormats();
214     Объявляет — const int32 NumFormats = Item->Group->GetNumFormats();
215     Объявляет — const bool bHasCached = NumCached > 0;
216     Объявляет — const bool bAllCached = (NumCached == NumFormats);
217     Объявляет — FText StatusText;
218     Объявляет — FLinearColor StatusColor;
219     Если (bAllCached)
221       Записывает в StatusText значение LOCTEXT("StatusCached", "Cached")
222       Записывает в StatusColor значение FLinearColor::Green
224     Иначе
224       Если (bHasCached)
226         Записывает в StatusText значение LOCTEXT("StatusPartial", "Partial")
227         Записывает в StatusColor значение FLinearColor(0.8f, 0.7f, 0.2f)
229       Иначе
231         Записывает в StatusText значение LOCTEXT("StatusNAS", "NAS")
232         Записывает в StatusColor значение FSlateColor::UseForeground().GetSpecifiedColor()
234     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(StatusText) .ColorAndOpacity(FSlateColor(StatusColor)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(bHasCached ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("ClearCLTip", "Remove cached files for this CL")) .OnClicked_Lambda([this]() -> FReply { OnClearCache.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("ClearCLBtn", "X")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FLinearColor(0.8f, 0.2f, 0.2f)) ] ]
265   Иначе
265     Если (Item->GetInventory())
267       Объявляет — const bool bEntryCached = Item->IsCached();
269       Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("LoadEntryBtn", "Load")) .Visibility_Lambda([PanelWeak = WeakPanel, GKey = GroupKey, FKey = FormatKey]() -> EVisibility { auto Panel = PanelWeak.Pin(); return (Panel && !Panel->IsFormatPending(GKey, FKey)) ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked_Lambda([this]() -> FReply { OnLoad.ExecuteIfBound(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(bEntryCached ? LOCTEXT("EntryCached", "Cached") : LOCTEXT("EntryNAS", "NAS")) .ColorAndOpacity(bEntryCached ? FLinearColor::Green : FSlateColor::UseForeground()) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(0) .Visibility(bEntryCached ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("ClearEntryTip", "Remove this cached file")) .OnClicked_Lambda([this]() -> FReply { OnClearCache.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("ClearEntryBtn", "X")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FLinearColor(0.8f, 0.2f, 0.2f)) ] ]
319   Возвращает SNullWidget::NullWidget
322 Возвращает SNullWidget::NullWidget
```

<a id="sym-159841"></a>

## SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 128 · function

```
FText SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0102()
```

Лямбда AST · строки 128–143

```
127 Захват лямбды — [GroupWeak = TWeakPtr<FNasBuildGroup>(Item->Group), FKey = FormatKey]
129 Объявляет — auto Group = GroupWeak.Pin();
130 Объявляет — const FSessionFileInventory* LiveInv = Group ? Group->Formats.Find(FKey) : nullptr;
131 Если (!LiveInv || LiveInv->SHKTotalBytes <= 0)
131   Возвращает FText::GetEmpty()
133 Объявляет — const int32 SHKCount = LiveInv->SHKFiles.Num();
134 Объявляет — const FString SHKSize = UE::ShaderAudit::Utils::FormatBytes(LiveInv->SHKTotalBytes);
136 Если (LiveInv->BytecodeTotalBytes > 0)
138   Объявляет — const FString BytecodeSize = UE::ShaderAudit::Utils::FormatBytes(LiveInv->BytecodeTotalBytes);
139   Возвращает FText::FromString(FString::Printf(TEXT("%s shk (%d) + %s bytecode (%d)"), *SHKSize, SHKCount, *BytecodeSize, LiveInv->BytecodeFiles.Num()))
142 Возвращает FText::FromString(FString::Printf(TEXT("%s shk (%d)"), *SHKSize, SHKCount))
```

<a id="sym-159842"></a>

## SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 158 · function

```
EVisibility SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0202()
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [PanelWeak = WeakPanel, GKey = GroupKey, FKey = FormatKey]
159 Объявляет — auto Panel = PanelWeak.Pin();
160 Возвращает (Panel && Panel->IsFormatPending(GKey, FKey)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-159843"></a>

## SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 175 · function

```
FText SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0302()
```

Лямбда AST · строки 175–186

```
174 Захват лямбды — [GroupWeak = TWeakPtr<FNasBuildGroup>(Item->Group)]
176 Объявляет — auto Group = GroupWeak.Pin();
177 Если (!Group)
177   Возвращает FText::GetEmpty()
178 Объявляет — FDateTime Best;
179 Перебор — for (const TPair<FString, FSessionFileInventory>& Pair : Group->Formats)
181   Объявляет — const FDateTime T = Pair.Value.GetMostRecentTime();
182   Если (T > Best)
182     Записывает в Best значение T
184 Если (Best == FDateTime())
184   Возвращает FText::GetEmpty()
185 Возвращает FText::AsDate(Best)
```

<a id="sym-159844"></a>

## SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 193 · function

```
FText SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0402()
```

Лямбда AST · строки 193–200

```
192 Захват лямбды — [GroupWeak = TWeakPtr<FNasBuildGroup>(Item->Group), FKey = FormatKey]
194 Объявляет — auto Group = GroupWeak.Pin();
195 Объявляет — const FSessionFileInventory* LiveInv = Group ? Group->Formats.Find(FKey) : nullptr;
196 Если (!LiveInv)
196   Возвращает FText::GetEmpty()
197 Объявляет — const FDateTime T = LiveInv->GetMostRecentTime();
198 Если (T == FDateTime())
198   Возвращает FText::GetEmpty()
199 Возвращает FText::AsDate(T)
```

<a id="sym-159845"></a>

## SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 253 · function

```
FReply SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0502()
```

Лямбда AST · строки 253–256

```
252 Захват лямбды — [this]
254 Вызывает OnClearCache.ExecuteIfBound()
255 Возвращает FReply::Handled()
```

<a id="sym-159846"></a>

## SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 277 · function

```
EVisibility SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0602()
```

Лямбда AST · строки 277–280

```
276 Захват лямбды — [PanelWeak = WeakPanel, GKey = GroupKey, FKey = FormatKey]
278 Объявляет — auto Panel = PanelWeak.Pin();
279 Возвращает (Panel && !Panel->IsFormatPending(GKey, FKey)) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-159847"></a>

## SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0702

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 282 · function

```
FReply SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0702()
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [this]
283 Вызывает OnLoad.ExecuteIfBound()
284 Возвращает FReply::Handled()
```

<a id="sym-159848"></a>

## SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0802

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 307 · function

```
FReply SNasBrowserRow::GenerateWidgetForColumn::__anon0e1a4b8d0802()
```

Лямбда AST · строки 307–310

```
306 Захват лямбды — [this]
308 Вызывает OnClearCache.ExecuteIfBound()
309 Возвращает FReply::Handled()
```

<a id="sym-159849"></a>

## SNasSHKBrowserPanel::~SNasSHKBrowserPanel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 334 · function

```
SNasSHKBrowserPanel::~SNasSHKBrowserPanel()
```

AST · строки 334–340

```
336 Если (ScanCancelToken)
338   Вызывает ScanCancelToken->store(true, std::memory_order_relaxed)
```

<a id="sym-159850"></a>

## SNasSHKBrowserPanel::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 346 · function

```
void SNasSHKBrowserPanel::Construct(const FArguments & InArgs)
```

AST · строки 346–678

```
348 Записывает в OnSessionsLoaded значение InArgs._OnSessionsLoaded
350 Записывает в NasDir значение FNasSHKScanner::GetNasLocationFromConfig()
351 Записывает в CacheDir значение FNasSHKScanner::GetDefaultCacheDir()
352 Записывает в CurrentBranchName значение FApp::GetBranchName()
353 Записывает в BuildRoot значение FNasSHKScanner::GetBuildRootFromConfig()
356 Объявляет — const bool bHasProject = FPaths::IsProjectFilePathSet() && !FPaths::GetProjectFilePath().IsEmpty();
358 Объявляет — FString NasDisplayText;
359 Объявляет — FLinearColor NasTextColor;
360 Если (!bHasProject)
362   Записывает в NasDisplayText значение TEXT("No project loaded -- launch with a .uproject path to read SHKFilesLocation from config")
363   Записывает в NasTextColor значение FLinearColor(0.9f, 0.3f, 0.1f)
365 Иначе
365   Если (NasDir.IsEmpty())
367     Записывает в NasDisplayText значение FString::Printf(TEXT("Not configured -- add SHKFilesLocation to [/Script/Engine.ShaderCompilerStats] in %sConfig/DefaultGame.ini"), *FPaths::ProjectDir())
369     Записывает в NasTextColor значение FLinearColor(0.6f, 0.4f, 0.2f)
371   Иначе
373     Записывает в NasDisplayText значение NasDir
374     Записывает в NasTextColor значение FLinearColor(0.5f, 0.5f, 0.5f)
378 Объявляет — FString BuildRootDisplayText;
379 Объявляет — FLinearColor BuildRootTextColor;
380 Если (!bHasProject)
382   Записывает в BuildRootDisplayText значение TEXT("(no project)")
383   Записывает в BuildRootTextColor значение FLinearColor(0.9f, 0.3f, 0.1f)
385 Иначе
385   Если (BuildRoot.IsEmpty())
387     Записывает в BuildRootDisplayText значение TEXT("Not configured -- add BuildRoot to [NASBrowser] in Plugins/ShaderAudit/Config/ShaderAudit.ini (required for bytecode fetch)")
388     Записывает в BuildRootTextColor значение FLinearColor(0.9f, 0.6f, 0.2f)
390   Иначе
392     Записывает в BuildRootDisplayText значение BuildRoot
393     Записывает в BuildRootTextColor значение FLinearColor(0.5f, 0.5f, 0.5f)
397 Объявляет — TSharedPtr<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column(TEXT("Branch")) .DefaultLabel(LOCTEXT("ColBranch", "Branch")) .FillWidth(0.15f) + SHeaderRow::Column(TEXT("CL")) .DefaultLabel(LOCTEXT("ColCL", "CL")) .FillWidth(0.07f) + SHeaderRow::Column(TEXT("Date")) .DefaultLabel(LOCTEXT("ColDate", "Date")) .FillWidth(0.07f) + SHeaderRow::Column(TEXT("Formats")) .DefaultLabel(LOCTEXT("ColFormats", "Formats")) .FillWidth(0.51f) + SHeaderRow::Column(TEXT("Status")) .DefaultLabel(LOCTEXT("ColStatus", "Status")) .FillWidth(0.20f);
414 Операция — ChildSlot [ SNew(SVerticalBox) // --- Branch + path info header --- + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 8.f, 12.f, 2.f) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("BranchHeader", "Branch: {0}   Project: {1}"), FText::FromString(CurrentBranchName.IsEmpty() ? TEXT("(unknown)") : CurrentBranchName), FText::FromString(!FPaths::IsProjectFilePathSet() ? TEXT("(unknown)") : FPaths::GetBaseFilename(FPaths::GetProjectFilePath())))) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 2.f, 12.f, 2.f) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("LocalPath", "Local: {0}"), FText::FromString(CacheDir))) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 0.f, 12.f, 4.f) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("NasPath", "NAS: {0}"), FText::FromString(NasDisplayText))) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ColorAndOpacity(FSlateColor(NasTextColor)) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 0.f, 12.f, 4.f) [ SNew(STextBlock) .Text(FText::Format( LOCTEXT("BuildRootPath", "Build Root: {0}"), FText::FromString(BuildRootDisplayText))) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ColorAndOpacity(FSlateColor(BuildRootTextColor)) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 0.f) [ SNew(SSeparator) ] // --- Branch filter + buttons --- + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 6.f, 12.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 6.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("BranchLabel", "Branch:")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SAssignNew(BranchCombo, SComboBox<TSharedPtr<FString>>) .OptionsSource(&BranchOptions) .OnSelectionChanged(this, &SNasSHKBrowserPanel::OnBranchSelected) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text(FText::FromString(Item.IsValid() ? *Item : TEXT(""))); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(SelectedBranch.IsValid() ? *SelectedBranch : TEXT("(All)")); }) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("RefreshBtn", "Refresh")) .OnClicked_Lambda([this]() -> FReply { ResetScanState(); StartScan(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("ClearAllBtn", "Clear Cache")) .ToolTipText(LOCTEXT("ClearAllTip", "Delete all locally cached SHK files")) .OnClicked_Lambda([this]() -> FReply { OnClearAllCache(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("BrowseBtn", "Browse...")) .ToolTipText(LOCTEXT("BrowseTip", "Browse for local SHK files manually")) .OnClicked_Lambda([this]() -> FReply { OnBrowseLocal(); return FReply::Handled(); }) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 0.f) [ SNew(SSeparator) ] // --- List view --- + SVerticalBox::Slot() .FillHeight(1.f) .Padding(4.f) [ SAssignNew(ListView, SListView<TSharedPtr<FNasBrowserItem>>) .ListItemsSource(&DisplayItems) .OnGenerateRow(this, &SNasSHKBrowserPanel::OnGenerateRow) .OnSelectionChanged_Lambda([this](TSharedPtr<FNasBrowserItem> ClickedItem, ESelectInfo::Type) { if (ClickedItem.IsValid()) { if (ClickedItem->Type == FNasBrowserItem::EType::GroupHeader && ClickedItem->Group.IsValid()) { const FString GroupKey = ClickedItem->Group->GetGroupKey(); ToggleGroupExpanded(GroupKey); } } // Clear selection so the same row can be clicked again if (ListView.IsValid()) { ListView->ClearSelection(); } }) .SelectionMode(ESelectionMode::Single) .HeaderRow(HeaderRow.ToSharedRef()) ] // --- Progress / status --- + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 4.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SAssignNew(NasStatusText, STextBlock) .Text(LOCTEXT("ScanIdle", "Press Refresh to scan for available builds.")) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 9)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(FMargin(4.f, 2.f)) .Visibility_Lambda([this]() { return bNasScanComplete ? EVisibility::Collapsed : EVisibility::Visible; }) .OnClicked_Lambda([this]() -> FReply { CancelScan(); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("CancelScanBtn", "Cancel")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ColorAndOpacity(FLinearColor(0.8f, 0.2f, 0.2f)) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f, 0.f, 0.f) [ SAssignNew(LocalProgressBar, SProgressBar) .Visibility(EVisibility::Collapsed) .FillColorAndOpacity(FLinearColor(0.2f, 0.8f, 0.3f)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 2.f, 0.f, 0.f) [ SAssignNew(NasProgressBar, SProgressBar) .Visibility(EVisibility::Collapsed) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 0.f) [ SNew(SSeparator) ] // --- Bottom buttons --- + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(12.f, 6.f, 12.f, 10.f) [ SNew(SHorizontalBox) ] ]
672 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda( [this](double /*InCurrentTime*/, float /*InDeltaTime*/) -> EActiveTimerReturnType { StartScan(EScanFlags::Local); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-159851"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0902

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 500 · function

```
SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0902(TSharedPtr<FString> Item)
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — []
501 Возвращает SNew(STextBlock).Text(FText::FromString(Item.IsValid() ? *Item : TEXT("")))
```

<a id="sym-159852"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0a02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 507 · function

```
SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0a02()
```

Лямбда AST · строки 507–509

```
506 Захват лямбды — [this]
508 Возвращает FText::FromString(SelectedBranch.IsValid() ? *SelectedBranch : TEXT("(All)"))
```

<a id="sym-159853"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0b02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 520 · function

```
FReply SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0b02()
```

Лямбда AST · строки 520–524

```
519 Захват лямбды — [this]
521 Вызывает ResetScanState()
522 Вызывает StartScan()
523 Возвращает FReply::Handled()
```

<a id="sym-159854"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0c02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 535 · function

```
FReply SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0c02()
```

Лямбда AST · строки 535–538

```
534 Захват лямбды — [this]
536 Вызывает OnClearAllCache()
537 Возвращает FReply::Handled()
```

<a id="sym-159855"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0d02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 549 · function

```
FReply SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0d02()
```

Лямбда AST · строки 549–552

```
548 Захват лямбды — [this]
550 Вызывает OnBrowseLocal()
551 Возвращает FReply::Handled()
```

<a id="sym-159856"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0e02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 572 · function

```
SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0e02(TSharedPtr<FNasBrowserItem> ClickedItem, ESelectInfo::Type)
```

Лямбда AST · строки 572–586

```
571 Захват лямбды — [this]
573 Если (ClickedItem.IsValid())
575   Если (ClickedItem->Type == FNasBrowserItem::EType::GroupHeader && ClickedItem->Group.IsValid())
577     Объявляет — const FString GroupKey = ClickedItem->Group->GetGroupKey();
578     Вызывает ToggleGroupExpanded(GroupKey)
582 Если (ListView.IsValid())
584   Вызывает ListView->ClearSelection()
```

<a id="sym-159857"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0f02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 621 · function

```
SNasSHKBrowserPanel::Construct::__anon0e1a4b8d0f02()
```

Лямбда AST · строки 621–621

```
621 Захват лямбды — [this]
621 Возвращает bNasScanComplete ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-159858"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d1002

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 623 · function

```
FReply SNasSHKBrowserPanel::Construct::__anon0e1a4b8d1002()
```

Лямбда AST · строки 623–626

```
622 Захват лямбды — [this]
624 Вызывает CancelScan()
625 Возвращает FReply::Handled()
```

<a id="sym-159859"></a>

## SNasSHKBrowserPanel::Construct::__anon0e1a4b8d1102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 674 · function

```
EActiveTimerReturnType SNasSHKBrowserPanel::Construct::__anon0e1a4b8d1102(double , float )
```

Лямбда AST · строки 674–677

```
673 Захват лямбды — [this]
675 Вызывает StartScan(EScanFlags::Local)
676 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-159860"></a>

## SNasSHKBrowserPanel::ResetScanState

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 684 · function

```
void SNasSHKBrowserPanel::ResetScanState()
```

AST · строки 684–698

```
686 Операция — ++ScanGeneration[ScanFlagIndex(EScanFlags::Local)]
687 Операция — ++ScanGeneration[ScanFlagIndex(EScanFlags::NAS)]
688 Вызывает Groups.Empty()
689 Вызывает Branches.Empty()
690 Вызывает DisplayItems.Empty()
691 Вызывает ExpandedGroups.Empty()
692 Вызывает FormatStates.Empty()
694 Если (ListView.IsValid())
696   Вызывает ListView->RequestListRefresh()
```

<a id="sym-159861"></a>

## SNasSHKBrowserPanel::StartScan

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 700 · function

```
void SNasSHKBrowserPanel::StartScan(EScanFlags Flags)
```

AST · строки 700–779

```
702 Объявляет — const bool bScanLocal = EnumHasAnyFlags(Flags, EScanFlags::Local);
703 Объявляет — const bool bScanNas = EnumHasAnyFlags(Flags, EScanFlags::NAS);
705 Записывает в bNasScanComplete значение !bScanNas
706 Если (bScanLocal)
706   Операция — ++ScanGeneration[ScanFlagIndex(EScanFlags::Local)]
707 Если (bScanNas)
707   Операция — ++ScanGeneration[ScanFlagIndex(EScanFlags::NAS)]
710 Если (ScanCancelToken)
712   Вызывает ScanCancelToken->store(true, std::memory_order_relaxed)
714 Записывает в ScanCancelToken значение MakeShared<std::atomic<bool>>(false)
715 Если (ListView.IsValid())
717   Вызывает ListView->RequestListRefresh()
720 Если (NasStatusText.IsValid())
722   Вызывает NasStatusText->SetText(LOCTEXT("Scanning", "Scanning..."))
726 Если (bScanLocal && LocalProgressBar.IsValid())
728   Вызывает LocalProgressBar->SetVisibility(EVisibility::Visible)
729   Вызывает LocalProgressBar->SetPercent(TOptional<float>())
732 Если (bScanNas && NasProgressBar.IsValid())
734   Вызывает NasProgressBar->SetVisibility(EVisibility::Visible)
735   Вызывает NasProgressBar->SetPercent(TOptional<float>())
738 Объявляет — TWeakPtr<SNasSHKBrowserPanel> WeakThis(SharedThis(this));
739 Объявляет — const uint32 LocalGen = ScanGeneration[ScanFlagIndex(EScanFlags::Local)];
740 Объявляет — const uint32 NasGen = ScanGeneration[ScanFlagIndex(EScanFlags::NAS)];
745 Вызывает FNasSHKScanner::ScanAsync( bScanNas ? NasDir : FString(), bScanLocal ? CacheDir : FString(), [WeakThis, LocalGen](FNasScanResult Result) { if (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin()) { if (This->ScanGeneration[ScanFlagIndex(EScanFlags::Local)] == LocalGen) { This->OnLocalScanComplete(MoveTemp(Result)); } } }, bScanNas ? TFunction<void(FNasScanResult)>([WeakThis, NasGen](FNasScanResult Result) { if (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin()) { if (This->ScanGeneration[ScanFlagIndex(EScanFlags::NAS)] == NasGen) { This->OnNasScanProgress(MoveTemp(Result)); } } }) : nullptr, bScanNas ? TFunction<void(FNasScanResult)>([WeakThis, NasGen](FNasScanResult Result) { if (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin()) { if (This->ScanGeneration[ScanFlagIndex(EScanFlags::NAS)] == NasGen) { This->OnNasScanComplete(MoveTemp(Result)); } } }) : nullptr, ScanCancelToken)
```

<a id="sym-159862"></a>

## SNasSHKBrowserPanel::StartScan::__anon0e1a4b8d1202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 749 · function

```
SNasSHKBrowserPanel::StartScan::__anon0e1a4b8d1202(FNasScanResult Result)
```

Лямбда AST · строки 749–757

```
748 Захват лямбды — [WeakThis, LocalGen]
750 Если (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin())
752   Если (This->ScanGeneration[ScanFlagIndex(EScanFlags::Local)] == LocalGen)
754     Вызывает This->OnLocalScanComplete(MoveTemp(Result))
```

<a id="sym-159863"></a>

## SNasSHKBrowserPanel::StartScan::__anon0e1a4b8d1302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 759 · function

```
SNasSHKBrowserPanel::StartScan::__anon0e1a4b8d1302(FNasScanResult Result)
```

Лямбда AST · строки 759–767

```
758 Захват лямбды — [WeakThis, NasGen]
760 Если (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin())
762   Если (This->ScanGeneration[ScanFlagIndex(EScanFlags::NAS)] == NasGen)
764     Вызывает This->OnNasScanProgress(MoveTemp(Result))
```

<a id="sym-159864"></a>

## SNasSHKBrowserPanel::StartScan::__anon0e1a4b8d1402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 769 · function

```
SNasSHKBrowserPanel::StartScan::__anon0e1a4b8d1402(FNasScanResult Result)
```

Лямбда AST · строки 769–777

```
768 Захват лямбды — [WeakThis, NasGen]
770 Если (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin())
772   Если (This->ScanGeneration[ScanFlagIndex(EScanFlags::NAS)] == NasGen)
774     Вызывает This->OnNasScanComplete(MoveTemp(Result))
```

<a id="sym-159865"></a>

## SNasSHKBrowserPanel::CancelScan

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 781 · function

```
void SNasSHKBrowserPanel::CancelScan()
```

AST · строки 781–804

```
783 Если (ScanCancelToken)
785   Вызывает ScanCancelToken->store(true, std::memory_order_relaxed)
788 Если (LocalProgressBar.IsValid())
790   Вызывает LocalProgressBar->SetVisibility(EVisibility::Collapsed)
793 Если (NasProgressBar.IsValid())
795   Вызывает NasProgressBar->SetVisibility(EVisibility::Collapsed)
798 Если (NasStatusText.IsValid())
800   Вызывает NasStatusText->SetText(LOCTEXT("ScanCancelled", "Scan cancelled"))
803 Записывает в bNasScanComplete значение true
```

<a id="sym-159866"></a>

## SNasSHKBrowserPanel::RefreshLocalCache

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 806 · function

```
void SNasSHKBrowserPanel::RefreshLocalCache(const FString & GroupKey)
```

AST · строки 806–847

```
809 Если (GroupKey.IsEmpty())
813   Перебор — for (TPair<FString, TSharedPtr<FNasBuildGroup>>& GroupPair : Groups)
815     Цикл — for (auto It = GroupPair.Value->Formats.CreateIterator(); It; ++It)
817       Если (FNasBuildGroup::IsFormatCached(It.Key()))
819         Вызывает FormatStates.Remove(MakePendingKey(GroupPair.Key, It.Key()))
820         Вызывает It.RemoveCurrent()
825 Иначе
829   Если (TSharedPtr<FNasBuildGroup>* GroupPtr = Groups.Find(GroupKey))
831     Цикл — for (auto It = (*GroupPtr)->Formats.CreateIterator(); It; ++It)
833       Если (FNasBuildGroup::IsFormatCached(It.Key()))
835         Вызывает FormatStates.Remove(MakePendingKey(GroupKey, It.Key()))
836         Вызывает It.RemoveCurrent()
843 Вызывает RebuildFilteredItems()
846 Вызывает StartScan(EScanFlags::Local)
```

<a id="sym-159867"></a>

## SNasSHKBrowserPanel::UpdateBranchList

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 849 · function

```
void SNasSHKBrowserPanel::UpdateBranchList()
```

AST · строки 849–890

```
851 Вызывает BranchOptions.Empty()
852 Объявляет — TSharedPtr<FString> AllOption = MakeShared<FString>(TEXT("(All)"));
853 Вызывает BranchOptions.Add(AllOption)
855 Перебор — for (const FString& B : Branches)
857   Объявляет — TSharedPtr<FString> Opt = MakeShared<FString>(B);
858   Вызывает BranchOptions.Add(Opt)
862 Если (!SelectedBranch.IsValid())
864   Записывает в SelectedBranch значение AllOption
866 Иначе
869   Объявляет — bool bFound = false;
870   Перебор — for (const TSharedPtr<FString>& Opt : BranchOptions)
872     Если (*Opt == *SelectedBranch)
874       Записывает в SelectedBranch значение Opt
875       Записывает в bFound значение true
876       Выходит из ближайшего цикла или switch — break;
879   Если (!bFound)
881     Записывает в SelectedBranch значение AllOption
885 Если (BranchCombo.IsValid())
887   Вызывает BranchCombo->SetSelectedItem(SelectedBranch)
888   Вызывает BranchCombo->RefreshOptions()
```

<a id="sym-159868"></a>

## SNasSHKBrowserPanel::OnLocalScanComplete

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 892 · function

```
void SNasSHKBrowserPanel::OnLocalScanComplete(FNasScanResult Result)
```

AST · строки 892–912

```
894 Если (LocalProgressBar.IsValid())
896   Вызывает LocalProgressBar->SetVisibility(EVisibility::Collapsed)
899 Вызывает MergeScanResult(Result)
900 Вызывает UpdateBranchList()
901 Вызывает RebuildFilteredItems()
902 Вызывает UpdateStatusText()
906 Объявляет — TArray<FString> ExpandedKeys = ExpandedGroups.Array();
907 Перебор — for (const FString& Key : ExpandedKeys)
909   Вызывает ExpandedGroups.Remove(Key)
910   Вызывает ToggleGroupExpanded(Key)
```

<a id="sym-159869"></a>

## SNasSHKBrowserPanel::OnNasScanProgress

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 914 · function

```
void SNasSHKBrowserPanel::OnNasScanProgress(FNasScanResult PartialResult)
```

AST · строки 914–920

```
916 Вызывает MergeScanResult(PartialResult)
917 Вызывает UpdateBranchList()
918 Вызывает RebuildFilteredItems()
919 Вызывает UpdateStatusText()
```

<a id="sym-159870"></a>

## SNasSHKBrowserPanel::OnNasScanComplete

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 922 · function

```
void SNasSHKBrowserPanel::OnNasScanComplete(FNasScanResult Result)
```

AST · строки 922–935

```
924 Записывает в bNasScanComplete значение true
926 Если (NasProgressBar.IsValid())
928   Вызывает NasProgressBar->SetVisibility(EVisibility::Collapsed)
931 Вызывает MergeScanResult(Result)
932 Вызывает UpdateBranchList()
933 Вызывает RebuildFilteredItems()
934 Вызывает UpdateStatusText()
```

<a id="sym-159871"></a>

## SNasSHKBrowserPanel::UpdateStatusText

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 937 · function

```
void SNasSHKBrowserPanel::UpdateStatusText()
```

AST · строки 937–975

```
939 Если (!NasStatusText.IsValid())
941   Завершает вызов без значения
945 Объявляет — int32 NumCached = 0;
946 Объявляет — int32 NumRemote = 0;
947 Перебор — for (const TPair<FString, TSharedPtr<FNasBuildGroup>>& Pair : Groups)
949   Если (Pair.Value->GetNumCachedFormats() > 0)
951     Операция — ++NumCached
953   Иначе
955     Операция — ++NumRemote
959 Если (!bNasScanComplete)
962   Вызывает NasStatusText->SetText(FText::Format( LOCTEXT("StatusScanning", "{0} cached, {1} remote (scanning NAS...)"), FText::AsNumber(NumCached), FText::AsNumber(NumRemote)))
967 Иначе
970   Вызывает NasStatusText->SetText(FText::Format( LOCTEXT("StatusDone", "{0} cached, {1} remote"), FText::AsNumber(NumCached), FText::AsNumber(NumRemote)))
```

<a id="sym-159872"></a>

## SNasSHKBrowserPanel::TryMergeInventory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 977 · function

```
bool SNasSHKBrowserPanel::TryMergeInventory(const FString & GroupKey,const FString & FormatKey,FSessionFileInventory && Inventory,int32 Generation)
```

AST · строки 977–999

```
981 Объявляет — TSharedPtr<FNasBuildGroup>* GroupPtr = Groups.Find(GroupKey);
982 Если (!GroupPtr || !GroupPtr->IsValid())
984   Возвращает false
987 Объявляет — const FString StateKey = MakePendingKey(GroupKey, FormatKey);
988 Объявляет — const int32 CurrentGen = FMath::Abs(FormatStates.FindRef(StateKey));
990 Если (Generation < CurrentGen)
993   Возвращает false
996 Записывает в (*GroupPtr)->Formats.FindOrAdd(FormatKey) значение MoveTemp(Inventory)
997 Записывает в FormatStates.FindOrAdd(StateKey) значение Generation
998 Возвращает true
```

<a id="sym-159873"></a>

## SNasSHKBrowserPanel::MergeScanResult

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1001 · function

```
void SNasSHKBrowserPanel::MergeScanResult(const FNasScanResult & InResult)
```

AST · строки 1001–1040

```
1005 Перебор — for (const FNasBuildGroup& InGroup : InResult.Groups)
1007   Объявляет — const FString Key = InGroup.GetGroupKey();
1008   Объявляет — TSharedPtr<FNasBuildGroup>& ExistingPtr = Groups.FindOrAdd(Key);
1010   Если (!ExistingPtr)
1012     Записывает в ExistingPtr значение MakeShared<FNasBuildGroup>(InGroup)
1014   Иначе
1016     Перебор — for (const TPair<FString, FSessionFileInventory>& Pair : InGroup.Formats)
1018       Если (!ExistingPtr->Formats.Contains(Pair.Key))
1020         Вызывает ExistingPtr->Formats.Add(Pair.Key, Pair.Value)
1022       Иначе
1026         Вызывает TryMergeInventory(Key, Pair.Key, FSessionFileInventory(Pair.Value), /*Generation=*/ 0)
1033 Объявляет — TSet<FString> BranchSet(Branches);
1034 Перебор — for (const FString& B : InResult.Branches)
1036   Вызывает BranchSet.Add(B)
1038 Записывает в Branches значение BranchSet.Array()
1039 Вызывает Branches.Sort()
```

<a id="sym-159874"></a>

## SNasSHKBrowserPanel::RebuildFilteredItems

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1042 · function

```
void SNasSHKBrowserPanel::RebuildFilteredItems()
```

AST · строки 1042–1091

```
1044 Вызывает DisplayItems.Empty()
1046 Объявляет — const bool bFilterAll = !SelectedBranch.IsValid() || *SelectedBranch == TEXT("(All)");
1049 Объявляет — TArray<TSharedPtr<FNasBuildGroup>> SortedGroups;
1050 Вызывает Groups.GenerateValueArray(SortedGroups)
1051 Вызывает SortedGroups.Sort([](const TSharedPtr<FNasBuildGroup>& A, const TSharedPtr<FNasBuildGroup>& B) { return A->CL > B->CL; })
1056 Перебор — for (const TSharedPtr<FNasBuildGroup>& GroupPtr : SortedGroups)
1058   Если (bFilterAll || GroupPtr->Branch == *SelectedBranch)
1060     Объявляет — const FString GroupKey = GroupPtr->GetGroupKey();
1061     Вызывает DisplayItems.Add(FNasBrowserItem::MakeGroupHeader(GroupPtr))
1064     Если (ExpandedGroups.Contains(GroupKey))
1066       Объявляет — const TMap<FString, FString> BestFormatKeys = GroupPtr->ResolveBestFormats();
1069       Объявляет — TArray<TPair<FString, FString>> SortedFormats;
1070       Перебор — for (const TPair<FString, FString>& BestPair : BestFormatKeys)
1072         Вызывает SortedFormats.Emplace(BestPair.Key, BestPair.Value)
1074       Вызывает SortedFormats.Sort([](const TPair<FString, FString>& A, const TPair<FString, FString>& B) { return A.Key < B.Key; })
1079       Перебор — for (const TPair<FString, FString>& SortedPair : SortedFormats)
1081         Вызывает DisplayItems.Add(FNasBrowserItem::MakeFormatEntry(GroupPtr, SortedPair.Value))
1087 Если (ListView.IsValid())
1089   Вызывает ListView->RequestListRefresh()
```

<a id="sym-159875"></a>

## SNasSHKBrowserPanel::RebuildFilteredItems::__anon0e1a4b8d1502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1052 · function

```
SNasSHKBrowserPanel::RebuildFilteredItems::__anon0e1a4b8d1502(const TSharedPtr<FNasBuildGroup>& A, const TSharedPtr<FNasBuildGroup>& B)
```

Лямбда AST · строки 1052–1054

```
1051 Захват лямбды — []
1053 Возвращает A->CL > B->CL
```

<a id="sym-159876"></a>

## SNasSHKBrowserPanel::RebuildFilteredItems::__anon0e1a4b8d1602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1075 · function

```
SNasSHKBrowserPanel::RebuildFilteredItems::__anon0e1a4b8d1602(const TPair<FString, FString>& A, const TPair<FString, FString>& B)
```

Лямбда AST · строки 1075–1077

```
1074 Захват лямбды — []
1076 Возвращает A.Key < B.Key
```

<a id="sym-159877"></a>

## SNasSHKBrowserPanel::ToggleGroupExpanded

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1097 · function

```
void SNasSHKBrowserPanel::ToggleGroupExpanded(const FString & GroupKey)
```

AST · строки 1097–1156

```
1099 Если (ExpandedGroups.Contains(GroupKey))
1101   Вызывает ExpandedGroups.Remove(GroupKey)
1103 Иначе
1105   Вызывает ExpandedGroups.Add(GroupKey)
1107 Вызывает RebuildFilteredItems()
1110 Если (!BuildRoot.IsEmpty() && ExpandedGroups.Contains(GroupKey))
1112   Объявляет — TSharedPtr<FNasBuildGroup>* FoundGroupPtr = Groups.Find(GroupKey);
1114   Если (FoundGroupPtr && FoundGroupPtr->IsValid())
1116     Объявляет — TWeakPtr<SNasSHKBrowserPanel> WeakThis(SharedThis(this));
1117     Объявляет — const TMap<FString, FString> BestFormatKeys = (*FoundGroupPtr)->ResolveBestFormats();
1119     Перебор — for (const TPair<FString, FString>& BestPair : BestFormatKeys)
1121       Объявляет — const FString& FormatKey = BestPair.Value;
1122       Объявляет — const FSessionFileInventory& Inv = (*FoundGroupPtr)->Formats.FindChecked(FormatKey);
1125       Объявляет — const FString StateKey = MakePendingKey(GroupKey, FormatKey);
1126       Если (Inv.BytecodeTotalBytes >= 0)
1128         Переходит к следующей итерации — continue;
1132       Объявляет — const int32 GatherGen = FMath::Abs(FormatStates.FindRef(StateKey)) + 1;
1133       Вызывает FormatStates.Add(StateKey, -GatherGen)
1136       Объявляет — TSharedRef<TMap<FString, FFileStatData>> PrecomputedStats = MakeShared<TMap<FString, FFileStatData>>(Inv.FileStats);
1138       Вызывает Async(EAsyncExecution::TaskGraph, [SiblingPaths = Inv.SHKFiles, PrecomputedStats, WeakThis, FormatKey, GroupKey, GatherGen]() { FSessionFileInventory GatheredInv = FSessionFileInventory::Gather(SiblingPaths, /*bShowProgress=*/ false, &(*PrecomputedStats)); Async(EAsyncExecution::TaskGraphMainThread, [WeakThis, FormatKey, GroupKey, GatherGen, GatheredInv = MoveTemp(GatheredInv)]() mutable { if (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin()) { if (This->TryMergeInventory(GroupKey, FormatKey, MoveTemp(GatheredInv), GatherGen)) { This->RebuildFilteredItems(); } } }); })
```

<a id="sym-159878"></a>

## SNasSHKBrowserPanel::ToggleGroupExpanded::__anon0e1a4b8d1702

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1139 · function

```
SNasSHKBrowserPanel::ToggleGroupExpanded::__anon0e1a4b8d1702()
```

Лямбда AST · строки 1139–1152

```
1138 Захват лямбды — [SiblingPaths = Inv.SHKFiles, PrecomputedStats, WeakThis, FormatKey, GroupKey, GatherGen]
1140 Объявляет — FSessionFileInventory GatheredInv = FSessionFileInventory::Gather(SiblingPaths, /*bShowProgress=*/ false, &(*PrecomputedStats));
1142 Вызывает Async(EAsyncExecution::TaskGraphMainThread, [WeakThis, FormatKey, GroupKey, GatherGen, GatheredInv = MoveTemp(GatheredInv)]() mutable { if (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin()) { if (This->TryMergeInventory(GroupKey, FormatKey, MoveTemp(GatheredInv), GatherGen)) { This->RebuildFilteredItems(); } } })
```

<a id="sym-159879"></a>

## SNasSHKBrowserPanel::ToggleGroupExpanded::__anon0e1a4b8d1702::__anon0e1a4b8d1802

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1143 · function

```
SNasSHKBrowserPanel::ToggleGroupExpanded::__anon0e1a4b8d1702::__anon0e1a4b8d1802()
```

Лямбда AST · строки 1143–1151

```
1142 Захват лямбды — [WeakThis, FormatKey, GroupKey, GatherGen, GatheredInv = MoveTemp(GatheredInv)]
1144 Если (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin())
1146   Если (This->TryMergeInventory(GroupKey, FormatKey, MoveTemp(GatheredInv), GatherGen))
1148     Вызывает This->RebuildFilteredItems()
```

<a id="sym-159880"></a>

## SNasSHKBrowserPanel::OnGenerateRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1163 · function

```
TSharedRef<ITableRow> SNasSHKBrowserPanel::OnGenerateRow(TSharedPtr<FNasBrowserItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1163–1238

```
1167 Объявляет — FSimpleDelegate ClearDelegate;
1169 Если (Item.IsValid() && Item->Group.IsValid())
1171   Объявляет — const int32 CL = Item->Group->CL;
1172   Объявляет — const FString Branch = Item->Group->Branch;
1173   Объявляет — TWeakPtr<SNasSHKBrowserPanel> WeakThis(SharedThis(this));
1175   Если (Item->Type == FNasBrowserItem::EType::FormatEntry)
1179     Объявляет — FString TargetType = Item->FormatKey;
1180     Объявляет — int32 PipeIdx;
1181     Если (TargetType.FindChar(TEXT('|'), PipeIdx))
1183       Вызывает TargetType.LeftInline(PipeIdx)
1185     Записывает в ClearDelegate значение FSimpleDelegate::CreateLambda([WeakThis, Branch, CL, TargetType]() { if (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin()) { This->OnClearCachedEntry(Branch, CL, TargetType); } })
1193   Иначе
1196     Записывает в ClearDelegate значение FSimpleDelegate::CreateLambda([WeakThis, Branch, CL]() { if (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin()) { This->OnClearCachedEntry(Branch, CL, FString()); } })
1207 Объявляет — FString GroupKey;
1208 Объявляет — FString FormatKey;
1210 Если (Item.IsValid() && Item->Type == FNasBrowserItem::EType::FormatEntry && Item->Group.IsValid())
1212   Записывает в GroupKey значение Item->Group->GetGroupKey()
1213   Записывает в FormatKey значение Item->FormatKey
1217 Объявляет — FSimpleDelegate LoadDelegate;
1218 Если (Item.IsValid() && Item->Type == FNasBrowserItem::EType::FormatEntry && Item->Group.IsValid())
1220   Объявляет — TWeakPtr<SNasSHKBrowserPanel> WeakThis(SharedThis(this));
1222   Записывает в LoadDelegate значение FSimpleDelegate::CreateLambda([WeakThis, GroupKey, FormatKey]() { if (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin()) { This->OnLoadEntry(GroupKey, FormatKey); } })
1231 Возвращает SNew(SNasBrowserRow, OwnerTable) .Item(Item) .OnClearCache(ClearDelegate) .OnLoad(LoadDelegate) .OwnerPanel(SharedThis(this)) .GroupKey(GroupKey) .FormatKey(FormatKey)
```

<a id="sym-159881"></a>

## SNasSHKBrowserPanel::OnGenerateRow::__anon0e1a4b8d1902

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1186 · function

```
SNasSHKBrowserPanel::OnGenerateRow::__anon0e1a4b8d1902()
```

Лямбда AST · строки 1186–1191

```
1185 Захват лямбды — [WeakThis, Branch, CL, TargetType]
1187 Если (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin())
1189   Вызывает This->OnClearCachedEntry(Branch, CL, TargetType)
```

<a id="sym-159882"></a>

## SNasSHKBrowserPanel::OnGenerateRow::__anon0e1a4b8d1a02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1197 · function

```
SNasSHKBrowserPanel::OnGenerateRow::__anon0e1a4b8d1a02()
```

Лямбда AST · строки 1197–1202

```
1196 Захват лямбды — [WeakThis, Branch, CL]
1198 Если (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin())
1200   Вызывает This->OnClearCachedEntry(Branch, CL, FString())
```

<a id="sym-159883"></a>

## SNasSHKBrowserPanel::OnGenerateRow::__anon0e1a4b8d1b02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1223 · function

```
SNasSHKBrowserPanel::OnGenerateRow::__anon0e1a4b8d1b02()
```

Лямбда AST · строки 1223–1228

```
1222 Захват лямбды — [WeakThis, GroupKey, FormatKey]
1224 Если (TSharedPtr<SNasSHKBrowserPanel> This = WeakThis.Pin())
1226   Вызывает This->OnLoadEntry(GroupKey, FormatKey)
```

<a id="sym-159884"></a>

## SNasSHKBrowserPanel::OnBranchSelected

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1240 · function

```
void SNasSHKBrowserPanel::OnBranchSelected(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 1240–1244

```
1242 Записывает в SelectedBranch значение Item
1243 Вызывает RebuildFilteredItems()
```

<a id="sym-159885"></a>

## SNasSHKBrowserPanel::OnLoadEntry

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1246 · function

```
void SNasSHKBrowserPanel::OnLoadEntry(const FString & GroupKey,const FString & FormatKey)
```

AST · строки 1246–1266

```
1251 Объявляет — const FSessionFileInventory* Inv = nullptr;
1252 Если (const TSharedPtr<FNasBuildGroup>* GroupPtr = Groups.Find(GroupKey))
1254   Записывает в Inv значение (*GroupPtr)->Formats.Find(FormatKey)
1257 Если (Inv && Inv->SHKFiles.Num() > 0)
1259   Объявляет — TArray<TSharedPtr<FShaderAuditSession>> NewSessions = FShaderAuditSession::LoadFromInventory(*Inv);
1260   Вызывает FShaderAuditSession::GetSessions().Append(NewSessions)
1261   Вызывает OnSessionsLoaded.ExecuteIfBound()
1265 Вызывает RefreshLocalCache(GroupKey)
```

<a id="sym-159886"></a>

## SNasSHKBrowserPanel::ConfirmAndClearCache

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1268 · function

```
void SNasSHKBrowserPanel::ConfirmAndClearCache(const FText & Message,TFunction<void ()> OnConfirmed,const FString & GroupKeyToRefresh)
```

AST · строки 1268–1288

```
1270 Объявляет — const TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(LOCTEXT("ClearCacheTitle", "Clear Cache")) .Content() [ SNew(STextBlock) .Text(Message) .AutoWrapText(true) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("ClearBtn", "Clear")), SCustomDialog::FButton(LOCTEXT("CancelBtn2", "Cancel")) });
1283 Если (Dialog->ShowModal() == 0)
1285   Вызывает OnConfirmed()
1286   Вызывает RefreshLocalCache(GroupKeyToRefresh)
```

<a id="sym-159887"></a>

## SNasSHKBrowserPanel::OnClearAllCache

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1290 · function

```
void SNasSHKBrowserPanel::OnClearAllCache()
```

AST · строки 1290–1296

```
1292 Вызывает ConfirmAndClearCache( FText::Format(LOCTEXT("ClearAllMsg", "Delete all cached SHK files in:\n{0}"), FText::FromString(CacheDir)), [this]() { ClearCachedSessionDir(CacheDir); })
```

<a id="sym-159888"></a>

## SNasSHKBrowserPanel::OnClearAllCache::__anon0e1a4b8d1c02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1295 · function

```
SNasSHKBrowserPanel::OnClearAllCache::__anon0e1a4b8d1c02()
```

Лямбда AST · строки 1295–1295

```
1295 Захват лямбды — [this]
1295 Вызывает ClearCachedSessionDir(CacheDir)
```

<a id="sym-159889"></a>

## SNasSHKBrowserPanel::OnClearCachedEntry

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1298 · function

```
void SNasSHKBrowserPanel::OnClearCachedEntry(const FString & Branch,int32 CL,const FString & TargetType)
```

AST · строки 1298–1322

```
1300 Объявляет — FString DirToDelete;
1301 Объявляет — FText Message;
1303 Если (TargetType.IsEmpty())
1306   Записывает в DirToDelete значение FPaths::Combine(CacheDir, FString::Printf(TEXT("%s-CL-%d"), *Branch, CL))
1307   Записывает в Message значение FText::Format(LOCTEXT("ClearCLMsg", "Delete all cached files for CL {0}?"), FText::AsNumber(CL))
1310 Иначе
1313   Записывает в DirToDelete значение FPaths::Combine(CacheDir, FString::Printf(TEXT("%s-CL-%d"), *Branch, CL), TargetType)
1314   Записывает в Message значение FText::Format(LOCTEXT("ClearEntryMsg", "Delete cached files for CL {0} ({1})?"), FText::AsNumber(CL), FText::FromString(TargetType))
1318 Объявляет — const FString GroupKey = FNasBuildGroup::MakeGroupKey(Branch, CL);
1319 Вызывает ConfirmAndClearCache(Message, [DirToDelete]() { ClearCachedSessionDir(DirToDelete); }, GroupKey)
```

<a id="sym-159890"></a>

## SNasSHKBrowserPanel::OnClearCachedEntry::__anon0e1a4b8d1d02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1320 · function

```
SNasSHKBrowserPanel::OnClearCachedEntry::__anon0e1a4b8d1d02()
```

Лямбда AST · строки 1320–1320

```
1320 Захват лямбды — [DirToDelete]
1320 Вызывает ClearCachedSessionDir(DirToDelete)
```

<a id="sym-159891"></a>

## SNasSHKBrowserPanel::OnBrowseLocal

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.cpp, строка 1324 · function

```
void SNasSHKBrowserPanel::OnBrowseLocal()
```

AST · строки 1324–1353

```
1326 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1327 Если (!DesktopPlatform)
1329   Завершает вызов без значения
1332 Объявляет — const void* ParentHandle = nullptr;
1334 Объявляет — TArray<FString> OutFiles;
1335 Вызывает DesktopPlatform->OpenFileDialog( ParentHandle, TEXT("Select SHK File"), TEXT(""), TEXT(""), TEXT("SHK Files (*.shk)|*.shk"), EFileDialogFlags::Multiple, OutFiles)
1344 Если (OutFiles.Num() > 0)
1347   Объявляет — TArray<FString> AllSiblings = FSessionFileInventory::FindSHKSiblings(OutFiles[0], /*bShowProgress=*/ true);
1348   Объявляет — FSessionFileInventory Inventory = FSessionFileInventory::Gather(AllSiblings);
1349   Объявляет — TArray<TSharedPtr<FShaderAuditSession>> NewSessions = FShaderAuditSession::LoadFromInventory(Inventory);
1350   Вызывает FShaderAuditSession::GetSessions().Append(NewSessions)
1351   Вызывает OnSessionsLoaded.ExecuteIfBound()
```

<a id="sym-159892"></a>

## DECLARE_DELEGATE

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 15 · prototype

```
DECLARE_DELEGATE(FOnSessionsLoaded)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSessionsLoaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-159893"></a>

## FNasBrowserItem::GetInventory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 35 · function

```
const FSessionFileInventory * FNasBrowserItem::GetInventory() const
```

AST · строки 35–42

```
37 Если (Type == EType::FormatEntry && Group.IsValid())
39   Возвращает Group->Formats.Find(FormatKey)
41 Возвращает nullptr
```

<a id="sym-159894"></a>

## FNasBrowserItem::IsCached

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 45 · function

```
bool FNasBrowserItem::IsCached() const
```

AST · строки 45–48

```
47 Возвращает Type == EType::FormatEntry && FNasBuildGroup::IsFormatCached(FormatKey)
```

<a id="sym-159895"></a>

## FNasBrowserItem::MakeGroupHeader

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 50 · function

```
TSharedPtr<FNasBrowserItem> FNasBrowserItem::MakeGroupHeader(TSharedPtr<FNasBuildGroup> InGroup)
```

AST · строки 50–56

```
52 Объявляет — TSharedPtr<FNasBrowserItem> Item = MakeShared<FNasBrowserItem>();
53 Записывает в Item->Type значение EType::GroupHeader
54 Записывает в Item->Group значение InGroup
55 Возвращает Item
```

<a id="sym-159896"></a>

## FNasBrowserItem::MakeFormatEntry

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 58 · function

```
TSharedPtr<FNasBrowserItem> FNasBrowserItem::MakeFormatEntry(TSharedPtr<FNasBuildGroup> InGroup,const FString & InFormatKey)
```

AST · строки 58–65

```
60 Объявляет — TSharedPtr<FNasBrowserItem> Item = MakeShared<FNasBrowserItem>();
61 Записывает в Item->Type значение EType::FormatEntry
62 Записывает в Item->Group значение InGroup
63 Записывает в Item->FormatKey значение InFormatKey
64 Возвращает Item
```

<a id="sym-159897"></a>

## ENUM_CLASS_FLAGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 79 · prototype

```
ENUM_CLASS_FLAGS(EScanFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-159898"></a>

## SNasSHKBrowserPanel::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 104 · function

```
SNasSHKBrowserPanel::SLATE_BEGIN_ARGS(SNasSHKBrowserPanel)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-159899"></a>

## SNasSHKBrowserPanel::SLATE_EVENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 105 · prototype

```
SNasSHKBrowserPanel::SLATE_EVENT(FOnSessionsLoaded,OnSessionsLoaded)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-159900"></a>

## SNasSHKBrowserPanel::IsFormatPending

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 112 · function

```
bool SNasSHKBrowserPanel::IsFormatPending(const FString & GroupKey,const FString & FormatKey) const
```

AST · строки 112–116

```
114 Объявляет — const int32* State = FormatStates.Find(MakePendingKey(GroupKey, FormatKey));
115 Возвращает State && *State < 0
```

<a id="sym-159901"></a>

## SNasSHKBrowserPanel::StartScan

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 121 · prototype

```
void SNasSHKBrowserPanel::StartScan(EScanFlags Flags=EScanFlags::All)
```

[Разбор связанной реализации](symbols-0160.md#sym-159861)

Комментарий исходника

```
--- Scanning ---
```

<a id="sym-159902"></a>

## SNasSHKBrowserPanel::CancelScan

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 122 · prototype

```
void SNasSHKBrowserPanel::CancelScan()
```

[Разбор связанной реализации](symbols-0160.md#sym-159865)

<a id="sym-159903"></a>

## SNasSHKBrowserPanel::ResetScanState

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 124 · prototype

```
void SNasSHKBrowserPanel::ResetScanState()
```

[Разбор связанной реализации](symbols-0160.md#sym-159860)

Комментарий исходника

```
Clear all scan state (groups, branches, expansion, pending). Call before StartScan for a full refresh.
```

<a id="sym-159904"></a>

## SNasSHKBrowserPanel::RefreshLocalCache

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 130 · prototype

```
void SNasSHKBrowserPanel::RefreshLocalCache(const FString & GroupKey=FString ())
```

[Разбор связанной реализации](symbols-0160.md#sym-159866)

Комментарий исходника

```
Refresh local cache state. Removes cached formats from the specified scope,
then kicks a local-only scan via StartScan(EScanFlags::Local).
On completion, re-fires bytecode discovery for expanded groups in scope.
```

<a id="sym-159905"></a>

## SNasSHKBrowserPanel::OnLocalScanComplete

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 131 · prototype

```
void SNasSHKBrowserPanel::OnLocalScanComplete(FNasScanResult Result)
```

[Разбор связанной реализации](symbols-0160.md#sym-159868)

<a id="sym-159906"></a>

## SNasSHKBrowserPanel::OnNasScanProgress

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 132 · prototype

```
void SNasSHKBrowserPanel::OnNasScanProgress(FNasScanResult PartialResult)
```

[Разбор связанной реализации](symbols-0160.md#sym-159869)

<a id="sym-159907"></a>

## SNasSHKBrowserPanel::OnNasScanComplete

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 133 · prototype

```
void SNasSHKBrowserPanel::OnNasScanComplete(FNasScanResult Result)
```

[Разбор связанной реализации](symbols-0160.md#sym-159870)

<a id="sym-159908"></a>

## SNasSHKBrowserPanel::MergeScanResult

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 138 · prototype

```
void SNasSHKBrowserPanel::MergeScanResult(const FNasScanResult & InResult)
```

[Разбор связанной реализации](symbols-0160.md#sym-159873)

Комментарий исходника

```
Merge a scan result into the live Groups array.
Scanner data is always generation 0 and can never beat enriched data (gen >= 1 from Gather).
```

<a id="sym-159909"></a>

## SNasSHKBrowserPanel::TryMergeInventory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 146 · prototype

```
bool SNasSHKBrowserPanel::TryMergeInventory(const FString & GroupKey,const FString & FormatKey,FSessionFileInventory && Inventory,int32 Generation)
```

[Разбор связанной реализации](symbols-0160.md#sym-159872)

Комментарий исходника

```
Try to store an inventory if its generation is high enough.
Higher generation always wins. Returns true if stored.
Both MergeScanResult (scanner data) and ToggleGroupExpanded (Gather data)
use this single entry point so merge logic is centralized.
```

<a id="sym-159910"></a>

## SNasSHKBrowserPanel::RebuildFilteredItems

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 148 · prototype

```
void SNasSHKBrowserPanel::RebuildFilteredItems()
```

[Разбор связанной реализации](symbols-0160.md#sym-159874)

<a id="sym-159911"></a>

## SNasSHKBrowserPanel::UpdateBranchList

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 149 · prototype

```
void SNasSHKBrowserPanel::UpdateBranchList()
```

[Разбор связанной реализации](symbols-0160.md#sym-159867)

<a id="sym-159912"></a>

## SNasSHKBrowserPanel::UpdateStatusText

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 150 · prototype

```
void SNasSHKBrowserPanel::UpdateStatusText()
```

[Разбор связанной реализации](symbols-0160.md#sym-159871)

<a id="sym-159913"></a>

## SNasSHKBrowserPanel::ToggleGroupExpanded

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 153 · prototype

```
void SNasSHKBrowserPanel::ToggleGroupExpanded(const FString & GroupKey)
```

[Разбор связанной реализации](symbols-0160.md#sym-159877)

Комментарий исходника

```
--- Expand/collapse ---
```

<a id="sym-159914"></a>

## SNasSHKBrowserPanel::OnGenerateRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 156 · prototype

```
TSharedRef<ITableRow> SNasSHKBrowserPanel::OnGenerateRow(TSharedPtr<FNasBrowserItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0160.md#sym-159880)

Комментарий исходника

```
--- UI callbacks ---
```

<a id="sym-159915"></a>

## SNasSHKBrowserPanel::OnBranchSelected

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 157 · prototype

```
void SNasSHKBrowserPanel::OnBranchSelected(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0160.md#sym-159884)

<a id="sym-159916"></a>

## SNasSHKBrowserPanel::OnLoadEntry

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 158 · prototype

```
void SNasSHKBrowserPanel::OnLoadEntry(const FString & GroupKey,const FString & FormatKey)
```

[Разбор связанной реализации](symbols-0160.md#sym-159885)

<a id="sym-159917"></a>

## SNasSHKBrowserPanel::OnClearAllCache

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 159 · prototype

```
void SNasSHKBrowserPanel::OnClearAllCache()
```

[Разбор связанной реализации](symbols-0160.md#sym-159887)

<a id="sym-159918"></a>

## SNasSHKBrowserPanel::OnClearCachedEntry

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 160 · prototype

```
void SNasSHKBrowserPanel::OnClearCachedEntry(const FString & Branch,int32 CL,const FString & TargetType)
```

[Разбор связанной реализации](symbols-0160.md#sym-159889)

<a id="sym-159919"></a>

## SNasSHKBrowserPanel::OnBrowseLocal

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 161 · prototype

```
void SNasSHKBrowserPanel::OnBrowseLocal()
```

[Разбор связанной реализации](symbols-0160.md#sym-159891)

<a id="sym-159920"></a>

## SNasSHKBrowserPanel::ConfirmAndClearCache

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 163 · prototype

```
void SNasSHKBrowserPanel::ConfirmAndClearCache(const FText & Message,TFunction<void ()> OnConfirmed,const FString & GroupKeyToRefresh=FString ())
```

[Разбор связанной реализации](symbols-0160.md#sym-159886)

Комментарий исходника

```
Show confirmation dialog, then execute the clear operation and rescan.
```

<a id="sym-159921"></a>

## SNasSHKBrowserPanel::MakePendingKey

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 202 · function

```
FString SNasSHKBrowserPanel::MakePendingKey(const FString & GroupKey,const FString & FormatKey)
```

AST · строки 202–205

```
204 Возвращает GroupKey + TEXT("::") + FormatKey
```

<a id="sym-159922"></a>

## SNasSHKBrowserPanel::ScanFlagIndex

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SNasSHKBrowserPanel.h, строка 217 · function

```
int32 SNasSHKBrowserPanel::ScanFlagIndex(EScanFlags Flag)
```

AST · строки 217–224

```
219 Объявляет — const uint32 Raw = static_cast<uint32>(Flag);
220 Вызывает checkf(Raw != 0 && FMath::IsPowerOfTwo(Raw), TEXT("ScanFlagIndex requires exactly one bit, got 0x%X"), Raw)
221 Объявляет — const int32 Idx = FMath::FloorLog2(Raw);
222 Вызывает check(Idx < NumScanSources)
223 Возвращает Idx
```

<a id="sym-159923"></a>

## SSHKEntryRow::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 32 · function

```
SSHKEntryRow::SLATE_BEGIN_ARGS(SSHKEntryRow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-159924"></a>

## SSHKEntryRow::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 33 · function

```
SSHKEntryRow::SLATE_ARGUMENT(int32,EntryIndex)
```

Границы Ctags · строки 33–52

```
40 Записывает в EntryIndex значение InArgs._EntryIndex
41 Записывает в Session значение InArgs._Session
42 Записывает в ColumnIds значение InArgs._ColumnIds
45 Если (Session.IsValid() && Session->StableShaderKeyAndValueArray.IsValidIndex(EntryIndex))
47   Объявляет — const FString Line = Session->StableShaderKeyAndValueArray[EntryIndex].ToString();
48   Вызывает Line.ParseIntoArray(CachedColumns, TEXT(","), false)
51 Вызывает SMultiColumnTableRow::Construct(SMultiColumnTableRow::FArguments().Padding(FMargin(2.f, 1.f)), OwnerTable)
```

<a id="sym-159925"></a>

## SSHKEntryRow::GenerateWidgetForColumn

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 54 · function

```
TSharedRef<SWidget> SSHKEntryRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 54–63

```
56 Вызывает check(ColumnIds)
57 Объявляет — const int32 ColIdx = ColumnIds->IndexOfByKey(InColumnName);
58 Объявляет — const FString& CellText = CachedColumns.IsValidIndex(ColIdx) ? CachedColumns[ColIdx] : FString();
60 Возвращает SNew(STextBlock) .Text(FText::FromString(CellText)) .Font(FCoreStyle::Get().GetFontStyle("SmallFont"))
```

<a id="sym-159926"></a>

## SSHKEntryListWidget::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 76 · function

```
void SSHKEntryListWidget::Construct(const FArguments & InArgs)
```

AST · строки 76–198

```
80 Объявляет — const FString Header = FStableShaderKeyAndValue::HeaderLine();
81 Объявляет — TArray<FString> Parts;
82 Вызывает Header.ParseIntoArray(Parts, TEXT(","), false)
83 Перебор — for (const FString& Part : Parts)
85   Вызывает ColumnIds.Add(FName(*Part))
90 Объявляет — TSharedPtr<SHeaderRow> HeaderRow = SNew(SHeaderRow);
91 Перебор — for (const FName& ColId : ColumnIds)
93   Вызывает HeaderRow->AddColumn( SHeaderRow::Column(ColId) .DefaultLabel(FText::FromName(ColId)) .FillWidth(1.f) )
101 Записывает в CommandList значение MakeShared<FUICommandList>()
102 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SSHKEntryListWidget::CopySelectedRows), FCanExecuteAction::CreateSP(this, &SSHKEntryListWidget::HasSelection))
107 Операция — ChildSlot [ SNew(SVerticalBox) // Filter bar + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 2.f) [ SNew(SHorizontalBox) // Hash search (convenience shortcut) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SBox) .WidthOverride(220.f) [ SAssignNew(HashSearchBox, SSearchBox) .HintText(LOCTEXT("HashSearchHint", "Hash contains...")) .OnTextCommitted_Lambda([this](const FText& Text, ETextCommit::Type CommitType) { if (CommitType != ETextCommit::OnEnter) { return; } const FString Hash = Text.ToString().TrimStartAndEnd(); if (Hash.IsEmpty()) { return; } const FText Expression = FText::FromString(FString::Printf(TEXT("shader.hash contains %s"), *Hash)); OnFilterCommitted(Expression, ETextCommit::OnEnter); HashSearchBox->SetText(FText::GetEmpty()); }) ] ] // Full expression filter + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSuggestionTextBox) .HintText(LOCTEXT("FilterHint", "Filter: asset.class == Material && shader.type contains BasePass")) .OnTextCommitted(FOnTextCommitted::CreateSP(this, &SSHKEntryListWidget::OnFilterCommitted)) .OnShowingSuggestions_Lambda([this](const FString& Text, TArray<FString>& OutSuggestions) { GetFilterSuggestions(Text, OutSuggestions); }) .ClearKeyboardFocusOnCommit(false) ] ] // Filter tags + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 0.f) [ SAssignNew(FilterTagBox, SWrapBox) .UseAllottedSize(true) ] // Status line + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 2.f) [ SAssignNew(StatusText, STextBlock) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] // List view + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(ListView, SListView<TSharedPtr<int32>>) .ListItemsSource(&VisibleEntryIndices) .OnGenerateRow(this, &SSHKEntryListWidget::OnGenerateRow) .SelectionMode(ESelectionMode::Multi) .HeaderRow(HeaderRow.ToSharedRef()) .OnKeyDownHandler_Lambda([this](const FGeometry&, const FKeyEvent& KeyEvent) -> FReply { return CommandList->ProcessCommandBindings(KeyEvent) ? FReply::Handled() : FReply::Unhandled(); }) .OnContextMenuOpening_Lambda([this]() -> TSharedPtr<SWidget> { if (!HasSelection()) { return nullptr; } FMenuBuilder MenuBuilder(true, CommandList); MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy); return MenuBuilder.MakeWidget(); }) ] ]
```

<a id="sym-159927"></a>

## SSHKEntryListWidget::Construct::__anon69385da90102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 129 · function

```
SSHKEntryListWidget::Construct::__anon69385da90102(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 129–136

```
128 Захват лямбды — [this]
130 Если (CommitType != ETextCommit::OnEnter)
130   Завершает вызов без значения
131 Объявляет — const FString Hash = Text.ToString().TrimStartAndEnd();
132 Если (Hash.IsEmpty())
132   Завершает вызов без значения
133 Объявляет — const FText Expression = FText::FromString(FString::Printf(TEXT("shader.hash contains %s"), *Hash));
134 Вызывает OnFilterCommitted(Expression, ETextCommit::OnEnter)
135 Вызывает HashSearchBox->SetText(FText::GetEmpty())
```

<a id="sym-159928"></a>

## SSHKEntryListWidget::Construct::__anon69385da90202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 148 · function

```
SSHKEntryListWidget::Construct::__anon69385da90202(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Вызывает GetFilterSuggestions(Text, OutSuggestions)
```

<a id="sym-159929"></a>

## SSHKEntryListWidget::Construct::__anon69385da90302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 183 · function

```
FReply SSHKEntryListWidget::Construct::__anon69385da90302(const FGeometry&, const FKeyEvent& KeyEvent)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [this]
184 Возвращает CommandList->ProcessCommandBindings(KeyEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-159930"></a>

## SSHKEntryListWidget::Construct::__anon69385da90402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 187 · function

```
TSharedPtr<SWidget> SSHKEntryListWidget::Construct::__anon69385da90402()
```

Лямбда AST · строки 187–195

```
186 Захват лямбды — [this]
188 Если (!HasSelection())
190   Возвращает nullptr
192 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
193 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
194 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-159931"></a>

## SSHKEntryListWidget::SetSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 200 · function

```
void SSHKEntryListWidget::SetSession(TSharedPtr<FShaderAuditSession> InSession)
```

AST · строки 200–220

```
202 Записывает в Session значение InSession
203 Вызывает ActiveFilters.Empty()
204 Вызывает ActiveFilterStrings.Empty()
207 Вызывает AllEntryIndices.Empty()
208 Если (Session.IsValid())
210   Объявляет — const int32 Total = Session->StableShaderKeyAndValueArray.Num();
211   Вызывает AllEntryIndices.Reserve(Total)
212   Цикл — for (int32 Idx = 0; Idx < Total; ++Idx)
214     Вызывает AllEntryIndices.Add(MakeShared<int32>(Idx))
218 Вызывает RebuildFilterTags()
219 Вызывает ApplyFilters()
```

<a id="sym-159932"></a>

## SSHKEntryListWidget::OnFilterCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 226 · function

```
void SSHKEntryListWidget::OnFilterCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 226–251

```
228 Если (CommitType != ETextCommit::OnEnter || !Session.IsValid())
230   Завершает вызов без значения
233 Объявляет — const FString Expression = Text.ToString().TrimStartAndEnd();
234 Если (Expression.IsEmpty())
236   Завершает вызов без значения
239 Объявляет — FShaderFilterNode Root;
240 Объявляет — FString Error;
241 Если (!FShaderFilterNode::Parse(Expression, Root, Error))
243   Вызывает UE_LOGF(LogShaderAudit, Warning, "Filter parse error: %ls", *Error)
244   Завершает вызов без значения
247 Вызывает ActiveFilters.Add(MoveTemp(Root))
248 Вызывает ActiveFilterStrings.Add(Expression)
249 Вызывает RebuildFilterTags()
250 Вызывает ApplyFilters()
```

<a id="sym-159933"></a>

## SSHKEntryListWidget::RemoveFilter

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 253 · function

```
void SSHKEntryListWidget::RemoveFilter(int32 Index)
```

AST · строки 253–262

```
255 Если (ActiveFilters.IsValidIndex(Index))
257   Вызывает ActiveFilters.RemoveAt(Index)
258   Вызывает ActiveFilterStrings.RemoveAt(Index)
259   Вызывает RebuildFilterTags()
260   Вызывает ApplyFilters()
```

<a id="sym-159934"></a>

## SSHKEntryListWidget::ApplyFilters

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 264 · function

```
void SSHKEntryListWidget::ApplyFilters()
```

AST · строки 264–322

```
266 Вызывает VisibleEntryIndices.Empty()
268 Если (!Session.IsValid())
270   Если (StatusText.IsValid())
272     Вызывает StatusText->SetText(LOCTEXT("NoSession", "No session loaded"))
274   Если (ListView.IsValid())
276     Вызывает ListView->RequestListRefresh()
278   Завершает вызов без значения
281 Объявляет — const int32 Total = Session->StableShaderKeyAndValueArray.Num();
283 Если (ActiveFilters.Num() == 0)
286   Записывает в VisibleEntryIndices значение AllEntryIndices
288 Иначе
290   Объявляет — TBitArray<> Visible;
291   Вызывает BuildVisibleShaders(*Session, ActiveFilters, /*MaxRefCount=*/ 0, Visible)
293   Цикл — for (TConstSetBitIterator<> It(Visible); It; ++It)
295     Объявляет — const int32 Idx = It.GetIndex();
296     Вызывает check(AllEntryIndices.IsValidIndex(Idx))
297     Вызывает VisibleEntryIndices.Add(AllEntryIndices[Idx])
301 Если (StatusText.IsValid())
303   Если (ActiveFilters.Num() == 0)
305     Вызывает StatusText->SetText(FText::Format( LOCTEXT("StatusAll", "Showing all {0} entries"), FText::AsNumber(Total)))
309   Иначе
311     Вызывает StatusText->SetText(FText::Format( LOCTEXT("StatusFiltered", "Showing {0} of {1} entries"), FText::AsNumber(VisibleEntryIndices.Num()), FText::AsNumber(Total)))
318 Если (ListView.IsValid())
320   Вызывает ListView->RequestListRefresh()
```

<a id="sym-159935"></a>

## SSHKEntryListWidget::RebuildFilterTags

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 324 · function

```
void SSHKEntryListWidget::RebuildFilterTags()
```

AST · строки 324–377

```
326 Если (!FilterTagBox.IsValid())
328   Завершает вызов без значения
331 Вызывает FilterTagBox->ClearChildren()
333 Цикл — for (int32 Idx = 0; Idx < ActiveFilterStrings.Num(); ++Idx)
335   Объявляет — const int32 FilterIndex = Idx;
337   Операция — FilterTagBox->AddSlot() .Padding(2.f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(6.f, 2.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(ActiveFilterStrings[Idx])) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(0) .OnClicked_Lambda([this, FilterIndex]() -> FReply { RemoveFilter(FilterIndex); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("RemoveFilter", "x")) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ] ] ]
```

<a id="sym-159936"></a>

## SSHKEntryListWidget::RebuildFilterTags::__anon69385da90502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 364 · function

```
FReply SSHKEntryListWidget::RebuildFilterTags::__anon69385da90502()
```

Лямбда AST · строки 364–367

```
363 Захват лямбды — [this, FilterIndex]
365 Вызывает RemoveFilter(FilterIndex)
366 Возвращает FReply::Handled()
```

<a id="sym-159937"></a>

## SSHKEntryListWidget::FormatEntryAsCSV

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 383 · function

```
FString SSHKEntryListWidget::FormatEntryAsCSV(int32 EntryIndex) const
```

AST · строки 383–388

```
385 Вызывает check(Session.IsValid())
386 Вызывает check(Session->StableShaderKeyAndValueArray.IsValidIndex(EntryIndex))
387 Возвращает Session->StableShaderKeyAndValueArray[EntryIndex].ToString()
```

<a id="sym-159938"></a>

## SSHKEntryListWidget::CopySelectedRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 390 · function

```
void SSHKEntryListWidget::CopySelectedRows()
```

AST · строки 390–421

```
392 Если (!Session.IsValid() || !ListView.IsValid())
394   Завершает вызов без значения
397 Объявляет — TArray<TSharedPtr<int32>> Selected = ListView->GetSelectedItems();
398 Если (Selected.Num() == 0)
400   Завершает вызов без значения
403 Объявляет — FString Clipboard;
406 Объявляет — FString Header = FStableShaderKeyAndValue::HeaderLine();
407 Обновляет Clipboard операцией += с Header
408 Обновляет Clipboard операцией += с TEXT("\n")
411 Перебор — for (const TSharedPtr<int32>& Item : Selected)
413   Если (Item.IsValid())
415     Обновляет Clipboard операцией += с FormatEntryAsCSV(*Item)
416     Обновляет Clipboard операцией += с TEXT("\n")
420 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Clipboard)
```

<a id="sym-159939"></a>

## SSHKEntryListWidget::HasSelection

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 423 · function

```
bool SSHKEntryListWidget::HasSelection() const
```

AST · строки 423–426

```
425 Возвращает ListView.IsValid() && ListView->GetNumItemsSelected() > 0
```

<a id="sym-159940"></a>

## SSHKEntryListWidget::OnGenerateRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 432 · function

```
TSharedRef<ITableRow> SSHKEntryListWidget::OnGenerateRow(TSharedPtr<int32> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 432–438

```
434 Возвращает SNew(SSHKEntryRow, OwnerTable) .EntryIndex(Item.IsValid() ? *Item : 0) .Session(Session) .ColumnIds(&ColumnIds)
```

<a id="sym-159941"></a>

## SSHKEntryListWidget::GetFilterSuggestions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.cpp, строка 444 · function

```
void SSHKEntryListWidget::GetFilterSuggestions(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 444–447

```
446 Вызывает GetShaderFilterSuggestions(Text, Session.Get(), OutSuggestions)
```

<a id="sym-159942"></a>

## SSHKEntryListWidget::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 22 · function

```
SSHKEntryListWidget::SLATE_BEGIN_ARGS(SSHKEntryListWidget)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-159943"></a>

## SSHKEntryListWidget::SLATE_END_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 23 · prototype

```
SSHKEntryListWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-159944"></a>

## SSHKEntryListWidget::SetSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 28 · prototype

```
void SSHKEntryListWidget::SetSession(TSharedPtr<FShaderAuditSession> InSession)
```

[Разбор связанной реализации](symbols-0160.md#sym-159931)

Комментарий исходника

```
Set (or change) the active session. Rebuilds the entry list.
```

<a id="sym-159945"></a>

## SSHKEntryListWidget::ApplyFilters

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 32 · prototype

```
void SSHKEntryListWidget::ApplyFilters()
```

[Разбор связанной реализации](symbols-0160.md#sym-159934)

Комментарий исходника

```
Rebuild VisibleEntryIndices from ActiveFilters, then refresh the list.
```

<a id="sym-159946"></a>

## SSHKEntryListWidget::RebuildFilterTags

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 35 · prototype

```
void SSHKEntryListWidget::RebuildFilterTags()
```

[Разбор связанной реализации](symbols-0160.md#sym-159935)

Комментарий исходника

```
Rebuild the filter tag pills in the tag bar.
```

<a id="sym-159947"></a>

## SSHKEntryListWidget::OnFilterCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 38 · prototype

```
void SSHKEntryListWidget::OnFilterCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0160.md#sym-159932)

Комментарий исходника

```
Called when the user presses Enter in the filter box.
```

<a id="sym-159948"></a>

## SSHKEntryListWidget::RemoveFilter

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 41 · prototype

```
void SSHKEntryListWidget::RemoveFilter(int32 Index)
```

[Разбор связанной реализации](symbols-0160.md#sym-159933)

Комментарий исходника

```
Remove a filter by index.
```

<a id="sym-159949"></a>

## SSHKEntryListWidget::CopySelectedRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 44 · prototype

```
void SSHKEntryListWidget::CopySelectedRows()
```

[Разбор связанной реализации](symbols-0160.md#sym-159938)

Комментарий исходника

```
Copy selected rows to clipboard as comma-separated text.
```

<a id="sym-159950"></a>

## SSHKEntryListWidget::HasSelection

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 47 · prototype

```
bool SSHKEntryListWidget::HasSelection() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159939)

Комментарий исходника

```
True if at least one row is selected.
```

<a id="sym-159951"></a>

## SSHKEntryListWidget::FormatEntryAsCSV

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 50 · prototype

```
FString SSHKEntryListWidget::FormatEntryAsCSV(int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159937)

Комментарий исходника

```
Format a single SHK entry as a comma-separated row string.
```

<a id="sym-159952"></a>

## SSHKEntryListWidget::OnGenerateRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 53 · prototype

```
TSharedRef<class ITableRow> SSHKEntryListWidget::OnGenerateRow(TSharedPtr<int32> Item,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0160.md#sym-159940)

Комментарий исходника

```
Row generator callback for SListView.
```

<a id="sym-159953"></a>

## SSHKEntryListWidget::GetFilterSuggestions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SSHKEntryListWidget.h, строка 56 · prototype

```
void SSHKEntryListWidget::GetFilterSuggestions(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0160.md#sym-159941)

Комментарий исходника

```
Populate autocomplete suggestions for the filter text box.
```

<a id="sym-159954"></a>

## SShaderAuditOverviewCard::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditOverviewCard.cpp, строка 15 · function

```
void SShaderAuditOverviewCard::Construct(const FArguments & InArgs)
```

AST · строки 15–175

```
17 Объявляет — TSharedPtr<FShaderAuditSession> Session = InArgs._Session;
18 Если (!Session.IsValid())
20   Завершает вызов без значения
24 Операция — struct FFreqStats { int32 Count = 0; uint64 Size = 0; }
29 Объявляет — TMap<FName, FFreqStats> FrequencyStats;
30 Объявляет — uint64 UniqueBytes = 0;
31 Объявляет — uint64 DiskBytes = 0;
32 Объявляет — bool bHasSize = false;
34 Перебор — for (const FShaderAuditSession::FUniqueShader& Shader : Session->UniqueShaders)
36   Если (Shader.CompressedSize > 0)
38     Записывает в bHasSize значение true
40   Обновляет UniqueBytes операцией += с Shader.CompressedSize
41   Обновляет DiskBytes операцией += с (uint64)Shader.CompressedSize * FMath::Max<uint16>(Shader.ArchiveCount, 1)
43   Если (Shader.FirstEntryIdx != INDEX_NONE)
45     Объявляет — const FName Frequency = Session->StableShaderKeyAndValueArray[Shader.FirstEntryIdx].TargetFrequency;
46     Объявляет — FFreqStats& Stats = FrequencyStats.FindOrAdd(Frequency);
47     Операция — Stats.Count++
48     Обновляет Stats.Size операцией += с Shader.CompressedSize
53 Объявляет — TArray<FName> SortedFrequencies;
54 Вызывает FrequencyStats.GetKeys(SortedFrequencies)
55 Вызывает SortedFrequencies.Sort([&FrequencyStats](const FName& A, const FName& B) { const FFreqStats& SA = FrequencyStats.FindChecked(A); const FFreqStats& SB = FrequencyStats.FindChecked(B); if (SA.Size != SB.Size) { return SA.Size > SB.Size; } if (SA.Count != SB.Count) { return SA.Count > SB.Count; } return FNameLexicalLess()(A, B); })
64 Объявляет — FSlateFontInfo BigFont = FAppStyle::GetFontStyle("NormalFont");
65 Записывает в BigFont.Size значение 24
67 Объявляет — FSlateFontInfo SmallFont = FAppStyle::GetFontStyle("NormalFont");
68 Записывает в SmallFont.Size значение 10
71 Объявляет — TSharedRef<SWrapBox> FrequencyWrap = SNew(SWrapBox).UseAllottedSize(true);
72 Перебор — for (const FName& Freq : SortedFrequencies)
74   Объявляет — const FFreqStats& Stats = FrequencyStats.FindChecked(Freq);
75   Если (Stats.Count <= 0)
77     Переходит к следующей итерации — continue;
81   Объявляет — FString Label = FString::Printf(TEXT("%s: %s"), *Freq.ToString(), *FText::AsNumber(Stats.Count).ToString());
82   Если (bHasSize && Stats.Size > 0)
84     Обновляет Label операцией += с FString::Printf(TEXT(" (%s)"), *UE::ShaderAudit::Utils::FormatBytes(Stats.Size))
87   Операция — FrequencyWrap->AddSlot() .Padding(0.0f, 0.0f, 16.0f, 4.0f) [ SNew(STextBlock) .Text(FText::FromString(Label)) ]
96 Объявляет — auto MakeStatColumn = [&BigFont](const FText& Label, const FText& Value) -> TSharedRef<SVerticalBox> { return SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SVerticalBox::Slot().AutoHeight() [ SNew(STextBlock) .Text(Value) .Font(BigFont) ]; };
113 Объявляет — TSharedRef<SHorizontalBox> StatsRow = SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.0f, 0.0f, 32.0f, 0.0f).VAlign(VAlign_Bottom) [ MakeStatColumn( LOCTEXT("UniqueShadersLabel", "Unique Shaders"), FText::AsNumber(Session->UniqueShaders.Num())) ] + SHorizontalBox::Slot().AutoWidth().Padding(0.0f, 0.0f, 32.0f, 0.0f).VAlign(VAlign_Bottom) [ MakeStatColumn( LOCTEXT("TotalMaterialsLabel", "Total Materials"), FText::AsNumber(Session->UniqueMaterials.Num())) ];
127 Если (bHasSize)
129   Операция — StatsRow->AddSlot() .AutoWidth() .Padding(0.0f, 0.0f, 32.0f, 0.0f) .VAlign(VAlign_Bottom) [ MakeStatColumn( LOCTEXT("UniqueSizeLabel", "Unique Size"), FText::FromString(UE::ShaderAudit::Utils::FormatBytes(UniqueBytes))) ]
139   Если (DiskBytes > UniqueBytes)
141     Объявляет — const double Percent = ((double)DiskBytes / UniqueBytes - 1.0) * 100.0;
142     Объявляет — FString DiskText = FString::Printf(TEXT("%s (+%.0f%%)"), *UE::ShaderAudit::Utils::FormatBytes(DiskBytes), Percent);
144     Операция — StatsRow->AddSlot() .AutoWidth() .VAlign(VAlign_Bottom) [ MakeStatColumn( LOCTEXT("DiskSizeLabel", "Disk Size (cross-archive duplication)"), FText::FromString(DiskText)) ]
156 Объявляет — TSharedRef<SVerticalBox> CardContent = SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(0.0f, 0.0f, 0.0f, 8.0f) [ StatsRow ] + SVerticalBox::Slot().AutoHeight() [ FrequencyWrap ];
166 Операция — ChildSlot [ SNew(SBorder) .Padding(12.0f) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ CardContent ] ]
```

<a id="sym-159955"></a>

## SShaderAuditOverviewCard::Construct::__anon0293f7b00102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditOverviewCard.cpp, строка 56 · function

```
SShaderAuditOverviewCard::Construct::__anon0293f7b00102(const FName& A, const FName& B)
```

Лямбда AST · строки 56–62

```
55 Захват лямбды — [&FrequencyStats]
57 Объявляет — const FFreqStats& SA = FrequencyStats.FindChecked(A);
58 Объявляет — const FFreqStats& SB = FrequencyStats.FindChecked(B);
59 Если (SA.Size != SB.Size)
59   Возвращает SA.Size > SB.Size
60 Если (SA.Count != SB.Count)
60   Возвращает SA.Count > SB.Count
61 Возвращает FNameLexicalLess()(A, B)
```

<a id="sym-159956"></a>

## SShaderAuditOverviewCard::Construct::__anon0293f7b00202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditOverviewCard.cpp, строка 97 · function

```
TSharedRef<SVerticalBox> SShaderAuditOverviewCard::Construct::__anon0293f7b00202(const FText& Label, const FText& Value)
```

Лямбда AST · строки 97–111

```
96 Захват лямбды — [&BigFont]
98 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(STextBlock) .Text(Label) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SVerticalBox::Slot().AutoHeight() [ SNew(STextBlock) .Text(Value) .Font(BigFont) ]
```

<a id="sym-159957"></a>

## SShaderAuditOverviewCard::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditOverviewCard.h, строка 13 · function

```
SShaderAuditOverviewCard::SLATE_BEGIN_ARGS(SShaderAuditOverviewCard)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-159958"></a>

## SShaderAuditOverviewCard::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditOverviewCard.h, строка 14 · prototype

```
SShaderAuditOverviewCard::SLATE_ARGUMENT(TSharedPtr<FShaderAuditSession>,Session)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-159959"></a>

## OpenSessionAsTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 29 · function

```
TSharedPtr<SDockTab> OpenSessionAsTab(TSharedPtr<FShaderAuditSession> InSession,TSharedPtr<FTabManager> InTabManager,FName TabType,const FOnExtendShaderAssetContextMenu & InOnExtendAssetContextMenu,const FOnOpenShaderAssetInContentBrowser & InOnOpenAssetInContentBrowser,const FOnFetchMaterialHierarchy & InOnFetchMaterialHierarchy,TFunction<void (TSharedPtr<FShaderAuditSession>)> OnActivated=nullptr,TFunction<void (int32)> OnClosed=nullptr)
```

AST · строки 29–75

```
39 Если (!InSession.IsValid() || !InTabManager.IsValid())
41   Возвращает nullptr
44 Объявляет — const FString TabLabel = InSession->SessionName.IsEmpty() ? FPaths::GetCleanFilename(InSession->Filename) : InSession->SessionName;
48 Объявляет — TSharedRef<SDockTab> Tab = SNew(SDockTab) .TabRole(ETabRole::DocumentTab) .Label(FText::FromString(TabLabel));
52 Вызывает Tab->SetContent( SNew(SShaderSessionView) .Session(InSession) .OnExtendAssetContextMenu(InOnExtendAssetContextMenu) .OnOpenAssetInContentBrowser(InOnOpenAssetInContentBrowser) .OnFetchMaterialHierarchy(InOnFetchMaterialHierarchy))
59 Если (OnActivated)
61   Вызывает Tab->SetOnTabActivated(SDockTab::FOnTabActivatedCallback::CreateLambda( [OnActivated, InSession](TSharedRef<SDockTab>, ETabActivationCause) { OnActivated(InSession); }))
65 Если (OnClosed)
67   Объявляет — const int32 SessionId = InSession->SessionId;
68   Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda( [OnClosed, SessionId](TSharedRef<SDockTab>) { OnClosed(SessionId); }))
72 Вызывает InTabManager->InsertNewDocumentTab(TabType, FTabManager::FLiveTabSearch(TabType), Tab)
74 Возвращает Tab
```

<a id="sym-159960"></a>

## OpenSessionAsTab::__anonaae5f3030102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 62 · function

```
OpenSessionAsTab::__anonaae5f3030102(TSharedRef<SDockTab>, ETabActivationCause)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [OnActivated, InSession]
62 Вызывает OnActivated(InSession)
```

<a id="sym-159961"></a>

## OpenSessionAsTab::__anonaae5f3030202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 69 · function

```
OpenSessionAsTab::__anonaae5f3030202(TSharedRef<SDockTab>)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [OnClosed, SessionId]
69 Вызывает OnClosed(SessionId)
```

<a id="sym-159962"></a>

## SShaderAuditWidget::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 77 · function

```
void SShaderAuditWidget::Construct(const FArguments & InArgs)
```

AST · строки 77–133

```
79 Записывает в SessionsChangedEvent значение InArgs._OnSessionsChangedEvent
81 Записывает в OnExtendAssetContextMenuHook значение InArgs._OnExtendAssetContextMenu
82 Записывает в OnOpenAssetInContentBrowserHook значение InArgs._OnOpenAssetInContentBrowser
83 Записывает в OnNavigateToAssetHook значение InArgs._OnNavigateToAsset
84 Записывает в OnFetchMaterialHierarchyHook значение InArgs._OnFetchMaterialHierarchy
87 Записывает в HostTab значение SNew(SDockTab).TabRole(ETabRole::MajorTab)
88 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(HostTab.ToSharedRef())
91 Вызывает TabManager->RegisterTabSpawner(SessionDocTabType, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab).TabRole(ETabRole::DocumentTab); }))
98 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("ShaderAuditLayout_v3") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->SetHideTabWell(false) ->AddTab(SessionDocTabType, ETabState::ClosedTab) ) );
112 Объявляет — const TSharedRef<SWidget> DockArea = TabManager->RestoreFrom(Layout, TSharedPtr<SWindow>()).ToSharedRef();
114 Операция — ChildSlot [ DockArea ]
120 Если (SessionsChangedEvent)
122   Записывает в SessionsChangedHandle значение SessionsChangedEvent->AddSP(this, &SShaderAuditWidget::HandleSessionsChanged)
126 Вызывает SpawnBrowserTab()
129 Перебор — for (const TSharedPtr<FShaderAuditSession>& Session : FShaderAuditSession::GetSessions())
131   Вызывает SpawnSessionTab(Session)
```

<a id="sym-159963"></a>

## SShaderAuditWidget::Construct::__anonaae5f3030302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 93 · function

```
TSharedRef<SDockTab> SShaderAuditWidget::Construct::__anonaae5f3030302(const FSpawnTabArgs&)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Возвращает SNew(SDockTab).TabRole(ETabRole::DocumentTab)
```

<a id="sym-159964"></a>

## SShaderAuditWidget::~SShaderAuditWidget

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 135 · function

```
SShaderAuditWidget::~SShaderAuditWidget()
```

AST · строки 135–141

```
137 Если (SessionsChangedEvent && SessionsChangedHandle.IsValid())
139   Вызывает SessionsChangedEvent->Remove(SessionsChangedHandle)
```

<a id="sym-159965"></a>

## SShaderAuditWidget::SpawnBrowserTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 143 · function

```
void SShaderAuditWidget::SpawnBrowserTab()
```

AST · строки 143–172

```
146 Если (TSharedPtr<SDockTab> Existing = BrowserTab.Pin())
148   Вызывает Existing->ActivateInParent(ETabActivationCause::SetDirectly)
149   Завершает вызов без значения
152 Если (!TabManager.IsValid())
154   Завершает вызов без значения
157 Объявляет — static constexpr const TCHAR* TabLabel = TEXT("Open SHK");
159 Объявляет — TSharedRef<SDockTab> Tab = SNew(SDockTab) .TabRole(ETabRole::DocumentTab) .Label(FText::FromString(TabLabel)) [ SNew(SNasSHKBrowserPanel) .OnSessionsLoaded(FOnSessionsLoaded::CreateLambda([this]() { HandleSessionsChanged(); })) ];
170 Вызывает TabManager->InsertNewDocumentTab(SessionDocTabType, FTabManager::ESearchPreference::PreferLiveTab, Tab)
171 Записывает в BrowserTab значение Tab
```

<a id="sym-159966"></a>

## SShaderAuditWidget::SpawnBrowserTab::__anonaae5f3030402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 165 · function

```
SShaderAuditWidget::SpawnBrowserTab::__anonaae5f3030402()
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this]
166 Вызывает HandleSessionsChanged()
```

<a id="sym-159967"></a>

## SShaderAuditWidget::ShowBrowserTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 174 · function

```
void SShaderAuditWidget::ShowBrowserTab()
```

Передаёт управление SpawnBrowserTab без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает SpawnBrowserTab()
```

<a id="sym-159968"></a>

## SShaderAuditWidget::HandleSessionsChanged

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 179 · function

```
void SShaderAuditWidget::HandleSessionsChanged()
```

AST · строки 179–187

```
182 Объявляет — TArray<TSharedPtr<FShaderAuditSession>>& Sessions = FShaderAuditSession::GetSessions();
183 Если (Sessions.Num() > 0)
185   Вызывает SpawnSessionTab(Sessions.Last())
```

<a id="sym-159969"></a>

## SShaderAuditWidget::SpawnSessionTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 189 · function

```
void SShaderAuditWidget::SpawnSessionTab(TSharedPtr<FShaderAuditSession> Session)
```

AST · строки 189–234

```
191 Если (!Session.IsValid())
193   Завершает вызов без значения
197 Объявляет — const int32 Key = Session->SessionId;
198 Если (TWeakPtr<SDockTab>* Existing = OpenSessionTabs.Find(Key))
200   Если (TSharedPtr<SDockTab> Tab = Existing->Pin())
202     Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
203     Завершает вызов без значения
206   Вызывает OpenSessionTabs.Remove(Key)
210 Объявляет — TWeakPtr<SShaderAuditWidget> WeakThis(SharedThis(this));
211 Объявляет — auto OnClosed = [WeakThis](int32 ClosedSessionId) { TSharedPtr<SShaderAuditWidget> This = WeakThis.Pin(); if (!This.IsValid()) { return; } This->OpenSessionTabs.Remove(ClosedSessionId); FShaderAuditSession::CloseSession(ClosedSessionId); if (This->SessionsChangedEvent.IsValid()) { This->SessionsChangedEvent->Broadcast(); } };
226 Объявляет — TSharedPtr<SDockTab> NewTab = OpenSessionAsTab(Session, TabManager, SessionDocTabType, OnExtendAssetContextMenuHook, OnOpenAssetInContentBrowserHook, OnFetchMaterialHierarchyHook, nullptr, OnClosed);
230 Если (NewTab.IsValid())
232   Вызывает OpenSessionTabs.Add(Key, NewTab)
```

<a id="sym-159970"></a>

## SShaderAuditWidget::SpawnSessionTab::__anonaae5f3030502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 212 · function

```
SShaderAuditWidget::SpawnSessionTab::__anonaae5f3030502(int32 ClosedSessionId)
```

Лямбда AST · строки 212–224

```
211 Захват лямбды — [WeakThis]
213 Объявляет — TSharedPtr<SShaderAuditWidget> This = WeakThis.Pin();
214 Если (!This.IsValid())
216   Завершает вызов без значения
218 Вызывает This->OpenSessionTabs.Remove(ClosedSessionId)
219 Вызывает FShaderAuditSession::CloseSession(ClosedSessionId)
220 Если (This->SessionsChangedEvent.IsValid())
222   Вызывает This->SessionsChangedEvent->Broadcast()
```

<a id="sym-159971"></a>

## SShaderAuditWidget::SpawnDiffTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 236 · function

```
void SShaderAuditWidget::SpawnDiffTab(TSharedPtr<FShaderAuditSession> SessionA,TSharedPtr<FShaderAuditSession> SessionB)
```

AST · строки 236–258

```
238 Если (!TabManager.IsValid() || !SessionA.IsValid() || !SessionB.IsValid())
240   Завершает вызов без значения
243 Объявляет — const FString FilenameA = FPaths::GetCleanFilename(SessionA->Filename);
244 Объявляет — const FString FilenameB = FPaths::GetCleanFilename(SessionB->Filename);
245 Объявляет — const FString TabLabel = FString::Printf(TEXT("Diff: %s vs %s"), *FilenameA, *FilenameB);
247 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::DocumentTab) .Label(FText::FromString(TabLabel)) [ SNew(SMaterialDiffTable) .SessionA(SessionA) .SessionB(SessionB) .OnNavigateToAsset(OnNavigateToAssetHook) ];
257 Вызывает TabManager->InsertNewDocumentTab(SessionDocTabType, FTabManager::ESearchPreference::PreferLiveTab, NewTab)
```

<a id="sym-159972"></a>

## SShaderAuditWidget::ShowDiffPicker

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 260 · function

```
void SShaderAuditWidget::ShowDiffPicker()
```

AST · строки 260–372

```
262 Объявляет — TArray<TSharedPtr<FShaderAuditSession>>& Sessions = FShaderAuditSession::GetSessions();
263 Если (Sessions.Num() < 2)
265   Завершает вызов без значения
269 Объявляет — TSharedPtr<TArray<TSharedPtr<FShaderAuditSession>>> ItemsA = MakeShared<TArray<TSharedPtr<FShaderAuditSession>>>(Sessions);
270 Объявляет — TSharedPtr<TArray<TSharedPtr<FShaderAuditSession>>> ItemsB = MakeShared<TArray<TSharedPtr<FShaderAuditSession>>>(Sessions);
272 Объявляет — TSharedPtr<TSharedPtr<FShaderAuditSession>> SelectedA = MakeShared<TSharedPtr<FShaderAuditSession>>(Sessions[0]);
273 Объявляет — TSharedPtr<TSharedPtr<FShaderAuditSession>> SelectedB = MakeShared<TSharedPtr<FShaderAuditSession>>(Sessions.Num() > 1 ? Sessions[1] : Sessions[0]);
275 Объявляет — auto MakeLabel = [](TSharedPtr<FShaderAuditSession> S) -> FText { if (!S.IsValid()) { return FText::GetEmpty(); } const FString Name = S->SessionName.IsEmpty() ? FPaths::GetCleanFilename(S->Filename) : S->SessionName; const FString Dir = FPaths::GetPath(S->Filename); return FText::FromString(FString::Printf(TEXT("%s  (%s)"), *Name, *Dir)); };
285 Объявляет — TSharedPtr<SWindow> PickerWindow;
287 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("DiffPickerTitle", "Diff Sessions")) .ClientSize(FVector2D(700, 160)) .IsTopmostWindow(true) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::FixedSize) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 12.f, 12.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0, 0, 8, 0) [ SNew(STextBlock).Text(LOCTEXT("SessionA", "Session A:")) ] + SHorizontalBox::Slot().FillWidth(1.f) [ SNew(SComboBox<TSharedPtr<FShaderAuditSession>>) .OptionsSource(ItemsA.Get()) .InitiallySelectedItem(*SelectedA) .OnSelectionChanged_Lambda([SelectedA](TSharedPtr<FShaderAuditSession> S, ESelectInfo::Type) { *SelectedA = S; }) .OnGenerateWidget_Lambda([MakeLabel](TSharedPtr<FShaderAuditSession> S) { return SNew(STextBlock).Text(MakeLabel(S)); }) .Content() [ SNew(STextBlock).Text_Lambda([SelectedA, MakeLabel]() { return MakeLabel(*SelectedA); }) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 4.f, 12.f, 4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center).Padding(0, 0, 8, 0) [ SNew(STextBlock).Text(LOCTEXT("SessionB", "Session B:")) ] + SHorizontalBox::Slot().FillWidth(1.f) [ SNew(SComboBox<TSharedPtr<FShaderAuditSession>>) .OptionsSource(ItemsB.Get()) .InitiallySelectedItem(*SelectedB) .OnSelectionChanged_Lambda([SelectedB](TSharedPtr<FShaderAuditSession> S, ESelectInfo::Type) { *SelectedB = S; }) .OnGenerateWidget_Lambda([MakeLabel](TSharedPtr<FShaderAuditSession> S) { return SNew(STextBlock).Text(MakeLabel(S)); }) .Content() [ SNew(STextBlock).Text_Lambda([SelectedB, MakeLabel]() { return MakeLabel(*SelectedB); }) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(12.f, 12.f, 12.f, 12.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0, 0, 8, 0) [ SNew(SButton) .Text(LOCTEXT("DiffBtn", "Diff")) .IsEnabled_Lambda([SelectedA, SelectedB]() { return SelectedA->IsValid() && SelectedB->IsValid() && *SelectedA != *SelectedB; }) .OnClicked_Lambda([this, SelectedA, SelectedB, &PickerWindow]() -> FReply { SpawnDiffTab(*SelectedA, *SelectedB); PickerWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CancelBtn", "Cancel")) .OnClicked_Lambda([&PickerWindow]() -> FReply { PickerWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ]
371 Вызывает FSlateApplication::Get().AddModalWindow(PickerWindow.ToSharedRef(), FSlateApplication::Get().GetActiveTopLevelRegularWindow())
```

<a id="sym-159973"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 276 · function

```
FText SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030602(TSharedPtr<FShaderAuditSession> S)
```

Лямбда AST · строки 276–283

```
275 Захват лямбды — []
277 Если (!S.IsValid())
277   Возвращает FText::GetEmpty()
278 Объявляет — const FString Name = S->SessionName.IsEmpty() ? FPaths::GetCleanFilename(S->Filename) : S->SessionName;
281 Объявляет — const FString Dir = FPaths::GetPath(S->Filename);
282 Возвращает FText::FromString(FString::Printf(TEXT("%s  (%s)"), *Name, *Dir))
```

<a id="sym-159974"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030702

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 310 · function

```
SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030702(TSharedPtr<FShaderAuditSession> S, ESelectInfo::Type)
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — [SelectedA]
310 Записывает в *SelectedA значение S
```

<a id="sym-159975"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030802

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 311 · function

```
SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030802(TSharedPtr<FShaderAuditSession> S)
```

Лямбда AST · строки 311–311

```
311 Захват лямбды — [MakeLabel]
311 Возвращает SNew(STextBlock).Text(MakeLabel(S))
```

<a id="sym-159976"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030902

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 314 · function

```
SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030902()
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [SelectedA, MakeLabel]
314 Возвращает MakeLabel(*SelectedA)
```

<a id="sym-159977"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030a02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 332 · function

```
SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030a02(TSharedPtr<FShaderAuditSession> S, ESelectInfo::Type)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [SelectedB]
332 Записывает в *SelectedB значение S
```

<a id="sym-159978"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030b02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 333 · function

```
SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030b02(TSharedPtr<FShaderAuditSession> S)
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [MakeLabel]
333 Возвращает SNew(STextBlock).Text(MakeLabel(S))
```

<a id="sym-159979"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030c02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 336 · function

```
SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030c02()
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [SelectedB, MakeLabel]
336 Возвращает MakeLabel(*SelectedB)
```

<a id="sym-159980"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030d02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 350 · function

```
SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030d02()
```

Лямбда AST · строки 350–350

```
350 Захват лямбды — [SelectedA, SelectedB]
350 Возвращает SelectedA->IsValid() && SelectedB->IsValid() && *SelectedA != *SelectedB
```

<a id="sym-159981"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030e02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 352 · function

```
FReply SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030e02()
```

Лямбда AST · строки 352–356

```
351 Захват лямбды — [this, SelectedA, SelectedB, &PickerWindow]
353 Вызывает SpawnDiffTab(*SelectedA, *SelectedB)
354 Вызывает PickerWindow->RequestDestroyWindow()
355 Возвращает FReply::Handled()
```

<a id="sym-159982"></a>

## SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030f02

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderAuditWidget.cpp, строка 363 · function

```
FReply SShaderAuditWidget::ShowDiffPicker::__anonaae5f3030f02()
```

Лямбда AST · строки 363–366

```
362 Захват лямбды — [&PickerWindow]
364 Вызывает PickerWindow->RequestDestroyWindow()
365 Возвращает FReply::Handled()
```

<a id="sym-159983"></a>

## SShaderDetailTableRow::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 36 · function

```
SShaderDetailTableRow::SLATE_BEGIN_ARGS(SShaderDetailTableRow)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-159984"></a>

## SShaderDetailTableRow::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 37 · function

```
SShaderDetailTableRow::SLATE_ARGUMENT(TSharedPtr<FShaderDetailRow>,Item)
```

Границы Ctags · строки 37–46

```
42 Записывает в Item значение InArgs._Item
43 Вызывает SMultiColumnTableRow<TSharedPtr<FShaderDetailRow>>::Construct( FSuperRowType::FArguments(), OwnerTableView)
```

<a id="sym-159985"></a>

## SShaderDetailTableRow::GenerateWidgetForColumn

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 48 · function

```
TSharedRef<SWidget> SShaderDetailTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 48–103

```
50 Объявляет — auto MakeSelectableText = [](const FText& InText, const FText& InToolTip = FText::GetEmpty()) -> TSharedRef<SWidget> { return SNew(SEditableText) .Text(InText) .ToolTipText(InToolTip.IsEmpty() ? InText : InToolTip) .IsReadOnly(true) .Style(&FCoreStyle::Get().GetWidgetStyle<FEditableTextStyle>("NormalEditableTextStyle")); };
59 Если (ColumnName == "ShaderType")
61   Возвращает MakeSelectableText(FText::FromName(Item->ShaderType))
63 Иначе
63   Если (ColumnName == "VFType")
65     Возвращает MakeSelectableText(FText::FromName(Item->VFType))
67   Иначе
67     Если (ColumnName == "Perm")
69       Возвращает MakeSelectableText(FText::FromName(Item->PermutationId))
71     Иначе
71       Если (ColumnName == "Hash")
73         Возвращает MakeSelectableText(FText::FromString(Item->HashString))
75       Иначе
75         Если (ColumnName == "RefCount")
77           Возвращает MakeSelectableText(Item->RefCount > 0 ? FText::AsNumber(Item->RefCount) : FText::GetEmpty())
79         Иначе
79           Если (ColumnName == "Size")
81             Возвращает MakeSelectableText(Item->Size > 0 ? FText::FromString(UE::ShaderAudit::Utils::FormatBytes(static_cast<uint64>(Item->Size))) : FText::GetEmpty())
83           Иначе
83             Если (ColumnName == "Name")
85               Возвращает MakeSelectableText( FText::FromString(Item->Label), FText::FromString(Item->AssetPath.IsEmpty() ? Item->HashString : Item->AssetPath))
89             Иначе
89               Если (ColumnName == "Class")
91                 Возвращает MakeSelectableText(FText::FromString(Item->ClassName))
93               Иначе
93                 Если (ColumnName == "Shaders")
95                   Возвращает MakeSelectableText(FText::AsNumber(Item->ShaderCount))
97                 Иначе
97                   Если (ColumnName == "Cost")
99                     Возвращает MakeSelectableText(Item->Cost > 0.f ? FText::FromString(UE::ShaderAudit::Utils::FormatCost(Item->Cost, Item->bSizeWeighted)) : FText::GetEmpty())
102 Возвращает SNullWidget::NullWidget
```

<a id="sym-159986"></a>

## SShaderDetailTableRow::GenerateWidgetForColumn::__anon4fc98d8f0102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 51 · function

```
TSharedRef<SWidget> SShaderDetailTableRow::GenerateWidgetForColumn::__anon4fc98d8f0102(const FText& InText, const FText& InToolTip = FText::GetEmpty())
```

Лямбда AST · строки 51–57

```
50 Захват лямбды — []
52 Возвращает SNew(SEditableText) .Text(InText) .ToolTipText(InToolTip.IsEmpty() ? InText : InToolTip) .IsReadOnly(true) .Style(&FCoreStyle::Get().GetWidgetStyle<FEditableTextStyle>("NormalEditableTextStyle"))
```

<a id="sym-159987"></a>

## SShaderCostTreeMap::SetSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 115 · function

```
void SShaderCostTreeMap::SetSession(TSharedPtr<FShaderAuditSession> InSession)
```

AST · строки 115–122

```
117 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::SetSession)
118 Записывает в Session значение InSession
120 Вызывает ApplyFilters()
121 Вызывает NavigateTo(TEXT("/"))
```

<a id="sym-159988"></a>

## SShaderCostTreeMap::ClearData

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 124 · function

```
void SShaderCostTreeMap::ClearData()
```

AST · строки 124–164

```
126 Вызывает Session.Reset()
127 Вызывает VisibleShaders.Empty()
128 Вызывает RootFolderData.Reset()
129 Вызывает FolderNodeMap.Empty()
130 Вызывает SidebarRootNodes.Empty()
131 Вызывает DetailRows.Empty()
132 Записывает в NavigationHistory значение { TEXT("/") }
133 Записывает в HistoryIndex значение 0
136 Вызывает RootTreeMapNode->Children.Empty()
137 Записывает в RootTreeMapNode->Name значение TEXT("/")
138 Вызывает RootTreeMapNode->LogicalName.Empty()
139 Записывает в RootTreeMapNode->Size значение 0.0f
141 Если (TreeMapWidget.IsValid())
143   Вызывает TreeMapWidget->SetTreeRoot(RootTreeMapNode.ToSharedRef(), false)
144   Вызывает TreeMapWidget->RebuildTreeMap(false)
146   Вызывает TreeMapWidget->Invalidate(EInvalidateWidgetReason::Paint)
148 Если (FolderTreeWidget.IsValid())
150   Вызывает FolderTreeWidget->RequestTreeRefresh()
152 Если (FolderDetailListWidget.IsValid())
154   Вызывает FolderDetailListWidget->RequestListRefresh()
156 Если (ShaderDetailListWidget.IsValid())
158   Вызывает ShaderDetailListWidget->RequestListRefresh()
160 Если (DetailSwitcher.IsValid())
162   Вызывает DetailSwitcher->SetActiveWidgetIndex(0)
```

<a id="sym-159989"></a>

## SShaderCostTreeMap::IsMaterialHierarchyMode

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 166 · function

```
bool SShaderCostTreeMap::IsMaterialHierarchyMode() const
```

AST · строки 166–169

```
168 Возвращает TreeMapMode == ETreeMapMode::MaterialHierarchy && Session.IsValid() && Session->HasMaterialHierarchy()
```

<a id="sym-159990"></a>

## SShaderCostTreeMap::RebuildFromFilters

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 176 · function

```
void SShaderCostTreeMap::RebuildFromFilters()
```

AST · строки 176–197

```
178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::RebuildFromFilters)
179 Если (!Session.IsValid())
181   Завершает вызов без значения
184 Если (IsMaterialHierarchyMode())
186   Записывает в RootFolderData значение UE::ShaderAudit::BuildMaterialHierarchyTree(*Session, &VisibleShaders, FolderNodeMap)
188 Иначе
190   Записывает в RootFolderData значение UE::ShaderAudit::BuildFolderTree(*Session, &VisibleShaders, FolderNodeMap)
193 Вызывает RebuildTreeMap()
194 Вызывает RebuildFolderTree()
195 Вызывает UpdateCachedStats()
196 Вызывает RefreshDetailPanel(GetCurrentPath())
```

<a id="sym-159991"></a>

## SShaderCostTreeMap::RebuildTreeMap

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 199 · function

```
void SShaderCostTreeMap::RebuildTreeMap()
```

AST · строки 199–243

```
201 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::RebuildTreeMap)
202 Если (!RootFolderData.IsValid() || !Session.IsValid())
204   Завершает вызов без значения
208 Объявляет — TSharedPtr<FShaderFolderNode> ViewRoot = RootFolderData;
209 Если (TSharedPtr<FShaderFolderNode>* Found = FolderNodeMap.Find(GetCurrentPath()))
211   Записывает в ViewRoot значение *Found
213 Иначе
215   Завершает вызов без значения
219 Объявляет — TSharedRef<FTreeMapNodeData> NewRoot = UE::ShaderAudit::BuildTreeMapView(ViewRoot.ToSharedRef(), MaxTreeDepth, Session->HasBytecodeDatabase());
222 Записывает в RootTreeMapNode->Children значение NewRoot->Children
223 Записывает в RootTreeMapNode->Name значение NewRoot->Name
224 Записывает в RootTreeMapNode->Name2 значение NewRoot->Name2
225 Записывает в RootTreeMapNode->Size значение NewRoot->Size
226 Записывает в RootTreeMapNode->CenterText значение NewRoot->CenterText
227 Записывает в RootTreeMapNode->Color значение NewRoot->Color
228 Записывает в RootTreeMapNode->LogicalName значение NewRoot->LogicalName
231 Перебор — for (const TSharedPtr<FTreeMapNodeData>& Child : RootTreeMapNode->Children)
233   Записывает в Child->Parent значение RootTreeMapNode.Get()
236 Если (TreeMapWidget.IsValid())
238   Вызывает TreeMapWidget->SetTreeRoot(RootTreeMapNode.ToSharedRef(), false)
239   Вызывает TreeMapWidget->RebuildTreeMap(false)
241   Вызывает TreeMapWidget->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-159992"></a>

## SShaderCostTreeMap::OnTreeMapNodeDoubleClicked

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 245 · function

```
void SShaderCostTreeMap::OnTreeMapNodeDoubleClicked(FTreeMapNodeData & NodeData,const FPointerEvent & MouseEvent)
```

AST · строки 245–253

```
248 Если (FolderNodeMap.Contains(NodeData.LogicalName))
250   Объявляет — TSharedPtr<FShaderFolderNode>& Node = FolderNodeMap[NodeData.LogicalName];
251   Вызывает NavigateTo(Node->FullPath)
```

<a id="sym-159993"></a>

## SShaderCostTreeMap::OnTreeMapNodeRightClicked

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 255 · function

```
void SShaderCostTreeMap::OnTreeMapNodeRightClicked(FTreeMapNodeData & NodeData,const FPointerEvent & MouseEvent)
```

AST · строки 255–277

```
257 Если (!FolderNodeMap.Contains(NodeData.LogicalName))
259   Завершает вызов без значения
262 Объявляет — TSharedPtr<SWidget> ContextMenu = BuildAssetContextMenu(FolderNodeMap[NodeData.LogicalName]);
263 Если (!ContextMenu.IsValid())
265   Завершает вызов без значения
268 Объявляет — FWidgetPath WidgetPath;
269 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(TreeMapWidget.ToSharedRef(), WidgetPath)
270 Вызывает FSlateApplication::Get().PushMenu( TreeMapWidget.ToSharedRef(), WidgetPath, ContextMenu.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ContextMenu )
```

<a id="sym-159994"></a>

## SShaderCostTreeMap::OnTreeMapWheelNavigate

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 279 · function

```
void SShaderCostTreeMap::OnTreeMapWheelNavigate(const FString & TargetPath)
```

Передаёт управление NavigateTo с аргументами TargetPath. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает NavigateTo(TargetPath)
```

<a id="sym-159995"></a>

## SShaderCostTreeMap::OnMouseButtonUp

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 288 · function

```
FReply SShaderCostTreeMap::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 288–316

```
290 Если (MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton)
293   Если (HistoryIndex > 0)
295     Операция — HistoryIndex--
296     Записывает в bIsHistoryNavigation значение true
297     Вызывает NavigateTo(NavigationHistory[HistoryIndex])
298     Записывает в bIsHistoryNavigation значение false
300   Возвращает FReply::Handled()
302 Иначе
302   Если (MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
305     Если (HistoryIndex < NavigationHistory.Num() - 1)
307       Операция — HistoryIndex++
308       Записывает в bIsHistoryNavigation значение true
309       Вызывает NavigateTo(NavigationHistory[HistoryIndex])
310       Записывает в bIsHistoryNavigation значение false
312     Возвращает FReply::Handled()
315 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-159996"></a>

## SShaderCostTreeMap::RebuildFolderTree

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 322 · function

```
void SShaderCostTreeMap::RebuildFolderTree()
```

AST · строки 322–350

```
324 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::RebuildFolderTree)
325 Вызывает SidebarRootNodes.Empty()
327 Если (!RootFolderData.IsValid())
329   Если (FolderTreeWidget.IsValid())
331     Вызывает FolderTreeWidget->RequestTreeRefresh()
333   Завершает вызов без значения
337 Вызывает SidebarRootNodes.Add(RootFolderData)
339 Вызывает SidebarRootNodes.Sort([](const TSharedPtr<FShaderFolderNode>& A, const TSharedPtr<FShaderFolderNode>& B) { return A->FullPath < B->FullPath; })
344 Если (FolderTreeWidget.IsValid())
346   Вызывает FolderTreeWidget->RequestTreeRefresh()
348   Вызывает FolderTreeWidget->SetItemExpansion(RootFolderData, true)
```

<a id="sym-159997"></a>

## SShaderCostTreeMap::RebuildFolderTree::__anon4fc98d8f0202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 340 · function

```
SShaderCostTreeMap::RebuildFolderTree::__anon4fc98d8f0202(const TSharedPtr<FShaderFolderNode>& A, const TSharedPtr<FShaderFolderNode>& B)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — []
341 Возвращает A->FullPath < B->FullPath
```

<a id="sym-159998"></a>

## SShaderCostTreeMap::OnGenerateFolderRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 352 · function

```
TSharedRef<ITableRow> SShaderCostTreeMap::OnGenerateFolderRow(TSharedPtr<FShaderFolderNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 352–378

```
354 Объявляет — float DisplayCost = Item->Cost;
356 Возвращает SNew(STableRow<TSharedPtr<FShaderFolderNode>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 1.f) [ SNew(STextBlock) .Text(FText::FromString(Item->Name)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 1.f) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("(%s)"), *UE::ShaderAudit::Utils::FormatCost(DisplayCost, Session.IsValid() && Session->BytecodeDatabase.IsValid())))) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] ]
```

<a id="sym-159999"></a>

## SShaderCostTreeMap::OnGetFolderChildren

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 380 · function

```
void SShaderCostTreeMap::OnGetFolderChildren(TSharedPtr<FShaderFolderNode> Item,TArray<TSharedPtr<FShaderFolderNode>> & OutChildren)
```

AST · строки 380–399

```
382 Если (Item.IsValid())
385   Перебор — for (const TSharedPtr<FShaderFolderNode>& Child : Item->Children)
388     Если (Child->Cost <= 0.f)
390       Переходит к следующей итерации — continue;
392     Вызывает OutChildren.Add(Child)
394   Вызывает OutChildren.Sort([](const TSharedPtr<FShaderFolderNode>& A, const TSharedPtr<FShaderFolderNode>& B) { return A->Name < B->Name; })
```

<a id="sym-160000"></a>

## SShaderCostTreeMap::OnGetFolderChildren::__anon4fc98d8f0302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 395 · function

```
SShaderCostTreeMap::OnGetFolderChildren::__anon4fc98d8f0302(const TSharedPtr<FShaderFolderNode>& A, const TSharedPtr<FShaderFolderNode>& B)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — []
396 Возвращает A->Name < B->Name
```


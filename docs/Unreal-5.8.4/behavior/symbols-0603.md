# Записи 602001–603000

[По модулям](README.md) · [Предыдущий том](symbols-0602.md) · [Следующий том](symbols-0604.md)

<a id="sym-602001"></a>

## FKernelPinCustomization::GetHeaderSummaryColor

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 38 · prototype

```
FSlateColor FKernelPinCustomization::GetHeaderSummaryColor() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602138)

Комментарий исходника

```
Orange when NeedsAttention(), foreground colour otherwise.
```

<a id="sym-602002"></a>

## FKernelPinCustomization::GetOrphanedTooltipText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 40 · prototype

```
FText FKernelPinCustomization::GetOrphanedTooltipText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602139)

Комментарий исходника

```
Tooltip explaining why the pin needs attention (orphaned or incomplete).
```

<a id="sym-602003"></a>

## FKernelPinCustomization::GetCurrentKernelFunctionNameText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 42 · prototype

```
FText FKernelPinCustomization::GetCurrentKernelFunctionNameText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602142)

Комментарий исходника

```
Current value of KernelFunctionName as display text.
```

<a id="sym-602004"></a>

## FKernelPinCustomization::GetCurrentInterfaceNameText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 44 · prototype

```
FText FKernelPinCustomization::GetCurrentInterfaceNameText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602143)

Комментарий исходника

```
Current value of DataInterfaceName as display text.
```

<a id="sym-602005"></a>

## FKernelPinCustomization::GetCurrentFunctionNameText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 46 · prototype

```
FText FKernelPinCustomization::GetCurrentFunctionNameText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602144)

Комментарий исходника

```
Current value of DataInterfaceFunctionName as display text.
```

<a id="sym-602006"></a>

## FKernelPinCustomization::OnKernelFunctionSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 49 · prototype

```
void FKernelPinCustomization::OnKernelFunctionSelected(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0603.md#sym-602135)

Комментарий исходника

```
Writes the selected kernel function name back to the property.
```

<a id="sym-602007"></a>

## FKernelPinCustomization::OnInterfaceSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 51 · prototype

```
void FKernelPinCustomization::OnInterfaceSelected(TSharedPtr<FName> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0603.md#sym-602136)

Комментарий исходника

```
Writes the selected interface name back to the property and refreshes the function list.
```

<a id="sym-602008"></a>

## FKernelPinCustomization::OnFunctionSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeFramework/KernelPinCustomization.h, строка 53 · prototype

```
void FKernelPinCustomization::OnFunctionSelected(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0603.md#sym-602137)

Комментарий исходника

```
Writes the selected DI function name back to the property.
```

<a id="sym-602009"></a>

## SComputeGraphHlslEditor::Construct

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslEditor.cpp, строка 18 · function

```
void SComputeGraphHlslEditor::Construct(FArguments const & InArgs)
```

AST · строки 18–82

```
20 Записывает в Asset значение InArgs._Asset
21 Записывает в OnTextCommitted_WithKernel значение InArgs._OnTextCommitted_WithKernel
22 Записывает в OnTextChanged значение InArgs._OnTextChanged
23 Записывает в OnCompileRequested значение InArgs._OnCompileRequested
25 Объявляет — FSlateFontInfo MonoFont = FCoreStyle::GetDefaultFontStyle("Mono", 10);
28 Объявляет — FTextBlockStyle BoundFunctionStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Normal");
29 Вызывает BoundFunctionStyle.SetColorAndOpacity(FLinearColor(0.2f, 0.85f, 0.75f, 1.f))
31 Записывает в SyntaxHighlighter значение FComputeGraphHlslSyntaxHighlighter::Create( FHLSLSyntaxHighlighterMarshaller::FSyntaxTextStyle( FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Normal"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Operator"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Keyword"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.String"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Number"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Comment"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.PreProcessorKeyword"), FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.SourceCode.Error")), BoundFunctionStyle)
43 Операция — ChildSlot [ SNew(SVerticalBox) // Header bar showing which kernel is being edited. + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(8.f, 4.f)) [ SAssignNew(PlaceholderText, STextBlock) .Text(LOCTEXT("NoKernelSelected", "Select a kernel from the navigator.")) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] // Text editor area. + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .Padding(0.f) [ SAssignNew(TextBox, SMultiLineEditableTextBox) .Font(MonoFont) .Marshaller(SyntaxHighlighter) .AutoWrapText(false) .AllowMultiLine(true) .IsReadOnly(true) // Read-only until a kernel is selected. .OnTextCommitted(this, &SComputeGraphHlslEditor::OnTextCommitted) .OnTextChanged(this, &SComputeGraphHlslEditor::OnTextChangedInternal) .OnKeyDownHandler(this, &SComputeGraphHlslEditor::OnTextBoxKeyDown) ] ] ]
```

<a id="sym-602010"></a>

## SComputeGraphHlslEditor::SetActiveKernel

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslEditor.cpp, строка 84 · function

```
void SComputeGraphHlslEditor::SetActiveKernel(FName KernelName)
```

AST · строки 84–126

```
86 Если (!Asset.IsValid())
88   Завершает вызов без значения
91 Записывает в ActiveKernelName значение KernelName
94 Объявляет — FComputeGraphDesc const& Desc = Asset->GetGraphDescription();
95 Перебор — for (FComputeGraphKernelDesc const& KernelDesc : Desc.Kernels)
97   Если (KernelDesc.Name != KernelName)
99     Переходит к следующей итерации — continue;
102   Если (TextBox.IsValid())
104     Вызывает TextBox->SetText(FText::FromString(KernelDesc.SourceText))
105     Вызывает TextBox->SetIsReadOnly(false)
108   Если (PlaceholderText.IsValid())
110     Вызывает PlaceholderText->SetText(FText::Format(LOCTEXT("KernelHeader", "Kernel: {0}"), FText::FromName(KernelName)))
112   Завершает вызов без значения
116 Если (TextBox.IsValid())
118   Вызывает TextBox->SetText(FText::GetEmpty())
119   Вызывает TextBox->SetIsReadOnly(true)
121 Если (PlaceholderText.IsValid())
123   Вызывает PlaceholderText->SetText(LOCTEXT("NoKernelSelected", "Select a kernel from the navigator."))
125 Записывает в ActiveKernelName значение NAME_None
```

<a id="sym-602011"></a>

## SComputeGraphHlslEditor::SetBoundFunctions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslEditor.cpp, строка 128 · function

```
void SComputeGraphHlslEditor::SetBoundFunctions(TArray<FString> const & Names)
```

AST · строки 128–134

```
130 Если (SyntaxHighlighter.IsValid())
132   Вызывает SyntaxHighlighter->SetBoundFunctions(Names)
```

<a id="sym-602012"></a>

## SComputeGraphHlslEditor::OnTextCommitted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslEditor.cpp, строка 136 · function

```
void SComputeGraphHlslEditor::OnTextCommitted(FText const & NewText,ETextCommit::Type CommitType)
```

AST · строки 136–142

```
138 Если (!ActiveKernelName.IsNone() && CommitType != ETextCommit::OnCleared)
140   Вызывает OnTextCommitted_WithKernel.ExecuteIfBound(ActiveKernelName, NewText.ToString())
```

<a id="sym-602013"></a>

## SComputeGraphHlslEditor::CommitCurrentText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslEditor.cpp, строка 144 · function

```
void SComputeGraphHlslEditor::CommitCurrentText()
```

AST · строки 144–150

```
146 Если (!ActiveKernelName.IsNone() && TextBox.IsValid())
148   Вызывает OnTextCommitted_WithKernel.ExecuteIfBound(ActiveKernelName, TextBox->GetText().ToString())
```

<a id="sym-602014"></a>

## SComputeGraphHlslEditor::OnTextChangedInternal

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslEditor.cpp, строка 152 · function

```
void SComputeGraphHlslEditor::OnTextChangedInternal(FText const &)
```

Передаёт управление OnTextChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает OnTextChanged.ExecuteIfBound()
```

<a id="sym-602015"></a>

## SComputeGraphHlslEditor::OnKeyDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslEditor.cpp, строка 157 · function

```
FReply SComputeGraphHlslEditor::OnKeyDown(FGeometry const & MyGeometry,FKeyEvent const & InKeyEvent)
```

AST · строки 157–166

```
160 Если (InKeyEvent.GetKey() == EKeys::F8)
162   Вызывает OnCompileRequested.ExecuteIfBound()
163   Возвращает FReply::Handled()
165 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-602016"></a>

## SComputeGraphHlslEditor::OnTextBoxKeyDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslEditor.cpp, строка 168 · function

```
FReply SComputeGraphHlslEditor::OnTextBoxKeyDown(FGeometry const & MyGeometry,FKeyEvent const & InKeyEvent)
```

AST · строки 168–179

```
170 Если (InKeyEvent.GetKey() == EKeys::Tab && TextBox.IsValid())
173   Объявляет — const int32 Column = TextBox->GetCursorLocation().GetOffset();
174   Объявляет — const int32 NumSpaces = 4 - (Column % 4);
175   Вызывает TextBox->InsertTextAtCursor(FString::ChrN(NumSpaces, TEXT(' ')))
176   Возвращает FReply::Handled()
178 Возвращает FReply::Unhandled()
```

<a id="sym-602017"></a>

## FComputeGraphHlslSyntaxHighlighter::Create

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslSyntaxHighlighter.cpp, строка 10 · function

```
TSharedRef<FComputeGraphHlslSyntaxHighlighter> FComputeGraphHlslSyntaxHighlighter::Create(FSyntaxTextStyle const & InSyntaxTextStyle,FTextBlockStyle const & InBoundFunctionStyle)
```

AST · строки 10–13

```
12 Возвращает MakeShareable(new FComputeGraphHlslSyntaxHighlighter(CreateTokenizer(), InSyntaxTextStyle, InBoundFunctionStyle))
```

<a id="sym-602018"></a>

## FComputeGraphHlslSyntaxHighlighter::FComputeGraphHlslSyntaxHighlighter

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslSyntaxHighlighter.cpp, строка 15 · function

```
FComputeGraphHlslSyntaxHighlighter::FComputeGraphHlslSyntaxHighlighter(TSharedPtr<ISyntaxTokenizer> InTokenizer,FSyntaxTextStyle const & InSyntaxTextStyle,FTextBlockStyle const & InBoundFunctionStyle)
```

AST · строки 15–22

```
19 Инициализирует — : FHLSLSyntaxHighlighterMarshaller(MoveTemp(InTokenizer), InSyntaxTextStyle) , BoundFunctionStyle(InBoundFunctionStyle)
21 Пустое тело функции.
```

<a id="sym-602019"></a>

## FComputeGraphHlslSyntaxHighlighter::SetBoundFunctions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslSyntaxHighlighter.cpp, строка 24 · function

```
void FComputeGraphHlslSyntaxHighlighter::SetBoundFunctions(TArray<FString> const & Names)
```

AST · строки 24–28

```
26 Записывает в BoundFunctionNames значение TSet<FString>(Names)
27 Вызывает MakeDirty()
```

<a id="sym-602020"></a>

## FComputeGraphHlslSyntaxHighlighter::ProcessTokenizedLine

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphHlslSyntaxHighlighter.cpp, строка 30 · function

```
FTextLayout::FNewLineData FComputeGraphHlslSyntaxHighlighter::ProcessTokenizedLine(ISyntaxTokenizer::FTokenizedLine const & TokenizedLine,int32 const & LineNumber,FString const & SourceString,EParseState & ParseState)
```

AST · строки 30–55

```
36 Объявляет — FTextLayout::FNewLineData LineData = FHLSLSyntaxHighlighterMarshaller::ProcessTokenizedLine(TokenizedLine, LineNumber, SourceString, ParseState);
38 Если (BoundFunctionNames.IsEmpty())
40   Возвращает LineData
44 Перебор — for (TSharedRef<IRun>& Run : LineData.Runs)
46   Объявляет — const FTextRange Range = Run->GetTextRange();
47   Объявляет — const FString Token = LineData.Text->Mid(Range.BeginIndex, Range.Len());
48   Если (BoundFunctionNames.Contains(Token))
50     Записывает в Run значение FSlateTextRun::Create(FRunInfo(TEXT("SyntaxHighlight.HLSL.BoundFunction")), LineData.Text, BoundFunctionStyle, Range)
54 Возвращает LineData
```

<a id="sym-602021"></a>

## FNavigatorItem::MakeHeader

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 37 · function

```
TSharedRef<FNavigatorItem> FNavigatorItem::MakeHeader(FName InName,EComputeGraphItemKind InKind)
```

AST · строки 37–44

```
39 Объявляет — TSharedRef<FNavigatorItem> Item = MakeShared<FNavigatorItem>();
40 Записывает в Item->Name значение InName
41 Записывает в Item->Kind значение InKind
42 Записывает в Item->bHeader значение true
43 Возвращает Item
```

<a id="sym-602022"></a>

## FNavigatorItem::MakeLeaf

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 46 · function

```
TSharedRef<FNavigatorItem> FNavigatorItem::MakeLeaf(FName InName,EComputeGraphItemKind InKind,int32 InIndex)
```

AST · строки 46–53

```
48 Объявляет — TSharedRef<FNavigatorItem> Item = MakeShared<FNavigatorItem>();
49 Записывает в Item->Name значение InName
50 Записывает в Item->Kind значение InKind
51 Записывает в Item->Index значение InIndex
52 Возвращает Item
```

<a id="sym-602023"></a>

## SNavigatorHeaderRow::SLATE_BEGIN_ARGS

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 60 · function

```
SNavigatorHeaderRow::SLATE_BEGIN_ARGS(SNavigatorHeaderRow)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-602024"></a>

## SNavigatorHeaderRow::SLATE_ARGUMENT

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 61 · function

```
SNavigatorHeaderRow::SLATE_ARGUMENT(FNavigatorItemPtr,Item)
```

Границы Ctags · строки 61–129

```
67 Записывает в ItemPtr значение InArgs._Item
68 Записывает в OnAddItem значение InArgs._OnAddItem
70 Вызывает STableRow<FNavigatorItemPtr>::ConstructInternal( STableRow<FNavigatorItemPtr>::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTable)
76 Операция — ChildSlot .Padding(0.f, 2.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(this, &SNavigatorHeaderRow::GetBorderBrush) .Padding(FMargin(3.f, 5.f)) [ SNew(SHorizontalBox) // Expander arrow + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(8) .ShouldDrawWires(false) ] // Section title + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(2.f, 0.f) [ SNew(STextBlock) .Text(FText::FromName(ItemPtr->Name)) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Font(FStyleFonts::Get().NormalBold) ] // Add button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(4.f, 0.f)) .ToolTipText(LOCTEXT("Navigator_AddItemTooltip", "Add new item")) .OnClicked_Lambda([this]() { OnAddItem.ExecuteIfBound(ItemPtr->Kind); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
```

<a id="sym-602025"></a>

## SNavigatorHeaderRow::SLATE_ARGUMENT::__anon4c6a09d70102

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 117 · function

```
SNavigatorHeaderRow::SLATE_ARGUMENT::__anon4c6a09d70102()
```

Лямбда AST · строки 117–120

```
116 Захват лямбды — [this]
118 Вызывает OnAddItem.ExecuteIfBound(ItemPtr->Kind)
119 Возвращает FReply::Handled()
```

<a id="sym-602026"></a>

## SNavigatorHeaderRow::OnMouseButtonDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 132 · function

```
FReply SNavigatorHeaderRow::OnMouseButtonDown(FGeometry const & MyGeometry,FPointerEvent const & MouseEvent)
```

AST · строки 132–140

```
134 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
136   Вызывает ToggleExpansion()
137   Возвращает FReply::Handled()
139 Возвращает STableRow<FNavigatorItemPtr>::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-602027"></a>

## SNavigatorHeaderRow::GetBorderBrush

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 143 · function

```
FSlateBrush const * SNavigatorHeaderRow::GetBorderBrush() const
```

AST · строки 143–146

```
145 Возвращает IsHovered() ? FAppStyle::Get().GetBrush("Brushes.Secondary") : FAppStyle::Get().GetBrush("Brushes.Header")
```

<a id="sym-602028"></a>

## SNavigatorLeafRow::SLATE_BEGIN_ARGS

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 158 · function

```
SNavigatorLeafRow::SLATE_BEGIN_ARGS(SNavigatorLeafRow)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-602029"></a>

## SNavigatorLeafRow::SLATE_ARGUMENT

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 159 · function

```
SNavigatorLeafRow::SLATE_ARGUMENT(FNavigatorItemPtr,Item)
```

Границы Ctags · строки 159–182

```
166 Записывает в ItemPtr значение InArgs._Item
167 Записывает в OnRenameItem значение InArgs._OnRenameItem
169 Вызывает STableRow<FNavigatorItemPtr>::Construct( STableRow<FNavigatorItemPtr>::FArguments() .Padding(FMargin(20.f, 1.f, 4.f, 1.f)) .Content() [ SAssignNew(InlineText, SInlineEditableTextBlock) .Text(FText::FromName(ItemPtr->Name)) .Font(FAppStyle::Get().GetFontStyle("NormalFont")) .IsSelected(this, &SNavigatorLeafRow::IsSelectedExclusively) .OnVerifyTextChanged(InArgs._OnVerifyRenameText) .OnTextCommitted(this, &SNavigatorLeafRow::OnTextCommitted) ], InOwnerTable)
```

<a id="sym-602030"></a>

## SNavigatorLeafRow::EnterRenameMode

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 184 · function

```
void SNavigatorLeafRow::EnterRenameMode()
```

AST · строки 184–190

```
186 Если (InlineText.IsValid())
188   Вызывает InlineText->EnterEditingMode()
```

<a id="sym-602031"></a>

## SNavigatorLeafRow::OnTextCommitted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 193 · function

```
void SNavigatorLeafRow::OnTextCommitted(FText const & NewText,ETextCommit::Type CommitType)
```

AST · строки 193–200

```
195 Объявляет — const FString Trimmed = NewText.ToString().TrimStartAndEnd();
196 Если (!Trimmed.IsEmpty() && CommitType != ETextCommit::OnCleared)
198   Вызывает OnRenameItem.ExecuteIfBound(ItemPtr->Kind, ItemPtr->Index, FName(*Trimmed))
```

<a id="sym-602032"></a>

## SComputeGraphNavigator::Construct

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 210 · function

```
void SComputeGraphNavigator::Construct(FArguments const & InArgs)
```

AST · строки 210–244

```
212 Записывает в Asset значение InArgs._Asset
213 Записывает в OnItemSelected значение InArgs._OnItemSelected
214 Записывает в OnAddItem значение InArgs._OnAddItem
215 Записывает в OnDeleteItem значение InArgs._OnDeleteItem
216 Записывает в OnDuplicateItem значение InArgs._OnDuplicateItem
217 Записывает в OnRenameItem значение InArgs._OnRenameItem
218 Записывает в OnKernelSelected значение InArgs._OnKernelSelected
220 Вызывает RebuildItems()
222 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(0.f) [ SAssignNew(TreeView, STreeView<FNavigatorItemPtr>) .TreeItemsSource(&RootItems) .OnGenerateRow(this, &SComputeGraphNavigator::GenerateRow) .OnGetChildren(this, &SComputeGraphNavigator::OnGetChildren) .OnSelectionChanged(this, &SComputeGraphNavigator::OnSelectionChanged) .OnExpansionChanged(this, &SComputeGraphNavigator::OnExpansionChanged) .OnContextMenuOpening(this, &SComputeGraphNavigator::BuildContextMenu) .SelectionMode(ESelectionMode::Single) ] ]
240 Перебор — for (FNavigatorItemPtr const& Root : RootItems)
242   Вызывает TreeView->SetItemExpansion(Root, true)
```

<a id="sym-602033"></a>

## SComputeGraphNavigator::Refresh

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 246 · function

```
void SComputeGraphNavigator::Refresh()
```

AST · строки 246–275

```
248 Вызывает RebuildItems()
249 Если (!TreeView.IsValid())
249   Завершает вызов без значения
251 Вызывает TreeView->RequestTreeRefresh()
255 Перебор — for (FNavigatorItemPtr const& Root : RootItems)
257   Вызывает TreeView->SetItemExpansion(Root, !CollapsedSections.Contains(Root->Kind))
261 Если (Selection.Kind != EComputeGraphItemKind::None && Selection.Index != INDEX_NONE)
263   Перебор — for (FNavigatorItemPtr const& Root : RootItems)
265     Перебор — for (FNavigatorItemPtr const& Child : Root->Children)
267       Если (Child->Kind == Selection.Kind && Child->Index == Selection.Index)
269         Вызывает TreeView->SetSelection(Child, ESelectInfo::Direct)
270         Завершает вызов без значения
```

<a id="sym-602034"></a>

## SComputeGraphNavigator::SetSelectedItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 277 · function

```
void SComputeGraphNavigator::SetSelectedItem(EComputeGraphItemKind Kind,int32 Index)
```

AST · строки 277–301

```
279 Записывает в Selection.Kind значение Kind
280 Записывает в Selection.Index значение Index
282 Если (!TreeView.IsValid())
282   Завершает вызов без значения
284 Если (Kind == EComputeGraphItemKind::None || Index == INDEX_NONE)
286   Вызывает TreeView->ClearSelection()
287   Завершает вызов без значения
290 Перебор — for (FNavigatorItemPtr const& Root : RootItems)
292   Перебор — for (FNavigatorItemPtr const& Child : Root->Children)
294     Если (Child->Kind == Kind && Child->Index == Index)
296       Вызывает TreeView->SetSelection(Child, ESelectInfo::Direct)
297       Завершает вызов без значения
```

<a id="sym-602035"></a>

## SComputeGraphNavigator::RebuildItems

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 303 · function

```
void SComputeGraphNavigator::RebuildItems()
```

AST · строки 303–336

```
305 Вызывает RootItems.Reset()
306 Если (!Asset.IsValid())
306   Завершает вызов без значения
308 Объявляет — FComputeGraphDesc const& Desc = Asset->GetGraphDescription();
311 Объявляет — TSharedRef<FNavigatorItem> BindingSection = FNavigatorItem::MakeHeader(TEXT("Binding Objects"), EComputeGraphItemKind::BindingObject);
312 Цикл — for (int32 Index = 0; Index < Desc.BindingObjects.Num(); ++Index)
314   Объявляет — const FName N = Desc.BindingObjects[Index].Name;
315   Вызывает BindingSection->Children.Add(FNavigatorItem::MakeLeaf(N.IsNone() ? FName(TEXT("(unnamed)")) : N, EComputeGraphItemKind::BindingObject, Index))
317 Вызывает RootItems.Add(BindingSection)
320 Объявляет — TSharedRef<FNavigatorItem> InterfaceSection = FNavigatorItem::MakeHeader(TEXT("Data Interfaces"), EComputeGraphItemKind::Interface);
321 Цикл — for (int32 Index = 0; Index < Desc.DataInterfaces.Num(); ++Index)
323   Объявляет — const FName N = Desc.DataInterfaces[Index].Name;
324   Вызывает InterfaceSection->Children.Add(FNavigatorItem::MakeLeaf(N.IsNone() ? FName(TEXT("(unnamed)")) : N, EComputeGraphItemKind::Interface, Index))
326 Вызывает RootItems.Add(InterfaceSection)
329 Объявляет — TSharedRef<FNavigatorItem> KernelSection = FNavigatorItem::MakeHeader(TEXT("Kernels"), EComputeGraphItemKind::Kernel);
330 Цикл — for (int32 Index = 0; Index < Desc.Kernels.Num(); ++Index)
332   Объявляет — const FName N = Desc.Kernels[Index].Name;
333   Вызывает KernelSection->Children.Add(FNavigatorItem::MakeLeaf(N.IsNone() ? FName(TEXT("(unnamed)")) : N, EComputeGraphItemKind::Kernel, Index))
335 Вызывает RootItems.Add(KernelSection)
```

<a id="sym-602036"></a>

## SComputeGraphNavigator::GenerateRow

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 338 · function

```
TSharedRef<ITableRow> SComputeGraphNavigator::GenerateRow(FNavigatorItemPtr Item,TSharedRef<STableViewBase> const & OwnerTable)
```

AST · строки 338–355

```
342 Если (Item->bHeader)
344   Возвращает SNew(SNavigatorHeaderRow, OwnerTable) .Item(Item) .OnAddItem(FOnComputeGraphAddItem::CreateSP(this, &SComputeGraphNavigator::OnAddItemClicked))
349 Объявляет — const EComputeGraphItemKind Kind = Item->Kind;
350 Объявляет — const int32 Index = Item->Index;
351 Возвращает SNew(SNavigatorLeafRow, OwnerTable) .Item(Item) .OnRenameItem(FOnComputeGraphRenameItem::CreateSP(this, &SComputeGraphNavigator::OnRenameItemCommitted)) .OnVerifyRenameText(FOnVerifyTextChanged::CreateSP(this, &SComputeGraphNavigator::VerifyRenameText, Kind, Index))
```

<a id="sym-602037"></a>

## SComputeGraphNavigator::OnGetChildren

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 357 · function

```
void SComputeGraphNavigator::OnGetChildren(FNavigatorItemPtr Item,TArray<FNavigatorItemPtr> & OutChildren)
```

Передаёт управление OutChildren.Append с аргументами Item->Children. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает OutChildren.Append(Item->Children)
```

<a id="sym-602038"></a>

## SComputeGraphNavigator::BuildContextMenu

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 362 · function

```
TSharedPtr<SWidget> SComputeGraphNavigator::BuildContextMenu()
```

AST · строки 362–391

```
364 Объявляет — TArray<FNavigatorItemPtr> const SelectedItems = TreeView->GetSelectedItems();
365 Если (SelectedItems.IsEmpty() || SelectedItems[0]->bHeader)
367   Возвращает nullptr
370 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
372 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Navigator_DeleteItem", "Delete"), LOCTEXT("Navigator_DeleteItemTooltip", "Remove this item from the graph description."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SComputeGraphNavigator::OnDeleteSelected)))
378 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Navigator_DuplicateItem", "Duplicate"), LOCTEXT("Navigator_DuplicateItemTooltip", "Add a copy of this item with a new name."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction(FExecuteAction::CreateSP(this, &SComputeGraphNavigator::OnDuplicateSelected)))
384 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Navigator_RenameItem", "Rename"), LOCTEXT("Navigator_RenameItemTooltip", "Rename this item inline."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FUIAction(FExecuteAction::CreateSP(this, &SComputeGraphNavigator::OnRenameSelected)))
390 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-602039"></a>

## SComputeGraphNavigator::OnSelectionChanged

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 393 · function

```
void SComputeGraphNavigator::OnSelectionChanged(FNavigatorItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 393–411

```
395 Если (!Item.IsValid() || Item->bHeader)
397   Записывает в Selection.Kind значение EComputeGraphItemKind::None
398   Записывает в Selection.Index значение INDEX_NONE
399   Вызывает OnItemSelected.ExecuteIfBound(EComputeGraphItemKind::None, INDEX_NONE, NAME_None)
400   Завершает вызов без значения
403 Записывает в Selection.Kind значение Item->Kind
404 Записывает в Selection.Index значение Item->Index
405 Вызывает OnItemSelected.ExecuteIfBound(Item->Kind, Item->Index, Item->Name)
407 Если (Item->Kind == EComputeGraphItemKind::Kernel)
409   Вызывает OnKernelSelected.ExecuteIfBound(Item->Name)
```

<a id="sym-602040"></a>

## SComputeGraphNavigator::OnExpansionChanged

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 413 · function

```
void SComputeGraphNavigator::OnExpansionChanged(FNavigatorItemPtr Item,bool bExpanded)
```

AST · строки 413–425

```
415 Если (!Item.IsValid() || !Item->bHeader)
415   Завершает вызов без значения
417 Если (bExpanded)
419   Вызывает CollapsedSections.Remove(Item->Kind)
421 Иначе
423   Вызывает CollapsedSections.Add(Item->Kind)
```

<a id="sym-602041"></a>

## SComputeGraphNavigator::OnAddItemClicked

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 427 · function

```
void SComputeGraphNavigator::OnAddItemClicked(EComputeGraphItemKind Kind)
```

Передаёт управление OnAddItem.ExecuteIfBound с аргументами Kind. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает OnAddItem.ExecuteIfBound(Kind)
```

<a id="sym-602042"></a>

## SComputeGraphNavigator::OnDeleteSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 432 · function

```
void SComputeGraphNavigator::OnDeleteSelected()
```

AST · строки 432–438

```
434 Если (Selection.Kind != EComputeGraphItemKind::None && Selection.Index != INDEX_NONE)
436   Вызывает OnDeleteItem.ExecuteIfBound(Selection.Kind, Selection.Index)
```

<a id="sym-602043"></a>

## SComputeGraphNavigator::OnDuplicateSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 440 · function

```
void SComputeGraphNavigator::OnDuplicateSelected()
```

AST · строки 440–446

```
442 Если (Selection.Kind != EComputeGraphItemKind::None && Selection.Index != INDEX_NONE)
444   Вызывает OnDuplicateItem.ExecuteIfBound(Selection.Kind, Selection.Index)
```

<a id="sym-602044"></a>

## SComputeGraphNavigator::OnRenameItemCommitted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 448 · function

```
void SComputeGraphNavigator::OnRenameItemCommitted(EComputeGraphItemKind Kind,int32 Index,FName NewName)
```

Передаёт управление OnRenameItem.ExecuteIfBound с аргументами Kind, Index, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 448–451

```
450 Вызывает OnRenameItem.ExecuteIfBound(Kind, Index, NewName)
```

<a id="sym-602045"></a>

## SComputeGraphNavigator::VerifyRenameText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 453 · function

```
bool SComputeGraphNavigator::VerifyRenameText(FText const & NewText,FText & OutError,EComputeGraphItemKind Kind,int32 Index) const
```

AST · строки 453–476

```
455 Объявляет — const FString Trimmed = NewText.ToString().TrimStartAndEnd();
456 Если (Trimmed.IsEmpty())
458   Записывает в OutError значение LOCTEXT("Navigator_RenameEmpty", "Name cannot be empty.")
459   Возвращает false
462 Объявляет — const FName Candidate(*Trimmed);
464 Перебор — for (FNavigatorItemPtr const& Root : RootItems)
466   Перебор — for (FNavigatorItemPtr const& Child : Root->Children)
468     Если (Child->Kind == Kind && Child->Index != Index && Child->Name == Candidate)
470       Записывает в OutError значение FText::Format(LOCTEXT("Navigator_RenameDuplicate", "'{0}' is already in use."), NewText)
471       Возвращает false
475 Возвращает true
```

<a id="sym-602046"></a>

## SComputeGraphNavigator::OnKeyDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 478 · function

```
FReply SComputeGraphNavigator::OnKeyDown(FGeometry const & MyGeometry,FKeyEvent const & InKeyEvent)
```

AST · строки 478–486

```
480 Если (InKeyEvent.GetKey() == EKeys::F2)
482   Вызывает OnRenameSelected()
483   Возвращает FReply::Handled()
485 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-602047"></a>

## SComputeGraphNavigator::OnRenameSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphNavigator.cpp, строка 488 · function

```
void SComputeGraphNavigator::OnRenameSelected()
```

AST · строки 488–510

```
490 Если (Selection.Kind == EComputeGraphItemKind::None || Selection.Index == INDEX_NONE)
492   Завершает вызов без значения
495 Перебор — for (FNavigatorItemPtr const& Root : RootItems)
497   Перебор — for (FNavigatorItemPtr const& Child : Root->Children)
499     Если (Child->Kind == Selection.Kind && Child->Index == Selection.Index)
501       Объявляет — TSharedPtr<ITableRow> Row = TreeView->WidgetFromItem(Child);
502       Если (TSharedPtr<SNavigatorLeafRow> LeafRow = StaticCastSharedPtr<SNavigatorLeafRow>(Row))
504         Вызывает LeafRow->EnterRenameMode()
506       Завершает вызов без значения
```

<a id="sym-602048"></a>

## SComputeGraphView::Construct

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 41 · function

```
void SComputeGraphView::Construct(FArguments const & InArgs)
```

AST · строки 41–46

```
43 Записывает в Asset значение InArgs._Asset
44 Записывает в OnNodeClicked значение InArgs._OnNodeClicked
45 Вызывает RebuildLayout()
```

<a id="sym-602049"></a>

## SComputeGraphView::SetHighlightedKernel

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 48 · function

```
void SComputeGraphView::SetHighlightedKernel(FName KernelName)
```

AST · строки 48–52

```
50 Записывает в HighlightedKernel значение KernelName
51 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-602050"></a>

## SComputeGraphView::SetHighlightedInterface

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 54 · function

```
void SComputeGraphView::SetHighlightedInterface(FName InterfaceName)
```

AST · строки 54–58

```
56 Записывает в HighlightedInterface значение InterfaceName
57 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-602051"></a>

## SComputeGraphView::Refresh

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 60 · function

```
void SComputeGraphView::Refresh()
```

AST · строки 60–64

```
62 Вызывает RebuildLayout()
63 Вызывает Invalidate(EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::Paint)
```

<a id="sym-602052"></a>

## SComputeGraphView::RebuildLayout

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 66 · function

```
void SComputeGraphView::RebuildLayout()
```

AST · строки 66–260

```
68 Вызывает NodeLayouts.Reset()
69 Вызывает Edges.Reset()
70 Вызывает InterfaceCentreMap.Reset()
71 Вызывает KernelCentreMap.Reset()
72 Записывает в MaxRank значение 0
74 Если (!Asset.IsValid())
76   Завершает вызов без значения
79 Объявляет — FComputeGraphDesc const& Desc = Asset->GetGraphDescription();
85 Объявляет — TMap<FName, int32> InterfaceRank;
86 Объявляет — TMap<FName, int32> KernelRank;
88 Перебор — for (FComputeGraphDataInterfaceDesc const& DataInterfaceDesc : Desc.DataInterfaces)
90   Если (!DataInterfaceDesc.Name.IsNone())
92     Вызывает InterfaceRank.Add(DataInterfaceDesc.Name, 0)
95 Перебор — for (FComputeGraphKernelDesc const& KernelDesc : Desc.Kernels)
97   Если (!KernelDesc.Name.IsNone())
99     Вызывает KernelRank.Add(KernelDesc.Name, 0)
104 Объявляет — TMap<FName, TArray<FName>> InterfaceWriters;
105 Перебор — for (FComputeGraphKernelDesc const& KernelDesc : Desc.Kernels)
107   Перебор — for (FKernelPin const& Pin : KernelDesc.Outputs)
109     Если (!Pin.DataInterfaceName.IsNone())
111       Вызывает InterfaceWriters.FindOrAdd(Pin.DataInterfaceName).AddUnique(KernelDesc.Name)
118 Объявляет — const int32 MaxIterations = Desc.DataInterfaces.Num() + Desc.Kernels.Num() + 1;
119 Объявляет — bool bChanged = true;
120 Цикл — for (int32 Iteration = 0; bChanged && Iteration < MaxIterations; ++Iteration)
122   Записывает в bChanged значение false
125   Перебор — for (FComputeGraphKernelDesc const& KernelDesc : Desc.Kernels)
127     Если (KernelDesc.Name.IsNone())
129       Переходит к следующей итерации — continue;
131     Объявляет — int32 MaxInputRank = -1;
132     Перебор — for (FKernelPin const& Pin : KernelDesc.Inputs)
134       Если (int32* InterfaceRankPtr = InterfaceRank.Find(Pin.DataInterfaceName))
136         Записывает в MaxInputRank значение FMath::Max(MaxInputRank, *InterfaceRankPtr)
139     Объявляет — int32& CachedKernelRank = KernelRank.FindChecked(KernelDesc.Name);
140     Объявляет — const int32 NewKernelRank = MaxInputRank + 1;
141     Если (NewKernelRank > CachedKernelRank)
143       Записывает в CachedKernelRank значение NewKernelRank
144       Записывает в bChanged значение true
149   Перебор — for (FComputeGraphDataInterfaceDesc const& DataInterfaceDesc : Desc.DataInterfaces)
151     Если (DataInterfaceDesc.Name.IsNone())
153       Переходит к следующей итерации — continue;
155     Объявляет — TArray<FName> const* Writers = InterfaceWriters.Find(DataInterfaceDesc.Name);
156     Если (!Writers)
158       Переходит к следующей итерации — continue;
160     Объявляет — int32 MaxWriterKernelRank = 0;
161     Перебор — for (FName const& WriterKernelName : *Writers)
163       Если (int32* KernelRankPtr = KernelRank.Find(WriterKernelName))
165         Записывает в MaxWriterKernelRank значение FMath::Max(MaxWriterKernelRank, *KernelRankPtr)
168     Объявляет — int32& CachedInterfaceRank = InterfaceRank.FindChecked(DataInterfaceDesc.Name);
169     Объявляет — const int32 NewInterfaceRank = MaxWriterKernelRank + 1;
170     Если (NewInterfaceRank > CachedInterfaceRank)
172       Записывает в CachedInterfaceRank значение NewInterfaceRank
173       Записывает в bChanged значение true
178 Перебор — for (TPair<FName, int32> const& RankPair : InterfaceRank)
180   Записывает в MaxRank значение FMath::Max(MaxRank, RankPair.Value)
182 Перебор — for (TPair<FName, int32> const& RankPair : KernelRank)
184   Записывает в MaxRank значение FMath::Max(MaxRank, RankPair.Value)
189 Объявляет — TMap<int32, int32> NodesPerRank;
191 Объявляет — auto PlaceNode = [&](FName Name, bool bKernel, int32 Rank) { int32& Count = NodesPerRank.FindOrAdd(Rank); FNodeLayout& NewLayout = NodeLayouts.AddDefaulted_GetRef(); NewLayout.Name = Name; NewLayout.Centre = FVector2D( ColXStart + Rank * ColStep + NodeWidth * 0.5f, TopPadding + Count * (NodeHeight + NodeVGap) + NodeHeight * 0.5f); NewLayout.bKernel = bKernel; NewLayout.Rank = Rank; ++Count; };
205 Перебор — for (FComputeGraphDataInterfaceDesc const& DataInterfaceDesc : Desc.DataInterfaces)
207   Если (!DataInterfaceDesc.Name.IsNone())
209     Если (int32* RankPtr = InterfaceRank.Find(DataInterfaceDesc.Name))
211       Вызывает PlaceNode(DataInterfaceDesc.Name, false, *RankPtr)
216 Перебор — for (FComputeGraphKernelDesc const& KernelDesc : Desc.Kernels)
218   Если (!KernelDesc.Name.IsNone())
220     Если (int32* RankPtr = KernelRank.Find(KernelDesc.Name))
222       Вызывает PlaceNode(KernelDesc.Name, true, *RankPtr)
229 Объявляет — auto AddEdges = [&](FComputeGraphKernelDesc const& KernelDesc, TArray<FKernelPin> const& Pins, bool bIsOutput) { for (FKernelPin const& Pin : Pins) { FEdge& NewEdge = Edges.AddDefaulted_GetRef(); NewEdge.KernelName = KernelDesc.Name; NewEdge.InterfaceName = Pin.DataInterfaceName; NewEdge.KernelFn = Pin.KernelFunctionName; NewEdge.InterfaceFn = Pin.DataInterfaceFunctionName; NewEdge.bIsOutput = bIsOutput; NewEdge.bOrphaned = Pin.bOrphaned || Pin.DataInterfaceName.IsNone() || Pin.DataInterfaceFunctionName.IsEmpty(); } };
242 Перебор — for (FComputeGraphKernelDesc const& KernelDesc : Desc.Kernels)
244   Вызывает AddEdges(KernelDesc, KernelDesc.Inputs, false)
245   Вызывает AddEdges(KernelDesc, KernelDesc.Outputs, true)
249 Перебор — for (FNodeLayout const& NodeLayout : NodeLayouts)
251   Вызывает (NodeLayout.bKernel ? KernelCentreMap : InterfaceCentreMap).Add(NodeLayout.Name, NodeLayout.Centre)
255 Записывает в MaxNodesInAnyRank значение 0
256 Перебор — for (TPair<int32, int32> const& RankPair : NodesPerRank)
258   Записывает в MaxNodesInAnyRank значение FMath::Max(MaxNodesInAnyRank, RankPair.Value)
```

<a id="sym-602053"></a>

## SComputeGraphView::RebuildLayout::__anon8afa82470202

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 192 · function

```
SComputeGraphView::RebuildLayout::__anon8afa82470202(FName Name, bool bKernel, int32 Rank)
```

Лямбда AST · строки 192–202

```
191 Захват лямбды — [&]
193 Объявляет — int32& Count = NodesPerRank.FindOrAdd(Rank);
194 Объявляет — FNodeLayout& NewLayout = NodeLayouts.AddDefaulted_GetRef();
195 Записывает в NewLayout.Name значение Name
196 Записывает в NewLayout.Centre значение FVector2D( ColXStart + Rank * ColStep + NodeWidth * 0.5f, TopPadding + Count * (NodeHeight + NodeVGap) + NodeHeight * 0.5f)
199 Записывает в NewLayout.bKernel значение bKernel
200 Записывает в NewLayout.Rank значение Rank
201 Операция — ++Count
```

<a id="sym-602054"></a>

## SComputeGraphView::RebuildLayout::__anon8afa82470302

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 230 · function

```
SComputeGraphView::RebuildLayout::__anon8afa82470302(FComputeGraphKernelDesc const& KernelDesc, TArray<FKernelPin> const& Pins, bool bIsOutput)
```

Лямбда AST · строки 230–241

```
229 Захват лямбды — [&]
231 Перебор — for (FKernelPin const& Pin : Pins)
233   Объявляет — FEdge& NewEdge = Edges.AddDefaulted_GetRef();
234   Записывает в NewEdge.KernelName значение KernelDesc.Name
235   Записывает в NewEdge.InterfaceName значение Pin.DataInterfaceName
236   Записывает в NewEdge.KernelFn значение Pin.KernelFunctionName
237   Записывает в NewEdge.InterfaceFn значение Pin.DataInterfaceFunctionName
238   Записывает в NewEdge.bIsOutput значение bIsOutput
239   Записывает в NewEdge.bOrphaned значение Pin.bOrphaned || Pin.DataInterfaceName.IsNone() || Pin.DataInterfaceFunctionName.IsEmpty()
```

<a id="sym-602055"></a>

## DrawNode

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 262 · function

```
void DrawNode(FSlateWindowElementList & OutDrawElements,int32 LayerId,FGeometry const & AllottedGeometry,FVector2D Centre,FName Name,FSlateFontInfo const & Font,FLinearColor Fill,FLinearColor Border,float BorderThickness)
```

AST · строки 262–320

```
273 Объявляет — const FVector2D TopLeft = Centre - FVector2D(NodeWidth * 0.5f, NodeHeight * 0.5f);
276 Если (BorderThickness > 1.f)
278   Объявляет — const FVector2D Expand(BorderThickness, BorderThickness);
279   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(NodeWidth, NodeHeight) + Expand * 2.f, FSlateLayoutTransform(TopLeft - Expand)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, Border)
289 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2D(NodeWidth, NodeHeight), FSlateLayoutTransform(TopLeft)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, Fill)
298 Если (BorderThickness <= 1.f)
300   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2D(NodeWidth, NodeHeight), FSlateLayoutTransform(TopLeft)), FAppStyle::GetBrush("Border"), ESlateDrawEffect::None, Border)
310 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId + 2, AllottedGeometry.ToPaintGeometry( FVector2D(NodeWidth - 8.f, NodeHeight), FSlateLayoutTransform(TopLeft + FVector2D(4.f, (NodeHeight - Font.Size) * 0.5f))), Name.ToString(), Font, ESlateDrawEffect::None, ColText)
```

<a id="sym-602056"></a>

## SComputeGraphView::OnPaint

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 322 · function

```
int32 SComputeGraphView::OnPaint(FPaintArgs const & Args,FGeometry const & AllottedGeometry,FSlateRect const & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,FWidgetStyle const & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 322–427

```
332 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor(0.07f, 0.07f, 0.07f, 1.f))
340 Объявляет — int32 CurrentLayer = LayerId + 1;
342 Объявляет — const FSlateFontInfo Font = FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont");
345 Перебор — for (FEdge const& Edge : Edges)
347   Объявляет — FVector2D const* KernelCentre = KernelCentreMap.Find(Edge.KernelName);
348   Объявляет — FVector2D const* InterfaceCentre = InterfaceCentreMap.Find(Edge.InterfaceName);
349   Если (!KernelCentre || !InterfaceCentre)
351     Переходит к следующей итерации — continue;
354   Объявляет — FVector2D P0, P3;
355   Если (Edge.bIsOutput)
358     Записывает в P0 значение *KernelCentre + FVector2D(NodeWidth * 0.5f, 0.f)
359     Записывает в P3 значение *InterfaceCentre - FVector2D(NodeWidth * 0.5f, 0.f)
361   Иначе
364     Записывает в P0 значение *InterfaceCentre + FVector2D(NodeWidth * 0.5f, 0.f)
365     Записывает в P3 значение *KernelCentre - FVector2D(NodeWidth * 0.5f, 0.f)
368   Объявляет — const float TanX = (P3.X - P0.X) * 0.4f;
369   Объявляет — const FVector2D P1(P0.X + TanX, P0.Y);
370   Объявляет — const FVector2D P2(P3.X - TanX, P3.Y);
372   Вызывает FSlateDrawElement::MakeCubicBezierSpline( OutDrawElements, CurrentLayer, AllottedGeometry.ToPaintGeometry(), P0, P1, P2, P3, 2.f, ESlateDrawEffect::None, Edge.bOrphaned ? ColEdgeOrphaned : ColEdge)
381 Операция — ++CurrentLayer
384 Объявляет — TSet<FName> AdjacentInterfaces;
385 Объявляет — TSet<FName> AdjacentKernels;
387 Если (!HighlightedKernel.IsNone())
389   Перебор — for (FEdge const& Edge : Edges)
391     Если (Edge.KernelName == HighlightedKernel && !Edge.InterfaceName.IsNone())
393       Вызывает AdjacentInterfaces.Add(Edge.InterfaceName)
397 Если (!HighlightedInterface.IsNone())
399   Перебор — for (FEdge const& Edge : Edges)
401     Если (Edge.InterfaceName == HighlightedInterface && !Edge.KernelName.IsNone())
403       Вызывает AdjacentKernels.Add(Edge.KernelName)
409 Перебор — for (FNodeLayout const& NodeLayout : NodeLayouts)
411   Объявляет — const bool bIsSelected = (NodeLayout.bKernel && NodeLayout.Name == HighlightedKernel) || (!NodeLayout.bKernel && NodeLayout.Name == HighlightedInterface);
412   Объявляет — const bool bIsAdjacent = !bIsSelected && (NodeLayout.bKernel ? AdjacentKernels.Contains(NodeLayout.Name) : AdjacentInterfaces.Contains(NodeLayout.Name));
414   Объявляет — const FLinearColor Fill = (bIsSelected || bIsAdjacent) ? (NodeLayout.bKernel ? ColNodeHighlightKernel : ColNodeHighlightInterface) : ColNode;
417   Объявляет — const FLinearColor Border = bIsSelected ? ColNodeBorderSelected : bIsAdjacent ? (NodeLayout.bKernel ? ColNodeBorderHighlightKernel : ColNodeBorderHighlightInterface) : ColNodeBorder;
422   Вызывает DrawNode(OutDrawElements, CurrentLayer, AllottedGeometry, NodeLayout.Centre, NodeLayout.Name, Font, Fill, Border, bIsSelected ? 3.f : 1.f)
424 Обновляет CurrentLayer операцией += с 3
426 Возвращает CurrentLayer
```

<a id="sym-602057"></a>

## SComputeGraphView::ComputeDesiredSize

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 429 · function

```
FVector2D SComputeGraphView::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 429–434

```
431 Объявляет — const float Width = FMath::Max(ViewMinWidth, ColXStart + (MaxRank + 1) * ColStep + 20.f);
432 Объявляет — const float Height = FMath::Max(ViewMinHeight, TopPadding + MaxNodesInAnyRank * (NodeHeight + NodeVGap));
433 Возвращает FVector2D(Width, Height)
```

<a id="sym-602058"></a>

## SComputeGraphView::OnMouseButtonDown

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/ComputeGraphView.cpp, строка 436 · function

```
FReply SComputeGraphView::OnMouseButtonDown(FGeometry const & MyGeometry,FPointerEvent const & MouseEvent)
```

AST · строки 436–456

```
438 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton || !OnNodeClicked.IsBound())
440   Возвращает FReply::Unhandled()
443 Объявляет — const FVector2D LocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
445 Перебор — for (FNodeLayout const& NodeLayout : NodeLayouts)
447   Если (FMath::Abs(LocalPos.X - NodeLayout.Centre.X) <= NodeWidth * 0.5f && FMath::Abs(LocalPos.Y - NodeLayout.Centre.Y) <= NodeHeight * 0.5f)
450     Вызывает OnNodeClicked.Execute(NodeLayout.Name, NodeLayout.bKernel)
451     Возвращает FReply::Handled()
455 Возвращает FReply::Unhandled()
```

<a id="sym-602059"></a>

## UAssetDefinition_EditableComputeGraph::GetAssetDisplayName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphAssetDefinition.cpp, строка 8 · function

```
FText UAssetDefinition_EditableComputeGraph::GetAssetDisplayName() const
```

AST · строки 8–11

```
10 Возвращает NSLOCTEXT("ComputeFramework", "EditableComputeGraphName", "Compute Graph (Experimental)")
```

<a id="sym-602060"></a>

## UAssetDefinition_EditableComputeGraph::GetAssetColor

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphAssetDefinition.cpp, строка 13 · function

```
FLinearColor UAssetDefinition_EditableComputeGraph::GetAssetColor() const
```

AST · строки 13–16

```
15 Возвращает FColor::Orange
```

<a id="sym-602061"></a>

## UAssetDefinition_EditableComputeGraph::GetAssetClass

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphAssetDefinition.cpp, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_EditableComputeGraph::GetAssetClass() const
```

Возвращает результат UEditableComputeGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UEditableComputeGraph::StaticClass()
```

<a id="sym-602062"></a>

## UAssetDefinition_EditableComputeGraph::GetAssetCategories

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphAssetDefinition.cpp, строка 23 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditableComputeGraph::GetAssetCategories() const
```

AST · строки 23–27

```
25 Объявляет — static const auto Categories = { EAssetCategoryPaths::Misc };
26 Возвращает Categories
```

<a id="sym-602063"></a>

## UAssetDefinition_EditableComputeGraph::OpenAssets

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphAssetDefinition.cpp, строка 29 · function

```
EAssetCommandResult UAssetDefinition_EditableComputeGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 29–36

```
31 Перебор — for (UEditableComputeGraph* EditableComputeGraph : OpenArgs.LoadObjects<UEditableComputeGraph>())
33   Вызывает FEditableComputeGraphEditorToolkit::Create(EditableComputeGraph, OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost)
35 Возвращает EAssetCommandResult::Handled
```

<a id="sym-602064"></a>

## FEditableComputeGraphDetailCustomization::MakeInstance

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FEditableComputeGraphDetailCustomization::MakeInstance(TSharedPtr<FComputeGraphEditorSelection> InSelection)
```

AST · строки 18–23

```
20 Объявляет — TSharedRef<FEditableComputeGraphDetailCustomization> Instance = MakeShared<FEditableComputeGraphDetailCustomization>();
21 Записывает в Instance->Selection значение MoveTemp(InSelection)
22 Возвращает Instance
```

<a id="sym-602065"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 25 · function

```
void FEditableComputeGraphDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 25–265

```
28 Вызывает DetailBuilder.HideCategory(TEXT("Graph"))
29 Вызывает DetailBuilder.HideCategory(TEXT("Kernel"))
30 Вызывает DetailBuilder.HideCategory(TEXT("BindingObject"))
31 Вызывает DetailBuilder.HideCategory(TEXT("DataInterface"))
33 Если (!Selection || Selection->Kind == EComputeGraphItemKind::None || Selection->Index == INDEX_NONE)
36   Операция — DetailBuilder.EditCategory(TEXT("Selection"), LOCTEXT("SelectionCategory", " ")) .AddCustomRow(FText::GetEmpty()) [ SNew(STextBlock) .Text(LOCTEXT("NothingSelected", "Select an item from the navigator.")) .Font(DetailBuilder.GetDetailFont()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
44   Завершает вызов без значения
47 Объявляет — TSharedRef<IPropertyHandle> GraphDescHandle = DetailBuilder.GetProperty(FName("GraphDescription"));
48 Если (!GraphDescHandle->IsValidHandle())
50   Завершает вызов без значения
53 Объявляет — FName ArrayPropName;
54 Объявляет — FText CategoryLabel;
55 Выбор ветви — switch (Selection->Kind)
57   Ветка EComputeGraphItemKind::Kernel
58     Записывает в ArrayPropName значение FName("Kernels")
59     Записывает в CategoryLabel значение LOCTEXT("KernelCategory", "Kernel")
60     Выходит из ближайшего цикла или switch — break;
61   Ветка EComputeGraphItemKind::Interface
62     Записывает в ArrayPropName значение FName("DataInterfaces")
63     Записывает в CategoryLabel значение LOCTEXT("InterfaceCategory", "Data Interface")
64     Выходит из ближайшего цикла или switch — break;
65   Ветка EComputeGraphItemKind::BindingObject
66     Записывает в ArrayPropName значение FName("BindingObjects")
67     Записывает в CategoryLabel значение LOCTEXT("BindingObjectCategory", "Binding Object")
68     Выходит из ближайшего цикла или switch — break;
69   Ветка default
70     Завершает вызов без значения
73 Объявляет — TSharedPtr<IPropertyHandle> ArrayHandle = GraphDescHandle->GetChildHandle(ArrayPropName);
74 Если (!ArrayHandle.IsValid() || !ArrayHandle->IsValidHandle())
76   Завершает вызов без значения
79 Объявляет — TSharedPtr<IPropertyHandle> ElemHandle = ArrayHandle->GetChildHandle(uint32(Selection->Index));
80 Если (!ElemHandle.IsValid() || !ElemHandle->IsValidHandle())
82   Завершает вызов без значения
85 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("SelectedItem"), CategoryLabel);
87 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
88 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
89 Объявляет — UEditableComputeGraph* Graph = (ObjectsBeingCustomized.Num() == 1) ? Cast<UEditableComputeGraph>(ObjectsBeingCustomized[0].Get()) : nullptr;
92 Объявляет — TSharedPtr<IPropertyHandle> SourceTextHandle;
93 Если (Selection->Kind == EComputeGraphItemKind::Kernel)
95   Записывает в SourceTextHandle значение ElemHandle->GetChildHandle(FName("SourceText"))
98 Объявляет — uint32 NumChildren = 0;
99 Вызывает ElemHandle->GetNumChildren(NumChildren)
100 Цикл — for (uint32 i = 0; i < NumChildren; ++i)
102   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ElemHandle->GetChildHandle(i);
103   Если (!ChildHandle.IsValid() || !ChildHandle->IsValidHandle())
105     Переходит к следующей итерации — continue;
108   Объявляет — const FName PropName = ChildHandle->GetProperty() ? ChildHandle->GetProperty()->GetFName() : NAME_None;
111   Если (PropName == FName("bOrphaned"))
113     Переходит к следующей итерации — continue;
117   Если (Selection->Kind == EComputeGraphItemKind::Kernel && PropName == FName("SourceText"))
119     Переходит к следующей итерации — continue;
123   Если (Selection->Kind == EComputeGraphItemKind::Interface && PropName == FName("BindingObjectName"))
125     Объявляет — TSharedPtr<IPropertyHandle> BindingHandle = ChildHandle;
126     Объявляет — TSharedRef<TArray<TSharedPtr<FName>>> Options = MakeShared<TArray<TSharedPtr<FName>>>();
128     Операция — Category.AddCustomRow(LOCTEXT("BindingObjectName", "Binding Object")) .NameContent() [ BindingHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&Options.Get()) .OnComboBoxOpening_Lambda([Options, Graph]() { Options->Reset(); if (IsValid(Graph)) { for (FComputeGraphDataBindingObjectDesc const& Desc : Graph->GetGraphDescription().BindingObjects) { if (!Desc.Name.IsNone()) { Options->Add(MakeShared<FName>(Desc.Name)); } } } }) .OnSelectionChanged_Lambda([BindingHandle](TSharedPtr<FName> NewValue, ESelectInfo::Type) { if (BindingHandle.IsValid() && NewValue.IsValid()) { BindingHandle->SetValue(*NewValue); } }) .OnGenerateWidget_Lambda([](TSharedPtr<FName> Item) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromName(Item.IsValid() ? *Item : NAME_None)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); }) [ SNew(STextBlock) .Text_Lambda([BindingHandle]() -> FText { FName Value; if (BindingHandle.IsValid() && BindingHandle->GetValue(Value) == FPropertyAccess::Success && !Value.IsNone()) { return FText::FromName(Value); } return LOCTEXT("SelectBindingObject", "(select)"); }) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ]
181     Переходит к следующей итерации — continue;
185   Если (Selection->Kind == EComputeGraphItemKind::Interface && PropName == FName("Settings"))
187     Объявляет — UObject* SettingsObj = nullptr;
188     Если (ChildHandle->GetValue(SettingsObj) == FPropertyAccess::Success && IsValid(SettingsObj))
190       Объявляет — TArray<UObject*> SettingsObjects = { SettingsObj };
191       Цикл — for (TFieldIterator<FProperty> It(SettingsObj->GetClass()); It; ++It)
193         Если (It->HasAllPropertyFlags(CPF_Edit))
195           Вызывает Category.AddExternalObjectProperty(SettingsObjects, It->GetFName())
199     Переходит к следующей итерации — continue;
203   Если (Selection->Kind == EComputeGraphItemKind::Kernel && PropName == FName("EntryPoint"))
205     Объявляет — TSharedPtr<IPropertyHandle> EntryPointHandle = ChildHandle;
206     Объявляет — TSharedRef<TArray<TSharedPtr<FString>>> Options = MakeShared<TArray<TSharedPtr<FString>>>();
208     Операция — Category.AddCustomRow(LOCTEXT("EntryPoint", "Entry Point")) .NameContent() [ EntryPointHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&Options.Get()) .OnComboBoxOpening_Lambda([Options, SourceTextHandle]() { Options->Reset(); FString SourceText; if (SourceTextHandle.IsValid()) { SourceTextHandle->GetValue(SourceText); } for (FString const& FnName : FHlslExternalPinParser::FindFunctionDefinitions(SourceText)) { Options->Add(MakeShared<FString>(FnName)); } }) .OnSelectionChanged_Lambda([EntryPointHandle](TSharedPtr<FString> NewValue, ESelectInfo::Type) { if (EntryPointHandle.IsValid() && NewValue.IsValid()) { EntryPointHandle->SetValue(*NewValue); } }) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromString(Item.IsValid() ? *Item : FString())) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); }) [ SNew(STextBlock) .Text_Lambda([EntryPointHandle]() -> FText { FString Value; if (EntryPointHandle.IsValid() && EntryPointHandle->GetValue(Value) == FPropertyAccess::Success && !Value.IsEmpty()) { return FText::FromString(Value); } return LOCTEXT("SelectEntryPoint", "(select)"); }) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ]
260     Переходит к следующей итерации — continue;
263   Вызывает Category.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-602066"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920102

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 139 · function

```
FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920102()
```

Лямбда AST · строки 139–151

```
138 Захват лямбды — [Options, Graph]
140 Вызывает Options->Reset()
141 Если (IsValid(Graph))
143   Перебор — for (FComputeGraphDataBindingObjectDesc const& Desc : Graph->GetGraphDescription().BindingObjects)
145     Если (!Desc.Name.IsNone())
147       Вызывает Options->Add(MakeShared<FName>(Desc.Name))
```

<a id="sym-602067"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920202

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 153 · function

```
FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920202(TSharedPtr<FName> NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 153–158

```
152 Захват лямбды — [BindingHandle]
154 Если (BindingHandle.IsValid() && NewValue.IsValid())
156   Вызывает BindingHandle->SetValue(*NewValue)
```

<a id="sym-602068"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920302

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 160 · function

```
TSharedRef<SWidget> FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920302(TSharedPtr<FName> Item)
```

Лямбда AST · строки 160–164

```
159 Захват лямбды — []
161 Возвращает SNew(STextBlock) .Text(FText::FromName(Item.IsValid() ? *Item : NAME_None)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
```

<a id="sym-602069"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920402

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 168 · function

```
FText FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920402()
```

Лямбда AST · строки 168–177

```
167 Захват лямбды — [BindingHandle]
169 Объявляет — FName Value;
170 Если (BindingHandle.IsValid() && BindingHandle->GetValue(Value) == FPropertyAccess::Success && !Value.IsNone())
174   Возвращает FText::FromName(Value)
176 Возвращает LOCTEXT("SelectBindingObject", "(select)")
```

<a id="sym-602070"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920502

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 219 · function

```
FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920502()
```

Лямбда AST · строки 219–230

```
218 Захват лямбды — [Options, SourceTextHandle]
220 Вызывает Options->Reset()
221 Объявляет — FString SourceText;
222 Если (SourceTextHandle.IsValid())
224   Вызывает SourceTextHandle->GetValue(SourceText)
226 Перебор — for (FString const& FnName : FHlslExternalPinParser::FindFunctionDefinitions(SourceText))
228   Вызывает Options->Add(MakeShared<FString>(FnName))
```

<a id="sym-602071"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920602

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 232 · function

```
FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920602(TSharedPtr<FString> NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 232–237

```
231 Захват лямбды — [EntryPointHandle]
233 Если (EntryPointHandle.IsValid() && NewValue.IsValid())
235   Вызывает EntryPointHandle->SetValue(*NewValue)
```

<a id="sym-602072"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920702

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 239 · function

```
TSharedRef<SWidget> FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920702(TSharedPtr<FString> Item)
```

Лямбда AST · строки 239–243

```
238 Захват лямбды — []
240 Возвращает SNew(STextBlock) .Text(FText::FromString(Item.IsValid() ? *Item : FString())) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
```

<a id="sym-602073"></a>

## FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920802

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphDetailCustomization.cpp, строка 247 · function

```
FText FEditableComputeGraphDetailCustomization::CustomizeDetails::__anon7c8314920802()
```

Лямбда AST · строки 247–256

```
246 Захват лямбды — [EntryPointHandle]
248 Объявляет — FString Value;
249 Если (EntryPointHandle.IsValid() && EntryPointHandle->GetValue(Value) == FPropertyAccess::Success && !Value.IsEmpty())
253   Возвращает FText::FromString(Value)
255 Возвращает LOCTEXT("SelectEntryPoint", "(select)")
```

<a id="sym-602074"></a>

## FEditableComputeGraphEditorModule::StartupModule

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorModule.cpp, строка 11 · function

```
void FEditableComputeGraphEditorModule::StartupModule()
```

AST · строки 11–15

```
13 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
14 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("KernelPin", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FKernelPinCustomization::MakeInstance))
```

<a id="sym-602075"></a>

## FEditableComputeGraphEditorModule::ShutdownModule

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorModule.cpp, строка 17 · function

```
void FEditableComputeGraphEditorModule::ShutdownModule()
```

AST · строки 17–24

```
19 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
21   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
22   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("KernelPin")
```

<a id="sym-602076"></a>

## RenameInterfaceInPins

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 33 · function

```
void RenameInterfaceInPins(FComputeGraphDesc & Desc,FName OldName,FName NewName)
```

AST · строки 33–52

```
35 Перебор — for (FComputeGraphKernelDesc& KernelDesc : Desc.Kernels)
37   Перебор — for (FKernelPin& Pin : KernelDesc.Inputs)
39     Если (Pin.DataInterfaceName == OldName)
41       Записывает в Pin.DataInterfaceName значение NewName
44   Перебор — for (FKernelPin& Pin : KernelDesc.Outputs)
46     Если (Pin.DataInterfaceName == OldName)
48       Записывает в Pin.DataInterfaceName значение NewName
```

<a id="sym-602077"></a>

## RenameBindingObjectInInterfaces

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 54 · function

```
void RenameBindingObjectInInterfaces(FComputeGraphDesc & Desc,FName OldName,FName NewName)
```

AST · строки 54–63

```
56 Перебор — for (FComputeGraphDataInterfaceDesc& IfaceDesc : Desc.DataInterfaces)
58   Если (IfaceDesc.BindingObjectName == OldName)
60     Записывает в IfaceDesc.BindingObjectName значение NewName
```

<a id="sym-602078"></a>

## FEditableComputeGraphEditorToolkit::Create

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 65 · function

```
TSharedRef<FEditableComputeGraphEditorToolkit> FEditableComputeGraphEditorToolkit::Create(UEditableComputeGraph * InAsset,EToolkitMode::Type InMode,TSharedPtr<IToolkitHost> InToolkitHost)
```

AST · строки 65–70

```
67 Объявляет — TSharedRef<FEditableComputeGraphEditorToolkit> Toolkit = MakeShared<FEditableComputeGraphEditorToolkit>();
68 Вызывает Toolkit->Init(InAsset, InMode, InToolkitHost)
69 Возвращает Toolkit
```

<a id="sym-602079"></a>

## FEditableComputeGraphEditorToolkit::Init

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 72 · function

```
void FEditableComputeGraphEditorToolkit::Init(UEditableComputeGraph * InAsset,EToolkitMode::Type InMode,TSharedPtr<IToolkitHost> InToolkitHost)
```

AST · строки 72–194

```
74 Записывает в Asset значение InAsset
75 Записывает в EditorSelection значение MakeShared<FComputeGraphEditorSelection>()
78 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
79 Объявляет — FDetailsViewArgs DetailsArgs;
80 Записывает в DetailsArgs.bHideSelectionTip значение true
81 Записывает в DetailsView значение PropertyModule.CreateDetailView(DetailsArgs)
82 Вызывает DetailsView->SetObject(InAsset)
86 Вызывает DetailsView->OnFinishedChangingProperties().AddLambda([this](FPropertyChangedEvent const&) { if (Asset && EditorSelection && !CachedSelectedItemName.IsNone()) { FComputeGraphDesc& Desc = Asset->GetGraphDescription(); if (EditorSelection->Kind == EComputeGraphItemKind::Interface && Desc.DataInterfaces.IsValidIndex(EditorSelection->Index)) { const FName NewName = Desc.DataInterfaces[EditorSelection->Index].Name; if (NewName != CachedSelectedItemName) { RenameInterfaceInPins(Desc, CachedSelectedItemName, NewName); CachedSelectedItemName = NewName; bDirty = true; } } else if (EditorSelection->Kind == EComputeGraphItemKind::BindingObject && Desc.BindingObjects.IsValidIndex(EditorSelection->Index)) { const FName NewName = Desc.BindingObjects[EditorSelection->Index].Name; if (NewName != CachedSelectedItemName) { RenameBindingObjectInInterfaces(Desc, CachedSelectedItemName, NewName); CachedSelectedItemName = NewName; bDirty = true; } } } if (NavigatorWidget.IsValid()) { NavigatorWidget->Refresh(); } if (GraphViewWidget.IsValid()) { GraphViewWidget->Refresh(); } })
125 Записывает в CompileOutputHandle значение InAsset->OnCompileOutputChanged.AddRaw(this, &FEditableComputeGraphEditorToolkit::OnCompileOutputChanged)
128 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout( UEditableComputeGraph::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FEditableComputeGraphDetailCustomization::MakeInstance, EditorSelection))
133 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("EditableComputeGraphEditor_v4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.22f) ->AddTab(TabId_Navigator, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.50f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.50f) ->AddTab(TabId_HlslEditor, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(TabId_GraphView, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(TabId_Output, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.28f) ->AddTab(TabId_Details, ETabState::OpenedTab) ->SetHideTabWell(true) ) );
181 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
182 Объявляет — constexpr bool bCreateDefaultToolbar = true;
183 Вызывает FAssetEditorToolkit::InitAssetEditor( InMode, InToolkitHost, TEXT("EditableComputeGraphEditorApp"), Layout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InAsset)
192 Вызывает ExtendToolbar()
193 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-602080"></a>

## FEditableComputeGraphEditorToolkit::Init::__anon99b026b30102

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 87 · function

```
FEditableComputeGraphEditorToolkit::Init::__anon99b026b30102(FPropertyChangedEvent const&)
```

Лямбда AST · строки 87–122

```
86 Захват лямбды — [this]
88 Если (Asset && EditorSelection && !CachedSelectedItemName.IsNone())
90   Объявляет — FComputeGraphDesc& Desc = Asset->GetGraphDescription();
92   Если (EditorSelection->Kind == EComputeGraphItemKind::Interface && Desc.DataInterfaces.IsValidIndex(EditorSelection->Index))
94     Объявляет — const FName NewName = Desc.DataInterfaces[EditorSelection->Index].Name;
95     Если (NewName != CachedSelectedItemName)
97       Вызывает RenameInterfaceInPins(Desc, CachedSelectedItemName, NewName)
98       Записывает в CachedSelectedItemName значение NewName
99       Записывает в bDirty значение true
102   Иначе
102     Если (EditorSelection->Kind == EComputeGraphItemKind::BindingObject && Desc.BindingObjects.IsValidIndex(EditorSelection->Index))
104       Объявляет — const FName NewName = Desc.BindingObjects[EditorSelection->Index].Name;
105       Если (NewName != CachedSelectedItemName)
107         Вызывает RenameBindingObjectInInterfaces(Desc, CachedSelectedItemName, NewName)
108         Записывает в CachedSelectedItemName значение NewName
109         Записывает в bDirty значение true
114 Если (NavigatorWidget.IsValid())
116   Вызывает NavigatorWidget->Refresh()
118 Если (GraphViewWidget.IsValid())
120   Вызывает GraphViewWidget->Refresh()
```

<a id="sym-602081"></a>

## FEditableComputeGraphEditorToolkit::GetToolkitFName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 196 · function

```
FName FEditableComputeGraphEditorToolkit::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "EditableComputeGraphEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает TEXT("EditableComputeGraphEditor")
```

<a id="sym-602082"></a>

## FEditableComputeGraphEditorToolkit::GetBaseToolkitName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 201 · function

```
FText FEditableComputeGraphEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Compute Graph Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает LOCTEXT("ToolkitName", "Compute Graph Editor")
```

<a id="sym-602083"></a>

## FEditableComputeGraphEditorToolkit::GetWorldCentricTabPrefix

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 206 · function

```
FString FEditableComputeGraphEditorToolkit::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "ComputeGraph ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает TEXT("ComputeGraph ")
```

<a id="sym-602084"></a>

## FEditableComputeGraphEditorToolkit::GetWorldCentricTabColorScale

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 211 · function

```
FLinearColor FEditableComputeGraphEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.5f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает FLinearColor(0.0f, 0.5f, 0.5f, 0.5f)
```

<a id="sym-602085"></a>

## FEditableComputeGraphEditorToolkit::AddReferencedObjects

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 216 · function

```
void FEditableComputeGraphEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Asset. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает Collector.AddReferencedObject(Asset)
```

<a id="sym-602086"></a>

## FEditableComputeGraphEditorToolkit::GetReferencerName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 221 · function

```
FString FEditableComputeGraphEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FEditableComputeGraphEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает TEXT("FEditableComputeGraphEditorToolkit")
```

<a id="sym-602087"></a>

## FEditableComputeGraphEditorToolkit::RegisterTabSpawners

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 226 · function

```
void FEditableComputeGraphEditorToolkit::RegisterTabSpawners(TSharedRef<FTabManager> const & InTabManager)
```

AST · строки 226–251

```
228 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
230 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenuCategory", "Compute Graph Editor"))
232 Вызывает InTabManager->RegisterTabSpawner(TabId_Navigator, FOnSpawnTab::CreateSP(this, &FEditableComputeGraphEditorToolkit::SpawnTab_Navigator)) .SetDisplayName(LOCTEXT("NavigatorTab", "Navigator")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
236 Вызывает InTabManager->RegisterTabSpawner(TabId_HlslEditor, FOnSpawnTab::CreateSP(this, &FEditableComputeGraphEditorToolkit::SpawnTab_HlslEditor)) .SetDisplayName(LOCTEXT("HlslEditorTab", "HLSL Editor")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
240 Вызывает InTabManager->RegisterTabSpawner(TabId_GraphView, FOnSpawnTab::CreateSP(this, &FEditableComputeGraphEditorToolkit::SpawnTab_GraphView)) .SetDisplayName(LOCTEXT("GraphViewTab", "Graph View")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
244 Вызывает InTabManager->RegisterTabSpawner(TabId_Details, FOnSpawnTab::CreateSP(this, &FEditableComputeGraphEditorToolkit::SpawnTab_Details)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
248 Вызывает InTabManager->RegisterTabSpawner(TabId_Output, FOnSpawnTab::CreateSP(this, &FEditableComputeGraphEditorToolkit::SpawnTab_Output)) .SetDisplayName(LOCTEXT("OutputTab", "Output")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-602088"></a>

## FEditableComputeGraphEditorToolkit::UnregisterTabSpawners

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 253 · function

```
void FEditableComputeGraphEditorToolkit::UnregisterTabSpawners(TSharedRef<FTabManager> const & InTabManager)
```

AST · строки 253–266

```
255 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
256 Вызывает InTabManager->UnregisterTabSpawner(TabId_Navigator)
257 Вызывает InTabManager->UnregisterTabSpawner(TabId_HlslEditor)
258 Вызывает InTabManager->UnregisterTabSpawner(TabId_GraphView)
259 Вызывает InTabManager->UnregisterTabSpawner(TabId_Details)
260 Вызывает InTabManager->UnregisterTabSpawner(TabId_Output)
262 Если (Asset != nullptr)
264   Вызывает Asset->OnCompileOutputChanged.Remove(CompileOutputHandle)
```

<a id="sym-602089"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_Navigator

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 268 · function

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_Navigator(FSpawnTabArgs const & Args)
```

AST · строки 268–284

```
270 Записывает в NavigatorWidget значение SNew(SComputeGraphNavigator) .Asset(Asset) .OnItemSelected(FOnComputeGraphItemSelected::CreateSP(this, &FEditableComputeGraphEditorToolkit::OnItemSelected)) .OnAddItem(FOnComputeGraphAddItem::CreateSP(this, &FEditableComputeGraphEditorToolkit::OnAddItem)) .OnDeleteItem(FOnComputeGraphDeleteItem::CreateSP(this, &FEditableComputeGraphEditorToolkit::OnDeleteItem)) .OnDuplicateItem(FOnComputeGraphDuplicateItem::CreateSP(this, &FEditableComputeGraphEditorToolkit::OnDuplicateItem)) .OnRenameItem(FOnComputeGraphRenameItem::CreateSP(this, &FEditableComputeGraphEditorToolkit::OnRenameItem)) .OnKernelSelected(FOnComputeGraphKernelSelected::CreateSP(this, &FEditableComputeGraphEditorToolkit::OnKernelSelected))
279 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ NavigatorWidget.ToSharedRef() ]
```

<a id="sym-602090"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_HlslEditor

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 286 · function

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_HlslEditor(FSpawnTabArgs const & Args)
```

AST · строки 286–299

```
288 Записывает в HlslEditorWidget значение SNew(SComputeGraphHlslEditor) .Asset(Asset) .OnTextCommitted_WithKernel(FOnComputeGraphHlslTextCommitted::CreateSP(this, &FEditableComputeGraphEditorToolkit::OnHlslTextCommitted)) .OnTextChanged(FOnComputeGraphHlslTextChanged::CreateLambda([this]() { bDirty = true; })) .OnCompileRequested(FOnComputeGraphHlslCompileRequested::CreateSP(this, &FEditableComputeGraphEditorToolkit::CompileGraph))
294 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ HlslEditorWidget.ToSharedRef() ]
```

<a id="sym-602091"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_HlslEditor::__anon99b026b30202

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 291 · function

```
FEditableComputeGraphEditorToolkit::SpawnTab_HlslEditor::__anon99b026b30202()
```

Лямбда AST · строки 291–291

```
291 Захват лямбды — [this]
291 Записывает в bDirty значение true
```

<a id="sym-602092"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_GraphView

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 301 · function

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_GraphView(FSpawnTabArgs const & Args)
```

AST · строки 301–322

```
303 Записывает в GraphViewWidget значение SNew(SComputeGraphView) .Asset(Asset) .OnNodeClicked(this, &FEditableComputeGraphEditorToolkit::OnGraphNodeClicked)
307 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() [ GraphViewWidget.ToSharedRef() ] ] ]
```

<a id="sym-602093"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_Details

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 324 · function

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_Details(FSpawnTabArgs const & Args)
```

AST · строки 324–331

```
326 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ DetailsView.ToSharedRef() ]
```

<a id="sym-602094"></a>

## FEditableComputeGraphEditorToolkit::SpawnTab_Output

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 333 · function

```
TSharedRef<SDockTab> FEditableComputeGraphEditorToolkit::SpawnTab_Output(FSpawnTabArgs const & Args)
```

AST · строки 333–351

```
335 Вызывает SAssignNew(OutputListView, SListView<TSharedPtr<FComputeKernelCompileMessage>>) .ListItemsSource(&OutputMessages) .OnGenerateRow(this, &FEditableComputeGraphEditorToolkit::GenerateOutputRow) .OnSelectionChanged(this, &FEditableComputeGraphEditorToolkit::OnOutputSelectionChanged) .SelectionMode(ESelectionMode::Single)
341 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(4.f) [ OutputListView.ToSharedRef() ] ]
```

<a id="sym-602095"></a>

## FEditableComputeGraphEditorToolkit::GenerateOutputRow

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 353 · function

```
TSharedRef<ITableRow> FEditableComputeGraphEditorToolkit::GenerateOutputRow(TSharedPtr<FComputeKernelCompileMessage> Message,TSharedRef<STableViewBase> const & OwnerTable)
```

AST · строки 353–387

```
357 Объявляет — FSlateColor Color = FSlateColor::UseForeground();
358 Объявляет — FString Text;
360 Если (Message.IsValid())
362   Выбор ветви — switch (Message->Type)
364     Ветка FComputeKernelCompileMessage::EMessageType::Error
365       Записывает в Color значение FSlateColor(FLinearColor(1.f, 0.3f, 0.3f))
366       Выходит из ближайшего цикла или switch — break;
367     Ветка FComputeKernelCompileMessage::EMessageType::Warning
368       Записывает в Color значение FSlateColor(FLinearColor(1.f, 0.85f, 0.2f))
369       Выходит из ближайшего цикла или switch — break;
370     Ветка default
371       Выходит из ближайшего цикла или switch — break;
374   Записывает в Text значение Message->Line >= 0 ? FString::Printf(TEXT("(%d): %s"), Message->Line, *Message->Text) : Message->Text
379 Возвращает SNew(STableRow<TSharedPtr<FComputeKernelCompileMessage>>, OwnerTable) .Padding(FMargin(4.f, 1.f)) [ SNew(STextBlock) .Text(FText::FromString(Text)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .ColorAndOpacity(Color) ]
```

<a id="sym-602096"></a>

## FEditableComputeGraphEditorToolkit::OnCompileOutputChanged

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 389 · function

```
void FEditableComputeGraphEditorToolkit::OnCompileOutputChanged(TArray<FComputeKernelCompileMessage> const & NewMessages)
```

AST · строки 389–406

```
391 Если (NewMessages.IsEmpty())
393   Вызывает OutputMessages.Reset()
395 Иначе
397   Перебор — for (FComputeKernelCompileMessage const& Msg : NewMessages)
399     Вызывает OutputMessages.Add(MakeShared<FComputeKernelCompileMessage>(Msg))
402 Если (OutputListView.IsValid())
404   Вызывает OutputListView->RequestListRefresh()
```

<a id="sym-602097"></a>

## FEditableComputeGraphEditorToolkit::OnOutputSelectionChanged

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 408 · function

```
void FEditableComputeGraphEditorToolkit::OnOutputSelectionChanged(TSharedPtr<FComputeKernelCompileMessage> Selected,ESelectInfo::Type)
```

AST · строки 408–434

```
410 Если (!Selected.IsValid() || !Asset || !NavigatorWidget.IsValid())
412   Завершает вызов без значения
416 Если (!Selected->Text.StartsWith(TEXT("[")))
418   Завершает вызов без значения
420 Объявляет — int32 CloseBracket = INDEX_NONE;
421 Вызывает Selected->Text.FindChar(TEXT(']'), CloseBracket)
422 Если (CloseBracket <= 1)
424   Завершает вызов без значения
426 Объявляет — const FString ParsedName = Selected->Text.Mid(1, CloseBracket - 1);
428 Объявляет — TArray<FComputeGraphKernelDesc> const& Kernels = Asset->GetGraphDescription().Kernels;
429 Объявляет — const int32 KernelIdx = Kernels.IndexOfByPredicate([&](FComputeGraphKernelDesc const& K) { return K.Name.ToString() == ParsedName; });
430 Если (KernelIdx != INDEX_NONE)
432   Вызывает NavigatorWidget->SetSelectedItem(EComputeGraphItemKind::Kernel, KernelIdx)
```

<a id="sym-602098"></a>

## FEditableComputeGraphEditorToolkit::OnOutputSelectionChanged::__anon99b026b30302

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 429 · function

```
FEditableComputeGraphEditorToolkit::OnOutputSelectionChanged::__anon99b026b30302(FComputeGraphKernelDesc const& K)
```

Лямбда AST · строки 429–429

```
429 Захват лямбды — [&]
429 Возвращает K.Name.ToString() == ParsedName
```

<a id="sym-602099"></a>

## FEditableComputeGraphEditorToolkit::ExtendToolbar

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 436 · function

```
void FEditableComputeGraphEditorToolkit::ExtendToolbar()
```

AST · строки 436–455

```
438 Объявляет — TSharedPtr<FExtender> Extender = MakeShared<FExtender>();
439 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([this](FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FEditableComputeGraphEditorToolkit::CompileGraph), FCanExecuteAction::CreateLambda([this]() { return GetCompileState() != ECompileState::UpToDate; })), NAME_None, LOCTEXT("CompileButton", "Compile"), LOCTEXT("CompileButtonTooltip", "Rebuild the compute graph and trigger shader compilation."), TAttribute<FSlateIcon>(this, &FEditableComputeGraphEditorToolkit::GetCompileStatusIcon)); }))
454 Вызывает AddToolbarExtender(Extender)
```

<a id="sym-602100"></a>

## FEditableComputeGraphEditorToolkit::ExtendToolbar::__anon99b026b30402

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 444 · function

```
FEditableComputeGraphEditorToolkit::ExtendToolbar::__anon99b026b30402(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 444–453

```
443 Захват лямбды — [this]
445 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FEditableComputeGraphEditorToolkit::CompileGraph), FCanExecuteAction::CreateLambda([this]() { return GetCompileState() != ECompileState::UpToDate; })), NAME_None, LOCTEXT("CompileButton", "Compile"), LOCTEXT("CompileButtonTooltip", "Rebuild the compute graph and trigger shader compilation."), TAttribute<FSlateIcon>(this, &FEditableComputeGraphEditorToolkit::GetCompileStatusIcon))
```

<a id="sym-602101"></a>

## FEditableComputeGraphEditorToolkit::ExtendToolbar::__anon99b026b30402::__anon99b026b30502

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 448 · function

```
FEditableComputeGraphEditorToolkit::ExtendToolbar::__anon99b026b30402::__anon99b026b30502()
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — [this]
448 Возвращает GetCompileState() != ECompileState::UpToDate
```

<a id="sym-602102"></a>

## FEditableComputeGraphEditorToolkit::GetCompileState

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 457 · function

```
FEditableComputeGraphEditorToolkit::ECompileState FEditableComputeGraphEditorToolkit::GetCompileState() const
```

AST · строки 457–502

```
459 Если (!bDirty)
461   Возвращает ECompileState::UpToDate
465 Если (Asset)
467   Объявляет — FComputeGraphDesc const& Desc = Asset->GetGraphDescription();
469   Перебор — for (FComputeGraphDataInterfaceDesc const& Iface : Desc.DataInterfaces)
471     Если (Iface.BindingObjectName.IsNone())
473       Возвращает ECompileState::Broken
477   Перебор — for (FComputeGraphKernelDesc const& Kernel : Desc.Kernels)
479     Объявляет — auto PinIncomplete = [](FKernelPin const& Pin) -> bool { return Pin.KernelFunctionName.IsEmpty() || Pin.DataInterfaceName.IsNone() || Pin.DataInterfaceFunctionName.IsEmpty(); };
484     Перебор — for (FKernelPin const& Pin : Kernel.Inputs)
486       Если (PinIncomplete(Pin))
488         Возвращает ECompileState::Broken
491     Перебор — for (FKernelPin const& Pin : Kernel.Outputs)
493       Если (PinIncomplete(Pin))
495         Возвращает ECompileState::Broken
501 Возвращает ECompileState::NeedsCompile
```

<a id="sym-602103"></a>

## FEditableComputeGraphEditorToolkit::GetCompileState::__anon99b026b30602

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 480 · function

```
bool FEditableComputeGraphEditorToolkit::GetCompileState::__anon99b026b30602(FKernelPin const& Pin)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — []
481 Возвращает Pin.KernelFunctionName.IsEmpty() || Pin.DataInterfaceName.IsNone() || Pin.DataInterfaceFunctionName.IsEmpty()
```

<a id="sym-602104"></a>

## FEditableComputeGraphEditorToolkit::GetCompileStatusIcon

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 504 · function

```
FSlateIcon FEditableComputeGraphEditorToolkit::GetCompileStatusIcon() const
```

AST · строки 504–522

```
506 Объявляет — static const FName Background(TEXT("AssetEditor.CompileStatus.Background"));
507 Объявляет — static const FName OverlayGood(TEXT("AssetEditor.CompileStatus.Overlay.Good"));
508 Объявляет — static const FName OverlayUnknown(TEXT("AssetEditor.CompileStatus.Overlay.Unknown"));
509 Объявляет — static const FName OverlayError(TEXT("AssetEditor.CompileStatus.Overlay.Error"));
511 Объявляет — const FName StyleSet = FAppStyle::GetAppStyleSetName();
513 Выбор ветви — switch (GetCompileState())
515   Ветка ECompileState::UpToDate
516     Возвращает FSlateIcon(StyleSet, Background, OverlayGood)
517   Ветка ECompileState::Broken
518     Возвращает FSlateIcon(StyleSet, Background, OverlayError)
519   Ветка default
520     Возвращает FSlateIcon(StyleSet, Background, OverlayUnknown)
```

<a id="sym-602105"></a>

## FEditableComputeGraphEditorToolkit::OnItemSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 524 · function

```
void FEditableComputeGraphEditorToolkit::OnItemSelected(EComputeGraphItemKind Kind,int32 Index,FName Name)
```

AST · строки 524–566

```
526 Если (EditorSelection)
528   Записывает в EditorSelection->Kind значение Kind
529   Записывает в EditorSelection->Index значение Index
533 Записывает в CachedSelectedItemName значение NAME_None
534 Если (Asset && (Kind == EComputeGraphItemKind::Interface || Kind == EComputeGraphItemKind::BindingObject))
536   Записывает в CachedSelectedItemName значение Name
539 Вызывает DetailsView->ForceRefresh()
542 Если (Kind == EComputeGraphItemKind::Kernel)
544   Вызывает OnKernelSelected(Name)
545   Если (GraphViewWidget.IsValid())
547     Вызывает GraphViewWidget->SetHighlightedInterface(NAME_None)
550 Иначе
550   Если (Kind == EComputeGraphItemKind::Interface)
552     Если (GraphViewWidget.IsValid())
554       Вызывает GraphViewWidget->SetHighlightedKernel(NAME_None)
555       Вызывает GraphViewWidget->SetHighlightedInterface(Name)
558   Иначе
560     Если (GraphViewWidget.IsValid())
562       Вызывает GraphViewWidget->SetHighlightedKernel(NAME_None)
563       Вызывает GraphViewWidget->SetHighlightedInterface(NAME_None)
```

<a id="sym-602106"></a>

## FEditableComputeGraphEditorToolkit::OnGraphNodeClicked

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 568 · function

```
void FEditableComputeGraphEditorToolkit::OnGraphNodeClicked(FName NodeName,bool bIsKernel)
```

AST · строки 568–601

```
570 Если (Asset == nullptr)
572   Завершает вызов без значения
575 Объявляет — FComputeGraphDesc const& Desc = Asset->GetGraphDescription();
577 Если (bIsKernel)
579   Цикл — for (int32 KernelIndex = 0; KernelIndex < Desc.Kernels.Num(); ++KernelIndex)
581     Если (Desc.Kernels[KernelIndex].Name == NodeName)
583       Вызывает NavigatorWidget->SetSelectedItem(EComputeGraphItemKind::Kernel, KernelIndex)
584       Вызывает OnItemSelected(EComputeGraphItemKind::Kernel, KernelIndex, NodeName)
585       Завершает вызов без значения
589 Иначе
591   Цикл — for (int32 DataInterfaceIndex = 0; DataInterfaceIndex < Desc.DataInterfaces.Num(); ++DataInterfaceIndex)
593     Если (Desc.DataInterfaces[DataInterfaceIndex].Name == NodeName)
595       Вызывает NavigatorWidget->SetSelectedItem(EComputeGraphItemKind::Interface, DataInterfaceIndex)
596       Вызывает OnItemSelected(EComputeGraphItemKind::Interface, DataInterfaceIndex, NodeName)
597       Завершает вызов без значения
```

<a id="sym-602107"></a>

## FEditableComputeGraphEditorToolkit::RefreshHlslBoundFunctions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 603 · function

```
void FEditableComputeGraphEditorToolkit::RefreshHlslBoundFunctions(FName KernelName)
```

AST · строки 603–638

```
605 Если (Asset == nullptr || !HlslEditorWidget.IsValid())
607   Завершает вызов без значения
610 Объявляет — TArray<FString> BoundNames;
611 Перебор — for (FComputeGraphKernelDesc const& KernelDesc : Asset->GetGraphDescription().Kernels)
613   Если (KernelDesc.Name != KernelName)
615     Переходит к следующей итерации — continue;
617   Если (!KernelDesc.EntryPoint.IsEmpty())
619     Вызывает BoundNames.Add(KernelDesc.EntryPoint)
621   Перебор — for (FKernelPin const& Pin : KernelDesc.Inputs)
623     Если (!Pin.KernelFunctionName.IsEmpty())
625       Вызывает BoundNames.Add(Pin.KernelFunctionName)
628   Перебор — for (FKernelPin const& Pin : KernelDesc.Outputs)
630     Если (!Pin.KernelFunctionName.IsEmpty())
632       Вызывает BoundNames.Add(Pin.KernelFunctionName)
635   Выходит из ближайшего цикла или switch — break;
637 Вызывает HlslEditorWidget->SetBoundFunctions(BoundNames)
```

<a id="sym-602108"></a>

## FEditableComputeGraphEditorToolkit::OnKernelSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 640 · function

```
void FEditableComputeGraphEditorToolkit::OnKernelSelected(FName KernelName)
```

AST · строки 640–651

```
642 Если (HlslEditorWidget.IsValid())
644   Вызывает HlslEditorWidget->SetActiveKernel(KernelName)
645   Вызывает RefreshHlslBoundFunctions(KernelName)
647 Если (GraphViewWidget.IsValid())
649   Вызывает GraphViewWidget->SetHighlightedKernel(KernelName)
```

<a id="sym-602109"></a>

## FEditableComputeGraphEditorToolkit::GenerateUniqueName

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 653 · function

```
FName FEditableComputeGraphEditorToolkit::GenerateUniqueName(TArray<FName> const & Existing,FStringView Base)
```

AST · строки 653–662

```
655 Объявляет — FString Candidate(Base);
656 Объявляет — int32 Suffix = 0;
657 Цикл с условием — while (Existing.Contains(FName(*Candidate)))
659   Записывает в Candidate значение FString::Printf(TEXT("%s%d"), *FString(Base), ++Suffix)
661 Возвращает FName(*Candidate)
```

<a id="sym-602110"></a>

## FEditableComputeGraphEditorToolkit::OnAddItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 664 · function

```
void FEditableComputeGraphEditorToolkit::OnAddItem(EComputeGraphItemKind Kind)
```

AST · строки 664–731

```
666 Если (Asset == nullptr)
668   Завершает вызов без значения
671 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddItem", "Add Compute Graph Item"));
672 Вызывает Asset->Modify()
674 Объявляет — FComputeGraphDesc& Desc = Asset->GetGraphDescription();
675 Объявляет — int32 NewIndex = INDEX_NONE;
677 Выбор ветви — switch (Kind)
679   Ветка EComputeGraphItemKind::Kernel
681     Объявляет — TArray<FName> Existing;
682     Перебор — for (FComputeGraphKernelDesc const& K : Desc.Kernels)
684       Вызывает Existing.Add(K.Name)
688     Объявляет — FComputeGraphKernelDesc& New = Desc.Kernels.AddDefaulted_GetRef();
689     Записывает в New.Name значение GenerateUniqueName(Existing, TEXT("NewKernel"))
690     Записывает в New.EntryPoint значение TEXT("Main")
691     Записывает в New.GroupSize значение FIntVector(64, 1, 1)
692     Записывает в New.SourceText значение TEXT("void Main(uint3 DTId : SV_DispatchThreadID, uint3 GTId : SV_GroupThreadID, uint3 GId : SV_GroupID)\n{\n}\n")
693     Записывает в NewIndex значение Desc.Kernels.Num() - 1
694     Выходит из ближайшего цикла или switch — break;
696   Ветка EComputeGraphItemKind::Interface
698     Объявляет — TArray<FName> Existing;
699     Перебор — for (FComputeGraphDataInterfaceDesc const& I : Desc.DataInterfaces)
701       Вызывает Existing.Add(I.Name)
704     Объявляет — FComputeGraphDataInterfaceDesc& New = Desc.DataInterfaces.AddDefaulted_GetRef();
705     Записывает в New.Name значение GenerateUniqueName(Existing, TEXT("NewInterface"))
706     Записывает в NewIndex значение Desc.DataInterfaces.Num() - 1
707     Выходит из ближайшего цикла или switch — break;
709   Ветка EComputeGraphItemKind::BindingObject
711     Объявляет — TArray<FName> Existing;
712     Перебор — for (FComputeGraphDataBindingObjectDesc const& B : Desc.BindingObjects)
714       Вызывает Existing.Add(B.Name)
717     Объявляет — FComputeGraphDataBindingObjectDesc& New = Desc.BindingObjects.AddDefaulted_GetRef();
718     Записывает в New.Name значение GenerateUniqueName(Existing, TEXT("NewBindingObject"))
719     Записывает в NewIndex значение Desc.BindingObjects.Num() - 1
720     Выходит из ближайшего цикла или switch — break;
722   Ветка default
723     Завершает вызов без значения
726 Вызывает RefreshNavigatorAndDetails()
727 Если (NavigatorWidget.IsValid())
729   Вызывает NavigatorWidget->SetSelectedItem(Kind, NewIndex)
```

<a id="sym-602111"></a>

## FEditableComputeGraphEditorToolkit::OnDeleteItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 733 · function

```
void FEditableComputeGraphEditorToolkit::OnDeleteItem(EComputeGraphItemKind Kind,int32 Index)
```

AST · строки 733–776

```
735 Если (Asset == nullptr)
737   Завершает вызов без значения
740 Объявляет — FScopedTransaction Transaction(LOCTEXT("Toolkit_DeleteItem", "Delete Compute Graph Item"));
741 Вызывает Asset->Modify()
743 Объявляет — FComputeGraphDesc& Desc = Asset->GetGraphDescription();
744 Выбор ветви — switch (Kind)
746   Ветка EComputeGraphItemKind::Kernel
747     Если (Desc.Kernels.IsValidIndex(Index))
749       Вызывает Desc.Kernels.RemoveAt(Index)
751     Выходит из ближайшего цикла или switch — break;
752   Ветка EComputeGraphItemKind::Interface
753     Если (Desc.DataInterfaces.IsValidIndex(Index))
755       Вызывает Desc.DataInterfaces.RemoveAt(Index)
757     Выходит из ближайшего цикла или switch — break;
758   Ветка EComputeGraphItemKind::BindingObject
759     Если (Desc.BindingObjects.IsValidIndex(Index))
761       Вызывает Desc.BindingObjects.RemoveAt(Index)
763     Выходит из ближайшего цикла или switch — break;
764   Ветка default
765     Выходит из ближайшего цикла или switch — break;
769 Если (EditorSelection && EditorSelection->Kind == Kind && EditorSelection->Index == Index)
771   Записывает в EditorSelection->Kind значение EComputeGraphItemKind::None
772   Записывает в EditorSelection->Index значение INDEX_NONE
775 Вызывает RefreshNavigatorAndDetails()
```

<a id="sym-602112"></a>

## FEditableComputeGraphEditorToolkit::OnDuplicateItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 778 · function

```
void FEditableComputeGraphEditorToolkit::OnDuplicateItem(EComputeGraphItemKind Kind,int32 Index)
```

AST · строки 778–847

```
780 Если (Asset == nullptr)
782   Завершает вызов без значения
785 Объявляет — FScopedTransaction Transaction(LOCTEXT("Toolkit_DuplicateItem", "Duplicate Compute Graph Item"));
786 Вызывает Asset->Modify()
788 Объявляет — FComputeGraphDesc& Desc = Asset->GetGraphDescription();
789 Объявляет — int32 NewIndex = INDEX_NONE;
791 Выбор ветви — switch (Kind)
793   Ветка EComputeGraphItemKind::Kernel
794     Если (Desc.Kernels.IsValidIndex(Index))
796       Объявляет — TArray<FName> Existing;
797       Перебор — for (FComputeGraphKernelDesc const& Kernel : Desc.Kernels)
799         Вызывает Existing.Add(Kernel.Name)
802       Объявляет — FComputeGraphKernelDesc Copy = Desc.Kernels[Index];
803       Записывает в Copy.Name значение GenerateUniqueName(Existing, Copy.Name.ToString() + TEXT("_Copy"))
804       Вызывает Desc.Kernels.Add(MoveTemp(Copy))
805       Записывает в NewIndex значение Desc.Kernels.Num() - 1
807     Выходит из ближайшего цикла или switch — break;
808   Ветка EComputeGraphItemKind::Interface
809     Если (Desc.DataInterfaces.IsValidIndex(Index))
811       Объявляет — TArray<FName> Existing;
812       Перебор — for (FComputeGraphDataInterfaceDesc const& DataInterface : Desc.DataInterfaces)
814         Вызывает Existing.Add(DataInterface.Name)
817       Объявляет — FComputeGraphDataInterfaceDesc Copy = Desc.DataInterfaces[Index];
818       Записывает в Copy.Name значение GenerateUniqueName(Existing, Copy.Name.ToString() + TEXT("_Copy"))
819       Вызывает Desc.DataInterfaces.Add(MoveTemp(Copy))
820       Записывает в NewIndex значение Desc.DataInterfaces.Num() - 1
822     Выходит из ближайшего цикла или switch — break;
823   Ветка EComputeGraphItemKind::BindingObject
824     Если (Desc.BindingObjects.IsValidIndex(Index))
826       Объявляет — TArray<FName> Existing;
827       Перебор — for (FComputeGraphDataBindingObjectDesc const& BindingObject : Desc.BindingObjects)
829         Вызывает Existing.Add(BindingObject.Name)
832       Объявляет — FComputeGraphDataBindingObjectDesc Copy = Desc.BindingObjects[Index];
833       Записывает в Copy.Name значение GenerateUniqueName(Existing, Copy.Name.ToString() + TEXT("_Copy"))
834       Вызывает Desc.BindingObjects.Add(MoveTemp(Copy))
835       Записывает в NewIndex значение Desc.BindingObjects.Num() - 1
837     Выходит из ближайшего цикла или switch — break;
838   Ветка default
839     Выходит из ближайшего цикла или switch — break;
842 Вызывает RefreshNavigatorAndDetails()
843 Если (NavigatorWidget.IsValid() && NewIndex != INDEX_NONE)
845   Вызывает NavigatorWidget->SetSelectedItem(Kind, NewIndex)
```

<a id="sym-602113"></a>

## FEditableComputeGraphEditorToolkit::OnRenameItem

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 849 · function

```
void FEditableComputeGraphEditorToolkit::OnRenameItem(EComputeGraphItemKind Kind,int32 Index,FName NewName)
```

AST · строки 849–898

```
851 Если (Asset == nullptr)
853   Завершает вызов без значения
856 Объявляет — FScopedTransaction Transaction(LOCTEXT("Toolkit_RenameItem", "Rename Compute Graph Item"));
857 Вызывает Asset->Modify()
859 Объявляет — FComputeGraphDesc& Desc = Asset->GetGraphDescription();
860 Выбор ветви — switch (Kind)
862   Ветка EComputeGraphItemKind::Kernel
863     Если (Desc.Kernels.IsValidIndex(Index))
865       Записывает в Desc.Kernels[Index].Name значение NewName
867     Выходит из ближайшего цикла или switch — break;
868   Ветка EComputeGraphItemKind::Interface
869     Если (Desc.DataInterfaces.IsValidIndex(Index))
871       Объявляет — const FName OldName = Desc.DataInterfaces[Index].Name;
872       Записывает в Desc.DataInterfaces[Index].Name значение NewName
873       Вызывает RenameInterfaceInPins(Desc, OldName, NewName)
874       Если (CachedSelectedItemName == OldName)
876         Записывает в CachedSelectedItemName значение NewName
879     Выходит из ближайшего цикла или switch — break;
880   Ветка EComputeGraphItemKind::BindingObject
881     Если (Desc.BindingObjects.IsValidIndex(Index))
883       Объявляет — const FName OldName = Desc.BindingObjects[Index].Name;
884       Записывает в Desc.BindingObjects[Index].Name значение NewName
886       Вызывает RenameBindingObjectInInterfaces(Desc, OldName, NewName)
887       Если (CachedSelectedItemName == OldName)
889         Записывает в CachedSelectedItemName значение NewName
892     Выходит из ближайшего цикла или switch — break;
893   Ветка default
894     Выходит из ближайшего цикла или switch — break;
897 Вызывает RefreshNavigatorAndDetails()
```

<a id="sym-602114"></a>

## FEditableComputeGraphEditorToolkit::RefreshNavigatorAndDetails

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 900 · function

```
void FEditableComputeGraphEditorToolkit::RefreshNavigatorAndDetails()
```

AST · строки 900–913

```
902 Записывает в bDirty значение true
904 Если (NavigatorWidget.IsValid())
906   Вызывает NavigatorWidget->Refresh()
908 Если (GraphViewWidget.IsValid())
910   Вызывает GraphViewWidget->Refresh()
912 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-602115"></a>

## FEditableComputeGraphEditorToolkit::OnHlslTextCommitted

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 915 · function

```
void FEditableComputeGraphEditorToolkit::OnHlslTextCommitted(FName KernelName,FString const & NewText)
```

AST · строки 915–1023

```
917 Если (Asset == nullptr)
919   Завершает вызов без значения
922 Вызывает Asset->Modify()
924 Объявляет — FComputeGraphDesc& Desc = Asset->GetGraphDescription();
925 Перебор — for (FComputeGraphKernelDesc& KernelDesc : Desc.Kernels)
927   Если (KernelDesc.Name != KernelName)
929     Переходит к следующей итерации — continue;
932   Записывает в KernelDesc.SourceText значение NewText
934   Объявляет — TArray<FHlslExternalPinParser::FPinDeclaration> const Decls = FHlslExternalPinParser::FindExternalPins(NewText);
936   Объявляет — TSet<FString> DeclaredInputNames, DeclaredOutputNames;
937   Перебор — for (FHlslExternalPinParser::FPinDeclaration const& Decl : Decls)
939     Вызывает (Decl.bIsOutput ? DeclaredOutputNames : DeclaredInputNames).Add(Decl.FunctionName)
945   Объявляет — auto SyncPins = [](TArray<FKernelPin>& Pins, TSet<FString> const& DeclaredNames) { TArray<FString> ToAdd; TArray<int32> UnmatchedIndices; TSet<FString> ExistingNames; for (FKernelPin const& Pin : Pins) { ExistingNames.Add(Pin.KernelFunctionName); } for (FString const& Name : DeclaredNames) { if (!ExistingNames.Contains(Name)) { ToAdd.Add(Name); } } for (int32 i = 0; i < Pins.Num(); ++i) { if (!Pins[i].KernelFunctionName.IsEmpty() && !DeclaredNames.Contains(Pins[i].KernelFunctionName)) { UnmatchedIndices.Add(i); } } if (ToAdd.Num() == 1 && UnmatchedIndices.Num() == 1) { // Unambiguous rename so update the existing pin in place and preserve bindings. Pins[UnmatchedIndices[0]].KernelFunctionName = ToAdd[0]; Pins[UnmatchedIndices[0]].bOrphaned = false; } else { for (FString const& Name : ToAdd) { Pins.AddDefaulted_GetRef().KernelFunctionName = Name; } for (int32 Idx : UnmatchedIndices) { Pins[Idx].bOrphaned = true; } } };
991   Вызывает SyncPins(KernelDesc.Inputs, DeclaredInputNames)
992   Вызывает SyncPins(KernelDesc.Outputs, DeclaredOutputNames)
996   Если (!KernelDesc.EntryPoint.IsEmpty() && !FHlslExternalPinParser::FunctionExistsInText(NewText, KernelDesc.EntryPoint))
998     Объявляет — TArray<FString> Candidates = FHlslExternalPinParser::FindFunctionDefinitions(NewText);
999     Вызывает Candidates.RemoveAll([](FString const& Name) { return Name.StartsWith(TEXT("DI_")); })
1000     Если (Candidates.Num() == 1)
1002       Записывает в KernelDesc.EntryPoint значение Candidates[0]
1006   Записывает в bDirty значение true
1007   Выходит из ближайшего цикла или switch — break;
1010 Если (HlslEditorWidget.IsValid())
1012   Вызывает RefreshHlslBoundFunctions(KernelName)
1014 Если (NavigatorWidget.IsValid())
1016   Вызывает NavigatorWidget->Refresh()
1018 Если (GraphViewWidget.IsValid())
1020   Вызывает GraphViewWidget->Refresh()
1022 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-602116"></a>

## FEditableComputeGraphEditorToolkit::OnHlslTextCommitted::__anon99b026b30702

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 946 · function

```
FEditableComputeGraphEditorToolkit::OnHlslTextCommitted::__anon99b026b30702(TArray<FKernelPin>& Pins, TSet<FString> const& DeclaredNames)
```

Лямбда AST · строки 946–989

```
945 Захват лямбды — []
947 Объявляет — TArray<FString> ToAdd;
948 Объявляет — TArray<int32> UnmatchedIndices;
949 Объявляет — TSet<FString> ExistingNames;
951 Перебор — for (FKernelPin const& Pin : Pins)
953   Вызывает ExistingNames.Add(Pin.KernelFunctionName)
956 Перебор — for (FString const& Name : DeclaredNames)
958   Если (!ExistingNames.Contains(Name))
960     Вызывает ToAdd.Add(Name)
964 Цикл — for (int32 i = 0; i < Pins.Num(); ++i)
966   Если (!Pins[i].KernelFunctionName.IsEmpty() && !DeclaredNames.Contains(Pins[i].KernelFunctionName))
968     Вызывает UnmatchedIndices.Add(i)
972 Если (ToAdd.Num() == 1 && UnmatchedIndices.Num() == 1)
975   Записывает в Pins[UnmatchedIndices[0]].KernelFunctionName значение ToAdd[0]
976   Записывает в Pins[UnmatchedIndices[0]].bOrphaned значение false
978 Иначе
980   Перебор — for (FString const& Name : ToAdd)
982     Записывает в Pins.AddDefaulted_GetRef().KernelFunctionName значение Name
984   Перебор — for (int32 Idx : UnmatchedIndices)
986     Записывает в Pins[Idx].bOrphaned значение true
```

<a id="sym-602117"></a>

## FEditableComputeGraphEditorToolkit::OnHlslTextCommitted::__anon99b026b30802

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 999 · function

```
FEditableComputeGraphEditorToolkit::OnHlslTextCommitted::__anon99b026b30802(FString const& Name)
```

Лямбда AST · строки 999–999

```
999 Захват лямбды — []
999 Возвращает Name.StartsWith(TEXT("DI_"))
```

<a id="sym-602118"></a>

## FEditableComputeGraphEditorToolkit::CompileGraph

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphEditorToolkit.cpp, строка 1025 · function

```
void FEditableComputeGraphEditorToolkit::CompileGraph()
```

AST · строки 1025–1041

```
1027 Если (Asset == nullptr)
1029   Завершает вызов без значения
1033 Если (HlslEditorWidget.IsValid())
1035   Вызывает HlslEditorWidget->CommitCurrentText()
1038 Вызывает Asset->RebuildGraph()
1040 Записывает в bDirty значение false
```

<a id="sym-602119"></a>

## UEditableComputeGraphFactory::UEditableComputeGraphFactory

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphFactory.cpp, строка 9 · function

```
UEditableComputeGraphFactory::UEditableComputeGraphFactory()
```

AST · строки 9–14

```
11 Записывает в SupportedClass значение UEditableComputeGraph::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-602120"></a>

## UEditableComputeGraphFactory::FactoryCreateNew

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/EditableComputeGraphFactory.cpp, строка 16 · function

```
UObject * UEditableComputeGraphFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–19

```
18 Возвращает NewObject<UEditableComputeGraph>(InParent, InClass, InName, Flags)
```

<a id="sym-602121"></a>

## HlslExternalPinParser::StripComments

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/HlslExternalPinParser.cpp, строка 11 · function

```
FString HlslExternalPinParser::StripComments(FStringView Src)
```

AST · строки 11–54

```
13 Объявляет — FString Out;
14 Вызывает Out.Reserve(Src.Len())
16 Объявляет — const int32 Len = Src.Len();
17 Объявляет — int32 Pos = 0;
18 Цикл с условием — while (Pos < Len)
20   Если (Pos + 1 < Len && Src[Pos] == TEXT('/') && Src[Pos + 1] == TEXT('/'))
23     Обновляет Pos операцией += с 2
24     Цикл с условием — while (Pos < Len && Src[Pos] != TEXT('\n'))
26       Обновляет Out операцией += с TEXT(' ')
27       Операция — ++Pos
30   Иначе
30     Если (Pos + 1 < Len && Src[Pos] == TEXT('/') && Src[Pos + 1] == TEXT('*'))
33       Обновляет Pos операцией += с 2
34       Обновляет Out операцией += с TEXT(' ')
35       Обновляет Out операцией += с TEXT(' ')
36       Цикл с условием — while (Pos + 1 < Len && !(Src[Pos] == TEXT('*') && Src[Pos + 1] == TEXT('/')))
38         Обновляет Out операцией += с (Src[Pos] == TEXT('\n')) ? TEXT('\n') : TEXT(' ')
39         Операция — ++Pos
41       Если (Pos + 1 < Len)
43         Обновляет Out операцией += с TEXT(' ')
44         Обновляет Out операцией += с TEXT(' ')
45         Обновляет Pos операцией += с 2
48     Иначе
50       Обновляет Out операцией += с Src[Pos++]
53 Возвращает Out
```

<a id="sym-602122"></a>

## FHlslExternalPinParser::FindExternalPins

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/HlslExternalPinParser.cpp, строка 58 · function

```
TArray<FHlslExternalPinParser::FPinDeclaration> FHlslExternalPinParser::FindExternalPins(FStringView SourceText)
```

AST · строки 58–125

```
60 Объявляет — TArray<FHlslExternalPinParser::FPinDeclaration> Result;
61 Объявляет — TSet<FString> Seen;
63 Объявляет — const FString Stripped = HlslExternalPinParser::StripComments(SourceText);
64 Объявляет — TCHAR const* Data = *Stripped;
65 Объявляет — const int32 Len = Stripped.Len();
68 Объявляет — int32 Pos = 0;
69 Цикл с условием — while (Pos < Len)
71   Если (Pos + 3 < Len && Data[Pos] == TEXT('D') && Data[Pos + 1] == TEXT('I') && Data[Pos + 2] == TEXT('_') && (FChar::IsAlpha(Data[Pos + 3]) || Data[Pos + 3] == TEXT('_')))
74     Объявляет — const bool bValidStart = (Pos == 0) || !TChar<TCHAR>::IsIdentifier(Data[Pos - 1]);
76     Если (bValidStart)
79       Объявляет — const int32 NameStart = Pos;
80       Обновляет Pos операцией += с 3
81       Цикл с условием — while (Pos < Len && TChar<TCHAR>::IsIdentifier(Data[Pos]))
83         Операция — ++Pos
85       Объявляет — const FString FuncName(Pos - NameStart, Data + NameStart);
88       Объявляет — int32 AfterNamePos = Pos;
89       Цикл с условием — while (AfterNamePos < Len && (Data[AfterNamePos] == TEXT(' ') || Data[AfterNamePos] == TEXT('\t')))
91         Операция — ++AfterNamePos
94       Если (AfterNamePos < Len && Data[AfterNamePos] == TEXT('(') && !Seen.Contains(FuncName))
96         Вызывает Seen.Add(FuncName)
101         Объявляет — bool bStandaloneStatement = true;
102         Цикл — for (int32 ScanBack = NameStart - 1; ScanBack >= 0; --ScanBack)
104           Объявляет — const TCHAR PrecedingChar = Data[ScanBack];
105           Если (PrecedingChar == TEXT('\n') || PrecedingChar == TEXT('{') || PrecedingChar == TEXT('}') || PrecedingChar == TEXT(';'))
107             Выходит из ближайшего цикла или switch — break;
109           Если (PrecedingChar != TEXT(' ') && PrecedingChar != TEXT('\t') && PrecedingChar != TEXT('\r'))
111             Записывает в bStandaloneStatement значение false
112             Выходит из ближайшего цикла или switch — break;
116         Вызывает Result.Add({ FuncName, /*bIsOutput=*/bStandaloneStatement })
118       Переходит к следующей итерации — continue;
121   Операция — ++Pos
124 Возвращает Result
```

<a id="sym-602123"></a>

## FHlslExternalPinParser::FindFunctionDefinitions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/HlslExternalPinParser.cpp, строка 127 · function

```
TArray<FString> FHlslExternalPinParser::FindFunctionDefinitions(FStringView SourceText)
```

AST · строки 127–274

```
129 Объявляет — TArray<FString> Result;
131 Объявляет — const FString Stripped = HlslExternalPinParser::StripComments(SourceText);
132 Объявляет — TCHAR const* Data = *Stripped;
133 Объявляет — const int32 Len = Stripped.Len();
135 Объявляет — int32 BraceDepth = 0;
136 Объявляет — int32 Pos = 0;
137 Объявляет — TArray<FString> Words;
139 Объявляет — auto SkipAllWhitespace = [&]() { while (Pos < Len && (Data[Pos] == TEXT(' ') || Data[Pos] == TEXT('\t') || Data[Pos] == TEXT('\r') || Data[Pos] == TEXT('\n'))) { ++Pos; } };
147 Цикл с условием — while (Pos < Len)
149   Объявляет — const TCHAR CurrentChar = Data[Pos];
151   Если (CurrentChar == TEXT('{'))
153     Операция — ++BraceDepth
154     Операция — ++Pos
155     Переходит к следующей итерации — continue;
157   Если (CurrentChar == TEXT('}'))
159     Если (BraceDepth > 0)
161       Операция — --BraceDepth
163     Операция — ++Pos
164     Переходит к следующей итерации — continue;
168   Если (BraceDepth > 0)
170     Операция — ++Pos
171     Переходит к следующей итерации — continue;
175   Если (CurrentChar == TEXT(' ') || CurrentChar == TEXT('\t') || CurrentChar == TEXT('\r') || CurrentChar == TEXT('\n') || CurrentChar == TEXT(';'))
177     Операция — ++Pos
178     Переходит к следующей итерации — continue;
180   Если (CurrentChar == TEXT('['))
182     Операция — ++Pos
183     Цикл с условием — while (Pos < Len && Data[Pos] != TEXT(']'))
185       Операция — ++Pos
187     Если (Pos < Len)
189       Операция — ++Pos
191     Переходит к следующей итерации — continue;
194   Если (FChar::IsAlpha(CurrentChar) || CurrentChar == TEXT('_'))
197     Вызывает Words.Reset()
198     Цикл с условием — while (Pos < Len)
200       Цикл с условием — while (Pos < Len && (Data[Pos] == TEXT(' ') || Data[Pos] == TEXT('\t')))
202         Операция — ++Pos
204       Если (Pos >= Len)
206         Выходит из ближайшего цикла или switch — break;
208       Если (Data[Pos] == TEXT('('))
210         Выходит из ближайшего цикла или switch — break;
212       Если (FChar::IsAlpha(Data[Pos]) || Data[Pos] == TEXT('_'))
214         Объявляет — const int32 WordStart = Pos;
215         Цикл с условием — while (Pos < Len && TChar<TCHAR>::IsIdentifier(Data[Pos]))
217           Операция — ++Pos
219         Вызывает Words.Add(FString(Pos - WordStart, Data + WordStart))
221       Иначе
223         Вызывает Words.Reset()
224         Выходит из ближайшего цикла или switch — break;
228     Если (Words.Num() < 2 || Pos >= Len || Data[Pos] != TEXT('('))
230       Переходит к следующей итерации — continue;
233     Объявляет — const FString FuncName = Words.Last();
236     Объявляет — int32 ParenDepth = 1;
237     Операция — ++Pos
238     Цикл с условием — while (Pos < Len && ParenDepth > 0)
240       Если (Data[Pos] == TEXT('('))
242         Операция — ++ParenDepth
244       Иначе
244         Если (Data[Pos] == TEXT(')'))
246           Операция — --ParenDepth
248       Операция — ++Pos
252     Вызывает SkipAllWhitespace()
253     Если (Pos < Len && Data[Pos] == TEXT(':'))
255       Цикл с условием — while (Pos < Len && Data[Pos] != TEXT('{') && Data[Pos] != TEXT(';'))
257         Операция — ++Pos
260     Вызывает SkipAllWhitespace()
262     Если (Pos < Len && Data[Pos] == TEXT('{'))
264       Вызывает Result.Add(FuncName)
267     Переходит к следующей итерации — continue;
270   Операция — ++Pos
273 Возвращает Result
```

<a id="sym-602124"></a>

## FHlslExternalPinParser::FindFunctionDefinitions::__anon865fc7870102

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/HlslExternalPinParser.cpp, строка 140 · function

```
FHlslExternalPinParser::FindFunctionDefinitions::__anon865fc7870102()
```

Лямбда AST · строки 140–145

```
139 Захват лямбды — [&]
141 Цикл с условием — while (Pos < Len && (Data[Pos] == TEXT(' ') || Data[Pos] == TEXT('\t') || Data[Pos] == TEXT('\r') || Data[Pos] == TEXT('\n')))
143   Операция — ++Pos
```

<a id="sym-602125"></a>

## FHlslExternalPinParser::FunctionExistsInText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/HlslExternalPinParser.cpp, строка 276 · function

```
bool FHlslExternalPinParser::FunctionExistsInText(FStringView SourceText,FString const & FunctionName)
```

AST · строки 276–303

```
278 Объявляет — const FString Stripped = HlslExternalPinParser::StripComments(SourceText);
279 Объявляет — const int32 Len = Stripped.Len();
280 Объявляет — int32 SearchFrom = 0;
281 Цикл с условием — while (true)
283   Объявляет — const int32 Found = Stripped.Find(FunctionName, ESearchCase::CaseSensitive, ESearchDir::FromStart, SearchFrom);
284   Если (Found == INDEX_NONE)
286     Возвращает false
289   Объявляет — const bool bPrecededOk = (Found == 0) || !TChar<TCHAR>::IsIdentifier(Stripped[Found - 1]);
290   Объявляет — int32 AfterMatchPos = Found + FunctionName.Len();
292   Цикл с условием — while (AfterMatchPos < Len && FChar::IsWhitespace(Stripped[AfterMatchPos]))
294     Операция — ++AfterMatchPos
296   Если (bPrecededOk && AfterMatchPos < Len && Stripped[AfterMatchPos] == TEXT('('))
298     Возвращает true
301   Записывает в SearchFrom значение Found + 1
```

<a id="sym-602126"></a>

## FKernelPinCustomization::MakeInstance

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FKernelPinCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FKernelPinCustomization>()
```

<a id="sym-602127"></a>

## FKernelPinCustomization::CustomizeHeader

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 24 · function

```
void FKernelPinCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 24–59

```
26 Записывает в StructHandle значение StructPropertyHandle
27 Записывает в KernelFnHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKernelPin, KernelFunctionName))
28 Записывает в InterfaceNameHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKernelPin, DataInterfaceName))
29 Записывает в FunctionNameHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKernelPin, DataInterfaceFunctionName))
32 Объявляет — TSharedPtr<IPropertyHandle> ArrayHandle = StructPropertyHandle->GetParentHandle();
33 Записывает в bIsInput значение ArrayHandle.IsValid() && ArrayHandle->GetProperty() && ArrayHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FComputeGraphKernelDesc, Inputs)
36 Объявляет — TSharedPtr<IPropertyHandle> KernelDescHandle = ArrayHandle.IsValid() ? ArrayHandle->GetParentHandle() : nullptr;
37 Если (KernelDescHandle.IsValid())
39   Записывает в KernelSourceHandle значение KernelDescHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FComputeGraphKernelDesc, SourceText))
40   Записывает в KernelEntryPointHandle значение KernelDescHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FComputeGraphKernelDesc, EntryPoint))
43 Записывает в OrphanedHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKernelPin, bOrphaned))
45 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(300.f) [ SNew(STextBlock) .Text(this, &FKernelPinCustomization::GetHeaderSummaryText) .Font(CustomizationUtils.GetRegularFont()) .ColorAndOpacity(this, &FKernelPinCustomization::GetHeaderSummaryColor) .ToolTipText(this, &FKernelPinCustomization::GetOrphanedTooltipText) ]
```

<a id="sym-602128"></a>

## FKernelPinCustomization::CustomizeChildren

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 61 · function

```
void FKernelPinCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 61–140

```
64 Операция — ChildBuilder.AddCustomRow(LOCTEXT("KernelFunctionName", "Kernel Function")) .NameContent() [ KernelFnHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&KernelFunctionNameOptions) .OnComboBoxOpening(this, &FKernelPinCustomization::RefreshKernelFunctionNameOptions) .OnSelectionChanged(this, &FKernelPinCustomization::OnKernelFunctionSelected) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromString(Item.IsValid() ? *Item : FString())) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); }) [ SNew(STextBlock) .Text(this, &FKernelPinCustomization::GetCurrentKernelFunctionNameText) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ]
90 Операция — ChildBuilder.AddCustomRow(LOCTEXT("DataInterfaceName", "Data Interface")) .NameContent() [ InterfaceNameHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&InterfaceNameOptions) .OnComboBoxOpening(this, &FKernelPinCustomization::RefreshInterfaceNameOptions) .OnSelectionChanged(this, &FKernelPinCustomization::OnInterfaceSelected) .OnGenerateWidget_Lambda([](TSharedPtr<FName> Item) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromName(Item.IsValid() ? *Item : NAME_None)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); }) [ SNew(STextBlock) .Text(this, &FKernelPinCustomization::GetCurrentInterfaceNameText) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ]
116 Операция — ChildBuilder.AddCustomRow(LOCTEXT("DataInterfaceFunctionName", "Function")) .NameContent() [ FunctionNameHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&FunctionNameOptions) .OnComboBoxOpening(this, &FKernelPinCustomization::RefreshFunctionNameOptions) .OnSelectionChanged(this, &FKernelPinCustomization::OnFunctionSelected) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(FText::FromString(Item.IsValid() ? *Item : FString())) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); }) [ SNew(STextBlock) .Text(this, &FKernelPinCustomization::GetCurrentFunctionNameText) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ]
```

<a id="sym-602129"></a>

## FKernelPinCustomization::CustomizeChildren::__anon584bf01e0102

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 77 · function

```
TSharedRef<SWidget> FKernelPinCustomization::CustomizeChildren::__anon584bf01e0102(TSharedPtr<FString> Item)
```

Лямбда AST · строки 77–81

```
76 Захват лямбды — []
78 Возвращает SNew(STextBlock) .Text(FText::FromString(Item.IsValid() ? *Item : FString())) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
```

<a id="sym-602130"></a>

## FKernelPinCustomization::CustomizeChildren::__anon584bf01e0202

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 103 · function

```
TSharedRef<SWidget> FKernelPinCustomization::CustomizeChildren::__anon584bf01e0202(TSharedPtr<FName> Item)
```

Лямбда AST · строки 103–107

```
102 Захват лямбды — []
104 Возвращает SNew(STextBlock) .Text(FText::FromName(Item.IsValid() ? *Item : NAME_None)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
```

<a id="sym-602131"></a>

## FKernelPinCustomization::CustomizeChildren::__anon584bf01e0302

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 129 · function

```
TSharedRef<SWidget> FKernelPinCustomization::CustomizeChildren::__anon584bf01e0302(TSharedPtr<FString> Item)
```

Лямбда AST · строки 129–133

```
128 Захват лямбды — []
130 Возвращает SNew(STextBlock) .Text(FText::FromString(Item.IsValid() ? *Item : FString())) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
```

<a id="sym-602132"></a>

## FKernelPinCustomization::RefreshKernelFunctionNameOptions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 142 · function

```
void FKernelPinCustomization::RefreshKernelFunctionNameOptions()
```

AST · строки 142–169

```
144 Вызывает KernelFunctionNameOptions.Reset()
146 Если (!KernelSourceHandle.IsValid() || !KernelEntryPointHandle.IsValid())
148   Завершает вызов без значения
151 Объявляет — FString SourceText, EntryPoint;
152 Если (KernelSourceHandle->GetValue(SourceText) != FPropertyAccess::Success || SourceText.IsEmpty())
154   Завершает вызов без значения
156 Вызывает KernelEntryPointHandle->GetValue(EntryPoint)
158 Объявляет — const TArray<FHlslExternalPinParser::FPinDeclaration> Decls = FHlslExternalPinParser::FindExternalPins(SourceText);
159 Перебор — for (FHlslExternalPinParser::FPinDeclaration const& Decl : Decls)
163   Объявляет — const bool bWantOutput = !bIsInput;
164   Если (Decl.bIsOutput == bWantOutput)
166     Вызывает KernelFunctionNameOptions.Add(MakeShared<FString>(Decl.FunctionName))
```

<a id="sym-602133"></a>

## FKernelPinCustomization::RefreshInterfaceNameOptions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 171 · function

```
void FKernelPinCustomization::RefreshInterfaceNameOptions()
```

AST · строки 171–200

```
173 Вызывает InterfaceNameOptions.Reset()
175 Если (!StructHandle.IsValid())
177   Завершает вызов без значения
180 Объявляет — TArray<UObject*> OuterObjects;
181 Вызывает StructHandle->GetOuterObjects(OuterObjects)
182 Если (OuterObjects.Num() != 1)
184   Завершает вызов без значения
187 Объявляет — UEditableComputeGraph const* Graph = Cast<UEditableComputeGraph>(OuterObjects[0]);
188 Если (!Graph)
190   Завершает вызов без значения
193 Перебор — for (FComputeGraphDataInterfaceDesc const& InterfaceDesc : Graph->GetGraphDescription().DataInterfaces)
195   Если (!InterfaceDesc.Name.IsNone())
197     Вызывает InterfaceNameOptions.Add(MakeShared<FName>(InterfaceDesc.Name))
```

<a id="sym-602134"></a>

## FKernelPinCustomization::RefreshFunctionNameOptions

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 202 · function

```
void FKernelPinCustomization::RefreshFunctionNameOptions()
```

AST · строки 202–263

```
204 Вызывает FunctionNameOptions.Reset()
206 Если (!StructHandle.IsValid() || !InterfaceNameHandle.IsValid())
208   Завершает вызов без значения
211 Объявляет — FName CurrentInterfaceName;
212 Если (InterfaceNameHandle->GetValue(CurrentInterfaceName) != FPropertyAccess::Success || CurrentInterfaceName.IsNone())
214   Завершает вызов без значения
217 Объявляет — TArray<UObject*> OuterObjects;
218 Вызывает StructHandle->GetOuterObjects(OuterObjects)
219 Если (OuterObjects.Num() != 1)
221   Завершает вызов без значения
224 Объявляет — UEditableComputeGraph const* Graph = Cast<UEditableComputeGraph>(OuterObjects[0]);
225 Если (!Graph)
227   Завершает вызов без значения
230 Перебор — for (FComputeGraphDataInterfaceDesc const& InterfaceDesc : Graph->GetGraphDescription().DataInterfaces)
232   Если (InterfaceDesc.Name != CurrentInterfaceName)
234     Переходит к следующей итерации — continue;
238   Объявляет — UComputeDataInterface const* Interface = InterfaceDesc.Settings ? InterfaceDesc.Settings.Get() : (InterfaceDesc.Type ? Cast<UComputeDataInterface>(InterfaceDesc.Type->GetDefaultObject()) : nullptr);
242   Если (!Interface)
244     Выходит из ближайшего цикла или switch — break;
247   Объявляет — TArray<FShaderFunctionDefinition> Functions;
248   Если (bIsInput)
250     Вызывает Interface->GetSupportedInputs(Functions)
252   Иначе
254     Вызывает Interface->GetSupportedOutputs(Functions)
257   Перебор — for (FShaderFunctionDefinition const& Fn : Functions)
259     Вызывает FunctionNameOptions.Add(MakeShared<FString>(Fn.Name))
261   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-602135"></a>

## FKernelPinCustomization::OnKernelFunctionSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 265 · function

```
void FKernelPinCustomization::OnKernelFunctionSelected(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 265–271

```
267 Если (KernelFnHandle.IsValid() && NewValue.IsValid())
269   Вызывает KernelFnHandle->SetValue(*NewValue)
```

<a id="sym-602136"></a>

## FKernelPinCustomization::OnInterfaceSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 273 · function

```
void FKernelPinCustomization::OnInterfaceSelected(TSharedPtr<FName> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 273–285

```
275 Если (InterfaceNameHandle.IsValid() && NewValue.IsValid())
277   Вызывает InterfaceNameHandle->SetValue(*NewValue)
280   Если (FunctionNameHandle.IsValid())
282     Вызывает FunctionNameHandle->SetValue(FString())
```

<a id="sym-602137"></a>

## FKernelPinCustomization::OnFunctionSelected

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 287 · function

```
void FKernelPinCustomization::OnFunctionSelected(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 287–293

```
289 Если (FunctionNameHandle.IsValid() && NewValue.IsValid())
291   Вызывает FunctionNameHandle->SetValue(*NewValue)
```

<a id="sym-602138"></a>

## FKernelPinCustomization::GetHeaderSummaryColor

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 295 · function

```
FSlateColor FKernelPinCustomization::GetHeaderSummaryColor() const
```

AST · строки 295–298

```
297 Возвращает NeedsAttention() ? FSlateColor(FLinearColor(1.f, 0.4f, 0.2f, 1.f)) : FSlateColor::UseForeground()
```

<a id="sym-602139"></a>

## FKernelPinCustomization::GetOrphanedTooltipText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 300 · function

```
FText FKernelPinCustomization::GetOrphanedTooltipText() const
```

AST · строки 300–316

```
302 Если (!NeedsAttention())
304   Возвращает FText::GetEmpty()
307 Объявляет — bool bOrphaned = false;
308 Если (OrphanedHandle.IsValid())
310   Вызывает OrphanedHandle->GetValue(bOrphaned)
313 Возвращает bOrphaned ? LOCTEXT("OrphanedPinTooltip", "This pin's kernel function no longer appears in the HLSL. Update or remove the binding.") : LOCTEXT("IncompletePinTooltip", "This pin is not fully configured. Set the kernel function, data interface, and data interface function.")
```

<a id="sym-602140"></a>

## FKernelPinCustomization::NeedsAttention

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 318 · function

```
bool FKernelPinCustomization::NeedsAttention() const
```

AST · строки 318–344

```
320 Объявляет — FString KernelFn;
321 Если (KernelFnHandle.IsValid() && KernelFnHandle->GetValue(KernelFn) == FPropertyAccess::Success && KernelFn.IsEmpty())
323   Возвращает true
326 Объявляет — FName InterfaceName;
327 Если (InterfaceNameHandle.IsValid() && InterfaceNameHandle->GetValue(InterfaceName) == FPropertyAccess::Success && InterfaceName.IsNone())
329   Возвращает true
332 Объявляет — FString FunctionName;
333 Если (FunctionNameHandle.IsValid() && FunctionNameHandle->GetValue(FunctionName) == FPropertyAccess::Success && FunctionName.IsEmpty())
335   Возвращает true
338 Объявляет — bool bOrphaned = false;
339 Если (OrphanedHandle.IsValid())
341   Вызывает OrphanedHandle->GetValue(bOrphaned)
343 Возвращает bOrphaned
```

<a id="sym-602141"></a>

## FKernelPinCustomization::GetHeaderSummaryText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 346 · function

```
FText FKernelPinCustomization::GetHeaderSummaryText() const
```

AST · строки 346–374

```
348 Если (!KernelFnHandle.IsValid())
350   Возвращает FText::GetEmpty()
353 Объявляет — FString KernelFn;
354 Вызывает KernelFnHandle->GetValue(KernelFn)
356 Объявляет — FName InterfaceName;
357 Вызывает InterfaceNameHandle->GetValue(InterfaceName)
359 Объявляет — FString InterfaceFn;
360 Вызывает FunctionNameHandle->GetValue(InterfaceFn)
362 Если (KernelFn.IsEmpty() && InterfaceName.IsNone() && InterfaceFn.IsEmpty())
364   Возвращает LOCTEXT("EmptyPin", "(empty)")
367 Объявляет — const FString Arrow = bIsInput ? TEXT(" \u2190 ") : TEXT(" \u2192 ");
368 Объявляет — FString Summary = KernelFn + Arrow + InterfaceName.ToString();
369 Если (!InterfaceFn.IsEmpty())
371   Обновляет Summary операцией += с TEXT(".") + InterfaceFn
373 Возвращает FText::FromString(Summary)
```

<a id="sym-602142"></a>

## FKernelPinCustomization::GetCurrentKernelFunctionNameText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 376 · function

```
FText FKernelPinCustomization::GetCurrentKernelFunctionNameText() const
```

AST · строки 376–387

```
378 Объявляет — FString Value;
379 Если (KernelFnHandle.IsValid() && KernelFnHandle->GetValue(Value) == FPropertyAccess::Success)
381   Если (!Value.IsEmpty())
383     Возвращает FText::FromString(Value)
386 Возвращает LOCTEXT("SelectKernelFn", "(select)")
```

<a id="sym-602143"></a>

## FKernelPinCustomization::GetCurrentInterfaceNameText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 389 · function

```
FText FKernelPinCustomization::GetCurrentInterfaceNameText() const
```

AST · строки 389–400

```
391 Объявляет — FName Value;
392 Если (InterfaceNameHandle.IsValid() && InterfaceNameHandle->GetValue(Value) == FPropertyAccess::Success)
394   Если (!Value.IsNone())
396     Возвращает FText::FromName(Value)
399 Возвращает LOCTEXT("SelectInterface", "(select)")
```

<a id="sym-602144"></a>

## FKernelPinCustomization::GetCurrentFunctionNameText

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/Private/KernelPinCustomization.cpp, строка 402 · function

```
FText FKernelPinCustomization::GetCurrentFunctionNameText() const
```

AST · строки 402–413

```
404 Объявляет — FString Value;
405 Если (FunctionNameHandle.IsValid() && FunctionNameHandle->GetValue(Value) == FPropertyAccess::Success)
407   Если (!Value.IsEmpty())
409     Возвращает FText::FromString(Value)
412 Возвращает LOCTEXT("SelectFunction", "(select)")
```

<a id="sym-602145"></a>

## FCustomMeshTriangle::GENERATED_USTRUCT_BODY

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Classes/CustomMeshComponent.h, строка 17 · prototype

```
FCustomMeshTriangle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-602146"></a>

## UCustomMeshComponent::SetCustomMeshTriangles

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Classes/CustomMeshComponent.h, строка 37 · prototype

```
UE_API bool UCustomMeshComponent::SetCustomMeshTriangles(const TArray<FCustomMeshTriangle> & Triangles)
```

[Разбор связанной реализации](symbols-0603.md#sym-602161)

Комментарий исходника

```
Set the geometry to use on this triangle mesh
```

<a id="sym-602147"></a>

## UCustomMeshComponent::AddCustomMeshTriangles

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Classes/CustomMeshComponent.h, строка 41 · prototype

```
UE_API void UCustomMeshComponent::AddCustomMeshTriangles(const TArray<FCustomMeshTriangle> & Triangles)
```

[Разбор связанной реализации](symbols-0603.md#sym-602162)

Комментарий исходника

```
Add to the geometry to use on this triangle mesh.  This may cause an allocation.  Use SetCustomMeshTriangles() instead when possible to reduce allocations.
```

<a id="sym-602148"></a>

## UCustomMeshComponent::ClearCustomMeshTriangles

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Classes/CustomMeshComponent.h, строка 45 · prototype

```
UE_API void UCustomMeshComponent::ClearCustomMeshTriangles()
```

[Разбор связанной реализации](symbols-0603.md#sym-602163)

Комментарий исходника

```
Removes all geometry from this triangle mesh.  Does not deallocate memory, allowing new geometry to reuse the existing allocation.
```

<a id="sym-602149"></a>

## UCustomMeshComponent::CreateSceneProxy

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Classes/CustomMeshComponent.h, строка 50 · prototype

```
UE_API FPrimitiveSceneProxy * UCustomMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0603.md#sym-602164)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-602150"></a>

## UCustomMeshComponent::GetNumMaterials

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Classes/CustomMeshComponent.h, строка 54 · prototype

```
UE_API int32 UCustomMeshComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602165)

Комментарий исходника

```
~ Begin UMeshComponent Interface.
```

<a id="sym-602151"></a>

## UCustomMeshComponent::CalcBounds

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Classes/CustomMeshComponent.h, строка 58 · prototype

```
UE_API FBoxSphereBounds UCustomMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602166)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-602152"></a>

## FCustomMeshSceneProxy::GetTypeHash

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 24 · function

```
SIZE_T FCustomMeshSceneProxy::GetTypeHash() const
```

AST · строки 24–28

```
26 Объявляет — static size_t UniquePointer;
27 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-602153"></a>

## FCustomMeshSceneProxy::FCustomMeshSceneProxy

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 30 · function

```
FCustomMeshSceneProxy::FCustomMeshSceneProxy(UCustomMeshComponent * Component)
```

AST · строки 30–86

```
31 Инициализирует — : FPrimitiveSceneProxy(Component) , VertexFactory(GetScene().GetFeatureLevel(), "FCustomMeshSceneProxy") , MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform()))
35 Объявляет — const FColor VertexColor(255,255,255);
37 Объявляет — TArray<FDynamicMeshVertex> Vertices;
38 Объявляет — const int32 NumTris = Component->CustomMeshTris.Num();
39 Вызывает Vertices.AddUninitialized(NumTris * 3)
40 Вызывает IndexBuffer.Indices.AddUninitialized(NumTris * 3)
42 Цикл — for(int32 TriIdx = 0; TriIdx < NumTris; TriIdx++)
44   Объявляет — FCustomMeshTriangle& Tri = Component->CustomMeshTris[TriIdx];
46   Объявляет — const FVector Edge01 = (Tri.Vertex1 - Tri.Vertex0);
47   Объявляет — const FVector Edge02 = (Tri.Vertex2 - Tri.Vertex0);
49   Объявляет — const FVector TangentX = Edge01.GetSafeNormal();
50   Объявляет — const FVector TangentZ = (Edge02 ^ Edge01).GetSafeNormal();
51   Объявляет — const FVector TangentY = (TangentX ^ TangentZ).GetSafeNormal();
53   Объявляет — FDynamicMeshVertex Vert;
55   Записывает в Vert.Color значение VertexColor
56   Вызывает Vert.SetTangents((FVector3f)TangentX, (FVector3f)TangentY, (FVector3f)TangentZ)
58   Записывает в Vert.Position значение (FVector3f)Tri.Vertex0
59   Записывает в Vertices[TriIdx * 3 + 0] значение Vert
60   Записывает в IndexBuffer.Indices[TriIdx * 3 + 0] значение TriIdx * 3 + 0
62   Записывает в Vert.Position значение (FVector3f)Tri.Vertex1
63   Записывает в Vertices[TriIdx * 3 + 1] значение Vert
64   Записывает в IndexBuffer.Indices[TriIdx * 3 + 1] значение TriIdx * 3 + 1
66   Записывает в Vert.Position значение (FVector3f)Tri.Vertex2
67   Записывает в Vertices[TriIdx * 3 + 2] значение Vert
68   Записывает в IndexBuffer.Indices[TriIdx * 3 + 2] значение TriIdx * 3 + 2
71 Вызывает VertexBuffers.InitFromDynamicVertex(&VertexFactory, Vertices)
74 Вызывает BeginInitResource(&VertexBuffers.PositionVertexBuffer)
75 Вызывает BeginInitResource(&VertexBuffers.StaticMeshVertexBuffer)
76 Вызывает BeginInitResource(&VertexBuffers.ColorVertexBuffer)
77 Вызывает BeginInitResource(&IndexBuffer)
78 Вызывает BeginInitResource(&VertexFactory)
81 Записывает в Material значение Component->GetMaterial(0)
82 Если (Material == NULL)
84   Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
```

<a id="sym-602154"></a>

## FCustomMeshSceneProxy::~FCustomMeshSceneProxy

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 88 · function

```
FCustomMeshSceneProxy::~FCustomMeshSceneProxy()
```

AST · строки 88–95

```
90 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
91 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
92 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
93 Вызывает IndexBuffer.ReleaseResource()
94 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-602155"></a>

## FCustomMeshSceneProxy::GetDynamicMeshElements

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 97 · function

```
void FCustomMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 97–150

```
99 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_CustomMeshSceneProxy_GetDynamicMeshElements )
101 Объявляет — const bool bWireframe = AllowDebugViewmodes() && ViewFamily.EngineShowFlags.Wireframe;
103 Объявляет — auto WireframeMaterialInstance = new FColoredMaterialRenderProxy( GEngine->WireframeMaterial ? GEngine->WireframeMaterial->GetRenderProxy() : NULL, FLinearColor(0, 0.5f, 1.f) );
108 Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
110 Объявляет — FMaterialRenderProxy* MaterialProxy = NULL;
111 Если (bWireframe)
113   Записывает в MaterialProxy значение WireframeMaterialInstance
115 Иначе
117   Записывает в MaterialProxy значение Material->GetRenderProxy()
120 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
122   Если (VisibilityMap & (1 << ViewIndex))
124     Объявляет — const FSceneView* View = Views[ViewIndex];
126     Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
127     Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
128     Записывает в BatchElement.IndexBuffer значение &IndexBuffer
129     Записывает в Mesh.bWireframe значение bWireframe
130     Записывает в Mesh.VertexFactory значение &VertexFactory
131     Записывает в Mesh.MaterialRenderProxy значение MaterialProxy
133     Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
134     Объявляет — FPrimitiveUniformShaderParametersBuilder Builder;
135     Вызывает BuildUniformShaderParameters(Builder)
136     Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), Builder)
137     Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
139     Записывает в BatchElement.FirstIndex значение 0
140     Записывает в BatchElement.NumPrimitives значение IndexBuffer.Indices.Num() / 3
141     Записывает в BatchElement.MinVertexIndex значение 0
142     Записывает в BatchElement.MaxVertexIndex значение VertexBuffers.PositionVertexBuffer.GetNumVertices() - 1
143     Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
144     Записывает в Mesh.Type значение PT_TriangleList
145     Записывает в Mesh.DepthPriorityGroup значение SDPG_World
146     Записывает в Mesh.bCanApplyViewModeOverrides значение false
147     Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-602156"></a>

## FCustomMeshSceneProxy::GetViewRelevance

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 152 · function

```
FPrimitiveViewRelevance FCustomMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 152–165

```
154 Объявляет — FPrimitiveViewRelevance Result;
155 Записывает в Result.bDrawRelevance значение IsShown(View)
156 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
157 Записывает в Result.bDynamicRelevance значение true
158 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
159 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
160 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
161 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
162 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
163 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
164 Возвращает Result
```

<a id="sym-602157"></a>

## FCustomMeshSceneProxy::CanBeOccluded

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 167 · function

```
bool FCustomMeshSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 167–170

```
169 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-602158"></a>

## FCustomMeshSceneProxy::GetMemoryFootprint

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 172 · function

```
uint32 FCustomMeshSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 172–172

```
172 Возвращает ( sizeof( *this ) + GetAllocatedSize() )
```

<a id="sym-602159"></a>

## FCustomMeshSceneProxy::GetAllocatedSize

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 174 · function

```
uint32 FCustomMeshSceneProxy::GetAllocatedSize(void) const
```

AST · строки 174–174

```
174 Возвращает ( FPrimitiveSceneProxy::GetAllocatedSize() )
```

<a id="sym-602160"></a>

## UCustomMeshComponent::UCustomMeshComponent

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 188 · function

```
UCustomMeshComponent::UCustomMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 188–194

```
189 Инициализирует — : Super( ObjectInitializer )
191 Записывает в PrimaryComponentTick.bCanEverTick значение false
193 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
```

<a id="sym-602161"></a>

## UCustomMeshComponent::SetCustomMeshTriangles

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 196 · function

```
bool UCustomMeshComponent::SetCustomMeshTriangles(const TArray<FCustomMeshTriangle> & Triangles)
```

AST · строки 196–205

```
198 Записывает в CustomMeshTris значение Triangles
201 Вызывает MarkRenderStateDirty()
202 Вызывает UpdateBounds()
204 Возвращает true
```

<a id="sym-602162"></a>

## UCustomMeshComponent::AddCustomMeshTriangles

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 207 · function

```
void UCustomMeshComponent::AddCustomMeshTriangles(const TArray<FCustomMeshTriangle> & Triangles)
```

AST · строки 207–214

```
209 Вызывает CustomMeshTris.Append(Triangles)
212 Вызывает MarkRenderStateDirty()
213 Вызывает UpdateBounds()
```

<a id="sym-602163"></a>

## UCustomMeshComponent::ClearCustomMeshTriangles

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 216 · function

```
void UCustomMeshComponent::ClearCustomMeshTriangles()
```

AST · строки 216–223

```
218 Вызывает CustomMeshTris.Reset()
221 Вызывает MarkRenderStateDirty()
222 Вызывает UpdateBounds()
```

<a id="sym-602164"></a>

## UCustomMeshComponent::CreateSceneProxy

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 226 · function

```
FPrimitiveSceneProxy * UCustomMeshComponent::CreateSceneProxy()
```

AST · строки 226–234

```
228 Объявляет — FPrimitiveSceneProxy* Proxy = NULL;
229 Если (CustomMeshTris.Num() > 0)
231   Записывает в Proxy значение new FCustomMeshSceneProxy(this)
233 Возвращает Proxy
```

<a id="sym-602165"></a>

## UCustomMeshComponent::GetNumMaterials

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 236 · function

```
int32 UCustomMeshComponent::GetNumMaterials() const
```

AST · строки 236–239

```
238 Возвращает 1
```

<a id="sym-602166"></a>

## UCustomMeshComponent::CalcBounds

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponent.cpp, строка 242 · function

```
FBoxSphereBounds UCustomMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 242–260

```
244 Объявляет — FBox BoundingBox(ForceInit);
247 Цикл — for (int32 Index = 0; Index < CustomMeshTris.Num(); ++Index)
249   Обновляет BoundingBox операцией += с LocalToWorld.TransformPosition(CustomMeshTris[Index].Vertex0)
250   Обновляет BoundingBox операцией += с LocalToWorld.TransformPosition(CustomMeshTris[Index].Vertex1)
251   Обновляет BoundingBox операцией += с LocalToWorld.TransformPosition(CustomMeshTris[Index].Vertex2)
254 Объявляет — FBoxSphereBounds NewBounds;
255 Записывает в NewBounds.BoxExtent значение BoundingBox.GetExtent()
256 Записывает в NewBounds.Origin значение BoundingBox.GetCenter()
257 Записывает в NewBounds.SphereRadius значение NewBounds.BoxExtent.Size()
259 Возвращает NewBounds
```

<a id="sym-602167"></a>

## FCustomMeshComponentPlugin::StartupModule

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponentPlugin.cpp, строка 11 · prototype

```
void FCustomMeshComponentPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-602168"></a>

## FCustomMeshComponentPlugin::ShutdownModule

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponentPlugin.cpp, строка 12 · prototype

```
void FCustomMeshComponentPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0603.md#sym-602170)

<a id="sym-602169"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponentPlugin.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FCustomMeshComponentPlugin,CustomMeshComponent)
```

Границы Ctags · строки 15–22

```
20 Пустое тело функции.
```

<a id="sym-602170"></a>

## FCustomMeshComponentPlugin::ShutdownModule

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Private/CustomMeshComponentPlugin.cpp, строка 25 · function

```
void FCustomMeshComponentPlugin::ShutdownModule()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-602171"></a>

## ICustomMeshComponentPlugin::Get

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Public/ICustomMeshComponentPlugin.h, строка 24 · function

```
ICustomMeshComponentPlugin & ICustomMeshComponentPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< ICustomMeshComponentPlugin >( "CustomMeshComponentPlugin" )
```

<a id="sym-602172"></a>

## ICustomMeshComponentPlugin::IsAvailable

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/Public/ICustomMeshComponentPlugin.h, строка 34 · function

```
bool ICustomMeshComponentPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "CustomMeshComponentPlugin" )
```

<a id="sym-602173"></a>

## UDataRegistry::UDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 19 · function

```
UDataRegistry::UDataRegistry()
```

AST · строки 19–23

```
20 Инициализирует — : Cache(new FDataRegistryCache())
21 Пустое тело функции.
```

<a id="sym-602174"></a>

## UDataRegistry::~UDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 25 · function

```
UDataRegistry::~UDataRegistry()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-602175"></a>

## UDataRegistry::BeginDestroy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 30 · function

```
void UDataRegistry::BeginDestroy()
```

AST · строки 30–41

```
32 Если (Cache && !IsEngineExitRequested())
34   Вызывает Cache->ClearCache(true)
37   Операция — delete Cache
40 Вызывает Super::BeginDestroy()
```

<a id="sym-602176"></a>

## UDataRegistry::GetItemStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 43 · function

```
const UScriptStruct * UDataRegistry::GetItemStruct() const
```

AST · строки 43–46

```
45 Возвращает ItemStruct
```

<a id="sym-602177"></a>

## UDataRegistry::DoesItemStructMatchFilter

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 48 · function

```
bool UDataRegistry::DoesItemStructMatchFilter(FName FilterStructName) const
```

AST · строки 48–67

```
50 Если (FilterStructName == NAME_None)
52   Возвращает true
55 Объявляет — UStruct* CheckStruct = (UStruct*)ItemStruct;
57 Цикл с условием — while (CheckStruct)
59   Если (CheckStruct->GetFName() == FilterStructName)
61     Возвращает true
63   Записывает в CheckStruct значение CheckStruct->GetSuperStruct()
66 Возвращает false
```

<a id="sym-602178"></a>

## UDataRegistry::GetIdFormat

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 69 · function

```
const FDataRegistryIdFormat & UDataRegistry::GetIdFormat() const
```

Границы Ctags · строки 69–72

```
71 Возвращает IdFormat
```

<a id="sym-602179"></a>

## UDataRegistry::GetRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 74 · function

```
const FName UDataRegistry::GetRegistryType() const
```

AST · строки 74–77

```
76 Возвращает RegistryType
```

<a id="sym-602180"></a>

## UDataRegistry::GetRegistryDescription

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 79 · function

```
FText UDataRegistry::GetRegistryDescription() const
```

AST · строки 79–94

```
81 Объявляет — FText FormatDescription;
82 Объявляет — FDataRegistryIdFormat TempIdFormat = GetIdFormat();
84 Если (TempIdFormat.BaseGameplayTag.IsValid())
86   Записывает в FormatDescription значение LOCTEXT("FormatDescription_UsingTags", "using tags")
88 Иначе
90   Записывает в FormatDescription значение LOCTEXT("FormatDescription_UsingNames", "using names")
93 Возвращает FText::Format(LOCTEXT("RegistryDescription_Format", "{0}: Type {1}, {2}"), FText::AsCultureInvariant(GetName()), FText::AsCultureInvariant(GetRegistryType().ToString()), FormatDescription)
```

<a id="sym-602181"></a>

## UDataRegistry::IsInitialized

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 96 · function

```
bool UDataRegistry::IsInitialized() const
```

AST · строки 96–99

```
98 Возвращает bIsInitialized
```

<a id="sym-602182"></a>

## UDataRegistry::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 101 · function

```
bool UDataRegistry::Initialize()
```

AST · строки 101–134

```
103 Объявляет — bool bAnyInitialized = false;
104 Перебор — for (UDataRegistrySource* Source : DataSources)
106   Если (Source)
108     Если (Source->IsInitialized())
110       Записывает в bAnyInitialized значение true
112     Иначе
114       Обновляет bAnyInitialized операцией |= с Source->Initialize()
119 Если (bAnyInitialized)
121   Вызывает RefreshRuntimeSources()
123   Записывает в bIsInitialized значение true
125   Записывает в RuntimeCachePolicy значение DefaultCachePolicy
128   Объявляет — FTimerManager* TimerManager = GetTimerManager();
129   Вызывает check(TimerManager)
130   Вызывает TimerManager->SetTimer(UpdateTimer, this, &UDataRegistry::TimerUpdate, TimerUpdateFrequency, true, FMath::FRand() * TimerUpdateFrequency)
133 Возвращает bIsInitialized
```

<a id="sym-602183"></a>

## UDataRegistry::Deinitialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 136 · function

```
void UDataRegistry::Deinitialize()
```

AST · строки 136–165

```
138 Если (bIsInitialized)
140   Вызывает ResetRuntimeState()
143   Цикл — for (int32 i = 0; i < DataSources.Num(); i++)
145     Объявляет — UDataRegistrySource* Source = DataSources[i];
146     Если (Source)
148       Вызывает Source->Deinitialize()
152   Объявляет — FTimerManager* TimerManager = GetTimerManager();
153   Если (TimerManager)
155     Вызывает TimerManager->ClearTimer(UpdateTimer)
158   Записывает в bIsInitialized значение false
161   Вызывает RefreshRuntimeSources()
163   Вызывает ensureMsgf(RuntimeSources.Num() == 0, TEXT("Some RuntimeSources did not correctly deinitialize!"))
```

<a id="sym-602184"></a>

## UDataRegistry::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 167 · function

```
void UDataRegistry::ResetRuntimeState()
```

AST · строки 167–181

```
169 Записывает в RuntimeCachePolicy значение DefaultCachePolicy
171 Перебор — for (UDataRegistrySource* Source : RuntimeSources)
173   Если (Source)
175     Вызывает Source->ResetRuntimeState()
179 Вызывает Cache->ClearCache(true)
180 Вызывает InvalidateCacheVersion()
```

<a id="sym-602185"></a>

## UDataRegistry::MarkRuntimeDirty

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 183 · function

```
void UDataRegistry::MarkRuntimeDirty()
```

Выполняет присваивание bNeedsRuntimeRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в bNeedsRuntimeRefresh значение true
```

<a id="sym-602186"></a>

## UDataRegistry::RuntimeRefreshIfNeeded

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 188 · function

```
void UDataRegistry::RuntimeRefreshIfNeeded()
```

AST · строки 188–194

```
190 Если (bNeedsRuntimeRefresh && bIsInitialized)
192   Вызывает RefreshRuntimeSources()
```

<a id="sym-602187"></a>

## UDataRegistry::RegisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 196 · function

```
EDataRegistryRegisterAssetResult UDataRegistry::RegisterSpecificAsset(const FAssetData & AssetData,int32 AssetPriority)
```

AST · строки 196–222

```
198 Объявляет — EDataRegistryRegisterAssetResult RegisterAssetResult = EDataRegistryRegisterAssetResult::NotRegistered;
200 Цикл — for (int32 i = 0; i < DataSources.Num(); i++)
202   Объявляет — UDataRegistrySource* Source = DataSources[i];
203   Если (Source)
205     Объявляет — EDataRegistryRegisterAssetResult CurrentRegisterAssetResult = Source->RegisterSpecificAsset(AssetData, AssetPriority);
208     Если (CurrentRegisterAssetResult > RegisterAssetResult)
210       Записывает в RegisterAssetResult значение CurrentRegisterAssetResult
215 Если (DidRegisterAssetResultCauseChange(RegisterAssetResult) && IsInitialized())
218   Вызывает RefreshRuntimeSources()
221 Возвращает RegisterAssetResult
```

<a id="sym-602188"></a>

## UDataRegistry::DidRegisterAssetResultCauseChange

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 224 · function

```
bool UDataRegistry::DidRegisterAssetResultCauseChange(EDataRegistryRegisterAssetResult RegisterAssetStatus) const
```

Результат определяет оператор == для левого операнда RegisterAssetStatus и правого операнда EDataRegistryRegisterAssetResult::RegisteredSuccesfully.

AST · строки 224–227

```
226 Возвращает RegisterAssetStatus == EDataRegistryRegisterAssetResult::RegisteredSuccesfully
```

<a id="sym-602189"></a>

## UDataRegistry::UnregisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 229 · function

```
bool UDataRegistry::UnregisterSpecificAsset(const FSoftObjectPath & AssetPath)
```

AST · строки 229–249

```
231 Объявляет — bool bMadeChange = false;
233 Цикл — for (int32 i = 0; i < DataSources.Num(); i++)
235   Объявляет — UDataRegistrySource* Source = DataSources[i];
236   Если (Source && Source->UnregisterSpecificAsset(AssetPath))
238     Записывает в bMadeChange значение true
242 Если (bMadeChange && IsInitialized())
245   Вызывает RefreshRuntimeSources()
248 Возвращает bMadeChange
```

<a id="sym-602190"></a>

## UDataRegistry::UnregisterAssetsWithPriority

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 251 · function

```
int32 UDataRegistry::UnregisterAssetsWithPriority(int32 AssetPriority)
```

AST · строки 251–271

```
253 Объявляет — int32 NumberUnregistered = 0;
255 Цикл — for (int32 i = 0; i < DataSources.Num(); i++)
257   Объявляет — UDataRegistrySource* Source = DataSources[i];
258   Если (Source)
260     Обновляет NumberUnregistered операцией += с Source->UnregisterAssetsWithPriority(AssetPriority)
264 Если (NumberUnregistered > 0 && IsInitialized())
267   Вызывает RefreshRuntimeSources()
270 Возвращает NumberUnregistered
```

<a id="sym-602191"></a>

## UDataRegistry::GetLowestAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 273 · function

```
EDataRegistryAvailability UDataRegistry::GetLowestAvailability() const
```

AST · строки 273–293

```
275 Если (RuntimeSources.Num() == 0)
277   Возвращает EDataRegistryAvailability::DoesNotExist
280 Объявляет — EDataRegistryAvailability LowestAvailability = RuntimeSources[0]->GetSourceAvailability();
282 Цикл — for (int32 i = 1; i < RuntimeSources.Num(); i++)
284   Объявляет — EDataRegistryAvailability SourceAvailability = RuntimeSources[i]->GetSourceAvailability();
286   Если ((uint8)SourceAvailability < (uint8)LowestAvailability)
288     Записывает в LowestAvailability значение SourceAvailability
292 Возвращает LowestAvailability
```

<a id="sym-602192"></a>

## UDataRegistry::GetRuntimeCachePolicy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 295 · function

```
const FDataRegistryCachePolicy & UDataRegistry::GetRuntimeCachePolicy() const
```

Границы Ctags · строки 295–303

```
297 Если (!bIsInitialized)
299   Возвращает DefaultCachePolicy
302 Возвращает RuntimeCachePolicy
```

<a id="sym-602193"></a>

## UDataRegistry::SetRuntimeCachePolicy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 305 · function

```
void UDataRegistry::SetRuntimeCachePolicy(const FDataRegistryCachePolicy & NewPolicy)
```

AST · строки 305–309

```
307 Записывает в RuntimeCachePolicy значение NewPolicy
308 Вызывает ApplyCachePolicy()
```

<a id="sym-602194"></a>

## UDataRegistry::ApplyCachePolicy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 311 · function

```
void UDataRegistry::ApplyCachePolicy()
```

AST · строки 311–360

```
313 Объявляет — bool bMadeChange = false;
314 Объявляет — float CurrentTime = GetCurrentTime();
316 Объявляет — TArray<TPair<FCachedDataRegistryItem*, float> > SortedItems;
317 Объявляет — TArray<FCachedDataRegistryItem*> ItemsToDelete;
319 Перебор — for (TPair<FDataRegistryLookup, TUniquePtr<FCachedDataRegistryItem>>& Pair : Cache->LookupCache)
321   Объявляет — float Relevancy = Pair.Value->GetRelevancy(RuntimeCachePolicy, CurrentTime);
323   Если (Relevancy < 1.0f)
325     Вызывает SortedItems.Emplace(Pair.Value.Get(), Relevancy)
329 Вызывает SortedItems.Sort([&](const TPair<FCachedDataRegistryItem*, float>& A, const TPair<FCachedDataRegistryItem*, float>& B) { return A.Value < B.Value; })
333 Цикл — for (int32 i = 0; i < SortedItems.Num(); i++)
335   Объявляет — float Relevancy = SortedItems[i].Value;
336   Объявляет — FCachedDataRegistryItem* Item = SortedItems[i].Key;
338   Объявляет — int32 CurrentCount = Cache->LookupCache.Num();
340   Если (Relevancy < 0 && CurrentCount > RuntimeCachePolicy.MinNumberKept)
343     Вызывает Cache->RemoveCacheEntry(Item->LookupKey)
344     Записывает в bMadeChange значение true
345     Переходит к следующей итерации — continue;
347   Иначе
347     Если (RuntimeCachePolicy.MaxNumberKept && CurrentCount > RuntimeCachePolicy.MaxNumberKept)
350       Вызывает Cache->RemoveCacheEntry(Item->LookupKey)
351       Записывает в bMadeChange значение true
352       Переходит к следующей итерации — continue;
356 Если (bMadeChange)
358   Вызывает InvalidateCacheVersion()
```

<a id="sym-602195"></a>

## UDataRegistry::ApplyCachePolicy::__anoncb9d313b0102

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 329 · function

```
UDataRegistry::ApplyCachePolicy::__anoncb9d313b0102(const TPair<FCachedDataRegistryItem*, float>& A, const TPair<FCachedDataRegistryItem*, float>& B)
```

Лямбда AST · строки 329–331

```
329 Захват лямбды — [&]
330 Возвращает A.Value < B.Value
```

<a id="sym-602196"></a>

## UDataRegistry::IsCacheGetResultValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 362 · function

```
bool UDataRegistry::IsCacheGetResultValid(FDataRegistryCacheGetResult Result) const
```

AST · строки 362–377

```
364 Если (!Result.IsPersistent())
366   Возвращает false
369 Объявляет — FDataRegistryCacheGetResult CurrentVersion = GetCacheResultVersion();
371 Если (Result.IsValidForVersion(CurrentVersion.GetVersionSource(), CurrentVersion.GetCacheVersion()))
373   Возвращает true
376 Возвращает false
```

<a id="sym-602197"></a>

## UDataRegistry::GetCacheResultVersion

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 379 · function

```
FDataRegistryCacheGetResult UDataRegistry::GetCacheResultVersion() const
```

AST · строки 379–404

```
381 Объявляет — bool bIsVolatile = RuntimeCachePolicy.bCacheIsAlwaysVolatile || FDataRegistryResolverScope::IsStackVolatile();
383 Если (bIsVolatile)
386   Возвращает FDataRegistryCacheGetResult(EDataRegistryCacheGetStatus::FoundVolatile)
389 Объявляет — int32 CacheVersion;
390 Объявляет — EDataRegistryCacheVersionSource VersionSource;
392 Если (RuntimeCachePolicy.bUseCurveTableCacheVersion)
394   Записывает в CacheVersion значение UCurveTable::GetGlobalCachedCurveID()
395   Записывает в VersionSource значение EDataRegistryCacheVersionSource::CurveTable
397 Иначе
399   Записывает в CacheVersion значение Cache->CurrentCacheVersion
400   Записывает в VersionSource значение EDataRegistryCacheVersionSource::DataRegistry
403 Возвращает FDataRegistryCacheGetResult(EDataRegistryCacheGetStatus::FoundPersistent, VersionSource, CacheVersion)
```

<a id="sym-602198"></a>

## UDataRegistry::InvalidateCacheVersion

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 406 · function

```
void UDataRegistry::InvalidateCacheVersion()
```

AST · строки 406–420

```
410 Если (RuntimeCachePolicy.bUseCurveTableCacheVersion)
412   Вызывает UCurveTable::InvalidateAllCachedCurves()
414 Иначе
416   Операция — Cache->CurrentCacheVersion++
419 Вызывает OnCacheVersionInvalidated().Broadcast(this)
```

<a id="sym-602199"></a>

## UDataRegistry::OnCacheVersionInvalidated

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 422 · function

```
FDataRegistryCacheVersionCallback & UDataRegistry::OnCacheVersionInvalidated()
```

Границы Ctags · строки 422–425

```
424 Возвращает OnCacheVersionInvalidatedCallback
```

<a id="sym-602200"></a>

## UDataRegistry::ResolveDataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 427 · function

```
bool UDataRegistry::ResolveDataRegistryId(FDataRegistryLookup & OutLookup,const FDataRegistryId & ItemId,const uint8 ** PrecachedDataPtr) const
```

AST · строки 427–463

```
429 Вызывает OutLookup.Reset()
431 Цикл — for (int32 i = 0; i < RuntimeSources.Num(); i++)
433   Объявляет — const UDataRegistrySource* Source = RuntimeSources[i];
434   Если (!Source)
436     Переходит к следующей итерации — continue;
439   Объявляет — FName ResolvedName = MapIdToResolvedName(ItemId, Source);
440   Объявляет — EDataRegistryAvailability Availability = ResolvedName == NAME_None ? EDataRegistryAvailability::DoesNotExist : Source->GetItemAvailability(ResolvedName, PrecachedDataPtr);
443   Если (Availability != EDataRegistryAvailability::DoesNotExist)
445     Вызывает OutLookup.AddEntry(i, ResolvedName)
448   Если (Availability == EDataRegistryAvailability::PreCached)
451     Если (PrecachedDataPtr && OutLookup.GetNum() > 1)
453       Записывает в *PrecachedDataPtr значение nullptr
457     Возвращает true
462 Возвращает OutLookup.IsValid()
```

<a id="sym-602201"></a>

## UDataRegistry::GetPossibleRegistryIds

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 465 · function

```
void UDataRegistry::GetPossibleRegistryIds(TArray<FDataRegistryId> & OutRegistryIds,bool bSortForDisplay) const
```

AST · строки 465–510

```
467 Объявляет — TSet<FDataRegistryId> IdSet;
468 Объявляет — TArray<FName> NameArray;
470 Объявляет — FDataRegistryIdFormat TempIdFormat = GetIdFormat();
471 Если (TempIdFormat.BaseGameplayTag.IsValid())
474   Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
476   Объявляет — FGameplayTagContainer ChildTags = TagManager.RequestGameplayTagChildren(TempIdFormat.BaseGameplayTag);
478   Перебор — for (const FGameplayTag& ChildTag : ChildTags)
480     Вызывает OutRegistryIds.Emplace(RegistryType, ChildTag.GetTagName())
483 Иначе
485   Перебор — for (const UDataRegistrySource* Source : RuntimeSources)
487     Если (Source)
489       Вызывает NameArray.Reset()
490       Вызывает Source->GetResolvedNames(NameArray)
492       Перебор — for (const FName& ResolvedName : NameArray)
494         Вызывает AddAllIdsForResolvedName(IdSet, ResolvedName, Source)
499   Записывает в OutRegistryIds значение IdSet.Array()
501   Если (bSortForDisplay)
504     Вызывает OutRegistryIds.Sort([&](const FDataRegistryId& A, const FDataRegistryId& B) { return A.ItemName.LexicalLess(B.ItemName); })
```

<a id="sym-602202"></a>

## UDataRegistry::GetPossibleRegistryIds::__anoncb9d313b0202

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 505 · function

```
UDataRegistry::GetPossibleRegistryIds::__anoncb9d313b0202(const FDataRegistryId& A, const FDataRegistryId& B)
```

Лямбда AST · строки 505–507

```
504 Захват лямбды — [&]
506 Возвращает A.ItemName.LexicalLess(B.ItemName)
```

<a id="sym-602203"></a>

## UDataRegistry::PostEditChangeProperty

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 514 · function

```
void UDataRegistry::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 514–521

```
516 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
520 Вызывает EditorRefreshRegistry()
```

<a id="sym-602204"></a>

## UDataRegistry::PostRename

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 523 · function

```
void UDataRegistry::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 523–529

```
525 Вызывает Super::PostRename(OldOuter, OldName)
528 Вызывает EditorRefreshRegistry()
```

<a id="sym-602205"></a>

## UDataRegistry::EditorRefreshRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 531 · function

```
void UDataRegistry::EditorRefreshRegistry()
```

AST · строки 531–588

```
533 Объявляет — UDataRegistrySubsystem* Subsystem = GEngine->GetEngineSubsystem<UDataRegistrySubsystem>();
535 Если (RegistryType == FDataRegistryType::CustomContextType.GetName())
537   Вызывает UE_LOGF(LogDataRegistry, Error, "Invalid registry type name %ls, subsystem not registered!", *RegistryType.ToString())
538   Завершает вызов без значения
541 Если (Subsystem && Subsystem->AreRegistriesInitialized())
544   Вызывает Deinitialize()
547   Цикл — for (int32 i = 0; i < DataSources.Num(); i++)
550     Объявляет — UDataRegistrySource* Source = DataSources[i];
551     Если (Source)
553       Вызывает Source->EditorRefreshSource()
558   Объявляет — UDataRegistry* FoundRegistry = Subsystem->GetRegistryForType(RegistryType);
560   Если (FoundRegistry != this)
562     Вызывает Subsystem->RefreshRegistryMap()
563     Записывает в FoundRegistry значение Subsystem->GetRegistryForType(RegistryType)
566   Если (FoundRegistry == this)
569     Если (!IsInitialized())
571       Вызывает Initialize()
573     Иначе
575       Вызывает RefreshRuntimeSources()
576       Вызывает ResetRuntimeState()
579   Иначе
581     Вызывает Deinitialize()
584 Иначе
586   Вызывает UE_LOGF(LogDataRegistry, Error, "Cannot validate DataRegistry %ls, subsystem not registered!", *GetPathName())
```

<a id="sym-602206"></a>

## UDataRegistry::GetAllSourceItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 590 · function

```
void UDataRegistry::GetAllSourceItems(TArray<FDataRegistrySourceItemId> & OutSourceItems) const
```

AST · строки 590–623

```
592 Объявляет — TSet<FDataRegistryId> IdSet;
593 Объявляет — TArray<FName> NameArray;
594 Цикл — for (int32 i = 0; i < RuntimeSources.Num(); i++)
596   Объявляет — const UDataRegistrySource* Source = RuntimeSources[i];
597   Если (Source)
599     Вызывает NameArray.Reset()
600     Вызывает Source->GetResolvedNames(NameArray)
602     Перебор — for (const FName& ResolvedName : NameArray)
604       Вызывает IdSet.Reset()
605       Вызывает AddAllIdsForResolvedName(IdSet, ResolvedName, Source)
607       Перебор — for (FDataRegistryId& ItemId : IdSet)
609         Объявляет — FDataRegistrySourceItemId SourceId;
610         Записывает в SourceId.ItemId значение ItemId
611         Записывает в SourceId.SourceResolvedName значение ResolvedName
614         Вызывает SourceId.CacheLookup.AddEntry(i, ResolvedName)
615         Записывает в SourceId.CachedSource значение Source
617         Вызывает OutSourceItems.Add(SourceId)
```

<a id="sym-602207"></a>

## UDataRegistry::BatchAcquireSourceItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 625 · function

```
bool UDataRegistry::BatchAcquireSourceItems(TArray<FDataRegistrySourceItemId> & SourceItems,FDataRegistryBatchAcquireCallback DelegateToCall)
```

AST · строки 625–651

```
627 Объявляет — bool bAnySuccess = false;
629 Объявляет — FDataRegistryBatchRequest& NewRequest = Cache->CreateNewBatchRequest();
630 Записывает в NewRequest.Callback значение DelegateToCall
632 Перебор — for (const FDataRegistrySourceItemId& SourceItem : SourceItems)
634   Объявляет — bool bSuccess = AcquireItemInternal(SourceItem.ItemId, SourceItem.CacheLookup, FDataRegistryItemAcquiredCallback(), NewRequest.RequestId);
636   Если (bSuccess)
638     Записывает в bAnySuccess значение true
639     Вызывает NewRequest.RequestedItems.Emplace(SourceItem.ItemId, SourceItem.CacheLookup)
640     Вызывает NewRequest.RemainingAcquires.Add(SourceItem.CacheLookup)
644 Если (!bAnySuccess)
647   Вызывает Cache->RemoveBatchRequest(NewRequest.RequestId)
650 Возвращает bAnySuccess
```

<a id="sym-602208"></a>

## UDataRegistry::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 655 · function

```
bool UDataRegistry::AcquireItem(const FDataRegistryId & ItemId,FDataRegistryItemAcquiredCallback DelegateToCall)
```

AST · строки 655–665

```
657 Объявляет — const uint8* InMemoryData = nullptr;
658 Объявляет — FDataRegistryLookup TempLookup;
659 Если (ResolveDataRegistryId(TempLookup, ItemId, &InMemoryData) && TempLookup.IsValid())
661   Возвращает AcquireItemInternal(ItemId, TempLookup, DelegateToCall, FDataRegistryRequestId())
664 Возвращает false
```

<a id="sym-602209"></a>

## UDataRegistry::BatchAcquireItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 667 · function

```
bool UDataRegistry::BatchAcquireItems(const TArray<FDataRegistryId> & ItemIds,FDataRegistryBatchAcquireCallback DelegateToCall)
```

AST · строки 667–699

```
669 Объявляет — bool bAnySuccess = false;
671 Объявляет — const uint8* InMemoryData = nullptr;
672 Объявляет — FDataRegistryLookup TempLookup;
674 Объявляет — FDataRegistryBatchRequest& NewRequest = Cache->CreateNewBatchRequest();
675 Записывает в NewRequest.Callback значение DelegateToCall
677 Перебор — for (const FDataRegistryId& ItemId : ItemIds)
679   Если (ResolveDataRegistryId(TempLookup, ItemId, &InMemoryData) && TempLookup.IsValid())
681     Объявляет — bool bSuccess = AcquireItemInternal(ItemId, TempLookup, FDataRegistryItemAcquiredCallback(), NewRequest.RequestId);
683     Если (bSuccess)
685       Записывает в bAnySuccess значение true
686       Вызывает NewRequest.RequestedItems.Emplace(ItemId, TempLookup)
687       Вызывает NewRequest.RemainingAcquires.Add(TempLookup)
692 Если (!bAnySuccess)
695   Вызывает Cache->RemoveBatchRequest(NewRequest.RequestId)
698 Возвращает bAnySuccess
```

<a id="sym-602210"></a>

## UDataRegistry::AcquireItemInternal

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 701 · function

```
bool UDataRegistry::AcquireItemInternal(const FDataRegistryId & ItemId,const FDataRegistryLookup & Lookup,FDataRegistryItemAcquiredCallback DelegateToCall,const FDataRegistryRequestId & BatchRequestId)
```

AST · строки 701–729

```
704 Объявляет — FCachedDataRegistryItem& CacheEntry = Cache->GetOrCreateCacheEntry(Lookup);
706 Записывает в CacheEntry.LastAccessTime значение GetCurrentTime()
708 Объявляет — FCachedDataRegistryRequest& NewRequest = CacheEntry.ActiveRequests.Emplace_GetRef();
709 Записывает в NewRequest.RequestedId значение ItemId
710 Записывает в NewRequest.Callback значение DelegateToCall
711 Записывает в NewRequest.BatchId значение BatchRequestId
713 Если (CacheEntry.AcquireStatus == EDataRegistryAcquireStatus::NotStarted)
715   Вызывает HandleCacheEntryState(Lookup, CacheEntry)
717 Иначе
717   Если (CacheEntry.AcquireStatus == EDataRegistryAcquireStatus::AcquireFinished)
720     Вызывает FStreamableHandle::ExecuteDelegate(FStreamableDelegate::CreateUObject(this, &UDataRegistry::DelayedHandleSuccessCallbacks, Lookup))
722   Иначе
722     Если (CacheEntry.AcquireStatus == EDataRegistryAcquireStatus::AcquireError)
725       Возвращает false
728 Возвращает true
```

<a id="sym-602211"></a>

## UDataRegistry::GetCachedItemRawFromLookup

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 731 · function

```
FDataRegistryCacheGetResult UDataRegistry::GetCachedItemRawFromLookup(const uint8 * & OutItemMemory,const UScriptStruct * & OutItemStruct,const FDataRegistryId & ItemId,const FDataRegistryLookup & Lookup) const
```

AST · строки 731–760

```
733 Записывает в OutItemMemory значение nullptr
734 Записывает в OutItemStruct значение GetItemStruct()
736 Объявляет — const FCachedDataRegistryItem* FoundCache = Cache->GetCacheEntry(Lookup);
738 Если (FoundCache && FoundCache->ItemMemory)
740   Записывает в OutItemMemory значение FoundCache->ItemMemory
741   Возвращает GetCacheResultVersion()
746 Объявляет — FName ResolvedName;
747 Объявляет — UDataRegistrySource* SourceToCheck = LookupSource(ResolvedName, Lookup, 0);
749 Если (SourceToCheck)
751   Объявляет — EDataRegistryAvailability Availability = SourceToCheck->GetItemAvailability(ResolvedName, &OutItemMemory);
752   Если (Availability == EDataRegistryAvailability::PreCached)
754     Возвращает GetCacheResultVersion()
758 Записывает в OutItemMemory значение nullptr
759 Возвращает FDataRegistryCacheGetResult()
```

<a id="sym-602212"></a>

## UDataRegistry::GetCachedItemRaw

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 762 · function

```
FDataRegistryCacheGetResult UDataRegistry::GetCachedItemRaw(const uint8 * & OutItemMemory,const UScriptStruct * & OutItemStruct,const FDataRegistryId & ItemId) const
```

AST · строки 762–780

```
764 Записывает в OutItemMemory значение nullptr
765 Записывает в OutItemStruct значение GetItemStruct()
768 Объявляет — const FCachedDataRegistryItem* FoundCache = FindCachedData(ItemId, &OutItemMemory);
769 Если (FoundCache && !OutItemMemory)
771   Записывает в OutItemMemory значение FoundCache->ItemMemory
774 Если (OutItemMemory != nullptr)
776   Возвращает GetCacheResultVersion()
779 Возвращает FDataRegistryCacheGetResult()
```

<a id="sym-602213"></a>

## UDataRegistry::GetCachedCurveRaw

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 782 · function

```
FDataRegistryCacheGetResult UDataRegistry::GetCachedCurveRaw(const FRealCurve * & OutCurve,const FDataRegistryId & ItemId) const
```

AST · строки 782–798

```
784 Объявляет — static UScriptStruct* CurveScriptStruct = FRealCurve::StaticStruct();
786 Объявляет — const uint8* TempItemMemory = nullptr;
787 Объявляет — const UScriptStruct* TempItemStuct = nullptr;
788 Объявляет — FDataRegistryCacheGetResult CacheResult = GetCachedItemRaw(TempItemMemory, TempItemStuct, ItemId);
790 Если (CacheResult && TempItemMemory && TempItemStuct->IsChildOf(CurveScriptStruct))
792   Записывает в OutCurve значение (const FRealCurve*)TempItemMemory
793   Возвращает CacheResult
796 Записывает в OutCurve значение nullptr
797 Возвращает FDataRegistryCacheGetResult()
```

<a id="sym-602214"></a>

## UDataRegistry::LookupSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 800 · function

```
UDataRegistrySource * UDataRegistry::LookupSource(FName & OutResolvedName,const FDataRegistryLookup & Lookup,int32 LookupIndex) const
```

AST · строки 800–811

```
802 Объявляет — uint8 SourceIndex = 255;
803 Если (Lookup.GetEntry(SourceIndex, OutResolvedName, LookupIndex))
805   Если (RuntimeSources.IsValidIndex(SourceIndex))
807     Возвращает RuntimeSources[SourceIndex]
810 Возвращает nullptr
```

<a id="sym-602215"></a>

## UDataRegistry::GetItemNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 813 · function

```
void UDataRegistry::GetItemNames(TArray<FName> & ItemNames) const
```

AST · строки 813–830

```
815 Объявляет — TMap<FDataRegistryId, const uint8*> CachedItemMap;
816 Объявляет — const UScriptStruct* ItemTypeStruct = nullptr;
818 Объявляет — const FDataRegistryCacheGetResult Result = GetAllCachedItems(CachedItemMap, ItemTypeStruct);
819 Если (!Result.WasFound())
821   Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry Data found  Registry:%ls", __FUNCTION__, *GetPathName())
822   Завершает вызов без значения
825 Перебор — for (TPair<FDataRegistryId, const uint8*>& CachedItem : CachedItemMap)
827   Объявляет — const FDataRegistryId& RegistryId = CachedItem.Key;
828   Вызывает ItemNames.Add(RegistryId.ItemName)
```

<a id="sym-602216"></a>

## UDataRegistry::GetAllCachedItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 832 · function

```
FDataRegistryCacheGetResult UDataRegistry::GetAllCachedItems(TMap<FDataRegistryId,const uint8 * > & OutItemMap,const UScriptStruct * & OutItemStruct) const
```

AST · строки 832–914

```
834 Объявляет — TSet<FDataRegistryId> IdSet;
835 Объявляет — TArray<FName> NameArray;
837 Записывает в OutItemStruct значение GetItemStruct()
840 Объявляет — bool bFoundAny = false;
841 Перебор — for (const TPair<FDataRegistryLookup, TUniquePtr<FCachedDataRegistryItem>>& Pair : Cache->LookupCache)
843   Объявляет — FCachedDataRegistryItem* Item = Pair.Value.Get();
845   Если (Item && Item->ItemMemory && Item->AcquireStatus == EDataRegistryAcquireStatus::AcquireFinished)
847     Записывает в bFoundAny значение true
848     Объявляет — FName ResolvedName;
849     Объявляет — UDataRegistrySource* Source = LookupSource(ResolvedName, Pair.Key, Item->AcquireLookupIndex);
851     Если (Source)
854       Вызывает IdSet.Reset()
855       Вызывает AddAllIdsForResolvedName(IdSet, ResolvedName, Source)
857       Перебор — for (const FDataRegistryId& CachedId : IdSet)
860         Объявляет — const uint8*& FoundPtr = OutItemMap.FindOrAdd(CachedId);
862         Если (!FoundPtr)
864           Записывает в bFoundAny значение true
865           Записывает в FoundPtr значение Item->ItemMemory
874 Перебор — for (const UDataRegistrySource* Source : RuntimeSources)
876   Если (Source)
878     Вызывает NameArray.Reset()
879     Вызывает Source->GetResolvedNames(NameArray)
881     Перебор — for (const FName& ResolvedName : NameArray)
883       Объявляет — const uint8* OutItemMemory = nullptr;
884       Объявляет — EDataRegistryAvailability Availability = Source->GetItemAvailability(ResolvedName, &OutItemMemory);
885       Если (Availability == EDataRegistryAvailability::PreCached)
887         Вызывает IdSet.Reset()
888         Вызывает AddAllIdsForResolvedName(IdSet, ResolvedName, Source)
890         Перебор — for (const FDataRegistryId& CachedId : IdSet)
893           Объявляет — const uint8*& FoundPtr = OutItemMap.FindOrAdd(CachedId);
895           Если (!FoundPtr)
897             Записывает в bFoundAny значение true
898             Записывает в FoundPtr значение OutItemMemory
906 Если (bFoundAny)
908   Возвращает GetCacheResultVersion()
910 Иначе
912   Возвращает FDataRegistryCacheGetResult()
```

<a id="sym-602217"></a>

## UDataRegistry::GetChildRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 916 · function

```
void UDataRegistry::GetChildRuntimeSources(UDataRegistrySource * ParentSource,TArray<UDataRegistrySource * > & ChildSources) const
```

AST · строки 916–927

```
918 Вызывает ChildSources.Reset()
919 Цикл — for (int32 i = 0; i < RuntimeSources.Num(); i++)
921   Объявляет — UDataRegistrySource* Source = RuntimeSources[i];
922   Если (Source && Source->GetOriginalSource() == ParentSource)
924     Вызывает ChildSources.Add(Source)
```

<a id="sym-602218"></a>

## UDataRegistry::GetSourceIndex

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 929 · function

```
int32 UDataRegistry::GetSourceIndex(const UDataRegistrySource * Source,bool bUseRuntimeSources) const
```

AST · строки 929–941

```
931 Объявляет — int32 FoundIndex = INDEX_NONE;
932 Если (bUseRuntimeSources)
934   Вызывает RuntimeSources.Find(const_cast<UDataRegistrySource *>(Source), FoundIndex)
936 Иначе
938   Вызывает DataSources.Find(const_cast<UDataRegistrySource*>(Source), FoundIndex)
940 Возвращает FoundIndex
```

<a id="sym-602219"></a>

## UDataRegistry::RefreshRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 943 · function

```
void UDataRegistry::RefreshRuntimeSources()
```

AST · строки 943–986

```
945 Объявляет — TArray<UDataRegistrySource*> OldRuntimeSources = RuntimeSources;
946 Вызывает RuntimeSources.Reset()
949 Цикл — for (int32 i = 0; i < DataSources.Num(); i++)
951   Объявляет — UDataRegistrySource* Source = DataSources[i];
952   Если (Source)
954     Если (IsInitialized() && !Source->IsInitialized())
956       Вызывает Source->Initialize()
959     Вызывает Source->RefreshRuntimeSources()
960     Вызывает Source->AddRuntimeSources(MutableView(RuntimeSources))
965 Цикл — for (int32 i = 0; i < OldRuntimeSources.Num(); i++)
967   Объявляет — UDataRegistrySource* OldSource = OldRuntimeSources[i];
968   Если (IsValid(OldSource) && OldSource->GetOuter() == this && OldSource->IsInitialized() && !RuntimeSources.Contains(OldSource))
970     Вызывает OldSource->Deinitialize()
972     Если (OldSource->IsTransientSource())
975       Вызывает UE_LOGF(LogDataRegistry, Warning, "RefreshRuntimeSources found orphaned transient source %ls for registry %ls!", *OldSource->GetPathName(), *RegistryType.ToString())
982 Вызывает Cache->ClearCache(false)
984 Вызывает InvalidateCacheVersion()
985 Записывает в bNeedsRuntimeRefresh значение false
```

<a id="sym-602220"></a>

## UDataRegistry::GetCurrentTime

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 988 · function

```
float UDataRegistry::GetCurrentTime()
```

AST · строки 988–992

```
991 Возвращает (float)(FApp::GetCurrentTime() - GStartTime)
```

<a id="sym-602221"></a>

## UDataRegistry::TimerUpdate

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 995 · function

```
UE_NO_PROFILE_ATTRIBUTE void UDataRegistry::TimerUpdate()
```

AST · строки 995–1013

```
997 Если (!bIsInitialized)
999   Завершает вызов без значения
1002 Вызывает ApplyCachePolicy()
1003 Объявляет — float CurrentTime = GetCurrentTime();
1005 Цикл — for (int32 i = 0; i < RuntimeSources.Num(); i++)
1007   Объявляет — UDataRegistrySource* Source = RuntimeSources[i];
1008   Если (Source)
1010     Вызывает Source->TimerUpdate(CurrentTime, TimerUpdateFrequency)
```

<a id="sym-602222"></a>

## UDataRegistry::MapIdToResolvedName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1015 · function

```
FName UDataRegistry::MapIdToResolvedName(const FDataRegistryId & ItemId,const UDataRegistrySource * RegistrySource) const
```

AST · строки 1015–1026

```
1018 Объявляет — FName ResolvedName;
1019 Объявляет — FDataRegistryResolver* FoundResolver = FDataRegistryResolverScope::ResolveNameFromId(ResolvedName, ItemId, this, RegistrySource);
1020 Если (FoundResolver)
1022   Возвращает ResolvedName
1025 Возвращает ItemId.ItemName
```

<a id="sym-602223"></a>

## UDataRegistry::AddAllIdsForResolvedName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1028 · function

```
void UDataRegistry::AddAllIdsForResolvedName(TSet<FDataRegistryId> & PossibleIds,const FName & ResolvedName,const UDataRegistrySource * RegistrySource) const
```

AST · строки 1028–1031

```
1030 Вызывает PossibleIds.Add(FDataRegistryId(RegistryType, ResolvedName))
```

<a id="sym-602224"></a>

## UDataRegistry::FindCachedData

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1033 · function

```
const FCachedDataRegistryItem * UDataRegistry::FindCachedData(const FDataRegistryId & ItemId,const uint8 ** PrecachedDataPtr) const
```

AST · строки 1033–1041

```
1035 Объявляет — FDataRegistryLookup TempLookup;
1036 Если (ResolveDataRegistryId(TempLookup, ItemId, PrecachedDataPtr))
1038   Возвращает Cache->GetCacheEntry(TempLookup)
1040 Возвращает nullptr
```

<a id="sym-602225"></a>

## UDataRegistry::HandleCacheEntryState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1043 · function

```
void UDataRegistry::HandleCacheEntryState(const FDataRegistryLookup & Lookup,FCachedDataRegistryItem & CachedEntry)
```

AST · строки 1043–1088

```
1045 Если (CachedEntry.AcquireStatus == EDataRegistryAcquireStatus::NotStarted)
1047   Записывает в CachedEntry.AcquireLookupIndex значение 0
1048   Записывает в CachedEntry.AcquireStatus значение EDataRegistryAcquireStatus::WaitingForInitialAcquire
1051 Если (CachedEntry.AcquireStatus == EDataRegistryAcquireStatus::WaitingForInitialAcquire)
1053   Объявляет — FName ResolvedName;
1054   Объявляет — UDataRegistrySource* SourceToCheck = LookupSource(ResolvedName, Lookup, CachedEntry.AcquireLookupIndex);
1056   Если (SourceToCheck)
1058     Объявляет — FDataRegistrySourceAcquireRequest AcquireRequest;
1059     Записывает в AcquireRequest.Lookup значение Lookup
1060     Записывает в AcquireRequest.LookupIndex значение CachedEntry.AcquireLookupIndex
1062     Вызывает SourceToCheck->AcquireItem(MoveTemp(AcquireRequest))
1064   Иначе
1067     Записывает в CachedEntry.AcquireStatus значение EDataRegistryAcquireStatus::AcquireError
1071 Если (CachedEntry.AcquireStatus == EDataRegistryAcquireStatus::InitialAcquireFinished)
1074   Записывает в CachedEntry.AcquireStatus значение EDataRegistryAcquireStatus::AcquireFinished
1077 Если (CachedEntry.AcquireStatus == EDataRegistryAcquireStatus::AcquireFinished)
1080   Вызывает HandleAcquireCallbacks(Lookup, CachedEntry)
1083 Если (CachedEntry.AcquireStatus == EDataRegistryAcquireStatus::AcquireError)
1086   Вызывает HandleAcquireCallbacks(Lookup, CachedEntry)
```

<a id="sym-602226"></a>

## UDataRegistry::HandleAcquireCallbacks

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1091 · function

```
void UDataRegistry::HandleAcquireCallbacks(const FDataRegistryLookup & Lookup,FCachedDataRegistryItem & CachedEntry)
```

AST · строки 1091–1114

```
1094 Объявляет — FDataRegistryAcquireResult ResultStruct(FDataRegistryId(), Lookup, CachedEntry.AcquireStatus, GetItemStruct(), CachedEntry.ItemMemory);
1096 Объявляет — int32 NumCallbacks = CachedEntry.ActiveRequests.Num();
1097 Цикл — for (int32 i = 0; i < NumCallbacks; i++)
1099   Объявляет — FCachedDataRegistryRequest& Request = CachedEntry.ActiveRequests[i];
1100   Записывает в ResultStruct.ItemId значение Request.RequestedId
1102   Если (Request.BatchId.IsValid())
1104     Вызывает UpdateBatchRequest(Request.BatchId, ResultStruct)
1107   Вызывает Request.Callback.ExecuteIfBound(ResultStruct)
1113 Вызывает CachedEntry.ActiveRequests.RemoveAt(0, NumCallbacks)
```

<a id="sym-602227"></a>

## UDataRegistry::UpdateBatchRequest

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1116 · function

```
void UDataRegistry::UpdateBatchRequest(const FDataRegistryRequestId & RequestId,const FDataRegistryAcquireResult & Result)
```

AST · строки 1116–1134

```
1118 Объявляет — FDataRegistryBatchRequest* FoundRequest = Cache->GetBatchRequest(RequestId);
1120 Если (FoundRequest)
1122   Вызывает FDataRegistryAcquireResult::UpdateAcquireStatus(FoundRequest->BatchStatus, Result.Status)
1124   Вызывает FoundRequest->RemainingAcquires.Remove(Result.ResolvedLookup)
1126   Если (FoundRequest->RemainingAcquires.Num() == 0)
1128     Вызывает FoundRequest->Callback.ExecuteIfBound(FoundRequest->BatchStatus)
1130     Вызывает Cache->RemoveBatchRequest(RequestId)
```

<a id="sym-602228"></a>

## UDataRegistry::DelayedHandleSuccessCallbacks

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1136 · function

```
void UDataRegistry::DelayedHandleSuccessCallbacks(FDataRegistryLookup Lookup)
```

AST · строки 1136–1144

```
1138 Объявляет — FCachedDataRegistryItem* FoundCache = Cache->GetCacheEntry(Lookup);
1140 Если (FoundCache && FoundCache->AcquireStatus == EDataRegistryAcquireStatus::AcquireFinished)
1142   Вызывает HandleAcquireCallbacks(Lookup, *FoundCache)
```

<a id="sym-602229"></a>

## UDataRegistry::AddReferencedObjects

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1146 · function

```
void UDataRegistry::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1146–1166

```
1148 Объявляет — UDataRegistry* This = CastChecked<UDataRegistry>(InThis);
1149 Объявляет — const UScriptStruct* ItemStruct = This->GetItemStruct();
1152 Если (ItemStruct != nullptr && ItemStruct->RefLink != nullptr && This->Cache->LookupCache.Num() > 0)
1154   Перебор — for (TPair<FDataRegistryLookup, TUniquePtr<FCachedDataRegistryItem>>& Pair : This->Cache->LookupCache)
1156     Объявляет — FCachedDataRegistryItem* Item = Pair.Value.Get();
1158     Если (Item && Item->ItemMemory)
1160       Вызывает Collector.AddPropertyReferencesWithStructARO(ItemStruct, Item->ItemMemory, This)
1165 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-602230"></a>

## UDataRegistry::HandleAcquireResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1168 · function

```
void UDataRegistry::HandleAcquireResult(const FDataRegistrySourceAcquireRequest & Request,EDataRegistryAcquireStatus Status,uint8 * ItemMemory,UDataRegistrySource * Source)
```

AST · строки 1168–1215

```
1171 Объявляет — FCachedDataRegistryItem* FoundCache = Cache->GetCacheEntry(Request.Lookup);
1173 Если (FoundCache)
1175   Если (FoundCache->AcquireStatus == EDataRegistryAcquireStatus::WaitingForInitialAcquire)
1177     Объявляет — FName ResolvedName;
1178     Объявляет — UDataRegistrySource* CurrentSource = LookupSource(ResolvedName, Request.Lookup, FoundCache->AcquireLookupIndex);
1179     Если (CurrentSource == Source)
1181       Если (Status == EDataRegistryAcquireStatus::InitialAcquireFinished)
1184         Записывает в FoundCache->ItemMemory значение ItemMemory
1185         Записывает в FoundCache->ItemSource значение Source
1186         Записывает в FoundCache->AcquireStatus значение EDataRegistryAcquireStatus::InitialAcquireFinished
1189         Вызывает InvalidateCacheVersion()
1191       Иначе
1194         Операция — FoundCache->AcquireLookupIndex++
1198       Вызывает HandleCacheEntryState(Request.Lookup, *FoundCache)
1200     Иначе
1202       Вызывает UE_LOGF(LogDataRegistry, Error, "HandleAcquireResult called for %ls for wrong source %ls!", *Request.Lookup.ToString(), *GetNameSafe(Source))
1205   Иначе
1207     Вызывает UE_LOGF(LogDataRegistry, Error, "HandleAcquireResult called for %ls in invalid state %d!", *Request.Lookup.ToString(), int(FoundCache->AcquireStatus))
1210 Иначе
1212   Вызывает UE_LOGF(LogDataRegistry, Error, "HandleAcquireResult called for %ls with invalid cache!", *Request.Lookup.ToString())
```

<a id="sym-602231"></a>

## UDataRegistry::GetTimerManager

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistry.cpp, строка 1217 · function

```
class:FTimerManager * UDataRegistry::GetTimerManager()
```

AST · строки 1217–1221

```
1219 Вызывает check(UAssetManager::IsInitialized())
1220 Возвращает UAssetManager::Get().GetTimerManager()
```

<a id="sym-602232"></a>

## FDataRegistryType::ExportTextItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 12 · function

```
bool FDataRegistryType::ExportTextItem(FString & ValueStr,FDataRegistryType const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 12–24

```
14 Если (!(PortFlags & PPF_Delimited))
16   Обновляет ValueStr операцией += с ToString()
18 Иначе
20   Обновляет ValueStr операцией += с FString::Printf(TEXT("\"%s\""), *ToString().ReplaceCharWithEscapedChar())
23 Возвращает true
```

<a id="sym-602233"></a>

## FDataRegistryType::ImportTextItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 26 · function

```
bool FDataRegistryType::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 26–41

```
29 Объявляет — FString ImportedString = TEXT("");
30 Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, ImportedString, 1);
32 Если (!NewBuffer)
34   Возвращает false
37 Записывает в *this значение FDataRegistryType(*ImportedString)
38 Записывает в Buffer значение NewBuffer
40 Возвращает true
```

<a id="sym-602234"></a>

## FDataRegistryType::SerializeFromMismatchedTag

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 43 · function

```
bool FDataRegistryType::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 43–61

```
45 Если (Tag.Type == NAME_NameProperty)
47   Объявляет — FName InName;
48   Операция — Slot << InName
49   Записывает в *this значение FDataRegistryType(InName)
50   Возвращает true
52 Иначе
52   Если (Tag.Type == NAME_StrProperty)
54     Объявляет — FString InString;
55     Операция — Slot << InString
56     Записывает в *this значение FDataRegistryType(*InString)
57     Возвращает true
60 Возвращает false
```

<a id="sym-602235"></a>

## FDataRegistryId::ExportTextItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 63 · function

```
bool FDataRegistryId::ExportTextItem(FString & ValueStr,FDataRegistryId const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 63–75

```
65 Если (!(PortFlags & PPF_Delimited))
67   Обновляет ValueStr операцией += с ToString()
69 Иначе
71   Обновляет ValueStr операцией += с FString::Printf(TEXT("\"%s\""), *ToString().ReplaceCharWithEscapedChar())
74 Возвращает true
```

<a id="sym-602236"></a>

## FDataRegistryId::ImportTextItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 77 · function

```
bool FDataRegistryId::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 77–92

```
80 Объявляет — FString ImportedString = TEXT("");
81 Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, ImportedString, 1);
83 Если (!NewBuffer)
85   Возвращает false
88 Записывает в *this значение FDataRegistryId(ImportedString)
89 Записывает в Buffer значение NewBuffer
91 Возвращает true
```

<a id="sym-602237"></a>

## FDataRegistryId::SerializeFromMismatchedTag

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 94 · function

```
bool FDataRegistryId::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 94–112

```
96 Если (Tag.Type == NAME_NameProperty)
98   Объявляет — FName InName;
99   Операция — Slot << InName
100   Записывает в *this значение FDataRegistryId(InName.ToString())
101   Возвращает true
103 Иначе
103   Если (Tag.Type == NAME_StrProperty)
105     Объявляет — FString InString;
106     Операция — Slot << InString
107     Записывает в *this значение FDataRegistryId(InString)
108     Возвращает true
111 Возвращает false
```

<a id="sym-602238"></a>

## FDataRegistryId::PostSerialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 114 · function

```
void FDataRegistryId::PostSerialize(const FArchive & Ar)
```

AST · строки 114–120

```
116 Если (Ar.IsSaving() && IsValid())
118   Вызывает Ar.MarkSearchableName(FDataRegistryId::StaticStruct(), FName(*ToString()))
```

<a id="sym-602239"></a>

## FDataRegistryId::ToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 122 · function

```
FString FDataRegistryId::ToString() const
```

AST · строки 122–132

```
124 Если (IsValid())
126   Возвращает FString::Printf(TEXT("%s:%s"), *RegistryType.ToString(), *ItemName.ToString())
128 Иначе
130   Возвращает FString()
```

<a id="sym-602240"></a>

## FDataRegistryId::ToText

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryId.cpp, строка 134 · function

```
FText FDataRegistryId::ToText() const
```

AST · строки 134–142

```
136 Если (IsValid())
138   Возвращает FText::AsCultureInvariant(ToString())
141 Возвращает LOCTEXT("NoneValue", "None")
```

<a id="sym-602241"></a>

## UDataRegistrySource::GetRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 11 · function

```
const UDataRegistry * UDataRegistrySource::GetRegistry() const
```

AST · строки 11–14

```
13 Возвращает CastChecked<UDataRegistry>(GetOuter())
```

<a id="sym-602242"></a>

## UDataRegistrySource::GetRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 16 · function

```
UDataRegistry * UDataRegistrySource::GetRegistry()
```

AST · строки 16–19

```
18 Возвращает CastChecked<UDataRegistry>(GetOuter())
```

<a id="sym-602243"></a>

## UDataRegistrySource::GetItemStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 21 · function

```
const UScriptStruct * UDataRegistrySource::GetItemStruct() const
```

AST · строки 21–24

```
23 Возвращает GetRegistry()->GetItemStruct()
```

<a id="sym-602244"></a>

## UDataRegistrySource::GetSourceAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 26 · function

```
EDataRegistryAvailability UDataRegistrySource::GetSourceAvailability() const
```

AST · строки 26–29

```
28 Возвращает EDataRegistryAvailability::DoesNotExist
```

<a id="sym-602245"></a>

## UDataRegistrySource::GetItemAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 31 · function

```
EDataRegistryAvailability UDataRegistrySource::GetItemAvailability(const FName & ResolvedName,const uint8 ** PrecachedDataPtr) const
```

AST · строки 31–34

```
33 Возвращает EDataRegistryAvailability::DoesNotExist
```

<a id="sym-602246"></a>

## UDataRegistrySource::GetResolvedNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 36 · function

```
void UDataRegistrySource::GetResolvedNames(TArray<FName> & Names) const
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-602247"></a>

## UDataRegistrySource::IsInitialized

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 41 · function

```
bool UDataRegistrySource::IsInitialized() const
```

AST · строки 41–44

```
43 Возвращает bIsInitialized
```

<a id="sym-602248"></a>

## UDataRegistrySource::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 46 · function

```
bool UDataRegistrySource::Initialize()
```

AST · строки 46–55

```
48 Если (IsInitialized())
50   Возвращает false
53 Записывает в bIsInitialized значение true
54 Возвращает true
```

<a id="sym-602249"></a>

## UDataRegistrySource::Deinitialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 57 · function

```
void UDataRegistrySource::Deinitialize()
```

AST · строки 57–63

```
59 Если (IsInitialized() && GetRegistry())
61   Записывает в bIsInitialized значение false
```

<a id="sym-602250"></a>

## UDataRegistrySource::RefreshRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 65 · function

```
void UDataRegistrySource::RefreshRuntimeSources()
```

AST · строки 65–68

```
66 Пустое тело функции.
```

<a id="sym-602251"></a>

## UDataRegistrySource::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 70 · function

```
void UDataRegistrySource::ResetRuntimeState()
```

AST · строки 70–73

```
71 Пустое тело функции.
```

<a id="sym-602252"></a>

## UDataRegistrySource::TimerUpdate

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 75 · function

```
void UDataRegistrySource::TimerUpdate(float CurrentTime,float TimerUpdateFrequency)
```

AST · строки 75–78

```
76 Пустое тело функции.
```

<a id="sym-602253"></a>

## UDataRegistrySource::HandleAcquireResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 80 · function

```
void UDataRegistrySource::HandleAcquireResult(const FDataRegistrySourceAcquireRequest & Request,EDataRegistryAcquireStatus Status,uint8 * ItemMemory)
```

AST · строки 80–83

```
82 Вызывает GetRegistry()->HandleAcquireResult(Request, Status, ItemMemory, this)
```

<a id="sym-602254"></a>

## UDataRegistrySource::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 85 · function

```
bool UDataRegistrySource::AcquireItem(FDataRegistrySourceAcquireRequest && Request)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-602255"></a>

## UDataRegistrySource::GetDebugString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 91 · function

```
FString UDataRegistrySource::GetDebugString() const
```

Возвращает результат TEXT с аргументами "InvalidSource". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает TEXT("InvalidSource")
```

<a id="sym-602256"></a>

## UDataRegistrySource::GetSourceAssetPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 96 · function

```
FSoftObjectPath UDataRegistrySource::GetSourceAssetPath() const
```

Возвращает результат FSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FSoftObjectPath()
```

<a id="sym-602257"></a>

## UDataRegistrySource::IsTransientSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 101 · function

```
bool UDataRegistrySource::IsTransientSource() const
```

Возвращает результат HasAnyFlags с аргументами RF_Transient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает HasAnyFlags(RF_Transient)
```

<a id="sym-602258"></a>

## UDataRegistrySource::ResetTransientSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 106 · function

```
bool UDataRegistrySource::ResetTransientSource()
```

AST · строки 106–117

```
108 Если (ensure(IsTransientSource() && !IsInitialized()))
111   Записывает в ParentSource значение nullptr
112   Вызывает RemoveFromRoot()
113   Возвращает true
116 Возвращает false
```

<a id="sym-602259"></a>

## UDataRegistrySource::GetOriginalSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 119 · function

```
UDataRegistrySource * UDataRegistrySource::GetOriginalSource()
```

AST · строки 119–122

```
121 Возвращает ParentSource ? ToRawPtr(ParentSource) : this
```

<a id="sym-602260"></a>

## UDataRegistrySource::IsSpecificAssetRegistered

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 124 · function

```
bool UDataRegistrySource::IsSpecificAssetRegistered(const FSoftObjectPath & AssetPath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–127

```
126 Возвращает false
```

<a id="sym-602261"></a>

## UDataRegistrySource::RegisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 129 · function

```
EDataRegistryRegisterAssetResult UDataRegistrySource::RegisterSpecificAsset(const FAssetData & AssetData,int32 AssetPriority)
```

AST · строки 129–132

```
131 Возвращает EDataRegistryRegisterAssetResult::NotRegistered
```

<a id="sym-602262"></a>

## UDataRegistrySource::UnregisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 134 · function

```
bool UDataRegistrySource::UnregisterSpecificAsset(const FSoftObjectPath & AssetPath)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–137

```
136 Возвращает false
```

<a id="sym-602263"></a>

## UDataRegistrySource::UnregisterAssetsWithPriority

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 139 · function

```
int32 UDataRegistrySource::UnregisterAssetsWithPriority(int32 AssetPriority)
```

AST · строки 139–142

```
141 Возвращает 0
```

<a id="sym-602264"></a>

## UDataRegistrySource::AddRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 144 · function

```
void UDataRegistrySource::AddRuntimeSources(TArray<UDataRegistrySource * > & OutRuntimeSources)
```

AST · строки 144–150

```
146 Если (IsInitialized())
148   Вызывает OutRuntimeSources.Add(this)
```

<a id="sym-602265"></a>

## UDataRegistrySource::CreateTransientSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 152 · function

```
UDataRegistrySource * UDataRegistrySource::CreateTransientSource(TSubclassOf<UDataRegistrySource> SourceClass)
```

AST · строки 152–169

```
154 Если (!SourceClass || SourceClass->HasAnyClassFlags(CLASS_Abstract))
156   Вызывает ensureMsgf(0, TEXT("GetChildSourceClass must return non-abstract class!"))
157   Возвращает nullptr
160 Объявляет — UDataRegistrySource* ChildSource = NewObject<UDataRegistrySource>(GetRegistry(), *SourceClass, NAME_None, RF_Transient);
161 Записывает в ChildSource->ParentSource значение this
163 Если (GUObjectArray.IsDisregardForGC(this))
165   Вызывает ChildSource->AddToRoot()
168 Возвращает ChildSource
```

<a id="sym-602266"></a>

## UDataRegistrySource::PostEditChangeProperty

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 174 · function

```
void UDataRegistrySource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 174–179

```
176 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
178 Вызывает EditorRefreshSource()
```

<a id="sym-602267"></a>

## UDataRegistrySource::EditorRefreshSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 181 · function

```
void UDataRegistrySource::EditorRefreshSource()
```

AST · строки 181–184

```
182 Пустое тело функции.
```

<a id="sym-602268"></a>

## UMetaDataRegistrySource::GetChildSourceClass

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 190 · function

```
TSubclassOf<UDataRegistrySource> UMetaDataRegistrySource::GetChildSourceClass() const
```

Возвращает результат UDataRegistrySource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает UDataRegistrySource::StaticClass()
```

<a id="sym-602269"></a>

## UMetaDataRegistrySource::SetDataForChild

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 195 · function

```
bool UMetaDataRegistrySource::SetDataForChild(FName SourceName,UDataRegistrySource * ChildSource)
```

AST · строки 195–199

```
197 Вызывает ensureMsgf(0, TEXT("Must Be Implemented in Subclass"))
198 Возвращает false
```

<a id="sym-602270"></a>

## UMetaDataRegistrySource::DetermineRuntimeNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 201 · function

```
void UMetaDataRegistrySource::DetermineRuntimeNames(TArray<FName> & OutRuntimeNames)
```

AST · строки 201–253

```
204 Вызывает OutRuntimeNames.Reset()
206 Объявляет — UDataRegistrySubsystem* Subsystem = UDataRegistrySubsystem::Get();
207 Объявляет — TArray<FAssetData> AssetDataList;
208 Объявляет — const UScriptStruct* ItemStruct = GetItemStruct();
210 Если (!ItemStruct || !Subsystem)
212   Завершает вызов без значения
215 Если (EnumHasAnyFlags(AssetUsage, EMetaDataRegistrySourceAssetUsage::SearchAssets))
217   Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
218   Объявляет — FAssetManagerSearchRules TempRules = SearchRules;
219   Объявляет — bool bExpandedVirtual = false;
220   Если (!TempRules.bSkipVirtualPathExpansion)
222     Записывает в bExpandedVirtual значение AssetManager.ExpandVirtualPaths(TempRules.AssetScanPaths)
223     Записывает в TempRules.bSkipVirtualPathExpansion значение true
226   Вызывает AssetManager.SearchAssetRegistryPaths(AssetDataList, TempRules)
228   Если (bExpandedVirtual)
231     Если (!NewAssetSearchRootHandle.IsValid())
233       Записывает в NewAssetSearchRootHandle значение AssetManager.Register_OnAddedAssetSearchRoot(FOnAddedAssetSearchRoot::FDelegate::CreateUObject(this, &UMetaDataRegistrySource::OnNewAssetSearchRoot))
238 Если (EnumHasAnyFlags(AssetUsage, EMetaDataRegistrySourceAssetUsage::RegisterAssets))
240   Перебор — for (const FRegisteredAsset& RegisteredPair : SpecificRegisteredAssets)
242     Вызывает AssetDataList.Add(RegisteredPair.Key)
246 Перебор — for (const FAssetData& AssetData : AssetDataList)
248   Если (DoesAssetPassFilter(AssetData, false))
250     Вызывает OutRuntimeNames.Add(FName(*AssetData.GetObjectPathString()))
```

<a id="sym-602271"></a>

## UMetaDataRegistrySource::DoesAssetPassFilter

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 255 · function

```
bool UMetaDataRegistrySource::DoesAssetPassFilter(const FAssetData & AssetData,bool bNewRegisteredAsset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 255–258

```
257 Возвращает false
```

<a id="sym-602272"></a>

## UMetaDataRegistrySource::RefreshRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 260 · function

```
void UMetaDataRegistrySource::RefreshRuntimeSources()
```

AST · строки 260–302

```
262 Если (!IsInitialized())
265   Вызывает RuntimeNames.Reset()
267 Иначе
269   Вызывает DetermineRuntimeNames(RuntimeNames)
271   Перебор — for (FName SourceName : RuntimeNames)
273     Объявляет — TObjectPtr<UDataRegistrySource>* FoundSource = RuntimeChildren.Find(SourceName);
274     Если (FoundSource && *FoundSource)
276       Вызывает SetDataForChild(SourceName, *FoundSource)
277       Вызывает ensureMsgf((*FoundSource)->IsInitialized(), TEXT("Runtime source %s was not initialized after refresh!"), *FoundSource->GetPathName())
279     Иначе
281       Объявляет — UDataRegistrySource* NewSource = CreateTransientSource(GetChildSourceClass());
282       Вызывает SetDataForChild(SourceName, NewSource)
283       Вызывает RuntimeChildren.Add(SourceName, NewSource)
284       Вызывает NewSource->Initialize()
290 Цикл — for (auto MapIt = RuntimeChildren.CreateIterator(); MapIt; ++MapIt)
292   Если (!RuntimeNames.Contains(MapIt.Key()))
294     Если (MapIt.Value())
296       Вызывает MapIt.Value()->Deinitialize()
297       Вызывает MapIt.Value()->ResetTransientSource()
299     Вызывает MapIt.RemoveCurrent()
```

<a id="sym-602273"></a>

## UMetaDataRegistrySource::AddRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 304 · function

```
void UMetaDataRegistrySource::AddRuntimeSources(TArray<UDataRegistrySource * > & OutRuntimeSources)
```

AST · строки 304–317

```
306 Если (IsInitialized())
308   Перебор — for (FName SourceName : RuntimeNames)
310     Объявляет — TObjectPtr<UDataRegistrySource>* FoundSource = RuntimeChildren.Find(SourceName);
311     Если (FoundSource && *FoundSource)
313       Вызывает OutRuntimeSources.Add(*FoundSource)
```

<a id="sym-602274"></a>

## UMetaDataRegistrySource::IsSpecificAssetRegistered

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 319 · function

```
bool UMetaDataRegistrySource::IsSpecificAssetRegistered(const FSoftObjectPath & AssetPath) const
```

AST · строки 319–331

```
322 Перебор — for (const FRegisteredAsset& Existing : SpecificRegisteredAssets)
324   Если (AssetPath == Existing.Key.ToSoftObjectPath())
326     Возвращает true
330 Возвращает false
```

<a id="sym-602275"></a>

## UMetaDataRegistrySource::RegisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 333 · function

```
EDataRegistryRegisterAssetResult UMetaDataRegistrySource::RegisterSpecificAsset(const FAssetData & AssetData,int32 AssetPriority)
```

AST · строки 333–368

```
335 Объявляет — bool bMadeChange = false;
338 Перебор — for (FRegisteredAsset& Existing : SpecificRegisteredAssets)
340   Если (AssetData == Existing.Key)
342     Если (Existing.Value == AssetPriority)
345       Возвращает EDataRegistryRegisterAssetResult::AssetAlreadyRegistered
347     Записывает в bMadeChange значение true
348     Записывает в Existing.Value значение AssetPriority
349     Выходит из ближайшего цикла или switch — break;
353 Если (!bMadeChange && EnumHasAnyFlags(AssetUsage, EMetaDataRegistrySourceAssetUsage::RegisterAssets))
355   Если (DoesAssetPassFilter(AssetData, true))
357     Записывает в bMadeChange значение true
358     Вызывает SpecificRegisteredAssets.Emplace(AssetData, AssetPriority)
362 Если (bMadeChange)
364   Вызывает SortRegisteredAssets()
367 Возвращает bMadeChange ? EDataRegistryRegisterAssetResult::RegisteredSuccesfully : EDataRegistryRegisterAssetResult::NotRegistered
```

<a id="sym-602276"></a>

## UMetaDataRegistrySource::UnregisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 370 · function

```
bool UMetaDataRegistrySource::UnregisterSpecificAsset(const FSoftObjectPath & AssetPath)
```

AST · строки 370–383

```
372 Цикл — for (int32 i = 0; i < SpecificRegisteredAssets.Num(); i++)
374   Если (AssetPath == SpecificRegisteredAssets[i].Key.ToSoftObjectPath())
377     Вызывает SpecificRegisteredAssets.RemoveAt(i)
378     Возвращает true
382 Возвращает false
```

<a id="sym-602277"></a>

## UMetaDataRegistrySource::UnregisterAssetsWithPriority

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 385 · function

```
int32 UMetaDataRegistrySource::UnregisterAssetsWithPriority(int32 AssetPriority)
```

AST · строки 385–400

```
387 Объявляет — int32 NumberUnregistered = 0;
388 Цикл — for (int32 i = 0; i < SpecificRegisteredAssets.Num(); i++)
390   Если (AssetPriority == SpecificRegisteredAssets[i].Value)
393     Вызывает SpecificRegisteredAssets.RemoveAt(i)
394     Операция — i--
395     Операция — NumberUnregistered++
399 Возвращает NumberUnregistered
```

<a id="sym-602278"></a>

## UMetaDataRegistrySource::OnNewAssetSearchRoot

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 402 · function

```
void UMetaDataRegistrySource::OnNewAssetSearchRoot(const FString & SearchRoot)
```

AST · строки 402–410

```
405 Если (IsInitialized())
407   Вызывает GetRegistry()->MarkRuntimeDirty()
408   Вызывает GetRegistry()->RuntimeRefreshIfNeeded()
```

<a id="sym-602279"></a>

## UMetaDataRegistrySource::SortRegisteredAssets

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 412 · function

```
void UMetaDataRegistrySource::SortRegisteredAssets()
```

AST · строки 412–419

```
415 Вызывает SpecificRegisteredAssets.StableSort([](const FRegisteredAsset& A, const FRegisteredAsset& B) { return A.Value > B.Value; })
```

<a id="sym-602280"></a>

## UMetaDataRegistrySource::SortRegisteredAssets::__anon217127cc0102

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource.cpp, строка 416 · function

```
UMetaDataRegistrySource::SortRegisteredAssets::__anon217127cc0102(const FRegisteredAsset& A, const FRegisteredAsset& B)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — []
417 Возвращает A.Value > B.Value
```

<a id="sym-602281"></a>

## UDataRegistrySource_CurveTable::SetSourceTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 15 · function

```
void UDataRegistrySource_CurveTable::SetSourceTable(const TSoftObjectPtr<UCurveTable> & InSourceTable,const FDataRegistrySource_DataTableRules & InTableRules)
```

AST · строки 15–23

```
17 Если (ensure(IsTransientSource() || GIsEditor))
19   Записывает в SourceTable значение InSourceTable
20   Записывает в TableRules значение InTableRules
21   Вызывает SetCachedTable(false)
```

<a id="sym-602282"></a>

## UDataRegistrySource_CurveTable::SetCachedTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 25 · function

```
void UDataRegistrySource_CurveTable::SetCachedTable(bool bForceLoad)
```

AST · строки 25–102

```
27 Если (CachedTable)
29   Вызывает CachedTable->OnCurveTableChanged().RemoveAll(this)
32 Записывает в CachedTable значение nullptr
33 Объявляет — UCurveTable* FoundTable = SourceTable.Get();
35 Если (!FoundTable && (bForceLoad || TableRules.bPrecacheTable))
37   Если (FUObjectThreadContext::Get().IsRoutingPostLoad)
40     Вызывает UE_LOGF(LogDataRegistry, Log, "Failed to preload table %ls for source %ls, PreloadTable is %ls", *SourceTable.ToString(), *GetPathName(), *GetNameSafe(PreloadTable))
42   Иначе
44     Если (TableRules.bPrecacheTable && !bForceLoad)
46       Вызывает UE_LOGF(LogDataRegistry, Verbose, "Synchronously precaching table %ls for source %ls, PreloadTable is %ls", *SourceTable.ToString(), *GetPathName(), *GetNameSafe(PreloadTable))
49     Записывает в FoundTable значение SourceTable.LoadSynchronous()
50     Если (!FoundTable)
52       Если (!SourceTable.IsNull())
54         Вызывает UE_LOGF(LogDataRegistry, Warning, "Force loading table %ls for source %ls failed! Source data is invalid and will be ignored.", *SourceTable.ToString(), *GetPathName())
56       Записывает в bInvalidSourceTable значение true
61 Если (FoundTable)
63   Объявляет — const UScriptStruct* ItemStruct = GetItemStruct();
65   Если (FoundTable->HasAnyFlags(RF_NeedLoad))
67     Вызывает UE_LOGF(LogDataRegistry, Error, "Cannot initialize DataRegistry source %ls, Preload table was not set, resave in editor!", *GetPathName())
68     Записывает в bInvalidSourceTable значение true
70   Иначе
70     Если (!ItemStruct || !ItemStruct->IsChildOf(FRealCurve::StaticStruct()))
72       Вызывает UE_LOGF(LogDataRegistry, Error, "Cannot initialize DataRegistry source %ls, Curve tables only work with curve items!", *GetPathName())
73       Записывает в bInvalidSourceTable значение true
75     Иначе
75       Если (ItemStruct->IsChildOf(FSimpleCurve::StaticStruct()) && FoundTable->GetCurveTableMode() != ECurveTableMode::SimpleCurves)
77         Вызывает UE_LOGF(LogDataRegistry, Error, "Cannot initialize DataRegistry source %ls, only simple curve tables are supported for SimpleCurve items, reimport with linear interpolation type or select different table", *GetPathName())
78         Записывает в bInvalidSourceTable значение true
80       Иначе
80         Если (ItemStruct->IsChildOf(FRichCurve::StaticStruct()) && FoundTable->GetCurveTableMode() != ECurveTableMode::RichCurves)
82           Вызывает UE_LOGF(LogDataRegistry, Error, "Cannot initialize DataRegistry source %ls, only rich curve tables are supported for RichCurve items, reimport with cubic interpolation type or select different table", *GetPathName())
83           Записывает в bInvalidSourceTable значение true
85         Иначе
87           Записывает в CachedTable значение FoundTable
88           Записывает в bInvalidSourceTable значение false
91           Вызывает CachedTable->OnCurveTableChanged().AddUObject(this, &UDataRegistrySource_CurveTable::OnDataTableChanged)
95 Если (PreloadTable != CachedTable && TableRules.bPrecacheTable)
97   Вызывает ensureMsgf(GIsEditor || !PreloadTable, TEXT("Switching a valid PreloadTable to a new table should only happen in the editor!"))
98   Записывает в PreloadTable значение CachedTable
101 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
```

<a id="sym-602283"></a>

## UDataRegistrySource_CurveTable::ClearCachedTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 104 · function

```
void UDataRegistrySource_CurveTable::ClearCachedTable()
```

Выполняет присваивание CachedTable из PreloadTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–108

```
107 Записывает в CachedTable значение PreloadTable
```

<a id="sym-602284"></a>

## UDataRegistrySource_CurveTable::PostLoad

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 110 · function

```
void UDataRegistrySource_CurveTable::PostLoad()
```

AST · строки 110–115

```
112 Вызывает Super::PostLoad()
114 Вызывает SetCachedTable(false)
```

<a id="sym-602285"></a>

## UDataRegistrySource_CurveTable::GetSourceAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 117 · function

```
EDataRegistryAvailability UDataRegistrySource_CurveTable::GetSourceAvailability() const
```

AST · строки 117–127

```
119 Если (TableRules.bPrecacheTable)
121   Возвращает EDataRegistryAvailability::PreCached
123 Иначе
125   Возвращает EDataRegistryAvailability::LocalAsset
```

<a id="sym-602286"></a>

## UDataRegistrySource_CurveTable::GetItemAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 129 · function

```
EDataRegistryAvailability UDataRegistrySource_CurveTable::GetItemAvailability(const FName & ResolvedName,const uint8 ** PrecachedDataPtr) const
```

AST · строки 129–165

```
131 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
133 Если (CachedTable)
135   Объявляет — FRealCurve* FoundCurve = CachedTable->FindCurveUnchecked(ResolvedName);
137   Если (FoundCurve)
139     Если (TableRules.bPrecacheTable)
142       Если (PrecachedDataPtr)
144         Записывает в *PrecachedDataPtr значение (const uint8 *)FoundCurve
147       Возвращает EDataRegistryAvailability::PreCached
149     Иначе
151       Возвращает EDataRegistryAvailability::LocalAsset
154   Иначе
156     Возвращает EDataRegistryAvailability::DoesNotExist
159 Иначе
159   Если (bInvalidSourceTable)
161     Возвращает EDataRegistryAvailability::DoesNotExist
164 Возвращает EDataRegistryAvailability::Unknown
```

<a id="sym-602287"></a>

## UDataRegistrySource_CurveTable::GetResolvedNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 167 · function

```
void UDataRegistrySource_CurveTable::GetResolvedNames(TArray<FName> & Names) const
```

AST · строки 167–181

```
169 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
171 Если (!CachedTable && GIsEditor)
174   Вызывает const_cast<UDataRegistrySource_CurveTable*>(this)->SetCachedTable(true)
177 Если (CachedTable)
179   Вызывает CachedTable->GetRowMap().GetKeys(Names)
```

<a id="sym-602288"></a>

## UDataRegistrySource_CurveTable::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 183 · function

```
void UDataRegistrySource_CurveTable::ResetRuntimeState()
```

AST · строки 183–194

```
185 Вызывает ClearCachedTable()
187 Если (LoadingTableHandle.IsValid())
189   Вызывает LoadingTableHandle->CancelHandle()
190   Вызывает LoadingTableHandle.Reset()
193 Вызывает Super::ResetRuntimeState()
```

<a id="sym-602289"></a>

## UDataRegistrySource_CurveTable::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 196 · function

```
bool UDataRegistrySource_CurveTable::AcquireItem(FDataRegistrySourceAcquireRequest && Request)
```

AST · строки 196–214

```
198 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
200 Вызывает PendingAcquires.Add(Request)
202 Если (CachedTable)
205   Вызывает FStreamableHandle::ExecuteDelegate(FStreamableDelegate::CreateUObject(this, &UDataRegistrySource_CurveTable::HandlePendingAcquires))
207 Иначе
207   Если (!LoadingTableHandle.IsValid() || !LoadingTableHandle->IsActive())
210     Записывает в LoadingTableHandle значение UAssetManager::Get().LoadAssetList({ SourceTable.ToSoftObjectPath() }, FStreamableDelegate::CreateUObject(this, &UDataRegistrySource_CurveTable::OnTableLoaded))
213 Возвращает true
```

<a id="sym-602290"></a>

## UDataRegistrySource_CurveTable::TimerUpdate

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 216 · function

```
void UDataRegistrySource_CurveTable::TimerUpdate(float CurrentTime,float TimerUpdateFrequency)
```

AST · строки 216–228

```
218 Вызывает Super::TimerUpdate(CurrentTime, TimerUpdateFrequency)
221 Если (TableRules.CachedTableKeepSeconds >= 0 && !TableRules.bPrecacheTable && CachedTable)
223   Если (CurrentTime - LastAccessTime > TableRules.CachedTableKeepSeconds)
225     Вызывает ClearCachedTable()
```

<a id="sym-602291"></a>

## UDataRegistrySource_CurveTable::GetDebugString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 230 · function

```
FString UDataRegistrySource_CurveTable::GetDebugString() const
```

AST · строки 230–238

```
232 Объявляет — const UDataRegistry* Registry = GetRegistry();
233 Если (!SourceTable.IsNull() && Registry)
235   Возвращает FString::Printf(TEXT("%s(%d)"), *SourceTable.GetAssetName(), Registry->GetSourceIndex(this))
237 Возвращает Super::GetDebugString()
```

<a id="sym-602292"></a>

## UDataRegistrySource_CurveTable::GetSourceAssetPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 240 · function

```
FSoftObjectPath UDataRegistrySource_CurveTable::GetSourceAssetPath() const
```

Возвращает результат SourceTable.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает SourceTable.ToSoftObjectPath()
```

<a id="sym-602293"></a>

## UDataRegistrySource_CurveTable::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 245 · function

```
bool UDataRegistrySource_CurveTable::Initialize()
```

AST · строки 245–255

```
247 Если (Super::Initialize())
251   Возвращает true
254 Возвращает false
```

<a id="sym-602294"></a>

## UDataRegistrySource_CurveTable::HandlePendingAcquires

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 257 · function

```
void UDataRegistrySource_CurveTable::HandlePendingAcquires()
```

AST · строки 257–304

```
259 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
262 Объявляет — int32 NumRequests = PendingAcquires.Num();
263 Цикл — for (int32 i = 0; i < NumRequests; i++)
266   Объявляет — FDataRegistrySourceAcquireRequest Request = PendingAcquires[i];
268   Объявляет — uint8 Sourceindex = 255;
269   Объявляет — FName ResolvedName;
271   Если (Request.Lookup.GetEntry(Sourceindex, ResolvedName, Request.LookupIndex))
273     Если (CachedTable)
275       Объявляет — const UScriptStruct* ItemStruct = GetItemStruct();
276       Если (ensure(ItemStruct && ItemStruct->GetStructureSize()))
278         Объявляет — FRealCurve* FoundCurve = CachedTable->FindCurveUnchecked(ResolvedName);
280         Если (FoundCurve)
283           Объявляет — uint8* ItemStructMemory = FCachedDataRegistryItem::AllocateItemMemory(ItemStruct);
285           Вызывает ItemStruct->CopyScriptStruct(ItemStructMemory, FoundCurve)
287           Вызывает HandleAcquireResult(Request, EDataRegistryAcquireStatus::InitialAcquireFinished, ItemStructMemory)
288           Переходит к следующей итерации — continue;
293   Иначе
299   Вызывает HandleAcquireResult(Request, EDataRegistryAcquireStatus::AcquireError, nullptr)
303 Вызывает PendingAcquires.RemoveAt(0, NumRequests)
```

<a id="sym-602295"></a>

## UDataRegistrySource_CurveTable::OnTableLoaded

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 306 · function

```
void UDataRegistrySource_CurveTable::OnTableLoaded()
```

AST · строки 306–321

```
309 Вызывает LoadingTableHandle.Reset()
311 Вызывает SetCachedTable(false)
314 Если (CachedTable == nullptr)
316   Вызывает UE_LOGF(LogDataRegistry, Warning, "Loading table %ls for source %ls failed! Source data is invalid and will be ignored.", *SourceTable.ToString(), *GetPathName())
317   Записывает в bInvalidSourceTable значение true
320 Вызывает HandlePendingAcquires()
```

<a id="sym-602296"></a>

## UDataRegistrySource_CurveTable::OnDataTableChanged

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 323 · function

```
void UDataRegistrySource_CurveTable::OnDataTableChanged()
```

AST · строки 323–336

```
325 Ветка препроцессора — #if WITH_EDITOR
326   Если (GIsEditor)
328     Вызывает SetCachedTable(false)
332 Если (IsInitialized())
334   Вызывает GetRegistry()->InvalidateCacheVersion()
```

<a id="sym-602297"></a>

## UDataRegistrySource_CurveTable::PreSave

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 340 · function

```
void UDataRegistrySource_CurveTable::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 340–346

```
342 Вызывает Super::PreSave(ObjectSaveContext)
345 Вызывает SetCachedTable(true)
```

<a id="sym-602298"></a>

## UDataRegistrySource_CurveTable::EditorRefreshSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 348 · function

```
void UDataRegistrySource_CurveTable::EditorRefreshSource()
```

Передаёт управление SetCachedTable с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает SetCachedTable(false)
```

<a id="sym-602299"></a>

## UMetaDataRegistrySource_CurveTable::UMetaDataRegistrySource_CurveTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 358 · function

```
UMetaDataRegistrySource_CurveTable::UMetaDataRegistrySource_CurveTable()
```

AST · строки 358–362

```
360 Записывает в CreatedSource значение UDataRegistrySource_CurveTable::StaticClass()
361 Записывает в SearchRules.AssetBaseClass значение UCurveTable::StaticClass()
```

<a id="sym-602300"></a>

## UMetaDataRegistrySource_CurveTable::GetChildSourceClass

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 364 · function

```
TSubclassOf<UDataRegistrySource> UMetaDataRegistrySource_CurveTable::GetChildSourceClass() const
```

AST · строки 364–367

```
366 Возвращает CreatedSource
```

<a id="sym-602301"></a>

## UMetaDataRegistrySource_CurveTable::SetDataForChild

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 369 · function

```
bool UMetaDataRegistrySource_CurveTable::SetDataForChild(FName SourceId,UDataRegistrySource * ChildSource)
```

AST · строки 369–379

```
371 Объявляет — UDataRegistrySource_CurveTable* ChildCurveTable = Cast<UDataRegistrySource_CurveTable>(ChildSource);
372 Если (ensure(ChildCurveTable))
374   Объявляет — TSoftObjectPtr<UCurveTable> NewTable = TSoftObjectPtr<UCurveTable>(FSoftObjectPath(SourceId.ToString()));
375   Вызывает ChildCurveTable->SetSourceTable(NewTable, TableRules)
376   Возвращает true
378 Возвращает false
```

<a id="sym-602302"></a>

## UMetaDataRegistrySource_CurveTable::DoesAssetPassFilter

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_CurveTable.cpp, строка 381 · function

```
bool UMetaDataRegistrySource_CurveTable::DoesAssetPassFilter(const FAssetData & AssetData,bool bNewRegisteredAsset)
```

AST · строки 381–404

```
383 Объявляет — const UDataRegistrySettings* Settings = GetDefault<UDataRegistrySettings>();
386 Если (bNewRegisteredAsset)
388   Объявляет — FAssetManagerSearchRules ModifiedRules = SearchRules;
390   Если (Settings->CanIgnoreMissingAssetData())
393     Записывает в ModifiedRules.AssetBaseClass значение nullptr
396   Если (!UAssetManager::Get().DoesAssetMatchSearchRules(AssetData, ModifiedRules))
398     Возвращает false
403 Возвращает true
```

<a id="sym-602303"></a>

## UDataRegistrySource_DataTable::SetSourceTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 18 · function

```
void UDataRegistrySource_DataTable::SetSourceTable(const TSoftObjectPtr<UDataTable> & InSourceTable,const FDataRegistrySource_DataTableRules & InTableRules)
```

AST · строки 18–26

```
20 Если (ensure(IsTransientSource() || GIsEditor))
22   Записывает в SourceTable значение InSourceTable
23   Записывает в TableRules значение InTableRules
24   Вызывает SetCachedTable(false)
```

<a id="sym-602304"></a>

## UDataRegistrySource_DataTable::SetCachedTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 28 · function

```
void UDataRegistrySource_DataTable::SetCachedTable(bool bForceLoad)
```

AST · строки 28–101

```
30 Если (CachedTable)
32   Вызывает CachedTable->OnDataTableChanged().RemoveAll(this)
35 Записывает в CachedTable значение nullptr
36 Объявляет — UDataTable* FoundTable = SourceTable.Get();
38 Если (!FoundTable && (bForceLoad || TableRules.bPrecacheTable))
40   Если (FUObjectThreadContext::Get().IsRoutingPostLoad)
43     Вызывает UE_LOGF(LogDataRegistry, Log, "Failed to preload table %ls for source %ls, PreloadTable is %ls", *SourceTable.ToString(), *GetPathName(), *GetNameSafe(PreloadTable))
45   Иначе
47     Если (TableRules.bPrecacheTable && !bForceLoad)
49       Вызывает UE_LOGF(LogDataRegistry, Verbose, "Synchronously precaching table %ls for source %ls, PreloadTable is %ls", *SourceTable.ToString(), *GetPathName(), *GetNameSafe(PreloadTable))
52     Записывает в FoundTable значение SourceTable.LoadSynchronous()
53     Если (!FoundTable)
55       Если (!SourceTable.IsNull())
57         Вызывает UE_LOGF(LogDataRegistry, Warning, "Force loading table %ls for source %ls failed! Source data is invalid and will be ignored.", *SourceTable.ToString(), *GetPathName())
59       Записывает в bInvalidSourceTable значение true
64 Если (FoundTable)
66   Объявляет — const UScriptStruct* ItemStruct = GetItemStruct();
67   Объявляет — const UScriptStruct* RowStruct = FoundTable->GetRowStruct();
69   Если (FoundTable->HasAnyFlags(RF_NeedLoad))
71     Вызывает UE_LOGF(LogDataRegistry, Error, "Cannot initialize DataRegistry source %ls, Preload table was not set, resave in editor!", *GetPathName())
72     Записывает в bInvalidSourceTable значение true
74   Иначе
74     Если (!ItemStruct || !RowStruct)
76       Вызывает UE_LOGF(LogDataRegistry, Error, "Cannot initialize DataRegistry source %ls, Table %ls or registry is invalid!", *GetPathName(), *FoundTable->GetPathName())
77       Записывает в bInvalidSourceTable значение true
79     Иначе
79       Если (!RowStruct->IsChildOf(ItemStruct))
81         Вызывает UE_LOGF(LogDataRegistry, Error, "Cannot initialize DataRegistry source %ls, Table %ls row type %ls does not match item type %ls", *GetPathName(), *FoundTable->GetPathName(), *RowStruct->GetName(), *ItemStruct->GetName())
82         Записывает в bInvalidSourceTable значение true
84       Иначе
86         Записывает в CachedTable значение FoundTable
87         Записывает в bInvalidSourceTable значение false
90         Вызывает CachedTable->OnDataTableChanged().AddUObject(this, &UDataRegistrySource_DataTable::OnDataTableChanged)
94 Если (PreloadTable != CachedTable && TableRules.bPrecacheTable)
96   Вызывает ensureMsgf(GIsEditor || !PreloadTable, TEXT("Switching a valid PreloadTable to a new table should only happen in the editor!"))
97   Записывает в PreloadTable значение CachedTable
100 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
```

<a id="sym-602305"></a>

## UDataRegistrySource_DataTable::ClearCachedTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 103 · function

```
void UDataRegistrySource_DataTable::ClearCachedTable()
```

Выполняет присваивание CachedTable из PreloadTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–107

```
106 Записывает в CachedTable значение PreloadTable
```

<a id="sym-602306"></a>

## UDataRegistrySource_DataTable::PostLoad

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 109 · function

```
void UDataRegistrySource_DataTable::PostLoad()
```

AST · строки 109–114

```
111 Вызывает Super::PostLoad()
113 Вызывает SetCachedTable(false)
```

<a id="sym-602307"></a>

## UDataRegistrySource_DataTable::GetSourceAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 116 · function

```
EDataRegistryAvailability UDataRegistrySource_DataTable::GetSourceAvailability() const
```

AST · строки 116–126

```
118 Если (TableRules.bPrecacheTable)
120   Возвращает EDataRegistryAvailability::PreCached
122 Иначе
124   Возвращает EDataRegistryAvailability::LocalAsset
```

<a id="sym-602308"></a>

## UDataRegistrySource_DataTable::GetItemAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 128 · function

```
EDataRegistryAvailability UDataRegistrySource_DataTable::GetItemAvailability(const FName & ResolvedName,const uint8 ** PrecachedDataPtr) const
```

AST · строки 128–164

```
130 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
132 Если (CachedTable)
134   Объявляет — uint8* FoundRow = CachedTable->FindRowUnchecked(ResolvedName);
136   Если (FoundRow)
138     Если (TableRules.bPrecacheTable)
141       Если (PrecachedDataPtr)
143         Записывает в *PrecachedDataPtr значение FoundRow
146       Возвращает EDataRegistryAvailability::PreCached
148     Иначе
150       Возвращает EDataRegistryAvailability::LocalAsset
153   Иначе
155     Возвращает EDataRegistryAvailability::DoesNotExist
158 Иначе
158   Если (bInvalidSourceTable)
160     Возвращает EDataRegistryAvailability::DoesNotExist
163 Возвращает EDataRegistryAvailability::Unknown
```

<a id="sym-602309"></a>

## UDataRegistrySource_DataTable::GetResolvedNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 166 · function

```
void UDataRegistrySource_DataTable::GetResolvedNames(TArray<FName> & Names) const
```

AST · строки 166–180

```
168 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
170 Если (!CachedTable && GIsEditor)
173   Вызывает const_cast<UDataRegistrySource_DataTable*>(this)->SetCachedTable(true)
176 Если (CachedTable)
178   Записывает в Names значение CachedTable->GetRowNames()
```

<a id="sym-602310"></a>

## UDataRegistrySource_DataTable::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 182 · function

```
void UDataRegistrySource_DataTable::ResetRuntimeState()
```

AST · строки 182–193

```
184 Вызывает ClearCachedTable()
186 Если (LoadingTableHandle.IsValid())
188   Вызывает LoadingTableHandle->CancelHandle()
189   Вызывает LoadingTableHandle.Reset()
192 Вызывает Super::ResetRuntimeState()
```

<a id="sym-602311"></a>

## UDataRegistrySource_DataTable::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 195 · function

```
bool UDataRegistrySource_DataTable::AcquireItem(FDataRegistrySourceAcquireRequest && Request)
```

AST · строки 195–213

```
197 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
199 Вызывает PendingAcquires.Add(Request)
201 Если (CachedTable)
204   Вызывает FStreamableHandle::ExecuteDelegate(FStreamableDelegate::CreateUObject(this, &UDataRegistrySource_DataTable::HandlePendingAcquires))
206 Иначе
206   Если (!LoadingTableHandle.IsValid() || !LoadingTableHandle->IsActive())
209     Записывает в LoadingTableHandle значение UAssetManager::Get().LoadAssetList({ SourceTable.ToSoftObjectPath() }, FStreamableDelegate::CreateUObject(this, &UDataRegistrySource_DataTable::OnTableLoaded))
212 Возвращает true
```

<a id="sym-602312"></a>

## UDataRegistrySource_DataTable::TimerUpdate

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 215 · function

```
void UDataRegistrySource_DataTable::TimerUpdate(float CurrentTime,float TimerUpdateFrequency)
```

AST · строки 215–227

```
217 Вызывает Super::TimerUpdate(CurrentTime, TimerUpdateFrequency)
220 Если (TableRules.CachedTableKeepSeconds >= 0 && !TableRules.bPrecacheTable && CachedTable)
222   Если (CurrentTime - LastAccessTime > TableRules.CachedTableKeepSeconds)
224     Вызывает ClearCachedTable()
```

<a id="sym-602313"></a>

## UDataRegistrySource_DataTable::GetDebugString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 229 · function

```
FString UDataRegistrySource_DataTable::GetDebugString() const
```

AST · строки 229–237

```
231 Объявляет — const UDataRegistry* Registry = GetRegistry();
232 Если (!SourceTable.IsNull() && Registry)
234   Возвращает FString::Printf(TEXT("%s(%d)"), *SourceTable.GetAssetName(), Registry->GetSourceIndex(this))
236 Возвращает Super::GetDebugString()
```

<a id="sym-602314"></a>

## UDataRegistrySource_DataTable::GetSourceAssetPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 239 · function

```
FSoftObjectPath UDataRegistrySource_DataTable::GetSourceAssetPath() const
```

Возвращает результат SourceTable.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает SourceTable.ToSoftObjectPath()
```

<a id="sym-602315"></a>

## UDataRegistrySource_DataTable::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 244 · function

```
bool UDataRegistrySource_DataTable::Initialize()
```

AST · строки 244–254

```
246 Если (Super::Initialize())
250   Возвращает true
253 Возвращает false
```

<a id="sym-602316"></a>

## UDataRegistrySource_DataTable::HandlePendingAcquires

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 256 · function

```
void UDataRegistrySource_DataTable::HandlePendingAcquires()
```

AST · строки 256–303

```
258 Записывает в LastAccessTime значение UDataRegistry::GetCurrentTime()
261 Объявляет — int32 NumRequests = PendingAcquires.Num();
262 Цикл — for (int32 i = 0; i < NumRequests; i++)
265   Объявляет — FDataRegistrySourceAcquireRequest Request = PendingAcquires[i];
267   Объявляет — uint8 Sourceindex = 255;
268   Объявляет — FName ResolvedName;
270   Если (Request.Lookup.GetEntry(Sourceindex, ResolvedName, Request.LookupIndex))
272     Если (CachedTable)
274       Объявляет — const UScriptStruct* ItemStruct = GetItemStruct();
275       Если (ensure(ItemStruct && ItemStruct->GetStructureSize()))
277         Объявляет — uint8* FoundRow = CachedTable->FindRowUnchecked(ResolvedName);
279         Если (FoundRow)
282           Объявляет — uint8* ItemStructMemory = FCachedDataRegistryItem::AllocateItemMemory(ItemStruct);
284           Вызывает ItemStruct->CopyScriptStruct(ItemStructMemory, FoundRow)
286           Вызывает HandleAcquireResult(Request, EDataRegistryAcquireStatus::InitialAcquireFinished, ItemStructMemory)
287           Переходит к следующей итерации — continue;
292   Иначе
298   Вызывает HandleAcquireResult(Request, EDataRegistryAcquireStatus::AcquireError, nullptr)
302 Вызывает PendingAcquires.RemoveAt(0, NumRequests)
```

<a id="sym-602317"></a>

## UDataRegistrySource_DataTable::OnTableLoaded

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 305 · function

```
void UDataRegistrySource_DataTable::OnTableLoaded()
```

AST · строки 305–320

```
308 Вызывает LoadingTableHandle.Reset()
310 Вызывает SetCachedTable(false)
313 Если (CachedTable == nullptr)
315   Вызывает UE_LOGF(LogDataRegistry, Warning, "Loading table %ls for source %ls failed! Source data is invalid and will be ignored.", *SourceTable.ToString(), *GetPathName())
316   Записывает в bInvalidSourceTable значение true
319 Вызывает HandlePendingAcquires()
```

<a id="sym-602318"></a>

## UDataRegistrySource_DataTable::OnDataTableChanged

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 322 · function

```
void UDataRegistrySource_DataTable::OnDataTableChanged()
```

AST · строки 322–335

```
324 Ветка препроцессора — #if WITH_EDITOR
325   Если (GIsEditor)
327     Вызывает SetCachedTable(false)
331 Если (IsInitialized())
333   Вызывает GetRegistry()->InvalidateCacheVersion()
```

<a id="sym-602319"></a>

## UDataRegistrySource_DataTable::PreSave

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 339 · function

```
void UDataRegistrySource_DataTable::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 339–345

```
341 Вызывает Super::PreSave(ObjectSaveContext)
344 Вызывает SetCachedTable(true)
```

<a id="sym-602320"></a>

## UDataRegistrySource_DataTable::EditorRefreshSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 347 · function

```
void UDataRegistrySource_DataTable::EditorRefreshSource()
```

Передаёт управление SetCachedTable с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает SetCachedTable(false)
```

<a id="sym-602321"></a>

## UMetaDataRegistrySource_DataTable::UMetaDataRegistrySource_DataTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 357 · function

```
UMetaDataRegistrySource_DataTable::UMetaDataRegistrySource_DataTable()
```

AST · строки 357–361

```
359 Записывает в CreatedSource значение UDataRegistrySource_DataTable::StaticClass()
360 Записывает в SearchRules.AssetBaseClass значение UDataTable::StaticClass()
```

<a id="sym-602322"></a>

## UMetaDataRegistrySource_DataTable::GetChildSourceClass

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 363 · function

```
TSubclassOf<UDataRegistrySource> UMetaDataRegistrySource_DataTable::GetChildSourceClass() const
```

AST · строки 363–366

```
365 Возвращает CreatedSource
```

<a id="sym-602323"></a>

## UMetaDataRegistrySource_DataTable::SetDataForChild

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 368 · function

```
bool UMetaDataRegistrySource_DataTable::SetDataForChild(FName SourceId,UDataRegistrySource * ChildSource)
```

AST · строки 368–378

```
370 Объявляет — UDataRegistrySource_DataTable* ChildDataTable = Cast<UDataRegistrySource_DataTable>(ChildSource);
371 Если (ensure(ChildDataTable))
373   Объявляет — TSoftObjectPtr<UDataTable> NewTable = TSoftObjectPtr<UDataTable>(FSoftObjectPath(SourceId.ToString()));
374   Вызывает ChildDataTable->SetSourceTable(NewTable, TableRules)
375   Возвращает true
377 Возвращает false
```

<a id="sym-602324"></a>

## UMetaDataRegistrySource_DataTable::DoesAssetPassFilter

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 380 · function

```
bool UMetaDataRegistrySource_DataTable::DoesAssetPassFilter(const FAssetData & AssetData,bool bNewRegisteredAsset)
```

AST · строки 380–444

```
382 Объявляет — const UDataRegistrySettings* Settings = GetDefault<UDataRegistrySettings>();
385 Если (bNewRegisteredAsset)
387   Объявляет — FAssetManagerSearchRules ModifiedRules = SearchRules;
389   Если (Settings->CanIgnoreMissingAssetData())
392     Записывает в ModifiedRules.AssetBaseClass значение nullptr
395   Если (!UAssetManager::Get().DoesAssetMatchSearchRules(AssetData, ModifiedRules))
397     Возвращает false
401 Объявляет — static const FName RowStructureTagName("RowStructure");
402 Объявляет — FString RowStructureString;
403 Если (AssetData.GetTagValue(RowStructureTagName, RowStructureString))
405   Если (const UScriptStruct* ItemStruct = GetItemStruct())
407     Если (RowStructureString == ItemStruct->GetName() || RowStructureString == ItemStruct->GetStructPathName().ToString())
409       Возвращает true
411     Иначе
414       Объявляет — const UScriptStruct* RowStruct = FindFirstObject<UScriptStruct>(*RowStructureString, EFindFirstObjectOptions::ExactClass);
417       Если (RowStruct != nullptr)
419         Если (RowStruct->IsChildOf(ItemStruct))
421           Возвращает true
425       Иначе
427         Объявляет — FName RowStructureName = FName(FPackageName::ObjectPathToObjectName(RowStructureString));
429         Объявляет — TArray<FCoreRedirectObjectName> PreviousNames;
430         Вызывает FCoreRedirects::FindPreviousNames(ECoreRedirectFlags::Type_Struct, ItemStruct->GetPathName(), PreviousNames)
432         Возвращает PreviousNames.ContainsByPredicate([&RowStructureName](const FCoreRedirectObjectName& PreviousName){ return PreviousName.ObjectName == RowStructureName; })
437 Иначе
437   Если (Settings->CanIgnoreMissingAssetData())
440     Возвращает true
443 Возвращает false
```

<a id="sym-602325"></a>

## UMetaDataRegistrySource_DataTable::DoesAssetPassFilter::__anon7ae64d8d0102

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySource_DataTable.cpp, строка 432 · function

```
UMetaDataRegistrySource_DataTable::DoesAssetPassFilter::__anon7ae64d8d0102(const FCoreRedirectObjectName& PreviousName)
```

Лямбда AST · строки 432–432

```
432 Захват лямбды — [&RowStructureName]
432 Возвращает PreviousName.ObjectName == RowStructureName
```

<a id="sym-602326"></a>

## UDataRegistrySubsystem::Get

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 25 · function

```
UDataRegistrySubsystem * UDataRegistrySubsystem::Get()
```

AST · строки 25–29

```
28 Возвращает SingletonSubSystem
```

<a id="sym-602327"></a>

## DEFINE_FUNCTION

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 32 · function

```
DEFINE_FUNCTION(UDataRegistrySubsystem::execGetCachedItemBP)
```

AST · строки 32–74

```
34 Вызывает P_GET_STRUCT(FDataRegistryId, ItemId)
36 Записывает в Stack.MostRecentPropertyAddress значение nullptr
37 Записывает в Stack.MostRecentPropertyContainer значение nullptr
38 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
40 Объявляет — void* OutItemDataPtr = Stack.MostRecentPropertyAddress;
41 Объявляет — FStructProperty* OutItemProp = CastField<FStructProperty>(Stack.MostRecentProperty);
42 Операция — P_FINISH
44 Объявляет — UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
45 Вызывает check(SubSystem)
47 Объявляет — const uint8* CacheData = nullptr;
48 Объявляет — const UScriptStruct* CacheStruct = nullptr;
49 Объявляет — FDataRegistryCacheGetResult CacheResult;
50 Объявляет — EDataRegistrySubsystemGetItemResult OutResult = EDataRegistrySubsystemGetItemResult::NotFound;
52 Если (OutItemProp && OutItemDataPtr && SubSystem->IsConfigEnabled(true))
54   Операция — P_NATIVE_BEGIN
55   Записывает в CacheResult значение SubSystem->GetCachedItemRaw(CacheData, CacheStruct, ItemId)
57   Если (CacheResult && CacheStruct && CacheData)
59     Объявляет — UScriptStruct* OutputStruct = OutItemProp->Struct;
61     Объявляет — const bool bCompatible = (OutputStruct == CacheStruct) || (OutputStruct->IsChildOf(CacheStruct) && FStructUtils::TheSameLayout(OutputStruct, CacheStruct));
64     Если (bCompatible)
66       Записывает в OutResult значение EDataRegistrySubsystemGetItemResult::Found
67       Вызывает CacheStruct->CopyScriptStruct(OutItemDataPtr, CacheData)
70   Операция — P_NATIVE_END
73 Записывает в *(bool*)RESULT_PARAM значение (OutResult == EDataRegistrySubsystemGetItemResult::Found)
```

<a id="sym-602328"></a>

## DEFINE_FUNCTION

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 77 · function

```
DEFINE_FUNCTION(UDataRegistrySubsystem::execFindCachedItemBP)
```

AST с фрагментами · строки 77–118

```
79 Вызывает P_GET_STRUCT(FDataRegistryId, ItemId)
80 Записывает в P_GET_ENUM_REF(EDataRegistrySubsystemGetItemResult, OutResult) Stack.MostRecentPropertyAddress значение nullptr
83 Записывает в Stack.MostRecentPropertyContainer значение nullptr
84 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
86 Объявляет — void* OutItemDataPtr = Stack.MostRecentPropertyAddress;
87 Объявляет — FStructProperty* OutItemProp = CastField<FStructProperty>(Stack.MostRecentProperty);
88 Операция — P_FINISH
90 Объявляет — UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
91 Вызывает check(SubSystem)
93 Объявляет — const uint8* CacheData = nullptr;
94 Объявляет — const UScriptStruct* CacheStruct = nullptr;
95 Объявляет — FDataRegistryCacheGetResult CacheResult;
96 Записывает в OutResult значение EDataRegistrySubsystemGetItemResult::NotFound
98 Если (OutItemProp && OutItemDataPtr && SubSystem->IsConfigEnabled(true))
100   Операция — P_NATIVE_BEGIN
101   Записывает в CacheResult значение SubSystem->GetCachedItemRaw(CacheData, CacheStruct, ItemId)
103   Если (CacheResult && CacheStruct && CacheData)
105     Объявляет — UScriptStruct* OutputStruct = OutItemProp->Struct;
107     Объявляет — const bool bCompatible = (OutputStruct == CacheStruct) || (OutputStruct->IsChildOf(CacheStruct) && FStructUtils::TheSameLayout(OutputStruct, CacheStruct));
110     Если (bCompatible)
112       Записывает в OutResult значение EDataRegistrySubsystemGetItemResult::Found
113       Вызывает CacheStruct->CopyScriptStruct(OutItemDataPtr, CacheData)
116   Операция — P_NATIVE_END
```

<a id="sym-602329"></a>

## DEFINE_FUNCTION

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 122 · function

```
DEFINE_FUNCTION(UDataRegistrySubsystem::execFindCachedItemFromLookupBP)
```

AST с фрагментами · строки 122–164

```
124 Вызывает P_GET_STRUCT(FDataRegistryId, ItemId)
125 Вызывает P_GET_STRUCT_REF(FDataRegistryLookup, ResolvedLookup)
126 Записывает в P_GET_ENUM_REF(EDataRegistrySubsystemGetItemResult, OutResult) Stack.MostRecentPropertyAddress значение nullptr
129 Записывает в Stack.MostRecentPropertyContainer значение nullptr
130 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
132 Объявляет — void* OutItemDataPtr = Stack.MostRecentPropertyAddress;
133 Объявляет — FStructProperty* OutItemProp = CastField<FStructProperty>(Stack.MostRecentProperty);
134 Операция — P_FINISH
136 Объявляет — UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
137 Вызывает check(SubSystem)
139 Объявляет — const uint8* CacheData = nullptr;
140 Объявляет — const UScriptStruct* CacheStruct = nullptr;
141 Объявляет — FDataRegistryCacheGetResult CacheResult;
142 Записывает в OutResult значение EDataRegistrySubsystemGetItemResult::NotFound
144 Если (OutItemProp && OutItemDataPtr && SubSystem->IsConfigEnabled(true))
146   Операция — P_NATIVE_BEGIN
147   Записывает в CacheResult значение SubSystem->GetCachedItemRawFromLookup(CacheData, CacheStruct, ItemId, ResolvedLookup)
149   Если (CacheResult && CacheStruct && CacheData)
151     Объявляет — UScriptStruct* OutputStruct = OutItemProp->Struct;
153     Объявляет — const bool bCompatible = (OutputStruct == CacheStruct) || (OutputStruct->IsChildOf(CacheStruct) && FStructUtils::TheSameLayout(OutputStruct, CacheStruct));
156     Если (bCompatible)
158       Записывает в OutResult значение EDataRegistrySubsystemGetItemResult::Found
159       Вызывает CacheStruct->CopyScriptStruct(OutItemDataPtr, CacheData)
162   Операция — P_NATIVE_END
```

<a id="sym-602330"></a>

## DEFINE_FUNCTION

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 167 · function

```
DEFINE_FUNCTION(UDataRegistrySubsystem::execGetCachedItemFromLookupBP)
```

AST · строки 167–208

```
169 Вызывает P_GET_STRUCT(FDataRegistryId, ItemId)
170 Вызывает P_GET_STRUCT_REF(FDataRegistryLookup, ResolvedLookup)
172 Записывает в Stack.MostRecentPropertyAddress значение nullptr
173 Записывает в Stack.MostRecentPropertyContainer значение nullptr
174 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
176 Объявляет — void* OutItemDataPtr = Stack.MostRecentPropertyAddress;
177 Объявляет — FStructProperty* OutItemProp = CastField<FStructProperty>(Stack.MostRecentProperty);
178 Операция — P_FINISH
180 Объявляет — UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
181 Вызывает check(SubSystem)
183 Объявляет — const uint8* CacheData = nullptr;
184 Объявляет — const UScriptStruct* CacheStruct = nullptr;
185 Объявляет — FDataRegistryCacheGetResult CacheResult;
187 Если (OutItemProp && OutItemDataPtr && SubSystem->IsConfigEnabled(true))
189   Операция — P_NATIVE_BEGIN
190   Записывает в CacheResult значение SubSystem->GetCachedItemRawFromLookup(CacheData, CacheStruct, ItemId, ResolvedLookup)
192   Если (CacheResult && CacheStruct && CacheData)
194     Объявляет — UScriptStruct* OutputStruct = OutItemProp->Struct;
196     Объявляет — const bool bCompatible = (OutputStruct == CacheStruct) || (OutputStruct->IsChildOf(CacheStruct) && FStructUtils::TheSameLayout(OutputStruct, CacheStruct));
199     Если (bCompatible)
201       Вызывает CacheStruct->CopyScriptStruct(OutItemDataPtr, CacheData)
204   Операция — P_NATIVE_END
207 Записывает в *(bool*)RESULT_PARAM значение !!CacheResult
```

<a id="sym-602331"></a>

## UDataRegistrySubsystem::GetRegistryForType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 211 · function

```
UDataRegistry * UDataRegistrySubsystem::GetRegistryForType(FName RegistryType) const
```

AST · строки 211–223

```
213 Вызывает FlushDeferredRegistryLoad(false)
215 Объявляет — auto* FoundRegistry = RegistryMap.Find(RegistryType);
217 Если (FoundRegistry && *FoundRegistry)
219   Возвращает *FoundRegistry
222 Возвращает nullptr
```

<a id="sym-602332"></a>

## UDataRegistrySubsystem::GetDisplayTextForId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 225 · function

```
FText UDataRegistrySubsystem::GetDisplayTextForId(FDataRegistryId ItemId) const
```

AST · строки 225–240

```
227 Объявляет — UDataRegistry* DataRegistry = GetRegistryForType(ItemId.RegistryType);
228 Если (DataRegistry)
231   Объявляет — const FDataRegistryIdFormat& IdFormat = DataRegistry->GetIdFormat();
233   Если (IdFormat.BaseGameplayTag.GetTagName() == ItemId.RegistryType.GetName())
235     Возвращает FText::FromName(ItemId.ItemName)
239 Возвращает ItemId.ToText()
```

<a id="sym-602333"></a>

## UDataRegistrySubsystem::GetAllRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 242 · function

```
void UDataRegistrySubsystem::GetAllRegistries(TArray<UDataRegistry * > & AllRegistries,bool bSortByType) const
```

AST · строки 242–261

```
244 Вызывает AllRegistries.Reset()
246 Вызывает FlushDeferredRegistryLoad(false)
248 Перебор — for (const FRegistryMapPair& RegistryPair : RegistryMap)
250   Объявляет — UDataRegistry* Registry = RegistryPair.Value;
251   Если (Registry)
253     Вызывает AllRegistries.Add(Registry)
257 Если (bSortByType)
259   Вызывает AllRegistries.Sort([](const UDataRegistry& LHS, const UDataRegistry& RHS) { return LHS.GetRegistryType().LexicalLess(RHS.GetRegistryType()); })
```

<a id="sym-602334"></a>

## UDataRegistrySubsystem::GetAllRegistries::__anond08a73ca0102

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 259 · function

```
UDataRegistrySubsystem::GetAllRegistries::__anond08a73ca0102(const UDataRegistry& LHS, const UDataRegistry& RHS)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — []
259 Возвращает LHS.GetRegistryType().LexicalLess(RHS.GetRegistryType())
```

<a id="sym-602335"></a>

## UDataRegistrySubsystem::RefreshRegistryMap

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 263 · function

```
void UDataRegistrySubsystem::RefreshRegistryMap()
```

AST · строки 263–319

```
265 Объявляет — const UDataRegistrySettings* Settings = GetDefault<UDataRegistrySettings>();
267 Объявляет — auto OldMap = RegistryMap;
268 Вызывает RegistryMap.Reset()
270 Цикл — for (TObjectIterator<UDataRegistry> RegistryIterator; RegistryIterator; ++RegistryIterator)
272   Объявляет — UDataRegistry* Registry = *RegistryIterator;
273   Объявляет — FString ObjectPathString = Registry->GetPathName();
274   Объявляет — FSoftObjectPath ObjectSoftPath = FSoftObjectPath(Registry);
276   Если (!Settings->bInitializeAllLoadedRegistries)
279     Объявляет — bool bFoundPath = false;
280     Перебор — for (const FString& ScanPath : AssetScanPaths)
282       Если (ObjectPathString.StartsWith(ScanPath))
284         Записывает в bFoundPath значение true
285         Выходит из ближайшего цикла или switch — break;
289     Если (!bFoundPath)
291       Переходит к следующей итерации — continue;
296   Если (RegistryPathsToIgnore.Contains(ObjectSoftPath))
298     Переходит к следующей итерации — continue;
301   Вызывает RegistryMap.Add(Registry->GetRegistryType(), Registry)
304   Если (!Registry->IsInitialized())
306     Вызывает ApplyPreregisterMap(Registry)
311 Перебор — for (const FRegistryMapPair& RegistryPair : OldMap)
313   Объявляет — UDataRegistry* Registry = RegistryPair.Value;
314   Если (Registry && Registry->IsInitialized() && !RegistryMap.Contains(RegistryPair.Key))
316     Вызывает Registry->Deinitialize()
```

<a id="sym-602336"></a>

## UDataRegistrySubsystem::LoadAllRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 321 · function

```
void UDataRegistrySubsystem::LoadAllRegistries()
```

AST · строки 321–389

```
323 Вызывает SCOPED_BOOT_TIMING("UDataRegistrySubsystem::LoadAllRegistries")
325 Если (!IsConfigEnabled())
328   Завершает вызов без значения
331 Вызывает OnPreLoadAllDataRegistries().Broadcast()
333 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
334 Объявляет — IAssetRegistry& AssetRegistry = AssetManager.GetAssetRegistry();
336 Объявляет — const UDataRegistrySettings* Settings = GetDefault<UDataRegistrySettings>();
338 Вызывает AssetScanPaths.Reset()
339 Перебор — for (const FDirectoryPath& PathRef : Settings->DirectoriesToScan)
341   Если (!PathRef.Path.IsEmpty())
343     Вызывает AssetScanPaths.AddUnique(UAssetManager::GetNormalizedPackagePath(PathRef.Path, false))
347 Перебор — for (const FSoftObjectPath& ObjectPath : RegistryPathsToLoad)
349   Вызывает AssetScanPaths.Add(ObjectPath.ToString())
352 Объявляет — FAssetManagerSearchRules Rules;
353 Записывает в Rules.AssetScanPaths значение AssetScanPaths
354 Записывает в Rules.AssetBaseClass значение UDataRegistry::StaticClass()
356 Объявляет — bool bExpandedVirtual = AssetManager.ExpandVirtualPaths(Rules.AssetScanPaths);
357 Записывает в Rules.bSkipVirtualPathExpansion значение true
359 Если (bExpandedVirtual)
362   Вызывает UE_LOGF(LogDataRegistry, Error, "DataRegistries do not refresh in virtual asset search roots, use LoadRegistryPath instead")
365 Объявляет — TArray<FAssetData> AssetDataList;
366 Вызывает AssetManager.SearchAssetRegistryPaths(AssetDataList, Rules)
368 Объявляет — TArray<FSoftObjectPath> PathsToLoad;
371 Перебор — for (FAssetData& Data : AssetDataList)
373   Вызывает PathsToLoad.AddUnique(AssetManager.GetAssetPathForData(Data))
376 Если (PathsToLoad.Num() > 0)
379   Объявляет — TSharedPtr<FStreamableHandle> LoadHandle = AssetManager.LoadAssetList(MoveTemp(PathsToLoad));
381   Если (LoadHandle.IsValid())
383     Вызывает LoadHandle->WaitUntilComplete()
387 Вызывает RefreshRegistryMap()
388 Вызывает InitializeAllRegistries()
```

<a id="sym-602337"></a>

## UDataRegistrySubsystem::AreRegistriesInitialized

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 391 · function

```
bool UDataRegistrySubsystem::AreRegistriesInitialized() const
```

AST · строки 391–394

```
393 Возвращает bFullyInitialized
```

<a id="sym-602338"></a>

## UDataRegistrySubsystem::IsConfigEnabled

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 396 · function

```
bool UDataRegistrySubsystem::IsConfigEnabled(bool bWarnIfNotEnabled) const
```

AST · строки 396–419

```
398 Если (bFullyInitialized)
400   Возвращает true
403 Если (RegistryPathsToLoad.Num() > 0)
405   Возвращает true
408 Объявляет — const UDataRegistrySettings* Settings = GetDefault<UDataRegistrySettings>();
409 Если (Settings->DirectoriesToScan.Num() == 0 && !Settings->bInitializeAllLoadedRegistries)
411   Если (bWarnIfNotEnabled)
413     Вызывает UE_LOGF(LogDataRegistry, Warning, "DataRegistry functions are not enabled, to fix set scan options in the DataRegistry settings.")
415   Возвращает false
418 Возвращает true
```

<a id="sym-602339"></a>

## UDataRegistrySubsystem::IsReadyForInitialization

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 421 · function

```
bool UDataRegistrySubsystem::IsReadyForInitialization() const
```

AST · строки 421–428

```
423 Ветка препроцессора — #if WITH_EDITOR
424   Возвращает bReadyForInitialization || bLoadAllRegistriesOnNextPIE
425   Ветка препроцессора — #else
426     Возвращает bReadyForInitialization
```

<a id="sym-602340"></a>

## UDataRegistrySubsystem::OnSubsystemInitialized

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 430 · function

```
FDataRegistrySubsystemInitializedCallback & UDataRegistrySubsystem::OnSubsystemInitialized()
```

Границы Ctags · строки 430–433

```
432 Возвращает OnSubsystemInitializedCallback
```

<a id="sym-602341"></a>

## UDataRegistrySubsystem::OnPreLoadAllDataRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 435 · function

```
FPreLoadAllDataRegistriesCallback & UDataRegistrySubsystem::OnPreLoadAllDataRegistries()
```

Границы Ctags · строки 435–438

```
437 Возвращает OnPreLoadAllDataRegistriesCallback
```

<a id="sym-602342"></a>

## UDataRegistrySubsystem::InitializeAllRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 440 · function

```
void UDataRegistrySubsystem::InitializeAllRegistries(bool bResetIfInitialized)
```

AST · строки 440–458

```
442 Перебор — for (const FRegistryMapPair& RegistryPair : RegistryMap)
444   Объявляет — UDataRegistry* Registry = RegistryPair.Value;
445   Если (Registry && !Registry->IsInitialized())
447     Вызывает Registry->Initialize()
449   Иначе
449     Если (Registry && bResetIfInitialized)
451       Вызывает Registry->ResetRuntimeState()
455 Записывает в bFullyInitialized значение true
457 Вызывает OnSubsystemInitialized().Broadcast()
```

<a id="sym-602343"></a>

## UDataRegistrySubsystem::DeinitializeAllRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 460 · function

```
void UDataRegistrySubsystem::DeinitializeAllRegistries()
```

AST · строки 460–472

```
462 Перебор — for (const FRegistryMapPair& RegistryPair : RegistryMap)
464   Объявляет — UDataRegistry* Registry = RegistryPair.Value;
465   Если (Registry)
467     Вызывает Registry->Deinitialize()
471 Записывает в bFullyInitialized значение false
```

<a id="sym-602344"></a>

## UDataRegistrySubsystem::LoadRegistryPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 474 · function

```
bool UDataRegistrySubsystem::LoadRegistryPath(const FSoftObjectPath & RegistryAssetPath)
```

AST · строки 474–494

```
476 Если (RegistryPathsToLoad.AddUnique(RegistryAssetPath) != INDEX_NONE)
478   Вызывает RegistryPathsToIgnore.Remove(RegistryAssetPath)
479   Если (bReadyForInitialization)
482     Вызывает RegistryAssetPath.TryLoad()
485     Вызывает AssetScanPaths.AddUnique(RegistryAssetPath.ToString())
487     Вызывает RefreshRegistryMap()
488     Вызывает InitializeAllRegistries(false)
491   Возвращает true
493 Возвращает false
```

<a id="sym-602345"></a>

## UDataRegistrySubsystem::IgnoreRegistryPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 496 · function

```
bool UDataRegistrySubsystem::IgnoreRegistryPath(const FSoftObjectPath & RegistryAssetPath)
```

AST · строки 496–510

```
498 Если (RegistryPathsToIgnore.AddUnique(RegistryAssetPath) != INDEX_NONE)
500   Вызывает RegistryPathsToLoad.Remove(RegistryAssetPath)
501   Если (bReadyForInitialization)
504     Вызывает RefreshRegistryMap()
507   Возвращает true
509 Возвращает false
```

<a id="sym-602346"></a>

## UDataRegistrySubsystem::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 512 · function

```
void UDataRegistrySubsystem::ResetRuntimeState()
```

AST · строки 512–522

```
514 Перебор — for (const FRegistryMapPair& RegistryPair : RegistryMap)
516   Объявляет — UDataRegistry* Registry = RegistryPair.Value;
517   Если (Registry && Registry->IsInitialized())
519     Вызывает Registry->ResetRuntimeState()
```

<a id="sym-602347"></a>

## UDataRegistrySubsystem::ReinitializeFromConfig

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 524 · function

```
void UDataRegistrySubsystem::ReinitializeFromConfig()
```

AST · строки 524–530

```
526 Если (bReadyForInitialization)
528   Вызывает LoadAllRegistries()
```

<a id="sym-602348"></a>

## UDataRegistrySubsystem::RegisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 532 · function

```
bool UDataRegistrySubsystem::RegisterSpecificAsset(FDataRegistryType RegistryType,FAssetData & AssetData,int32 AssetPriority)
```

AST · строки 532–578

```
534 Если (!IsConfigEnabled(true))
536   Возвращает false
540 Объявляет — TArray<FPreregisterAsset>* FoundPreregister = PreregisterAssetMap.Find(RegistryType);
542 Если (FoundPreregister)
544   Объявляет — FSoftObjectPath AssetPath = AssetData.ToSoftObjectPath();
545   Цикл — for (int32 i = 0; i < FoundPreregister->Num(); i++)
547     Если (AssetPath == (*FoundPreregister)[i].Key)
549       Записывает в (*FoundPreregister)[i].Value значение AssetPriority
550       Выходит из ближайшего цикла или switch — break;
555 Если (!RegistryType.IsValid())
557   Вызывает FlushDeferredRegistryLoad(false)
559   Объявляет — bool bMadeChange = false;
560   Перебор — for (const FRegistryMapPair& RegistryPair : RegistryMap)
562     Объявляет — UDataRegistry* Registry = RegistryPair.Value;
563     Если (Registry)
565       Обновляет bMadeChange операцией |= с Registry->DidRegisterAssetResultCauseChange(Registry->RegisterSpecificAsset(AssetData, AssetPriority))
568   Возвращает bMadeChange
571 Объявляет — UDataRegistry* FoundRegistry = GetRegistryForType(RegistryType);
572 Если (FoundRegistry)
574   Возвращает FoundRegistry->DidRegisterAssetResultCauseChange(FoundRegistry->RegisterSpecificAsset(AssetData, AssetPriority))
577 Возвращает false
```

<a id="sym-602349"></a>

## UDataRegistrySubsystem::UnregisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 580 · function

```
bool UDataRegistrySubsystem::UnregisterSpecificAsset(FDataRegistryType RegistryType,const FSoftObjectPath & AssetPath)
```

AST · строки 580–638

```
582 Если (!IsConfigEnabled(true))
584   Возвращает false
588 Объявляет — TArray<FPreregisterAsset>* FoundPreregister = PreregisterAssetMap.Find(RegistryType);
590 Если (FoundPreregister)
592   Цикл — for (int32 i = 0; i < FoundPreregister->Num(); i++)
594     Если (AssetPath == (*FoundPreregister)[i].Key)
596       Вызывает FoundPreregister->RemoveAt(i)
597       Выходит из ближайшего цикла или switch — break;
602 Объявляет — bool bMadeChange = false;
604 Если (!RegistryType.IsValid())
606   Перебор — for (const FRegistryMapPair& RegistryPair : RegistryMap)
608     Объявляет — UDataRegistry* Registry = RegistryPair.Value;
609     Если (Registry)
611       Обновляет bMadeChange операцией |= с Registry->UnregisterSpecificAsset(AssetPath)
615 Иначе
617   Объявляет — UDataRegistry* FoundRegistry = GetRegistryForType(RegistryType);
618   Если (FoundRegistry)
620     Записывает в bMadeChange значение FoundRegistry->UnregisterSpecificAsset(AssetPath)
624 Если (!bMadeChange)
627   Цикл — for (TObjectIterator<UDataRegistry> RegistryIterator; RegistryIterator; ++RegistryIterator)
629     Объявляет — UDataRegistry* FoundRegistry = *RegistryIterator;
630     Если (!FoundRegistry->IsInitialized() && (!RegistryType.IsValid() || FoundRegistry->GetRegistryType() == RegistryType))
632       Записывает в bMadeChange значение FoundRegistry->UnregisterSpecificAsset(AssetPath)
637 Возвращает bMadeChange
```

<a id="sym-602350"></a>

## UDataRegistrySubsystem::UnregisterAssetsWithPriority

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 640 · function

```
int32 UDataRegistrySubsystem::UnregisterAssetsWithPriority(FDataRegistryType RegistryType,int32 AssetPriority)
```

AST · строки 640–684

```
642 Объявляет — int32 NumberUnregistered = 0;
643 Если (!IsConfigEnabled(true))
645   Возвращает NumberUnregistered
649 Объявляет — TArray<FPreregisterAsset>* FoundPreregister = PreregisterAssetMap.Find(RegistryType);
651 Если (FoundPreregister)
653   Цикл — for (int32 i = 0; i < FoundPreregister->Num(); i++)
655     Если (AssetPriority == (*FoundPreregister)[i].Value)
657       Вызывает FoundPreregister->RemoveAt(i)
658       Операция — i--
663 Если (!RegistryType.IsValid())
665   Перебор — for (const FRegistryMapPair& RegistryPair : RegistryMap)
667     Объявляет — UDataRegistry* Registry = RegistryPair.Value;
668     Если (Registry)
670       Обновляет NumberUnregistered операцией += с Registry->UnregisterAssetsWithPriority(AssetPriority)
674 Иначе
676   Объявляет — UDataRegistry* FoundRegistry = GetRegistryForType(RegistryType);
677   Если (FoundRegistry)
679     Обновляет NumberUnregistered операцией += с FoundRegistry->UnregisterAssetsWithPriority(AssetPriority)
683 Возвращает NumberUnregistered
```

<a id="sym-602351"></a>

## UDataRegistrySubsystem::PreregisterSpecificAssets

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 686 · function

```
void UDataRegistrySubsystem::PreregisterSpecificAssets(const TMap<FDataRegistryType,TArray<FSoftObjectPath>> & AssetMap,int32 AssetPriority)
```

AST · строки 686–740

```
688 Если (!IsConfigEnabled(true))
690   Завершает вызов без значения
693 Объявляет — TSet<FName> ChangedTypeSet;
694 Перебор — for (const TPair<FDataRegistryType, TArray<FSoftObjectPath>>& TypePair : AssetMap)
697   Объявляет — TArray<FPreregisterAsset>& FoundPreregister = PreregisterAssetMap.FindOrAdd(TypePair.Key);
699   Перебор — for (const FSoftObjectPath& PathToAdd : TypePair.Value)
701     Объявляет — bool bFoundAsset = false;
702     Цикл — for (int32 i = 0; i < FoundPreregister.Num(); i++)
704       Если (PathToAdd == FoundPreregister[i].Key)
706         Записывает в bFoundAsset значение true
707         Если (AssetPriority != FoundPreregister[i].Value)
710           Записывает в FoundPreregister[i].Value значение AssetPriority
711           Вызывает ChangedTypeSet.Add(TypePair.Key.GetName())
713         Выходит из ближайшего цикла или switch — break;
717     Если (!bFoundAsset)
719       Вызывает FoundPreregister.Emplace(PathToAdd, AssetPriority)
720       Вызывает ChangedTypeSet.Add(TypePair.Key.GetName())
726 Если (bFullyInitialized)
728   Перебор — for (const FRegistryMapPair& RegistryPair : RegistryMap)
730     Если (ChangedTypeSet.Contains(NAME_None) || ChangedTypeSet.Contains(RegistryPair.Key))
732       Объявляет — UDataRegistry* Registry = RegistryPair.Value;
733       Если (Registry)
735         Вызывает ApplyPreregisterMap(Registry)
```

<a id="sym-602352"></a>

## UDataRegistrySubsystem::ApplyPreregisterMap

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 742 · function

```
void UDataRegistrySubsystem::ApplyPreregisterMap(UDataRegistry * Registry)
```

AST · строки 742–801

```
745 Объявляет — const UDataRegistrySettings* Settings = GetDefault<UDataRegistrySettings>();
746 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
747 Объявляет — TArray<FPreregisterAsset>* FoundPreregister = PreregisterAssetMap.Find(Registry->GetRegistryType());
749 Если (FoundPreregister)
751   Объявляет — const FTopLevelAssetPath ObjectClassPath(TEXT("/Script/CoreUObject"), TEXT("Object"));
752   Цикл — for (int32 i = 0; i < FoundPreregister->Num(); i++)
754     Объявляет — EDataRegistryRegisterAssetResult RegisterAssetResult = EDataRegistryRegisterAssetResult::NotRegistered;
755     Объявляет — bool bRegistered = false;
756     Объявляет — const FSoftObjectPath& AssetPath = (*FoundPreregister)[i].Key;
757     Объявляет — FAssetData AssetData;
758     Если (AssetManager.GetAssetDataForPath(AssetPath, AssetData))
760       Записывает в RegisterAssetResult значение Registry->RegisterSpecificAsset(AssetData, (*FoundPreregister)[i].Value)
762     Иначе
762       Если (Settings->CanIgnoreMissingAssetData())
765         Записывает в AssetData значение FAssetData(AssetPath.GetLongPackageName(), AssetPath.GetAssetPathString(), ObjectClassPath)
766         Записывает в RegisterAssetResult значение Registry->RegisterSpecificAsset(AssetData, (*FoundPreregister)[i].Value)
769     Если (RegisterAssetResult == EDataRegistryRegisterAssetResult::NotRegistered)
772       Вызывает UE_LOGF(LogDataRegistry, Warning, "ApplyPreregisterMap failed to register %ls with %ls, there needs to be a meta source that handles registered assets with matching data", *AssetPath.ToString(), *Registry->GetRegistryType().ToString())
774     Иначе
774       Если (RegisterAssetResult == EDataRegistryRegisterAssetResult::AssetAlreadyRegistered)
776         Вызывает UE_LOGF(LogDataRegistry, Verbose, "ApplyPreregisterMap did not register %ls with %ls, this asset was already registered with the data registry.", *AssetPath.ToString(), *Registry->GetRegistryType().ToString())
782 Записывает в FoundPreregister значение PreregisterAssetMap.Find(FDataRegistryType())
784 Если (FoundPreregister)
786   Цикл — for (int32 i = 0; i < FoundPreregister->Num(); i++)
788     Объявляет — const FSoftObjectPath& AssetPath = (*FoundPreregister)[i].Key;
789     Объявляет — FAssetData AssetData;
790     Если (AssetManager.GetAssetDataForPath(AssetPath, AssetData))
792       Вызывает Registry->RegisterSpecificAsset(AssetData, (*FoundPreregister)[i].Value)
794     Иначе
794       Если (Settings->CanIgnoreMissingAssetData())
797         Вызывает UE_LOGF(LogDataRegistry, Warning, "ApplyPreregisterMap failed to register %ls, Type must be specified if asset data is missing", *AssetPath.ToString())
```

<a id="sym-602353"></a>

## UDataRegistrySubsystem::GetCachedItemRaw

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 803 · function

```
FDataRegistryCacheGetResult UDataRegistrySubsystem::GetCachedItemRaw(const uint8 * & OutItemMemory,const UScriptStruct * & OutItemStruct,const FDataRegistryId & ItemId) const
```

AST · строки 803–813

```
805 Объявляет — const UDataRegistry* FoundRegistry = GetRegistryForType(ItemId.RegistryType);
806 Если (FoundRegistry)
808   Возвращает FoundRegistry->GetCachedItemRaw(OutItemMemory, OutItemStruct, ItemId)
810 Записывает в OutItemMemory значение nullptr
811 Записывает в OutItemStruct значение nullptr
812 Возвращает FDataRegistryCacheGetResult()
```

<a id="sym-602354"></a>

## UDataRegistrySubsystem::GetCachedItemRawFromLookup

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 815 · function

```
FDataRegistryCacheGetResult UDataRegistrySubsystem::GetCachedItemRawFromLookup(const uint8 * & OutItemMemory,const UScriptStruct * & OutItemStruct,const FDataRegistryId & ItemId,const FDataRegistryLookup & Lookup) const
```

AST · строки 815–825

```
817 Объявляет — const UDataRegistry* FoundRegistry = GetRegistryForType(ItemId.RegistryType);
818 Если (FoundRegistry)
820   Возвращает FoundRegistry->GetCachedItemRawFromLookup(OutItemMemory, OutItemStruct, ItemId, Lookup)
822 Записывает в OutItemMemory значение nullptr
823 Записывает в OutItemStruct значение nullptr
824 Возвращает FDataRegistryCacheGetResult()
```

<a id="sym-602355"></a>

## UDataRegistrySubsystem::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 827 · function

```
bool UDataRegistrySubsystem::AcquireItem(const FDataRegistryId & ItemId,FDataRegistryItemAcquiredCallback DelegateToCall) const
```

AST · строки 827–837

```
829 Объявляет — UDataRegistry* FoundRegistry = GetRegistryForType(ItemId.RegistryType);
831 Если (FoundRegistry)
833   Возвращает FoundRegistry->AcquireItem(ItemId, DelegateToCall)
836 Возвращает false
```

<a id="sym-602356"></a>

## UDataRegistrySubsystem::AcquireItemBP

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 839 · function

```
bool UDataRegistrySubsystem::AcquireItemBP(FDataRegistryId ItemId,FDataRegistryItemAcquiredBPCallback AcquireCallback)
```

AST · строки 839–854

```
841 Объявляет — UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
842 Вызывает check(SubSystem)
844 Если (!SubSystem->IsConfigEnabled(true))
846   Возвращает false
850 Возвращает SubSystem->AcquireItem(ItemId, FDataRegistryItemAcquiredCallback::CreateLambda([AcquireCallback](const FDataRegistryAcquireResult& Result) { AcquireCallback.ExecuteIfBound(Result.ItemId, Result.ResolvedLookup, Result.Status); }))
```

<a id="sym-602357"></a>

## UDataRegistrySubsystem::AcquireItemBP::__anond08a73ca0202

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 851 · function

```
UDataRegistrySubsystem::AcquireItemBP::__anond08a73ca0202(const FDataRegistryAcquireResult& Result)
```

Лямбда AST · строки 851–853

```
850 Захват лямбды — [AcquireCallback]
852 Вызывает AcquireCallback.ExecuteIfBound(Result.ItemId, Result.ResolvedLookup, Result.Status)
```

<a id="sym-602358"></a>

## UDataRegistrySubsystem::GetPossibleDataRegistryIdList

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 856 · function

```
void UDataRegistrySubsystem::GetPossibleDataRegistryIdList(FDataRegistryType RegistryType,TArray<FDataRegistryId> & OutIdList)
```

AST · строки 856–875

```
858 Вызывает OutIdList.Reset()
860 Объявляет — UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
861 Вызывает check(SubSystem)
863 Если (!SubSystem->IsConfigEnabled(true))
865   Завершает вызов без значения
868 Объявляет — UDataRegistry* FoundRegistry = SubSystem->GetRegistryForType(RegistryType);
870 Если (FoundRegistry)
873   Вызывает FoundRegistry->GetPossibleRegistryIds(OutIdList, false)
```

<a id="sym-602359"></a>

## UDataRegistrySubsystem::EvaluateDataRegistryCurve

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 877 · function

```
void UDataRegistrySubsystem::EvaluateDataRegistryCurve(FDataRegistryId ItemId,float InputValue,float DefaultValue,EDataRegistrySubsystemGetItemResult & OutResult,float & OutValue)
```

AST · строки 877–897

```
879 Объявляет — UDataRegistrySubsystem* SubSystem = UDataRegistrySubsystem::Get();
880 Вызывает check(SubSystem)
882 Если (!SubSystem->IsConfigEnabled(true))
884   Завершает вызов без значения
887 Объявляет — const FRealCurve* FoundCurve = nullptr;
888 Если (SubSystem->EvaluateCachedCurve(OutValue, FoundCurve, ItemId, InputValue, DefaultValue))
890   Записывает в OutResult значение EDataRegistrySubsystemGetItemResult::Found
892 Иначе
894   Записывает в OutResult значение EDataRegistrySubsystemGetItemResult::NotFound
895   Записывает в OutValue значение DefaultValue
```

<a id="sym-602360"></a>

## UDataRegistrySubsystem::EvaluateCachedCurve

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 899 · function

```
FDataRegistryCacheGetResult UDataRegistrySubsystem::EvaluateCachedCurve(float & OutValue,const FRealCurve * & OutCurve,FDataRegistryId ItemId,float InputValue,float DefaultValue) const
```

AST · строки 899–919

```
901 Объявляет — UDataRegistry* FoundRegistry = GetRegistryForType(ItemId.RegistryType);
902 Объявляет — FDataRegistryCacheGetResult CacheResult;
904 Если (FoundRegistry)
906   Записывает в CacheResult значение FoundRegistry->GetCachedCurveRaw(OutCurve, ItemId)
908   Если (CacheResult && OutCurve)
910     Записывает в OutValue значение OutCurve->Eval(InputValue, DefaultValue)
911     Возвращает CacheResult
916 Записывает в OutCurve значение nullptr
917 Записывает в OutValue значение DefaultValue
918 Возвращает CacheResult
```

<a id="sym-602361"></a>

## UDataRegistrySubsystem::IsValidDataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 921 · function

```
bool UDataRegistrySubsystem::IsValidDataRegistryType(FDataRegistryType DataRegistryType)
```

Возвращает результат DataRegistryType.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–924

```
923 Возвращает DataRegistryType.IsValid()
```

<a id="sym-602362"></a>

## UDataRegistrySubsystem::Conv_DataRegistryTypeToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 926 · function

```
FString UDataRegistrySubsystem::Conv_DataRegistryTypeToString(FDataRegistryType DataRegistryType)
```

Возвращает результат DataRegistryType.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–929

```
928 Возвращает DataRegistryType.ToString()
```

<a id="sym-602363"></a>

## UDataRegistrySubsystem::EqualEqual_DataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 931 · function

```
bool UDataRegistrySubsystem::EqualEqual_DataRegistryType(FDataRegistryType A,FDataRegistryType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 931–934

```
933 Возвращает A == B
```

<a id="sym-602364"></a>

## UDataRegistrySubsystem::NotEqual_DataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 936 · function

```
bool UDataRegistrySubsystem::NotEqual_DataRegistryType(FDataRegistryType A,FDataRegistryType B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 936–939

```
938 Возвращает A != B
```

<a id="sym-602365"></a>

## UDataRegistrySubsystem::IsValidDataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 941 · function

```
bool UDataRegistrySubsystem::IsValidDataRegistryId(FDataRegistryId DataRegistryId)
```

Возвращает результат DataRegistryId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–944

```
943 Возвращает DataRegistryId.IsValid()
```

<a id="sym-602366"></a>

## UDataRegistrySubsystem::Conv_DataRegistryIdToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 946 · function

```
FString UDataRegistrySubsystem::Conv_DataRegistryIdToString(FDataRegistryId DataRegistryId)
```

Возвращает результат DataRegistryId.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–949

```
948 Возвращает DataRegistryId.ToString()
```

<a id="sym-602367"></a>

## UDataRegistrySubsystem::EqualEqual_DataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 951 · function

```
bool UDataRegistrySubsystem::EqualEqual_DataRegistryId(FDataRegistryId A,FDataRegistryId B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 951–954

```
953 Возвращает A == B
```

<a id="sym-602368"></a>

## UDataRegistrySubsystem::NotEqual_DataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 956 · function

```
bool UDataRegistrySubsystem::NotEqual_DataRegistryId(FDataRegistryId A,FDataRegistryId B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 956–959

```
958 Возвращает A != B
```

<a id="sym-602369"></a>

## UDataRegistrySubsystem::PostEngineInit

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 961 · function

```
void UDataRegistrySubsystem::PostEngineInit()
```

AST · строки 961–964

```
963 Вызывает UGameplayTagsManager::Get().CallOrRegister_OnDoneAddingNativeTagsDelegate(FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UDataRegistrySubsystem::PostGameplayTags))
```

<a id="sym-602370"></a>

## UDataRegistrySubsystem::PostGameplayTags

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 966 · function

```
void UDataRegistrySubsystem::PostGameplayTags()
```

AST · строки 966–971

```
968 Вызывает check(UAssetManager::IsInitialized())
969 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
970 Вызывает AssetManager.CallOrRegister_OnCompletedInitialScan(FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UDataRegistrySubsystem::PostAssetManager))
```

<a id="sym-602371"></a>

## UDataRegistrySubsystem::PostAssetManager

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 973 · function

```
void UDataRegistrySubsystem::PostAssetManager()
```

AST · строки 973–989

```
976 Записывает в bReadyForInitialization значение true
978 Ветка препроцессора — #if WITH_EDITOR
979   Если (WantsDelayedDataRegistryLoadingUntilPIE())
981     Записывает в bReadyForInitialization значение false
982     Записывает в bLoadAllRegistriesOnNextPIE значение true
985 Если (bReadyForInitialization)
987   Вызывает LoadAllRegistries()
```

<a id="sym-602372"></a>

## UDataRegistrySubsystem::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 991 · function

```
void UDataRegistrySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 991–1009

```
993 Вызывает check(SingletonSubSystem == nullptr)
994 Записывает в SingletonSubSystem значение this
996 Вызывает Super::Initialize(Collection)
999 Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UDataRegistrySubsystem::PostEngineInit)
1001 Ветка препроцессора — #if WITH_EDITOR
1002   Если (GIsEditor)
1004     Вызывает FEditorDelegates::PreBeginPIE.AddUObject(this, &UDataRegistrySubsystem::PreBeginPIE)
1005     Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UDataRegistrySubsystem::EndPIE)
```

<a id="sym-602373"></a>

## UDataRegistrySubsystem::Deinitialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 1011 · function

```
void UDataRegistrySubsystem::Deinitialize()
```

AST · строки 1011–1026

```
1013 Вызывает check(SingletonSubSystem == this)
1015 Если (!GExitPurge)
1017   Вызывает DeinitializeAllRegistries()
1020 Записывает в bReadyForInitialization значение false
1021 Записывает в bFullyInitialized значение false
1023 Вызывает Super::Deinitialize()
1025 Записывает в SingletonSubSystem значение nullptr
```

<a id="sym-602374"></a>

## UDataRegistrySubsystem::AddReferencedObjects

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 1028 · function

```
void UDataRegistrySubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1028–1049

```
1030 Вызывает Super::AddReferencedObjects(InThis, Collector)
1032 Объявляет — UDataRegistrySubsystem* This = CastChecked<UDataRegistrySubsystem>(InThis);
1034 Если (GIsEditor)
1036   Перебор — for (FRegistryMapPair& RegistryPair : This->RegistryMap)
1039     Вызывает Collector.MarkWeakObjectReferenceForClearing(reinterpret_cast<UObject**>(&RegistryPair.Value), This)
1042 Иначе
1044   Перебор — for (FRegistryMapPair& RegistryPair : This->RegistryMap)
1046     Вызывает Collector.AddReferencedObject(RegistryPair.Value, This)
```

<a id="sym-602375"></a>

## UDataRegistrySubsystem::WantsDelayedDataRegistryLoadingUntilPIE

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 1053 · function

```
bool UDataRegistrySubsystem::WantsDelayedDataRegistryLoadingUntilPIE() const
```

AST · строки 1053–1056

```
1055 Возвращает GIsEditor && !IsRunningCommandlet() && GetDefault<UDataRegistrySettings>()->bDelayLoadingDataRegistriesUntilPIE
```

<a id="sym-602376"></a>

## UDataRegistrySubsystem::PreBeginPIE

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 1058 · function

```
void UDataRegistrySubsystem::PreBeginPIE(bool bStartSimulate)
```

AST · строки 1058–1067

```
1060 Вызывает FlushDeferredRegistryLoad(true)
1062 Если (IsConfigEnabled())
1064   Вызывает RefreshRegistryMap()
1065   Вызывает InitializeAllRegistries(true)
```

<a id="sym-602377"></a>

## UDataRegistrySubsystem::EndPIE

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 1069 · function

```
void UDataRegistrySubsystem::EndPIE(bool bStartSimulate)
```

AST · строки 1069–1075

```
1071 Если (IsConfigEnabled())
1073   Вызывает ResetRuntimeState()
```

<a id="sym-602378"></a>

## UDataRegistrySubsystem::FlushDeferredRegistryLoad

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 1078 · function

```
void UDataRegistrySubsystem::FlushDeferredRegistryLoad(bool bExpected) const
```

AST · строки 1078–1095

```
1080 Ветка препроцессора — #if WITH_EDITOR
1081   Если (bLoadAllRegistriesOnNextPIE)
1084     Объявляет — UDataRegistrySubsystem* MutableThis = const_cast<UDataRegistrySubsystem*>(this);
1085     Если (!bExpected)
1087       Вызывает UE_LOGF(LogDataRegistry, Warning, "Accessed data registry map before PIE. Loading on demand.")
1090     Записывает в MutableThis->bReadyForInitialization значение true
1091     Записывает в MutableThis->bLoadAllRegistriesOnNextPIE значение false
1092     Вызывает MutableThis->LoadAllRegistries()
```

<a id="sym-602379"></a>

## UDataRegistrySubsystem::DumpRegistryTypeSummary

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 1104 · function

```
void UDataRegistrySubsystem::DumpRegistryTypeSummary()
```

AST · строки 1104–1121

```
1106 Объявляет — UDataRegistrySubsystem* Subsystem = Get();
1108 Если (Subsystem)
1110   Вызывает UE_LOGF(LogDataRegistry, Log, "=========== DataRegistry Type Summary ===========")
1112   Объявляет — TArray<UDataRegistry*> AllRegistries;
1114   Вызывает Subsystem->GetAllRegistries(AllRegistries, true)
1116   Перебор — for (UDataRegistry* TypeInfo : AllRegistries)
1118     Вызывает UE_LOGF(LogDataRegistry, Log, "  %ls Struct: %ls", *TypeInfo->GetRegistryDescription().ToString(), *GetNameSafe(TypeInfo->GetItemStruct()))
```

<a id="sym-602380"></a>

## UDataRegistrySubsystem::DumpCachedItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistrySubsystem.cpp, строка 1129 · function

```
void UDataRegistrySubsystem::DumpCachedItems(const TArray<FString> & Args)
```

AST · строки 1129–1179

```
1131 Объявляет — UDataRegistrySubsystem* Subsystem = Get();
1133 Если (Subsystem)
1135   Если (Args.Num() < 1)
1137     Вызывает UE_LOGF(LogDataRegistry, Warning, "Too few arguments for DumpCachedItems. Include the registry type")
1138     Завершает вызов без значения
1141   Объявляет — FString RegistryTypeString = Args[0];
1142   Объявляет — bool bDumpValues = false;
1143   Если (Args.Num() > 1 && Args[1] == TEXT("All"))
1145     Записывает в bDumpValues значение true
1148   Объявляет — UDataRegistry* FoundRegistry = Subsystem->GetRegistryForType(FName(*RegistryTypeString));
1149   Если (!FoundRegistry)
1151     Вызывает UE_LOGF(LogDataRegistry, Warning, "Invalid registry type %ls", *RegistryTypeString)
1152     Завершает вызов без значения
1155   Объявляет — TMap<FDataRegistryId, const uint8*> CachedItems;
1156   Объявляет — const UScriptStruct* OutStruct = nullptr;
1157   Объявляет — FDataRegistryCacheGetResult Result = FoundRegistry->GetAllCachedItems(CachedItems, OutStruct);
1159   Если (Result.GetItemStatus() != EDataRegistryCacheGetStatus::NotFound)
1161     Вызывает UE_LOGF(LogDataRegistry, Log, "=========== DataRegistry %ls Cached Items ===========", *RegistryTypeString)
1163     Перебор — for (const TPair<FDataRegistryId, const uint8*>& Pair : CachedItems)
1165       Объявляет — FString ValueString;
1166       Если (bDumpValues && OutStruct && Pair.Value)
1168         Вызывает OutStruct->ExportText(ValueString, Pair.Value, nullptr, nullptr, PPF_None, nullptr)
1171       Вызывает UE_LOGF(LogDataRegistry, Warning, " %ls: %ls", *Pair.Key.ToString(), *ValueString)
1174   Иначе
1176     Вызывает UE_LOGF(LogDataRegistry, Warning, "No cached items found for %ls", *RegistryTypeString)
```

<a id="sym-602381"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogDataRegistry)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-602382"></a>

## FDataRegistryLookup::ToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 15 · function

```
FString FDataRegistryLookup::ToString() const
```

AST · строки 15–34

```
17 Объявляет — TStringBuilder<256> ReturnBuilder;
19 Объявляет — uint8 LookupIndex = 255;
20 Объявляет — FName ResolvedName;
21 Цикл — for (int32 i = 0; i < GetNum(); i++)
23   Вызывает GetEntry(LookupIndex, ResolvedName, i)
25   Если (ReturnBuilder.Len() > 0)
27     Операция — ReturnBuilder << TEXT(";")
30   Операция — ReturnBuilder << LookupIndex << TEXT(":") << ResolvedName.ToString()
33 Возвращает ReturnBuilder.ToString()
```

<a id="sym-602383"></a>

## FDataRegistryAcquireResult::UpdateAcquireStatus

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 36 · function

```
void FDataRegistryAcquireResult::UpdateAcquireStatus(EDataRegistryAcquireStatus & CurrentStatus,EDataRegistryAcquireStatus NewStatus)
```

AST · строки 36–43

```
39 Если (NewStatus > CurrentStatus)
41   Записывает в CurrentStatus значение NewStatus
```

<a id="sym-602384"></a>

## FDataRegistrySourceItemId::GetDebugString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 45 · function

```
FString FDataRegistrySourceItemId::GetDebugString() const
```

AST · строки 45–53

```
47 Объявляет — const UDataRegistrySource* ResolvedSource = CachedSource.Get();
48 Если (ItemId.IsValid() && ResolvedSource)
50   Возвращает FString::Printf(TEXT("%s|%s|%s"), *ItemId.ToString(), *ResolvedSource->GetDebugString(), *SourceResolvedName.ToString())
52 Возвращает FString()
```

<a id="sym-602385"></a>

## FDataRegistryRequestId::GetNewRequestId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 57 · function

```
FDataRegistryRequestId FDataRegistryRequestId::GetNewRequestId()
```

AST · строки 57–69

```
59 Объявляет — static FDataRegistryRequestId CurrentId;
61 Операция — CurrentId.RequestId++
63 Если (CurrentId.RequestId == InvalidId)
65   Операция — CurrentId.RequestId++
68 Возвращает CurrentId
```

<a id="sym-602386"></a>

## FCachedDataRegistryItem::GetRelevancy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 71 · function

```
float FCachedDataRegistryItem::GetRelevancy(const FDataRegistryCachePolicy & CachePolicy,float CurrentTime) const
```

AST · строки 71–93

```
73 Объявляет — float SecondsSinceAccess = CurrentTime - LastAccessTime;
74 Объявляет — bool bHasForceKeep = (CachePolicy.ForceKeepSeconds != 0.0f);
75 Объявляет — bool bHasForceRelease = (CachePolicy.ForceReleaseSeconds != 0.0f);
77 Если (bHasForceKeep && SecondsSinceAccess < CachePolicy.ForceKeepSeconds)
79   Возвращает 1.0f
81 Если (bHasForceRelease && SecondsSinceAccess > CachePolicy.ForceReleaseSeconds)
83   Возвращает -1.0f
86 Если (bHasForceKeep && bHasForceRelease)
89   Возвращает FMath::GetRangePct(CachePolicy.ForceReleaseSeconds, CachePolicy.ForceKeepSeconds, SecondsSinceAccess)
92 Возвращает 0.5f
```

<a id="sym-602387"></a>

## FCachedDataRegistryItem::GetItemStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 95 · function

```
const UScriptStruct * FCachedDataRegistryItem::GetItemStruct() const
```

AST · строки 95–102

```
97 Если (ItemSource.IsValid())
99   Возвращает ItemSource->GetItemStruct()
101 Возвращает nullptr
```

<a id="sym-602388"></a>

## FCachedDataRegistryItem::~FCachedDataRegistryItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 104 · function

```
FCachedDataRegistryItem::~FCachedDataRegistryItem()
```

Передаёт управление ClearItemMemory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает ClearItemMemory()
```

<a id="sym-602389"></a>

## FCachedDataRegistryItem::ClearItemMemory

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 109 · function

```
void FCachedDataRegistryItem::ClearItemMemory()
```

AST · строки 109–120

```
111 Если (ItemMemory)
113   Объявляет — const UScriptStruct* ItemStruct = GetItemStruct();
114   Если (ensure(ItemStruct))
116     Вызывает FreeItemMemory(ItemStruct, ItemMemory)
117     Записывает в ItemMemory значение nullptr
```

<a id="sym-602390"></a>

## FCachedDataRegistryItem::AllocateItemMemory

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 122 · function

```
uint8 * FCachedDataRegistryItem::AllocateItemMemory(const UScriptStruct * ItemStruct)
```

AST · строки 122–128

```
124 Вызывает check(ItemStruct)
125 Объявляет — uint8* ItemStructMemory = (uint8*)FMemory::Malloc(ItemStruct->GetStructureSize());
126 Вызывает ItemStruct->InitializeStruct(ItemStructMemory)
127 Возвращает ItemStructMemory
```

<a id="sym-602391"></a>

## FCachedDataRegistryItem::FreeItemMemory

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 130 · function

```
void FCachedDataRegistryItem::FreeItemMemory(const UScriptStruct * ItemStruct,uint8 * ItemMemory)
```

AST · строки 130–135

```
132 Вызывает check(ItemStruct && ItemMemory)
133 Вызывает ItemStruct->DestroyStruct(ItemMemory)
134 Вызывает FMemory::Free(ItemMemory)
```

<a id="sym-602392"></a>

## FDataRegistryCache::GetCacheEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 138 · function

```
FCachedDataRegistryItem * FDataRegistryCache::GetCacheEntry(const FDataRegistryLookup & Lookup)
```

AST · строки 138–148

```
140 Объявляет — TUniquePtr<FCachedDataRegistryItem>* FoundItem = LookupCache.Find(Lookup);
141 Если (FoundItem)
143   Вызывает check(*FoundItem)
144   Возвращает FoundItem->Get()
147 Возвращает nullptr
```

<a id="sym-602393"></a>

## FDataRegistryCache::GetOrCreateCacheEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 150 · function

```
FCachedDataRegistryItem & FDataRegistryCache::GetOrCreateCacheEntry(const FDataRegistryLookup & Lookup)
```

Границы Ctags · строки 150–163

```
152 Объявляет — TUniquePtr<FCachedDataRegistryItem>* FoundItem = LookupCache.Find(Lookup);
154 Если (FoundItem)
156   Вызывает check(*FoundItem)
157   Возвращает *FoundItem->Get()
160 Объявляет — TUniquePtr<FCachedDataRegistryItem> NewItem(new FCachedDataRegistryItem());
161 Записывает в NewItem->LookupKey значение Lookup
162 Возвращает *LookupCache.Add(Lookup, MoveTemp(NewItem))
```

<a id="sym-602394"></a>

## FDataRegistryCache::RemoveCacheEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 165 · function

```
bool FDataRegistryCache::RemoveCacheEntry(const FDataRegistryLookup & Lookup)
```

AST · строки 165–177

```
167 Объявляет — TUniquePtr<FCachedDataRegistryItem>* FoundItem = LookupCache.Find(Lookup);
169 Если (FoundItem)
171   Вызывает LookupCache.Remove(Lookup)
174   Возвращает true
176 Возвращает false
```

<a id="sym-602395"></a>

## FDataRegistryCache::GetBatchRequest

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 179 · function

```
FDataRegistryBatchRequest * FDataRegistryCache::GetBatchRequest(const FDataRegistryRequestId & RequestId)
```

AST · строки 179–189

```
181 Объявляет — TUniquePtr<FDataRegistryBatchRequest>* FoundItem = BatchRequests.Find(RequestId);
182 Если (FoundItem)
184   Вызывает check(*FoundItem)
185   Возвращает FoundItem->Get()
188 Возвращает nullptr
```

<a id="sym-602396"></a>

## FDataRegistryCache::CreateNewBatchRequest

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 191 · function

```
FDataRegistryBatchRequest & FDataRegistryCache::CreateNewBatchRequest()
```

Границы Ctags · строки 191–196

```
193 Объявляет — TUniquePtr<FDataRegistryBatchRequest> NewItem(new FDataRegistryBatchRequest());
194 Записывает в NewItem->RequestId значение FDataRegistryRequestId::GetNewRequestId()
195 Возвращает *BatchRequests.Add(NewItem->RequestId, MoveTemp(NewItem))
```

<a id="sym-602397"></a>

## FDataRegistryCache::RemoveBatchRequest

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 198 · function

```
bool FDataRegistryCache::RemoveBatchRequest(const FDataRegistryRequestId & RequestId)
```

AST · строки 198–209

```
200 Объявляет — TUniquePtr<FDataRegistryBatchRequest>* FoundItem = BatchRequests.Find(RequestId);
202 Если (FoundItem)
204   Вызывает BatchRequests.Remove(RequestId)
206   Возвращает true
208 Возвращает false
```

<a id="sym-602398"></a>

## FDataRegistryCache::ClearCache

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 211 · function

```
void FDataRegistryCache::ClearCache(bool bClearRequests)
```

AST · строки 211–219

```
213 Вызывает LookupCache.Reset()
215 Если (bClearRequests)
217   Вызывает BatchRequests.Reset()
```

<a id="sym-602399"></a>

## FDataRegistryResolverScope::FDataRegistryResolverScope

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 223 · function

```
FDataRegistryResolverScope::FDataRegistryResolverScope(FDataRegistryResolver & ScopeResolver)
```

AST · строки 223–229

```
224 Инициализирует — : AddedScopeResolver(&ScopeResolver)
227 Вызывает check(IsInGameThread())
228 Вызывает ResolverStack.Emplace(ScopeResolver)
```

<a id="sym-602400"></a>

## FDataRegistryResolverScope::FDataRegistryResolverScope

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 231 · function

```
FDataRegistryResolverScope::FDataRegistryResolverScope(const TSharedPtr<FDataRegistryResolver> & ScopeResolver)
```

AST · строки 231–237

```
232 Инициализирует — : AddedScopeResolver(ScopeResolver.Get())
235 Вызывает check(IsInGameThread() && ScopeResolver.IsValid())
236 Вызывает ResolverStack.Emplace(ScopeResolver)
```

<a id="sym-602401"></a>

## FDataRegistryResolverScope::~FDataRegistryResolverScope

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 239 · function

```
FDataRegistryResolverScope::~FDataRegistryResolverScope()
```

AST · строки 239–257

```
241 Если (ensureMsgf(!ResolverStack.IsEmpty() && (AddedScopeResolver == ResolverStack.Last().AsRawPtr), TEXT("FDataRegistryResolverScope has invalid stack depth at destroy! Unsafe to copy scope or add a global resolve while scope is active")))
243   Вызывает ResolverStack.Pop()
245 Иначе
248   Цикл — for (int32 i = ResolverStack.Num() - 1; i >= 0; --i)
250     Если (ResolverStack[i].AsRawPtr == AddedScopeResolver)
252       Вызывает ResolverStack.RemoveAt(i)
253       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-602402"></a>

## FDataRegistryResolverScope::RegisterGlobalResolver

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 259 · function

```
void FDataRegistryResolverScope::RegisterGlobalResolver(const TSharedPtr<FDataRegistryResolver> & ScopeResolver)
```

AST · строки 259–264

```
262 Вызывает check(IsInGameThread() && ScopeResolver.IsValid())
263 Вызывает ResolverStack.Add(ScopeResolver)
```

<a id="sym-602403"></a>

## FDataRegistryResolverScope::UnregisterGlobalResolver

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 266 · function

```
void FDataRegistryResolverScope::UnregisterGlobalResolver(const TSharedPtr<FDataRegistryResolver> & ScopeResolver)
```

AST · строки 266–273

```
268 Объявляет — const int32 RemovedIndex = ResolverStack.FindLastByPredicate([ScopeResolver](const FResolverStackEntry& Entry) { return Entry.AsSharedPtr == ScopeResolver; });
269 Если (ensureMsgf(RemovedIndex != INDEX_NONE, TEXT("FDataRegistryResolverScope::UnregisterGlobalResolver called with resolver that was never registered!")))
271   Вызывает ResolverStack.RemoveAt(RemovedIndex)
```

<a id="sym-602404"></a>

## FDataRegistryResolverScope::UnregisterGlobalResolver::__anonf2d870100102

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 268 · function

```
FDataRegistryResolverScope::UnregisterGlobalResolver::__anonf2d870100102(const FResolverStackEntry& Entry)
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — [ScopeResolver]
268 Возвращает Entry.AsSharedPtr == ScopeResolver
```

<a id="sym-602405"></a>

## FDataRegistryResolverScope::ResolveNameFromId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 275 · function

```
FDataRegistryResolver * FDataRegistryResolverScope::ResolveNameFromId(FName & OutResolvedName,const FDataRegistryId & ItemId,const class UDataRegistry * Registry,const class UDataRegistrySource * RegistrySource)
```

AST · строки 275–287

```
277 Цикл — for (int32 i = ResolverStack.Num() - 1; i >= 0; i--)
279   Объявляет — FResolverStackEntry& Entry = ResolverStack[i];
280   Если (Entry.AsRawPtr->ResolveIdToName(OutResolvedName, ItemId, Registry, RegistrySource))
282     Возвращает ResolverStack[i].AsRawPtr
286 Возвращает nullptr
```

<a id="sym-602406"></a>

## FDataRegistryResolverScope::IsStackVolatile

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 289 · function

```
bool FDataRegistryResolverScope::IsStackVolatile()
```

AST · строки 289–300

```
291 Цикл — for (int32 i = ResolverStack.Num() - 1; i >= 0; i--)
293   Если (ResolverStack[i].AsRawPtr->IsVolatile())
295     Возвращает true
299 Возвращает false
```

<a id="sym-602407"></a>

## UDataRegistrySettings::CanIgnoreMissingAssetData

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 302 · function

```
bool UDataRegistrySettings::CanIgnoreMissingAssetData() const
```

AST · строки 302–311

```
304 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
305   Если (bIgnoreMissingCookedAssetRegistryData)
307     Возвращает true
310 Возвращает false
```

<a id="sym-602408"></a>

## UDataRegistrySettings::PostEditChangeProperty

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypes.cpp, строка 315 · function

```
void UDataRegistrySettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 315–322

```
318 Если (UDataRegistrySubsystem* Subsystem = UDataRegistrySubsystem::Get())
320   Вызывает Subsystem->ReinitializeFromConfig()
```

<a id="sym-602409"></a>

## FCachedDataRegistryItem::~FCachedDataRegistryItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 47 · prototype

```
FCachedDataRegistryItem::~FCachedDataRegistryItem()
```

[Разбор связанной реализации](symbols-0603.md#sym-602388)

<a id="sym-602410"></a>

## FCachedDataRegistryItem::GetRelevancy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 77 · prototype

```
float FCachedDataRegistryItem::GetRelevancy(const FDataRegistryCachePolicy & CachePolicy,float CurrentTime) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602386)

Комментарий исходника

```
Returns a relevancy score based on time/future parameters. <= 0 means always drop, >= 1 means always keep
```

<a id="sym-602411"></a>

## FCachedDataRegistryItem::GetItemStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 80 · prototype

```
const UScriptStruct * FCachedDataRegistryItem::GetItemStruct() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602387)

Комментарий исходника

```
Returns the struct used for item memory
```

<a id="sym-602412"></a>

## FCachedDataRegistryItem::ClearItemMemory

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 83 · prototype

```
void FCachedDataRegistryItem::ClearItemMemory()
```

[Разбор связанной реализации](symbols-0603.md#sym-602389)

Комментарий исходника

```
Resets the item memory and nulls pointer
```

<a id="sym-602413"></a>

## FCachedDataRegistryItem::AllocateItemMemory

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 86 · prototype

```
uint8 * FCachedDataRegistryItem::AllocateItemMemory(const UScriptStruct * ItemStruct)
```

[Разбор связанной реализации](symbols-0603.md#sym-602390)

Комментарий исходника

```
Allocate struct that will eventually be stored in this cache
```

<a id="sym-602414"></a>

## FCachedDataRegistryItem::FreeItemMemory

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 89 · prototype

```
void FCachedDataRegistryItem::FreeItemMemory(const UScriptStruct * ItemStruct,uint8 * ItemMemory)
```

[Разбор связанной реализации](symbols-0603.md#sym-602391)

Комментарий исходника

```
Allocate struct that will eventually be stored in this cache
```

<a id="sym-602415"></a>

## FDataRegistryCache::GetCacheEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 105 · prototype

```
FCachedDataRegistryItem * FDataRegistryCache::GetCacheEntry(const FDataRegistryLookup & Lookup)
```

[Разбор связанной реализации](symbols-0603.md#sym-602392)

Комментарий исходника

```
Gets an active cache entry
```

<a id="sym-602416"></a>

## FDataRegistryCache::GetOrCreateCacheEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 108 · prototype

```
FCachedDataRegistryItem & FDataRegistryCache::GetOrCreateCacheEntry(const FDataRegistryLookup & Lookup)
```

[Разбор связанной реализации](symbols-0603.md#sym-602393)

Комментарий исходника

```
Get or create a cache entry
```

<a id="sym-602417"></a>

## FDataRegistryCache::RemoveCacheEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 111 · prototype

```
bool FDataRegistryCache::RemoveCacheEntry(const FDataRegistryLookup & Lookup)
```

[Разбор связанной реализации](symbols-0603.md#sym-602394)

Комментарий исходника

```
Deletes a cache entry
```

<a id="sym-602418"></a>

## FDataRegistryCache::GetBatchRequest

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 114 · prototype

```
FDataRegistryBatchRequest * FDataRegistryCache::GetBatchRequest(const FDataRegistryRequestId & RequestId)
```

[Разбор связанной реализации](symbols-0603.md#sym-602395)

Комментарий исходника

```
Gets an active request
```

<a id="sym-602419"></a>

## FDataRegistryCache::CreateNewBatchRequest

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 117 · prototype

```
FDataRegistryBatchRequest & FDataRegistryCache::CreateNewBatchRequest()
```

[Разбор связанной реализации](symbols-0603.md#sym-602396)

Комментарий исходника

```
Creates a new request with a new unique id
```

<a id="sym-602420"></a>

## FDataRegistryCache::RemoveBatchRequest

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 120 · prototype

```
bool FDataRegistryCache::RemoveBatchRequest(const FDataRegistryRequestId & RequestId)
```

[Разбор связанной реализации](symbols-0603.md#sym-602397)

Комментарий исходника

```
Deletes a cache entry
```

<a id="sym-602421"></a>

## FDataRegistryCache::ClearCache

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/DataRegistryTypesPrivate.h, строка 123 · prototype

```
void FDataRegistryCache::ClearCache(bool bClearRequests)
```

[Разбор связанной реализации](symbols-0603.md#sym-602398)

Комментарий исходника

```
Clears entire cache
```

<a id="sym-602422"></a>

## FSoftDataRegistryOrTable::FSoftDataRegistryOrTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 10 · function

```
FSoftDataRegistryOrTable::FSoftDataRegistryOrTable()
```

AST · строки 10–15

```
11 Инициализирует — : bUseDataRegistry(false) , Table(nullptr) , RegistryType(NAME_None)
14 Пустое тело функции.
```

<a id="sym-602423"></a>

## FSoftDataRegistryOrTable::FSoftDataRegistryOrTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 17 · function

```
FSoftDataRegistryOrTable::FSoftDataRegistryOrTable(const UDataTable * InDataTable,const FDataRegistryType & InRegistryType)
```

AST · строки 17–36

```
19 Если (InRegistryType != NAME_None)
21   Записывает в RegistryType значение InRegistryType
22   Записывает в Table значение nullptr
23   Записывает в bUseDataRegistry значение true
25 Иначе
25   Если (InDataTable)
27     Записывает в Table значение const_cast<UDataTable*>(InDataTable)
28     Записывает в bUseDataRegistry значение false
30   Иначе
32     Записывает в RegistryType значение NAME_None
33     Записывает в Table значение nullptr
34     Записывает в bUseDataRegistry значение false
```

<a id="sym-602424"></a>

## FSoftDataRegistryOrTable::Serialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 38 · function

```
bool FSoftDataRegistryOrTable::Serialize(FArchive & Ar)
```

AST · строки 38–56

```
40 Если (Ar.IsSaving() && Ar.IsPersistent())
42   Если (bUseDataRegistry)
45     Записывает в Table значение nullptr
47   Иначе
50     Записывает в RegistryType значение NAME_None
55 Возвращает false
```

<a id="sym-602425"></a>

## FSoftDataRegistryOrTable::SerializeFromMismatchedTag

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 58 · function

```
bool FSoftDataRegistryOrTable::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 58–96

```
61 Если (Tag.GetType().IsStruct(FDataRegistryType::StaticStruct()->GetFName()))
63   Объявляет — FDataRegistryType Reference;
64   Вызывает FDataRegistryType::StaticStruct()->SerializeItem(Slot, &Reference, nullptr)
65   Если (!Reference.GetName().IsNone())
67     Записывает в RegistryType значение Reference
68     Записывает в bUseDataRegistry значение true
69     Возвращает true
74 Если (Tag.Type == NAME_SoftObjectProperty)
76   Объявляет — FSoftObjectPtr OldProperty;
77   Операция — Slot << OldProperty
79   Записывает в bUseDataRegistry значение false
80   Записывает в Table значение OldProperty.ToSoftObjectPath()
82   Возвращает true
84 Иначе
84   Если (Tag.Type == NAME_ObjectProperty)
86     Объявляет — TObjectPtr<UDataTable> OldTable;
87     Операция — Slot << OldTable
89     Записывает в Table значение OldTable
90     Записывает в bUseDataRegistry значение false
92     Возвращает true
95 Возвращает false
```

<a id="sym-602426"></a>

## FSoftDataRegistryOrTable::IsLoaded

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 98 · function

```
bool FSoftDataRegistryOrTable::IsLoaded() const
```

AST · строки 98–101

```
100 Возвращает bUseDataRegistry || (!Table.IsNull() && !Table.IsPending())
```

<a id="sym-602427"></a>

## FSoftDataRegistryOrTable::LoadAsync

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 103 · function

```
void FSoftDataRegistryOrTable::LoadAsync(FStreamableDelegate DelegateToCall)
```

AST · строки 103–112

```
105 Если (bUseDataRegistry || !Table.IsPending())
107   Вызывает FStreamableHandle::ExecuteDelegate(DelegateToCall)
108   Завершает вызов без значения
111 Вызывает UAssetManager::Get().GetStreamableManager().RequestAsyncLoad(Table.ToSoftObjectPath(), DelegateToCall)
```

<a id="sym-602428"></a>

## FSoftDataRegistryOrTable::GetRegistryOrTableRow

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 114 · function

```
FDataRegistryOrTableRow FSoftDataRegistryOrTable::GetRegistryOrTableRow(FName RowName) const
```

AST · строки 114–128

```
116 Если (bUseDataRegistry)
119   Возвращает FDataRegistryOrTableRow(FDataRegistryId(RegistryType, RowName))
123 Объявляет — FDataTableRowHandle RowHandle;
124 Записывает в RowHandle.DataTable значение Table.Get()
125 Записывает в RowHandle.RowName значение RowName
127 Возвращает RowHandle
```

<a id="sym-602429"></a>

## FSoftDataRegistryOrTable::Matches

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 130 · function

```
bool FSoftDataRegistryOrTable::Matches(const UDataTable * InTable) const
```

AST · строки 130–133

```
132 Возвращает (!bUseDataRegistry && (InTable == Table))
```

<a id="sym-602430"></a>

## FSoftDataRegistryOrTable::Matches

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 135 · function

```
bool FSoftDataRegistryOrTable::Matches(const UDataRegistry * InRegistry) const
```

AST · строки 135–138

```
137 Возвращает (bUseDataRegistry && (InRegistry->GetRegistryType() == RegistryType.GetName()))
```

<a id="sym-602431"></a>

## FSoftDataRegistryOrTable::Matches

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 140 · function

```
bool FSoftDataRegistryOrTable::Matches(const FDataRegistryOrTableRow & RegistryOrTableId) const
```

AST · строки 140–148

```
142 Если (RegistryOrTableId.bUseDataRegistryId)
144   Возвращает Matches(RegistryOrTableId.GetDataRegistry())
147 Возвращает Matches(RegistryOrTableId.DataTableRow.DataTable)
```

<a id="sym-602432"></a>

## FSoftDataRegistryOrTable::IsValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 150 · function

```
bool FSoftDataRegistryOrTable::IsValid() const
```

AST · строки 150–158

```
152 Если (bUseDataRegistry)
154   Возвращает (RegistryType.IsValid())
157 Возвращает (!Table.IsNull())
```

<a id="sym-602433"></a>

## FSoftDataRegistryOrTable::GetDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 160 · function

```
const UDataRegistry * FSoftDataRegistryOrTable::GetDataRegistry() const
```

AST · строки 160–174

```
162 Если (!bUseDataRegistry)
164   Возвращает nullptr
167 Объявляет — UDataRegistrySubsystem* RegistrySystem = UDataRegistrySubsystem::Get();
168 Если (!ensure(RegistrySystem))
170   Возвращает nullptr
173 Возвращает RegistrySystem->GetRegistryForType(RegistryType)
```

<a id="sym-602434"></a>

## FSoftDataRegistryOrTable::GetStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 176 · function

```
const UScriptStruct * FSoftDataRegistryOrTable::GetStruct() const
```

AST · строки 176–196

```
178 Если (bUseDataRegistry)
180   Объявляет — const UDataRegistry* EventRegistry = GetDataRegistry();
181   Если (!EventRegistry)
183     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry found  Registry:%ls", __FUNCTION__, *RegistryType.GetName().ToString())
184     Возвращает nullptr
187   Возвращает EventRegistry->GetItemStruct()
190 Если (UDataTable* TablePtr = Table.LoadSynchronous())
192   Возвращает TablePtr->GetRowStruct()
195 Возвращает nullptr
```

<a id="sym-602435"></a>

## FDataRegistryOrTableRow::SerializeFromMismatchedTag

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 198 · function

```
bool FDataRegistryOrTableRow::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 198–215

```
200 Объявляет — static const FLazyName DataTableRowHandleName("DataTableRowHandle");
201 Если (Tag.GetType().IsStruct(DataTableRowHandleName))
204   Объявляет — FDataTableRowHandle OldHandle;
205   Вызывает FDataTableRowHandle::StaticStruct()->SerializeItem(Slot, &OldHandle, nullptr)
208   Записывает в bUseDataRegistryId значение false
209   Записывает в DataTableRow значение OldHandle
211   Возвращает true
214 Возвращает false
```

<a id="sym-602436"></a>

## FDataRegistryOrTableRow::GetStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 217 · function

```
const UScriptStruct * FDataRegistryOrTableRow::GetStruct() const
```

AST · строки 217–237

```
219 Если (bUseDataRegistryId)
221   Объявляет — const UDataRegistry* EventRegistry = GetDataRegistry();
222   Если (!EventRegistry)
224     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry found  Registry:%ls", __FUNCTION__, *DataRegistryId.RegistryType.GetName().ToString())
225     Возвращает nullptr
228   Возвращает EventRegistry->GetItemStruct()
231 Если (DataTableRow.DataTable)
233   Возвращает DataTableRow.DataTable->GetRowStruct()
236 Возвращает nullptr
```

<a id="sym-602437"></a>

## FDataRegistryOrTableRow::FDataRegistryOrTableRow

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 239 · function

```
FDataRegistryOrTableRow::FDataRegistryOrTableRow()
```

AST · строки 239–242

```
240 Инициализирует — : bUseDataRegistryId(false)
241 Пустое тело функции.
```

<a id="sym-602438"></a>

## FDataRegistryOrTableRow::FDataRegistryOrTableRow

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 244 · function

```
FDataRegistryOrTableRow::FDataRegistryOrTableRow(const FDataTableRowHandle & RowHandle)
```

AST · строки 244–248

```
245 Инициализирует — : bUseDataRegistryId(false) , DataTableRow(RowHandle)
247 Пустое тело функции.
```

<a id="sym-602439"></a>

## FDataRegistryOrTableRow::FDataRegistryOrTableRow

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 250 · function

```
FDataRegistryOrTableRow::FDataRegistryOrTableRow(const FDataRegistryId & RegistryId)
```

AST · строки 250–254

```
251 Инициализирует — : bUseDataRegistryId(true) , DataRegistryId(RegistryId)
253 Пустое тело функции.
```

<a id="sym-602440"></a>

## FDataRegistryOrTableRow::ToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 256 · function

```
FString FDataRegistryOrTableRow::ToString() const
```

AST · строки 256–264

```
258 Если (bUseDataRegistryId)
260   Возвращает DataRegistryId.ToString()
263 Возвращает DataTableRow.ToDebugString()
```

<a id="sym-602441"></a>

## FDataRegistryOrTableRow::GetItemName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 266 · function

```
FName FDataRegistryOrTableRow::GetItemName() const
```

AST · строки 266–274

```
268 Если (bUseDataRegistryId)
270   Возвращает DataRegistryId.ItemName
273 Возвращает DataTableRow.RowName
```

<a id="sym-602442"></a>

## FDataRegistryOrTableRow::GetDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 276 · function

```
const UDataRegistry * FDataRegistryOrTableRow::GetDataRegistry() const
```

AST · строки 276–290

```
278 Если (!bUseDataRegistryId)
280   Возвращает nullptr
283 Объявляет — UDataRegistrySubsystem* RegistrySystem = UDataRegistrySubsystem::Get();
284 Если (!ensure(RegistrySystem))
286   Возвращает nullptr
289 Возвращает RegistrySystem->GetRegistryForType(DataRegistryId.RegistryType)
```

<a id="sym-602443"></a>

## FDataRegistryOrTableRow::IsValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Private/SoftDataRegistryOrTable.cpp, строка 292 · function

```
bool FDataRegistryOrTableRow::IsValid() const
```

AST · строки 292–295

```
294 Возвращает bUseDataRegistryId ? DataRegistryId.IsValid() : !DataTableRow.IsNull()
```

<a id="sym-602444"></a>

## UDataRegistry::UDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 29 · prototype

```
UE_API UDataRegistry::UDataRegistry()
```

[Разбор связанной реализации](symbols-0603.md#sym-602173)

<a id="sym-602445"></a>

## UDataRegistry::~UDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 30 · prototype

```
UE_API UDataRegistry::~UDataRegistry()
```

[Разбор связанной реализации](symbols-0603.md#sym-602174)

<a id="sym-602446"></a>

## UDataRegistry::GetItemStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 33 · prototype

```
UE_API const UScriptStruct * UDataRegistry::GetItemStruct() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602176)

Комментарий исходника

```
Returns the struct used by this registry, everything returned will be this or a subclass
```

<a id="sym-602447"></a>

## UDataRegistry::DoesItemStructMatchFilter

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 36 · prototype

```
UE_API bool UDataRegistry::DoesItemStructMatchFilter(FName FilterStructName) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602177)

Комментарий исходника

```
Returns true if this registry struct inherits from a particular named struct
```

<a id="sym-602448"></a>

## UDataRegistry::GetIdFormat

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 39 · prototype

```
UE_API const FDataRegistryIdFormat & UDataRegistry::GetIdFormat() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602178)

Комментарий исходника

```
Gets the formatting for this Id
```

<a id="sym-602449"></a>

## UDataRegistry::GetRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 42 · prototype

```
UE_API const FName UDataRegistry::GetRegistryType() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602179)

Комментарий исходника

```
Returns the name for type exposed by this registry
```

<a id="sym-602450"></a>

## UDataRegistry::GetRegistryDescription

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 45 · prototype

```
UE_API FText UDataRegistry::GetRegistryDescription() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602180)

Комментарий исходника

```
Gets a human readable summary of registry, for UI usage
```

<a id="sym-602451"></a>

## UDataRegistry::IsInitialized

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 48 · prototype

```
UE_API bool UDataRegistry::IsInitialized() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602181)

Комментарий исходника

```
Returns true if this state has been initialized for use
```

<a id="sym-602452"></a>

## UDataRegistry::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 51 · prototype

```
UE_API bool UDataRegistry::Initialize()
```

[Разбор связанной реализации](symbols-0603.md#sym-602182)

Комментарий исходника

```
Initialize for requests, called when subsystem starts up and should return true on success
```

<a id="sym-602453"></a>

## UDataRegistry::Deinitialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 54 · prototype

```
UE_API void UDataRegistry::Deinitialize()
```

[Разбор связанной реализации](symbols-0603.md#sym-602183)

Комментарий исходника

```
Disable access and restore to state before initialization, won't do anything if not initialized
```

<a id="sym-602454"></a>

## UDataRegistry::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 57 · prototype

```
UE_API void UDataRegistry::ResetRuntimeState()
```

[Разбор связанной реализации](symbols-0603.md#sym-602184)

Комментарий исходника

```
Reset caches and state because gameplay finished due to PIE shutting down or the game registering a return to main menu, but stay initialized for future use
```

<a id="sym-602455"></a>

## UDataRegistry::MarkRuntimeDirty

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 60 · prototype

```
UE_API void UDataRegistry::MarkRuntimeDirty()
```

[Разбор связанной реализации](symbols-0603.md#sym-602185)

Комментарий исходника

```
Marks this registry for needing a runtime refresh at next opportunity
```

<a id="sym-602456"></a>

## UDataRegistry::RuntimeRefreshIfNeeded

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 63 · prototype

```
UE_API void UDataRegistry::RuntimeRefreshIfNeeded()
```

[Разбор связанной реализации](symbols-0603.md#sym-602186)

Комментарий исходника

```
Conditionally refresh the runtime state if needed
```

<a id="sym-602457"></a>

## UDataRegistry::RegisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 69 · prototype

```
UE_API EDataRegistryRegisterAssetResult UDataRegistry::RegisterSpecificAsset(const FAssetData & AssetData,int32 AssetPriority=0)
```

[Разбор связанной реализации](symbols-0603.md#sym-602187)

Комментарий исходника

```
Attempt to register a specified asset with a source, returns an EDataRegistryRegisterAssetResult, indicating whether the asset was registered or not. Can be used to update priority for existing asset as well 
@return An EDataRegistryRegisterAssetResult that indicates if the asset Was Registered, whether it failed to register, or did not register because the asset was already registered.
```

<a id="sym-602458"></a>

## UDataRegistry::DidRegisterAssetResultCauseChange

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 72 · prototype

```
UE_API bool UDataRegistry::DidRegisterAssetResultCauseChange(EDataRegistryRegisterAssetResult RegisterAssetStatus) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602188)

Комментарий исходника

```
Use this to confirm that a DataRegistryRegisterAssetResult caused a change to the Data Registry. Virtual so that different registries can decide what may cause a change.
```

<a id="sym-602459"></a>

## UDataRegistry::UnregisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 75 · prototype

```
UE_API bool UDataRegistry::UnregisterSpecificAsset(const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-0603.md#sym-602189)

Комментарий исходника

```
Removes references to a specific asset, returns bool if it was removed
```

<a id="sym-602460"></a>

## UDataRegistry::UnregisterAssetsWithPriority

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 78 · prototype

```
UE_API int32 UDataRegistry::UnregisterAssetsWithPriority(int32 AssetPriority)
```

[Разбор связанной реализации](symbols-0603.md#sym-602190)

Комментарий исходника

```
Unregisters all previously registered assets in a specific registry with a specific priority, can be used as a batch reset. Returns number of assets unregistered
```

<a id="sym-602461"></a>

## UDataRegistry::GetLowestAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 81 · prototype

```
UE_API EDataRegistryAvailability UDataRegistry::GetLowestAvailability() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602191)

Комментарий исходника

```
Returns the worst availability for anything stored in this registry, if this is Precached then this registry is a wrapper around already loaded data
```

<a id="sym-602462"></a>

## UDataRegistry::GetRuntimeCachePolicy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 84 · prototype

```
UE_API const FDataRegistryCachePolicy & UDataRegistry::GetRuntimeCachePolicy() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602192)

Комментарий исходника

```
Gets the current general cache policy
```

<a id="sym-602463"></a>

## UDataRegistry::SetRuntimeCachePolicy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 87 · prototype

```
UE_API void UDataRegistry::SetRuntimeCachePolicy(const FDataRegistryCachePolicy & NewPolicy)
```

[Разбор связанной реализации](symbols-0603.md#sym-602193)

Комментарий исходника

```
Sets the current cache policy, could cause items to get released
```

<a id="sym-602464"></a>

## UDataRegistry::ApplyCachePolicy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 90 · prototype

```
UE_API void UDataRegistry::ApplyCachePolicy()
```

[Разбор связанной реализации](symbols-0603.md#sym-602194)

Комментарий исходника

```
Applies the cache policy, is called regularly but can be manually executed
```

<a id="sym-602465"></a>

## UDataRegistry::IsCacheGetResultValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 93 · prototype

```
UE_API bool UDataRegistry::IsCacheGetResultValid(FDataRegistryCacheGetResult Result) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602196)

Комментарий исходника

```
Checks if a previous cached get is still valid
```

<a id="sym-602466"></a>

## UDataRegistry::GetCacheResultVersion

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 96 · prototype

```
UE_API FDataRegistryCacheGetResult UDataRegistry::GetCacheResultVersion() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602197)

Комментарий исходника

```
Returns the current cache version for a successful get, may change depending on stack-specific resolve settings
```

<a id="sym-602467"></a>

## UDataRegistry::InvalidateCacheVersion

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 99 · prototype

```
UE_API void UDataRegistry::InvalidateCacheVersion()
```

[Разбор связанной реализации](symbols-0603.md#sym-602198)

Комментарий исходника

```
Bump the cache version from some external event like game-specific file loading
```

<a id="sym-602468"></a>

## UDataRegistry::OnCacheVersionInvalidated

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 102 · prototype

```
UE_API FDataRegistryCacheVersionCallback & UDataRegistry::OnCacheVersionInvalidated()
```

[Разбор связанной реализации](symbols-0603.md#sym-602199)

Комментарий исходника

```
Accesses the delegate called when cache version changes
```

<a id="sym-602469"></a>

## UDataRegistry::ResolveDataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 105 · prototype

```
UE_API bool UDataRegistry::ResolveDataRegistryId(FDataRegistryLookup & OutLookup,const FDataRegistryId & ItemId,const uint8 ** PrecachedDataPtr=nullptr) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602200)

Комментарий исходника

```
Resolves an item id into a specific source and unique id, this can remap the names using game-specific rules. PrecachedDataPtr will be set if it is precached by another system
```

<a id="sym-602470"></a>

## UDataRegistry::GetPossibleRegistryIds

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 108 · prototype

```
UE_API void UDataRegistry::GetPossibleRegistryIds(TArray<FDataRegistryId> & OutRegistryIds,bool bSortForDisplay=true) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602201)

Комментарий исходника

```
Fills in a list of all item ids provided by this registry, sorted for display
```

<a id="sym-602471"></a>

## UDataRegistry::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 111 · prototype

```
UE_API bool UDataRegistry::AcquireItem(const FDataRegistryId & ItemId,FDataRegistryItemAcquiredCallback DelegateToCall)
```

[Разбор связанной реализации](symbols-0603.md#sym-602208)

Комментарий исходника

```
Start an async request for a single item
```

<a id="sym-602472"></a>

## UDataRegistry::BatchAcquireItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 114 · prototype

```
UE_API bool UDataRegistry::BatchAcquireItems(const TArray<FDataRegistryId> & ItemIds,FDataRegistryBatchAcquireCallback DelegateToCall)
```

[Разбор связанной реализации](symbols-0603.md#sym-602209)

Комментарий исходника

```
Start an async request for multiple items
```

<a id="sym-602473"></a>

## UDataRegistry::GetCachedItemRawFromLookup

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 117 · prototype

```
UE_API FDataRegistryCacheGetResult UDataRegistry::GetCachedItemRawFromLookup(const uint8 * & OutItemMemory,const UScriptStruct * & OutItemStruct,const FDataRegistryId & ItemId,const FDataRegistryLookup & Lookup) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602211)

Комментарий исходника

```
Finds the cached item using a resolved lookup, this can be useful after a load has happened to ensure you get the exact item requested
```

<a id="sym-602474"></a>

## UDataRegistry::GetCachedItemRaw

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 120 · prototype

```
UE_API FDataRegistryCacheGetResult UDataRegistry::GetCachedItemRaw(const uint8 * & OutItemMemory,const UScriptStruct * & OutItemStruct,const FDataRegistryId & ItemId) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602212)

Комментарий исходника

```
Returns the raw cached data and struct type, useful for generic C++ calls
```

<a id="sym-602475"></a>

## UDataRegistry::GetCachedCurveRaw

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 123 · prototype

```
UE_API FDataRegistryCacheGetResult UDataRegistry::GetCachedCurveRaw(const FRealCurve * & OutCurve,const FDataRegistryId & ItemId) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602213)

Комментарий исходника

```
Curve wrapper for get function
```

<a id="sym-602476"></a>

## UDataRegistry::LookupSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 126 · prototype

```
UE_API UDataRegistrySource * UDataRegistry::LookupSource(FName & OutResolvedName,const FDataRegistryLookup & Lookup,int32 LookupIndex) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602214)

Комментарий исходника

```
Find the source associated with a lookup index
```

<a id="sym-602477"></a>

## UDataRegistry::GetCachedItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 130 · function

```
const T * UDataRegistry::GetCachedItem(const FDataRegistryId & ItemId) const
```

AST · строки 130–146

```
132 Объявляет — const uint8* TempItemMemory = nullptr;
133 Объявляет — const UScriptStruct* TempItemStuct = nullptr;
135 Если (GetCachedItemRaw(TempItemMemory, TempItemStuct, ItemId))
137   Если (!ensureMsgf(TempItemStuct->IsChildOf(T::StaticStruct()), TEXT("Can't cast data item of type %s to %s! Code should check type before calling GetCachedDataRegistryItem"), *TempItemStuct->GetName(), *T::StaticStruct()->GetName()))
139     Возвращает nullptr
142   Возвращает reinterpret_cast<const T*>(TempItemMemory)
145 Возвращает nullptr
```

<a id="sym-602478"></a>

## UDataRegistry::ForEachCachedItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 150 · function

```
void UDataRegistry::ForEachCachedItem(const FString & ContextString,TFunctionRef<void (const FName & Name,const T & Item)> Predicate) const
```

AST · строки 150–176

```
152 Объявляет — TMap<FDataRegistryId, const uint8*> CachedItemMap;
153 Объявляет — const UScriptStruct* ItemTypeStruct = nullptr;
155 Объявляет — const FDataRegistryCacheGetResult Result = GetAllCachedItems(CachedItemMap, ItemTypeStruct);
156 Если (!Result.WasFound())
158   Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry Data found (%ls)  Registry:%ls", __FUNCTION__, *ContextString, *RegistryType.ToString())
159   Завершает вызов без значения
162 Если (ItemTypeStruct == nullptr || !ItemTypeStruct->IsChildOf(T::StaticStruct()))
164   Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] Registry has incorrect row type (%ls)  Registry:%ls", __FUNCTION__, *ContextString, *RegistryType.ToString())
165   Завершает вызов без значения
168 Перебор — for (TPair<FDataRegistryId, const uint8*>& CachedItem : CachedItemMap)
170   Объявляет — const T* Item = reinterpret_cast<const T*>(CachedItem.Value);
171   Если (Item)
173     Вызывает Predicate(CachedItem.Key.ItemName, *Item)
```

<a id="sym-602479"></a>

## UDataRegistry::GetAllItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 180 · function

```
void UDataRegistry::GetAllItems(const TCHAR * ContextString,TArray<const T * > & Items) const
```

AST · строки 180–203

```
182 Объявляет — TMap<FDataRegistryId, const uint8*> CachedItemMap;
183 Объявляет — const UScriptStruct* ItemTypeStruct = nullptr;
185 Объявляет — const FDataRegistryCacheGetResult Result = GetAllCachedItems(CachedItemMap, ItemTypeStruct);
186 Если (!Result.WasFound())
188   Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry Data found (%ls)  Registry:%ls", __FUNCTION__, ContextString, *RegistryType.ToString())
189   Завершает вызов без значения
192 Если (ItemTypeStruct == nullptr || !ItemTypeStruct->IsChildOf(T::StaticStruct()))
194   Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] Registry has incorrect row type (%ls)  Registry:%ls", __FUNCTION__, ContextString, *RegistryType.ToString())
195   Завершает вызов без значения
198 Перебор — for (TPair<FDataRegistryId, const uint8*>& CachedItem : CachedItemMap)
200   Объявляет — const T* Item = reinterpret_cast<const T*>(CachedItem.Value);
201   Вызывает Items.Add(Item)
```

<a id="sym-602480"></a>

## UDataRegistry::GetItemNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 206 · prototype

```
UE_API void UDataRegistry::GetItemNames(TArray<FName> & ItemNames) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602215)

Комментарий исходника

```
Method to get all item names in teh registry
```

<a id="sym-602481"></a>

## UDataRegistry::GetAllCachedItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 212 · prototype

```
UE_API FDataRegistryCacheGetResult UDataRegistry::GetAllCachedItems(TMap<FDataRegistryId,const uint8 * > & OutItemMap,const UScriptStruct * & OutItemStruct) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602216)

Комментарий исходника

```
Fills in a map with all cached (and precached) ids and items for fast iteration. 
This will use the current resolve context so may not always be valid, and multiple ids can map to the same raw pointer
```

<a id="sym-602482"></a>

## UDataRegistry::GetDataSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 215 · function

```
const TArray<TObjectPtr<UDataRegistrySource>> & UDataRegistry::GetDataSources() const
```

Границы Ctags · строки 215–215

```
215 Возвращает DataSources
```

<a id="sym-602483"></a>

## UDataRegistry::GetRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 218 · function

```
const TArray<TObjectPtr<UDataRegistrySource>> & UDataRegistry::GetRuntimeSources() const
```

Границы Ctags · строки 218–218

```
218 Возвращает RuntimeSources
```

<a id="sym-602484"></a>

## UDataRegistry::GetChildRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 223 · prototype

```
UE_API void UDataRegistry::GetChildRuntimeSources(UDataRegistrySource * ParentSource,TArray<UDataRegistrySource * > & ChildSources) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602217)

Комментарий исходника

```
Gets list of child runtime sources created by passed in source, in order registered
```

<a id="sym-602485"></a>

## UDataRegistry::GetSourceIndex

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 226 · prototype

```
UE_API int32 UDataRegistry::GetSourceIndex(const UDataRegistrySource * Source,bool bUseRuntimeSources=true) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602218)

Комментарий исходника

```
Returns the index of a source in the source list
```

<a id="sym-602486"></a>

## UDataRegistry::HandleAcquireResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 229 · prototype

```
UE_API void UDataRegistry::HandleAcquireResult(const FDataRegistrySourceAcquireRequest & Request,EDataRegistryAcquireStatus Status,uint8 * ItemMemory,UDataRegistrySource * Source)
```

[Разбор связанной реализации](symbols-0603.md#sym-602230)

Комментарий исходника

```
Call to indicate that a item is available, will insert into cache
```

<a id="sym-602487"></a>

## UDataRegistry::GetTimerManager

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 232 · prototype

```
UE_API class FTimerManager * UDataRegistry::GetTimerManager()
```

[Разбор связанной реализации](symbols-0603.md#sym-602231)

Комментарий исходника

```
Returns a timer manager that is safe to use for asset loading actions. This will either be the editor or game instance one, or null during very early startup
```

<a id="sym-602488"></a>

## UDataRegistry::GetCurrentTime

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 235 · prototype

```
UE_API float UDataRegistry::GetCurrentTime()
```

[Разбор связанной реализации](symbols-0603.md#sym-602220)

Комментарий исходника

```
Gets the current time
```

<a id="sym-602489"></a>

## UDataRegistry::PostEditChangeProperty

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 238 · prototype

```
UE_API void UDataRegistry::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0603.md#sym-602203)

<a id="sym-602490"></a>

## UDataRegistry::PostRename

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 239 · prototype

```
UE_API void UDataRegistry::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602204)

<a id="sym-602491"></a>

## UDataRegistry::EditorRefreshRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 242 · prototype

```
UE_API void UDataRegistry::EditorRefreshRegistry()
```

[Разбор связанной реализации](symbols-0603.md#sym-602205)

Комментарий исходника

```
Validate and refresh registration
```

<a id="sym-602492"></a>

## UDataRegistry::GetAllSourceItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 245 · prototype

```
UE_API void UDataRegistry::GetAllSourceItems(TArray<FDataRegistrySourceItemId> & OutSourceItems) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602206)

Комментарий исходника

```
Returns all source ids for editor display
```

<a id="sym-602493"></a>

## UDataRegistry::BatchAcquireSourceItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 248 · prototype

```
UE_API bool UDataRegistry::BatchAcquireSourceItems(TArray<FDataRegistrySourceItemId> & SourceItems,FDataRegistryBatchAcquireCallback DelegateToCall)
```

[Разбор связанной реализации](symbols-0603.md#sym-602207)

Комментарий исходника

```
Request a list of source items
```

<a id="sym-602494"></a>

## UDataRegistry::RefreshRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 289 · prototype

```
UE_API void UDataRegistry::RefreshRuntimeSources()
```

[Разбор связанной реализации](symbols-0603.md#sym-602219)

Комментарий исходника

```
Refresh the RuntimeSources list
```

<a id="sym-602495"></a>

## UDataRegistry::TimerUpdate

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 292 · prototype

```
UE_API void UDataRegistry::TimerUpdate()
```

Комментарий исходника

```
Called on timer tick when initialized
```

<a id="sym-602496"></a>

## UDataRegistry::MapIdToResolvedName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 295 · prototype

```
UE_API FName UDataRegistry::MapIdToResolvedName(const FDataRegistryId & ItemId,const UDataRegistrySource * RegistrySource) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602222)

Комментарий исходника

```
Maps from a type:name pair to a per-source resolved name, default just returns the name
```

<a id="sym-602497"></a>

## UDataRegistry::AddAllIdsForResolvedName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 298 · prototype

```
UE_API void UDataRegistry::AddAllIdsForResolvedName(TSet<FDataRegistryId> & PossibleIds,const FName & ResolvedName,const UDataRegistrySource * RegistrySource) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602223)

Комментарий исходника

```
Adds all possible source ids for resolved name to set, regardless of request context, default just uses the name
```

<a id="sym-602498"></a>

## UDataRegistry::FindCachedData

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 301 · prototype

```
UE_API const FCachedDataRegistryItem * UDataRegistry::FindCachedData(const FDataRegistryId & ItemId,const uint8 ** PrecachedDataPtr=nullptr) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602224)

Комментарий исходника

```
Returns internal cached data or raw memory ptr for precached data
```

<a id="sym-602499"></a>

## UDataRegistry::HandleCacheEntryState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 304 · prototype

```
UE_API void UDataRegistry::HandleCacheEntryState(const FDataRegistryLookup & Lookup,FCachedDataRegistryItem & CachedEntry)
```

[Разбор связанной реализации](symbols-0603.md#sym-602225)

Комментарий исходника

```
Advances state machine for a cached entry
```

<a id="sym-602500"></a>

## UDataRegistry::HandleAcquireCallbacks

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 307 · prototype

```
UE_API void UDataRegistry::HandleAcquireCallbacks(const FDataRegistryLookup & Lookup,FCachedDataRegistryItem & CachedEntry)
```

[Разбор связанной реализации](symbols-0603.md#sym-602226)

Комментарий исходника

```
Handle sending completion/error callbacks
```

<a id="sym-602501"></a>

## UDataRegistry::UpdateBatchRequest

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 310 · prototype

```
UE_API void UDataRegistry::UpdateBatchRequest(const FDataRegistryRequestId & RequestId,const FDataRegistryAcquireResult & Result)
```

[Разбор связанной реализации](symbols-0603.md#sym-602227)

Комментарий исходника

```
Check on any batch requests that need processing, if filter is empty will process all
```

<a id="sym-602502"></a>

## UDataRegistry::DelayedHandleSuccessCallbacks

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 313 · prototype

```
UE_API void UDataRegistry::DelayedHandleSuccessCallbacks(FDataRegistryLookup Lookup)
```

[Разбор связанной реализации](symbols-0603.md#sym-602228)

Комментарий исходника

```
Frame-delayed callback to call success for already loaded items
```

<a id="sym-602503"></a>

## UDataRegistry::AcquireItemInternal

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 316 · prototype

```
UE_API bool UDataRegistry::AcquireItemInternal(const FDataRegistryId & ItemId,const FDataRegistryLookup & Lookup,FDataRegistryItemAcquiredCallback DelegateToCall,const FDataRegistryRequestId & BatchRequestId)
```

[Разбор связанной реализации](symbols-0603.md#sym-602210)

Комментарий исходника

```
Start an async request
```

<a id="sym-602504"></a>

## UDataRegistry::BeginDestroy

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 320 · prototype

```
UE_API void UDataRegistry::BeginDestroy()
```

[Разбор связанной реализации](symbols-0603.md#sym-602175)

Комментарий исходника

```
Overrides
```

<a id="sym-602505"></a>

## UDataRegistry::AddReferencedObjects

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistry.h, строка 321 · prototype

```
UE_API void UDataRegistry::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0603.md#sym-602229)

<a id="sym-602506"></a>

## FDataRegistryType::FDataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 42 · function

```
FDataRegistryType::FDataRegistryType()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-602507"></a>

## FDataRegistryType::FDataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 43 · function

```
FDataRegistryType::FDataRegistryType(FName InName)
```

AST · строки 43–43

```
43 Инициализирует — : Name(InName)
43 Пустое тело функции.
```

<a id="sym-602508"></a>

## FDataRegistryType::FDataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 44 · function

```
FDataRegistryType::FDataRegistryType(EName InName)
```

AST · строки 44–44

```
44 Инициализирует — : Name(FName(InName))
44 Пустое тело функции.
```

<a id="sym-602509"></a>

## FDataRegistryType::FDataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 45 · function

```
FDataRegistryType::FDataRegistryType(const WIDECHAR * InName)
```

AST · строки 45–45

```
45 Инициализирует — : Name(FName(InName))
45 Пустое тело функции.
```

<a id="sym-602510"></a>

## FDataRegistryType::FDataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 46 · function

```
FDataRegistryType::FDataRegistryType(const ANSICHAR * InName)
```

AST · строки 46–46

```
46 Инициализирует — : Name(FName(InName))
46 Пустое тело функции.
```

<a id="sym-602511"></a>

## FDataRegistryType::operator FName&

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 49 · function

```
FDataRegistryType::operator FName&()
```

Границы Ctags · строки 49–49

```
49 Возвращает Name
```

<a id="sym-602512"></a>

## FDataRegistryType::operator const FName&

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 50 · function

```
FDataRegistryType::operator const FName&() const
```

Границы Ctags · строки 50–50

```
50 Возвращает Name
```

<a id="sym-602513"></a>

## FDataRegistryType::GetName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 53 · function

```
FName FDataRegistryType::GetName() const
```

AST · строки 53–56

```
55 Возвращает Name
```

<a id="sym-602514"></a>

## FDataRegistryType::operator ==

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 58 · function

```
bool FDataRegistryType::operator ==(const FDataRegistryType & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 58–61

```
60 Возвращает Name == Other.Name
```

<a id="sym-602515"></a>

## FDataRegistryType::operator !=

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 63 · function

```
bool FDataRegistryType::operator !=(const FDataRegistryType & Other) const
```

Результат определяет оператор != для левого операнда Name и правого операнда Other.Name.

AST · строки 63–66

```
65 Возвращает Name != Other.Name
```

<a id="sym-602516"></a>

## FDataRegistryType::IsValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 69 · function

```
bool FDataRegistryType::IsValid() const
```

Результат определяет оператор != для левого операнда Name и правого операнда NAME_None.

AST · строки 69–72

```
71 Возвращает Name != NAME_None
```

<a id="sym-602517"></a>

## FDataRegistryType::ToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 75 · function

```
FString FDataRegistryType::ToString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Name.ToString()
```

<a id="sym-602518"></a>

## FDataRegistryType::ExportTextItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 81 · prototype

```
bool FDataRegistryType::ExportTextItem(FString & ValueStr,FDataRegistryType const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602232)

Комментарий исходника

```
UStruct Overrides
```

<a id="sym-602519"></a>

## FDataRegistryType::ImportTextItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 82 · prototype

```
bool FDataRegistryType::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-0603.md#sym-602233)

<a id="sym-602520"></a>

## FDataRegistryType::SerializeFromMismatchedTag

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 83 · prototype

```
bool FDataRegistryType::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0603.md#sym-602234)

<a id="sym-602521"></a>

## GetTypeHash

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 85 · function

```
uint32 GetTypeHash(const FDataRegistryType & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает GetTypeHash(Key.Name)
```

<a id="sym-602522"></a>

## FDataRegistryId::FDataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 127 · function

```
FDataRegistryId::FDataRegistryId()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-602523"></a>

## FDataRegistryId::FDataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 130 · function

```
FDataRegistryId::FDataRegistryId(const FName & InRegistryType,const FName & InItemName)
```

AST · строки 130–133

```
131 Инициализирует — : RegistryType(InRegistryType) , ItemName(InItemName)
133 Пустое тело функции.
```

<a id="sym-602524"></a>

## FDataRegistryId::FDataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 136 · function

```
FDataRegistryId::FDataRegistryId(const FString & TypeAndName)
```

AST · строки 136–138

```
137 Инициализирует — : FDataRegistryId(ParseTypeAndName(TypeAndName))
138 Пустое тело функции.
```

<a id="sym-602525"></a>

## FDataRegistryId::IsValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 141 · function

```
bool FDataRegistryId::IsValid() const
```

AST · строки 141–144

```
143 Возвращает RegistryType != NAME_None && ItemName != NAME_None
```

<a id="sym-602526"></a>

## FDataRegistryId::ToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 147 · prototype

```
FString FDataRegistryId::ToString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602239)

Комментарий исходника

```
Returns string version of this identifier in Type:Name format
```

<a id="sym-602527"></a>

## FDataRegistryId::ToText

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 150 · prototype

```
FText FDataRegistryId::ToText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602240)

Комментарий исходника

```
Returns Text description of string
```

<a id="sym-602528"></a>

## FDataRegistryId::operator ==

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 152 · function

```
bool FDataRegistryId::operator ==(const FDataRegistryId & Other) const
```

AST · строки 152–155

```
154 Возвращает RegistryType == Other.RegistryType && ItemName == Other.ItemName
```

<a id="sym-602529"></a>

## FDataRegistryId::operator !=

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 157 · function

```
bool FDataRegistryId::operator !=(const FDataRegistryId & Other) const
```

AST · строки 157–160

```
159 Возвращает RegistryType != Other.RegistryType || ItemName != Other.ItemName
```

<a id="sym-602530"></a>

## FDataRegistryId::ParseTypeAndName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 164 · function

```
FDataRegistryId FDataRegistryId::ParseTypeAndName(const TCHAR * TypeAndName,uint32 Len)
```

AST · строки 164–177

```
166 Цикл — for (uint32 Idx = 0; Idx < Len; ++Idx)
168   Если (TypeAndName[Idx] == ':')
170     Объявляет — FName Type(Idx, TypeAndName);
171     Объявляет — FName Name(Len - Idx - 1, TypeAndName + Idx + 1);
172     Возвращает FDataRegistryId(Type, Name)
176 Возвращает FDataRegistryId()
```

<a id="sym-602531"></a>

## FDataRegistryId::ParseTypeAndName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 179 · function

```
FDataRegistryId FDataRegistryId::ParseTypeAndName(FName TypeAndName)
```

AST · строки 179–184

```
181 Объявляет — TCHAR Str[FName::StringBufferSize];
182 Объявляет — uint32 Len = TypeAndName.ToString(Str);
183 Возвращает ParseTypeAndName(Str, Len)
```

<a id="sym-602532"></a>

## FDataRegistryId::ParseTypeAndName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 186 · function

```
FDataRegistryId FDataRegistryId::ParseTypeAndName(const FString & TypeAndName)
```

AST · строки 186–189

```
188 Возвращает ParseTypeAndName(*TypeAndName, static_cast<uint32>(TypeAndName.Len()))
```

<a id="sym-602533"></a>

## FDataRegistryId::ExportTextItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 193 · prototype

```
bool FDataRegistryId::ExportTextItem(FString & ValueStr,FDataRegistryId const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602235)

Комментарий исходника

```
UStruct Overrides
```

<a id="sym-602534"></a>

## FDataRegistryId::ImportTextItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 194 · prototype

```
bool FDataRegistryId::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-0603.md#sym-602236)

<a id="sym-602535"></a>

## FDataRegistryId::SerializeFromMismatchedTag

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 195 · prototype

```
bool FDataRegistryId::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0603.md#sym-602237)

<a id="sym-602536"></a>

## FDataRegistryId::PostSerialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 196 · prototype

```
void FDataRegistryId::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0603.md#sym-602238)

<a id="sym-602537"></a>

## GetTypeHash

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryId.h, строка 198 · function

```
uint32 GetTypeHash(const FDataRegistryId & Key)
```

AST · строки 198–205

```
200 Объявляет — uint32 Hash = 0;
202 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.RegistryType))
203 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ItemName))
204 Возвращает Hash
```

<a id="sym-602538"></a>

## FDataRegistryModule::Get

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryModule.h, строка 20 · function

```
FDataRegistryModule & FDataRegistryModule::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FDataRegistryModule& Singleton = FModuleManager::LoadModuleChecked< FDataRegistryModule >("DataRegistry");
23 Возвращает Singleton
```

<a id="sym-602539"></a>

## FDataRegistryModule::IsAvailable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryModule.h, строка 31 · function

```
bool FDataRegistryModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded( "FDataRegistryModule" )
```

<a id="sym-602540"></a>

## UDataRegistrySettings::CanIgnoreMissingAssetData

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySettings.h, строка 41 · prototype

```
UE_API bool UDataRegistrySettings::CanIgnoreMissingAssetData() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602407)

Комментарий исходника

```
Return true if we are allowed to ignore missing asset registry data based on settings and build
```

<a id="sym-602541"></a>

## UDataRegistrySettings::PostEditChangeProperty

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySettings.h, строка 44 · prototype

```
UE_API void UDataRegistrySettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0603.md#sym-602408)

<a id="sym-602542"></a>

## UDataRegistrySource::GetRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 26 · prototype

```
UE_API const UDataRegistry * UDataRegistrySource::GetRegistry() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602241)

Комментарий исходника

```
The outer for this should always be a Registry
```

<a id="sym-602543"></a>

## UDataRegistrySource::GetRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 27 · prototype

```
UE_API UDataRegistry * UDataRegistrySource::GetRegistry()
```

[Разбор связанной реализации](symbols-0603.md#sym-602242)

<a id="sym-602544"></a>

## UDataRegistrySource::GetItemStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 30 · prototype

```
UE_API const UScriptStruct * UDataRegistrySource::GetItemStruct() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602243)

Комментарий исходника

```
Gets structure from parent registry
```

<a id="sym-602545"></a>

## UDataRegistrySource::GetSourceAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 33 · prototype

```
UE_API EDataRegistryAvailability UDataRegistrySource::GetSourceAvailability() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602244)

Комментарий исходника

```
Returns how available this data is generally
```

<a id="sym-602546"></a>

## UDataRegistrySource::GetItemAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 36 · prototype

```
UE_API EDataRegistryAvailability UDataRegistrySource::GetItemAvailability(const FName & ResolvedName,const uint8 ** PrecachedDataPtr) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602245)

Комментарий исходника

```
Returns availability of individual item, also get raw memory address if available
```

<a id="sym-602547"></a>

## UDataRegistrySource::GetResolvedNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 39 · prototype

```
UE_API void UDataRegistrySource::GetResolvedNames(TArray<FName> & Names) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602246)

Комментарий исходника

```
Fills in set of all names provided by this source
```

<a id="sym-602548"></a>

## UDataRegistrySource::IsInitialized

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 42 · prototype

```
UE_API bool UDataRegistrySource::IsInitialized() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602247)

Комментарий исходника

```
Returns true if this state has been initialized for use
```

<a id="sym-602549"></a>

## UDataRegistrySource::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 45 · prototype

```
UE_API bool UDataRegistrySource::Initialize()
```

[Разбор связанной реализации](symbols-0603.md#sym-602248)

Комментарий исходника

```
Called on editor-defined sources to initialize this source so it is ready to take requests
```

<a id="sym-602550"></a>

## UDataRegistrySource::Deinitialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 48 · prototype

```
UE_API void UDataRegistrySource::Deinitialize()
```

[Разбор связанной реализации](symbols-0603.md#sym-602249)

Комментарий исходника

```
Called on editor-defined sources to disable access and restore to state before initialization, won't do anything if not initialized
```

<a id="sym-602551"></a>

## UDataRegistrySource::RefreshRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 51 · prototype

```
UE_API void UDataRegistrySource::RefreshRuntimeSources()
```

[Разбор связанной реализации](symbols-0603.md#sym-602250)

Комментарий исходника

```
Called to regenerate runtime sources if needed, won't do anything for simple sources
```

<a id="sym-602552"></a>

## UDataRegistrySource::AddRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 54 · prototype

```
UE_API void UDataRegistrySource::AddRuntimeSources(TArray<UDataRegistrySource * > & OutRuntimeSources)
```

[Разбор связанной реализации](symbols-0603.md#sym-602264)

Комментарий исходника

```
Gets the list of runtime sources that should be registered for this source, will either be itself or a list of children
```

<a id="sym-602553"></a>

## UDataRegistrySource::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 57 · prototype

```
UE_API void UDataRegistrySource::ResetRuntimeState()
```

[Разбор связанной реализации](symbols-0603.md#sym-602251)

Комментарий исходника

```
Called on runtime sources to reset caches and related state because game has ended or registry settings have changed
```

<a id="sym-602554"></a>

## UDataRegistrySource::TimerUpdate

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 60 · prototype

```
UE_API void UDataRegistrySource::TimerUpdate(float CurrentTime,float TimerUpdateFrequency)
```

[Разбор связанной реализации](symbols-0603.md#sym-602252)

Комментарий исходника

```
Called by owning source as periodic update, can release resources or refresh connections
```

<a id="sym-602555"></a>

## UDataRegistrySource::HandleAcquireResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 63 · prototype

```
UE_API void UDataRegistrySource::HandleAcquireResult(const FDataRegistrySourceAcquireRequest & Request,EDataRegistryAcquireStatus Status,uint8 * ItemMemory)
```

[Разбор связанной реализации](symbols-0603.md#sym-602253)

Комментарий исходника

```
Call to indicate that a item is available, will insert into cache
```

<a id="sym-602556"></a>

## UDataRegistrySource::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 66 · prototype

```
UE_API bool UDataRegistrySource::AcquireItem(FDataRegistrySourceAcquireRequest && Request)
```

[Разбор связанной реализации](symbols-0603.md#sym-602254)

Комментарий исходника

```
Call to start an acquire request
```

<a id="sym-602557"></a>

## UDataRegistrySource::GetDebugString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 69 · prototype

```
UE_API FString UDataRegistrySource::GetDebugString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602255)

Комментарий исходника

```
Return a useful debug name for this source
```

<a id="sym-602558"></a>

## UDataRegistrySource::GetSourceAssetPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 72 · prototype

```
UE_API FSoftObjectPath UDataRegistrySource::GetSourceAssetPath() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602256)

Комментарий исходника

```
Returns the path to the underlying source asset (data table, curve table, etc.) if there is one
```

<a id="sym-602559"></a>

## UDataRegistrySource::IsTransientSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 75 · prototype

```
UE_API bool UDataRegistrySource::IsTransientSource() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602257)

Комментарий исходника

```
Returns true if this is a runtime-only source
```

<a id="sym-602560"></a>

## UDataRegistrySource::ResetTransientSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 78 · prototype

```
UE_API bool UDataRegistrySource::ResetTransientSource()
```

[Разбор связанной реализации](symbols-0603.md#sym-602258)

Комментарий исходника

```
Resets transient source so it can be correctly garbage collected
```

<a id="sym-602561"></a>

## UDataRegistrySource::GetOriginalSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 81 · prototype

```
UE_API UDataRegistrySource * UDataRegistrySource::GetOriginalSource()
```

[Разбор связанной реализации](symbols-0603.md#sym-602259)

Комментарий исходника

```
Returns the editor-defined source, which is either this or the parent source
```

<a id="sym-602562"></a>

## UDataRegistrySource::IsSpecificAssetRegistered

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 84 · prototype

```
UE_API bool UDataRegistrySource::IsSpecificAssetRegistered(const FSoftObjectPath & AssetPath) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602260)

Комментарий исходника

```
Returns true if this asset is already registered with this source
```

<a id="sym-602563"></a>

## UDataRegistrySource::RegisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 90 · prototype

```
UE_API EDataRegistryRegisterAssetResult UDataRegistrySource::RegisterSpecificAsset(const FAssetData & AssetData,int32 AssetPriority=0)
```

[Разбор связанной реализации](symbols-0603.md#sym-602261)

Комментарий исходника

```
Attempt to register a specified asset with a source, returns an EDataRegistryRegisterAssetResult, indicating whether the asset was registered or not. Can be used to update priority for existing asset as well
@return An EDataRegistryRegisterAssetResult that indicates if the asset Was Registered, whether it failed to register, or did not register because the asset was already registered.
```

<a id="sym-602564"></a>

## UDataRegistrySource::UnregisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 93 · prototype

```
UE_API bool UDataRegistrySource::UnregisterSpecificAsset(const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-0603.md#sym-602262)

Комментарий исходника

```
Removes references to a specific asset, returns bool if it was removed
```

<a id="sym-602565"></a>

## UDataRegistrySource::UnregisterAssetsWithPriority

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 96 · prototype

```
UE_API int32 UDataRegistrySource::UnregisterAssetsWithPriority(int32 AssetPriority)
```

[Разбор связанной реализации](symbols-0603.md#sym-602263)

Комментарий исходника

```
Unregisters all previously registered assets in a specific registry with a specific priority, can be used as a batch reset. Returns number of assets unregistered
```

<a id="sym-602566"></a>

## UDataRegistrySource::EditorRefreshSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 100 · prototype

```
UE_API void UDataRegistrySource::EditorRefreshSource()
```

[Разбор связанной реализации](symbols-0603.md#sym-602267)

Комментарий исходника

```
Called on editor-defined states to check to check a source is still valid after major changes
```

<a id="sym-602567"></a>

## UDataRegistrySource::PostEditChangeProperty

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 102 · prototype

```
UE_API void UDataRegistrySource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0603.md#sym-602266)

<a id="sym-602568"></a>

## UDataRegistrySource::CreateTransientSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 107 · prototype

```
UE_API UDataRegistrySource * UDataRegistrySource::CreateTransientSource(TSubclassOf<UDataRegistrySource> SourceClass)
```

[Разбор связанной реализации](symbols-0603.md#sym-602265)

Комментарий исходника

```
Creates a new runtime source, but does not register it yet
```

<a id="sym-602569"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 134 · prototype

```
ENUM_CLASS_FLAGS(EMetaDataRegistrySourceAssetUsage)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-602570"></a>

## UMetaDataRegistrySource::GetChildSourceClass

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 144 · prototype

```
UE_API TSubclassOf<UDataRegistrySource> UMetaDataRegistrySource::GetChildSourceClass() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602268)

Комментарий исходника

```
Returns what subclass of source to use for children, must be overridden!
```

<a id="sym-602571"></a>

## UMetaDataRegistrySource::SetDataForChild

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 147 · prototype

```
UE_API bool UMetaDataRegistrySource::SetDataForChild(FName SourceName,UDataRegistrySource * ChildSource)
```

[Разбор связанной реализации](symbols-0603.md#sym-602269)

Комментарий исходника

```
Fills in new or existing child source for specific name, must be overridden!
```

<a id="sym-602572"></a>

## UMetaDataRegistrySource::DetermineRuntimeNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 150 · prototype

```
UE_API void UMetaDataRegistrySource::DetermineRuntimeNames(TArray<FName> & OutRuntimeNames)
```

[Разбор связанной реализации](symbols-0603.md#sym-602270)

Комментарий исходника

```
Fills in list of desired runtime names, must be overridden!
```

<a id="sym-602573"></a>

## UMetaDataRegistrySource::DoesAssetPassFilter

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 153 · prototype

```
UE_API bool UMetaDataRegistrySource::DoesAssetPassFilter(const FAssetData & AssetData,bool bNewRegisteredAsset)
```

[Разбор связанной реализации](symbols-0603.md#sym-602271)

Комментарий исходника

```
Returns true if this asset data passes the filter for this meta source, bNewRegisteredAsset is true if it comes from a RegisterSpecificAsset call and needs extra path checking
```

<a id="sym-602574"></a>

## UMetaDataRegistrySource::RefreshRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 156 · prototype

```
UE_API void UMetaDataRegistrySource::RefreshRuntimeSources()
```

[Разбор связанной реализации](symbols-0603.md#sym-602272)

Комментарий исходника

```
Source Interface
```

<a id="sym-602575"></a>

## UMetaDataRegistrySource::AddRuntimeSources

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 157 · prototype

```
UE_API void UMetaDataRegistrySource::AddRuntimeSources(TArray<UDataRegistrySource * > & OutRuntimeSources)
```

[Разбор связанной реализации](symbols-0603.md#sym-602273)

<a id="sym-602576"></a>

## UMetaDataRegistrySource::IsSpecificAssetRegistered

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 158 · prototype

```
UE_API bool UMetaDataRegistrySource::IsSpecificAssetRegistered(const FSoftObjectPath & AssetPath) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602274)

<a id="sym-602577"></a>

## UMetaDataRegistrySource::RegisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 159 · prototype

```
UE_API EDataRegistryRegisterAssetResult UMetaDataRegistrySource::RegisterSpecificAsset(const FAssetData & AssetData,int32 AssetPriority)
```

[Разбор связанной реализации](symbols-0603.md#sym-602275)

<a id="sym-602578"></a>

## UMetaDataRegistrySource::UnregisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 160 · prototype

```
UE_API bool UMetaDataRegistrySource::UnregisterSpecificAsset(const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-0603.md#sym-602276)

<a id="sym-602579"></a>

## UMetaDataRegistrySource::UnregisterAssetsWithPriority

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 161 · prototype

```
UE_API int32 UMetaDataRegistrySource::UnregisterAssetsWithPriority(int32 AssetPriority)
```

[Разбор связанной реализации](symbols-0603.md#sym-602277)

<a id="sym-602580"></a>

## UMetaDataRegistrySource::OnNewAssetSearchRoot

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 174 · prototype

```
UE_API void UMetaDataRegistrySource::OnNewAssetSearchRoot(const FString & SearchRoot)
```

[Разбор связанной реализации](symbols-0603.md#sym-602278)

Комментарий исходника

```
Callback registered when an asset search root as been added post launch
```

<a id="sym-602581"></a>

## UMetaDataRegistrySource::SortRegisteredAssets

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource.h, строка 177 · prototype

```
UE_API void UMetaDataRegistrySource::SortRegisteredAssets()
```

[Разбор связанной реализации](symbols-0603.md#sym-602279)

Комментарий исходника

```
Sort assets, default order is by priority then array order
```

<a id="sym-602582"></a>

## UDataRegistrySource_CurveTable::SetSourceTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 29 · prototype

```
UE_API void UDataRegistrySource_CurveTable::SetSourceTable(const TSoftObjectPtr<UCurveTable> & InSourceTable,const FDataRegistrySource_DataTableRules & InTableRules)
```

[Разбор связанной реализации](symbols-0603.md#sym-602281)

Комментарий исходника

```
Update source table and rules, meant to be called from a meta source
```

<a id="sym-602583"></a>

## UDataRegistrySource_CurveTable::SetCachedTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 53 · prototype

```
UE_API void UDataRegistrySource_CurveTable::SetCachedTable(bool bForceLoad=false)
```

[Разбор связанной реализации](symbols-0603.md#sym-602282)

Комментарий исходника

```
Tells it to set CachedTable if possible
```

<a id="sym-602584"></a>

## UDataRegistrySource_CurveTable::ClearCachedTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 56 · prototype

```
UE_API void UDataRegistrySource_CurveTable::ClearCachedTable()
```

[Разбор связанной реализации](symbols-0603.md#sym-602283)

Комментарий исходника

```
Clears cached table pointer so it can be GCd
```

<a id="sym-602585"></a>

## UDataRegistrySource_CurveTable::HandlePendingAcquires

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 59 · prototype

```
UE_API void UDataRegistrySource_CurveTable::HandlePendingAcquires()
```

[Разбор связанной реализации](symbols-0603.md#sym-602294)

Комментарий исходника

```
Tells it to go through each pending acquire
```

<a id="sym-602586"></a>

## UDataRegistrySource_CurveTable::OnTableLoaded

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 62 · prototype

```
UE_API void UDataRegistrySource_CurveTable::OnTableLoaded()
```

[Разбор связанной реализации](symbols-0603.md#sym-602295)

Комментарий исходника

```
Callback after table loads
```

<a id="sym-602587"></a>

## UDataRegistrySource_CurveTable::GetSourceAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 66 · prototype

```
UE_API EDataRegistryAvailability UDataRegistrySource_CurveTable::GetSourceAvailability() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602285)

Комментарий исходника

```
Source interface
```

<a id="sym-602588"></a>

## UDataRegistrySource_CurveTable::GetItemAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 67 · prototype

```
UE_API EDataRegistryAvailability UDataRegistrySource_CurveTable::GetItemAvailability(const FName & ResolvedName,const uint8 ** PrecachedDataPtr) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602286)

<a id="sym-602589"></a>

## UDataRegistrySource_CurveTable::GetResolvedNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 68 · prototype

```
UE_API void UDataRegistrySource_CurveTable::GetResolvedNames(TArray<FName> & Names) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602287)

<a id="sym-602590"></a>

## UDataRegistrySource_CurveTable::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 69 · prototype

```
UE_API void UDataRegistrySource_CurveTable::ResetRuntimeState()
```

[Разбор связанной реализации](symbols-0603.md#sym-602288)

<a id="sym-602591"></a>

## UDataRegistrySource_CurveTable::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 70 · prototype

```
UE_API bool UDataRegistrySource_CurveTable::AcquireItem(FDataRegistrySourceAcquireRequest && Request)
```

[Разбор связанной реализации](symbols-0603.md#sym-602289)

<a id="sym-602592"></a>

## UDataRegistrySource_CurveTable::TimerUpdate

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 71 · prototype

```
UE_API void UDataRegistrySource_CurveTable::TimerUpdate(float CurrentTime,float TimerUpdateFrequency)
```

[Разбор связанной реализации](symbols-0603.md#sym-602290)

<a id="sym-602593"></a>

## UDataRegistrySource_CurveTable::GetDebugString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 72 · prototype

```
UE_API FString UDataRegistrySource_CurveTable::GetDebugString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602291)

<a id="sym-602594"></a>

## UDataRegistrySource_CurveTable::GetSourceAssetPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 73 · prototype

```
UE_API FSoftObjectPath UDataRegistrySource_CurveTable::GetSourceAssetPath() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602292)

<a id="sym-602595"></a>

## UDataRegistrySource_CurveTable::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 74 · prototype

```
UE_API bool UDataRegistrySource_CurveTable::Initialize()
```

[Разбор связанной реализации](symbols-0603.md#sym-602293)

<a id="sym-602596"></a>

## UDataRegistrySource_CurveTable::PostLoad

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 77 · prototype

```
UE_API void UDataRegistrySource_CurveTable::PostLoad()
```

[Разбор связанной реализации](symbols-0603.md#sym-602284)

Комментарий исходника

```
Object interface
```

<a id="sym-602597"></a>

## UDataRegistrySource_CurveTable::OnDataTableChanged

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 79 · prototype

```
UE_API void UDataRegistrySource_CurveTable::OnDataTableChanged()
```

[Разбор связанной реализации](symbols-0603.md#sym-602296)

<a id="sym-602598"></a>

## UDataRegistrySource_CurveTable::PreSave

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 82 · prototype

```
UE_API void UDataRegistrySource_CurveTable::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0603.md#sym-602297)

<a id="sym-602599"></a>

## UDataRegistrySource_CurveTable::EditorRefreshSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 83 · prototype

```
UE_API void UDataRegistrySource_CurveTable::EditorRefreshSource()
```

[Разбор связанной реализации](symbols-0603.md#sym-602298)

<a id="sym-602600"></a>

## UMetaDataRegistrySource_CurveTable::UMetaDataRegistrySource_CurveTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 95 · prototype

```
UE_API UMetaDataRegistrySource_CurveTable::UMetaDataRegistrySource_CurveTable()
```

[Разбор связанной реализации](symbols-0603.md#sym-602299)

Комментарий исходника

```
Constructor
```

<a id="sym-602601"></a>

## UMetaDataRegistrySource_CurveTable::GetChildSourceClass

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 108 · prototype

```
UE_API TSubclassOf<UDataRegistrySource> UMetaDataRegistrySource_CurveTable::GetChildSourceClass() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602300)

Комментарий исходника

```
Source interface
```

<a id="sym-602602"></a>

## UMetaDataRegistrySource_CurveTable::SetDataForChild

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 109 · prototype

```
UE_API bool UMetaDataRegistrySource_CurveTable::SetDataForChild(FName SourceId,UDataRegistrySource * ChildSource)
```

[Разбор связанной реализации](symbols-0603.md#sym-602301)

<a id="sym-602603"></a>

## UMetaDataRegistrySource_CurveTable::DoesAssetPassFilter

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_CurveTable.h, строка 110 · prototype

```
UE_API bool UMetaDataRegistrySource_CurveTable::DoesAssetPassFilter(const FAssetData & AssetData,bool bNewRegisteredAsset)
```

[Разбор связанной реализации](symbols-0603.md#sym-602302)

<a id="sym-602604"></a>

## UDataRegistrySource_DataTable::SetSourceTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 46 · prototype

```
UE_API void UDataRegistrySource_DataTable::SetSourceTable(const TSoftObjectPtr<UDataTable> & InSourceTable,const FDataRegistrySource_DataTableRules & InTableRules)
```

[Разбор связанной реализации](symbols-0603.md#sym-602303)

Комментарий исходника

```
Update source table and rules, meant to be called from a meta source
```

<a id="sym-602605"></a>

## UDataRegistrySource_DataTable::SetCachedTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 70 · prototype

```
UE_API void UDataRegistrySource_DataTable::SetCachedTable(bool bForceLoad=false)
```

[Разбор связанной реализации](symbols-0603.md#sym-602304)

Комментарий исходника

```
Tells it to set CachedTable if possible
```

<a id="sym-602606"></a>

## UDataRegistrySource_DataTable::ClearCachedTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 73 · prototype

```
UE_API void UDataRegistrySource_DataTable::ClearCachedTable()
```

[Разбор связанной реализации](symbols-0603.md#sym-602305)

Комментарий исходника

```
Clears cached table pointer so it can be GCd
```

<a id="sym-602607"></a>

## UDataRegistrySource_DataTable::HandlePendingAcquires

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 76 · prototype

```
UE_API void UDataRegistrySource_DataTable::HandlePendingAcquires()
```

[Разбор связанной реализации](symbols-0603.md#sym-602316)

Комментарий исходника

```
Tells it to go through each pending acquire
```

<a id="sym-602608"></a>

## UDataRegistrySource_DataTable::OnTableLoaded

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 79 · prototype

```
UE_API void UDataRegistrySource_DataTable::OnTableLoaded()
```

[Разбор связанной реализации](symbols-0603.md#sym-602317)

Комментарий исходника

```
Callback after table loads
```

<a id="sym-602609"></a>

## UDataRegistrySource_DataTable::GetSourceAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 83 · prototype

```
UE_API EDataRegistryAvailability UDataRegistrySource_DataTable::GetSourceAvailability() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602307)

Комментарий исходника

```
Source interface
```

<a id="sym-602610"></a>

## UDataRegistrySource_DataTable::GetItemAvailability

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 84 · prototype

```
UE_API EDataRegistryAvailability UDataRegistrySource_DataTable::GetItemAvailability(const FName & ResolvedName,const uint8 ** PrecachedDataPtr) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602308)

<a id="sym-602611"></a>

## UDataRegistrySource_DataTable::GetResolvedNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 85 · prototype

```
UE_API void UDataRegistrySource_DataTable::GetResolvedNames(TArray<FName> & Names) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602309)

<a id="sym-602612"></a>

## UDataRegistrySource_DataTable::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 86 · prototype

```
UE_API void UDataRegistrySource_DataTable::ResetRuntimeState()
```

[Разбор связанной реализации](symbols-0603.md#sym-602310)

<a id="sym-602613"></a>

## UDataRegistrySource_DataTable::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 87 · prototype

```
UE_API bool UDataRegistrySource_DataTable::AcquireItem(FDataRegistrySourceAcquireRequest && Request)
```

[Разбор связанной реализации](symbols-0603.md#sym-602311)

<a id="sym-602614"></a>

## UDataRegistrySource_DataTable::TimerUpdate

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 88 · prototype

```
UE_API void UDataRegistrySource_DataTable::TimerUpdate(float CurrentTime,float TimerUpdateFrequency)
```

[Разбор связанной реализации](symbols-0603.md#sym-602312)

<a id="sym-602615"></a>

## UDataRegistrySource_DataTable::GetDebugString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 89 · prototype

```
UE_API FString UDataRegistrySource_DataTable::GetDebugString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602313)

<a id="sym-602616"></a>

## UDataRegistrySource_DataTable::GetSourceAssetPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 90 · prototype

```
UE_API FSoftObjectPath UDataRegistrySource_DataTable::GetSourceAssetPath() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602314)

<a id="sym-602617"></a>

## UDataRegistrySource_DataTable::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 91 · prototype

```
UE_API bool UDataRegistrySource_DataTable::Initialize()
```

[Разбор связанной реализации](symbols-0603.md#sym-602315)

<a id="sym-602618"></a>

## UDataRegistrySource_DataTable::PostLoad

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 94 · prototype

```
UE_API void UDataRegistrySource_DataTable::PostLoad()
```

[Разбор связанной реализации](symbols-0603.md#sym-602306)

Комментарий исходника

```
Object interface
```

<a id="sym-602619"></a>

## UDataRegistrySource_DataTable::OnDataTableChanged

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 96 · prototype

```
UE_API void UDataRegistrySource_DataTable::OnDataTableChanged()
```

[Разбор связанной реализации](symbols-0603.md#sym-602318)

<a id="sym-602620"></a>

## UDataRegistrySource_DataTable::PreSave

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 99 · prototype

```
UE_API void UDataRegistrySource_DataTable::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0603.md#sym-602319)

<a id="sym-602621"></a>

## UDataRegistrySource_DataTable::EditorRefreshSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 100 · prototype

```
UE_API void UDataRegistrySource_DataTable::EditorRefreshSource()
```

[Разбор связанной реализации](symbols-0603.md#sym-602320)

<a id="sym-602622"></a>

## UMetaDataRegistrySource_DataTable::UMetaDataRegistrySource_DataTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 112 · prototype

```
UE_API UMetaDataRegistrySource_DataTable::UMetaDataRegistrySource_DataTable()
```

[Разбор связанной реализации](symbols-0603.md#sym-602321)

Комментарий исходника

```
Constructor
```

<a id="sym-602623"></a>

## UMetaDataRegistrySource_DataTable::GetChildSourceClass

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 125 · prototype

```
UE_API TSubclassOf<UDataRegistrySource> UMetaDataRegistrySource_DataTable::GetChildSourceClass() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602322)

Комментарий исходника

```
Source interface
```

<a id="sym-602624"></a>

## UMetaDataRegistrySource_DataTable::SetDataForChild

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 126 · prototype

```
UE_API bool UMetaDataRegistrySource_DataTable::SetDataForChild(FName SourceId,UDataRegistrySource * ChildSource)
```

[Разбор связанной реализации](symbols-0603.md#sym-602323)

<a id="sym-602625"></a>

## UMetaDataRegistrySource_DataTable::DoesAssetPassFilter

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySource_DataTable.h, строка 127 · prototype

```
UE_API bool UMetaDataRegistrySource_DataTable::DoesAssetPassFilter(const FAssetData & AssetData,bool bNewRegisteredAsset)
```

[Разбор связанной реализации](symbols-0603.md#sym-602324)

<a id="sym-602626"></a>

## UDataRegistrySubsystem::GetCachedItemBP

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 44 · function

```
bool UDataRegistrySubsystem::GetCachedItemBP(FDataRegistryId ItemId,FTableRowBase & OutItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-602627"></a>

## UDataRegistrySubsystem::DECLARE_FUNCTION

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 45 · prototype

```
UDataRegistrySubsystem::DECLARE_FUNCTION(execGetCachedItemBP)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-602628"></a>

## UDataRegistrySubsystem::FindCachedItemBP

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 56 · function

```
void UDataRegistrySubsystem::FindCachedItemBP(FDataRegistryId ItemId,EDataRegistrySubsystemGetItemResult & OutResult,FTableRowBase & OutItem)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-602629"></a>

## UDataRegistrySubsystem::DECLARE_FUNCTION

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 57 · prototype

```
UDataRegistrySubsystem::DECLARE_FUNCTION(execFindCachedItemBP)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-602630"></a>

## UDataRegistrySubsystem::FindCachedItemFromLookupBP

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 69 · function

```
void UDataRegistrySubsystem::FindCachedItemFromLookupBP(FDataRegistryId ItemId,const FDataRegistryLookup & ResolvedLookup,EDataRegistrySubsystemGetItemResult & OutResult,FTableRowBase & OutItem)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-602631"></a>

## UDataRegistrySubsystem::DECLARE_FUNCTION

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 70 · prototype

```
UDataRegistrySubsystem::DECLARE_FUNCTION(execFindCachedItemFromLookupBP)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-602632"></a>

## UDataRegistrySubsystem::GetCachedItemFromLookupBP

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 74 · function

```
bool UDataRegistrySubsystem::GetCachedItemFromLookupBP(FDataRegistryId ItemId,const FDataRegistryLookup & ResolvedLookup,FTableRowBase & OutItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-602633"></a>

## UDataRegistrySubsystem::DECLARE_FUNCTION

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 75 · prototype

```
UDataRegistrySubsystem::DECLARE_FUNCTION(execGetCachedItemFromLookupBP)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-602634"></a>

## UDataRegistrySubsystem::AcquireItemBP

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 86 · prototype

```
UE_API bool UDataRegistrySubsystem::AcquireItemBP(FDataRegistryId ItemId,FDataRegistryItemAcquiredBPCallback AcquireCallback)
```

[Разбор связанной реализации](symbols-0603.md#sym-602356)

Комментарий исходника

```
Starts an asynchronous acquire of a data registry item that may not yet be cached, and then accessed with Get Data Registry Item From Lookup
This function will only work properly if the data registry is set up for asynchronous querying.

@param ItemID			Item identifier to lookup in cache
@param AcquireCallback	Delegate that will be called after acquire succeeds or failed
@returns					Returns true if request was started, false on unrecoverable error
```

<a id="sym-602635"></a>

## UDataRegistrySubsystem::GetPossibleDataRegistryIdList

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 96 · prototype

```
UE_API void UDataRegistrySubsystem::GetPossibleDataRegistryIdList(FDataRegistryType RegistryType,TArray<FDataRegistryId> & OutIdList)
```

[Разбор связанной реализации](symbols-0603.md#sym-602358)

Комментарий исходника

```
Returns the list of known identifiers for an active data registry so they can be iterated with Find or Acquire.
Depending on how the registry is setup, this could be a large number of identifiers and they may not all be available.

@param RegistryType	The type of data registry to query
@param OutIdList		The list of known identifiers for the type, which will be empty if the type is not registered
```

<a id="sym-602636"></a>

## UDataRegistrySubsystem::EvaluateDataRegistryCurve

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 107 · prototype

```
UE_API void UDataRegistrySubsystem::EvaluateDataRegistryCurve(FDataRegistryId ItemId,float InputValue,float DefaultValue,EDataRegistrySubsystemGetItemResult & OutResult,float & OutValue)
```

[Разбор связанной реализации](symbols-0603.md#sym-602359)

Комментарий исходника

```
Attempts to evaluate a curve stored in a DataRegistry cache using a specific input value

@param ItemID		Item identifier to lookup in cache
@param InputValue	Time/level/parameter input value used to evaluate curve at certain position
@param DefaultValue	Value to use if no curve found or input is outside acceptable range
@param OutValue		Result will be replaced with evaluated value, or default if that fails
```

<a id="sym-602637"></a>

## UDataRegistrySubsystem::IsValidDataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 112 · prototype

```
UE_API bool UDataRegistrySubsystem::IsValidDataRegistryType(FDataRegistryType DataRegistryType)
```

[Разбор связанной реализации](symbols-0603.md#sym-602361)

Комментарий исходника

```
Returns true if this is a non-empty type, does not check if it is currently registered
```

<a id="sym-602638"></a>

## UDataRegistrySubsystem::Conv_DataRegistryTypeToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 116 · prototype

```
UE_API FString UDataRegistrySubsystem::Conv_DataRegistryTypeToString(FDataRegistryType DataRegistryType)
```

[Разбор связанной реализации](symbols-0603.md#sym-602362)

Комментарий исходника

```
Converts a Data Registry Type to a string. The other direction is not provided because it cannot be validated
```

<a id="sym-602639"></a>

## UDataRegistrySubsystem::EqualEqual_DataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 120 · prototype

```
UE_API bool UDataRegistrySubsystem::EqualEqual_DataRegistryType(FDataRegistryType A,FDataRegistryType B)
```

[Разбор связанной реализации](symbols-0603.md#sym-602363)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-602640"></a>

## UDataRegistrySubsystem::NotEqual_DataRegistryType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 124 · prototype

```
UE_API bool UDataRegistrySubsystem::NotEqual_DataRegistryType(FDataRegistryType A,FDataRegistryType B)
```

[Разбор связанной реализации](symbols-0603.md#sym-602364)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-602641"></a>

## UDataRegistrySubsystem::IsValidDataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 128 · prototype

```
UE_API bool UDataRegistrySubsystem::IsValidDataRegistryId(FDataRegistryId DataRegistryId)
```

[Разбор связанной реализации](symbols-0603.md#sym-602365)

Комментарий исходника

```
Returns true if this is a non-empty item identifier, does not check if it is currently registered
```

<a id="sym-602642"></a>

## UDataRegistrySubsystem::Conv_DataRegistryIdToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 132 · prototype

```
UE_API FString UDataRegistrySubsystem::Conv_DataRegistryIdToString(FDataRegistryId DataRegistryId)
```

[Разбор связанной реализации](symbols-0603.md#sym-602366)

Комментарий исходника

```
Converts a Data Registry Id to a string. The other direction is not provided because it cannot be validated
```

<a id="sym-602643"></a>

## UDataRegistrySubsystem::EqualEqual_DataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 136 · prototype

```
UE_API bool UDataRegistrySubsystem::EqualEqual_DataRegistryId(FDataRegistryId A,FDataRegistryId B)
```

[Разбор связанной реализации](symbols-0603.md#sym-602367)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-602644"></a>

## UDataRegistrySubsystem::NotEqual_DataRegistryId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 140 · prototype

```
UE_API bool UDataRegistrySubsystem::NotEqual_DataRegistryId(FDataRegistryId A,FDataRegistryId B)
```

[Разбор связанной реализации](symbols-0603.md#sym-602368)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-602645"></a>

## UDataRegistrySubsystem::Get

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 146 · prototype

```
UE_API UDataRegistrySubsystem * UDataRegistrySubsystem::Get()
```

[Разбор связанной реализации](symbols-0603.md#sym-602326)

Комментарий исходника

```
Returns the global subsystem instance, this can return null during early engine startup and shutdown
```

<a id="sym-602646"></a>

## UDataRegistrySubsystem::GetRegistryForType

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 149 · prototype

```
UE_API UDataRegistry * UDataRegistrySubsystem::GetRegistryForType(FName RegistryType) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602331)

Комментарий исходника

```
Finds the right registry for a type name
```

<a id="sym-602647"></a>

## UDataRegistrySubsystem::GetDisplayTextForId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 152 · prototype

```
UE_API FText UDataRegistrySubsystem::GetDisplayTextForId(FDataRegistryId ItemId) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602332)

Комментарий исходника

```
Returns proper display text for an id, using the correct id format
```

<a id="sym-602648"></a>

## UDataRegistrySubsystem::GetAllRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 155 · prototype

```
UE_API void UDataRegistrySubsystem::GetAllRegistries(TArray<UDataRegistry * > & AllRegistries,bool bSortByType=true) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602333)

Комментарий исходника

```
Gets list of all registries, useful for iterating in UI or utilities
```

<a id="sym-602649"></a>

## UDataRegistrySubsystem::RefreshRegistryMap

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 158 · prototype

```
UE_API void UDataRegistrySubsystem::RefreshRegistryMap()
```

[Разбор связанной реализации](symbols-0603.md#sym-602335)

Комментарий исходника

```
Refreshes the active registry map based on what's in memory
```

<a id="sym-602650"></a>

## UDataRegistrySubsystem::LoadAllRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 161 · prototype

```
UE_API void UDataRegistrySubsystem::LoadAllRegistries()
```

[Разбор связанной реализации](symbols-0603.md#sym-602336)

Комментарий исходника

```
Loads all registry assets and initializes them, this is called early in startup
```

<a id="sym-602651"></a>

## UDataRegistrySubsystem::AreRegistriesInitialized

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 164 · prototype

```
UE_API bool UDataRegistrySubsystem::AreRegistriesInitialized() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602337)

Комментарий исходника

```
True if all registries should have been initialized
```

<a id="sym-602652"></a>

## UDataRegistrySubsystem::IsConfigEnabled

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 167 · prototype

```
UE_API bool UDataRegistrySubsystem::IsConfigEnabled(bool bWarnIfNotEnabled=false) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602338)

Комментарий исходника

```
Returns true if the system is enabled via any config scan settings, will optionally warn if not enabled
```

<a id="sym-602653"></a>

## UDataRegistrySubsystem::IsReadyForInitialization

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 170 · prototype

```
UE_API bool UDataRegistrySubsystem::IsReadyForInitialization() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602339)

Комментарий исходника

```
Returns true if the system is ready for initialization, if it hasn't started already
```

<a id="sym-602654"></a>

## UDataRegistrySubsystem::OnSubsystemInitialized

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 173 · prototype

```
UE_API FDataRegistrySubsystemInitializedCallback & UDataRegistrySubsystem::OnSubsystemInitialized()
```

[Разбор связанной реализации](symbols-0603.md#sym-602340)

Комментарий исходника

```
Accesses the delegate called when the subsystem has finished scanning for and initializing all known data registries
```

<a id="sym-602655"></a>

## UDataRegistrySubsystem::OnPreLoadAllDataRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 176 · prototype

```
UE_API FPreLoadAllDataRegistriesCallback & UDataRegistrySubsystem::OnPreLoadAllDataRegistries()
```

[Разбор связанной реализации](symbols-0603.md#sym-602341)

Комментарий исходника

```
Accesses the delegate called before the subsystem has loaded data registries
```

<a id="sym-602656"></a>

## UDataRegistrySubsystem::InitializeAllRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 179 · prototype

```
UE_API void UDataRegistrySubsystem::InitializeAllRegistries(bool bResetIfInitialized=false)
```

[Разбор связанной реализации](symbols-0603.md#sym-602342)

Комментарий исходника

```
Initializes all loaded registries and prepares them for queries
```

<a id="sym-602657"></a>

## UDataRegistrySubsystem::DeinitializeAllRegistries

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 182 · prototype

```
UE_API void UDataRegistrySubsystem::DeinitializeAllRegistries()
```

[Разбор связанной реализации](symbols-0603.md#sym-602343)

Комментарий исходника

```
De-initializes all loaded registries
```

<a id="sym-602658"></a>

## UDataRegistrySubsystem::LoadRegistryPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 185 · prototype

```
UE_API bool UDataRegistrySubsystem::LoadRegistryPath(const FSoftObjectPath & RegistryAssetPath)
```

[Разбор связанной реализации](symbols-0603.md#sym-602344)

Комментарий исходника

```
Load and initialize a specific registry, useful for plugins. This can hitch so the asset should be preloaded elsewhere if needed
```

<a id="sym-602659"></a>

## UDataRegistrySubsystem::IgnoreRegistryPath

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 188 · prototype

```
UE_API bool UDataRegistrySubsystem::IgnoreRegistryPath(const FSoftObjectPath & RegistryAssetPath)
```

[Разбор связанной реализации](symbols-0603.md#sym-602345)

Комментарий исходника

```
Removes specific data registry asset from the registration map, can be undone with LoadRegistryPath
```

<a id="sym-602660"></a>

## UDataRegistrySubsystem::ResetRuntimeState

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 191 · prototype

```
UE_API void UDataRegistrySubsystem::ResetRuntimeState()
```

[Разбор связанной реализации](symbols-0603.md#sym-602346)

Комментарий исходника

```
Resets state for all registries, call when gameplay has concluded to destroy caches
```

<a id="sym-602661"></a>

## UDataRegistrySubsystem::ReinitializeFromConfig

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 194 · prototype

```
UE_API void UDataRegistrySubsystem::ReinitializeFromConfig()
```

[Разбор связанной реализации](symbols-0603.md#sym-602347)

Комментарий исходника

```
Handles changes to DataRegistrySettings while engine is running
```

<a id="sym-602662"></a>

## UDataRegistrySubsystem::RegisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 204 · prototype

```
UE_API bool UDataRegistrySubsystem::RegisterSpecificAsset(FDataRegistryType RegistryType,FAssetData & AssetData,int32 AssetPriority=0)
```

[Разбор связанной реализации](symbols-0603.md#sym-602348)

Комментарий исходника

```
Attempt to register a specified asset with all active sources that allow dynamic registration, returning true if anything changed.
This will fail if the registry does not exist yet.

@param RegistryType		Type to register with, if invalid will try all registries
@param AssetData			Filled in asset data of asset to attempt to register
@Param AssetPriority		Priority of asset relative to others, higher numbers will be searched first
```

<a id="sym-602663"></a>

## UDataRegistrySubsystem::UnregisterSpecificAsset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 207 · prototype

```
UE_API bool UDataRegistrySubsystem::UnregisterSpecificAsset(FDataRegistryType RegistryType,const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-0603.md#sym-602349)

Комментарий исходника

```
Removes references to a specific asset, returns bool if it was removed
```

<a id="sym-602664"></a>

## UDataRegistrySubsystem::UnregisterAssetsWithPriority

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 210 · prototype

```
UE_API int32 UDataRegistrySubsystem::UnregisterAssetsWithPriority(FDataRegistryType RegistryType,int32 AssetPriority)
```

[Разбор связанной реализации](symbols-0603.md#sym-602350)

Комментарий исходника

```
Unregisters all previously registered assets in a specific registry with a specific priority, can be used as a batch reset. Returns number of assets unregistered
```

<a id="sym-602665"></a>

## UDataRegistrySubsystem::PreregisterSpecificAssets

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 213 · prototype

```
UE_API void UDataRegistrySubsystem::PreregisterSpecificAssets(const TMap<FDataRegistryType,TArray<FSoftObjectPath>> & AssetMap,int32 AssetPriority=0)
```

[Разбор связанной реализации](symbols-0603.md#sym-602351)

Комментарий исходника

```
Schedules registration of assets by path, this will happen immediately or will be queued if the data registries don't exist yet
```

<a id="sym-602666"></a>

## UDataRegistrySubsystem::GetCachedItemRaw

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 216 · prototype

```
UE_API FDataRegistryCacheGetResult UDataRegistrySubsystem::GetCachedItemRaw(const uint8 * & OutItemMemory,const UScriptStruct * & OutItemStruct,const FDataRegistryId & ItemId) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602353)

Комментарий исходника

```
Gets the cached or precached data and struct type. The return value specifies the cache safety for the data
```

<a id="sym-602667"></a>

## UDataRegistrySubsystem::GetCachedItemRawFromLookup

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 219 · prototype

```
UE_API FDataRegistryCacheGetResult UDataRegistrySubsystem::GetCachedItemRawFromLookup(const uint8 * & OutItemMemory,const UScriptStruct * & OutItemStruct,const FDataRegistryId & ItemId,const FDataRegistryLookup & Lookup) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602354)

Комментарий исходника

```
Gets the cached or precached data and struct type using an async acquire result. The return value specifies the cache safety for the data
```

<a id="sym-602668"></a>

## UDataRegistrySubsystem::EvaluateCachedCurve

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 222 · prototype

```
UE_API FDataRegistryCacheGetResult UDataRegistrySubsystem::EvaluateCachedCurve(float & OutValue,const FRealCurve * & OutCurve,FDataRegistryId ItemId,float InputValue,float DefaultValue=0.0f) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602360)

Комментарий исходника

```
Computes an evaluated curve value, as well as the actual curve if it is found. The return value specifies the cache safety for the curve
```

<a id="sym-602669"></a>

## UDataRegistrySubsystem::GetCachedItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 226 · function

```
const T * UDataRegistrySubsystem::GetCachedItem(const FDataRegistryId & ItemId) const
```

AST · строки 226–234

```
228 Объявляет — const UDataRegistry* FoundRegistry = GetRegistryForType(ItemId.RegistryType);
229 Если (FoundRegistry)
231   Возвращает FoundRegistry->GetCachedItem<T>(ItemId)
233 Возвращает nullptr
```

<a id="sym-602670"></a>

## UDataRegistrySubsystem::AcquireItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 237 · prototype

```
UE_API bool UDataRegistrySubsystem::AcquireItem(const FDataRegistryId & ItemId,FDataRegistryItemAcquiredCallback DelegateToCall) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602355)

Комментарий исходника

```
Start an async load of an item, delegate will be called on success or failure of acquire. Returns false if delegate could not be scheduled
```

<a id="sym-602671"></a>

## UDataRegistrySubsystem::DumpRegistryTypeSummary

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 243 · prototype

```
UE_API void UDataRegistrySubsystem::DumpRegistryTypeSummary()
```

[Разбор связанной реализации](symbols-0603.md#sym-602379)

Комментарий исходника

```
Outputs all registered types and some info
```

<a id="sym-602672"></a>

## UDataRegistrySubsystem::DumpCachedItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 246 · prototype

```
UE_API void UDataRegistrySubsystem::DumpCachedItems(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0603.md#sym-602380)

Комментарий исходника

```
Dumps out a text representation of every item in the registry
```

<a id="sym-602673"></a>

## UDataRegistrySubsystem::WantsDelayedDataRegistryLoadingUntilPIE

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 250 · prototype

```
UE_API bool UDataRegistrySubsystem::WantsDelayedDataRegistryLoadingUntilPIE() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602375)

Комментарий исходника

```
Returns true if the system will wait until first access to process pending Data Registry loads
```

<a id="sym-602674"></a>

## UDataRegistrySubsystem::PostEngineInit

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 258 · prototype

```
UE_API void UDataRegistrySubsystem::PostEngineInit()
```

[Разбор связанной реализации](symbols-0603.md#sym-602369)

Комментарий исходника

```
Initialization order, need to wait for other early-load systems to initialize
```

<a id="sym-602675"></a>

## UDataRegistrySubsystem::PostGameplayTags

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 259 · prototype

```
UE_API void UDataRegistrySubsystem::PostGameplayTags()
```

[Разбор связанной реализации](symbols-0603.md#sym-602370)

<a id="sym-602676"></a>

## UDataRegistrySubsystem::PostAssetManager

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 260 · prototype

```
UE_API void UDataRegistrySubsystem::PostAssetManager()
```

[Разбор связанной реализации](symbols-0603.md#sym-602371)

<a id="sym-602677"></a>

## UDataRegistrySubsystem::ApplyPreregisterMap

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 261 · prototype

```
UE_API void UDataRegistrySubsystem::ApplyPreregisterMap(UDataRegistry * Registry)
```

[Разбор связанной реализации](symbols-0603.md#sym-602352)

<a id="sym-602678"></a>

## UDataRegistrySubsystem::Initialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 263 · prototype

```
UE_API void UDataRegistrySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0603.md#sym-602372)

<a id="sym-602679"></a>

## UDataRegistrySubsystem::Deinitialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 264 · prototype

```
UE_API void UDataRegistrySubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0603.md#sym-602373)

<a id="sym-602680"></a>

## UDataRegistrySubsystem::AddReferencedObjects

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 266 · prototype

```
UE_API void UDataRegistrySubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0603.md#sym-602374)

<a id="sym-602681"></a>

## UDataRegistrySubsystem::PreBeginPIE

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 298 · prototype

```
UE_API void UDataRegistrySubsystem::PreBeginPIE(bool bStartSimulate)
```

[Разбор связанной реализации](symbols-0603.md#sym-602376)

<a id="sym-602682"></a>

## UDataRegistrySubsystem::EndPIE

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 299 · prototype

```
UE_API void UDataRegistrySubsystem::EndPIE(bool bStartSimulate)
```

[Разбор связанной реализации](symbols-0603.md#sym-602377)

<a id="sym-602683"></a>

## UDataRegistrySubsystem::FlushDeferredRegistryLoad

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistrySubsystem.h, строка 301 · prototype

```
UE_API void UDataRegistrySubsystem::FlushDeferredRegistryLoad(bool bExpected) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602378)

<a id="sym-602684"></a>

## FDataRegistryLookup::Reset

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 95 · function

```
void FDataRegistryLookup::Reset()
```

Передаёт управление SourceLookups.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает SourceLookups.Reset()
```

<a id="sym-602685"></a>

## FDataRegistryLookup::AddEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 101 · function

```
void FDataRegistryLookup::AddEntry(uint8 Index,FName ResolvedName)
```

Передаёт управление SourceLookups.Emplace с аргументами Index, ResolvedName. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает SourceLookups.Emplace(Index, ResolvedName)
```

<a id="sym-602686"></a>

## FDataRegistryLookup::IsValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 107 · function

```
bool FDataRegistryLookup::IsValid() const
```

AST · строки 107–110

```
109 Возвращает SourceLookups.Num() > 0
```

<a id="sym-602687"></a>

## FDataRegistryLookup::GetNum

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 113 · function

```
int32 FDataRegistryLookup::GetNum() const
```

Возвращает результат SourceLookups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает SourceLookups.Num()
```

<a id="sym-602688"></a>

## FDataRegistryLookup::GetEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 119 · function

```
bool FDataRegistryLookup::GetEntry(uint8 & OutIndex,FName & OutResolvedName,int32 NumEntry) const
```

AST · строки 119–128

```
121 Если (SourceLookups.IsValidIndex(NumEntry))
123   Записывает в OutIndex значение SourceLookups[NumEntry].Get<0>()
124   Записывает в OutResolvedName значение SourceLookups[NumEntry].Get<1>()
125   Возвращает true
127 Возвращает false
```

<a id="sym-602689"></a>

## FDataRegistryLookup::ToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 131 · prototype

```
UE_API FString FDataRegistryLookup::ToString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602382)

Комментарий исходника

```
Generate a debug string
```

<a id="sym-602690"></a>

## GetTypeHash

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 133 · function

```
uint32 GetTypeHash(const FDataRegistryLookup & Lookup)
```

AST · строки 133–141

```
135 Объявляет — uint32 Hash = GetTypeHash(Lookup.SourceLookups.Num());
136 Цикл — for (int32 i = 0; i < Lookup.SourceLookups.Num(); i++)
138   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Lookup.SourceLookups[i]))
140 Возвращает Hash
```

<a id="sym-602691"></a>

## operator ==

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 143 · function

```
bool operator ==(const FDataRegistryLookup & X,const FDataRegistryLookup & Y)
```

Результат определяет оператор == для левого операнда X.SourceLookups и правого операнда Y.SourceLookups.

AST · строки 143–146

```
145 Возвращает X.SourceLookups == Y.SourceLookups
```

<a id="sym-602692"></a>

## operator !=

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 148 · function

```
bool operator !=(const FDataRegistryLookup & X,const FDataRegistryLookup & Y)
```

Результат определяет оператор != для левого операнда X.SourceLookups и правого операнда Y.SourceLookups.

AST · строки 148–151

```
150 Возвращает X.SourceLookups != Y.SourceLookups
```

<a id="sym-602693"></a>

## FDataRegistrySourceItemId::GetDebugString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 183 · prototype

```
UE_API FString FDataRegistrySourceItemId::GetDebugString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602384)

Комментарий исходника

```
Gets a unique ID key for this item, or None for invalid cached data
```

<a id="sym-602694"></a>

## GetTypeHash

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 185 · function

```
uint32 GetTypeHash(const FDataRegistrySourceItemId & SourceItem)
```

AST · строки 185–191

```
187 Объявляет — uint32 Hash = GetTypeHash(SourceItem.ItemId);
188 Записывает в Hash значение HashCombine(Hash, GetTypeHash(SourceItem.CacheLookup))
189 Записывает в Hash значение HashCombine(Hash, GetTypeHash(SourceItem.SourceResolvedName))
190 Возвращает Hash
```

<a id="sym-602695"></a>

## operator ==

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 193 · function

```
bool operator ==(const FDataRegistrySourceItemId & X,const FDataRegistrySourceItemId & Y)
```

AST · строки 193–196

```
195 Возвращает X.ItemId == Y.ItemId && X.CacheLookup == Y.CacheLookup && X.SourceResolvedName == Y.SourceResolvedName
```

<a id="sym-602696"></a>

## operator !=

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 198 · function

```
bool operator !=(const FDataRegistrySourceItemId & X,const FDataRegistrySourceItemId & Y)
```

AST · строки 198–201

```
200 Возвращает !(X.ItemId == Y.ItemId && X.CacheLookup == Y.CacheLookup && X.SourceResolvedName == Y.SourceResolvedName)
```

<a id="sym-602697"></a>

## FDataRegistryCacheGetResult::FDataRegistryCacheGetResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 260 · prototype

```
FDataRegistryCacheGetResult::FDataRegistryCacheGetResult()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-602698"></a>

## FDataRegistryCacheGetResult::FDataRegistryCacheGetResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 263 · function

```
FDataRegistryCacheGetResult::FDataRegistryCacheGetResult(EDataRegistryCacheGetStatus InStatus,EDataRegistryCacheVersionSource InVersionSource=EDataRegistryCacheVersionSource::Invalid,int32 InCacheVersion=INDEX_NONE)
```

AST · строки 263–267

```
264 Инициализирует — : ItemStatus(InStatus) , VersionSource(InVersionSource) , CacheVersion(InCacheVersion)
267 Пустое тело функции.
```

<a id="sym-602699"></a>

## FDataRegistryCacheGetResult::WasFound

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 270 · function

```
bool FDataRegistryCacheGetResult::WasFound() const
```

AST · строки 270–273

```
272 Возвращает (ItemStatus != EDataRegistryCacheGetStatus::NotFound)
```

<a id="sym-602700"></a>

## FDataRegistryCacheGetResult::IsPersistent

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 276 · function

```
bool FDataRegistryCacheGetResult::IsPersistent() const
```

AST · строки 276–279

```
278 Возвращает (ItemStatus == EDataRegistryCacheGetStatus::FoundPersistent)
```

<a id="sym-602701"></a>

## FDataRegistryCacheGetResult::IsValidForVersion

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 282 · function

```
bool FDataRegistryCacheGetResult::IsValidForVersion(EDataRegistryCacheVersionSource InVersionSource,int32 InVersion) const
```

AST · строки 282–285

```
284 Возвращает (IsPersistent()) && (InVersionSource == VersionSource) && (InVersion == CacheVersion)
```

<a id="sym-602702"></a>

## FDataRegistryCacheGetResult::GetItemStatus

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 288 · function

```
EDataRegistryCacheGetStatus FDataRegistryCacheGetResult::GetItemStatus() const
```

AST · строки 288–291

```
290 Возвращает ItemStatus
```

<a id="sym-602703"></a>

## FDataRegistryCacheGetResult::GetVersionSource

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 294 · function

```
EDataRegistryCacheVersionSource FDataRegistryCacheGetResult::GetVersionSource() const
```

AST · строки 294–297

```
296 Возвращает VersionSource
```

<a id="sym-602704"></a>

## FDataRegistryCacheGetResult::GetCacheVersion

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 300 · function

```
int32 FDataRegistryCacheGetResult::GetCacheVersion() const
```

AST · строки 300–303

```
302 Возвращает CacheVersion
```

<a id="sym-602705"></a>

## FDataRegistryCacheGetResult::FDataRegistryCacheGetResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 307 · prototype

```
FDataRegistryCacheGetResult::FDataRegistryCacheGetResult(const FDataRegistryCacheGetResult & Other)
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-602706"></a>

## FDataRegistryCacheGetResult::operator =

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 308 · prototype

```
FDataRegistryCacheGetResult & FDataRegistryCacheGetResult::operator =(const FDataRegistryCacheGetResult & Other)
```

Явное объявление · строки 308–308

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-602707"></a>

## FDataRegistryCacheGetResult::operator bool

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 310 · function

```
FDataRegistryCacheGetResult::operator bool() const
```

Возвращает результат WasFound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 310–313

```
312 Возвращает WasFound()
```

<a id="sym-602708"></a>

## FDataRegistryCacheGetResult::operator !

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 315 · function

```
bool FDataRegistryCacheGetResult::operator !() const
```

AST · строки 315–318

```
317 Возвращает !WasFound()
```

<a id="sym-602709"></a>

## FDataRegistryAcquireResult::FDataRegistryAcquireResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 365 · prototype

```
FDataRegistryAcquireResult::FDataRegistryAcquireResult(const FDataRegistryAcquireResult &)
```

Явное объявление · строки 365–365

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-602710"></a>

## FDataRegistryAcquireResult::operator =

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 366 · prototype

```
FDataRegistryAcquireResult & FDataRegistryAcquireResult::operator =(const FDataRegistryAcquireResult &)
```

Явное объявление · строки 366–366

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-602711"></a>

## FDataRegistryAcquireResult::FDataRegistryAcquireResult

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 368 · function

```
FDataRegistryAcquireResult::FDataRegistryAcquireResult(const FDataRegistryId & InItemId,const FDataRegistryLookup & InResolvedLookup,EDataRegistryAcquireStatus InStatus,const UScriptStruct * InItemStruct=nullptr,const uint8 * inItemMemory=nullptr)
```

AST · строки 368–374

```
369 Инициализирует — : ItemId(InItemId) , ResolvedLookup(InResolvedLookup) , Status(InStatus) , ItemStruct(InItemStruct) , ItemMemory(inItemMemory)
374 Пустое тело функции.
```

<a id="sym-602712"></a>

## FDataRegistryAcquireResult::GetItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 393 · function

```
const T * FDataRegistryAcquireResult::GetItem() const
```

AST · строки 393–406

```
395 Если (!ItemStruct || !ItemMemory)
397   Возвращает nullptr
400 Если (!ensureMsgf(ItemStruct->IsChildOf(T::StaticStruct()), TEXT("Can't cast data item of type %s to %s! Code should check type before calling GetItem"), *ItemStruct->GetName(), *T::StaticStruct()->GetName()))
402   Возвращает nullptr
405 Возвращает reinterpret_cast<const T*>(ItemMemory)
```

<a id="sym-602713"></a>

## FDataRegistryAcquireResult::UpdateAcquireStatus

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 409 · prototype

```
UE_API void FDataRegistryAcquireResult::UpdateAcquireStatus(EDataRegistryAcquireStatus & CurrentStatus,EDataRegistryAcquireStatus NewStatus)
```

[Разбор связанной реализации](symbols-0603.md#sym-602383)

Комментарий исходника

```
Modifies acquire status based on new information, will advance status but not override error results
```

<a id="sym-602714"></a>

## FDataRegistryRequestId::IsValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 428 · function

```
bool FDataRegistryRequestId::IsValid() const
```

Результат определяет оператор != для левого операнда RequestId и правого операнда InvalidId.

AST · строки 428–431

```
430 Возвращает RequestId != InvalidId
```

<a id="sym-602715"></a>

## FDataRegistryRequestId::GetNewRequestId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 434 · prototype

```
FDataRegistryRequestId FDataRegistryRequestId::GetNewRequestId()
```

[Разбор связанной реализации](symbols-0603.md#sym-602385)

Комментарий исходника

```
Gets an id to add request
```

<a id="sym-602716"></a>

## FDataRegistryRequestId::operator ==

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 436 · function

```
bool FDataRegistryRequestId::operator ==(const FDataRegistryRequestId & Other) const
```

Результат определяет оператор == для левого операнда RequestId и правого операнда Other.RequestId.

AST · строки 436–439

```
438 Возвращает RequestId == Other.RequestId
```

<a id="sym-602717"></a>

## FDataRegistryRequestId::operator !=

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 441 · function

```
bool FDataRegistryRequestId::operator !=(const FDataRegistryRequestId & Other) const
```

Результат определяет оператор != для левого операнда RequestId и правого операнда Other.RequestId.

AST · строки 441–444

```
443 Возвращает RequestId != Other.RequestId
```

<a id="sym-602718"></a>

## FDataRegistryRequestId::operator <

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 446 · function

```
bool FDataRegistryRequestId::operator <(const FDataRegistryRequestId & Other) const
```

Результат определяет оператор < для левого операнда RequestId и правого операнда Other.RequestId.

AST · строки 446–449

```
448 Возвращает RequestId < Other.RequestId
```

<a id="sym-602719"></a>

## GetTypeHash

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 451 · function

```
uint32 GetTypeHash(const FDataRegistryRequestId & Key)
```

Возвращает результат GetTypeHash с аргументами Key.RequestId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает GetTypeHash(Key.RequestId)
```

<a id="sym-602720"></a>

## FDataRegistryResolver::ResolveIdToName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 467 · prototype

```
bool FDataRegistryResolver::ResolveIdToName(FName & OutResolvedName,const FDataRegistryId & ItemId,const class UDataRegistry * Registry,const class UDataRegistrySource * RegistrySource)
```

Явное объявление · строки 467–467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-602721"></a>

## FDataRegistryResolver::IsVolatile

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 470 · function

```
bool FDataRegistryResolver::IsVolatile()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 470–470

```
470 Возвращает true
```

<a id="sym-602722"></a>

## FDataRegistryResolverScope::FDataRegistryResolverScope

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 477 · prototype

```
UE_API FDataRegistryResolverScope::FDataRegistryResolverScope(FDataRegistryResolver & ScopeResolver)
```

[Разбор связанной реализации](symbols-0603.md#sym-602399)

Комментарий исходника

```
Creates a temporary resolver scope without requiring a dynamically allocated object. Only valid on game thread
```

<a id="sym-602723"></a>

## FDataRegistryResolverScope::FDataRegistryResolverScope

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 480 · prototype

```
UE_API FDataRegistryResolverScope::FDataRegistryResolverScope(const TSharedPtr<FDataRegistryResolver> & ScopeResolver)
```

[Разбор связанной реализации](symbols-0603.md#sym-602400)

Комментарий исходника

```
Creates a temporary resolver scope, will use the passed in resolver until scope returns. Only valid on game thread
```

<a id="sym-602724"></a>

## FDataRegistryResolverScope::~FDataRegistryResolverScope

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 483 · prototype

```
UE_API FDataRegistryResolverScope::~FDataRegistryResolverScope()
```

[Разбор связанной реализации](symbols-0603.md#sym-602401)

Комментарий исходника

```
Clears scope
```

<a id="sym-602725"></a>

## FDataRegistryResolverScope::RegisterGlobalResolver

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 486 · prototype

```
UE_API void FDataRegistryResolverScope::RegisterGlobalResolver(const TSharedPtr<FDataRegistryResolver> & ScopeResolver)
```

[Разбор связанной реализации](symbols-0603.md#sym-602402)

Комментарий исходника

```
Static function to register a global scope
```

<a id="sym-602726"></a>

## FDataRegistryResolverScope::UnregisterGlobalResolver

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 489 · prototype

```
UE_API void FDataRegistryResolverScope::UnregisterGlobalResolver(const TSharedPtr<FDataRegistryResolver> & ScopeResolver)
```

[Разбор связанной реализации](symbols-0603.md#sym-602403)

Комментарий исходника

```
Unregister a global scope, must have been registered already
```

<a id="sym-602727"></a>

## FDataRegistryResolverScope::ResolveNameFromId

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 492 · prototype

```
UE_API FDataRegistryResolver * FDataRegistryResolverScope::ResolveNameFromId(FName & OutResolvedName,const FDataRegistryId & ItemId,const class UDataRegistry * Registry,const class UDataRegistrySource * RegistrySource)
```

[Разбор связанной реализации](symbols-0603.md#sym-602405)

Комментарий исходника

```
Use the stack to resolve an ID, will return the resolver as raw pointer if found
```

<a id="sym-602728"></a>

## FDataRegistryResolverScope::IsStackVolatile

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 495 · prototype

```
UE_API bool FDataRegistryResolverScope::IsStackVolatile()
```

[Разбор связанной реализации](symbols-0603.md#sym-602406)

Комментарий исходника

```
Returns true if there are any volatile resolvers on the stack
```

<a id="sym-602729"></a>

## FDataRegistryResolverScope::FResolverStackEntry::FResolverStackEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 504 · function

```
FDataRegistryResolverScope::FResolverStackEntry::FResolverStackEntry(const TSharedPtr<FDataRegistryResolver> & ScopeResolver)
```

AST · строки 504–508

```
505 Инициализирует — : AsSharedPtr(ScopeResolver) , AsRawPtr(ScopeResolver.Get())
507 Пустое тело функции.
```

<a id="sym-602730"></a>

## FDataRegistryResolverScope::FResolverStackEntry::FResolverStackEntry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 510 · function

```
FDataRegistryResolverScope::FResolverStackEntry::FResolverStackEntry(FDataRegistryResolver & ScopeResolver)
```

AST · строки 510–514

```
511 Инициализирует — : AsSharedPtr() , AsRawPtr(&ScopeResolver)
513 Пустое тело функции.
```

<a id="sym-602731"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 526 · prototype

```
DECLARE_DELEGATE_OneParam(FDataRegistryItemAcquiredCallback,const FDataRegistryAcquireResult &)
```

Явное объявление · строки 526–526

```
Объявляет одноадресный делегат. Аргументы объявления — (FDataRegistryItemAcquiredCallback,const FDataRegistryAcquireResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-602732"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 529 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FDataRegistryItemAcquiredBPCallback,FDataRegistryId,ItemId,FDataRegistryLookup,ResolvedLookup,EDataRegistryAcquireStatus,Status)
```

Явное объявление · строки 529–529

```
Объявляет одноадресный делегат. Аргументы объявления — (FDataRegistryItemAcquiredBPCallback,FDataRegistryId,ItemId,FDataRegistryLookup,ResolvedLookup,EDataRegistryAcquireStatus,Status). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-602733"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 532 · prototype

```
DECLARE_DELEGATE_OneParam(FDataRegistryBatchAcquireCallback,EDataRegistryAcquireStatus)
```

Явное объявление · строки 532–532

```
Объявляет одноадресный делегат. Аргументы объявления — (FDataRegistryBatchAcquireCallback,EDataRegistryAcquireStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-602734"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 535 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDataRegistryCacheVersionCallback,class UDataRegistry *)
```

Явное объявление · строки 535–535

```
Объявляет многоадресный делегат. Аргументы объявления — (FDataRegistryCacheVersionCallback,class UDataRegistry *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-602735"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 538 · prototype

```
DECLARE_MULTICAST_DELEGATE(FDataRegistrySubsystemInitializedCallback)
```

Явное объявление · строки 538–538

```
Объявляет многоадресный делегат. Аргументы объявления — (FDataRegistrySubsystemInitializedCallback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-602736"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 541 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPreLoadAllDataRegistriesCallback)
```

Явное объявление · строки 541–541

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreLoadAllDataRegistriesCallback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-602737"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/DataRegistryTypes.h, строка 544 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-602738"></a>

## FSoftDataRegistryOrTable::FSoftDataRegistryOrTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 20 · prototype

```
FSoftDataRegistryOrTable::FSoftDataRegistryOrTable()
```

[Разбор связанной реализации](symbols-0603.md#sym-602422)

<a id="sym-602739"></a>

## FSoftDataRegistryOrTable::FSoftDataRegistryOrTable

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 21 · prototype

```
FSoftDataRegistryOrTable::FSoftDataRegistryOrTable(const UDataTable * InDataTable,const FDataRegistryType & InRegistryType)
```

[Разбор связанной реализации](symbols-0603.md#sym-602423)

<a id="sym-602740"></a>

## FSoftDataRegistryOrTable::Serialize

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 23 · prototype

```
bool FSoftDataRegistryOrTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0603.md#sym-602424)

<a id="sym-602741"></a>

## FSoftDataRegistryOrTable::Matches

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 26 · prototype

```
bool FSoftDataRegistryOrTable::Matches(const UDataTable * InTable) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602429)

Комментарий исходника

```
Method to check if the given table matches the value in this struct
```

<a id="sym-602742"></a>

## FSoftDataRegistryOrTable::Matches

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 29 · prototype

```
bool FSoftDataRegistryOrTable::Matches(const UDataRegistry * InRegistry) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602430)

Комментарий исходника

```
Method to check if the given registry matches the value in this struct
```

<a id="sym-602743"></a>

## FSoftDataRegistryOrTable::Matches

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 32 · prototype

```
bool FSoftDataRegistryOrTable::Matches(const FDataRegistryOrTableRow & RegistryOrTableId) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602431)

Комментарий исходника

```
Method to check if the given FDataRegistryOrTableRow matches the value in this struct
```

<a id="sym-602744"></a>

## FSoftDataRegistryOrTable::IsValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 35 · prototype

```
bool FSoftDataRegistryOrTable::IsValid() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602432)

Комментарий исходника

```
Method to check validity of this struct (Checks that the registry or data table is set)
```

<a id="sym-602745"></a>

## FSoftDataRegistryOrTable::ForEachItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 38 · function

```
void FSoftDataRegistryOrTable::ForEachItem(const FString & ContextString,TFunctionRef<void (const FName & Name,const T & Item)> Predicate) const
```

AST · строки 38–61

```
40 Если (bUseDataRegistry)
42   Объявляет — const UDataRegistry* DataRegistry = GetDataRegistry();
43   Если (!DataRegistry)
45     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry found (%ls)  Registry:%ls", __FUNCTION__, *ContextString, *RegistryType.GetName().ToString())
46     Завершает вызов без значения
49   Вызывает DataRegistry->ForEachCachedItem<T>(ContextString, Predicate)
51 Иначе
53   Если (!Table)
55     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Data Table found (%ls)", __FUNCTION__, *ContextString)
56     Завершает вызов без значения
59   Вызывает Table->ForeachRow<T>(ContextString, Predicate)
```

<a id="sym-602746"></a>

## FSoftDataRegistryOrTable::GetItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 65 · function

```
void FSoftDataRegistryOrTable::GetItems(const TCHAR * ContextString,TArray<const T * > & Items) const
```

AST · строки 65–88

```
67 Если (bUseDataRegistry)
69   Объявляет — const UDataRegistry* DataRegistry = GetDataRegistry();
70   Если (!DataRegistry)
72     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry found (%ls)  Registry:%ls", __FUNCTION__, ContextString, *RegistryType.GetName().ToString())
73     Завершает вызов без значения
76   Вызывает DataRegistry->GetAllItems(ContextString, Items)
78 Иначе
80   Если (!Table)
82     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Data Table found (%ls)", __FUNCTION__, ContextString)
83     Завершает вызов без значения
86   Вызывает Table->GetAllRows<const T>(ContextString, Items)
```

<a id="sym-602747"></a>

## FSoftDataRegistryOrTable::GetAllItems

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 92 · function

```
void FSoftDataRegistryOrTable::GetAllItems(const FString & ContextString,TArray<T * > & Items) const
```

AST · строки 92–95

```
94 Вызывает GetItems<T>(*ContextString, Items)
```

<a id="sym-602748"></a>

## FSoftDataRegistryOrTable::GetItemNames

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 98 · function

```
void FSoftDataRegistryOrTable::GetItemNames(TArray<FName> & ItemNames) const
```

AST · строки 98–121

```
100 Если (bUseDataRegistry)
102   Объявляет — const UDataRegistry* DataRegistry = GetDataRegistry();
103   Если (!DataRegistry)
105     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry found  Registry:%ls", __FUNCTION__, *RegistryType.GetName().ToString())
106     Завершает вызов без значения
109   Вызывает DataRegistry->GetItemNames(ItemNames)
111 Иначе
113   Если (!Table)
115     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Data Table found", __FUNCTION__)
116     Завершает вызов без значения
119   Записывает в ItemNames значение Table->GetRowNames()
```

<a id="sym-602749"></a>

## FSoftDataRegistryOrTable::GetName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 123 · function

```
FString FSoftDataRegistryOrTable::GetName() const
```

AST · строки 123–140

```
125 Если (bUseDataRegistry)
127   Объявляет — const UDataRegistry* DataRegistry = GetDataRegistry();
128   Если (DataRegistry)
130     Возвращает DataRegistry->GetName()
134 Если (Table)
136   Возвращает Table->GetName()
139 Возвращает TEXT("")
```

<a id="sym-602750"></a>

## FSoftDataRegistryOrTable::SerializeFromMismatchedTag

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 143 · prototype

```
bool FSoftDataRegistryOrTable::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0603.md#sym-602425)

Комментарий исходника

```
Used to upgrade a SoftObjectPtr to a FSoftDataRegistryOrTable
```

<a id="sym-602751"></a>

## FSoftDataRegistryOrTable::IsLoaded

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 146 · prototype

```
bool FSoftDataRegistryOrTable::IsLoaded() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602426)

Комментарий исходника

```
Returns whether or not the registry or table is loaded
```

<a id="sym-602752"></a>

## FSoftDataRegistryOrTable::LoadAsync

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 153 · prototype

```
void FSoftDataRegistryOrTable::LoadAsync(FStreamableDelegate DelegateToCall)
```

[Разбор связанной реализации](symbols-0603.md#sym-602427)

Комментарий исходника

```
Requests an async load of a data table using the StreamableManager and then execute the callback, which will happen even if the load fails.
NOTE: Data registries cannot be loaded this way because they must be registered with the data registry subsystem.
@param DelegateToCall		Delegate to call when load finishes. Will be called on the next tick if asset is already loaded, or many seconds later
```

<a id="sym-602753"></a>

## FSoftDataRegistryOrTable::GetStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 158 · prototype

```
const UScriptStruct * FSoftDataRegistryOrTable::GetStruct() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602434)

Комментарий исходника

```
Returns the script struct used by this data registry or table
```

<a id="sym-602754"></a>

## FSoftDataRegistryOrTable::GetRegistryOrTableRow

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 161 · prototype

```
FDataRegistryOrTableRow FSoftDataRegistryOrTable::GetRegistryOrTableRow(FName RowName) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602428)

Комментарий исходника

```
Method to get a FDataRegistryOrTableRow from the given row name
```

<a id="sym-602755"></a>

## FSoftDataRegistryOrTable::GetDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 177 · prototype

```
const UDataRegistry * FSoftDataRegistryOrTable::GetDataRegistry() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602433)

Комментарий исходника

```
Method to get the Data Registry
```

<a id="sym-602756"></a>

## FDataRegistryOrTableRow::FDataRegistryOrTableRow

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 197 · prototype

```
FDataRegistryOrTableRow::FDataRegistryOrTableRow()
```

[Разбор связанной реализации](symbols-0603.md#sym-602437)

<a id="sym-602757"></a>

## FDataRegistryOrTableRow::FDataRegistryOrTableRow

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 198 · prototype

```
FDataRegistryOrTableRow::FDataRegistryOrTableRow(const FDataTableRowHandle & RowHandle)
```

[Разбор связанной реализации](symbols-0603.md#sym-602438)

<a id="sym-602758"></a>

## FDataRegistryOrTableRow::FDataRegistryOrTableRow

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 199 · prototype

```
FDataRegistryOrTableRow::FDataRegistryOrTableRow(const FDataRegistryId & RegistryId)
```

[Разбор связанной реализации](symbols-0603.md#sym-602439)

<a id="sym-602759"></a>

## FDataRegistryOrTableRow::SerializeFromMismatchedTag

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 202 · prototype

```
bool FDataRegistryOrTableRow::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0603.md#sym-602435)

Комментарий исходника

```
Used to upgrade a FDataTableHandle to a FDataRegistryOrTableRow
```

<a id="sym-602760"></a>

## FDataRegistryOrTableRow::GetDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 205 · prototype

```
const UDataRegistry * FDataRegistryOrTableRow::GetDataRegistry() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602442)

Комментарий исходника

```
Method to get the Data Registry for the given registry id
```

<a id="sym-602761"></a>

## FDataRegistryOrTableRow::GetItem

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 208 · function

```
const T * FDataRegistryOrTableRow::GetItem(const TCHAR * ContextString) const
```

AST · строки 208–223

```
210 Если (bUseDataRegistryId)
212   Объявляет — const UDataRegistry* EventRegistry = GetDataRegistry();
213   Если (!EventRegistry)
215     Вызывает UE_LOGF(LogDataRegistry, Warning, "[%s] No Registry found  Registry:%ls", __FUNCTION__, *DataRegistryId.RegistryType.GetName().ToString())
216     Возвращает nullptr
219   Возвращает EventRegistry->GetCachedItem<T>(DataRegistryId)
222 Возвращает DataTableRow.GetRow<T>(ContextString)
```

<a id="sym-602762"></a>

## FDataRegistryOrTableRow::GetStruct

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 229 · prototype

```
const UScriptStruct * FDataRegistryOrTableRow::GetStruct() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602436)

Комментарий исходника

```
Returns the script struct used for the data registry item or data table row. Only works for data registries that
are registered
```

<a id="sym-602763"></a>

## FDataRegistryOrTableRow::ToString

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 231 · prototype

```
FString FDataRegistryOrTableRow::ToString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602440)

<a id="sym-602764"></a>

## FDataRegistryOrTableRow::GetItemName

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 233 · prototype

```
FName FDataRegistryOrTableRow::GetItemName() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602441)

<a id="sym-602765"></a>

## FDataRegistryOrTableRow::IsValid

Plugins/Runtime/DataRegistry/Source/DataRegistry/Public/SoftDataRegistryOrTable.h, строка 236 · prototype

```
bool FDataRegistryOrTableRow::IsValid() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602443)

Комментарий исходника

```
method to check validity of this row
```

<a id="sym-602766"></a>

## UAssetDefinition_DataRegistry::OpenAssets

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/AssetDefinition_DataRegistry.cpp, строка 6 · function

```
EAssetCommandResult UAssetDefinition_DataRegistry::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 6–13

```
8 Перебор — for (UDataRegistry* DataRegistry : OpenArgs.LoadObjects<UDataRegistry>())
10   Вызывает FDataRegistryEditorToolkit::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, DataRegistry)
12 Возвращает EAssetCommandResult::Handled
```

<a id="sym-602767"></a>

## UAssetDefinition_DataRegistry::GetAssetDisplayName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/AssetDefinition_DataRegistry.h, строка 14 · function

```
FText UAssetDefinition_DataRegistry::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_DataRegistry", "Data Registry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_DataRegistry", "Data Registry")
```

<a id="sym-602768"></a>

## UAssetDefinition_DataRegistry::GetAssetClass

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/AssetDefinition_DataRegistry.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataRegistry::GetAssetClass() const
```

Возвращает результат UDataRegistry::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UDataRegistry::StaticClass()
```

<a id="sym-602769"></a>

## UAssetDefinition_DataRegistry::GetAssetColor

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/AssetDefinition_DataRegistry.h, строка 16 · function

```
FLinearColor UAssetDefinition_DataRegistry::GetAssetColor() const
```

Возвращает результат FColor с аргументами 140, 62, 35. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FColor(140, 62, 35)
```

<a id="sym-602770"></a>

## UAssetDefinition_DataRegistry::GetAssetCategories

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/AssetDefinition_DataRegistry.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataRegistry::GetAssetCategories() const
```

AST · строки 17–24

```
19 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "AssetDefinition_DataRegistrySubMenu", "Data Table"), ECategoryMenuType::Section) };
23 Возвращает Categories
```

<a id="sym-602771"></a>

## UAssetDefinition_DataRegistry::OpenAssets

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/AssetDefinition_DataRegistry.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_DataRegistry::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602766)

<a id="sym-602772"></a>

## FDataRegistryGraphPanelPinFactory::CreatePin

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorModule.cpp, строка 20 · function

```
TSharedPtr<class SGraphPin> FDataRegistryGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 20–32

```
22 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && InPin->PinType.PinSubCategoryObject == FDataRegistryId::StaticStruct())
24   Возвращает SNew(SGraphPinStructInstance, InPin).StructEditWrapper(FDataRegistryIdEditWrapper::StaticStruct())
26 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && InPin->PinType.PinSubCategoryObject == FDataRegistryType::StaticStruct())
28   Возвращает SNew(SDataRegistryTypeGraphPin, InPin)
31 Возвращает nullptr
```

<a id="sym-602773"></a>

## FDataRegistryEditorModule::StartupModule

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorModule.cpp, строка 35 · function

```
void FDataRegistryEditorModule::StartupModule()
```

AST · строки 35–55

```
38 Если (!IsRunningCommandlet())
41   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
42   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("DataRegistryId", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataRegistryIdCustomization::MakeInstance))
43   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("DataRegistryType", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataRegistryTypeCustomization::MakeInstance))
44   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("DataRegistryOrTableRow", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataRegistryOrTableRowCustomization::MakeInstance))
45   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("SoftDataRegistryOrTable", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoftDataRegistryOrTableCustomization::MakeInstance))
46   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
49   Записывает в DataRegistryGraphPanelPinFactory значение MakeShareable(new FDataRegistryGraphPanelPinFactory())
50   Вызывает FEdGraphUtilities::RegisterVisualPinFactory(DataRegistryGraphPanelPinFactory)
53 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
54 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-602774"></a>

## FDataRegistryEditorModule::ShutdownModule

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorModule.cpp, строка 57 · function

```
void FDataRegistryEditorModule::ShutdownModule()
```

AST · строки 57–79

```
59 Если (!IsRunningCommandlet() && UObjectInitialized() && !IsEngineExitRequested())
61   Если (DataRegistryGraphPanelPinFactory.IsValid())
63     Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(DataRegistryGraphPanelPinFactory)
66   Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
68     Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
70     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("SoftDataRegistryOrTable")
71     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("DataRegistryOrTableRow")
72     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("DataRegistryType")
73     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("DataRegistryId")
77 Вызывает MenuExtensibilityManager.Reset()
78 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-602775"></a>

## FDataRegistryEditorModule::MakeDataRegistryTypeSelector

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorModule.cpp, строка 81 · function

```
TSharedRef<SWidget> FDataRegistryEditorModule::MakeDataRegistryTypeSelector(FOnGetDataRegistryDisplayText OnGetDisplayText,FOnSetDataRegistryType OnSetType,bool bAllowClear,FName FilterStructName)
```

AST · строки 81–94

```
83 Объявляет — FOnGetPropertyComboBoxStrings GetStrings = FOnGetPropertyComboBoxStrings::CreateStatic(&FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings, bAllowClear, FilterStructName);
84 Объявляет — FOnGetPropertyComboBoxValue GetValue = FOnGetPropertyComboBoxValue::CreateLambda([OnGetDisplayText] { return OnGetDisplayText.Execute().ToString(); });
88 Объявляет — FOnPropertyComboBoxValueSelected SetValue = FOnPropertyComboBoxValueSelected::CreateLambda([OnSetType](const FString& StringValue) { OnSetType.Execute(FName(*StringValue)); });
93 Возвращает PropertyCustomizationHelpers::MakePropertyComboBox(nullptr, GetStrings, GetValue, SetValue)
```

<a id="sym-602776"></a>

## FDataRegistryEditorModule::MakeDataRegistryTypeSelector::__anon6135d0af0102

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorModule.cpp, строка 85 · function

```
FDataRegistryEditorModule::MakeDataRegistryTypeSelector::__anon6135d0af0102
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [OnGetDisplayText]
86 Возвращает OnGetDisplayText.Execute().ToString()
```

<a id="sym-602777"></a>

## FDataRegistryEditorModule::MakeDataRegistryTypeSelector::__anon6135d0af0202

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorModule.cpp, строка 89 · function

```
FDataRegistryEditorModule::MakeDataRegistryTypeSelector::__anon6135d0af0202(const FString& StringValue)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [OnSetType]
90 Вызывает OnSetType.Execute(FName(*StringValue))
```

<a id="sym-602778"></a>

## FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorModule.cpp, строка 96 · function

```
void FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems,bool bAllowClear,FName FilterStructName)
```

AST · строки 96–124

```
98 Объявляет — UDataRegistrySubsystem* Subsystem = GEngine->GetEngineSubsystem<UDataRegistrySubsystem>();
100 Если (ensure(Subsystem))
102   Объявляет — TArray<UDataRegistry*> RegistryArray;
103   Вызывает Subsystem->GetAllRegistries(RegistryArray, true)
106   Если (bAllowClear)
109     Вызывает OutComboBoxStrings.Add(MakeShared<FString>(LOCTEXT("NoType", "None").ToString()))
110     Вызывает OutToolTips.Add(SNew(SToolTip).Text(LOCTEXT("NoType", "None")))
111     Вызывает OutRestrictedItems.Add(false)
114   Перебор — for (UDataRegistry* Registry : RegistryArray)
116     Если (Registry->DoesItemStructMatchFilter(FilterStructName))
118       Вызывает OutComboBoxStrings.Add(MakeShared<FString>(Registry->GetRegistryType().ToString()))
119       Вызывает OutToolTips.Add(SNew(SToolTip).Text(Registry->GetRegistryDescription()))
120       Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-602779"></a>

## FDataRegistryEditorModule::MakeDataRegistryItemNameSelector

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorModule.cpp, строка 126 · function

```
TSharedRef<SWidget> FDataRegistryEditorModule::MakeDataRegistryItemNameSelector(FOnGetDataRegistryDisplayText OnGetDisplayText,FOnGetDataRegistryId OnGetId,FOnSetDataRegistryId OnSetId,FOnGetCustomDataRegistryItemNames OnGetCustomItemNames,bool bAllowClear)
```

AST · строки 126–134

```
128 Возвращает SNew(SDataRegistryItemNameWidget) .OnGetDisplayText(OnGetDisplayText) .OnGetId(OnGetId) .OnSetId(OnSetId) .OnGetCustomItemNames(OnGetCustomItemNames) .bAllowClear(bAllowClear)
```

<a id="sym-602780"></a>

## FDataRegistryEditorToolkit::FDataRegistryEditorToolkit

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 38 · function

```
FDataRegistryEditorToolkit::FDataRegistryEditorToolkit()
```

AST · строки 38–44

```
39 Инициализирует — : RowNameColumnWidth(0) , RowNumberColumnWidth(0) , HighlightedVisibleRowIndex(INDEX_NONE) , SortMode(EColumnSortMode::Ascending)
43 Пустое тело функции.
```

<a id="sym-602781"></a>

## FDataRegistryEditorToolkit::~FDataRegistryEditorToolkit

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 46 · function

```
FDataRegistryEditorToolkit::~FDataRegistryEditorToolkit()
```

AST · строки 46–49

```
47 Пустое тело функции.
```

<a id="sym-602782"></a>

## FDataRegistryEditorToolkit::CreateEditor

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 51 · function

```
TSharedRef<FDataRegistryEditorToolkit> FDataRegistryEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UDataRegistry * InDataRegistry)
```

AST · строки 51–56

```
53 Объявляет — TSharedRef<FDataRegistryEditorToolkit> NewEditor(new FDataRegistryEditorToolkit());
54 Вызывает NewEditor->InitDataRegistryEditor(Mode, InitToolkitHost, InDataRegistry)
55 Возвращает NewEditor
```

<a id="sym-602783"></a>

## FDataRegistryEditorToolkit::GetToolkitFName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 58 · function

```
FName FDataRegistryEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "DataRegistryEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FName("DataRegistryEditor")
```

<a id="sym-602784"></a>

## FDataRegistryEditorToolkit::GetBaseToolkitName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 63 · function

```
FText FDataRegistryEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "DataRegistry Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LOCTEXT("AppLabel", "DataRegistry Editor")
```

<a id="sym-602785"></a>

## FDataRegistryEditorToolkit::GetWorldCentricTabPrefix

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 68 · function

```
FString FDataRegistryEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 68–71

```
70 Возвращает LOCTEXT("WorldCentricTabPrefix", "DataRegistry ").ToString()
```

<a id="sym-602786"></a>

## FDataRegistryEditorToolkit::GetWorldCentricTabColorScale

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 73 · function

```
FLinearColor FDataRegistryEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FLinearColor(0.0f, 0.0f, 0.2f, 0.5f)
```

<a id="sym-602787"></a>

## FDataRegistryEditorToolkit::RegisterTabSpawners

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 78 · function

```
void FDataRegistryEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 78–86

```
80 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_DataRegistryEditor", "Data Registry Editor"))
82 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
84 Вызывает CreateAndRegisterRowListTab(InTabManager)
85 Вызывает CreateAndRegisterPropertiesTab(InTabManager)
```

<a id="sym-602788"></a>

## FDataRegistryEditorToolkit::UnregisterTabSpawners

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 88 · function

```
void FDataRegistryEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 88–97

```
90 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
92 Вызывает InTabManager->UnregisterTabSpawner(RowListTabId)
93 Вызывает InTabManager->UnregisterTabSpawner(PropertiesTabId)
95 Вызывает RowListTabWidget.Reset()
96 Вызывает DetailsView.Reset()
```

<a id="sym-602789"></a>

## FDataRegistryEditorToolkit::CreateAndRegisterRowListTab

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 99 · function

```
void FDataRegistryEditorToolkit::CreateAndRegisterRowListTab(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 99–106

```
101 Записывает в RowListTabWidget значение CreateContentBox()
103 Вызывает InTabManager->RegisterTabSpawner(RowListTabId, FOnSpawnTab::CreateSP(this, &FDataRegistryEditorToolkit::SpawnTab_RowList)) .SetDisplayName(LOCTEXT("RowListTab", "RowList")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-602790"></a>

## FDataRegistryEditorToolkit::CreateAndRegisterPropertiesTab

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 108 · function

```
void FDataRegistryEditorToolkit::CreateAndRegisterPropertiesTab(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 108–118

```
110 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
111 Объявляет — FDetailsViewArgs DetailsViewArgs;
112 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
113 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
115 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FDataRegistryEditorToolkit::SpawnTab_Properties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Properties")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-602791"></a>

## FDataRegistryEditorToolkit::InitDataRegistryEditor

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 120 · function

```
void FDataRegistryEditorToolkit::InitDataRegistryEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataRegistry * Registry)
```

AST · строки 120–170

```
122 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_DataRegistryEditor_Layout") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->SetHideTabWell(true) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(RowListTabId, ETabState::OpenedTab) ) ) );
151 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
152 Объявляет — const bool bCreateDefaultToolbar = true;
153 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, AppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, Registry)
155 Объявляет — FDataRegistryEditorModule& DataRegistryEditorModule = FDataRegistryEditorModule::Get();
156 Вызывает AddMenuExtender(DataRegistryEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
158 Объявляет — TSharedPtr<FExtender> ToolbarExtender = DataRegistryEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects());
159 Вызывает ExtendToolbar(ToolbarExtender)
161 Вызывает AddToolbarExtender(ToolbarExtender)
163 Вызывает RegenerateMenusAndToolbars()
165 Если (DetailsView.IsValid())
168   Вызывает DetailsView->SetObject(GetEditingObject())
```

<a id="sym-602792"></a>

## FDataRegistryEditorToolkit::GetDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 172 · function

```
const UDataRegistry * FDataRegistryEditorToolkit::GetDataRegistry() const
```

AST · строки 172–175

```
174 Возвращает Cast<const UDataRegistry>(GetEditingObject())
```

<a id="sym-602793"></a>

## FDataRegistryEditorToolkit::GetEditableDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 177 · function

```
UDataRegistry * FDataRegistryEditorToolkit::GetEditableDataRegistry() const
```

AST · строки 177–180

```
179 Возвращает Cast<UDataRegistry>(GetEditingObject())
```

<a id="sym-602794"></a>

## FDataRegistryEditorToolkit::HandlePostChange

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 182 · function

```
void FDataRegistryEditorToolkit::HandlePostChange()
```

AST · строки 182–188

```
185 Объявляет — const FName CachedSelection = HighlightedRowName;
186 Записывает в HighlightedRowName значение NAME_None
187 Вызывает RefreshCachedDataRegistry(CachedSelection, true/*bUpdateEvenIfValid*/)
```

<a id="sym-602795"></a>

## FDataRegistryEditorToolkit::OnCopyClicked

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 190 · function

```
void FDataRegistryEditorToolkit::OnCopyClicked()
```

AST · строки 190–197

```
192 Объявляет — UDataRegistry* Registry = GetEditableDataRegistry();
193 Если (Registry)
195   Вызывает CopySelectedRow()
```

<a id="sym-602796"></a>

## FDataRegistryEditorToolkit::OnRefreshClicked

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 199 · function

```
void FDataRegistryEditorToolkit::OnRefreshClicked()
```

AST · строки 199–207

```
201 Объявляет — UDataRegistry* Registry = GetEditableDataRegistry();
202 Если (Registry)
204   Вызывает Registry->EditorRefreshRegistry()
205   Вызывает HandlePostChange()
```

<a id="sym-602797"></a>

## FDataRegistryEditorToolkit::OnDataAcquired

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 209 · function

```
void FDataRegistryEditorToolkit::OnDataAcquired(EDataRegistryAcquireStatus AcquireStatus)
```

AST · строки 209–214

```
211 Вызывает HandlePostChange()
213 Вызывает PendingSourceData.Empty()
```

<a id="sym-602798"></a>

## FDataRegistryEditorToolkit::SetDefaultSort

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 216 · function

```
void FDataRegistryEditorToolkit::SetDefaultSort()
```

AST · строки 216–220

```
218 Записывает в SortMode значение EColumnSortMode::Ascending
219 Записывает в SortByColumn значение FDataRegistryEditorToolkit::RowNumberColumnId
```

<a id="sym-602799"></a>

## FDataRegistryEditorToolkit::GetColumnSortMode

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 222 · function

```
EColumnSortMode::Type FDataRegistryEditorToolkit::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 222–230

```
224 Если (SortByColumn != ColumnId)
226   Возвращает EColumnSortMode::None
229 Возвращает SortMode
```

<a id="sym-602800"></a>

## FDataRegistryEditorToolkit::OnColumnSortModeChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 232 · function

```
void FDataRegistryEditorToolkit::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 232–282

```
234 Объявляет — int32 ColumnIndex;
236 Записывает в SortMode значение InSortMode
237 Записывает в SortByColumn значение ColumnId
239 Цикл — for (ColumnIndex = 0; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
241   Если (AvailableColumns[ColumnIndex]->ColumnId == ColumnId)
243     Выходит из ближайшего цикла или switch — break;
247 Если (AvailableColumns.IsValidIndex(ColumnIndex))
249   Если (InSortMode == EColumnSortMode::Ascending)
251     Вызывает VisibleRows.Sort([ColumnIndex](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { int32 Result = (first->CellData[ColumnIndex].ToString()).Compare(second->CellData[ColumnIndex].ToString()); if (!Result) { return first->RowNum < second->RowNum; } return Result < 0; })
265   Иначе
265     Если (InSortMode == EColumnSortMode::Descending)
267       Вызывает VisibleRows.Sort([ColumnIndex](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { int32 Result = (first->CellData[ColumnIndex].ToString()).Compare(second->CellData[ColumnIndex].ToString()); if (!Result) { return first->RowNum > second->RowNum; } return Result > 0; })
281 Вызывает CellsListView->RequestListRefresh()
```

<a id="sym-602801"></a>

## FDataRegistryEditorToolkit::OnColumnSortModeChanged::__anona1b10c8f0102

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 252 · function

```
FDataRegistryEditorToolkit::OnColumnSortModeChanged::__anona1b10c8f0102(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 252–262

```
251 Захват лямбды — [ColumnIndex]
253 Объявляет — int32 Result = (first->CellData[ColumnIndex].ToString()).Compare(second->CellData[ColumnIndex].ToString());
255 Если (!Result)
257   Возвращает first->RowNum < second->RowNum
261 Возвращает Result < 0
```

<a id="sym-602802"></a>

## FDataRegistryEditorToolkit::OnColumnSortModeChanged::__anona1b10c8f0202

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 268 · function

```
FDataRegistryEditorToolkit::OnColumnSortModeChanged::__anona1b10c8f0202(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 268–277

```
267 Захват лямбды — [ColumnIndex]
269 Объявляет — int32 Result = (first->CellData[ColumnIndex].ToString()).Compare(second->CellData[ColumnIndex].ToString());
271 Если (!Result)
273   Возвращает first->RowNum > second->RowNum
276 Возвращает Result > 0
```

<a id="sym-602803"></a>

## FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 284 · function

```
void FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 284–305

```
286 Записывает в SortMode значение InSortMode
287 Записывает в SortByColumn значение ColumnId
289 Если (InSortMode == EColumnSortMode::Ascending)
291   Вызывает VisibleRows.Sort([](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { return first->RowNum < second->RowNum; })
296 Иначе
296   Если (InSortMode == EColumnSortMode::Descending)
298     Вызывает VisibleRows.Sort([](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { return first->RowNum > second->RowNum; })
304 Вызывает CellsListView->RequestListRefresh()
```

<a id="sym-602804"></a>

## FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged::__anona1b10c8f0302

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 292 · function

```
FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged::__anona1b10c8f0302(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — []
293 Возвращает first->RowNum < second->RowNum
```

<a id="sym-602805"></a>

## FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged::__anona1b10c8f0402

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 299 · function

```
FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged::__anona1b10c8f0402(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — []
300 Возвращает first->RowNum > second->RowNum
```

<a id="sym-602806"></a>

## FDataRegistryEditorToolkit::OnColumnNameSortModeChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 307 · function

```
void FDataRegistryEditorToolkit::OnColumnNameSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 307–328

```
309 Записывает в SortMode значение InSortMode
310 Записывает в SortByColumn значение ColumnId
312 Если (InSortMode == EColumnSortMode::Ascending)
314   Вызывает VisibleRows.Sort([](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { return (first->DisplayName).ToString() < (second->DisplayName).ToString(); })
319 Иначе
319   Если (InSortMode == EColumnSortMode::Descending)
321     Вызывает VisibleRows.Sort([](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { return (first->DisplayName).ToString() > (second->DisplayName).ToString(); })
327 Вызывает CellsListView->RequestListRefresh()
```

<a id="sym-602807"></a>

## FDataRegistryEditorToolkit::OnColumnNameSortModeChanged::__anona1b10c8f0502

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 315 · function

```
FDataRegistryEditorToolkit::OnColumnNameSortModeChanged::__anona1b10c8f0502(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — []
316 Возвращает (first->DisplayName).ToString() < (second->DisplayName).ToString()
```

<a id="sym-602808"></a>

## FDataRegistryEditorToolkit::OnColumnNameSortModeChanged::__anona1b10c8f0602

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 322 · function

```
FDataRegistryEditorToolkit::OnColumnNameSortModeChanged::__anona1b10c8f0602(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — []
323 Возвращает (first->DisplayName).ToString() > (second->DisplayName).ToString()
```

<a id="sym-602809"></a>

## FDataRegistryEditorToolkit::SetHighlightedRow

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 330 · function

```
void FDataRegistryEditorToolkit::SetHighlightedRow(FName Name)
```

AST · строки 330–370

```
332 Если (Name == HighlightedRowName)
334   Завершает вызов без значения
337 Если (Name.IsNone())
339   Записывает в HighlightedRowName значение NAME_None
340   Вызывает CellsListView->ClearSelection()
341   Записывает в HighlightedVisibleRowIndex значение INDEX_NONE
343 Иначе
345   Записывает в HighlightedRowName значение Name
347   Объявляет — FDataTableEditorRowListViewDataPtr* NewSelectionPtr = NULL;
348   Цикл — for (HighlightedVisibleRowIndex = 0; HighlightedVisibleRowIndex < VisibleRows.Num(); ++HighlightedVisibleRowIndex)
350     Если (VisibleRows[HighlightedVisibleRowIndex]->RowId == Name)
352       Записывает в NewSelectionPtr значение &(VisibleRows[HighlightedVisibleRowIndex])
354       Выходит из ближайшего цикла или switch — break;
359   Если (NewSelectionPtr)
361     Вызывает CellsListView->SetSelection(*NewSelectionPtr)
363     Вызывает CellsListView->RequestScrollIntoView(*NewSelectionPtr)
365   Иначе
367     Вызывает CellsListView->ClearSelection()
```

<a id="sym-602810"></a>

## FDataRegistryEditorToolkit::ExtendToolbar

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 372 · function

```
void FDataRegistryEditorToolkit::ExtendToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 372–380

```
374 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FDataRegistryEditorToolkit::FillToolbar) )
```

<a id="sym-602811"></a>

## FDataRegistryEditorToolkit::FillToolbar

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 382 · function

```
void FDataRegistryEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 382–402

```
384 Вызывает ToolbarBuilder.BeginSection("DataRegistryCommands")
386 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FDataRegistryEditorToolkit::OnRefreshClicked)), NAME_None, LOCTEXT("RefreshText", "Refresh"), LOCTEXT("RefreshTooltip", "Refresh the registry preview window"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.ReimportAsset"))
393 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FDataRegistryEditorToolkit::OnCopyClicked)), NAME_None, LOCTEXT("CopyIconText", "Copy"), LOCTEXT("CopyToolTip", "Copy the currently selected row"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DataTableEditor.Copy"))
401 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-602812"></a>

## FDataRegistryEditorToolkit::GetRowTextColor

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 404 · function

```
FSlateColor FDataRegistryEditorToolkit::GetRowTextColor(FName RowName) const
```

AST · строки 404–411

```
406 Если (RowName == HighlightedRowName)
408   Возвращает FSlateColor(FColorList::Orange)
410 Возвращает FSlateColor::UseForeground()
```

<a id="sym-602813"></a>

## FDataRegistryEditorToolkit::GetSourceItemForName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 413 · function

```
const FDataRegistrySourceItemId * FDataRegistryEditorToolkit::GetSourceItemForName(FName DebugName) const
```

Возвращает результат SourceItemMap.Find с аргументами DebugName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает SourceItemMap.Find(DebugName)
```

<a id="sym-602814"></a>

## FDataRegistryEditorToolkit::GetCellText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 418 · function

```
FText FDataRegistryEditorToolkit::GetCellText(FDataTableEditorRowListViewDataPtr InRowDataPointer,int32 ColumnIndex) const
```

AST · строки 418–426

```
420 Если (InRowDataPointer.IsValid() && ColumnIndex < InRowDataPointer->CellData.Num())
422   Возвращает InRowDataPointer->CellData[ColumnIndex]
425 Возвращает FText()
```

<a id="sym-602815"></a>

## FDataRegistryEditorToolkit::GetCellToolTipText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 428 · function

```
FText FDataRegistryEditorToolkit::GetCellToolTipText(FDataTableEditorRowListViewDataPtr InRowDataPointer,int32 ColumnIndex) const
```

AST · строки 428–443

```
430 Объявляет — FText TooltipText;
432 Если (ColumnIndex < AvailableColumns.Num())
434   Записывает в TooltipText значение AvailableColumns[ColumnIndex]->DisplayName
437 Если (InRowDataPointer.IsValid() && ColumnIndex < InRowDataPointer->CellData.Num())
439   Записывает в TooltipText значение FText::Format(LOCTEXT("ColumnRowNameFmt", "{0}: {1}"), TooltipText, InRowDataPointer->CellData[ColumnIndex])
442 Возвращает TooltipText
```

<a id="sym-602816"></a>

## FDataRegistryEditorToolkit::GetRowNumberColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 445 · function

```
float FDataRegistryEditorToolkit::GetRowNumberColumnWidth() const
```

AST · строки 445–448

```
447 Возвращает RowNumberColumnWidth
```

<a id="sym-602817"></a>

## FDataRegistryEditorToolkit::RefreshRowNumberColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 450 · function

```
void FDataRegistryEditorToolkit::RefreshRowNumberColumnWidth()
```

AST · строки 450–463

```
453 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
454 Объявляет — const FTextBlockStyle& CellTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("DataTableEditor.CellText");
455 Объявляет — const float CellPadding = 10.0f;
457 Перебор — for (const FDataTableEditorRowListViewDataPtr& RowData : AvailableRows)
459   Объявляет — const float RowNumberWidth = FontMeasure->Measure(FString::FromInt(RowData->RowNum), CellTextStyle.Font).X + CellPadding;
460   Записывает в RowNumberColumnWidth значение FMath::Max(RowNumberColumnWidth, RowNumberWidth)
```

<a id="sym-602818"></a>

## FDataRegistryEditorToolkit::OnRowNumberColumnResized

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 465 · function

```
void FDataRegistryEditorToolkit::OnRowNumberColumnResized(const float NewWidth)
```

Выполняет присваивание RowNumberColumnWidth из NewWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–468

```
467 Записывает в RowNumberColumnWidth значение NewWidth
```

<a id="sym-602819"></a>

## FDataRegistryEditorToolkit::GetRowNameColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 470 · function

```
float FDataRegistryEditorToolkit::GetRowNameColumnWidth() const
```

AST · строки 470–473

```
472 Возвращает RowNameColumnWidth
```

<a id="sym-602820"></a>

## FDataRegistryEditorToolkit::RefreshRowNameColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 475 · function

```
void FDataRegistryEditorToolkit::RefreshRowNameColumnWidth()
```

AST · строки 475–488

```
478 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
479 Объявляет — const FTextBlockStyle& CellTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("DataTableEditor.CellText");
480 Объявляет — static const float CellPadding = 10.0f;
482 Перебор — for (const FDataTableEditorRowListViewDataPtr& RowData : AvailableRows)
484   Объявляет — const float RowNameWidth = FontMeasure->Measure(RowData->DisplayName, CellTextStyle.Font).X + CellPadding;
485   Записывает в RowNameColumnWidth значение FMath::Max(RowNameColumnWidth, RowNameWidth)
```

<a id="sym-602821"></a>

## FDataRegistryEditorToolkit::GetColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 490 · function

```
float FDataRegistryEditorToolkit::GetColumnWidth(const int32 ColumnIndex) const
```

AST · строки 490–497

```
492 Если (ColumnWidths.IsValidIndex(ColumnIndex))
494   Возвращает ColumnWidths[ColumnIndex].CurrentWidth
496 Возвращает 0.0f
```

<a id="sym-602822"></a>

## FDataRegistryEditorToolkit::OnColumnResized

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 499 · function

```
void FDataRegistryEditorToolkit::OnColumnResized(const float NewWidth,const int32 ColumnIndex)
```

AST · строки 499–507

```
501 Если (ColumnWidths.IsValidIndex(ColumnIndex))
503   Объявляет — FColumnWidth& ColumnWidth = ColumnWidths[ColumnIndex];
504   Записывает в ColumnWidth.bIsAutoSized значение false
505   Записывает в ColumnWidth.CurrentWidth значение NewWidth
```

<a id="sym-602823"></a>

## FDataRegistryEditorToolkit::OnRowNameColumnResized

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 509 · function

```
void FDataRegistryEditorToolkit::OnRowNameColumnResized(const float NewWidth)
```

Выполняет присваивание RowNameColumnWidth из NewWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–512

```
511 Записывает в RowNameColumnWidth значение NewWidth
```

<a id="sym-602824"></a>

## FDataRegistryEditorToolkit::MakeRowWidget

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 514 · function

```
TSharedRef<ITableRow> FDataRegistryEditorToolkit::MakeRowWidget(FDataTableEditorRowListViewDataPtr InRowDataPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 514–520

```
516 Возвращает SNew(SDataRegistryListViewRow, OwnerTable) .DataRegistryEditor(SharedThis(this)) .RowDataPtr(InRowDataPtr)
```

<a id="sym-602825"></a>

## FDataRegistryEditorToolkit::OnRowSelectionChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 522 · function

```
void FDataRegistryEditorToolkit::OnRowSelectionChanged(FDataTableEditorRowListViewDataPtr InNewSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 522–533

```
524 Объявляет — const bool bSelectionChanged = !InNewSelection.IsValid() || InNewSelection->RowId != HighlightedRowName;
525 Объявляет — const FName NewRowName = (InNewSelection.IsValid()) ? InNewSelection->RowId : NAME_None;
527 Вызывает SetHighlightedRow(NewRowName)
529 Если (bSelectionChanged)
```

<a id="sym-602826"></a>

## FDataRegistryEditorToolkit::CopySelectedRow

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 535 · function

```
void FDataRegistryEditorToolkit::CopySelectedRow()
```

AST · строки 535–554

```
537 Объявляет — const FDataRegistrySourceItemId* FoundSource = GetSourceItemForName(HighlightedRowName);
538 Объявляет — UDataRegistry* Registry = Cast<UDataRegistry>(GetEditingObject());
540 Если (Registry && Registry->GetItemStruct() && FoundSource)
542   Объявляет — const uint8* FoundData = nullptr;
543   Объявляет — const UScriptStruct* FoundStruct = nullptr;
544   Вызывает Registry->GetCachedItemRawFromLookup(FoundData, FoundStruct, FoundSource->ItemId, FoundSource->CacheLookup)
546   Если (FoundData && FoundStruct)
548     Объявляет — FString ClipboardValue;
549     Вызывает FoundStruct->ExportText(ClipboardValue, FoundData, FoundData, Registry, PPF_Copy, nullptr)
551     Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardValue)
```

<a id="sym-602827"></a>

## FDataRegistryEditorToolkit::GetFilterText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 556 · function

```
FText FDataRegistryEditorToolkit::GetFilterText() const
```

AST · строки 556–559

```
558 Возвращает ActiveFilterText
```

<a id="sym-602828"></a>

## FDataRegistryEditorToolkit::OnFilterTextChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 561 · function

```
void FDataRegistryEditorToolkit::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 561–565

```
563 Записывает в ActiveFilterText значение InFilterText
564 Вызывает UpdateVisibleRows()
```

<a id="sym-602829"></a>

## FDataRegistryEditorToolkit::OnFilterTextCommitted

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 567 · function

```
void FDataRegistryEditorToolkit::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 567–574

```
569 Если (CommitInfo == ETextCommit::OnCleared)
571   Вызывает SearchBoxWidget->SetText(FText::GetEmpty())
572   Вызывает OnFilterTextChanged(FText::GetEmpty())
```

<a id="sym-602830"></a>

## FDataRegistryEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 576 · function

```
void FDataRegistryEditorToolkit::PostRegenerateMenusAndToolbars()
```

AST · строки 576–623

```
578 Объявляет — const UDataRegistry* DataRegistry = GetDataRegistry();
579 Если (DataRegistry)
581   Объявляет — const UUserDefinedStruct* UDS = Cast<const UUserDefinedStruct>(DataRegistry->GetItemStruct());
584   Объявляет — TSharedRef<SHorizontalBox> MenuOverlayBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("DataRegistryEditor_RowStructType", "Row Type: ")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .OnNavigate(this, &FDataRegistryEditorToolkit::OnEditDataTableStructClicked) .Text(FText::FromString(GetNameSafe(DataRegistry->GetItemStruct()))) .ToolTipText(LOCTEXT("DataRegistryStructToolTip", "Open the struct used for each row in this data table")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FDataRegistryEditorToolkit::OnFindRowInContentBrowserClicked) .Visibility(UDS ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("FindRowInCBToolTip", "Find struct in Content Browser")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) ] ];
621   Вызывает SetMenuOverlay(MenuOverlayBox)
```

<a id="sym-602831"></a>

## FDataRegistryEditorToolkit::OnFindRowInContentBrowserClicked

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 626 · function

```
FReply FDataRegistryEditorToolkit::OnFindRowInContentBrowserClicked()
```

AST · строки 626–637

```
628 Объявляет — const UDataRegistry* DataRegistry = GetDataRegistry();
629 Если (DataRegistry)
631   Объявляет — TArray<FAssetData> ObjectsToSync;
632   Вызывает ObjectsToSync.Add(FAssetData(DataRegistry->GetItemStruct()))
633   Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
636 Возвращает FReply::Handled()
```

<a id="sym-602832"></a>

## FDataRegistryEditorToolkit::OnEditDataTableStructClicked

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 639 · function

```
void FDataRegistryEditorToolkit::OnEditDataTableStructClicked()
```

AST · строки 639–650

```
641 Объявляет — const UDataRegistry* DataRegistry = GetDataRegistry();
642 Если (DataRegistry && DataRegistry->GetItemStruct())
644   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(DataRegistry->GetItemStruct()->GetPathName())
645   Если (FSourceCodeNavigation::CanNavigateToStruct(DataRegistry->GetItemStruct()))
647     Вызывает FSourceCodeNavigation::NavigateToStruct(DataRegistry->GetItemStruct())
```

<a id="sym-602833"></a>

## FDataRegistryEditorToolkit::RefreshCachedDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 652 · function

```
void FDataRegistryEditorToolkit::RefreshCachedDataRegistry(const FName InCachedSelection,const bool bUpdateEvenIfValid)
```

AST · строки 652–836

```
654 Объявляет — UDataRegistry* Registry = GetEditableDataRegistry();
655 Объявляет — TArray<FDataTableEditorColumnHeaderDataPtr> PreviousColumns = AvailableColumns;
657 Объявляет — TArray<FDataRegistrySourceItemId> SourceItems;
658 Объявляет — TMap<FName, uint8*> CachedItems;
660 Вызывает AvailableColumns.Empty()
661 Вызывает AvailableRows.Empty()
662 Вызывает SourceItemMap.Empty()
663 Объявляет — bool bNeedsResolvedName = false;
665 Объявляет — TArray<FDataRegistrySourceItemId> MissingData;
667 Если (Registry && Registry->GetItemStruct())
669   Вызывает Registry->GetAllSourceItems(SourceItems)
671   Перебор — for (FDataRegistrySourceItemId& SourceItem : SourceItems)
673     Объявляет — FName ItemKey = FName(*SourceItem.GetDebugString());
674     Если (ItemKey != NAME_None)
676       Объявляет — const uint8* FoundData = nullptr;
677       Объявляет — const UScriptStruct* FoundStruct = nullptr;
678       Вызывает Registry->GetCachedItemRawFromLookup(FoundData, FoundStruct, SourceItem.ItemId, SourceItem.CacheLookup)
680       Если (FoundData)
682         Вызывает CachedItems.Add(ItemKey, const_cast<uint8*>(FoundData))
683         Вызывает SourceItemMap.Add(ItemKey, SourceItem)
686         Если (SourceItem.ItemId.ItemName != SourceItem.SourceResolvedName)
688           Записывает в bNeedsResolvedName значение true
691       Иначе
693         Вызывает MissingData.Add(SourceItem)
699   Если (MissingData.Num() && PendingSourceData.Num() == 0)
701     Записывает в PendingSourceData значение MissingData
702     Вызывает Registry->BatchAcquireSourceItems(MissingData, FDataRegistryBatchAcquireCallback::CreateSP(this, &FDataRegistryEditorToolkit::OnDataAcquired))
705   Вызывает FDataTableEditorUtils::CacheDataForEditing(Registry->GetItemStruct(), CachedItems, AvailableColumns, AvailableRows)
707   Если (AvailableColumns.Num() > 0)
710     Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
711     Объявляет — const FTextBlockStyle& CellTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("DataTableEditor.CellText");
712     Объявляет — static const float CellPadding = 10.0f;
714     Объявляет — const int32 SourceColumnIdx = 0;
715     Объявляет — FDataTableEditorColumnHeaderDataPtr SourceColumn = MakeShareable(new FDataTableEditorColumnHeaderData());
716     Записывает в SourceColumn->ColumnId значение RowSourceColumnId
717     Записывает в SourceColumn->DisplayName значение LOCTEXT("ColumnNameSource", "Source")
718     Записывает в SourceColumn->Property значение nullptr
719     Записывает в SourceColumn->DesiredColumnWidth значение FontMeasure->Measure(SourceColumn->DisplayName, CellTextStyle.Font).X + CellPadding
720     Вызывает AvailableColumns.Insert(SourceColumn, SourceColumnIdx)
722     Объявляет — const int32 ResolvedColumnIdx = 1;
723     Объявляет — FDataTableEditorColumnHeaderDataPtr ResolvedColumn = nullptr;
724     Если (bNeedsResolvedName)
726       Записывает в ResolvedColumn значение MakeShareable(new FDataTableEditorColumnHeaderData())
727       Записывает в ResolvedColumn->ColumnId значение RowResolvedColumnId
728       Записывает в ResolvedColumn->DisplayName значение LOCTEXT("ColumnNameResolved", "Resolved Name")
729       Записывает в ResolvedColumn->Property значение nullptr
730       Записывает в ResolvedColumn->DesiredColumnWidth значение FontMeasure->Measure(ResolvedColumn->DisplayName, CellTextStyle.Font).X + CellPadding
731       Вызывает AvailableColumns.Insert(ResolvedColumn, ResolvedColumnIdx)
735     Перебор — for (FDataTableEditorRowListViewDataPtr RowPtr : AvailableRows)
737       Объявляет — const FDataRegistrySourceItemId* FoundSourceData = SourceItemMap.Find(RowPtr->RowId);
738       Если (RowPtr->CellData.Num() != AvailableColumns.Num() && FoundSourceData)
741         Записывает в RowPtr->DisplayName значение FText::FromName(FoundSourceData->ItemId.ItemName)
744         Объявляет — const UDataRegistrySource* ResolvedSource = FoundSourceData->CachedSource.Get();
745         Вызывает RowPtr->CellData.Insert(ResolvedSource ? FText::AsCultureInvariant(ResolvedSource->GetDebugString()) : FText::GetEmpty(), SourceColumnIdx)
746         Записывает в SourceColumn->DesiredColumnWidth значение FMath::Max(SourceColumn->DesiredColumnWidth, FontMeasure->Measure(RowPtr->CellData[SourceColumnIdx], CellTextStyle.Font).X + CellPadding)
748         Если (bNeedsResolvedName)
751           Вызывает RowPtr->CellData.Insert(FText::FromName(FoundSourceData->SourceResolvedName), ResolvedColumnIdx)
752           Записывает в ResolvedColumn->DesiredColumnWidth значение FMath::Max(ResolvedColumn->DesiredColumnWidth, FontMeasure->Measure(RowPtr->CellData[ResolvedColumnIdx], CellTextStyle.Font).X + CellPadding)
761 Вызывает RefreshRowNumberColumnWidth()
762 Вызывает RefreshRowNameColumnWidth()
765 Вызывает ColumnWidths.SetNum(AvailableColumns.Num())
766 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
768   Объявляет — const FDataTableEditorColumnHeaderDataPtr& ColumnData = AvailableColumns[ColumnIndex];
769   Объявляет — FColumnWidth& ColumnWidth = ColumnWidths[ColumnIndex];
770   Записывает в ColumnWidth.CurrentWidth значение FMath::Clamp(ColumnData->DesiredColumnWidth, 10.0f, 400.0f)
773 Если (PreviousColumns != AvailableColumns)
775   Вызывает ColumnNamesHeaderRow->ClearColumns()
777   Вызывает ColumnNamesHeaderRow->AddColumn( SHeaderRow::Column(RowNumberColumnId) .SortMode(this, &FDataRegistryEditorToolkit::GetColumnSortMode, RowNumberColumnId) .OnSort(this, &FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged) .ManualWidth(this, &FDataRegistryEditorToolkit::GetRowNumberColumnWidth) .OnWidthChanged(this, &FDataRegistryEditorToolkit::OnRowNumberColumnResized) [ SNew(SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(FText::GetEmpty()) ] ] )
795   Вызывает ColumnNamesHeaderRow->AddColumn( SHeaderRow::Column(RowNameColumnId) .DefaultLabel(LOCTEXT("DataRegistryRowName", "Item Name")) .ManualWidth(this, &FDataRegistryEditorToolkit::GetRowNameColumnWidth) .OnWidthChanged(this, &FDataRegistryEditorToolkit::OnRowNameColumnResized) .SortMode(this, &FDataRegistryEditorToolkit::GetColumnSortMode, RowNameColumnId) .OnSort(this, &FDataRegistryEditorToolkit::OnColumnNameSortModeChanged) )
804   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
806     Объявляет — const FDataTableEditorColumnHeaderDataPtr& ColumnData = AvailableColumns[ColumnIndex];
808     Вызывает ColumnNamesHeaderRow->AddColumn( SHeaderRow::Column(ColumnData->ColumnId) .DefaultLabel(ColumnData->DisplayName) .ManualWidth(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(this, &FDataRegistryEditorToolkit::GetColumnWidth, ColumnIndex))) .OnWidthChanged(this, &FDataRegistryEditorToolkit::OnColumnResized, ColumnIndex) .SortMode(this, &FDataRegistryEditorToolkit::GetColumnSortMode, ColumnData->ColumnId) .OnSort(this, &FDataRegistryEditorToolkit::OnColumnSortModeChanged) [ SNew(SBox) .Padding(FMargin(0, 4, 0, 4)) .VAlign(VAlign_Fill) .ToolTip(IDocumentation::Get()->CreateToolTip(FDataTableEditorUtils::GetRowTypeInfoTooltipText(ColumnData), nullptr, *FDataTableEditorUtils::VariableTypesTooltipDocLink, FDataTableEditorUtils::GetRowTypeTooltipDocExcerptName(ColumnData))) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(ColumnData->DisplayName) ] ] )
830 Вызывает UpdateVisibleRows(InCachedSelection, bUpdateEvenIfValid)
832 Если (DetailsView.IsValid())
834   Вызывает DetailsView->SetObject(Registry)
```

<a id="sym-602834"></a>

## FDataRegistryEditorToolkit::UpdateVisibleRows

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 838 · function

```
void FDataRegistryEditorToolkit::UpdateVisibleRows(const FName InCachedSelection,const bool bUpdateEvenIfValid)
```

AST · строки 838–878

```
840 Если (ActiveFilterText.IsEmptyOrWhitespace())
842   Записывает в VisibleRows значение AvailableRows
844 Иначе
846   Вызывает VisibleRows.Empty(AvailableRows.Num())
848   Объявляет — const FString& ActiveFilterString = ActiveFilterText.ToString();
849   Перебор — for (const FDataTableEditorRowListViewDataPtr& RowData : AvailableRows)
851     Объявляет — bool bPassesFilter = false;
853     Если (RowData->DisplayName.ToString().Contains(ActiveFilterString))
855       Записывает в bPassesFilter значение true
857     Иначе
859       Перебор — for (const FText& CellText : RowData->CellData)
861         Если (CellText.ToString().Contains(ActiveFilterString))
863           Записывает в bPassesFilter значение true
864           Выходит из ближайшего цикла или switch — break;
869     Если (bPassesFilter)
871       Вызывает VisibleRows.Add(RowData)
876 Вызывает CellsListView->RequestListRefresh()
877 Вызывает RestoreCachedSelection(InCachedSelection, bUpdateEvenIfValid)
```

<a id="sym-602835"></a>

## FDataRegistryEditorToolkit::RestoreCachedSelection

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 880 · function

```
void FDataRegistryEditorToolkit::RestoreCachedSelection(const FName InCachedSelection,const bool bUpdateEvenIfValid)
```

AST · строки 880–903

```
883 Объявляет — bool bSelectedRowIsValid = false;
884 Если (!InCachedSelection.IsNone())
886   Записывает в bSelectedRowIsValid значение VisibleRows.ContainsByPredicate([&InCachedSelection](const FDataTableEditorRowListViewDataPtr& RowData) -> bool { return RowData->RowId == InCachedSelection; })
893 Если (!bSelectedRowIsValid)
895   Вызывает SetHighlightedRow((VisibleRows.Num() > 0) ? VisibleRows[0]->RowId : NAME_None)
898 Иначе
898   Если (bUpdateEvenIfValid)
900     Вызывает SetHighlightedRow(InCachedSelection)
```

<a id="sym-602836"></a>

## FDataRegistryEditorToolkit::RestoreCachedSelection::__anona1b10c8f0702

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 887 · function

```
bool FDataRegistryEditorToolkit::RestoreCachedSelection::__anona1b10c8f0702(const FDataTableEditorRowListViewDataPtr& RowData)
```

Лямбда AST · строки 887–889

```
886 Захват лямбды — [&InCachedSelection]
888 Возвращает RowData->RowId == InCachedSelection
```

<a id="sym-602837"></a>

## FDataRegistryEditorToolkit::CreateContentBox

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 905 · function

```
TSharedRef<SVerticalBox> FDataRegistryEditorToolkit::CreateContentBox()
```

AST · строки 905–970

```
907 Объявляет — TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(12.0f, 12.0f));
911 Объявляет — TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
915 Записывает в ColumnNamesHeaderRow значение SNew(SHeaderRow)
917 Записывает в CellsListView значение SNew(SListView<FDataTableEditorRowListViewDataPtr>) .ListItemsSource(&VisibleRows) .HeaderRow(ColumnNamesHeaderRow) .OnGenerateRow(this, &FDataRegistryEditorToolkit::MakeRowWidget) .OnSelectionChanged(this, &FDataRegistryEditorToolkit::OnRowSelectionChanged) .ExternalScrollbar(VerticalScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .SelectionMode(ESelectionMode::Single) .AllowOverscroll(EAllowOverscroll::No)
927 Вызывает RefreshCachedDataRegistry()
929 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(SearchBoxWidget, SSearchBox) .InitialText(this, &FDataRegistryEditorToolkit::GetFilterText) .OnTextChanged(this, &FDataRegistryEditorToolkit::OnFilterTextChanged) .OnTextCommitted(this, &FDataRegistryEditorToolkit::OnFilterTextCommitted) ] ] +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) +SScrollBox::Slot() [ CellsListView.ToSharedRef() ] ] +SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ HorizontalScrollBar ] ]
```

<a id="sym-602838"></a>

## FDataRegistryEditorToolkit::SpawnTab_RowList

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 972 · function

```
TSharedRef<SDockTab> FDataRegistryEditorToolkit::SpawnTab_RowList(const FSpawnTabArgs & Args)
```

AST · строки 972–995

```
974 Вызывает check(Args.GetTabId().TabType == RowListTabId)
976 Объявляет — UDataRegistry* Table = Cast<UDataRegistry>(GetEditingObject());
979 Если (Table)
981   Вызывает Table->SetFlags(RF_Transactional)
984 Возвращает SNew(SDockTab) .Label(LOCTEXT("RowListTitle", "Registry Preview")) .TabColorScale(GetTabColorScale()) [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ RowListTabWidget.ToSharedRef() ] ]
```

<a id="sym-602839"></a>

## FDataRegistryEditorToolkit::SpawnTab_Properties

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.cpp, строка 997 · function

```
TSharedRef<SDockTab> FDataRegistryEditorToolkit::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 997–1007

```
999 Вызывает check(Args.GetTabId().TabType == PropertiesTabId)
1001 Возвращает SNew(SDockTab) .Label(LOCTEXT("PropertiesTitle", "Properties")) .TabColorScale(GetTabColorScale()) [ DetailsView.ToSharedRef() ]
```

<a id="sym-602840"></a>

## FDataRegistryEditorToolkit::FDataRegistryEditorToolkit

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 30 · prototype

```
FDataRegistryEditorToolkit::FDataRegistryEditorToolkit()
```

[Разбор связанной реализации](symbols-0603.md#sym-602780)

<a id="sym-602841"></a>

## FDataRegistryEditorToolkit::~FDataRegistryEditorToolkit

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 31 · prototype

```
FDataRegistryEditorToolkit::~FDataRegistryEditorToolkit()
```

[Разбор связанной реализации](symbols-0603.md#sym-602781)

<a id="sym-602842"></a>

## FDataRegistryEditorToolkit::CreateEditor

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 33 · prototype

```
TSharedRef<FDataRegistryEditorToolkit> FDataRegistryEditorToolkit::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UDataRegistry * InDataRegistry)
```

[Разбор связанной реализации](symbols-0603.md#sym-602782)

<a id="sym-602843"></a>

## FDataRegistryEditorToolkit::GetToolkitFName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 36 · prototype

```
FName FDataRegistryEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602783)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-602844"></a>

## FDataRegistryEditorToolkit::GetBaseToolkitName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 37 · prototype

```
FText FDataRegistryEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602784)

<a id="sym-602845"></a>

## FDataRegistryEditorToolkit::GetWorldCentricTabPrefix

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 38 · prototype

```
FString FDataRegistryEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602785)

<a id="sym-602846"></a>

## FDataRegistryEditorToolkit::GetWorldCentricTabColorScale

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 39 · prototype

```
FLinearColor FDataRegistryEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602786)

<a id="sym-602847"></a>

## FDataRegistryEditorToolkit::RegisterTabSpawners

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 41 · prototype

```
void FDataRegistryEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0603.md#sym-602787)

<a id="sym-602848"></a>

## FDataRegistryEditorToolkit::UnregisterTabSpawners

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 42 · prototype

```
void FDataRegistryEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0603.md#sym-602788)

<a id="sym-602849"></a>

## FDataRegistryEditorToolkit::InitDataRegistryEditor

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 44 · prototype

```
void FDataRegistryEditorToolkit::InitDataRegistryEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataRegistry * Registry)
```

[Разбор связанной реализации](symbols-0603.md#sym-602791)

<a id="sym-602850"></a>

## FDataRegistryEditorToolkit::SpawnTab_Properties

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 47 · prototype

```
TSharedRef<SDockTab> FDataRegistryEditorToolkit::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0603.md#sym-602839)

Комментарий исходника

```
Spawns the tab with the details view inside
```

<a id="sym-602851"></a>

## FDataRegistryEditorToolkit::SpawnTab_RowList

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 50 · prototype

```
TSharedRef<SDockTab> FDataRegistryEditorToolkit::SpawnTab_RowList(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0603.md#sym-602838)

Комментарий исходника

```
Spawns the tab with the data table inside
```

<a id="sym-602852"></a>

## FDataRegistryEditorToolkit::GetDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 54 · prototype

```
const UDataRegistry * FDataRegistryEditorToolkit::GetDataRegistry() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602792)

Комментарий исходника

```
Get the data table being edited
```

<a id="sym-602853"></a>

## FDataRegistryEditorToolkit::HandlePostChange

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 56 · prototype

```
void FDataRegistryEditorToolkit::HandlePostChange()
```

[Разбор связанной реализации](symbols-0603.md#sym-602794)

<a id="sym-602854"></a>

## FDataRegistryEditorToolkit::SetHighlightedRow

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 58 · prototype

```
void FDataRegistryEditorToolkit::SetHighlightedRow(FName Name)
```

[Разбор связанной реализации](symbols-0603.md#sym-602809)

<a id="sym-602855"></a>

## FDataRegistryEditorToolkit::GetFilterText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 60 · prototype

```
FText FDataRegistryEditorToolkit::GetFilterText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602827)

<a id="sym-602856"></a>

## FDataRegistryEditorToolkit::GetRowTextColor

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 62 · prototype

```
FSlateColor FDataRegistryEditorToolkit::GetRowTextColor(FName RowName) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602812)

<a id="sym-602857"></a>

## FDataRegistryEditorToolkit::GetSourceItemForName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 64 · prototype

```
const FDataRegistrySourceItemId * FDataRegistryEditorToolkit::GetSourceItemForName(FName DebugName) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602813)

<a id="sym-602858"></a>

## FDataRegistryEditorToolkit::RefreshCachedDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 69 · prototype

```
void FDataRegistryEditorToolkit::RefreshCachedDataRegistry(const FName InCachedSelection=NAME_None,const bool bUpdateEvenIfValid=false)
```

[Разбор связанной реализации](symbols-0603.md#sym-602833)

<a id="sym-602859"></a>

## FDataRegistryEditorToolkit::UpdateVisibleRows

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 71 · prototype

```
void FDataRegistryEditorToolkit::UpdateVisibleRows(const FName InCachedSelection=NAME_None,const bool bUpdateEvenIfValid=false)
```

[Разбор связанной реализации](symbols-0603.md#sym-602834)

<a id="sym-602860"></a>

## FDataRegistryEditorToolkit::RestoreCachedSelection

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 73 · prototype

```
void FDataRegistryEditorToolkit::RestoreCachedSelection(const FName InCachedSelection,const bool bUpdateEvenIfValid=false)
```

[Разбор связанной реализации](symbols-0603.md#sym-602835)

<a id="sym-602861"></a>

## FDataRegistryEditorToolkit::OnFilterTextChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 75 · prototype

```
void FDataRegistryEditorToolkit::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0603.md#sym-602828)

<a id="sym-602862"></a>

## FDataRegistryEditorToolkit::OnFilterTextCommitted

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 76 · prototype

```
void FDataRegistryEditorToolkit::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0603.md#sym-602829)

<a id="sym-602863"></a>

## FDataRegistryEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 78 · prototype

```
void FDataRegistryEditorToolkit::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0603.md#sym-602830)

<a id="sym-602864"></a>

## FDataRegistryEditorToolkit::OnFindRowInContentBrowserClicked

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 80 · prototype

```
FReply FDataRegistryEditorToolkit::OnFindRowInContentBrowserClicked()
```

[Разбор связанной реализации](symbols-0603.md#sym-602831)

<a id="sym-602865"></a>

## FDataRegistryEditorToolkit::OnEditDataTableStructClicked

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 81 · prototype

```
void FDataRegistryEditorToolkit::OnEditDataTableStructClicked()
```

[Разбор связанной реализации](symbols-0603.md#sym-602832)

<a id="sym-602866"></a>

## FDataRegistryEditorToolkit::GetCellText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 83 · prototype

```
FText FDataRegistryEditorToolkit::GetCellText(FDataTableEditorRowListViewDataPtr InRowDataPointer,int32 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602814)

<a id="sym-602867"></a>

## FDataRegistryEditorToolkit::GetCellToolTipText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 84 · prototype

```
FText FDataRegistryEditorToolkit::GetCellToolTipText(FDataTableEditorRowListViewDataPtr InRowDataPointer,int32 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602815)

<a id="sym-602868"></a>

## FDataRegistryEditorToolkit::CreateContentBox

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 86 · prototype

```
TSharedRef<SVerticalBox> FDataRegistryEditorToolkit::CreateContentBox()
```

[Разбор связанной реализации](symbols-0603.md#sym-602837)

<a id="sym-602869"></a>

## FDataRegistryEditorToolkit::GetRowNameColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 88 · prototype

```
float FDataRegistryEditorToolkit::GetRowNameColumnWidth() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602819)

<a id="sym-602870"></a>

## FDataRegistryEditorToolkit::RefreshRowNameColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 89 · prototype

```
void FDataRegistryEditorToolkit::RefreshRowNameColumnWidth()
```

[Разбор связанной реализации](symbols-0603.md#sym-602820)

<a id="sym-602871"></a>

## FDataRegistryEditorToolkit::GetRowNumberColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 91 · prototype

```
float FDataRegistryEditorToolkit::GetRowNumberColumnWidth() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602816)

<a id="sym-602872"></a>

## FDataRegistryEditorToolkit::RefreshRowNumberColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 92 · prototype

```
void FDataRegistryEditorToolkit::RefreshRowNumberColumnWidth()
```

[Разбор связанной реализации](symbols-0603.md#sym-602817)

<a id="sym-602873"></a>

## FDataRegistryEditorToolkit::GetColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 94 · prototype

```
float FDataRegistryEditorToolkit::GetColumnWidth(const int32 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602821)

<a id="sym-602874"></a>

## FDataRegistryEditorToolkit::OnColumnResized

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 96 · prototype

```
void FDataRegistryEditorToolkit::OnColumnResized(const float NewWidth,const int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0603.md#sym-602822)

<a id="sym-602875"></a>

## FDataRegistryEditorToolkit::OnRowNameColumnResized

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 98 · prototype

```
void FDataRegistryEditorToolkit::OnRowNameColumnResized(const float NewWidth)
```

[Разбор связанной реализации](symbols-0603.md#sym-602823)

<a id="sym-602876"></a>

## FDataRegistryEditorToolkit::OnRowNumberColumnResized

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 100 · prototype

```
void FDataRegistryEditorToolkit::OnRowNumberColumnResized(const float NewWidth)
```

[Разбор связанной реализации](symbols-0603.md#sym-602818)

<a id="sym-602877"></a>

## FDataRegistryEditorToolkit::MakeRowWidget

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 103 · prototype

```
TSharedRef<ITableRow> FDataRegistryEditorToolkit::MakeRowWidget(FDataTableEditorRowListViewDataPtr InRowDataPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0603.md#sym-602824)

Комментарий исходника

```
Make the widget for a row entry in the data table row list view
```

<a id="sym-602878"></a>

## FDataRegistryEditorToolkit::OnRowSelectionChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 105 · prototype

```
void FDataRegistryEditorToolkit::OnRowSelectionChanged(FDataTableEditorRowListViewDataPtr InNewSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0603.md#sym-602825)

<a id="sym-602879"></a>

## FDataRegistryEditorToolkit::CopySelectedRow

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 107 · prototype

```
void FDataRegistryEditorToolkit::CopySelectedRow()
```

[Разбор связанной реализации](symbols-0603.md#sym-602826)

<a id="sym-602880"></a>

## FDataRegistryEditorToolkit::CreateAndRegisterRowListTab

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 110 · prototype

```
void FDataRegistryEditorToolkit::CreateAndRegisterRowListTab(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0603.md#sym-602789)

Комментарий исходника

```
Helper function for creating and registering the tab containing the row list
```

<a id="sym-602881"></a>

## FDataRegistryEditorToolkit::CreateAndRegisterPropertiesTab

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 113 · prototype

```
void FDataRegistryEditorToolkit::CreateAndRegisterPropertiesTab(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0603.md#sym-602790)

Комментарий исходника

```
Helper function for creating and registering the tab containing the properties tab
```

<a id="sym-602882"></a>

## FDataRegistryEditorToolkit::OnCopyClicked

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 115 · prototype

```
void FDataRegistryEditorToolkit::OnCopyClicked()
```

[Разбор связанной реализации](symbols-0603.md#sym-602795)

<a id="sym-602883"></a>

## FDataRegistryEditorToolkit::OnRefreshClicked

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 116 · prototype

```
void FDataRegistryEditorToolkit::OnRefreshClicked()
```

[Разбор связанной реализации](symbols-0603.md#sym-602796)

<a id="sym-602884"></a>

## FDataRegistryEditorToolkit::OnDataAcquired

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 118 · prototype

```
void FDataRegistryEditorToolkit::OnDataAcquired(EDataRegistryAcquireStatus AcquireStatus)
```

[Разбор связанной реализации](symbols-0603.md#sym-602797)

<a id="sym-602885"></a>

## FDataRegistryEditorToolkit::SetDefaultSort

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 120 · prototype

```
void FDataRegistryEditorToolkit::SetDefaultSort()
```

[Разбор связанной реализации](symbols-0603.md#sym-602798)

<a id="sym-602886"></a>

## FDataRegistryEditorToolkit::GetColumnSortMode

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 121 · prototype

```
EColumnSortMode::Type FDataRegistryEditorToolkit::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602799)

<a id="sym-602887"></a>

## FDataRegistryEditorToolkit::OnColumnSortModeChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 122 · prototype

```
void FDataRegistryEditorToolkit::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0603.md#sym-602800)

<a id="sym-602888"></a>

## FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 123 · prototype

```
void FDataRegistryEditorToolkit::OnColumnNumberSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0603.md#sym-602803)

<a id="sym-602889"></a>

## FDataRegistryEditorToolkit::OnColumnNameSortModeChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 124 · prototype

```
void FDataRegistryEditorToolkit::OnColumnNameSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0603.md#sym-602806)

<a id="sym-602890"></a>

## FDataRegistryEditorToolkit::ExtendToolbar

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 126 · prototype

```
void FDataRegistryEditorToolkit::ExtendToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0603.md#sym-602810)

<a id="sym-602891"></a>

## FDataRegistryEditorToolkit::FillToolbar

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 127 · prototype

```
void FDataRegistryEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0603.md#sym-602811)

<a id="sym-602892"></a>

## FDataRegistryEditorToolkit::GetEditableDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 130 · prototype

```
UDataRegistry * FDataRegistryEditorToolkit::GetEditableDataRegistry() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602793)

<a id="sym-602893"></a>

## FDataRegistryEditorToolkit::FColumnWidth::FColumnWidth

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryEditorToolkit.h, строка 137 · function

```
FDataRegistryEditorToolkit::FColumnWidth::FColumnWidth()
```

AST · строки 137–141

```
138 Инициализирует — : bIsAutoSized(true) , CurrentWidth(0.0f)
140 Пустое тело функции.
```

<a id="sym-602894"></a>

## UDataRegistryFactory::UDataRegistryFactory

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryFactory.cpp, строка 14 · function

```
UDataRegistryFactory::UDataRegistryFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UDataRegistry::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
```

<a id="sym-602895"></a>

## FAssetClassParentFilter::FAssetClassParentFilter

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryFactory.cpp, строка 26 · function

```
FAssetClassParentFilter::FAssetClassParentFilter()
```

AST · строки 26–28

```
27 Инициализирует — : DisallowedClassFlags(CLASS_None)
28 Пустое тело функции.
```

<a id="sym-602896"></a>

## FAssetClassParentFilter::IsClassAllowed

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryFactory.cpp, строка 36 · function

```
bool FAssetClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 36–42

```
38 Объявляет — bool bAllowed= !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed;
41 Возвращает bAllowed
```

<a id="sym-602897"></a>

## FAssetClassParentFilter::IsUnloadedClassAllowed

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryFactory.cpp, строка 44 · function

```
bool FAssetClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 44–48

```
46 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-602898"></a>

## UDataRegistryFactory::ConfigureProperties

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryFactory.cpp, строка 51 · function

```
bool UDataRegistryFactory::ConfigureProperties()
```

AST · строки 51–81

```
54 Записывает в DataRegistryClass значение nullptr
57 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
60 Объявляет — FClassViewerInitializationOptions Options;
61 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
65 Объявляет — TSharedPtr<FAssetClassParentFilter> Filter = MakeShareable(new FAssetClassParentFilter);
66 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
68 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_HideDropDown
69 Вызывает Filter->AllowedChildrenOfClasses.Add(UDataRegistry::StaticClass())
71 Объявляет — const FText TitleText = LOCTEXT("CreateDataRegistryOptions", "Pick Data Registry Base Class");
72 Объявляет — UClass* ChosenClass = nullptr;
73 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UDataRegistry::StaticClass());
75 Если (bPressedOk)
77   Записывает в DataRegistryClass значение ChosenClass
80 Возвращает bPressedOk
```

<a id="sym-602899"></a>

## UDataRegistryFactory::FactoryCreateNew

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryFactory.cpp, строка 83 · function

```
UObject * UDataRegistryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 83–93

```
85 Если (DataRegistryClass)
87   Записывает в Class значение DataRegistryClass
90 Вызывает ensure(0 != (RF_Public & Flags))
91 Объявляет — UDataRegistry* DataRegistry = NewObject<UDataRegistry>(InParent, Class, Name, Flags | RF_Transactional);
92 Возвращает DataRegistry
```

<a id="sym-602900"></a>

## UDataRegistryFactory::ConfigureProperties

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryFactory.h, строка 19 · prototype

```
bool UDataRegistryFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0603.md#sym-602898)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-602901"></a>

## UDataRegistryFactory::FactoryCreateNew

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryFactory.h, строка 20 · prototype

```
UObject * UDataRegistryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0603.md#sym-602899)

<a id="sym-602902"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataRegistryIdCustomization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-602903"></a>

## FDataRegistryIdEditWrapper::GetPreviewDescription

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 19 · function

```
FText FDataRegistryIdEditWrapper::GetPreviewDescription() const
```

AST · строки 19–29

```
21 Объявляет — UDataRegistrySubsystem* Subsystem = GEngine->GetEngineSubsystem<UDataRegistrySubsystem>();
23 Если (Subsystem)
25   Возвращает Subsystem->GetDisplayTextForId(RegistryId)
28 Возвращает RegistryId.ToText()
```

<a id="sym-602904"></a>

## SDataRegistryItemNameWidget::Construct

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 32 · function

```
void SDataRegistryItemNameWidget::Construct(const FArguments & InArgs)
```

AST · строки 32–87

```
34 Записывает в OnGetDisplayText значение InArgs._OnGetDisplayText
35 Записывает в OnGetId значение InArgs._OnGetId
36 Записывает в OnSetId значение InArgs._OnSetId
37 Записывает в OnGetCustomItemNames значение InArgs._OnGetCustomItemNames
38 Записывает в bAllowClear значение InArgs._bAllowClear
40 Записывает в Subsystem значение GEngine->GetEngineSubsystem<UDataRegistrySubsystem>()
41 Вызывает check(Subsystem)
43 Объявляет — FPropertyComboBoxArgs NameArgs(nullptr, FOnGetPropertyComboBoxStrings::CreateSP(this, &SDataRegistryItemNameWidget::OnGetNameStrings), FOnGetPropertyComboBoxValue::CreateSP(this, &SDataRegistryItemNameWidget::OnGetNameValueString), FOnPropertyComboBoxValueSelected::CreateSP(this, &SDataRegistryItemNameWidget::OnNameSelected));
47 Записывает в NameArgs.ShowSearchForItemCount значение 1
49 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(ValueSwitcher, SWidgetSwitcher) .WidgetIndex(0) + SWidgetSwitcher::Slot() [ PropertyCustomizationHelpers::MakePropertyComboBox(NameArgs) ] + SWidgetSwitcher::Slot() [ SNew(SComboButton) .OnGetMenuContent(this, &SDataRegistryItemNameWidget::GetTagContent) .OnMenuOpenChanged(this, &SDataRegistryItemNameWidget::OnTagUIOpened) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .Text(this, &SDataRegistryItemNameWidget::OnGetNameValueText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] + SHorizontalBox::Slot() .Padding(FMargin(2, 0, 0, 0)) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) .DesiredSizeOverride(FVector2D(16, 16)) .ToolTipText(LOCTEXT("InvalidRegistryId", "Unknown Item Name, this will not work at runtime with the current registry settings")) .Visibility(this, &SDataRegistryItemNameWidget::GetWarningVisibility) ] ]
```

<a id="sym-602905"></a>

## SDataRegistryItemNameWidget::Tick

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 90 · function

```
void SDataRegistryItemNameWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 90–105

```
92 Объявляет — FDataRegistryId CurrentId = OnGetId.Execute();
95 Если (CurrentId.RegistryType != CachedIdValue.RegistryType || CurrentId.RegistryType == FDataRegistryType::CustomContextType)
97   Объявляет — bool bClearInvalid = CachedIdValue.RegistryType.IsValid();
98   Записывает в CachedIdValue значение CurrentId
99   Вызывает OnTypeChanged(bClearInvalid)
101 Иначе
101   Если (CurrentId.ItemName != CachedIdValue.ItemName)
103     Записывает в CachedIdValue.ItemName значение CurrentId.ItemName
```

<a id="sym-602906"></a>

## SDataRegistryItemNameWidget::OnNameSelected

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 107 · function

```
void SDataRegistryItemNameWidget::OnNameSelected(const FString & NameString)
```

AST · строки 107–113

```
109 Объявляет — FDataRegistryId NewId = CachedIdValue;
110 Записывает в NewId.ItemName значение FName(*NameString)
112 Вызывает OnSetId.Execute(NewId)
```

<a id="sym-602907"></a>

## SDataRegistryItemNameWidget::OnTypeChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 115 · function

```
void SDataRegistryItemNameWidget::OnTypeChanged(bool bClearInvalid)
```

AST · строки 115–159

```
117 Объявляет — int32 SwitcherIndex = 0;
118 Вызывает CachedIds.Reset()
120 Если (CachedIdValue.RegistryType == FDataRegistryType::CustomContextType)
123   Объявляет — TArray<FName> CustomNames;
124   Если (OnGetCustomItemNames.IsBound())
126     Вызывает OnGetCustomItemNames.Execute(CustomNames)
128     Перебор — for (FName CustomName : CustomNames)
130       Вызывает CachedIds.Add(FDataRegistryId(FDataRegistryType::CustomContextType, CustomName))
135 Объявляет — UDataRegistry* Registry = Subsystem->GetRegistryForType(CachedIdValue.RegistryType);
137 Если (Registry)
139   Вызывает Registry->GetPossibleRegistryIds(CachedIds)
141   Объявляет — FDataRegistryIdFormat IdFormat = Registry->GetIdFormat();
143   Если (IdFormat.BaseGameplayTag.IsValid())
146     Записывает в SwitcherIndex значение 1
147     Записывает в CachedBaseGameplayTag значение IdFormat.BaseGameplayTag.ToString()
151 Если (!CachedIdValue.ItemName.IsNone() && !CachedIds.Contains(CachedIdValue) && bClearInvalid)
153   Вызывает UE_LOGF(LogDataRegistryIdCustomization, Warning, "%ls reset to None because it's not a valid data registry ID", *CachedIdValue.ToString())
155   Вызывает OnSetId.Execute(FDataRegistryId(CachedIdValue.RegistryType, NAME_None))
158 Вызывает ValueSwitcher->SetActiveWidgetIndex(SwitcherIndex)
```

<a id="sym-602908"></a>

## SDataRegistryItemNameWidget::GetTagContent

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 161 · function

```
TSharedRef<SWidget> SDataRegistryItemNameWidget::GetTagContent()
```

AST · строки 161–183

```
163 Записывает в CachedTag значение MakeShared<FGameplayTag>()
165 Объявляет — FDataRegistryId CurrentId = OnGetId.Execute();
166 Если (CurrentId.IsValid())
168   Объявляет — FGameplayTag NameTag = FGameplayTag::RequestGameplayTag(CurrentId.ItemName, false);
170   Если (NameTag.IsValid())
172     Записывает в *CachedTag значение NameTag
176 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(400) [ IGameplayTagsEditorModule::Get().MakeGameplayTagWidget(FOnSetGameplayTag::CreateSP(this, &SDataRegistryItemNameWidget::OnTagChanged), CachedTag, CachedBaseGameplayTag) ]
```

<a id="sym-602909"></a>

## SDataRegistryItemNameWidget::OnTagUIOpened

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 185 · function

```
void SDataRegistryItemNameWidget::OnTagUIOpened(bool bIsOpened)
```

AST · строки 185–196

```
187 Если (bIsOpened)
```

<a id="sym-602910"></a>

## SDataRegistryItemNameWidget::OnTagChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 198 · function

```
void SDataRegistryItemNameWidget::OnTagChanged(const FGameplayTag & NewTag)
```

AST · строки 198–201

```
200 Вызывает OnNameSelected(NewTag.GetTagName().ToString())
```

<a id="sym-602911"></a>

## SDataRegistryItemNameWidget::OnGetNameStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 203 · function

```
void SDataRegistryItemNameWidget::OnGetNameStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

AST · строки 203–214

```
206 Вызывает OutStrings.Add(MakeShared<FString>(TEXT("None")))
207 Вызывает OutRestrictedItems.Add(false)
209 Перебор — for (const FDataRegistryId& CurrentID : CachedIds)
211   Вызывает OutStrings.Add(MakeShared<FString>(CurrentID.ItemName.ToString()))
212   Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-602912"></a>

## SDataRegistryItemNameWidget::OnGetNameValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 216 · function

```
FString SDataRegistryItemNameWidget::OnGetNameValueString() const
```

AST · строки 216–219

```
218 Возвращает OnGetNameValueText().ToString()
```

<a id="sym-602913"></a>

## SDataRegistryItemNameWidget::OnGetNameValueText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 221 · function

```
FText SDataRegistryItemNameWidget::OnGetNameValueText() const
```

Возвращает результат OnGetDisplayText.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает OnGetDisplayText.Execute()
```

<a id="sym-602914"></a>

## SDataRegistryItemNameWidget::GetWarningVisibility

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 226 · function

```
EVisibility SDataRegistryItemNameWidget::GetWarningVisibility() const
```

AST · строки 226–233

```
228 Если (CachedIdValue.RegistryType.IsValid() && !CachedIdValue.ItemName.IsNone() && !CachedIds.Contains(CachedIdValue))
230   Возвращает EVisibility::Visible
232 Возвращает EVisibility::Collapsed
```

<a id="sym-602915"></a>

## DataRegistryCustomizationPrivate::GetPropertyData

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 238 · function

```
T * DataRegistryCustomizationPrivate::GetPropertyData(TSharedPtr<IPropertyHandle> StructPropertyHandle)
```

AST · строки 238–250

```
240 Если (StructPropertyHandle.IsValid())
242   Объявляет — void* StructAddress = nullptr;
243   Если (StructPropertyHandle->GetValueData(StructAddress) == FPropertyAccess::Success)
245     Возвращает static_cast<T*>(StructAddress)
249 Возвращает nullptr
```

<a id="sym-602916"></a>

## FDataRegistryIdCustomization::MakeInstance

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 253 · function

```
TSharedRef<IPropertyTypeCustomization> FDataRegistryIdCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataRegistryIdCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает MakeShareable(new FDataRegistryIdCustomization)
```

<a id="sym-602917"></a>

## FDataRegistryIdCustomization::CustomizeHeader

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 258 · function

```
void FDataRegistryIdCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 258–269

```
260 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
262 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ]
268 Вызывает FDataTableEditorUtils::AddSearchForReferencesContextMenu(HeaderRow, FExecuteAction::CreateSP(this, &FDataRegistryIdCustomization::OnSearchForReferences))
```

<a id="sym-602918"></a>

## FDataRegistryIdCustomization::CustomizeChildren

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 271 · function

```
void FDataRegistryIdCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 271–299

```
274 Записывает в TypePropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataRegistryId, RegistryType))
275 Записывает в NamePropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataRegistryId, ItemName))
277 Если (TypePropertyHandle->IsValidHandle() && NamePropertyHandle->IsValidHandle())
279   Вызывает StructBuilder.AddProperty(TypePropertyHandle.ToSharedRef())
282   Операция — StructBuilder.AddCustomRow(LOCTEXT("ItemName", "Item Name")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ItemName", "Item Name")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] .ValueContent() .MaxDesiredWidth(0.0f) [ SNew(SDataRegistryItemNameWidget) .OnGetDisplayText(this, &FDataRegistryIdCustomization::OnGetNameValueText) .OnGetId(this, &FDataRegistryIdCustomization::GetCurrentValue) .OnSetId(this, &FDataRegistryIdCustomization::SetCurrentValue) .bAllowClear(true) ]
```

<a id="sym-602919"></a>

## FDataRegistryIdCustomization::GetCurrentValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 301 · function

```
FDataRegistryId FDataRegistryIdCustomization::GetCurrentValue() const
```

AST · строки 301–312

```
303 Объявляет — FDataRegistryId OutId;
304 Объявляет — const FDataRegistryType* DataRegistryType = DataRegistryCustomizationPrivate::GetPropertyData<FDataRegistryType>(TypePropertyHandle);
305 Если (DataRegistryType && NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
307   Записывает в OutId.RegistryType значение *DataRegistryType
308   Вызывает NamePropertyHandle->GetValue(OutId.ItemName)
311 Возвращает OutId
```

<a id="sym-602920"></a>

## FDataRegistryIdCustomization::SetCurrentValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 314 · function

```
void FDataRegistryIdCustomization::SetCurrentValue(FDataRegistryId NewId)
```

AST · строки 314–328

```
316 Объявляет — const FDataRegistryId CurrentId = GetCurrentValue();
319 Вызывает NamePropertyHandle->SetValue(NewId.ItemName)
321 Если (NewId.RegistryType != CurrentId.RegistryType)
323   Если (FDataRegistryType* DataRegistryType = DataRegistryCustomizationPrivate::GetPropertyData<FDataRegistryType>(TypePropertyHandle))
325     Записывает в *DataRegistryType значение NewId.RegistryType
```

<a id="sym-602921"></a>

## FDataRegistryIdCustomization::OnSearchForReferences

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 330 · function

```
void FDataRegistryIdCustomization::OnSearchForReferences()
```

AST · строки 330–333

```
331 Пустое тело функции.
```

<a id="sym-602922"></a>

## FDataRegistryIdCustomization::OnGetTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 335 · function

```
FString FDataRegistryIdCustomization::OnGetTypeValueString() const
```

AST · строки 335–350

```
337 Объявляет — FDataRegistryId CurrentId = GetCurrentValue();
338 Если (CurrentId.RegistryType.IsValid())
340   Возвращает CurrentId.RegistryType.ToString()
343 Объявляет — FDataRegistryType TempRegistry;
344 Если (TypePropertyHandle.IsValid() && TypePropertyHandle->GetValue(TempRegistry) == FPropertyAccess::MultipleValues)
346   Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
349 Возвращает LOCTEXT("NoneValue", "None").ToString()
```

<a id="sym-602923"></a>

## FDataRegistryIdCustomization::OnGetNameValueText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.cpp, строка 352 · function

```
FText FDataRegistryIdCustomization::OnGetNameValueText() const
```

AST · строки 352–367

```
354 Объявляет — FDataRegistryId CurrentId = GetCurrentValue();
355 Если (!CurrentId.ItemName.IsNone())
357   Возвращает FText::FromName(CurrentId.ItemName)
360 Объявляет — FName TempName;
361 Если (NamePropertyHandle.IsValid() && NamePropertyHandle->GetValue(TempName) == FPropertyAccess::MultipleValues)
363   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
366 Возвращает LOCTEXT("NoneValue", "None")
```

<a id="sym-602924"></a>

## FDataRegistryIdEditWrapper::GetPreviewDescription

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 24 · prototype

```
FText FDataRegistryIdEditWrapper::GetPreviewDescription() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602903)

Комментарий исходника

```
Returns a text representation of the data
```

<a id="sym-602925"></a>

## FDataRegistryIdEditWrapper::GetDataScriptStruct

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 27 · function

```
const UScriptStruct * FDataRegistryIdEditWrapper::GetDataScriptStruct() const
```

Возвращает результат FDataRegistryId::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FDataRegistryId::StaticStruct()
```

<a id="sym-602926"></a>

## FDataRegistryIdEditWrapper::GetDataMemory

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 30 · function

```
uint8 * FDataRegistryIdEditWrapper::GetDataMemory()
```

AST · строки 30–30

```
30 Возвращает (uint8*)&RegistryId
```

<a id="sym-602927"></a>

## SDataRegistryItemNameWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 37 · function

```
SDataRegistryItemNameWidget::SLATE_BEGIN_ARGS(SDataRegistryItemNameWidget)
```

AST · строки 37–39

```
38 Инициализирует — : _bAllowClear(true)
39 Пустое тело функции.
```

<a id="sym-602928"></a>

## SDataRegistryItemNameWidget::Construct

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 49 · prototype

```
void SDataRegistryItemNameWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0603.md#sym-602904)

<a id="sym-602929"></a>

## SDataRegistryItemNameWidget::Tick

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 53 · prototype

```
void SDataRegistryItemNameWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0603.md#sym-602905)

Комментарий исходника

```
Updates cached values
```

<a id="sym-602930"></a>

## SDataRegistryItemNameWidget::OnTypeChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 56 · prototype

```
void SDataRegistryItemNameWidget::OnTypeChanged(bool bClearInvalid)
```

[Разбор связанной реализации](symbols-0603.md#sym-602907)

Комментарий исходника

```
Delegate to refresh the drop down when the selected type changes
```

<a id="sym-602931"></a>

## SDataRegistryItemNameWidget::OnNameSelected

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 59 · prototype

```
void SDataRegistryItemNameWidget::OnNameSelected(const FString & NameString)
```

[Разбор связанной реализации](symbols-0603.md#sym-602906)

Комментарий исходника

```
Change value and forward to delegates
```

<a id="sym-602932"></a>

## SDataRegistryItemNameWidget::GetTagContent

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 62 · prototype

```
TSharedRef<SWidget> SDataRegistryItemNameWidget::GetTagContent()
```

[Разбор связанной реализации](symbols-0603.md#sym-602908)

Комментарий исходника

```
Display tag UI
```

<a id="sym-602933"></a>

## SDataRegistryItemNameWidget::OnTagUIOpened

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 63 · prototype

```
void SDataRegistryItemNameWidget::OnTagUIOpened(bool bIsOpened)
```

[Разбор связанной реализации](symbols-0603.md#sym-602909)

<a id="sym-602934"></a>

## SDataRegistryItemNameWidget::OnTagChanged

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 66 · prototype

```
void SDataRegistryItemNameWidget::OnTagChanged(const FGameplayTag & NewTag)
```

[Разбор связанной реализации](symbols-0603.md#sym-602910)

Комментарий исходника

```
Delegate when tag changes
```

<a id="sym-602935"></a>

## SDataRegistryItemNameWidget::OnGetNameStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 69 · prototype

```
void SDataRegistryItemNameWidget::OnGetNameStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602911)

Комментарий исходника

```
Get list of all name
```

<a id="sym-602936"></a>

## SDataRegistryItemNameWidget::OnGetNameValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 72 · prototype

```
FString SDataRegistryItemNameWidget::OnGetNameValueString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602912)

Комментарий исходника

```
Slate accessors
```

<a id="sym-602937"></a>

## SDataRegistryItemNameWidget::OnGetNameValueText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 73 · prototype

```
FText SDataRegistryItemNameWidget::OnGetNameValueText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602913)

<a id="sym-602938"></a>

## SDataRegistryItemNameWidget::GetWarningVisibility

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 74 · prototype

```
EVisibility SDataRegistryItemNameWidget::GetWarningVisibility() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602914)

<a id="sym-602939"></a>

## FDataRegistryIdCustomization::MakeInstance

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 110 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDataRegistryIdCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0603.md#sym-602916)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-602940"></a>

## FDataRegistryIdCustomization::CustomizeHeader

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 113 · prototype

```
void FDataRegistryIdCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0603.md#sym-602917)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-602941"></a>

## FDataRegistryIdCustomization::CustomizeChildren

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 114 · prototype

```
void FDataRegistryIdCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0603.md#sym-602918)

<a id="sym-602942"></a>

## FDataRegistryIdCustomization::OnSearchForReferences

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 119 · prototype

```
void FDataRegistryIdCustomization::OnSearchForReferences()
```

[Разбор связанной реализации](symbols-0603.md#sym-602921)

Комментарий исходника

```
Open reference viewer
```

<a id="sym-602943"></a>

## FDataRegistryIdCustomization::OnGetTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 122 · prototype

```
FString FDataRegistryIdCustomization::OnGetTypeValueString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602922)

Комментарий исходника

```
Slate accessors
```

<a id="sym-602944"></a>

## FDataRegistryIdCustomization::OnGetNameValueText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 123 · prototype

```
FText FDataRegistryIdCustomization::OnGetNameValueText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602923)

<a id="sym-602945"></a>

## FDataRegistryIdCustomization::GetCurrentValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 124 · prototype

```
FDataRegistryId FDataRegistryIdCustomization::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602919)

<a id="sym-602946"></a>

## FDataRegistryIdCustomization::SetCurrentValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryIdCustomization.h, строка 125 · prototype

```
void FDataRegistryIdCustomization::SetCurrentValue(FDataRegistryId NewId)
```

[Разбор связанной реализации](symbols-0603.md#sym-602920)

<a id="sym-602947"></a>

## FDataRegistryTypeCustomization::CustomizeHeader

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 14 · function

```
void FDataRegistryTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 14–77

```
16 Записывает в StructPropertyHandle значение InStructPropertyHandle
18 Если (StructPropertyHandle.IsValid())
20   Объявляет — FName FilterStructName;
21   Объявляет — const bool bAllowClear = !(StructPropertyHandle->GetMetaDataProperty()->PropertyFlags & CPF_NoClear);
23   Если (StructPropertyHandle->HasMetaData(FDataRegistryType::ItemStructMetaData))
25     Объявляет — const FString& RowType = StructPropertyHandle->GetMetaData(FDataRegistryType::ItemStructMetaData);
26     Записывает в FilterStructName значение FName(*RowType)
29   Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(1, 0) [ PropertyCustomizationHelpers::MakePropertyComboBox(InStructPropertyHandle, FOnGetPropertyComboBoxStrings::CreateStatic(&FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings, bAllowClear, FilterStructName)) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(1, 0) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(this, &FDataRegistryTypeCustomization::GetOpenAssetTooltip) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FDataRegistryTypeCustomization::OnClickOpenAsset) .ContentPadding(0.0f) .IsFocusable(false) .Visibility(this, &FDataRegistryTypeCustomization::GetOpenAssetVisibility) [ SNew(SImage) .Image(FAppStyle::GetBrush("SystemWideCommands.SummonOpenAssetDialog")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
```

<a id="sym-602948"></a>

## FDataRegistryTypeCustomization::GetPropertyValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 79 · function

```
const FDataRegistryType * FDataRegistryTypeCustomization::GetPropertyValue() const
```

AST · строки 79–88

```
81 Объявляет — void* PropertyData;
82 Если (StructPropertyHandle && StructPropertyHandle->GetValueData(PropertyData) == FPropertyAccess::Success)
84   Возвращает reinterpret_cast<FDataRegistryType*>(PropertyData)
87 Возвращает nullptr
```

<a id="sym-602949"></a>

## FDataRegistryTypeCustomization::GetDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 90 · function

```
UDataRegistry * FDataRegistryTypeCustomization::GetDataRegistry() const
```

AST · строки 90–101

```
92 Если (const UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get())
94   Если (const FDataRegistryType* RegistryType = GetPropertyValue())
96     Возвращает DataRegistrySubsystem->GetRegistryForType(*RegistryType)
100 Возвращает nullptr
```

<a id="sym-602950"></a>

## FDataRegistryTypeCustomization::OnClickOpenAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 103 · function

```
FReply FDataRegistryTypeCustomization::OnClickOpenAsset()
```

AST · строки 103–110

```
105 Если (UDataRegistry* DataRegistry = GetDataRegistry())
107   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(DataRegistry)
109 Возвращает FReply::Handled()
```

<a id="sym-602951"></a>

## FDataRegistryTypeCustomization::GetOpenAssetVisibility

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 112 · function

```
EVisibility FDataRegistryTypeCustomization::GetOpenAssetVisibility() const
```

AST · строки 112–115

```
114 Возвращает (GetDataRegistry() != nullptr) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-602952"></a>

## FDataRegistryTypeCustomization::GetOpenAssetTooltip

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 117 · function

```
FText FDataRegistryTypeCustomization::GetOpenAssetTooltip() const
```

AST · строки 117–127

```
119 Если (const UDataRegistry* DataRegistry = GetDataRegistry())
121   Объявляет — FFormatNamedArguments Args;
122   Вызывает Args.Add(TEXT("Asset"), FText::AsCultureInvariant(DataRegistry->GetName()))
123   Возвращает FText::Format(LOCTEXT("OpenSpecificDataRegistry", "Open '{Asset}' in the editor"), Args)
126 Возвращает LOCTEXT("OpenDataRegistry", "Open the Data Registry in the editor")
```

<a id="sym-602953"></a>

## SDataRegistryTypeGraphPin::Construct

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 129 · function

```
void SDataRegistryTypeGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 129–132

```
131 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-602954"></a>

## SDataRegistryTypeGraphPin::GetDefaultValueWidget

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 134 · function

```
TSharedRef<SWidget> SDataRegistryTypeGraphPin::GetDefaultValueWidget()
```

AST · строки 134–149

```
136 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
137 Записывает в CurrentType значение FDataRegistryType(*DefaultString)
139 Возвращает SNew(SVerticalBox) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) + SVerticalBox::Slot() .AutoHeight() [ FDataRegistryEditorModule::MakeDataRegistryTypeSelector( FOnGetDataRegistryDisplayText::CreateSP(this, &SDataRegistryTypeGraphPin::GetDisplayText), FOnSetDataRegistryType::CreateSP(this, &SDataRegistryTypeGraphPin::OnTypeSelected), true) ]
```

<a id="sym-602955"></a>

## SDataRegistryTypeGraphPin::OnTypeSelected

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 151 · function

```
void SDataRegistryTypeGraphPin::OnTypeSelected(FDataRegistryType AssetType)
```

AST · строки 151–155

```
153 Записывает в CurrentType значение AssetType
154 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, CurrentType.ToString())
```

<a id="sym-602956"></a>

## SDataRegistryTypeGraphPin::GetDisplayText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.cpp, строка 157 · function

```
FText SDataRegistryTypeGraphPin::GetDisplayText() const
```

AST · строки 157–160

```
159 Возвращает FText::AsCultureInvariant(CurrentType.ToString())
```

<a id="sym-602957"></a>

## FDataRegistryTypeCustomization::MakeInstance

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FDataRegistryTypeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataRegistryTypeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FDataRegistryTypeCustomization)
```

<a id="sym-602958"></a>

## FDataRegistryTypeCustomization::CustomizeHeader

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 22 · prototype

```
void FDataRegistryTypeCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0603.md#sym-602947)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-602959"></a>

## FDataRegistryTypeCustomization::CustomizeChildren

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 23 · function

```
void FDataRegistryTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-602960"></a>

## FDataRegistryTypeCustomization::GetPropertyValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 31 · prototype

```
const FDataRegistryType * FDataRegistryTypeCustomization::GetPropertyValue() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602948)

Комментарий исходника

```
Returns the data of the underlying property
```

<a id="sym-602961"></a>

## FDataRegistryTypeCustomization::GetDataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 34 · prototype

```
UDataRegistry * FDataRegistryTypeCustomization::GetDataRegistry() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602949)

Комментарий исходника

```
Returns the data registry associated with this registry type, if there is one
```

<a id="sym-602962"></a>

## FDataRegistryTypeCustomization::GenerateComboBoxStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 37 · prototype

```
void FDataRegistryTypeCustomization::GenerateComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<class SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

Комментарий исходника

```
Creates the string list
```

<a id="sym-602963"></a>

## FDataRegistryTypeCustomization::OnClickOpenAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 40 · prototype

```
FReply FDataRegistryTypeCustomization::OnClickOpenAsset()
```

[Разбор связанной реализации](symbols-0603.md#sym-602950)

Комментарий исходника

```
Functionality for the "open asset" button
```

<a id="sym-602964"></a>

## FDataRegistryTypeCustomization::GetOpenAssetVisibility

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 41 · prototype

```
EVisibility FDataRegistryTypeCustomization::GetOpenAssetVisibility() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602951)

<a id="sym-602965"></a>

## FDataRegistryTypeCustomization::GetOpenAssetTooltip

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 42 · prototype

```
FText FDataRegistryTypeCustomization::GetOpenAssetTooltip() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602952)

<a id="sym-602966"></a>

## SDataRegistryTypeGraphPin::SLATE_BEGIN_ARGS

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 50 · function

```
SDataRegistryTypeGraphPin::SLATE_BEGIN_ARGS(SDataRegistryTypeGraphPin)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-602967"></a>

## SDataRegistryTypeGraphPin::SLATE_END_ARGS

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 51 · prototype

```
SDataRegistryTypeGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-602968"></a>

## SDataRegistryTypeGraphPin::GetDefaultValueWidget

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 56 · prototype

```
TSharedRef<SWidget> SDataRegistryTypeGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0603.md#sym-602954)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-602969"></a>

## SDataRegistryTypeGraphPin::OnTypeSelected

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 61 · prototype

```
void SDataRegistryTypeGraphPin::OnTypeSelected(FDataRegistryType AssetType)
```

[Разбор связанной реализации](symbols-0603.md#sym-602955)

<a id="sym-602970"></a>

## SDataRegistryTypeGraphPin::GetDisplayText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataRegistryTypeCustomization.h, строка 62 · prototype

```
FText SDataRegistryTypeGraphPin::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602956)

<a id="sym-602971"></a>

## FDataRegistryOrTableRowCustomization::MakeInstance

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FDataRegistryOrTableRowCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FDataRegistryOrTableRowCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FDataRegistryOrTableRowCustomization)
```

<a id="sym-602972"></a>

## FDataRegistryOrTableRowCustomization::CustomizeHeader

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 24 · function

```
void FDataRegistryOrTableRowCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 24–47

```
26 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
28 Записывает в FilterStructName значение NAME_None
29 Записывает в RegistryFilterStructName значение NAME_None
31 Если (StructPropertyHandle->HasMetaData(FDataRegistryType::ItemStructMetaData))
33   Объявляет — const FString& RowType = StructPropertyHandle->GetMetaData(FDataRegistryType::ItemStructMetaData);
34   Записывает в FilterStructName значение FName(*RowType)
37   Объявляет — int32 ExtIndex = -1;
38   Если (RowType.FindLastChar('.', ExtIndex))
40     Записывает в RegistryFilterStructName значение FName(RowType.Mid(ExtIndex+1))
42   Иначе
44     Записывает в RegistryFilterStructName значение FilterStructName
```

<a id="sym-602973"></a>

## FDataRegistryOrTableRowCustomization::GetDataSourceComboStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 49 · function

```
void FDataRegistryOrTableRowCustomization::GetDataSourceComboStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

AST · строки 49–55

```
51 Вызывает OutComboBoxStrings.Add(MakeShared<FString>(LOCTEXT("DataTable", "Data Table").ToString()))
52 Вызывает OutComboBoxStrings.Add(MakeShared<FString>(LOCTEXT("DataRegistry", "Data Registry").ToString()))
53 Вызывает OutRestrictedItems.Add(false)
54 Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-602974"></a>

## FDataRegistryOrTableRowCustomization::GetDataSourceTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 57 · function

```
FString FDataRegistryOrTableRowCustomization::GetDataSourceTypeValueString() const
```

AST · строки 57–85

```
59 Если (!UseRegistryPropertyHandle.IsValid() || !UseRegistryPropertyHandle->IsValidHandle())
61   Возвращает LOCTEXT("NoneValue", "None").ToString()
64 Объявляет — bool bUseDataRegistryId = false;
65 Объявляет — const FPropertyAccess::Result SourceResult = UseRegistryPropertyHandle->GetValue(bUseDataRegistryId);
66 Если (SourceResult == FPropertyAccess::Success)
68   Если (bUseDataRegistryId)
70     Возвращает LOCTEXT("DataRegistry", "Data Registry").ToString()
72   Иначе
74     Возвращает LOCTEXT("DataTable", "Data Table").ToString()
77 Иначе
77   Если (SourceResult == FPropertyAccess::Fail)
79     Возвращает LOCTEXT("DataTable_None", "None").ToString()
81   Иначе
83     Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
```

<a id="sym-602975"></a>

## FDataRegistryOrTableRowCustomization::OnDataSourceSelected

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 88 · function

```
void FDataRegistryOrTableRowCustomization::OnDataSourceSelected(const FString & String)
```

AST · строки 88–120

```
90 Объявляет — const bool bUsingDataRegistry = String == LOCTEXT("DataRegistry", "Data Registry").ToString();
92 Объявляет — static auto CheckHandle = [](const TSharedPtr<IPropertyHandle>& Handle) { return Handle.IsValid() && Handle->IsValidHandle(); };
97 Если (CheckHandle(UseRegistryPropertyHandle))
99   Вызывает UseRegistryPropertyHandle->SetValue(bUsingDataRegistry)
102 Если (bUsingDataRegistry)
105   Если (CheckHandle(TablePropertyHandle) && CheckHandle(TableRowNamePropertyHandle))
107     Вызывает TablePropertyHandle->SetValue(static_cast<UDataTable*>(nullptr))
108     Вызывает TableRowNamePropertyHandle->SetValue(NAME_None)
111 Иначе
114   Если (CheckHandle(RegistryTypeNamePropertyHandle) && CheckHandle(RegistryItemNamePropertyHandle))
116     Вызывает RegistryTypeNamePropertyHandle->SetValue(FDataRegistryType().GetName())
117     Вызывает RegistryItemNamePropertyHandle->SetValue(NAME_None)
```

<a id="sym-602976"></a>

## FDataRegistryOrTableRowCustomization::OnDataSourceSelected::__anon88907a7c0102

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 93 · function

```
FDataRegistryOrTableRowCustomization::OnDataSourceSelected::__anon88907a7c0102(const TSharedPtr<IPropertyHandle>& Handle)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Возвращает Handle.IsValid() && Handle->IsValidHandle()
```

<a id="sym-602977"></a>

## FDataRegistryOrTableRowCustomization::GetCurrentDataRegistryValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 122 · function

```
FDataRegistryId FDataRegistryOrTableRowCustomization::GetCurrentDataRegistryValue() const
```

AST · строки 122–139

```
124 Объявляет — FDataRegistryId Result {};
126 Объявляет — static auto CheckHandle = [](const TSharedPtr<IPropertyHandle>& Handle) { return Handle.IsValid() && Handle->IsValidHandle(); };
131 Если (CheckHandle(RegistryTypeNamePropertyHandle) && CheckHandle(RegistryItemNamePropertyHandle))
133   Вызывает RegistryTypeNamePropertyHandle->GetValue(static_cast<FName&>(Result.RegistryType))
134   Вызывает RegistryItemNamePropertyHandle->GetValue(Result.ItemName)
137 Возвращает Result
```

<a id="sym-602978"></a>

## FDataRegistryOrTableRowCustomization::GetCurrentDataRegistryValue::__anon88907a7c0202

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 127 · function

```
FDataRegistryOrTableRowCustomization::GetCurrentDataRegistryValue::__anon88907a7c0202(const TSharedPtr<IPropertyHandle>& Handle)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — []
128 Возвращает Handle.IsValid() && Handle->IsValidHandle()
```

<a id="sym-602979"></a>

## FDataRegistryOrTableRowCustomization::SetCurrentDataRegistryValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 141 · function

```
void FDataRegistryOrTableRowCustomization::SetCurrentDataRegistryValue(FDataRegistryId NewValue)
```

AST · строки 141–153

```
143 Объявляет — static auto CheckHandle = [](const TSharedPtr<IPropertyHandle>& Handle) { return Handle.IsValid() && Handle->IsValidHandle(); };
148 Если (CheckHandle(RegistryTypeNamePropertyHandle) && CheckHandle(RegistryItemNamePropertyHandle))
150   Вызывает RegistryTypeNamePropertyHandle->SetValue(NewValue.RegistryType.GetName())
151   Вызывает RegistryItemNamePropertyHandle->SetValue(NewValue.ItemName)
```

<a id="sym-602980"></a>

## FDataRegistryOrTableRowCustomization::SetCurrentDataRegistryValue::__anon88907a7c0302

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 144 · function

```
FDataRegistryOrTableRowCustomization::SetCurrentDataRegistryValue::__anon88907a7c0302(const TSharedPtr<IPropertyHandle>& Handle)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает Handle.IsValid() && Handle->IsValidHandle()
```

<a id="sym-602981"></a>

## FDataRegistryOrTableRowCustomization::GetCurrentValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 155 · function

```
FDataRegistryOrTableRow FDataRegistryOrTableRowCustomization::GetCurrentValue() const
```

AST · строки 155–191

```
157 Объявляет — FDataRegistryOrTableRow Result;
159 Объявляет — static auto CheckHandle = [](const TSharedPtr<IPropertyHandle>& Handle) { return Handle.IsValid() && Handle->IsValidHandle(); };
164 Если (!CheckHandle(UseRegistryPropertyHandle) || !CheckHandle(RegistryTypeNamePropertyHandle) || !CheckHandle(RegistryItemNamePropertyHandle) || !CheckHandle(TablePropertyHandle) || !CheckHandle(TableRowNamePropertyHandle))
170   Возвращает Result
173 Вызывает UseRegistryPropertyHandle->GetValue(Result.bUseDataRegistryId)
175 Если (Result.bUseDataRegistryId)
177   Вызывает RegistryTypeNamePropertyHandle->GetValue(static_cast<FName&>(Result.DataRegistryId.RegistryType))
178   Вызывает RegistryItemNamePropertyHandle->GetValue(Result.DataRegistryId.ItemName)
180 Иначе
182   Объявляет — UObject* SourceDataTable = nullptr;
184   Вызывает TablePropertyHandle->GetValue(SourceDataTable)
185   Записывает в Result.DataTableRow.DataTable значение Cast<UDataTable>(SourceDataTable)
187   Вызывает TableRowNamePropertyHandle->GetValue(Result.DataTableRow.RowName)
190 Возвращает Result
```

<a id="sym-602982"></a>

## FDataRegistryOrTableRowCustomization::GetCurrentValue::__anon88907a7c0402

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 160 · function

```
FDataRegistryOrTableRowCustomization::GetCurrentValue::__anon88907a7c0402(const TSharedPtr<IPropertyHandle>& Handle)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — []
161 Возвращает Handle.IsValid() && Handle->IsValidHandle()
```

<a id="sym-602983"></a>

## FDataRegistryOrTableRowCustomization::OnGetDataRegistryTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 193 · function

```
FString FDataRegistryOrTableRowCustomization::OnGetDataRegistryTypeValueString() const
```

AST · строки 193–202

```
195 Объявляет — FDataRegistryOrTableRow CurrentId = GetCurrentValue();
196 Если (CurrentId.bUseDataRegistryId)
198   Возвращает CurrentId.DataRegistryId.RegistryType.ToString()
201 Возвращает LOCTEXT("NoneValue", "None").ToString()
```

<a id="sym-602984"></a>

## FDataRegistryOrTableRowCustomization::ShouldFilterDataTableAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 204 · function

```
bool FDataRegistryOrTableRowCustomization::ShouldFilterDataTableAsset(const struct FAssetData & AssetData)
```

AST · строки 204–224

```
206 Если (!FilterStructName.IsNone())
208   Объявляет — static const FName RowStructureTagName("RowStructure");
209   Объявляет — UScriptStruct* RowFilterStruct = UClass::TryFindTypeSlow<UScriptStruct>(FilterStructName.ToString());
210   Объявляет — FString RowStructure;
211   Если (AssetData.GetTagValue<FString>(RowStructureTagName, RowStructure))
214     Объявляет — UScriptStruct* RowStruct = UClass::TryFindTypeSlow<UScriptStruct>(RowStructure);
216     Если (RowStruct && RowFilterStruct && RowStruct->IsChildOf(RowFilterStruct))
218       Возвращает false
221   Возвращает true
223 Возвращает false
```

<a id="sym-602985"></a>

## FDataRegistryOrTableRowCustomization::OnGetDataTableRowStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 226 · function

```
void FDataRegistryOrTableRowCustomization::OnGetDataTableRowStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

AST · строки 226–251

```
228 Объявляет — FDataRegistryOrTableRow CurrentId = GetCurrentValue();
229 Если (CurrentId.bUseDataRegistryId)
231   Завершает вызов без значения
234 Объявляет — TArray<FName> AllRowNames;
235 Если (CurrentId.DataTableRow.DataTable != nullptr)
237   Цикл — for (TMap<FName, uint8*>::TConstIterator Iterator(CurrentId.DataTableRow.DataTable->GetRowMap()); Iterator; ++Iterator)
239     Вызывает AllRowNames.Add(Iterator.Key())
243   Вызывает AllRowNames.Sort(FNameLexicalLess())
246 Перебор — for (const FName& RowName : AllRowNames)
248   Вызывает OutStrings.Add(MakeShared<FString>(RowName.ToString()))
249   Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-602986"></a>

## FDataRegistryOrTableRowCustomization::OnGetDataTableRowValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 253 · function

```
FString FDataRegistryOrTableRowCustomization::OnGetDataTableRowValueString() const
```

AST · строки 253–278

```
255 Если (!TableRowNamePropertyHandle.IsValid() || !TableRowNamePropertyHandle->IsValidHandle())
257   Возвращает FString()
260 Объявляет — FName RowNameValue;
261 Объявляет — const FPropertyAccess::Result RowResult = TableRowNamePropertyHandle->GetValue(RowNameValue);
262 Если (RowResult == FPropertyAccess::Success)
264   Если (RowNameValue.IsNone())
266     Возвращает LOCTEXT("DataTable_None", "None").ToString()
268   Возвращает RowNameValue.ToString()
270 Иначе
270   Если (RowResult == FPropertyAccess::Fail)
272     Возвращает LOCTEXT("DataTable_None", "None").ToString()
274   Иначе
276     Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
```

<a id="sym-602987"></a>

## FDataRegistryOrTableRowCustomization::OnGetDataRegistryNameValueText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 280 · function

```
FText FDataRegistryOrTableRowCustomization::OnGetDataRegistryNameValueText() const
```

AST · строки 280–295

```
282 Объявляет — FDataRegistryId CurrentId = GetCurrentDataRegistryValue();
283 Если (!CurrentId.ItemName.IsNone())
285   Возвращает FText::FromName(CurrentId.ItemName)
288 Объявляет — FName TempName;
289 Если (RegistryItemNamePropertyHandle.IsValid() && RegistryItemNamePropertyHandle->GetValue(TempName) == FPropertyAccess::MultipleValues)
291   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
294 Возвращает LOCTEXT("NoneValue", "None")
```

<a id="sym-602988"></a>

## FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetVisibility

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 297 · function

```
EVisibility FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetVisibility() const
```

AST · строки 297–301

```
299 Объявляет — FDataRegistryId CurrentId = GetCurrentDataRegistryValue();
300 Возвращает CurrentId.RegistryType.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-602989"></a>

## FDataRegistryOrTableRowCustomization::OnClickOpenDataRegistryAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 303 · function

```
FReply FDataRegistryOrTableRowCustomization::OnClickOpenDataRegistryAsset()
```

AST · строки 303–316

```
305 Объявляет — FDataRegistryId CurrentId = GetCurrentDataRegistryValue();
307 Если (const UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get())
309   Если (UDataRegistry* DataRegistry = DataRegistrySubsystem->GetRegistryForType(CurrentId.RegistryType))
311     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(DataRegistry)
315 Возвращает FReply::Handled()
```

<a id="sym-602990"></a>

## FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetTooltip

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 319 · function

```
FText FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetTooltip() const
```

AST · строки 319–334

```
321 Объявляет — FDataRegistryId CurrentId = GetCurrentDataRegistryValue();
323 Если (const UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get())
325   Если (UDataRegistry* DataRegistry = DataRegistrySubsystem->GetRegistryForType(CurrentId.RegistryType))
327     Объявляет — FFormatNamedArguments Args;
328     Вызывает Args.Add(TEXT("Asset"), FText::AsCultureInvariant(DataRegistry->GetName()))
329     Возвращает FText::Format(LOCTEXT("OpenSpecificDataRegistry", "Open '{Asset}' in the editor"), Args)
333 Возвращает LOCTEXT("OpenDataRegistry", "Open the Data Registry in the editor")
```

<a id="sym-602991"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 337 · function

```
void FDataRegistryOrTableRowCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 337–580

```
340 Объявляет — static auto CheckHandle = [](const TSharedPtr<IPropertyHandle>& Handle) { return Handle.IsValid() && Handle->IsValidHandle(); };
346 Записывает в UseRegistryPropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataRegistryOrTableRow, bUseDataRegistryId))
347 Если (!CheckHandle(UseRegistryPropertyHandle))
349   Завершает вызов без значения
352 Объявляет — TSharedPtr<IPropertyHandle> RegistryIdPropertyHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataRegistryOrTableRow, DataRegistryId));
354 Если (!CheckHandle(RegistryIdPropertyHandle))
356   Завершает вызов без значения
359 Объявляет — TSharedPtr<IPropertyHandle> RegistryTypePropertyHandle = RegistryIdPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataRegistryId, RegistryType));
360 Если (!CheckHandle(RegistryTypePropertyHandle))
362   Завершает вызов без значения
365 Записывает в RegistryTypeNamePropertyHandle значение RegistryTypePropertyHandle->GetChildHandle(FName("Name"))
366 Если (!CheckHandle(RegistryTypeNamePropertyHandle))
368   Завершает вызов без значения
371 Записывает в RegistryItemNamePropertyHandle значение RegistryIdPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataRegistryId, ItemName))
372 Если (!CheckHandle(RegistryItemNamePropertyHandle))
374   Завершает вызов без значения
377 Объявляет — TSharedPtr<IPropertyHandle> DataTableRowPropertyHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataRegistryOrTableRow, DataTableRow));
378 Если (!CheckHandle(DataTableRowPropertyHandle))
380   Завершает вызов без значения
383 Записывает в TablePropertyHandle значение DataTableRowPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataTableRowHandle, DataTable))
384 Если (!CheckHandle(TablePropertyHandle))
386   Завершает вызов без значения
389 Записывает в TableRowNamePropertyHandle значение DataTableRowPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDataTableRowHandle, RowName))
390 Если (!CheckHandle(TableRowNamePropertyHandle))
392   Завершает вызов без значения
395 Объявляет — FPropertyComboBoxArgs SelectSourceTypeArgs(UseRegistryPropertyHandle, FOnGetPropertyComboBoxStrings::CreateSP(this, &FDataRegistryOrTableRowCustomization::GetDataSourceComboStrings), FOnGetPropertyComboBoxValue::CreateSP(this, &FDataRegistryOrTableRowCustomization::GetDataSourceTypeValueString), FOnPropertyComboBoxValueSelected::CreateSP(this, &FDataRegistryOrTableRowCustomization::OnDataSourceSelected) );
401 Объявляет — FPropertyComboBoxArgs DataRegistryIdTypeArgs(RegistryTypeNamePropertyHandle, FOnGetPropertyComboBoxStrings::CreateStatic(FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings, true, RegistryFilterStructName), FOnGetPropertyComboBoxValue::CreateSP(this, &FDataRegistryOrTableRowCustomization::OnGetDataRegistryTypeValueString));
404 Записывает в DataRegistryIdTypeArgs.ShowSearchForItemCount значение 1
406 Объявляет — FPropertyComboBoxArgs DataTableRowStringsArgs(TableRowNamePropertyHandle, FOnGetPropertyComboBoxStrings::CreateSP(this, &FDataRegistryOrTableRowCustomization::OnGetDataTableRowStrings), FOnGetPropertyComboBoxValue::CreateSP(this, &FDataRegistryOrTableRowCustomization::OnGetDataTableRowValueString));
409 Записывает в DataTableRowStringsArgs.ShowSearchForItemCount значение 1
411 Объявляет — auto IsUsingDataRegistry = [PropertyHandleWP = UseRegistryPropertyHandle.ToWeakPtr()]() { bool bResult = false; TSharedPtr<IPropertyHandle> UseRegistryPropertyHandle = PropertyHandleWP.Pin(); if (UseRegistryPropertyHandle.IsValid() && UseRegistryPropertyHandle->IsValidHandle()) { UseRegistryPropertyHandle->GetValue(bResult); } return bResult ? EVisibility::Visible : EVisibility::Collapsed; };
424 Объявляет — auto IsUsingDataTable = [PropertyHandleWP = UseRegistryPropertyHandle.ToWeakPtr()]() { bool bResult = false; TSharedPtr<IPropertyHandle> UseRegistryPropertyHandle = PropertyHandleWP.Pin(); if (UseRegistryPropertyHandle.IsValid() && UseRegistryPropertyHandle->IsValidHandle()) { UseRegistryPropertyHandle->GetValue(bResult); } return bResult ? EVisibility::Collapsed : EVisibility::Visible; };
437 Объявляет — auto IsUsingDataTableAndSourceSelected = [TablePropertyHandleWP = TablePropertyHandle.ToWeakPtr(), IsUsingDataTable]() { if (IsUsingDataTable() == EVisibility::Collapsed) { return EVisibility::Collapsed; } UObject* SourceDataTable = nullptr; TSharedPtr<IPropertyHandle> TablePropertyHandle = TablePropertyHandleWP.Pin(); if (TablePropertyHandle.IsValid() && TablePropertyHandle->IsValidHandle()) { TablePropertyHandle->GetValue(SourceDataTable); } return SourceDataTable != nullptr ? EVisibility::Visible : EVisibility::Collapsed; };
456 Объявляет — auto IsUsingDataRegistryAndSourceSelected = [RegistryTypeNamePropertyHandleWP = RegistryTypeNamePropertyHandle.ToWeakPtr(), IsUsingDataRegistry]() { if (IsUsingDataRegistry() == EVisibility::Collapsed) { return EVisibility::Collapsed; } FName RegistryType = NAME_None; TSharedPtr<IPropertyHandle> RegistryTypeNamePropertyHandle = RegistryTypeNamePropertyHandleWP.Pin(); if (RegistryTypeNamePropertyHandle.IsValid() && RegistryTypeNamePropertyHandle->IsValidHandle()) { RegistryTypeNamePropertyHandle->GetValue(RegistryType); } return RegistryType.IsNone() ? EVisibility::Collapsed : EVisibility::Visible; };
475 Объявляет — FUIAction CopyAction;
476 Объявляет — FUIAction PasteAction;
477 Вызывает InStructPropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
479 Вызывает StructBuilder.AddCustomRow(LOCTEXT("DataTableOrRegistry", "Data Table Or Registry")) .CopyAction(CopyAction) .PasteAction(PasteAction) .NameContent() .HAlign(HAlign_Fill) [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(800.f) [ SNew(SWrapBox) .UseAllottedSize(true) .Orientation(Orient_Horizontal) .HAlign(HAlign_Fill) + SWrapBox::Slot() .FillEmptySpace(false) [ PropertyCustomizationHelpers::MakePropertyComboBox(SelectSourceTypeArgs) ] + SWrapBox::Slot() .FillEmptySpace(true) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(TablePropertyHandle) .AllowedClass(UDataTable::StaticClass()) .OnShouldFilterAsset(this, &FDataRegistryOrTableRowCustomization::ShouldFilterDataTableAsset) .Visibility(TAttribute<EVisibility>::Create(IsUsingDataTable)) ] + SWrapBox::Slot() .FillEmptySpace(true) [ SNew(SHorizontalBox) .Visibility(TAttribute<EVisibility>::Create(IsUsingDataRegistry)) + SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakePropertyComboBox(DataRegistryIdTypeArgs) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(1, 0) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(this, &FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetTooltip) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FDataRegistryOrTableRowCustomization::OnClickOpenDataRegistryAsset) .ContentPadding(0.0f) .IsFocusable(false) .Visibility(this, &FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetVisibility) [ SNew(SImage) .Image(FAppStyle::GetBrush("SystemWideCommands.SummonOpenAssetDialog")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SWrapBox::Slot() .FillEmptySpace(true) [ SNew(SBox) .Padding(0.0f) .Visibility(TAttribute<EVisibility>::Create(IsUsingDataTableAndSourceSelected)) .VAlign(VAlign_Center) [ PropertyCustomizationHelpers::MakePropertyComboBox(DataTableRowStringsArgs) ] ] + SWrapBox::Slot() .FillEmptySpace(true) [ SNew(SDataRegistryItemNameWidget) .OnGetDisplayText(this, &FDataRegistryOrTableRowCustomization::OnGetDataRegistryNameValueText) .OnGetId(this, &FDataRegistryOrTableRowCustomization::GetCurrentDataRegistryValue) .OnSetId(this, &FDataRegistryOrTableRowCustomization::SetCurrentDataRegistryValue) .bAllowClear(true) .Visibility(TAttribute<EVisibility>::Create(IsUsingDataRegistryAndSourceSelected)) ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>::CreateLambda([InStructPropertyHandle]() -> bool { return InStructPropertyHandle->IsValidHandle() && InStructPropertyHandle->DiffersFromDefault(); }), FSimpleDelegate::CreateLambda([InStructPropertyHandle]() { if (InStructPropertyHandle->IsValidHandle()) { InStructPropertyHandle->ResetToDefault(); } }) ))
```

<a id="sym-602992"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0502

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 341 · function

```
FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0502(const TSharedPtr<IPropertyHandle>& Handle)
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — []
342 Возвращает Handle.IsValid() && Handle->IsValidHandle()
```

<a id="sym-602993"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0602

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 412 · function

```
FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0602()
```

Лямбда AST · строки 412–422

```
411 Захват лямбды — [PropertyHandleWP = UseRegistryPropertyHandle.ToWeakPtr()]
413 Объявляет — bool bResult = false;
415 Объявляет — TSharedPtr<IPropertyHandle> UseRegistryPropertyHandle = PropertyHandleWP.Pin();
417 Если (UseRegistryPropertyHandle.IsValid() && UseRegistryPropertyHandle->IsValidHandle())
419   Вызывает UseRegistryPropertyHandle->GetValue(bResult)
421 Возвращает bResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-602994"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0702

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 425 · function

```
FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0702()
```

Лямбда AST · строки 425–435

```
424 Захват лямбды — [PropertyHandleWP = UseRegistryPropertyHandle.ToWeakPtr()]
426 Объявляет — bool bResult = false;
428 Объявляет — TSharedPtr<IPropertyHandle> UseRegistryPropertyHandle = PropertyHandleWP.Pin();
430 Если (UseRegistryPropertyHandle.IsValid() && UseRegistryPropertyHandle->IsValidHandle())
432   Вызывает UseRegistryPropertyHandle->GetValue(bResult)
434 Возвращает bResult ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-602995"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0802

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 437 · function

```
FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0802()
```

Лямбда AST · строки 437–454

```
437 Захват лямбды — [TablePropertyHandleWP = TablePropertyHandle.ToWeakPtr(), IsUsingDataTable]
439 Если (IsUsingDataTable() == EVisibility::Collapsed)
441   Возвращает EVisibility::Collapsed
444 Объявляет — UObject* SourceDataTable = nullptr;
446 Объявляет — TSharedPtr<IPropertyHandle> TablePropertyHandle = TablePropertyHandleWP.Pin();
448 Если (TablePropertyHandle.IsValid() && TablePropertyHandle->IsValidHandle())
450   Вызывает TablePropertyHandle->GetValue(SourceDataTable)
453 Возвращает SourceDataTable != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-602996"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0902

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 456 · function

```
FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0902()
```

Лямбда AST · строки 456–473

```
456 Захват лямбды — [RegistryTypeNamePropertyHandleWP = RegistryTypeNamePropertyHandle.ToWeakPtr(), IsUsingDataRegistry]
458 Если (IsUsingDataRegistry() == EVisibility::Collapsed)
460   Возвращает EVisibility::Collapsed
463 Объявляет — FName RegistryType = NAME_None;
465 Объявляет — TSharedPtr<IPropertyHandle> RegistryTypeNamePropertyHandle = RegistryTypeNamePropertyHandleWP.Pin();
467 Если (RegistryTypeNamePropertyHandle.IsValid() && RegistryTypeNamePropertyHandle->IsValidHandle())
469   Вызывает RegistryTypeNamePropertyHandle->GetValue(RegistryType)
472 Возвращает RegistryType.IsNone() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-602997"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0a02

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 569 · function

```
bool FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0a02()
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — [InStructPropertyHandle]
570 Возвращает InStructPropertyHandle->IsValidHandle() && InStructPropertyHandle->DiffersFromDefault()
```

<a id="sym-602998"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0b02

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.cpp, строка 573 · function

```
FDataRegistryOrTableRowCustomization::CustomizeChildren::__anon88907a7c0b02()
```

Лямбда AST · строки 573–578

```
572 Захват лямбды — [InStructPropertyHandle]
574 Если (InStructPropertyHandle->IsValidHandle())
576   Вызывает InStructPropertyHandle->ResetToDefault()
```

<a id="sym-602999"></a>

## FDataRegistryOrTableRowCustomization::MakeInstance

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDataRegistryOrTableRowCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0603.md#sym-602971)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-603000"></a>

## FDataRegistryOrTableRowCustomization::CustomizeHeader

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 19 · prototype

```
void FDataRegistryOrTableRowCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0603.md#sym-602972)

Комментарий исходника

```
IPropertyTypeCustomization interface
```


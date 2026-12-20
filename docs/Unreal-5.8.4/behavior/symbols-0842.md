# Записи 841001–842000

[По модулям](README.md) · [Предыдущий том](symbols-0841.md) · [Следующий том](symbols-0843.md)

<a id="sym-841001"></a>

## SAvaRundownPageList::GetPagesToPreviewContinue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 177 · prototype

```
TArray<int32> SAvaRundownPageList::GetPagesToPreviewContinue() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840914)

<a id="sym-841002"></a>

## SAvaRundownPageList::GetPagesToTakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 178 · prototype

```
TArray<int32> SAvaRundownPageList::GetPagesToTakeToProgram() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840916)

<a id="sym-841003"></a>

## SAvaRundownPageList::GetPageIdToPreviewNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 179 · prototype

```
int32 SAvaRundownPageList::GetPageIdToPreviewNext() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840917)

<a id="sym-841004"></a>

## SAvaRundownPageList::IsPageVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 181 · function

```
bool SAvaRundownPageList::IsPageVisible(const FAvaRundownPage & InPage) const
```

AST · строки 181–184

```
183 Возвращает VisiblePageIds.Contains(InPage.GetPageId())
```

<a id="sym-841005"></a>

## SAvaRundownPageList::IsPageVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 186 · function

```
bool SAvaRundownPageList::IsPageVisible(int32 InPageId) const
```

Возвращает результат VisiblePageIds.Contains с аргументами InPageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает VisiblePageIds.Contains(InPageId)
```

<a id="sym-841006"></a>

## SAvaRundownPageList::RefreshPagesVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 192 · prototype

```
void SAvaRundownPageList::RefreshPagesVisibility()
```

[Разбор связанной реализации](symbols-0841.md#sym-840898)

Комментарий исходника

```
Applies PageTextFilter to current page list and caches the result.
```

<a id="sym-841007"></a>

## SAvaRundownPageList::OnAssetSearchBoxSuggestionChosen

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 195 · prototype

```
FText SAvaRundownPageList::OnAssetSearchBoxSuggestionChosen(const FText & InSearchText,const FString & InSuggestion)
```

[Разбор связанной реализации](symbols-0841.md#sym-840900)

<a id="sym-841008"></a>

## SAvaRundownPageList::OnSearchTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 197 · prototype

```
void SAvaRundownPageList::OnSearchTextChanged(const FText & FilterText)
```

[Разбор связанной реализации](symbols-0841.md#sym-840901)

<a id="sym-841009"></a>

## SAvaRundownPageList::OnSearchTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 199 · prototype

```
void SAvaRundownPageList::OnSearchTextCommitted(const FText & FilterText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0841.md#sym-840902)

<a id="sym-841010"></a>

## SAvaRundownPageList::OnSearchBoxSuggestionFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 201 · prototype

```
void SAvaRundownPageList::OnSearchBoxSuggestionFilter(const FText & InSearchText,TArray<FAssetSearchBoxSuggestion> & OutPossibleSuggestions,FText & OutSuggestionHighlightText)
```

[Разбор связанной реализации](symbols-0841.md#sym-840903)

<a id="sym-841011"></a>

## SAvaRundownPageList::OnPageTextFilterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 203 · prototype

```
void SAvaRundownPageList::OnPageTextFilterChanged()
```

[Разбор связанной реализации](symbols-0841.md#sym-840904)

<a id="sym-841012"></a>

## SAvaRundownPageList::OnActiveTabChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 205 · prototype

```
void SAvaRundownPageList::OnActiveTabChanged(TSharedPtr<SDockTab> InPreviouslyActive,TSharedPtr<SDockTab> InNewlyActivated)
```

[Разбор связанной реализации](symbols-0841.md#sym-840905)

<a id="sym-841013"></a>

## SAvaRundownPageList::AddPastedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 237 · prototype

```
TArray<int32> SAvaRundownPageList::AddPastedPages(const TArray<FAvaRundownPage> & InPages)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841014"></a>

## SAvaRundownPageViewRow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 34 · function

```
void SAvaRundownPageViewRow::Construct(const FArguments & InArgs,FAvaRundownPageViewPtr InPageView,const TSharedRef<SAvaRundownPageList> & InPageList)
```

AST · строки 34–50

```
36 Записывает в PageViewWeak значение InPageView
37 Записывает в PageListWeak значение InPageList
39 Объявляет — TSharedPtr<SListView<FAvaRundownPageViewPtr>> PageListView = InPageList->GetPageListView();
40 Вызывает check(PageListView.IsValid())
42 Вызывает SMultiColumnTableRow::Construct( FSuperRowType::FArguments() .OnDragDetected(this, &SAvaRundownPageViewRow::OnPageViewDragDetected) .OnCanAcceptDrop(this, &SAvaRundownPageViewRow::OnPageViewCanAcceptDrop) .OnAcceptDrop(this, &SAvaRundownPageViewRow::OnPageViewAcceptDrop) , PageListView.ToSharedRef() )
49 Вызывает SetBorderImage(TAttribute<const FSlateBrush*>(this, &SAvaRundownPageViewRow::GetBorder))
```

<a id="sym-841015"></a>

## SAvaRundownPageViewRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 52 · function

```
TSharedRef<SWidget> SAvaRundownPageViewRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 52–67

```
54 Если (const FAvaRundownPageViewPtr PageView = PageViewWeak.Pin())
56   Если (const TSharedPtr<IAvaRundownPageViewColumn> Column = PageListWeak.Pin()->FindColumn(InColumnName))
58     Объявляет — const TSharedRef<SWidget> RowWidget = Column->ConstructRowWidget(PageView.ToSharedRef(), SharedThis(this));
59     Вызывает RowWidget->SetOnMouseDoubleClick(FPointerEventHandler::CreateLambda([this](const FGeometry&, const FPointerEvent&) { return PageViewWeak.IsValid()? PageViewWeak.Pin()->OnPreviewButtonClicked() : FReply::Handled(); }))
63     Возвращает RowWidget
66 Возвращает SNullWidget::NullWidget
```

<a id="sym-841016"></a>

## SAvaRundownPageViewRow::GenerateWidgetForColumn::__anonfcb579440102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 60 · function

```
SAvaRundownPageViewRow::GenerateWidgetForColumn::__anonfcb579440102(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Возвращает PageViewWeak.IsValid()? PageViewWeak.Pin()->OnPreviewButtonClicked() : FReply::Handled()
```

<a id="sym-841017"></a>

## SAvaRundownPageViewRow::GetBorder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 69 · function

```
const FSlateBrush * SAvaRundownPageViewRow::GetBorder() const
```

AST · строки 69–92

```
71 Если (const TSharedPtr<IAvaRundownPageView> PageView = PageViewWeak.Pin())
73   Объявляет — const UAvaRundown* const Rundown = PageView->GetRundown();
74   Если (Rundown && !PageView->IsTemplate())
76     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
77     Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPageContextualStatuses(Rundown);
79     Если (FAvaRundownPage::StatusesContainsStatus(Statuses, { EAvaRundownPageStatus::Loaded, EAvaRundownPageStatus::Playing }))
81       Возвращает GetRowColorBrush(EAvaRundownRowState::Active)
84     Если (FAvaRundownPage::StatusesContainsStatus(Statuses, { EAvaRundownPageStatus::Error, EAvaRundownPageStatus::Missing }))
86       Возвращает GetRowColorBrush(EAvaRundownRowState::Disabled)
91 Возвращает SMultiColumnTableRow::GetBorder()
```

<a id="sym-841018"></a>

## SAvaRundownPageViewRow::OnPageViewDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 94 · function

```
FReply SAvaRundownPageViewRow::OnPageViewDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 94–104

```
96 Объявляет — TSharedPtr<SAvaRundownPageList> PageList = PageListWeak.Pin();
98 Если (!PageList.IsValid() || PageList->GetSelectedPageIds().IsEmpty())
100   Возвращает FReply::Unhandled()
103 Возвращает FReply::Handled().BeginDragDrop(FAvaRundownPageViewRowDragDropOp::New(PageList))
```

<a id="sym-841019"></a>

## SAvaRundownPageViewRow::OnPageViewCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 106 · function

```
TOptional<EItemDropZone> SAvaRundownPageViewRow::OnPageViewCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaRundownPageViewPtr InItem)
```

AST · строки 106–117

```
108 Если (TSharedPtr<SAvaRundownPageList> PageList = PageListWeak.Pin())
110   Если (PageList->CanHandleDragObjects(InDragDropEvent))
112     Возвращает InDropZone
116 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-841020"></a>

## SAvaRundownPageViewRow::OnPageViewAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 119 · function

```
FReply SAvaRundownPageViewRow::OnPageViewAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaRundownPageViewPtr InItem)
```

AST · строки 119–130

```
121 Если (const TSharedPtr<SAvaRundownPageList> PageList = PageListWeak.Pin())
123   Если (PageList->HandleDropEvent(InDragDropEvent, InDropZone, InItem))
125     Возвращает FReply::Handled()
129 Возвращает FReply::Unhandled()
```

<a id="sym-841021"></a>

## SAvaRundownPageViewRow::GetRowColorBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 132 · function

```
const FSlateBrush * SAvaRundownPageViewRow::GetRowColorBrush(EAvaRundownRowState InRowState) const
```

AST · строки 132–163

```
134 Объявляет — using namespace UE::AvaMediaEditor::RowUtils;
135 Объявляет — FName NormalStateBrushName;
136 Объявляет — FName HoveredStateBrushName;
137 Объявляет — FName SelectedStateBrushName;
139 Если (InRowState == EAvaRundownRowState::Active)
141   Записывает в NormalStateBrushName значение ActivePageBrushName
142   Записывает в HoveredStateBrushName значение ActivePageHoveredBrushName
143   Записывает в SelectedStateBrushName значение ActivePageSelectedBrushName
145 Иначе
147   Записывает в NormalStateBrushName значение DisabledPageBrushName
148   Записывает в HoveredStateBrushName значение DisabledPageHoveredBrushName
149   Записывает в SelectedStateBrushName значение DisabledPageSelectedBrushName
152 Если (IsHovered())
154   Возвращает FAvaMediaEditorStyle::Get().GetBrush(HoveredStateBrushName)
157 Если (IsSelected())
159   Возвращает FAvaMediaEditorStyle::Get().GetBrush(SelectedStateBrushName)
162 Возвращает FAvaMediaEditorStyle::Get().GetBrush(NormalStateBrushName)
```

<a id="sym-841022"></a>

## FAvaRundownPageViewRowDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 165 · function

```
TSharedPtr<SWidget> FAvaRundownPageViewRowDragDropOp::GetDefaultDecorator() const
```

AST · строки 165–182

```
167 Объявляет — TArray<FText> IdTexts;
169 Перебор — for (int32 DraggedId : DraggedIds)
171   Вызывает IdTexts.Add(FText::AsNumber(DraggedId, &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions))
174 Возвращает SNew(SBorder) .Padding(5.f) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(STextBlock) .Text(FText::Join(LOCTEXT("Comma", ", "), IdTexts)) ]
```

<a id="sym-841023"></a>

## FAvaRundownPageViewRowDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.cpp, строка 184 · function

```
TSharedRef<FAvaRundownPageViewRowDragDropOp> FAvaRundownPageViewRowDragDropOp::New(const TSharedPtr<SAvaRundownPageList> & InPageList)
```

AST · строки 184–193

```
186 Вызывает check(InPageList.IsValid())
188 Объявляет — TSharedRef<FAvaRundownPageViewRowDragDropOp> Operation = MakeShared<FAvaRundownPageViewRowDragDropOp>();
189 Записывает в Operation->PageListWeak значение InPageList
190 Записывает в Operation->DraggedIds значение InPageList->GetSelectedPageIds()
191 Вызывает Operation->Construct()
192 Возвращает Operation
```

<a id="sym-841024"></a>

## FAvaRundownPageViewRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 32 · prototype

```
FAvaRundownPageViewRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAvaRundownPageViewRowDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-841025"></a>

## FAvaRundownPageViewRowDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 36 · prototype

```
TSharedRef<FAvaRundownPageViewRowDragDropOp> FAvaRundownPageViewRowDragDropOp::New(const TSharedPtr<SAvaRundownPageList> & InPageList)
```

[Разбор связанной реализации](symbols-0842.md#sym-841023)

<a id="sym-841026"></a>

## FAvaRundownPageViewRowDragDropOp::GetPageList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 38 · function

```
TSharedPtr<SAvaRundownPageList> FAvaRundownPageViewRowDragDropOp::GetPageList() const
```

Возвращает результат PageListWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает PageListWeak.Pin()
```

<a id="sym-841027"></a>

## FAvaRundownPageViewRowDragDropOp::GetDraggedIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 39 · function

```
const TArray<int32> & FAvaRundownPageViewRowDragDropOp::GetDraggedIds() const
```

Границы Ctags · строки 39–39

```
39 Возвращает DraggedIds
```

<a id="sym-841028"></a>

## SAvaRundownPageViewRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 51 · function

```
SAvaRundownPageViewRow::SLATE_BEGIN_ARGS(SAvaRundownPageViewRow)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-841029"></a>

## SAvaRundownPageViewRow::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 52 · prototype

```
SAvaRundownPageViewRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-841030"></a>

## SAvaRundownPageViewRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 57 · prototype

```
TSharedRef<SWidget> SAvaRundownPageViewRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0842.md#sym-841015)

<a id="sym-841031"></a>

## SAvaRundownPageViewRow::GetBorder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 59 · prototype

```
const FSlateBrush * SAvaRundownPageViewRow::GetBorder() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841017)

<a id="sym-841032"></a>

## SAvaRundownPageViewRow::OnPageViewDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 62 · prototype

```
FReply SAvaRundownPageViewRow::OnPageViewDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841018)

<a id="sym-841033"></a>

## SAvaRundownPageViewRow::OnPageViewCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 63 · prototype

```
TOptional<EItemDropZone> SAvaRundownPageViewRow::OnPageViewCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaRundownPageViewPtr InItem)
```

[Разбор связанной реализации](symbols-0842.md#sym-841019)

<a id="sym-841034"></a>

## SAvaRundownPageViewRow::OnPageViewAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 64 · prototype

```
FReply SAvaRundownPageViewRow::OnPageViewAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaRundownPageViewPtr InItem)
```

[Разбор связанной реализации](symbols-0842.md#sym-841020)

<a id="sym-841035"></a>

## SAvaRundownPageViewRow::GetRowColorBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageViewRow.h, строка 70 · prototype

```
const FSlateBrush * SAvaRundownPageViewRow::GetRowColorBrush(EAvaRundownRowState InRowState) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841021)

<a id="sym-841036"></a>

## SAvaRundownReadPageEditableTextBox::IsKeyRelevant

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 17 · function

```
bool SAvaRundownReadPageEditableTextBox::IsKeyRelevant(const FKeyEvent & InKeyEvent) const
```

AST · строки 17–26

```
19 Объявляет — static const TSet<FKey> NumPadKeys { EKeys::NumPadZero, EKeys::NumPadOne, EKeys::NumPadTwo , EKeys::NumPadThree, EKeys::NumPadFour, EKeys::NumPadFive, EKeys::NumPadSix, EKeys::NumPadSeven , EKeys::NumPadEight, EKeys::NumPadNine };
23 Объявляет — const bool bTextNeedsFocus = EditableText.IsValid() && !EditableText->HasKeyboardFocus();
25 Возвращает bTextNeedsFocus && NumPadKeys.Contains(InKeyEvent.GetKey())
```

<a id="sym-841037"></a>

## SAvaRundownReadPageEditableTextBox::ProcessRundownKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 28 · function

```
bool SAvaRundownReadPageEditableTextBox::ProcessRundownKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 28–40

```
31 Если (IsKeyRelevant(InKeyEvent))
33   Вызывает SetText(FText::GetEmpty())
34   Объявляет — TSharedRef<SWidget> TextWidget = EditableText.ToSharedRef();
35   Вызывает FSlateApplication::Get().SetKeyboardFocus(TextWidget)
36   Вызывает TextWidget->OnKeyDown(TextWidget->GetTickSpaceGeometry(), InKeyEvent)
37   Возвращает true
39 Возвращает false
```

<a id="sym-841038"></a>

## SAvaRundownReadPage::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 43 · function

```
void SAvaRundownReadPage::Construct(const FArguments & InArgs,TSharedPtr<FAvaRundownEditor> InRundownEditor)
```

AST · строки 43–81

```
45 Записывает в RundownEditorWeak значение InRundownEditor
46 Вызывает InRundownEditor->GetOnPageEvent().AddSP(this, &SAvaRundownReadPage::OnPageEvent)
48 Объявляет — const int32 PageId = InRundownEditor->GetFirstSelectedPageOnActiveSubListWidget();
49 Объявляет — const FText PageIdText = PageId != FAvaRundownPage::InvalidPageId ? FText::AsNumber(PageId, &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions) : FText::GetEmpty();
55 Объявляет — constexpr float ReadPageWidth = 40.f;
57 Операция — ChildSlot .Padding(2.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(EVerticalAlignment::VAlign_Center) [ SAssignNew(ReadPageText, SAvaRundownReadPageEditableTextBox) .Text(PageIdText) .OnVerifyTextChanged(this, &SAvaRundownReadPage::OnVerifyTextChanged) .OnTextCommitted(this, &SAvaRundownReadPage::OnTextCommitted) .MinDesiredWidth(ReadPageWidth) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .Text(LOCTEXT("ReadPageButton", "Read Page")) .OnClicked(this, &SAvaRundownReadPage::OnReadPageClicked) ] ]
```

<a id="sym-841039"></a>

## SAvaRundownReadPage::~SAvaRundownReadPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 83 · function

```
SAvaRundownReadPage::~SAvaRundownReadPage()
```

AST · строки 83–89

```
85 Если (RundownEditorWeak.IsValid())
87   Вызывает RundownEditorWeak.Pin()->GetOnPageEvent().RemoveAll(this)
```

<a id="sym-841040"></a>

## SAvaRundownReadPage::OnPageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 91 · function

```
void SAvaRundownReadPage::OnPageEvent(const TArray<int32> & InSelectedPageIds,UE::AvaRundown::EPageEvent InPageEvent)
```

AST · строки 91–102

```
93 Если (!InSelectedPageIds.IsEmpty())
95   Вызывает ReadPageText->SetText(FText::AsNumber(InSelectedPageIds[0] , &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions))
98 Иначе
100   Вызывает ReadPageText->SetText(FText::GetEmpty())
```

<a id="sym-841041"></a>

## SAvaRundownReadPage::IsKeyRelevant

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 104 · function

```
bool SAvaRundownReadPage::IsKeyRelevant(const FKeyEvent & InKeyEvent) const
```

AST · строки 104–111

```
106 Если (ReadPageText.IsValid())
108   Возвращает ReadPageText->IsKeyRelevant(InKeyEvent)
110 Возвращает false
```

<a id="sym-841042"></a>

## SAvaRundownReadPage::ProcessRundownKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 113 · function

```
bool SAvaRundownReadPage::ProcessRundownKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 113–120

```
115 Если (ReadPageText.IsValid())
117   Возвращает ReadPageText->ProcessRundownKeyDown(InKeyEvent)
119 Возвращает false
```

<a id="sym-841043"></a>

## SAvaRundownReadPage::OnVerifyTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 122 · function

```
bool SAvaRundownReadPage::OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 122–157

```
124 Объявляет — const FString String = InText.ToString();
126 Если (String.IsEmpty())
129   Возвращает true
132 Если (!String.IsNumeric())
134   Записывает в OutErrorMessage значение LOCTEXT("NonNumericError", "Text is not Numeric")
135   Возвращает false
138 Объявляет — UAvaRundown* const Rundown = RundownEditorWeak.IsValid() ? RundownEditorWeak.Pin()->GetRundown() : nullptr;
142 Если (!Rundown)
144   Записывает в OutErrorMessage значение LOCTEXT("NoRundown", "No Rundown found for Item")
145   Возвращает false
148 Объявляет — const int32 Id = FCString::Atoi(*String);
150 Если (!Rundown->GetPage(Id).IsValidPage())
152   Записывает в OutErrorMessage значение LOCTEXT("NoPageFound", "No Page with given Page Id exists")
153   Возвращает false
156 Возвращает true
```

<a id="sym-841044"></a>

## SAvaRundownReadPage::OnTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 159 · function

```
void SAvaRundownReadPage::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 159–187

```
161 Объявляет — TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
162 Вызывает check(RundownEditor.IsValid())
164 Объявляет — TSharedPtr<SAvaRundownInstancedPageList> PageList = RundownEditor->GetActiveListWidget();
166 Если (PageList.IsValid())
168   Если (InText.IsNumeric())
170     Объявляет — const int32 Id = FCString::Atoi(*InText.ToString());
172     Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
173     Объявляет — const bool bAddtoSelection = KeyState.IsControlDown() || KeyState.IsCommandDown() || KeyState.IsAltDown();
175     Если (!bAddtoSelection)
177       Вызывает PageList->DeselectPages()
180     Вызывает PageList->SelectPage(Id)
182   Иначе
182     Если (InText.IsEmpty())
184       Вызывает PageList->DeselectPages()
```

<a id="sym-841045"></a>

## SAvaRundownReadPage::OnReadPageClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.cpp, строка 189 · function

```
FReply SAvaRundownReadPage::OnReadPageClicked()
```

AST · строки 189–193

```
191 Вызывает OnTextCommitted(ReadPageText->GetText(), ETextCommit::Type::OnEnter)
192 Возвращает FReply::Handled()
```

<a id="sym-841046"></a>

## SAvaRundownReadPage::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.h, строка 15 · function

```
SAvaRundownReadPage::SLATE_BEGIN_ARGS(SAvaRundownReadPage)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-841047"></a>

## SAvaRundownReadPage::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.h, строка 16 · prototype

```
SAvaRundownReadPage::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-841048"></a>

## SAvaRundownReadPage::OnPageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.h, строка 22 · prototype

```
void SAvaRundownReadPage::OnPageEvent(const TArray<int32> & InSelectedPageIds,UE::AvaRundown::EPageEvent InPageEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841040)

<a id="sym-841049"></a>

## SAvaRundownReadPage::IsKeyRelevant

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.h, строка 24 · prototype

```
bool SAvaRundownReadPage::IsKeyRelevant(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841041)

<a id="sym-841050"></a>

## SAvaRundownReadPage::ProcessRundownKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.h, строка 26 · prototype

```
bool SAvaRundownReadPage::ProcessRundownKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0842.md#sym-841042)

<a id="sym-841051"></a>

## SAvaRundownReadPage::OnVerifyTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.h, строка 28 · prototype

```
bool SAvaRundownReadPage::OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841043)

<a id="sym-841052"></a>

## SAvaRundownReadPage::OnTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.h, строка 30 · prototype

```
void SAvaRundownReadPage::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0842.md#sym-841044)

<a id="sym-841053"></a>

## SAvaRundownReadPage::OnReadPageClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownReadPage.h, строка 32 · prototype

```
FReply SAvaRundownReadPage::OnReadPageClicked()
```

[Разбор связанной реализации](symbols-0842.md#sym-841045)

<a id="sym-841054"></a>

## SAvaRundownRenumberPages::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 17 · function

```
void SAvaRundownRenumberPages::Construct(const FArguments & InArgs)
```

AST · строки 17–64

```
19 Записывает в OnAccept значение InArgs._OnAccept
21 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("DialogTitle", "Renumber Pages")) .AutoCenter(EAutoCenter::PrimaryWorkArea) .SizingRule(ESizingRule::Autosized) .SupportsMinimize(false) .SupportsMaximize(false))
28 Вызывает SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10.f) [ ConstructBaseNumberWidget() ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.f, 0.f, 10.f, 10.f) [ ConstructIncrementWidget() ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.f, 5.f, 10.f, 10.f) .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(5.f, 0.f)) + SUniformGridPanel::Slot(0, 0) [ SNew(SPrimaryButton) .Text(LOCTEXT("OkButtonText", "OK")) .OnClicked(this, &SAvaRundownRenumberPages::HandleAcceptClick) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelButtonText", "Cancel")) .OnClicked(this, &SAvaRundownRenumberPages::HandleCancelClick) ] ] )
```

<a id="sym-841055"></a>

## SAvaRundownRenumberPages::ConstructBaseNumberWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 66 · function

```
TSharedRef<SWidget> SAvaRundownRenumberPages::ConstructBaseNumberWidget()
```

AST · строки 66–89

```
68 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BaseNumberLabel", "Base Number:")) ] + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(0) .MinSliderValue(0) .MaxSliderValue(MaxSliderValue) .Value(this, &SAvaRundownRenumberPages::GetBaseNumber) .OnValueChanged(this, &SAvaRundownRenumberPages::HandleBaseNumberChanged) ]
```

<a id="sym-841056"></a>

## SAvaRundownRenumberPages::ConstructIncrementWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 91 · function

```
TSharedRef<SWidget> SAvaRundownRenumberPages::ConstructIncrementWidget()
```

AST · строки 91–114

```
93 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("IncrementLabel", "Increment:")) ] + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(10.f, 0.f, 0.f, 0.f) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(1) .MinSliderValue(1) .MaxSliderValue(MaxSliderValue) .Value(this, &SAvaRundownRenumberPages::GetIncrement) .OnValueChanged(this, &SAvaRundownRenumberPages::HandleIncrementChanged) ]
```

<a id="sym-841057"></a>

## SAvaRundownRenumberPages::GetBaseNumber

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 116 · function

```
TOptional<int32> SAvaRundownRenumberPages::GetBaseNumber() const
```

AST · строки 116–119

```
118 Возвращает BaseNumber
```

<a id="sym-841058"></a>

## SAvaRundownRenumberPages::HandleBaseNumberChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 121 · function

```
void SAvaRundownRenumberPages::HandleBaseNumberChanged(const int32 InNewValue)
```

Выполняет присваивание BaseNumber из InNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в BaseNumber значение InNewValue
```

<a id="sym-841059"></a>

## SAvaRundownRenumberPages::GetIncrement

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 126 · function

```
TOptional<int32> SAvaRundownRenumberPages::GetIncrement() const
```

AST · строки 126–129

```
128 Возвращает Increment
```

<a id="sym-841060"></a>

## SAvaRundownRenumberPages::HandleIncrementChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 131 · function

```
void SAvaRundownRenumberPages::HandleIncrementChanged(const int32 InNewValue)
```

Выполняет присваивание Increment из InNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в Increment значение InNewValue
```

<a id="sym-841061"></a>

## SAvaRundownRenumberPages::HandleAcceptClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 136 · function

```
FReply SAvaRundownRenumberPages::HandleAcceptClick()
```

AST · строки 136–143

```
138 Вызывает OnAccept.ExecuteIfBound(BaseNumber, Increment)
140 Вызывает RequestDestroyWindow()
142 Возвращает FReply::Handled()
```

<a id="sym-841062"></a>

## SAvaRundownRenumberPages::HandleCancelClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.cpp, строка 145 · function

```
FReply SAvaRundownRenumberPages::HandleCancelClick()
```

AST · строки 145–150

```
147 Вызывает RequestDestroyWindow()
149 Возвращает FReply::Handled()
```

<a id="sym-841063"></a>

## SAvaRundownRenumberPages::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 13 · function

```
SAvaRundownRenumberPages::DECLARE_DELEGATE_TwoParams(FOnRundownRenumberPagesResult,const int32,const int32)
```

Границы Ctags · строки 13–16

```
16 Пустое тело функции.
```

<a id="sym-841064"></a>

## SAvaRundownRenumberPages::SLATE_EVENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 17 · prototype

```
SAvaRundownRenumberPages::SLATE_EVENT(FOnRundownRenumberPagesResult,OnAccept)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-841065"></a>

## SAvaRundownRenumberPages::ConstructBaseNumberWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 25 · prototype

```
TSharedRef<SWidget> SAvaRundownRenumberPages::ConstructBaseNumberWidget()
```

[Разбор связанной реализации](symbols-0842.md#sym-841055)

<a id="sym-841066"></a>

## SAvaRundownRenumberPages::ConstructIncrementWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 26 · prototype

```
TSharedRef<SWidget> SAvaRundownRenumberPages::ConstructIncrementWidget()
```

[Разбор связанной реализации](symbols-0842.md#sym-841056)

<a id="sym-841067"></a>

## SAvaRundownRenumberPages::GetBaseNumber

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 28 · prototype

```
TOptional<int32> SAvaRundownRenumberPages::GetBaseNumber() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841057)

<a id="sym-841068"></a>

## SAvaRundownRenumberPages::HandleBaseNumberChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 29 · prototype

```
void SAvaRundownRenumberPages::HandleBaseNumberChanged(const int32 InNewValue)
```

[Разбор связанной реализации](symbols-0842.md#sym-841058)

<a id="sym-841069"></a>

## SAvaRundownRenumberPages::GetIncrement

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 31 · prototype

```
TOptional<int32> SAvaRundownRenumberPages::GetIncrement() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841059)

<a id="sym-841070"></a>

## SAvaRundownRenumberPages::HandleIncrementChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 32 · prototype

```
void SAvaRundownRenumberPages::HandleIncrementChanged(const int32 InNewValue)
```

[Разбор связанной реализации](symbols-0842.md#sym-841060)

<a id="sym-841071"></a>

## SAvaRundownRenumberPages::HandleAcceptClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 34 · prototype

```
FReply SAvaRundownRenumberPages::HandleAcceptClick()
```

[Разбор связанной реализации](symbols-0842.md#sym-841061)

<a id="sym-841072"></a>

## SAvaRundownRenumberPages::HandleCancelClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownRenumberPages.h, строка 35 · prototype

```
FReply SAvaRundownRenumberPages::HandleCancelClick()
```

[Разбор связанной реализации](symbols-0842.md#sym-841062)

<a id="sym-841073"></a>

## SAvaRundownSubListStartPage::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownSubListStartPage.cpp, строка 14 · function

```
void SAvaRundownSubListStartPage::Construct(const FArguments & InArgs,TSharedPtr<FAvaRundownEditor> InRundownEditor)
```

AST · строки 14–50

```
16 Записывает в RundownEditorWeak значение InRundownEditor
18 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(10.f, 10.f) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() [ SNew(SButton) .ToolTipText(LOCTEXT("AddSubListTooltip", "Add Page View")) .OnClicked(this, &SAvaRundownSubListStartPage::OnCreateSubListClicked) [ SNew(STextBlock) .Text(LOCTEXT("AddSubList", "Add Page View")) ] ] + SVerticalBox::Slot() .Padding(10.f, 10.f) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Top) .AutoHeight() [ SNew(SButton) .ToolTipText(LOCTEXT("ShowAllSubListTooltip", "Show All Page Views")) .OnClicked(this, &SAvaRundownSubListStartPage::OnShowAllSubListsClicked) [ SNew(STextBlock) .Text(LOCTEXT("ShowAllSubList", "Show All Page Views")) ] ] ]
```

<a id="sym-841074"></a>

## SAvaRundownSubListStartPage::OnCreateSubListClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownSubListStartPage.cpp, строка 52 · function

```
FReply SAvaRundownSubListStartPage::OnCreateSubListClicked()
```

AST · строки 52–66

```
54 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
56   Если (UAvaRundown* Rundown = RundownEditor->GetRundown())
58     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPageView", "Add PageView"));
59     Вызывает Rundown->Modify()
60     Объявляет — const FAvaRundownPageListReference CreatedSubListReference = Rundown->AddSubList();
61     Вызывает Rundown->SetActivePageList(CreatedSubListReference)
62     Возвращает FReply::Handled()
65 Возвращает FReply::Unhandled()
```

<a id="sym-841075"></a>

## SAvaRundownSubListStartPage::OnShowAllSubListsClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownSubListStartPage.cpp, строка 68 · function

```
FReply SAvaRundownSubListStartPage::OnShowAllSubListsClicked()
```

AST · строки 68–76

```
70 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
72   Вызывает RundownEditor->RefreshSubListTabs()
73   Возвращает FReply::Handled()
75 Возвращает FReply::Unhandled()
```

<a id="sym-841076"></a>

## SAvaRundownSubListStartPage::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownSubListStartPage.h, строка 12 · function

```
SAvaRundownSubListStartPage::SLATE_BEGIN_ARGS(SAvaRundownSubListStartPage)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-841077"></a>

## SAvaRundownSubListStartPage::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownSubListStartPage.h, строка 13 · prototype

```
SAvaRundownSubListStartPage::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-841078"></a>

## SAvaRundownSubListStartPage::~SAvaRundownSubListStartPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownSubListStartPage.h, строка 16 · function

```
SAvaRundownSubListStartPage::~SAvaRundownSubListStartPage()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-841079"></a>

## SAvaRundownSubListStartPage::OnCreateSubListClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownSubListStartPage.h, строка 21 · prototype

```
FReply SAvaRundownSubListStartPage::OnCreateSubListClicked()
```

[Разбор связанной реализации](symbols-0842.md#sym-841074)

<a id="sym-841080"></a>

## SAvaRundownSubListStartPage::OnShowAllSubListsClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownSubListStartPage.h, строка 22 · prototype

```
FReply SAvaRundownSubListStartPage::OnShowAllSubListsClicked()
```

[Разбор связанной реализации](symbols-0842.md#sym-841075)

<a id="sym-841081"></a>

## SAvaRundownTemplatePageList::PrivateRegisterAttributes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 24 · function

```
void SAvaRundownTemplatePageList::PrivateRegisterAttributes(struct FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-841082"></a>

## SAvaRundownTemplatePageList::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 29 · function

```
void SAvaRundownTemplatePageList::Construct(const FArguments & InArgs,TSharedPtr<FAvaRundownEditor> InRundownEditor)
```

AST · строки 29–42

```
31 Вызывает SAvaRundownPageList::Construct(SAvaRundownPageList::FArguments(), InRundownEditor, UAvaRundown::TemplatePageList)
33 Записывает в RundownEditorWeak значение InRundownEditor
34 Вызывает check(InRundownEditor.IsValid())
36 Объявляет — UAvaRundown* const Rundown = InRundownEditor->GetRundown();
37 Вызывает check(Rundown)
39 Вызывает Rundown->GetOnPageListChanged().AddSP(this, &SAvaRundownTemplatePageList::OnPageListChanged)
41 Вызывает Refresh()
```

<a id="sym-841083"></a>

## SAvaRundownTemplatePageList::~SAvaRundownTemplatePageList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 44 · function

```
SAvaRundownTemplatePageList::~SAvaRundownTemplatePageList()
```

AST · строки 44–50

```
46 Если (UAvaRundown* const Rundown = GetValidRundown())
48   Вызывает Rundown->GetOnPageListChanged().RemoveAll(this)
```

<a id="sym-841084"></a>

## SAvaRundownTemplatePageList::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 52 · function

```
void SAvaRundownTemplatePageList::Refresh()
```

AST · строки 52–96

```
54 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
56   Объявляет — UAvaRundown* const Rundown = RundownEditor->GetRundown();
57   Если (!Rundown)
59     Завершает вызов без значения
62   Объявляет — const TArray<FAvaRundownPage>& Pages = Rundown->GetTemplatePages().Pages;
63   Объявляет — const int32 VisiblePageCount = VisiblePageIds.IsEmpty() ? Pages.Num() : VisiblePageIds.Num();
65   Если (PageViews.Num() != VisiblePageCount)
67     Вызывает PageViews.Reset(Pages.Num())
69     Перебор — for (const FAvaRundownPage& Page : Pages)
71       Если (IsPageVisible(Page))
73         Вызывает PageViews.Emplace(MakeShared<FAvaRundownTemplatePageViewImpl>(Page.GetPageId(), Rundown, SharedThis(this)))
77   Иначе
80     Объявляет — int32 PageViewIndex = 0;
81     Перебор — for (const FAvaRundownPage& Page : Pages)
83       Если (IsPageVisible(Page))
85         Если (FAvaRundownPageViewImpl* PageView = PageViews[PageViewIndex]->CastTo<FAvaRundownPageViewImpl>())
87           Вызывает PageView->RefreshPageId(Page.GetPageId())
89         Операция — ++PageViewIndex
94   Вызывает PageListView->RequestListRefresh()
```

<a id="sym-841085"></a>

## SAvaRundownTemplatePageList::CreateColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 98 · function

```
void SAvaRundownTemplatePageList::CreateColumns()
```

AST · строки 98–123

```
100 Записывает в HeaderRow значение SNew(SHeaderRow) .Visibility(EVisibility::Visible) .CanSelectGeneratedColumn(true)
104 Вызывает Columns.Empty()
105 Вызывает HeaderRow->ClearColumns()
108 Объявляет — TArray<TSharedPtr<IAvaRundownPageViewColumn>> FoundColumns;
109 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageThumbnailColumn>())
110 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageIdColumn>())
111 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageNameColumn>())
112 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageAssetSelectorColumn>())
113 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageTransitionLayerColumn>())
114 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageTemplateStatusColumn>())
116 Перебор — for (const TSharedPtr<IAvaRundownPageViewColumn>& Column : FoundColumns)
118   Объявляет — const FName ColumnId = Column->GetColumnId();
119   Вызывает Columns.Add(ColumnId, Column)
120   Вызывает HeaderRow->AddColumn(Column->ConstructHeaderRowColumn())
121   Вызывает HeaderRow->SetShowGeneratedColumn(ColumnId, false)
```

<a id="sym-841086"></a>

## SAvaRundownTemplatePageList::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 125 · function

```
TSharedPtr<SWidget> SAvaRundownTemplatePageList::OnContextMenuOpening()
```

AST · строки 125–133

```
127 Если (TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
129   Возвращает GetPageListContextMenu()
132 Возвращает SNullWidget::NullWidget
```

<a id="sym-841087"></a>

## SAvaRundownTemplatePageList::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 135 · function

```
void SAvaRundownTemplatePageList::BindCommands()
```

AST · строки 135–203

```
137 Вызывает SAvaRundownPageList::BindCommands()
141 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
143 Вызывает CommandList->MapAction(RundownCommands.AddTemplate, FExecuteAction::CreateSP(this, &SAvaRundownTemplatePageList::AddTemplate), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanAddTemplate))
147 Вызывает CommandList->MapAction(RundownCommands.CreatePageInstanceFromTemplate, FExecuteAction::CreateSP(this, &SAvaRundownTemplatePageList::CreateInstance), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanCreateInstance))
151 Вызывает CommandList->MapAction(RundownCommands.CreateComboTemplate, FExecuteAction::CreateSP(this, &SAvaRundownTemplatePageList::CreateComboTemplate), FCanExecuteAction::CreateSP(this, &SAvaRundownTemplatePageList::CanCreateComboTemplate))
155 Вызывает CommandList->MapAction(RundownCommands.RemovePage, FExecuteAction::CreateSP(this, &SAvaRundownPageList::RemoveSelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanRemoveSelectedPages))
159 Вызывает CommandList->MapAction(RundownCommands.RenumberPage, FExecuteAction::CreateSP(this, &SAvaRundownPageList::RenumberSelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanRenumberSelectedPages))
163 Вызывает CommandList->MapAction(RundownCommands.ReimportPage, FExecuteAction::CreateSP(this, &SAvaRundownPageList::ReimportSelectedPage), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanReimportSelectedPage))
167 Вызывает CommandList->MapAction(RundownCommands.EditPageSource, FExecuteAction::CreateSP(this, &SAvaRundownPageList::EditSelectedPageSource), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanEditSelectedPageSource))
171 Вызывает CommandList->MapAction(RundownCommands.ResetValuesToDefaults, FExecuteAction::CreateSP(this, &SAvaRundownTemplatePageList::ResetPagesToDefaults), FCanExecuteAction::CreateSP(this, &SAvaRundownTemplatePageList::CanResetPagesToDefaults))
175 Вызывает CommandList->MapAction(RundownCommands.PreviewFrame, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewPlaySelectedPage, true), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewPlaySelectedPage))
179 Вызывает CommandList->MapAction(RundownCommands.PreviewPlay, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewPlaySelectedPage, false), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewPlaySelectedPage))
183 Вызывает CommandList->MapAction(RundownCommands.PreviewStop, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewStopSelectedPage, false), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewStopSelectedPage, false))
187 Вызывает CommandList->MapAction(RundownCommands.PreviewForceStop, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewStopSelectedPage, true), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewStopSelectedPage, true))
191 Вызывает CommandList->MapAction(RundownCommands.PreviewContinue, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewContinueSelectedPage), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewContinueSelectedPage))
195 Вызывает CommandList->MapAction(RundownCommands.PreviewPlayNext, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewPlayNextPage), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewPlayNextPage))
199 Вызывает CommandList->MapAction(RundownCommands.TakeToProgram, FExecuteAction::CreateSP(this, &SAvaRundownPageList::TakeToProgram), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanTakeToProgram))
```

<a id="sym-841088"></a>

## SAvaRundownTemplatePageList::HandleDropAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 205 · function

```
bool SAvaRundownTemplatePageList::HandleDropAssets(const TArray<FSoftObjectPath> & InAvaAssets,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 205–256

```
207 Объявляет — UAvaRundown* Rundown = GetValidRundown();
208 Если (!Rundown)
210   Возвращает false
213 Объявляет — FAvaRundownPageInsertPosition InsertAt = MakeInsertPosition(InDropZone, InItem);
214 Объявляет — TArray<FSoftObjectPath> NewAvaAssets = InAvaAssets;
215 Объявляет — TArray<int32> NewTemplateIds;
219 Если (InsertAt.IsAddAbove())
221   Вызывает Algo::Reverse(NewAvaAssets)
224 Объявляет — bool bHasValidAssets = false;
225 Вызывает Rundown->Modify()
227 Перебор — for (const FSoftObjectPath& AvaAsset : NewAvaAssets)
229   Если (AvaAsset.IsNull())
231     Переходит к следующей итерации — continue;
234   Объявляет — int32 NewTemplateId = Rundown->AddTemplate(FAvaRundownPageIdGeneratorParams::FromInsertPosition(InsertAt));
236   Если (NewTemplateId == FAvaRundownPage::InvalidPageId)
238     Переходит к следующей итерации — continue;
241   Вызывает Rundown->GetPage(NewTemplateId).UpdateAsset(AvaAsset)
242   Вызывает InsertAt.ConditionalUpdateAdjacentId(NewTemplateId)
243   Вызывает NewTemplateIds.Add(NewTemplateId)
245   Записывает в bHasValidAssets значение true
248 Если (bHasValidAssets)
250   Вызывает Refresh()
251   Вызывает DeselectPages()
252   Вызывает SelectPages(NewTemplateIds)
255 Возвращает bHasValidAssets
```

<a id="sym-841089"></a>

## SAvaRundownTemplatePageList::HandleDropRundowns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 258 · function

```
bool SAvaRundownTemplatePageList::HandleDropRundowns(const TArray<FSoftObjectPath> & InRundownPaths,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 258–263

```
262 Возвращает false
```

<a id="sym-841090"></a>

## SAvaRundownTemplatePageList::HandleDropPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 265 · function

```
bool SAvaRundownTemplatePageList::HandleDropPageIds(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 265–362

```
268 Если (InPageListReference.Type != EAvaRundownPageListType::Template)
270   Возвращает false
274 Если (InPageIds.IsEmpty())
276   Возвращает true
279 Объявляет — UAvaRundown* Rundown = GetValidRundown();
280 Если (!Rundown || !Rundown->CanChangePageOrder())
282   Возвращает false
285 Объявляет — const FAvaRundownPageCollection& TemplatePageCollection = Rundown->GetTemplatePages();
286 Объявляет — int32 DroppedOnPageIndex = INDEX_NONE;
288 Если (InItem.IsValid() && TemplatePageCollection.PageIndices.Contains(InItem->GetPageId()))
290   Записывает в DroppedOnPageIndex значение TemplatePageCollection.PageIndices[InItem->GetPageId()]
293   Если (InPageIds.Num() == 1 && DroppedOnPageIndex == InPageIds[0])
295     Возвращает true
299 Объявляет — TArray<int32> MovedPageIdIndices;
300 Объявляет — TArray<int32> NewPageOrder;
301 Объявляет — TArray<int32> NewSelectedIds;
303 Вызывает MovedPageIdIndices.Reserve(InPageIds.Num())
304 Вызывает NewPageOrder.Reserve(PageViews.Num())
305 Вызывает NewSelectedIds.Reserve(InPageIds.Num())
308 Перебор — for (int32 PageId : InPageIds)
310   Если (const int32* PageIndexPtr = TemplatePageCollection.PageIndices.Find(PageId))
312     Вызывает MovedPageIdIndices.Add(*PageIndexPtr)
313     Вызывает NewSelectedIds.Add(PageId)
318 Если (MovedPageIdIndices.IsEmpty())
320   Возвращает true
323 Цикл — for (int32 PageViewIndex = 0; PageViewIndex < PageViews.Num(); ++PageViewIndex)
325   Объявляет — const bool bHasMovedThisPage = MovedPageIdIndices.Contains(PageViewIndex);
327   Если (PageViewIndex == DroppedOnPageIndex)
329     Объявляет — const bool bAddBefore = InDropZone == EItemDropZone::AboveItem;
331     Если (bAddBefore)
333       Вызывает NewPageOrder.Append(MovedPageIdIndices)
337     Если (!bHasMovedThisPage)
339       Вызывает NewPageOrder.Add(PageViewIndex)
342     Если (!bAddBefore)
344       Вызывает NewPageOrder.Append(MovedPageIdIndices)
347     Переходит к следующей итерации — continue;
350   Если (bHasMovedThisPage)
352     Переходит к следующей итерации — continue;
355   Вызывает NewPageOrder.Add(PageViewIndex)
358 Вызывает Rundown->ChangePageOrder(PageListReference, NewPageOrder)
359 Вызывает SelectPages(NewSelectedIds, true)
361 Возвращает true
```

<a id="sym-841091"></a>

## SAvaRundownTemplatePageList::HandleDropExternalFiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 364 · function

```
bool SAvaRundownTemplatePageList::HandleDropExternalFiles(const TArray<FString> & InFiles,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 364–369

```
368 Возвращает false
```

<a id="sym-841092"></a>

## SAvaRundownTemplatePageList::AddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 371 · function

```
void SAvaRundownTemplatePageList::AddTemplate()
```

AST · строки 371–390

```
373 Если (UAvaRundown* Rundown = GetValidRundown())
375   Объявляет — int32 LastIndex = FAvaRundownPage::InvalidPageId;
377   Перебор — for (const int32 SelectedIndex : SelectedPageIds)
379     Записывает в LastIndex значение FMath::Max(LastIndex, SelectedIndex)
382   Объявляет — const int32 NewTemplateId = Rundown->AddTemplate(FAvaRundownPageIdGeneratorParams(LastIndex));
384   Если (NewTemplateId != FAvaRundownPage::InvalidPageId)
386     Вызывает DeselectPages()
387     Вызывает SelectPage(NewTemplateId)
```

<a id="sym-841093"></a>

## SAvaRundownTemplatePageList::CreateInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 392 · function

```
void SAvaRundownTemplatePageList::CreateInstance()
```

AST · строки 392–409

```
394 Если (SelectedPageIds.IsEmpty())
396   Завершает вызов без значения
399 Если (UAvaRundown* Rundown = GetValidRundown())
401   Объявляет — const TArray<int32> NewPageIds = Rundown->AddPagesFromTemplates(SelectedPageIds);
403   Если (!NewPageIds.IsEmpty())
405     Вызывает DeselectPages()
406     Вызывает SelectPages(NewPageIds)
```

<a id="sym-841094"></a>

## FAvaRundownTemplatePageListErrorContext::FAvaRundownTemplatePageListErrorContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 416 · function

```
FAvaRundownTemplatePageListErrorContext::FAvaRundownTemplatePageListErrorContext(const TCHAR * InContextName)
```

AST · строки 416–420

```
417 Инициализирует — : FOutputDevice() , ContextName(InContextName)
419 Пустое тело функции.
```

<a id="sym-841095"></a>

## FAvaRundownTemplatePageListErrorContext::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 422 · function

```
void FAvaRundownTemplatePageListErrorContext::Serialize(const TCHAR * InText,ELogVerbosity::Type InVerbosity,const class FName & InCategory)
```

Передаёт управление UE_LOGF с аргументами LogAvaRundown, Error, "%ls: %ls", ContextName, InText. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает UE_LOGF(LogAvaRundown, Error, "%ls: %ls", ContextName, InText)
```

<a id="sym-841096"></a>

## SAvaRundownTemplatePageList::CreateComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 429 · function

```
void SAvaRundownTemplatePageList::CreateComboTemplate()
```

AST · строки 429–449

```
431 Объявляет — UAvaRundown* Rundown = GetValidRundown();
433 Если (SelectedPageIds.IsEmpty() || !Rundown)
435   Завершает вызов без значения
438 Объявляет — FAvaRundownTemplatePageListErrorContext ErrorContext(TEXT("CreateComboTemplate"));
439 Объявляет — const TArray<int32> TemplateIds = Rundown->ValidateTemplateIdsForComboTemplate(SelectedPageIds, ErrorContext);
441 Если (TemplateIds.Num() > 1)
443   Вызывает Rundown->AddComboTemplate(TemplateIds)
445 Иначе
447   Вызывает ErrorContext.Log(TEXT("Need at least 2 suitable templates to create a combo template."))
```

<a id="sym-841097"></a>

## SAvaRundownTemplatePageList::CanCreateComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 451 · function

```
bool SAvaRundownTemplatePageList::CanCreateComboTemplate()
```

AST · строки 451–477

```
453 Объявляет — UAvaRundown* Rundown = GetValidRundown();
455 Если (SelectedPageIds.Num() < 2 || !Rundown)
457   Возвращает false
460 Объявляет — TSet<FAvaTagId> LayerIds;
462 Перебор — for (const int32 SelectedPageId : SelectedPageIds)
464   Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(SelectedPageId);
465   Если (Page.IsValidPage() && Page.IsTemplate() && !Page.IsComboTemplate() && Page.HasTransitionLogic(Rundown) && Page.GetTransitionLayer(Rundown).IsValid() && !LayerIds.Contains(Page.GetTransitionLayer(Rundown).TagId))
472     Вызывает LayerIds.Add(Page.GetTransitionLayer(Rundown).TagId)
476 Возвращает LayerIds.Num() > 1
```

<a id="sym-841098"></a>

## SAvaRundownTemplatePageList::AddPastedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 479 · function

```
TArray<int32> SAvaRundownTemplatePageList::AddPastedPages(const TArray<FAvaRundownPage> & InPages)
```

AST · строки 479–488

```
481 Если (UAvaRundown* Rundown = GetValidRundown())
483   Объявляет — using namespace UE::AvaRundownEditor::Utils;
484   Объявляет — FImportTemplateMap ImportedTemplateIds;
485   Возвращает ImportTemplatePages(Rundown, InPages, ImportedTemplateIds)
487 Возвращает {}
```

<a id="sym-841099"></a>

## SAvaRundownTemplatePageList::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 490 · function

```
void SAvaRundownTemplatePageList::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

AST · строки 490–499

```
492 Если (PageListReference != InParams.PageListReference)
494   Завершает вызов без значения
497 Вызывает RefreshPagesVisibility()
498 Вызывает Refresh()
```

<a id="sym-841100"></a>

## SAvaRundownTemplatePageList::ResetPagesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 501 · function

```
void SAvaRundownTemplatePageList::ResetPagesToDefaults()
```

AST · строки 501–524

```
503 Объявляет — UAvaRundown* Rundown = GetValidRundown();
505 Если (SelectedPageIds.IsEmpty() || !Rundown)
507   Завершает вызов без значения
510 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetPagesTransaction", "Reset Pages"));
511 Вызывает Rundown->Modify()
513 Перебор — for (const int32 SelectedPageId : SelectedPageIds)
515   Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(SelectedPageId);
517   Если (!Page.IsValidPage() || !Page.IsEnabled() || !Page.IsTemplate())
519     Переходит к следующей итерации — continue;
522   Вызывает Rundown->ResetRemoteControlValues(SelectedPageId, /*bInUseTemplateValues=*/false, /*bInIsDefault=*/false)
```

<a id="sym-841101"></a>

## SAvaRundownTemplatePageList::CanResetPagesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.cpp, строка 526 · function

```
bool SAvaRundownTemplatePageList::CanResetPagesToDefaults() const
```

AST · строки 526–558

```
528 Объявляет — const UAvaRundown* const Rundown = GetValidRundown();
530 Если (SelectedPageIds.IsEmpty() || !Rundown)
532   Возвращает false
535 Объявляет — bool bContainsDifferentValues = false;
537 Перебор — for (const int32 SelectedPageId : SelectedPageIds)
539   Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(SelectedPageId);
541   Если (!Page.IsValidPage() || !Page.IsEnabled() || !Page.IsTemplate())
543     Возвращает false
546   Объявляет — FAvaPlayableRemoteControlValues DefaultValues;
547   Если (Page.GetDefaultRemoteControlValues(Rundown, /*bInUseTemplateValues=*/false, DefaultValues))
549     Объявляет — const FAvaPlayableRemoteControlValues& PageValues = Page.GetRemoteControlValues();
550     Если (!(PageValues.HasSameEntityValues(DefaultValues) && PageValues.HasSameControllerValues(DefaultValues)))
552       Записывает в bContainsDifferentValues значение true
557 Возвращает bContainsDifferentValues
```

<a id="sym-841102"></a>

## SAvaRundownTemplatePageList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 23 · function

```
SAvaRundownTemplatePageList::SLATE_BEGIN_ARGS(SAvaRundownTemplatePageList)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-841103"></a>

## SAvaRundownTemplatePageList::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 24 · prototype

```
SAvaRundownTemplatePageList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-841104"></a>

## SAvaRundownTemplatePageList::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 31 · prototype

```
void SAvaRundownTemplatePageList::Refresh()
```

[Разбор связанной реализации](symbols-0842.md#sym-841084)

Комментарий исходника

```
~ Begin SAvaRundownPageList
```

<a id="sym-841105"></a>

## SAvaRundownTemplatePageList::CreateColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 32 · prototype

```
void SAvaRundownTemplatePageList::CreateColumns()
```

[Разбор связанной реализации](symbols-0842.md#sym-841085)

<a id="sym-841106"></a>

## SAvaRundownTemplatePageList::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 33 · prototype

```
TSharedPtr<SWidget> SAvaRundownTemplatePageList::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0842.md#sym-841086)

<a id="sym-841107"></a>

## SAvaRundownTemplatePageList::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 34 · prototype

```
void SAvaRundownTemplatePageList::BindCommands()
```

[Разбор связанной реализации](symbols-0842.md#sym-841087)

<a id="sym-841108"></a>

## SAvaRundownTemplatePageList::HandleDropAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 35 · prototype

```
bool SAvaRundownTemplatePageList::HandleDropAssets(const TArray<FSoftObjectPath> & InAvaAssets,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0842.md#sym-841088)

<a id="sym-841109"></a>

## SAvaRundownTemplatePageList::HandleDropRundowns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 36 · prototype

```
bool SAvaRundownTemplatePageList::HandleDropRundowns(const TArray<FSoftObjectPath> & InRundownPaths,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0842.md#sym-841089)

<a id="sym-841110"></a>

## SAvaRundownTemplatePageList::HandleDropPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 37 · prototype

```
bool SAvaRundownTemplatePageList::HandleDropPageIds(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0842.md#sym-841090)

<a id="sym-841111"></a>

## SAvaRundownTemplatePageList::HandleDropExternalFiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 38 · prototype

```
bool SAvaRundownTemplatePageList::HandleDropExternalFiles(const TArray<FString> & InFiles,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0842.md#sym-841091)

<a id="sym-841112"></a>

## SAvaRundownTemplatePageList::AddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 41 · prototype

```
void SAvaRundownTemplatePageList::AddTemplate()
```

[Разбор связанной реализации](symbols-0842.md#sym-841092)

<a id="sym-841113"></a>

## SAvaRundownTemplatePageList::CreateInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 43 · prototype

```
void SAvaRundownTemplatePageList::CreateInstance()
```

[Разбор связанной реализации](symbols-0842.md#sym-841093)

<a id="sym-841114"></a>

## SAvaRundownTemplatePageList::CreateComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 44 · prototype

```
void SAvaRundownTemplatePageList::CreateComboTemplate()
```

[Разбор связанной реализации](symbols-0842.md#sym-841096)

<a id="sym-841115"></a>

## SAvaRundownTemplatePageList::CanCreateComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 45 · prototype

```
bool SAvaRundownTemplatePageList::CanCreateComboTemplate()
```

[Разбор связанной реализации](symbols-0842.md#sym-841097)

<a id="sym-841116"></a>

## SAvaRundownTemplatePageList::AddPastedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 48 · prototype

```
TArray<int32> SAvaRundownTemplatePageList::AddPastedPages(const TArray<FAvaRundownPage> & InPages)
```

[Разбор связанной реализации](symbols-0842.md#sym-841098)

<a id="sym-841117"></a>

## SAvaRundownTemplatePageList::ResetPagesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 50 · prototype

```
void SAvaRundownTemplatePageList::ResetPagesToDefaults()
```

[Разбор связанной реализации](symbols-0842.md#sym-841100)

<a id="sym-841118"></a>

## SAvaRundownTemplatePageList::CanResetPagesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 51 · prototype

```
bool SAvaRundownTemplatePageList::CanResetPagesToDefaults() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841101)

<a id="sym-841119"></a>

## SAvaRundownTemplatePageList::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownTemplatePageList.h, строка 54 · prototype

```
void SAvaRundownTemplatePageList::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

[Разбор связанной реализации](symbols-0842.md#sym-841099)

<a id="sym-841120"></a>

## SAvaRundownPagePreview::FPreviewBrush::FPreviewBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 40 · function

```
SAvaRundownPagePreview::FPreviewBrush::FPreviewBrush(const FVector2D & InRenderTargetSize)
```

AST · строки 40–45

```
41 Инициализирует — : Brush(NAME_None, InRenderTargetSize, FLinearColor::Black) , RenderTargetSize(InRenderTargetSize)
43 Пустое тело функции.
```

<a id="sym-841121"></a>

## SAvaRundownPagePreview::FPreviewBrush::Update

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 47 · function

```
void SAvaRundownPagePreview::FPreviewBrush::Update(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 47–69

```
49 Если (InRenderTarget)
51   Записывает в RenderTargetSize значение FVector2D(InRenderTarget->SizeX, InRenderTarget->SizeY)
54   Если (Brush.GetResourceObject() != InRenderTarget)
56     Записывает в Brush значение FSlateImageBrush(InRenderTarget, RenderTargetSize)
59   Иначе
59     Если (Brush.GetImageSize() != RenderTargetSize)
61       Вызывает Brush.SetImageSize(RenderTargetSize)
64 Иначе
64   Если (Brush.GetResourceObject() != nullptr || Brush.GetImageSize() != RenderTargetSize)
67     Записывает в Brush значение FSlateImageBrush(NAME_None, RenderTargetSize, FLinearColor::Black)
```

<a id="sym-841122"></a>

## SAvaRundownPagePreview::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 72 · function

```
void SAvaRundownPagePreview::Construct(const FArguments & InArgs,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 72–113

```
74 Записывает в RundownEditorWeak значение InRundownEditor
76 Объявляет — const FIntPoint DefaultRenderTargetSize = UAvaMediaSettings::Get().PreviewDefaultResolution;
77 Записывает в PreviewBrush значение MakeUnique<FPreviewBrush>(FVector2d(DefaultRenderTargetSize.X, DefaultRenderTargetSize.Y))
79 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreatePagePreviewToolBar(InRundownEditor->GetToolkitCommands()) ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::Both) [ SNew( SOverlay ) +SOverlay::Slot() [ SNew( SImage ) .Image( FAvaMediaEditorStyle::Get().GetBrush( "AvaMediaEditor.Checkerboard" ) ) .Visibility(this, &SAvaRundownPagePreview::GetCheckerboardVisibility) ] +SOverlay::Slot() [ SNew(SAvaBroadcastCaptureImage) .ImageArgs(SImage::FArguments() .Image(this, &SAvaRundownPagePreview::GetPreviewBrush)) .ShouldInvertAlpha(true) .EnableGammaCorrection(false) .EnableBlending(this, &SAvaRundownPagePreview::IsBlendingEnabled) ] ] ] ]
```

<a id="sym-841123"></a>

## SAvaRundownPagePreview::SAvaRundownPagePreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 115 · prototype

```
SAvaRundownPagePreview::SAvaRundownPagePreview()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-841124"></a>

## SAvaRundownPagePreview::~SAvaRundownPagePreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 116 · prototype

```
SAvaRundownPagePreview::~SAvaRundownPagePreview()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-841125"></a>

## SAvaRundownPagePreview::CreatePagePreviewToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 118 · function

```
TSharedRef<SWidget> SAvaRundownPagePreview::CreatePagePreviewToolBar(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 118–181

```
120 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(InCommandList, FMultiBoxCustomization::None);
121 Вызывает ToolBarBuilder.SetStyle(&FAvaMediaEditorStyle::Get(), "AvaMediaEditor.ToolBar")
123 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
125 Вызывает ToolBarBuilder.BeginSection(TEXT("ShowControl"))
127 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.PreviewFrame)
129 Вызывает ToolBarBuilder.BeginStyleOverride("AvaMediaEditor.ToolBarGreenButtonOverride")
131 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.PreviewPlay)
133 Вызывает ToolBarBuilder.EndStyleOverride()
135 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.PreviewContinue)
136 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.PreviewStop)
137 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.PreviewPlayNext)
139 Вызывает ToolBarBuilder.BeginStyleOverride("AvaMediaEditor.ToolBarRedButtonOverride")
141 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.TakeToProgram)
143 Вызывает ToolBarBuilder.EndStyleOverride()
145 Если (TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
147   Вызывает ToolBarBuilder.AddWidget(RundownEditor->MakeReadPageWidget())
150 Вызывает ToolBarBuilder.EndSection()
152 Вызывает ToolBarBuilder.BeginSection("Settings")
154 Вызывает ToolBarBuilder.AddWidget(SNew(SSpacer), NAME_None, false, HAlign_Right)
156 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SAvaRundownPagePreview::HandleCheckerboardActionExecute), FCanExecuteAction::CreateLambda([] { return true;})) , NAME_None , LOCTEXT("AlphaPreview", "Alpha Preview") , LOCTEXT("AlphaPreview_ToolTip", "Toggle alpha preview (checker board).") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Checkerboard") )
166 Вызывает ToolBarBuilder.BeginStyleOverride("AvaMediaEditor.CalloutToolbar")
168 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SAvaRundownPagePreview::OnGenerateSettingsMenu), LOCTEXT("SettingsMenu", "Preview Settings"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings") )
176 Вызывает ToolBarBuilder.EndStyleOverride()
178 Вызывает ToolBarBuilder.EndSection()
180 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-841126"></a>

## SAvaRundownPagePreview::CreatePagePreviewToolBar::__anon9f20009d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 159 · function

```
SAvaRundownPagePreview::CreatePagePreviewToolBar::__anon9f20009d0102
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает true
```

<a id="sym-841127"></a>

## SAvaRundownPagePreview::OnGenerateSettingsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 183 · function

```
TSharedRef<SWidget> SAvaRundownPagePreview::OnGenerateSettingsMenu()
```

AST · строки 183–216

```
185 Объявляет — TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
186 Объявляет — TSharedPtr<FUICommandList> ToolkitCommands = RundownEditor.IsValid() ? RundownEditor->GetToolkitCommands() : TSharedPtr<FUICommandList>();
188 Объявляет — FMenuBuilder MenuBuilder(true, ToolkitCommands);
189 Вызывает MenuBuilder.BeginSection("ResolutionSection", LOCTEXT("ResolutionSectionHeader", "Resolution Options"))
192 Вызывает AddResolutionMenuEntry(MenuBuilder, LOCTEXT("Res_3840x2160", "3840 x 2160"), FIntPoint(3840,2160))
193 Вызывает AddResolutionMenuEntry(MenuBuilder, LOCTEXT("Res_1920x1080", "1920 x 1080"), FIntPoint(1920,1080))
194 Вызывает AddResolutionMenuEntry(MenuBuilder, LOCTEXT("Res_960x540", "960 x 540"), FIntPoint(960,540))
195 Вызывает AddResolutionMenuEntry(MenuBuilder, LOCTEXT("Res_480x270", "480 x 270"), FIntPoint(480,270))
197 Вызывает MenuBuilder.EndSection()
199 Вызывает MenuBuilder.AddMenuSeparator()
201 Вызывает MenuBuilder.AddWidget(SNew(SAvaRundownPreviewChannelSelector), LOCTEXT("PreviewChannelSelectorLabel", "Channel"))
203 Вызывает MenuBuilder.AddMenuSeparator()
205 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Settings", "Settings"), LOCTEXT("Settings_Tooltip", "Opens the Motion Design Media Settings."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAvaRundownPagePreview::HandleSettingsActionExecute) ), NAME_None, EUserInterfaceActionType::Button)
215 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-841128"></a>

## SAvaRundownPagePreview::GetPreviewRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 218 · function

```
UTextureRenderTarget2D * SAvaRundownPagePreview::GetPreviewRenderTarget() const
```

AST · строки 218–226

```
220 Объявляет — const TSharedPtr<FAvaRundownEditor> Editor = RundownEditorWeak.Pin();
221 Если (Editor.IsValid() && Editor->IsRundownValid())
223   Возвращает Editor->GetRundown()->GetPreviewRenderTarget()
225 Возвращает nullptr
```

<a id="sym-841129"></a>

## SAvaRundownPagePreview::GetPreviewBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 228 · function

```
const FSlateBrush * SAvaRundownPagePreview::GetPreviewBrush() const
```

AST · строки 228–233

```
231 Вызывает PreviewBrush->Update(GetPreviewRenderTarget())
232 Возвращает &PreviewBrush->Brush
```

<a id="sym-841130"></a>

## SAvaRundownPagePreview::IsBlendingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 235 · function

```
bool SAvaRundownPagePreview::IsBlendingEnabled() const
```

AST · строки 235–239

```
237 Объявляет — const UAvaRundownEditorSettings* Settings = UAvaRundownEditorSettings::Get();
238 Возвращает Settings ? Settings->bPreviewCheckerBoard : false
```

<a id="sym-841131"></a>

## SAvaRundownPagePreview::GetCheckerboardVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 241 · function

```
EVisibility SAvaRundownPagePreview::GetCheckerboardVisibility() const
```

AST · строки 241–248

```
243 Если (const UAvaRundownEditorSettings* Settings = UAvaRundownEditorSettings::Get())
245   Возвращает Settings->bPreviewCheckerBoard ? EVisibility::Visible : EVisibility::Hidden
247 Возвращает EVisibility::Hidden
```

<a id="sym-841132"></a>

## SAvaRundownPagePreview::SetPreviewResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 250 · function

```
void SAvaRundownPagePreview::SetPreviewResolution(FIntPoint InResolution) const
```

AST · строки 250–271

```
253 Объявляет — UAvaMediaSettings& AvaMediaSettings = UAvaMediaSettings::GetMutable();
254 Записывает в AvaMediaSettings.PreviewDefaultResolution значение InResolution
255 Вызывает AvaMediaSettings.SaveConfig()
258 Объявляет — UTextureRenderTarget2D* RenderTarget = GetPreviewRenderTarget();
259 Если (RenderTarget)
261   Вызывает RenderTarget->ResizeTarget(InResolution.X, InResolution.Y)
263 Иначе
266   Записывает в PreviewBrush->RenderTargetSize значение FVector2D(InResolution.X, InResolution.Y)
270 Вызывает PreviewBrush->Update(RenderTarget)
```

<a id="sym-841133"></a>

## SAvaRundownPagePreview::IsPreviewResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 273 · function

```
bool SAvaRundownPagePreview::IsPreviewResolution(FIntPoint InResolution) const
```

AST · строки 273–276

```
275 Возвращает UAvaMediaSettings::Get().PreviewDefaultResolution == InResolution
```

<a id="sym-841134"></a>

## SAvaRundownPagePreview::AddResolutionMenuEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 278 · function

```
void SAvaRundownPagePreview::AddResolutionMenuEntry(FMenuBuilder & InOutMenuBuilder,const FText & Label,const FIntPoint & InResolution)
```

AST · строки 278–290

```
280 Вызывает InOutMenuBuilder.AddMenuEntry( Label, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SAvaRundownPagePreview::SetPreviewResolution, InResolution), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateSP(this, &SAvaRundownPagePreview::IsPreviewResolution, InResolution) ), NAME_None, EUserInterfaceActionType::RadioButton)
```

<a id="sym-841135"></a>

## SAvaRundownPagePreview::AddResolutionMenuEntry::__anon9f20009d0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 286 · function

```
SAvaRundownPagePreview::AddResolutionMenuEntry::__anon9f20009d0202()
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — []
286 Возвращает true
```

<a id="sym-841136"></a>

## SAvaRundownPagePreview::HandleCheckerboardActionExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 292 · function

```
void SAvaRundownPagePreview::HandleCheckerboardActionExecute() const
```

AST · строки 292–322

```
294 Объявляет — UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::GetMutable();
295 Если (!RundownEditorSettings)
297   Вызывает UE_LOGF(LogAvaRundown, Error, "Failed to retrieve Rundown Editor Settings.")
298   Завершает вызов без значения
301 Объявляет — bool& bShowCheckerBoard = RundownEditorSettings->bPreviewCheckerBoard;
302 Записывает в bShowCheckerBoard значение !bShowCheckerBoard
303 Вызывает RundownEditorSettings->SaveConfig()
304 Если (bShowCheckerBoard)
306   Объявляет — const IConsoleVariable* PropagateAlphaCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.PropagateAlpha"));
307   Если (PropagateAlphaCVar && PropagateAlphaCVar->GetBool() != true)
309     Объявляет — const FText NotificationText = LOCTEXT("AlphaSupport", "An output requested alpha but the required project setting is not enabled!\n" "Warning: update can add renderer performance costs.\n" "Go to Project Settings > Rendering > Default Settings > 'Alpha Output' to enable it in DefaultEngine.ini.");
314     Объявляет — FNotificationInfo Info(NotificationText);
315     Записывает в Info.ExpireDuration значение 5.0f
316     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
319     Вызывает UE_LOGF(LogAvaRundown, Warning, "%ls", *NotificationText.ToString())
```

<a id="sym-841137"></a>

## SAvaRundownPagePreview::HandleSettingsActionExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.cpp, строка 324 · function

```
void SAvaRundownPagePreview::HandleSettingsActionExecute() const
```

AST · строки 324–328

```
327 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Motion Design", "Playback & Broadcast")
```

<a id="sym-841138"></a>

## SAvaRundownPagePreview::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 22 · function

```
SAvaRundownPagePreview::SLATE_BEGIN_ARGS(SAvaRundownPagePreview)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-841139"></a>

## SAvaRundownPagePreview::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 23 · prototype

```
SAvaRundownPagePreview::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-841140"></a>

## SAvaRundownPagePreview::SAvaRundownPagePreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 27 · prototype

```
SAvaRundownPagePreview::SAvaRundownPagePreview()
```

[Разбор связанной реализации](symbols-0842.md#sym-841123)

<a id="sym-841141"></a>

## SAvaRundownPagePreview::CreatePagePreviewToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 30 · prototype

```
TSharedRef<SWidget> SAvaRundownPagePreview::CreatePagePreviewToolBar(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0842.md#sym-841125)

<a id="sym-841142"></a>

## SAvaRundownPagePreview::OnGenerateSettingsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 31 · prototype

```
TSharedRef<SWidget> SAvaRundownPagePreview::OnGenerateSettingsMenu()
```

[Разбор связанной реализации](symbols-0842.md#sym-841127)

<a id="sym-841143"></a>

## SAvaRundownPagePreview::GetPreviewBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 34 · prototype

```
const FSlateBrush * SAvaRundownPagePreview::GetPreviewBrush() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841129)

<a id="sym-841144"></a>

## SAvaRundownPagePreview::IsBlendingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 35 · prototype

```
bool SAvaRundownPagePreview::IsBlendingEnabled() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841130)

<a id="sym-841145"></a>

## SAvaRundownPagePreview::GetCheckerboardVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 36 · prototype

```
EVisibility SAvaRundownPagePreview::GetCheckerboardVisibility() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841131)

<a id="sym-841146"></a>

## SAvaRundownPagePreview::SetPreviewResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 37 · prototype

```
void SAvaRundownPagePreview::SetPreviewResolution(FIntPoint InResolution) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841132)

<a id="sym-841147"></a>

## SAvaRundownPagePreview::IsPreviewResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 38 · prototype

```
bool SAvaRundownPagePreview::IsPreviewResolution(FIntPoint InResolution) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841133)

<a id="sym-841148"></a>

## SAvaRundownPagePreview::GetPreviewRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 40 · prototype

```
UTextureRenderTarget2D * SAvaRundownPagePreview::GetPreviewRenderTarget() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841128)

<a id="sym-841149"></a>

## SAvaRundownPagePreview::AddResolutionMenuEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 42 · prototype

```
void SAvaRundownPagePreview::AddResolutionMenuEntry(FMenuBuilder & InOutMenuBuilder,const FText & Label,const FIntPoint & InResolution)
```

[Разбор связанной реализации](symbols-0842.md#sym-841134)

<a id="sym-841150"></a>

## SAvaRundownPagePreview::HandleCheckerboardActionExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 44 · prototype

```
void SAvaRundownPagePreview::HandleCheckerboardActionExecute() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841136)

<a id="sym-841151"></a>

## SAvaRundownPagePreview::HandleSettingsActionExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPagePreview.h, строка 45 · prototype

```
void SAvaRundownPagePreview::HandleSettingsActionExecute() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841137)

<a id="sym-841152"></a>

## SAvaRundownPreviewChannelSelector::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.cpp, строка 8 · function

```
void SAvaRundownPreviewChannelSelector::Construct(const FArguments & InArgs)
```

AST · строки 8–25

```
10 Вызывает UpdateChannelNames()
12 Операция — ChildSlot [ SAssignNew(ChannelCombo, SComboBox<FName>) .InitiallySelectedItem(GetPreviewChannelNameFromSettings()) .OptionsSource(&ChannelNames) .OnGenerateWidget(this, &SAvaRundownPreviewChannelSelector::GenerateChannelWidget) .OnSelectionChanged(this, &SAvaRundownPreviewChannelSelector::OnChannelSelectionChanged) .OnComboBoxOpening(this, &SAvaRundownPreviewChannelSelector::OnComboBoxOpening) [ SNew(STextBlock) .Text(this, &SAvaRundownPreviewChannelSelector::GetCurrentChannelName) ] ]
```

<a id="sym-841153"></a>

## SAvaRundownPreviewChannelSelector::GenerateChannelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.cpp, строка 27 · function

```
TSharedRef<SWidget> SAvaRundownPreviewChannelSelector::GenerateChannelWidget(FName InChannelName)
```

AST · строки 27–31

```
29 Возвращает SNew(STextBlock) .Text(FText::FromName(InChannelName))
```

<a id="sym-841154"></a>

## SAvaRundownPreviewChannelSelector::OnChannelSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.cpp, строка 33 · function

```
void SAvaRundownPreviewChannelSelector::OnChannelSelectionChanged(SComboBox<FName>::NullableOptionType InProposedSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 33–38

```
35 Объявляет — UAvaMediaSettings& AvaMediaSettings = UAvaMediaSettings::GetMutable();
36 Записывает в AvaMediaSettings.PreviewChannelName значение !InProposedSelection.IsNone() ? InProposedSelection.ToString() : FString()
37 Вызывает AvaMediaSettings.SaveConfig()
```

<a id="sym-841155"></a>

## SAvaRundownPreviewChannelSelector::GetCurrentChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.cpp, строка 40 · function

```
FText SAvaRundownPreviewChannelSelector::GetCurrentChannelName() const
```

AST · строки 40–43

```
42 Возвращает FText::FromName(GetPreviewChannelNameFromSettings())
```

<a id="sym-841156"></a>

## SAvaRundownPreviewChannelSelector::GetPreviewChannelNameFromSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.cpp, строка 45 · function

```
FName SAvaRundownPreviewChannelSelector::GetPreviewChannelNameFromSettings()
```

AST · строки 45–49

```
47 Объявляет — const UAvaMediaSettings& Settings = UAvaMediaSettings::Get();
48 Возвращает !Settings.PreviewChannelName.IsEmpty() ? FName(Settings.PreviewChannelName) : NAME_None
```

<a id="sym-841157"></a>

## SAvaRundownPreviewChannelSelector::OnComboBoxOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.cpp, строка 51 · function

```
void SAvaRundownPreviewChannelSelector::OnComboBoxOpening()
```

AST · строки 51–57

```
53 Вызывает UpdateChannelNames()
55 Вызывает check(ChannelCombo.IsValid())
56 Вызывает ChannelCombo->SetSelectedItem(GetPreviewChannelNameFromSettings())
```

<a id="sym-841158"></a>

## SAvaRundownPreviewChannelSelector::UpdateChannelNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.cpp, строка 59 · function

```
void SAvaRundownPreviewChannelSelector::UpdateChannelNames()
```

AST · строки 59–73

```
61 Объявляет — const UAvaBroadcast& AvaBroadcast = UAvaBroadcast::Get();
62 Вызывает ChannelNames.Reset(AvaBroadcast.GetChannelNameCount() + 1)
63 Вызывает ChannelNames.Add(NAME_None)
65 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < AvaBroadcast.GetChannelNameCount(); ++ChannelIndex)
67   Объявляет — const FName ChannelName = AvaBroadcast.GetChannelName(ChannelIndex);
68   Если (AvaBroadcast.GetChannelType(ChannelName) == EAvaBroadcastChannelType::Preview)
70     Вызывает ChannelNames.Add(ChannelName)
```

<a id="sym-841159"></a>

## SAvaRundownPreviewChannelSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.h, строка 11 · function

```
SAvaRundownPreviewChannelSelector::SLATE_BEGIN_ARGS(SAvaRundownPreviewChannelSelector)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-841160"></a>

## SAvaRundownPreviewChannelSelector::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.h, строка 12 · prototype

```
SAvaRundownPreviewChannelSelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-841161"></a>

## SAvaRundownPreviewChannelSelector::GenerateChannelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.h, строка 17 · prototype

```
TSharedRef<SWidget> SAvaRundownPreviewChannelSelector::GenerateChannelWidget(FName InChannelName)
```

[Разбор связанной реализации](symbols-0842.md#sym-841153)

<a id="sym-841162"></a>

## SAvaRundownPreviewChannelSelector::OnChannelSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.h, строка 19 · prototype

```
void SAvaRundownPreviewChannelSelector::OnChannelSelectionChanged(SComboBox<FName>::NullableOptionType InProposedSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0842.md#sym-841154)

<a id="sym-841163"></a>

## SAvaRundownPreviewChannelSelector::GetCurrentChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.h, строка 21 · prototype

```
FText SAvaRundownPreviewChannelSelector::GetCurrentChannelName() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841155)

<a id="sym-841164"></a>

## SAvaRundownPreviewChannelSelector::GetPreviewChannelNameFromSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.h, строка 23 · prototype

```
FName SAvaRundownPreviewChannelSelector::GetPreviewChannelNameFromSettings()
```

[Разбор связанной реализации](symbols-0842.md#sym-841156)

<a id="sym-841165"></a>

## SAvaRundownPreviewChannelSelector::OnComboBoxOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.h, строка 25 · prototype

```
void SAvaRundownPreviewChannelSelector::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0842.md#sym-841157)

<a id="sym-841166"></a>

## SAvaRundownPreviewChannelSelector::UpdateChannelNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Preview/SAvaRundownPreviewChannelSelector.h, строка 28 · prototype

```
void SAvaRundownPreviewChannelSelector::UpdateChannelNames()
```

[Разбор связанной реализации](symbols-0842.md#sym-841158)

<a id="sym-841167"></a>

## UE::AvaRundown::Private::GetLoadCommandInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 29 · function

```
const TSharedPtr<FUICommandInfo> & UE::AvaRundown::Private::GetLoadCommandInfo(EPageLoadTarget InTarget)
```

Границы Ctags · строки 29–44

```
31 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
32 Выбор ветви — switch (InTarget)
34   Ветка EPageLoadTarget::All
35   Ветка default
36     Возвращает RundownCommands.LoadAllPages
38   Ветка EPageLoadTarget::Next
39     Возвращает RundownCommands.LoadNextPages
41   Ветка EPageLoadTarget::Selected
42     Возвращает RundownCommands.LoadSelectedPages
```

<a id="sym-841168"></a>

## UE::AvaRundown::Private::MakeLoadPageButtonArgs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 46 · function

```
FButtonArgs UE::AvaRundown::Private::MakeLoadPageButtonArgs(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 46–78

```
48 Объявляет — FButtonArgs ButtonArgs;
49 Записывает в ButtonArgs.UserInterfaceActionType значение EUserInterfaceActionType::Button
50 Записывает в ButtonArgs.LabelOverride значение TAttribute<FText>::CreateLambda([]() { return GetLoadCommandInfo(GPageLoadTarget)->GetLabel(); })
54 Записывает в ButtonArgs.ToolTipOverride значение TAttribute<FText>::CreateLambda([]() { return GetLoadCommandInfo(GPageLoadTarget)->GetDescription(); })
58 Записывает в ButtonArgs.IconOverride значение TAttribute<FSlateIcon>::CreateLambda([]() { return GetLoadCommandInfo(GPageLoadTarget)->GetIcon(); })
62 Вызывает ButtonArgs.Action.ExecuteAction.BindLambda([CommandListWeak = InCommandList->AsWeak()]() { if (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin()) { CommandList->ExecuteAction(GetLoadCommandInfo(GPageLoadTarget).ToSharedRef()); } })
69 Вызывает ButtonArgs.Action.CanExecuteAction.BindLambda([CommandListWeak = InCommandList->AsWeak()]()->bool { if (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin()) { return CommandList->CanExecuteAction(GetLoadCommandInfo(GPageLoadTarget).ToSharedRef()); } return false; })
77 Возвращает ButtonArgs
```

<a id="sym-841169"></a>

## UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 51 · function

```
UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600102()
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — []
52 Возвращает GetLoadCommandInfo(GPageLoadTarget)->GetLabel()
```

<a id="sym-841170"></a>

## UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 55 · function

```
UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600202()
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — []
56 Возвращает GetLoadCommandInfo(GPageLoadTarget)->GetDescription()
```

<a id="sym-841171"></a>

## UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 59 · function

```
UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600302()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает GetLoadCommandInfo(GPageLoadTarget)->GetIcon()
```

<a id="sym-841172"></a>

## UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 63 · function

```
UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600402()
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [CommandListWeak = InCommandList->AsWeak()]
64 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
66   Вызывает CommandList->ExecuteAction(GetLoadCommandInfo(GPageLoadTarget).ToSharedRef())
```

<a id="sym-841173"></a>

## UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 70 · function

```
bool UE::AvaRundown::Private::MakeLoadPageButtonArgs::__anon434254600502()
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [CommandListWeak = InCommandList->AsWeak()]
71 Если (TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin())
73   Возвращает CommandList->CanExecuteAction(GetLoadCommandInfo(GPageLoadTarget).ToSharedRef())
75 Возвращает false
```

<a id="sym-841174"></a>

## UE::AvaRundown::Private::MakeLoadPageOptionsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 80 · function

```
FOnGetContent UE::AvaRundown::Private::MakeLoadPageOptionsMenu()
```

AST · строки 80–114

```
82 Возвращает FOnGetContent::CreateLambda([]()->TSharedRef<SWidget> { const bool bInShouldCloseWindowAfterMenuSelection = false; FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr); auto MakeMenuEntry = [&MenuBuilder](EPageLoadTarget InTarget) { const TSharedPtr<FUICommandInfo>& CommandInfo = GetLoadCommandInfo(InTarget); FUIAction UIAction; UIAction.ExecuteAction.BindLambda([InTarget]() { GPageLoadTarget = InTarget; }); UIAction.GetActionCheckState.BindLambda([InTarget]()->ECheckBoxState { return GPageLoadTarget == InTarget ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); MenuBuilder.AddMenuEntry(CommandInfo->GetLabel() , CommandInfo->GetDescription() , FSlateIcon() // NOTE : The page load commands all have the same icon. When this is not the case, this should change to CommandInfo->GetIcon() , UIAction , NAME_None , EUserInterfaceActionType::RadioButton , NAME_None , CommandInfo->GetInputText()); }; MakeMenuEntry(EPageLoadTarget::All); MakeMenuEntry(EPageLoadTarget::Next); MakeMenuEntry(EPageLoadTarget::Selected); return MenuBuilder.MakeWidget(); })
```

<a id="sym-841175"></a>

## UE::AvaRundown::Private::MakeLoadPageOptionsMenu::__anon434254600602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 83 · function

```
TSharedRef<SWidget> UE::AvaRundown::Private::MakeLoadPageOptionsMenu::__anon434254600602()
```

Лямбда AST · строки 83–113

```
82 Захват лямбды — []
84 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = false;
85 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
87 Объявляет — auto MakeMenuEntry = [&MenuBuilder](EPageLoadTarget InTarget) { const TSharedPtr<FUICommandInfo>& CommandInfo = GetLoadCommandInfo(InTarget); FUIAction UIAction; UIAction.ExecuteAction.BindLambda([InTarget]() { GPageLoadTarget = InTarget; }); UIAction.GetActionCheckState.BindLambda([InTarget]()->ECheckBoxState { return GPageLoadTarget == InTarget ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }); MenuBuilder.AddMenuEntry(CommandInfo->GetLabel() , CommandInfo->GetDescription() , FSlateIcon() // NOTE : The page load commands all have the same icon. When this is not the case, this should change to CommandInfo->GetIcon() , UIAction , NAME_None , EUserInterfaceActionType::RadioButton , NAME_None , CommandInfo->GetInputText()); };
109 Вызывает MakeMenuEntry(EPageLoadTarget::All)
110 Вызывает MakeMenuEntry(EPageLoadTarget::Next)
111 Вызывает MakeMenuEntry(EPageLoadTarget::Selected)
112 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-841176"></a>

## UE::AvaRundown::Private::MakeLoadPageOptionsMenu::__anon434254600602::__anon434254600702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 88 · function

```
UE::AvaRundown::Private::MakeLoadPageOptionsMenu::__anon434254600602::__anon434254600702(EPageLoadTarget InTarget)
```

Лямбда AST · строки 88–107

```
87 Захват лямбды — [&MenuBuilder]
89 Объявляет — const TSharedPtr<FUICommandInfo>& CommandInfo = GetLoadCommandInfo(InTarget);
90 Объявляет — FUIAction UIAction;
91 Вызывает UIAction.ExecuteAction.BindLambda([InTarget]() { GPageLoadTarget = InTarget; })
95 Вызывает UIAction.GetActionCheckState.BindLambda([InTarget]()->ECheckBoxState { return GPageLoadTarget == InTarget ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
99 Вызывает MenuBuilder.AddMenuEntry(CommandInfo->GetLabel() , CommandInfo->GetDescription() , FSlateIcon() // NOTE : The page load commands all have the same icon. When this is not the case, this should change to CommandInfo->GetIcon() , UIAction , NAME_None , EUserInterfaceActionType::RadioButton , NAME_None , CommandInfo->GetInputText())
```

<a id="sym-841177"></a>

## UE::AvaRundown::Private::MakeLoadPageOptionsMenu::__anon434254600602::__anon434254600702::__anon434254600802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 92 · function

```
UE::AvaRundown::Private::MakeLoadPageOptionsMenu::__anon434254600602::__anon434254600702::__anon434254600802()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [InTarget]
93 Записывает в GPageLoadTarget значение InTarget
```

<a id="sym-841178"></a>

## UE::AvaRundown::Private::MakeLoadPageOptionsMenu::__anon434254600602::__anon434254600702::__anon434254600902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 96 · function

```
ECheckBoxState UE::AvaRundown::Private::MakeLoadPageOptionsMenu::__anon434254600602::__anon434254600702::__anon434254600902()
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [InTarget]
97 Возвращает GPageLoadTarget == InTarget ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-841179"></a>

## SAvaRundownShowControl::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 118 · function

```
void SAvaRundownShowControl::Construct(const FArguments & InArgs,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 118–131

```
120 Записывает в RundownEditorWeak значение InRundownEditor
122 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ BuildShowControlToolBar(InRundownEditor->GetToolkitCommands()) ] ]
```

<a id="sym-841180"></a>

## SAvaRundownShowControl::BuildShowControlToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 133 · function

```
TSharedRef<SWidget> SAvaRundownShowControl::BuildShowControlToolBar(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 133–175

```
135 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(InCommandList, FMultiBoxCustomization::None);
136 Вызывает ToolBarBuilder.SetStyle(&FAvaMediaEditorStyle::Get(), "AvaMediaEditor.ToolBar")
138 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
140 Вызывает ToolBarBuilder.BeginSection(TEXT("ShowControl"))
142 Вызывает ToolBarBuilder.BeginStyleOverride("AvaMediaEditor.ToolBarRedButtonOverride")
144 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.Play)
146 Вызывает ToolBarBuilder.EndStyleOverride()
148 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.Continue)
149 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.Stop)
151 Вызывает ToolBarBuilder.BeginStyleOverride("AvaMediaEditor.ToolBarRedButtonOverride")
153 Вызывает ToolBarBuilder.AddToolBarButton(RundownCommands.PlayNext)
155 Вызывает ToolBarBuilder.EndStyleOverride()
158 Вызывает ToolBarBuilder.AddSeparator()
159 Вызывает ToolBarBuilder.AddToolBarButton(UE::AvaRundown::Private::MakeLoadPageButtonArgs(InCommandList))
160 Вызывает ToolBarBuilder.AddComboButton(FUIAction() , UE::AvaRundown::Private::MakeLoadPageOptionsMenu() , TAttribute<FText>() , LOCTEXT("PageLoadOptionsTooltip", "Page Load Options") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.OptionsDropdown") , /*bSimpleComboBox*/ true )
167 Вызывает ToolBarBuilder.AddSeparator()
168 Вызывает ToolBarBuilder.AddWidget(CreateActiveListWidget())
169 Вызывает ToolBarBuilder.AddSeparator()
170 Вызывает ToolBarBuilder.AddWidget(CreateNextPageWidget())
172 Вызывает ToolBarBuilder.EndSection()
174 Возвращает ToolBarBuilder.MakeWidget()
```

<a id="sym-841181"></a>

## SAvaRundownShowControl::CreateActiveListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 177 · function

```
TSharedRef<SWidget> SAvaRundownShowControl::CreateActiveListWidget()
```

AST · строки 177–197

```
179 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ActiveView", "Active View:")) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.f, 0.f, 5.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(this, &SAvaRundownShowControl::GetActiveListName) ]
```

<a id="sym-841182"></a>

## SAvaRundownShowControl::GetActiveListName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 199 · function

```
FText SAvaRundownShowControl::GetActiveListName() const
```

AST · строки 199–227

```
201 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
203   Объявляет — const UAvaRundown* Rundown = RundownEditor->GetRundown();
205   Если (IsValid(Rundown))
207     Объявляет — const FAvaRundownPageListReference& ActiveList = Rundown->GetActivePageListReference();
210     Если (ActiveList.Type == EAvaRundownPageListType::Template)
212       Объявляет — static const FText Templates(LOCTEXT("Templates", "Templates"));
213       Возвращает Templates
216     Если (ActiveList.Type == EAvaRundownPageListType::Instance)
218       Объявляет — static const FText AllPages(LOCTEXT("AllPages", "All Pages"));
219       Возвращает AllPages
222     Возвращает FAvaRundownSubListDocumentTabFactory::GetTabLabel(ActiveList, Rundown)
226 Возвращает FText::GetEmpty()
```

<a id="sym-841183"></a>

## SAvaRundownShowControl::CreateNextPageWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 229 · function

```
TSharedRef<SWidget> SAvaRundownShowControl::CreateNextPageWidget()
```

AST · строки 229–249

```
231 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("NextUp", "Next Up:")) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(0.f, 0.f, 5.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(this, &SAvaRundownShowControl::GetNextPageName) ]
```

<a id="sym-841184"></a>

## SAvaRundownShowControl::GetNextPageName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.cpp, строка 251 · function

```
FText SAvaRundownShowControl::GetNextPageName() const
```

AST · строки 251–296

```
253 Объявляет — static const FText NoPage(LOCTEXT("None", "-"));
255 Если (TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
257   Если (const UAvaRundown* Rundown = RundownEditor->GetRundown(); IsValid(Rundown))
259     Если (Rundown->GetInstancedPages().Pages.IsEmpty())
261       Возвращает NoPage
264     Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveSubListWidget = RundownEditor->GetActiveListWidget();
266     Если (!ActiveSubListWidget.IsValid() || ActiveSubListWidget->GetPlayingPageIds().IsEmpty())
268       Возвращает NoPage
271     Объявляет — TArray<int32> NextUps = ActiveSubListWidget->GetPageIdsToTakeNext();
273     Объявляет — FText NextUpMessage = FText::GetEmpty();
274     Объявляет — FFormatOrderedArguments FormatOrderedArguments;
276     Перебор — for (const int32 NextUp : NextUps)
278       Если (const int32* PageIndex = Rundown->GetInstancedPages().PageIndices.Find(NextUp))
280         Вызывает FormatOrderedArguments.Add(FText::Format( LOCTEXT("NextUpFormat", "{0}: {1}"), FText::AsNumber(NextUp, &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions), FText::FromString(Rundown->GetInstancedPages().Pages[*PageIndex].GetPageName()) ))
288     Если (FormatOrderedArguments.Num() > 0)
290       Возвращает FText::Join(LOCTEXT("NextUpDelimiter", "\n"), FormatOrderedArguments)
295 Возвращает NoPage
```

<a id="sym-841185"></a>

## SAvaRundownShowControl::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.h, строка 16 · function

```
SAvaRundownShowControl::SLATE_BEGIN_ARGS(SAvaRundownShowControl)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-841186"></a>

## SAvaRundownShowControl::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.h, строка 17 · prototype

```
SAvaRundownShowControl::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-841187"></a>

## SAvaRundownShowControl::BuildShowControlToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.h, строка 22 · prototype

```
TSharedRef<SWidget> SAvaRundownShowControl::BuildShowControlToolBar(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0842.md#sym-841180)

<a id="sym-841188"></a>

## SAvaRundownShowControl::CreateActiveListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.h, строка 27 · prototype

```
TSharedRef<SWidget> SAvaRundownShowControl::CreateActiveListWidget()
```

[Разбор связанной реализации](symbols-0842.md#sym-841181)

<a id="sym-841189"></a>

## SAvaRundownShowControl::GetActiveListName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.h, строка 28 · prototype

```
FText SAvaRundownShowControl::GetActiveListName() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841182)

<a id="sym-841190"></a>

## SAvaRundownShowControl::CreateNextPageWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.h, строка 30 · prototype

```
TSharedRef<SWidget> SAvaRundownShowControl::CreateNextPageWidget()
```

[Разбор связанной реализации](symbols-0842.md#sym-841183)

<a id="sym-841191"></a>

## SAvaRundownShowControl::GetNextPageName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ShowControl/SAvaRundownShowControl.h, строка 31 · prototype

```
FText SAvaRundownShowControl::GetNextPageName() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841184)

<a id="sym-841192"></a>

## FAvaRundownChannelLayerStatusListTabFactory::FAvaRundownChannelLayerStatusListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownChannelLayerStatusListTabFactory.cpp, строка 12 · function

```
FAvaRundownChannelLayerStatusListTabFactory::FAvaRundownChannelLayerStatusListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 12–23

```
13 Инициализирует — : FAvaRundownTabFactory(TabID, InRundownEditor)
15 Записывает в TabLabel значение LOCTEXT("ChannelLayerStatus_TabLabel", "Layer Status")
16 Записывает в TabIcon значение FSlateIcon(FAvaMediaEditorStyle::Get().GetStyleSetName(), TEXT("AvaMediaEditor.BroadcastIcon"))
18 Записывает в bIsSingleton значение true
19 Записывает в bShouldAutosize значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("ChannelLayerStatus_ViewMenu_Desc", "Displays the Status of all Channel Layers in Broadcast")
22 Записывает в ViewMenuTooltip значение LOCTEXT("ChannelLayerStatus_ViewMenu_ToolTip", "Displays the Status of all Channel Layers in Broadcast")
```

<a id="sym-841193"></a>

## FAvaRundownChannelLayerStatusListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownChannelLayerStatusListTabFactory.cpp, строка 25 · function

```
TSharedRef<SWidget> FAvaRundownChannelLayerStatusListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 25–28

```
27 Возвращает SNew(SAvaRundownChannelLayerStatusList, RundownEditorWeak.Pin())
```

<a id="sym-841194"></a>

## FAvaRundownChannelLayerStatusListTabFactory::FAvaRundownChannelLayerStatusListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownChannelLayerStatusListTabFactory.h, строка 12 · prototype

```
FAvaRundownChannelLayerStatusListTabFactory::FAvaRundownChannelLayerStatusListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841192)

<a id="sym-841195"></a>

## FAvaRundownChannelLayerStatusListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownChannelLayerStatusListTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaRundownChannelLayerStatusListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841193)

<a id="sym-841196"></a>

## FAvaRundownChannelStatusListTabFactory::FAvaRundownChannelStatusListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownChannelStatusListTabFactory.cpp, строка 12 · function

```
FAvaRundownChannelStatusListTabFactory::FAvaRundownChannelStatusListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 12–23

```
13 Инициализирует — : FAvaRundownTabFactory(TabID, InRundownEditor)
15 Записывает в TabLabel значение LOCTEXT("ChannelStatus_TabLabel", "Channel Status")
16 Записывает в TabIcon значение FSlateIcon(FAvaMediaEditorStyle::Get().GetStyleSetName(), TEXT("AvaMediaEditor.BroadcastIcon"))
18 Записывает в bIsSingleton значение true
19 Записывает в bShouldAutosize значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("ChannelStatus_ViewMenu_Desc", "Displays the Status of all Channels in Broadcast")
22 Записывает в ViewMenuTooltip значение LOCTEXT("ChannelStatus_ViewMenu_ToolTip", "Displays the Status of all Channels in Broadcast")
```

<a id="sym-841197"></a>

## FAvaRundownChannelStatusListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownChannelStatusListTabFactory.cpp, строка 25 · function

```
TSharedRef<SWidget> FAvaRundownChannelStatusListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат SNew с аргументами SAvaRundownChannelStatusList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает SNew(SAvaRundownChannelStatusList)
```

<a id="sym-841198"></a>

## FAvaRundownChannelStatusListTabFactory::FAvaRundownChannelStatusListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownChannelStatusListTabFactory.h, строка 12 · prototype

```
FAvaRundownChannelStatusListTabFactory::FAvaRundownChannelStatusListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841196)

<a id="sym-841199"></a>

## FAvaRundownChannelStatusListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownChannelStatusListTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaRundownChannelStatusListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841197)

<a id="sym-841200"></a>

## FAvaRundownInstancedPageListTabFactory::FAvaRundownInstancedPageListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownInstancedPageListTabFactory.cpp, строка 13 · function

```
FAvaRundownInstancedPageListTabFactory::FAvaRundownInstancedPageListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 13–23

```
14 Инициализирует — : FAvaRundownTabFactory(TabID, InRundownEditor)
16 Записывает в TabLabel значение LOCTEXT("RundownPageList_TabLabel", "Pages")
17 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.All")
19 Записывает в bIsSingleton значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("RundownPageList_ViewMenu_Desc", "Pages")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RundownPageList_ViewMenu_ToolTip", "Pages")
```

<a id="sym-841201"></a>

## FAvaRundownInstancedPageListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownInstancedPageListTabFactory.cpp, строка 25 · function

```
TSharedRef<SWidget> FAvaRundownInstancedPageListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 25–28

```
27 Возвращает SNew(SAvaRundownInstancedPageList, RundownEditorWeak.Pin(), UAvaRundown::InstancePageList)
```

<a id="sym-841202"></a>

## FAvaRundownInstancedPageListTabFactory::OnSpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownInstancedPageListTabFactory.cpp, строка 30 · function

```
TSharedRef<SDockTab> FAvaRundownInstancedPageListTabFactory::OnSpawnTab(const FSpawnTabArgs & InSpawnArgs,TWeakPtr<FTabManager> InWeakTabManager) const
```

AST · строки 30–46

```
33 Объявляет — TSharedRef<SDockTab> NewTab = FAvaRundownTabFactory::OnSpawnTab(InSpawnArgs, InWeakTabManager);
34 Объявляет — TSharedRef<SWidget> Content = NewTab->GetContent();
36 Если (Content->GetWidgetClass().GetWidgetType() == SBorder::StaticWidgetClass().GetWidgetType() && Content->GetTypeAsString() == "SBorder")
39   Записывает в Content значение StaticCastSharedRef<SBorder>(Content)->GetContent()
42 Объявляет — TSharedRef<SAvaRundownInstancedPageList> PageList = StaticCastSharedRef<SAvaRundownInstancedPageList>(Content);
43 Вызывает NewTab->SetOnTabActivated(SDockTab::FOnTabActivatedCallback::CreateSP(PageList, &SAvaRundownInstancedPageList::OnTabActivated))
45 Возвращает NewTab
```

<a id="sym-841203"></a>

## FAvaRundownInstancedPageListTabFactory::FAvaRundownInstancedPageListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownInstancedPageListTabFactory.h, строка 12 · prototype

```
FAvaRundownInstancedPageListTabFactory::FAvaRundownInstancedPageListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841200)

<a id="sym-841204"></a>

## FAvaRundownInstancedPageListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownInstancedPageListTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaRundownInstancedPageListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841201)

<a id="sym-841205"></a>

## FAvaRundownInstancedPageListTabFactory::OnSpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownInstancedPageListTabFactory.h, строка 17 · prototype

```
TSharedRef<SDockTab> FAvaRundownInstancedPageListTabFactory::OnSpawnTab(const FSpawnTabArgs & InSpawnArgs,TWeakPtr<FTabManager> InWeakTabManager) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841202)

<a id="sym-841206"></a>

## FAvaRundownPageDetailsTabFactory::FAvaRundownPageDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownPageDetailsTabFactory.cpp, строка 12 · function

```
FAvaRundownPageDetailsTabFactory::FAvaRundownPageDetailsTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 12–22

```
13 Инициализирует — : FAvaRundownTabFactory(TabID, InRundownEditor)
15 Записывает в TabLabel значение LOCTEXT("RundownPageDetails_TabLabel", "Page Details")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("RundownPageDetails_ViewMenu_Desc", "Page Details")
21 Записывает в ViewMenuTooltip значение LOCTEXT("RundownPageDetails_ViewMenu_ToolTip", "Page Details")
```

<a id="sym-841207"></a>

## FAvaRundownPageDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownPageDetailsTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> FAvaRundownPageDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–27

```
26 Возвращает SNew(SAvaRundownPageDetails, RundownEditorWeak.Pin())
```

<a id="sym-841208"></a>

## FAvaRundownPageDetailsTabFactory::FAvaRundownPageDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownPageDetailsTabFactory.h, строка 12 · prototype

```
FAvaRundownPageDetailsTabFactory::FAvaRundownPageDetailsTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841206)

<a id="sym-841209"></a>

## FAvaRundownPageDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownPageDetailsTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaRundownPageDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841207)

<a id="sym-841210"></a>

## FAvaRundownPageViewerTabFactory::FAvaRundownPageViewerTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownPageViewerTabFactory.cpp, строка 12 · function

```
FAvaRundownPageViewerTabFactory::FAvaRundownPageViewerTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 12–22

```
13 Инициализирует — : FAvaRundownTabFactory(TabID, InRundownEditor)
15 Записывает в TabLabel значение LOCTEXT("RundownPageViewer_TabLabel", "Page Preview")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.VirtualProduction")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("RundownPageViewer_ViewMenu_Desc", "Previews the selected page")
21 Записывает в ViewMenuTooltip значение LOCTEXT("RundownPageViewer_ViewMenu_ToolTip", "Previews the selected page")
```

<a id="sym-841211"></a>

## FAvaRundownPageViewerTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownPageViewerTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> FAvaRundownPageViewerTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–29

```
26 Объявляет — TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
28 Возвращает SNew(SAvaRundownPagePreview, RundownEditor)
```

<a id="sym-841212"></a>

## FAvaRundownPageViewerTabFactory::FAvaRundownPageViewerTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownPageViewerTabFactory.h, строка 12 · prototype

```
FAvaRundownPageViewerTabFactory::FAvaRundownPageViewerTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841210)

<a id="sym-841213"></a>

## FAvaRundownPageViewerTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownPageViewerTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaRundownPageViewerTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841211)

<a id="sym-841214"></a>

## FAvaRundownShowControlTabFactory::FAvaRundownShowControlTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownShowControlTabFactory.cpp, строка 12 · function

```
FAvaRundownShowControlTabFactory::FAvaRundownShowControlTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 12–23

```
13 Инициализирует — : FAvaRundownTabFactory(TabID, InRundownEditor)
15 Записывает в TabLabel значение LOCTEXT("RundownShowControl_TabLabel", "Show Control")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Settings")
18 Записывает в bIsSingleton значение true
19 Записывает в bShouldAutosize значение false
21 Записывает в ViewMenuDescription значение LOCTEXT("RundownShowControl_ViewMenu_Desc", "Show Control")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RundownShowControl_ViewMenu_ToolTip", "Show Control")
```

<a id="sym-841215"></a>

## FAvaRundownShowControlTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownShowControlTabFactory.cpp, строка 25 · function

```
TSharedRef<SWidget> FAvaRundownShowControlTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 25–28

```
27 Возвращает SNew(SAvaRundownShowControl, RundownEditorWeak.Pin())
```

<a id="sym-841216"></a>

## FAvaRundownShowControlTabFactory::FAvaRundownShowControlTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownShowControlTabFactory.h, строка 12 · prototype

```
FAvaRundownShowControlTabFactory::FAvaRundownShowControlTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841214)

<a id="sym-841217"></a>

## FAvaRundownShowControlTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownShowControlTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaRundownShowControlTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841215)

<a id="sym-841218"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 16 · function

```
FName FAvaRundownSubListDocumentTabFactory::GetTabId(const FAvaRundownPageListReference & InSubListReference)
```

AST · строки 16–19

```
18 Возвращает FName(BaseTabName + "_" + InSubListReference.SubListId.ToString())
```

<a id="sym-841219"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 21 · function

```
FText FAvaRundownSubListDocumentTabFactory::GetTabLabel(const FAvaRundownPageListReference & InSubListReference,const UAvaRundown * InRundown)
```

AST · строки 21–47

```
23 Объявляет — FText SubListIdAsText;
25 Если (IsValid(InRundown))
27   Объявляет — const FAvaRundownSubList& SubList = InRundown->GetSubList(InSubListReference);
28   Если (SubList.IsValid())
30     Если (!SubList.Name.IsEmpty())
32       Возвращает SubList.Name
36     Записывает в SubListIdAsText значение FText::AsNumber(InRundown->GetSubListIndex(SubList) + 1)
41 Если (SubListIdAsText.IsEmpty())
43   Записывает в SubListIdAsText значение FText::FromString(InSubListReference.SubListId.ToString())
46 Возвращает FText::Format(LOCTEXT("RundownSubListDocument_TabLabel", "Page View {0}"), SubListIdAsText)
```

<a id="sym-841220"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 49 · function

```
FText FAvaRundownSubListDocumentTabFactory::GetTabDescription(const FAvaRundownPageListReference & InSubListReference,const UAvaRundown * InRundown)
```

AST · строки 49–54

```
51 Объявляет — const FText SubListId = FText::FromString(InSubListReference.SubListId.ToString());
52 Объявляет — const FText SubListLabel = GetTabLabel(InSubListReference, InRundown);
53 Возвращает FText::Format(LOCTEXT("RundownSubListDocument_ViewMenu_Desc", "{0} Id: {1}"), SubListLabel, SubListId)
```

<a id="sym-841221"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 56 · function

```
FText FAvaRundownSubListDocumentTabFactory::GetTabTooltip(const FAvaRundownPageListReference & InSubListReference,const UAvaRundown * InRundown)
```

AST · строки 56–61

```
58 Объявляет — const FText SubListId = FText::FromString(InSubListReference.SubListId.ToString());
59 Объявляет — const FText SubListLabel = GetTabLabel(InSubListReference, InRundown);
60 Возвращает FText::Format(LOCTEXT("RundownSubListDocument_ViewMenu_ToolTip", "{0} Id: {1}"), SubListLabel, SubListId)
```

<a id="sym-841222"></a>

## FAvaRundownSubListDocumentTabFactory::FAvaRundownSubListDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 63 · function

```
FAvaRundownSubListDocumentTabFactory::FAvaRundownSubListDocumentTabFactory(const FAvaRundownPageListReference & InSubListReference,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 63–81

```
64 Инициализирует — : FDocumentTabFactory(GetTabId(InSubListReference), InRundownEditor) , RundownEditorWeak(InRundownEditor)
67 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.All")
68 Записывает в SubListReference значение InSubListReference
69 Записывает в TabIdentifier значение GetTabId(InSubListReference)
71 Объявляет — UAvaRundown* Rundown = InRundownEditor ? InRundownEditor->GetRundown() : nullptr;
72 Записывает в TabLabel значение GetTabLabel(InSubListReference, Rundown)
73 Записывает в ViewMenuDescription значение GetTabDescription(InSubListReference, Rundown)
74 Записывает в ViewMenuTooltip значение GetTabTooltip(InSubListReference, Rundown)
76 Если (Rundown)
79   Вызывает Rundown->GetOnPageListChanged().AddRaw(this, &FAvaRundownSubListDocumentTabFactory::OnPageListChanged)
```

<a id="sym-841223"></a>

## FAvaRundownSubListDocumentTabFactory::~FAvaRundownSubListDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 83 · function

```
FAvaRundownSubListDocumentTabFactory::~FAvaRundownSubListDocumentTabFactory()
```

AST · строки 83–90

```
85 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
86 Если (UAvaRundown* Rundown = RundownEditor ? RundownEditor->GetRundown() : nullptr)
88   Вызывает Rundown->GetOnPageListChanged().RemoveAll(this)
```

<a id="sym-841224"></a>

## FAvaRundownSubListDocumentTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 92 · function

```
TSharedRef<SWidget> FAvaRundownSubListDocumentTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 92–100

```
94 Если (!SubListReference.SubListId.IsValid())
96   Возвращает SNullWidget::NullWidget
99 Возвращает SNew(SAvaRundownInstancedPageList, RundownEditorWeak.Pin(), SubListReference)
```

<a id="sym-841225"></a>

## FAvaRundownSubListDocumentTabFactory::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 102 · function

```
FTabSpawnerEntry & FAvaRundownSubListDocumentTabFactory::RegisterTabSpawner(TSharedRef<FTabManager> InTabManager,const FApplicationMode * InCurrentApplicationMode) const
```

Границы Ctags · строки 102–140

```
104 Объявляет — const FText PageViewsGroupName = LOCTEXT("SubMenuLabel", "Page Views");
105 Объявляет — TSharedPtr<FWorkspaceItem> GroupItem;
108 Если (InCurrentApplicationMode)
110   Если (const TSharedPtr<FWorkspaceItem> WorkspaceMenu = InCurrentApplicationMode->GetWorkspaceMenuCategory())
112     Перебор — for (const TSharedRef<FWorkspaceItem>& Item : WorkspaceMenu->GetChildItems())
114       Если (Item->GetDisplayName().ToString() == PageViewsGroupName.ToString())
116         Записывает в GroupItem значение Item
117         Выходит из ближайшего цикла или switch — break;
121     Если (!GroupItem.IsValid())
123       Записывает в GroupItem значение WorkspaceMenu->AddGroup(PageViewsGroupName, LOCTEXT("SubMenuTooltip", "Motion Design Rundown Page Views"), TabIcon)
129 Объявляет — FTabSpawnerEntry& SpawnerEntry = FDocumentTabFactory::RegisterTabSpawner(InTabManager, GroupItem.IsValid() ? nullptr : InCurrentApplicationMode);
131 Если (GroupItem.IsValid())
133   Вызывает SpawnerEntry.SetGroup(GroupItem.ToSharedRef())
137 Вызывает SpawnerEntry.SetDisplayNameAttribute(TAttribute<FText>( this, &FAvaRundownSubListDocumentTabFactory::GetTabTitle))
139 Возвращает SpawnerEntry
```

<a id="sym-841226"></a>

## FAvaRundownSubListDocumentTabFactory::OnSpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 142 · function

```
TSharedRef<SDockTab> FAvaRundownSubListDocumentTabFactory::OnSpawnTab(const FSpawnTabArgs & InSpawnArgs,TWeakPtr<FTabManager> InTabManagerWeak) const
```

AST · строки 142–157

```
145 Объявляет — TSharedRef<SDockTab> SpawnedTab = FDocumentTabFactory::OnSpawnTab(InSpawnArgs, InTabManagerWeak);
147 Если (SpawnedTab != SNullWidget::NullWidget)
149   Объявляет — const TSharedRef<SAvaRundownInstancedPageList> PageList = StaticCastSharedRef<SAvaRundownInstancedPageList>(SpawnedTab->GetContent());
150   Вызывает SpawnedTab->SetOnTabActivated(SDockTab::FOnTabActivatedCallback::CreateSP(PageList, &SAvaRundownInstancedPageList::OnTabActivated))
154 Вызывает SpawnedTab->SetLabel(TAttribute<FText>( this, &FAvaRundownSubListDocumentTabFactory::GetTabTitle))
156 Возвращает SpawnedTab
```

<a id="sym-841227"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabTitle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 159 · function

```
FText FAvaRundownSubListDocumentTabFactory::GetTabTitle() const
```

AST · строки 159–162

```
161 Возвращает TabLabel
```

<a id="sym-841228"></a>

## FAvaRundownSubListDocumentTabFactory::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.cpp, строка 164 · function

```
void FAvaRundownSubListDocumentTabFactory::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

AST · строки 164–176

```
166 Если (SubListReference != InParams.PageListReference)
168   Завершает вызов без значения
171 Если (EnumHasAnyFlags(InParams.ChangeType, EAvaRundownPageListChange::SubListRenamed))
174   Записывает в TabLabel значение GetTabLabel(InParams.PageListReference, InParams.Rundown)
```

<a id="sym-841229"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 19 · prototype

```
FName FAvaRundownSubListDocumentTabFactory::GetTabId(const FAvaRundownPageListReference & InSubListReference)
```

[Разбор связанной реализации](symbols-0842.md#sym-841218)

<a id="sym-841230"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 20 · prototype

```
FText FAvaRundownSubListDocumentTabFactory::GetTabLabel(const FAvaRundownPageListReference & InSubListReference,const UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0842.md#sym-841219)

<a id="sym-841231"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 21 · prototype

```
FText FAvaRundownSubListDocumentTabFactory::GetTabDescription(const FAvaRundownPageListReference & InSubListReference,const UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0842.md#sym-841220)

<a id="sym-841232"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 22 · prototype

```
FText FAvaRundownSubListDocumentTabFactory::GetTabTooltip(const FAvaRundownPageListReference & InSubListReference,const UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0842.md#sym-841221)

<a id="sym-841233"></a>

## FAvaRundownSubListDocumentTabFactory::FAvaRundownSubListDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 24 · prototype

```
FAvaRundownSubListDocumentTabFactory::FAvaRundownSubListDocumentTabFactory(const FAvaRundownPageListReference & InSubListReference,const TSharedPtr<FAvaRundownEditor> & InSubListDocumentEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841222)

<a id="sym-841234"></a>

## FAvaRundownSubListDocumentTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 29 · prototype

```
TSharedRef<SWidget> FAvaRundownSubListDocumentTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841224)

Комментарий исходника

```
~ Begin FWorkflowTabFactory
```

<a id="sym-841235"></a>

## FAvaRundownSubListDocumentTabFactory::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 30 · prototype

```
FTabSpawnerEntry & FAvaRundownSubListDocumentTabFactory::RegisterTabSpawner(TSharedRef<FTabManager> InTabManager,const FApplicationMode * InCurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841225)

<a id="sym-841236"></a>

## FAvaRundownSubListDocumentTabFactory::OnSpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 32 · prototype

```
TSharedRef<SDockTab> FAvaRundownSubListDocumentTabFactory::OnSpawnTab(const FSpawnTabArgs & InSpawnArgs,TWeakPtr<FTabManager> InTabManagerWeak) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841226)

<a id="sym-841237"></a>

## FAvaRundownSubListDocumentTabFactory::GetTabTitle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 36 · prototype

```
FText FAvaRundownSubListDocumentTabFactory::GetTabTitle() const
```

[Разбор связанной реализации](symbols-0842.md#sym-841227)

<a id="sym-841238"></a>

## FAvaRundownSubListDocumentTabFactory::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListDocumentTabFactory.h, строка 38 · prototype

```
void FAvaRundownSubListDocumentTabFactory::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

[Разбор связанной реализации](symbols-0842.md#sym-841228)

<a id="sym-841239"></a>

## FAvaRundownSubListTabFactory::FAvaRundownSubListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListTabFactory.cpp, строка 12 · function

```
FAvaRundownSubListTabFactory::FAvaRundownSubListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 12–24

```
13 Инициализирует — : FAvaRundownTabFactory(TabID, InRundownEditor)
15 Записывает в RundownEditorWeak значение InRundownEditor
17 Записывает в TabLabel значение LOCTEXT("RundownSubList_TabLabel", "Page View Start")
18 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.All")
20 Записывает в bIsSingleton значение true
22 Записывает в ViewMenuDescription значение LOCTEXT("RundownSubList_ViewMenu_Desc", "Page View Start")
23 Записывает в ViewMenuTooltip значение LOCTEXT("RundownSubList_ViewMenu_ToolTip", "Page View Start")
```

<a id="sym-841240"></a>

## FAvaRundownSubListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListTabFactory.cpp, строка 26 · function

```
TSharedRef<SWidget> FAvaRundownSubListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 26–31

```
28 Объявляет — TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
30 Возвращает SNew(SAvaRundownSubListStartPage, RundownEditor)
```

<a id="sym-841241"></a>

## FAvaRundownSubListTabFactory::FAvaRundownSubListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListTabFactory.h, строка 15 · prototype

```
FAvaRundownSubListTabFactory::FAvaRundownSubListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841239)

<a id="sym-841242"></a>

## FAvaRundownSubListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownSubListTabFactory.h, строка 17 · prototype

```
TSharedRef<SWidget> FAvaRundownSubListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841240)

<a id="sym-841243"></a>

## FAvaRundownTabFactory::FAvaRundownTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownTabFactory.cpp, строка 7 · function

```
FAvaRundownTabFactory::FAvaRundownTabFactory(const FName & InTabID,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 7–11

```
8 Инициализирует — : FWorkflowTabFactory(InTabID, InRundownEditor) , RundownEditorWeak(InRundownEditor)
10 Пустое тело функции.
```

<a id="sym-841244"></a>

## FAvaRundownTabFactory::FAvaRundownTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownTabFactory.h, строка 14 · prototype

```
FAvaRundownTabFactory::FAvaRundownTabFactory(const FName & InTabID,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841243)

<a id="sym-841245"></a>

## FAvaRundownTemplatePageListTabFactory::FAvaRundownTemplatePageListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownTemplatePageListTabFactory.cpp, строка 12 · function

```
FAvaRundownTemplatePageListTabFactory::FAvaRundownTemplatePageListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 12–22

```
13 Инициализирует — : FAvaRundownTabFactory(TabID, InRundownEditor)
15 Записывает в TabLabel значение LOCTEXT("RundownPageList_TabLabel", "Templates")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.All")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("RundownPageList_ViewMenu_Desc", "Templates")
21 Записывает в ViewMenuTooltip значение LOCTEXT("RundownPageList_ViewMenu_ToolTip", "Templates")
```

<a id="sym-841246"></a>

## FAvaRundownTemplatePageListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownTemplatePageListTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> FAvaRundownTemplatePageListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 24–27

```
26 Возвращает SNew(SAvaRundownTemplatePageList, RundownEditorWeak.Pin())
```

<a id="sym-841247"></a>

## FAvaRundownTemplatePageListTabFactory::FAvaRundownTemplatePageListTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownTemplatePageListTabFactory.h, строка 12 · prototype

```
FAvaRundownTemplatePageListTabFactory::FAvaRundownTemplatePageListTabFactory(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841245)

<a id="sym-841248"></a>

## FAvaRundownTemplatePageListTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/TabFactories/AvaRundownTemplatePageListTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaRundownTemplatePageListTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

[Разбор связанной реализации](symbols-0842.md#sym-841246)

<a id="sym-841249"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaRundownServerTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-841250"></a>

## UE::AvaRundownServerTests::FRundownServerTestBase::FRundownServerTestBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 24 · function

```
UE::AvaRundownServerTests::FRundownServerTestBase::FRundownServerTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 24–29

```
25 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
28 Вызывает LocalSuppressedLogCategories.Add(TEXT("LogBlackmagicCore"))
```

<a id="sym-841251"></a>

## UE::AvaRundownServerTests::FRundownServerTestBase::ShouldCaptureLogCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 32 · function

```
bool UE::AvaRundownServerTests::FRundownServerTestBase::ShouldCaptureLogCategory(const FName & Category) const
```

AST · строки 32–39

```
34 Если (LocalSuppressedLogCategories.Contains(Category))
36   Возвращает false
38 Возвращает FAutomationTestBase::ShouldCaptureLogCategory(Category)
```

<a id="sym-841252"></a>

## UE::AvaRundownServerTests::FTestClient::HasReceivedResponse

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 53 · function

```
bool UE::AvaRundownServerTests::FTestClient::HasReceivedResponse(int32 InRequestId) const
```

Возвращает результат ReceivedRequestIds.Contains с аргументами InRequestId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает ReceivedRequestIds.Contains(InRequestId)
```

<a id="sym-841253"></a>

## UE::AvaRundownServerTests::FTestClient::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 58 · function

```
void UE::AvaRundownServerTests::FTestClient::Init(FAutomationTestBase * InTest)
```

AST · строки 58–65

```
60 Записывает в Test значение InTest
62 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("AvaRundownTestClient") .Handling<FAvaRundownChannelImage>(this, &FTestClient::HandleRundownChannelImage) .Handling<FAvaRundownServerMsg>(this, &FTestClient::HandleServerMessage)
```

<a id="sym-841254"></a>

## UE::AvaRundownServerTests::FTestClient::HandleRundownChannelImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 67 · function

```
void UE::AvaRundownServerTests::FTestClient::HandleRundownChannelImage(const FAvaRundownChannelImage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 67–77

```
69 Вызывает ReceivedRequestIds.Add(InMessage.RequestId)
71 Вызывает UE_LOGF(LogAvaRundownServerTests, Log, "Received Rundown Channel Image successfully.")
73 Объявляет — const FString SaveName = FString::Printf(TEXT("%s%s"), *FPaths::ProjectSavedDir(), TEXT("ChannelImageTest.jpeg"));
74 Вызывает UE_LOGF(LogAvaRundownServerTests, Display, "Saving Image to %ls", *SaveName)
76 Вызывает FFileHelper::SaveArrayToFile(InMessage.ImageData, *SaveName)
```

<a id="sym-841255"></a>

## UE::AvaRundownServerTests::FTestClient::HandleServerMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 79 · function

```
void UE::AvaRundownServerTests::FTestClient::HandleServerMessage(const FAvaRundownServerMsg & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 79–89

```
81 Вызывает ReceivedRequestIds.Add(InMessage.RequestId)
83 Объявляет — const ELogVerbosity::Type Verbosity = ParseLogVerbosityFromString(InMessage.Verbosity);
85 Если (Verbosity <= ELogVerbosity::Error && Test)
87   Вызывает Test->AddError(InMessage.Text, 1)
```

<a id="sym-841256"></a>

## UE::AvaRundownServerTests::GetOrCreateRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 92 · function

```
TSharedPtr<IAvaRundownServer> UE::AvaRundownServerTests::GetOrCreateRundownServer()
```

AST · строки 92–103

```
94 Объявляет — TSharedPtr<IAvaRundownServer> RundownServer = IAvaMediaModule::Get().GetRundownServer();
95 Если (!RundownServer)
97   Вызывает UE_LOGF(LogAvaRundownServerTests, Log, "Rundown Server not started. Starting one temporarily for the test.")
100   Записывает в RundownServer значение IAvaMediaModule::Get().MakeDetachedRundownServer(TEXT(""))
102 Возвращает RundownServer
```

<a id="sym-841257"></a>

## UE::AvaRundownServerTests::BackupBroadcastConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 105 · function

```
void UE::AvaRundownServerTests::BackupBroadcastConfig()
```

AST · строки 105–112

```
107 Объявляет — const UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
108 Объявляет — const FString SaveFilepath = Broadcast.GetBroadcastSaveFilepath();
109 Объявляет — const FString BackupFilepath = SaveFilepath + TEXT(".tests.backup");
110 Вызывает IFileManager::Get().Copy(*BackupFilepath, *SaveFilepath)
111 Вызывает UE_LOGF(LogAvaRundownServerTests, Log, "Broadcast config backed up.")
```

<a id="sym-841258"></a>

## UE::AvaRundownServerTests::RestoreBroadcastConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 114 · function

```
void UE::AvaRundownServerTests::RestoreBroadcastConfig()
```

AST · строки 114–133

```
116 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
117 Объявляет — const FString SaveFilepath = Broadcast.GetBroadcastSaveFilepath();
118 Объявляет — const FString BackupFilepath = SaveFilepath + TEXT(".tests.backup");
119 Если (!IFileManager::Get().FileExists(*BackupFilepath))
121   Вызывает UE_LOGF(LogAvaRundownServerTests, Error, "Failed to restore broadcast config: backup file \"%ls\" doesn't exist.", *BackupFilepath)
122   Завершает вызов без значения
125 Вызывает IFileManager::Get().Copy(*SaveFilepath, *BackupFilepath)
126 Вызывает IFileManager::Get().Delete(*BackupFilepath)
129 Вызывает Broadcast.StopBroadcast()
130 Вызывает Broadcast.LoadBroadcast()
132 Вызывает UE_LOGF(LogAvaRundownServerTests, Log, "Broadcast config restored.")
```

<a id="sym-841259"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 136 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FRundownServerWaitForResponse,int32,RequestId,TSharedPtr<UE::AvaRundownServerTests::FTestClient>,TestClient,TSharedPtr<IAvaRundownServer>,RundownServer)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-841260"></a>

## FRundownServerWaitForResponse::Update

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 137 · function

```
bool FRundownServerWaitForResponse::Update()
```

AST · строки 137–146

```
139 Если (!TestClient.IsValid())
141   Вызывает UE_LOGF(LogAvaRundownServerTests, Error, "Test Client is not valid.")
142   Возвращает true
145 Возвращает TestClient->HasReceivedResponse(RequestId)
```

<a id="sym-841261"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 148 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND(FRundownServerRestoreBroadcastConfig)
```

[Одноимённые определения макроса](macros.md#macro-415)

<a id="sym-841262"></a>

## FRundownServerRestoreBroadcastConfig::Update

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 149 · function

```
bool FRundownServerRestoreBroadcastConfig::Update()
```

AST · строки 149–154

```
151 Объявляет — using namespace UE::AvaRundownServerTests;
152 Вызывает RestoreBroadcastConfig()
153 Возвращает true
```

<a id="sym-841263"></a>

## FRundownServerGetChannelImage::RunTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 157 · function

```
bool FRundownServerGetChannelImage::RunTest(const FString & Parameters)
```

AST · строки 157–177

```
159 Объявляет — using namespace UE::AvaRundownServerTests;
161 Объявляет — const TSharedPtr<IAvaRundownServer> RundownServer = GetOrCreateRundownServer();
164 Объявляет — const TSharedPtr<FTestClient> TestClient = MakeShared<FTestClient>();
165 Вызывает TestClient->Init(this)
168 Объявляет — constexpr int32 RequestId = 1000;
169 Объявляет — FAvaRundownGetChannelImage* Request = FMessageEndpoint::MakeMessage<FAvaRundownGetChannelImage>();
170 Записывает в Request->RequestId значение RequestId
171 Записывает в Request->ChannelName значение UAvaBroadcast::Get().GetChannelName(0).ToString()
173 Вызывает TestClient->MessageEndpoint->Send(Request, RundownServer->GetMessageAddress())
175 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRundownServerWaitForResponse(RequestId, TestClient, RundownServer))
176 Возвращает true
```

<a id="sym-841264"></a>

## FRundownServerAddChannelDevice::RunTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 180 · function

```
bool FRundownServerAddChannelDevice::RunTest(const FString & Parameters)
```

AST · строки 180–223

```
182 Объявляет — using namespace UE::AvaRundownServerTests;
185 Вызывает BackupBroadcastConfig()
187 Объявляет — const TSharedPtr<IAvaRundownServer> RundownServer = GetOrCreateRundownServer();
190 Объявляет — const TSharedPtr<FTestClient> TestClient = MakeShared<FTestClient>();
191 Вызывает TestClient->Init(this)
194 Объявляет — FAvaRundownAddChannelDevice* Request = FMessageEndpoint::MakeMessage<FAvaRundownAddChannelDevice>();
195 Объявляет — constexpr int32 RequestId = 1000;
196 Записывает в Request->RequestId значение RequestId
197 Записывает в Request->ChannelName значение UAvaBroadcast::Get().GetChannelName(0).ToString()
198 Записывает в Request->MediaOutputName значение TEXT("InvalidDevice")
201 Объявляет — const FAvaOutputTreeItemPtr OutputDevices = MakeShared<FAvaBroadcastOutputRootItem>();
202 Вызывает FAvaBroadcastOutputTreeItem::RefreshTree(OutputDevices, IAvaBroadcastOutputTreeItem::FRefreshChildrenParams())
204 Если (OutputDevices->GetChildren().Num() > 0)
206   Объявляет — FAvaOutputTreeItemPtr ExistingOutput = OutputDevices->GetChildren()[0];
207   Цикл с условием — while (ExistingOutput.IsValid() && ExistingOutput->GetChildren().Num() > 0)
209     Записывает в ExistingOutput значение ExistingOutput->GetChildren()[0]
211   Если (ExistingOutput.IsValid())
213     Записывает в Request->MediaOutputName значение ExistingOutput->GetDisplayName().ToString()
214     Вызывает UE_LOGF(LogAvaRundownServerTests, Log, "Selected media output for test: \"%ls\".", *Request->MediaOutputName)
218 Вызывает TestClient->MessageEndpoint->Send(Request, RundownServer->GetMessageAddress())
220 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRundownServerWaitForResponse(RequestId, TestClient, RundownServer))
221 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FRundownServerRestoreBroadcastConfig())
222 Возвращает true
```

<a id="sym-841265"></a>

## FRundownServerMediaOutputSerialization::RunTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Tests/AvaRundownServerTests.cpp, строка 227 · function

```
bool FRundownServerMediaOutputSerialization::RunTest(const FString & Parameters)
```

AST · строки 227–250

```
229 Перебор — for (const UClass* const Class : TObjectRange<UClass>())
234   Объявляет — const bool bIsMediaOutputClass = Class->IsChildOf(UMediaOutput::StaticClass()) && Class != UMediaOutput::StaticClass();
235   Если (bIsMediaOutputClass)
237     Объявляет — const UMediaOutput* const MediaOutput = NewObject<UMediaOutput>(GetTransientPackage(), Class, NAME_None, RF_Transactional);
238     Объявляет — FString MediaOutputJson = FAvaRundownServerMediaOutputUtils::SerializeMediaOutput(MediaOutput);
240     Объявляет — const FString SaveName = FString::Printf(TEXT("%sSerializationTest_%s.json"), *FPaths::ProjectSavedDir(), *Class->GetName());
241     Вызывает UE_LOGF(LogAvaRundownServerTests, Display, "Serializing Media Output \"%ls\" to \"%ls\"", *Class->GetName(), *SaveName)
243     Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileWriter(*SaveName));
244     Операция — *Archive << MediaOutputJson
246     Вызывает Archive->Close()
249 Возвращает true
```

<a id="sym-841266"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaMediaEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-841267"></a>

## IAvaMediaEditorModule::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 27 · function

```
bool IAvaMediaEditorModule::IsLoaded()
```

AST · строки 27–30

```
29 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-841268"></a>

## IAvaMediaEditorModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 32 · function

```
IAvaMediaEditorModule & IAvaMediaEditorModule::Get()
```

Границы Ctags · строки 32–35

```
34 Возвращает FModuleManager::LoadModuleChecked<IAvaMediaEditorModule>(ModuleName)
```

<a id="sym-841269"></a>

## IAvaMediaEditorModule::GetRundownPageMenuName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 38 · function

```
FName IAvaMediaEditorModule::GetRundownPageMenuName()
```

Возвращает результат TEXT с аргументами "AvaRundownPageContextMenu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает TEXT("AvaRundownPageContextMenu")
```

<a id="sym-841270"></a>

## IAvaMediaEditorModule::GetToolbarBroadcastButtonIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 43 · prototype

```
FSlateIcon IAvaMediaEditorModule::GetToolbarBroadcastButtonIcon() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841271"></a>

## IAvaMediaEditorModule::GetBroadcastToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 46 · prototype

```
TSharedPtr<FExtensibilityManager> IAvaMediaEditorModule::GetBroadcastToolBarExtensibilityManager()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841272"></a>

## IAvaMediaEditorModule::GetPlaybackToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 49 · prototype

```
TSharedPtr<FExtensibilityManager> IAvaMediaEditorModule::GetPlaybackToolBarExtensibilityManager()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841273"></a>

## IAvaMediaEditorModule::GetRundownToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 52 · prototype

```
TSharedPtr<FExtensibilityManager> IAvaMediaEditorModule::GetRundownToolBarExtensibilityManager()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841274"></a>

## IAvaMediaEditorModule::GetRundownMenuExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 58 · prototype

```
TSharedPtr<FExtensibilityManager> IAvaMediaEditorModule::GetRundownMenuExtensibilityManager()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841275"></a>

## IAvaMediaEditorModule::CanFilterSupportComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 67 · prototype

```
bool IAvaMediaEditorModule::CanFilterSupportComparisonOperation(const FName & InFilterKey,ETextFilterComparisonOperation InOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841276"></a>

## IAvaMediaEditorModule::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 76 · prototype

```
bool IAvaMediaEditorModule::FilterExpression(const FName & InFilterKey,const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841277"></a>

## IAvaMediaEditorModule::GetSimpleSuggestions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 83 · prototype

```
TArray<TSharedPtr<IAvaRundownFilterSuggestionFactory>> IAvaMediaEditorModule::GetSimpleSuggestions(EAvaRundownSearchListType InSuggestionType) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841278"></a>

## IAvaMediaEditorModule::GetComplexSuggestions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/IAvaMediaEditorModule.h, строка 90 · prototype

```
TArray<TSharedPtr<IAvaRundownFilterSuggestionFactory>> IAvaMediaEditorModule::GetComplexSuggestions(EAvaRundownSearchListType InSuggestionType) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-841279"></a>

## FAvaRundownEditor::FAvaRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 20 · prototype

```
FAvaRundownEditor::FAvaRundownEditor()
```

[Разбор связанной реализации](symbols-0840.md#sym-839702)

<a id="sym-841280"></a>

## FAvaRundownEditor::InitRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 24 · prototype

```
void FAvaRundownEditor::InitRundownEditor(const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0840.md#sym-839704)

<a id="sym-841281"></a>

## FAvaRundownEditor::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 27 · prototype

```
FName FAvaRundownEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839752)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-841282"></a>

## FAvaRundownEditor::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 28 · prototype

```
FText FAvaRundownEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839753)

<a id="sym-841283"></a>

## FAvaRundownEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 29 · prototype

```
FString FAvaRundownEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839754)

<a id="sym-841284"></a>

## FAvaRundownEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 30 · prototype

```
FLinearColor FAvaRundownEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839755)

<a id="sym-841285"></a>

## FAvaRundownEditor::OnRequestClose

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 34 · prototype

```
bool FAvaRundownEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0840.md#sym-839756)

Комментарий исходника

```
~ Begin FAssetEditorToolkit
```

<a id="sym-841286"></a>

## FAvaRundownEditor::MakeReadPageWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 37 · prototype

```
TSharedRef<SWidget> FAvaRundownEditor::MakeReadPageWidget()
```

[Разбор связанной реализации](symbols-0840.md#sym-839757)

<a id="sym-841287"></a>

## FAvaRundownEditor::ExtendToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 39 · prototype

```
void FAvaRundownEditor::ExtendToolBar(TSharedPtr<FExtender> InExtender)
```

[Разбор связанной реализации](symbols-0840.md#sym-839758)

<a id="sym-841288"></a>

## FAvaRundownEditor::FillPageToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 40 · prototype

```
void FAvaRundownEditor::FillPageToolBar(FToolBarBuilder & OutToolBarBuilder)
```

[Разбор связанной реализации](symbols-0840.md#sym-839759)

<a id="sym-841289"></a>

## FAvaRundownEditor::IsRundownValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 42 · function

```
bool FAvaRundownEditor::IsRundownValid() const
```

Возвращает результат AvaRundown.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает AvaRundown.IsValid()
```

<a id="sym-841290"></a>

## FAvaRundownEditor::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 43 · prototype

```
UAvaRundown * FAvaRundownEditor::GetRundown() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839766)

<a id="sym-841291"></a>

## FAvaRundownEditor::BeginModify

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 46 · prototype

```
void FAvaRundownEditor::BeginModify()
```

[Разбор связанной реализации](symbols-0840.md#sym-839767)

Комментарий исходника

```
Begin transaction buffer, but don't mark as dirty yet.
```

<a id="sym-841292"></a>

## FAvaRundownEditor::MarkAsModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 49 · prototype

```
void FAvaRundownEditor::MarkAsModified()
```

[Разбор связанной реализации](symbols-0840.md#sym-839768)

Комментарий исходника

```
Mark the rundown as dirty.
```

<a id="sym-841293"></a>

## FAvaRundownEditor::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 51 · prototype

```
FAvaRundownEditor::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPageEvent,const TArray<int32> &,UE::AvaRundown::EPageEvent)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPageEvent,const TArray<int32> &,UE::AvaRundown::EPageEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-841294"></a>

## FAvaRundownEditor::GetOnPageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 52 · function

```
FOnPageEvent & FAvaRundownEditor::GetOnPageEvent()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnPageEvent
```

<a id="sym-841295"></a>

## FAvaRundownEditor::IsKeyRelevant

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 54 · prototype

```
bool FAvaRundownEditor::IsKeyRelevant(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839705)

<a id="sym-841296"></a>

## FAvaRundownEditor::HandleKeyDownEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 55 · prototype

```
bool FAvaRundownEditor::HandleKeyDownEvent(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0840.md#sym-839706)

<a id="sym-841297"></a>

## FAvaRundownEditor::GetTemplateListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 57 · prototype

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetTemplateListWidget() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839708)

<a id="sym-841298"></a>

## FAvaRundownEditor::GetInstanceListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 58 · prototype

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetInstanceListWidget() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839709)

<a id="sym-841299"></a>

## FAvaRundownEditor::GetListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 59 · prototype

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetListWidget(const FAvaRundownPageListReference & InPageListReference) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839710)

<a id="sym-841300"></a>

## FAvaRundownEditor::GetListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 60 · prototype

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetListWidget(const FName & InTabId) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839711)

<a id="sym-841301"></a>

## FAvaRundownEditor::GetActiveListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 63 · prototype

```
TSharedPtr<SAvaRundownInstancedPageList> FAvaRundownEditor::GetActiveListWidget() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839712)

Комментарий исходника

```
Returns the currently active Instanced Page List.
```

<a id="sym-841302"></a>

## FAvaRundownEditor::GetFocusedListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 66 · prototype

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetFocusedListWidget() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839713)

Комментарий исходника

```
Returns the currently focused Page List, including templates, instances or views.
```

<a id="sym-841303"></a>

## FAvaRundownEditor::GetFirstSelectedPageOnActiveSubListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 68 · prototype

```
int32 FAvaRundownEditor::GetFirstSelectedPageOnActiveSubListWidget() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839714)

<a id="sym-841304"></a>

## FAvaRundownEditor::GetSelectedPagesOnActiveSubListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 69 · prototype

```
TConstArrayView<int32> FAvaRundownEditor::GetSelectedPagesOnActiveSubListWidget() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839715)

<a id="sym-841305"></a>

## FAvaRundownEditor::GetSelectedPagesOnFocusedWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 70 · prototype

```
TConstArrayView<int32> FAvaRundownEditor::GetSelectedPagesOnFocusedWidget() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839716)

<a id="sym-841306"></a>

## FAvaRundownEditor::CanAddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 72 · prototype

```
bool FAvaRundownEditor::CanAddTemplate() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839717)

<a id="sym-841307"></a>

## FAvaRundownEditor::AddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 73 · prototype

```
void FAvaRundownEditor::AddTemplate()
```

[Разбор связанной реализации](symbols-0840.md#sym-839718)

<a id="sym-841308"></a>

## FAvaRundownEditor::CanPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 75 · prototype

```
bool FAvaRundownEditor::CanPlaySelectedPage() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839719)

<a id="sym-841309"></a>

## FAvaRundownEditor::PlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 76 · prototype

```
void FAvaRundownEditor::PlaySelectedPage()
```

[Разбор связанной реализации](symbols-0840.md#sym-839720)

<a id="sym-841310"></a>

## FAvaRundownEditor::CanUpdateValuesOnSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 78 · prototype

```
bool FAvaRundownEditor::CanUpdateValuesOnSelectedPage() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839721)

<a id="sym-841311"></a>

## FAvaRundownEditor::UpdateValuesOnSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 79 · prototype

```
void FAvaRundownEditor::UpdateValuesOnSelectedPage()
```

[Разбор связанной реализации](symbols-0840.md#sym-839722)

<a id="sym-841312"></a>

## FAvaRundownEditor::CanStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 81 · prototype

```
bool FAvaRundownEditor::CanStopSelectedPage(bool bInForce) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839723)

<a id="sym-841313"></a>

## FAvaRundownEditor::StopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 82 · prototype

```
void FAvaRundownEditor::StopSelectedPage(bool bInForce)
```

[Разбор связанной реализации](symbols-0840.md#sym-839724)

<a id="sym-841314"></a>

## FAvaRundownEditor::CanContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 84 · prototype

```
bool FAvaRundownEditor::CanContinueSelectedPage() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839725)

<a id="sym-841315"></a>

## FAvaRundownEditor::ContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 85 · prototype

```
void FAvaRundownEditor::ContinueSelectedPage()
```

[Разбор связанной реализации](symbols-0840.md#sym-839726)

<a id="sym-841316"></a>

## FAvaRundownEditor::CanPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 87 · prototype

```
bool FAvaRundownEditor::CanPlayNextPage() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839727)

<a id="sym-841317"></a>

## FAvaRundownEditor::PlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 88 · prototype

```
void FAvaRundownEditor::PlayNextPage()
```

[Разбор связанной реализации](symbols-0840.md#sym-839728)

<a id="sym-841318"></a>

## FAvaRundownEditor::CanLoadAllPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 91 · prototype

```
bool FAvaRundownEditor::CanLoadAllPages() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839729)

Комментарий исходника

```
Returns true if there's at least 1 page in the active page list that can be loaded
```

<a id="sym-841319"></a>

## FAvaRundownEditor::LoadAllPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 93 · prototype

```
void FAvaRundownEditor::LoadAllPages()
```

[Разбор связанной реализации](symbols-0840.md#sym-839730)

Комментарий исходника

```
Requests load all the pages in this page list that can play
```

<a id="sym-841320"></a>

## FAvaRundownEditor::CanLoadNextPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 96 · prototype

```
bool FAvaRundownEditor::CanLoadNextPages() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839731)

Комментарий исходника

```
Returns true if there's at least 1 page in from the next pages in active page list that can be loaded
```

<a id="sym-841321"></a>

## FAvaRundownEditor::LoadNextPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 98 · prototype

```
void FAvaRundownEditor::LoadNextPages()
```

[Разбор связанной реализации](symbols-0840.md#sym-839732)

Комментарий исходника

```
Requests load the next pages that can play
```

<a id="sym-841322"></a>

## FAvaRundownEditor::CanLoadSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 101 · prototype

```
bool FAvaRundownEditor::CanLoadSelectedPages() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839733)

Комментарий исходника

```
Returns true if there's at least 1 page from the list of selected pages in active page list that can be loaded
```

<a id="sym-841323"></a>

## FAvaRundownEditor::LoadSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 103 · prototype

```
void FAvaRundownEditor::LoadSelectedPages()
```

[Разбор связанной реализации](symbols-0840.md#sym-839734)

Комментарий исходника

```
Requests load the selected pages that can play
```

<a id="sym-841324"></a>

## FAvaRundownEditor::CanPreviewPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 105 · prototype

```
bool FAvaRundownEditor::CanPreviewPlaySelectedPage() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839735)

<a id="sym-841325"></a>

## FAvaRundownEditor::PreviewPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 106 · prototype

```
void FAvaRundownEditor::PreviewPlaySelectedPage(bool bInToMark)
```

[Разбор связанной реализации](symbols-0840.md#sym-839736)

<a id="sym-841326"></a>

## FAvaRundownEditor::CanPreviewContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 108 · prototype

```
bool FAvaRundownEditor::CanPreviewContinueSelectedPage() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839739)

<a id="sym-841327"></a>

## FAvaRundownEditor::PreviewContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 109 · prototype

```
void FAvaRundownEditor::PreviewContinueSelectedPage()
```

[Разбор связанной реализации](symbols-0840.md#sym-839740)

<a id="sym-841328"></a>

## FAvaRundownEditor::CanPreviewStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 111 · prototype

```
bool FAvaRundownEditor::CanPreviewStopSelectedPage(bool bInForce) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839737)

<a id="sym-841329"></a>

## FAvaRundownEditor::PreviewStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 112 · prototype

```
void FAvaRundownEditor::PreviewStopSelectedPage(bool bInForce)
```

[Разбор связанной реализации](symbols-0840.md#sym-839738)

<a id="sym-841330"></a>

## FAvaRundownEditor::CanPreviewPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 114 · prototype

```
bool FAvaRundownEditor::CanPreviewPlayNextPage() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839741)

<a id="sym-841331"></a>

## FAvaRundownEditor::PreviewPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 115 · prototype

```
void FAvaRundownEditor::PreviewPlayNextPage()
```

[Разбор связанной реализации](symbols-0840.md#sym-839742)

<a id="sym-841332"></a>

## FAvaRundownEditor::CanTakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 117 · prototype

```
bool FAvaRundownEditor::CanTakeToProgram() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839743)

<a id="sym-841333"></a>

## FAvaRundownEditor::TakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 118 · prototype

```
void FAvaRundownEditor::TakeToProgram() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839744)

<a id="sym-841334"></a>

## FAvaRundownEditor::CanCreateInstancesFromSelectedTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 120 · prototype

```
bool FAvaRundownEditor::CanCreateInstancesFromSelectedTemplates() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839745)

<a id="sym-841335"></a>

## FAvaRundownEditor::CreateInstancesFromSelectedTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 121 · prototype

```
void FAvaRundownEditor::CreateInstancesFromSelectedTemplates()
```

[Разбор связанной реализации](symbols-0840.md#sym-839746)

<a id="sym-841336"></a>

## FAvaRundownEditor::CanRemoveSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 123 · prototype

```
bool FAvaRundownEditor::CanRemoveSelectedPages() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839747)

<a id="sym-841337"></a>

## FAvaRundownEditor::RemoveSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 124 · prototype

```
void FAvaRundownEditor::RemoveSelectedPages()
```

[Разбор связанной реализации](symbols-0840.md#sym-839748)

<a id="sym-841338"></a>

## FAvaRundownEditor::RefreshSubListTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 126 · prototype

```
void FAvaRundownEditor::RefreshSubListTabs()
```

[Разбор связанной реализации](symbols-0840.md#sym-839749)

<a id="sym-841339"></a>

## FAvaRundownEditor::RequestCloseDocumentTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 128 · prototype

```
bool FAvaRundownEditor::RequestCloseDocumentTab(const FName & InDocumentTabId)
```

[Разбор связанной реализации](symbols-0840.md#sym-839750)

<a id="sym-841340"></a>

## FAvaRundownEditor::UnregisterDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 130 · prototype

```
void FAvaRundownEditor::UnregisterDocumentTabFactory(const FName & InDocumentTabId)
```

[Разбор связанной реализации](symbols-0840.md#sym-839751)

<a id="sym-841341"></a>

## FAvaRundownEditor::RegisterApplicationModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 133 · prototype

```
void FAvaRundownEditor::RegisterApplicationModes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839775)

<a id="sym-841342"></a>

## FAvaRundownEditor::CreateRundownCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 135 · prototype

```
void FAvaRundownEditor::CreateRundownCommands()
```

[Разбор связанной реализации](symbols-0840.md#sym-839776)

<a id="sym-841343"></a>

## FAvaRundownEditor::GetCurrentProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 137 · prototype

```
FText FAvaRundownEditor::GetCurrentProfileName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839777)

<a id="sym-841344"></a>

## FAvaRundownEditor::MakeProfileComboButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 139 · prototype

```
TSharedRef<SWidget> FAvaRundownEditor::MakeProfileComboButton()
```

[Разбор связанной реализации](symbols-0840.md#sym-839778)

<a id="sym-841345"></a>

## FAvaRundownEditor::StartAutoPlayCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 141 · prototype

```
void FAvaRundownEditor::StartAutoPlayCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0840.md#sym-839780)

<a id="sym-841346"></a>

## FAvaRundownEditor::StopAutoPlayCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 142 · prototype

```
void FAvaRundownEditor::StopAutoPlayCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0840.md#sym-839781)

<a id="sym-841347"></a>

## FAvaRundownEditor::CancelAutoPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 143 · prototype

```
void FAvaRundownEditor::CancelAutoPlay()
```

[Разбор связанной реализации](symbols-0840.md#sym-839782)

<a id="sym-841348"></a>

## FAvaRundownEditor::LoadPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 145 · prototype

```
void FAvaRundownEditor::LoadPageCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0840.md#sym-839784)

<a id="sym-841349"></a>

## FAvaRundownEditor::UnloadPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 146 · prototype

```
void FAvaRundownEditor::UnloadPageCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0840.md#sym-839786)

<a id="sym-841350"></a>

## FAvaRundownEditor::PlayPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 147 · prototype

```
void FAvaRundownEditor::PlayPageCommand(const TArray<FString> & InArgs,EAvaRundownPagePlayType InPlayType)
```

[Разбор связанной реализации](symbols-0840.md#sym-839788)

<a id="sym-841351"></a>

## FAvaRundownEditor::ContinuePageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 148 · prototype

```
void FAvaRundownEditor::ContinuePageCommand(const TArray<FString> & InArgs,bool bInPreview)
```

[Разбор связанной реализации](symbols-0840.md#sym-839789)

<a id="sym-841352"></a>

## FAvaRundownEditor::PlayNextPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 149 · prototype

```
void FAvaRundownEditor::PlayNextPageCommand(const TArray<FString> & InArgs,bool bInPreview)
```

[Разбор связанной реализации](symbols-0840.md#sym-839790)

<a id="sym-841353"></a>

## FAvaRundownEditor::StopPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 150 · prototype

```
void FAvaRundownEditor::StopPageCommand(const TArray<FString> & InArgs,bool bInPreview,bool bInForce)
```

[Разбор связанной реализации](symbols-0840.md#sym-839791)

<a id="sym-841354"></a>

## FAvaRundownEditor::StopLayersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 151 · prototype

```
void FAvaRundownEditor::StopLayersCommand(const TArray<FString> & InArgs,bool bInPreview,bool bInForce)
```

[Разбор связанной реализации](symbols-0840.md#sym-839792)

<a id="sym-841355"></a>

## FAvaRundownEditor::TakeToProgramCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 152 · prototype

```
void FAvaRundownEditor::TakeToProgramCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0840.md#sym-839795)

<a id="sym-841356"></a>

## FAvaRundownEditor::StopPageTransitionCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 153 · prototype

```
void FAvaRundownEditor::StopPageTransitionCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0840.md#sym-839796)

<a id="sym-841357"></a>

## FAvaRundownEditor::StartChannelCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 154 · prototype

```
void FAvaRundownEditor::StartChannelCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0840.md#sym-839797)

<a id="sym-841358"></a>

## FAvaRundownEditor::StopChannelCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 155 · prototype

```
void FAvaRundownEditor::StopChannelCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0840.md#sym-839798)

<a id="sym-841359"></a>

## FAvaRundownEditor::ArgumentsToPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 157 · prototype

```
TArray<int32> FAvaRundownEditor::ArgumentsToPageIds(const TArray<FString> & InArgs,bool bInPreview,FString & OutErrors) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839799)

<a id="sym-841360"></a>

## FAvaRundownEditor::GetBindableMacroCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 161 · prototype

```
const FBindableMacroCommands & FAvaRundownEditor::GetBindableMacroCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-841361"></a>

## FAvaRundownEditor::FAutoPlayTicker::FAutoPlayTicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 180 · prototype

```
FAvaRundownEditor::FAutoPlayTicker::FAutoPlayTicker(TWeakPtr<FAvaRundownEditor> InRundownEditorWeak,double InPlayInterval)
```

[Разбор связанной реализации](symbols-0840.md#sym-839818)

<a id="sym-841362"></a>

## FAvaRundownEditor::FAutoPlayTicker::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 183 · prototype

```
void FAvaRundownEditor::FAutoPlayTicker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0840.md#sym-839819)

Комментарий исходника

```
~ Begin FTickableEditorObject
```

<a id="sym-841363"></a>

## FAvaRundownEditor::FAutoPlayTicker::GetTickableTickType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 184 · function

```
ETickableTickType FAvaRundownEditor::FAutoPlayTicker::GetTickableTickType() const
```

AST · строки 184–184

```
184 Возвращает ETickableTickType::Always
```

<a id="sym-841364"></a>

## FAvaRundownEditor::FAutoPlayTicker::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 185 · prototype

```
TStatId FAvaRundownEditor::FAutoPlayTicker::GetStatId() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839820)

<a id="sym-841365"></a>

## FAvaRundownEditor::CreateSubListTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 190 · prototype

```
TSharedPtr<SDockTab> FAvaRundownEditor::CreateSubListTab(const FAvaRundownPageListReference & InSubListReference)
```

[Разбор связанной реализации](symbols-0840.md#sym-839773)

<a id="sym-841366"></a>

## FAvaRundownEditor::RefreshSubListTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 192 · prototype

```
void FAvaRundownEditor::RefreshSubListTab(const FAvaRundownPageListReference & InSubListReference,bool bInSetActive=false)
```

[Разбор связанной реализации](symbols-0840.md#sym-839774)

<a id="sym-841367"></a>

## FAvaRundownEditor::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 194 · prototype

```
void FAvaRundownEditor::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

[Разбор связанной реализации](symbols-0840.md#sym-839769)

<a id="sym-841368"></a>

## FAvaRundownEditor::OnActiveListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 195 · prototype

```
void FAvaRundownEditor::OnActiveListChanged()
```

[Разбор связанной реализации](symbols-0840.md#sym-839770)

<a id="sym-841369"></a>

## FAvaRundownEditor::HandleOnPagePlayerAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 196 · prototype

```
void FAvaRundownEditor::HandleOnPagePlayerAdded(UAvaRundown * InRundown,UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0840.md#sym-839771)

<a id="sym-841370"></a>

## FAvaRundownEditor::OnCanClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/AvaRundownEditor.h, строка 197 · prototype

```
void FAvaRundownEditor::OnCanClosePlaybackContext(const UAvaRundown * InRundown,bool & bOutResult) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839772)

<a id="sym-841371"></a>

## UAvaRundownPageContext::GetRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPageContext.h, строка 21 · function

```
TSharedPtr<FAvaRundownEditor> UAvaRundownPageContext::GetRundownEditor() const
```

Возвращает результат RundownEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает RundownEditorWeak.Pin()
```

<a id="sym-841372"></a>

## UAvaRundownPageContext::GetPageListReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPageContext.h, строка 26 · function

```
const FAvaRundownPageListReference & UAvaRundownPageContext::GetPageListReference() const
```

Границы Ctags · строки 26–29

```
28 Возвращает PageListReference
```

<a id="sym-841373"></a>

## UAvaRundownPageControllerContext::InitContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPageControllerContext.h, строка 20 · function

```
void UAvaRundownPageControllerContext::InitContext(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak,const int32 InRundownPageId,const TWeakPtr<SAvaRundownRCControllerPanel> & InControllerListWidgetWeak)
```

AST · строки 20–27

```
24 Записывает в RundownEditorWeak значение InRundownEditorWeak
25 Записывает в RundownPageId значение InRundownPageId
26 Записывает в ControllerListWidgetWeak значение InControllerListWidgetWeak
```

<a id="sym-841374"></a>

## UAvaRundownPageControllerContext::GetRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPageControllerContext.h, строка 29 · function

```
TSharedPtr<FAvaRundownEditor> UAvaRundownPageControllerContext::GetRundownEditor() const
```

Возвращает результат RundownEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает RundownEditorWeak.Pin()
```

<a id="sym-841375"></a>

## UAvaRundownPageControllerContext::GetRundownPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPageControllerContext.h, строка 34 · function

```
int32 UAvaRundownPageControllerContext::GetRundownPageId() const
```

AST · строки 34–37

```
36 Возвращает RundownPageId
```

<a id="sym-841376"></a>

## UAvaRundownPageControllerContext::GetControllerListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPageControllerContext.h, строка 39 · function

```
TSharedPtr<SAvaRundownRCControllerPanel> UAvaRundownPageControllerContext::GetControllerListWidget() const
```

Возвращает результат ControllerListWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает ControllerListWidgetWeak.Pin()
```

<a id="sym-841377"></a>

## UAvaRundownPagePropertyContext::InitContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPagePropertyContext.h, строка 20 · function

```
void UAvaRundownPagePropertyContext::InitContext(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak,const int32 InRundownPageId,const TWeakPtr<SAvaRundownPageRemoteControlProps> & InPropertyListWidgetWeak)
```

AST · строки 20–27

```
24 Записывает в RundownEditorWeak значение InRundownEditorWeak
25 Записывает в RundownPageId значение InRundownPageId
26 Записывает в PropertyListWidgetWeak значение InPropertyListWidgetWeak
```

<a id="sym-841378"></a>

## UAvaRundownPagePropertyContext::GetRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPagePropertyContext.h, строка 29 · function

```
TSharedPtr<FAvaRundownEditor> UAvaRundownPagePropertyContext::GetRundownEditor() const
```

Возвращает результат RundownEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает RundownEditorWeak.Pin()
```

<a id="sym-841379"></a>

## UAvaRundownPagePropertyContext::GetRundownPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPagePropertyContext.h, строка 34 · function

```
int32 UAvaRundownPagePropertyContext::GetRundownPageId() const
```

AST · строки 34–37

```
36 Возвращает RundownPageId
```

<a id="sym-841380"></a>

## UAvaRundownPagePropertyContext::GetPropertyListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Public/Rundown/Pages/AvaRundownPagePropertyContext.h, строка 39 · function

```
TSharedPtr<SAvaRundownPageRemoteControlProps> UAvaRundownPagePropertyContext::GetPropertyListWidget() const
```

Возвращает результат PropertyListWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает PropertyListWidgetWeak.Pin()
```

<a id="sym-841381"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaModifiersTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
General Motion Design unit test log
```

<a id="sym-841382"></a>

## FAvaModifierTestUtils::FAvaModifierTestUtils

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 23 · prototype

```
FAvaModifierTestUtils::FAvaModifierTestUtils(TSharedPtr<FAvaTestUtils> InTestUtils)
```

[Разбор связанной реализации](symbols-0842.md#sym-841957)

<a id="sym-841383"></a>

## FAvaModifierTestUtils::SpawnShapeActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 25 · prototype

```
AAvaShapeActor * FAvaModifierTestUtils::SpawnShapeActor()
```

[Разбор связанной реализации](symbols-0842.md#sym-841958)

<a id="sym-841384"></a>

## FAvaModifierTestUtils::SpawnTestDynamicMeshActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 26 · prototype

```
AAvaTestDynamicMeshActor * FAvaModifierTestUtils::SpawnTestDynamicMeshActor(FTransform InTransform=FTransform (FVector (0,0,0)))
```

[Разбор связанной реализации](symbols-0842.md#sym-841959)

<a id="sym-841385"></a>

## FAvaModifierTestUtils::SpawnTestStaticMeshActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 27 · prototype

```
AAvaTestStaticMeshActor * FAvaModifierTestUtils::SpawnTestStaticMeshActor()
```

[Разбор связанной реализации](symbols-0842.md#sym-841960)

<a id="sym-841386"></a>

## FAvaModifierTestUtils::SpawnTestDynamicMeshActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 28 · prototype

```
TArray<AAvaTestDynamicMeshActor * > FAvaModifierTestUtils::SpawnTestDynamicMeshActors(int32 InNumberOfActors,AAvaTestDynamicMeshActor * InParentActor=nullptr)
```

[Разбор связанной реализации](symbols-0842.md#sym-841961)

<a id="sym-841387"></a>

## FAvaModifierTestUtils::GetModifierName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 31 · prototype

```
FName FAvaModifierTestUtils::GetModifierName(TSubclassOf<UActorModifierCoreBase> InModifierClass)
```

[Разбор связанной реализации](symbols-0842.md#sym-841962)

<a id="sym-841388"></a>

## FAvaModifierTestUtils::GenerateModifierStackForActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 32 · prototype

```
UActorModifierCoreStack * FAvaModifierTestUtils::GenerateModifierStackForActor(AActor * InModifiedActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841963)

<a id="sym-841389"></a>

## FAvaModifierTestUtils::GenerateInsertOp

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 33 · prototype

```
FActorModifierCoreStackInsertOp FAvaModifierTestUtils::GenerateInsertOp(FName InModifierName)
```

[Разбор связанной реализации](symbols-0842.md#sym-841964)

<a id="sym-841390"></a>

## FAvaModifierTestUtils::LogMissingModifiers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaModifiersTestUtils.h, строка 35 · prototype

```
void FAvaModifierTestUtils::LogMissingModifiers(const TSet<FName> & InMissingModifiers)
```

[Разбор связанной реализации](symbols-0842.md#sym-841965)

<a id="sym-841391"></a>

## FAvaTestData::FAvaTestData

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Internal/Tests/Framework/AvaTestData.h, строка 11 · prototype

```
FAvaTestData::FAvaTestData()
```

[Разбор связанной реализации](symbols-0842.md#sym-841966)

<a id="sym-841392"></a>

## FAvaModifiersActorUtils::FindActorFromReferenceContainer

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersActorUtils.cpp, строка 19 · function

```
AActor * FAvaModifiersActorUtils::FindActorFromReferenceContainer(AActor * const InActor,const EActorModifierReferenceContainer InReferenceContainer,const bool bInIgnoreHiddenActors)
```

AST с фрагментами · строки 19–148

```
21 Если (InReferenceContainer == EActorModifierReferenceContainer::Other || !IsValid(InActor))
23   Возвращает nullptr
28 Объявляет — UWorld* const World = InActor->GetTypedOuter<UWorld>();
29 Если (!IsValid(World))
31   Возвращает nullptr
34 Объявляет — AActor* const ParentActor = InActor->GetAttachParentActor();
36 Объявляет — bool bIsOutlinerAttachedActors = false;
37 Объявляет — TArray<AActor*> AttachedActors;
39 Ветка препроцессора — #if WITH_EDITOR
40   Объявляет — UAvaOutlinerSubsystem* const OutlinerSubsystem = World->GetSubsystem<UAvaOutlinerSubsystem>();
41   Если (IsValid(OutlinerSubsystem))
43     Объявляет — TSharedPtr<IAvaOutliner> AvaOutliner = OutlinerSubsystem->GetOutliner();
44     Если (AvaOutliner.IsValid())
46       Записывает в bIsOutlinerAttachedActors значение true
47       Если (IsValid(ParentActor))
49         Записывает в AttachedActors значение FAvaOutlinerUtils::EditorOutlinerChildActors(AvaOutliner, ParentActor)
51       Иначе
53         Объявляет — TArray<FAvaOutlinerItemPtr> OutlinerRootChildren = AvaOutliner->GetTreeRoot()->GetChildren();
54         Объявляет — const bool bValidRootActors = FAvaOutlinerUtils::EditorOutlinerItemsToActors(OutlinerRootChildren, AttachedActors);
60 Если (!bIsOutlinerAttachedActors)
62   Если (const IAvaSceneInterface* SceneInterface = FAvaActorUtils::GetSceneInterfaceFromActor(InActor))
64     Объявляет — const FAvaSceneTree& SceneTree = SceneInterface->GetSceneTree();
66     Если (!IsValid(ParentActor))
68       Перебор — for (const int32 ChildId : SceneTree.GetRootNode().GetChildrenIndices())
70         Объявляет — const FAvaSceneItem* Item = SceneTree.GetItemAtIndex(ChildId);
71         Вызывает AttachedActors.Add(Item->Resolve<AActor>(World))
74     Иначе
76       Записывает в AttachedActors значение SceneTree.GetChildActors(ParentActor)
81 Если (AttachedActors.Num() == 0)
83   Возвращает nullptr
86 Если (bInIgnoreHiddenActors)
88   Цикл — for (int32 ChildIndex = AttachedActors.Num() - 1; ChildIndex >= 0; --ChildIndex)
90     Если (AttachedActors[ChildIndex]->IsHidden() #if WITH_EDITOR || AttachedActors[ChildIndex]->IsTemporarilyHiddenInEditor() #endif )
96       Вызывает AttachedActors.RemoveAt(ChildIndex)
101 Объявляет — int32 FromActorIndex = -1;
102 Если (!AttachedActors.Find(InActor, FromActorIndex))
104   Возвращает nullptr
107 Выбор ветви — switch (InReferenceContainer)
109   Ветка EActorModifierReferenceContainer::Previous
111     Объявляет — const int32 PreviousActorIndex = FromActorIndex - 1;
112     Если (!AttachedActors.IsValidIndex(PreviousActorIndex))
114       Возвращает ParentActor
116     Возвращает AttachedActors[PreviousActorIndex]
118   Ветка EActorModifierReferenceContainer::Next
120     Объявляет — const int32 NextActorIndex = FromActorIndex + 1;
121     Если (!AttachedActors.IsValidIndex(NextActorIndex))
123       Возвращает nullptr
125     Возвращает AttachedActors[NextActorIndex]
127   Ветка EActorModifierReferenceContainer::First
129     Если (!AttachedActors.IsValidIndex(0))
131       Возвращает nullptr
133     Возвращает AttachedActors[0] != InActor ? AttachedActors[0] : nullptr
135   Ветка EActorModifierReferenceContainer::Last
137     Объявляет — AActor* const LastChildActor = AttachedActors.Last();
138     Если (!IsValid(LastChildActor))
140       Возвращает nullptr
142     Возвращает LastChildActor != InActor ? LastChildActor : nullptr
144   Ветка default
144     Операция — ;
147 Возвращает nullptr
```

<a id="sym-841393"></a>

## FAvaModifiersActorUtils::GetReferenceActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersActorUtils.cpp, строка 150 · function

```
TArray<AActor * > FAvaModifiersActorUtils::GetReferenceActors(const FActorModifierSceneTreeActor * InTrackedActor)
```

AST с фрагментами · строки 150–201

```
152 Объявляет — TArray<AActor*> ReferenceActors;
154 Если (!InTrackedActor)
156   Возвращает ReferenceActors
159 Объявляет — AActor* LocalActor = InTrackedActor->GetLocalActor();
160 Если (!IsValid(LocalActor))
162   Возвращает ReferenceActors
165 Если (InTrackedActor->ReferenceContainer == EActorModifierReferenceContainer::Other)
167   Если (AActor* ReferenceActor = InTrackedActor->ReferenceActorWeak.Get())
169     Вызывает ReferenceActors.Add(ReferenceActor)
172   Возвращает ReferenceActors
175 Объявляет — AActor* ContextActor = LocalActor;
176 Цикл с условием — while (AActor* NewReferenceActor = FAvaModifiersActorUtils::FindActorFromReferenceContainer(ContextActor, InTrackedActor->ReferenceContainer, false))
179   Если (NewReferenceActor->GetAttachParentActor() != LocalActor->GetAttachParentActor())
181     Выходит из ближайшего цикла или switch — break;
184   Вызывает ReferenceActors.Add(NewReferenceActor)
185   Записывает в ContextActor значение NewReferenceActor
187   Если (InTrackedActor->bSkipHiddenActors && (NewReferenceActor->IsHidden() #if WITH_EDITOR || NewReferenceActor->IsTemporarilyHiddenInEditor() #endif ))
194     Переходит к следующей итерации — continue;
197   Выходит из ближайшего цикла или switch — break;
200 Возвращает ReferenceActors
```

<a id="sym-841394"></a>

## FAvaModifiersActorUtils::FindActorFromReferenceContainer

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersActorUtils.h, строка 20 · prototype

```
AActor * FAvaModifiersActorUtils::FindActorFromReferenceContainer(AActor * const InActor,const EActorModifierReferenceContainer InReferenceContainer,const bool bInIgnoreHiddenActors)
```

[Разбор связанной реализации](symbols-0842.md#sym-841392)

Комментарий исходника

```
Begin Outliner
```

<a id="sym-841395"></a>

## FAvaModifiersActorUtils::GetReferenceActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersActorUtils.h, строка 21 · prototype

```
TArray<AActor * > FAvaModifiersActorUtils::GetReferenceActors(const FActorModifierSceneTreeActor * InTrackedActor)
```

[Разбор связанной реализации](symbols-0842.md#sym-841393)

<a id="sym-841396"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaModifier)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-841397"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FAvalancheModifiersModule,AvalancheModifiers)
```

Границы Ctags · строки 14–19

```
18 Вызывает FActorModifierSceneTreeUpdateExtension::OnGetSceneTreeResolver().BindRaw(this, &FAvalancheModifiersModule::GetSceneTreeResolver)
```

<a id="sym-841398"></a>

## FAvalancheModifiersModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersModule.cpp, строка 21 · function

```
void FAvalancheModifiersModule::ShutdownModule()
```

AST · строки 21–24

```
23 Вызывает FActorModifierSceneTreeUpdateExtension::OnGetSceneTreeResolver().Unbind()
```

<a id="sym-841399"></a>

## FAvalancheModifiersModule::GetSceneTreeResolver

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersModule.cpp, строка 26 · function

```
TSharedPtr<IActorModifierSceneTreeCustomResolver> FAvalancheModifiersModule::GetSceneTreeResolver(ULevel * InLevel)
```

AST · строки 26–34

```
28 Если (IsValid(InLevel))
30   Возвращает MakeShared<FAvaModifiersSceneTreeResolver>(InLevel)
33 Возвращает nullptr
```

<a id="sym-841400"></a>

## FAvalancheModifiersModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersModule.h, строка 15 · prototype

```
void FAvalancheModifiersModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-841401"></a>

## FAvalancheModifiersModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersModule.h, строка 16 · prototype

```
void FAvalancheModifiersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0842.md#sym-841398)

<a id="sym-841402"></a>

## FAvalancheModifiersModule::GetSceneTreeResolver

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersModule.h, строка 20 · prototype

```
TSharedPtr<IActorModifierSceneTreeCustomResolver> FAvalancheModifiersModule::GetSceneTreeResolver(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0842.md#sym-841399)

<a id="sym-841403"></a>

## FAvaModifiersParametricMaterial::FAvaModifiersParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersParametricMaterial.cpp, строка 8 · function

```
FAvaModifiersParametricMaterial::FAvaModifiersParametricMaterial()
```

AST · строки 8–17

```
10 Записывает в DefaultMaterial значение nullptr
11 Записывает в InstanceMaterial значение nullptr
13 Записывает в MaskColor значение FLinearColor::Red
15 Объявляет — static UMaterial* LoadedMaterial = LoadResource();
16 Записывает в DefaultMaterial значение LoadedMaterial
```

<a id="sym-841404"></a>

## FAvaModifiersParametricMaterial::GetDefaultMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersParametricMaterial.cpp, строка 19 · function

```
UMaterial * FAvaModifiersParametricMaterial::GetDefaultMaterial() const
```

AST · строки 19–22

```
21 Возвращает DefaultMaterial
```

<a id="sym-841405"></a>

## FAvaModifiersParametricMaterial::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersParametricMaterial.cpp, строка 24 · function

```
UMaterialInstanceDynamic * FAvaModifiersParametricMaterial::GetMaterial() const
```

AST · строки 24–27

```
26 Возвращает InstanceMaterial
```

<a id="sym-841406"></a>

## FAvaModifiersParametricMaterial::ApplyChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersParametricMaterial.cpp, строка 29 · function

```
void FAvaModifiersParametricMaterial::ApplyChanges(UObject * Outer)
```

AST · строки 29–33

```
31 Вызывает EnsureCurrentMaterial(Outer)
32 Вызывает ApplyParams()
```

<a id="sym-841407"></a>

## FAvaModifiersParametricMaterial::ApplyParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersParametricMaterial.cpp, строка 35 · function

```
void FAvaModifiersParametricMaterial::ApplyParams() const
```

AST · строки 35–44

```
37 Если (!InstanceMaterial)
39   Завершает вызов без значения
42 Вызывает InstanceMaterial->SetVectorParameterValue(TEXT("MaskColor"), MaskColor)
43 Вызывает InstanceMaterial->SetScalarParameterValue(TEXT("GlobalOpacity"), MaskColor.A)
```

<a id="sym-841408"></a>

## FAvaModifiersParametricMaterial::CreateAndApply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersParametricMaterial.cpp, строка 46 · function

```
void FAvaModifiersParametricMaterial::CreateAndApply(UObject * Outer)
```

AST · строки 46–50

```
48 Записывает в InstanceMaterial значение UMaterialInstanceDynamic::Create(GetDefaultMaterial(),Outer)
49 Вызывает ApplyParams()
```

<a id="sym-841409"></a>

## FAvaModifiersParametricMaterial::EnsureCurrentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersParametricMaterial.cpp, строка 52 · function

```
void FAvaModifiersParametricMaterial::EnsureCurrentMaterial(UObject * Outer)
```

AST · строки 52–58

```
54 Если (GetMaterial() == nullptr)
56   Вызывает CreateAndApply(Outer)
```

<a id="sym-841410"></a>

## FAvaModifiersParametricMaterial::LoadResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersParametricMaterial.cpp, строка 60 · function

```
UMaterial * FAvaModifiersParametricMaterial::LoadResource() const
```

AST · строки 60–72

```
63 Объявляет — static const FString AssetPath = TEXT("/Script/Engine.Material'/Avalanche/ToolboxResources/M_Toolbox_Mask.M_Toolbox_Mask'");
65 Объявляет — UMaterial* LoadedMaterial = FindObject<UMaterial>(nullptr, *AssetPath);
66 Если (!LoadedMaterial)
68   Записывает в LoadedMaterial значение LoadObject<UMaterial>(nullptr, *AssetPath)
71 Возвращает LoadedMaterial
```

<a id="sym-841411"></a>

## FAvaModifierPreviewPlane::FAvaModifierPreviewPlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersPreviewPlane.cpp, строка 12 · function

```
FAvaModifierPreviewPlane::FAvaModifierPreviewPlane()
```

AST · строки 12–16

```
14 Объявляет — static UStaticMesh* PreviewMesh = LoadPreviewResource();
15 Записывает в PreviewStaticMesh значение PreviewMesh
```

<a id="sym-841412"></a>

## FAvaModifierPreviewPlane::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersPreviewPlane.cpp, строка 18 · function

```
void FAvaModifierPreviewPlane::Create(USceneComponent * InActorComponent)
```

AST · строки 18–46

```
20 Если (PreviewComponent || !PreviewStaticMesh || !InActorComponent || !InActorComponent->GetOwner())
25   Завершает вызов без значения
28 Объявляет — AActor* Actor = InActorComponent->GetOwner();
30 Записывает в PreviewComponent значение NewObject<UStaticMeshComponent>(Actor)
31 Вызывает PreviewComponent->OnComponentCreated()
32 Вызывает PreviewComponent->SetupAttachment(InActorComponent)
33 Вызывает PreviewComponent->RegisterComponent()
35 Вызывает PreviewComponent->SetHiddenInGame(true)
36 Вызывает PreviewComponent->SetBoundsScale(UE_KINDA_SMALL_NUMBER)
37 Записывает в PreviewComponent->Bounds значение FBox(ForceInitToZero)
39 Ветка препроцессора — #if WITH_EDITOR
40   Вызывает PreviewComponent->SetIsVisualizationComponent(true)
43 Записывает в PreviewDynMaterial.MaskColor значение FLinearColor(0, 1, 0, 0.2f)
44 Вызывает PreviewDynMaterial.ApplyChanges()
45 Вызывает PreviewComponent->SetMaterial(0, PreviewDynMaterial.GetMaterial())
```

<a id="sym-841413"></a>

## FAvaModifierPreviewPlane::Destroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersPreviewPlane.cpp, строка 48 · function

```
void FAvaModifierPreviewPlane::Destroy()
```

AST · строки 48–57

```
50 Если (!PreviewComponent)
52   Завершает вызов без значения
55 Вызывает PreviewComponent->DestroyComponent()
56 Записывает в PreviewComponent значение nullptr
```

<a id="sym-841414"></a>

## FAvaModifierPreviewPlane::Show

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersPreviewPlane.cpp, строка 59 · function

```
void FAvaModifierPreviewPlane::Show() const
```

AST · строки 59–68

```
61 Если (!PreviewComponent)
63   Завершает вызов без значения
66 Вызывает PreviewComponent->SetStaticMesh(PreviewStaticMesh)
67 Вызывает PreviewComponent->SetVisibility(true, false)
```

<a id="sym-841415"></a>

## FAvaModifierPreviewPlane::Hide

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersPreviewPlane.cpp, строка 70 · function

```
void FAvaModifierPreviewPlane::Hide() const
```

AST · строки 70–79

```
72 Если (!PreviewComponent)
74   Завершает вызов без значения
77 Вызывает PreviewComponent->SetVisibility(false, false)
78 Вызывает PreviewComponent->SetStaticMesh(nullptr)
```

<a id="sym-841416"></a>

## FAvaModifierPreviewPlane::Update

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersPreviewPlane.cpp, строка 81 · function

```
void FAvaModifierPreviewPlane::Update(const FTransform & InRelativeTransform) const
```

AST · строки 81–92

```
83 Если (!PreviewComponent)
85   Завершает вызов без значения
88 Вызывает PreviewComponent->SetMaterial(0, PreviewDynMaterial.GetMaterial())
89 Вызывает PreviewComponent->SetWorldScale3D(InRelativeTransform.GetScale3D())
90 Вызывает PreviewComponent->SetRelativeLocation(InRelativeTransform.GetLocation())
91 Вызывает PreviewComponent->SetRelativeRotation(InRelativeTransform.GetRotation())
```

<a id="sym-841417"></a>

## FAvaModifierPreviewPlane::LoadPreviewResource

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersPreviewPlane.cpp, строка 94 · function

```
UStaticMesh * FAvaModifierPreviewPlane::LoadPreviewResource() const
```

AST · строки 94–106

```
97 Объявляет — static const FString AssetPath = TEXT("/Script/Engine.StaticMesh'/Avalanche/EditorResources/SM_TwoSidedPlane.SM_TwoSidedPlane'");
99 Объявляет — UStaticMesh* LoadedMesh = FindObject<UStaticMesh>(nullptr, *AssetPath);
100 Если (!LoadedMesh)
102   Записывает в LoadedMesh значение LoadObject<UStaticMesh>(nullptr, *AssetPath)
105 Возвращает LoadedMesh
```

<a id="sym-841418"></a>

## FAvaModifiersSceneTreeResolver::FAvaModifiersSceneTreeResolver

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersSceneTreeResolver.h, строка 24 · function

```
FAvaModifiersSceneTreeResolver::FAvaModifiersSceneTreeResolver(ULevel * InLevel)
```

AST · строки 24–26

```
25 Инициализирует — : LevelWeak(InLevel)
26 Пустое тело функции.
```

<a id="sym-841419"></a>

## FAvaModifiersSceneTreeResolver::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersSceneTreeResolver.h, строка 28 · function

```
void FAvaModifiersSceneTreeResolver::Activate()
```

AST · строки 28–60

```
30 Ветка препроцессора — #if WITH_EDITOR
31   Объявляет — const ULevel* Level = LevelWeak.Get();
33   Если (!Level)
35     Завершает вызов без значения
38   Объявляет — const UWorld* World = Level->GetWorld();
40   Если (!World)
42     Завершает вызов без значения
45   Если (UAvaOutlinerSubsystem* const OutlinerSubsystem = World->GetSubsystem<UAvaOutlinerSubsystem>())
47     Объявляет — UAvaOutlinerSubsystem::FActorHierarchyChanged& ActorHierarchyChanged = OutlinerSubsystem->OnActorHierarchyChanged();
49     Вызывает ActorHierarchyChanged.RemoveAll(this)
50     Вызывает ActorHierarchyChanged.AddSP(this, &FAvaModifiersSceneTreeResolver::OnOutlinerHierarchyChanged)
52     Если (const TSharedPtr<IAvaOutliner> Outliner = OutlinerSubsystem->GetOutliner())
54       Объявляет — IAvaOutliner::FOnOutlinerLoaded& OnOutlinerLoaded = Outliner->GetOnOutlinerLoaded();
55       Вызывает OnOutlinerLoaded.RemoveAll(this)
56       Вызывает OnOutlinerLoaded.AddSP(this, &FAvaModifiersSceneTreeResolver::OnOutlinerLoaded)
```

<a id="sym-841420"></a>

## FAvaModifiersSceneTreeResolver::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersSceneTreeResolver.h, строка 62 · function

```
void FAvaModifiersSceneTreeResolver::Deactivate()
```

AST · строки 62–89

```
64 Ветка препроцессора — #if WITH_EDITOR
65   Объявляет — const ULevel* Level = LevelWeak.Get();
67   Если (!Level)
69     Завершает вызов без значения
72   Объявляет — const UWorld* World = Level->GetWorld();
74   Если (!World)
76     Завершает вызов без значения
79   Если (UAvaOutlinerSubsystem* const OutlinerSubsystem = World->GetSubsystem<UAvaOutlinerSubsystem>())
81     Вызывает OutlinerSubsystem->OnActorHierarchyChanged().RemoveAll(this)
83     Если (const TSharedPtr<IAvaOutliner> Outliner = OutlinerSubsystem->GetOutliner())
85       Вызывает Outliner->GetOnOutlinerLoaded().RemoveAll(this)
```

<a id="sym-841421"></a>

## FAvaModifiersSceneTreeResolver::GetDirectChildrenActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersSceneTreeResolver.h, строка 91 · function

```
bool FAvaModifiersSceneTreeResolver::GetDirectChildrenActor(AActor * InActor,TArray<AActor * > & OutActors) const
```

AST · строки 91–100

```
93 Если (const IAvaSceneInterface* SceneInterface = FAvaActorUtils::GetSceneInterfaceFromActor(InActor))
95   Объявляет — const FAvaSceneTree& SceneTree = SceneInterface->GetSceneTree();
96   Записывает в OutActors значение SceneTree.GetChildActors(InActor)
97   Возвращает true
99 Возвращает false
```

<a id="sym-841422"></a>

## FAvaModifiersSceneTreeResolver::GetRootActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersSceneTreeResolver.h, строка 102 · function

```
bool FAvaModifiersSceneTreeResolver::GetRootActors(ULevel * InLevel,TArray<AActor * > & OutActors) const
```

AST · строки 102–142

```
104 Если (!IsValid(InLevel))
106   Возвращает false
109 Объявляет — bool bIsOutlinerAttachedActors = false;
111 Ветка препроцессора — #if WITH_EDITOR
112   Если (const UWorld* const World = InLevel->GetTypedOuter<UWorld>())
114     Если (const UAvaOutlinerSubsystem* const OutlinerSubsystem = World->GetSubsystem<UAvaOutlinerSubsystem>())
116       Если (const TSharedPtr<IAvaOutliner> AvaOutliner = OutlinerSubsystem->GetOutliner())
118         Записывает в OutActors значение FAvaOutlinerUtils::EditorOutlinerChildActors(AvaOutliner, nullptr)
119         Записывает в bIsOutlinerAttachedActors значение true
125 Если (!bIsOutlinerAttachedActors)
127   Если (const UWorld* const World = InLevel->GetWorld())
129     Если (const UAvaSceneSubsystem* SceneSubsystem = World->GetSubsystem<UAvaSceneSubsystem>())
131       Если (const IAvaSceneInterface* SceneInterface = SceneSubsystem->GetSceneInterface(InLevel))
133         Объявляет — const FAvaSceneTree& SceneTree = SceneInterface->GetSceneTree();
134         Записывает в OutActors значение SceneTree.GetRootActors(InLevel)
135         Записывает в bIsOutlinerAttachedActors значение true
141 Возвращает bIsOutlinerAttachedActors
```

<a id="sym-841423"></a>

## FAvaModifiersSceneTreeResolver::OnActorHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersSceneTreeResolver.h, строка 144 · function

```
FOnActorHierarchyChanged::RegistrationType & FAvaModifiersSceneTreeResolver::OnActorHierarchyChanged()
```

Границы Ctags · строки 144–147

```
146 Возвращает OnHierarchyChangedDelegate
```

<a id="sym-841424"></a>

## FAvaModifiersSceneTreeResolver::OnOutlinerLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersSceneTreeResolver.h, строка 151 · function

```
void FAvaModifiersSceneTreeResolver::OnOutlinerLoaded()
```

Передаёт управление OnHierarchyChangedDelegate.Broadcast с аргументами /** Actor */nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает OnHierarchyChangedDelegate.Broadcast(/** Actor */nullptr)
```

<a id="sym-841425"></a>

## FAvaModifiersSceneTreeResolver::OnOutlinerHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/AvaModifiersSceneTreeResolver.h, строка 156 · function

```
void FAvaModifiersSceneTreeResolver::OnOutlinerHierarchyChanged(AActor * InActor,const AActor * InParent,EAvaOutlinerHierarchyChangeType InChange)
```

Передаёт управление OnHierarchyChangedDelegate.Broadcast с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает OnHierarchyChangedDelegate.Broadcast(InActor)
```

<a id="sym-841426"></a>

## UE::ActorModifier::Private::GetActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 19 · function

```
FBox UE::ActorModifier::Private::GetActorLocalBounds(AActor * InActor,bool bInIncludeChildren,bool bInSkipHidden)
```

AST · строки 19–35

```
21 Объявляет — TSet<TWeakObjectPtr<AActor>> AttachedModifyActors {InActor};
23 Если (bInIncludeChildren)
25   Объявляет — TArray<AActor*> AttachedActors;
26   Вызывает InActor->GetAttachedActors(AttachedActors, /** Reset */false, /** Recurse */true)
27   Вызывает Algo::Transform(AttachedActors, AttachedModifyActors, [](AActor* InAttachedActor) { return InAttachedActor; })
33 Объявляет — constexpr bool bTransformBox = false;
34 Возвращает UE::ActorModifier::ActorUtils::GetActorsBounds(AttachedModifyActors, InActor->GetActorTransform(), bInSkipHidden, bTransformBox)
```

<a id="sym-841427"></a>

## UE::ActorModifier::Private::GetActorLocalBounds::__anon440fee000102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 28 · function

```
UE::ActorModifier::Private::GetActorLocalBounds::__anon440fee000102(AActor* InAttachedActor)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
29 Возвращает InAttachedActor
```

<a id="sym-841428"></a>

## UAvaAutoSizeModifier::IsModifierDirtyable

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 38 · function

```
bool UAvaAutoSizeModifier::IsModifierDirtyable() const
```

AST · строки 38–60

```
40 Объявляет — AActor* ActorModified = GetModifiedActor();
41 Объявляет — AActor* const TrackedActor = ReferenceActor.ReferenceActorWeak.Get();
43 Если (!IsValid(TrackedActor) || !IsValid(ActorModified))
45   Возвращает Super::IsModifierDirtyable()
48 Объявляет — constexpr bool bSkipHidden = true;
49 Объявляет — const FBox ReferenceActorLocalBounds = UE::ActorModifier::Private::GetActorLocalBounds(TrackedActor, bIncludeChildren, bSkipHidden);
50 Объявляет — const FBox ModifiedActorBounds = UE::ActorModifier::Private::GetActorLocalBounds(ActorModified, /** Recurse */false, /** SkipHidden */false);
53 Объявляет — const FVector RatioBounds = FVector(0, 1, 1) * (ReferenceActorLocalBounds.GetSize() / FVector::Max(ModifiedActorBounds.GetSize(), FVector(UE_SMALL_NUMBER)));
54 Если (RatioBounds.Equals(CachedFollowLocation, 0.01))
56   Возвращает Super::IsModifierDirtyable()
59 Возвращает true
```

<a id="sym-841429"></a>

## UAvaAutoSizeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 62 · function

```
void UAvaAutoSizeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 62–89

```
64 Вызывает Super::OnModifierCDOSetup(InMetadata)
66 Вызывает InMetadata.AllowTick(true)
67 Вызывает InMetadata.SetName(TEXT("AutoSize"))
68 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
69 Ветка препроцессора — #if WITH_EDITOR
70   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Auto Size"))
71   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "The modified actor will be resized to act as a background for a reference actor"))
74 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { bool bSupported = false; if (InActor) { if (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>()) { DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& ProcessMesh) { bSupported = ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0; }); } } return bSupported; })
```

<a id="sym-841430"></a>

## UAvaAutoSizeModifier::OnModifierCDOSetup::__anon440fee000202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 75 · function

```
bool UAvaAutoSizeModifier::OnModifierCDOSetup::__anon440fee000202(const AActor* InActor)
```

Лямбда AST · строки 75–88

```
74 Захват лямбды — []
76 Объявляет — bool bSupported = false;
77 Если (InActor)
79   Если (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>())
81     Вызывает DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& ProcessMesh) { bSupported = ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0; })
87 Возвращает bSupported
```

<a id="sym-841431"></a>

## UAvaAutoSizeModifier::OnModifierCDOSetup::__anon440fee000202::__anon440fee000302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 82 · function

```
UAvaAutoSizeModifier::OnModifierCDOSetup::__anon440fee000202::__anon440fee000302(const FDynamicMesh3& ProcessMesh)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [&bSupported]
83 Записывает в bSupported значение ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0
```

<a id="sym-841432"></a>

## UAvaAutoSizeModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 91 · function

```
void UAvaAutoSizeModifier::OnModifiedActorTransformed()
```

AST · строки 91–94

```
92 Пустое тело функции.
```

<a id="sym-841433"></a>

## UAvaAutoSizeModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 96 · function

```
void UAvaAutoSizeModifier::SavePreState()
```

AST · строки 96–107

```
98 Если (UAvaShape2DDynMeshBase* const Shape2DDynMesh = ShapeDynMesh2DWeak.Get())
103 Иначе
105   Вызывает Super::SavePreState()
```

<a id="sym-841434"></a>

## UAvaAutoSizeModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 109 · function

```
void UAvaAutoSizeModifier::RestorePreState()
```

AST · строки 109–121

```
111 Если (UAvaShape2DDynMeshBase* const Shape2DDynMesh = ShapeDynMesh2DWeak.Get())
117 Иначе
119   Вызывает Super::RestorePreState()
```

<a id="sym-841435"></a>

## UAvaAutoSizeModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 123 · function

```
void UAvaAutoSizeModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 123–137

```
125 Вызывает Super::OnModifierAdded(InReason)
127 Вызывает AddExtension<FActorModifierTransformUpdateExtension>(this)
128 Вызывает AddExtension<FActorModifierRenderStateUpdateExtension>(this)
129 Вызывает AddExtension<FActorModifierSceneTreeUpdateExtension>(this)
131 Если (FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
133   Вызывает SceneExtension->TrackSceneTree(0, &ReferenceActor)
136 Записывает в bDeprecatedPropertiesMigrated значение true
```

<a id="sym-841436"></a>

## UAvaAutoSizeModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 139 · function

```
void UAvaAutoSizeModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 139–160

```
141 Вызывает Super::OnModifierEnabled(InReason)
144 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(true))
146   Вызывает LayoutShared->SaveActorState(this, GetModifiedActor())
149 Если (InReason == EActorModifierCoreEnableReason::User)
151   Если (const AAvaShapeActor* const ReferenceAsShapeActor = Cast<AAvaShapeActor>(GetModifiedActor()))
153     Если (UAvaShape2DDynMeshBase* const Shape2DDynMesh = Cast<UAvaShape2DDynMeshBase>(ReferenceAsShapeActor->GetDynamicMesh()))
155       Записывает в ShapeDynMesh2DWeak значение Shape2DDynMesh
156       Записывает в PreModifierShapeDynMesh2DSize значение Shape2DDynMesh->GetSize2D()
```

<a id="sym-841437"></a>

## UAvaAutoSizeModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 162 · function

```
void UAvaAutoSizeModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 162–176

```
164 Вызывает Super::OnModifierDisabled(InReason)
167 Если (UActorModifierTransformShared* LayoutShared = GetShared<UActorModifierTransformShared>(false))
169   Вызывает LayoutShared->RestoreActorState(this, GetModifiedActor())
172 Если (UAvaShape2DDynMeshBase* const Shape2DDynMesh = ShapeDynMesh2DWeak.Get())
174   Вызывает Shape2DDynMesh->SetSize2D(PreModifierShapeDynMesh2DSize)
```

<a id="sym-841438"></a>

## UAvaAutoSizeModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 178 · function

```
void UAvaAutoSizeModifier::Apply()
```

AST · строки 178–292

```
180 Объявляет — AActor* const CurrentlyModifiedActor = GetModifiedActor();
182 Объявляет — AActor* TrackedActor = ReferenceActor.ReferenceActorWeak.Get();
183 Если (!IsValid(TrackedActor))
185   Вызывает Next()
186   Завершает вызов без значения
189 Объявляет — UDynamicMeshComponent* const DynMeshComponent = GetMeshComponent();
190 Если (!IsValid(DynMeshComponent))
192   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
193   Завершает вызов без значения
196 Если (FActorModifierRenderStateUpdateExtension* RenderExtension = GetExtension<FActorModifierRenderStateUpdateExtension>())
198   Вызывает RenderExtension->SetTrackedActorVisibility(TrackedActor, bIncludeChildren)
201 Объявляет — constexpr bool bSkipHidden = true;
202 Записывает в CachedReferenceBounds значение UE::ActorModifier::Private::GetActorLocalBounds(TrackedActor, bIncludeChildren, bSkipHidden)
204 Объявляет — const FBox ModifiedActorBounds = UE::ActorModifier::Private::GetActorLocalBounds(CurrentlyModifiedActor, /** Recurse */false, /** SkipHidden */false);
209 Записывает в CachedFollowLocation значение FVector(0, 1, 1) * (CachedReferenceBounds.GetSize() / FVector::Max(ModifiedActorBounds.GetSize(), FVector(UE_SMALL_NUMBER)))
211 Объявляет — FVector ModifiedActorBoundsOrigin;
212 Объявляет — FVector ModifiedActorBoundsExtent;
213 Вызывает ModifiedActorBounds.GetCenterAndExtents(ModifiedActorBoundsOrigin, ModifiedActorBoundsExtent)
215 Объявляет — FVector ReferenceBoundsExtent = CachedReferenceBounds.GetExtent();
218 Если (!CachedReferenceBounds.GetExtent().IsNearlyZero())
220   Обновляет ReferenceBoundsExtent операцией += с FVector(0, PaddingHorizontal, PaddingVertical)
224 Если (ModifiedActorBoundsExtent.IsNearlyZero())
226   Обновляет ModifiedActorBoundsExtent операцией += с FVector(UE_KINDA_SMALL_NUMBER)
229 Объявляет — const float ScaleRatioY = ReferenceBoundsExtent.Y/ModifiedActorBoundsExtent.Y;
230 Объявляет — const float ScaleRatioZ = ReferenceBoundsExtent.Z/ModifiedActorBoundsExtent.Z;
231 Объявляет — const FVector ScaleRatio = FVector(1.0f, ScaleRatioY, ScaleRatioZ);
235 Если (UAvaShape2DDynMeshBase* const Shape2DDynMesh = ShapeDynMesh2DWeak.Get())
237   Объявляет — FVector2D DesiredSize2D = FVector2D::Max( FVector2D(ReferenceBoundsExtent.Y, ReferenceBoundsExtent.Z)*2.0f, UAvaShape2DDynMeshBase::MinSize2D );
242   Выбор ветви — switch (FitMode)
244     Ветка EAvaAutoSizeFitMode::WidthAndHeight
246       Выходит из ближайшего цикла или switch — break;
247     Ветка EAvaAutoSizeFitMode::WidthOnly
249       Записывает в DesiredSize2D значение FVector2D(DesiredSize2D.X, Shape2DDynMesh->GetSize2D().Y)
251       Выходит из ближайшего цикла или switch — break;
252     Ветка EAvaAutoSizeFitMode::HeightOnly
254       Записывает в DesiredSize2D значение FVector2D(Shape2DDynMesh->GetSize2D().X, DesiredSize2D.Y)
256       Выходит из ближайшего цикла или switch — break;
257     Ветка default
257       Операция — ;
262   Если (!Shape2DDynMesh->GetSize2D().Equals(DesiredSize2D, 0.01))
264     Вызывает Shape2DDynMesh->SetSize2D(DesiredSize2D)
267 Иначе
269   Объявляет — FVector NewScaleValue = CurrentlyModifiedActor->GetActorScale3D() * ScaleRatio;
271   Выбор ветви — switch (FitMode)
273     Ветка EAvaAutoSizeFitMode::WidthAndHeight
274       Выходит из ближайшего цикла или switch — break;
275     Ветка EAvaAutoSizeFitMode::WidthOnly
276       Записывает в NewScaleValue.Z значение 1.0f
277       Выходит из ближайшего цикла или switch — break;
278     Ветка EAvaAutoSizeFitMode::HeightOnly
279       Записывает в NewScaleValue.Y значение 1.0f
280       Выходит из ближайшего цикла или switch — break;
281     Ветка default
281       Операция — ;
284   Вызывает DynMeshComponent->GetDynamicMesh()->EditMesh([&NewScaleValue](FDynamicMesh3& EditMesh) { MeshTransforms::Scale(EditMesh, NewScaleValue, FVector::Zero(), true); } , EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
291 Вызывает Next()
```

<a id="sym-841439"></a>

## UAvaAutoSizeModifier::Apply::__anon440fee000402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 285 · function

```
UAvaAutoSizeModifier::Apply::__anon440fee000402(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [&NewScaleValue]
286 Вызывает MeshTransforms::Scale(EditMesh, NewScaleValue, FVector::Zero(), true)
```

<a id="sym-841440"></a>

## UAvaAutoSizeModifier::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 294 · function

```
void UAvaAutoSizeModifier::PostLoad()
```

AST · строки 294–317

```
296 Если (!bDeprecatedPropertiesMigrated && ReferenceActor.ReferenceContainer == EActorModifierReferenceContainer::Other && ReferenceActor.ReferenceActorWeak == nullptr)
300   Записывает в ReferenceActor.ReferenceContainer значение ReferenceContainer_DEPRECATED
301   Записывает в ReferenceActor.ReferenceActorWeak значение ReferenceActorWeak_DEPRECATED
302   Записывает в ReferenceActor.bSkipHiddenActors значение bIgnoreHiddenActors_DEPRECATED
303   Записывает в bDeprecatedPropertiesMigrated значение true
306 Объявляет — const FVector2D Padding2D(Padding.Left + Padding.Right, Padding.Top + Padding.Bottom);
307 Если (!Padding2D.IsNearlyZero() && PaddingHorizontal == 0 && PaddingVertical == 0)
311   Записывает в Padding значение FMargin(0)
312   Записывает в PaddingHorizontal значение Padding2D.X
313   Записывает в PaddingVertical значение Padding2D.Y
316 Вызывает Super::PostLoad()
```

<a id="sym-841441"></a>

## UAvaAutoSizeModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 320 · function

```
void UAvaAutoSizeModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 320–343

```
322 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
324 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
326 Объявляет — static const FName ReferenceActorPropertyName = GET_MEMBER_NAME_CHECKED(UAvaAutoSizeModifier, ReferenceActor);
327 Объявляет — static const FName PaddingHorizontalPropertyName = GET_MEMBER_NAME_CHECKED(UAvaAutoSizeModifier, PaddingHorizontal);
328 Объявляет — static const FName PaddingVerticalPropertyName = GET_MEMBER_NAME_CHECKED(UAvaAutoSizeModifier, PaddingVertical);
329 Объявляет — static const FName IncludeChildrenName = GET_MEMBER_NAME_CHECKED(UAvaAutoSizeModifier, bIncludeChildren);
330 Объявляет — static const FName FitModePropertyName = GET_MEMBER_NAME_CHECKED(UAvaAutoSizeModifier, FitMode);
332 Если (MemberName == ReferenceActorPropertyName)
334   Вызывает OnReferenceActorChanged()
336 Иначе
336   Если (MemberName == PaddingHorizontalPropertyName || MemberName == PaddingVerticalPropertyName || MemberName == FitModePropertyName || MemberName == IncludeChildrenName)
341     Вызывает MarkModifierDirty()
```

<a id="sym-841442"></a>

## UAvaAutoSizeModifier::SetReferenceActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 346 · function

```
void UAvaAutoSizeModifier::SetReferenceActor(const FActorModifierSceneTreeActor & InReferenceActor)
```

AST · строки 346–355

```
348 Если (ReferenceActor == InReferenceActor)
350   Завершает вызов без значения
353 Записывает в ReferenceActor значение InReferenceActor
354 Вызывает OnReferenceActorChanged()
```

<a id="sym-841443"></a>

## UAvaAutoSizeModifier::SetPaddingHorizontal

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 357 · function

```
void UAvaAutoSizeModifier::SetPaddingHorizontal(double InPadding)
```

AST · строки 357–366

```
359 Если (FMath::IsNearlyEqual(InPadding, PaddingHorizontal))
361   Завершает вызов без значения
364 Записывает в PaddingHorizontal значение InPadding
365 Вызывает MarkModifierDirty()
```

<a id="sym-841444"></a>

## UAvaAutoSizeModifier::SetPaddingVertical

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 368 · function

```
void UAvaAutoSizeModifier::SetPaddingVertical(double InPadding)
```

AST · строки 368–377

```
370 Если (FMath::IsNearlyEqual(InPadding, PaddingVertical))
372   Завершает вызов без значения
375 Записывает в PaddingVertical значение InPadding
376 Вызывает MarkModifierDirty()
```

<a id="sym-841445"></a>

## UAvaAutoSizeModifier::SetFitMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 379 · function

```
void UAvaAutoSizeModifier::SetFitMode(const EAvaAutoSizeFitMode InFitMode)
```

AST · строки 379–387

```
381 Если (FitMode != InFitMode)
383   Записывает в FitMode значение InFitMode
385   Вызывает MarkModifierDirty()
```

<a id="sym-841446"></a>

## UAvaAutoSizeModifier::SetIncludeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 389 · function

```
void UAvaAutoSizeModifier::SetIncludeChildren(bool bInIncludeChildren)
```

AST · строки 389–398

```
391 Если (bIncludeChildren == bInIncludeChildren)
393   Завершает вызов без значения
396 Записывает в bIncludeChildren значение bInIncludeChildren
397 Вызывает MarkModifierDirty()
```

<a id="sym-841447"></a>

## UAvaAutoSizeModifier::OnTransformUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 400 · function

```
void UAvaAutoSizeModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 400–408

```
402 Если (bInParentMoved)
404   Завершает вызов без значения
407 Вызывает OnRenderStateUpdated(InActor, nullptr)
```

<a id="sym-841448"></a>

## UAvaAutoSizeModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 410 · function

```
void UAvaAutoSizeModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 410–438

```
412 Объявляет — const AActor* ActorModified = GetModifiedActor();
413 Если (!ActorModified)
415   Завершает вызов без значения
418 Объявляет — const AActor* TrackedActor = ReferenceActor.ReferenceActorWeak.Get();
419 Если (!TrackedActor)
421   Завершает вызов без значения
424 Объявляет — const bool bIsReferenceActor = InActor == TrackedActor;
425 Объявляет — const bool bIsReferenceActorChildren = InActor->IsAttachedTo(TrackedActor);
427 Если (bIsReferenceActor || (bIncludeChildren && bIsReferenceActorChildren))
430   Объявляет — const bool bIsModifierDirtyable = IsModifierDirtyable();
433   Если (bIsModifierDirtyable)
435     Вызывает MarkModifierDirty()
```

<a id="sym-841449"></a>

## UAvaAutoSizeModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 440 · function

```
void UAvaAutoSizeModifier::OnActorVisibilityChanged(AActor * InActor)
```

Передаёт управление OnRenderStateUpdated с аргументами InActor, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает OnRenderStateUpdated(InActor, nullptr)
```

<a id="sym-841450"></a>

## UAvaAutoSizeModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 445 · function

```
void UAvaAutoSizeModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

AST · строки 445–461

```
447 Если (InNewActor == GetModifiedActor())
449   Вызывает OnReferenceActorChanged()
450   Завершает вызов без значения
454 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
456   Вызывает TransformExtension->UntrackActor(InPreviousActor)
457   Вызывает TransformExtension->TrackActor(InNewActor, true)
460 Вызывает MarkModifierDirty()
```

<a id="sym-841451"></a>

## UAvaAutoSizeModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 463 · function

```
void UAvaAutoSizeModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 463–474

```
467 Если (bIncludeChildren)
469   Если (IsModifierDirtyable())
471     Вызывает MarkModifierDirty()
```

<a id="sym-841452"></a>

## UAvaAutoSizeModifier::OnReferenceActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaAutoSizeModifier.cpp, строка 476 · function

```
void UAvaAutoSizeModifier::OnReferenceActorChanged()
```

AST · строки 476–487

```
478 Если (ReferenceActor.ReferenceActorWeak.Get() == GetModifiedActor())
480   Записывает в ReferenceActor.ReferenceActorWeak значение nullptr
483 Если (const FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
485   Вызывает SceneExtension->CheckTrackedActorUpdate(0)
```

<a id="sym-841453"></a>

## UAvaBendModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 13 · function

```
void UAvaBendModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 13–24

```
15 Вызывает Super::OnModifierCDOSetup(InMetadata)
17 Вызывает InMetadata.SetName(TEXT("Bend"))
18 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
19 Ветка препроцессора — #if WITH_EDITOR
20   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Bend"))
21   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Bend the current geometry shape with a transition between two sides"))
23 Вызывает InMetadata.AddDependency(TEXT("Subdivide"))
```

<a id="sym-841454"></a>

## UAvaBendModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 26 · function

```
void UAvaBendModifier::Apply()
```

AST · строки 26–109

```
28 Объявляет — UDynamicMeshComponent* const DynMeshComp = GetMeshComponent();
29 Если (!IsValid(DynMeshComp))
31   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
32   Завершает вызов без значения
35 Если (FMath::IsNearlyZero(Angle))
37   Вызывает Next()
38   Завершает вызов без значения
41 Объявляет — const FTransform BendTransform(BendRotation, BendPosition);
42 Если (!BendTransform.IsValid())
44   Вызывает Next()
45   Завершает вызов без значения
48 Объявляет — using namespace UE::Geometry;
50 Объявляет — constexpr float LowerExtent = 10.0f;
51 Объявляет — const FFrame3d BendFrame = FFrame3d(BendTransform);
53 Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([this, BendFrame, LowerExtent](FDynamicMesh3& EditMesh) { FMeshConnectedComponents Components(&EditMesh); Components.FindConnectedTriangles(); TArray<TSharedPtr<FDynamicMesh3>> Submeshes; for (const FMeshConnectedComponents::FComponent& MeshComponent : Components.Components) { TSharedRef<FDynamicMesh3> Submesh = MakeShared<FDynamicMesh3>(); Submesh->EnableMatchingAttributes(EditMesh); FDynamicMeshEditor Editor(&Submesh.Get()); FMeshIndexMappings IndexMap; FDynamicMeshEditResult Result; Editor.AppendTriangles(&EditMesh, MeshComponent.Indices, IndexMap, Result); if (Submesh->TriangleCount() > 0) { Submeshes.Add(MoveTemp(Submesh)); } } for (const TSharedPtr<FDynamicMesh3>& Submesh : Submeshes) { const FBox MeshBounds = static_cast<FBox>(Submesh->GetBounds(true)); const float BendExtent = (MeshBounds.GetSize().Z / 2.0) * Extent; FBendMeshOp BendOperation; BendOperation.OriginalMesh = Submesh; BendOperation.GizmoFrame = BendFrame; BendOperation.LowerBoundsInterval = (bSymmetricExtents) ? -BendExtent : -LowerExtent; BendOperation.UpperBoundsInterval = BendExtent; BendOperation.BendDegrees = Angle; BendOperation.bLockBottom = !bBidirectional; BendOperation.CalculateResult(nullptr); *Submesh = MoveTemp(*BendOperation.ExtractResult().Release()); } if (!Submeshes.IsEmpty()) { FDynamicMesh3 MergeMesh; MergeMesh.EnableMatchingAttributes(EditMesh); FDynamicMeshEditor Editor(&MergeMesh); for (const TSharedPtr<FDynamicMesh3>& Submesh : Submeshes) { FMeshIndexMappings IndexMap; Editor.AppendMesh(Submesh.Get(), IndexMap); } EditMesh = MoveTemp(MergeMesh); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
108 Вызывает Next()
```

<a id="sym-841455"></a>

## UAvaBendModifier::Apply::__anonfad788450102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 54 · function

```
UAvaBendModifier::Apply::__anonfad788450102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 54–106

```
53 Захват лямбды — [this, BendFrame, LowerExtent]
55 Объявляет — FMeshConnectedComponents Components(&EditMesh);
56 Вызывает Components.FindConnectedTriangles()
58 Объявляет — TArray<TSharedPtr<FDynamicMesh3>> Submeshes;
59 Перебор — for (const FMeshConnectedComponents::FComponent& MeshComponent : Components.Components)
61   Объявляет — TSharedRef<FDynamicMesh3> Submesh = MakeShared<FDynamicMesh3>();
62   Вызывает Submesh->EnableMatchingAttributes(EditMesh)
64   Объявляет — FDynamicMeshEditor Editor(&Submesh.Get());
66   Объявляет — FMeshIndexMappings IndexMap;
67   Объявляет — FDynamicMeshEditResult Result;
68   Вызывает Editor.AppendTriangles(&EditMesh, MeshComponent.Indices, IndexMap, Result)
70   Если (Submesh->TriangleCount() > 0)
72     Вызывает Submeshes.Add(MoveTemp(Submesh))
76 Перебор — for (const TSharedPtr<FDynamicMesh3>& Submesh : Submeshes)
78   Объявляет — const FBox MeshBounds = static_cast<FBox>(Submesh->GetBounds(true));
79   Объявляет — const float BendExtent = (MeshBounds.GetSize().Z / 2.0) * Extent;
81   Объявляет — FBendMeshOp BendOperation;
82   Записывает в BendOperation.OriginalMesh значение Submesh
83   Записывает в BendOperation.GizmoFrame значение BendFrame
84   Записывает в BendOperation.LowerBoundsInterval значение (bSymmetricExtents) ? -BendExtent : -LowerExtent
85   Записывает в BendOperation.UpperBoundsInterval значение BendExtent
86   Записывает в BendOperation.BendDegrees значение Angle
87   Записывает в BendOperation.bLockBottom значение !bBidirectional
88   Вызывает BendOperation.CalculateResult(nullptr)
89   Записывает в *Submesh значение MoveTemp(*BendOperation.ExtractResult().Release())
92 Если (!Submeshes.IsEmpty())
94   Объявляет — FDynamicMesh3 MergeMesh;
95   Вызывает MergeMesh.EnableMatchingAttributes(EditMesh)
96   Объявляет — FDynamicMeshEditor Editor(&MergeMesh);
97   Перебор — for (const TSharedPtr<FDynamicMesh3>& Submesh : Submeshes)
99     Объявляет — FMeshIndexMappings IndexMap;
100     Вызывает Editor.AppendMesh(Submesh.Get(), IndexMap)
103   Записывает в EditMesh значение MoveTemp(MergeMesh)
```

<a id="sym-841456"></a>

## UAvaBendModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 112 · function

```
void UAvaBendModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 112–137

```
114 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
116 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
118 Объявляет — static const FName BendPositionName = GET_MEMBER_NAME_CHECKED(UAvaBendModifier, BendPosition);
119 Объявляет — static const FName BendRotationName = GET_MEMBER_NAME_CHECKED(UAvaBendModifier, BendRotation);
120 Объявляет — static const FName AngleName = GET_MEMBER_NAME_CHECKED(UAvaBendModifier, Angle);
121 Объявляет — static const FName ExtentName = GET_MEMBER_NAME_CHECKED(UAvaBendModifier, Extent);
122 Объявляет — static const FName SymmetricExtentsName = GET_MEMBER_NAME_CHECKED(UAvaBendModifier, bSymmetricExtents);
123 Объявляет — static const FName BidirectionalName = GET_MEMBER_NAME_CHECKED(UAvaBendModifier, bBidirectional);
125 Если (MemberName == BendPositionName || MemberName == BendRotationName)
128   Вызывает OnBendTransformChanged()
130 Иначе
130   Если (MemberName == AngleName || MemberName == ExtentName || MemberName == SymmetricExtentsName || MemberName == BidirectionalName)
135     Вызывает OnBendOptionChanged()
```

<a id="sym-841457"></a>

## UAvaBendModifier::SetAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 140 · function

```
void UAvaBendModifier::SetAngle(float InAngle)
```

AST · строки 140–149

```
142 Если (Angle == InAngle)
144   Завершает вызов без значения
147 Записывает в Angle значение InAngle
148 Вызывает OnBendOptionChanged()
```

<a id="sym-841458"></a>

## UAvaBendModifier::SetExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 151 · function

```
void UAvaBendModifier::SetExtent(float InExtent)
```

AST · строки 151–160

```
153 Если (Extent == InExtent)
155   Завершает вызов без значения
158 Записывает в Extent значение InExtent
159 Вызывает OnBendOptionChanged()
```

<a id="sym-841459"></a>

## UAvaBendModifier::SetBendPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 162 · function

```
void UAvaBendModifier::SetBendPosition(const FVector & InBendPosition)
```

AST · строки 162–171

```
164 Если (BendPosition == InBendPosition)
166   Завершает вызов без значения
169 Записывает в BendPosition значение InBendPosition
170 Вызывает OnBendTransformChanged()
```

<a id="sym-841460"></a>

## UAvaBendModifier::SetBendRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 173 · function

```
void UAvaBendModifier::SetBendRotation(const FRotator & InBendRotation)
```

AST · строки 173–182

```
175 Если (BendRotation == InBendRotation)
177   Завершает вызов без значения
180 Записывает в BendRotation значение InBendRotation
181 Вызывает OnBendTransformChanged()
```

<a id="sym-841461"></a>

## UAvaBendModifier::SetSymmetricExtents

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 184 · function

```
void UAvaBendModifier::SetSymmetricExtents(bool bInSymmetricExtents)
```

AST · строки 184–193

```
186 Если (bSymmetricExtents == bInSymmetricExtents)
188   Завершает вызов без значения
191 Записывает в bSymmetricExtents значение bInSymmetricExtents
192 Вызывает OnBendOptionChanged()
```

<a id="sym-841462"></a>

## UAvaBendModifier::SetBidirectional

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 195 · function

```
void UAvaBendModifier::SetBidirectional(bool bInBidirectional)
```

AST · строки 195–204

```
197 Если (bBidirectional == bInBidirectional)
199   Завершает вызов без значения
202 Записывает в bBidirectional значение bInBidirectional
203 Вызывает OnBendOptionChanged()
```

<a id="sym-841463"></a>

## UAvaBendModifier::OnBendTransformChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 206 · function

```
void UAvaBendModifier::OnBendTransformChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает MarkModifierDirty()
```

<a id="sym-841464"></a>

## UAvaBendModifier::OnBendOptionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBendModifier.cpp, строка 211 · function

```
void UAvaBendModifier::OnBendOptionChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает MarkModifierDirty()
```

<a id="sym-841465"></a>

## UAvaBevelModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 15 · function

```
void UAvaBevelModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 15–25

```
17 Вызывает Super::OnModifierCDOSetup(InMetadata)
19 Вызывает InMetadata.SetName(TEXT("Bevel"))
20 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
21 Ветка препроцессора — #if WITH_EDITOR
22   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Bevel"))
23   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Create chamfered or rounded corners on geometry that smooth edges and corners"))
```

<a id="sym-841466"></a>

## UAvaBevelModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 27 · function

```
void UAvaBevelModifier::Apply()
```

AST · строки 27–80

```
29 Объявляет — UDynamicMeshComponent* const DynMeshComp = GetMeshComponent();
31 Если (!IsValid(DynMeshComp))
33   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
34   Завершает вызов без значения
37 Если (Inset <= 0.f || DynMeshComp->GetDynamicMesh()->GetTriangleCount() == 0)
39   Вызывает Next()
40   Завершает вызов без значения
43 Объявляет — using namespace UE::Geometry;
45 Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([this, DynMeshComp](FDynamicMesh3& EditMesh) { // Weld edges FMergeCoincidentMeshEdges Welder(&EditMesh); Welder.Apply(); // Apply bevel operator for multiple iterations const FGroupTopology Topology(&EditMesh, true); FMeshBevel Bevel; Bevel.InsetDistance = Inset; Bevel.NumSubdivisions = Iterations; Bevel.RoundWeight = Iterations > 0 ? Roundness : 0; Bevel.InitializeFromGroupTopology(EditMesh, Topology); Bevel.Apply(EditMesh, nullptr); // Get polygroup layer for back side FDynamicMeshPolygroupAttribute* const BevelPolygroup = FindOrCreatePolygroupLayer(EditMesh, UAvaBevelModifier::BevelPolygroupLayerName, &Bevel.NewTriangles); // TODO : Fix UVs temp, UV modifier needed instead of this FRotator BoxRotation = DynMeshComp->GetComponentTransform().Rotator(); FBox MeshBounds = static_cast<FBox>(EditMesh.GetBounds(true)); const FTransform PlaneTransform(BoxRotation, MeshBounds.GetCenter(), FVector::OneVector); FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(0); FDynamicMeshUVEditor UVEditor(&EditMesh, UVOverlay); const FFrame3d ProjectionFrame(PlaneTransform); FUVEditResult Result; UVEditor.SetTriangleUVsFromBoxProjection(Bevel.NewTriangles, [](const FVector3d& Pos) { return Pos; } , ProjectionFrame, MeshBounds.GetSize(), 3, &Result); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
79 Вызывает Next()
```

<a id="sym-841467"></a>

## UAvaBevelModifier::Apply::__anon2131defa0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 46 · function

```
UAvaBevelModifier::Apply::__anon2131defa0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 46–77

```
45 Захват лямбды — [this, DynMeshComp]
48 Объявляет — FMergeCoincidentMeshEdges Welder(&EditMesh);
49 Вызывает Welder.Apply()
52 Объявляет — const FGroupTopology Topology(&EditMesh, true);
53 Объявляет — FMeshBevel Bevel;
54 Записывает в Bevel.InsetDistance значение Inset
55 Записывает в Bevel.NumSubdivisions значение Iterations
56 Записывает в Bevel.RoundWeight значение Iterations > 0 ? Roundness : 0
57 Вызывает Bevel.InitializeFromGroupTopology(EditMesh, Topology)
58 Вызывает Bevel.Apply(EditMesh, nullptr)
61 Объявляет — FDynamicMeshPolygroupAttribute* const BevelPolygroup = FindOrCreatePolygroupLayer(EditMesh, UAvaBevelModifier::BevelPolygroupLayerName, &Bevel.NewTriangles);
64 Объявляет — FRotator BoxRotation = DynMeshComp->GetComponentTransform().Rotator();
65 Объявляет — FBox MeshBounds = static_cast<FBox>(EditMesh.GetBounds(true));
66 Объявляет — const FTransform PlaneTransform(BoxRotation, MeshBounds.GetCenter(), FVector::OneVector);
67 Объявляет — FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(0);
68 Объявляет — FDynamicMeshUVEditor UVEditor(&EditMesh, UVOverlay);
69 Объявляет — const FFrame3d ProjectionFrame(PlaneTransform);
70 Объявляет — FUVEditResult Result;
71 Вызывает UVEditor.SetTriangleUVsFromBoxProjection(Bevel.NewTriangles, [](const FVector3d& Pos) { return Pos; } , ProjectionFrame, MeshBounds.GetSize(), 3, &Result)
```

<a id="sym-841468"></a>

## UAvaBevelModifier::Apply::__anon2131defa0102::__anon2131defa0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 72 · function

```
UAvaBevelModifier::Apply::__anon2131defa0102::__anon2131defa0202(const FVector3d& Pos)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает Pos
```

<a id="sym-841469"></a>

## UAvaBevelModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 83 · function

```
void UAvaBevelModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 83–101

```
85 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
87 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
89 Если (MemberName == GET_MEMBER_NAME_CHECKED(UAvaBevelModifier, Inset))
91   Вызывает OnInsetChanged()
93 Иначе
93   Если (MemberName == GET_MEMBER_NAME_CHECKED(UAvaBevelModifier, Iterations))
95     Вызывает OnIterationsChanged()
97   Иначе
97     Если (MemberName == GET_MEMBER_NAME_CHECKED(UAvaBevelModifier, Roundness))
99       Вызывает OnRoundnessChanged()
```

<a id="sym-841470"></a>

## UAvaBevelModifier::SetInset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 104 · function

```
void UAvaBevelModifier::SetInset(float InInset)
```

AST · строки 104–115

```
106 Записывает в InInset значение FMath::Clamp(InInset, UAvaBevelModifier::MinInset, GetMaxInsetDistance())
108 Если (FMath::IsNearlyEqual(Inset, InInset))
110   Завершает вызов без значения
113 Записывает в Inset значение InInset
114 Вызывает OnInsetChanged()
```

<a id="sym-841471"></a>

## UAvaBevelModifier::SetIterations

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 117 · function

```
void UAvaBevelModifier::SetIterations(int32 InIterations)
```

AST · строки 117–128

```
119 Записывает в InIterations значение FMath::Clamp(InIterations, UAvaBevelModifier::MinIterations, UAvaBevelModifier::MaxIterations)
121 Если (Iterations == InIterations)
123   Завершает вызов без значения
126 Записывает в Iterations значение InIterations
127 Вызывает OnIterationsChanged()
```

<a id="sym-841472"></a>

## UAvaBevelModifier::SetRoundness

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 130 · function

```
void UAvaBevelModifier::SetRoundness(float InRoundness)
```

AST · строки 130–141

```
132 Записывает в InRoundness значение FMath::Clamp(InRoundness, UAvaBevelModifier::MinRoundness, UAvaBevelModifier::MaxRoundness)
134 Если (FMath::IsNearlyEqual(Roundness, InRoundness))
136   Завершает вызов без значения
139 Записывает в Roundness значение InRoundness
140 Вызывает OnRoundnessChanged()
```

<a id="sym-841473"></a>

## UAvaBevelModifier::OnInsetChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 143 · function

```
void UAvaBevelModifier::OnInsetChanged()
```

AST · строки 143–147

```
145 Записывает в Inset значение FMath::Min(Inset, GetMaxInsetDistance())
146 Вызывает MarkModifierDirty()
```

<a id="sym-841474"></a>

## UAvaBevelModifier::OnIterationsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 149 · function

```
void UAvaBevelModifier::OnIterationsChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает MarkModifierDirty()
```

<a id="sym-841475"></a>

## UAvaBevelModifier::OnRoundnessChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 154 · function

```
void UAvaBevelModifier::OnRoundnessChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает MarkModifierDirty()
```

<a id="sym-841476"></a>

## UAvaBevelModifier::GetMaxInsetDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBevelModifier.cpp, строка 159 · function

```
float UAvaBevelModifier::GetMaxInsetDistance() const
```

AST · строки 159–169

```
161 Если (!PreModifierCachedMesh.IsSet())
163   Возвращает 0.f
166 Объявляет — const FBox Bounds = static_cast<FBox>(PreModifierCachedMesh.GetValue().GetBounds(true));
167 Объявляет — const FVector Size3d = Bounds.GetSize();
168 Возвращает FMath::Max(0, FMath::Min3(Size3d.X / 2, Size3d.Y / 2, Size3d.Z / 2) - 0.001f)
```

<a id="sym-841477"></a>

## UAvaBooleanModifier::OnMaskVisibilityChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 23 · function

```
void UAvaBooleanModifier::OnMaskVisibilityChange(const UWorld * World,bool bMaskActorVisible) const
```

AST · строки 23–35

```
25 Если (GetWorld() == World)
27   Если (Mode != EAvaBooleanMode::None)
29     Если (UDynamicMeshComponent* DynMeshComp = GetMeshComponent())
31       Вызывает DynMeshComp->SetVisibility(bMaskActorVisible)
```

<a id="sym-841478"></a>

## UAvaBooleanModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 37 · function

```
void UAvaBooleanModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 37–48

```
39 Вызывает Super::OnModifierCDOSetup(InMetadata)
41 Вызывает InMetadata.SetProfilerClass<FAvaBooleanModifierProfiler>()
42 Вызывает InMetadata.SetName(TEXT("Boolean"))
43 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Boolean"))
46   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Subtracts or intersects a geometry shape with another one when they collide"))
```

<a id="sym-841479"></a>

## UAvaBooleanModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 50 · function

```
void UAvaBooleanModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 50–60

```
52 Вызывает Super::OnModifierAdded(InReason)
54 Если (FActorModifierTransformUpdateExtension* TransformExtension = AddExtension<FActorModifierTransformUpdateExtension>(this))
56   Вызывает TransformExtension->TrackActor(GetModifiedActor(), true)
59 Вызывает UpdateMaskDelegates()
```

<a id="sym-841480"></a>

## UAvaBooleanModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 62 · function

```
void UAvaBooleanModifier::SavePreState()
```

AST · строки 62–67

```
64 Вызывает Super::SavePreState()
66 Вызывает SaveOriginalMaterials()
```

<a id="sym-841481"></a>

## UAvaBooleanModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 69 · function

```
void UAvaBooleanModifier::RestorePreState()
```

AST · строки 69–74

```
71 Вызывает Super::RestorePreState()
73 Вызывает RestoreOriginalMaterials()
```

<a id="sym-841482"></a>

## UAvaBooleanModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 76 · function

```
void UAvaBooleanModifier::Apply()
```

AST · строки 76–99

```
78 Если (!IsMeshValid())
80   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
81   Завершает вызов без значения
84 Объявляет — const bool bIsEmptyTriangleCount = PreModifierCachedMesh->TriangleCount() == 0;
85 Объявляет — const bool bHasNoAttributes = !PreModifierCachedMesh->HasAttributes();
86 Если (bIsEmptyTriangleCount || bHasNoAttributes)
88   Вызывает Fail(LOCTEXT("InvalidMeshData", "Invalid triangle count or attributes"))
89   Завершает вызов без значения
93 Вызывает UpdateMaskingMaterials()
95 Вызывает ApplyInternal()
96 Вызывает UpdateMaskingMaterials()
98 Вызывает Next()
```

<a id="sym-841483"></a>

## UAvaBooleanModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 101 · function

```
void UAvaBooleanModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 101–125

```
103 Вызывает Super::OnModifierDisabled(InReason)
105 Вызывает UpdateMaskVisibility()
106 Вызывает UpdateMaskingMaterials()
108 Вызывает UpdateMaskDelegates()
110 Если (UAvaBooleanModifierShared* Shared = GetShared<UAvaBooleanModifierShared>(false))
112   Вызывает Shared->UntrackModifierChannel(this)
115 Если (Mode != EAvaBooleanMode::None)
117   Перебор — for (TWeakObjectPtr<UAvaBooleanModifier> CollidingModifier : CollidingModifiers)
119     Если (CollidingModifier.IsValid())
121       Вызывает CollidingModifier->MarkModifierDirty()
```

<a id="sym-841484"></a>

## UAvaBooleanModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 127 · function

```
void UAvaBooleanModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 127–151

```
129 Вызывает Super::OnModifierEnabled(InReason)
131 Вызывает UpdateMaskVisibility()
132 Вызывает UpdateMaskingMaterials()
134 Вызывает UpdateMaskDelegates()
136 Если (UAvaBooleanModifierShared* Shared = GetShared<UAvaBooleanModifierShared>(true))
138   Вызывает Shared->TrackModifierChannel(this)
141 Если (Mode != EAvaBooleanMode::None)
143   Перебор — for (TWeakObjectPtr<UAvaBooleanModifier> CollidingModifier : CollidingModifiers)
145     Если (CollidingModifier.IsValid())
147       Вызывает CollidingModifier->MarkModifierDirty()
```

<a id="sym-841485"></a>

## UAvaBooleanModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 153 · function

```
void UAvaBooleanModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST · строки 153–158

```
155 Вызывает Super::OnModifierRemoved(InReason)
157 Вызывает UAvaShapeDynamicMeshBase::OnMaskVisibility.RemoveAll(this)
```

<a id="sym-841486"></a>

## UAvaBooleanModifier::OnTransformUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 160 · function

```
void UAvaBooleanModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 160–225

```
162 Если (!InActor || InActor != GetModifiedActor())
164   Завершает вызов без значения
168 Если (!bInParentMoved)
170   Вызывает MarkModifierDirty()
171   Завершает вызов без значения
175 Вызывает UActorModifierCoreSubsystem::GetModifierTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this, bInParentMoved, InActor](float InDelta) { // Check if colliding modifiers will be affected by this move for (const TWeakObjectPtr<UAvaBooleanModifier>& CollidingModifierWeak : CollidingModifiers) { const UAvaBooleanModifier* CollidingModifier = CollidingModifierWeak.Get(); if (!CollidingModifier) { continue; } const AActor* CollidingActor = CollidingModifier->GetModifiedActor(); if (!CollidingActor) { continue; } const FTransform CurrentRelativeTransform = InActor->GetActorTransform().GetRelativeTransform(CollidingActor->GetActorTransform()); const FTransform LastRelativeTransform = LastTransform.GetRelativeTransform(CollidingModifier->LastTransform); // Update if parent has moved and caused a difference between this modifier and colliding modifiers if (bInParentMoved && !CurrentRelativeTransform.Equals(LastRelativeTransform, 0.01)) { MarkModifierDirty(); return false; } } if (UAvaBooleanModifierShared* Shared = GetShared<UAvaBooleanModifierShared>(false)) { // Update if new colliding modifiers are found after move const TSet<TWeakObjectPtr<UAvaBooleanModifier>> OutCollidingModifiersWeak = Shared->GetIntersectingModifiers(this); if (OutCollidingModifiersWeak.Num() != CollidingModifiers.Num()) { MarkModifierDirty(); return false; } // Update if previous colliding modifiers are not colliding anymore after move const TSet<TWeakObjectPtr<UAvaBooleanModifier>> NotCollidingModifiersWeak = CollidingModifiers.Difference(OutCollidingModifiersWeak); if (!NotCollidingModifiersWeak.IsEmpty()) { MarkModifierDirty(); return false; } } return false; }))
```

<a id="sym-841487"></a>

## UAvaBooleanModifier::OnTransformUpdated::__anon1919690c0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 176 · function

```
UAvaBooleanModifier::OnTransformUpdated::__anon1919690c0102(float InDelta)
```

Лямбда AST · строки 176–224

```
175 Захват лямбды — [this, bInParentMoved, InActor]
178 Перебор — for (const TWeakObjectPtr<UAvaBooleanModifier>& CollidingModifierWeak : CollidingModifiers)
180   Объявляет — const UAvaBooleanModifier* CollidingModifier = CollidingModifierWeak.Get();
181   Если (!CollidingModifier)
183     Переходит к следующей итерации — continue;
186   Объявляет — const AActor* CollidingActor = CollidingModifier->GetModifiedActor();
187   Если (!CollidingActor)
189     Переходит к следующей итерации — continue;
192   Объявляет — const FTransform CurrentRelativeTransform = InActor->GetActorTransform().GetRelativeTransform(CollidingActor->GetActorTransform());
193   Объявляет — const FTransform LastRelativeTransform = LastTransform.GetRelativeTransform(CollidingModifier->LastTransform);
196   Если (bInParentMoved && !CurrentRelativeTransform.Equals(LastRelativeTransform, 0.01))
199     Вызывает MarkModifierDirty()
200     Возвращает false
204 Если (UAvaBooleanModifierShared* Shared = GetShared<UAvaBooleanModifierShared>(false))
207   Объявляет — const TSet<TWeakObjectPtr<UAvaBooleanModifier>> OutCollidingModifiersWeak = Shared->GetIntersectingModifiers(this);
208   Если (OutCollidingModifiersWeak.Num() != CollidingModifiers.Num())
210     Вызывает MarkModifierDirty()
211     Возвращает false
215   Объявляет — const TSet<TWeakObjectPtr<UAvaBooleanModifier>> NotCollidingModifiersWeak = CollidingModifiers.Difference(OutCollidingModifiersWeak);
216   Если (!NotCollidingModifiersWeak.IsEmpty())
218     Вызывает MarkModifierDirty()
219     Возвращает false
223 Возвращает false
```

<a id="sym-841488"></a>

## UAvaBooleanModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 228 · function

```
void UAvaBooleanModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 228–245

```
230 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
232 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
234 Объявляет — static const FName ModeName = GET_MEMBER_NAME_CHECKED(UAvaBooleanModifier, Mode);
235 Объявляет — static const FName ChannelName = GET_MEMBER_NAME_CHECKED(UAvaBooleanModifier, Channel);
237 Если (MemberName == ModeName)
239   Вызывает OnModeChanged()
241 Иначе
241   Если (MemberName == ChannelName)
243     Вызывает OnChannelChanged()
```

<a id="sym-841489"></a>

## UAvaBooleanModifier::SetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 248 · function

```
void UAvaBooleanModifier::SetMode(EAvaBooleanMode InMode)
```

AST · строки 248–257

```
250 Если (Mode == InMode)
252   Завершает вызов без значения
255 Записывает в Mode значение InMode
256 Вызывает OnModeChanged()
```

<a id="sym-841490"></a>

## UAvaBooleanModifier::SetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 259 · function

```
void UAvaBooleanModifier::SetChannel(uint8 InChannel)
```

AST · строки 259–268

```
261 Если (Channel == InChannel)
263   Завершает вызов без значения
266 Записывает в Channel значение InChannel
267 Вызывает OnChannelChanged()
```

<a id="sym-841491"></a>

## UAvaBooleanModifier::CreateMaskDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 270 · function

```
void UAvaBooleanModifier::CreateMaskDepth() const
```

AST · строки 270–302

```
273 Если (Mode == EAvaBooleanMode::None)
275   Завершает вызов без значения
278 Объявляет — using namespace UE::Geometry;
280 Объявляет — static const FVector ExtrudeDepth(-FVector::XAxisVector * UAvaBooleanModifier::MinDepth);
283 Вызывает GetMeshComponent()->EditMesh([this](FDynamicMesh3& EditMesh) { FOffsetMeshRegion Extruder(&EditMesh); for (int32 Tid : EditMesh.TriangleIndicesItr()) { Extruder.Triangles.Add(Tid); } Extruder.OffsetPositionFunc = [this](const FVector3d& Position, const FVector3d& VertexVector, int VertexID) { return Position + ExtrudeDepth; }; Extruder.bIsPositiveOffset = true; Extruder.UVScaleFactor = 0.01f; Extruder.bOffsetFullComponentsAsSolids = false; Extruder.Apply(); // move mesh back from half depth MeshTransforms::Translate(EditMesh, -ExtrudeDepth/2); })
```

<a id="sym-841492"></a>

## UAvaBooleanModifier::CreateMaskDepth::__anon1919690c0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 284 · function

```
UAvaBooleanModifier::CreateMaskDepth::__anon1919690c0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 284–301

```
283 Захват лямбды — [this]
285 Объявляет — FOffsetMeshRegion Extruder(&EditMesh);
286 Перебор — for (int32 Tid : EditMesh.TriangleIndicesItr())
288   Вызывает Extruder.Triangles.Add(Tid)
290 Записывает в Extruder.OffsetPositionFunc значение [this](const FVector3d& Position, const FVector3d& VertexVector, int VertexID) { return Position + ExtrudeDepth; }
294 Записывает в Extruder.bIsPositiveOffset значение true
295 Записывает в Extruder.UVScaleFactor значение 0.01f
296 Записывает в Extruder.bOffsetFullComponentsAsSolids значение false
297 Вызывает Extruder.Apply()
300 Вызывает MeshTransforms::Translate(EditMesh, -ExtrudeDepth/2)
```

<a id="sym-841493"></a>

## UAvaBooleanModifier::CreateMaskDepth::__anon1919690c0202::__anon1919690c0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 291 · function

```
UAvaBooleanModifier::CreateMaskDepth::__anon1919690c0202::__anon1919690c0302(const FVector3d& Position, const FVector3d& VertexVector, int VertexID)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [this]
292 Возвращает Position + ExtrudeDepth
```

<a id="sym-841494"></a>

## UAvaBooleanModifier::ApplyInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 304 · function

```
void UAvaBooleanModifier::ApplyInternal()
```

AST · строки 304–437

```
306 Объявляет — UAvaBooleanModifierShared* Shared = GetShared<UAvaBooleanModifierShared>(false);
307 Если (!Shared)
309   Вызывает Fail(LOCTEXT("InvalidSharedObject", "Invalid boolean modifier shared object"))
310   Завершает вызов без значения
313 Объявляет — const bool bIsMasking = Mode != EAvaBooleanMode::None;
316 Если (bIsMasking)
318   Вызывает CreateMaskDepth()
322 Объявляет — TSet<TWeakObjectPtr<UAvaBooleanModifier>> OutCollidingModifiersWeak = Shared->GetIntersectingModifiers(this, &ChannelInfo);
324 Если (!OutCollidingModifiersWeak.IsEmpty())
326   Если (bIsMasking)
328     Перебор — for (const TWeakObjectPtr<UAvaBooleanModifier>& CollidingModifierWeak : OutCollidingModifiersWeak)
330       Объявляет — UAvaBooleanModifier* CollidingModifier = CollidingModifierWeak.Get();
331       Если (!CollidingModifier)
333         Переходит к следующей итерации — continue;
337       Вызывает CollidingModifier->MarkModifierDirty()
340   Иначе
342     Объявляет — using namespace UE::Geometry;
344     Объявляет — TMap<EAvaBooleanMode, FDynamicMesh3> ModeTools;
347     Перебор — for (const TWeakObjectPtr<UAvaBooleanModifier>& CollidingModifierWeak : OutCollidingModifiersWeak)
349       Объявляет — const UAvaBooleanModifier* CollidingModifier = CollidingModifierWeak.Get();
350       Если (!CollidingModifier)
352         Переходит к следующей итерации — continue;
355       Объявляет — const EAvaBooleanMode ToolMode = CollidingModifier->GetMode();
356       Если (ToolMode == EAvaBooleanMode::None)
358         Переходит к следующей итерации — continue;
361       Объявляет — const UDynamicMeshComponent* ToolMeshComponent = CollidingModifier->GetMeshComponent();
362       Если (!ToolMeshComponent)
364         Переходит к следующей итерации — continue;
367       Объявляет — FDynamicMesh3& ModeTool = ModeTools.FindOrAdd(ToolMode);
369       Вызывает ToolMeshComponent->ProcessMesh([ToolMeshComponent, &ModeTool](const FDynamicMesh3& InToolMesh) { FDynamicMesh3 ToolMesh = InToolMesh; MeshTransforms::ApplyTransform(ToolMesh, ToolMeshComponent->GetComponentTransform()); FGeometryScriptAppendMeshOptions AppendOptions; AppendOptions.CombineMode = EGeometryScriptCombineAttributesMode::EnableAllMatching; FMeshIndexMappings TmpMappings; AppendOptions.UpdateAttributesForCombineMode(ModeTool, ToolMesh); FDynamicMeshEditor Editor(&ModeTool); Editor.AppendMesh(&ToolMesh, TmpMappings); })
385     Перебор — for (TPair<EAvaBooleanMode, FDynamicMesh3>& ModeToolPair : ModeTools)
387       Объявляет — FMeshSelfUnion Union(&ModeToolPair.Value);
388       Записывает в Union.WindingThreshold значение 0.5f
389       Записывает в Union.bTrimFlaps значение true
390       Записывает в Union.bSimplifyAlongNewEdges значение true
391       Записывает в Union.SimplificationAngleTolerance значение 0.01
392       Вызывает Union.Compute()
395     Объявляет — FDynamicMesh3 OutputMesh;
396     Вызывает GetMeshComponent()->ProcessMesh([&OutputMesh](const FDynamicMesh3& InEditMesh) { OutputMesh = InEditMesh; })
402     Перебор — for (const TPair<EAvaBooleanMode, FDynamicMesh3>& ModeToolPair : ModeTools)
404       Вызывает UAvaBooleanModifier::ApplyTool(ModeToolPair.Key, ModeToolPair.Value, this, OutputMesh)
407     Вызывает GetMeshComponent()->EditMesh([&OutputMesh](FDynamicMesh3& InEditMesh) { InEditMesh = MoveTemp(OutputMesh); })
415 Объявляет — TSet<TWeakObjectPtr<UAvaBooleanModifier>> NotCollidingModifiersWeak = CollidingModifiers.Difference(OutCollidingModifiersWeak);
416 Перебор — for (const TWeakObjectPtr<UAvaBooleanModifier>& NotCollidingModifierWeak : NotCollidingModifiersWeak)
418   Объявляет — UAvaBooleanModifier* NotCollidingModifier = NotCollidingModifierWeak.Get();
419   Если (!NotCollidingModifier)
421     Переходит к следующей итерации — continue;
425   Если (NotCollidingModifier->GetMode() == EAvaBooleanMode::None)
427     Вызывает NotCollidingModifier->MarkModifierDirty()
431 Записывает в CollidingModifiers значение OutCollidingModifiersWeak
433 Если (const AActor* ActorModified = GetModifiedActor())
435   Записывает в LastTransform значение ActorModified->GetActorTransform()
```

<a id="sym-841495"></a>

## UAvaBooleanModifier::ApplyInternal::__anon1919690c0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 370 · function

```
UAvaBooleanModifier::ApplyInternal::__anon1919690c0402(const FDynamicMesh3& InToolMesh)
```

Лямбда AST · строки 370–381

```
369 Захват лямбды — [ToolMeshComponent, &ModeTool]
371 Объявляет — FDynamicMesh3 ToolMesh = InToolMesh;
372 Вызывает MeshTransforms::ApplyTransform(ToolMesh, ToolMeshComponent->GetComponentTransform())
374 Объявляет — FGeometryScriptAppendMeshOptions AppendOptions;
375 Записывает в AppendOptions.CombineMode значение EGeometryScriptCombineAttributesMode::EnableAllMatching
376 Объявляет — FMeshIndexMappings TmpMappings;
377 Вызывает AppendOptions.UpdateAttributesForCombineMode(ModeTool, ToolMesh)
379 Объявляет — FDynamicMeshEditor Editor(&ModeTool);
380 Вызывает Editor.AppendMesh(&ToolMesh, TmpMappings)
```

<a id="sym-841496"></a>

## UAvaBooleanModifier::ApplyInternal::__anon1919690c0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 397 · function

```
UAvaBooleanModifier::ApplyInternal::__anon1919690c0502(const FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — [&OutputMesh]
398 Записывает в OutputMesh значение InEditMesh
```

<a id="sym-841497"></a>

## UAvaBooleanModifier::ApplyInternal::__anon1919690c0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 408 · function

```
UAvaBooleanModifier::ApplyInternal::__anon1919690c0602(FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [&OutputMesh]
409 Записывает в InEditMesh значение MoveTemp(OutputMesh)
```

<a id="sym-841498"></a>

## UAvaBooleanModifier::OnModeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 439 · function

```
void UAvaBooleanModifier::OnModeChanged()
```

AST · строки 439–445

```
441 Вызывает UpdateMaskVisibility()
442 Вызывает UpdateMaskingMaterials()
443 Вызывает UpdateMaskDelegates()
444 Вызывает OnMaskingOptionsChanged()
```

<a id="sym-841499"></a>

## UAvaBooleanModifier::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 447 · function

```
void UAvaBooleanModifier::OnChannelChanged()
```

AST · строки 447–455

```
449 Если (UAvaBooleanModifierShared* Shared = GetShared<UAvaBooleanModifierShared>(true))
451   Вызывает Shared->UpdateModifierChannel(this)
454 Вызывает OnMaskingOptionsChanged()
```

<a id="sym-841500"></a>

## UAvaBooleanModifier::OnMaskingOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 457 · function

```
void UAvaBooleanModifier::OnMaskingOptionsChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает MarkModifierDirty()
```

<a id="sym-841501"></a>

## UAvaBooleanModifier::SaveOriginalMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 462 · function

```
void UAvaBooleanModifier::SaveOriginalMaterials()
```

AST · строки 462–483

```
464 Если (const UDynamicMeshComponent* DynMeshComp = GetMeshComponent())
466   Объявляет — const int32 MaterialCount = DynMeshComp->GetNumMaterials();
468   Объявляет — TArray<TObjectPtr<UMaterialInterface>> Materials;
469   Цикл — for (int32 MatIdx = 0; MatIdx < MaterialCount; MatIdx++)
471     Объявляет — const UMaterialInterface* Mat = DynMeshComp->GetMaterial(MatIdx);
472     Если (!Mat || Mat != ParametricMaskMaterial.GetMaterial())
474       Вызывает Materials.Add(DynMeshComp->GetMaterial(MatIdx))
478   Если (Materials.Num() == MaterialCount)
480     Записывает в OriginalMaterials значение Materials
```

<a id="sym-841502"></a>

## UAvaBooleanModifier::RestoreOriginalMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 485 · function

```
void UAvaBooleanModifier::RestoreOriginalMaterials()
```

AST · строки 485–501

```
487 Если (UDynamicMeshComponent* DynMeshComp = GetMeshComponent())
489   Объявляет — const int32 MaterialCount = DynMeshComp->GetNumMaterials();
491   Цикл — for (int32 MatIdx = 0; MatIdx < MaterialCount; MatIdx++)
493     Если (OriginalMaterials.IsValidIndex(MatIdx) && DynMeshComp->GetMaterial(MatIdx) == ParametricMaskMaterial.GetMaterial())
495       Вызывает DynMeshComp->SetMaterial(MatIdx, OriginalMaterials[MatIdx].Get())
499   Вызывает OriginalMaterials.Empty()
```

<a id="sym-841503"></a>

## UAvaBooleanModifier::UpdateMaskingMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 503 · function

```
void UAvaBooleanModifier::UpdateMaskingMaterials()
```

AST · строки 503–546

```
505 Вызывает RestoreOriginalMaterials()
507 Объявляет — const bool bIsMasking = (Mode != EAvaBooleanMode::None) && IsModifierEnabled();
509 Если (bIsMasking)
511   Объявляет — FLinearColor MaskColor;
512   Выбор ветви — switch(Mode)
514     Ветка EAvaBooleanMode::Intersect
515       Записывает в MaskColor значение FLinearColor::Blue
516       Выходит из ближайшего цикла или switch — break;
517     Ветка EAvaBooleanMode::Subtract
518       Записывает в MaskColor значение FLinearColor::Red
519       Выходит из ближайшего цикла или switch — break;
520     Ветка EAvaBooleanMode::Union
521       Записывает в MaskColor значение FLinearColor::Green
522       Выходит из ближайшего цикла или switch — break;
523     Ветка default
524       Завершает вызов без значения
527   Записывает в MaskColor.A значение 0.03f
529   Записывает в ParametricMaskMaterial.MaskColor значение MaskColor
530   Вызывает ParametricMaskMaterial.ApplyChanges()
532   Если (UDynamicMeshComponent* DynMeshComp = GetMeshComponent())
534     Объявляет — const int32 MaterialCount = DynMeshComp->GetNumMaterials();
537     Вызывает SaveOriginalMaterials()
540     Цикл — for (int32 MatIdx = 0; MatIdx < MaterialCount; MatIdx++)
542       Вызывает DynMeshComp->SetMaterial(MatIdx, ParametricMaskMaterial.GetMaterial())
```

<a id="sym-841504"></a>

## UAvaBooleanModifier::UpdateMaskDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 548 · function

```
void UAvaBooleanModifier::UpdateMaskDelegates()
```

AST · строки 548–562

```
550 Объявляет — const bool bIsMasking = (Mode != EAvaBooleanMode::None) && IsModifierEnabled();
552 Если (bIsMasking)
554   Вызывает UAvaShapeDynamicMeshBase::OnMaskVisibility.AddUObject(this, &UAvaBooleanModifier::OnMaskVisibilityChange)
555   Вызывает UAvaShapeDynamicMeshBase::OnMaskEnabled.Broadcast(GetModifiedActor())
557 Иначе
559   Вызывает UAvaShapeDynamicMeshBase::OnMaskVisibility.RemoveAll(this)
560   Вызывает UAvaShapeDynamicMeshBase::OnMaskDisabled.Broadcast(GetModifiedActor())
```

<a id="sym-841505"></a>

## UAvaBooleanModifier::UpdateMaskVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 564 · function

```
void UAvaBooleanModifier::UpdateMaskVisibility()
```

AST · строки 564–588

```
566 Если (AActor* ActorModified = GetModifiedActor())
568   Если (UActorModifierVisibilityShared* VisibilityShared = GetShared<UActorModifierVisibilityShared>(true))
570     Если (Mode != EAvaBooleanMode::None)
573       Если (IsModifierEnabled())
575         Вызывает VisibilityShared->SaveActorState(this, ActorModified)
576         Вызывает VisibilityShared->SetActorVisibility(this, ActorModified, true, false, EActorModifierVisibilityActor::Game)
577         Завершает вызов без значения
582     Если (VisibilityShared->IsActorStateSaved(this, ActorModified))
584       Вызывает VisibilityShared->RestoreActorState(this, ActorModified)
```

<a id="sym-841506"></a>

## UAvaBooleanModifier::ApplyTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 590 · function

```
void UAvaBooleanModifier::ApplyTool(EAvaBooleanMode InMode,const UE::Geometry::FDynamicMesh3 & InModeTool,const UAvaBooleanModifier * InTarget,UE::Geometry::FDynamicMesh3 & OutMesh)
```

AST · строки 590–653

```
592 Если (!IsValid(InTarget) || !InTarget->GetMeshComponent() || InTarget->GetMode() != EAvaBooleanMode::None)
596   Завершает вызов без значения
599 Объявляет — using namespace UE::Geometry;
601 Объявляет — UDynamicMeshComponent* TargetDynMesh = InTarget->GetMeshComponent();
603 Вызывает TargetDynMesh->ProcessMesh([TargetDynMesh, InMode, &InModeTool, &OutMesh](const FDynamicMesh3& InSourceMesh) { FTransformSRT3d SourceTransform(TargetDynMesh->GetComponentTransform()); FMeshBoolean::EBooleanOp Operation; switch (InMode) { case EAvaBooleanMode::Intersect: { Operation = FMeshBoolean::EBooleanOp::Intersect; } break; case EAvaBooleanMode::Subtract: { Operation = FMeshBoolean::EBooleanOp::Difference; } break; case EAvaBooleanMode::Union: { Operation = FMeshBoolean::EBooleanOp::Union; } break; default: return; } FMeshBoolean MeshBoolean( &OutMesh , SourceTransform , &InModeTool , FTransform::Identity , &OutMesh , Operation ); MeshBoolean.bPutResultInInputSpace = true; MeshBoolean.bSimplifyAlongNewEdges = true; MeshBoolean.bWeldSharedEdges = true; MeshBoolean.bCollapseDegenerateEdgesOnCut = true; MeshBoolean.bPreserveTriangleGroups = true; MeshBoolean.bTrackAllNewEdges = false; MeshBoolean.Compute(); if (OutMesh.TriangleCount() > 0) { // Boolean result is in the space of TargetTransform, so invert that MeshTransforms::ApplyTransformInverse(OutMesh, SourceTransform, true); } })
```

<a id="sym-841507"></a>

## UAvaBooleanModifier::ApplyTool::__anon1919690c0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaBooleanModifier.cpp, строка 604 · function

```
UAvaBooleanModifier::ApplyTool::__anon1919690c0702(const FDynamicMesh3& InSourceMesh)
```

Лямбда AST · строки 604–652

```
603 Захват лямбды — [TargetDynMesh, InMode, &InModeTool, &OutMesh]
605 Объявляет — FTransformSRT3d SourceTransform(TargetDynMesh->GetComponentTransform());
607 Объявляет — FMeshBoolean::EBooleanOp Operation;
608 Выбор ветви — switch (InMode)
610   Ветка EAvaBooleanMode::Intersect
612     Записывает в Operation значение FMeshBoolean::EBooleanOp::Intersect
614     Выходит из ближайшего цикла или switch — break;
616   Ветка EAvaBooleanMode::Subtract
618     Записывает в Operation значение FMeshBoolean::EBooleanOp::Difference
620     Выходит из ближайшего цикла или switch — break;
622   Ветка EAvaBooleanMode::Union
624     Записывает в Operation значение FMeshBoolean::EBooleanOp::Union
626     Выходит из ближайшего цикла или switch — break;
628   Ветка default
628     Завершает вызов без значения
631 Объявляет — FMeshBoolean MeshBoolean( &OutMesh , SourceTransform , &InModeTool , FTransform::Identity , &OutMesh , Operation );
639 Записывает в MeshBoolean.bPutResultInInputSpace значение true
640 Записывает в MeshBoolean.bSimplifyAlongNewEdges значение true
641 Записывает в MeshBoolean.bWeldSharedEdges значение true
642 Записывает в MeshBoolean.bCollapseDegenerateEdgesOnCut значение true
643 Записывает в MeshBoolean.bPreserveTriangleGroups значение true
644 Записывает в MeshBoolean.bTrackAllNewEdges значение false
645 Вызывает MeshBoolean.Compute()
647 Если (OutMesh.TriangleCount() > 0)
650   Вызывает MeshTransforms::ApplyTransformInverse(OutMesh, SourceTransform, true)
```

<a id="sym-841508"></a>

## FAvaDynamicMeshConverterModifierComponentState::FAvaDynamicMeshConverterModifierComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 21 · function

```
FAvaDynamicMeshConverterModifierComponentState::FAvaDynamicMeshConverterModifierComponentState(UPrimitiveComponent * InPrimitiveComponent)
```

AST · строки 21–34

```
22 Инициализирует — : Component(InPrimitiveComponent)
24 Если (Component.IsValid())
26   Записывает в bComponentVisible значение InPrimitiveComponent->GetVisibleFlag()
27   Записывает в bComponentHiddenInGame значение InPrimitiveComponent->bHiddenInGame
29   Цикл — for (int32 Index = 0; Index < InPrimitiveComponent->GetNumMaterials(); Index++)
31     Вызывает ComponentMaterialsWeak.Add(InPrimitiveComponent->GetMaterial(Index))
```

<a id="sym-841509"></a>

## FAvaDynamicMeshConverterModifierComponentState::UpdateRelativeTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 36 · function

```
void FAvaDynamicMeshConverterModifierComponentState::UpdateRelativeTransform(const FTransform & InParentTransform)
```

AST · строки 36–42

```
38 Если (const UPrimitiveComponent* PrimitiveComponent = Component.Get())
40   Записывает в ActorRelativeTransform значение PrimitiveComponent->GetComponentTransform().GetRelativeTransform(InParentTransform)
```

<a id="sym-841510"></a>

## UAvaDynamicMeshConverterModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 44 · function

```
void UAvaDynamicMeshConverterModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 44–59

```
46 Вызывает Super::OnModifierCDOSetup(InMetadata)
48 Вызывает InMetadata.SetName(TEXT("DynamicMeshConverter"))
49 Вызывает InMetadata.SetCategory(TEXT("Conversion"))
50 Вызывает InMetadata.AllowTick(true)
51 Ветка препроцессора — #if WITH_EDITOR
52   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Dynamic Mesh Converter"))
53   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Converts various actor mesh types into a single dynamic mesh, this is a heavy operation"))
55 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { return InActor && !InActor->FindComponentByClass<UDynamicMeshComponent>(); })
```

<a id="sym-841511"></a>

## UAvaDynamicMeshConverterModifier::OnModifierCDOSetup::__anon257ad9760102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 56 · function

```
bool UAvaDynamicMeshConverterModifier::OnModifierCDOSetup::__anon257ad9760102(const AActor* InActor)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Возвращает InActor && !InActor->FindComponentByClass<UDynamicMeshComponent>()
```

<a id="sym-841512"></a>

## UAvaDynamicMeshConverterModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 61 · function

```
void UAvaDynamicMeshConverterModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 61–76

```
63 Вызывает Super::OnModifierAdded(InReason)
65 Вызывает AddDynamicMeshComponent()
67 Вызывает AddExtension<FActorModifierRenderStateUpdateExtension>(this)
69 Если (FActorModifierSceneTreeUpdateExtension* SceneExtension = AddExtension<FActorModifierSceneTreeUpdateExtension>(this))
71   Записывает в TrackedActor.ReferenceContainer значение EActorModifierReferenceContainer::Other
72   Записывает в TrackedActor.ReferenceActorWeak значение SourceActorWeak.Get()
73   Записывает в TrackedActor.bSkipHiddenActors значение false
74   Вызывает SceneExtension->TrackSceneTree(0, &TrackedActor)
```

<a id="sym-841513"></a>

## UAvaDynamicMeshConverterModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 78 · function

```
void UAvaDynamicMeshConverterModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 78–90

```
80 Вызывает Super::OnModifierEnabled(InReason)
82 Если (bComponentCreated)
84   Если (UDynamicMeshComponent* PrimitiveComponent = GetMeshComponent())
86     Вызывает PrimitiveComponent->SetVisibleFlag(true)
87     Вызывает PrimitiveComponent->SetHiddenInGame(false)
```

<a id="sym-841514"></a>

## UAvaDynamicMeshConverterModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 92 · function

```
void UAvaDynamicMeshConverterModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 92–104

```
94 Вызывает Super::OnModifierDisabled(InReason)
96 Если (bComponentCreated)
98   Если (UDynamicMeshComponent* PrimitiveComponent = GetMeshComponent())
100     Вызывает PrimitiveComponent->SetVisibleFlag(false)
101     Вызывает PrimitiveComponent->SetHiddenInGame(true)
```

<a id="sym-841515"></a>

## UAvaDynamicMeshConverterModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 106 · function

```
void UAvaDynamicMeshConverterModifier::RestorePreState()
```

AST · строки 106–118

```
108 Вызывает UAvaGeometryBaseModifier::RestorePreState()
110 Перебор — for (FAvaDynamicMeshConverterModifierComponentState& ConvertedComponent : ConvertedComponents)
112   Если (UPrimitiveComponent* PrimitiveComponent = ConvertedComponent.Component.Get())
114     Вызывает PrimitiveComponent->SetHiddenInGame(ConvertedComponent.bComponentHiddenInGame)
115     Вызывает PrimitiveComponent->SetVisibility(ConvertedComponent.bComponentVisible)
```

<a id="sym-841516"></a>

## UAvaDynamicMeshConverterModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 120 · function

```
void UAvaDynamicMeshConverterModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST · строки 120–125

```
122 Вызывает Super::OnModifierRemoved(InReason)
124 Вызывает RemoveDynamicMeshComponent()
```

<a id="sym-841517"></a>

## UAvaDynamicMeshConverterModifier::IsModifierDirtyable

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 127 · function

```
bool UAvaDynamicMeshConverterModifier::IsModifierDirtyable() const
```

AST · строки 127–177

```
129 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
131 Если (UpdateInterval > 0 && CurrentTime - LastTransformUpdateTime > UpdateInterval)
134   Записывает в const_cast<UAvaDynamicMeshConverterModifier*>(this)->LastTransformUpdateTime значение CurrentTime
136   Перебор — for (const FAvaDynamicMeshConverterModifierComponentState& ConvertedComponent : ConvertedComponents)
138     Объявляет — UPrimitiveComponent* PrimitiveComponent = ConvertedComponent.Component.Get();
139     Если (!PrimitiveComponent)
141       Переходит к следующей итерации — continue;
144     Объявляет — const AActor* ChildActor = PrimitiveComponent->GetOwner();
145     Если (!ChildActor)
147       Переходит к следующей итерации — continue;
150     Объявляет — const UDynamicMeshComponent* DynamicMeshComponent = GetMeshComponent();
151     Если (!DynamicMeshComponent)
153       Переходит к следующей итерации — continue;
157     Объявляет — const FTransform ExpectedTransform = PrimitiveComponent->GetComponentTransform().GetRelativeTransform(DynamicMeshComponent->GetComponentTransform());
158     Если (!ConvertedComponent.ActorRelativeTransform.Equals(ExpectedTransform, 0.01))
160       Возвращает true
164     Объявляет — FAvaDynamicMeshConverterModifierComponentState NewState(PrimitiveComponent);
165     Цикл — for (int32 Index = 0; Index < ConvertedComponent.ComponentMaterialsWeak.Num(); Index++)
167       Если (!NewState.ComponentMaterialsWeak.IsValidIndex(Index) || ConvertedComponent.ComponentMaterialsWeak[Index] != NewState.ComponentMaterialsWeak[Index])
170         Возвращает true
176 Возвращает Super::IsModifierDirtyable()
```

<a id="sym-841518"></a>

## UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 179 · function

```
void UAvaDynamicMeshConverterModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 179–185

```
181 Если (bIncludeAttachedActors)
183   Вызывает MarkModifierDirty()
```

<a id="sym-841519"></a>

## UAvaDynamicMeshConverterModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 187 · function

```
void UAvaDynamicMeshConverterModifier::Apply()
```

AST · строки 187–230

```
189 Если (!IsMeshValid())
191   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
192   Завершает вызов без значения
195 Объявляет — UDynamicMeshComponent* DynMeshComponent = GetMeshComponent();
197 Если (!IsValid(DynMeshComponent))
199   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
200   Завершает вызов без значения
203 Объявляет — TArray<TWeakObjectPtr<UMaterialInterface>> MaterialsWeak;
204 Если (!ConvertComponents(MaterialsWeak))
206   Вызывает Fail(LOCTEXT("ConversionFailed", "Conversion to dynamic mesh failed"))
207   Завершает вызов без значения
210 Цикл — for (int32 MatIndex = 0; MatIndex < MaterialsWeak.Num(); MatIndex++)
212   Объявляет — UMaterialInterface* Material = MaterialsWeak[MatIndex].Get();
213   Вызывает DynMeshComponent->SetMaterial(MatIndex, Material)
217 Если (bHideConvertedMesh)
219   Перебор — for (const FAvaDynamicMeshConverterModifierComponentState& ConvertedComponent : ConvertedComponents)
221     Если (UPrimitiveComponent* PrimitiveComponent = ConvertedComponent.Component.Get())
223       Вызывает PrimitiveComponent->SetVisibility(false)
224       Вызывает PrimitiveComponent->SetHiddenInGame(true)
229 Вызывает Next()
```

<a id="sym-841520"></a>

## UAvaDynamicMeshConverterModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 233 · function

```
void UAvaDynamicMeshConverterModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 233–245

```
235 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
237 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
239 Объявляет — static const FName SourceActorName = GET_MEMBER_NAME_CHECKED(UAvaDynamicMeshConverterModifier, SourceActorWeak);
241 Если (MemberName == SourceActorName)
243   Вызывает OnSourceActorChanged()
```

<a id="sym-841521"></a>

## UAvaDynamicMeshConverterModifier::ConvertToStaticMeshAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 247 · function

```
void UAvaDynamicMeshConverterModifier::ConvertToStaticMeshAsset()
```

AST · строки 247–326

```
249 Объявляет — using namespace UE::Geometry;
251 Объявляет — UDynamicMeshComponent* DynMeshComponent = GetMeshComponent();
252 Объявляет — const AActor* OwningActor = GetModifiedActor();
254 Если (!OwningActor || !DynMeshComponent)
256   Завершает вызов без значения
260 Объявляет — const FString NewNameSuggestion = TEXT("SM_MotionDesign_") + OwningActor->GetActorNameOrLabel();
261 Объявляет — FString PackageName = FString(TEXT("/Game/Meshes/")) + NewNameSuggestion;
262 Объявляет — FString AssetName;
264 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
265 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, TEXT(""), PackageName, AssetName)
267 Объявляет — const TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("ConvertToStaticMeshPickName", "Choose New StaticMesh Location")) .DefaultAssetPath(FText::FromString(PackageName));
272 Если (PickAssetPathWidget->ShowModal() != EAppReturnType::Ok)
274   Завершает вызов без значения
278 Объявляет — FString UserPackageName = PickAssetPathWidget->GetFullAssetPath().ToString();
279 Объявляет — FName MeshName(*FPackageName::GetLongPackageAssetName(UserPackageName));
282 Если (MeshName == NAME_None)
285   Записывает в UserPackageName значение PackageName
286   Записывает в MeshName значение *AssetName
289 Объявляет — const FDynamicMesh3* MeshIn = DynMeshComponent->GetMesh();
292 Если (!MeshIn || MeshIn->TriangleCount() == 0)
294   Завершает вызов без значения
298 Объявляет — UPackage* Package = CreatePackage(*UserPackageName);
299 Вызывает check(Package)
302 Объявляет — UStaticMesh* DestinationMesh = NewObject<UStaticMesh>(Package, MeshName, RF_Public | RF_Standalone);
303 Объявляет — UDynamicMesh* SourceMesh = DynMeshComponent->GetDynamicMesh();
306 Объявляет — FGeometryScriptCopyMeshToAssetOptions AssetOptions;
307 Записывает в AssetOptions.bReplaceMaterials значение false
308 Записывает в AssetOptions.bEnableRecomputeNormals значение false
309 Записывает в AssetOptions.bEnableRecomputeTangents значение false
310 Записывает в AssetOptions.bEnableRemoveDegenerates значение true
313 Объявляет — FGeometryScriptMeshWriteLOD TargetLOD;
314 Записывает в TargetLOD.LODIndex значение 0
316 Объявляет — EGeometryScriptOutcomePins OutResult;
318 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh(SourceMesh, DestinationMesh, AssetOptions, TargetLOD, OutResult)
319 Записывает в DestinationMesh->GetBodySetup()->AggGeom значение DynMeshComponent->GetBodySetup()->AggGeom
321 Если (OutResult == EGeometryScriptOutcomePins::Success)
324   Вызывает FAssetRegistryModule::AssetCreated(DestinationMesh)
```

<a id="sym-841522"></a>

## UAvaDynamicMeshConverterModifier::SetSourceActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 329 · function

```
void UAvaDynamicMeshConverterModifier::SetSourceActorWeak(const TWeakObjectPtr<AActor> & InActor)
```

AST · строки 329–338

```
331 Если (InActor.Get() == SourceActorWeak.Get())
333   Завершает вызов без значения
336 Записывает в SourceActorWeak значение InActor
337 Вызывает OnSourceActorChanged()
```

<a id="sym-841523"></a>

## UAvaDynamicMeshConverterModifier::SetComponentTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 340 · function

```
void UAvaDynamicMeshConverterModifier::SetComponentTypes(const TSet<EAvaDynamicMeshConverterModifierType> & InTypes)
```

AST · строки 340–350

```
342 Объявляет — EAvaDynamicMeshConverterModifierType NewComponentType = EAvaDynamicMeshConverterModifierType::None;
344 Перебор — for (const EAvaDynamicMeshConverterModifierType Type : InTypes)
346   Вызывает EnumAddFlags(NewComponentType, Type)
349 Вызывает SetComponentType(static_cast<int32>(NewComponentType))
```

<a id="sym-841524"></a>

## UAvaDynamicMeshConverterModifier::GetComponentTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 352 · function

```
TSet<EAvaDynamicMeshConverterModifierType> UAvaDynamicMeshConverterModifier::GetComponentTypes() const
```

AST · строки 352–372

```
354 Объявляет — TSet<EAvaDynamicMeshConverterModifierType> ComponentTypes { EAvaDynamicMeshConverterModifierType::StaticMeshComponent, EAvaDynamicMeshConverterModifierType::DynamicMeshComponent, EAvaDynamicMeshConverterModifierType::SkeletalMeshComponent, EAvaDynamicMeshConverterModifierType::BrushComponent, EAvaDynamicMeshConverterModifierType::ProceduralMeshComponent };
363 Цикл — for (TSet<EAvaDynamicMeshConverterModifierType>::TIterator It(ComponentTypes); It; ++It)
365   Если (!HasFlag(*It))
367     Вызывает It.RemoveCurrent()
371 Возвращает ComponentTypes
```

<a id="sym-841525"></a>

## UAvaDynamicMeshConverterModifier::SetComponentType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 374 · function

```
void UAvaDynamicMeshConverterModifier::SetComponentType(int32 InComponentType)
```

AST · строки 374–383

```
376 Если (ComponentType == InComponentType)
378   Завершает вызов без значения
381 Записывает в ComponentType значение InComponentType
382 Вызывает MarkModifierDirty()
```

<a id="sym-841526"></a>

## UAvaDynamicMeshConverterModifier::SetFilterActorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 385 · function

```
void UAvaDynamicMeshConverterModifier::SetFilterActorMode(EAvaDynamicMeshConverterModifierFilter InFilter)
```

AST · строки 385–394

```
387 Если (FilterActorMode == InFilter)
389   Завершает вызов без значения
392 Записывает в FilterActorMode значение InFilter
393 Вызывает MarkModifierDirty()
```

<a id="sym-841527"></a>

## UAvaDynamicMeshConverterModifier::SetFilterActorClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 396 · function

```
void UAvaDynamicMeshConverterModifier::SetFilterActorClasses(const TSet<TSubclassOf<AActor>> & InClasses)
```

AST · строки 396–405

```
398 Если (FilterActorClasses.Includes(InClasses) && FilterActorClasses.Num() == InClasses.Num())
400   Завершает вызов без значения
403 Записывает в FilterActorClasses значение InClasses
404 Вызывает MarkModifierDirty()
```

<a id="sym-841528"></a>

## UAvaDynamicMeshConverterModifier::SetIncludeAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 407 · function

```
void UAvaDynamicMeshConverterModifier::SetIncludeAttachedActors(bool bInInclude)
```

AST · строки 407–416

```
409 Если (bIncludeAttachedActors == bInInclude)
411   Завершает вызов без значения
414 Записывает в bIncludeAttachedActors значение bInInclude
415 Вызывает MarkModifierDirty()
```

<a id="sym-841529"></a>

## UAvaDynamicMeshConverterModifier::SetHideConvertedMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 418 · function

```
void UAvaDynamicMeshConverterModifier::SetHideConvertedMesh(bool bInHide)
```

AST · строки 418–427

```
420 Если (bHideConvertedMesh == bInHide)
422   Завершает вызов без значения
425 Записывает в bHideConvertedMesh значение bInHide
426 Вызывает MarkModifierDirty()
```

<a id="sym-841530"></a>

## UAvaDynamicMeshConverterModifier::SetUpdateInterval

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 429 · function

```
void UAvaDynamicMeshConverterModifier::SetUpdateInterval(float InInterval)
```

AST · строки 429–439

```
431 Записывает в InInterval значение FMath::Max(0.f, InInterval)
432 Если (FMath::IsNearlyEqual(UpdateInterval, InInterval))
434   Завершает вызов без значения
437 Записывает в UpdateInterval значение InInterval
438 Вызывает MarkModifierDirty()
```

<a id="sym-841531"></a>

## UAvaDynamicMeshConverterModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 441 · function

```
void UAvaDynamicMeshConverterModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 441–474

```
443 Если (!IsValid(InActor) || !IsValid(InComponent))
445   Завершает вызов без значения
448 Объявляет — const UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InComponent);
449 Если (!PrimitiveComponent)
451   Завершает вызов без значения
454 Объявляет — const UDynamicMeshComponent* DynamicMeshComponent = GetMeshComponent();
455 Если (PrimitiveComponent == DynamicMeshComponent)
457   Завершает вызов без значения
460 Объявляет — const AActor* SourceActor = SourceActorWeak.Get();
461 Если (!SourceActor)
463   Завершает вызов без значения
466 Объявляет — const bool bIsSourceActor = InActor == SourceActor;
467 Объявляет — const bool bIsAttachedToSourceActor = bIncludeAttachedActors && InActor->IsAttachedTo(SourceActor);
468 Если (!bIsSourceActor && !bIsAttachedToSourceActor)
470   Завершает вызов без значения
473 Вызывает MarkModifierDirty()
```

<a id="sym-841532"></a>

## UAvaDynamicMeshConverterModifier::OnSourceActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 476 · function

```
void UAvaDynamicMeshConverterModifier::OnSourceActorChanged()
```

AST · строки 476–493

```
478 Объявляет — AActor* SourceActor = SourceActorWeak.Get();
479 Объявляет — const AActor* ActorModified = GetModifiedActor();
481 Если (!SourceActor || !ActorModified)
483   Завершает вызов без значения
486 Записывает в bHideConvertedMesh значение SourceActor == ActorModified || SourceActor->IsAttachedTo(ActorModified)
488 Если (const FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
490   Записывает в TrackedActor.ReferenceActorWeak значение SourceActor
491   Вызывает SceneExtension->CheckTrackedActorUpdate(0)
```

<a id="sym-841533"></a>

## UAvaDynamicMeshConverterModifier::ConvertComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 495 · function

```
bool UAvaDynamicMeshConverterModifier::ConvertComponents(TArray<TWeakObjectPtr<UMaterialInterface>> & OutMaterialsWeak)
```

AST · строки 495–573

```
497 Если (!IsMeshValid() || !SourceActorWeak.IsValid())
499   Возвращает false
502 Объявляет — TSet<FAvaDynamicMeshConverterModifierComponentState> NewConvertedComponents;
503 Вызывает NewConvertedComponents.Reserve(ConvertedComponents.Num())
505 Вызывает MeshBuilder.Reset()
507 Объявляет — UDynamicMeshComponent* DynamicMeshComponent = GetMeshComponent();
508 Объявляет — const FTransform SourceTransform = DynamicMeshComponent->GetComponentTransform();
511 Объявляет — TArray<AActor*> FilteredActors;
512 Вызывает GetFilteredActors(FilteredActors)
514 Объявляет — auto FindOrAddComponentState = [this, &SourceTransform, &NewConvertedComponents](UPrimitiveComponent* InComponent) { FAvaDynamicMeshConverterModifierComponentState NewState(InComponent); if (FAvaDynamicMeshConverterModifierComponentState* OldState = ConvertedComponents.Find(NewState)) { OldState->UpdateRelativeTransform(SourceTransform); NewConvertedComponents.Emplace(*OldState); } else { NewState.UpdateRelativeTransform(SourceTransform); NewConvertedComponents.Emplace(NewState); } };
529 Объявляет — ECEMeshBuilderComponentType ComponentTypes = ECEMeshBuilderComponentType::None;
531 Если (HasFlag(EAvaDynamicMeshConverterModifierType::StaticMeshComponent))
533   Вызывает EnumAddFlags(ComponentTypes, ECEMeshBuilderComponentType::StaticMeshComponent)
536 Если (HasFlag(EAvaDynamicMeshConverterModifierType::DynamicMeshComponent))
538   Вызывает EnumAddFlags(ComponentTypes, ECEMeshBuilderComponentType::DynamicMeshComponent)
541 Если (HasFlag(EAvaDynamicMeshConverterModifierType::SkeletalMeshComponent))
543   Вызывает EnumAddFlags(ComponentTypes, ECEMeshBuilderComponentType::SkeletalMeshComponent)
546 Если (HasFlag(EAvaDynamicMeshConverterModifierType::BrushComponent))
548   Вызывает EnumAddFlags(ComponentTypes, ECEMeshBuilderComponentType::BrushComponent)
551 Если (HasFlag(EAvaDynamicMeshConverterModifierType::ProceduralMeshComponent))
553   Вызывает EnumAddFlags(ComponentTypes, ECEMeshBuilderComponentType::ProceduralMeshComponent)
556 Объявляет — FCEMeshBuilder::FCEMeshBuilderAppendParams AppendParams;
557 Записывает в AppendParams.ComponentTypes значение ComponentTypes
558 Вызывает AppendParams.ExcludeComponents.Add(GetMeshComponent())
560 Перебор — for (const AActor* FilteredActor : FilteredActors)
562   Перебор — for (UPrimitiveComponent* PrimitiveComponent : MeshBuilder.AppendActor(FilteredActor, SourceTransform, AppendParams))
564     Вызывает FindOrAddComponentState(PrimitiveComponent)
568 Записывает в ConvertedComponents значение MoveTemp(NewConvertedComponents)
570 Объявляет — FCEMeshBuilder::FCEMeshBuilderParams BuilderParams;
571 Записывает в BuilderParams.bNotifyMeshChangeEvents значение true
572 Возвращает MeshBuilder.BuildDynamicMesh(DynamicMeshComponent->GetDynamicMesh(), OutMaterialsWeak, BuilderParams)
```

<a id="sym-841534"></a>

## UAvaDynamicMeshConverterModifier::ConvertComponents::__anon257ad9760202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 515 · function

```
UAvaDynamicMeshConverterModifier::ConvertComponents::__anon257ad9760202(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 515–527

```
514 Захват лямбды — [this, &SourceTransform, &NewConvertedComponents]
516 Объявляет — FAvaDynamicMeshConverterModifierComponentState NewState(InComponent);
517 Если (FAvaDynamicMeshConverterModifierComponentState* OldState = ConvertedComponents.Find(NewState))
519   Вызывает OldState->UpdateRelativeTransform(SourceTransform)
520   Вызывает NewConvertedComponents.Emplace(*OldState)
522 Иначе
524   Вызывает NewState.UpdateRelativeTransform(SourceTransform)
525   Вызывает NewConvertedComponents.Emplace(NewState)
```

<a id="sym-841535"></a>

## UAvaDynamicMeshConverterModifier::HasFlag

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 575 · function

```
bool UAvaDynamicMeshConverterModifier::HasFlag(EAvaDynamicMeshConverterModifierType InFlag) const
```

AST · строки 575–578

```
577 Возвращает EnumHasAnyFlags(static_cast<EAvaDynamicMeshConverterModifierType>(ComponentType), InFlag)
```

<a id="sym-841536"></a>

## UAvaDynamicMeshConverterModifier::AddDynamicMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 580 · function

```
void UAvaDynamicMeshConverterModifier::AddDynamicMeshComponent()
```

AST · строки 580–633

```
582 Объявляет — UDynamicMeshComponent* DynMeshComponent = GetMeshComponent();
584 Если (DynMeshComponent)
586   Завершает вызов без значения
589 Объявляет — AActor* ActorModified = GetModifiedActor();
591 Если (!IsValid(ActorModified))
593   Завершает вызов без значения
596 Ветка препроцессора — #if WITH_EDITOR
597   Вызывает ActorModified->Modify()
598   Вызывает Modify()
601 Объявляет — const UClass* const NewComponentClass = UDynamicMeshComponent::StaticClass();
604 Записывает в DynMeshComponent значение NewObject<UDynamicMeshComponent>(ActorModified , NewComponentClass , MakeUniqueObjectName(ActorModified, NewComponentClass, TEXT("DynamicMeshComponent")) , RF_Transactional)
610 Вызывает ActorModified->AddInstanceComponent(DynMeshComponent)
611 Вызывает DynMeshComponent->OnComponentCreated()
612 Вызывает DynMeshComponent->RegisterComponent()
614 Если (USceneComponent* RootComponent = ActorModified->GetRootComponent())
616   Объявляет — static const FAttachmentTransformRules AttachRules(EAttachmentRule::SnapToTarget, EAttachmentRule::SnapToTarget, EAttachmentRule::SnapToTarget, false);
617   Вызывает DynMeshComponent->AttachToComponent(RootComponent, AttachRules)
619 Иначе
621   Вызывает ActorModified->SetRootComponent(DynMeshComponent)
624 Вызывает DynMeshComponent->SetCollisionProfileName(UCollisionProfile::BlockAll_ProfileName)
625 Вызывает DynMeshComponent->SetGenerateOverlapEvents(true)
627 Ветка препроцессора — #if WITH_EDITOR
629   Вызывает ActorModified->RerunConstructionScripts()
632 Записывает в bComponentCreated значение true
```

<a id="sym-841537"></a>

## UAvaDynamicMeshConverterModifier::RemoveDynamicMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 635 · function

```
void UAvaDynamicMeshConverterModifier::RemoveDynamicMeshComponent()
```

AST · строки 635–669

```
637 Объявляет — UDynamicMeshComponent* DynMeshComponent = GetMeshComponent();
639 Если (!DynMeshComponent)
641   Завершает вызов без значения
645 Если (!bComponentCreated)
647   Завершает вызов без значения
650 Объявляет — AActor* ActorModified = GetModifiedActor();
652 Если (!IsValid(ActorModified))
654   Завершает вызов без значения
657 Ветка препроцессора — #if WITH_EDITOR
658   Вызывает ActorModified->Modify()
659   Вызывает Modify()
662 Объявляет — const FDetachmentTransformRules DetachRules(EDetachmentRule::KeepWorld, false);
663 Вызывает DynMeshComponent->DetachFromComponent(DetachRules)
665 Вызывает ActorModified->RemoveInstanceComponent(DynMeshComponent)
666 Вызывает DynMeshComponent->DestroyComponent(false)
668 Записывает в bComponentCreated значение false
```

<a id="sym-841538"></a>

## UAvaDynamicMeshConverterModifier::GetFilteredActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaDynamicMeshConverterModifier.cpp, строка 671 · function

```
void UAvaDynamicMeshConverterModifier::GetFilteredActors(TArray<AActor * > & OutActors) const
```

AST · строки 671–708

```
673 Если (AActor* OriginActor = SourceActorWeak.Get())
675   Вызывает OutActors.Add(OriginActor)
676   Если (bIncludeAttachedActors)
678     Вызывает OriginActor->GetAttachedActors(OutActors, false, true)
681   Если (FilterActorMode != EAvaDynamicMeshConverterModifierFilter::None)
683     Цикл — for (int32 Idx = OutActors.Num() - 1; Idx >= 0; Idx--)
685       Объявляет — const AActor* CurrentActor = OutActors[Idx];
686       Если (!IsValid(CurrentActor))
688         Переходит к следующей итерации — continue;
691       Если (FilterActorMode == EAvaDynamicMeshConverterModifierFilter::Include)
693         Если (!FilterActorClasses.Contains(CurrentActor->GetClass()))
695           Вызывает OutActors.RemoveAt(Idx)
698       Иначе
700         Если (FilterActorClasses.Contains(CurrentActor->GetClass()))
702           Вызывает OutActors.RemoveAt(Idx)
```

<a id="sym-841539"></a>

## UAvaExtrudeModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 38 · function

```
void UAvaExtrudeModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 38–65

```
40 Вызывает Super::OnModifierCDOSetup(InMetadata)
42 Вызывает InMetadata.SetName(TEXT("Extrude"))
43 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Extrude"))
46   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Duplicates and moves points and triangles following their normal direction"))
49 Вызывает InMetadata.DisallowBefore(TEXT("Outline"))
50 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { bool bSupported = false; if(InActor) { if (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>()) { DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& ProcessMesh) { bSupported = ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0; }); } } return bSupported; })
```

<a id="sym-841540"></a>

## UAvaExtrudeModifier::OnModifierCDOSetup::__anoncdd04fad0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 51 · function

```
bool UAvaExtrudeModifier::OnModifierCDOSetup::__anoncdd04fad0102(const AActor* InActor)
```

Лямбда AST · строки 51–64

```
50 Захват лямбды — []
52 Объявляет — bool bSupported = false;
53 Если (InActor)
55   Если (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>())
57     Вызывает DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& ProcessMesh) { bSupported = ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0; })
63 Возвращает bSupported
```

<a id="sym-841541"></a>

## UAvaExtrudeModifier::OnModifierCDOSetup::__anoncdd04fad0102::__anoncdd04fad0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 58 · function

```
UAvaExtrudeModifier::OnModifierCDOSetup::__anoncdd04fad0102::__anoncdd04fad0202(const FDynamicMesh3& ProcessMesh)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [&bSupported]
59 Записывает в bSupported значение ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0
```

<a id="sym-841542"></a>

## UAvaExtrudeModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 67 · function

```
void UAvaExtrudeModifier::Apply()
```

AST · строки 67–217

```
69 Объявляет — const float ExtrudeDistance = FMath::Abs(Depth);
71 Если (ExtrudeDistance <= 0)
73   Вызывает Next()
74   Завершает вызов без значения
77 Объявляет — UDynamicMeshComponent* const DynMeshComp = GetMeshComponent();
79 Если (!IsValid(DynMeshComp))
81   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
82   Завершает вызов без значения
85 Объявляет — const float Inset = Depth < 0 ? -1 : 1;
87 Объявляет — FGeometryScriptMeshExtrudeOptions Options;
88 Записывает в Options.ExtrudeDirection значение GetExtrudeDirection() * Inset
89 Записывает в Options.ExtrudeDistance значение ExtrudeDistance
90 Записывает в Options.bSolidsToShells значение false
91 Записывает в Options.UVScale значение 1
93 Объявляет — using namespace UE::Geometry;
94 Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([this, Options](FDynamicMesh3& EditMesh) { FDynamicMeshUVOverlay* const UVOverlay = EditMesh.Attributes()->PrimaryUV(); FDynamicMeshMaterialAttribute* const MaterialAttr = EditMesh.Attributes()->GetMaterialID(); if (EditMesh.TriangleCount() > 0) { // weld edges to avoid end caps when we extrude geometry FMergeCoincidentMeshEdges WeldOp(&EditMesh); WeldOp.Apply(); } TSet<int32> OriginalTriangleIds; for (int32 TId : EditMesh.TriangleIndicesItr()) { OriginalTriangleIds.Add(TId); } // extrude options const FVector3d ExtrudeVec = static_cast<double>(Options.ExtrudeDistance) * Options.ExtrudeDirection; FOffsetMeshRegion Extruder(&EditMesh); Extruder.Triangles = OriginalTriangleIds.Array(); Extruder.OffsetPositionFunc = [ExtrudeVec](const FVector3d& Position, const FVector3d& VertexVector, int VertexID) { return Position - ExtrudeVec; }; Extruder.bIsPositiveOffset = Options.ExtrudeDistance > 0; Extruder.UVScaleFactor = Options.UVScale; Extruder.bOffsetFullComponentsAsSolids = Options.bSolidsToShells; Extruder.Apply(); // get new UV ids to scale them properly { TSet<int32> ExtrudeUVIds; TArray<int32> ExtrudeTIds; for (int32 TId : Extruder.AllModifiedAndNewTriangles) { // set correct triangle id based on extruded section if (!OriginalTriangleIds.Contains(TId)) { MaterialAttr->SetValue(TId, 0); // retrieve new uv indexes to scale them later FIndex3i UVIndexes = UVOverlay->GetTriangle(TId); ExtrudeUVIds.Add(UVIndexes.A); ExtrudeUVIds.Add(UVIndexes.B); ExtrudeUVIds.Add(UVIndexes.C); // retrieve new triangle ExtrudeTIds.Add(TId); } } // Get polygroup layer for extrude side FDynamicMeshPolygroupAttribute* const ExtrudePolygroup = FindOrCreatePolygroupLayer(EditMesh, UAvaExtrudeModifier::ExtrudePolygroupLayerName, &ExtrudeTIds); // Apply uv transform if avalanche shape with options if (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(GetModifiedActor())) { if (UAvaShapeDynamicMeshBase* ShapeComponent = ShapeActor->GetDynamicMesh()) { const FVector UVSize = GetMeshBounds().GetSize() / EditMesh.GetBounds().MaxDim(); FAvaShapeMaterialUVParameters& UVParams = *ShapeComponent->GetInUseMaterialUVParams(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY); UE::AvaShapes::TransformMeshUVs(EditMesh, ExtrudeUVIds.Array(), UVParams, FVector2D(UVSize.Y, UVSize.Z), FVector2D(0.5, 0.5), 90.f); } } } // Offset mesh FVector3d MeshOffset = FVector3d::ZeroVector; switch (ExtrudeMode) { case EAvaExtrudeMode::Opposite: MeshOffset = ExtrudeVec; break; case EAvaExtrudeMode::Symmetrical: MeshOffset = ExtrudeVec * 0.5f; break; case EAvaExtrudeMode::Front: break; default: ; } // move mesh backwards if needed if (ExtrudeMode != EAvaExtrudeMode::Front) { // move mesh to correct location for (int32 VId : EditMesh.VertexIndicesItr()) { FVector3d Loc = EditMesh.GetVertex(VId); Loc += MeshOffset; EditMesh.SetVertex(VId, Loc); } } // close back if (bCloseBack) { // mirror original mesh to create back FMeshIndexMappings TmpMappings; FDynamicMeshEditor Editor(&EditMesh); FDynamicMesh3 NewBack = PreModifierCachedMesh.GetValue(); FTransform BackTransform(FRotator(0, 180, 0), MeshOffset, FVector(1, -1, 1)); MeshTransforms::ApplyTransform(NewBack, BackTransform, true); Editor.AppendMesh(&NewBack, TmpMappings); // Get polygroup layer for back side TArray<int32> OutBackTriangles; TmpMappings.GetTriangleMap().GetForwardMap().GenerateValueArray(OutBackTriangles); FDynamicMeshPolygroupAttribute* const BackPolygroup = FindOrCreatePolygroupLayer(EditMesh, UAvaExtrudeModifier::BackPolygroupLayerName, &OutBackTriangles); } // Remove geometry self intersections { FMeshSelfUnion Union(&EditMesh); Union.bCollapseDegenerateEdgesOnCut = true; Union.bTrimFlaps = false; Union.Compute(); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown)
216 Вызывает Next()
```

<a id="sym-841543"></a>

## UAvaExtrudeModifier::Apply::__anoncdd04fad0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 95 · function

```
UAvaExtrudeModifier::Apply::__anoncdd04fad0302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 95–214

```
94 Захват лямбды — [this, Options]
96 Объявляет — FDynamicMeshUVOverlay* const UVOverlay = EditMesh.Attributes()->PrimaryUV();
97 Объявляет — FDynamicMeshMaterialAttribute* const MaterialAttr = EditMesh.Attributes()->GetMaterialID();
99 Если (EditMesh.TriangleCount() > 0)
102   Объявляет — FMergeCoincidentMeshEdges WeldOp(&EditMesh);
103   Вызывает WeldOp.Apply()
106 Объявляет — TSet<int32> OriginalTriangleIds;
107 Перебор — for (int32 TId : EditMesh.TriangleIndicesItr())
109   Вызывает OriginalTriangleIds.Add(TId)
113 Объявляет — const FVector3d ExtrudeVec = static_cast<double>(Options.ExtrudeDistance) * Options.ExtrudeDirection;
114 Объявляет — FOffsetMeshRegion Extruder(&EditMesh);
115 Записывает в Extruder.Triangles значение OriginalTriangleIds.Array()
116 Записывает в Extruder.OffsetPositionFunc значение [ExtrudeVec](const FVector3d& Position, const FVector3d& VertexVector, int VertexID) { return Position - ExtrudeVec; }
120 Записывает в Extruder.bIsPositiveOffset значение Options.ExtrudeDistance > 0
121 Записывает в Extruder.UVScaleFactor значение Options.UVScale
122 Записывает в Extruder.bOffsetFullComponentsAsSolids значение Options.bSolidsToShells
123 Вызывает Extruder.Apply()
127 Объявляет — TSet<int32> ExtrudeUVIds;
128 Объявляет — TArray<int32> ExtrudeTIds;
129 Перебор — for (int32 TId : Extruder.AllModifiedAndNewTriangles)
132   Если (!OriginalTriangleIds.Contains(TId))
134     Вызывает MaterialAttr->SetValue(TId, 0)
136     Объявляет — FIndex3i UVIndexes = UVOverlay->GetTriangle(TId);
137     Вызывает ExtrudeUVIds.Add(UVIndexes.A)
138     Вызывает ExtrudeUVIds.Add(UVIndexes.B)
139     Вызывает ExtrudeUVIds.Add(UVIndexes.C)
141     Вызывает ExtrudeTIds.Add(TId)
146 Объявляет — FDynamicMeshPolygroupAttribute* const ExtrudePolygroup = FindOrCreatePolygroupLayer(EditMesh, UAvaExtrudeModifier::ExtrudePolygroupLayerName, &ExtrudeTIds);
149 Если (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(GetModifiedActor()))
151   Если (UAvaShapeDynamicMeshBase* ShapeComponent = ShapeActor->GetDynamicMesh())
153     Объявляет — const FVector UVSize = GetMeshBounds().GetSize() / EditMesh.GetBounds().MaxDim();
154     Объявляет — FAvaShapeMaterialUVParameters& UVParams = *ShapeComponent->GetInUseMaterialUVParams(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY);
155     Вызывает UE::AvaShapes::TransformMeshUVs(EditMesh, ExtrudeUVIds.Array(), UVParams, FVector2D(UVSize.Y, UVSize.Z), FVector2D(0.5, 0.5), 90.f)
161 Объявляет — FVector3d MeshOffset = FVector3d::ZeroVector;
162 Выбор ветви — switch (ExtrudeMode)
164   Ветка EAvaExtrudeMode::Opposite
165     Записывает в MeshOffset значение ExtrudeVec
166     Выходит из ближайшего цикла или switch — break;
168   Ветка EAvaExtrudeMode::Symmetrical
169     Записывает в MeshOffset значение ExtrudeVec * 0.5f
170     Выходит из ближайшего цикла или switch — break;
172   Ветка EAvaExtrudeMode::Front
173     Выходит из ближайшего цикла или switch — break;
174   Ветка default
174     Операция — ;
178 Если (ExtrudeMode != EAvaExtrudeMode::Front)
181   Перебор — for (int32 VId : EditMesh.VertexIndicesItr())
183     Объявляет — FVector3d Loc = EditMesh.GetVertex(VId);
184     Обновляет Loc операцией += с MeshOffset
185     Вызывает EditMesh.SetVertex(VId, Loc)
190 Если (bCloseBack)
193   Объявляет — FMeshIndexMappings TmpMappings;
194   Объявляет — FDynamicMeshEditor Editor(&EditMesh);
195   Объявляет — FDynamicMesh3 NewBack = PreModifierCachedMesh.GetValue();
196   Объявляет — FTransform BackTransform(FRotator(0, 180, 0), MeshOffset, FVector(1, -1, 1));
197   Вызывает MeshTransforms::ApplyTransform(NewBack, BackTransform, true)
198   Вызывает Editor.AppendMesh(&NewBack, TmpMappings)
201   Объявляет — TArray<int32> OutBackTriangles;
202   Вызывает TmpMappings.GetTriangleMap().GetForwardMap().GenerateValueArray(OutBackTriangles)
203   Объявляет — FDynamicMeshPolygroupAttribute* const BackPolygroup = FindOrCreatePolygroupLayer(EditMesh, UAvaExtrudeModifier::BackPolygroupLayerName, &OutBackTriangles);
208 Объявляет — FMeshSelfUnion Union(&EditMesh);
209 Записывает в Union.bCollapseDegenerateEdgesOnCut значение true
210 Записывает в Union.bTrimFlaps значение false
211 Вызывает Union.Compute()
```

<a id="sym-841544"></a>

## UAvaExtrudeModifier::Apply::__anoncdd04fad0302::__anoncdd04fad0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 117 · function

```
UAvaExtrudeModifier::Apply::__anoncdd04fad0302::__anoncdd04fad0402(const FVector3d& Position, const FVector3d& VertexVector, int VertexID)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [ExtrudeVec]
118 Возвращает Position - ExtrudeVec
```

<a id="sym-841545"></a>

## UAvaExtrudeModifier::SetDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 219 · function

```
void UAvaExtrudeModifier::SetDepth(float InDepth)
```

AST · строки 219–230

```
221 Записывает в InDepth значение FMath::Max(0, InDepth)
223 Если (FMath::IsNearlyEqual(Depth, InDepth))
225   Завершает вызов без значения
228 Записывает в Depth значение InDepth
229 Вызывает OnDepthChanged()
```

<a id="sym-841546"></a>

## UAvaExtrudeModifier::OnDepthChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 232 · function

```
void UAvaExtrudeModifier::OnDepthChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает MarkModifierDirty()
```

<a id="sym-841547"></a>

## UAvaExtrudeModifier::SetCloseBack

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 237 · function

```
void UAvaExtrudeModifier::SetCloseBack(bool bInCloseBack)
```

AST · строки 237–246

```
239 Если (bCloseBack == bInCloseBack)
241   Завершает вызов без значения
244 Записывает в bCloseBack значение bInCloseBack
245 Вызывает OnCloseBackChanged()
```

<a id="sym-841548"></a>

## UAvaExtrudeModifier::OnCloseBackChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 248 · function

```
void UAvaExtrudeModifier::OnCloseBackChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает MarkModifierDirty()
```

<a id="sym-841549"></a>

## UAvaExtrudeModifier::SetExtrudeMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 253 · function

```
void UAvaExtrudeModifier::SetExtrudeMode(EAvaExtrudeMode InExtrudeMode)
```

AST · строки 253–262

```
255 Если (ExtrudeMode == InExtrudeMode)
257   Завершает вызов без значения
260 Записывает в ExtrudeMode значение InExtrudeMode
261 Вызывает OnExtrudeModeChanged()
```

<a id="sym-841550"></a>

## UAvaExtrudeModifier::OnExtrudeModeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 264 · function

```
void UAvaExtrudeModifier::OnExtrudeModeChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает MarkModifierDirty()
```

<a id="sym-841551"></a>

## UAvaExtrudeModifier::GetExtrudeDirection

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 269 · function

```
FVector UAvaExtrudeModifier::GetExtrudeDirection() const
```

AST · строки 269–285

```
271 Объявляет — const FVector MeshSize = GetMeshBounds().GetSize();
272 Если (MeshSize.X <= UE_KINDA_SMALL_NUMBER)
274   Возвращает FVector::XAxisVector
276 Если (MeshSize.Y <= UE_KINDA_SMALL_NUMBER)
278   Возвращает FVector::YAxisVector
280 Если (MeshSize.Z <= UE_KINDA_SMALL_NUMBER)
282   Возвращает FVector::ZAxisVector
284 Возвращает FVector::ZeroVector
```

<a id="sym-841552"></a>

## UAvaExtrudeModifier::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 287 · function

```
void UAvaExtrudeModifier::Serialize(FArchive & InArchive)
```

AST · строки 287–306

```
289 Вызывает InArchive.UsingCustomVersion(FAvaExtrudeModifierVersion::GUID)
291 Вызывает Super::Serialize(InArchive)
293 Объявляет — const int32 Version = InArchive.CustomVer(FAvaExtrudeModifierVersion::GUID);
295 Если (Version < FAvaExtrudeModifierVersion::ExtrudeMode)
297   Если (bMoveMeshOppositeDirection_DEPRECATED)
299     Записывает в ExtrudeMode значение EAvaExtrudeMode::Opposite
301   Иначе
303     Записывает в ExtrudeMode значение EAvaExtrudeMode::Front
```

<a id="sym-841553"></a>

## UAvaExtrudeModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaExtrudeModifier.cpp, строка 309 · function

```
void UAvaExtrudeModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 309–331

```
311 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
313 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
315 Объявляет — static const FName DepthName = GET_MEMBER_NAME_CHECKED(UAvaExtrudeModifier, Depth);
316 Объявляет — static const FName CloseBackName = GET_MEMBER_NAME_CHECKED(UAvaExtrudeModifier, bCloseBack);
317 Объявляет — static const FName ExtrudeModeName = GET_MEMBER_NAME_CHECKED(UAvaExtrudeModifier, ExtrudeMode);
319 Если (MemberName == DepthName)
321   Вызывает OnDepthChanged()
323 Иначе
323   Если (MemberName == CloseBackName)
325     Вызывает OnCloseBackChanged()
327   Иначе
327     Если (MemberName == ExtrudeModeName)
329       Вызывает OnExtrudeModeChanged()
```

<a id="sym-841554"></a>

## UAvaGeometryBaseModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 13 · function

```
void UAvaGeometryBaseModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 13–27

```
15 Вызывает Super::OnModifierCDOSetup(InMetadata)
17 Вызывает InMetadata.SetProfilerClass<FAvaGeometryModifierProfiler>()
18 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { return InActor && InActor->FindComponentByClass<UDynamicMeshComponent>(); })
24 Вызывает InMetadata.AvoidAfterCategory(TEXT("Translucent"))
25 Вызывает InMetadata.AvoidAfterCategory(TEXT("Layout"))
26 Вызывает InMetadata.AvoidAfterCategory(TEXT("Rendering"))
```

<a id="sym-841555"></a>

## UAvaGeometryBaseModifier::OnModifierCDOSetup::__anon5f652d130102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 19 · function

```
bool UAvaGeometryBaseModifier::OnModifierCDOSetup::__anon5f652d130102(const AActor* InActor)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — []
20 Возвращает InActor && InActor->FindComponentByClass<UDynamicMeshComponent>()
```

<a id="sym-841556"></a>

## UAvaGeometryBaseModifier::IsModifierReady

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 29 · function

```
bool UAvaGeometryBaseModifier::IsModifierReady() const
```

AST · строки 29–37

```
31 Если (!GetMeshComponent())
33   Возвращает false
36 Возвращает true
```

<a id="sym-841557"></a>

## UAvaGeometryBaseModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 39 · function

```
void UAvaGeometryBaseModifier::SavePreState()
```

AST · строки 39–49

```
41 Если (const UDynamicMeshComponent* const DynMeshComp = GetMeshComponent())
43   Вызывает DynMeshComp->ProcessMesh([this](const FDynamicMesh3& ProcessMesh) { PreModifierCachedMesh = ProcessMesh; PreModifierCachedBounds = static_cast<FBox>(ProcessMesh.GetBounds(true)); })
```

<a id="sym-841558"></a>

## UAvaGeometryBaseModifier::SavePreState::__anon5f652d130202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 44 · function

```
UAvaGeometryBaseModifier::SavePreState::__anon5f652d130202(const FDynamicMesh3& ProcessMesh)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [this]
45 Записывает в PreModifierCachedMesh значение ProcessMesh
46 Записывает в PreModifierCachedBounds значение static_cast<FBox>(ProcessMesh.GetBounds(true))
```

<a id="sym-841559"></a>

## UAvaGeometryBaseModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 51 · function

```
void UAvaGeometryBaseModifier::RestorePreState()
```

AST · строки 51–60

```
53 Если (PreModifierCachedMesh.IsSet() && IsMeshValid())
55   Если (UDynamicMeshComponent* const DynMeshComp = GetMeshComponent())
57     Вызывает DynMeshComp->GetDynamicMesh()->SetMesh(PreModifierCachedMesh.GetValue())
```

<a id="sym-841560"></a>

## UAvaGeometryBaseModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 62 · function

```
void UAvaGeometryBaseModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 62–70

```
64 Вызывает Super::OnModifierEnabled(InReason)
66 Если (UDynamicMeshComponent* const DynMeshComp = GetMeshComponent())
68   Вызывает DynMeshComp->OnMeshChanged.AddUObject(this, &UAvaGeometryBaseModifier::OnMeshChanged)
```

<a id="sym-841561"></a>

## UAvaGeometryBaseModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 72 · function

```
void UAvaGeometryBaseModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 72–80

```
74 Вызывает Super::OnModifierDisabled(InReason)
76 Если (UDynamicMeshComponent* const DynMeshComp = GetMeshComponent())
78   Вызывает DynMeshComp->OnMeshChanged.RemoveAll(this)
```

<a id="sym-841562"></a>

## UAvaGeometryBaseModifier::OnMeshChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 82 · function

```
void UAvaGeometryBaseModifier::OnMeshChanged()
```

AST · строки 82–95

```
84 Если (const UActorModifierCoreStack* RootStack = GetRootModifierStack())
86   Если (RootStack->IsModifierIdle() && IsModifierEnabled() && RootStack->IsModifierInitialized() && !RootStack->IsModifierExecutionLocked())
91     Вызывает PreModifierCachedMesh.Reset()
92     Вызывает MarkModifierDirty()
```

<a id="sym-841563"></a>

## UAvaGeometryBaseModifier::GetMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 97 · function

```
UDynamicMeshComponent * UAvaGeometryBaseModifier::GetMeshComponent() const
```

AST · строки 97–111

```
99 Если (!MeshComponent.IsValid())
101   Если (const AActor* ActorModified = GetModifiedActor())
103     Если (UDynamicMeshComponent* FoundComponent = ActorModified->FindComponentByClass<UDynamicMeshComponent>())
105       Объявляет — UAvaGeometryBaseModifier* const MutableThis = const_cast<UAvaGeometryBaseModifier*>(this);
106       Записывает в MutableThis->MeshComponent значение FoundComponent
110 Возвращает MeshComponent.Get()
```

<a id="sym-841564"></a>

## UAvaGeometryBaseModifier::GetMeshObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 113 · function

```
UDynamicMesh * UAvaGeometryBaseModifier::GetMeshObject() const
```

AST · строки 113–121

```
115 Если (UDynamicMeshComponent* DynamicMeshComponent = GetMeshComponent())
117   Возвращает DynamicMeshComponent->GetDynamicMesh()
120 Возвращает nullptr
```

<a id="sym-841565"></a>

## UAvaGeometryBaseModifier::IsMeshValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 123 · function

```
bool UAvaGeometryBaseModifier::IsMeshValid() const
```

AST · строки 123–126

```
125 Возвращает IsValid(GetModifiedActor()) && IsValid(GetMeshComponent())
```

<a id="sym-841566"></a>

## UAvaGeometryBaseModifier::GetMeshBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 128 · function

```
FBox UAvaGeometryBaseModifier::GetMeshBounds() const
```

AST · строки 128–139

```
130 Объявляет — FBox MeshBounds;
131 Если (IsMeshValid())
133   Вызывает GetMeshComponent()->ProcessMesh([&MeshBounds](const FDynamicMesh3& ProcessMesh) { MeshBounds = static_cast<FBox>(ProcessMesh.GetBounds(true)); })
138 Возвращает MeshBounds
```

<a id="sym-841567"></a>

## UAvaGeometryBaseModifier::GetMeshBounds::__anon5f652d130302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 134 · function

```
UAvaGeometryBaseModifier::GetMeshBounds::__anon5f652d130302(const FDynamicMesh3& ProcessMesh)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [&MeshBounds]
135 Записывает в MeshBounds значение static_cast<FBox>(ProcessMesh.GetBounds(true))
```

<a id="sym-841568"></a>

## UAvaGeometryBaseModifier::FindOrCreatePolygroupLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGeometryBaseModifier.cpp, строка 141 · function

```
UE::Geometry::FDynamicMeshPolygroupAttribute * UAvaGeometryBaseModifier::FindOrCreatePolygroupLayer(FDynamicMesh3 & EditMesh,const FName & InLayerName,TArray<int32> * GroupTriangles)
```

AST · строки 141–168

```
143 Объявляет — UE::Geometry::FDynamicMeshPolygroupAttribute* Polygroup = nullptr;
144 Объявляет — int32 LayerIdx = UE::Geometry::FindPolygroupLayerIndexByName(EditMesh, InLayerName);
145 Если (LayerIdx == INDEX_NONE)
147   Объявляет — const int32 NewLayerCount = EditMesh.Attributes()->NumPolygroupLayers() + 1;
148   Вызывает EditMesh.Attributes()->SetNumPolygroupLayers(NewLayerCount)
149   Записывает в LayerIdx значение NewLayerCount - 1
150   Записывает в Polygroup значение EditMesh.Attributes()->GetPolygroupLayer(LayerIdx)
151   Вызывает Polygroup->SetName(InLayerName)
153 Иначе
155   Записывает в Polygroup значение EditMesh.Attributes()->GetPolygroupLayer(LayerIdx)
157 Если (GroupTriangles)
159   Перебор — for (const int32 TId : *GroupTriangles)
161     Если (EditMesh.IsTriangle(TId))
163       Вызывает Polygroup->SetValue(TId, LayerIdx)
167 Возвращает Polygroup
```

<a id="sym-841569"></a>

## UAvaGlobalOpacityModifier::UAvaGlobalOpacityModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 15 · function

```
UAvaGlobalOpacityModifier::UAvaGlobalOpacityModifier()
```

AST · строки 15–30

```
17 Ветка препроцессора — #if WITH_EDITOR
18   Записывает в bShowMaterialParameters значение false
21 Объявляет — FAvaMaterialParameterMapScalar* ScalarParameter = MaterialParameters.FindScalarParameter( UDynamicMaterialModel::GlobalOpacityParameterName, /* Create if needed */ true );
26 Если (ScalarParameter)
28   Записывает в ScalarParameter->Value значение GlobalOpacity
```

<a id="sym-841570"></a>

## UAvaGlobalOpacityModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 33 · function

```
void UAvaGlobalOpacityModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 33–45

```
35 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
37 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
39 Объявляет — static const FName GlobalOpacityName = GET_MEMBER_NAME_CHECKED(UAvaGlobalOpacityModifier, GlobalOpacity);
41 Если (MemberName == GlobalOpacityName)
43   Вызывает OnGlobalOpacityChanged()
```

<a id="sym-841571"></a>

## UAvaGlobalOpacityModifier::SetGlobalOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 48 · function

```
void UAvaGlobalOpacityModifier::SetGlobalOpacity(float InOpacity)
```

AST · строки 48–57

```
50 Если (FMath::IsNearlyEqual(GlobalOpacity, InOpacity))
52   Завершает вызов без значения
55 Записывает в GlobalOpacity значение InOpacity
56 Вызывает OnGlobalOpacityChanged()
```

<a id="sym-841572"></a>

## UAvaGlobalOpacityModifier::OnGlobalOpacityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 59 · function

```
void UAvaGlobalOpacityModifier::OnGlobalOpacityChanged()
```

AST · строки 59–80

```
61 Записывает в GlobalOpacity значение FMath::Clamp<float>(GlobalOpacity, UE_SMALL_NUMBER * 2, 1.f)
63 Объявляет — FAvaMaterialParameterMapScalar* ScalarParameter = MaterialParameters.FindScalarParameter( UDynamicMaterialModel::GlobalOpacityParameterName, /* Create if needed */ true );
68 Если (ScalarParameter)
70   Записывает в ScalarParameter->Value значение GlobalOpacity
71   Вызывает OnMaterialParametersChanged()
73 Иначе
75   Вызывает UE_LOGF(LogAvaModifier, Warning, "[%ls][%ls][%ls] Unable to find or add the global opacity material parameter" , *UE::ActorModifierCore::Utilities::GetActorNameSafe(GetModifiedActor()) , *GetNameSafe(GetClass()) , *GetModifierName().ToString())
```

<a id="sym-841573"></a>

## UAvaGlobalOpacityModifier::OnActorMaterialAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 82 · function

```
void UAvaGlobalOpacityModifier::OnActorMaterialAdded(UMaterialInstanceDynamic * InAdded)
```

AST · строки 82–110

```
84 Вызывает Super::OnActorMaterialAdded(InAdded)
86 Если (IsValid(InAdded))
88   Если (const UMaterial* Material = InAdded->GetBaseMaterial())
90     Если (Material->BlendMode == BLEND_Masked || Material->BlendMode == BLEND_Translucent)
92       Операция — ++SupportedOpacityMaterialCount
97 Ветка препроцессора — #if WITH_EDITOR
98   Если (const UDynamicMaterialInstance* MDI = Cast<UDynamicMaterialInstance>(InAdded))
100     Если (const UDynamicMaterialModel* Model = MDI->GetMaterialModel())
102       Если (UDMMaterialValue* GlobalOpacityValue = Model->GetGlobalParameterValue(UDynamicMaterialModel::GlobalOpacityParameterName))
104         Вызывает GlobalOpacityValue->GetOnUpdate().RemoveAll(this)
105         Вызывает GlobalOpacityValue->GetOnUpdate().AddUObject(this, &UAvaGlobalOpacityModifier::OnDynamicMaterialValueChanged)
```

<a id="sym-841574"></a>

## UAvaGlobalOpacityModifier::OnActorMaterialRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 112 · function

```
void UAvaGlobalOpacityModifier::OnActorMaterialRemoved(UMaterialInstanceDynamic * InRemoved)
```

AST · строки 112–139

```
114 Вызывает Super::OnActorMaterialRemoved(InRemoved)
116 Если (IsValid(InRemoved))
118   Если (const UMaterial* Material = InRemoved->GetBaseMaterial())
120     Если (Material->BlendMode == BLEND_Masked || Material->BlendMode == BLEND_Translucent)
122       Операция — --SupportedOpacityMaterialCount
127 Ветка препроцессора — #if WITH_EDITOR
128   Если (const UDynamicMaterialInstance* MDI = Cast<UDynamicMaterialInstance>(InRemoved))
130     Если (const UDynamicMaterialModel* Model = MDI->GetMaterialModel())
132       Если (UDMMaterialValue* GlobalOpacityValue = Model->GetGlobalParameterValue(UDynamicMaterialModel::GlobalOpacityParameterName))
134         Вызывает GlobalOpacityValue->GetOnUpdate().RemoveAll(this)
```

<a id="sym-841575"></a>

## UAvaGlobalOpacityModifier::OnDynamicMaterialValueChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 141 · function

```
void UAvaGlobalOpacityModifier::OnDynamicMaterialValueChanged(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 141–155

```
143 Если (!EnumHasAnyFlags(InUpdateType, EDMUpdateType::Value))
145   Завершает вызов без значения
148 Если (const UDMMaterialValueFloat1* FloatValue = Cast<UDMMaterialValueFloat1>(InComponent))
150   Если (!FMath::IsNearlyEqual(FloatValue->GetValue(), GlobalOpacity))
152     Вызывает MarkModifierDirty()
```

<a id="sym-841576"></a>

## UAvaGlobalOpacityModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 157 · function

```
void UAvaGlobalOpacityModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 157–167

```
159 Вызывает Super::OnModifierCDOSetup(InMetadata)
161 Вызывает InMetadata.SetName(TEXT("GlobalOpacity"))
162 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
163 Ветка препроцессора — #if WITH_EDITOR
164   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Global Opacity"))
165   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Sets global opacity parameters on an actor with Material Designer Instances generated with the Material Designer"))
```

<a id="sym-841577"></a>

## UAvaGlobalOpacityModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaGlobalOpacityModifier.cpp, строка 169 · function

```
void UAvaGlobalOpacityModifier::Apply()
```

AST · строки 169–178

```
171 Если (SupportedOpacityMaterialCount <= 0)
173   Вызывает Fail(LOCTEXT("NoOpacityMaterialFound", "No Supported Opacity Material Found"))
174   Завершает вызов без значения
177 Вызывает Super::Apply()
```

<a id="sym-841578"></a>

## UAvaHideEmptyModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 10 · function

```
void UAvaHideEmptyModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 10–25

```
12 Вызывает Super::OnModifierCDOSetup(InMetadata)
14 Вызывает InMetadata.SetName(TEXT("HideEmpty"))
15 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
16 Ветка препроцессора — #if WITH_EDITOR
17   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Hide Empty"))
18   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Hides a container when the text content is empty"))
21 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { return InActor && InActor->FindComponentByClass<UText3DComponent>(); })
```

<a id="sym-841579"></a>

## UAvaHideEmptyModifier::OnModifierCDOSetup::__anoncfb315f50102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 22 · function

```
bool UAvaHideEmptyModifier::OnModifierCDOSetup::__anoncfb315f50102(const AActor* InActor)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает InActor && InActor->FindComponentByClass<UText3DComponent>()
```

<a id="sym-841580"></a>

## UAvaHideEmptyModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 27 · function

```
void UAvaHideEmptyModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 27–44

```
29 Вызывает Super::OnModifierAdded(InReason)
31 Если (InReason == EActorModifierCoreEnableReason::User)
33   Если (AActor* ActorModified = GetModifiedActor())
35     Записывает в ReferenceActor.ReferenceContainer значение EActorModifierReferenceContainer::Other
36     Записывает в ReferenceActor.ReferenceActorWeak значение ActorModified
37     Записывает в ReferenceActor.bSkipHiddenActors значение false
39     Записывает в TextComponent значение ActorModified->FindComponentByClass<UText3DComponent>()
43 Вызывает OnContainerActorChanged()
```

<a id="sym-841581"></a>

## UAvaHideEmptyModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 46 · function

```
void UAvaHideEmptyModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 46–57

```
48 Вызывает Super::OnModifierEnabled(InReason)
50 Если (UText3DComponent* Text3DComponent = TextComponent.Get())
52   Вызывает Text3DComponent->OnTextGenerated().RemoveAll(this)
53   Вызывает Text3DComponent->OnTextGenerated().AddUObject(this, &UAvaHideEmptyModifier::OnTextChanged)
55   Вызывает OnContainerActorChanged()
```

<a id="sym-841582"></a>

## UAvaHideEmptyModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 59 · function

```
void UAvaHideEmptyModifier::Apply()
```

AST · строки 59–104

```
61 Объявляет — const UText3DComponent* Text3DComponent = TextComponent.Get();
62 Если (!Text3DComponent)
64   Вызывает Next()
65   Завершает вызов без значения
68 Объявляет — AActor* ActorContainer = ReferenceActor.ReferenceActorWeak.Get();
69 Если (!ActorContainer || !ActorContainer->GetRootComponent())
71   Вызывает Next()
72   Завершает вызов без значения
75 Объявляет — UActorModifierVisibilityShared* VisibilityShared = GetShared<UActorModifierVisibilityShared>(true);
76 Если (!VisibilityShared)
78   Вызывает Fail(LOCTEXT("InvalidSharedObject", "Invalid modifier shared object retrieved"))
79   Завершает вызов без значения
82 Если (Text3DComponent->GetText().IsEmpty())
84   Объявляет — const bool bNewVisibility = bInvertVisibility;
85   Вызывает VisibilityShared->SetActorVisibility(this, ActorContainer, !bNewVisibility, true)
87 Иначе
89   Объявляет — const bool bNewVisibility = !bInvertVisibility;
90   Вызывает VisibilityShared->SetActorVisibility(this, ActorContainer, !bNewVisibility, true)
93 Объявляет — TSet<TWeakObjectPtr<AActor>> NewChildrenActorsWeak;
95 Объявляет — TArray<AActor*> AttachedActors;
96 Вызывает ActorContainer->GetAttachedActors(AttachedActors, false, true)
97 Вызывает Algo::Transform(AttachedActors, NewChildrenActorsWeak, [](AActor* InActor) { return TWeakObjectPtr<AActor>(InActor); })
100 Вызывает VisibilityShared->RestoreActorsState(this, ChildrenActorsWeak.Difference(NewChildrenActorsWeak))
101 Записывает в ChildrenActorsWeak значение NewChildrenActorsWeak
103 Вызывает Next()
```

<a id="sym-841583"></a>

## UAvaHideEmptyModifier::Apply::__anoncfb315f50202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 97 · function

```
UAvaHideEmptyModifier::Apply::__anoncfb315f50202(AActor* InActor)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — []
97 Возвращает TWeakObjectPtr<AActor>(InActor)
```

<a id="sym-841584"></a>

## UAvaHideEmptyModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 106 · function

```
void UAvaHideEmptyModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 106–114

```
108 Вызывает Super::OnModifierDisabled(InReason)
110 Если (UText3DComponent* Text3DComponent = TextComponent.Get())
112   Вызывает Text3DComponent->OnTextGenerated().RemoveAll(this)
```

<a id="sym-841585"></a>

## UAvaHideEmptyModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 116 · function

```
void UAvaHideEmptyModifier::OnModifiedActorTransformed()
```

AST · строки 116–119

```
117 Пустое тело функции.
```

<a id="sym-841586"></a>

## UAvaHideEmptyModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 122 · function

```
void UAvaHideEmptyModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 122–139

```
124 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
126 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
128 Объявляет — static const FName ContainerActorName = GET_MEMBER_NAME_CHECKED(UAvaHideEmptyModifier, ContainerActorWeak);
129 Объявляет — static const FName InvertVisibilityName = GET_MEMBER_NAME_CHECKED(UAvaHideEmptyModifier, bInvertVisibility);
131 Если (MemberName == ContainerActorName)
133   Вызывает OnContainerActorChanged()
135 Иначе
135   Если (MemberName == InvertVisibilityName)
137     Вызывает OnInvertVisibilityChanged()
```

<a id="sym-841587"></a>

## UAvaHideEmptyModifier::SetContainerActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 142 · function

```
void UAvaHideEmptyModifier::SetContainerActorWeak(TWeakObjectPtr<AActor> InContainer)
```

AST · строки 142–151

```
144 Если (ContainerActorWeak == InContainer)
146   Завершает вызов без значения
149 Записывает в ContainerActorWeak значение InContainer
150 Вызывает OnContainerActorChanged()
```

<a id="sym-841588"></a>

## UAvaHideEmptyModifier::SetInvertVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 153 · function

```
void UAvaHideEmptyModifier::SetInvertVisibility(bool bInInvert)
```

AST · строки 153–162

```
155 Если (bInvertVisibility == bInInvert)
157   Завершает вызов без значения
160 Записывает в bInvertVisibility значение bInInvert
161 Вызывает OnInvertVisibilityChanged()
```

<a id="sym-841589"></a>

## UAvaHideEmptyModifier::OnTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 164 · function

```
void UAvaHideEmptyModifier::OnTextChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает MarkModifierDirty()
```

<a id="sym-841590"></a>

## UAvaHideEmptyModifier::OnContainerActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 169 · function

```
void UAvaHideEmptyModifier::OnContainerActorChanged()
```

AST · строки 169–179

```
171 Записывает в ReferenceActor.ReferenceContainer значение EActorModifierReferenceContainer::Other
172 Записывает в ReferenceActor.ReferenceActorWeak значение ContainerActorWeak
173 Записывает в ReferenceActor.bSkipHiddenActors значение false
175 Если (const FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>())
177   Вызывает SceneExtension->CheckTrackedActorUpdate(0)
```

<a id="sym-841591"></a>

## UAvaHideEmptyModifier::OnInvertVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 181 · function

```
void UAvaHideEmptyModifier::OnInvertVisibilityChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает MarkModifierDirty()
```

<a id="sym-841592"></a>

## UAvaHideEmptyModifier::OnSceneTreeTrackedActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 186 · function

```
void UAvaHideEmptyModifier::OnSceneTreeTrackedActorChanged(int32 InIdx,AActor * InPreviousActor,AActor * InNewActor)
```

AST · строки 186–196

```
188 Вызывает Super::OnSceneTreeTrackedActorChanged(InIdx, InPreviousActor, InNewActor)
190 Если (UActorModifierVisibilityShared* VisibilityShared = GetShared<UActorModifierVisibilityShared>(false))
192   Вызывает VisibilityShared->RestoreActorState(this, InPreviousActor)
195 Вызывает MarkModifierDirty()
```

<a id="sym-841593"></a>

## UAvaHideEmptyModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaHideEmptyModifier.cpp, строка 198 · function

```
void UAvaHideEmptyModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 198–203

```
201 Пустое тело функции.
```

<a id="sym-841594"></a>

## UE::Avalanche::Modifiers::Private::MatchKeys

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 18 · function

```
void UE::Avalanche::Modifiers::Private::MatchKeys(const TArray<InArrayType> & InSource,TArray<InArrayType> & InTarget)
```

AST · строки 18–59

```
21 Объявляет — TSet<FName> SourceParameterNames;
22 Вызывает SourceParameterNames.Reserve(InSource.Num())
24 Перебор — for (const InArrayType& Parameter : InSource)
26   Вызывает SourceParameterNames.Add(Parameter.Name)
29 Операция — using TParameterIterator = TArray<InArrayType>::TIterator;
32 Цикл — for (TParameterIterator It = InTarget.CreateIterator(); It; ++It)
34   Если (!SourceParameterNames.Contains(It->Name))
36     Вызывает It.RemoveCurrent()
41 Объявляет — TSet<FName> TargetParameterNames;
42 Вызывает TargetParameterNames.Reserve(InTarget.Num())
44 Перебор — for (const InArrayType& Parameter : InTarget)
46   Вызывает TargetParameterNames.Add(Parameter.Name)
49 Операция — using TConstParameterIterator = TArray<InArrayType>::TConstIterator;
52 Цикл — for (TConstParameterIterator It = InSource.CreateConstIterator(); It; ++It)
54   Если (!TargetParameterNames.Contains(It->Name))
56     Вызывает InTarget.Add(*It)
```

<a id="sym-841595"></a>

## FAvaMaterialParameterMap::MatchKeys

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 62 · function

```
void FAvaMaterialParameterMap::MatchKeys(const FAvaMaterialParameterMap & InParameterMap)
```

AST · строки 62–67

```
64 Вызывает UE::Avalanche::Modifiers::Private::MatchKeys(InParameterMap.ScalarParameterStructs, ScalarParameterStructs)
65 Вызывает UE::Avalanche::Modifiers::Private::MatchKeys(InParameterMap.VectorParameterStructs, VectorParameterStructs)
66 Вызывает UE::Avalanche::Modifiers::Private::MatchKeys(InParameterMap.TextureParameterStructs, TextureParameterStructs)
```

<a id="sym-841596"></a>

## FAvaMaterialParameterMap::PushParametersTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 69 · function

```
void FAvaMaterialParameterMap::PushParametersTo(UMaterialInstanceDynamic * InMaterial)
```

AST · строки 69–93

```
71 Если (!IsValid(InMaterial))
73   Завершает вызов без значения
77 Перебор — for (const FAvaMaterialParameterMapScalar& ScalarPair : ScalarParameterStructs)
79   Вызывает InMaterial->SetScalarParameterValue(ScalarPair.Name, ScalarPair.Value)
83 Перебор — for (const FAvaMaterialParameterMapVector& VectorPair : VectorParameterStructs)
85   Вызывает InMaterial->SetVectorParameterValue(VectorPair.Name, VectorPair.Value)
89 Перебор — for (const FAvaMaterialParameterMapTexture& TexturePair : TextureParameterStructs)
91   Вызывает InMaterial->SetTextureParameterValue(TexturePair.Name, TexturePair.Value)
```

<a id="sym-841597"></a>

## FAvaMaterialParameterMap::PullParametersFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 95 · function

```
void FAvaMaterialParameterMap::PullParametersFrom(UMaterialInstanceDynamic * InMaterial)
```

AST · строки 95–119

```
97 Если (!IsValid(InMaterial))
99   Завершает вызов без значения
103 Перебор — for (FAvaMaterialParameterMapScalar& ScalarPair : ScalarParameterStructs)
105   Записывает в ScalarPair.Value значение InMaterial->K2_GetScalarParameterValue(ScalarPair.Name)
109 Перебор — for (FAvaMaterialParameterMapVector& VectorPair : VectorParameterStructs)
111   Записывает в VectorPair.Value значение InMaterial->K2_GetVectorParameterValue(VectorPair.Name)
115 Перебор — for (FAvaMaterialParameterMapTexture& TexturePair : TextureParameterStructs)
117   Записывает в TexturePair.Value значение InMaterial->K2_GetTextureParameterValue(TexturePair.Name)
```

<a id="sym-841598"></a>

## FAvaMaterialParameterMap::FindScalarParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 121 · function

```
const FAvaMaterialParameterMapScalar * FAvaMaterialParameterMap::FindScalarParameter(FName InParameterName) const
```

AST · строки 121–132

```
123 Перебор — for (const FAvaMaterialParameterMapScalar& Parameter : ScalarParameterStructs)
125   Если (Parameter.Name == InParameterName)
127     Возвращает &Parameter
131 Возвращает nullptr
```

<a id="sym-841599"></a>

## FAvaMaterialParameterMap::FindScalarParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 134 · function

```
FAvaMaterialParameterMapScalar * FAvaMaterialParameterMap::FindScalarParameter(FName InParameterName,bool bInCreateIfMissing)
```

AST · строки 134–152

```
136 Перебор — for (FAvaMaterialParameterMapScalar& Parameter : ScalarParameterStructs)
138   Если (Parameter.Name == InParameterName)
140     Возвращает &Parameter
144 Если (!bInCreateIfMissing)
146   Возвращает nullptr
149 Вызывает ScalarParameterStructs.Emplace(InParameterName, 0.f)
151 Возвращает &ScalarParameterStructs.Last()
```

<a id="sym-841600"></a>

## FAvaMaterialParameterMap::FindVectorParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 154 · function

```
const FAvaMaterialParameterMapVector * FAvaMaterialParameterMap::FindVectorParameter(FName InParameterName) const
```

AST · строки 154–165

```
156 Перебор — for (const FAvaMaterialParameterMapVector& Parameter : VectorParameterStructs)
158   Если (Parameter.Name == InParameterName)
160     Возвращает &Parameter
164 Возвращает nullptr
```

<a id="sym-841601"></a>

## FAvaMaterialParameterMap::FindVectorParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 167 · function

```
FAvaMaterialParameterMapVector * FAvaMaterialParameterMap::FindVectorParameter(FName InParameterName,bool bInCreateIfMissing)
```

AST · строки 167–185

```
169 Перебор — for (FAvaMaterialParameterMapVector& Parameter : VectorParameterStructs)
171   Если (Parameter.Name == InParameterName)
173     Возвращает &Parameter
177 Если (!bInCreateIfMissing)
179   Возвращает nullptr
182 Вызывает VectorParameterStructs.Emplace(InParameterName, FLinearColor::Black)
184 Возвращает &VectorParameterStructs.Last()
```

<a id="sym-841602"></a>

## FAvaMaterialParameterMap::FindTextureParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 187 · function

```
const FAvaMaterialParameterMapTexture * FAvaMaterialParameterMap::FindTextureParameter(FName InParameterName) const
```

AST · строки 187–198

```
189 Перебор — for (const FAvaMaterialParameterMapTexture& Parameter : TextureParameterStructs)
191   Если (Parameter.Name == InParameterName)
193     Возвращает &Parameter
197 Возвращает nullptr
```

<a id="sym-841603"></a>

## FAvaMaterialParameterMap::FindTextureParameter

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 200 · function

```
FAvaMaterialParameterMapTexture * FAvaMaterialParameterMap::FindTextureParameter(FName InParameterName,bool bInCreateIfMissing)
```

AST · строки 200–218

```
202 Перебор — for (FAvaMaterialParameterMapTexture& Parameter : TextureParameterStructs)
204   Если (Parameter.Name == InParameterName)
206     Возвращает &Parameter
210 Если (!bInCreateIfMissing)
212   Возвращает nullptr
215 Вызывает TextureParameterStructs.Emplace(InParameterName, nullptr)
217 Возвращает &TextureParameterStructs.Last()
```

<a id="sym-841604"></a>

## FAvaMaterialParameterMap::UpdateDeprecatedParameterProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 221 · function

```
void FAvaMaterialParameterMap::UpdateDeprecatedParameterProperties()
```

AST с фрагментами · строки 221–278

```
223 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
241 Перебор — for (const TPair<FName, FLinearColor>& VectorPair : VectorParameters_DEPRECATED)
243   Объявляет — FAvaMaterialParameterMapVector* VectorParameter = FindVectorParameter(VectorPair.Key, /* Create if doesn't exist */ false);
246   Если (!VectorParameter)
248     Записывает в VectorParameter значение FindVectorParameter(VectorPair.Key, /* Create if doesn't exist */ true)
250     Если (VectorParameter)
252       Записывает в VectorParameter->Value значение VectorPair.Value
257 Перебор — for (const TPair<FName, TObjectPtr<UTexture>>& TexturePair : TextureParameters_DEPRECATED)
259   Объявляет — FAvaMaterialParameterMapTexture* TextureParameter = FindTextureParameter(TexturePair.Key, /* Create if doesn't exist */ false);
262   Если (!TextureParameter)
264     Записывает в TextureParameter значение FindTextureParameter(TexturePair.Key, /* Create if doesn't exist */ true)
266     Если (TextureParameter)
268       Записывает в TextureParameter->Value значение TexturePair.Value
273 Вызывает ScalarParameters_DEPRECATED.Empty()
274 Вызывает VectorParameters_DEPRECATED.Empty()
275 Вызывает TextureParameters_DEPRECATED.Empty()
277 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-841605"></a>

## UAvaMaterialParameterModifier::UAvaMaterialParameterModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 281 · function

```
UAvaMaterialParameterModifier::UAvaMaterialParameterModifier()
```

AST · строки 281–284

```
283 Записывает в MaterialClass значение UMaterialInstanceDynamic::StaticClass()
```

<a id="sym-841606"></a>

## UAvaMaterialParameterModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 286 · function

```
void UAvaMaterialParameterModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 286–329

```
288 Вызывает Super::OnModifierCDOSetup(InMetadata)
290 Вызывает InMetadata.SetName(TEXT("MaterialParameter"))
291 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
292 Ветка препроцессора — #if WITH_EDITOR
293   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Material Parameter"))
294   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Sets specified dynamic materials parameters on an actor and its children"))
297 Вызывает InMetadata.SetCompatibilityRule([this](const AActor* InActor)->bool { if (!IsValid(InActor)) { return false; } // Check actor component has at least one dynamic instance material in its components or children const bool bResult = ForEachComponent<UPrimitiveComponent>([](UPrimitiveComponent* InComponent) { if (InComponent) { for (int32 Idx = 0; Idx < InComponent->GetNumMaterials(); Idx++) { const UMaterialInterface* Mat = InComponent->GetMaterial(Idx); if (!IsValid(Mat) || !Mat->IsA<UMaterialInstanceDynamic>()) { continue; } return false; } } return true; } , EActorModifierCoreComponentType::All , EActorModifierCoreLookup::SelfAndAllChildren , InActor); return !bResult; })
```

<a id="sym-841607"></a>

## UAvaMaterialParameterModifier::OnModifierCDOSetup::__anon827f51fc0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 298 · function

```
bool UAvaMaterialParameterModifier::OnModifierCDOSetup::__anon827f51fc0102(const AActor* InActor)
```

Лямбда AST · строки 298–328

```
297 Захват лямбды — [this]
299 Если (!IsValid(InActor))
301   Возвращает false
305 Объявляет — const bool bResult = ForEachComponent<UPrimitiveComponent>([](UPrimitiveComponent* InComponent) { if (InComponent) { for (int32 Idx = 0; Idx < InComponent->GetNumMaterials(); Idx++) { const UMaterialInterface* Mat = InComponent->GetMaterial(Idx); if (!IsValid(Mat) || !Mat->IsA<UMaterialInstanceDynamic>()) { continue; } return false; } } return true; } , EActorModifierCoreComponentType::All , EActorModifierCoreLookup::SelfAndAllChildren , InActor);
327 Возвращает !bResult
```

<a id="sym-841608"></a>

## UAvaMaterialParameterModifier::OnModifierCDOSetup::__anon827f51fc0102::__anon827f51fc0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 306 · function

```
UAvaMaterialParameterModifier::OnModifierCDOSetup::__anon827f51fc0102::__anon827f51fc0202(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 306–322

```
305 Захват лямбды — []
307 Если (InComponent)
309   Цикл — for (int32 Idx = 0; Idx < InComponent->GetNumMaterials(); Idx++)
311     Объявляет — const UMaterialInterface* Mat = InComponent->GetMaterial(Idx);
312     Если (!IsValid(Mat) || !Mat->IsA<UMaterialInstanceDynamic>())
314       Переходит к следующей итерации — continue;
317     Возвращает false
321 Возвращает true
```

<a id="sym-841609"></a>

## UAvaMaterialParameterModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 331 · function

```
void UAvaMaterialParameterModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 331–340

```
333 Вызывает Super::OnModifierEnabled(InReason)
335 Ветка препроцессора — #if WITH_EDITOR
337   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
338   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UAvaMaterialParameterModifier::OnActorPropertyChanged)
```

<a id="sym-841610"></a>

## UAvaMaterialParameterModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 342 · function

```
void UAvaMaterialParameterModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 342–349

```
344 Вызывает Super::OnModifierDisabled(InReason)
346 Ветка препроцессора — #if WITH_EDITOR
347   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-841611"></a>

## UAvaMaterialParameterModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 351 · function

```
void UAvaMaterialParameterModifier::OnModifiedActorTransformed()
```

AST · строки 351–354

```
352 Пустое тело функции.
```

<a id="sym-841612"></a>

## UAvaMaterialParameterModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 356 · function

```
void UAvaMaterialParameterModifier::RestorePreState()
```

Передаёт управление RestoreMaterialParameters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает RestoreMaterialParameters()
```

<a id="sym-841613"></a>

## UAvaMaterialParameterModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 361 · function

```
void UAvaMaterialParameterModifier::SavePreState()
```

AST · строки 361–370

```
363 Вызывает Super::SavePreState()
366 Вызывает ScanActorMaterials()
369 Вызывает SaveMaterialParameters()
```

<a id="sym-841614"></a>

## UAvaMaterialParameterModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 372 · function

```
void UAvaMaterialParameterModifier::Apply()
```

AST · строки 372–385

```
375 Перебор — for (TPair<TWeakObjectPtr<UMaterialInstanceDynamic>, FAvaMaterialParameterMap>& MaterialParameterPair : SavedMaterialParameters)
377   Если (UMaterialInstanceDynamic* MID = MaterialParameterPair.Key.Get())
380     Вызывает MaterialParameters.PushParametersTo(MID)
384 Вызывает Next()
```

<a id="sym-841615"></a>

## UAvaMaterialParameterModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 388 · function

```
void UAvaMaterialParameterModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 388–405

```
390 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
392 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
394 Объявляет — static const FName MaterialParametersName = GET_MEMBER_NAME_CHECKED(UAvaMaterialParameterModifier, MaterialParameters);
395 Объявляет — static const FName UpdateChildrenName = GET_MEMBER_NAME_CHECKED(UAvaMaterialParameterModifier, bUpdateChildren);
397 Если (MemberName == MaterialParametersName)
399   Вызывает OnMaterialParametersChanged()
401 Иначе
401   Если (MemberName == UpdateChildrenName)
403     Вызывает OnUpdateChildrenChanged()
```

<a id="sym-841616"></a>

## UAvaMaterialParameterModifier::OnActorPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 407 · function

```
void UAvaMaterialParameterModifier::OnActorPropertyChanged(UObject * InObject,FPropertyChangedEvent & InChangeEvent)
```

AST · строки 407–428

```
409 Если (!InObject)
411   Завершает вызов без значения
414 Если (const AActor* Actor = Cast<AActor>(InObject))
416   Если (IsActorSupported(Actor))
418     Вызывает MarkModifierDirty()
421 Иначе
421   Если (const UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InObject))
423     Если (!GetComponentDynamicMaterials(PrimitiveComponent).IsEmpty())
425       Вызывает MarkModifierDirty()
```

<a id="sym-841617"></a>

## UAvaMaterialParameterModifier::IsActorSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 431 · function

```
bool UAvaMaterialParameterModifier::IsActorSupported(const AActor * InActor) const
```

AST · строки 431–463

```
433 Если (!InActor)
435   Возвращает false
438 Объявляет — const AActor* ActorModified = GetModifiedActor();
439 Если (!ActorModified)
441   Возвращает false
444 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
445 Вызывает InActor->GetComponents(PrimitiveComponents, false)
446 Объявляет — const bool bAttachedToModifiedActor = InActor->IsAttachedTo(ActorModified);
447 Перебор — for (const UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
449   Перебор — for (UMaterialInstanceDynamic* MID : GetComponentDynamicMaterials(PrimitiveComponent))
451     Если (bAttachedToModifiedActor)
453       Возвращает true
455     Иначе
455       Если (SavedMaterialParameters.Contains(MID))
457         Возвращает true
462 Возвращает false
```

<a id="sym-841618"></a>

## UAvaMaterialParameterModifier::GetComponentDynamicMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 465 · function

```
TSet<UMaterialInstanceDynamic * > UAvaMaterialParameterModifier::GetComponentDynamicMaterials(const UPrimitiveComponent * InComponent) const
```

AST · строки 465–488

```
467 Объявляет — TSet<UMaterialInstanceDynamic*> Materials;
468 Если (!InComponent)
470   Возвращает Materials
473 Цикл — for (int32 Idx = 0; Idx < InComponent->GetNumMaterials(); Idx++)
475   Объявляет — UMaterialInterface* Mat = InComponent->GetMaterial(Idx);
476   Если (!IsValid(Mat) || !Mat->IsA(MaterialClass))
478     Переходит к следующей итерации — continue;
481   Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(Mat))
483     Вызывает Materials.Add(MID)
487 Возвращает Materials
```

<a id="sym-841619"></a>

## UAvaMaterialParameterModifier::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 491 · function

```
void UAvaMaterialParameterModifier::PostLoad()
```

AST · строки 491–496

```
493 Вызывает Super::PostLoad()
495 Вызывает UpdateDeprecatedParameterProperties()
```

<a id="sym-841620"></a>

## UAvaMaterialParameterModifier::UpdateDeprecatedParameterProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 498 · function

```
void UAvaMaterialParameterModifier::UpdateDeprecatedParameterProperties()
```

AST · строки 498–506

```
500 Вызывает MaterialParameters.UpdateDeprecatedParameterProperties()
502 Перебор — for (TPair<TWeakObjectPtr<UMaterialInstanceDynamic>, FAvaMaterialParameterMap>& SavedMaterialPair : SavedMaterialParameters)
504   Вызывает SavedMaterialPair.Value.UpdateDeprecatedParameterProperties()
```

<a id="sym-841621"></a>

## UAvaMaterialParameterModifier::SetMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 509 · function

```
void UAvaMaterialParameterModifier::SetMaterialParameters(const FAvaMaterialParameterMap & InParameterMap)
```

AST · строки 509–513

```
511 Записывает в MaterialParameters значение InParameterMap
512 Вызывает OnMaterialParametersChanged()
```

<a id="sym-841622"></a>

## UAvaMaterialParameterModifier::SetUpdateChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 515 · function

```
void UAvaMaterialParameterModifier::SetUpdateChildren(bool bInUpdateChildren)
```

AST · строки 515–524

```
517 Если (bUpdateChildren == bInUpdateChildren)
519   Завершает вызов без значения
522 Записывает в bUpdateChildren значение bInUpdateChildren
523 Вызывает OnUpdateChildrenChanged()
```

<a id="sym-841623"></a>

## UAvaMaterialParameterModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 526 · function

```
void UAvaMaterialParameterModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 526–538

```
530 Вызывает Super::OnSceneTreeTrackedActorChildrenChanged(InIdx, InPreviousChildrenActors, InNewChildrenActors)
532 Если (!bUpdateChildren)
534   Завершает вызов без значения
537 Вызывает MarkModifierDirty()
```

<a id="sym-841624"></a>

## UAvaMaterialParameterModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 540 · function

```
void UAvaMaterialParameterModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 540–545

```
543 Пустое тело функции.
```

<a id="sym-841625"></a>

## UAvaMaterialParameterModifier::SaveMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 547 · function

```
void UAvaMaterialParameterModifier::SaveMaterialParameters()
```

AST · строки 547–557

```
550 Перебор — for (TPair<TWeakObjectPtr<UMaterialInstanceDynamic>, FAvaMaterialParameterMap>& MaterialParameterPair : SavedMaterialParameters)
552   Если (UMaterialInstanceDynamic* MID = MaterialParameterPair.Key.Get())
554     Вызывает MaterialParameterPair.Value.PullParametersFrom(MID)
```

<a id="sym-841626"></a>

## UAvaMaterialParameterModifier::RestoreMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 559 · function

```
void UAvaMaterialParameterModifier::RestoreMaterialParameters()
```

AST · строки 559–569

```
562 Перебор — for (TPair<TWeakObjectPtr<UMaterialInstanceDynamic>, FAvaMaterialParameterMap>& MaterialParameterPair : SavedMaterialParameters)
564   Если (UMaterialInstanceDynamic* MID = MaterialParameterPair.Key.Get())
566     Вызывает MaterialParameterPair.Value.PushParametersTo(MID)
```

<a id="sym-841627"></a>

## UAvaMaterialParameterModifier::ScanActorMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 571 · function

```
void UAvaMaterialParameterModifier::ScanActorMaterials()
```

AST · строки 571–618

```
574 Объявляет — TSet<UMaterialInstanceDynamic*> PrevScannedMaterials;
575 Перебор — for (TPair<TWeakObjectPtr<UMaterialInstanceDynamic>, FAvaMaterialParameterMap>& MaterialParameterPair : SavedMaterialParameters)
577   Вызывает PrevScannedMaterials.Add(MaterialParameterPair.Key.Get())
580 Вызывает ForEachComponent<UPrimitiveComponent>([this, &PrevScannedMaterials](UPrimitiveComponent* InComponent)->bool { #if WITH_EDITOR if (InComponent->IsVisualizationComponent()) { return true; } #endif for (UMaterialInstanceDynamic* MID : GetComponentDynamicMaterials(InComponent)) { const bool bMaterialAdded = !SavedMaterialParameters.Contains(MID); FAvaMaterialParameterMap& ParameterMap = SavedMaterialParameters.FindOrAdd(MID); // Removed untracked keys ParameterMap.MatchKeys(MaterialParameters); if (bMaterialAdded) { // Save original values ParameterMap.PullParametersFrom(MID); OnActorMaterialAdded(MID); } PrevScannedMaterials.Remove(MID); } return true; } , EActorModifierCoreComponentType::All , bUpdateChildren ? EActorModifierCoreLookup::SelfAndAllChildren : EActorModifierCoreLookup::Self)
613 Перебор — for (UMaterialInstanceDynamic* MID : PrevScannedMaterials)
615   Вызывает SavedMaterialParameters.Remove(MID)
616   Вызывает OnActorMaterialRemoved(MID)
```

<a id="sym-841628"></a>

## UAvaMaterialParameterModifier::ScanActorMaterials::__anon827f51fc0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 581 · function

```
bool UAvaMaterialParameterModifier::ScanActorMaterials::__anon827f51fc0302(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 581–608

```
580 Захват лямбды — [this, &PrevScannedMaterials]
582 Ветка препроцессора — #if WITH_EDITOR
583   Если (InComponent->IsVisualizationComponent())
585     Возвращает true
589 Перебор — for (UMaterialInstanceDynamic* MID : GetComponentDynamicMaterials(InComponent))
591   Объявляет — const bool bMaterialAdded = !SavedMaterialParameters.Contains(MID);
592   Объявляет — FAvaMaterialParameterMap& ParameterMap = SavedMaterialParameters.FindOrAdd(MID);
595   Вызывает ParameterMap.MatchKeys(MaterialParameters)
597   Если (bMaterialAdded)
600     Вызывает ParameterMap.PullParametersFrom(MID)
601     Вызывает OnActorMaterialAdded(MID)
604   Вызывает PrevScannedMaterials.Remove(MID)
607 Возвращает true
```

<a id="sym-841629"></a>

## UAvaMaterialParameterModifier::OnMaterialParametersChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 620 · function

```
void UAvaMaterialParameterModifier::OnMaterialParametersChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 620–623

```
622 Вызывает MarkModifierDirty()
```

<a id="sym-841630"></a>

## UAvaMaterialParameterModifier::OnUpdateChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMaterialParameterModifier.cpp, строка 625 · function

```
void UAvaMaterialParameterModifier::OnUpdateChildrenChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 625–628

```
627 Вызывает MarkModifierDirty()
```

<a id="sym-841631"></a>

## UAvaMirrorModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 14 · function

```
void UAvaMirrorModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 14–24

```
16 Вызывает Super::OnModifierCDOSetup(InMetadata)
18 Вызывает InMetadata.SetName(TEXT("Mirror"))
19 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
20 Ветка препроцессора — #if WITH_EDITOR
21   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Mirror"))
22   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Duplicates and mirrors a geometry shape along a plane"))
```

<a id="sym-841632"></a>

## UAvaMirrorModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 26 · function

```
void UAvaMirrorModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 26–33

```
28 Вызывает Super::OnModifierAdded(InReason)
30 Ветка препроцессора — #if WITH_EDITOR
31   Вызывает CreatePreviewComponent()
```

<a id="sym-841633"></a>

## UAvaMirrorModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 35 · function

```
void UAvaMirrorModifier::Apply()
```

AST · строки 35–89

```
37 Объявляет — const FTransform MirrorFrame(MirrorFrameRotation, MirrorFramePosition);
39 Если (!MirrorFrame.IsValid())
41   Вызывает Next()
42   Завершает вызов без значения
45 Объявляет — UDynamicMeshComponent* const DynMeshComp = GetMeshComponent();
47 Если (!IsValid(DynMeshComp))
49   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
50   Завершает вызов без значения
53 Объявляет — using namespace UE::Geometry;
55 Объявляет — constexpr double PlaneTolerance = FMathf::ZeroTolerance * 10.0;
57 Объявляет — const FFrame3d UseCutFrame(MirrorFrame);
58 Объявляет — const FVector3d MirrorPlaneOrigin = UseCutFrame.Origin;
59 Объявляет — FVector3d UseNormal = UseCutFrame.Z();
61 Если (bApplyPlaneCut && bFlipCutSide)
63   Записывает в UseNormal значение -UseNormal
66 Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([this, MirrorPlaneOrigin, UseNormal, PlaneTolerance](FDynamicMesh3& EditMesh) { if (bApplyPlaneCut) { FMeshPlaneCut Cutter(&EditMesh, MirrorPlaneOrigin, UseNormal); Cutter.PlaneTolerance = PlaneTolerance; Cutter.Cut(); } FMeshMirror MirrorOperation(&EditMesh, MirrorPlaneOrigin, UseNormal); MirrorOperation.bWeldAlongPlane = bWeldAlongPlane; MirrorOperation.bAllowBowtieVertexCreation = false; MirrorOperation.PlaneTolerance = PlaneTolerance; MirrorOperation.MirrorAndAppend(nullptr); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
84 Ветка препроцессора — #if WITH_EDITOR
85   Вызывает UpdatePreviewComponent()
88 Вызывает Next()
```

<a id="sym-841634"></a>

## UAvaMirrorModifier::Apply::__anoneb7d45470102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 67 · function

```
UAvaMirrorModifier::Apply::__anoneb7d45470102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 67–82

```
66 Захват лямбды — [this, MirrorPlaneOrigin, UseNormal, PlaneTolerance]
68 Если (bApplyPlaneCut)
70   Объявляет — FMeshPlaneCut Cutter(&EditMesh, MirrorPlaneOrigin, UseNormal);
71   Записывает в Cutter.PlaneTolerance значение PlaneTolerance
72   Вызывает Cutter.Cut()
75 Объявляет — FMeshMirror MirrorOperation(&EditMesh, MirrorPlaneOrigin, UseNormal);
76 Записывает в MirrorOperation.bWeldAlongPlane значение bWeldAlongPlane
77 Записывает в MirrorOperation.bAllowBowtieVertexCreation значение false
78 Записывает в MirrorOperation.PlaneTolerance значение PlaneTolerance
80 Вызывает MirrorOperation.MirrorAndAppend(nullptr)
```

<a id="sym-841635"></a>

## UAvaMirrorModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 91 · function

```
void UAvaMirrorModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 91–98

```
93 Вызывает Super::OnModifierDisabled(InReason)
95 Ветка препроцессора — #if WITH_EDITOR
96   Вызывает UpdatePreviewComponent()
```

<a id="sym-841636"></a>

## UAvaMirrorModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 100 · function

```
void UAvaMirrorModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST · строки 100–107

```
102 Вызывает Super::OnModifierRemoved(InReason)
104 Ветка препроцессора — #if WITH_EDITOR
105   Вызывает DestroyPreviewComponent()
```

<a id="sym-841637"></a>

## UAvaMirrorModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 110 · function

```
void UAvaMirrorModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 110–138

```
112 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
114 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
116 Объявляет — static const FName ShowMirrorFrameName = GET_MEMBER_NAME_CHECKED(UAvaMirrorModifier, bShowMirrorFrame);
117 Объявляет — static const FName ApplyPlaneCutName = GET_MEMBER_NAME_CHECKED(UAvaMirrorModifier, bApplyPlaneCut);
118 Объявляет — static const FName ApplyPlaneCutFlipCutSideName = GET_MEMBER_NAME_CHECKED(UAvaMirrorModifier, bFlipCutSide);
119 Объявляет — static const FName WeldAlongPlaneName = GET_MEMBER_NAME_CHECKED(UAvaMirrorModifier, bWeldAlongPlane);
120 Объявляет — static const FName MirrorFramePositionName = GET_MEMBER_NAME_CHECKED(UAvaMirrorModifier, MirrorFramePosition);
121 Объявляет — static const FName MirrorFrameRotationName = GET_MEMBER_NAME_CHECKED(UAvaMirrorModifier, MirrorFrameRotation);
123 Если (MemberName == MirrorFramePositionName || MemberName == MirrorFrameRotationName)
126   Вызывает OnMirrorFrameChanged()
128 Иначе
128   Если (MemberName == ApplyPlaneCutName || MemberName == ApplyPlaneCutFlipCutSideName || MemberName == WeldAlongPlaneName)
132     Вызывает OnMirrorOptionChanged()
134   Иначе
134     Если (MemberName == ShowMirrorFrameName)
136       Вызывает OnShowMirrorFrameChanged()
```

<a id="sym-841638"></a>

## UAvaMirrorModifier::SetMirrorFramePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 141 · function

```
void UAvaMirrorModifier::SetMirrorFramePosition(const FVector & InMirrorFramePosition)
```

AST · строки 141–150

```
143 Если (MirrorFramePosition == InMirrorFramePosition)
145   Завершает вызов без значения
148 Записывает в MirrorFramePosition значение InMirrorFramePosition
149 Вызывает OnMirrorFrameChanged()
```

<a id="sym-841639"></a>

## UAvaMirrorModifier::SetMirrorFrameRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 152 · function

```
void UAvaMirrorModifier::SetMirrorFrameRotation(const FRotator & InMirrorFrameRotation)
```

AST · строки 152–161

```
154 Если (MirrorFrameRotation == InMirrorFrameRotation)
156   Завершает вызов без значения
159 Записывает в MirrorFrameRotation значение InMirrorFrameRotation
160 Вызывает OnMirrorFrameChanged()
```

<a id="sym-841640"></a>

## UAvaMirrorModifier::SetApplyPlaneCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 163 · function

```
void UAvaMirrorModifier::SetApplyPlaneCut(bool bInApplyPlaneCut)
```

AST · строки 163–172

```
165 Если (bApplyPlaneCut == bInApplyPlaneCut)
167   Завершает вызов без значения
170 Записывает в bApplyPlaneCut значение bInApplyPlaneCut
171 Вызывает OnMirrorOptionChanged()
```

<a id="sym-841641"></a>

## UAvaMirrorModifier::SetFlipCutSide

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 174 · function

```
void UAvaMirrorModifier::SetFlipCutSide(bool bInFlipCutSide)
```

AST · строки 174–183

```
176 Если (bFlipCutSide == bInFlipCutSide)
178   Завершает вызов без значения
181 Записывает в bFlipCutSide значение bInFlipCutSide
182 Вызывает OnMirrorOptionChanged()
```

<a id="sym-841642"></a>

## UAvaMirrorModifier::SetWeldAlongPlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 185 · function

```
void UAvaMirrorModifier::SetWeldAlongPlane(bool bInWeldAlongPlane)
```

AST · строки 185–194

```
187 Если (bWeldAlongPlane == bInWeldAlongPlane)
189   Завершает вызов без значения
192 Записывает в bWeldAlongPlane значение bInWeldAlongPlane
193 Вызывает OnMirrorOptionChanged()
```

<a id="sym-841643"></a>

## UAvaMirrorModifier::OnMirrorFrameChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 196 · function

```
void UAvaMirrorModifier::OnMirrorFrameChanged()
```

AST · строки 196–203

```
198 Ветка препроцессора — #if WITH_EDITOR
199   Вызывает UpdatePreviewComponent()
202 Вызывает MarkModifierDirty()
```

<a id="sym-841644"></a>

## UAvaMirrorModifier::OnMirrorOptionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 205 · function

```
void UAvaMirrorModifier::OnMirrorOptionChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает MarkModifierDirty()
```

<a id="sym-841645"></a>

## UAvaMirrorModifier::CreatePreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 211 · function

```
void UAvaMirrorModifier::CreatePreviewComponent()
```

AST · строки 211–217

```
213 Если (UDynamicMeshComponent* const DynMeshComponent = GetMeshComponent())
215   Вызывает PreviewPlane.Create(DynMeshComponent)
```

<a id="sym-841646"></a>

## UAvaMirrorModifier::DestroyPreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 219 · function

```
void UAvaMirrorModifier::DestroyPreviewComponent()
```

Передаёт управление PreviewPlane.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает PreviewPlane.Destroy()
```

<a id="sym-841647"></a>

## UAvaMirrorModifier::UpdatePreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 224 · function

```
void UAvaMirrorModifier::UpdatePreviewComponent()
```

AST · строки 224–240

```
226 Вызывает PreviewPlane.Update(FTransform( MirrorFrameRotation, MirrorFramePosition, FVector(1.5, 1.5, 0.005) ))
232 Если (bShowMirrorFrame && IsModifierEnabled())
234   Вызывает PreviewPlane.Show()
236 Иначе
238   Вызывает PreviewPlane.Hide()
```

<a id="sym-841648"></a>

## UAvaMirrorModifier::OnShowMirrorFrameChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaMirrorModifier.cpp, строка 242 · function

```
void UAvaMirrorModifier::OnShowMirrorFrameChanged()
```

Передаёт управление UpdatePreviewComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает UpdatePreviewComponent()
```

<a id="sym-841649"></a>

## UAvaNormalModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 12 · function

```
void UAvaNormalModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 12–22

```
14 Вызывает Super::OnModifierCDOSetup(InMetadata)
16 Вызывает InMetadata.SetName(TEXT("Normal"))
17 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
18 Ветка препроцессора — #if WITH_EDITOR
19   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Normal"))
20   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Recompute the normals and split them based on different options"))
```

<a id="sym-841650"></a>

## UAvaNormalModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 24 · function

```
void UAvaNormalModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

Передаёт управление Super::OnModifierAdded с аргументами InReason. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Super::OnModifierAdded(InReason)
```

<a id="sym-841651"></a>

## UAvaNormalModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 29 · function

```
void UAvaNormalModifier::Apply()
```

AST · строки 29–108

```
31 Объявляет — UDynamicMeshComponent* const DynMeshComp = GetMeshComponent();
33 Если (!IsValid(DynMeshComp))
35   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
36   Завершает вызов без значения
39 Объявляет — using namespace UE::Geometry;
41 Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([this](FDynamicMesh3& EditMesh) { FDynamicMeshNormalOverlay* NormalOverlay = EditMesh.Attributes()->PrimaryNormals(); FMeshNormals MeshNormals(&EditMesh); const bool bRecomputeNormals = bAreaWeighted || bAngleWeighted || bInvert || SplitMethod != EAvaNormalModifierSplitMethod::None; if (bInvert) { EditMesh.ReverseOrientation(true); } switch (SplitMethod) { case EAvaNormalModifierSplitMethod::Triangle: FMeshNormals::InitializeMeshToPerTriangleNormals(&EditMesh); break; case EAvaNormalModifierSplitMethod::Vertex: FMeshNormals::InitializeOverlayToPerVertexNormals(NormalOverlay, false); break; case EAvaNormalModifierSplitMethod::PolyGroup: { // Gather groups in mesh FPolygroupSet MeshGroups(&EditMesh); const int32 Layer = GetPolyGroupLayerIdx(); if (Layer != INDEX_NONE && Layer < EditMesh.Attributes()->NumPolygroupLayers()) { const FDynamicMeshPolygroupAttribute* PolyGroupAttr = EditMesh.Attributes()->GetPolygroupLayer(Layer); MeshGroups = FPolygroupSet(&EditMesh, PolyGroupAttr); } // Share vertex between tris if we are from same group NormalOverlay->CreateFromPredicate([&MeshGroups, Layer](int VID, int TA, int TB) { if (MeshGroups.PolygroupAttrib) { return MeshGroups.GetTriangleGroup(TA) == MeshGroups.GetTriangleGroup(TB) && MeshGroups.GetTriangleGroup(TA) == Layer; } return MeshGroups.GetTriangleGroup(TA) == MeshGroups.GetTriangleGroup(TB); }, 0); } break; case EAvaNormalModifierSplitMethod::Threshold: { // Compute normals because we need them for threshold comparison MeshNormals.ComputeTriangleNormals(); const TArray<FVector3d>& Normals = MeshNormals.GetNormals(); // Share vertex between tris if we do not surpass a threshold float AngleThresholdRadians = FMathf::Cos(AngleThreshold * FMathf::DegToRad); NormalOverlay->CreateFromPredicate([&Normals, &AngleThresholdRadians](int VID, int TA, int TB) { return Normals[TA].Dot(Normals[TB]) > AngleThresholdRadians; }, 0); } break; default: break; } if (bRecomputeNormals) { // Recompute normals with area or angle weight MeshNormals.RecomputeOverlayNormals(NormalOverlay, bAreaWeighted, bAngleWeighted); // Copy mesh normals to overlay MeshNormals.CopyToOverlay(NormalOverlay, false); } }, EDynamicMeshChangeType::AttributeEdit, EDynamicMeshAttributeChangeFlags::NormalsTangents)
107 Вызывает Next()
```

<a id="sym-841652"></a>

## UAvaNormalModifier::Apply::__anon008c2ed50102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 42 · function

```
UAvaNormalModifier::Apply::__anon008c2ed50102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 42–105

```
41 Захват лямбды — [this]
43 Объявляет — FDynamicMeshNormalOverlay* NormalOverlay = EditMesh.Attributes()->PrimaryNormals();
44 Объявляет — FMeshNormals MeshNormals(&EditMesh);
45 Объявляет — const bool bRecomputeNormals = bAreaWeighted || bAngleWeighted || bInvert || SplitMethod != EAvaNormalModifierSplitMethod::None;
47 Если (bInvert)
49   Вызывает EditMesh.ReverseOrientation(true)
52 Выбор ветви — switch (SplitMethod)
54   Ветка EAvaNormalModifierSplitMethod::Triangle
55     Вызывает FMeshNormals::InitializeMeshToPerTriangleNormals(&EditMesh)
56     Выходит из ближайшего цикла или switch — break;
57   Ветка EAvaNormalModifierSplitMethod::Vertex
58     Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(NormalOverlay, false)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка EAvaNormalModifierSplitMethod::PolyGroup
63     Объявляет — FPolygroupSet MeshGroups(&EditMesh);
64     Объявляет — const int32 Layer = GetPolyGroupLayerIdx();
65     Если (Layer != INDEX_NONE && Layer < EditMesh.Attributes()->NumPolygroupLayers())
67       Объявляет — const FDynamicMeshPolygroupAttribute* PolyGroupAttr = EditMesh.Attributes()->GetPolygroupLayer(Layer);
68       Записывает в MeshGroups значение FPolygroupSet(&EditMesh, PolyGroupAttr)
71     Вызывает NormalOverlay->CreateFromPredicate([&MeshGroups, Layer](int VID, int TA, int TB) { if (MeshGroups.PolygroupAttrib) { return MeshGroups.GetTriangleGroup(TA) == MeshGroups.GetTriangleGroup(TB) && MeshGroups.GetTriangleGroup(TA) == Layer; } return MeshGroups.GetTriangleGroup(TA) == MeshGroups.GetTriangleGroup(TB); }, 0)
80     Выходит из ближайшего цикла или switch — break;
81   Ветка EAvaNormalModifierSplitMethod::Threshold
84     Вызывает MeshNormals.ComputeTriangleNormals()
85     Объявляет — const TArray<FVector3d>& Normals = MeshNormals.GetNormals();
87     Объявляет — float AngleThresholdRadians = FMathf::Cos(AngleThreshold * FMathf::DegToRad);
88     Вызывает NormalOverlay->CreateFromPredicate([&Normals, &AngleThresholdRadians](int VID, int TA, int TB) { return Normals[TA].Dot(Normals[TB]) > AngleThresholdRadians; }, 0)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка default
95     Выходит из ближайшего цикла или switch — break;
98 Если (bRecomputeNormals)
101   Вызывает MeshNormals.RecomputeOverlayNormals(NormalOverlay, bAreaWeighted, bAngleWeighted)
103   Вызывает MeshNormals.CopyToOverlay(NormalOverlay, false)
```

<a id="sym-841653"></a>

## UAvaNormalModifier::Apply::__anon008c2ed50102::__anon008c2ed50202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 72 · function

```
UAvaNormalModifier::Apply::__anon008c2ed50102::__anon008c2ed50202(int VID, int TA, int TB)
```

Лямбда AST · строки 72–78

```
71 Захват лямбды — [&MeshGroups, Layer]
73 Если (MeshGroups.PolygroupAttrib)
75   Возвращает MeshGroups.GetTriangleGroup(TA) == MeshGroups.GetTriangleGroup(TB) && MeshGroups.GetTriangleGroup(TA) == Layer
77 Возвращает MeshGroups.GetTriangleGroup(TA) == MeshGroups.GetTriangleGroup(TB)
```

<a id="sym-841654"></a>

## UAvaNormalModifier::Apply::__anon008c2ed50102::__anon008c2ed50302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 89 · function

```
UAvaNormalModifier::Apply::__anon008c2ed50102::__anon008c2ed50302(int VID, int TA, int TB)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&Normals, &AngleThresholdRadians]
90 Возвращает Normals[TA].Dot(Normals[TB]) > AngleThresholdRadians
```

<a id="sym-841655"></a>

## UAvaNormalModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 111 · function

```
void UAvaNormalModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 111–148

```
113 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
115 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
117 Объявляет — static const FName AngleWeightedName = GET_MEMBER_NAME_CHECKED(UAvaNormalModifier, bAngleWeighted);
118 Объявляет — static const FName AreaWeightedName = GET_MEMBER_NAME_CHECKED(UAvaNormalModifier, bAreaWeighted);
119 Объявляет — static const FName InvertName = GET_MEMBER_NAME_CHECKED(UAvaNormalModifier, bInvert);
120 Объявляет — static const FName SplitMethodName = GET_MEMBER_NAME_CHECKED(UAvaNormalModifier, SplitMethod);
121 Объявляет — static const FName AngleThresholdName = GET_MEMBER_NAME_CHECKED(UAvaNormalModifier, AngleThreshold);
122 Объявляет — static const FName PolyGroupLayerName = GET_MEMBER_NAME_CHECKED(UAvaNormalModifier, PolyGroupLayer);
124 Если (MemberName == AngleWeightedName)
126   Вызывает OnAngleWeightedChanged()
128 Иначе
128   Если (MemberName == AreaWeightedName)
130     Вызывает OnAreaWeightedChanged()
132   Иначе
132     Если (MemberName == InvertName)
134       Вызывает OnInvertChanged()
136     Иначе
136       Если (MemberName == SplitMethodName)
138         Вызывает OnSplitMethodChanged()
140       Иначе
140         Если (MemberName == AngleThresholdName)
142           Вызывает OnAngleThresholdChanged()
144         Иначе
144           Если (MemberName == PolyGroupLayerName)
146             Вызывает OnPolyGroupLayerChanged()
```

<a id="sym-841656"></a>

## UAvaNormalModifier::SetAngleWeighted

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 151 · function

```
void UAvaNormalModifier::SetAngleWeighted(bool bInAngleWeighted)
```

AST · строки 151–160

```
153 Если (bAngleWeighted == bInAngleWeighted)
155   Завершает вызов без значения
158 Записывает в bAngleWeighted значение bInAngleWeighted
159 Вызывает OnAngleWeightedChanged()
```

<a id="sym-841657"></a>

## UAvaNormalModifier::SetAreaWeighted

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 162 · function

```
void UAvaNormalModifier::SetAreaWeighted(bool bInAreaWeighted)
```

AST · строки 162–171

```
164 Если (bAreaWeighted == bInAreaWeighted)
166   Завершает вызов без значения
169 Записывает в bAreaWeighted значение bInAreaWeighted
170 Вызывает OnAreaWeightedChanged()
```

<a id="sym-841658"></a>

## UAvaNormalModifier::SetInvert

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 173 · function

```
void UAvaNormalModifier::SetInvert(bool bInInvert)
```

AST · строки 173–182

```
175 Если (bInvert == bInInvert)
177   Завершает вызов без значения
180 Записывает в bInvert значение bInInvert
181 Вызывает OnInvertChanged()
```

<a id="sym-841659"></a>

## UAvaNormalModifier::SetSplitMethod

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 184 · function

```
void UAvaNormalModifier::SetSplitMethod(EAvaNormalModifierSplitMethod InSplitMethod)
```

AST · строки 184–193

```
186 Если (SplitMethod == InSplitMethod)
188   Завершает вызов без значения
191 Записывает в SplitMethod значение InSplitMethod
192 Вызывает OnSplitMethodChanged()
```

<a id="sym-841660"></a>

## UAvaNormalModifier::SetAngleThreshold

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 195 · function

```
void UAvaNormalModifier::SetAngleThreshold(float InAngleThreshold)
```

AST · строки 195–209

```
197 Если (AngleThreshold == InAngleThreshold)
199   Завершает вызов без значения
202 Если (InAngleThreshold < 0.f || InAngleThreshold > 180.f)
204   Завершает вызов без значения
207 Записывает в AngleThreshold значение InAngleThreshold
208 Вызывает OnAngleThresholdChanged()
```

<a id="sym-841661"></a>

## UAvaNormalModifier::SetPolyGroupLayerIdx

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 211 · function

```
void UAvaNormalModifier::SetPolyGroupLayerIdx(int32 InPolyGroupLayer)
```

AST · строки 211–229

```
213 Объявляет — const TArray<FString> Layers = GetPolyGroupLayers();
215 Если (!Layers.IsValidIndex(InPolyGroupLayer))
217   Завершает вызов без значения
220 Объявляет — FString PolyGroupLayerStr(Layers[InPolyGroupLayer]);
222 Если (PolyGroupLayer == PolyGroupLayerStr)
224   Завершает вызов без значения
227 Записывает в PolyGroupLayer значение PolyGroupLayerStr
228 Вызывает OnPolyGroupLayerChanged()
```

<a id="sym-841662"></a>

## UAvaNormalModifier::GetPolyGroupLayerIdx

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 231 · function

```
int32 UAvaNormalModifier::GetPolyGroupLayerIdx() const
```

AST · строки 231–239

```
233 Если (PolyGroupLayer == TEXT("None"))
235   Возвращает INDEX_NONE
237 Объявляет — const TArray<FString> Layers = GetPolyGroupLayers();
238 Возвращает Layers.Find(PolyGroupLayer)
```

<a id="sym-841663"></a>

## UAvaNormalModifier::SetPolyGroupLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 241 · function

```
void UAvaNormalModifier::SetPolyGroupLayer(const FString & InPolyGroupLayer)
```

AST · строки 241–256

```
243 Если (PolyGroupLayer == InPolyGroupLayer)
245   Завершает вызов без значения
248 Объявляет — const TArray<FString> Layers = GetPolyGroupLayers();
249 Если (!Layers.Contains(InPolyGroupLayer))
251   Завершает вызов без значения
254 Записывает в PolyGroupLayer значение InPolyGroupLayer
255 Вызывает OnPolyGroupLayerChanged()
```

<a id="sym-841664"></a>

## UAvaNormalModifier::OnAngleWeightedChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 258 · function

```
void UAvaNormalModifier::OnAngleWeightedChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает MarkModifierDirty()
```

<a id="sym-841665"></a>

## UAvaNormalModifier::OnAreaWeightedChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 263 · function

```
void UAvaNormalModifier::OnAreaWeightedChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает MarkModifierDirty()
```

<a id="sym-841666"></a>

## UAvaNormalModifier::OnInvertChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 268 · function

```
void UAvaNormalModifier::OnInvertChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает MarkModifierDirty()
```

<a id="sym-841667"></a>

## UAvaNormalModifier::OnSplitMethodChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 273 · function

```
void UAvaNormalModifier::OnSplitMethodChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает MarkModifierDirty()
```

<a id="sym-841668"></a>

## UAvaNormalModifier::OnAngleThresholdChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 278 · function

```
void UAvaNormalModifier::OnAngleThresholdChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает MarkModifierDirty()
```

<a id="sym-841669"></a>

## UAvaNormalModifier::OnPolyGroupLayerChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 283 · function

```
void UAvaNormalModifier::OnPolyGroupLayerChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает MarkModifierDirty()
```

<a id="sym-841670"></a>

## UAvaNormalModifier::GetPolyGroupLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaNormalModifier.cpp, строка 288 · function

```
TArray<FString> UAvaNormalModifier::GetPolyGroupLayers() const
```

AST · строки 288–310

```
290 Объявляет — TArray<FString> Layers;
291 Если (IsMeshValid())
293   Если (FDynamicMesh3* Mesh = GetMeshComponent()->GetMesh())
295     Если (const int32 NumPolyGroupLayers = Mesh->Attributes()->NumPolygroupLayers())
297       Цикл — for (int32 Idx = 0; Idx < NumPolyGroupLayers; Idx++)
299         Объявляет — const UE::Geometry::FDynamicMeshPolygroupAttribute* PolyGroup = Mesh->Attributes()->GetPolygroupLayer(Idx);
300         Вызывает Layers.Add(FString::FromInt(Idx) + TEXT(". ") + PolyGroup->GetName().ToString())
305 Иначе
307   Вызывает Layers.Add(TEXT("None"))
309 Возвращает Layers
```

<a id="sym-841671"></a>

## UAvaOutlineModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 16 · function

```
void UAvaOutlineModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 16–43

```
18 Вызывает Super::OnModifierCDOSetup(InMetadata)
20 Вызывает InMetadata.SetName(TEXT("Outline"))
21 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
22 Ветка препроцессора — #if WITH_EDITOR
23   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Outline"))
24   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Creates a new region inside or outside of a geometry shape"))
27 Вызывает InMetadata.DisallowAfter(TEXT("Extrude"))
28 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { bool bSupported = false; if(InActor) { if (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>()) { DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& ProcessMesh) { bSupported = ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0; }); } } return bSupported; })
```

<a id="sym-841672"></a>

## UAvaOutlineModifier::OnModifierCDOSetup::__anon4c001fcc0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 29 · function

```
bool UAvaOutlineModifier::OnModifierCDOSetup::__anon4c001fcc0102(const AActor* InActor)
```

Лямбда AST · строки 29–42

```
28 Захват лямбды — []
30 Объявляет — bool bSupported = false;
31 Если (InActor)
33   Если (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>())
35     Вызывает DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& ProcessMesh) { bSupported = ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0; })
41 Возвращает bSupported
```

<a id="sym-841673"></a>

## UAvaOutlineModifier::OnModifierCDOSetup::__anon4c001fcc0102::__anon4c001fcc0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 36 · function

```
UAvaOutlineModifier::OnModifierCDOSetup::__anon4c001fcc0102::__anon4c001fcc0202(const FDynamicMesh3& ProcessMesh)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&bSupported]
37 Записывает в bSupported значение ProcessMesh.VertexCount() > 0 && static_cast<FBox>(ProcessMesh.GetBounds(true)).GetSize().X == 0
```

<a id="sym-841674"></a>

## UAvaOutlineModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 45 · function

```
void UAvaOutlineModifier::Apply()
```

AST · строки 45–158

```
47 Если (Distance == 0.f)
49   Вызывает Next()
50   Завершает вызов без значения
53 Объявляет — const bool bIsEmptyTriangleCount = PreModifierCachedMesh->TriangleCount() == 0;
54 Объявляет — const bool bHasNoAttributes = !PreModifierCachedMesh->HasAttributes();
56 Если (bIsEmptyTriangleCount || bHasNoAttributes)
58   Вызывает Fail(LOCTEXT("InvalidMeshData", "Invalid triangle count or attributes"))
59   Завершает вызов без значения
63 Если (Mode == EAvaOutlineMode::Inset && Distance > GetMaxInsetDistance())
65   Записывает в Distance значение GetMaxInsetDistance()
68 Объявляет — using namespace UE::Geometry;
70 Вызывает GetMeshComponent()->EditMesh([this](FDynamicMesh3& EditMesh) { FDynamicMeshNormalOverlay* const NormalOverlay = EditMesh.Attributes()->PrimaryNormals(); FDynamicMeshUVOverlay* const UVOverlay = EditMesh.Attributes()->PrimaryUV(); const FVector Size3D = GetMeshBounds().GetSize(); if (EditMesh.TriangleCount() > 0) { // weld edges to avoid loose triangles inside FMergeCoincidentMeshEdges WeldOp(&EditMesh); WeldOp.Apply(); } // setup inset region by selecting triangles facing -X FInsetMeshRegion InsetOp(&EditMesh); for (int32 TId : EditMesh.TriangleIndicesItr()) { FVector3d TriNormal = EditMesh.GetTriNormal(TId); if (TriNormal.Equals(-FVector::XAxisVector)) { InsetOp.Triangles.Add(TId); } } InsetOp.AreaCorrection = 0.f; InsetOp.InsetDistance = (Mode == EAvaOutlineMode::Outset) ? -Distance : Distance; InsetOp.bSolveRegionInteriors = false; InsetOp.Softness = 1.f; InsetOp.bReproject = false; InsetOp.UVScaleFactor = (Size3D.Y/Size3D.Z) / Size3D.Y; InsetOp.Apply(); // fix normals and reverse triangles for (int32 TId : InsetOp.AllModifiedTriangles) { if (!InsetOp.Triangles.Contains(TId)) { if (Mode == EAvaOutlineMode::Outset) { EditMesh.ReverseTriOrientation(TId); const FIndex3i VerticesIdx = EditMesh.GetTriangle(TId); const int32 NIdA = NormalOverlay->GetElementIDAtVertex(TId, VerticesIdx.A); const int32 NIdB = NormalOverlay->GetElementIDAtVertex(TId, VerticesIdx.B); const int32 NIdC = NormalOverlay->GetElementIDAtVertex(TId, VerticesIdx.C); const FVector3f NormalA = -1 * NormalOverlay->GetElement(NIdA); const FVector3f NormalB = -1 * NormalOverlay->GetElement(NIdA); const FVector3f NormalC = -1 * NormalOverlay->GetElement(NIdA); NormalOverlay->SetElement(NIdA, NormalA); NormalOverlay->SetElement(NIdB, NormalB); NormalOverlay->SetElement(NIdC, NormalC); } } else if(bRemoveInside) { EditMesh.RemoveTriangle(TId); } } // Remove original triangle if we remove inside if (bRemoveInside) { for (const int32 TId : InsetOp.Triangles) { InsetOp.AllModifiedTriangles.Remove(TId); } } // fix uv by planar projection const FTransform PlaneTransform(FRotator(0, 90, 90), FVector(0), FVector(Size3D.Y, Size3D.Z, 0)); FDynamicMeshUVEditor UVEditor(&EditMesh, UVOverlay); const FFrame3d ProjectionFrame(PlaneTransform); const FVector Scale = PlaneTransform.GetScale3D(); const FVector2d Dimensions(Scale.X, Scale.Y); FUVEditResult Result; UVEditor.SetTriangleUVsFromPlanarProjection(InsetOp.AllModifiedTriangles, [](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions, &Result); if (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(GetModifiedActor())) { if (UAvaShapeDynamicMeshBase* ShapeGenerator = ShapeActor->GetDynamicMesh()) { FAvaShapeMaterialUVParameters& UVParams = *ShapeGenerator->GetInUseMaterialUVParams(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY); UE::AvaShapes::TransformMeshUVs(EditMesh, Result.NewUVElements, UVParams, FVector2D(Size3D.Y,Size3D.Z), FVector2D(0.5, 0.5), 0.f); } } })
157 Вызывает Next()
```

<a id="sym-841675"></a>

## UAvaOutlineModifier::Apply::__anon4c001fcc0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 71 · function

```
UAvaOutlineModifier::Apply::__anon4c001fcc0302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 71–155

```
70 Захват лямбды — [this]
72 Объявляет — FDynamicMeshNormalOverlay* const NormalOverlay = EditMesh.Attributes()->PrimaryNormals();
73 Объявляет — FDynamicMeshUVOverlay* const UVOverlay = EditMesh.Attributes()->PrimaryUV();
74 Объявляет — const FVector Size3D = GetMeshBounds().GetSize();
76 Если (EditMesh.TriangleCount() > 0)
79   Объявляет — FMergeCoincidentMeshEdges WeldOp(&EditMesh);
80   Вызывает WeldOp.Apply()
84 Объявляет — FInsetMeshRegion InsetOp(&EditMesh);
85 Перебор — for (int32 TId : EditMesh.TriangleIndicesItr())
87   Объявляет — FVector3d TriNormal = EditMesh.GetTriNormal(TId);
88   Если (TriNormal.Equals(-FVector::XAxisVector))
90     Вызывает InsetOp.Triangles.Add(TId)
93 Записывает в InsetOp.AreaCorrection значение 0.f
94 Записывает в InsetOp.InsetDistance значение (Mode == EAvaOutlineMode::Outset) ? -Distance : Distance
95 Записывает в InsetOp.bSolveRegionInteriors значение false
96 Записывает в InsetOp.Softness значение 1.f
97 Записывает в InsetOp.bReproject значение false
98 Записывает в InsetOp.UVScaleFactor значение (Size3D.Y/Size3D.Z) / Size3D.Y
99 Вызывает InsetOp.Apply()
102 Перебор — for (int32 TId : InsetOp.AllModifiedTriangles)
104   Если (!InsetOp.Triangles.Contains(TId))
106     Если (Mode == EAvaOutlineMode::Outset)
108       Вызывает EditMesh.ReverseTriOrientation(TId)
109       Объявляет — const FIndex3i VerticesIdx = EditMesh.GetTriangle(TId);
110       Объявляет — const int32 NIdA = NormalOverlay->GetElementIDAtVertex(TId, VerticesIdx.A);
111       Объявляет — const int32 NIdB = NormalOverlay->GetElementIDAtVertex(TId, VerticesIdx.B);
112       Объявляет — const int32 NIdC = NormalOverlay->GetElementIDAtVertex(TId, VerticesIdx.C);
113       Объявляет — const FVector3f NormalA = -1 * NormalOverlay->GetElement(NIdA);
114       Объявляет — const FVector3f NormalB = -1 * NormalOverlay->GetElement(NIdA);
115       Объявляет — const FVector3f NormalC = -1 * NormalOverlay->GetElement(NIdA);
116       Вызывает NormalOverlay->SetElement(NIdA, NormalA)
117       Вызывает NormalOverlay->SetElement(NIdB, NormalB)
118       Вызывает NormalOverlay->SetElement(NIdC, NormalC)
121   Иначе
121     Если (bRemoveInside)
123       Вызывает EditMesh.RemoveTriangle(TId)
128 Если (bRemoveInside)
130   Перебор — for (const int32 TId : InsetOp.Triangles)
132     Вызывает InsetOp.AllModifiedTriangles.Remove(TId)
137 Объявляет — const FTransform PlaneTransform(FRotator(0, 90, 90), FVector(0), FVector(Size3D.Y, Size3D.Z, 0));
138 Объявляет — FDynamicMeshUVEditor UVEditor(&EditMesh, UVOverlay);
139 Объявляет — const FFrame3d ProjectionFrame(PlaneTransform);
140 Объявляет — const FVector Scale = PlaneTransform.GetScale3D();
141 Объявляет — const FVector2d Dimensions(Scale.X, Scale.Y);
142 Объявляет — FUVEditResult Result;
143 Вызывает UVEditor.SetTriangleUVsFromPlanarProjection(InsetOp.AllModifiedTriangles, [](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions, &Result)
147 Если (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(GetModifiedActor()))
149   Если (UAvaShapeDynamicMeshBase* ShapeGenerator = ShapeActor->GetDynamicMesh())
151     Объявляет — FAvaShapeMaterialUVParameters& UVParams = *ShapeGenerator->GetInUseMaterialUVParams(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY);
152     Вызывает UE::AvaShapes::TransformMeshUVs(EditMesh, Result.NewUVElements, UVParams, FVector2D(Size3D.Y,Size3D.Z), FVector2D(0.5, 0.5), 0.f)
```

<a id="sym-841676"></a>

## UAvaOutlineModifier::Apply::__anon4c001fcc0302::__anon4c001fcc0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 143 · function

```
UAvaOutlineModifier::Apply::__anon4c001fcc0302::__anon4c001fcc0402(const FVector3d& Pos)
```

Лямбда AST · строки 143–145

```
143 Захват лямбды — []
144 Возвращает Pos
```

<a id="sym-841677"></a>

## UAvaOutlineModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 161 · function

```
void UAvaOutlineModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 161–183

```
163 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
165 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
167 Объявляет — static const FName ModeName = GET_MEMBER_NAME_CHECKED(UAvaOutlineModifier, Mode);
168 Объявляет — static const FName DistanceName = GET_MEMBER_NAME_CHECKED(UAvaOutlineModifier, Distance);
169 Объявляет — static const FName RemoveInsideName = GET_MEMBER_NAME_CHECKED(UAvaOutlineModifier, bRemoveInside);
171 Если (MemberName == ModeName)
173   Вызывает OnModeChanged()
175 Иначе
175   Если (MemberName == DistanceName)
177     Вызывает OnDistanceChanged()
179   Иначе
179     Если (MemberName == RemoveInsideName)
181       Вызывает OnRemoveInsideChanged()
```

<a id="sym-841678"></a>

## UAvaOutlineModifier::SetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 186 · function

```
void UAvaOutlineModifier::SetMode(EAvaOutlineMode InMode)
```

AST · строки 186–195

```
188 Если (Mode == InMode)
190   Завершает вызов без значения
193 Записывает в Mode значение InMode
194 Вызывает OnModeChanged()
```

<a id="sym-841679"></a>

## UAvaOutlineModifier::SetDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 197 · function

```
void UAvaOutlineModifier::SetDistance(float InDistance)
```

AST · строки 197–211

```
199 Если (Distance == InDistance)
201   Завершает вызов без значения
204 Если (InDistance < 0)
206   Завершает вызов без значения
209 Записывает в Distance значение InDistance
210 Вызывает OnDistanceChanged()
```

<a id="sym-841680"></a>

## UAvaOutlineModifier::SetRemoveInside

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 213 · function

```
void UAvaOutlineModifier::SetRemoveInside(bool bInRemoveInside)
```

AST · строки 213–222

```
215 Если (bRemoveInside == bInRemoveInside)
217   Завершает вызов без значения
220 Записывает в bRemoveInside значение bInRemoveInside
221 Вызывает OnRemoveInsideChanged()
```

<a id="sym-841681"></a>

## UAvaOutlineModifier::GetMaxInsetDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 224 · function

```
float UAvaOutlineModifier::GetMaxInsetDistance() const
```

AST · строки 224–228

```
226 Объявляет — const FVector Size = GetMeshBounds().GetSize();
227 Возвращает (FMath::Min(Size.Y, Size.Z) / 2) - 0.1f
```

<a id="sym-841682"></a>

## UAvaOutlineModifier::OnModeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 230 · function

```
void UAvaOutlineModifier::OnModeChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает MarkModifierDirty()
```

<a id="sym-841683"></a>

## UAvaOutlineModifier::OnDistanceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 235 · function

```
void UAvaOutlineModifier::OnDistanceChanged()
```

AST · строки 235–242

```
237 Если (Mode == EAvaOutlineMode::Inset && Distance > GetMaxInsetDistance())
239   Записывает в Distance значение GetMaxInsetDistance()
241 Вызывает MarkModifierDirty()
```

<a id="sym-841684"></a>

## UAvaOutlineModifier::OnRemoveInsideChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaOutlineModifier.cpp, строка 244 · function

```
void UAvaOutlineModifier::OnRemoveInsideChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает MarkModifierDirty()
```

<a id="sym-841685"></a>

## UAvaPatternModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 31 · function

```
void UAvaPatternModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 31–41

```
33 Вызывает Super::OnModifierCDOSetup(InMetadata)
35 Вызывает InMetadata.SetName(TEXT("Pattern"))
36 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
37 Ветка препроцессора — #if WITH_EDITOR
38   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Pattern"))
39   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Repeats a geometry multiple times following a specific layout pattern"))
```

<a id="sym-841686"></a>

## UAvaPatternModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 43 · function

```
void UAvaPatternModifier::Apply()
```

AST · строки 43–119

```
45 Если (!ActiveTool)
47   Вызывает Fail(LOCTEXT("InvalidActiveTool", "Active tool is invalid or not set"))
48   Завершает вызов без значения
51 Объявляет — using namespace UE::Geometry;
53 Объявляет — UDynamicMeshComponent* TargetMeshComponent = GetMeshComponent();
55 Если (!IsValid(TargetMeshComponent))
57   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
58   Завершает вызов без значения
62 Записывает в OriginalMeshBounds значение GetMeshBounds()
64 Объявляет — const TArray<FTransform> Transforms = ActiveTool->GetTransformInstances(OriginalMeshBounds);
65 Если (Transforms.IsEmpty())
67   Вызывает Fail(LOCTEXT("InvalidInstanceCount", "Requested instance count is not supported"))
68   Завершает вызов без значения
71 Объявляет — const uint32 TriangleCount = TargetMeshComponent->GetDynamicMesh()->GetTriangleCount() * Transforms.Num();
72 Объявляет — constexpr uint32 MaxTriangleCount = 10000000;
73 Если (TriangleCount > MaxTriangleCount)
75   Вызывает Fail(FText::Format(LOCTEXT("HighInstanceCount", "Requested instance count is too high:\n{0} instances totalling in {1} triangles"), FText::AsNumber(Transforms.Num()), FText::AsNumber(TriangleCount)))
76   Завершает вызов без значения
79 Вызывает TargetMeshComponent->GetDynamicMesh()->EditMesh([this, &Transforms](FDynamicMesh3& AppendToMesh) { // copy original mesh once into tmp mesh FDynamicMesh3 TmpMesh = AppendToMesh; // clear all since we have a copy for (const int32 TId : AppendToMesh.TriangleIndicesItr()) { AppendToMesh.RemoveTriangle(TId); } FMeshIndexMappings TmpMappings; FDynamicMeshEditor Editor(&AppendToMesh); for (const FTransform& TransformInstance : Transforms) { MeshTransforms::ApplyTransform(TmpMesh, TransformInstance, /** ReverseIfNeeded */true); Editor.AppendMesh(&TmpMesh, TmpMappings); TmpMappings.Reset(); MeshTransforms::ApplyTransformInverse(TmpMesh, TransformInstance, /** ReverseIfNeeded */true); } const FVector CenterAxis = ActiveTool->GetCenterAlignmentAxis(); // center this mesh if (!CenterAxis.IsZero()) { const FBox BoundingBox = static_cast<FBox>(AppendToMesh.GetBounds(true)); if (BoundingBox.IsValid) { const FVector BoundingCenter = BoundingBox.GetCenter(); // center only on specified axis const FVector Translate = BoundingCenter * CenterAxis; MeshTransforms::Translate(AppendToMesh, -Translate); } } } , EDynamicMeshChangeType::GeneralEdit , EDynamicMeshAttributeChangeFlags::Unknown)
118 Вызывает Next()
```

<a id="sym-841687"></a>

## UAvaPatternModifier::Apply::__anonef038f8a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 80 · function

```
UAvaPatternModifier::Apply::__anonef038f8a0102(FDynamicMesh3& AppendToMesh)
```

Лямбда AST · строки 80–114

```
79 Захват лямбды — [this, &Transforms]
82 Объявляет — FDynamicMesh3 TmpMesh = AppendToMesh;
85 Перебор — for (const int32 TId : AppendToMesh.TriangleIndicesItr())
87   Вызывает AppendToMesh.RemoveTriangle(TId)
90 Объявляет — FMeshIndexMappings TmpMappings;
91 Объявляет — FDynamicMeshEditor Editor(&AppendToMesh);
92 Перебор — for (const FTransform& TransformInstance : Transforms)
94   Вызывает MeshTransforms::ApplyTransform(TmpMesh, TransformInstance, /** ReverseIfNeeded */true)
95   Вызывает Editor.AppendMesh(&TmpMesh, TmpMappings)
96   Вызывает TmpMappings.Reset()
97   Вызывает MeshTransforms::ApplyTransformInverse(TmpMesh, TransformInstance, /** ReverseIfNeeded */true)
100 Объявляет — const FVector CenterAxis = ActiveTool->GetCenterAlignmentAxis();
103 Если (!CenterAxis.IsZero())
105   Объявляет — const FBox BoundingBox = static_cast<FBox>(AppendToMesh.GetBounds(true));
106   Если (BoundingBox.IsValid)
108     Объявляет — const FVector BoundingCenter = BoundingBox.GetCenter();
110     Объявляет — const FVector Translate = BoundingCenter * CenterAxis;
111     Вызывает MeshTransforms::Translate(AppendToMesh, -Translate)
```

<a id="sym-841688"></a>

## UAvaPatternModifier::FindOrAddTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 121 · function

```
UAvaPatternModifierTool * UAvaPatternModifier::FindOrAddTool(TSubclassOf<UAvaPatternModifierTool> InToolClass)
```

AST · строки 121–146

```
123 Если (!InToolClass.Get())
125   Возвращает nullptr
128 Если (const TObjectPtr<UAvaPatternModifierTool>* Tool = Tools.FindByPredicate([InToolClass](const TObjectPtr<UAvaPatternModifierTool>& InTool) { return InTool && InTool->GetClass() == InToolClass.Get(); }))
133   Возвращает *Tool
136 Если (const UAvaPatternModifierTool* DefaultObject = InToolClass.GetDefaultObject())
138   Если (UAvaPatternModifierTool* NewTool = NewObject<UAvaPatternModifierTool>(this, InToolClass.Get(), DefaultObject->GetToolName()))
140     Вызывает Tools.Add(NewTool)
141     Возвращает NewTool
145 Возвращает nullptr
```

<a id="sym-841689"></a>

## UAvaPatternModifier::FindOrAddTool::__anonef038f8a0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 129 · function

```
UAvaPatternModifier::FindOrAddTool::__anonef038f8a0202(const TObjectPtr<UAvaPatternModifierTool>& InTool)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [InToolClass]
130 Возвращает InTool && InTool->GetClass() == InToolClass.Get()
```

<a id="sym-841690"></a>

## UAvaPatternModifier::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 148 · function

```
void UAvaPatternModifier::Serialize(FArchive & InArchive)
```

AST · строки 148–160

```
150 Вызывает InArchive.UsingCustomVersion(FAvaPatternModifierVersion::GUID)
152 Вызывает Super::Serialize(InArchive)
154 Объявляет — const int32 Version = InArchive.CustomVer(FAvaPatternModifierVersion::GUID);
156 Если (Version < FAvaPatternModifierVersion::LatestVersion)
158   Вызывает MigrateVersion(Version)
```

<a id="sym-841691"></a>

## UAvaPatternModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 163 · function

```
void UAvaPatternModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 163–175

```
165 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
167 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
169 Объявляет — static const FName ActiveToolClassName = GET_MEMBER_NAME_CHECKED(UAvaPatternModifier, ActiveToolClass);
171 Если (MemberName.IsEqual(ActiveToolClassName))
173   Вызывает OnActiveToolClassChanged()
```

<a id="sym-841692"></a>

## UAvaPatternModifier::UAvaPatternModifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 178 · function

```
UAvaPatternModifier::UAvaPatternModifier()
```

AST · строки 178–181

```
180 Записывает в ActiveToolClass значение UAvaPatternModifierLineTool::StaticClass()
```

<a id="sym-841693"></a>

## UAvaPatternModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 183 · function

```
void UAvaPatternModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 183–187

```
185 Вызывает Super::OnModifierEnabled(InReason)
186 Вызывает OnActiveToolClassChanged()
```

<a id="sym-841694"></a>

## UAvaPatternModifier::SetActiveToolClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 189 · function

```
void UAvaPatternModifier::SetActiveToolClass(const TSubclassOf<UAvaPatternModifierTool> & InClass)
```

AST · строки 189–198

```
191 Если (!InClass.Get() || ActiveToolClass == InClass)
193   Завершает вызов без значения
196 Записывает в ActiveToolClass значение InClass
197 Вызывает OnActiveToolClassChanged()
```

<a id="sym-841695"></a>

## UAvaPatternModifier::OnActiveToolClassChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 200 · function

```
void UAvaPatternModifier::OnActiveToolClassChanged()
```

AST · строки 200–204

```
202 Записывает в ActiveTool значение FindOrAddTool(ActiveToolClass)
203 Вызывает MarkModifierDirty()
```

<a id="sym-841696"></a>

## UAvaPatternModifier::MigrateVersion

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPatternModifier.cpp, строка 206 · function

```
void UAvaPatternModifier::MigrateVersion(int32 InCurrentVersion)
```

AST с фрагментами · строки 206–300

```
208 Если (InCurrentVersion >= FAvaPatternModifierVersion::LatestVersion)
210   Завершает вызов без значения
213 Если (InCurrentVersion < FAvaPatternModifierVersion::MigrateProperties)
215   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
240   Если (UAvaPatternModifierGridTool* GridTool = FindOrAddTool<UAvaPatternModifierGridTool>())
242     Записывает в GridTool->GridPlane значение GridLayoutOptions.Plane
243     Записывает в GridTool->GridCountX значение GridLayoutOptions.RepeatCount.X
244     Записывает в GridTool->GridCountY значение GridLayoutOptions.RepeatCount.Y
245     Записывает в GridTool->GridSpacingX значение GridLayoutOptions.Spacing.X
246     Записывает в GridTool->GridSpacingY значение GridLayoutOptions.Spacing.Y
247     Записывает в GridTool->bGridAccumulateTransform значение GridLayoutOptions.bAccumulateTransform
248     Записывает в GridTool->GridRotation значение GridLayoutOptions.Rotation
249     Записывает в GridTool->GridScale значение GridLayoutOptions.Scale
251     Если (GridLayoutOptions.bCentered)
253       Записывает в GridTool->GridAlignment значение EAvaPatternModifierGridAlignment::Center
255     Иначе
255       Если (GridLayoutOptions.AxisInverted.bX && GridLayoutOptions.AxisInverted.bY)
257         Записывает в GridTool->GridAlignment значение EAvaPatternModifierGridAlignment::TopRight
259       Иначе
259         Если (GridLayoutOptions.AxisInverted.bX && !GridLayoutOptions.AxisInverted.bY)
261           Записывает в GridTool->GridAlignment значение EAvaPatternModifierGridAlignment::BottomRight
263         Иначе
263           Если (!GridLayoutOptions.AxisInverted.bX && GridLayoutOptions.AxisInverted.bY)
265             Записывает в GridTool->GridAlignment значение EAvaPatternModifierGridAlignment::TopLeft
267           Иначе
267             Если (!GridLayoutOptions.AxisInverted.bX && !GridLayoutOptions.AxisInverted.bY)
269               Записывает в GridTool->GridAlignment значение EAvaPatternModifierGridAlignment::BottomLeft
273   Если (UAvaPatternModifierCircleTool* CircleTool = FindOrAddTool<UAvaPatternModifierCircleTool>())
275     Записывает в CircleTool->CirclePlane значение CircleLayoutOptions.Plane
276     Записывает в CircleTool->CircleRadius значение CircleLayoutOptions.Radius
277     Записывает в CircleTool->CircleStartAngle значение CircleLayoutOptions.StartAngle
278     Записывает в CircleTool->CircleFullAngle значение CircleLayoutOptions.FullAngle
279     Записывает в CircleTool->CircleCount значение CircleLayoutOptions.RepeatCount
280     Записывает в CircleTool->bCircleAccumulateTransform значение CircleLayoutOptions.bAccumulateTransform
281     Записывает в CircleTool->CircleRotation значение CircleLayoutOptions.Rotation
282     Записывает в CircleTool->CircleScale значение CircleLayoutOptions.Scale
285   Если (Layout == EAvaPatternModifierLayout::Line)
287     Записывает в ActiveToolClass значение UAvaPatternModifierLineTool::StaticClass()
289   Иначе
289     Если (Layout == EAvaPatternModifierLayout::Grid)
291       Записывает в ActiveToolClass значение UAvaPatternModifierGridTool::StaticClass()
293     Иначе
293       Если (Layout == EAvaPatternModifierLayout::Circle)
295         Записывает в ActiveToolClass значение UAvaPatternModifierCircleTool::StaticClass()
298   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-841697"></a>

## UAvaPlaneCutModifier::GetPlaneLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 13 · function

```
FVector UAvaPlaneCutModifier::GetPlaneLocation() const
```

AST · строки 13–30

```
15 Объявляет — const AActor* ActorModified = GetModifiedActor();
16 Если (!PreModifierCachedBounds.IsSet() || !ActorModified)
18   Возвращает FVector::ZeroVector
22 Объявляет — const FBox& PreModifierBounds = PreModifierCachedBounds.GetValue();
23 Объявляет — const FVector PreModifierCenter = PreModifierBounds.GetCenter();
24 Объявляет — const FVector PreModifierExtent = PreModifierBounds.GetExtent();
26 Объявляет — const FVector PlaneNormal = PlaneRotation.RotateVector(FVector::ZAxisVector);
27 Объявляет — const FVector PlaneLocation = PreModifierCenter + PlaneNormal * PlaneOrigin;
29 Возвращает ClampVector(PlaneLocation, PreModifierCenter - PreModifierExtent, PreModifierCenter + PreModifierExtent)
```

<a id="sym-841698"></a>

## UAvaPlaneCutModifier::OnPlaneRotationChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 32 · function

```
void UAvaPlaneCutModifier::OnPlaneRotationChanged()
```

AST · строки 32–38

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает UpdatePreviewComponent()
37 Вызывает MarkModifierDirty()
```

<a id="sym-841699"></a>

## UAvaPlaneCutModifier::OnFillHolesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 40 · function

```
void UAvaPlaneCutModifier::OnFillHolesChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает MarkModifierDirty()
```

<a id="sym-841700"></a>

## UAvaPlaneCutModifier::OnInvertCutChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 45 · function

```
void UAvaPlaneCutModifier::OnInvertCutChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает MarkModifierDirty()
```

<a id="sym-841701"></a>

## UAvaPlaneCutModifier::OnPlaneOriginChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 50 · function

```
void UAvaPlaneCutModifier::OnPlaneOriginChanged()
```

AST · строки 50–56

```
52 Ветка препроцессора — #if WITH_EDITOR
53   Вызывает UpdatePreviewComponent()
55 Вызывает MarkModifierDirty()
```

<a id="sym-841702"></a>

## UAvaPlaneCutModifier::OnUsePreviewChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 59 · function

```
void UAvaPlaneCutModifier::OnUsePreviewChanged()
```

AST · строки 59–69

```
61 Если (!PreModifierCachedBounds.IsSet())
63   Вызывает MarkModifierDirty()
65 Иначе
67   Вызывает UpdatePreviewComponent()
```

<a id="sym-841703"></a>

## UAvaPlaneCutModifier::CreatePreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 71 · function

```
void UAvaPlaneCutModifier::CreatePreviewComponent()
```

AST · строки 71–77

```
73 Если (UDynamicMeshComponent* const DynMeshComponent = GetMeshComponent())
75   Вызывает PreviewPlane.Create(DynMeshComponent)
```

<a id="sym-841704"></a>

## UAvaPlaneCutModifier::DestroyPreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 79 · function

```
void UAvaPlaneCutModifier::DestroyPreviewComponent()
```

Передаёт управление PreviewPlane.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает PreviewPlane.Destroy()
```

<a id="sym-841705"></a>

## UAvaPlaneCutModifier::UpdatePreviewComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 84 · function

```
void UAvaPlaneCutModifier::UpdatePreviewComponent()
```

AST · строки 84–112

```
86 Объявляет — const AActor* ActorModified = GetModifiedActor();
87 Если (!PreModifierCachedBounds.IsSet() || !ActorModified)
89   Завершает вызов без значения
92 Объявляет — const FVector PlaneLocation = GetPlaneLocation();
95 Объявляет — const FBox& PreModifierBounds = PreModifierCachedBounds.GetValue();
96 Объявляет — const FVector PlaneMeshSize = ActorModified->GetActorScale3D() * (PreModifierBounds.TransformBy(FTransform(PlaneRotation)).GetSize() / 100.f);
98 Вызывает PreviewPlane.Update(FTransform( PlaneRotation, PlaneLocation + PlaneRotation.RotateVector(FVector::UpVector) * 1, FVector::Max(PlaneMeshSize, FVector(0.1f, 0.1f, 0.1f))) )
104 Если (bUsePreview && IsModifierEnabled())
106   Вызывает PreviewPlane.Show()
108 Иначе
110   Вызывает PreviewPlane.Hide()
```

<a id="sym-841706"></a>

## UAvaPlaneCutModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 114 · function

```
void UAvaPlaneCutModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 114–146

```
116 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
118 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
120 Объявляет — static const FName PlaneCutOriginName = GET_MEMBER_NAME_CHECKED(UAvaPlaneCutModifier, PlaneOrigin);
121 Объявляет — static const FName PlaneRotationName = GET_MEMBER_NAME_CHECKED(UAvaPlaneCutModifier, PlaneRotation);
122 Объявляет — static const FName FillHolesName = GET_MEMBER_NAME_CHECKED(UAvaPlaneCutModifier, bFillHoles);
123 Объявляет — static const FName InvertCutName = GET_MEMBER_NAME_CHECKED(UAvaPlaneCutModifier, bInvertCut);
124 Объявляет — static const FName UsePreviewName = GET_MEMBER_NAME_CHECKED(UAvaPlaneCutModifier, bUsePreview);
126 Если (MemberName == PlaneCutOriginName)
128   Вызывает OnPlaneOriginChanged()
130 Иначе
130   Если (MemberName == PlaneRotationName)
132     Вызывает OnPlaneRotationChanged()
134   Иначе
134     Если (MemberName == FillHolesName)
136       Вызывает OnFillHolesChanged()
138     Иначе
138       Если (MemberName == InvertCutName)
140         Вызывает OnInvertCutChanged()
142       Иначе
142         Если (MemberName == UsePreviewName)
144           Вызывает OnUsePreviewChanged()
```

<a id="sym-841707"></a>

## UAvaPlaneCutModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 149 · function

```
void UAvaPlaneCutModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 149–159

```
151 Вызывает Super::OnModifierCDOSetup(InMetadata)
153 Вызывает InMetadata.SetName(TEXT("PlaneCut"))
154 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
155 Ветка препроцессора — #if WITH_EDITOR
156   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Plane Cut"))
157   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Cuts a shape based on a 2D plane"))
```

<a id="sym-841708"></a>

## UAvaPlaneCutModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 161 · function

```
void UAvaPlaneCutModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 161–168

```
163 Вызывает Super::OnModifierAdded(InReason)
165 Ветка препроцессора — #if WITH_EDITOR
166   Вызывает CreatePreviewComponent()
```

<a id="sym-841709"></a>

## UAvaPlaneCutModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 170 · function

```
void UAvaPlaneCutModifier::Apply()
```

AST · строки 170–209

```
172 Объявляет — UDynamicMeshComponent* const DynMeshComp = GetMeshComponent();
173 Если (!IsValid(DynMeshComp))
175   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
176   Завершает вызов без значения
179 Объявляет — using namespace UE::Geometry;
181 Вызывает DynMeshComp->EditMesh([this](FDynamicMesh3& InEditMesh) { if (InEditMesh.TriangleCount() > 0) { // Weld in order to fill holes properly otherwise can't determine open boundaries properly FMergeCoincidentMeshEdges WeldOp(&InEditMesh); WeldOp.Apply(); } const FVector PlaneLocation = GetPlaneLocation(); const FVector PlaneNormal = PlaneRotation.RotateVector(FVector::ZAxisVector); FMeshPlaneCut Cut(&InEditMesh, PlaneLocation, PlaneNormal * (bInvertCut ? -1 : 1)); const float MaxDim = InEditMesh.GetBounds().MaxDim(); Cut.UVScaleFactor = MaxDim > 0 ? 1.f / MaxDim : 1.f; Cut.Cut(); if (bFillHoles) { Cut.HoleFill(ConstrainedDelaunayTriangulate<double>, true); } })
204 Ветка препроцессора — #if WITH_EDITOR
205   Вызывает UpdatePreviewComponent()
208 Вызывает Next()
```

<a id="sym-841710"></a>

## UAvaPlaneCutModifier::Apply::__anone1a270880102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 182 · function

```
UAvaPlaneCutModifier::Apply::__anone1a270880102(FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 182–202

```
181 Захват лямбды — [this]
183 Если (InEditMesh.TriangleCount() > 0)
186   Объявляет — FMergeCoincidentMeshEdges WeldOp(&InEditMesh);
187   Вызывает WeldOp.Apply()
190 Объявляет — const FVector PlaneLocation = GetPlaneLocation();
191 Объявляет — const FVector PlaneNormal = PlaneRotation.RotateVector(FVector::ZAxisVector);
193 Объявляет — FMeshPlaneCut Cut(&InEditMesh, PlaneLocation, PlaneNormal * (bInvertCut ? -1 : 1));
194 Объявляет — const float MaxDim = InEditMesh.GetBounds().MaxDim();
195 Записывает в Cut.UVScaleFactor значение MaxDim > 0 ? 1.f / MaxDim : 1.f
196 Вызывает Cut.Cut()
198 Если (bFillHoles)
200   Вызывает Cut.HoleFill(ConstrainedDelaunayTriangulate<double>, true)
```

<a id="sym-841711"></a>

## UAvaPlaneCutModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 211 · function

```
void UAvaPlaneCutModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 211–218

```
213 Вызывает Super::OnModifierDisabled(InReason)
215 Ветка препроцессора — #if WITH_EDITOR
216   Вызывает UpdatePreviewComponent()
```

<a id="sym-841712"></a>

## UAvaPlaneCutModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 220 · function

```
void UAvaPlaneCutModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST · строки 220–227

```
222 Вызывает Super::OnModifierRemoved(InReason)
224 Ветка препроцессора — #if WITH_EDITOR
225   Вызывает DestroyPreviewComponent()
```

<a id="sym-841713"></a>

## UAvaPlaneCutModifier::SetPlaneOrigin

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 229 · function

```
void UAvaPlaneCutModifier::SetPlaneOrigin(float InOrigin)
```

AST · строки 229–238

```
231 Если (InOrigin == PlaneOrigin)
233   Завершает вызов без значения
236 Записывает в PlaneOrigin значение InOrigin
237 Вызывает OnPlaneOriginChanged()
```

<a id="sym-841714"></a>

## UAvaPlaneCutModifier::SetPlaneRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 240 · function

```
void UAvaPlaneCutModifier::SetPlaneRotation(const FRotator & InRotation)
```

AST · строки 240–249

```
242 Если (InRotation == PlaneRotation)
244   Завершает вызов без значения
247 Записывает в PlaneRotation значение InRotation
248 Вызывает OnPlaneRotationChanged()
```

<a id="sym-841715"></a>

## UAvaPlaneCutModifier::SetInvertCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 251 · function

```
void UAvaPlaneCutModifier::SetInvertCut(bool bInInvertCut)
```

AST · строки 251–260

```
253 Если (bInInvertCut == bInvertCut)
255   Завершает вызов без значения
258 Записывает в bInvertCut значение bInInvertCut
259 Вызывает OnInvertCutChanged()
```

<a id="sym-841716"></a>

## UAvaPlaneCutModifier::SetFillHoles

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaPlaneCutModifier.cpp, строка 262 · function

```
void UAvaPlaneCutModifier::SetFillHoles(bool bInFillHoles)
```

AST · строки 262–271

```
264 Если (bInFillHoles == bFillHoles)
266   Завершает вызов без значения
269 Записывает в bFillHoles значение bInFillHoles
270 Вызывает OnFillHolesChanged()
```

<a id="sym-841717"></a>

## UAvaSizeToTextureModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 22 · function

```
void UAvaSizeToTextureModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 22–27

```
24 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
26 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-841718"></a>

## UAvaSizeToTextureModifier::SetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 30 · function

```
void UAvaSizeToTextureModifier::SetTexture(UTexture * InTexture)
```

AST · строки 30–39

```
32 Если (InTexture == Texture)
34   Завершает вызов без значения
37 Записывает в Texture значение InTexture
38 Вызывает OnTextureOptionsChanged()
```

<a id="sym-841719"></a>

## UAvaSizeToTextureModifier::SetRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 41 · function

```
void UAvaSizeToTextureModifier::SetRule(EAvaSizeToTextureRule InRule)
```

AST · строки 41–50

```
43 Если (Rule == InRule)
45   Завершает вызов без значения
48 Записывает в Rule значение InRule
49 Вызывает OnTextureOptionsChanged()
```

<a id="sym-841720"></a>

## UAvaSizeToTextureModifier::SetFixedHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 52 · function

```
void UAvaSizeToTextureModifier::SetFixedHeight(float InFixedHeight)
```

AST · строки 52–62

```
54 Записывает в InFixedHeight значение FMath::Max(0, InFixedHeight)
55 Если (FMath::IsNearlyEqual(FixedHeight, InFixedHeight))
57   Завершает вызов без значения
60 Записывает в FixedHeight значение InFixedHeight
61 Вызывает OnTextureOptionsChanged()
```

<a id="sym-841721"></a>

## UAvaSizeToTextureModifier::SetFixedWidth

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 64 · function

```
void UAvaSizeToTextureModifier::SetFixedWidth(float InFixedWidth)
```

AST · строки 64–74

```
66 Записывает в InFixedWidth значение FMath::Max(0, InFixedWidth)
67 Если (FMath::IsNearlyEqual(FixedWidth, InFixedWidth))
69   Завершает вызов без значения
72 Записывает в FixedWidth значение InFixedWidth
73 Вызывает OnTextureOptionsChanged()
```

<a id="sym-841722"></a>

## UAvaSizeToTextureModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 76 · function

```
void UAvaSizeToTextureModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 76–103

```
78 Вызывает Super::OnModifierCDOSetup(InMetadata)
80 Вызывает InMetadata.SetName(TEXT("SizeToTexture"))
81 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
82 Ветка препроцессора — #if WITH_EDITOR
83   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Size To Texture"))
84   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "The modified actor will be resized to match a texture size based on the provided rule"))
87 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { bool bSupported = false; if (InActor) { if (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>()) { DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& InProcessMesh) { // Only flat meshes are supported => no depth => (x == 0) bSupported = InProcessMesh.VertexCount() > 0 && FMath::IsNearlyZero((InProcessMesh.GetBounds(true).Width())); }); } } return bSupported; })
```

<a id="sym-841723"></a>

## UAvaSizeToTextureModifier::OnModifierCDOSetup::__anon60da841b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 88 · function

```
bool UAvaSizeToTextureModifier::OnModifierCDOSetup::__anon60da841b0102(const AActor* InActor)
```

Лямбда AST · строки 88–102

```
87 Захват лямбды — []
89 Объявляет — bool bSupported = false;
90 Если (InActor)
92   Если (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>())
94     Вызывает DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& InProcessMesh) { // Only flat meshes are supported => no depth => (x == 0) bSupported = InProcessMesh.VertexCount() > 0 && FMath::IsNearlyZero((InProcessMesh.GetBounds(true).Width())); })
101 Возвращает bSupported
```

<a id="sym-841724"></a>

## UAvaSizeToTextureModifier::OnModifierCDOSetup::__anon60da841b0102::__anon60da841b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 95 · function

```
UAvaSizeToTextureModifier::OnModifierCDOSetup::__anon60da841b0102::__anon60da841b0202(const FDynamicMesh3& InProcessMesh)
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — [&bSupported]
97 Записывает в bSupported значение InProcessMesh.VertexCount() > 0 && FMath::IsNearlyZero((InProcessMesh.GetBounds(true).Width()))
```

<a id="sym-841725"></a>

## UAvaSizeToTextureModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 105 · function

```
void UAvaSizeToTextureModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 105–110

```
107 Вызывает Super::OnModifierAdded(InReason)
109 Вызывает AddExtension<FActorModifierRenderStateUpdateExtension>(this)
```

<a id="sym-841726"></a>

## UAvaSizeToTextureModifier::OnModifierEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 112 · function

```
void UAvaSizeToTextureModifier::OnModifierEnabled(EActorModifierCoreEnableReason InReason)
```

AST · строки 112–127

```
114 Вызывает Super::OnModifierEnabled(InReason)
116 Если (InReason == EActorModifierCoreEnableReason::User)
118   Если (const AAvaShapeActor* const ShapeActor = Cast<AAvaShapeActor>(GetModifiedActor()))
120     Если (UAvaShape2DDynMeshBase* const Shape2D = Cast<UAvaShape2DDynMeshBase>(ShapeActor->GetDynamicMesh()))
122       Записывает в Shape2DWeak значение Shape2D
123       Записывает в PreModifierShape2DSize значение Shape2D->GetSize2D()
```

<a id="sym-841727"></a>

## UAvaSizeToTextureModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 129 · function

```
void UAvaSizeToTextureModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 129–137

```
131 Вызывает Super::OnModifierDisabled(InReason)
133 Если (UAvaShape2DDynMeshBase* const Shape2D = Shape2DWeak.Get())
135   Вызывает Shape2D->SetSize2D(PreModifierShape2DSize)
```

<a id="sym-841728"></a>

## UAvaSizeToTextureModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 139 · function

```
void UAvaSizeToTextureModifier::Apply()
```

AST · строки 139–265

```
141 Если (!IsValid(Texture))
143   Вызывает Next()
144   Завершает вызов без значения
147 Объявляет — const float Width = Texture->GetSurfaceWidth();
148 Объявляет — const float Height = Texture->GetSurfaceHeight();
150 Если (FMath::IsNearlyZero(Width) || FMath::IsNearlyZero(Height))
152   Вызывает Fail(LOCTEXT("InvalidTextureSize", "Invalid Texture Size"))
153   Завершает вызов без значения
156 Если (Rule == EAvaSizeToTextureRule::FixedHeight && FMath::IsNearlyZero(FixedHeight))
158   Вызывает Fail(LOCTEXT("InvalidFixedHeight", "Invalid Fixed Height"))
159   Завершает вызов без значения
162 Если (Rule == EAvaSizeToTextureRule::FixedWidth && FMath::IsNearlyZero(FixedWidth))
164   Вызывает Fail(LOCTEXT("InvalidFixedWidth", "Invalid Fixed Width"))
165   Завершает вызов без значения
168 Объявляет — UDynamicMeshComponent* const DynMeshComponent = GetMeshComponent();
169 Если (!IsValid(DynMeshComponent))
171   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
172   Завершает вызов без значения
175 Объявляет — FVector2D ShapeSize;
176 Объявляет — FVector2D ShapeScale;
177 Вызывает GetShapeSizeAndScale(ShapeSize, ShapeScale)
179 Если (ShapeSize.IsNearlyZero() || ShapeScale.IsNearlyZero())
181   Вызывает Fail(LOCTEXT("InvalidShapeSizeOrScale", "Invalid Shape Size or Scale"))
182   Завершает вызов без значения
186 Записывает в ShapeSize значение ShapeSize * ShapeScale
188 Объявляет — const float WidthHeightRatio = Width / Height;
189 Объявляет — const float HeightWidthRatio = Height / Width;
192 Объявляет — FVector2D NewSize = FVector2D::ZeroVector;
193 Если (Rule == EAvaSizeToTextureRule::FixedHeight)
195   Если (FMath::IsNearlyEqual(ShapeSize.Y, FixedHeight) && FMath::IsNearlyEqual(ShapeSize.X, FixedHeight * WidthHeightRatio))
197     Вызывает Next()
198     Завершает вызов без значения
201   Записывает в NewSize значение FVector2D(FixedHeight * WidthHeightRatio, FixedHeight)
203 Иначе
203   Если (Rule == EAvaSizeToTextureRule::FixedWidth)
205     Если (FMath::IsNearlyEqual(ShapeSize.X, FixedWidth) && FMath::IsNearlyEqual(ShapeSize.Y, FixedWidth * HeightWidthRatio))
207       Вызывает Next()
208       Завершает вызов без значения
211     Записывает в NewSize значение FVector2D(FixedWidth, FixedWidth * HeightWidthRatio)
213   Иначе
213     Если (Rule == EAvaSizeToTextureRule::AdaptiveWidth)
215       Если (FMath::IsNearlyEqual(ShapeSize.X, ShapeSize.Y * WidthHeightRatio))
217         Вызывает Next()
218         Завершает вызов без значения
221       Записывает в NewSize значение FVector2D(ShapeSize.Y * WidthHeightRatio, ShapeSize.Y)
223     Иначе
223       Если (Rule == EAvaSizeToTextureRule::AdaptiveHeight)
225         Если (FMath::IsNearlyEqual(ShapeSize.Y, ShapeSize.X * HeightWidthRatio))
227           Вызывает Next()
228           Завершает вызов без значения
231         Записывает в NewSize значение FVector2D(ShapeSize.X, ShapeSize.X * HeightWidthRatio)
234 Если (NewSize.IsNearlyZero())
236   Вызывает Fail(LOCTEXT("InvalidNewSize", "Invalid New Size for Shape"))
237   Завершает вызов без значения
240 Записывает в CachedScale значение ShapeScale
241 Записывает в CachedSize значение NewSize
243 Если (UAvaShape2DDynMeshBase* const Shape2D = Shape2DWeak.Get())
245   Объявляет — const FVector2D NewUnscaledShapeSize = CachedSize / ShapeScale;
246   Если (!Shape2D->GetSize2D().Equals(NewUnscaledShapeSize, 0.01))
248     Вызывает Shape2D->SetSize2D(NewUnscaledShapeSize)
251     Вызывает Shape2D->SetMaterialUVParams(UAvaShape2DDynMeshBase::MESH_INDEX_PRIMARY, Shape2D->GetMaterialUVParams(UAvaShape2DDynMeshBase::MESH_INDEX_PRIMARY))
254 Иначе
256   Объявляет — const FVector NewUnscaledShapeSize = FVector(1, CachedSize.X / ShapeSize.X, CachedSize.Y / ShapeSize.Y);
257   Вызывает DynMeshComponent->GetDynamicMesh()->EditMesh([this, &NewUnscaledShapeSize](FDynamicMesh3& InEditMesh) { MeshTransforms::Scale(InEditMesh, NewUnscaledShapeSize, FVector::Zero(), /** ReverseOrientation */true); } , EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
264 Вызывает Next()
```

<a id="sym-841729"></a>

## UAvaSizeToTextureModifier::Apply::__anon60da841b0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 258 · function

```
UAvaSizeToTextureModifier::Apply::__anon60da841b0302(FDynamicMesh3& InEditMesh)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [this, &NewUnscaledShapeSize]
259 Вызывает MeshTransforms::Scale(InEditMesh, NewUnscaledShapeSize, FVector::Zero(), /** ReverseOrientation */true)
```

<a id="sym-841730"></a>

## UAvaSizeToTextureModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 267 · function

```
void UAvaSizeToTextureModifier::OnModifiedActorTransformed()
```

AST · строки 267–272

```
269 Вызывает Super::OnModifiedActorTransformed()
271 Вызывает CheckSizeOrScaleChanged()
```

<a id="sym-841731"></a>

## UAvaSizeToTextureModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 274 · function

```
void UAvaSizeToTextureModifier::SavePreState()
```

AST · строки 274–285

```
276 Если (UAvaShape2DDynMeshBase* const Shape2D = Shape2DWeak.Get())
281 Иначе
283   Вызывает Super::SavePreState()
```

<a id="sym-841732"></a>

## UAvaSizeToTextureModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 287 · function

```
void UAvaSizeToTextureModifier::RestorePreState()
```

AST · строки 287–299

```
289 Если (UAvaShape2DDynMeshBase* const Shape2D = Shape2DWeak.Get())
295 Иначе
297   Вызывает Super::RestorePreState()
```

<a id="sym-841733"></a>

## UAvaSizeToTextureModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 301 · function

```
void UAvaSizeToTextureModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 301–307

```
303 Если (InComponent == GetMeshComponent())
305   Вызывает CheckSizeOrScaleChanged()
```

<a id="sym-841734"></a>

## UAvaSizeToTextureModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 309 · function

```
void UAvaSizeToTextureModifier::OnActorVisibilityChanged(AActor * InActor)
```

AST · строки 309–312

```
310 Пустое тело функции.
```

<a id="sym-841735"></a>

## UAvaSizeToTextureModifier::OnTextureOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 314 · function

```
void UAvaSizeToTextureModifier::OnTextureOptionsChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает MarkModifierDirty()
```

<a id="sym-841736"></a>

## UAvaSizeToTextureModifier::GetShapeSizeAndScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 319 · function

```
void UAvaSizeToTextureModifier::GetShapeSizeAndScale(FVector2D & OutShapeSize,FVector2D & OutShapeScale) const
```

AST · строки 319–334

```
321 Записывает в OutShapeSize значение FVector2D(0, 0)
322 Записывает в OutShapeScale значение FVector2D(0, 0)
324 Если (const UDynamicMeshComponent* const DynMeshComponent = GetMeshComponent())
326   Вызывает DynMeshComponent->ProcessMesh([&OutShapeSize](const FDynamicMesh3& InProcessMesh) { const UE::Geometry::FAxisAlignedBox3d AlignedBox = InProcessMesh.GetBounds(true); OutShapeSize = FVector2D(AlignedBox.Height(), AlignedBox.Depth()); })
332   Записывает в OutShapeScale значение FVector2D(DynMeshComponent->GetComponentScale().Y, DynMeshComponent->GetComponentScale().Z)
```

<a id="sym-841737"></a>

## UAvaSizeToTextureModifier::GetShapeSizeAndScale::__anon60da841b0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 327 · function

```
UAvaSizeToTextureModifier::GetShapeSizeAndScale::__anon60da841b0402(const FDynamicMesh3& InProcessMesh)
```

Лямбда AST · строки 327–330

```
326 Захват лямбды — [&OutShapeSize]
328 Объявляет — const UE::Geometry::FAxisAlignedBox3d AlignedBox = InProcessMesh.GetBounds(true);
329 Записывает в OutShapeSize значение FVector2D(AlignedBox.Height(), AlignedBox.Depth())
```

<a id="sym-841738"></a>

## UAvaSizeToTextureModifier::CheckSizeOrScaleChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSizeToTextureModifier.cpp, строка 336 · function

```
void UAvaSizeToTextureModifier::CheckSizeOrScaleChanged()
```

AST · строки 336–348

```
338 Объявляет — FVector2D ShapeSize;
339 Объявляет — FVector2D ShapeScale;
340 Вызывает GetShapeSizeAndScale(ShapeSize, ShapeScale)
342 Записывает в ShapeSize значение ShapeSize * ShapeScale
344 Если (!CachedSize.Equals(ShapeSize))
346   Вызывает MarkModifierDirty()
```

<a id="sym-841739"></a>

## UAvaSplineSweepModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 31 · function

```
void UAvaSplineSweepModifier::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 31–36

```
33 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
35 Вызывает PropertyChangeDispatcher.OnPropertyChanged(this, InPropertyChangedEvent)
```

<a id="sym-841740"></a>

## UAvaSplineSweepModifier::SetSteps

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 39 · function

```
void UAvaSplineSweepModifier::SetSteps(int32 InSteps)
```

AST · строки 39–49

```
41 Записывает в InSteps значение FMath::Clamp(InSteps, 3, MaxSampleCount)
42 Если (Steps == InSteps)
44   Завершает вызов без значения
47 Записывает в Steps значение InSteps
48 Вызывает OnSplineOptionsChanged()
```

<a id="sym-841741"></a>

## UAvaSplineSweepModifier::SetProgressOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 51 · function

```
void UAvaSplineSweepModifier::SetProgressOffset(float InOffset)
```

AST · строки 51–60

```
53 Если (FMath::IsNearlyEqual(ProgressOffset, InOffset))
55   Завершает вызов без значения
58 Записывает в ProgressOffset значение InOffset
59 Вызывает OnSplineOptionsChanged()
```

<a id="sym-841742"></a>

## UAvaSplineSweepModifier::SetProgressStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 62 · function

```
void UAvaSplineSweepModifier::SetProgressStart(float InStart)
```

AST · строки 62–76

```
64 Если (FMath::IsNearlyEqual(ProgressStart, InStart))
66   Завершает вызов без значения
69 Если (InStart < 0.f || InStart > 1.f)
71   Завершает вызов без значения
74 Записывает в ProgressStart значение InStart
75 Вызывает OnSplineOptionsChanged()
```

<a id="sym-841743"></a>

## UAvaSplineSweepModifier::SetProgressEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 78 · function

```
void UAvaSplineSweepModifier::SetProgressEnd(float InEnd)
```

AST · строки 78–92

```
80 Если (FMath::IsNearlyEqual(ProgressEnd, InEnd))
82   Завершает вызов без значения
85 Если (InEnd < 0.f || InEnd > 1.f)
87   Завершает вызов без значения
90 Записывает в ProgressEnd значение InEnd
91 Вызывает OnSplineOptionsChanged()
```

<a id="sym-841744"></a>

## UAvaSplineSweepModifier::SetScaleStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 94 · function

```
void UAvaSplineSweepModifier::SetScaleStart(float InScaleStart)
```

AST · строки 94–108

```
96 Если (FMath::IsNearlyEqual(ScaleStart, InScaleStart))
98   Завершает вызов без значения
101 Если (InScaleStart < 0.f)
103   Завершает вызов без значения
106 Записывает в ScaleStart значение InScaleStart
107 Вызывает MarkModifierDirty()
```

<a id="sym-841745"></a>

## UAvaSplineSweepModifier::SetScaleEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 110 · function

```
void UAvaSplineSweepModifier::SetScaleEnd(float InScaleEnd)
```

AST · строки 110–124

```
112 Если (FMath::IsNearlyEqual(ScaleEnd, InScaleEnd))
114   Завершает вызов без значения
117 Если (InScaleEnd < 0.f)
119   Завершает вызов без значения
122 Записывает в ScaleEnd значение InScaleEnd
123 Вызывает MarkModifierDirty()
```

<a id="sym-841746"></a>

## UAvaSplineSweepModifier::SetCapped

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 126 · function

```
void UAvaSplineSweepModifier::SetCapped(bool bInCapped)
```

AST · строки 126–135

```
128 Если (bCapped == bInCapped)
130   Завершает вызов без значения
133 Записывает в bCapped значение bInCapped
134 Вызывает MarkModifierDirty()
```

<a id="sym-841747"></a>

## UAvaSplineSweepModifier::SetLooped

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 137 · function

```
void UAvaSplineSweepModifier::SetLooped(bool bInLooped)
```

AST · строки 137–146

```
139 Если (bLooped == bInLooped)
141   Завершает вызов без значения
144 Записывает в bLooped значение bInLooped
145 Вызывает MarkModifierDirty()
```

<a id="sym-841748"></a>

## UAvaSplineSweepModifier::SetSplineActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 148 · function

```
void UAvaSplineSweepModifier::SetSplineActorWeak(TWeakObjectPtr<AActor> InSplineActorWeak)
```

AST · строки 148–157

```
150 Если (SplineActorWeak == InSplineActorWeak)
152   Завершает вызов без значения
155 Записывает в SplineActorWeak значение InSplineActorWeak
156 Вызывает OnSplineActorWeakChanged()
```

<a id="sym-841749"></a>

## UAvaSplineSweepModifier::SetSampleMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 159 · function

```
void UAvaSplineSweepModifier::SetSampleMode(EAvaSplineSweepSampleMode InMode)
```

AST · строки 159–168

```
161 Если (SampleMode == InMode)
163   Завершает вызов без значения
166 Записывает в SampleMode значение InMode
167 Вызывает OnSplineOptionsChanged()
```

<a id="sym-841750"></a>

## UAvaSplineSweepModifier::SetSampleDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 170 · function

```
void UAvaSplineSweepModifier::SetSampleDistance(float InDistance)
```

AST · строки 170–184

```
172 Если (FMath::IsNearlyEqual(SampleDistance, InDistance))
174   Завершает вызов без значения
177 Если (SampleDistance < 1.f)
179   Завершает вызов без значения
182 Записывает в SampleDistance значение InDistance
183 Вызывает OnSplineOptionsChanged()
```

<a id="sym-841751"></a>

## UAvaSplineSweepModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 186 · function

```
void UAvaSplineSweepModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 186–192

```
188 Если (InActor == SplineActorWeak.Get())
190   Вызывает OnSplineOptionsChanged()
```

<a id="sym-841752"></a>

## UAvaSplineSweepModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 194 · function

```
void UAvaSplineSweepModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 194–222

```
196 Вызывает Super::OnModifierCDOSetup(InMetadata)
198 Вызывает InMetadata.SetName(TEXT("SplineSweep"))
199 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
200 Ветка препроцессора — #if WITH_EDITOR
201   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Spline Sweep"))
202   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Samples a spline path and creates a 3D geometry based on a 2D shape slice"))
205 Вызывает InMetadata.SetCompatibilityRule([](const AActor* InActor)->bool { bool bSupported = false; if (InActor) { if (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>()) { DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& InProcessMesh) { bSupported = InProcessMesh.VertexCount() > 0 && FMath::IsNearlyEqual(static_cast<FBox>(InProcessMesh.GetBounds(true)).GetSize().X, 0); }); } } return bSupported; })
```

<a id="sym-841753"></a>

## UAvaSplineSweepModifier::OnModifierCDOSetup::__anone9c9123b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 206 · function

```
bool UAvaSplineSweepModifier::OnModifierCDOSetup::__anone9c9123b0102(const AActor* InActor)
```

Лямбда AST · строки 206–221

```
205 Захват лямбды — []
207 Объявляет — bool bSupported = false;
209 Если (InActor)
211   Если (const UDynamicMeshComponent* DynMeshComponent = InActor->FindComponentByClass<UDynamicMeshComponent>())
213     Вызывает DynMeshComponent->ProcessMesh([&bSupported](const FDynamicMesh3& InProcessMesh) { bSupported = InProcessMesh.VertexCount() > 0 && FMath::IsNearlyEqual(static_cast<FBox>(InProcessMesh.GetBounds(true)).GetSize().X, 0); })
220 Возвращает bSupported
```

<a id="sym-841754"></a>

## UAvaSplineSweepModifier::OnModifierCDOSetup::__anone9c9123b0102::__anone9c9123b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 214 · function

```
UAvaSplineSweepModifier::OnModifierCDOSetup::__anone9c9123b0102::__anone9c9123b0202(const FDynamicMesh3& InProcessMesh)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [&bSupported]
215 Записывает в bSupported значение InProcessMesh.VertexCount() > 0 && FMath::IsNearlyEqual(static_cast<FBox>(InProcessMesh.GetBounds(true)).GetSize().X, 0)
```

<a id="sym-841755"></a>

## UAvaSplineSweepModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 224 · function

```
void UAvaSplineSweepModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 224–229

```
226 Вызывает Super::OnModifierAdded(InReason)
228 Вызывает AddExtension<FActorModifierRenderStateUpdateExtension>(this)
```

<a id="sym-841756"></a>

## UAvaSplineSweepModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 231 · function

```
void UAvaSplineSweepModifier::Apply()
```

AST · строки 231–337

```
233 Объявляет — const AActor* ActorModified = GetModifiedActor();
234 Если (!ActorModified)
236   Завершает вызов без значения
239 Объявляет — const USplineComponent* SplineComponent = SplineComponentWeak.Get();
240 Объявляет — UDynamicMesh* TargetMesh = GetMeshObject();
242 Если (!SplineComponent || !TargetMesh)
244   Вызывает Next()
245   Завершает вызов без значения
248 Объявляет — const bool bInvalidProgress = ProgressStart > ProgressEnd;
249 Объявляет — const bool bOutOfRange = !SplineComponent->IsClosedLoop() && (ProgressStart + ProgressOffset > 1.f || ProgressEnd + ProgressOffset < 0.f);
252 Если (bOutOfRange || bInvalidProgress)
255   Вызывает TargetMesh->EditMesh([](FDynamicMesh3& InMesh) { for (const int32 TId : InMesh.TriangleIndicesItr()) { InMesh.RemoveTriangle(TId); } })
263   Вызывает Next()
264   Завершает вызов без значения
267 Если (Steps != SplineSamples.Num())
269   Вызывает SampleSpline()
273 Если (SplineSamples.Num() < 3)
275   Вызывает Next()
276   Завершает вызов без значения
279 Объявляет — TArray<FVector2D> PolygonVertices;
280 Вызывает TargetMesh->EditMesh([&PolygonVertices](FDynamicMesh3& InMesh) { // Weld edges if (InMesh.TriangleCount() > 0) { UE::Geometry::FMergeCoincidentMeshEdges WeldOp(&InMesh); WeldOp.Apply(); } // Add border vertices for (const int32 VId : InMesh.VertexIndicesItr()) { if (InMesh.IsBoundaryVertex(VId)) { const FVector3d Vertex = InMesh.GetVertex(VId); PolygonVertices.AddUnique(FVector2D(Vertex.Y, Vertex.Z)); } } // Clear mesh for (const int32 TId : InMesh.TriangleIndicesItr()) { InMesh.RemoveTriangle(TId); } })
306 Если (PolygonVertices.Num() < 3)
308   Вызывает Next()
309   Завершает вызов без значения
313 Объявляет — FVector2D Centroid(0, 0);
314 Перебор — for (const FVector2D& Vertex : PolygonVertices)
316   Обновляет Centroid операцией += с Vertex
318 Обновляет Centroid операцией /= с PolygonVertices.Num()
321 Вызывает PolygonVertices.Sort([Centroid](const FVector2D& A, const FVector2D& B) { const FVector2D VectorA = A - Centroid; const FVector2D VectorB = B - Centroid; const float AngleA = FMath::Atan2(VectorA.Y, VectorA.X); const float AngleB = FMath::Atan2(VectorB.Y, VectorB.X); return AngleA < AngleB; })
332 Объявляет — static constexpr FGeometryScriptPrimitiveOptions PrimitiveOptions;
333 Объявляет — const bool bLoopSweep = (SplineComponent->IsClosedLoop() || bLooped) && ProgressStart == 0.f && ProgressEnd == 1.f;
334 Вызывает UGeometryScriptLibrary_MeshPrimitiveFunctions::AppendSweepPolygon(TargetMesh, PrimitiveOptions, FTransform::Identity, PolygonVertices, SplineSamples, bLoopSweep, bCapped, ScaleStart, ScaleEnd)
336 Вызывает Next()
```

<a id="sym-841757"></a>

## UAvaSplineSweepModifier::Apply::__anone9c9123b0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 256 · function

```
UAvaSplineSweepModifier::Apply::__anone9c9123b0302(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 256–261

```
255 Захват лямбды — []
257 Перебор — for (const int32 TId : InMesh.TriangleIndicesItr())
259   Вызывает InMesh.RemoveTriangle(TId)
```

<a id="sym-841758"></a>

## UAvaSplineSweepModifier::Apply::__anone9c9123b0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 281 · function

```
UAvaSplineSweepModifier::Apply::__anone9c9123b0402(FDynamicMesh3& InMesh)
```

Лямбда AST · строки 281–304

```
280 Захват лямбды — [&PolygonVertices]
283 Если (InMesh.TriangleCount() > 0)
285   Объявляет — UE::Geometry::FMergeCoincidentMeshEdges WeldOp(&InMesh);
286   Вызывает WeldOp.Apply()
290 Перебор — for (const int32 VId : InMesh.VertexIndicesItr())
292   Если (InMesh.IsBoundaryVertex(VId))
294     Объявляет — const FVector3d Vertex = InMesh.GetVertex(VId);
295     Вызывает PolygonVertices.AddUnique(FVector2D(Vertex.Y, Vertex.Z))
300 Перебор — for (const int32 TId : InMesh.TriangleIndicesItr())
302   Вызывает InMesh.RemoveTriangle(TId)
```

<a id="sym-841759"></a>

## UAvaSplineSweepModifier::Apply::__anone9c9123b0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 322 · function

```
UAvaSplineSweepModifier::Apply::__anone9c9123b0502(const FVector2D& A, const FVector2D& B)
```

Лямбда AST · строки 322–330

```
321 Захват лямбды — [Centroid]
323 Объявляет — const FVector2D VectorA = A - Centroid;
324 Объявляет — const FVector2D VectorB = B - Centroid;
326 Объявляет — const float AngleA = FMath::Atan2(VectorA.Y, VectorA.X);
327 Объявляет — const float AngleB = FMath::Atan2(VectorB.Y, VectorB.X);
329 Возвращает AngleA < AngleB
```

<a id="sym-841760"></a>

## UAvaSplineSweepModifier::OnModifierOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 339 · function

```
void UAvaSplineSweepModifier::OnModifierOptionsChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает MarkModifierDirty()
```

<a id="sym-841761"></a>

## UAvaSplineSweepModifier::OnSplineActorWeakChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 344 · function

```
void UAvaSplineSweepModifier::OnSplineActorWeakChanged()
```

AST · строки 344–369

```
346 Объявляет — const AActor* SplineActor = SplineActorWeak.Get();
348 Если (!SplineActor)
350   Завершает вызов без значения
353 Объявляет — USplineComponent* SplineComponent = SplineActor->FindComponentByClass<USplineComponent>();
356 Если (!SplineComponent)
358   Вызывает SplineActorWeak.Reset()
362 Если (SplineComponentWeak == SplineComponent)
364   Завершает вызов без значения
367 Записывает в SplineComponentWeak значение SplineComponent
368 Вызывает OnSplineOptionsChanged()
```

<a id="sym-841762"></a>

## UAvaSplineSweepModifier::OnSplineOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 371 · function

```
void UAvaSplineSweepModifier::OnSplineOptionsChanged()
```

AST · строки 371–379

```
373 Если (!SampleSpline())
375   Завершает вызов без значения
378 Вызывает MarkModifierDirty()
```

<a id="sym-841763"></a>

## UAvaSplineSweepModifier::SampleSpline

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSplineSweepModifier.cpp, строка 381 · function

```
bool UAvaSplineSweepModifier::SampleSpline()
```

AST · строки 381–406

```
384 Объявляет — const USplineComponent* SplineComponent = SplineComponentWeak.Get();
386 Если (!SplineComponent)
388   Возвращает false
391 Объявляет — const float SplineLength = SplineComponent->GetSplineLength();
392 Объявляет — const float RangeOffset = ProgressOffset * SplineLength;
393 Объявляет — const int32 SplineSampleCount = SampleMode == EAvaSplineSweepSampleMode::CustomDistance ? SplineLength/SampleDistance * Steps : Steps;
397 Объявляет — TArray<double> SplineFrameTimes;
398 Объявляет — FGeometryScriptSplineSamplingOptions SampleOptions;
399 Записывает в SampleOptions.NumSamples значение FMath::Min(MaxSampleCount, SplineSampleCount)
400 Записывает в SampleOptions.SampleSpacing значение EGeometryScriptSampleSpacing::UniformDistance
401 Записывает в SampleOptions.RangeMethod значение EGeometryScriptEvaluateSplineRange::DistanceRange
402 Записывает в SampleOptions.RangeStart значение RangeOffset + ProgressStart * SplineLength
403 Записывает в SampleOptions.RangeEnd значение RangeOffset + ProgressEnd * SplineLength
405 Возвращает UGeometryScriptLibrary_PolyPathFunctions::SampleSplineToTransforms(SplineComponent, SplineSamples, SplineFrameTimes, SampleOptions, FTransform::Identity, false)
```

<a id="sym-841764"></a>

## UAvaSubdivideModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 14 · function

```
void UAvaSubdivideModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 14–24

```
16 Вызывает Super::OnModifierCDOSetup(InMetadata)
18 Вызывает InMetadata.SetName(TEXT("Subdivide"))
19 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
20 Ветка препроцессора — #if WITH_EDITOR
21   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Subdivide"))
22   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Adds resolution to the geometry shape by dividing faces or edges into smaller units"))
```

<a id="sym-841765"></a>

## UAvaSubdivideModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 26 · function

```
void UAvaSubdivideModifier::Apply()
```

AST · строки 26–109

```
28 Объявляет — UDynamicMeshComponent* const DynMeshComp = GetMeshComponent();
29 Если (!IsValid(DynMeshComp))
31   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
32   Завершает вызов без значения
35 Объявляет — using namespace UE::Geometry;
37 Объявляет — bool bSuccess = true;
39 Выбор ветви — switch (Type)
41   Ветка EAvaSubdivisionType::Selective
43     Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([this, &bSuccess](FDynamicMesh3& EditMesh) { FDynamicMesh3 TessellatedMesh; FSelectiveTessellate SelectiveTessellateOp(&EditMesh, &TessellatedMesh); const FGeometryScriptMeshSelection MeshSelection; TArray<int32> Triangles; MeshSelection.ConvertToMeshIndexArray(EditMesh, Triangles, EGeometryScriptIndexType::Triangle); TUniquePtr<FTessellationPattern> Pattern; if (Triangles.Num() > 0) { Pattern = FSelectiveTessellate::CreateConcentricRingsTessellationPattern(&EditMesh, Cuts, Triangles); } else { Pattern = FSelectiveTessellate::CreateConcentricRingsTessellationPattern(&EditMesh, Cuts); } SelectiveTessellateOp.SetPattern(Pattern.Get()); SelectiveTessellateOp.bUseParallel = true; // enable multithreading bSuccess = SelectiveTessellateOp.Validate() == EOperationValidationResult::Ok && SelectiveTessellateOp.Compute(); if (bSuccess) { EditMesh = MoveTemp(TessellatedMesh); } }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
73     Выходит из ближайшего цикла или switch — break;
75   Ветка EAvaSubdivisionType::Uniform
76     Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([this, &bSuccess](FDynamicMesh3& EditMesh) { FUniformTessellate TessellateOperator(&EditMesh); TessellateOperator.TessellationNum = Cuts; bSuccess = TessellateOperator.Validate() == EOperationValidationResult::Ok && TessellateOperator.Compute(); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка EAvaSubdivisionType::PN
87     Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([this, &bSuccess](FDynamicMesh3& EditMesh) { FPNTriangles PNTessellateOperator(&EditMesh); PNTessellateOperator.TessellationLevel = Cuts; PNTessellateOperator.bRecalculateNormals = bRecomputeNormals; bSuccess = PNTessellateOperator.Validate() == EOperationValidationResult::Ok && PNTessellateOperator.Compute(); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown, false)
96     Выходит из ближайшего цикла или switch — break;
98   Ветка default
98     Операция — ;
101 Если (bSuccess)
103   Вызывает Next()
105 Иначе
107   Вызывает Fail(LOCTEXT("TesselationOperationFail", "Tesselation operation failed"))
```

<a id="sym-841766"></a>

## UAvaSubdivideModifier::Apply::__anon436adc0b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 44 · function

```
UAvaSubdivideModifier::Apply::__anon436adc0b0102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 44–71

```
43 Захват лямбды — [this, &bSuccess]
45 Объявляет — FDynamicMesh3 TessellatedMesh;
46 Объявляет — FSelectiveTessellate SelectiveTessellateOp(&EditMesh, &TessellatedMesh);
47 Объявляет — const FGeometryScriptMeshSelection MeshSelection;
49 Объявляет — TArray<int32> Triangles;
50 Вызывает MeshSelection.ConvertToMeshIndexArray(EditMesh, Triangles, EGeometryScriptIndexType::Triangle)
52 Объявляет — TUniquePtr<FTessellationPattern> Pattern;
53 Если (Triangles.Num() > 0)
55   Записывает в Pattern значение FSelectiveTessellate::CreateConcentricRingsTessellationPattern(&EditMesh, Cuts, Triangles)
57 Иначе
59   Записывает в Pattern значение FSelectiveTessellate::CreateConcentricRingsTessellationPattern(&EditMesh, Cuts)
62 Вызывает SelectiveTessellateOp.SetPattern(Pattern.Get())
63 Записывает в SelectiveTessellateOp.bUseParallel значение true
65 Записывает в bSuccess значение SelectiveTessellateOp.Validate() == EOperationValidationResult::Ok && SelectiveTessellateOp.Compute()
67 Если (bSuccess)
69   Записывает в EditMesh значение MoveTemp(TessellatedMesh)
```

<a id="sym-841767"></a>

## UAvaSubdivideModifier::Apply::__anon436adc0b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 77 · function

```
UAvaSubdivideModifier::Apply::__anon436adc0b0202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [this, &bSuccess]
78 Объявляет — FUniformTessellate TessellateOperator(&EditMesh);
79 Записывает в TessellateOperator.TessellationNum значение Cuts
81 Записывает в bSuccess значение TessellateOperator.Validate() == EOperationValidationResult::Ok && TessellateOperator.Compute()
```

<a id="sym-841768"></a>

## UAvaSubdivideModifier::Apply::__anon436adc0b0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 88 · function

```
UAvaSubdivideModifier::Apply::__anon436adc0b0302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 88–94

```
87 Захват лямбды — [this, &bSuccess]
89 Объявляет — FPNTriangles PNTessellateOperator(&EditMesh);
90 Записывает в PNTessellateOperator.TessellationLevel значение Cuts
91 Записывает в PNTessellateOperator.bRecalculateNormals значение bRecomputeNormals
93 Записывает в bSuccess значение PNTessellateOperator.Validate() == EOperationValidationResult::Ok && PNTessellateOperator.Compute()
```

<a id="sym-841769"></a>

## UAvaSubdivideModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 112 · function

```
void UAvaSubdivideModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 112–135

```
114 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
116 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
117 Объявляет — const bool bAnyPropertyChanged = MemberName.IsNone();
119 Объявляет — static const FName CutsName = GET_MEMBER_NAME_CHECKED(UAvaSubdivideModifier, Cuts);
120 Объявляет — static const FName RecomputeNormalsName = GET_MEMBER_NAME_CHECKED(UAvaSubdivideModifier, bRecomputeNormals);
121 Объявляет — static const FName TypeName = GET_MEMBER_NAME_CHECKED(UAvaSubdivideModifier, Type);
123 Если (bAnyPropertyChanged || MemberName == CutsName)
125   Вызывает SetCuts(Cuts)
128 Если (bAnyPropertyChanged || MemberName == CutsName || MemberName == RecomputeNormalsName || MemberName == TypeName)
133   Вызывает OnOptionsChanged()
```

<a id="sym-841770"></a>

## UAvaSubdivideModifier::SetCuts

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 138 · function

```
void UAvaSubdivideModifier::SetCuts(int32 InCuts)
```

AST · строки 138–148

```
140 Записывает в InCuts значение FMath::Clamp(InCuts, UAvaSubdivideModifier::MinSubdivideCuts, UAvaSubdivideModifier::MaxSubdivideCuts)
141 Если (Cuts == InCuts)
143   Завершает вызов без значения
146 Записывает в Cuts значение InCuts
147 Вызывает OnOptionsChanged()
```

<a id="sym-841771"></a>

## UAvaSubdivideModifier::SetRecomputeNormals

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 150 · function

```
void UAvaSubdivideModifier::SetRecomputeNormals(bool bInRecomputeNormals)
```

AST · строки 150–159

```
152 Если (bRecomputeNormals == bInRecomputeNormals)
154   Завершает вызов без значения
157 Записывает в bRecomputeNormals значение bInRecomputeNormals
158 Вызывает OnOptionsChanged()
```

<a id="sym-841772"></a>

## UAvaSubdivideModifier::SetType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 161 · function

```
void UAvaSubdivideModifier::SetType(EAvaSubdivisionType InType)
```

AST · строки 161–170

```
163 Если (Type == InType)
165   Завершает вызов без значения
168 Записывает в Type значение InType
169 Вызывает OnOptionsChanged()
```

<a id="sym-841773"></a>

## UAvaSubdivideModifier::OnOptionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaSubdivideModifier.cpp, строка 172 · function

```
void UAvaSubdivideModifier::OnOptionsChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает MarkModifierDirty()
```

<a id="sym-841774"></a>

## UAvaTaperModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 14 · function

```
void UAvaTaperModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 14–26

```
16 Вызывает Super::OnModifierCDOSetup(InMetadata)
18 Вызывает InMetadata.SetName(TEXT("Taper"))
19 Вызывает InMetadata.SetCategory(TEXT("Geometry"))
20 Ветка препроцессора — #if WITH_EDITOR
21   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Taper"))
22   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Moves the vertices location of a geometry shape using a curve"))
25 Вызывает InMetadata.AddDependency(TEXT("Subdivide"))
```

<a id="sym-841775"></a>

## UAvaTaperModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 28 · function

```
void UAvaTaperModifier::Apply()
```

AST · строки 28–107

```
30 Объявляет — UDynamicMeshComponent* const DynMeshComp = GetMeshComponent();
31 Если (!IsValid(DynMeshComp))
33   Вызывает Fail(LOCTEXT("InvalidDynamicMeshComponent", "Invalid dynamic mesh component on modified actor"))
34   Завершает вызов без значения
38 Если (Amount <= 0)
40   Вызывает Next()
41   Завершает вызов без значения
44 Объявляет — using namespace UE::Geometry;
46 Объявляет — constexpr float MinDepth = 0.001f;
48 Объявляет — const FBox MeshBounds = GetMeshBounds();
50 Если (MeshBounds.GetSize().X < MinDepth)
53   Вызывает DynMeshComp->EditMesh([MinDepth](FDynamicMesh3& EditMesh) { FOffsetMeshRegion Extruder(&EditMesh); for (int32 Tid : EditMesh.TriangleIndicesItr()) { Extruder.Triangles.Add(Tid); } const FVector ExtrudeDepth = (-FVector::XAxisVector * MinDepth); Extruder.OffsetPositionFunc = [&ExtrudeDepth](const FVector3d& Position, const FVector3d& VertexVector, int VertexID) { return Position + ExtrudeDepth; }; Extruder.bIsPositiveOffset = true; Extruder.UVScaleFactor = 0.01f; Extruder.bOffsetFullComponentsAsSolids = false; Extruder.Apply(); })
76 Вызывает CreateTaperTool()
79 Если (FDynamicMesh3* const SharedMesh = DynMeshComp->GetMesh())
81   Объявляет — FAvaTaperSettings TaperSettings;
82   Записывает в TaperSettings.Amount значение Amount
83   Записывает в TaperSettings.Extent значение GetRequiredExtent()
84   Записывает в TaperSettings.Offset значение GetRequiredOffset()
85   Записывает в TaperSettings.InterpolationType значение InterpolationType
86   Записывает в TaperSettings.ZAxisResolution значение GetSubdividersCuts()
89   Если (TaperTool->Setup(SharedMesh, TaperSettings))
91     Объявляет — TUniquePtr<FDynamicMesh3> TaperedMesh = MakeUnique<FDynamicMesh3>();
94     Объявляет — const bool bTaperSuccess = TaperTool->ApplyTaper(TaperedMesh);
96     Если (bTaperSuccess && TaperedMesh)
98       Вызывает DynMeshComp->GetDynamicMesh()->EditMesh([&TaperedMesh](FDynamicMesh3& EditMesh) { EditMesh = MoveTemp(*TaperedMesh); }, EDynamicMeshChangeType::GeneralEdit, EDynamicMeshAttributeChangeFlags::Unknown)
104     Вызывает Next()
```

<a id="sym-841776"></a>

## UAvaTaperModifier::Apply::__anon4c3cd2080102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 54 · function

```
UAvaTaperModifier::Apply::__anon4c3cd2080102(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 54–72

```
53 Захват лямбды — [MinDepth]
55 Объявляет — FOffsetMeshRegion Extruder(&EditMesh);
56 Перебор — for (int32 Tid : EditMesh.TriangleIndicesItr())
58   Вызывает Extruder.Triangles.Add(Tid)
61 Объявляет — const FVector ExtrudeDepth = (-FVector::XAxisVector * MinDepth);
63 Записывает в Extruder.OffsetPositionFunc значение [&ExtrudeDepth](const FVector3d& Position, const FVector3d& VertexVector, int VertexID) { return Position + ExtrudeDepth; }
68 Записывает в Extruder.bIsPositiveOffset значение true
69 Записывает в Extruder.UVScaleFactor значение 0.01f
70 Записывает в Extruder.bOffsetFullComponentsAsSolids значение false
71 Вызывает Extruder.Apply()
```

<a id="sym-841777"></a>

## UAvaTaperModifier::Apply::__anon4c3cd2080102::__anon4c3cd2080202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 64 · function

```
UAvaTaperModifier::Apply::__anon4c3cd2080102::__anon4c3cd2080202(const FVector3d& Position, const FVector3d& VertexVector, int VertexID)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&ExtrudeDepth]
65 Возвращает Position + ExtrudeDepth
```

<a id="sym-841778"></a>

## UAvaTaperModifier::Apply::__anon4c3cd2080302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 99 · function

```
UAvaTaperModifier::Apply::__anon4c3cd2080302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&TaperedMesh]
100 Записывает в EditMesh значение MoveTemp(*TaperedMesh)
```

<a id="sym-841779"></a>

## UAvaTaperModifier::CreateTaperTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 109 · function

```
void UAvaTaperModifier::CreateTaperTool()
```

AST · строки 109–115

```
111 Если (!TaperTool)
113   Записывает в TaperTool значение NewObject<UAvaTaperTool>(this)
```

<a id="sym-841780"></a>

## UAvaTaperModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 118 · function

```
void UAvaTaperModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 118–142

```
120 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
122 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
124 Объявляет — static const FName AmountName = GET_MEMBER_NAME_CHECKED(UAvaTaperModifier, Amount);
125 Объявляет — static const FName InterpolationTypeName = GET_MEMBER_NAME_CHECKED(UAvaTaperModifier, InterpolationType);
126 Объявляет — static const FName OffsetName = GET_MEMBER_NAME_CHECKED(UAvaTaperModifier, Offset);
127 Объявляет — static const FName ReferenceFrameName = GET_MEMBER_NAME_CHECKED(UAvaTaperModifier, ReferenceFrame);
128 Объявляет — static const FName LowerExtentName = GET_MEMBER_NAME_CHECKED(UAvaTaperModifier, LowerExtent);
129 Объявляет — static const FName UpperExtentName = GET_MEMBER_NAME_CHECKED(UAvaTaperModifier, UpperExtent);
130 Объявляет — static const FName ExtentName = GET_MEMBER_NAME_CHECKED(UAvaTaperModifier, Extent);
132 Если (MemberName == AmountName || MemberName == InterpolationTypeName || MemberName == OffsetName || MemberName == ReferenceFrameName || MemberName == LowerExtentName || MemberName == UpperExtentName || MemberName == ExtentName)
140   Вызывает OnParameterChanged()
```

<a id="sym-841781"></a>

## UAvaTaperModifier::SetAmount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 145 · function

```
void UAvaTaperModifier::SetAmount(float InAmount)
```

AST · строки 145–154

```
147 Если (Amount == InAmount)
149   Завершает вызов без значения
152 Записывает в Amount значение FMath::Clamp(InAmount, 0.0f, 1.0f)
153 Вызывает OnParameterChanged()
```

<a id="sym-841782"></a>

## UAvaTaperModifier::SetUpperExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 156 · function

```
void UAvaTaperModifier::SetUpperExtent(float InUpperExtent)
```

AST · строки 156–165

```
158 Если (UpperExtent == InUpperExtent)
160   Завершает вызов без значения
163 Записывает в UpperExtent значение FMath::Clamp(InUpperExtent, 0.0f, 1.0f)
164 Вызывает OnParameterChanged()
```

<a id="sym-841783"></a>

## UAvaTaperModifier::SetLowerExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 167 · function

```
void UAvaTaperModifier::SetLowerExtent(float InLowerExtent)
```

AST · строки 167–176

```
169 Если (LowerExtent == InLowerExtent)
171   Завершает вызов без значения
174 Записывает в LowerExtent значение FMath::Clamp(InLowerExtent, 0.0f, 1.0f)
175 Вызывает OnParameterChanged()
```

<a id="sym-841784"></a>

## UAvaTaperModifier::SetExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 178 · function

```
void UAvaTaperModifier::SetExtent(EAvaTaperExtent InExtent)
```

AST · строки 178–187

```
180 Если (Extent == InExtent)
182   Завершает вызов без значения
185 Записывает в Extent значение InExtent
186 Вызывает OnParameterChanged()
```

<a id="sym-841785"></a>

## UAvaTaperModifier::SetInterpolationType

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 189 · function

```
void UAvaTaperModifier::SetInterpolationType(EAvaTaperInterpolationType InInterpolationType)
```

AST · строки 189–198

```
191 Если (InterpolationType == InInterpolationType)
193   Завершает вызов без значения
196 Записывает в InterpolationType значение InInterpolationType
197 Вызывает OnParameterChanged()
```

<a id="sym-841786"></a>

## UAvaTaperModifier::SetReferenceFrame

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 200 · function

```
void UAvaTaperModifier::SetReferenceFrame(EAvaTaperReferenceFrame InReferenceFrame)
```

AST · строки 200–209

```
202 Если (ReferenceFrame == InReferenceFrame)
204   Завершает вызов без значения
207 Записывает в ReferenceFrame значение InReferenceFrame
208 Вызывает OnParameterChanged()
```

<a id="sym-841787"></a>

## UAvaTaperModifier::SetResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 211 · function

```
void UAvaTaperModifier::SetResolution(int32 InResolution)
```

AST с фрагментами · строки 211–224

```
213 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Resolution == InResolution)
217 Завершает вызов без значения
220 Записывает в Resolution значение FMath::Clamp(InResolution, UAvaTaperModifier::MinTaperLatticeResolution, UAvaTaperModifier::MaxTaperLatticeResolution)
221 Вызывает OnParameterChanged()
223 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-841788"></a>

## UAvaTaperModifier::SetOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 226 · function

```
void UAvaTaperModifier::SetOffset(FVector2D InOffset)
```

AST · строки 226–235

```
228 Если (InOffset == Offset)
230   Завершает вызов без значения
233 Записывает в Offset значение InOffset
234 Вызывает OnParameterChanged()
```

<a id="sym-841789"></a>

## UAvaTaperModifier::OnParameterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 237 · function

```
void UAvaTaperModifier::OnParameterChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает MarkModifierDirty()
```

<a id="sym-841790"></a>

## UAvaTaperModifier::GetRequiredOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 242 · function

```
FVector2D UAvaTaperModifier::GetRequiredOffset() const
```

AST · строки 242–252

```
244 Если (ReferenceFrame == EAvaTaperReferenceFrame::Custom)
246   Возвращает Offset
248 Иначе
250   Возвращает FVector2D::ZeroVector
```

<a id="sym-841791"></a>

## UAvaTaperModifier::GetRequiredExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 254 · function

```
FVector2D UAvaTaperModifier::GetRequiredExtent() const
```

AST · строки 254–267

```
256 Выбор ветви — switch (Extent)
258   Ветка EAvaTaperExtent::WholeShape
259     Возвращает FVector2D(1.0, 1.0)
261   Ветка EAvaTaperExtent::Custom
262     Возвращает FVector2D(LowerExtent, UpperExtent) / 100.0
264   Ветка default
265     Возвращает FVector2D(1.0, 1.0)
```

<a id="sym-841792"></a>

## UAvaTaperModifier::GetSubdividersCuts

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTaperModifier.cpp, строка 270 · function

```
int32 UAvaTaperModifier::GetSubdividersCuts() const
```

AST · строки 270–292

```
272 Объявляет — int32 TotalSubdivisions = 0;
274 Если (const UActorModifierCoreStack* Stack = GetModifierStack())
276   Объявляет — FActorModifierCoreStackSearchOp SearchOp;
277   Записывает в SearchOp.bSkipStack значение true
278   Записывает в SearchOp.Position значение EActorModifierCoreStackPosition::Before
279   Записывает в SearchOp.PositionContext значение const_cast<UAvaTaperModifier*>(this)
280   Объявляет — const TArray<UActorModifierCoreBase*> Modifiers = Stack->FindModifiers(UAvaSubdivideModifier::StaticClass(), SearchOp);
282   Перебор — for (const UActorModifierCoreBase* const Modifier : Modifiers)
284     Если (const UAvaSubdivideModifier* SubdivideModifier = Cast<UAvaSubdivideModifier>(Modifier))
286       Обновляет TotalSubdivisions операцией += с SubdivideModifier->GetCuts()
291 Возвращает TotalSubdivisions
```

<a id="sym-841793"></a>

## UAvaTranslucentPriorityModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 24 · function

```
void UAvaTranslucentPriorityModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 24–34

```
26 Вызывает Super::OnModifierCDOSetup(InMetadata)
28 Вызывает InMetadata.SetName(TEXT("TranslucentSortPriority"))
29 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
30 Ветка препроцессора — #if WITH_EDITOR
31   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Translucent Sort Priority"))
32   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Set the translucency sort priority of a primitive component based on different modes"))
```

<a id="sym-841794"></a>

## UAvaTranslucentPriorityModifier::OnModifierAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 36 · function

```
void UAvaTranslucentPriorityModifier::OnModifierAdded(EActorModifierCoreEnableReason InReason)
```

AST · строки 36–52

```
38 Вызывает Super::OnModifierAdded(InReason)
40 Если (InReason == EActorModifierCoreEnableReason::User)
42   Записывает в CameraActorWeak значение GetDefaultCameraActor()
43   Записывает в Mode значение EAvaTranslucentPriorityModifierMode::AutoOutlinerTreeInverted
46 Если (UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(true))
48   Записывает в SortPriorityOffset значение SharedObject->GetSortPriorityOffset()
49   Записывает в SortPriorityStep значение SharedObject->GetSortPriorityStep()
50   Вызывает SharedObject->OnLevelGlobalsChangedDelegate.AddUObject(this, &UAvaTranslucentPriorityModifier::OnGlobalSortPriorityOffsetChanged)
```

<a id="sym-841795"></a>

## UAvaTranslucentPriorityModifier::OnModifierRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 54 · function

```
void UAvaTranslucentPriorityModifier::OnModifierRemoved(EActorModifierCoreDisableReason InReason)
```

AST · строки 54–62

```
56 Вызывает Super::OnModifierRemoved(InReason)
58 Если (UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(false))
60   Вызывает SharedObject->OnLevelGlobalsChangedDelegate.RemoveAll(this)
```

<a id="sym-841796"></a>

## UAvaTranslucentPriorityModifier::SavePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 64 · function

```
void UAvaTranslucentPriorityModifier::SavePreState()
```

AST · строки 64–107

```
66 Вызывает Super::SavePreState()
68 Объявляет — constexpr bool bCreate = true;
69 Если (UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(bCreate))
71   Объявляет — AActor* ActorModified = GetModifiedActor();
73   Вызывает ChildrenActorsWeak.Reset()
74   Вызывает PrimitiveComponentsWeak.Reset()
75   Вызывает ForEachComponent<UPrimitiveComponent>([this, &SharedObject, &ActorModified](UPrimitiveComponent* InComponent)->bool { // Component is already linked to a modifier if (const UAvaTranslucentPriorityModifier* ModifierContext = SharedObject->FindModifierContext(InComponent)) { const AActor* ModifierActor = ModifierContext->GetModifiedActor(); // Skip if a translucent priority modifier is attached on the component owner since it has priority over us // or if the modifier handles children and is attached to the current owning actor if (ModifierContext != this && (ModifierActor == InComponent->GetOwner() || (ModifierContext->bIncludeChildren && ModifierActor->IsAttachedTo(ActorModified)))) { return true; } } PrimitiveComponentsWeak.Add(InComponent); ChildrenActorsWeak.Add(InComponent->GetOwner()); return true; } , EActorModifierCoreComponentType::All , bIncludeChildren ? EActorModifierCoreLookup::SelfAndAllChildren : EActorModifierCoreLookup::Self)
100   Вызывает SharedObject->SetComponentsState(this, PrimitiveComponentsWeak)
103 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
105   Вызывает TransformExtension->TrackActors(ChildrenActorsWeak, true)
```

<a id="sym-841797"></a>

## UAvaTranslucentPriorityModifier::SavePreState::__anon79bec5810102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 76 · function

```
bool UAvaTranslucentPriorityModifier::SavePreState::__anon79bec5810102(UPrimitiveComponent* InComponent)
```

Лямбда AST · строки 76–96

```
75 Захват лямбды — [this, &SharedObject, &ActorModified]
78 Если (const UAvaTranslucentPriorityModifier* ModifierContext = SharedObject->FindModifierContext(InComponent))
80   Объявляет — const AActor* ModifierActor = ModifierContext->GetModifiedActor();
84   Если (ModifierContext != this && (ModifierActor == InComponent->GetOwner() || (ModifierContext->bIncludeChildren && ModifierActor->IsAttachedTo(ActorModified))))
88     Возвращает true
92 Вызывает PrimitiveComponentsWeak.Add(InComponent)
93 Вызывает ChildrenActorsWeak.Add(InComponent->GetOwner())
95 Возвращает true
```

<a id="sym-841798"></a>

## UAvaTranslucentPriorityModifier::RestorePreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 109 · function

```
void UAvaTranslucentPriorityModifier::RestorePreState()
```

AST · строки 109–122

```
111 Вызывает Super::RestorePreState()
113 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
115   Вызывает TransformExtension->UntrackActors(ChildrenActorsWeak)
118 Если (UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(false))
120   Вызывает SharedObject->RestoreComponentsState(this, PrimitiveComponentsWeak, false)
```

<a id="sym-841799"></a>

## UAvaTranslucentPriorityModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 124 · function

```
void UAvaTranslucentPriorityModifier::Apply()
```

AST · строки 124–223

```
126 Объявляет — const URendererSettings* RendererSettings = GetDefault<URendererSettings>();
128 Если (RendererSettings && RendererSettings->bOrderedIndependentTransparencyEnable)
130   Вызывает Fail(LOCTEXT("InvalidRendererSettingsOIT", "Incompatible with ordered independent transparency project setting"))
131   Завершает вызов без значения
134 Объявляет — const UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(false);
136 Если (!SharedObject)
138   Вызывает Fail(LOCTEXT("InvalidModifierSharedObject", "The modifier shared object is invalid"))
139   Завершает вызов без значения
143 Если (CachedSortedComponentStates.IsEmpty())
145   Записывает в CachedSortedComponentStates значение SharedObject->GetSortedComponentStates(this)
149 Объявляет — const int32 GlobalOffset = SharedObject->GetSortPriorityOffset();
150 Объявляет — const int32 GlobalStep = SharedObject->GetSortPriorityStep();
152 Вызывает LastSortPriorities.Empty(CachedSortedComponentStates.Num())
154 Если (Mode == EAvaTranslucentPriorityModifierMode::Manual)
156   Объявляет — int32 TranslucentSortPriority = GlobalOffset + SortPriority;
159   Перебор — for (const FAvaTranslucentPriorityModifierComponentState& SortedComponentState : CachedSortedComponentStates)
161     Если (SortedComponentState.Modifier == this)
163       Если (UPrimitiveComponent* const Component = SortedComponentState.PrimitiveComponent)
165         Вызывает LastSortPriorities.Add(Component, TranslucentSortPriority)
167         Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::TranslucencyPriority);
168         Вызывает Component->SetTranslucentSortPriority(TranslucentSortPriority)
170         Обновляет TranslucentSortPriority операцией += с GlobalStep
175 Иначе
177   Объявляет — int32 TranslucentSortPriority = GlobalOffset;
180   Объявляет — AActor* PreviousComponentOwner = nullptr;
181   Перебор — for (const FAvaTranslucentPriorityModifierComponentState& SortedComponentState : CachedSortedComponentStates)
183     Объявляет — UPrimitiveComponent* const Component = SortedComponentState.PrimitiveComponent;
184     Если (!Component || !Component->GetOwner() || !SortedComponentState.Modifier)
186       Переходит к следующей итерации — continue;
189     Объявляет — const bool bHasIteratedOnce = PreviousComponentOwner != nullptr;
190     Объявляет — const bool bShouldIncreaseStep = Mode == EAvaTranslucentPriorityModifierMode::AutoCameraDistance || PreviousComponentOwner != Component->GetOwner();
192     Если (bHasIteratedOnce && bShouldIncreaseStep)
194       Обновляет TranslucentSortPriority операцией += с GlobalStep
197     Записывает в PreviousComponentOwner значение Component->GetOwner()
200     Если (SortedComponentState.Modifier == this)
202       Вызывает LastSortPriorities.Add(Component, TranslucentSortPriority)
204       Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::TranslucencyPriority);
205       Вызывает Component->SetTranslucentSortPriority(TranslucentSortPriority)
208     Иначе
208       Если (Component->TranslucencySortPriority != TranslucentSortPriority)
211         Если (SortedComponentState.Modifier->CachedSortedComponentStates.IsEmpty())
213           Записывает в SortedComponentState.Modifier->CachedSortedComponentStates значение CachedSortedComponentStates
215         Вызывает SortedComponentState.Modifier->MarkModifierDirty()
220 Вызывает CachedSortedComponentStates.Empty()
222 Вызывает Next()
```

<a id="sym-841800"></a>

## UAvaTranslucentPriorityModifier::OnModifierDisabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 225 · function

```
void UAvaTranslucentPriorityModifier::OnModifierDisabled(EActorModifierCoreDisableReason InReason)
```

AST · строки 225–238

```
227 Вызывает Super::OnModifierDisabled(InReason)
229 Если (UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(false))
231   Вызывает SharedObject->RestoreComponentsState(this, true)
234 Если (FActorModifierTransformUpdateExtension* TransformExtension = GetExtension<FActorModifierTransformUpdateExtension>())
236   Вызывает TransformExtension->UntrackActors(ChildrenActorsWeak)
```

<a id="sym-841801"></a>

## UAvaTranslucentPriorityModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 240 · function

```
void UAvaTranslucentPriorityModifier::OnModifiedActorTransformed()
```

AST · строки 240–246

```
242 Если (Mode == EAvaTranslucentPriorityModifierMode::AutoCameraDistance)
244   Вызывает MarkModifierDirty()
```

<a id="sym-841802"></a>

## UAvaTranslucentPriorityModifier::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 248 · function

```
void UAvaTranslucentPriorityModifier::PostLoad()
```

AST · строки 248–269

```
250 Вызывает Super::PostLoad()
253 Если (!PreviousSortPriorities.IsEmpty())
255   Если (UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(true))
257     Перебор — for (const TPair<TWeakObjectPtr<UPrimitiveComponent>, int32>& PreviousSortPriority : PreviousSortPriorities)
259       Если (UPrimitiveComponent* PrimitiveComponent = PreviousSortPriority.Key.Get())
261         Записывает в PrimitiveComponent->TranslucencySortPriority значение PreviousSortPriority.Value
262         Вызывает SharedObject->SaveComponentState(this, PrimitiveComponent, true)
266     Вызывает PreviousSortPriorities.Empty()
```

<a id="sym-841803"></a>

## UAvaTranslucentPriorityModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 272 · function

```
void UAvaTranslucentPriorityModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 272–299

```
274 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
276 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
278 Если (MemberName == GET_MEMBER_NAME_CHECKED(UAvaTranslucentPriorityModifier, Mode))
280   Вызывает OnModeChanged()
282 Иначе
282   Если (MemberName == GET_MEMBER_NAME_CHECKED(UAvaTranslucentPriorityModifier, CameraActorWeak))
284     Вызывает OnCameraActorChanged()
286   Иначе
286     Если (MemberName == GET_MEMBER_NAME_CHECKED(UAvaTranslucentPriorityModifier, SortPriority))
288       Вызывает OnSortPriorityChanged()
290     Иначе
290       Если (MemberName == GET_MEMBER_NAME_CHECKED(UAvaTranslucentPriorityModifier, SortPriorityOffset) || MemberName == GET_MEMBER_NAME_CHECKED(UAvaTranslucentPriorityModifier, SortPriorityStep))
293         Вызывает OnSortPriorityLevelGlobalsChanged()
295       Иначе
295         Если (MemberName == GET_MEMBER_NAME_CHECKED(UAvaTranslucentPriorityModifier, bIncludeChildren))
297           Вызывает OnIncludeChildrenChanged()
```

<a id="sym-841804"></a>

## UAvaTranslucentPriorityModifier::SetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 302 · function

```
void UAvaTranslucentPriorityModifier::SetMode(EAvaTranslucentPriorityModifierMode InMode)
```

AST · строки 302–311

```
304 Если (Mode == InMode)
306   Завершает вызов без значения
309 Записывает в Mode значение InMode
310 Вызывает OnModeChanged()
```

<a id="sym-841805"></a>

## UAvaTranslucentPriorityModifier::SetCameraActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 313 · function

```
void UAvaTranslucentPriorityModifier::SetCameraActor(ACameraActor * InCameraActor)
```

Передаёт управление SetCameraActorWeak с аргументами InCameraActor. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает SetCameraActorWeak(InCameraActor)
```

<a id="sym-841806"></a>

## UAvaTranslucentPriorityModifier::SetCameraActorWeak

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 318 · function

```
void UAvaTranslucentPriorityModifier::SetCameraActorWeak(const TWeakObjectPtr<ACameraActor> & InCameraActor)
```

AST · строки 318–332

```
320 Если (CameraActorWeak == InCameraActor)
322   Завершает вызов без значения
325 Если (Mode != EAvaTranslucentPriorityModifierMode::AutoCameraDistance)
327   Завершает вызов без значения
330 Записывает в CameraActorWeak значение InCameraActor
331 Вызывает OnCameraActorChanged()
```

<a id="sym-841807"></a>

## UAvaTranslucentPriorityModifier::SetSortPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 334 · function

```
void UAvaTranslucentPriorityModifier::SetSortPriority(int32 InSortPriority)
```

AST · строки 334–348

```
336 Если (SortPriority == InSortPriority)
338   Завершает вызов без значения
341 Если (Mode != EAvaTranslucentPriorityModifierMode::Manual)
343   Завершает вызов без значения
346 Записывает в SortPriority значение InSortPriority
347 Вызывает OnSortPriorityChanged()
```

<a id="sym-841808"></a>

## UAvaTranslucentPriorityModifier::SetSortPriorityOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 350 · function

```
void UAvaTranslucentPriorityModifier::SetSortPriorityOffset(int32 InOffset)
```

AST · строки 350–359

```
352 Если (SortPriorityOffset == InOffset)
354   Завершает вызов без значения
357 Записывает в SortPriorityOffset значение InOffset
358 Вызывает OnSortPriorityLevelGlobalsChanged()
```

<a id="sym-841809"></a>

## UAvaTranslucentPriorityModifier::SetSortPriorityStep

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 361 · function

```
void UAvaTranslucentPriorityModifier::SetSortPriorityStep(int32 InStep)
```

AST · строки 361–370

```
363 Если (SortPriorityStep == InStep)
365   Завершает вызов без значения
368 Записывает в SortPriorityStep значение InStep
369 Вызывает OnSortPriorityLevelGlobalsChanged()
```

<a id="sym-841810"></a>

## UAvaTranslucentPriorityModifier::SetIncludeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 372 · function

```
void UAvaTranslucentPriorityModifier::SetIncludeChildren(bool bInIncludeChildren)
```

AST · строки 372–381

```
374 Если (bIncludeChildren == bInIncludeChildren)
376   Завершает вызов без значения
379 Записывает в bIncludeChildren значение bInIncludeChildren
380 Вызывает OnIncludeChildrenChanged()
```

<a id="sym-841811"></a>

## UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 383 · function

```
void UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorChildrenChanged(int32 InIdx,const TSet<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TSet<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 383–391

```
387 Если (bIncludeChildren)
389   Вызывает MarkModifierDirty()
```

<a id="sym-841812"></a>

## UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorDirectChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 393 · function

```
void UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorDirectChildrenChanged(int32 InIdx,const TArray<TWeakObjectPtr<AActor>> & InPreviousChildrenActors,const TArray<TWeakObjectPtr<AActor>> & InNewChildrenActors)
```

AST · строки 393–398

```
396 Пустое тело функции.
```

<a id="sym-841813"></a>

## UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorRearranged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 400 · function

```
void UAvaTranslucentPriorityModifier::OnSceneTreeTrackedActorRearranged(int32 InIdx,AActor * InRearrangedActor)
```

AST · строки 400–408

```
402 Вызывает Super::OnSceneTreeTrackedActorRearranged(InIdx, InRearrangedActor)
404 Если (Mode == EAvaTranslucentPriorityModifierMode::AutoOutlinerTree || Mode == EAvaTranslucentPriorityModifierMode::AutoOutlinerTreeInverted)
406   Вызывает MarkModifierDirty()
```

<a id="sym-841814"></a>

## UAvaTranslucentPriorityModifier::GetRenderStateDirtyEventTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 410 · function

```
UE::ActorModifierCore::ERenderStateDirtyReason UAvaTranslucentPriorityModifier::GetRenderStateDirtyEventTypes() const
```

AST · строки 410–414

```
412 Возвращает UE::ActorModifierCore::ERenderStateDirtyReason::TranslucencyPriority | UE::ActorModifierCore::ERenderStateDirtyReason::SceneTree
```

<a id="sym-841815"></a>

## UAvaTranslucentPriorityModifier::OnRenderStateUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 416 · function

```
void UAvaTranslucentPriorityModifier::OnRenderStateUpdated(AActor * InActor,UActorComponent * InComponent)
```

AST · строки 416–466

```
418 Вызывает Super::OnRenderStateUpdated(InActor, InComponent)
420 Объявляет — const AActor* const ActorModified = GetModifiedActor();
421 Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InComponent);
423 Если (!IsValid(ActorModified) || !IsValid(InActor) || !IsValid(PrimitiveComponent))
427   Завершает вызов без значения
430 Если (!bIncludeChildren && InActor != ActorModified)
432   Завершает вызов без значения
435 Если (bIncludeChildren && InActor != ActorModified && !InActor->IsAttachedTo(ActorModified))
437   Завершает вызов без значения
440 Если (bIncludeChildren && !ChildrenActorsWeak.Contains(InActor))
442   Объявляет — const UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(false);
443   Если (!SharedObject)
445     Завершает вызов без значения
449   Объявляет — const UAvaTranslucentPriorityModifier* OtherModifier = SharedObject->FindModifierContext(PrimitiveComponent);
450   Если (OtherModifier && OtherModifier != this)
452     Завершает вызов без значения
457 Если (const int32* LastSortPriority = LastSortPriorities.Find(PrimitiveComponent))
459   Если (PrimitiveComponent->TranslucencySortPriority == *LastSortPriority)
461     Завершает вызов без значения
465 Вызывает MarkModifierDirty()
```

<a id="sym-841816"></a>

## UAvaTranslucentPriorityModifier::OnTransformUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 468 · function

```
void UAvaTranslucentPriorityModifier::OnTransformUpdated(AActor * InActor,bool bInParentMoved)
```

AST · строки 468–484

```
470 Вызывает Super::OnTransformUpdated(InActor, bInParentMoved)
472 Объявляет — const AActor* const ActorModified = GetModifiedActor();
475 Если (!IsValid(ActorModified) || Mode != EAvaTranslucentPriorityModifierMode::AutoCameraDistance || (!bIncludeChildren && InActor != ActorModified) || (bIncludeChildren && !ChildrenActorsWeak.Contains(InActor)))
480   Завершает вызов без значения
483 Вызывает MarkModifierDirty()
```

<a id="sym-841817"></a>

## UAvaTranslucentPriorityModifier::OnModeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 486 · function

```
void UAvaTranslucentPriorityModifier::OnModeChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает MarkModifierDirty()
```

<a id="sym-841818"></a>

## UAvaTranslucentPriorityModifier::OnCameraActorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 491 · function

```
void UAvaTranslucentPriorityModifier::OnCameraActorChanged()
```

AST · строки 491–497

```
493 Если (Mode == EAvaTranslucentPriorityModifierMode::AutoCameraDistance)
495   Вызывает MarkModifierDirty()
```

<a id="sym-841819"></a>

## UAvaTranslucentPriorityModifier::OnSortPriorityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 499 · function

```
void UAvaTranslucentPriorityModifier::OnSortPriorityChanged()
```

AST · строки 499–505

```
501 Если (Mode == EAvaTranslucentPriorityModifierMode::Manual)
503   Вызывает MarkModifierDirty()
```

<a id="sym-841820"></a>

## UAvaTranslucentPriorityModifier::OnSortPriorityLevelGlobalsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 507 · function

```
void UAvaTranslucentPriorityModifier::OnSortPriorityLevelGlobalsChanged() const
```

AST · строки 507–514

```
509 Если (UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(false))
511   Вызывает SharedObject->SetSortPriorityOffset(SortPriorityOffset)
512   Вызывает SharedObject->SetSortPriorityStep(SortPriorityStep)
```

<a id="sym-841821"></a>

## UAvaTranslucentPriorityModifier::OnGlobalSortPriorityOffsetChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 516 · function

```
void UAvaTranslucentPriorityModifier::OnGlobalSortPriorityOffsetChanged()
```

AST · строки 516–524

```
518 Если (const UAvaTranslucentPriorityModifierShared* SharedObject = GetShared<UAvaTranslucentPriorityModifierShared>(false))
520   Записывает в SortPriorityOffset значение SharedObject->GetSortPriorityOffset()
521   Записывает в SortPriorityStep значение SharedObject->GetSortPriorityStep()
522   Вызывает MarkModifierDirty()
```

<a id="sym-841822"></a>

## UAvaTranslucentPriorityModifier::OnIncludeChildrenChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 526 · function

```
void UAvaTranslucentPriorityModifier::OnIncludeChildrenChanged()
```

Передаёт управление MarkModifierDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает MarkModifierDirty()
```

<a id="sym-841823"></a>

## UAvaTranslucentPriorityModifier::GetDefaultCameraActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaTranslucentPriorityModifier.cpp, строка 531 · function

```
ACameraActor * UAvaTranslucentPriorityModifier::GetDefaultCameraActor() const
```

AST · строки 531–550

```
533 Объявляет — const AActor* const ActorModified = GetModifiedActor();
534 Объявляет — const UWorld* const World = IsValid(ActorModified) ? ActorModified->GetWorld() : nullptr;
536 Если (IsValid(World))
538   Перебор — for (ACameraActor* const WorldCameraActor : TActorRange<ACameraActor>(World))
540     Если (!IsValid(WorldCameraActor))
542       Переходит к следующей итерации — continue;
545     Возвращает WorldCameraActor
549 Возвращает nullptr
```

<a id="sym-841824"></a>

## UAvaVisibilityModifier::Apply

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 12 · function

```
void UAvaVisibilityModifier::Apply()
```

AST · строки 12–136

```
14 Объявляет — const FActorModifierSceneTreeUpdateExtension* SceneExtension = GetExtension<FActorModifierSceneTreeUpdateExtension>();
15 Если (!SceneExtension)
17   Вызывает Fail(LOCTEXT("InvalidSceneExtension", "Scene extension could not be found"))
18   Завершает вызов без значения
21 Объявляет — constexpr bool bCreate = true;
22 Объявляет — UActorModifierVisibilityShared* VisibilityShared = GetShared<UActorModifierVisibilityShared>(bCreate);
23 Если (!VisibilityShared)
25   Вызывает Fail(LOCTEXT("InvalidSharedObject", "Invalid modifier shared object retrieved"))
26   Завершает вызов без значения
29 Объявляет — AActor* const ModifyActor = GetModifiedActor();
30 Объявляет — const TArray<TWeakObjectPtr<AActor>> AttachedActors = SceneExtension->GetDirectChildrenActor(ModifyActor);
32 Ветка препроцессора — #if WITH_EDITOR
33   Объявляет — const bool bHiddenInEditor = ModifyActor->IsTemporarilyHiddenInEditor(/** IncludeParent */false);
34   Ветка препроцессора — #else
35     Объявляет — const bool bHiddenInEditor = false;
39 Объявляет — bool bIsNestedVisibilityModifier = false;
40 Объявляет — const TArray<UAvaVisibilityModifier*> VisibilityModifiers = GetModifiersAbove(ModifyActor);
41 Если (!VisibilityModifiers.IsEmpty())
44   Перебор — for (const UAvaVisibilityModifier* VisibilityModifier : VisibilityModifiers)
46     Если (VisibilityModifier && VisibilityModifier->IsChildActorHidden(ModifyActor))
48       Записывает в bIsNestedVisibilityModifier значение true
49       Выходит из ближайшего цикла или switch — break;
54 Иначе
54   Если (bSkipWhenHidden && (ModifyActor->IsHidden() || bHiddenInEditor))
56     Вызывает Next()
57     Завершает вызов без значения
60 Объявляет — TSet<TWeakObjectPtr<AActor>> NewChildrenActorsWeak;
61 Цикл — for (int32 ChildIndex = 0; ChildIndex < AttachedActors.Num(); ++ChildIndex)
63   Объявляет — AActor* AttachedActor = AttachedActors[ChildIndex].Get();
65   Если (!AttachedActor)
67     Переходит к следующей итерации — continue;
71   Если (AttachedActor->GetAttachParentActor() != ModifyActor)
73     Переходит к следующей итерации — continue;
76   Объявляет — bool bHideActor = false;
78   Если (!bTreatAsRange)
80     Записывает в bHideActor значение ChildIndex == Index
82   Иначе
84     Записывает в bHideActor значение ChildIndex <= Index
87   Записывает в bHideActor значение bInvertVisibility ? bHideActor : !bHideActor
88   Вызывает DirectChildrenActorsWeak.Add(AttachedActor, bHideActor)
90   Объявляет — TArray<AActor*> AttachedChildActors {AttachedActor};
91   Вызывает AttachedActor->GetAttachedActors(AttachedChildActors, false, true)
92   Перебор — for (AActor* AttachedChildActor : AttachedChildActors)
95     Если (!bHideActor)
97       Объявляет — UAvaVisibilityModifier* VisibilityModifier = GetFirstModifierAbove(AttachedChildActor);
99       Если (VisibilityModifier && VisibilityModifier != this)
101         Вызывает VisibilityModifier->MarkModifierDirty()
102         Переходит к следующей итерации — continue;
106     Если (!bIsNestedVisibilityModifier)
108       Вызывает VisibilityShared->SetActorVisibility(this, AttachedChildActor, bHideActor, false)
111     Вызывает NewChildrenActorsWeak.Add(AttachedActor)
115 Если (!bIsNestedVisibilityModifier)
118   Вызывает VisibilityShared->RestoreActorsState(this, ChildrenActorsWeak.Difference(NewChildrenActorsWeak))
121 Записывает в ChildrenActorsWeak значение NewChildrenActorsWeak
123 Объявляет — FActorModifierRenderStateUpdateExtension* RenderStateExtension = GetExtension<FActorModifierRenderStateUpdateExtension>();
126 Перебор — for (const TWeakObjectPtr<AActor>& ChildrenActorWeak : ChildrenActorsWeak)
128   Если (AActor* ChildrenActor = ChildrenActorWeak.Get())
130     Вызывает RenderStateExtension->UntrackActorVisibility(ChildrenActor)
131     Вызывает RenderStateExtension->TrackActorVisibility(ChildrenActor)
135 Вызывает Next()
```

<a id="sym-841825"></a>

## UAvaVisibilityModifier::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 139 · function

```
void UAvaVisibilityModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 139–155

```
141 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
143 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
145 Объявляет — static const FName IndexPropertyName = GET_MEMBER_NAME_CHECKED(UAvaVisibilityModifier, Index);
146 Объявляет — static const FName InvertVisibilityPropertyName = GET_MEMBER_NAME_CHECKED(UAvaVisibilityModifier, bInvertVisibility);
147 Объявляет — static const FName TreatAsRangePropertyName = GET_MEMBER_NAME_CHECKED(UAvaVisibilityModifier, bTreatAsRange);
149 Если (PropertyName == IndexPropertyName || PropertyName == TreatAsRangePropertyName || PropertyName == InvertVisibilityPropertyName)
153   Вызывает MarkModifierDirty()
```

<a id="sym-841826"></a>

## UAvaVisibilityModifier::SetTreatAsRange

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 158 · function

```
void UAvaVisibilityModifier::SetTreatAsRange(bool bInTreatAsRange)
```

AST · строки 158–167

```
160 Если (bTreatAsRange == bInTreatAsRange)
162   Завершает вызов без значения
165 Записывает в bTreatAsRange значение bInTreatAsRange
166 Вызывает MarkModifierDirty()
```

<a id="sym-841827"></a>

## UAvaVisibilityModifier::SetSkipWhenHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 169 · function

```
void UAvaVisibilityModifier::SetSkipWhenHidden(bool bInSkip)
```

AST · строки 169–178

```
171 Если (bSkipWhenHidden == bInSkip)
173   Завершает вызов без значения
176 Записывает в bSkipWhenHidden значение bInSkip
177 Вызывает MarkModifierDirty()
```

<a id="sym-841828"></a>

## UAvaVisibilityModifier::OnModifierCDOSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 180 · function

```
void UAvaVisibilityModifier::OnModifierCDOSetup(FActorModifierCoreMetadata & InMetadata)
```

AST · строки 180–190

```
182 Вызывает Super::OnModifierCDOSetup(InMetadata)
184 Вызывает InMetadata.SetName(TEXT("Visibility"))
185 Вызывает InMetadata.SetCategory(TEXT("Rendering"))
186 Ветка препроцессора — #if WITH_EDITOR
187   Вызывает InMetadata.SetDisplayName(LOCTEXT("ModifierDisplayName", "Visibility"))
188   Вызывает InMetadata.SetDescription(LOCTEXT("ModifierDescription", "Controls the visibility of a range of child actors by index"))
```

<a id="sym-841829"></a>

## UAvaVisibilityModifier::OnModifiedActorTransformed

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 192 · function

```
void UAvaVisibilityModifier::OnModifiedActorTransformed()
```

AST · строки 192–195

```
193 Пустое тело функции.
```

<a id="sym-841830"></a>

## UAvaVisibilityModifier::OnActorVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 197 · function

```
void UAvaVisibilityModifier::OnActorVisibilityChanged(AActor * InActor)
```

AST · строки 197–231

```
199 Вызывает Super::OnActorVisibilityChanged(InActor)
201 Объявляет — AActor* ActorModified = GetModifiedActor();
203 Если (!IsValid(ActorModified))
205   Завершает вызов без значения
209 Объявляет — const bool bThisActorUpdated = InActor == ActorModified;
210 Объявляет — const bool bActorAttachedToThisUpdated = InActor->IsAttachedTo(ActorModified);
212 Если (!bThisActorUpdated && !bActorAttachedToThisUpdated)
214   Завершает вызов без значения
218 Объявляет — const UAvaVisibilityModifier* Modifier = GetFirstModifierAbove(ActorModified);
220 Если (bThisActorUpdated && Modifier)
222   Завершает вызов без значения
225 Если (Modifier && Modifier->IsChildActorHidden(InActor))
227   Завершает вызов без значения
230 Вызывает MarkModifierDirty()
```

<a id="sym-841831"></a>

## UAvaVisibilityModifier::SetInvertVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 233 · function

```
void UAvaVisibilityModifier::SetInvertVisibility(bool bInInvertVisibility)
```

AST · строки 233–242

```
235 Если (bInvertVisibility == bInInvertVisibility)
237   Завершает вызов без значения
240 Записывает в bInvertVisibility значение bInInvertVisibility
241 Вызывает MarkModifierDirty()
```

<a id="sym-841832"></a>

## UAvaVisibilityModifier::SetIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 244 · function

```
void UAvaVisibilityModifier::SetIndex(int32 InIndex)
```

AST · строки 244–258

```
246 Если (Index == InIndex)
248   Завершает вызов без значения
251 Если (Index < 0)
253   Завершает вызов без значения
256 Записывает в Index значение InIndex
257 Вызывает MarkModifierDirty()
```

<a id="sym-841833"></a>

## UAvaVisibilityModifier::IsChildActorHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 260 · function

```
bool UAvaVisibilityModifier::IsChildActorHidden(AActor * InActor) const
```

AST · строки 260–280

```
262 Объявляет — const AActor* ActorModified = GetModifiedActor();
264 Если (InActor->IsAttachedTo(ActorModified))
266   Цикл с условием — while (InActor->GetAttachParentActor() != ActorModified)
268     Записывает в InActor значение InActor->GetAttachParentActor()
271   Если (!DirectChildrenActorsWeak.Contains(InActor))
273     Возвращает false
276   Возвращает *DirectChildrenActorsWeak.Find(InActor)
279 Возвращает false
```

<a id="sym-841834"></a>

## UAvaVisibilityModifier::GetFirstModifierAbove

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 282 · function

```
UAvaVisibilityModifier * UAvaVisibilityModifier::GetFirstModifierAbove(AActor * InActor)
```

AST · строки 282–316

```
284 Объявляет — UActorModifierVisibilityShared* VisibilityShared = GetShared<UActorModifierVisibilityShared>(false);
285 Объявляет — UAvaVisibilityModifier* FirstModifierAbove = nullptr;
287 Если (!InActor || !VisibilityShared)
289   Возвращает FirstModifierAbove
292 Если (FActorModifierVisibilitySharedActorState* ActorState = VisibilityShared->FindActorState(InActor))
294   Перебор — for (const FActorModifierVisibilitySharedModifierState& ModifierState : ActorState->ModifierStates)
296     Объявляет — UActorModifierCoreBase* Modifier = ModifierState.ModifierWeak.Get();
297     Если (!Modifier || Modifier->GetModifiedActor() != InActor->GetAttachParentActor())
299       Переходит к следующей итерации — continue;
302     Если (UAvaVisibilityModifier* VisibilityModifier = Cast<UAvaVisibilityModifier>(Modifier))
304       Записывает в FirstModifierAbove значение VisibilityModifier
305       Выходит из ближайшего цикла или switch — break;
310 Если (!FirstModifierAbove)
312   Записывает в FirstModifierAbove значение GetFirstModifierAbove(InActor->GetAttachParentActor())
315 Возвращает FirstModifierAbove
```

<a id="sym-841835"></a>

## UAvaVisibilityModifier::GetModifiersAbove

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 318 · function

```
TArray<UAvaVisibilityModifier * > UAvaVisibilityModifier::GetModifiersAbove(AActor * InActor)
```

AST · строки 318–327

```
320 Объявляет — TArray<UAvaVisibilityModifier*> Modifiers;
321 Цикл с условием — while (UAvaVisibilityModifier* VisibilityModifier = GetFirstModifierAbove(InActor))
323   Вызывает Modifiers.Add(VisibilityModifier)
324   Записывает в InActor значение VisibilityModifier->GetModifiedActor()
326 Возвращает Modifiers
```

<a id="sym-841836"></a>

## UAvaVisibilityModifier::GetDirectChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Modifiers/AvaVisibilityModifier.cpp, строка 329 · function

```
AActor * UAvaVisibilityModifier::GetDirectChildren(AActor * InParentActor,AActor * InChildActor)
```

AST · строки 329–342

```
331 Если (!InParentActor || !InChildActor)
333   Возвращает nullptr
336 Если (InChildActor && InChildActor->GetAttachParentActor() == InParentActor)
338   Возвращает InChildActor
341 Возвращает GetDirectChildren(InParentActor, InChildActor->GetAttachParentActor())
```

<a id="sym-841837"></a>

## FAvaBooleanModifierProfiler::SetupProfilingStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaBooleanModifierProfiler.cpp, строка 8 · function

```
void FAvaBooleanModifierProfiler::SetupProfilingStats()
```

AST · строки 8–13

```
10 Вызывает FAvaGeometryModifierProfiler::SetupProfilingStats()
12 Вызывает ProfilerStats.AddProperty(ChannelInfo, EPropertyBagPropertyType::Struct, FAvaBooleanModifierSharedChannelInfo::StaticStruct())
```

<a id="sym-841838"></a>

## FAvaBooleanModifierProfiler::BeginProfiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaBooleanModifierProfiler.cpp, строка 15 · function

```
void FAvaBooleanModifierProfiler::BeginProfiling()
```

Передаёт управление FAvaGeometryModifierProfiler::BeginProfiling без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FAvaGeometryModifierProfiler::BeginProfiling()
```

<a id="sym-841839"></a>

## FAvaBooleanModifierProfiler::EndProfiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaBooleanModifierProfiler.cpp, строка 20 · function

```
void FAvaBooleanModifierProfiler::EndProfiling()
```

AST · строки 20–28

```
22 Вызывает FAvaGeometryModifierProfiler::EndProfiling()
24 Если (const UAvaBooleanModifier* BooleanModifier = GetModifier<UAvaBooleanModifier>())
26   Вызывает ProfilerStats.SetValueStruct(ChannelInfo, BooleanModifier->GetChannelInfo())
```

<a id="sym-841840"></a>

## FAvaBooleanModifierProfiler::GetMainProfilingStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaBooleanModifierProfiler.cpp, строка 30 · function

```
TSet<FName> FAvaBooleanModifierProfiler::GetMainProfilingStats() const
```

AST · строки 30–38

```
32 Возвращает TSet<FName> { ExecutionTimeName, GET_MEMBER_NAME_CHECKED(FAvaBooleanModifierSharedChannelInfo, ChannelModifierCount), GET_MEMBER_NAME_CHECKED(FAvaBooleanModifierSharedChannelInfo, ChannelIntersectCount), }
```

<a id="sym-841841"></a>

## FAvaBooleanModifierProfiler::GetChannelInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaBooleanModifierProfiler.cpp, строка 40 · function

```
FAvaBooleanModifierSharedChannelInfo FAvaBooleanModifierProfiler::GetChannelInfo() const
```

AST · строки 40–44

```
42 Объявляет — TValueOrError<FAvaBooleanModifierSharedChannelInfo*, EPropertyBagResult> ValueResult = ProfilerStats.GetValueStruct<FAvaBooleanModifierSharedChannelInfo>(ChannelInfo);
43 Возвращает ValueResult.HasValue() ? *ValueResult.GetValue() : FAvaBooleanModifierSharedChannelInfo()
```

<a id="sym-841842"></a>

## FAvaGeometryModifierProfiler::SetupProfilingStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 8 · function

```
void FAvaGeometryModifierProfiler::SetupProfilingStats()
```

AST · строки 8–18

```
10 Вызывает FActorModifierCoreProfiler::SetupProfilingStats()
12 Вызывает ProfilerStats.AddProperty(VertexInName, EPropertyBagPropertyType::Int32)
13 Вызывает ProfilerStats.AddProperty(VertexOutName, EPropertyBagPropertyType::Int32)
14 Вызывает ProfilerStats.AddProperty(TriangleInName, EPropertyBagPropertyType::Int32)
15 Вызывает ProfilerStats.AddProperty(TriangleOutName, EPropertyBagPropertyType::Int32)
16 Вызывает ProfilerStats.AddProperty(EdgeInName, EPropertyBagPropertyType::Int32)
17 Вызывает ProfilerStats.AddProperty(EdgeOutName, EPropertyBagPropertyType::Int32)
```

<a id="sym-841843"></a>

## FAvaGeometryModifierProfiler::BeginProfiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 20 · function

```
void FAvaGeometryModifierProfiler::BeginProfiling()
```

AST · строки 20–35

```
22 Вызывает FActorModifierCoreProfiler::BeginProfiling()
24 Объявляет — const UAvaGeometryBaseModifier* GeometryModifier = GetModifier<UAvaGeometryBaseModifier>();
26 Если (GeometryModifier && GeometryModifier->IsMeshValid())
28   Вызывает GeometryModifier->GetMeshComponent()->ProcessMesh([this](const FDynamicMesh3& InMesh) { ProfilerStats.SetValueInt32(VertexInName, InMesh.VertexCount()); ProfilerStats.SetValueInt32(TriangleInName, InMesh.TriangleCount()); ProfilerStats.SetValueInt32(EdgeInName, InMesh.EdgeCount()); })
```

<a id="sym-841844"></a>

## FAvaGeometryModifierProfiler::BeginProfiling::__anonef50490f0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 29 · function

```
FAvaGeometryModifierProfiler::BeginProfiling::__anonef50490f0102(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 29–33

```
28 Захват лямбды — [this]
30 Вызывает ProfilerStats.SetValueInt32(VertexInName, InMesh.VertexCount())
31 Вызывает ProfilerStats.SetValueInt32(TriangleInName, InMesh.TriangleCount())
32 Вызывает ProfilerStats.SetValueInt32(EdgeInName, InMesh.EdgeCount())
```

<a id="sym-841845"></a>

## FAvaGeometryModifierProfiler::EndProfiling

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 37 · function

```
void FAvaGeometryModifierProfiler::EndProfiling()
```

AST · строки 37–52

```
39 Вызывает FActorModifierCoreProfiler::EndProfiling()
41 Объявляет — const UAvaGeometryBaseModifier* GeometryModifier = GetModifier<UAvaGeometryBaseModifier>();
43 Если (GeometryModifier && GeometryModifier->IsMeshValid())
45   Вызывает GeometryModifier->GetMeshComponent()->ProcessMesh([this](const FDynamicMesh3& InMesh) { ProfilerStats.SetValueInt32(VertexOutName, InMesh.VertexCount()); ProfilerStats.SetValueInt32(TriangleOutName, InMesh.TriangleCount()); ProfilerStats.SetValueInt32(EdgeOutName, InMesh.EdgeCount()); })
```

<a id="sym-841846"></a>

## FAvaGeometryModifierProfiler::EndProfiling::__anonef50490f0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 46 · function

```
FAvaGeometryModifierProfiler::EndProfiling::__anonef50490f0202(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 46–50

```
45 Захват лямбды — [this]
47 Вызывает ProfilerStats.SetValueInt32(VertexOutName, InMesh.VertexCount())
48 Вызывает ProfilerStats.SetValueInt32(TriangleOutName, InMesh.TriangleCount())
49 Вызывает ProfilerStats.SetValueInt32(EdgeOutName, InMesh.EdgeCount())
```

<a id="sym-841847"></a>

## FAvaGeometryModifierProfiler::GetMainProfilingStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 54 · function

```
TSet<FName> FAvaGeometryModifierProfiler::GetMainProfilingStats() const
```

AST · строки 54–62

```
56 Возвращает TSet<FName> { ExecutionTimeName, TriangleInName, TriangleOutName }
```

<a id="sym-841848"></a>

## FAvaGeometryModifierProfiler::GetVertexIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 64 · function

```
int32 FAvaGeometryModifierProfiler::GetVertexIn() const
```

AST · строки 64–68

```
66 Объявляет — TValueOrError<int32, EPropertyBagResult> ValueResult = ProfilerStats.GetValueInt32(VertexInName);
67 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0
```

<a id="sym-841849"></a>

## FAvaGeometryModifierProfiler::GetVertexOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 70 · function

```
int32 FAvaGeometryModifierProfiler::GetVertexOut() const
```

AST · строки 70–74

```
72 Объявляет — TValueOrError<int32, EPropertyBagResult> ValueResult = ProfilerStats.GetValueInt32(VertexOutName);
73 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0
```

<a id="sym-841850"></a>

## FAvaGeometryModifierProfiler::GetTriangleIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 76 · function

```
int32 FAvaGeometryModifierProfiler::GetTriangleIn() const
```

AST · строки 76–80

```
78 Объявляет — TValueOrError<int32, EPropertyBagResult> ValueResult = ProfilerStats.GetValueInt32(TriangleInName);
79 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0
```

<a id="sym-841851"></a>

## FAvaGeometryModifierProfiler::GetTriangleOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 82 · function

```
int32 FAvaGeometryModifierProfiler::GetTriangleOut() const
```

AST · строки 82–86

```
84 Объявляет — TValueOrError<int32, EPropertyBagResult> ValueResult = ProfilerStats.GetValueInt32(TriangleOutName);
85 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0
```

<a id="sym-841852"></a>

## FAvaGeometryModifierProfiler::GetEdgeIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 88 · function

```
int32 FAvaGeometryModifierProfiler::GetEdgeIn() const
```

AST · строки 88–92

```
90 Объявляет — TValueOrError<int32, EPropertyBagResult> ValueResult = ProfilerStats.GetValueInt32(EdgeInName);
91 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0
```

<a id="sym-841853"></a>

## FAvaGeometryModifierProfiler::GetEdgeOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Profilers/AvaGeometryModifierProfiler.cpp, строка 94 · function

```
int32 FAvaGeometryModifierProfiler::GetEdgeOut() const
```

AST · строки 94–98

```
96 Объявляет — TValueOrError<int32, EPropertyBagResult> ValueResult = ProfilerStats.GetValueInt32(EdgeOutName);
97 Возвращает ValueResult.HasValue() ? ValueResult.GetValue() : 0
```

<a id="sym-841854"></a>

## UAvaBooleanModifierShared::GetIntersectingModifiers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 10 · function

```
TSet<TWeakObjectPtr<UAvaBooleanModifier>> UAvaBooleanModifierShared::GetIntersectingModifiers(const UAvaBooleanModifier * InTargetModifier,FAvaBooleanModifierSharedChannelInfo * OutDesc)
```

AST · строки 10–133

```
12 Объявляет — TSet<TWeakObjectPtr<UAvaBooleanModifier>> IntersectingModifiers;
13 Если (!IsValid(InTargetModifier) || !InTargetModifier->GetMeshComponent() || !InTargetModifier->PreModifierCachedMesh.IsSet())
17   Возвращает IntersectingModifiers
20 Объявляет — const AActor* TargetActor = InTargetModifier->GetModifiedActor();
21 Если (!IsValid(TargetActor))
23   Возвращает IntersectingModifiers
26 Объявляет — const int32 TargetChannel = InTargetModifier->GetChannel();
27 Объявляет — const FAvaBooleanModifierSharedChannel* Channel = Channels.Find(TargetChannel);
28 Если (!Channel)
30   Возвращает IntersectingModifiers
33 Объявляет — const bool bTargetBooleanMode = InTargetModifier->GetMode() != EAvaBooleanMode::None;
34 Объявляет — const FTransform TargetTransform = InTargetModifier->GetMeshComponent()->GetComponentTransform();
36 Если (OutDesc)
38   Записывает в OutDesc->ChannelModifierCount значение Channel->ModifiersWeak.Num()
39   Записывает в OutDesc->ChannelToolCount значение 0
40   Записывает в OutDesc->ChannelTargetCount значение 0
41   Записывает в OutDesc->ChannelIntersectCount значение 0
44 Перебор — for (const TWeakObjectPtr<UAvaBooleanModifier>& OtherModifierWeak : Channel->ModifiersWeak)
46   Объявляет — UAvaBooleanModifier* OtherModifier = OtherModifierWeak.Get();
47   Если (!IsValid(OtherModifier) || !OtherModifier->GetMeshComponent() || !OtherModifier->PreModifierCachedMesh.IsSet())
51     Переходит к следующей итерации — continue;
54   Если (OutDesc)
56     Если (OtherModifier->GetMode() == EAvaBooleanMode::None)
58       Операция — OutDesc->ChannelTargetCount++
60     Иначе
62       Операция — OutDesc->ChannelToolCount++
66   Объявляет — const AActor* OtherActor = OtherModifier->GetModifiedActor();
67   Если (!OtherActor || TargetActor == OtherActor)
69     Переходит к следующей итерации — continue;
72   Объявляет — const bool bOtherBooleanMode = OtherModifier->GetMode() != EAvaBooleanMode::None;
73   Если (bTargetBooleanMode == bOtherBooleanMode)
75     Переходит к следующей итерации — continue;
78   Объявляет — const FTransform OtherTransform = OtherModifier->GetMeshComponent()->GetComponentTransform();
81   Объявляет — bool bIsIntersecting = false;
82   Если (bOtherBooleanMode)
84     Объявляет — const FDynamicMesh3& TargetMesh = InTargetModifier->PreModifierCachedMesh.GetValue();
86     Вызывает OtherModifier->GetMeshComponent()->ProcessMesh([this, &bIsIntersecting, &TargetMesh, &OtherTransform, &TargetTransform](const FDynamicMesh3& InOtherMesh) { bIsIntersecting = TestIntersection(InOtherMesh, OtherTransform, TargetMesh, TargetTransform); })
92   Иначе
94     Объявляет — const FDynamicMesh3& OtherMesh = OtherModifier->PreModifierCachedMesh.GetValue();
96     Вызывает InTargetModifier->GetMeshComponent()->ProcessMesh([this, &bIsIntersecting, &OtherMesh, &OtherTransform, &TargetTransform](const FDynamicMesh3& InTargetMesh) { bIsIntersecting = TestIntersection(InTargetMesh, TargetTransform, OtherMesh, OtherTransform); })
102   Если (bIsIntersecting)
104     Вызывает IntersectingModifiers.Add(OtherModifier)
106     Если (OutDesc)
108       Операция — OutDesc->ChannelIntersectCount++
113 Если (OutDesc)
115   Записывает в OutDesc->ChannelCount значение GetChannelCount()
119 Объявляет — static const TMap<EAvaBooleanMode, uint32> ModePriority { {EAvaBooleanMode::None, 0}, {EAvaBooleanMode::Intersect, 1}, {EAvaBooleanMode::Union, 2}, {EAvaBooleanMode::Subtract, 3} };
127 Вызывает IntersectingModifiers.StableSort([](const TWeakObjectPtr<UAvaBooleanModifier>& InModifierA, const TWeakObjectPtr<UAvaBooleanModifier>& InModifierB) { return ModePriority[InModifierA->GetMode()] < ModePriority[InModifierB->GetMode()]; })
132 Возвращает IntersectingModifiers
```

<a id="sym-841855"></a>

## UAvaBooleanModifierShared::GetIntersectingModifiers::__anond376eaf80102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 87 · function

```
UAvaBooleanModifierShared::GetIntersectingModifiers::__anond376eaf80102(const FDynamicMesh3& InOtherMesh)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [this, &bIsIntersecting, &TargetMesh, &OtherTransform, &TargetTransform]
88 Записывает в bIsIntersecting значение TestIntersection(InOtherMesh, OtherTransform, TargetMesh, TargetTransform)
```

<a id="sym-841856"></a>

## UAvaBooleanModifierShared::GetIntersectingModifiers::__anond376eaf80202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 97 · function

```
UAvaBooleanModifierShared::GetIntersectingModifiers::__anond376eaf80202(const FDynamicMesh3& InTargetMesh)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this, &bIsIntersecting, &OtherMesh, &OtherTransform, &TargetTransform]
98 Записывает в bIsIntersecting значение TestIntersection(InTargetMesh, TargetTransform, OtherMesh, OtherTransform)
```

<a id="sym-841857"></a>

## UAvaBooleanModifierShared::GetIntersectingModifiers::__anond376eaf80302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 128 · function

```
UAvaBooleanModifierShared::GetIntersectingModifiers::__anond376eaf80302(const TWeakObjectPtr<UAvaBooleanModifier>& InModifierA, const TWeakObjectPtr<UAvaBooleanModifier>& InModifierB)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Возвращает ModePriority[InModifierA->GetMode()] < ModePriority[InModifierB->GetMode()]
```

<a id="sym-841858"></a>

## UAvaBooleanModifierShared::TestIntersection

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 135 · function

```
bool UAvaBooleanModifierShared::TestIntersection(const UE::Geometry::FDynamicMesh3 & InToolMesh,const FTransform & InToolTransform,const UE::Geometry::FDynamicMesh3 & InTargetMesh,const FTransform & InTargetTransform) const
```

AST · строки 135–237

```
137 Объявляет — using namespace UE::Geometry;
139 Если (InToolMesh.TriangleCount() == 0)
141   Возвращает false
144 Объявляет — FDynamicMeshAABBTree3 MeshSpatialTrees[2];
145 Вызывает ParallelFor(2, [&MeshSpatialTrees, &InToolMesh, &InTargetMesh](int32 k) { MeshSpatialTrees[k].SetMesh(k == 0 ? &InToolMesh : &InTargetMesh, true); }, EParallelForFlags::Unbalanced)
150 Объявляет — const bool bIsIdentityTool = InToolTransform.Equals(FTransform::Identity, 0);
151 Объявляет — FTransformSRT3d ToolTransform(InToolTransform);
153 Объявляет — const bool bIsIdentityTarget = InTargetTransform.Equals(FTransform::Identity, 0);
154 Объявляет — FTransformSRT3d TargetTransform(InTargetTransform);
156 Объявляет — bool bIsIntersecting = false;
157 Если (bIsIdentityTool && bIsIdentityTarget)
159   Записывает в bIsIntersecting значение MeshSpatialTrees[0].TestIntersection(MeshSpatialTrees[1])
161 Иначе
161   Если (bIsIdentityTool || bIsIdentityTarget)
163     Объявляет — const FIndex2i Indices = (bIsIdentityTool) ? FIndex2i(0,1) : FIndex2i(1,0);
164     Объявляет — FTransformSRT3d UseTransform = (bIsIdentityTarget) ? ToolTransform : TargetTransform;
165     Записывает в bIsIntersecting значение MeshSpatialTrees[Indices.A].TestIntersection(MeshSpatialTrees[Indices.B], [&UseTransform](const FVector3d& Pos) { return UseTransform.TransformPosition(Pos); })
168   Иначе
170     Записывает в bIsIntersecting значение MeshSpatialTrees[0].TestIntersection(MeshSpatialTrees[1], [&ToolTransform, &TargetTransform](const FVector3d& Pos) { return ToolTransform.InverseTransformPosition(TargetTransform.TransformPosition(Pos)); })
175 Если (!bIsIntersecting)
177   Объявляет — const FBox ToolBounds = static_cast<FBox>(MeshSpatialTrees[0].GetBoundingBox()).TransformBy(ToolTransform);
178   Объявляет — const FBox TargetBounds = static_cast<FBox>(MeshSpatialTrees[1].GetBoundingBox()).TransformBy(TargetTransform);
181   Объявляет — FVector3d ToolCentroid(0.0, 0.0, 0.0);
183   Объявляет — double TotalTotalArea = 0.0;
185   Перебор — for (int32 TId : InToolMesh.TriangleIndicesItr())
187     Объявляет — FVector3d TriCentroid = InToolMesh.GetTriCentroid(TId);
188     Объявляет — double TriArea = InToolMesh.GetTriArea(TId);
190     Обновляет ToolCentroid операцией += с TriCentroid * TriArea
191     Обновляет TotalTotalArea операцией += с TriArea
194   Если (TotalTotalArea != 0)
196     Обновляет ToolCentroid операцией /= с TotalTotalArea
201   Если (ToolBounds.Intersect(TargetBounds) || ToolBounds.IsInside(TargetBounds))
203     Объявляет — const FVector3d ToolCenter = ToolTransform.TransformPosition(ToolCentroid);
206     Объявляет — double DistSquaredTarget;
207     Объявляет — const int32 TargetMeshTId = MeshSpatialTrees[1].FindNearestTriangle(TargetTransform.InverseTransformPosition(ToolCenter), DistSquaredTarget);
209     Если (TargetMeshTId != INDEX_NONE)
211       Объявляет — const FVector3d ClosestTargetCentroid = TargetTransform.TransformPosition(InTargetMesh.GetTriCentroid(TargetMeshTId));
214       Если (ToolBounds.IsInside(ClosestTargetCentroid))
216         Объявляет — FRay3d ToolRay(ToolCentroid, ToolTransform.InverseTransformPosition(ClosestTargetCentroid).GetSafeNormal());
217         Объявляет — double ToolNearestT = 0.f;
218         Объявляет — int32 ToolNearestTId = INDEX_NONE;
219         Объявляет — FVector3d ToolBaryCoords = FVector3d::ZeroVector;
222         Если (MeshSpatialTrees[0].FindNearestHitTriangle(ToolRay, ToolNearestT, ToolNearestTId, ToolBaryCoords))
224           Объявляет — const double DistanceToolCenterToTarget = FVector3d::Distance(ToolCenter, ClosestTargetCentroid);
226           Если (DistanceToolCenterToTarget < ToolNearestT)
228             Записывает в bIsIntersecting значение true
236 Возвращает bIsIntersecting
```

<a id="sym-841859"></a>

## UAvaBooleanModifierShared::TestIntersection::__anond376eaf80402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 146 · function

```
UAvaBooleanModifierShared::TestIntersection::__anond376eaf80402(int32 k)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [&MeshSpatialTrees, &InToolMesh, &InTargetMesh]
147 Вызывает MeshSpatialTrees[k].SetMesh(k == 0 ? &InToolMesh : &InTargetMesh, true)
```

<a id="sym-841860"></a>

## UAvaBooleanModifierShared::TestIntersection::__anond376eaf80502

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 166 · function

```
UAvaBooleanModifierShared::TestIntersection::__anond376eaf80502(const FVector3d& Pos)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [&UseTransform]
166 Возвращает UseTransform.TransformPosition(Pos)
```

<a id="sym-841861"></a>

## UAvaBooleanModifierShared::TestIntersection::__anond376eaf80602

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 171 · function

```
UAvaBooleanModifierShared::TestIntersection::__anond376eaf80602(const FVector3d& Pos)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [&ToolTransform, &TargetTransform]
171 Возвращает ToolTransform.InverseTransformPosition(TargetTransform.TransformPosition(Pos))
```

<a id="sym-841862"></a>

## UAvaBooleanModifierShared::TrackModifierChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 239 · function

```
void UAvaBooleanModifierShared::TrackModifierChannel(UAvaBooleanModifier * InModifier)
```

AST · строки 239–248

```
241 Если (!InModifier)
243   Завершает вызов без значения
246 Объявляет — FAvaBooleanModifierSharedChannel& Channel = Channels.FindOrAdd(InModifier->GetChannel());
247 Вызывает Channel.ModifiersWeak.Add(InModifier)
```

<a id="sym-841863"></a>

## UAvaBooleanModifierShared::UntrackModifierChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 250 · function

```
void UAvaBooleanModifierShared::UntrackModifierChannel(UAvaBooleanModifier * InModifier)
```

AST · строки 250–267

```
252 Если (!InModifier)
254   Завершает вызов без значения
257 Цикл — for (TMap<uint8, FAvaBooleanModifierSharedChannel>::TIterator It(Channels); It; ++It)
259   Вызывает It->Value.ModifiersWeak.Remove(InModifier)
262   Если (It->Value.ModifiersWeak.IsEmpty())
264     Вызывает It.RemoveCurrent()
```

<a id="sym-841864"></a>

## UAvaBooleanModifierShared::UpdateModifierChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 269 · function

```
void UAvaBooleanModifierShared::UpdateModifierChannel(UAvaBooleanModifier * InModifier)
```

AST · строки 269–292

```
271 Если (!InModifier)
273   Завершает вызов без значения
276 Объявляет — const uint8 Channel = InModifier->GetChannel();
277 Цикл — for (TMap<uint8, FAvaBooleanModifierSharedChannel>::TIterator It(Channels); It; ++It)
279   Если (Channel != It->Key)
281     Вызывает It->Value.ModifiersWeak.Remove(InModifier)
284     Если (It->Value.ModifiersWeak.IsEmpty())
286       Вызывает It.RemoveCurrent()
291 Вызывает TrackModifierChannel(InModifier)
```

<a id="sym-841865"></a>

## UAvaBooleanModifierShared::GetChannelCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 294 · function

```
uint8 UAvaBooleanModifierShared::GetChannelCount() const
```

Возвращает результат Channels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает Channels.Num()
```

<a id="sym-841866"></a>

## UAvaBooleanModifierShared::GetChannelModifierCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 299 · function

```
int32 UAvaBooleanModifierShared::GetChannelModifierCount(uint8 InChannel) const
```

AST · строки 299–306

```
301 Если (const FAvaBooleanModifierSharedChannel* Channel = Channels.Find(InChannel))
303   Возвращает Channel->ModifiersWeak.Num()
305 Возвращает 0
```

<a id="sym-841867"></a>

## UAvaBooleanModifierShared::GetChannelModifierModeCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaBooleanModifierShared.cpp, строка 308 · function

```
int32 UAvaBooleanModifierShared::GetChannelModifierModeCount(uint8 InChannel,EAvaBooleanMode InMode) const
```

AST · строки 308–323

```
310 Объявляет — int32 Count = 0;
311 Если (const FAvaBooleanModifierSharedChannel* Channel = Channels.Find(InChannel))
313   Перебор — for (const TWeakObjectPtr<UAvaBooleanModifier>& ModifierWeak : Channel->ModifiersWeak)
315     Объявляет — const UAvaBooleanModifier* Modifier = ModifierWeak.Get();
316     Если (Modifier && Modifier->GetMode() == InMode)
318       Операция — Count++
322 Возвращает Count
```

<a id="sym-841868"></a>

## UAvaTranslucentPriorityModifierShared::SetComponentsState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 22 · function

```
void UAvaTranslucentPriorityModifierShared::SetComponentsState(UAvaTranslucentPriorityModifier * InModifierContext,const TSet<TWeakObjectPtr<UPrimitiveComponent>> & InComponents)
```

AST · строки 22–54

```
24 Если (!IsValid(InModifierContext))
26   Завершает вызов без значения
30 Цикл — for (TSet<FAvaTranslucentPriorityModifierComponentState>::TIterator It(ComponentStates); It; ++It)
32   Объявляет — UPrimitiveComponent* const PrimitiveComponent = It->PrimitiveComponent;
33   Если (PrimitiveComponent && InComponents.Contains(PrimitiveComponent))
35     Записывает в It->Modifier значение InModifierContext
36     Переходит к следующей итерации — continue;
39   Объявляет — const UAvaTranslucentPriorityModifier* Modifier = It->Modifier.Get();
40   Если (!PrimitiveComponent || !Modifier || Modifier == InModifierContext)
42     Вызывает It.RemoveCurrent()
47 Перебор — for (const TWeakObjectPtr<UPrimitiveComponent>& PrimitiveComponentWeak : InComponents)
49   Если (UPrimitiveComponent* PrimitiveComponent = PrimitiveComponentWeak.Get())
51     Вызывает SaveComponentState(InModifierContext, PrimitiveComponent, true)
```

<a id="sym-841869"></a>

## UAvaTranslucentPriorityModifierShared::SaveComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 56 · function

```
void UAvaTranslucentPriorityModifierShared::SaveComponentState(UAvaTranslucentPriorityModifier * InModifierContext,UPrimitiveComponent * InComponent,bool bInOverrideContext)
```

AST · строки 56–75

```
58 Если (!IsValid(InComponent))
60   Завершает вызов без значения
63 Объявляет — FAvaTranslucentPriorityModifierComponentState& ComponentState = ComponentStates.FindOrAdd(FAvaTranslucentPriorityModifierComponentState(InComponent));
65 Если (!ComponentState.Modifier)
67   Вызывает ComponentState.Save()
68   Записывает в bInOverrideContext значение true
71 Если (bInOverrideContext)
73   Записывает в ComponentState.Modifier значение InModifierContext
```

<a id="sym-841870"></a>

## UAvaTranslucentPriorityModifierShared::RestoreComponentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 77 · function

```
void UAvaTranslucentPriorityModifierShared::RestoreComponentState(const UAvaTranslucentPriorityModifier * InModifierContext,UPrimitiveComponent * InComponent,bool bInClearState)
```

AST · строки 77–100

```
79 Если (!InComponent)
81   Завершает вызов без значения
84 Если (const FAvaTranslucentPriorityModifierComponentState* ComponentState = ComponentStates.Find(FAvaTranslucentPriorityModifierComponentState(InComponent)))
86   Если (ComponentState->Modifier == InModifierContext)
88     Если (bInClearState)
90       Объявляет — FAvaTranslucentPriorityModifierComponentState ComponentStateCopy = *ComponentState;
91       Вызывает ComponentStates.Remove(*ComponentState)
92       Вызывает ComponentStateCopy.Restore()
94     Иначе
96       Вызывает ComponentState->Restore()
```

<a id="sym-841871"></a>

## UAvaTranslucentPriorityModifierShared::RestoreComponentsState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 102 · function

```
void UAvaTranslucentPriorityModifierShared::RestoreComponentsState(const UAvaTranslucentPriorityModifier * InModifierContext,bool bInClearState)
```

AST · строки 102–125

```
104 Если (!InModifierContext)
106   Завершает вызов без значения
109 Цикл — for (TSet<FAvaTranslucentPriorityModifierComponentState>::TIterator It(ComponentStates); It; ++It)
111   Если (InModifierContext == It->Modifier)
113     Если (bInClearState)
115       Объявляет — FAvaTranslucentPriorityModifierComponentState ComponentStateCopy = *It;
116       Вызывает It.RemoveCurrent()
117       Вызывает ComponentStateCopy.Restore()
119     Иначе
121       Вызывает It->Restore()
```

<a id="sym-841872"></a>

## UAvaTranslucentPriorityModifierShared::RestoreComponentsState

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 127 · function

```
void UAvaTranslucentPriorityModifierShared::RestoreComponentsState(const UAvaTranslucentPriorityModifier * InModifierContext,const TSet<TWeakObjectPtr<UPrimitiveComponent>> & InComponents,bool bInClearState)
```

AST · строки 127–138

```
129 Если (!InModifierContext)
131   Завершает вызов без значения
134 Перебор — for (const TWeakObjectPtr<UPrimitiveComponent>& Component : InComponents)
136   Вызывает RestoreComponentState(InModifierContext, Component.Get(), bInClearState)
```

<a id="sym-841873"></a>

## UAvaTranslucentPriorityModifierShared::FindModifierContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 140 · function

```
UAvaTranslucentPriorityModifier * UAvaTranslucentPriorityModifierShared::FindModifierContext(UPrimitiveComponent * InComponent) const
```

AST · строки 140–155

```
142 Объявляет — UAvaTranslucentPriorityModifier* ModifierContext = nullptr;
144 Если (!InComponent)
146   Возвращает ModifierContext
149 Если (const FAvaTranslucentPriorityModifierComponentState* ComponentState = ComponentStates.Find(FAvaTranslucentPriorityModifierComponentState(InComponent)))
151   Записывает в ModifierContext значение ComponentState->Modifier
154 Возвращает ModifierContext
```

<a id="sym-841874"></a>

## UAvaTranslucentPriorityModifierShared::GetSortedComponentStates

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 157 · function

```
TArray<FAvaTranslucentPriorityModifierComponentState> UAvaTranslucentPriorityModifierShared::GetSortedComponentStates(UAvaTranslucentPriorityModifier * InModifierContext) const
```

AST · строки 157–279

```
159 Объявляет — TArray<FAvaTranslucentPriorityModifierComponentState> SortedComponentStates;
161 Если (!InModifierContext)
163   Возвращает SortedComponentStates
166 Вызывает SortedComponentStates.Reserve(ComponentStates.Num())
168 Объявляет — const EAvaTranslucentPriorityModifierMode SortMode = InModifierContext->GetMode();
170 Если (SortMode == EAvaTranslucentPriorityModifierMode::Manual)
173   Перебор — for (const FAvaTranslucentPriorityModifierComponentState& ComponentState : ComponentStates)
175     Объявляет — const UPrimitiveComponent* const PrimitiveComponent = ComponentState.PrimitiveComponent;
176     Если (!ComponentState.Modifier || !PrimitiveComponent)
178       Переходит к следующей итерации — continue;
181     Если (ComponentState.Modifier == InModifierContext)
183       Вызывает SortedComponentStates.Add(ComponentState)
187 Иначе
187   Если (SortMode == EAvaTranslucentPriorityModifierMode::AutoCameraDistance)
190     Объявляет — const ACameraActor* CameraActor = InModifierContext->GetCameraActorWeak().Get();
192     Если (!CameraActor || CameraActor->GetWorld() != InModifierContext->GetWorld())
194       Возвращает SortedComponentStates
197     Перебор — for (const FAvaTranslucentPriorityModifierComponentState& ComponentState : ComponentStates)
199       Объявляет — const UPrimitiveComponent* const PrimitiveComponent = ComponentState.PrimitiveComponent;
200       Если (!ComponentState.Modifier || !PrimitiveComponent)
202         Переходит к следующей итерации — continue;
205       Если (ComponentState.Modifier->GetMode() == InModifierContext->GetMode() && ComponentState.Modifier->CameraActorWeak == CameraActor)
208         Вызывает SortedComponentStates.Add(ComponentState)
213     Вызывает SortedComponentStates.StableSort([CameraActor](const FAvaTranslucentPriorityModifierComponentState& InComponentA, const FAvaTranslucentPriorityModifierComponentState& InComponentB)->bool { const FVector AForwardComponentLocation = CameraActor->GetActorForwardVector() * InComponentA.GetComponentLocation(); const float ADist = FVector::Distance(AForwardComponentLocation, CameraActor->GetActorLocation()); const FVector BForwardComponentLocation = CameraActor->GetActorForwardVector() * InComponentB.GetComponentLocation(); const float BDist = FVector::Distance(BForwardComponentLocation, CameraActor->GetActorLocation()); return ADist > BDist; })
224   Иначе
224     Если (SortMode == EAvaTranslucentPriorityModifierMode::AutoOutlinerTree || SortMode == EAvaTranslucentPriorityModifierMode::AutoOutlinerTreeInverted)
226       Объявляет — const bool bInvertedTree = SortMode == EAvaTranslucentPriorityModifierMode::AutoOutlinerTreeInverted;
228       Объявляет — const AActor* ModifiedActor = InModifierContext->GetModifiedActor();
229       Объявляет — UWorld* const World = ModifiedActor->GetTypedOuter<UWorld>();
231       Перебор — for (const FAvaTranslucentPriorityModifierComponentState& ComponentState : ComponentStates)
233         Объявляет — const UPrimitiveComponent* const PrimitiveComponent = ComponentState.PrimitiveComponent;
234         Если (!ComponentState.Modifier || !PrimitiveComponent)
236           Переходит к следующей итерации — continue;
239         Объявляет — const AActor* OwningActor = ComponentState.Modifier->GetModifiedActor();
240         Если (!OwningActor)
242           Переходит к следующей итерации — continue;
245         Если (ComponentState.Modifier->GetMode() == InModifierContext->GetMode() && OwningActor->GetTypedOuter<UWorld>() == World)
247           Вызывает SortedComponentStates.Add(ComponentState)
252       Если (const IAvaSceneInterface* SceneInterface = FAvaActorUtils::GetSceneInterfaceFromActor(ModifiedActor))
254         Объявляет — const FAvaSceneTree& SceneTree = SceneInterface->GetSceneTree();
256         Объявляет — auto FindTreeNode = [&SceneTree, World](AActor* InActor)->const FAvaSceneTreeNode* { const FAvaSceneTreeNode* TreeNode = nullptr; while (InActor && !TreeNode) { TreeNode = SceneTree.FindObjectTreeNode(InActor, World && InActor->IsIn(World) ? World : nullptr); InActor = InActor->GetAttachParentActor(); } return TreeNode; };
268         Вызывает SortedComponentStates.Sort( [&FindTreeNode, bInvertedTree](const FAvaTranslucentPriorityModifierComponentState& InComponentA, const FAvaTranslucentPriorityModifierComponentState& InComponentB)->bool { const FAvaSceneTreeNode* SceneItemA = FindTreeNode(InComponentA.GetOwningActor()); const FAvaSceneTreeNode* SceneItemB = FindTreeNode(InComponentB.GetOwningActor()); return FAvaSceneTree::CompareTreeItemOrder(SceneItemB, SceneItemA) ^ bInvertedTree; })
278 Возвращает SortedComponentStates
```

<a id="sym-841875"></a>

## UAvaTranslucentPriorityModifierShared::GetSortedComponentStates::__anona45962ad0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 214 · function

```
bool UAvaTranslucentPriorityModifierShared::GetSortedComponentStates::__anona45962ad0102(const FAvaTranslucentPriorityModifierComponentState& InComponentA, const FAvaTranslucentPriorityModifierComponentState& InComponentB)
```

Лямбда AST · строки 214–222

```
213 Захват лямбды — [CameraActor]
215 Объявляет — const FVector AForwardComponentLocation = CameraActor->GetActorForwardVector() * InComponentA.GetComponentLocation();
216 Объявляет — const float ADist = FVector::Distance(AForwardComponentLocation, CameraActor->GetActorLocation());
218 Объявляет — const FVector BForwardComponentLocation = CameraActor->GetActorForwardVector() * InComponentB.GetComponentLocation();
219 Объявляет — const float BDist = FVector::Distance(BForwardComponentLocation, CameraActor->GetActorLocation());
221 Возвращает ADist > BDist
```

<a id="sym-841876"></a>

## UAvaTranslucentPriorityModifierShared::GetSortedComponentStates::__anona45962ad0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 258 · function

```
const FAvaSceneTreeNode * UAvaTranslucentPriorityModifierShared::GetSortedComponentStates::__anona45962ad0202(AActor* InActor)
```

Лямбда AST · строки 258–266

```
257 Захват лямбды — [&SceneTree, World]
259 Объявляет — const FAvaSceneTreeNode* TreeNode = nullptr;
260 Цикл с условием — while (InActor && !TreeNode)
262   Записывает в TreeNode значение SceneTree.FindObjectTreeNode(InActor, World && InActor->IsIn(World) ? World : nullptr)
263   Записывает в InActor значение InActor->GetAttachParentActor()
265 Возвращает TreeNode
```

<a id="sym-841877"></a>

## UAvaTranslucentPriorityModifierShared::GetSortedComponentStates::__anona45962ad0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 270 · function

```
bool UAvaTranslucentPriorityModifierShared::GetSortedComponentStates::__anona45962ad0302(const FAvaTranslucentPriorityModifierComponentState& InComponentA, const FAvaTranslucentPriorityModifierComponentState& InComponentB)
```

Лямбда AST · строки 270–274

```
269 Захват лямбды — [&FindTreeNode, bInvertedTree]
271 Объявляет — const FAvaSceneTreeNode* SceneItemA = FindTreeNode(InComponentA.GetOwningActor());
272 Объявляет — const FAvaSceneTreeNode* SceneItemB = FindTreeNode(InComponentB.GetOwningActor());
273 Возвращает FAvaSceneTree::CompareTreeItemOrder(SceneItemB, SceneItemA) ^ bInvertedTree
```

<a id="sym-841878"></a>

## UAvaTranslucentPriorityModifierShared::SetSortPriorityOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 281 · function

```
void UAvaTranslucentPriorityModifierShared::SetSortPriorityOffset(int32 InOffset)
```

AST · строки 281–290

```
283 Если (SortPriorityOffset == InOffset)
285   Завершает вызов без значения
288 Записывает в SortPriorityOffset значение InOffset
289 Вызывает OnLevelGlobalsChangedDelegate.Broadcast()
```

<a id="sym-841879"></a>

## UAvaTranslucentPriorityModifierShared::SetSortPriorityStep

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 292 · function

```
void UAvaTranslucentPriorityModifierShared::SetSortPriorityStep(int32 InStep)
```

AST · строки 292–301

```
294 Если (SortPriorityStep == InStep)
296   Завершает вызов без значения
299 Записывает в SortPriorityStep значение InStep
300 Вызывает OnLevelGlobalsChangedDelegate.Broadcast()
```

<a id="sym-841880"></a>

## UAvaTranslucentPriorityModifierShared::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 303 · function

```
void UAvaTranslucentPriorityModifierShared::Serialize(FArchive & Ar)
```

AST · строки 303–307

```
305 Вызывает Super::Serialize(Ar)
306 Вызывает Ar.UsingCustomVersion(UE::AvaModifiers::FTranslucentPriorityModifierVersion::Guid)
```

<a id="sym-841881"></a>

## UAvaTranslucentPriorityModifierShared::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 309 · function

```
void UAvaTranslucentPriorityModifierShared::PostLoad()
```

AST с фрагментами · строки 309–342

```
311 Вызывает Super::PostLoad()
313 Объявляет — const int32 ModifierVersion = GetLinkerCustomVersion(UE::AvaModifiers::FTranslucentPriorityModifierVersion::Guid);
316 Если (ModifierVersion < UE::AvaModifiers::FTranslucentPriorityModifierVersion::UpgradeFromWeak)
318   Объявляет — TSet<FAvaTranslucentPriorityModifierComponentState> OldComponentStates = MoveTemp(ComponentStates);
319   Вызывает ComponentStates.Empty(OldComponentStates.Num())
321   Перебор — for (FAvaTranslucentPriorityModifierComponentState& ComponentState : OldComponentStates)
323     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ComponentState.PrimitiveComponent = ComponentState.PrimitiveComponentWeak.Get();
325     Записывает в ComponentState.Modifier значение ComponentState.ModifierWeak.Get()
326     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ComponentState.PrimitiveComponent)
329     Вызывает ComponentStates.Emplace(MoveTemp(ComponentState))
335 Цикл — for (TSet<FAvaTranslucentPriorityModifierComponentState>::TIterator It(ComponentStates); It; ++It)
337   Если (!It->PrimitiveComponent)
339     Вызывает It.RemoveCurrent()
```

<a id="sym-841882"></a>

## FAvaTranslucentPriorityModifierComponentState::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 344 · function

```
void FAvaTranslucentPriorityModifierComponentState::Save()
```

AST · строки 344–350

```
346 Если (PrimitiveComponent)
348   Записывает в SortPriority значение PrimitiveComponent->TranslucencySortPriority
```

<a id="sym-841883"></a>

## FAvaTranslucentPriorityModifierComponentState::Restore

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 352 · function

```
void FAvaTranslucentPriorityModifierComponentState::Restore() const
```

AST · строки 352–359

```
354 Если (PrimitiveComponent)
356   Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::TranslucencyPriority);
357   Вызывает PrimitiveComponent->SetTranslucentSortPriority(SortPriority)
```

<a id="sym-841884"></a>

## FAvaTranslucentPriorityModifierComponentState::GetOwningActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 361 · function

```
AActor * FAvaTranslucentPriorityModifierComponentState::GetOwningActor() const
```

AST · строки 361–369

```
363 Если (PrimitiveComponent)
365   Возвращает PrimitiveComponent->GetOwner()
368 Возвращает nullptr
```

<a id="sym-841885"></a>

## FAvaTranslucentPriorityModifierComponentState::GetComponentLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Shared/AvaTranslucentPriorityModifierShared.cpp, строка 371 · function

```
FVector FAvaTranslucentPriorityModifierComponentState::GetComponentLocation() const
```

AST · строки 371–379

```
373 Если (PrimitiveComponent)
375   Возвращает PrimitiveComponent->GetComponentLocation()
378 Возвращает FVector::ZeroVector
```

<a id="sym-841886"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAlignBetween.spec.cpp, строка 31 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersAlignBetween)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841887"></a>

## AvalancheModifiersAlignBetween::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAlignBetween.spec.cpp, строка 33 · function

```
void AvalancheModifiersAlignBetween::Define()
```

AST · строки 33–94

```
35 Вызывает BeforeEach([this] { TestUtils->Init(); // Spawn actors ModifiedMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(-150, 0, 150))); ReferenceOneMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(0, 0, 0))); ReferenceTwoMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(100, 100, 100))); // Store intial actors' locations InitialModifiedActorLocation = ModifiedMeshActor->GetActorTransform().GetLocation(); InitialReferenceOneMeshActorLocation = ReferenceOneMeshActor->GetActorTransform().GetLocation(); InitialReferenceTwoMeshActorLocation = ReferenceTwoMeshActor->GetActorTransform().GetLocation(); ExpectedModifiedActorLocation = FVector(InitialReferenceTwoMeshActorLocation.X * WeightIndex, InitialReferenceTwoMeshActorLocation.Y * WeightIndex, InitialReferenceTwoMeshActorLocation.Z * WeightIndex); // Set up modifier const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get(); const FName ModifierName = ModifierTestUtils->GetModifierName(UActorModifierAlignBetweenModifier::StaticClass()); FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierName); UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ModifiedMeshActor); AlignBetweenModifier = Cast<UActorModifierAlignBetweenModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp)); check(AlignBetweenModifier); // Set up the modifier FActorModifierAlignBetweenWeightedActor ReferenceOneActor = FActorModifierAlignBetweenWeightedActor(ReferenceOneMeshActor); ReferenceOneActor.bEnabled = true; ReferenceOneActor.Weight = ReferenceOneWeight; FActorModifierAlignBetweenWeightedActor ReferenceTwoActor = FActorModifierAlignBetweenWeightedActor(ReferenceTwoMeshActor); ReferenceTwoActor.bEnabled = true; ReferenceTwoActor.Weight = ReferenceTwoWeight; TSet<FActorModifierAlignBetweenWeightedActor> ReferenceActors = { ReferenceOneActor, ReferenceTwoActor }; AlignBetweenModifier->SetReferenceActors(ReferenceActors); })
74 Вызывает AfterEach([this] { TestUtils->Destroy(); })
79 Вызывает Describe("When Align Between modifier is applied to an actor", [this] { It("Should align Modified actor between two Reference actors accordingly", [this] { FVector ActualModifiedActorLocation = ModifiedMeshActor->GetActorTransform().GetLocation(); TestNotEqual("Modified actor changed location", InitialModifiedActorLocation, ActualModifiedActorLocation); TestEqual("Modified actor is located according to modifier settings", ExpectedModifiedActorLocation, ActualModifiedActorLocation); TestEqual("ReferenceOne actor location is not effected", InitialReferenceOneMeshActorLocation, ReferenceOneMeshActor->GetActorTransform().GetLocation()); TestEqual("ReferenceTwo actor location is not effected", InitialReferenceTwoMeshActorLocation, ReferenceTwoMeshActor->GetActorTransform().GetLocation()); }); })
```

<a id="sym-841888"></a>

## AvalancheModifiersAlignBetween::Define::__anon2da3da9e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAlignBetween.spec.cpp, строка 36 · function

```
AvalancheModifiersAlignBetween::Define::__anon2da3da9e0102
```

Лямбда AST · строки 36–72

```
35 Захват лямбды — [this]
37 Вызывает TestUtils->Init()
40 Записывает в ModifiedMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(-150, 0, 150)))
41 Записывает в ReferenceOneMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(0, 0, 0)))
42 Записывает в ReferenceTwoMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(100, 100, 100)))
45 Записывает в InitialModifiedActorLocation значение ModifiedMeshActor->GetActorTransform().GetLocation()
46 Записывает в InitialReferenceOneMeshActorLocation значение ReferenceOneMeshActor->GetActorTransform().GetLocation()
47 Записывает в InitialReferenceTwoMeshActorLocation значение ReferenceTwoMeshActor->GetActorTransform().GetLocation()
48 Записывает в ExpectedModifiedActorLocation значение FVector(InitialReferenceTwoMeshActorLocation.X * WeightIndex, InitialReferenceTwoMeshActorLocation.Y * WeightIndex, InitialReferenceTwoMeshActorLocation.Z * WeightIndex)
53 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
54 Объявляет — const FName ModifierName = ModifierTestUtils->GetModifierName(UActorModifierAlignBetweenModifier::StaticClass());
55 Объявляет — FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierName);
56 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ModifiedMeshActor);
57 Записывает в AlignBetweenModifier значение Cast<UActorModifierAlignBetweenModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
58 Вызывает check(AlignBetweenModifier)
61 Объявляет — FActorModifierAlignBetweenWeightedActor ReferenceOneActor = FActorModifierAlignBetweenWeightedActor(ReferenceOneMeshActor);
62 Записывает в ReferenceOneActor.bEnabled значение true
63 Записывает в ReferenceOneActor.Weight значение ReferenceOneWeight
64 Объявляет — FActorModifierAlignBetweenWeightedActor ReferenceTwoActor = FActorModifierAlignBetweenWeightedActor(ReferenceTwoMeshActor);
65 Записывает в ReferenceTwoActor.bEnabled значение true
66 Записывает в ReferenceTwoActor.Weight значение ReferenceTwoWeight
67 Объявляет — TSet<FActorModifierAlignBetweenWeightedActor> ReferenceActors = { ReferenceOneActor, ReferenceTwoActor };
71 Вызывает AlignBetweenModifier->SetReferenceActors(ReferenceActors)
```

<a id="sym-841889"></a>

## AvalancheModifiersAlignBetween::Define::__anon2da3da9e0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAlignBetween.spec.cpp, строка 75 · function

```
AvalancheModifiersAlignBetween::Define::__anon2da3da9e0202
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this]
76 Вызывает TestUtils->Destroy()
```

<a id="sym-841890"></a>

## AvalancheModifiersAlignBetween::Define::__anon2da3da9e0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAlignBetween.spec.cpp, строка 80 · function

```
AvalancheModifiersAlignBetween::Define::__anon2da3da9e0302
```

Лямбда AST · строки 80–93

```
79 Захват лямбды — [this]
81 Вызывает It("Should align Modified actor between two Reference actors accordingly", [this] { FVector ActualModifiedActorLocation = ModifiedMeshActor->GetActorTransform().GetLocation(); TestNotEqual("Modified actor changed location", InitialModifiedActorLocation, ActualModifiedActorLocation); TestEqual("Modified actor is located according to modifier settings", ExpectedModifiedActorLocation, ActualModifiedActorLocation); TestEqual("ReferenceOne actor location is not effected", InitialReferenceOneMeshActorLocation, ReferenceOneMeshActor->GetActorTransform().GetLocation()); TestEqual("ReferenceTwo actor location is not effected", InitialReferenceTwoMeshActorLocation, ReferenceTwoMeshActor->GetActorTransform().GetLocation()); })
```

<a id="sym-841891"></a>

## AvalancheModifiersAlignBetween::Define::__anon2da3da9e0302::__anon2da3da9e0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAlignBetween.spec.cpp, строка 82 · function

```
AvalancheModifiersAlignBetween::Define::__anon2da3da9e0302::__anon2da3da9e0402
```

Лямбда AST · строки 82–92

```
81 Захват лямбды — [this]
83 Объявляет — FVector ActualModifiedActorLocation = ModifiedMeshActor->GetActorTransform().GetLocation();
85 Вызывает TestNotEqual("Modified actor changed location", InitialModifiedActorLocation, ActualModifiedActorLocation)
86 Вызывает TestEqual("Modified actor is located according to modifier settings", ExpectedModifiedActorLocation, ActualModifiedActorLocation)
88 Вызывает TestEqual("ReferenceOne actor location is not effected", InitialReferenceOneMeshActorLocation, ReferenceOneMeshActor->GetActorTransform().GetLocation())
90 Вызывает TestEqual("ReferenceTwo actor location is not effected", InitialReferenceTwoMeshActorLocation, ReferenceTwoMeshActor->GetActorTransform().GetLocation())
```

<a id="sym-841892"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 27 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersAutoFollowTests)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841893"></a>

## AvalancheModifiersAutoFollowTests::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 29 · function

```
void AvalancheModifiersAutoFollowTests::Define()
```

AST · строки 29–108

```
31 Вызывает BeforeEach([this] { TestUtils->Init(); DynamicMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(); ModifierSubsystem = UActorModifierCoreSubsystem::Get(); ModifierAutoFollowName = ModifierTestUtils->GetModifierName(UActorModifierAutoFollowModifier::StaticClass()); check(ModifierSubsystem); })
40 Вызывает AfterEach([this]() { DynamicMeshActor->Destroy(); TestUtils->Destroy(); })
46 Вызывает Describe("Autofollow modifier availability", [this]() { It("Should be available for Dynamic Mesh Actor", [this]() { TSet<FName> ActualModifiers = ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor); TestTrue("Autofollow modifier is available for Dynamic Mesh Actor", ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor).Contains(ModifierAutoFollowName)); }); })
56 Вызывает Describe("Motion Design modifiers. Autofollow modifier application", [this]() { BeforeEach([this]() { DynamicMeshActorToFollow = TestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(-100, -100, -100))); FText OutFailReason = FText::GetEmpty(); FText* OutFailReasonPtr = &OutFailReason; ActorModifierStack = ModifierSubsystem->AddActorModifierStack(DynamicMeshActor); check(ActorModifierStack); FActorModifierCoreStackInsertOp InsertOp; InsertOp.NewModifierName = ModifierAutoFollowName; InsertOp.FailReason = OutFailReasonPtr; AutoFollowModifier = Cast<UActorModifierAutoFollowModifier>(ModifierSubsystem->InsertModifier(ActorModifierStack, InsertOp)); }); It("Should restore initial Dynamic mesh state once Autofollow modifier is disapplied", [this]() { FActorModifierCoreStackRemoveOp RemoveOp; if (ModifierSubsystem->RemoveModifiers({AutoFollowModifier}, RemoveOp)) { FTransform RestoredActorState = DynamicMeshActor->GetActorTransform(); TestEqual("Actor returned to initial location", InitialActorState.GetLocation(), RestoredActorState.GetLocation()); } else { TestTrue("Modifier wasn't removed", false); } }); It("Should be able to aply to Dynamic Mesh Actor", [this]() { TestTrue("Modifier is a stack", ActorModifierStack->IsModifierStack()); InitialActorState = DynamicMeshActor->GetActorTransform(); if (AutoFollowModifier) { TestTrue("Modifier is not a stack", !AutoFollowModifier->IsModifierStack()); FActorModifierSceneTreeActor ReferenceActor; ReferenceActor.ReferenceContainer = EActorModifierReferenceContainer::Other; ReferenceActor.ReferenceActorWeak = DynamicMeshActorToFollow; AutoFollowModifier->SetReferenceActor(ReferenceActor); FTransform NewActorState = DynamicMeshActor->GetActorTransform(); TestNotEqual("Dynamic mesh position is changed", InitialActorState.GetLocation(), NewActorState.GetLocation()); } else { TestTrue("Modifier wasn't added", false); } }); })
```

<a id="sym-841894"></a>

## AvalancheModifiersAutoFollowTests::Define::__anon2445acb50102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 32 · function

```
AvalancheModifiersAutoFollowTests::Define::__anon2445acb50102
```

Лямбда AST · строки 32–38

```
31 Захват лямбды — [this]
33 Вызывает TestUtils->Init()
34 Записывает в DynamicMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor()
35 Записывает в ModifierSubsystem значение UActorModifierCoreSubsystem::Get()
36 Записывает в ModifierAutoFollowName значение ModifierTestUtils->GetModifierName(UActorModifierAutoFollowModifier::StaticClass())
37 Вызывает check(ModifierSubsystem)
```

<a id="sym-841895"></a>

## AvalancheModifiersAutoFollowTests::Define::__anon2445acb50202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 41 · function

```
AvalancheModifiersAutoFollowTests::Define::__anon2445acb50202()
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [this]
42 Вызывает DynamicMeshActor->Destroy()
43 Вызывает TestUtils->Destroy()
```

<a id="sym-841896"></a>

## AvalancheModifiersAutoFollowTests::Define::__anon2445acb50302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 47 · function

```
AvalancheModifiersAutoFollowTests::Define::__anon2445acb50302()
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — [this]
48 Вызывает It("Should be available for Dynamic Mesh Actor", [this]() { TSet<FName> ActualModifiers = ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor); TestTrue("Autofollow modifier is available for Dynamic Mesh Actor", ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor).Contains(ModifierAutoFollowName)); })
```

<a id="sym-841897"></a>

## AvalancheModifiersAutoFollowTests::Define::__anon2445acb50302::__anon2445acb50402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 49 · function

```
AvalancheModifiersAutoFollowTests::Define::__anon2445acb50302::__anon2445acb50402()
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [this]
50 Объявляет — TSet<FName> ActualModifiers = ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor);
51 Вызывает TestTrue("Autofollow modifier is available for Dynamic Mesh Actor", ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor).Contains(ModifierAutoFollowName))
```

<a id="sym-841898"></a>

## AvalancheModifiersAutoFollowTests::Define::__anon2445acb50502

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 57 · function

```
AvalancheModifiersAutoFollowTests::Define::__anon2445acb50502()
```

Лямбда AST · строки 57–107

```
56 Захват лямбды — [this]
58 Вызывает BeforeEach([this]() { DynamicMeshActorToFollow = TestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(-100, -100, -100))); FText OutFailReason = FText::GetEmpty(); FText* OutFailReasonPtr = &OutFailReason; ActorModifierStack = ModifierSubsystem->AddActorModifierStack(DynamicMeshActor); check(ActorModifierStack); FActorModifierCoreStackInsertOp InsertOp; InsertOp.NewModifierName = ModifierAutoFollowName; InsertOp.FailReason = OutFailReasonPtr; AutoFollowModifier = Cast<UActorModifierAutoFollowModifier>(ModifierSubsystem->InsertModifier(ActorModifierStack, InsertOp)); })
72 Вызывает It("Should restore initial Dynamic mesh state once Autofollow modifier is disapplied", [this]() { FActorModifierCoreStackRemoveOp RemoveOp; if (ModifierSubsystem->RemoveModifiers({AutoFollowModifier}, RemoveOp)) { FTransform RestoredActorState = DynamicMeshActor->GetActorTransform(); TestEqual("Actor returned to initial location", InitialActorState.GetLocation(), RestoredActorState.GetLocation()); } else { TestTrue("Modifier wasn't removed", false); } })
87 Вызывает It("Should be able to aply to Dynamic Mesh Actor", [this]() { TestTrue("Modifier is a stack", ActorModifierStack->IsModifierStack()); InitialActorState = DynamicMeshActor->GetActorTransform(); if (AutoFollowModifier) { TestTrue("Modifier is not a stack", !AutoFollowModifier->IsModifierStack()); FActorModifierSceneTreeActor ReferenceActor; ReferenceActor.ReferenceContainer = EActorModifierReferenceContainer::Other; ReferenceActor.ReferenceActorWeak = DynamicMeshActorToFollow; AutoFollowModifier->SetReferenceActor(ReferenceActor); FTransform NewActorState = DynamicMeshActor->GetActorTransform(); TestNotEqual("Dynamic mesh position is changed", InitialActorState.GetLocation(), NewActorState.GetLocation()); } else { TestTrue("Modifier wasn't added", false); } })
```

<a id="sym-841899"></a>

## AvalancheModifiersAutoFollowTests::Define::__anon2445acb50502::__anon2445acb50602

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 59 · function

```
AvalancheModifiersAutoFollowTests::Define::__anon2445acb50502::__anon2445acb50602()
```

Лямбда AST · строки 59–70

```
58 Захват лямбды — [this]
60 Записывает в DynamicMeshActorToFollow значение TestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(-100, -100, -100)))
61 Объявляет — FText OutFailReason = FText::GetEmpty();
62 Объявляет — FText* OutFailReasonPtr = &OutFailReason;
63 Записывает в ActorModifierStack значение ModifierSubsystem->AddActorModifierStack(DynamicMeshActor)
64 Вызывает check(ActorModifierStack)
65 Объявляет — FActorModifierCoreStackInsertOp InsertOp;
67 Записывает в InsertOp.NewModifierName значение ModifierAutoFollowName
68 Записывает в InsertOp.FailReason значение OutFailReasonPtr
69 Записывает в AutoFollowModifier значение Cast<UActorModifierAutoFollowModifier>(ModifierSubsystem->InsertModifier(ActorModifierStack, InsertOp))
```

<a id="sym-841900"></a>

## AvalancheModifiersAutoFollowTests::Define::__anon2445acb50502::__anon2445acb50702

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 73 · function

```
AvalancheModifiersAutoFollowTests::Define::__anon2445acb50502::__anon2445acb50702()
```

Лямбда AST · строки 73–85

```
72 Захват лямбды — [this]
74 Объявляет — FActorModifierCoreStackRemoveOp RemoveOp;
75 Если (ModifierSubsystem->RemoveModifiers({AutoFollowModifier}, RemoveOp))
77   Объявляет — FTransform RestoredActorState = DynamicMeshActor->GetActorTransform();
78   Вызывает TestEqual("Actor returned to initial location", InitialActorState.GetLocation(), RestoredActorState.GetLocation())
81 Иначе
83   Вызывает TestTrue("Modifier wasn't removed", false)
```

<a id="sym-841901"></a>

## AvalancheModifiersAutoFollowTests::Define::__anon2445acb50502::__anon2445acb50802

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoFollow.spec.cpp, строка 88 · function

```
AvalancheModifiersAutoFollowTests::Define::__anon2445acb50502::__anon2445acb50802()
```

Лямбда AST · строки 88–106

```
87 Захват лямбды — [this]
89 Вызывает TestTrue("Modifier is a stack", ActorModifierStack->IsModifierStack())
90 Записывает в InitialActorState значение DynamicMeshActor->GetActorTransform()
91 Если (AutoFollowModifier)
93   Вызывает TestTrue("Modifier is not a stack", !AutoFollowModifier->IsModifierStack())
94   Объявляет — FActorModifierSceneTreeActor ReferenceActor;
95   Записывает в ReferenceActor.ReferenceContainer значение EActorModifierReferenceContainer::Other
96   Записывает в ReferenceActor.ReferenceActorWeak значение DynamicMeshActorToFollow
97   Вызывает AutoFollowModifier->SetReferenceActor(ReferenceActor)
98   Объявляет — FTransform NewActorState = DynamicMeshActor->GetActorTransform();
99   Вызывает TestNotEqual("Dynamic mesh position is changed", InitialActorState.GetLocation(), NewActorState.GetLocation())
102 Иначе
104   Вызывает TestTrue("Modifier wasn't added", false)
```

<a id="sym-841902"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoSize.spec.cpp, строка 30 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersAutoSize)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841903"></a>

## AvalancheModifiersAutoSize::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoSize.spec.cpp, строка 32 · function

```
void AvalancheModifiersAutoSize::Define()
```

AST · строки 32–80

```
34 Вызывает BeforeEach([this] { TestUtils->Init(); // Spawn actors ReferenceActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(-100, -100, -100))); ModifiedActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(100, 100, 100))); TestUtils->GenerateRectangleForDynamicMesh(ReferenceActor, 120, 70); TestUtils->GenerateRectangleForDynamicMesh(ModifiedActor, 10, 20); ActorQuery.ReferenceActorWeak = ReferenceActor; // Store initial actors data InitialReferencedActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(ReferenceActor); InitialModifiedActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(ModifiedActor); // Set up modifier stack const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get(); const FName ModifierAutoSizeName = ModifierTestUtils->GetModifierName(UAvaAutoSizeModifier::StaticClass()); FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierAutoSizeName); UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ModifiedActor); AutoSizeModifier = Cast<UAvaAutoSizeModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp)); // Set up the modifier AutoSizeModifier->SetReferenceActor(ActorQuery); })
60 Вызывает AfterEach([this] { TestUtils->Destroy(); })
65 Вызывает Describe("When AutoSise modifier is applied to a flat dynamic mesh actor", [this] { It("Should change it's size according to a reference object and the modifier settings", [this] { FBox ActualModifiedActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(ModifiedActor); FBox ActualReferenceActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(ReferenceActor); TestNotEqual("Modified actor bounds have changed", InitialModifiedActorBounds.Max, ActualModifiedActorBounds.Max); TestEqual("Modified actor has the same bounds as the reference one", ActualModifiedActorBounds.Max, ActualReferenceActorBounds.Max); TestEqual("Reference actor bounds have not changed", InitialReferencedActorBounds.Max, ActualReferenceActorBounds.Max); }); })
```

<a id="sym-841904"></a>

## AvalancheModifiersAutoSize::Define::__anonb4436edd0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoSize.spec.cpp, строка 35 · function

```
AvalancheModifiersAutoSize::Define::__anonb4436edd0102
```

Лямбда AST · строки 35–58

```
34 Захват лямбды — [this]
36 Вызывает TestUtils->Init()
39 Записывает в ReferenceActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(-100, -100, -100)))
40 Записывает в ModifiedActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector(100, 100, 100)))
41 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ReferenceActor, 120, 70)
42 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ModifiedActor, 10, 20)
43 Записывает в ActorQuery.ReferenceActorWeak значение ReferenceActor
46 Записывает в InitialReferencedActorBounds значение UE::ActorModifier::ActorUtils::GetActorBounds(ReferenceActor)
47 Записывает в InitialModifiedActorBounds значение UE::ActorModifier::ActorUtils::GetActorBounds(ModifiedActor)
50 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
51 Объявляет — const FName ModifierAutoSizeName = ModifierTestUtils->GetModifierName(UAvaAutoSizeModifier::StaticClass());
52 Объявляет — FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierAutoSizeName);
53 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ModifiedActor);
54 Записывает в AutoSizeModifier значение Cast<UAvaAutoSizeModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
57 Вызывает AutoSizeModifier->SetReferenceActor(ActorQuery)
```

<a id="sym-841905"></a>

## AvalancheModifiersAutoSize::Define::__anonb4436edd0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoSize.spec.cpp, строка 61 · function

```
AvalancheModifiersAutoSize::Define::__anonb4436edd0202
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this]
62 Вызывает TestUtils->Destroy()
```

<a id="sym-841906"></a>

## AvalancheModifiersAutoSize::Define::__anonb4436edd0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoSize.spec.cpp, строка 66 · function

```
AvalancheModifiersAutoSize::Define::__anonb4436edd0302
```

Лямбда AST · строки 66–79

```
65 Захват лямбды — [this]
67 Вызывает It("Should change it's size according to a reference object and the modifier settings", [this] { FBox ActualModifiedActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(ModifiedActor); FBox ActualReferenceActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(ReferenceActor); TestNotEqual("Modified actor bounds have changed", InitialModifiedActorBounds.Max, ActualModifiedActorBounds.Max); TestEqual("Modified actor has the same bounds as the reference one", ActualModifiedActorBounds.Max, ActualReferenceActorBounds.Max); TestEqual("Reference actor bounds have not changed", InitialReferencedActorBounds.Max, ActualReferenceActorBounds.Max); })
```

<a id="sym-841907"></a>

## AvalancheModifiersAutoSize::Define::__anonb4436edd0302::__anonb4436edd0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersAutoSize.spec.cpp, строка 68 · function

```
AvalancheModifiersAutoSize::Define::__anonb4436edd0302::__anonb4436edd0402
```

Лямбда AST · строки 68–78

```
67 Захват лямбды — [this]
69 Объявляет — FBox ActualModifiedActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(ModifiedActor);
70 Объявляет — FBox ActualReferenceActorBounds = UE::ActorModifier::ActorUtils::GetActorBounds(ReferenceActor);
72 Вызывает TestNotEqual("Modified actor bounds have changed", InitialModifiedActorBounds.Max, ActualModifiedActorBounds.Max)
74 Вызывает TestEqual("Modified actor has the same bounds as the reference one", ActualModifiedActorBounds.Max, ActualReferenceActorBounds.Max)
76 Вызывает TestEqual("Reference actor bounds have not changed", InitialReferencedActorBounds.Max, ActualReferenceActorBounds.Max)
```

<a id="sym-841908"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersCore.spec.cpp, строка 22 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersCoreTests)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841909"></a>

## AvalancheModifiersCoreTests::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersCore.spec.cpp, строка 24 · function

```
void AvalancheModifiersCoreTests::Define()
```

AST · строки 24–108

```
26 Вызывает BeforeEach([this] { TestUtils->Init(); DynamicMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(); StaticMeshActor = ModifierTestUtils->SpawnTestStaticMeshActor(); ModifierSubsystem = UActorModifierCoreSubsystem::Get(); check(ModifierSubsystem); })
35 Вызывает AfterEach([this]() { DynamicMeshActor->Destroy(); StaticMeshActor->Destroy(); TestUtils->Destroy(); })
42 Вызывает Describe("When modifiers are requested for an actor", [this]() { It("Should provide correct list of modifiers available for a Dynamic Mesh actor", [this]() { TestUtils->GenerateRectangleForDynamicMesh(DynamicMeshActor); const TSet<FName> ActualAvailableModifiers = ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor); const TSet<FName> MissingGeometryModifiers = TestData.ExpectedGeometryModifiers.Difference( ActualAvailableModifiers); const TSet<FName> MissingLayoutModifiers = TestData.ExpectedLayoutModifiersDynamicMesh.Difference( ActualAvailableModifiers); const TSet<FName> MissingRenderingModifiers = TestData.ExpectedRenderingModifiers.Difference( ActualAvailableModifiers); TestFalse("Conversion modifiers aren't included", ActualAvailableModifiers. Includes(TestData.ExpectedConversionModifiers)); if (!TestTrue("The List of Geometry modifiers is correct", MissingGeometryModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingGeometryModifiers); } if (!TestTrue("The List of Layout modifiers is correct", MissingLayoutModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers); } if (!TestTrue("The List of Rendering modifiers is correct", MissingRenderingModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingRenderingModifiers); } }); It("Should provide correct list of native modifiers for a Static Mesh actor", [this]() { const TSet<FName> ActualAvailableModifiers = ModifierSubsystem->GetAllowedModifiers(StaticMeshActor); const TSet<FName> MissingConversionModifiers = TestData.ExpectedConversionModifiers.Difference( ActualAvailableModifiers); const TSet<FName> MissingLayoutModifiers = TestData.ExpectedLayoutModifiersStaticMesh.Difference( ActualAvailableModifiers); const TSet<FName> MissingRenderingModifiers = TestData.ExpectedRenderingModifiers.Difference( ActualAvailableModifiers); TestFalse("Geometric modifiers for dynamic mesh are not included", ActualAvailableModifiers. Includes(TestData.ExpectedGeometryModifiers)); if (!TestTrue("The List of Conversion modifiers is correct", MissingConversionModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers); } if (!TestTrue("The List of Layout modifiers is correct", MissingLayoutModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers); } if (!TestTrue("The List of Rendering modifiers is correct", MissingRenderingModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingRenderingModifiers); } }); })
```

<a id="sym-841910"></a>

## AvalancheModifiersCoreTests::Define::__anon6e781b320102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersCore.spec.cpp, строка 27 · function

```
AvalancheModifiersCoreTests::Define::__anon6e781b320102
```

Лямбда AST · строки 27–33

```
26 Захват лямбды — [this]
28 Вызывает TestUtils->Init()
29 Записывает в DynamicMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor()
30 Записывает в StaticMeshActor значение ModifierTestUtils->SpawnTestStaticMeshActor()
31 Записывает в ModifierSubsystem значение UActorModifierCoreSubsystem::Get()
32 Вызывает check(ModifierSubsystem)
```

<a id="sym-841911"></a>

## AvalancheModifiersCoreTests::Define::__anon6e781b320202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersCore.spec.cpp, строка 36 · function

```
AvalancheModifiersCoreTests::Define::__anon6e781b320202()
```

Лямбда AST · строки 36–40

```
35 Захват лямбды — [this]
37 Вызывает DynamicMeshActor->Destroy()
38 Вызывает StaticMeshActor->Destroy()
39 Вызывает TestUtils->Destroy()
```

<a id="sym-841912"></a>

## AvalancheModifiersCoreTests::Define::__anon6e781b320302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersCore.spec.cpp, строка 43 · function

```
AvalancheModifiersCoreTests::Define::__anon6e781b320302()
```

Лямбда AST · строки 43–107

```
42 Захват лямбды — [this]
44 Вызывает It("Should provide correct list of modifiers available for a Dynamic Mesh actor", [this]() { TestUtils->GenerateRectangleForDynamicMesh(DynamicMeshActor); const TSet<FName> ActualAvailableModifiers = ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor); const TSet<FName> MissingGeometryModifiers = TestData.ExpectedGeometryModifiers.Difference( ActualAvailableModifiers); const TSet<FName> MissingLayoutModifiers = TestData.ExpectedLayoutModifiersDynamicMesh.Difference( ActualAvailableModifiers); const TSet<FName> MissingRenderingModifiers = TestData.ExpectedRenderingModifiers.Difference( ActualAvailableModifiers); TestFalse("Conversion modifiers aren't included", ActualAvailableModifiers. Includes(TestData.ExpectedConversionModifiers)); if (!TestTrue("The List of Geometry modifiers is correct", MissingGeometryModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingGeometryModifiers); } if (!TestTrue("The List of Layout modifiers is correct", MissingLayoutModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers); } if (!TestTrue("The List of Rendering modifiers is correct", MissingRenderingModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingRenderingModifiers); } })
77 Вызывает It("Should provide correct list of native modifiers for a Static Mesh actor", [this]() { const TSet<FName> ActualAvailableModifiers = ModifierSubsystem->GetAllowedModifiers(StaticMeshActor); const TSet<FName> MissingConversionModifiers = TestData.ExpectedConversionModifiers.Difference( ActualAvailableModifiers); const TSet<FName> MissingLayoutModifiers = TestData.ExpectedLayoutModifiersStaticMesh.Difference( ActualAvailableModifiers); const TSet<FName> MissingRenderingModifiers = TestData.ExpectedRenderingModifiers.Difference( ActualAvailableModifiers); TestFalse("Geometric modifiers for dynamic mesh are not included", ActualAvailableModifiers. Includes(TestData.ExpectedGeometryModifiers)); if (!TestTrue("The List of Conversion modifiers is correct", MissingConversionModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers); } if (!TestTrue("The List of Layout modifiers is correct", MissingLayoutModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers); } if (!TestTrue("The List of Rendering modifiers is correct", MissingRenderingModifiers.IsEmpty())) { ModifierTestUtils->LogMissingModifiers(MissingRenderingModifiers); } })
```

<a id="sym-841913"></a>

## AvalancheModifiersCoreTests::Define::__anon6e781b320302::__anon6e781b320402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersCore.spec.cpp, строка 45 · function

```
AvalancheModifiersCoreTests::Define::__anon6e781b320302::__anon6e781b320402()
```

Лямбда AST · строки 45–75

```
44 Захват лямбды — [this]
46 Вызывает TestUtils->GenerateRectangleForDynamicMesh(DynamicMeshActor)
48 Объявляет — const TSet<FName> ActualAvailableModifiers = ModifierSubsystem->GetAllowedModifiers(DynamicMeshActor);
49 Объявляет — const TSet<FName> MissingGeometryModifiers = TestData.ExpectedGeometryModifiers.Difference( ActualAvailableModifiers);
51 Объявляет — const TSet<FName> MissingLayoutModifiers = TestData.ExpectedLayoutModifiersDynamicMesh.Difference( ActualAvailableModifiers);
53 Объявляет — const TSet<FName> MissingRenderingModifiers = TestData.ExpectedRenderingModifiers.Difference( ActualAvailableModifiers);
56 Вызывает TestFalse("Conversion modifiers aren't included", ActualAvailableModifiers. Includes(TestData.ExpectedConversionModifiers))
58 Если (!TestTrue("The List of Geometry modifiers is correct", MissingGeometryModifiers.IsEmpty()))
61   Вызывает ModifierTestUtils->LogMissingModifiers(MissingGeometryModifiers)
64 Если (!TestTrue("The List of Layout modifiers is correct", MissingLayoutModifiers.IsEmpty()))
67   Вызывает ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers)
70 Если (!TestTrue("The List of Rendering modifiers is correct", MissingRenderingModifiers.IsEmpty()))
73   Вызывает ModifierTestUtils->LogMissingModifiers(MissingRenderingModifiers)
```

<a id="sym-841914"></a>

## AvalancheModifiersCoreTests::Define::__anon6e781b320302::__anon6e781b320502

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersCore.spec.cpp, строка 78 · function

```
AvalancheModifiersCoreTests::Define::__anon6e781b320302::__anon6e781b320502()
```

Лямбда AST · строки 78–106

```
77 Захват лямбды — [this]
79 Объявляет — const TSet<FName> ActualAvailableModifiers = ModifierSubsystem->GetAllowedModifiers(StaticMeshActor);
80 Объявляет — const TSet<FName> MissingConversionModifiers = TestData.ExpectedConversionModifiers.Difference( ActualAvailableModifiers);
82 Объявляет — const TSet<FName> MissingLayoutModifiers = TestData.ExpectedLayoutModifiersStaticMesh.Difference( ActualAvailableModifiers);
84 Объявляет — const TSet<FName> MissingRenderingModifiers = TestData.ExpectedRenderingModifiers.Difference( ActualAvailableModifiers);
87 Вызывает TestFalse("Geometric modifiers for dynamic mesh are not included", ActualAvailableModifiers. Includes(TestData.ExpectedGeometryModifiers))
89 Если (!TestTrue("The List of Conversion modifiers is correct", MissingConversionModifiers.IsEmpty()))
92   Вызывает ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers)
95 Если (!TestTrue("The List of Layout modifiers is correct", MissingLayoutModifiers.IsEmpty()))
98   Вызывает ModifierTestUtils->LogMissingModifiers(MissingLayoutModifiers)
101 Если (!TestTrue("The List of Rendering modifiers is correct", MissingRenderingModifiers.IsEmpty()))
104   Вызывает ModifierTestUtils->LogMissingModifiers(MissingRenderingModifiers)
```

<a id="sym-841915"></a>

## TestActorsLocationChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersGridArrange.spec.cpp, строка 33 · function

```
void TestActorsLocationChanged(AActor * InActor,FTransform InInitialTransform,FVector InExpectedLocation)
```

AST · строки 33–46

```
35 Если (!TestNotEqual((TEXT("Child %s Actor's position is changed"), *InActor->GetActorNameOrLabel()), InInitialTransform.GetLocation(), InActor->GetActorTransform().GetLocation()))
39   Вызывает TestUtils->LogActorLocation(InActor)
41 Иначе
43   Вызывает TestEqual((TEXT("Child %s was located as expected"), *InActor->GetActorNameOrLabel()), InActor->GetActorTransform().GetLocation(), InExpectedLocation)
```

<a id="sym-841916"></a>

## TestActorsLocationNotChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersGridArrange.spec.cpp, строка 48 · function

```
void TestActorsLocationNotChanged(AActor * InActor,FTransform InInitialTransform)
```

AST · строки 48–56

```
50 Если (!TestEqual((TEXT("Child %s Actor's position is changed"), *InActor->GetActorNameOrLabel()), InInitialTransform.GetLocation(), InActor->GetActorTransform().GetLocation()))
54   Вызывает TestUtils->LogActorLocation(InActor)
```

<a id="sym-841917"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersGridArrange.spec.cpp, строка 58 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersGridArrange)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841918"></a>

## AvalancheModifiersGridArrange::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersGridArrange.spec.cpp, строка 60 · function

```
void AvalancheModifiersGridArrange::Define()
```

AST · строки 60–127

```
62 Вызывает BeforeEach([this] { TestUtils->Init(); // Spawn actors ParentMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(); ChildOneMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(); ChildTwoMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(); ChildThreeMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(); ChildFourMeshActor = ModifierTestUtils->SpawnTestDynamicMeshActor(); TestUtils->GenerateRectangleForDynamicMesh(ParentMeshActor); TestUtils->GenerateRectangleForDynamicMesh(ChildOneMeshActor); TestUtils->GenerateRectangleForDynamicMesh(ChildTwoMeshActor); TestUtils->GenerateRectangleForDynamicMesh(ChildThreeMeshActor); TestUtils->GenerateRectangleForDynamicMesh(ChildFourMeshActor); // Attach Child actors to a Parent one ChildOneMeshActor->AttachToActor(ParentMeshActor, FAttachmentTransformRules::KeepRelativeTransform); ChildTwoMeshActor->AttachToActor(ParentMeshActor, FAttachmentTransformRules::KeepRelativeTransform); ChildThreeMeshActor->AttachToActor(ParentMeshActor, FAttachmentTransformRules::KeepRelativeTransform); ChildFourMeshActor->AttachToActor(ParentMeshActor, FAttachmentTransformRules::KeepRelativeTransform); // Store initial objects transform data InitialParentActorState = ParentMeshActor->GetActorTransform(); InitialChildOneActorState = ChildOneMeshActor->GetActorTransform(); InitialChildTwoActorState = ChildTwoMeshActor->GetActorTransform(); InitialChildThreeActorState = ChildThreeMeshActor->GetActorTransform(); InitialChildFourActorState = ChildFourMeshActor->GetActorTransform(); // Set up modifier const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get(); const FName ModifierGridArrangeName = ModifierTestUtils->GetModifierName(UActorModifierGridArrangeModifier::StaticClass()); FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierGridArrangeName); UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ParentMeshActor); GridArrangeModifier = Cast<UActorModifierGridArrangeModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp)); })
100 Вызывает AfterEach([this] { TestUtils->Destroy(); })
105 Вызывает Describe("When Grid Arrange modifier is applied to a parent mesh actor", [this] { It("Should align all child actors according to Grid Arrange settings", [this] { // Set up the modifier GridCount = FIntPoint(3, 2); GridSpread = FVector2d(200.f, 150.f); GridArrangeModifier->SetCount(GridCount); GridArrangeModifier->SetSpread(GridSpread); // Add expectations const FVector ExpectedChildOneLocation = FVector(0, 0, -1 * GridSpread.Y); const FVector ExpectedChildTwoLocation = FVector(0, 2 * GridSpread.X, 0); const FVector ExpectedChildThreeLocation = FVector(0, 1 * GridSpread.X, 0); TestActorsLocationChanged(ChildOneMeshActor, InitialChildOneActorState, ExpectedChildOneLocation); TestActorsLocationChanged(ChildTwoMeshActor, InitialChildTwoActorState, ExpectedChildTwoLocation); TestActorsLocationChanged(ChildThreeMeshActor, InitialChildThreeActorState, ExpectedChildThreeLocation); TestActorsLocationNotChanged(ChildFourMeshActor, InitialChildFourActorState); TestActorsLocationNotChanged(ParentMeshActor, InitialParentActorState); }); })
```

<a id="sym-841919"></a>

## AvalancheModifiersGridArrange::Define::__anon8e0db5cf0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersGridArrange.spec.cpp, строка 63 · function

```
AvalancheModifiersGridArrange::Define::__anon8e0db5cf0102
```

Лямбда AST · строки 63–98

```
62 Захват лямбды — [this]
64 Вызывает TestUtils->Init()
67 Записывает в ParentMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor()
68 Записывает в ChildOneMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor()
69 Записывает в ChildTwoMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor()
70 Записывает в ChildThreeMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor()
71 Записывает в ChildFourMeshActor значение ModifierTestUtils->SpawnTestDynamicMeshActor()
73 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ParentMeshActor)
74 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ChildOneMeshActor)
75 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ChildTwoMeshActor)
76 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ChildThreeMeshActor)
77 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ChildFourMeshActor)
80 Вызывает ChildOneMeshActor->AttachToActor(ParentMeshActor, FAttachmentTransformRules::KeepRelativeTransform)
81 Вызывает ChildTwoMeshActor->AttachToActor(ParentMeshActor, FAttachmentTransformRules::KeepRelativeTransform)
82 Вызывает ChildThreeMeshActor->AttachToActor(ParentMeshActor, FAttachmentTransformRules::KeepRelativeTransform)
83 Вызывает ChildFourMeshActor->AttachToActor(ParentMeshActor, FAttachmentTransformRules::KeepRelativeTransform)
86 Записывает в InitialParentActorState значение ParentMeshActor->GetActorTransform()
87 Записывает в InitialChildOneActorState значение ChildOneMeshActor->GetActorTransform()
88 Записывает в InitialChildTwoActorState значение ChildTwoMeshActor->GetActorTransform()
89 Записывает в InitialChildThreeActorState значение ChildThreeMeshActor->GetActorTransform()
90 Записывает в InitialChildFourActorState значение ChildFourMeshActor->GetActorTransform()
93 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
94 Объявляет — const FName ModifierGridArrangeName = ModifierTestUtils->GetModifierName(UActorModifierGridArrangeModifier::StaticClass());
95 Объявляет — FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierGridArrangeName);
96 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ParentMeshActor);
97 Записывает в GridArrangeModifier значение Cast<UActorModifierGridArrangeModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
```

<a id="sym-841920"></a>

## AvalancheModifiersGridArrange::Define::__anon8e0db5cf0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersGridArrange.spec.cpp, строка 101 · function

```
AvalancheModifiersGridArrange::Define::__anon8e0db5cf0202
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [this]
102 Вызывает TestUtils->Destroy()
```

<a id="sym-841921"></a>

## AvalancheModifiersGridArrange::Define::__anon8e0db5cf0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersGridArrange.spec.cpp, строка 106 · function

```
AvalancheModifiersGridArrange::Define::__anon8e0db5cf0302
```

Лямбда AST · строки 106–126

```
105 Захват лямбды — [this]
107 Вызывает It("Should align all child actors according to Grid Arrange settings", [this] { // Set up the modifier GridCount = FIntPoint(3, 2); GridSpread = FVector2d(200.f, 150.f); GridArrangeModifier->SetCount(GridCount); GridArrangeModifier->SetSpread(GridSpread); // Add expectations const FVector ExpectedChildOneLocation = FVector(0, 0, -1 * GridSpread.Y); const FVector ExpectedChildTwoLocation = FVector(0, 2 * GridSpread.X, 0); const FVector ExpectedChildThreeLocation = FVector(0, 1 * GridSpread.X, 0); TestActorsLocationChanged(ChildOneMeshActor, InitialChildOneActorState, ExpectedChildOneLocation); TestActorsLocationChanged(ChildTwoMeshActor, InitialChildTwoActorState, ExpectedChildTwoLocation); TestActorsLocationChanged(ChildThreeMeshActor, InitialChildThreeActorState, ExpectedChildThreeLocation); TestActorsLocationNotChanged(ChildFourMeshActor, InitialChildFourActorState); TestActorsLocationNotChanged(ParentMeshActor, InitialParentActorState); })
```

<a id="sym-841922"></a>

## AvalancheModifiersGridArrange::Define::__anon8e0db5cf0302::__anon8e0db5cf0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersGridArrange.spec.cpp, строка 108 · function

```
AvalancheModifiersGridArrange::Define::__anon8e0db5cf0302::__anon8e0db5cf0402
```

Лямбда AST · строки 108–125

```
107 Захват лямбды — [this]
110 Записывает в GridCount значение FIntPoint(3, 2)
111 Записывает в GridSpread значение FVector2d(200.f, 150.f)
112 Вызывает GridArrangeModifier->SetCount(GridCount)
113 Вызывает GridArrangeModifier->SetSpread(GridSpread)
116 Объявляет — const FVector ExpectedChildOneLocation = FVector(0, 0, -1 * GridSpread.Y);
117 Объявляет — const FVector ExpectedChildTwoLocation = FVector(0, 2 * GridSpread.X, 0);
118 Объявляет — const FVector ExpectedChildThreeLocation = FVector(0, 1 * GridSpread.X, 0);
120 Вызывает TestActorsLocationChanged(ChildOneMeshActor, InitialChildOneActorState, ExpectedChildOneLocation)
121 Вызывает TestActorsLocationChanged(ChildTwoMeshActor, InitialChildTwoActorState, ExpectedChildTwoLocation)
122 Вызывает TestActorsLocationChanged(ChildThreeMeshActor, InitialChildThreeActorState, ExpectedChildThreeLocation)
123 Вызывает TestActorsLocationNotChanged(ChildFourMeshActor, InitialChildFourActorState)
124 Вызывает TestActorsLocationNotChanged(ParentMeshActor, InitialParentActorState)
```

<a id="sym-841923"></a>

## TestActorsLocationChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersJustify.spec.cpp, строка 32 · function

```
void TestActorsLocationChanged(FVector InInitialActorLocation,FVector CurrentActorLocation,bool LocationChanged=true)
```

AST · строки 32–49

```
35 Если (LocationChanged)
37   Вызывает TestNotEqual("Vertical value is changed", CurrentActorLocation.Z, InInitialActorLocation.Z)
39   Вызывает TestNotEqual("Horizontal value is changed", CurrentActorLocation.Y, InInitialActorLocation.Y)
40   Вызывает TestNotEqual("Depth value is changed", CurrentActorLocation.X, InInitialActorLocation.X)
42 Иначе
44   Вызывает TestEqual("Vertical value is not changed", CurrentActorLocation.Z, InInitialActorLocation.Z)
46   Вызывает TestEqual("Horizontal value is not changed", CurrentActorLocation.Y, InInitialActorLocation.Y)
47   Вызывает TestEqual("Depth value is not changed", CurrentActorLocation.X, InInitialActorLocation.X)
```

<a id="sym-841924"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersJustify.spec.cpp, строка 51 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersJustify)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841925"></a>

## AvalancheModifiersJustify::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersJustify.spec.cpp, строка 53 · function

```
void AvalancheModifiersJustify::Define()
```

AST · строки 53–141

```
55 Вызывает BeforeEach([this] { TestUtils->Init(); // Spawn actors ParentActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector::ZeroVector)); ChildOneActor = ModifierTestUtils->SpawnTestDynamicMeshActor( FTransform(FVector(StepBetweenActors, StepBetweenActors, StepBetweenActors))); ChildTwoActor = ModifierTestUtils->SpawnTestDynamicMeshActor( FTransform(FVector(2 * StepBetweenActors, 2 * StepBetweenActors, 2 * StepBetweenActors))); ChildThreeActor = ModifierTestUtils->SpawnTestDynamicMeshActor( FTransform(FVector(3 * StepBetweenActors, 3 * StepBetweenActors, 3 * StepBetweenActors))); TestUtils->GenerateRectangleForDynamicMesh(ChildOneActor, SquareSideSize, SquareSideSize); TestUtils->GenerateRectangleForDynamicMesh(ChildTwoActor, SquareSideSize, SquareSideSize); TestUtils->GenerateRectangleForDynamicMesh(ChildThreeActor, SquareSideSize, SquareSideSize); // Attach Child actors to a Parent one ChildOneActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepRelativeTransform); ChildTwoActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepRelativeTransform); ChildThreeActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepRelativeTransform); // Store initial objects data InitialParentLocation = ParentActor->GetActorTransform().GetLocation(); InitialChilOneLocation = ChildOneActor->GetActorTransform().GetLocation(); InitialChildTwoLocation = ChildTwoActor->GetActorTransform().GetLocation(); InitialChildThreeLocation = ChildThreeActor->GetActorTransform().GetLocation(); // Set up modifier const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get(); const FName ModifierJustifyName = ModifierTestUtils->GetModifierName(UActorModifierJustifyModifier::StaticClass()); FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierJustifyName); UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ParentActor); JustifyModifier = Cast<UActorModifierJustifyModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp)); JustifyModifier->SetHorizontalAlignment(EActorModifierJustifyHorizontal::Right); JustifyModifier->SetVerticalAlignment(EActorModifierJustifyVertical::Bottom); JustifyModifier->SetDepthAlignment(EActorModifierJustifyDepth::Center); JustifyModifier->SetDepthAnchor(AnchorValue); })
95 Вызывает AfterEach([this] { TestUtils->Destroy(); })
100 Вызывает Describe("When Justify modifier is applied to a parent actor with a group of actors under it", [this] { It("Should adjust child actors according to the modifier settings", [this] { const FVector CurrentParentLocation = ParentActor->GetActorTransform().GetLocation(); const FVector CurrentChildOneLocation = ChildOneActor->GetActorTransform().GetLocation(); const FVector CurrentChildTwoLocation = ChildTwoActor->GetActorTransform().GetLocation(); const FVector CurrentChildThreeLocation = ChildThreeActor->GetActorTransform().GetLocation(); // Child locations are changed TestActorsLocationChanged(InitialParentLocation, CurrentParentLocation, false); TestActorsLocationChanged(InitialChilOneLocation, CurrentChildOneLocation); TestActorsLocationChanged(InitialChildTwoLocation, CurrentChildTwoLocation); TestActorsLocationChanged(InitialChildThreeLocation, CurrentChildThreeLocation); // Child actors aligned correctly horizontally Right. Distance between actors is respected TestEqual("Child one aligned correctly horisontally", CurrentChildOneLocation.Y, InitialParentLocation.Y - SquareSideSize - 2 * StepBetweenActors); TestEqual("Child two aligned correctly horisontally", CurrentChildTwoLocation.Y, InitialParentLocation.Y - SquareSideSize - 1 * StepBetweenActors); TestEqual("Child three aligned correctly horisontally", CurrentChildThreeLocation.Y, InitialParentLocation.Y - SquareSideSize); // Child actors aligned correctly vertically Bottom. Distance between actors is respected TestEqual("Child one aligned correctly vertically", CurrentChildOneLocation.Z, InitialParentLocation.Z); TestEqual("Child two aligned correctly vertically", CurrentChildTwoLocation.Z, InitialParentLocation.Z + StepBetweenActors); TestEqual("Child three aligned correctly vertically", CurrentChildThreeLocation.Z, InitialParentLocation.Z + 2 * StepBetweenActors); // Child actors aligned correctly in depth Center with anchor. Distance between actors is respected TestEqual("Child one aligned correctly in depth", CurrentChildOneLocation.X, InitialParentLocation.X + AnchorValue - StepBetweenActors); TestEqual("Child two aligned correctly in depth", CurrentChildTwoLocation.X, InitialParentLocation.X + AnchorValue); TestEqual("Child three aligned correctly in depth", CurrentChildThreeLocation.X, InitialParentLocation.X + AnchorValue + StepBetweenActors); }); })
```

<a id="sym-841926"></a>

## AvalancheModifiersJustify::Define::__anond595bb570102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersJustify.spec.cpp, строка 56 · function

```
AvalancheModifiersJustify::Define::__anond595bb570102
```

Лямбда AST · строки 56–93

```
55 Захват лямбды — [this]
57 Вызывает TestUtils->Init()
60 Записывает в ParentActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector::ZeroVector))
61 Записывает в ChildOneActor значение ModifierTestUtils->SpawnTestDynamicMeshActor( FTransform(FVector(StepBetweenActors, StepBetweenActors, StepBetweenActors)))
63 Записывает в ChildTwoActor значение ModifierTestUtils->SpawnTestDynamicMeshActor( FTransform(FVector(2 * StepBetweenActors, 2 * StepBetweenActors, 2 * StepBetweenActors)))
65 Записывает в ChildThreeActor значение ModifierTestUtils->SpawnTestDynamicMeshActor( FTransform(FVector(3 * StepBetweenActors, 3 * StepBetweenActors, 3 * StepBetweenActors)))
68 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ChildOneActor, SquareSideSize, SquareSideSize)
69 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ChildTwoActor, SquareSideSize, SquareSideSize)
70 Вызывает TestUtils->GenerateRectangleForDynamicMesh(ChildThreeActor, SquareSideSize, SquareSideSize)
73 Вызывает ChildOneActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepRelativeTransform)
74 Вызывает ChildTwoActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepRelativeTransform)
75 Вызывает ChildThreeActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepRelativeTransform)
78 Записывает в InitialParentLocation значение ParentActor->GetActorTransform().GetLocation()
79 Записывает в InitialChilOneLocation значение ChildOneActor->GetActorTransform().GetLocation()
80 Записывает в InitialChildTwoLocation значение ChildTwoActor->GetActorTransform().GetLocation()
81 Записывает в InitialChildThreeLocation значение ChildThreeActor->GetActorTransform().GetLocation()
84 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
85 Объявляет — const FName ModifierJustifyName = ModifierTestUtils->GetModifierName(UActorModifierJustifyModifier::StaticClass());
86 Объявляет — FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierJustifyName);
87 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ParentActor);
88 Записывает в JustifyModifier значение Cast<UActorModifierJustifyModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
89 Вызывает JustifyModifier->SetHorizontalAlignment(EActorModifierJustifyHorizontal::Right)
90 Вызывает JustifyModifier->SetVerticalAlignment(EActorModifierJustifyVertical::Bottom)
91 Вызывает JustifyModifier->SetDepthAlignment(EActorModifierJustifyDepth::Center)
92 Вызывает JustifyModifier->SetDepthAnchor(AnchorValue)
```

<a id="sym-841927"></a>

## AvalancheModifiersJustify::Define::__anond595bb570202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersJustify.spec.cpp, строка 96 · function

```
AvalancheModifiersJustify::Define::__anond595bb570202
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [this]
97 Вызывает TestUtils->Destroy()
```

<a id="sym-841928"></a>

## AvalancheModifiersJustify::Define::__anond595bb570302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersJustify.spec.cpp, строка 101 · function

```
AvalancheModifiersJustify::Define::__anond595bb570302
```

Лямбда AST · строки 101–140

```
100 Захват лямбды — [this]
102 Вызывает It("Should adjust child actors according to the modifier settings", [this] { const FVector CurrentParentLocation = ParentActor->GetActorTransform().GetLocation(); const FVector CurrentChildOneLocation = ChildOneActor->GetActorTransform().GetLocation(); const FVector CurrentChildTwoLocation = ChildTwoActor->GetActorTransform().GetLocation(); const FVector CurrentChildThreeLocation = ChildThreeActor->GetActorTransform().GetLocation(); // Child locations are changed TestActorsLocationChanged(InitialParentLocation, CurrentParentLocation, false); TestActorsLocationChanged(InitialChilOneLocation, CurrentChildOneLocation); TestActorsLocationChanged(InitialChildTwoLocation, CurrentChildTwoLocation); TestActorsLocationChanged(InitialChildThreeLocation, CurrentChildThreeLocation); // Child actors aligned correctly horizontally Right. Distance between actors is respected TestEqual("Child one aligned correctly horisontally", CurrentChildOneLocation.Y, InitialParentLocation.Y - SquareSideSize - 2 * StepBetweenActors); TestEqual("Child two aligned correctly horisontally", CurrentChildTwoLocation.Y, InitialParentLocation.Y - SquareSideSize - 1 * StepBetweenActors); TestEqual("Child three aligned correctly horisontally", CurrentChildThreeLocation.Y, InitialParentLocation.Y - SquareSideSize); // Child actors aligned correctly vertically Bottom. Distance between actors is respected TestEqual("Child one aligned correctly vertically", CurrentChildOneLocation.Z, InitialParentLocation.Z); TestEqual("Child two aligned correctly vertically", CurrentChildTwoLocation.Z, InitialParentLocation.Z + StepBetweenActors); TestEqual("Child three aligned correctly vertically", CurrentChildThreeLocation.Z, InitialParentLocation.Z + 2 * StepBetweenActors); // Child actors aligned correctly in depth Center with anchor. Distance between actors is respected TestEqual("Child one aligned correctly in depth", CurrentChildOneLocation.X, InitialParentLocation.X + AnchorValue - StepBetweenActors); TestEqual("Child two aligned correctly in depth", CurrentChildTwoLocation.X, InitialParentLocation.X + AnchorValue); TestEqual("Child three aligned correctly in depth", CurrentChildThreeLocation.X, InitialParentLocation.X + AnchorValue + StepBetweenActors); })
```

<a id="sym-841929"></a>

## AvalancheModifiersJustify::Define::__anond595bb570302::__anond595bb570402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersJustify.spec.cpp, строка 103 · function

```
AvalancheModifiersJustify::Define::__anond595bb570302::__anond595bb570402
```

Лямбда AST · строки 103–139

```
102 Захват лямбды — [this]
104 Объявляет — const FVector CurrentParentLocation = ParentActor->GetActorTransform().GetLocation();
105 Объявляет — const FVector CurrentChildOneLocation = ChildOneActor->GetActorTransform().GetLocation();
106 Объявляет — const FVector CurrentChildTwoLocation = ChildTwoActor->GetActorTransform().GetLocation();
107 Объявляет — const FVector CurrentChildThreeLocation = ChildThreeActor->GetActorTransform().GetLocation();
110 Вызывает TestActorsLocationChanged(InitialParentLocation, CurrentParentLocation, false)
111 Вызывает TestActorsLocationChanged(InitialChilOneLocation, CurrentChildOneLocation)
112 Вызывает TestActorsLocationChanged(InitialChildTwoLocation, CurrentChildTwoLocation)
113 Вызывает TestActorsLocationChanged(InitialChildThreeLocation, CurrentChildThreeLocation)
117 Вызывает TestEqual("Child one aligned correctly horisontally", CurrentChildOneLocation.Y, InitialParentLocation.Y - SquareSideSize - 2 * StepBetweenActors)
119 Вызывает TestEqual("Child two aligned correctly horisontally", CurrentChildTwoLocation.Y, InitialParentLocation.Y - SquareSideSize - 1 * StepBetweenActors)
121 Вызывает TestEqual("Child three aligned correctly horisontally", CurrentChildThreeLocation.Y, InitialParentLocation.Y - SquareSideSize)
125 Вызывает TestEqual("Child one aligned correctly vertically", CurrentChildOneLocation.Z, InitialParentLocation.Z)
127 Вызывает TestEqual("Child two aligned correctly vertically", CurrentChildTwoLocation.Z, InitialParentLocation.Z + StepBetweenActors)
129 Вызывает TestEqual("Child three aligned correctly vertically", CurrentChildThreeLocation.Z, InitialParentLocation.Z + 2 * StepBetweenActors)
133 Вызывает TestEqual("Child one aligned correctly in depth", CurrentChildOneLocation.X, InitialParentLocation.X + AnchorValue - StepBetweenActors)
135 Вызывает TestEqual("Child two aligned correctly in depth", CurrentChildTwoLocation.X, InitialParentLocation.X + AnchorValue)
137 Вызывает TestEqual("Child three aligned correctly in depth", CurrentChildThreeLocation.X, InitialParentLocation.X + AnchorValue + StepBetweenActors)
```

<a id="sym-841930"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersLookAt.spec.cpp, строка 28 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersLookAt)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841931"></a>

## AvalancheModifiersLookAt::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersLookAt.spec.cpp, строка 30 · function

```
void AvalancheModifiersLookAt::Define()
```

AST · строки 30–90

```
32 Вызывает BeforeEach([this] { TestUtils->Init(); // Spawn actors ModifiedActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector( FMath::RandRange(RandomMin, RandomMax), FMath::RandRange(RandomMin, RandomMax), FMath::RandRange(RandomMin, RandomMax)))); ReferenceActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector( FMath::RandRange(RandomMin, RandomMax), FMath::RandRange(RandomMin, RandomMax), FMath::RandRange(RandomMin, RandomMax)))); // Store initial actors' state InitialModifiedState = ModifiedActor->GetActorTransform(); InitialReferenceSate = ReferenceActor->GetActorTransform(); // Set up modifier const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get(); const FName ModifierLookAtName = ModifierTestUtils->GetModifierName(UActorModifierLookAtModifier::StaticClass()); FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierLookAtName); UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ModifiedActor); LookAtModifier = Cast<UActorModifierLookAtModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp)); LookAtModifier->SetReferenceActor(FActorModifierSceneTreeActor(ReferenceActor)); })
59 Вызывает AfterEach([this] { TestUtils->Destroy(); })
64 Вызывает Describe("When LookAt modifier is applied to an actor", [this] { It("Should rotate modified actor towards the reference actor location", [this] { const FVector CurrentModifiedLocation = ModifiedActor->GetActorLocation(); const FVector CurrentReferenceLocation = ReferenceActor->GetActorLocation(); const FRotator ExpectedRotator = UKismetMathLibrary::FindLookAtRotation( CurrentModifiedLocation, CurrentReferenceLocation); TestEqual("Modified actor didn't change location", CurrentModifiedLocation, InitialModifiedState.GetLocation()); TestEqual("Reference actor didn't change location", CurrentReferenceLocation, InitialReferenceSate.GetLocation()); TestEqual("Rotator value wasn't changed for the Reference actor", ReferenceActor->GetActorRotation(), InitialReferenceSate.Rotator()); if (!TestNearlyEqual("Modified actor Rotator value is valid", ModifiedActor->GetActorRotation(), ExpectedRotator)) { UE_LOGF(LogAvaModifiersTest, Display, "Current modified location: %ls", *CurrentModifiedLocation.ToString()); UE_LOGF(LogAvaModifiersTest, Display, "Current reference  location: %ls", *CurrentReferenceLocation.ToString()); } }); })
```

<a id="sym-841932"></a>

## AvalancheModifiersLookAt::Define::__anon18529d330102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersLookAt.spec.cpp, строка 33 · function

```
AvalancheModifiersLookAt::Define::__anon18529d330102
```

Лямбда AST · строки 33–57

```
32 Захват лямбды — [this]
34 Вызывает TestUtils->Init()
37 Записывает в ModifiedActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector( FMath::RandRange(RandomMin, RandomMax), FMath::RandRange(RandomMin, RandomMax), FMath::RandRange(RandomMin, RandomMax))))
41 Записывает в ReferenceActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector( FMath::RandRange(RandomMin, RandomMax), FMath::RandRange(RandomMin, RandomMax), FMath::RandRange(RandomMin, RandomMax))))
47 Записывает в InitialModifiedState значение ModifiedActor->GetActorTransform()
48 Записывает в InitialReferenceSate значение ReferenceActor->GetActorTransform()
51 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
52 Объявляет — const FName ModifierLookAtName = ModifierTestUtils->GetModifierName(UActorModifierLookAtModifier::StaticClass());
53 Объявляет — FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierLookAtName);
54 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ModifiedActor);
55 Записывает в LookAtModifier значение Cast<UActorModifierLookAtModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
56 Вызывает LookAtModifier->SetReferenceActor(FActorModifierSceneTreeActor(ReferenceActor))
```

<a id="sym-841933"></a>

## AvalancheModifiersLookAt::Define::__anon18529d330202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersLookAt.spec.cpp, строка 60 · function

```
AvalancheModifiersLookAt::Define::__anon18529d330202
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Вызывает TestUtils->Destroy()
```

<a id="sym-841934"></a>

## AvalancheModifiersLookAt::Define::__anon18529d330302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersLookAt.spec.cpp, строка 65 · function

```
AvalancheModifiersLookAt::Define::__anon18529d330302
```

Лямбда AST · строки 65–89

```
64 Захват лямбды — [this]
66 Вызывает It("Should rotate modified actor towards the reference actor location", [this] { const FVector CurrentModifiedLocation = ModifiedActor->GetActorLocation(); const FVector CurrentReferenceLocation = ReferenceActor->GetActorLocation(); const FRotator ExpectedRotator = UKismetMathLibrary::FindLookAtRotation( CurrentModifiedLocation, CurrentReferenceLocation); TestEqual("Modified actor didn't change location", CurrentModifiedLocation, InitialModifiedState.GetLocation()); TestEqual("Reference actor didn't change location", CurrentReferenceLocation, InitialReferenceSate.GetLocation()); TestEqual("Rotator value wasn't changed for the Reference actor", ReferenceActor->GetActorRotation(), InitialReferenceSate.Rotator()); if (!TestNearlyEqual("Modified actor Rotator value is valid", ModifiedActor->GetActorRotation(), ExpectedRotator)) { UE_LOGF(LogAvaModifiersTest, Display, "Current modified location: %ls", *CurrentModifiedLocation.ToString()); UE_LOGF(LogAvaModifiersTest, Display, "Current reference  location: %ls", *CurrentReferenceLocation.ToString()); } })
```

<a id="sym-841935"></a>

## AvalancheModifiersLookAt::Define::__anon18529d330302::__anon18529d330402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersLookAt.spec.cpp, строка 67 · function

```
AvalancheModifiersLookAt::Define::__anon18529d330302::__anon18529d330402
```

Лямбда AST · строки 67–88

```
66 Захват лямбды — [this]
68 Объявляет — const FVector CurrentModifiedLocation = ModifiedActor->GetActorLocation();
69 Объявляет — const FVector CurrentReferenceLocation = ReferenceActor->GetActorLocation();
70 Объявляет — const FRotator ExpectedRotator = UKismetMathLibrary::FindLookAtRotation( CurrentModifiedLocation, CurrentReferenceLocation);
73 Вызывает TestEqual("Modified actor didn't change location", CurrentModifiedLocation, InitialModifiedState.GetLocation())
75 Вызывает TestEqual("Reference actor didn't change location", CurrentReferenceLocation, InitialReferenceSate.GetLocation())
77 Вызывает TestEqual("Rotator value wasn't changed for the Reference actor", ReferenceActor->GetActorRotation(), InitialReferenceSate.Rotator())
80 Если (!TestNearlyEqual("Modified actor Rotator value is valid", ModifiedActor->GetActorRotation(), ExpectedRotator))
83   Вызывает UE_LOGF(LogAvaModifiersTest, Display, "Current modified location: %ls", *CurrentModifiedLocation.ToString())
85   Вызывает UE_LOGF(LogAvaModifiersTest, Display, "Current reference  location: %ls", *CurrentReferenceLocation.ToString())
```

<a id="sym-841936"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersRadialArrange.cpp, строка 25 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersRadialArrange)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841937"></a>

## AvalancheModifiersRadialArrange::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersRadialArrange.cpp, строка 27 · function

```
void AvalancheModifiersRadialArrange::Define()
```

AST · строки 27–75

```
29 Вызывает BeforeEach([this] { TestUtils->Init(); // Spawn actors ParentActor = ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector::ZeroVector)); ChildActors = ModifierTestUtils->SpawnTestDynamicMeshActors(4, ParentActor); // Store initial actors' state InitialParentLocation = ParentActor->GetActorLocation(); // Set up modifier const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get(); const FName ModifierName = ModifierTestUtils->GetModifierName(UActorModifierRadialArrangeModifier::StaticClass()); FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierName); UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ParentActor); RadialArrangeModifier = Cast<UActorModifierRadialArrangeModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp)); InnerRadius = FMath::RandRange(-1000, 1000); RadialArrangeModifier->SetInnerRadius(InnerRadius); })
50 Вызывает AfterEach([this] { TestUtils->Destroy(); })
55 Вызывает Describe("When Radial Arrange modifier is applied to a parent actor with children", [this] { It("Should arrange child actors in a radial layout around parent actor", [this] { TArray<FVector> ExpectedChildrenLocations = { FVector(-InnerRadius, 0, 0), FVector(0, InnerRadius, 0), FVector(InnerRadius, 0, 0), FVector(0, -InnerRadius, 0) }; for (int32 i = 0; i < ChildActors.Num(); i++) { TestEqual("Child one is placed correctly", ChildActors[i]->GetActorLocation(), ExpectedChildrenLocations[i]); } TestEqual("Parent didn't change location", ParentActor->GetActorLocation(), InitialParentLocation); }); })
```

<a id="sym-841938"></a>

## AvalancheModifiersRadialArrange::Define::__anon14d4fb1d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersRadialArrange.cpp, строка 30 · function

```
AvalancheModifiersRadialArrange::Define::__anon14d4fb1d0102
```

Лямбда AST · строки 30–48

```
29 Захват лямбды — [this]
31 Вызывает TestUtils->Init()
34 Записывает в ParentActor значение ModifierTestUtils->SpawnTestDynamicMeshActor(FTransform(FVector::ZeroVector))
35 Записывает в ChildActors значение ModifierTestUtils->SpawnTestDynamicMeshActors(4, ParentActor)
38 Записывает в InitialParentLocation значение ParentActor->GetActorLocation()
41 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
42 Объявляет — const FName ModifierName = ModifierTestUtils->GetModifierName(UActorModifierRadialArrangeModifier::StaticClass());
43 Объявляет — FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierName);
44 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ParentActor);
45 Записывает в RadialArrangeModifier значение Cast<UActorModifierRadialArrangeModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
46 Записывает в InnerRadius значение FMath::RandRange(-1000, 1000)
47 Вызывает RadialArrangeModifier->SetInnerRadius(InnerRadius)
```

<a id="sym-841939"></a>

## AvalancheModifiersRadialArrange::Define::__anon14d4fb1d0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersRadialArrange.cpp, строка 51 · function

```
AvalancheModifiersRadialArrange::Define::__anon14d4fb1d0202
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [this]
52 Вызывает TestUtils->Destroy()
```

<a id="sym-841940"></a>

## AvalancheModifiersRadialArrange::Define::__anon14d4fb1d0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersRadialArrange.cpp, строка 56 · function

```
AvalancheModifiersRadialArrange::Define::__anon14d4fb1d0302
```

Лямбда AST · строки 56–74

```
55 Захват лямбды — [this]
57 Вызывает It("Should arrange child actors in a radial layout around parent actor", [this] { TArray<FVector> ExpectedChildrenLocations = { FVector(-InnerRadius, 0, 0), FVector(0, InnerRadius, 0), FVector(InnerRadius, 0, 0), FVector(0, -InnerRadius, 0) }; for (int32 i = 0; i < ChildActors.Num(); i++) { TestEqual("Child one is placed correctly", ChildActors[i]->GetActorLocation(), ExpectedChildrenLocations[i]); } TestEqual("Parent didn't change location", ParentActor->GetActorLocation(), InitialParentLocation); })
```

<a id="sym-841941"></a>

## AvalancheModifiersRadialArrange::Define::__anon14d4fb1d0302::__anon14d4fb1d0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersRadialArrange.cpp, строка 58 · function

```
AvalancheModifiersRadialArrange::Define::__anon14d4fb1d0302::__anon14d4fb1d0402
```

Лямбда AST · строки 58–73

```
57 Захват лямбды — [this]
59 Объявляет — TArray<FVector> ExpectedChildrenLocations = { FVector(-InnerRadius, 0, 0), FVector(0, InnerRadius, 0), FVector(InnerRadius, 0, 0), FVector(0, -InnerRadius, 0) };
66 Цикл — for (int32 i = 0; i < ChildActors.Num(); i++)
68   Вызывает TestEqual("Child one is placed correctly", ChildActors[i]->GetActorLocation(), ExpectedChildrenLocations[i])
72 Вызывает TestEqual("Parent didn't change location", ParentActor->GetActorLocation(), InitialParentLocation)
```

<a id="sym-841942"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersTranslucentPriority.spec.cpp, строка 22 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersTranslucentPriority)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841943"></a>

## AvalancheModifiersTranslucentPriority::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersTranslucentPriority.spec.cpp, строка 24 · function

```
void AvalancheModifiersTranslucentPriority::Define()
```

AST · строки 24–69

```
26 Вызывает BeforeEach([this] { TestUtils->Init(); do { ModifierSortPriority = FMath::RandRange(-100, 100); } while (ModifierSortPriority == 0); ModifiedActor = TestUtils->SpawnTestDynamicMeshActor(); ModifiedActor->GetComponents(ModifiedActorComponents); const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get(); const FName ModifierName = ModifierTestUtils->GetModifierName(UAvaTranslucentPriorityModifier::StaticClass()); FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierName); UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ModifiedActor); TranslucentPriorityModifier = Cast<UAvaTranslucentPriorityModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp)); TranslucentPriorityModifier->SetMode(EAvaTranslucentPriorityModifierMode::Manual); TranslucentPriorityModifier->SetSortPriorityOffset(0); TranslucentPriorityModifier->SetSortPriorityStep(0); TranslucentPriorityModifier->SetSortPriority(ModifierSortPriority); })
51 Вызывает AfterEach([this] { TestUtils->Destroy(); })
56 Вызывает Describe("When TranslucentPriority modifier is applied to an actor in manual mode", [this] { It("Should update Translucency Sort Priority value of all modified actor primitive components", [this] { for (const UPrimitiveComponent* PrimitiveComponent : ModifiedActorComponents) { const int32 CurrentTranslucencySortPriority = PrimitiveComponent->TranslucencySortPriority; TestEqual("Translucency Sort Priority is equal to Modifier Sort Priority", CurrentTranslucencySortPriority, ModifierSortPriority); } }); })
```

<a id="sym-841944"></a>

## AvalancheModifiersTranslucentPriority::Define::__anon9dda081e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersTranslucentPriority.spec.cpp, строка 27 · function

```
AvalancheModifiersTranslucentPriority::Define::__anon9dda081e0102
```

Лямбда AST · строки 27–49

```
26 Захват лямбды — [this]
28 Вызывает TestUtils->Init()
30 Тело цикла — do
32   Записывает в ModifierSortPriority значение FMath::RandRange(-100, 100)
30 Условие продолжения — (ModifierSortPriority == 0)
36 Записывает в ModifiedActor значение TestUtils->SpawnTestDynamicMeshActor()
38 Вызывает ModifiedActor->GetComponents(ModifiedActorComponents)
40 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
41 Объявляет — const FName ModifierName = ModifierTestUtils->GetModifierName(UAvaTranslucentPriorityModifier::StaticClass());
42 Объявляет — FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierName);
43 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ModifiedActor);
44 Записывает в TranslucentPriorityModifier значение Cast<UAvaTranslucentPriorityModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
45 Вызывает TranslucentPriorityModifier->SetMode(EAvaTranslucentPriorityModifierMode::Manual)
46 Вызывает TranslucentPriorityModifier->SetSortPriorityOffset(0)
47 Вызывает TranslucentPriorityModifier->SetSortPriorityStep(0)
48 Вызывает TranslucentPriorityModifier->SetSortPriority(ModifierSortPriority)
```

<a id="sym-841945"></a>

## AvalancheModifiersTranslucentPriority::Define::__anon9dda081e0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersTranslucentPriority.spec.cpp, строка 52 · function

```
AvalancheModifiersTranslucentPriority::Define::__anon9dda081e0202
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this]
53 Вызывает TestUtils->Destroy()
```

<a id="sym-841946"></a>

## AvalancheModifiersTranslucentPriority::Define::__anon9dda081e0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersTranslucentPriority.spec.cpp, строка 57 · function

```
AvalancheModifiersTranslucentPriority::Define::__anon9dda081e0302
```

Лямбда AST · строки 57–68

```
56 Захват лямбды — [this]
58 Вызывает It("Should update Translucency Sort Priority value of all modified actor primitive components", [this] { for (const UPrimitiveComponent* PrimitiveComponent : ModifiedActorComponents) { const int32 CurrentTranslucencySortPriority = PrimitiveComponent->TranslucencySortPriority; TestEqual("Translucency Sort Priority is equal to Modifier Sort Priority", CurrentTranslucencySortPriority, ModifierSortPriority); } })
```

<a id="sym-841947"></a>

## AvalancheModifiersTranslucentPriority::Define::__anon9dda081e0302::__anon9dda081e0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersTranslucentPriority.spec.cpp, строка 59 · function

```
AvalancheModifiersTranslucentPriority::Define::__anon9dda081e0302::__anon9dda081e0402
```

Лямбда AST · строки 59–67

```
58 Захват лямбды — [this]
60 Перебор — for (const UPrimitiveComponent* PrimitiveComponent : ModifiedActorComponents)
62   Объявляет — const int32 CurrentTranslucencySortPriority = PrimitiveComponent->TranslucencySortPriority;
63   Вызывает TestEqual("Translucency Sort Priority is equal to Modifier Sort Priority", CurrentTranslucencySortPriority, ModifierSortPriority)
```

<a id="sym-841948"></a>

## VerifyIfAssertionIsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersVisibility.spec.cpp, строка 25 · function

```
void VerifyIfAssertionIsValid(bool AssertionResult,int32 ForLoopIndex)
```

AST · строки 25–31

```
27 Если (!AssertionResult)
29   Вызывает UE_LOGF(LogAvaModifiersTest, Warning, "Something whent wrong for child actor index: %d", ForLoopIndex)
```

<a id="sym-841949"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersVisibility.spec.cpp, строка 33 · prototype

```
END_DEFINE_SPEC(AvalancheModifiersVisibility)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-841950"></a>

## AvalancheModifiersVisibility::Define

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersVisibility.spec.cpp, строка 35 · function

```
void AvalancheModifiersVisibility::Define()
```

AST · строки 35–98

```
37 Вызывает BeforeEach([this] { TestUtils->Init(); NumberOfChildren = FMath::RandRange(1, 20); NumberOfChildrenVisible = FMath::RandRange(1, NumberOfChildren); LastVisibleChild = NumberOfChildren - NumberOfChildrenVisible; // Spawn actors ParentActor = ModifierTestUtils->SpawnTestDynamicMeshActor(); ChildrenActors = ModifierTestUtils->SpawnTestDynamicMeshActors(NumberOfChildren, ParentActor); // Set up modifier const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get(); const FName ModifierName = ModifierTestUtils->GetModifierName(UAvaVisibilityModifier::StaticClass()); FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierName); UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ParentActor); VisibilityModifier = Cast<UAvaVisibilityModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp)); VisibilityModifier->SetIndex(NumberOfChildrenVisible - 1); })
57 Вызывает AfterEach([this] { TestUtils->Destroy(); })
62 Вызывает Describe("When Visibility modifier is applied to a parent actor with children", [this] { It("Should set visibility for a range of children according to modifier settings", [this] { VisibilityModifier->SetTreatAsRange(true); // Check visible actors for (int32 i = NumberOfChildren - 1; i >= LastVisibleChild; i--) { VerifyIfAssertionIsValid(TestTrue("The actor is visible", !ChildrenActors[i]->IsHidden()), i); } // Check hidden actors for (int32 i = LastVisibleChild - 1; i >= 0; i--) { VerifyIfAssertionIsValid(TestTrue("The actor is hidden", ChildrenActors[i]->IsHidden()), i); } }); It("Should set visibility for a single child according to modifier settings", [this] { VisibilityModifier->SetTreatAsRange(false); for (int32 i = NumberOfChildren - 1; i >= 0; i--) { if (i == LastVisibleChild) { VerifyIfAssertionIsValid(TestTrue("This actor is visible", !ChildrenActors[i]->IsHidden()), i); } else { VerifyIfAssertionIsValid(TestTrue("This actor is hidden", ChildrenActors[i]->IsHidden()), i); } } }); })
```

<a id="sym-841951"></a>

## AvalancheModifiersVisibility::Define::__anon2966ecf10102

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersVisibility.spec.cpp, строка 38 · function

```
AvalancheModifiersVisibility::Define::__anon2966ecf10102
```

Лямбда AST · строки 38–55

```
37 Захват лямбды — [this]
39 Вызывает TestUtils->Init()
40 Записывает в NumberOfChildren значение FMath::RandRange(1, 20)
41 Записывает в NumberOfChildrenVisible значение FMath::RandRange(1, NumberOfChildren)
42 Записывает в LastVisibleChild значение NumberOfChildren - NumberOfChildrenVisible
45 Записывает в ParentActor значение ModifierTestUtils->SpawnTestDynamicMeshActor()
46 Записывает в ChildrenActors значение ModifierTestUtils->SpawnTestDynamicMeshActors(NumberOfChildren, ParentActor)
49 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
50 Объявляет — const FName ModifierName = ModifierTestUtils->GetModifierName(UAvaVisibilityModifier::StaticClass());
51 Объявляет — FActorModifierCoreStackInsertOp InsertOp = ModifierTestUtils->GenerateInsertOp(ModifierName);
52 Объявляет — UActorModifierCoreStack* ModifierStack = ModifierTestUtils->GenerateModifierStackForActor(ParentActor);
53 Записывает в VisibilityModifier значение Cast<UAvaVisibilityModifier>(ModifierSubsystem->InsertModifier(ModifierStack, InsertOp))
54 Вызывает VisibilityModifier->SetIndex(NumberOfChildrenVisible - 1)
```

<a id="sym-841952"></a>

## AvalancheModifiersVisibility::Define::__anon2966ecf10202

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersVisibility.spec.cpp, строка 58 · function

```
AvalancheModifiersVisibility::Define::__anon2966ecf10202
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this]
59 Вызывает TestUtils->Destroy()
```

<a id="sym-841953"></a>

## AvalancheModifiersVisibility::Define::__anon2966ecf10302

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersVisibility.spec.cpp, строка 63 · function

```
AvalancheModifiersVisibility::Define::__anon2966ecf10302
```

Лямбда AST · строки 63–97

```
62 Захват лямбды — [this]
64 Вызывает It("Should set visibility for a range of children according to modifier settings", [this] { VisibilityModifier->SetTreatAsRange(true); // Check visible actors for (int32 i = NumberOfChildren - 1; i >= LastVisibleChild; i--) { VerifyIfAssertionIsValid(TestTrue("The actor is visible", !ChildrenActors[i]->IsHidden()), i); } // Check hidden actors for (int32 i = LastVisibleChild - 1; i >= 0; i--) { VerifyIfAssertionIsValid(TestTrue("The actor is hidden", ChildrenActors[i]->IsHidden()), i); } })
81 Вызывает It("Should set visibility for a single child according to modifier settings", [this] { VisibilityModifier->SetTreatAsRange(false); for (int32 i = NumberOfChildren - 1; i >= 0; i--) { if (i == LastVisibleChild) { VerifyIfAssertionIsValid(TestTrue("This actor is visible", !ChildrenActors[i]->IsHidden()), i); } else { VerifyIfAssertionIsValid(TestTrue("This actor is hidden", ChildrenActors[i]->IsHidden()), i); } } })
```

<a id="sym-841954"></a>

## AvalancheModifiersVisibility::Define::__anon2966ecf10302::__anon2966ecf10402

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersVisibility.spec.cpp, строка 65 · function

```
AvalancheModifiersVisibility::Define::__anon2966ecf10302::__anon2966ecf10402
```

Лямбда AST · строки 65–79

```
64 Захват лямбды — [this]
66 Вызывает VisibilityModifier->SetTreatAsRange(true)
69 Цикл — for (int32 i = NumberOfChildren - 1; i >= LastVisibleChild; i--)
71   Вызывает VerifyIfAssertionIsValid(TestTrue("The actor is visible", !ChildrenActors[i]->IsHidden()), i)
75 Цикл — for (int32 i = LastVisibleChild - 1; i >= 0; i--)
77   Вызывает VerifyIfAssertionIsValid(TestTrue("The actor is hidden", ChildrenActors[i]->IsHidden()), i)
```

<a id="sym-841955"></a>

## AvalancheModifiersVisibility::Define::__anon2966ecf10302::__anon2966ecf10502

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/AvaModifiersVisibility.spec.cpp, строка 82 · function

```
AvalancheModifiersVisibility::Define::__anon2966ecf10302::__anon2966ecf10502
```

Лямбда AST · строки 82–96

```
81 Захват лямбды — [this]
83 Вызывает VisibilityModifier->SetTreatAsRange(false)
85 Цикл — for (int32 i = NumberOfChildren - 1; i >= 0; i--)
87   Если (i == LastVisibleChild)
89     Вызывает VerifyIfAssertionIsValid(TestTrue("This actor is visible", !ChildrenActors[i]->IsHidden()), i)
91   Иначе
93     Вызывает VerifyIfAssertionIsValid(TestTrue("This actor is hidden", ChildrenActors[i]->IsHidden()), i)
```

<a id="sym-841956"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
General Motion Design Modifiers unit test log
```

<a id="sym-841957"></a>

## FAvaModifierTestUtils::FAvaModifierTestUtils

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 24 · function

```
FAvaModifierTestUtils::FAvaModifierTestUtils(TSharedPtr<FAvaTestUtils> InTestUtils)
```

AST · строки 24–27

```
25 Инициализирует — : TestUtils(InTestUtils)
26 Пустое тело функции.
```

<a id="sym-841958"></a>

## FAvaModifierTestUtils::SpawnShapeActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 29 · function

```
AAvaShapeActor * FAvaModifierTestUtils::SpawnShapeActor()
```

AST · строки 29–36

```
31 Объявляет — AAvaShapeActor* ShapeActor = TestUtils->SpawnActor<AAvaShapeActor>();
33 Вызывает UAvaShapeMeshFunctions::SetRectangle(ShapeActor, { 100, 100 }, FTransform::Identity)
35 Возвращает ShapeActor
```

<a id="sym-841959"></a>

## FAvaModifierTestUtils::SpawnTestDynamicMeshActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 38 · function

```
AAvaTestDynamicMeshActor * FAvaModifierTestUtils::SpawnTestDynamicMeshActor(FTransform InTransform)
```

AST · строки 38–46

```
40 Объявляет — AAvaTestDynamicMeshActor* Result = TestUtils->SpawnTestDynamicMeshActor(InTransform);
42 Объявляет — FAvaShapeParametricMaterial DynamicMaterial;
43 Вызывает Result->GetMeshComponent()->SetMaterial(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, DynamicMaterial.GetOrCreateMaterial(Result))
45 Возвращает Result
```

<a id="sym-841960"></a>

## FAvaModifierTestUtils::SpawnTestStaticMeshActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 48 · function

```
AAvaTestStaticMeshActor * FAvaModifierTestUtils::SpawnTestStaticMeshActor()
```

AST · строки 48–56

```
50 Объявляет — AAvaTestStaticMeshActor* Result = TestUtils->SpawnTestStaticMeshActor();
52 Объявляет — FAvaShapeParametricMaterial DynamicMaterial;
53 Вызывает Result->GetMeshComponent()->SetMaterial(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, DynamicMaterial.GetOrCreateMaterial(Result))
55 Возвращает Result
```

<a id="sym-841961"></a>

## FAvaModifierTestUtils::SpawnTestDynamicMeshActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 58 · function

```
TArray<AAvaTestDynamicMeshActor * > FAvaModifierTestUtils::SpawnTestDynamicMeshActors(int32 InNumberOfActors,AAvaTestDynamicMeshActor * InParentActor)
```

AST · строки 58–71

```
62 Объявляет — TArray<AAvaTestDynamicMeshActor*> Result = TestUtils->SpawnTestDynamicMeshActors(InNumberOfActors, InParentActor);
64 Перебор — for (AAvaTestDynamicMeshActor* Actor : Result)
66   Объявляет — FAvaShapeParametricMaterial DynamicMaterial;
67   Вызывает Actor->GetMeshComponent()->SetMaterial(UAvaShapeDynamicMeshBase::MESH_INDEX_PRIMARY, DynamicMaterial.GetOrCreateMaterial(Actor))
70 Возвращает Result
```

<a id="sym-841962"></a>

## FAvaModifierTestUtils::GetModifierName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 73 · function

```
FName FAvaModifierTestUtils::GetModifierName(TSubclassOf<UActorModifierCoreBase> InModifierClass)
```

AST · строки 73–77

```
75 Объявляет — const UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
76 Возвращает ModifierSubsystem->GetRegisteredModifierName(InModifierClass.Get())
```

<a id="sym-841963"></a>

## FAvaModifierTestUtils::GenerateModifierStackForActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 79 · function

```
UActorModifierCoreStack * FAvaModifierTestUtils::GenerateModifierStackForActor(AActor * InModifiedActor)
```

AST · строки 79–87

```
81 Объявляет — UActorModifierCoreSubsystem* ModifierSubsystem = UActorModifierCoreSubsystem::Get();
82 Вызывает check(ModifierSubsystem)
83 Объявляет — UActorModifierCoreStack* ActorModifierStack = ModifierSubsystem->AddActorModifierStack( InModifiedActor);
85 Вызывает check(ActorModifierStack)
86 Возвращает ActorModifierStack
```

<a id="sym-841964"></a>

## FAvaModifierTestUtils::GenerateInsertOp

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 89 · function

```
FActorModifierCoreStackInsertOp FAvaModifierTestUtils::GenerateInsertOp(FName InModifierName)
```

AST · строки 89–97

```
91 Объявляет — FText OutFailReason = FText::GetEmpty();
92 Объявляет — FText* OutFailReasonPtr = &OutFailReason;
93 Объявляет — FActorModifierCoreStackInsertOp InsertOp;
94 Записывает в InsertOp.NewModifierName значение InModifierName
95 Записывает в InsertOp.FailReason значение OutFailReasonPtr
96 Возвращает InsertOp
```

<a id="sym-841965"></a>

## FAvaModifierTestUtils::LogMissingModifiers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaModifiersTestUtils.cpp, строка 99 · function

```
void FAvaModifierTestUtils::LogMissingModifiers(const TSet<FName> & InMissingModifiers)
```

AST · строки 99–113

```
101 Объявляет — FString MismatchingModifiers;
103 Перебор — for (const FName& Elem : InMissingModifiers)
105   Если (MismatchingModifiers.Len() > 0)
107     Вызывает MismatchingModifiers.Append(", ")
109   Вызывает MismatchingModifiers.Append(*Elem.ToString())
112 Вызывает UE_LOGF(LogAvaModifiersTest, Warning, "List of mismatching modifiers: %ls", *MismatchingModifiers)
```

<a id="sym-841966"></a>

## FAvaTestData::FAvaTestData

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tests/Framework/AvaTestData.cpp, строка 5 · function

```
FAvaTestData::FAvaTestData()
```

AST · строки 5–60

```
7 Записывает в ExpectedConversionModifiers значение { "DynamicMeshConverter" }
12 Записывает в ExpectedGeometryModifiers значение { "Bend", "Bevel", "Boolean", "Extrude", "Mirror", "Normal", "Pattern", "PlaneCut", "Subdivide", "Taper", }
26 Записывает в ExpectedLayoutModifiersDynamicMesh значение { "AlignBetween", "AutoFollow", "AutoSize", "GlobalOpacity", "GridArrange", "Justify", "LookAt", "MaterialParameter", "RadialArrange", "TranslucentSortPriority", "Visibility" }
41 Записывает в ExpectedLayoutModifiersStaticMesh значение { "AlignBetween", "AutoFollow", "GlobalOpacity", "GridArrange", "Justify", "LookAt", "MaterialParameter", "RadialArrange", "TranslucentSortPriority", "Visibility" }
55 Записывает в ExpectedRenderingModifiers значение { "TranslucentSortPriority", "Visibility" }
```

<a id="sym-841967"></a>

## UAvaPatternModifierCircleTool::SetCirclePlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 5 · function

```
void UAvaPatternModifierCircleTool::SetCirclePlane(EAvaPatternModifierPlane InCirclePlane)
```

AST · строки 5–14

```
7 Если (CirclePlane == InCirclePlane)
9   Завершает вызов без значения
12 Записывает в CirclePlane значение InCirclePlane
13 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841968"></a>

## UAvaPatternModifierCircleTool::SetCircleRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 16 · function

```
void UAvaPatternModifierCircleTool::SetCircleRadius(float InCircleRadius)
```

AST · строки 16–25

```
18 Если (FMath::IsNearlyEqual(CircleRadius, InCircleRadius))
20   Завершает вызов без значения
23 Записывает в CircleRadius значение InCircleRadius
24 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841969"></a>

## UAvaPatternModifierCircleTool::SetCircleStartAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 27 · function

```
void UAvaPatternModifierCircleTool::SetCircleStartAngle(float InCircleStartAngle)
```

AST · строки 27–36

```
29 Если (FMath::IsNearlyEqual(CircleStartAngle, InCircleStartAngle))
31   Завершает вызов без значения
34 Записывает в CircleStartAngle значение InCircleStartAngle
35 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841970"></a>

## UAvaPatternModifierCircleTool::SetCircleFullAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 38 · function

```
void UAvaPatternModifierCircleTool::SetCircleFullAngle(float InCircleFullAngle)
```

AST · строки 38–47

```
40 Если (FMath::IsNearlyEqual(CircleFullAngle, InCircleFullAngle))
42   Завершает вызов без значения
45 Записывает в CircleFullAngle значение InCircleFullAngle
46 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841971"></a>

## UAvaPatternModifierCircleTool::SetCircleCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 49 · function

```
void UAvaPatternModifierCircleTool::SetCircleCount(int32 InCircleCount)
```

AST · строки 49–59

```
51 Записывает в InCircleCount значение FMath::Clamp(InCircleCount, 1, 10000)
52 Если (CircleCount == InCircleCount)
54   Завершает вызов без значения
57 Записывает в CircleCount значение InCircleCount
58 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841972"></a>

## UAvaPatternModifierCircleTool::SetCircleAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 61 · function

```
void UAvaPatternModifierCircleTool::SetCircleAccumulateTransform(bool bInCircleAccumulateTransform)
```

AST · строки 61–70

```
63 Если (bCircleAccumulateTransform == bInCircleAccumulateTransform)
65   Завершает вызов без значения
68 Записывает в bCircleAccumulateTransform значение bInCircleAccumulateTransform
69 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841973"></a>

## UAvaPatternModifierCircleTool::SetCircleRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 72 · function

```
void UAvaPatternModifierCircleTool::SetCircleRotation(const FRotator & InCircleRotation)
```

AST · строки 72–81

```
74 Если (CircleRotation.Equals(InCircleRotation))
76   Завершает вызов без значения
79 Записывает в CircleRotation значение InCircleRotation
80 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841974"></a>

## UAvaPatternModifierCircleTool::SetCircleScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 83 · function

```
void UAvaPatternModifierCircleTool::SetCircleScale(const FVector & InCircleScale)
```

AST · строки 83–92

```
85 Если (CircleScale.Equals(InCircleScale))
87   Завершает вызов без значения
90 Записывает в CircleScale значение InCircleScale
91 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841975"></a>

## UAvaPatternModifierCircleTool::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 95 · function

```
void UAvaPatternModifierCircleTool::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 95–123

```
97 Вызывает Super::PostEditChangeProperty(InEvent)
99 Объявляет — static const TSet<FName> CirclePropertyNames { GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, CirclePlane), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, CircleRadius), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, CircleStartAngle), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, CircleFullAngle), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, CircleCount), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, bCircleAccumulateTransform), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, CircleRotation), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, CircleScale), };
111 Объявляет — const FName MemberName = InEvent.GetMemberPropertyName();
112 Объявляет — const bool bAnyPropertyChanged = MemberName.IsNone();
114 Если (bAnyPropertyChanged || MemberName == GET_MEMBER_NAME_CHECKED(UAvaPatternModifierCircleTool, CircleCount))
116   Вызывает SetCircleCount(CircleCount)
119 Если (bAnyPropertyChanged || CirclePropertyNames.Contains(MemberName))
121   Вызывает OnToolPropertiesChanged()
```

<a id="sym-841976"></a>

## UAvaPatternModifierCircleTool::GetTransformInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 126 · function

```
TArray<FTransform> UAvaPatternModifierCircleTool::GetTransformInstances(const FBox & InOriginalBounds) const
```

AST · строки 126–167

```
128 Объявляет — TArray<FTransform> Transforms;
130 Объявляет — const int32 Count = CircleCount;
131 Объявляет — const float Radius = CircleRadius;
132 Объявляет — const float StartAngle = FMath::DegreesToRadians(CircleStartAngle);
133 Объявляет — const float FullAngle = FMath::DegreesToRadians(CircleFullAngle);
134 Объявляет — const float AngleStep = FullAngle / Count;
136 Объявляет — const FTransform BaseTransform(CircleRotation.Quaternion(), FVector::ZeroVector, CircleScale);
137 Объявляет — FTransform AccumulatedTransform = BaseTransform;
138 Цикл — for (int32 Idx = 0; Idx < CircleCount; Idx++)
140   Объявляет — const float CurrentAngle = StartAngle + Idx * AngleStep;
141   Объявляет — const float X = Radius * FMath::Cos(CurrentAngle);
142   Объявляет — const float Y = Radius * FMath::Sin(CurrentAngle);
144   Объявляет — FVector Translation = FVector::ZeroVector;
145   Если (CirclePlane == EAvaPatternModifierPlane::XY)
147     Записывает в Translation значение FVector(X, Y, 0)
149   Иначе
149     Если (CirclePlane == EAvaPatternModifierPlane::YZ)
151       Записывает в Translation значение FVector(0, X, Y)
153     Иначе
153       Если (CirclePlane == EAvaPatternModifierPlane::ZX)
155         Записывает в Translation значение FVector(X, 0, Y)
158   Вызывает Transforms.Add(FTransform(AccumulatedTransform.GetRotation(), AccumulatedTransform.GetTranslation() + Translation, AccumulatedTransform.GetScale3D()))
160   Если (bCircleAccumulateTransform)
162     Обновляет AccumulatedTransform операцией *= с BaseTransform
166 Возвращает Transforms
```

<a id="sym-841977"></a>

## UAvaPatternModifierCircleTool::GetCenterAlignmentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 169 · function

```
FVector UAvaPatternModifierCircleTool::GetCenterAlignmentAxis() const
```

AST · строки 169–172

```
171 Возвращает FVector::ZeroVector
```

<a id="sym-841978"></a>

## UAvaPatternModifierCircleTool::GetToolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierCircleTool.cpp, строка 174 · function

```
FName UAvaPatternModifierCircleTool::GetToolName() const
```

Возвращает результат TEXT с аргументами "Circle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает TEXT("Circle")
```

<a id="sym-841979"></a>

## UAvaPatternModifierGridTool::SetGridPlane

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 5 · function

```
void UAvaPatternModifierGridTool::SetGridPlane(EAvaPatternModifierPlane InGridPlane)
```

AST · строки 5–14

```
7 Если (GridPlane == InGridPlane)
9   Завершает вызов без значения
12 Записывает в GridPlane значение InGridPlane
13 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841980"></a>

## UAvaPatternModifierGridTool::SetGridAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 16 · function

```
void UAvaPatternModifierGridTool::SetGridAlignment(EAvaPatternModifierGridAlignment InGridAlignment)
```

AST · строки 16–25

```
18 Если (GridAlignment == InGridAlignment)
20   Завершает вызов без значения
23 Записывает в GridAlignment значение InGridAlignment
24 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841981"></a>

## UAvaPatternModifierGridTool::SetGridCountX

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 27 · function

```
void UAvaPatternModifierGridTool::SetGridCountX(int32 InGridCountX)
```

AST · строки 27–37

```
29 Записывает в InGridCountX значение FMath::Clamp(InGridCountX, 1, 10000)
30 Если (GridCountX == InGridCountX)
32   Завершает вызов без значения
35 Записывает в GridCountX значение InGridCountX
36 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841982"></a>

## UAvaPatternModifierGridTool::SetGridCountY

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 39 · function

```
void UAvaPatternModifierGridTool::SetGridCountY(int32 InGridCountY)
```

AST · строки 39–49

```
41 Записывает в InGridCountY значение FMath::Clamp(InGridCountY, 1, 10000)
42 Если (GridCountY == InGridCountY)
44   Завершает вызов без значения
47 Записывает в GridCountY значение InGridCountY
48 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841983"></a>

## UAvaPatternModifierGridTool::SetGridSpacingX

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 51 · function

```
void UAvaPatternModifierGridTool::SetGridSpacingX(float InGridSpacingX)
```

AST · строки 51–60

```
53 Если (FMath::IsNearlyEqual(GridSpacingX, InGridSpacingX))
55   Завершает вызов без значения
58 Записывает в GridSpacingX значение InGridSpacingX
59 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841984"></a>

## UAvaPatternModifierGridTool::SetGridSpacingY

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 62 · function

```
void UAvaPatternModifierGridTool::SetGridSpacingY(float InGridSpacingY)
```

AST · строки 62–71

```
64 Если (FMath::IsNearlyEqual(GridSpacingY, InGridSpacingY))
66   Завершает вызов без значения
69 Записывает в GridSpacingY значение InGridSpacingY
70 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841985"></a>

## UAvaPatternModifierGridTool::SetGridAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 73 · function

```
void UAvaPatternModifierGridTool::SetGridAccumulateTransform(bool bInGridAccumulateTransform)
```

AST · строки 73–82

```
75 Если (bGridAccumulateTransform == bInGridAccumulateTransform)
77   Завершает вызов без значения
80 Записывает в bGridAccumulateTransform значение bInGridAccumulateTransform
81 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841986"></a>

## UAvaPatternModifierGridTool::SetGridRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 84 · function

```
void UAvaPatternModifierGridTool::SetGridRotation(const FRotator & InGridRotation)
```

AST · строки 84–93

```
86 Если (GridRotation.Equals(InGridRotation))
88   Завершает вызов без значения
91 Записывает в GridRotation значение InGridRotation
92 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841987"></a>

## UAvaPatternModifierGridTool::SetGridScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 95 · function

```
void UAvaPatternModifierGridTool::SetGridScale(const FVector & InGridScale)
```

AST · строки 95–104

```
97 Если (GridScale.Equals(InGridScale))
99   Завершает вызов без значения
102 Записывает в GridScale значение InGridScale
103 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841988"></a>

## UAvaPatternModifierGridTool::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 107 · function

```
void UAvaPatternModifierGridTool::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 107–140

```
109 Вызывает Super::PostEditChangeProperty(InEvent)
111 Объявляет — static const TSet<FName> GridPropertyNames { GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridPlane), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridAlignment), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridCountX), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridCountY), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridSpacingX), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridSpacingY), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, bGridAccumulateTransform), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridRotation), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridScale), };
124 Объявляет — const FName MemberName = InEvent.GetMemberPropertyName();
125 Объявляет — const bool bAnyPropertyChanged = MemberName.IsNone();
127 Если (bAnyPropertyChanged || MemberName == GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridCountX))
129   Вызывает SetGridCountX(GridCountX)
131 Если (bAnyPropertyChanged || MemberName == GET_MEMBER_NAME_CHECKED(UAvaPatternModifierGridTool, GridCountY))
133   Вызывает SetGridCountY(GridCountY)
136 Если (bAnyPropertyChanged || GridPropertyNames.Contains(MemberName))
138   Вызывает OnToolPropertiesChanged()
```

<a id="sym-841989"></a>

## UAvaPatternModifierGridTool::GetTransformInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 143 · function

```
TArray<FTransform> UAvaPatternModifierGridTool::GetTransformInstances(const FBox & InOriginalBounds) const
```

AST · строки 143–199

```
145 Объявляет — TArray<FTransform> Transforms;
147 Объявляет — FVector ColAxis = (GridPlane == EAvaPatternModifierPlane::XY) ? FVector::YAxisVector : (GridPlane == EAvaPatternModifierPlane::YZ) ? FVector::ZAxisVector : FVector::XAxisVector;
151 Объявляет — FVector RowAxis = (GridPlane == EAvaPatternModifierPlane::XY) ? FVector::XAxisVector : (GridPlane == EAvaPatternModifierPlane::YZ) ? FVector::YAxisVector : FVector::ZAxisVector;
155 Если (GridAlignment == EAvaPatternModifierGridAlignment::TopLeft || GridAlignment == EAvaPatternModifierGridAlignment::TopRight)
157   Обновляет ColAxis операцией *= с -1
160 Если (GridAlignment == EAvaPatternModifierGridAlignment::BottomRight || GridAlignment == EAvaPatternModifierGridAlignment::TopRight)
162   Обновляет RowAxis операцией *= с -1
165 Объявляет — const FVector Size3D = InOriginalBounds.GetSize();
166 Объявляет — const FVector ColTranslation = ColAxis * Size3D + ColAxis * GridSpacingY;
167 Объявляет — const FVector RowTranslation = RowAxis * Size3D + RowAxis * GridSpacingX;
169 Объявляет — const FQuat GridQuat = GridRotation.Quaternion();
170 Объявляет — const FTransform BaseTransform(GridQuat, FVector::ZeroVector, GridScale);
171 Объявляет — FTransform AccumulatedTransform = BaseTransform;
172 Цикл — for (int32 Row = 0; Row < GridCountX; Row++)
174   Объявляет — FTransform RowTransform = AccumulatedTransform;
175   Цикл — for (int32 Col = 0; Col < GridCountY; Col++)
177     Вызывает Transforms.Add(RowTransform)
178     Если (bGridAccumulateTransform)
180       Обновляет RowTransform операцией *= с FTransform(GridQuat, ColTranslation, GridScale)
182     Иначе
184       Вызывает RowTransform.SetLocation(RowTransform.GetLocation() + ColTranslation)
188   Если (bGridAccumulateTransform)
190     Обновляет AccumulatedTransform операцией *= с FTransform(GridQuat, RowTranslation, GridScale)
192   Иначе
194     Вызывает AccumulatedTransform.SetLocation(AccumulatedTransform.GetLocation() + RowTranslation)
198 Возвращает Transforms
```

<a id="sym-841990"></a>

## UAvaPatternModifierGridTool::GetCenterAlignmentAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 201 · function

```
FVector UAvaPatternModifierGridTool::GetCenterAlignmentAxis() const
```

AST · строки 201–223

```
203 Объявляет — FVector CenterAxis = FVector::ZeroVector;
204 Если (GridAlignment == EAvaPatternModifierGridAlignment::Center)
206   Если (GridPlane == EAvaPatternModifierPlane::XY)
208     Записывает в CenterAxis.X значение 1
209     Записывает в CenterAxis.Y значение 1
211   Иначе
211     Если (GridPlane == EAvaPatternModifierPlane::YZ)
213       Записывает в CenterAxis.Y значение 1
214       Записывает в CenterAxis.Z значение 1
216     Иначе
216       Если (GridPlane == EAvaPatternModifierPlane::ZX)
218         Записывает в CenterAxis.X значение 1
219         Записывает в CenterAxis.Z значение 1
222 Возвращает CenterAxis
```

<a id="sym-841991"></a>

## UAvaPatternModifierGridTool::GetToolName

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierGridTool.cpp, строка 225 · function

```
FName UAvaPatternModifierGridTool::GetToolName() const
```

Возвращает результат TEXT с аргументами "Grid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает TEXT("Grid")
```

<a id="sym-841992"></a>

## UAvaPatternModifierLineTool::SetLineAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 5 · function

```
void UAvaPatternModifierLineTool::SetLineAxis(EAvaPatternModifierAxis InLineAxis)
```

AST · строки 5–14

```
7 Если (LineAxis == InLineAxis)
9   Завершает вызов без значения
12 Записывает в LineAxis значение InLineAxis
13 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841993"></a>

## UAvaPatternModifierLineTool::SetLineAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 16 · function

```
void UAvaPatternModifierLineTool::SetLineAlignment(EAvaPatternModifierLineAlignment InLineAlignment)
```

AST · строки 16–25

```
18 Если (LineAlignment == InLineAlignment)
20   Завершает вызов без значения
23 Записывает в LineAlignment значение InLineAlignment
24 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841994"></a>

## UAvaPatternModifierLineTool::SetLineCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 27 · function

```
void UAvaPatternModifierLineTool::SetLineCount(int32 InLineCount)
```

AST · строки 27–37

```
29 Записывает в InLineCount значение FMath::Clamp(InLineCount, 1, 10000)
30 Если (LineCount == InLineCount)
32   Завершает вызов без значения
35 Записывает в LineCount значение InLineCount
36 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841995"></a>

## UAvaPatternModifierLineTool::SetLineSpacing

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 39 · function

```
void UAvaPatternModifierLineTool::SetLineSpacing(float InLineSpacing)
```

AST · строки 39–48

```
41 Если (FMath::IsNearlyEqual(LineSpacing, InLineSpacing))
43   Завершает вызов без значения
46 Записывает в LineSpacing значение InLineSpacing
47 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841996"></a>

## UAvaPatternModifierLineTool::SetLineAccumulateTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 50 · function

```
void UAvaPatternModifierLineTool::SetLineAccumulateTransform(bool bInLineAccumulateTransform)
```

AST · строки 50–59

```
52 Если (bLineAccumulateTransform == bInLineAccumulateTransform)
54   Завершает вызов без значения
57 Записывает в bLineAccumulateTransform значение bInLineAccumulateTransform
58 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841997"></a>

## UAvaPatternModifierLineTool::SetLineRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 61 · function

```
void UAvaPatternModifierLineTool::SetLineRotation(const FRotator & InLineRotation)
```

AST · строки 61–70

```
63 Если (LineRotation.Equals(InLineRotation))
65   Завершает вызов без значения
68 Записывает в LineRotation значение InLineRotation
69 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841998"></a>

## UAvaPatternModifierLineTool::SetLineScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 72 · function

```
void UAvaPatternModifierLineTool::SetLineScale(const FVector & InLineScale)
```

AST · строки 72–81

```
74 Если (LineScale.Equals(InLineScale))
76   Завершает вызов без значения
79 Записывает в LineScale значение InLineScale
80 Вызывает OnToolPropertiesChanged()
```

<a id="sym-841999"></a>

## UAvaPatternModifierLineTool::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 84 · function

```
void UAvaPatternModifierLineTool::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 84–111

```
86 Вызывает Super::PostEditChangeProperty(InEvent)
88 Объявляет — static const TSet<FName> LinePropertyNames { GET_MEMBER_NAME_CHECKED(UAvaPatternModifierLineTool, LineAxis), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierLineTool, LineAlignment), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierLineTool, LineCount), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierLineTool, LineSpacing), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierLineTool, bLineAccumulateTransform), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierLineTool, LineRotation), GET_MEMBER_NAME_CHECKED(UAvaPatternModifierLineTool, LineScale), };
99 Объявляет — const FName MemberName = InEvent.GetMemberPropertyName();
100 Объявляет — const bool bAnyPropertyChanged = MemberName.IsNone();
102 Если (bAnyPropertyChanged || MemberName == GET_MEMBER_NAME_CHECKED(UAvaPatternModifierLineTool, LineCount))
104   Вызывает SetLineCount(LineCount)
107 Если (bAnyPropertyChanged || LinePropertyNames.Contains(MemberName))
109   Вызывает OnToolPropertiesChanged()
```

<a id="sym-842000"></a>

## UAvaPatternModifierLineTool::GetTransformInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/Private/Tools/AvaPatternModifierLineTool.cpp, строка 114 · function

```
TArray<FTransform> UAvaPatternModifierLineTool::GetTransformInstances(const FBox & InOriginalBounds) const
```

AST · строки 114–154

```
116 Объявляет — TArray<FTransform> Transforms;
118 Объявляет — FVector Axis = FVector::ZeroVector;
119 Выбор ветви — switch (LineAxis)
121   Ветка EAvaPatternModifierAxis::X
122     Записывает в Axis значение FVector::XAxisVector
123     Выходит из ближайшего цикла или switch — break;
124   Ветка EAvaPatternModifierAxis::Y
125     Записывает в Axis значение FVector::YAxisVector
126     Выходит из ближайшего цикла или switch — break;
127   Ветка EAvaPatternModifierAxis::Z
128     Записывает в Axis значение FVector::ZAxisVector
129     Выходит из ближайшего цикла или switch — break;
130 Операция — ;
132 Обновляет Axis операцией *= с (LineAlignment == EAvaPatternModifierLineAlignment::End ? -1 : 1)
134 Объявляет — const FVector Size3D = InOriginalBounds.GetSize();
135 Объявляет — const FVector Translation = Axis * Size3D + Axis * LineSpacing;
137 Объявляет — const FQuat LineQuat = LineRotation.Quaternion();
138 Объявляет — FTransform AccumulatedTransform(LineQuat, FVector::ZeroVector, LineScale);
139 Цикл — for (int32 Idx = 0; Idx < LineCount; Idx++)
141   Вызывает Transforms.Add(AccumulatedTransform)
143   Если (bLineAccumulateTransform)
145     Обновляет AccumulatedTransform операцией *= с FTransform(LineQuat, Translation, LineScale)
147   Иначе
149     Вызывает AccumulatedTransform.SetLocation(AccumulatedTransform.GetLocation() + Translation)
153 Возвращает Transforms
```


# Записи 324001–325000

[По модулям](README.md) · [Предыдущий том](symbols-0324.md) · [Следующий том](symbols-0326.md)

<a id="sym-324001"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 39 · function

```
void UE::SequenceNavigator::SNavigationToolTakeEntry::Construct(const FArguments & InArgs,const TSharedRef<FSequenceTakeEntry> & InTakeEntry)
```

AST · строки 39–99

```
41 Записывает в TakeEntry значение InTakeEntry
43 Записывает в TotalTakeCount значение InArgs._TotalTakeCount
44 Записывает в OnTakeEntrySelected значение InArgs._OnEntrySelected
46 Записывает в ShowTakeIndex значение InArgs._ShowTakeIndex
47 Записывает в ShowNumberedOf значение InArgs._ShowNumberedOf
49 Объявляет — const TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
51 Если (ShowTakeIndex)
53   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .ColorAndOpacity(FStyleColors::Hover) .Text(this, &SNavigationToolTakeEntry::GetTakeNumberText) ]
65 Операция — HorizontalBox->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(3.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(this, &SNavigationToolTakeEntry::GetTakeNameText) ]
75 Если (ShowNumberedOf)
77   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(3.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .ColorAndOpacity(FStyleColors::Hover) .Text(this, &SNavigationToolTakeEntry::GetTakeIndexText) ]
90 Операция — ChildSlot [ SNew(SBorder) .BorderImage(this, &SNavigationToolTakeEntry::GetBorderImage) .Padding(FMargin(2.f, 1.f, 3.f, 1.f)) [ HorizontalBox ] ]
```

<a id="sym-324002"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::GetBorderImage

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 101 · function

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolTakeEntry::GetBorderImage() const
```

AST · строки 101–104

```
103 Возвращает bHighlightForDragDrop ? FAppStyle::Get().GetBrush(TEXT("DetailsView.Highlight")) : nullptr
```

<a id="sym-324003"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeNumberText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 106 · function

```
FText UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeNumberText() const
```

AST · строки 106–114

```
108 Если (TakeEntry.IsValid())
110   Возвращает FText::Format(LOCTEXT("TakeNumberLabel", "{0}: ") , FText::AsNumber(TakeEntry->TakeNumber))
113 Возвращает FText::GetEmpty()
```

<a id="sym-324004"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 116 · function

```
FText UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeNameText() const
```

AST · строки 116–123

```
118 Если (TakeEntry.IsValid())
120   Возвращает TakeEntry->DisplayName
122 Возвращает FText::GetEmpty()
```

<a id="sym-324005"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeIndexText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 125 · function

```
FText UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeIndexText() const
```

AST · строки 125–134

```
127 Если (TakeEntry.IsValid() && TotalTakeCount.IsBound())
129   Возвращает FText::Format(LOCTEXT("TakeIndexLabel", "({0}/{1})") , FText::AsNumber(TakeEntry->TakeIndex + 1) , FText::AsNumber(TotalTakeCount.Get()))
133 Возвращает FText::GetEmpty()
```

<a id="sym-324006"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 136 · function

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 136–147

```
138 Объявляет — FReply Reply = SCompoundWidget::OnMouseButtonDown(InGeometry, InPointerEvent);
140 Если (InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
142   Объявляет — const TSharedRef<SNavigationToolTakeEntry> This = SharedThis(this);
143   Записывает в Reply значение Reply.CaptureMouse(This).DetectDrag(This, EKeys::LeftMouseButton)
146 Возвращает Reply
```

<a id="sym-324007"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 149 · function

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 149–166

```
151 Объявляет — FReply Reply = FReply::Unhandled();
153 Записывает в bHighlightForDragDrop значение false
155 Если (IsHovered() && InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
157   Записывает в Reply значение FReply::Handled()
160 Если (!Reply.GetMouseCaptor().IsValid() && HasMouseCapture())
162   Вызывает Reply.ReleaseMouseCapture()
165 Возвращает Reply
```

<a id="sym-324008"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnFocusLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 168 · function

```
void UE::SequenceNavigator::SNavigationToolTakeEntry::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 168–173

```
170 Записывает в bHighlightForDragDrop значение false
172 Вызывает SCompoundWidget::OnFocusLost(InFocusEvent)
```

<a id="sym-324009"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 175 · function

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 175–185

```
177 Если (InPointerEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
179   Вызывает FSlateApplication::Get().DismissAllMenus()
181   Возвращает FReply::Handled().BeginDragDrop(FTakeDragDropOp::New(TakeEntry))
184 Возвращает SCompoundWidget::OnDragDetected(InGeometry, InPointerEvent)
```

<a id="sym-324010"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 187 · function

```
void UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 187–195

```
189 Если (const TSharedPtr<FTakeDragDropOp> DragOp = InDragDropEvent.GetOperationAs<FTakeDragDropOp>())
191   Записывает в bHighlightForDragDrop значение true
194 Вызывает SCompoundWidget::OnDragEnter(InGeometry, InDragDropEvent)
```

<a id="sym-324011"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragLeave

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 197 · function

```
void UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

AST · строки 197–205

```
199 Если (const TSharedPtr<FTakeDragDropOp> DragOp = InDragDropEvent.GetOperationAs<FTakeDragDropOp>())
201   Записывает в bHighlightForDragDrop значение false
204 Вызывает SCompoundWidget::OnDragLeave(InDragDropEvent)
```

<a id="sym-324012"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragOver

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 207 · function

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 207–215

```
209 Если (const TSharedPtr<FTakeDragDropOp> DragOp = InDragDropEvent.GetOperationAs<FTakeDragDropOp>())
211   Записывает в bHighlightForDragDrop значение true
214 Возвращает SCompoundWidget::OnDragOver(InGeometry, InDragDropEvent)
```

<a id="sym-324013"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.cpp, строка 217 · function

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 217–230

```
219 Если (const TSharedPtr<FTakeDragDropOp> DragOp = InDragDropEvent.GetOperationAs<FTakeDragDropOp>())
221   Если (OnTakeEntrySelected.IsBound())
223     Возвращает OnTakeEntrySelected.Execute(DragOp->TakeInfo.ToSharedRef())
227 Записывает в bHighlightForDragDrop значение false
229 Возвращает SCompoundWidget::OnDrop(InGeometry, InDragDropEvent)
```

<a id="sym-324014"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 31 · prototype

```
UE::SequenceNavigator::SNavigationToolTakeEntry::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnTakeEntrySelected,const TSharedRef<FSequenceTakeEntry>)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnTakeEntrySelected,const TSharedRef<FSequenceTakeEntry>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-324015"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 33 · function

```
UE::SequenceNavigator::SNavigationToolTakeEntry::SLATE_BEGIN_ARGS(SNavigationToolTakeEntry)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-324016"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::SLATE_ATTRIBUTE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 34 · prototype

```
UE::SequenceNavigator::SNavigationToolTakeEntry::SLATE_ATTRIBUTE(int32,TotalTakeCount)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-324017"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 47 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324006)

<a id="sym-324018"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 48 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324007)

<a id="sym-324019"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnFocusLost

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 49 · prototype

```
void UE::SequenceNavigator::SNavigationToolTakeEntry::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324008)

<a id="sym-324020"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 51 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324009)

<a id="sym-324021"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 52 · prototype

```
void UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324010)

<a id="sym-324022"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragLeave

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 53 · prototype

```
void UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324011)

<a id="sym-324023"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragOver

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 54 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324012)

<a id="sym-324024"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::OnDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 55 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTakeEntry::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324013)

<a id="sym-324025"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::GetBorderImage

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 60 · prototype

```
const FSlateBrush * UE::SequenceNavigator::SNavigationToolTakeEntry::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324002)

<a id="sym-324026"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeNumberText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 62 · prototype

```
FText UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeNumberText() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324003)

<a id="sym-324027"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 63 · prototype

```
FText UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeNameText() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324004)

<a id="sym-324028"></a>

## UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeIndexText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTakeEntry.h, строка 64 · prototype

```
FText UE::SequenceNavigator::SNavigationToolTakeEntry::GetTakeIndexText() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324005)

<a id="sym-324029"></a>

## UE::SequenceNavigator::SNavigationToolTime::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 19 · function

```
void UE::SequenceNavigator::SNavigationToolTime::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

AST · строки 19–42

```
24 Вызывает check(InItem.IsValid())
25 Записывает в WeakItem значение InItem
26 Записывает в WeakView значение InView
27 Записывает в WeakRowWidget значение InRowWidget
29 Операция — ChildSlot [ SNew(SSpinBox<double>) .Justification(ETextJustify::Center) .Style(&FNavigationToolStyle::Get().GetWidgetStyle<FSpinBoxStyle>(GetStyleName())) .TypeInterface(GetNumericTypeInterface()) .Value(this, &SNavigationToolTime::GetFrameTimeValue) .OnValueChanged(this, &SNavigationToolTime::OnFrameTimeValueChanged) .OnValueCommitted(this, &SNavigationToolTime::OnFrameTimeValueCommitted) .OnBeginSliderMovement(this, &SNavigationToolTime::OnBeginSliderMovement) .OnEndSliderMovement(this, &SNavigationToolTime::OnEndSliderMovement) .Delta(this, &SNavigationToolTime::GetDisplayRateDeltaFrameCount) ]
```

<a id="sym-324030"></a>

## UE::SequenceNavigator::SNavigationToolTime::IsReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 44 · function

```
bool UE::SequenceNavigator::SNavigationToolTime::IsReadOnly() const
```

AST · строки 44–47

```
46 Возвращает bIsReadOnly
```

<a id="sym-324031"></a>

## UE::SequenceNavigator::SNavigationToolTime::SetIsReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 49 · function

```
void UE::SequenceNavigator::SNavigationToolTime::SetIsReadOnly(const bool bInIsReadOnly)
```

Выполняет присваивание bIsReadOnly из bInIsReadOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в bIsReadOnly значение bInIsReadOnly
```

<a id="sym-324032"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetStyleName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 54 · function

```
FName UE::SequenceNavigator::SNavigationToolTime::GetStyleName() const
```

Возвращает результат TEXT с аргументами "SpinBox". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TEXT("SpinBox")
```

<a id="sym-324033"></a>

## UE::SequenceNavigator::SNavigationToolTime::OnFrameTimeValueChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 59 · function

```
void UE::SequenceNavigator::SNavigationToolTime::OnFrameTimeValueChanged(const double InNewValue)
```

AST · строки 59–65

```
61 Если (!bIsReadOnly)
63   Вызывает OnFrameTimeValueCommitted(InNewValue, ETextCommit::Default)
```

<a id="sym-324034"></a>

## UE::SequenceNavigator::SNavigationToolTime::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 67 · function

```
void UE::SequenceNavigator::SNavigationToolTime::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-324035"></a>

## UE::SequenceNavigator::SNavigationToolTime::OnBeginSliderMovement

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 71 · function

```
void UE::SequenceNavigator::SNavigationToolTime::OnBeginSliderMovement()
```

AST · строки 71–77

```
73 Если (!bIsReadOnly && !UndoTransaction.IsValid())
75   Записывает в UndoTransaction значение MakeUnique<FScopedTransaction>(GetTransactionText())
```

<a id="sym-324036"></a>

## UE::SequenceNavigator::SNavigationToolTime::OnEndSliderMovement

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 79 · function

```
void UE::SequenceNavigator::SNavigationToolTime::OnEndSliderMovement(const double InNewValue)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает UndoTransaction.Reset()
```

<a id="sym-324037"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetNumericTypeInterface

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 84 · function

```
TSharedPtr<INumericTypeInterface<double>> UE::SequenceNavigator::SNavigationToolTime::GetNumericTypeInterface() const
```

AST · строки 84–91

```
86 Если (const TSharedPtr<ISequencer> Sequencer = GetSequencer())
88   Возвращает Sequencer->GetNumericTypeInterface(ENumericIntent::Position)
90 Возвращает nullptr
```

<a id="sym-324038"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetDisplayRateDeltaFrameCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 93 · function

```
double UE::SequenceNavigator::SNavigationToolTime::GetDisplayRateDeltaFrameCount() const
```

AST · строки 93–100

```
95 Если (const TSharedPtr<ISequencer> Sequencer = GetSequencer())
97   Возвращает Sequencer->GetFocusedTickResolution().AsDecimal() * Sequencer->GetFocusedDisplayRate().AsInterval()
99 Возвращает 0.
```

<a id="sym-324039"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.cpp, строка 102 · function

```
TSharedPtr<ISequencer> UE::SequenceNavigator::SNavigationToolTime::GetSequencer() const
```

AST · строки 102–109

```
104 Если (const TSharedPtr<INavigationToolView> View = WeakView.Pin())
106   Возвращает View->GetSequencer()
108 Возвращает nullptr
```

<a id="sym-324040"></a>

## UE::SequenceNavigator::SNavigationToolTime::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 30 · function

```
UE::SequenceNavigator::SNavigationToolTime::SLATE_BEGIN_ARGS(SNavigationToolTime)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-324041"></a>

## UE::SequenceNavigator::SNavigationToolTime::~SNavigationToolTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 33 · prototype

```
SLATE_END_ARGS () UE::SequenceNavigator::SNavigationToolTime::~SNavigationToolTime()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324042"></a>

## UE::SequenceNavigator::SNavigationToolTime::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 35 · prototype

```
void UE::SequenceNavigator::SNavigationToolTime::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget)
```

[Разбор связанной реализации](symbols-0325.md#sym-324029)

<a id="sym-324043"></a>

## UE::SequenceNavigator::SNavigationToolTime::IsReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 40 · prototype

```
bool UE::SequenceNavigator::SNavigationToolTime::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324030)

<a id="sym-324044"></a>

## UE::SequenceNavigator::SNavigationToolTime::SetIsReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 41 · prototype

```
void UE::SequenceNavigator::SNavigationToolTime::SetIsReadOnly(const bool bInIsReadOnly)
```

[Разбор связанной реализации](symbols-0325.md#sym-324031)

<a id="sym-324045"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetStyleName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 44 · prototype

```
FName UE::SequenceNavigator::SNavigationToolTime::GetStyleName() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324032)

<a id="sym-324046"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetFrameTimeValue

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 48 · prototype

```
double UE::SequenceNavigator::SNavigationToolTime::GetFrameTimeValue() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324047"></a>

## UE::SequenceNavigator::SNavigationToolTime::OnFrameTimeValueChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 50 · prototype

```
void UE::SequenceNavigator::SNavigationToolTime::OnFrameTimeValueChanged(const double InNewValue)
```

[Разбор связанной реализации](symbols-0325.md#sym-324033)

<a id="sym-324048"></a>

## UE::SequenceNavigator::SNavigationToolTime::OnFrameTimeValueCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 51 · prototype

```
void UE::SequenceNavigator::SNavigationToolTime::OnFrameTimeValueCommitted(const double InNewValue,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0325.md#sym-324034)

<a id="sym-324049"></a>

## UE::SequenceNavigator::SNavigationToolTime::OnBeginSliderMovement

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 53 · prototype

```
void UE::SequenceNavigator::SNavigationToolTime::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0325.md#sym-324035)

<a id="sym-324050"></a>

## UE::SequenceNavigator::SNavigationToolTime::OnEndSliderMovement

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 54 · prototype

```
void UE::SequenceNavigator::SNavigationToolTime::OnEndSliderMovement(const double InNewValue)
```

[Разбор связанной реализации](symbols-0325.md#sym-324036)

<a id="sym-324051"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetNumericTypeInterface

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 56 · prototype

```
TSharedPtr<INumericTypeInterface<double>> UE::SequenceNavigator::SNavigationToolTime::GetNumericTypeInterface() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324037)

<a id="sym-324052"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetDisplayRateDeltaFrameCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 58 · prototype

```
double UE::SequenceNavigator::SNavigationToolTime::GetDisplayRateDeltaFrameCount() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324038)

<a id="sym-324053"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetTransactionText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 60 · prototype

```
FText UE::SequenceNavigator::SNavigationToolTime::GetTransactionText() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324054"></a>

## UE::SequenceNavigator::SNavigationToolTime::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Columns/SNavigationToolTime.h, строка 64 · prototype

```
TSharedPtr<ISequencer> UE::SequenceNavigator::SNavigationToolTime::GetSequencer() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324039)

<a id="sym-324055"></a>

## UE::SequenceNavigator::SModalTextInputDialog::DECLARE_DELEGATE_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 22 · prototype

```
UE::SequenceNavigator::SModalTextInputDialog::DECLARE_DELEGATE_OneParam(FOnDialogAccepted,const FText &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDialogAccepted,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-324056"></a>

## UE::SequenceNavigator::SModalTextInputDialog::ShowWindow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 24 · prototype

```
void UE::SequenceNavigator::SModalTextInputDialog::ShowWindow(const TSharedRef<SWindow> & InWindowToShow,const bool bInModal,const TSharedPtr<SWindow> & InParentWindow=nullptr)
```

[Разбор связанной реализации](symbols-0325.md#sym-324067)

<a id="sym-324057"></a>

## UE::SequenceNavigator::SModalTextInputDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 28 · function

```
UE::SequenceNavigator::SModalTextInputDialog::SLATE_BEGIN_ARGS(SModalTextInputDialog)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-324058"></a>

## UE::SequenceNavigator::SModalTextInputDialog::SLATE_ARGUMENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 30 · prototype

```
UE::SequenceNavigator::SModalTextInputDialog::SLATE_ARGUMENT(FText,DialogTitle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-324059"></a>

## UE::SequenceNavigator::SModalTextInputDialog::SLATE_ARGUMENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 31 · prototype

```
UE::SequenceNavigator::SModalTextInputDialog::SLATE_ARGUMENT(FText,InputLabel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-324060"></a>

## UE::SequenceNavigator::SModalTextInputDialog::SLATE_ARGUMENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 32 · prototype

```
UE::SequenceNavigator::SModalTextInputDialog::SLATE_ARGUMENT(FText,DefaultText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-324061"></a>

## UE::SequenceNavigator::SModalTextInputDialog::GetText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 38 · prototype

```
FText UE::SequenceNavigator::SModalTextInputDialog::GetText() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324068)

<a id="sym-324062"></a>

## UE::SequenceNavigator::SModalTextInputDialog::WasLastAccepted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 40 · function

```
bool UE::SequenceNavigator::SModalTextInputDialog::WasLastAccepted() const
```

AST · строки 40–43

```
42 Возвращает bWasLastAccepted
```

<a id="sym-324063"></a>

## UE::SequenceNavigator::SModalTextInputDialog::OnAcceptClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 46 · prototype

```
FReply UE::SequenceNavigator::SModalTextInputDialog::OnAcceptClick()
```

[Разбор связанной реализации](symbols-0325.md#sym-324069)

<a id="sym-324064"></a>

## UE::SequenceNavigator::SModalTextInputDialog::OnCancelClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 47 · prototype

```
FReply UE::SequenceNavigator::SModalTextInputDialog::OnCancelClick()
```

[Разбор связанной реализации](symbols-0325.md#sym-324070)

<a id="sym-324065"></a>

## UE::SequenceNavigator::SModalTextInputDialog::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 56 · function

```
void UE::SequenceNavigator::SModalTextInputDialog::Construct(const FArguments & InArgs)
```

AST · строки 56–129

```
58 Вызывает TextAttribute.Set(InArgs._DefaultText)
60 Записывает в OnAccept значение InArgs._OnAccept
62 Объявляет — constexpr float Padding = 30.f;
63 Объявляет — constexpr float HalfPadding = Padding * 0.5f;
65 Вызывает SWindow::Construct(SWindow::FArguments() .Title(InArgs._DialogTitle) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) .ClientSize(FVector2D(680, 100)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Brushes.Panel"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(Padding, 20, Padding, HalfPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 0, 0) [ SNew(STextBlock) .Text(InArgs._InputLabel) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(20, 0, 0, 0) [ SNew(SEditableTextBox) .Text(TextAttribute) .OnTextChanged_Lambda([this](const FText& InText) { TextAttribute.Set(InText); }) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0, 0, Padding, HalfPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SPrimaryButton) .Text(LOCTEXT("AcceptButton", "Accept")) .OnClicked(this, &SModalTextInputDialog::OnAcceptClick) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(HalfPadding, 0, 0, 0) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SModalTextInputDialog::OnCancelClick) ] ] ] ])
```

<a id="sym-324066"></a>

## UE::SequenceNavigator::SModalTextInputDialog::Construct::__anon952c6c4c0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 98 · function

```
UE::SequenceNavigator::SModalTextInputDialog::Construct::__anon952c6c4c0102(const FText& InText)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [this]
99 Вызывает TextAttribute.Set(InText)
```

<a id="sym-324067"></a>

## UE::SequenceNavigator::SModalTextInputDialog::ShowWindow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 131 · function

```
void UE::SequenceNavigator::SModalTextInputDialog::ShowWindow(const TSharedRef<SWindow> & InWindowToShow,const bool bInModal,const TSharedPtr<SWindow> & InParentWindow)
```

AST · строки 131–160

```
135 Если (bInModal)
137   Объявляет — TSharedPtr<SWidget> ParentWidget = InParentWindow;
139   Если (!ParentWidget.IsValid() && FModuleManager::Get().IsModuleLoaded(TEXT("MainFrame")))
141     Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
142     Записывает в ParentWidget значение MainFrameModule.GetParentWindow()
145   Вызывает FSlateApplication::Get().AddModalWindow(InWindowToShow, ParentWidget)
147 Иначе
149   Вызывает FSlateApplication::Get().AddWindow(InWindowToShow)
151   Если (InParentWindow.IsValid())
153     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(InWindowToShow, InParentWindow.ToSharedRef())
155   Иначе
157     Вызывает FSlateApplication::Get().AddWindow(InWindowToShow)
```

<a id="sym-324068"></a>

## UE::SequenceNavigator::SModalTextInputDialog::GetText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 162 · function

```
FText UE::SequenceNavigator::SModalTextInputDialog::GetText() const
```

Возвращает результат TextAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает TextAttribute.Get()
```

<a id="sym-324069"></a>

## UE::SequenceNavigator::SModalTextInputDialog::OnAcceptClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 167 · function

```
FReply UE::SequenceNavigator::SModalTextInputDialog::OnAcceptClick()
```

AST · строки 167–175

```
169 Вызывает RequestDestroyWindow()
171 Записывает в bWasLastAccepted значение true
172 Вызывает OnAccept.ExecuteIfBound()
174 Возвращает FReply::Handled()
```

<a id="sym-324070"></a>

## UE::SequenceNavigator::SModalTextInputDialog::OnCancelClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 177 · function

```
FReply UE::SequenceNavigator::SModalTextInputDialog::OnCancelClick()
```

AST · строки 177–182

```
179 Вызывает RequestDestroyWindow()
181 Возвращает FReply::Handled()
```

<a id="sym-324071"></a>

## UE::SequenceNavigator::FModalTextInputDialog::FModalTextInputDialog

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 184 · function

```
UE::SequenceNavigator::FModalTextInputDialog::FModalTextInputDialog()
```

AST · строки 184–188

```
186 Записывает в DialogTitle значение LOCTEXT("DefaultDialogTitle", "Text Input")
187 Записывает в InputLabel значение FText::GetEmpty()
```

<a id="sym-324072"></a>

## UE::SequenceNavigator::FModalTextInputDialog::Open

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 190 · function

```
bool UE::SequenceNavigator::FModalTextInputDialog::Open(const FText & InDefaultText,FText & OutText,const TSharedPtr<SWindow> & InParentWindow)
```

AST · строки 190–218

```
192 Если (WindowWidget.IsValid())
194   Вызывает WindowWidget->BringToFront()
195   Возвращает false
198 Объявляет — const TSharedRef<SModalTextInputDialog> DialogWidget = SNew(SModalTextInputDialog) .DialogTitle(DialogTitle) .InputLabel(InputLabel) .DefaultText(InDefaultText);
202 Записывает в WindowWidget значение DialogWidget
204 Вызывает WindowWidget->SetOnWindowClosed(FOnWindowClosed::CreateLambda([this](const TSharedRef<SWindow>& InWindow) { WindowWidget.Reset(); }))
209 Вызывает SModalTextInputDialog::ShowWindow(WindowWidget.ToSharedRef(), true, InParentWindow)
211 Если (DialogWidget->WasLastAccepted())
213   Записывает в OutText значение DialogWidget->GetText()
214   Возвращает true
217 Возвращает false
```

<a id="sym-324073"></a>

## UE::SequenceNavigator::FModalTextInputDialog::Open::__anon952c6c4c0202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 205 · function

```
UE::SequenceNavigator::FModalTextInputDialog::Open::__anon952c6c4c0202(const TSharedRef<SWindow>& InWindow)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [this]
206 Вызывает WindowWidget.Reset()
```

<a id="sym-324074"></a>

## UE::SequenceNavigator::FModalTextInputDialog::IsOpen

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 220 · function

```
bool UE::SequenceNavigator::FModalTextInputDialog::IsOpen()
```

Возвращает результат WindowWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает WindowWidget.IsValid()
```

<a id="sym-324075"></a>

## UE::SequenceNavigator::FModalTextInputDialog::Close

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.cpp, строка 225 · function

```
void UE::SequenceNavigator::FModalTextInputDialog::Close()
```

AST · строки 225–232

```
227 Если (WindowWidget.IsValid())
229   Вызывает WindowWidget->RequestDestroyWindow()
230   Вызывает WindowWidget.Reset()
```

<a id="sym-324076"></a>

## UE::SequenceNavigator::FModalTextInputDialog::FModalTextInputDialog

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.h, строка 16 · prototype

```
UE::SequenceNavigator::FModalTextInputDialog::FModalTextInputDialog()
```

[Разбор связанной реализации](symbols-0325.md#sym-324071)

<a id="sym-324077"></a>

## UE::SequenceNavigator::FModalTextInputDialog::Open

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.h, строка 19 · prototype

```
bool UE::SequenceNavigator::FModalTextInputDialog::Open(const FText & InDefaultText,FText & OutText,const TSharedPtr<SWindow> & InParentWindow=nullptr)
```

[Разбор связанной реализации](symbols-0325.md#sym-324072)

Комментарий исходника

```
@return True if the text input was accepted. False if cancel was clicked.
```

<a id="sym-324078"></a>

## UE::SequenceNavigator::FModalTextInputDialog::IsOpen

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.h, строка 21 · prototype

```
bool UE::SequenceNavigator::FModalTextInputDialog::IsOpen()
```

[Разбор связанной реализации](symbols-0325.md#sym-324074)

<a id="sym-324079"></a>

## UE::SequenceNavigator::FModalTextInputDialog::Close

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/ModalTextInputDialog.h, строка 23 · prototype

```
void UE::SequenceNavigator::FModalTextInputDialog::Close()
```

[Разбор связанной реализации](symbols-0325.md#sym-324075)

<a id="sym-324080"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::IsOpen

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 20 · function

```
bool UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::IsOpen()
```

Возвращает результат DialogInstance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает DialogInstance.IsValid()
```

<a id="sym-324081"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::CloseWindow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 25 · function

```
void UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::CloseWindow()
```

AST · строки 25–32

```
27 Если (DialogInstance.IsValid())
29   Вызывает DialogInstance->RequestDestroyWindow()
30   Вызывает DialogInstance.Reset()
```

<a id="sym-324082"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ShowWindow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 34 · function

```
void UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ShowWindow(const TSharedRef<SWindow> & InWindowToShow,const bool bInModal,const TSharedPtr<SWindow> & InParentWindow)
```

AST · строки 34–61

```
36 Если (bInModal)
38   Объявляет — TSharedPtr<SWidget> ParentWidget = InParentWindow;
40   Если (!ParentWidget.IsValid() && FModuleManager::Get().IsModuleLoaded(TEXT("MainFrame")))
42     Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
43     Записывает в ParentWidget значение MainFrameModule.GetParentWindow()
46   Вызывает FSlateApplication::Get().AddModalWindow(InWindowToShow, ParentWidget)
48 Иначе
50   Вызывает FSlateApplication::Get().AddWindow(InWindowToShow)
52   Если (InParentWindow.IsValid())
54     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(InWindowToShow, InParentWindow.ToSharedRef())
56   Иначе
58     Вызывает FSlateApplication::Get().AddWindow(InWindowToShow)
```

<a id="sym-324083"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 63 · function

```
void UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::Construct(const FArguments & InArgs)
```

AST · строки 63–120

```
65 Записывает в CustomTextFilterData значение InArgs._CustomTextFilterData
66 Записывает в OnTryCreateFilter значение InArgs._OnTryCreateFilter
67 Записывает в OnTryModifyFilter значение InArgs._OnTryModifyFilter
68 Записывает в OnTryDeleteFilter значение InArgs._OnTryDeleteFilter
70 Записывает в InitialCustomTextFilterData значение CustomTextFilterData
72 Объявляет — const FText WindowTitle = IsEdit() ? LOCTEXT("ModifyCustomTextFilterWindow", "Modify Custom Filter") : LOCTEXT("CreateCustomTextFilterWindow", "Create Custom Filter");
76 Вызывает SWindow::Construct(SWindow::FArguments() .Title(WindowTitle) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::Autosized) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Brushes.Panel"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(20.f, 40.f, 20.f, 0) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ConstructFilterLabelRow() ] + SHorizontalBox::Slot() .AutoWidth() [ ConstructFilterColorRow() ] ] + SVerticalBox::Slot() .Padding(20.f, 20.f, 20.f, 0) .AutoHeight() [ ConstructFilterStringRow() ] + SVerticalBox::Slot() .Padding(20.f, 40.f, 20.f, 20.f) .AutoHeight() [ ConstructButtonRow() ] ] ])
118 Вызывает GetOnWindowClosedEvent().AddSP(this, &SNavigationToolCustomTextFilterDialog::HandleWindowClosed)
```

<a id="sym-324084"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterLabelRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 122 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterLabelRow()
```

AST · строки 122–154

```
124 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(120) [ SNew(STextBlock) .Text(LOCTEXT("FilterLabelText", "Filter Label")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(254) [ SAssignNew(FilterLabelTextBox, SEditableTextBox) .Text_Lambda([this]() { return CustomTextFilterData.FilterLabel; }) .OnTextChanged_Lambda([this](const FText& InText) { CustomTextFilterData.FilterLabel = InText; }) ] ]
```

<a id="sym-324085"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterLabelRow::__anonb1d7c3110102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 145 · function

```
UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterLabelRow::__anonb1d7c3110102()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
146 Возвращает CustomTextFilterData.FilterLabel
```

<a id="sym-324086"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterLabelRow::__anonb1d7c3110202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 149 · function

```
UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterLabelRow::__anonb1d7c3110202(const FText& InText)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [this]
150 Записывает в CustomTextFilterData.FilterLabel значение InText
```

<a id="sym-324087"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterColorRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 156 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterColorRow()
```

AST · строки 156–182

```
158 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(40, 0, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("FilterColorText", "Color")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(20, 0, 0, 0) [ SNew(SColorBlock) .Color_Lambda([this]() { return CustomTextFilterData.FilterColor; }) .CornerRadius(FVector4(4.f, 4.f, 4.f, 4.f)) .Size(FVector2D(70.f, 22.f)) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .OnMouseButtonDown(this, &SNavigationToolCustomTextFilterDialog::OnColorBlockMouseButtonDown) ]
```

<a id="sym-324088"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterColorRow::__anonb1d7c3110302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 174 · function

```
UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterColorRow::__anonb1d7c3110302()
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [this]
175 Возвращает CustomTextFilterData.FilterColor
```

<a id="sym-324089"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterStringRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 184 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterStringRow()
```

AST · строки 184–197

```
186 Объявляет — const TSharedRef<SEditableTextBox> TextStringTextBox = SNew(SEditableTextBox) .Text_Lambda([this]() { return CustomTextFilterData.FilterString; }) .OnTextChanged_Lambda([this](const FText& InText) { CustomTextFilterData.FilterString = InText; });
196 Возвращает ConstructContentRow(LOCTEXT("TextFilterString", "Text Filter String"), TextStringTextBox)
```

<a id="sym-324090"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterStringRow::__anonb1d7c3110402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 188 · function

```
UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterStringRow::__anonb1d7c3110402()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [this]
189 Возвращает CustomTextFilterData.FilterString
```

<a id="sym-324091"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterStringRow::__anonb1d7c3110502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 192 · function

```
UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterStringRow::__anonb1d7c3110502(const FText& InText)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this]
193 Записывает в CustomTextFilterData.FilterString значение InText
```

<a id="sym-324092"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructContentRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 199 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructContentRow(const FText & InLabel,const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 199–224

```
201 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(120.f) [ SNew(STextBlock) .Text(InLabel) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(560.f) [ InContentWidget ] ]
```

<a id="sym-324093"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructButtonRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 226 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructButtonRow()
```

AST · строки 226–286

```
228 Объявляет — const TSharedRef<SHorizontalBox> ButtonBox = SNew(SHorizontalBox);
230 Если (IsEdit())
232   Операция — ButtonBox->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Right) .Padding(0.f, 0.f, 16.f, 0.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("ModifyFilterButton", "Save")) .OnClicked(this, &SNavigationToolCustomTextFilterDialog::OnSaveButtonClick) ]
242   Операция — ButtonBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .Padding(0.f, 0.f, 16.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("DeleteButton", "Delete")) .OnClicked(this, &SNavigationToolCustomTextFilterDialog::OnDeleteButtonClick) ]
252 Иначе
254   Операция — ButtonBox->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Right) .Padding(0.f, 0.f, 16.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("CreateAndApplyButton", "Create and Apply")) .OnClicked(this, &SNavigationToolCustomTextFilterDialog::OnCreateButtonClick, true) ]
264   Операция — ButtonBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .Padding(0.f, 0.f, 16.f, 0.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("CreateButton", "Create")) .OnClicked(this, &SNavigationToolCustomTextFilterDialog::OnCreateButtonClick, false) ]
276 Операция — ButtonBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SNavigationToolCustomTextFilterDialog::OnCancelButtonClick) ]
285 Возвращает ButtonBox
```

<a id="sym-324094"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnColorBlockMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 288 · function

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnColorBlockMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 288–307

```
290 Если (InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
292   Объявляет — const FOnLinearColorValueChanged ColorValueChangedDelegate = FOnLinearColorValueChanged::CreateLambda([this](const FLinearColor& InNewColor) { CustomTextFilterData.FilterColor = InNewColor; });
297   Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(CustomTextFilterData.FilterColor, ColorValueChangedDelegate);
298   Записывает в PickerArgs.bIsModal значение true
299   Записывает в PickerArgs.ParentWidget значение SharedThis(this)
301   Вызывает OpenColorPicker(PickerArgs)
303   Возвращает FReply::Handled()
306 Возвращает FReply::Unhandled()
```

<a id="sym-324095"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnColorBlockMouseButtonDown::__anonb1d7c3110602

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 293 · function

```
UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnColorBlockMouseButtonDown::__anonb1d7c3110602(const FLinearColor& InNewColor)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Записывает в CustomTextFilterData.FilterColor значение InNewColor
```

<a id="sym-324096"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::IsEdit

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 309 · function

```
bool UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::IsEdit() const
```

AST · строки 309–312

```
311 Возвращает OnTryModifyFilter.IsBound() || OnTryDeleteFilter.IsBound()
```

<a id="sym-324097"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnCreateButtonClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 314 · function

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnCreateButtonClick(const bool bInApply)
```

AST · строки 314–330

```
316 Если (OnTryCreateFilter.IsBound())
318   Объявляет — FText ErrorText;
319   Если (OnTryCreateFilter.Execute(CustomTextFilterData, InitialCustomTextFilterData.FilterLabel.ToString(), bInApply, ErrorText))
321     Вызывает RequestDestroyWindow()
323   Иначе
325     Вызывает FilterLabelTextBox->SetError(ErrorText)
329 Возвращает FReply::Handled()
```

<a id="sym-324098"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnSaveButtonClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 332 · function

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnSaveButtonClick()
```

AST · строки 332–348

```
334 Если (OnTryModifyFilter.IsBound())
336   Объявляет — FText ErrorText;
337   Если (OnTryModifyFilter.Execute(CustomTextFilterData, InitialCustomTextFilterData.FilterLabel.ToString(), ErrorText))
339     Вызывает RequestDestroyWindow()
341   Иначе
343     Вызывает FilterLabelTextBox->SetError(ErrorText)
347 Возвращает FReply::Handled()
```

<a id="sym-324099"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnDeleteButtonClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 350 · function

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnDeleteButtonClick()
```

AST · строки 350–368

```
352 Если (OnTryDeleteFilter.IsBound())
354   Объявляет — const FString FilterName = CustomTextFilterData.FilterLabel.ToString();
356   Объявляет — FText ErrorText;
357   Если (OnTryDeleteFilter.Execute(FilterName, ErrorText))
359     Вызывает RequestDestroyWindow()
361   Иначе
363     Вызывает FilterLabelTextBox->SetError(ErrorText)
367 Возвращает FReply::Handled()
```

<a id="sym-324100"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnCancelButtonClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 370 · function

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnCancelButtonClick()
```

AST · строки 370–375

```
372 Вызывает RequestDestroyWindow()
374 Возвращает FReply::Handled()
```

<a id="sym-324101"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::HandleWindowClosed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.cpp, строка 377 · function

```
void UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::HandleWindowClosed(const TSharedRef<SWindow> & InWindow)
```

Передаёт управление DialogInstance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает DialogInstance.Reset()
```

<a id="sym-324102"></a>

## UE::SequenceNavigator::DECLARE_DELEGATE_RetVal_FourParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 12 · prototype

```
UE::SequenceNavigator::DECLARE_DELEGATE_RetVal_FourParams(bool,FOnNavigationToolTryCreateFilter,const FCustomTextFilterData &,const FString &,const bool,FText &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnNavigationToolTryCreateFilter,const FCustomTextFilterData &,const FString &,const bool,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-324103"></a>

## UE::SequenceNavigator::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 15 · prototype

```
UE::SequenceNavigator::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnNavigationToolTryModifyFilter,const FCustomTextFilterData &,const FString &,FText &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnNavigationToolTryModifyFilter,const FCustomTextFilterData &,const FString &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-324104"></a>

## UE::SequenceNavigator::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 18 · prototype

```
UE::SequenceNavigator::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnNavigationToolTryDeleteFilter,const FString &,FText &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnNavigationToolTryDeleteFilter,const FString &,FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-324105"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::IsOpen

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 26 · prototype

```
bool UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::IsOpen()
```

[Разбор связанной реализации](symbols-0325.md#sym-324080)

<a id="sym-324106"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::CloseWindow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 27 · prototype

```
void UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::CloseWindow()
```

[Разбор связанной реализации](symbols-0325.md#sym-324081)

<a id="sym-324107"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 29 · function

```
UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::SLATE_BEGIN_ARGS(SNavigationToolCustomTextFilterDialog)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-324108"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::SLATE_ARGUMENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 31 · prototype

```
UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::SLATE_ARGUMENT(FCustomTextFilterData,CustomTextFilterData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-324109"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ShowWindow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 40 · prototype

```
void UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ShowWindow(const TSharedRef<SWindow> & InWindowToShow,const bool bInModal,const TSharedPtr<SWindow> & InParentWindow=nullptr)
```

[Разбор связанной реализации](symbols-0325.md#sym-324082)

<a id="sym-324110"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterLabelRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 45 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterLabelRow()
```

[Разбор связанной реализации](symbols-0325.md#sym-324084)

<a id="sym-324111"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterColorRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterColorRow()
```

[Разбор связанной реализации](symbols-0325.md#sym-324087)

<a id="sym-324112"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterStringRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 47 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructFilterStringRow()
```

[Разбор связанной реализации](symbols-0325.md#sym-324089)

<a id="sym-324113"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructContentRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructContentRow(const FText & InLabel,const TSharedRef<SWidget> & InContentWidget)
```

[Разбор связанной реализации](symbols-0325.md#sym-324092)

<a id="sym-324114"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructButtonRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::ConstructButtonRow()
```

[Разбор связанной реализации](symbols-0325.md#sym-324093)

<a id="sym-324115"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnColorBlockMouseButtonDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 51 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnColorBlockMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324094)

<a id="sym-324116"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::IsEdit

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 53 · prototype

```
bool UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::IsEdit() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324096)

<a id="sym-324117"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnCreateButtonClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 55 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnCreateButtonClick(const bool bInApply)
```

[Разбор связанной реализации](symbols-0325.md#sym-324097)

<a id="sym-324118"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnSaveButtonClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 56 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnSaveButtonClick()
```

[Разбор связанной реализации](symbols-0325.md#sym-324098)

<a id="sym-324119"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnDeleteButtonClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 57 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnDeleteButtonClick()
```

[Разбор связанной реализации](symbols-0325.md#sym-324099)

<a id="sym-324120"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnCancelButtonClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 58 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::OnCancelButtonClick()
```

[Разбор связанной реализации](symbols-0325.md#sym-324100)

<a id="sym-324121"></a>

## UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::HandleWindowClosed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolCustomTextFilterDialog.h, строка 60 · prototype

```
void UE::SequenceNavigator::SNavigationToolCustomTextFilterDialog::HandleWindowClosed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-0325.md#sym-324101)

<a id="sym-324122"></a>

## UE::SequenceNavigator::SNavigationToolExpanderArrow::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolExpanderArrow.cpp, строка 9 · function

```
void UE::SequenceNavigator::SNavigationToolExpanderArrow::Construct(const FArguments & InArgs,const TSharedPtr<ITableRow> & InTableRow)
```

AST · строки 9–13

```
11 Записывает в WireTint значение InArgs._WireTint
12 Вызывает SExpanderArrow::Construct(InArgs._ExpanderArrowArgs, InTableRow)
```

<a id="sym-324123"></a>

## UE::SequenceNavigator::SNavigationToolExpanderArrow::OnPaint

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolExpanderArrow.cpp, строка 15 · function

```
int32 UE::SequenceNavigator::SNavigationToolExpanderArrow::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

AST · строки 15–135

```
23 Объявляет — static constexpr float WireThickness = 2.f;
24 Объявляет — static constexpr float HalfWireThickness = WireThickness * 0.5f;
25 Объявляет — static constexpr float LineIndent = 5.f;
40 Объявляет — const FSlateBrush* const VerticalBarBrush = StyleSet ? StyleSet->GetBrush(TEXT("WhiteBrush")) : nullptr;
42 Если (VerticalBarBrush && ShouldDrawWires.Get())
44   Объявляет — const FLinearColor WireColor = WireTint.Get(FLinearColor(0.1f, 0.1f, 0.1f, 0.25f));
45   Объявляет — const float Indent = GetIndentAmount();
47   Объявляет — const TSharedPtr<ITableRow> OwnerRow = OwnerRowPtr.Pin();
48   Вызывает check(OwnerRow.IsValid())
50   Объявляет — const bool bIsRootNode = OwnerRow->GetIndentLevel() == 0 && OwnerRow->GetIndexInList() == 0 && OwnerRow->IsLastChild();
55   Объявляет — const TBitArray<>& NeedsWireByLevel = OwnerRow->GetWiresNeededByDepth();
56   Объявляет — const int32 NumLevels = NeedsWireByLevel.Num();
58   Если (!bIsRootNode)
60     Цикл — for (int32 Level = 0; Level < NumLevels; ++Level)
62       Если (NeedsWireByLevel[Level])
64         Объявляет — const float CurrentIndent = (Indent * Level);
66         Объявляет — const FVector2D WireSize(WireThickness, InAllottedGeometry.Size.Y);
67         Объявляет — const FVector2D WireTranslation(CurrentIndent - LineIndent, 0);
69         Вызывает FSlateDrawElement::MakeBox(OutDrawElements , InLayerId , InAllottedGeometry.ToPaintGeometry(WireSize, FSlateLayoutTransform(WireTranslation)) , VerticalBarBrush , ESlateDrawEffect::None , WireColor)
79   Объявляет — const float HalfCellHeight = 0.5f * InAllottedGeometry.Size.Y;
82   Если (OwnerRow->IsLastChild() && !bIsRootNode)
84     Объявляет — const float CurrentIndent = Indent * (NumLevels - 1);
86     Объявляет — const FVector2D WireSize(WireThickness, HalfCellHeight + HalfWireThickness);
87     Объявляет — const FVector2D WireTranslation(CurrentIndent - LineIndent, 0);
89     Вызывает FSlateDrawElement::MakeBox(OutDrawElements , InLayerId , InAllottedGeometry.ToPaintGeometry(WireSize, FSlateLayoutTransform(WireTranslation)) , VerticalBarBrush , ESlateDrawEffect::None , WireColor)
98   Если (OwnerRow->IsItemExpanded() && OwnerRow->DoesItemHaveChildren())
100     Объявляет — const float CurrentIndent = Indent * NumLevels;
102     Объявляет — const FVector2D WireSize(WireThickness, HalfCellHeight + HalfWireThickness);
103     Объявляет — const FVector2D WireTranslation(CurrentIndent - LineIndent, HalfCellHeight - HalfWireThickness);
105     Вызывает FSlateDrawElement::MakeBox(OutDrawElements , InLayerId , InAllottedGeometry.ToPaintGeometry(WireSize, FSlateLayoutTransform(WireTranslation)) , VerticalBarBrush , ESlateDrawEffect::None , WireColor)
114   Если (!bIsRootNode)
116     Объявляет — const float LeafDepth = OwnerRow->DoesItemHaveChildren() ? 10.f : 0.0f;
117     Объявляет — const float HorizontalWireStart = (NumLevels - 1) * Indent;
119     Объявляет — const FVector2D WireSize(InAllottedGeometry.Size.X - HorizontalWireStart - WireThickness - LeafDepth , WireThickness);
121     Объявляет — const FVector2D WireTranslation(HorizontalWireStart + WireThickness - LineIndent , 0.5f * (InAllottedGeometry.Size.Y - WireThickness));
124     Вызывает FSlateDrawElement::MakeBox(OutDrawElements , InLayerId , InAllottedGeometry.ToPaintGeometry(WireSize, FSlateLayoutTransform(WireTranslation)) , VerticalBarBrush , ESlateDrawEffect::None , WireColor)
133 Записывает в InLayerId значение SCompoundWidget::OnPaint(InArgs, InAllottedGeometry, InCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
134 Возвращает InLayerId
```

<a id="sym-324124"></a>

## UE::SequenceNavigator::SNavigationToolExpanderArrow::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolExpanderArrow.h, строка 15 · function

```
UE::SequenceNavigator::SNavigationToolExpanderArrow::SLATE_BEGIN_ARGS(SNavigationToolExpanderArrow)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-324125"></a>

## UE::SequenceNavigator::SNavigationToolExpanderArrow::SLATE_ARGUMENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolExpanderArrow.h, строка 16 · prototype

```
UE::SequenceNavigator::SNavigationToolExpanderArrow::SLATE_ARGUMENT(SExpanderArrow::FArguments,ExpanderArrowArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-324126"></a>

## UE::SequenceNavigator::SNavigationToolExpanderArrow::OnPaint

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolExpanderArrow.h, строка 24 · prototype

```
int32 UE::SequenceNavigator::SNavigationToolExpanderArrow::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,const bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324123)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-324127"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::~SNavigationToolFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 26 · function

```
UE::SequenceNavigator::SNavigationToolFilterBar::~SNavigationToolFilterBar()
```

AST · строки 26–43

```
28 Если (const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin())
30   Вызывает FilterBar->OnFiltersChanged().RemoveAll(this)
33 Если (SNavigationToolCustomTextFilterDialog::IsOpen())
35   Вызывает SNavigationToolCustomTextFilterDialog::CloseWindow()
38 Если (TextExpressionHelpDialog.IsValid())
40   Вызывает TextExpressionHelpDialog->RequestDestroyWindow()
41   Вызывает TextExpressionHelpDialog.Reset()
```

<a id="sym-324128"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 45 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::Construct(const FArguments & InArgs,const TWeakPtr<FNavigationToolFilterBar> & InWeakFilterBar)
```

AST · строки 45–101

```
47 Записывает в WeakFilterBar значение InWeakFilterBar
49 Записывает в WeakSearchBox значение InArgs._FilterSearchBox
50 Записывает в FilterBarLayout значение InArgs._FilterBarLayout
51 Записывает в bCanChangeOrientation значение InArgs._CanChangeOrientation
52 Записывает в FilterPillStyle значение InArgs._FilterPillStyle
54 Записывает в ContextMenu значение MakeShared<FNavigationToolFilterBarContextMenu>()
56 Записывает в HorizontalContainerWidget значение SNew(SFilterBarClippingHorizontalBox) .OnWrapButtonClicked(FOnGetContent::CreateSP(this, &SNavigationToolFilterBar::OnWrapButtonClicked)) .IsFocusable(false)
60 Операция — ChildSlot [ SAssignNew(FilterBoxWidget, SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return (FilterBarLayout == EFilterBarLayout::Horizontal) ? 0 : 1; }) + SWidgetSwitcher::Slot() .Padding(FMargin(0.f, 2.f, 0.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ HorizontalContainerWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ HorizontalContainerWidget->CreateWrapButton() ] ] + SWidgetSwitcher::Slot() [ SAssignNew(VerticalContainerWidget, SScrollBox) .Visibility_Lambda([this]() { return HasAnyFilterWidgets() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ]
91 Вызывает AttachFilterSearchBox(InArgs._FilterSearchBox)
93 Вызывает CreateFilterWidgetsFromConfig()
95 Если (const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin())
97   Вызывает FilterBar->OnFiltersChanged().AddSP(this, &SNavigationToolFilterBar::OnFiltersChanged)
100 Вызывает SetMuted(InArgs._FiltersMuted)
```

<a id="sym-324129"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::Construct::__anon2f7f2a760102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 64 · function

```
UE::SequenceNavigator::SNavigationToolFilterBar::Construct::__anon2f7f2a760102()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [this]
65 Возвращает (FilterBarLayout == EFilterBarLayout::Horizontal) ? 0 : 1
```

<a id="sym-324130"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::Construct::__anon2f7f2a760202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 85 · function

```
UE::SequenceNavigator::SNavigationToolFilterBar::Construct::__anon2f7f2a760202()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this]
86 Возвращает HasAnyFilterWidgets() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-324131"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 103 · function

```
FReply UE::SequenceNavigator::SNavigationToolFilterBar::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 103–125

```
105 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
106 Если (!FilterBar.IsValid())
108   Возвращает FReply::Unhandled()
111 Если (InPointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
113   Объявляет — const FWidgetPath* EventPath = InPointerEvent.GetEventPath();
115   Вызывает FSlateApplication::Get().PushMenu(AsShared() , EventPath ? *EventPath : FWidgetPath() , ContextMenu->CreateMenu(FilterBar.ToSharedRef()) , InPointerEvent.GetScreenSpacePosition() , FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
121   Возвращает FReply::Handled().ReleaseMouseCapture()
124 Возвращает FReply::Unhandled()
```

<a id="sym-324132"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 127 · function

```
TSharedPtr<FNavigationToolFilterBar> UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterBar() const
```

Возвращает результат WeakFilterBar.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает WeakFilterBar.Pin()
```

<a id="sym-324133"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::SetTextFilterString

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 132 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::SetTextFilterString(const FString & InText)
```

AST · строки 132–149

```
134 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
135 Если (!FilterBar.IsValid())
137   Завершает вызов без значения
140 Если (const TSharedPtr<SSequencerSearchBox> SearchBox = WeakSearchBox.Pin())
142   Если (!InText.Equals(SearchBox->GetText().ToString()))
144     Вызывает SearchBox->SetText(FText::FromString(InText))
147   Вызывает SearchBox->SetError(FilterBar->GetFilterErrorText())
```

<a id="sym-324134"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterErrorText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 151 · function

```
FText UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterErrorText() const
```

AST · строки 151–154

```
153 Возвращает WeakFilterBar.IsValid() ? WeakFilterBar.Pin()->GetFilterErrorText() : FText::GetEmpty()
```

<a id="sym-324135"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 156 · function

```
EFilterBarLayout UE::SequenceNavigator::SNavigationToolFilterBar::GetLayout() const
```

AST · строки 156–159

```
158 Возвращает FilterBarLayout
```

<a id="sym-324136"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::SetLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 161 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::SetLayout(const EFilterBarLayout InFilterBarLayout)
```

AST · строки 161–177

```
163 Если (!bCanChangeOrientation)
165   Завершает вызов без значения
168 Записывает в FilterBarLayout значение InFilterBarLayout
170 Вызывает HorizontalContainerWidget->ClearChildren()
171 Вызывает VerticalContainerWidget->ClearChildren()
173 Перебор — for (const TPair<TSharedRef<FNavigationToolFilter>, TSharedRef<SSequencerFilter>>& FilterPair : FilterWidgets)
175   Вызывает AddWidgetToLayout(FilterPair.Value)
```

<a id="sym-324137"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::AttachFilterSearchBox

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 179 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::AttachFilterSearchBox(const TSharedPtr<SSequencerSearchBox> & InFilterSearchBox)
```

AST · строки 179–188

```
181 Если (InFilterSearchBox)
183   Записывает в WeakSearchBox значение InFilterSearchBox
185   Вызывает InFilterSearchBox->SetOnSaveSearchHandler( SFilterSearchBox::FOnSaveSearchClicked::CreateSP(this, &SNavigationToolFilterBar::CreateAddCustomTextFilterWindowFromSearch))
```

<a id="sym-324138"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::HasAnyFilterWidgets

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 190 · function

```
bool UE::SequenceNavigator::SNavigationToolFilterBar::HasAnyFilterWidgets() const
```

AST · строки 190–193

```
192 Возвращает FilterWidgets.Num() > 0
```

<a id="sym-324139"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::AddWidgetToLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 195 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::AddWidgetToLayout(const TSharedRef<SWidget> & InWidget)
```

AST · строки 195–227

```
197 Объявляет — FMargin SlotPadding = FMargin(1);
199 Если (FilterBarLayout == EFilterBarLayout::Horizontal)
201   Выбор ветви — switch (FilterPillStyle)
203     Ветка EFilterPillStyle::Basic
204       Записывает в SlotPadding значение FMargin(1)
205       Выходит из ближайшего цикла или switch — break;
206     Ветка EFilterPillStyle::Default
207     Ветка default
208       Записывает в SlotPadding значение FMargin(1)
211   Операция — HorizontalContainerWidget->AddSlot() .AutoWidth() .Padding(SlotPadding) [ InWidget ]
218 Иначе
220   Операция — VerticalContainerWidget->AddSlot() .AutoSize() .Padding(SlotPadding) [ InWidget ]
```

<a id="sym-324140"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::RemoveWidgetFromLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 229 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::RemoveWidgetFromLayout(const TSharedRef<SWidget> & InWidget)
```

AST · строки 229–239

```
231 Если (FilterBarLayout == EFilterBarLayout::Horizontal)
233   Вызывает HorizontalContainerWidget->RemoveSlot(InWidget)
235 Иначе
237   Вызывает VerticalContainerWidget->RemoveSlot(InWidget)
```

<a id="sym-324141"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::CreateAndAddFilterWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 241 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::CreateAndAddFilterWidget(const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 241–264

```
243 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
244 Если (!FilterBar.IsValid())
246   Завершает вызов без значения
249 Объявляет — const TSharedRef<FNavigationToolFilterBar> FilterBarRef = FilterBar.ToSharedRef();
251 Объявляет — const TSharedRef<SSequencerFilter> NewFilterWidget = SNew(SSequencerFilter) .FilterPillStyle(FilterPillStyle) .DisplayName(this, &SNavigationToolFilterBar::GetFilterDisplayName, InFilter) .ToolTipText(InFilter, &FNavigationToolFilter::GetToolTipText) .BlockColor(this, &SNavigationToolFilterBar::GetFilterBlockColor, InFilter) .OnIsFilterActive(FilterBarRef, &FNavigationToolFilterBar::IsFilterActive, InFilter) .OnFilterToggle(this, &SNavigationToolFilterBar::OnFilterToggle, InFilter) .OnAltClick(this, &SNavigationToolFilterBar::OnFilterAltClick, InFilter) .OnMiddleClick(this, &SNavigationToolFilterBar::OnFilterMiddleClick, InFilter) .OnDoubleClick(this, &SNavigationToolFilterBar::OnFilterDoubleClick, InFilter) .OnGetMenuContent(this, &SNavigationToolFilterBar::OnGetMenuContent, InFilter);
263 Вызывает AddFilterWidget(InFilter, NewFilterWidget)
```

<a id="sym-324142"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 266 · function

```
FText UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterDisplayName(const TSharedRef<FNavigationToolFilter> InFilter) const
```

Возвращает результат InFilter->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает InFilter->GetDisplayName()
```

<a id="sym-324143"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterToggle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 271 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterToggle(const ECheckBoxState InNewState,const TSharedRef<FNavigationToolFilter> InFilter)
```

AST · строки 271–281

```
273 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
274 Если (!FilterBar.IsValid())
276   Завершает вызов без значения
279 Объявляет — const bool bNewActive = InNewState == ECheckBoxState::Checked;
280 Вызывает FilterBar->SetFilterActive(InFilter, bNewActive, true)
```

<a id="sym-324144"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterCtrlClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 283 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterCtrlClick(const TSharedRef<FNavigationToolFilter> InFilter)
```

Передаёт управление ActivateAllButThis с аргументами false, InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает ActivateAllButThis(false, InFilter)
```

<a id="sym-324145"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterAltClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 288 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterAltClick(const TSharedRef<FNavigationToolFilter> InFilter)
```

Передаёт управление ActivateAllButThis с аргументами true, InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает ActivateAllButThis(true, InFilter)
```

<a id="sym-324146"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterMiddleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 293 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterMiddleClick(const TSharedRef<FNavigationToolFilter> InFilter)
```

AST · строки 293–302

```
295 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
296 Если (!FilterBar.IsValid())
298   Завершает вызов без значения
301 Вызывает FilterBar->SetFilterEnabled(InFilter, false, true)
```

<a id="sym-324147"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 304 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterDoubleClick(const TSharedRef<FNavigationToolFilter> InFilter)
```

Передаёт управление ActivateAllButThis с аргументами false, InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает ActivateAllButThis(false, InFilter)
```

<a id="sym-324148"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterBlockColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 309 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterBlockColor(const TSharedRef<FNavigationToolFilter> InFilter) const
```

AST · строки 309–323

```
311 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
312 Если (!FilterBar.IsValid())
314   Возвращает FSlateColor()
317 Если (!FilterBar->IsFilterActive(InFilter))
319   Возвращает FAppStyle::Get().GetSlateColor(TEXT("Colors.Recessed"))
319   Операция — ;
322 Возвращает InFilter->GetColor()
```

<a id="sym-324149"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnGetMenuContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 325 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolFilterBar::OnGetMenuContent(const TSharedRef<FNavigationToolFilter> InFilter)
```

AST · строки 325–329

```
327 Записывает в FilterContextMenu значение MakeShared<FNavigationToolFilterContextMenu>()
328 Возвращает FilterContextMenu->CreateMenuWidget(InFilter)
```

<a id="sym-324150"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::ActivateAllButThis

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 331 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::ActivateAllButThis(const bool bInActive,const TSharedRef<FNavigationToolFilter> InFilter)
```

AST · строки 331–341

```
333 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
334 Если (!FilterBar.IsValid())
336   Завершает вызов без значения
339 Вызывает FilterBar->ActivateAllEnabledFilters(bInActive, {})
340 Вызывает FilterBar->SetFilterActive(InFilter, !bInActive, true)
```

<a id="sym-324151"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::AddFilterWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 343 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::AddFilterWidget(const TSharedRef<FNavigationToolFilter> & InFilter,const TSharedRef<SSequencerFilter> & InFilterWidget)
```

AST · строки 343–353

```
345 Вызывает FilterWidgets.Add(InFilter, InFilterWidget)
346 Вызывает FilterWidgets.KeySort([](const TSharedRef<FNavigationToolFilter>& InFilterA , const TSharedRef<FNavigationToolFilter>& InFilterB) { return InFilterA->GetDisplayName().CompareTo(InFilterB->GetDisplayName()) < 0; })
352 Вызывает AddWidgetToLayout(InFilterWidget)
```

<a id="sym-324152"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::AddFilterWidget::__anon2f7f2a760302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 348 · function

```
UE::SequenceNavigator::SNavigationToolFilterBar::AddFilterWidget::__anon2f7f2a760302(const TSharedRef<FNavigationToolFilter>& InFilterA , const TSharedRef<FNavigationToolFilter>& InFilterB)
```

Лямбда AST · строки 348–350

```
346 Захват лямбды — []
349 Возвращает InFilterA->GetDisplayName().CompareTo(InFilterB->GetDisplayName()) < 0
```

<a id="sym-324153"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::RemoveFilterWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 355 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::RemoveFilterWidget(const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 355–365

```
357 Если (!FilterWidgets.Contains(InFilter))
359   Завершает вызов без значения
362 Вызывает RemoveWidgetFromLayout(FilterWidgets[InFilter])
364 Вызывает FilterWidgets.Remove(InFilter)
```

<a id="sym-324154"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::RemoveAllFilterWidgets

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 367 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::RemoveAllFilterWidgets()
```

AST · строки 367–375

```
369 Перебор — for (const TPair<TSharedRef<FNavigationToolFilter>, TSharedRef<SSequencerFilter>>& FilterPair : FilterWidgets)
371   Вызывает RemoveWidgetFromLayout(FilterPair.Value)
374 Вызывает FilterWidgets.Empty()
```

<a id="sym-324155"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::RemoveAllFilterWidgetsButThis

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 377 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::RemoveAllFilterWidgetsButThis(const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 377–399

```
379 Если (!FilterWidgets.Contains(InFilter))
381   Завершает вызов без значения
384 Перебор — for (const TPair<TSharedRef<FNavigationToolFilter>, TSharedRef<SSequencerFilter>>& FilterPair : FilterWidgets)
386   Если (FilterPair.Key == InFilter)
388     Переходит к следующей итерации — continue;
391   Вызывает RemoveWidgetFromLayout(FilterPair.Value)
394 Объявляет — const TSharedRef<SSequencerFilter> PreviousWidget = FilterWidgets[InFilter];
396 Вызывает FilterWidgets.Empty()
398 Вызывает AddFilterWidget(InFilter, PreviousWidget)
```

<a id="sym-324156"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnEnableAllGroupFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 401 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnEnableAllGroupFilters(bool bEnableAll)
```

AST · строки 401–425

```
403 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
404 Если (!FilterBar.IsValid())
406   Завершает вызов без значения
409 Объявляет — UMovieSceneSequence* const FocusedMovieSequence = FilterBar->GetSequencer().GetFocusedMovieSceneSequence();
410 Если (!FocusedMovieSequence)
412   Завершает вызов без значения
415 Объявляет — UMovieScene* const FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
416 Если (!FocusedMovieScene)
418   Завершает вызов без значения
421 Перебор — for (UMovieSceneNodeGroup* const NodeGroup : FocusedMovieScene->GetNodeGroups())
423   Вызывает NodeGroup->SetEnableFilter(bEnableAll)
```

<a id="sym-324157"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnNodeGroupFilterClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 427 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnNodeGroupFilterClicked(UMovieSceneNodeGroup * NodeGroup)
```

AST · строки 427–433

```
429 Если (NodeGroup)
431   Вызывает NodeGroup->SetEnableFilter(!NodeGroup->GetEnableFilter())
```

<a id="sym-324158"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetWorld

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 435 · function

```
UWorld * UE::SequenceNavigator::SNavigationToolFilterBar::GetWorld() const
```

AST · строки 435–450

```
437 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
438 Если (!FilterBar.IsValid())
440   Возвращает nullptr
443 Объявляет — UObject* const PlaybackContext = FilterBar->GetSequencer().GetPlaybackContext();
444 Если (!PlaybackContext)
446   Возвращает nullptr
449 Возвращает PlaybackContext->GetWorld()
```

<a id="sym-324159"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetSearchBox

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 452 · function

```
TWeakPtr<SSequencerSearchBox> UE::SequenceNavigator::SNavigationToolFilterBar::GetSearchBox() const
```

AST · строки 452–455

```
454 Возвращает WeakSearchBox
```

<a id="sym-324160"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::SetMuted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 457 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::SetMuted(bool bInMuted)
```

AST · строки 457–473

```
459 Если (HorizontalContainerWidget.IsValid())
461   Вызывает HorizontalContainerWidget->SetEnabled(!bInMuted)
464 Если (VerticalContainerWidget.IsValid())
466   Вызывает VerticalContainerWidget->SetEnabled(!bInMuted)
469 Если (WeakSearchBox.IsValid())
471   Вызывает WeakSearchBox.Pin()->SetEnabled(!bInMuted)
```

<a id="sym-324161"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFiltersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 475 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFiltersChanged(const ENavigationToolFilterChange InChangeType,const TSharedRef<FNavigationToolFilter> & InFilter)
```

AST · строки 475–498

```
477 Выбор ветви — switch (InChangeType)
479   Ветка ENavigationToolFilterChange::Enable
480   Ветка ENavigationToolFilterChange::Activate
482     Если (!FilterWidgets.Contains(InFilter))
484       Вызывает CreateAndAddFilterWidget(InFilter)
486     Выходит из ближайшего цикла или switch — break;
488   Ветка ENavigationToolFilterChange::Disable
490     Вызывает RemoveFilterWidget(InFilter)
491     Выходит из ближайшего цикла или switch — break;
493   Ветка ENavigationToolFilterChange::Deactivate
495     Выходит из ближайшего цикла или switch — break;
497 Операция — ;
```

<a id="sym-324162"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::CreateAddCustomTextFilterWindowFromSearch

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 500 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::CreateAddCustomTextFilterWindowFromSearch(const FText & InSearchText)
```

AST · строки 500–509

```
502 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
503 Если (!FilterBar.IsValid())
505   Завершает вызов без значения
508 Вызывает FilterBar->CreateWindow_AddCustomTextFilter(FNavigationToolFilterBar::DefaultNewCustomTextFilterData(InSearchText))
```

<a id="sym-324163"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::CreateFilterWidgetsFromConfig

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 511 · function

```
void UE::SequenceNavigator::SNavigationToolFilterBar::CreateFilterWidgetsFromConfig()
```

AST · строки 511–566

```
513 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = WeakFilterBar.Pin();
514 Если (!FilterBar.IsValid())
516   Завершает вызов без значения
519 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
520 Если (!ToolSettings)
522   Завершает вызов без значения
525 Объявляет — const FName InstanceIdentifier = FilterBar->GetIdentifier();
526 Объявляет — FSequencerFilterBarConfig* const Config = ToolSettings->FindFilterBar(InstanceIdentifier);
527 Если (!Config)
529   Вызывает UE_LOGF(LogSequenceNavigator, Error, "SNavigationToolFilterBar requires that you specify a FilterBarIdentifier to load settings")
530   Завершает вызов без значения
533 Вызывает RemoveAllFilterWidgets()
535 Объявляет — const TSet<TSharedRef<FFilterCategory>> DisplayableCategories = FilterBar->GetConfigCategories();
537 Объявляет — auto LoadFilterFromConfig = [this, &Config, &DisplayableCategories](const TSharedRef<FNavigationToolFilter>& InFilter) { const TSharedPtr<FFilterCategory> FilterCategory = InFilter->GetCategory(); if (FilterCategory.IsValid() && !DisplayableCategories.Contains(FilterCategory.ToSharedRef())) { return; } const FString FilterName = InFilter->GetDisplayName().ToString(); if (!Config->IsFilterEnabled(FilterName)) { return; } if (!FilterWidgets.Contains(InFilter)) { CreateAndAddFilterWidget(InFilter); } };
557 Перебор — for (const TSharedRef<FNavigationToolFilter>& Filter : FilterBar->GetCommonFilters())
559   Вызывает LoadFilterFromConfig(Filter)
562 Перебор — for (const TSharedRef<FNavigationToolFilter_CustomText>& Filter : FilterBar->GetAllCustomTextFilters())
564   Вызывает LoadFilterFromConfig(StaticCastSharedRef<FNavigationToolFilter>(Filter))
```

<a id="sym-324164"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::CreateFilterWidgetsFromConfig::__anon2f7f2a760402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 538 · function

```
UE::SequenceNavigator::SNavigationToolFilterBar::CreateFilterWidgetsFromConfig::__anon2f7f2a760402(const TSharedRef<FNavigationToolFilter>& InFilter)
```

Лямбда AST · строки 538–555

```
537 Захват лямбды — [this, &Config, &DisplayableCategories]
539 Объявляет — const TSharedPtr<FFilterCategory> FilterCategory = InFilter->GetCategory();
540 Если (FilterCategory.IsValid() && !DisplayableCategories.Contains(FilterCategory.ToSharedRef()))
542   Завершает вызов без значения
545 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
546 Если (!Config->IsFilterEnabled(FilterName))
548   Завершает вызов без значения
551 Если (!FilterWidgets.Contains(InFilter))
553   Вызывает CreateAndAddFilterWidget(InFilter)
```

<a id="sym-324165"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnWrapButtonClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.cpp, строка 568 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolFilterBar::OnWrapButtonClicked()
```

AST · строки 568–599

```
570 Объявляет — const TSharedRef<SVerticalBox> VerticalContainer = SNew(SVerticalBox);
572 Объявляет — const int32 NumSlots = HorizontalContainerWidget->NumSlots();
573 Объявляет — int32 SlotIndex = HorizontalContainerWidget->GetClippedIndex();
574 Цикл — for (; SlotIndex < NumSlots; ++SlotIndex)
576   Объявляет — SHorizontalBox::FSlot& Slot = HorizontalContainerWidget->GetSlot(SlotIndex);
578   Операция — VerticalContainer->AddSlot() .AutoHeight() .Padding(1.f) [ Slot.GetWidget() ]
586 Объявляет — const TSharedRef<SBorder> ContainerBorder = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Brushes.Panel"))) .Padding(0.f, 2.f, 2.f, 2.f) [ VerticalContainer ];
593 Возвращает SNew(SBox) .Padding(8.f) [ HorizontalContainerWidget->WrapVerticalListWithHeading(ContainerBorder , FPointerEventHandler::CreateSP(this, &SNavigationToolFilterBar::OnMouseButtonUp)) ]
```

<a id="sym-324166"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 27 · function

```
UE::SequenceNavigator::SNavigationToolFilterBar::SLATE_BEGIN_ARGS(SNavigationToolFilterBar)
```

AST · строки 27–33

```
28 Инициализирует — : _FilterBarLayout(EFilterBarLayout::Vertical) , _FiltersMuted(false) , _CanChangeOrientation(true) , _FilterPillStyle(EFilterPillStyle::Default) , _UseSectionsForCategories(true)
33 Пустое тело функции.
```

<a id="sym-324167"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::SLATE_ARGUMENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 37 · prototype

```
UE::SequenceNavigator::SNavigationToolFilterBar::SLATE_ARGUMENT(TSharedPtr<SSequencerSearchBox>,FilterSearchBox)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
An SFilterSearchBox that can be attached to this filter bar. When provided along with a CreateTextFilter
 delegate, allows the user to save searches from the Search Box as text filters for the filter bar.
NOTE: Will bind a delegate to SFilterSearchBox::OnClickedAddSearchHistoryButton
```

<a id="sym-324168"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 58 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::Construct(const FArguments & InArgs,const TWeakPtr<FNavigationToolFilterBar> & InWeakFilterBar)
```

[Разбор связанной реализации](symbols-0325.md#sym-324128)

<a id="sym-324169"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 61 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolFilterBar::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324131)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-324170"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 64 · prototype

```
TSharedPtr<FNavigationToolFilterBar> UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterBar() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324132)

<a id="sym-324171"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::SetTextFilterString

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 66 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::SetTextFilterString(const FString & InFilterString)
```

[Разбор связанной реализации](symbols-0325.md#sym-324133)

<a id="sym-324172"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterErrorText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 68 · prototype

```
FText UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterErrorText() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324134)

<a id="sym-324173"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 70 · prototype

```
EFilterBarLayout UE::SequenceNavigator::SNavigationToolFilterBar::GetLayout() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324135)

<a id="sym-324174"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::SetLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 71 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::SetLayout(const EFilterBarLayout InFilterBarLayout)
```

[Разбор связанной реализации](symbols-0325.md#sym-324136)

<a id="sym-324175"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::AttachFilterSearchBox

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 73 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::AttachFilterSearchBox(const TSharedPtr<SSequencerSearchBox> & InFilterSearchBox)
```

[Разбор связанной реализации](symbols-0325.md#sym-324137)

<a id="sym-324176"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::HasAnyFilterWidgets

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 75 · prototype

```
bool UE::SequenceNavigator::SNavigationToolFilterBar::HasAnyFilterWidgets() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324138)

<a id="sym-324177"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::CreateAddCustomTextFilterWindowFromSearch

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 77 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::CreateAddCustomTextFilterWindowFromSearch(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0325.md#sym-324162)

<a id="sym-324178"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetSearchBox

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 79 · prototype

```
TWeakPtr<SSequencerSearchBox> UE::SequenceNavigator::SNavigationToolFilterBar::GetSearchBox() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324159)

<a id="sym-324179"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::SetMuted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 82 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::SetMuted(bool bInMuted)
```

[Разбор связанной реализации](symbols-0325.md#sym-324160)

Комментарий исходника

```
Set the state of the filter bar. Muted means that the filters are muted, but the context menu is still enabled and accessible.
```

<a id="sym-324180"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::AddWidgetToLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 85 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::AddWidgetToLayout(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0325.md#sym-324139)

<a id="sym-324181"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::RemoveWidgetFromLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 86 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::RemoveWidgetFromLayout(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-0325.md#sym-324140)

<a id="sym-324182"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::CreateAndAddFilterWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 88 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::CreateAndAddFilterWidget(const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324141)

<a id="sym-324183"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::AddFilterWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 89 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::AddFilterWidget(const TSharedRef<FNavigationToolFilter> & InFilter,const TSharedRef<SSequencerFilter> & InFilterWidget)
```

[Разбор связанной реализации](symbols-0325.md#sym-324151)

<a id="sym-324184"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::RemoveFilterWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 90 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::RemoveFilterWidget(const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324153)

<a id="sym-324185"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::RemoveAllFilterWidgets

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 91 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::RemoveAllFilterWidgets()
```

[Разбор связанной реализации](symbols-0325.md#sym-324154)

<a id="sym-324186"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::RemoveAllFilterWidgetsButThis

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 92 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::RemoveAllFilterWidgetsButThis(const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324155)

<a id="sym-324187"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetWorld

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 94 · prototype

```
UWorld * UE::SequenceNavigator::SNavigationToolFilterBar::GetWorld() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324158)

<a id="sym-324188"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnEnableAllGroupFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 96 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnEnableAllGroupFilters(bool bEnableAll)
```

[Разбор связанной реализации](symbols-0325.md#sym-324156)

<a id="sym-324189"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnNodeGroupFilterClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 97 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnNodeGroupFilterClicked(UMovieSceneNodeGroup * NodeGroup)
```

[Разбор связанной реализации](symbols-0325.md#sym-324157)

<a id="sym-324190"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::CreateFilterWidgetsFromConfig

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 99 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::CreateFilterWidgetsFromConfig()
```

[Разбор связанной реализации](symbols-0325.md#sym-324163)

<a id="sym-324191"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnWrapButtonClicked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 101 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolFilterBar::OnWrapButtonClicked()
```

[Разбор связанной реализации](symbols-0325.md#sym-324165)

<a id="sym-324192"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 103 · prototype

```
FText UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterDisplayName(const TSharedRef<FNavigationToolFilter> InFilter) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324142)

<a id="sym-324193"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterBlockColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 104 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolFilterBar::GetFilterBlockColor(const TSharedRef<FNavigationToolFilter> InFilter) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324148)

<a id="sym-324194"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterToggle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 106 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterToggle(const ECheckBoxState InNewState,const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324143)

<a id="sym-324195"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterCtrlClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 107 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterCtrlClick(const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324144)

<a id="sym-324196"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterAltClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 108 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterAltClick(const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324145)

<a id="sym-324197"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterMiddleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 109 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterMiddleClick(const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324146)

<a id="sym-324198"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 110 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFilterDoubleClick(const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324147)

<a id="sym-324199"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnGetMenuContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 112 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolFilterBar::OnGetMenuContent(const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324149)

<a id="sym-324200"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::ActivateAllButThis

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 114 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::ActivateAllButThis(const bool bInActive,const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324150)

<a id="sym-324201"></a>

## UE::SequenceNavigator::SNavigationToolFilterBar::OnFiltersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolFilterBar.h, строка 116 · prototype

```
void UE::SequenceNavigator::SNavigationToolFilterBar::OnFiltersChanged(const ENavigationToolFilterChange InChangeType,const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324161)

<a id="sym-324202"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 27 · function

```
void UE::SequenceNavigator::SNavigationToolItemColumns::Construct(const FArguments & InArgs,const TSharedRef<FNavigationToolView> & InToolView)
```

AST · строки 27–143

```
29 Записывает в WeakToolView значение InToolView
31 Объявляет — constexpr float SequenceDuration = 0.125f;
32 Вызывает ExpandCurveSequence.AddCurve(0.f, SequenceDuration, ECurveEaseFunction::CubicInOut)
34 Если (const TSharedPtr<FNavigationTool> Tool = StaticCastSharedPtr<FNavigationTool>(InToolView->GetOwnerTool()))
36   Вызывает Tool->OnToolLoaded.AddSP(this, &SNavigationToolItemColumns::OnToolLoaded)
39 Объявляет — TSharedRef<SVerticalBox> VerticalPanel = SNew(SVerticalBox);
41 Записывает в ItemScrollBox значение SNew(SScrollBox) .Orientation(Orient_Vertical) .ScrollBarVisibility(EVisibility::Collapsed)
45 Операция — VerticalPanel->AddSlot() .AutoHeight() [ SNew(SButton) .ButtonStyle(&GetFilterItemMenuButtonStyle()) .ToolTipText(this, &SNavigationToolItemColumns::GetItemMenuButtonToolTip) .OnClicked(this, &SNavigationToolItemColumns::ToggleShowItemColumns) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(TEXT("BTEditor.Graph.BTNode.Decorator.Optional.Icon"))) .DesiredSizeOverride(FVector2D(18.f)) ] ]
59 Операция — VerticalPanel->AddSlot() .AutoHeight() .MaxHeight(3.f) [ SNew(SColorBlock) .Color(FStyleUtils::GetColor(EStyleType::Normal, true).GetSpecifiedColor() * 0.75f) ]
67 Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& ColumnPair : InToolView->GetColumns())
69   Если (ColumnPair.Value->CanHideColumn(ColumnPair.Key))
71     Вызывает AddItemSlot(ColumnPair.Value)
75 Операция — VerticalPanel->AddSlot() .FillHeight(1.f) [ SAssignNew(ItemBox, SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(4.f) [ SNew(SColorBlock) .Color(FStyleUtils::GetColor(EStyleType::Normal, true).GetSpecifiedColor()) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ ItemScrollBox.ToSharedRef() ] ] ]
96 Операция — VerticalPanel->AddSlot() .AutoHeight() .Padding(1.f, 5.f, 1.f, 5.f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(FStyleUtils::GetSlimToolBarStyle().SeparatorThickness) .SeparatorImage(&FStyleUtils::GetSlimToolBarStyle().SeparatorBrush) ]
106 Объявляет — auto AddShortcut = [&VerticalPanel, this](const FSlateBrush* Brush , FOnClicked&& OnClicked , FText&& Tooltip) { VerticalPanel->AddSlot() .AutoHeight() .Padding(4.f, 2.f, 4.f, 2.f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(MoveTemp(OnClicked)) .ToolTipText(MoveTemp(Tooltip)) [ SNew(SImage) .Image(Brush) .DesiredSizeOverride(FVector2D(16.f)) ] ]; };
128 Вызывает AddShortcut(FAppStyle::GetBrush(TEXT("FoliageEditMode.SelectAll")) , FOnClicked::CreateSP(this, &SNavigationToolItemColumns::ShowAll) , LOCTEXT("ShowAllColumns", "Show All Columns"))
132 Вызывает AddShortcut(FAppStyle::GetBrush(TEXT("FoliageEditMode.DeselectAll")) , FOnClicked::CreateSP(this, &SNavigationToolItemColumns::HideAll) , LOCTEXT("HideAllColumns", "Hide All Columns"))
136 Операция — ChildSlot .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.f, 2.f, 0.f, 0.f) [ VerticalPanel ]
```

<a id="sym-324203"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::Construct::__anone3cf1fcb0102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 109 · function

```
UE::SequenceNavigator::SNavigationToolItemColumns::Construct::__anone3cf1fcb0102(const FSlateBrush* Brush , FOnClicked&& OnClicked , FText&& Tooltip)
```

Лямбда AST · строки 109–126

```
106 Захват лямбды — [&VerticalPanel, this]
110 Операция — VerticalPanel->AddSlot() .AutoHeight() .Padding(4.f, 2.f, 4.f, 2.f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(MoveTemp(OnClicked)) .ToolTipText(MoveTemp(Tooltip)) [ SNew(SImage) .Image(Brush) .DesiredSizeOverride(FVector2D(16.f)) ] ]
```

<a id="sym-324204"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::~SNavigationToolItemColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 145 · function

```
UE::SequenceNavigator::SNavigationToolItemColumns::~SNavigationToolItemColumns()
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-324205"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::AddItemSlot

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 149 · function

```
void UE::SequenceNavigator::SNavigationToolItemColumns::AddItemSlot(const TSharedPtr<INavigationToolColumn> & InColumn)
```

AST · строки 149–189

```
151 Если (!InColumn.IsValid())
153   Завершает вызов без значения
156 Объявляет — const FName ColumnId = InColumn->GetColumnId();
157 Объявляет — TMap<FName, TSharedPtr<SWidget>>& Slots = ItemSlots;
159 Если (TSharedPtr<SWidget>* const FoundExistingSlot = Slots.Find(ColumnId))
161   Если (FoundExistingSlot->IsValid())
163     Вызывает ItemScrollBox->RemoveSlot(FoundExistingSlot->ToSharedRef())
167 Объявляет — const TSharedRef<SWidget> Slot = SNew(SCheckBox) .Style(&GetFilterItemCheckboxStyle()) .ToolTipText(InColumn->GetColumnDisplayNameText()) .OnCheckStateChanged(this, &SNavigationToolItemColumns::OnCheckBoxStateChanged, InColumn) .IsChecked(this, &SNavigationToolItemColumns::IsChecked, InColumn) [ SNew(SScaleBox) [ SNew(SImage) .Image(InColumn->GetIconBrush()) .DesiredSizeOverride(FVector2D(16.f)) ] ];
181 Операция — ItemScrollBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ Slot ]
188 Вызывает Slots.Add(ColumnId, Slot)
```

<a id="sym-324206"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::OnToolLoaded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 191 · function

```
void UE::SequenceNavigator::SNavigationToolItemColumns::OnToolLoaded()
```

AST · строки 191–197

```
193 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
195   Вызывает OnExpandItemsChanged(*ToolView)
```

<a id="sym-324207"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::Tick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 199 · function

```
void UE::SequenceNavigator::SNavigationToolItemColumns::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 199–216

```
201 Объявляет — const bool bPlayingSequence = ExpandCurveSequence.IsPlaying();
203 Если (bPlayingSequence)
205   Объявляет — const float Alpha = GetExpandItemsLerp();
206   Вызывает ItemBox->SetRenderOpacity(Alpha)
207   Вызывает ItemBox->SetHeightOverride(Alpha * ItemBoxTargetHeight)
209 Иначе
209   Если (bPlayedSequenceLastTick)
211     Вызывает ItemBox->SetRenderOpacity(static_cast<float>(bItemsExpanded))
212     Вызывает ItemBox->SetHeightOverride(bItemsExpanded ? TAttribute<FOptionalSize>() : 0.f)
215 Записывает в bPlayedSequenceLastTick значение bPlayingSequence
```

<a id="sym-324208"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::GetItemStateColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 218 · function

```
FSlateColor UE::SequenceNavigator::SNavigationToolItemColumns::GetItemStateColor(TSharedPtr<INavigationToolColumn> InColumn) const
```

AST · строки 218–225

```
220 Если (WeakToolView.IsValid() && WeakToolView.Pin()->IsColumnVisible(InColumn))
222   Возвращает FSlateColor(FLinearColor(0.701f, 0.225f, 0.003f))
224 Возвращает FSlateColor::UseForeground()
```

<a id="sym-324209"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::IsChecked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 227 · function

```
ECheckBoxState UE::SequenceNavigator::SNavigationToolItemColumns::IsChecked(TSharedPtr<INavigationToolColumn> InColumn) const
```

AST · строки 227–234

```
229 Если (WeakToolView.IsValid() && WeakToolView.Pin()->IsColumnVisible(InColumn))
231   Возвращает ECheckBoxState::Checked
233 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-324210"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::OnCheckBoxStateChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 236 · function

```
void UE::SequenceNavigator::SNavigationToolItemColumns::OnCheckBoxStateChanged(const ECheckBoxState InNewCheckState,const TSharedPtr<INavigationToolColumn> InColumn) const
```

AST · строки 236–249

```
238 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
240   Если (InNewCheckState == ECheckBoxState::Checked)
242     Вызывает ToolView->ShowColumn(InColumn)
244   Иначе
246     Вызывает ToolView->HideColumn(InColumn)
```

<a id="sym-324211"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::GetExpandItemsLerp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 251 · function

```
float UE::SequenceNavigator::SNavigationToolItemColumns::GetExpandItemsLerp() const
```

AST · строки 251–258

```
253 Если (ExpandCurveSequence.IsPlaying())
255   Возвращает ExpandCurveSequence.GetLerp()
257 Возвращает static_cast<float>(bItemsExpanded)
```

<a id="sym-324212"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::OnExpandItemsChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 260 · function

```
void UE::SequenceNavigator::SNavigationToolItemColumns::OnExpandItemsChanged(const FNavigationToolView & InToolView)
```

AST · строки 260–263

```
262 Записывает в bItemsExpanded значение InToolView.ShouldShowItemColumns()
```

<a id="sym-324213"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::ToggleShowItemColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 265 · function

```
FReply UE::SequenceNavigator::SNavigationToolItemColumns::ToggleShowItemColumns()
```

AST · строки 265–309

```
267 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
268 Если (!ToolView.IsValid())
270   Возвращает FReply::Unhandled()
273 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
275   Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& ColumnPair : ToolView->GetColumns())
277     Вызывает ToolView->HideColumn(ColumnPair.Value)
280   Вызывает ToolView->Refresh()
282   Возвращает FReply::Handled()
285 Вызывает ToolView->ToggleShowItemColumns()
286 Вызывает OnExpandItemsChanged(*ToolView)
288 Объявляет — const float ViewFraction = ItemScrollBox->GetViewFraction();
290 Если (ViewFraction > 0.f)
292   Записывает в ItemBoxTargetHeight значение ItemScrollBox->GetDesiredSize().Y / ViewFraction
294 Иначе
296   Записывает в ItemBoxTargetHeight значение 0.f
299 Если (ToolView->ShouldShowItemColumns())
301   Вызывает ExpandCurveSequence.Play(SharedThis(this))
303 Иначе
305   Вызывает ExpandCurveSequence.PlayReverse(SharedThis(this))
308 Возвращает FReply::Handled()
```

<a id="sym-324214"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::ShowAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 311 · function

```
FReply UE::SequenceNavigator::SNavigationToolItemColumns::ShowAll()
```

AST · строки 311–322

```
313 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
315   Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& ColumnPair : ToolView->GetColumns())
317     Вызывает ToolView->ShowColumn(ColumnPair.Value)
319   Возвращает FReply::Handled()
321 Возвращает FReply::Unhandled()
```

<a id="sym-324215"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::HideAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 324 · function

```
FReply UE::SequenceNavigator::SNavigationToolItemColumns::HideAll()
```

AST · строки 324–335

```
326 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
328   Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& ColumnPair : ToolView->GetColumns())
330     Вызывает ToolView->HideColumn(ColumnPair.Value)
332   Возвращает FReply::Handled()
334 Возвращает FReply::Unhandled()
```

<a id="sym-324216"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::GetItemMenuButtonToolTip

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.cpp, строка 337 · function

```
FText UE::SequenceNavigator::SNavigationToolItemColumns::GetItemMenuButtonToolTip() const
```

AST · строки 337–358

```
339 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
341   Объявляет — FText OutText;
343   Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& ColumnPair : ToolView->GetColumns())
345     Если (ToolView->IsColumnVisible(ColumnPair.Value))
347       Записывает в OutText значение FText::Format(LOCTEXT("ItemColumnText", "{0}\n  {1}"), OutText, ColumnPair.Value->GetColumnDisplayNameText())
351   Возвращает OutText.IsEmpty() ? LOCTEXT("NoColumnsDisplayedTooltip", "No columns displayed") : FText::Format(LOCTEXT("ColumnsDisplayedText", "Columns Displayed: {0}\n\n" "Shift + Click to hide all columns"), OutText)
357 Возвращает FText()
```

<a id="sym-324217"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 21 · function

```
UE::SequenceNavigator::SNavigationToolItemColumns::SLATE_BEGIN_ARGS(SNavigationToolItemColumns)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-324218"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 22 · prototype

```
UE::SequenceNavigator::SNavigationToolItemColumns::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-324219"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::AddItemSlot

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 28 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemColumns::AddItemSlot(const TSharedPtr<INavigationToolColumn> & InColumn)
```

[Разбор связанной реализации](symbols-0325.md#sym-324205)

<a id="sym-324220"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::OnToolLoaded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 30 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemColumns::OnToolLoaded()
```

[Разбор связанной реализации](symbols-0325.md#sym-324206)

<a id="sym-324221"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::Tick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 32 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemColumns::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0325.md#sym-324207)

<a id="sym-324222"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::GetItemStateColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 33 · prototype

```
FSlateColor UE::SequenceNavigator::SNavigationToolItemColumns::GetItemStateColor(TSharedPtr<INavigationToolColumn> InColumn) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324208)

<a id="sym-324223"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::IsChecked

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 35 · prototype

```
ECheckBoxState UE::SequenceNavigator::SNavigationToolItemColumns::IsChecked(TSharedPtr<INavigationToolColumn> InColumn) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324209)

<a id="sym-324224"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::OnCheckBoxStateChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 36 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemColumns::OnCheckBoxStateChanged(const ECheckBoxState InNewCheckState,const TSharedPtr<INavigationToolColumn> InColumn) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324210)

<a id="sym-324225"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::GetExpandItemsLerp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 38 · prototype

```
float UE::SequenceNavigator::SNavigationToolItemColumns::GetExpandItemsLerp() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324211)

<a id="sym-324226"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::OnExpandItemsChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 39 · prototype

```
void UE::SequenceNavigator::SNavigationToolItemColumns::OnExpandItemsChanged(const FNavigationToolView & InToolView)
```

[Разбор связанной реализации](symbols-0325.md#sym-324212)

<a id="sym-324227"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::ToggleShowItemColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 41 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolItemColumns::ToggleShowItemColumns()
```

[Разбор связанной реализации](symbols-0325.md#sym-324213)

<a id="sym-324228"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::ShowAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 43 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolItemColumns::ShowAll()
```

[Разбор связанной реализации](symbols-0325.md#sym-324214)

<a id="sym-324229"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::HideAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 44 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolItemColumns::HideAll()
```

[Разбор связанной реализации](symbols-0325.md#sym-324215)

<a id="sym-324230"></a>

## UE::SequenceNavigator::SNavigationToolItemColumns::GetItemMenuButtonToolTip

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolItemColumns.h, строка 47 · prototype

```
FText UE::SequenceNavigator::SNavigationToolItemColumns::GetItemMenuButtonToolTip() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324216)

<a id="sym-324231"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeRow.cpp, строка 16 · function

```
void UE::SequenceNavigator::SNavigationToolTreeRow::Construct(const FArguments & InArgs,const TSharedRef<FNavigationToolView> & InToolView,const TSharedPtr<SNavigationToolTreeView> & InTreeView,const FNavigationToolViewModelPtr & InItem)
```

AST · строки 16–71

```
21 Записывает в WeakToolView значение InToolView
22 Записывает в WeakTreeView значение InTreeView
23 Записывает в WeakItem значение InItem
24 Записывает в HighlightText значение InArgs._HighlightText
26 Вызывает SetColorAndOpacity(TAttribute<FLinearColor>::CreateSP(&*InToolView, &FNavigationToolView::GetItemBrushColor, InItem))
28 Вызывает SMultiColumnTableRow::Construct(FSuperRowType::FArguments() .Style(&FNavigationToolStyle::Get().GetWidgetStyle<FTableRowStyle>(TEXT("TableViewRow"))) /*.OnCanAcceptDrop_Lambda([this, InToolView](const FDragDropEvent& InDragDropEvent , const EItemDropZone InDropZone , const FNavigationToolViewModelWeakPtr InWeakTargetItem) { const FNavigationToolViewModelWeakPtr WeakTargetItem = InWeakTargetItem.ImplicitPin(); return InToolView->OnCanDrop(InDragDropEvent, InDropZone, WeakTargetItem); })*/ .OnCanAcceptDrop(InToolView, &FNavigationToolView::OnCanDrop) /*.OnDragDetected_Lambda([this, InToolView](const FGeometry& InGeometry, const FPointerEvent& InPointerEvent) { const FNavigationToolViewModelWeakPtr WeakTargetItem = WeakItem.ImplicitPin(); return InToolView->OnDragDetected(InGeometry, InPointerEvent, WeakTargetItem); })*/ .OnDragDetected(InToolView, &FNavigationToolView::OnDragDetected, WeakItem) /*.OnDragEnter_Lambda([this, InToolView](const FDragDropEvent& InDragDropEvent) { //const FNavigationToolViewModelWeakPtr WeakItem = WeakItem.ImplicitPin(); return InToolView->OnDragEnter(InDragDropEvent, WeakItem.ImplicitPin()); })*/ .OnDragEnter(InToolView, &FNavigationToolView::OnDragEnter, WeakItem) /*.OnDragLeave_Lambda([this, InToolView](const FDragDropEvent& InDragDropEvent) { //const FNavigationToolViewModelWeakPtr WeakItem = WeakItem.ImplicitPin(); return InToolView->OnDragLeave(InDragDropEvent, WeakItem.ImplicitPin()); })*/ .OnDragLeave(InToolView, &FNavigationToolView::OnDragLeave, WeakItem) /*.OnAcceptDrop_Lambda([InToolView](const FDragDropEvent& InDragDropEvent , const EItemDropZone InDropZone , const FNavigationToolViewModelWeakPtr InWeakTargetItem) { const FNavigationToolViewModelWeakPtr WeakTargetItem = InWeakTargetItem.ImplicitPin(); return InToolView->OnDrop(InDragDropEvent, InDropZone, WeakTargetItem); })*/ .OnAcceptDrop(InToolView, &FNavigationToolView::OnDrop) .OnDrop(this, &SNavigationToolTreeRow::OnDefaultDrop) , InTreeView.ToSharedRef())
```

<a id="sym-324232"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::GenerateWidgetForColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeRow.cpp, строка 73 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolTreeRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 73–95

```
75 Объявляет — using namespace Sequencer;
77 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
78 Если (!Item.IsValid())
80   Возвращает SNullWidget::NullWidget
83 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
84 Если (!ToolView.IsValid())
86   Возвращает SNullWidget::NullWidget
89 Если (const TSharedPtr<INavigationToolColumn> Column = ToolView->GetColumns().FindRef(InColumnName))
91   Возвращает Column->ConstructRowWidget(Item, ToolView.ToSharedRef(), SharedThis(this))
94 Возвращает SNullWidget::NullWidget
```

<a id="sym-324233"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeRow.cpp, строка 97 · function

```
FReply UE::SequenceNavigator::SNavigationToolTreeRow::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 97–131

```
99 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
100 Если (!Item.IsValid())
102   Возвращает FReply::Unhandled()
105 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
106 Если (!ToolView.IsValid())
108   Возвращает FReply::Unhandled()
112 Если (InPointerEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
114   Объявляет — ENavigationToolItemSelectionFlags Flags = ENavigationToolItemSelectionFlags::IncludeChildren | ENavigationToolItemSelectionFlags::SignalSelectionChange | ENavigationToolItemSelectionFlags::ScrollIntoView;
118   Если (InPointerEvent.IsControlDown())
120     Обновляет Flags операцией |= с ENavigationToolItemSelectionFlags::AppendToCurrentSelection
123   Вызывает ToolView->SelectItems({ Item }, Flags)
125   Вызывает Item->OnSelect()
127   Возвращает FReply::Handled()
130 Возвращает SMultiColumnTableRow::OnMouseButtonUp(InGeometry, InPointerEvent)
```

<a id="sym-324234"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::OnMouseButtonDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeRow.cpp, строка 133 · function

```
FReply UE::SequenceNavigator::SNavigationToolTreeRow::OnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 133–150

```
136 Если (InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
138   Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
140     Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
142       Вызывает Item->OnDoubleClick()
145     Возвращает FReply::Handled()
149 Возвращает SMultiColumnTableRow::OnMouseButtonDoubleClick(InGeometry, InPointerEvent)
```

<a id="sym-324235"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::GetToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeRow.cpp, строка 152 · function

```
TSharedPtr<FNavigationToolView> UE::SequenceNavigator::SNavigationToolTreeRow::GetToolView() const
```

Возвращает результат WeakToolView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает WeakToolView.Pin()
```

<a id="sym-324236"></a>

## UE::SequenceNavigator::SNavigationToolTreeRow::OnDefaultDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeRow.cpp, строка 157 · function

```
FReply UE::SequenceNavigator::SNavigationToolTreeRow::OnDefaultDrop(const FDragDropEvent & InDragDropEvent) const
```

AST · строки 157–166

```
159 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
161   Вызывает ToolView->SetDragIntoTreeRoot(false)
165 Возвращает FReply::Handled()
```

<a id="sym-324237"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 16 · function

```
void UE::SequenceNavigator::SNavigationToolTreeView::Construct(const FArguments & InArgs,const TSharedPtr<FNavigationToolView> & InToolView)
```

AST · строки 16–26

```
18 Записывает в WeakToolView значение InToolView
20 Если (InToolView.IsValid())
22   Вызывает InToolView->SaveColumnState()
25 Вызывает STreeView::Construct(InArgs._TreeViewArgs)
```

<a id="sym-324238"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::GetItemIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 28 · function

```
int32 UE::SequenceNavigator::SNavigationToolTreeView::GetItemIndex(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

AST · строки 28–37

```
30 Если (SListView::HasValidItemsSource())
34   Возвращает SListView::GetItems().Find(InWeakItem)
36 Возвращает INDEX_NONE
```

<a id="sym-324239"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::FocusOnItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 39 · function

```
void UE::SequenceNavigator::SNavigationToolTreeView::FocusOnItem(const FNavigationToolViewModelWeakPtr & InWeakItem)
```

AST · строки 39–43

```
41 Записывает в SelectorItem значение InWeakItem
42 Записывает в RangeSelectionStart значение InWeakItem
```

<a id="sym-324240"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::UpdateItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 45 · function

```
void UE::SequenceNavigator::SNavigationToolTreeView::UpdateItemExpansions(const FNavigationToolViewModelWeakPtr & InWeakItem)
```

AST · строки 45–83

```
47 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
48 Если (!Item.IsValid())
50   Завершает вызов без значения
53 Объявляет — const FSparseItemInfo* const SparseItemInfo = SparseItemInfos.Find(InWeakItem);
55 Объявляет — bool bIsExpanded = false;
56 Объявляет — bool bHasExpandedChildren = false;
58 Если (SparseItemInfo)
60   Записывает в bIsExpanded значение SparseItemInfo->bIsExpanded
61   Записывает в bHasExpandedChildren значение SparseItemInfo->bHasExpandedChildren
65 Если (bIsExpanded || bHasExpandedChildren)
67   Завершает вызов без значения
70 Перебор — for (const FNavigationToolViewModelPtr& ChildItem : Item.AsModel()->GetDescendantsOfType<INavigationToolItem>())
72   Если (IsItemExpanded(ChildItem))
74     Записывает в bHasExpandedChildren значение true
75     Выходит из ближайшего цикла или switch — break;
79 Если (bIsExpanded || bHasExpandedChildren)
81   Вызывает SparseItemInfos.Add(InWeakItem, FSparseItemInfo(bIsExpanded, bHasExpandedChildren))
```

<a id="sym-324241"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Private_SetItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 85 · function

```
void UE::SequenceNavigator::SNavigationToolTreeView::Private_SetItemSelection(const FNavigationToolViewModelWeakPtr InWeakItem,const bool bInShouldBeSelected,const bool bInWasUserDirected)
```

AST · строки 85–103

```
88 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
89 Если (!Item.IsValid())
91   Завершает вызов без значения
94 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
95 Если (!ToolView.IsValid() || ToolView->IsToolLocked() || !ToolView->CanSelectItem(Item))
99   Завершает вызов без значения
102 Вызывает STreeView::Private_SetItemSelection(InWeakItem, bInShouldBeSelected, bInWasUserDirected)
```

<a id="sym-324242"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Private_ClearSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 105 · function

```
void UE::SequenceNavigator::SNavigationToolTreeView::Private_ClearSelection()
```

AST · строки 105–112

```
107 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
108 Если (ToolView.IsValid() && !ToolView->IsToolLocked())
110   Вызывает STreeView::Private_ClearSelection()
```

<a id="sym-324243"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Private_SignalSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 114 · function

```
void UE::SequenceNavigator::SNavigationToolTreeView::Private_SignalSelectionChanged(const ESelectInfo::Type InSelectInfo)
```

AST · строки 114–136

```
116 Вызывает STreeView::Private_SignalSelectionChanged(InSelectInfo)
118 Объявляет — const TItemSet AddedItems = SelectedItems.Difference(PreviousSelectedItems);
119 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakAddedItem : AddedItems)
121   Если (const FNavigationToolViewModelPtr AddedItem = WeakAddedItem.Pin())
123     Вызывает AddedItem->OnItemSelectionChanged(true)
127 Объявляет — const TItemSet RemovedItems = PreviousSelectedItems.Difference(SelectedItems);
128 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakRemovedItem : RemovedItems)
130   Если (const FNavigationToolViewModelPtr RemovedItem = WeakRemovedItem.Pin())
132     Вызывает RemovedItem->OnItemSelectionChanged(false)
135 Записывает в PreviousSelectedItems значение SelectedItems
```

<a id="sym-324244"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Private_UpdateParentHighlights

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 138 · function

```
void UE::SequenceNavigator::SNavigationToolTreeView::Private_UpdateParentHighlights()
```

AST · строки 138–183

```
140 Вызывает this->Private_ClearHighlightedItems()
142 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakSelectedItem : SelectedItems)
144   Объявляет — const FNavigationToolViewModelPtr SelectedItem = WeakSelectedItem.Pin();
145   Если (!SelectedItem.IsValid())
147     Переходит к следующей итерации — continue;
151   Объявляет — const int32 ItemIndex = LinearizedItems.Find(SelectedItem);
152   Если (ItemIndex == INDEX_NONE)
154     Объявляет — FNavigationToolViewModelPtr ParentItem = SelectedItem->GetParent();
155     Цикл с условием — while (ParentItem.IsValid())
157       Если (LinearizedItems.Contains(ParentItem))
159         Вызывает this->SetItemHighlighted(ParentItem, true)
161       Записывает в ParentItem значение ParentItem->GetParent()
163     Переходит к следующей итерации — continue;
166   Если (DenseItemInfos.IsValidIndex(ItemIndex))
168     Объявляет — const FItemInfo& ItemInfo = DenseItemInfos[ItemIndex];
170     Объявляет — int32 ParentIndex = ItemInfo.ParentIndex;
172     Цикл с условием — while (ParentIndex != INDEX_NONE)
174       Объявляет — const FNavigationToolViewModelWeakPtr ParentItem = this->LinearizedItems[ParentIndex];
175       Вызывает this->Private_SetItemHighlighted(ParentItem, true)
177       Объявляет — const FItemInfo& ParentItemInfo = DenseItemInfos[ParentIndex];
179       Записывает в ParentIndex значение ParentItemInfo.ParentIndex
```

<a id="sym-324245"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::OnCursorQuery

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 185 · function

```
FCursorReply UE::SequenceNavigator::SNavigationToolTreeView::OnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

AST · строки 185–193

```
187 Если (IsRightClickScrolling() && InPointerEvent.IsMouseButtonDown(EKeys::MiddleMouseButton))
190   Возвращает FCursorReply::Cursor(EMouseCursor::None)
192 Возвращает STreeView::OnCursorQuery(InGeometry, InPointerEvent)
```

<a id="sym-324246"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::OnMouseMove

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 195 · function

```
FReply UE::SequenceNavigator::SNavigationToolTreeView::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 195–246

```
197 Если (InPointerEvent.IsMouseButtonDown(EKeys::MiddleMouseButton) && !InPointerEvent.IsTouchEvent())
200   Объявляет — FTableViewDimensions CursorDeltaDimensions(Orientation, InPointerEvent.GetCursorDelta());
201   Записывает в CursorDeltaDimensions.LineAxis значение 0.f
203   Объявляет — const float ScrollByAmount = CursorDeltaDimensions.ScrollAxis / InGeometry.Scale;
207   Обновляет AmountScrolledWhileRightMouseDown операцией += с FMath::Abs(ScrollByAmount)
211   Если (IsRightClickScrolling())
214     Если (!bIsScrollingActiveTimerRegistered)
216       Записывает в bIsScrollingActiveTimerRegistered значение true
217       Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SNavigationToolTreeView::UpdateInertialScroll))
220     Обновляет TickScrollDelta операцией -= с ScrollByAmount
222     Объявляет — const float AmountScrolled = this->ScrollBy(InGeometry, -ScrollByAmount, AllowOverscroll);
224     Объявляет — FReply Reply = FReply::Handled();
228     Если (this->HasMouseCapture() == false)
230       Вызывает Reply.CaptureMouse(AsShared()).UseHighPrecisionMouseMovement(AsShared())
231       Записывает в SoftwareCursorPosition значение InGeometry.AbsoluteToLocal(InPointerEvent.GetScreenSpacePosition())
232       Записывает в bShowSoftwareCursor значение true
236     Если (AmountScrolled != 0)
238       Обновляет SoftwareCursorPosition операцией += с CursorDeltaDimensions.ToVector2D()
241     Возвращает Reply
245 Возвращает STreeView::OnMouseMove(InGeometry, InPointerEvent)
```

<a id="sym-324247"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 248 · function

```
FReply UE::SequenceNavigator::SNavigationToolTreeView::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 248–273

```
250 Если (InPointerEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
252   Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
253   Записывает в AmountScrolledWhileRightMouseDown значение 0
254   Записывает в bShowSoftwareCursor значение false
257   Если (HasMouseCapture())
259     Объявляет — const FSlateRect ListScreenSpaceRect = InGeometry.GetLayoutBoundingRect();
260     Объявляет — const FVector2D CursorPosition = InGeometry.LocalToAbsolute(SoftwareCursorPosition);
262     Объявляет — const FIntPoint BestPositionInList( FMath::RoundToInt(FMath::Clamp(CursorPosition.X, ListScreenSpaceRect.Left, ListScreenSpaceRect.Right)), FMath::RoundToInt(FMath::Clamp(CursorPosition.Y, ListScreenSpaceRect.Top, ListScreenSpaceRect.Bottom)) );
267     Вызывает Reply.SetMousePos(BestPositionInList)
270   Возвращает Reply
272 Возвращает STreeView::OnMouseButtonUp(InGeometry, InPointerEvent)
```

<a id="sym-324248"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::OnKeyDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.cpp, строка 275 · function

```
FReply UE::SequenceNavigator::SNavigationToolTreeView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 275–288

```
277 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
279   Вызывает ToolView->UpdateRecentViews()
281   Объявляет — TSharedPtr<FUICommandList> CommandList = ToolView->GetViewCommandList();
282   Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
284     Возвращает FReply::Handled()
287 Возвращает STreeView::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-324249"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 18 · function

```
UE::SequenceNavigator::SNavigationToolTreeView::SLATE_BEGIN_ARGS(SNavigationToolTreeView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-324250"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::SLATE_ARGUMENT

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 19 · prototype

```
UE::SequenceNavigator::SNavigationToolTreeView::SLATE_ARGUMENT(STreeView<FNavigationToolViewModelWeakPtr>::FArguments,TreeViewArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-324251"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::GetItemIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 24 · prototype

```
int32 UE::SequenceNavigator::SNavigationToolTreeView::GetItemIndex(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324238)

<a id="sym-324252"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::FocusOnItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 26 · prototype

```
void UE::SequenceNavigator::SNavigationToolTreeView::FocusOnItem(const FNavigationToolViewModelWeakPtr & InWeakItem)
```

[Разбор связанной реализации](symbols-0325.md#sym-324239)

<a id="sym-324253"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::UpdateItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 28 · prototype

```
void UE::SequenceNavigator::SNavigationToolTreeView::UpdateItemExpansions(const FNavigationToolViewModelWeakPtr & InWeakItem)
```

[Разбор связанной реализации](symbols-0325.md#sym-324240)

<a id="sym-324254"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Private_UpdateParentHighlights

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 31 · prototype

```
void UE::SequenceNavigator::SNavigationToolTreeView::Private_UpdateParentHighlights()
```

[Разбор связанной реализации](symbols-0325.md#sym-324244)

Комментарий исходника

```
~ Begin STreeView
```

<a id="sym-324255"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Private_SetItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 35 · prototype

```
void UE::SequenceNavigator::SNavigationToolTreeView::Private_SetItemSelection(const FNavigationToolViewModelWeakPtr InWeakItem,const bool bInShouldBeSelected,const bool bInWasUserDirected=false)
```

[Разбор связанной реализации](symbols-0325.md#sym-324241)

Комментарий исходника

```
~ Begin ITypedTableView
```

<a id="sym-324256"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Private_SignalSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 37 · prototype

```
void UE::SequenceNavigator::SNavigationToolTreeView::Private_SignalSelectionChanged(const ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0325.md#sym-324243)

<a id="sym-324257"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::Private_ClearSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 38 · prototype

```
void UE::SequenceNavigator::SNavigationToolTreeView::Private_ClearSelection()
```

[Разбор связанной реализации](symbols-0325.md#sym-324242)

<a id="sym-324258"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::OnCursorQuery

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 42 · prototype

```
FCursorReply UE::SequenceNavigator::SNavigationToolTreeView::OnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324245)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-324259"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::OnMouseMove

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 43 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTreeView::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324246)

<a id="sym-324260"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::OnMouseButtonUp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 44 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTreeView::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324247)

<a id="sym-324261"></a>

## UE::SequenceNavigator::SNavigationToolTreeView::OnKeyDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolTreeView.h, строка 45 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolTreeView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324248)

<a id="sym-324262"></a>

## UE::SequenceNavigator::ExtractAssetSearchFilterTerms

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 29 · function

```
void UE::SequenceNavigator::ExtractAssetSearchFilterTerms(const FText & SearchText,FString * OutFilterKey,FString * OutFilterValue,int32 * OutSuggestionInsertionIndex)
```

AST · строки 29–113

```
31 Объявляет — const FString SearchString = SearchText.ToString();
33 Если (OutFilterKey)
35   Вызывает OutFilterKey->Reset()
37 Если (OutFilterValue)
39   Вызывает OutFilterValue->Reset()
41 Если (OutSuggestionInsertionIndex)
43   Записывает в *OutSuggestionInsertionIndex значение SearchString.Len()
47 Объявляет — FTextFilterExpressionEvaluator LocalFilter(ETextFilterExpressionEvaluatorMode::Complex);
48 Вызывает LocalFilter.SetFilterText(SearchText)
53 Объявляет — const TArray<FExpressionToken>& FilterTokens = LocalFilter.GetFilterExpressionTokens();
54 Если (FilterTokens.Num() > 0)
56   Объявляет — const FExpressionToken& LastToken = FilterTokens.Last();
59   Если (LastToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
61     Если (OutFilterValue)
63       Записывает в *OutFilterValue значение LastToken.Context.GetString()
65     Если (OutSuggestionInsertionIndex)
67       Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, LastToken.Context.GetCharacterIndex())
70     Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 2))
72       Объявляет — const FExpressionToken& ComparisonToken = FilterTokens[FilterTokens.Num() - 2];
73       Если (ComparisonToken.Node.Cast<TextFilterExpressionParser::FEqual>())
75         Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 3))
77           Объявляет — const FExpressionToken& KeyToken = FilterTokens[FilterTokens.Num() - 3];
78           Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
80             Если (OutFilterKey)
82               Записывает в *OutFilterKey значение KeyToken.Context.GetString()
84             Если (OutSuggestionInsertionIndex)
86               Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, KeyToken.Context.GetCharacterIndex())
94   Иначе
94     Если (LastToken.Node.Cast<TextFilterExpressionParser::FEqual>())
96       Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 2))
98         Объявляет — const FExpressionToken& KeyToken = FilterTokens[FilterTokens.Num() - 2];
99         Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
101           Если (OutFilterKey)
103             Записывает в *OutFilterKey значение KeyToken.Context.GetString()
105           Если (OutSuggestionInsertionIndex)
107             Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, KeyToken.Context.GetCharacterIndex())
```

<a id="sym-324263"></a>

## UE::SequenceNavigator::SNavigationToolView::Construct

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 115 · function

```
void UE::SequenceNavigator::SNavigationToolView::Construct(const FArguments & InArgs,const TSharedRef<FNavigationToolView> & InToolView)
```

AST · строки 115–130

```
117 Записывает в WeakToolView значение InToolView
119 Записывает в ToolbarMenu значение MakeShared<FNavigationToolToolbarMenu>()
121 Если (const TSharedPtr<FNavigationToolFilterBar> FilterBar = InToolView->GetFilterBar())
123   Вызывает FilterBar->OnActivationStateChanged().AddSP(this, &SNavigationToolView::OnFilterActivationChanged)
124   Вызывает FilterBar->OnVisibilityChanged().AddSP(this, &SNavigationToolView::OnFilterVisibilityChanged)
125   Вызывает FilterBar->OnLayoutChanged().AddSP(this, &SNavigationToolView::OnFilterLayoutChanged)
126   Вызывает FilterBar->OnFiltersChanged().AddSP(this, &SNavigationToolView::OnFiltersChanged)
129 Вызывает RebuildWidget(true)
```

<a id="sym-324264"></a>

## UE::SequenceNavigator::SNavigationToolView::RebuildWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 132 · function

```
void UE::SequenceNavigator::SNavigationToolView::RebuildWidget(const bool bInReconstructColumns)
```

AST · строки 132–161

```
134 Записывает в bIsEnterLastKeyPressed значение false
136 Если (!HeaderRowWidget.IsValid())
138   Записывает в HeaderRowWidget значение SNew(SHeaderRow) .CanSelectGeneratedColumn(true)
142 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
144   Если (const TSharedPtr<FNavigationToolFilterBar> FilterBar = ToolView->GetFilterBar())
146     Записывает в FilterBarWidget значение FilterBar->GenerateWidget()
150 Если (bInReconstructColumns)
152   Вызывает ReconstructColumns()
155 Операция — ChildSlot [ ConstructSplitterContent() ]
160 Вызывает RequestTreeRefresh()
```

<a id="sym-324265"></a>

## UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 163 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent()
```

AST · строки 163–221

```
165 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
166 Если (!ToolView.IsValid())
168   Возвращает SNullWidget::NullWidget
171 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = ToolView->GetFilterBar();
172 Если (!FilterBar.IsValid())
174   Возвращает SNullWidget::NullWidget
177 Вызывает RebuildSearchAndFilterRow()
179 Если (!FilterBar->ShouldShowFilterBarWidget() || GetFilterBarLayout() == EFilterBarLayout::Horizontal)
182   Возвращает ConstructMainContent()
185 Объявляет — const TSharedRef<SNavigationToolFilterBar> FilterBarWidgetRef = FilterBarWidget.ToSharedRef();
187 Возвращает SNew(SSplitter) .Orientation(Orient_Horizontal) .OnSplitterFinishedResizing_Lambda([this]() { if (UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>()) { ToolSettings->SaveConfig(); } }) + SSplitter::Slot() .Value(TAttribute<float>::CreateLambda([this]() { if (const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>()) { return ToolSettings->GetLastFilterBarSizeCoefficient(); } return 0.f; })) .OnSlotResized_Lambda([this](const float InNewCoefficient) { if (UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>()) { ToolSettings->SetLastFilterBarSizeCoefficient(InNewCoefficient, false); } }) [ SFilterBarClippingHorizontalBox::WrapVerticalListWithHeading(FilterBarWidgetRef , FPointerEventHandler::CreateSP(FilterBarWidgetRef, &SNavigationToolFilterBar::OnMouseButtonUp)) ] + SSplitter::Slot() .Value(0.94f) [ ConstructMainContent() ]
```

<a id="sym-324266"></a>

## UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent::__anon7e0c24360102

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 190 · function

```
UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent::__anon7e0c24360102()
```

Лямбда AST · строки 190–195

```
189 Захват лямбды — [this]
191 Если (UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>())
193   Вызывает ToolSettings->SaveConfig()
```

<a id="sym-324267"></a>

## UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent::__anon7e0c24360202

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 198 · function

```
UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent::__anon7e0c24360202()
```

Лямбда AST · строки 198–204

```
197 Захват лямбды — [this]
199 Если (const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>())
201   Возвращает ToolSettings->GetLastFilterBarSizeCoefficient()
203 Возвращает 0.f
```

<a id="sym-324268"></a>

## UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent::__anon7e0c24360302

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 206 · function

```
UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent::__anon7e0c24360302(const float InNewCoefficient)
```

Лямбда AST · строки 206–211

```
205 Захват лямбды — [this]
207 Если (UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>())
209   Вызывает ToolSettings->SetLastFilterBarSizeCoefficient(InNewCoefficient, false)
```

<a id="sym-324269"></a>

## UE::SequenceNavigator::SNavigationToolView::ConstructMainContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 223 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolView::ConstructMainContent()
```

AST · строки 223–300

```
225 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
226 Если (!ToolView.IsValid())
228   Возвращает SNullWidget::NullWidget
231 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = ToolView->GetFilterBar();
232 Если (!FilterBar.IsValid())
234   Возвращает SNullWidget::NullWidget
237 Объявляет — const TSharedRef<FNavigationToolView> ToolViewRef = ToolView.ToSharedRef();
239 Объявляет — const TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ ToolbarMenu->CreateToolbar(ToolViewRef) ];
248 Если (FilterBar->ShouldShowFilterBarWidget() && GetFilterBarLayout() == EFilterBarLayout::Horizontal)
251   Операция — VerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(FMargin(0, -1, 0, 1)) [ FilterBarWidget.ToSharedRef() ]
261 Операция — VerticalBox->AddSlot() .FillHeight(1.f) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TreeBorder, SBorder) .BorderImage(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>(TEXT("SceneOutliner.TableViewRow")).DropIndicator_Onto) .Visibility(EVisibility::Hidden) ] + SOverlay::Slot() .HAlign(HAlign_Fill) [ SAssignNew(TreeView, SNavigationToolTreeView, ToolViewRef) .TreeViewArgs(STreeView<FNavigationToolViewModelWeakPtr>::FArguments() .HeaderRow(HeaderRowWidget) .TreeItemsSource(&ToolViewRef->GetRootVisibleItems()) .OnGetChildren(ToolViewRef, &FNavigationToolView::GetChildrenOfItem) .OnGenerateRow(this, &SNavigationToolView::OnItemGenerateRow) .OnSelectionChanged(this, &SNavigationToolView::OnItemSelectionChanged) .OnExpansionChanged(ToolViewRef, &FNavigationToolView::OnItemExpansionChanged) .OnContextMenuOpening(ToolViewRef, &FNavigationToolView::CreateItemContextMenu) .OnSetExpansionRecursive(ToolViewRef, &FNavigationToolView::SetItemExpansionRecursive) .HighlightParentNodesForSelection(true) .AllowInvisibleItemSelection(true) // To select items that are still collapsed .SelectionMode(ESelectionMode::Multi) .OnItemToString_Debug_Lambda([](const FNavigationToolViewModelWeakPtr& InWeakItem) { const FNavigationToolViewModelPtr Item = InWeakItem.Pin(); return Item.IsValid() ? Item->GetItemId().GetStringId() : FString(); }) ) ] ]
299 Возвращает VerticalBox
```

<a id="sym-324270"></a>

## UE::SequenceNavigator::SNavigationToolView::ConstructMainContent::__anon7e0c24360402

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 291 · function

```
UE::SequenceNavigator::SNavigationToolView::ConstructMainContent::__anon7e0c24360402(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 291–294

```
290 Захват лямбды — []
292 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
293 Возвращает Item.IsValid() ? Item->GetItemId().GetStringId() : FString()
```

<a id="sym-324271"></a>

## UE::SequenceNavigator::SNavigationToolView::RebuildSearchAndFilterRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 302 · function

```
void UE::SequenceNavigator::SNavigationToolView::RebuildSearchAndFilterRow()
```

AST · строки 302–341

```
304 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
305 Если (!ToolView.IsValid())
307   Завершает вызов без значения
310 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = ToolView->GetFilterBar();
311 Если (!FilterBar.IsValid())
313   Завершает вызов без значения
316 Объявляет — const TSharedRef<FNavigationToolView> ToolViewRef = ToolView.ToSharedRef();
318 Если (!SearchAndFilterRow.IsValid())
320   Записывает в SearchAndFilterRow значение SNew(SVerticalBox)
323 Вызывает SearchAndFilterRow->ClearChildren()
325 Операция — SearchAndFilterRow->AddSlot() .AutoHeight() [ ToolbarMenu->CreateToolbar(ToolViewRef) ]
331 Если (FilterBar->ShouldShowFilterBarWidget() && GetFilterBarLayout() == EFilterBarLayout::Horizontal)
334   Операция — SearchAndFilterRow->AddSlot() .AutoHeight() .Padding(0) [ FilterBarWidget.ToSharedRef() ]
```

<a id="sym-324272"></a>

## UE::SequenceNavigator::SNavigationToolView::ReconstructColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 343 · function

```
void UE::SequenceNavigator::SNavigationToolView::ReconstructColumns()
```

AST · строки 343–391

```
345 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
346 Если (!ToolView.IsValid())
348   Завершает вызов без значения
351 Объявляет — const TSharedPtr<INavigationTool> OwnerTool = ToolView->GetOwnerTool();
352 Если (!OwnerTool.IsValid())
354   Завершает вызов без значения
357 Вызывает HeaderRowWidget->ClearColumns()
360 Перебор — for (const TPair<FName, TSharedPtr<INavigationToolColumn>>& Pair : ToolView->GetColumns())
362   Вызывает OwnerTool->ForEachProvider([this, &ToolView, &OwnerTool, &Pair] (const TSharedRef<FNavigationToolProvider>& InProvider) { const TSharedPtr<INavigationToolColumn>& Column = Pair.Value; if (!Column.IsValid()) { return true; } const FName ColumnId = Pair.Key; bool bColumnVisible = Column->ShouldShowColumnByDefault(); float ColumnWidth = Column->GetFillWidth(); if (FNavigationToolViewSaveState* const ToolViewSaveState = InProvider->GetViewSaveState(*OwnerTool, ToolView->GetToolViewId())) { if (const FNavigationToolViewColumnSaveState* const ColumnState = ToolViewSaveState->ColumnsState.Find(ColumnId)) { bColumnVisible = ColumnState->bVisible; ColumnWidth = ColumnState->Size; } } HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn(ToolView.ToSharedRef(), ColumnWidth)); HeaderRowWidget->SetShowGeneratedColumn(ColumnId, bColumnVisible); return true; })
```

<a id="sym-324273"></a>

## UE::SequenceNavigator::SNavigationToolView::ReconstructColumns::__anon7e0c24360502

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 364 · function

```
UE::SequenceNavigator::SNavigationToolView::ReconstructColumns::__anon7e0c24360502(const TSharedRef<FNavigationToolProvider>& InProvider)
```

Лямбда AST · строки 364–389

```
362 Захват лямбды — [this, &ToolView, &OwnerTool, &Pair]
365 Объявляет — const TSharedPtr<INavigationToolColumn>& Column = Pair.Value;
366 Если (!Column.IsValid())
368   Возвращает true
371 Объявляет — const FName ColumnId = Pair.Key;
373 Объявляет — bool bColumnVisible = Column->ShouldShowColumnByDefault();
374 Объявляет — float ColumnWidth = Column->GetFillWidth();
376 Если (FNavigationToolViewSaveState* const ToolViewSaveState = InProvider->GetViewSaveState(*OwnerTool, ToolView->GetToolViewId()))
378   Если (const FNavigationToolViewColumnSaveState* const ColumnState = ToolViewSaveState->ColumnsState.Find(ColumnId))
380     Записывает в bColumnVisible значение ColumnState->bVisible
381     Записывает в ColumnWidth значение ColumnState->Size
385 Вызывает HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn(ToolView.ToSharedRef(), ColumnWidth))
386 Вызывает HeaderRowWidget->SetShowGeneratedColumn(ColumnId, bColumnVisible)
388 Возвращает true
```

<a id="sym-324274"></a>

## UE::SequenceNavigator::SNavigationToolView::GetFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 393 · function

```
TSharedPtr<FNavigationToolFilterBar> UE::SequenceNavigator::SNavigationToolView::GetFilterBar() const
```

AST · строки 393–400

```
395 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
397   Возвращает ToolView->GetFilterBar()
399 Возвращает nullptr
```

<a id="sym-324275"></a>

## UE::SequenceNavigator::SNavigationToolView::IsColumnVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 402 · function

```
bool UE::SequenceNavigator::SNavigationToolView::IsColumnVisible(const FName InColumnId) const
```

AST · строки 402–405

```
404 Возвращает HeaderRowWidget.IsValid() ? HeaderRowWidget->IsColumnVisible(InColumnId) : false
```

<a id="sym-324276"></a>

## UE::SequenceNavigator::SNavigationToolView::ShowHideColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 407 · function

```
void UE::SequenceNavigator::SNavigationToolView::ShowHideColumn(const FName InColumnId,const bool bInVisible)
```

AST · строки 407–413

```
409 Если (HeaderRowWidget.IsValid())
411   Вызывает HeaderRowWidget->SetShowGeneratedColumn(InColumnId, bInVisible)
```

<a id="sym-324277"></a>

## UE::SequenceNavigator::SNavigationToolView::SetColumnWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 415 · function

```
void UE::SequenceNavigator::SNavigationToolView::SetColumnWidth(const FName InColumnId,const float InWidth)
```

AST · строки 415–421

```
417 Если (HeaderRowWidget.IsValid())
419   Вызывает HeaderRowWidget->SetColumnWidth(InColumnId, InWidth)
```

<a id="sym-324278"></a>

## UE::SequenceNavigator::SNavigationToolView::RequestTreeRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 423 · function

```
void UE::SequenceNavigator::SNavigationToolView::RequestTreeRefresh()
```

AST · строки 423–427

```
425 Вызывает check(TreeView.IsValid())
426 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-324279"></a>

## UE::SequenceNavigator::SNavigationToolView::SetItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 429 · function

```
void UE::SequenceNavigator::SNavigationToolView::SetItemSelection(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const bool bInSignalSelectionChange)
```

AST · строки 429–450

```
432 Если (bSelectingItems)
434   Завершает вызов без значения
437 Объявляет — TGuardValue<bool> Guard(bSelectingItems, true);
439 Вызывает TreeView->Private_ClearSelection()
441 Если (!InWeakItems.IsEmpty())
443   Вызывает TreeView->SetItemSelection(InWeakItems, true, ESelectInfo::Type::Direct)
446 Если (bInSignalSelectionChange)
448   Вызывает TreeView->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
```

<a id="sym-324280"></a>

## UE::SequenceNavigator::SNavigationToolView::OnItemSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 452 · function

```
void UE::SequenceNavigator::SNavigationToolView::OnItemSelectionChanged(const FNavigationToolViewModelWeakPtr InWeakItem,const ESelectInfo::Type InSelectionType)
```

AST · строки 452–464

```
455 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
456 Если (!ToolView.IsValid())
458   Завершает вызов без значения
461 Объявляет — const TArray<FNavigationToolViewModelWeakPtr> WeakSelectedItems = TreeView->GetSelectedItems();
462 Объявляет — const bool bUpdateModeTools = InSelectionType != ESelectInfo::Type::Direct;
463 Вызывает ToolView->NotifyItemSelectionChanged(WeakSelectedItems, InWeakItem.Pin(), bUpdateModeTools)
```

<a id="sym-324281"></a>

## UE::SequenceNavigator::SNavigationToolView::ScrollItemIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 466 · function

```
void UE::SequenceNavigator::SNavigationToolView::ScrollItemIntoView(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

Передаёт управление TreeView->RequestScrollIntoView с аргументами InWeakItem. Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает TreeView->RequestScrollIntoView(InWeakItem)
```

<a id="sym-324282"></a>

## UE::SequenceNavigator::SNavigationToolView::IsItemExpanded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 471 · function

```
bool UE::SequenceNavigator::SNavigationToolView::IsItemExpanded(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

Возвращает результат TreeView->IsItemExpanded с аргументами InWeakItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает TreeView->IsItemExpanded(InWeakItem)
```

<a id="sym-324283"></a>

## UE::SequenceNavigator::SNavigationToolView::SetItemExpansion

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 476 · function

```
void UE::SequenceNavigator::SNavigationToolView::SetItemExpansion(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInExpand) const
```

Передаёт управление TreeView->SetItemExpansion с аргументами InWeakItem, bInExpand. Сам вызов записан как отдельная инструкция.

AST · строки 476–479

```
478 Вызывает TreeView->SetItemExpansion(InWeakItem, bInExpand)
```

<a id="sym-324284"></a>

## UE::SequenceNavigator::SNavigationToolView::UpdateItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 481 · function

```
void UE::SequenceNavigator::SNavigationToolView::UpdateItemExpansions(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

Передаёт управление TreeView->UpdateItemExpansions с аргументами InWeakItem. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает TreeView->UpdateItemExpansions(InWeakItem)
```

<a id="sym-324285"></a>

## UE::SequenceNavigator::SNavigationToolView::OnItemGenerateRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 486 · function

```
TSharedRef<ITableRow> UE::SequenceNavigator::SNavigationToolView::OnItemGenerateRow(const FNavigationToolViewModelWeakPtr InWeakItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 486–500

```
489 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
490 Вызывает check(ToolView.IsValid())
492 Объявляет — const FNavigationToolViewModelPtr Item = InWeakItem.Pin();
493 Вызывает check(Item.IsValid())
495 Объявляет — const TSharedPtr<FNavigationToolFilterBar> FilterBar = GetFilterBar();
496 Вызывает check(FilterBar.IsValid())
498 Возвращает SNew(SNavigationToolTreeRow, ToolView.ToSharedRef(), TreeView, Item) .HighlightText(FilterBar->GetTextFilter(), &FNavigationToolFilter_Text::GetRawFilterText)
```

<a id="sym-324286"></a>

## UE::SequenceNavigator::SNavigationToolView::SetKeyboardFocus

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 502 · function

```
void UE::SequenceNavigator::SNavigationToolView::SetKeyboardFocus() const
```

AST · строки 502–511

```
504 Если (SupportsKeyboardFocus())
506   Объявляет — FWidgetPath TreeViewWidgetPath;
508   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(TreeView.ToSharedRef(), TreeViewWidgetPath)
509   Вызывает FSlateApplication::Get().SetKeyboardFocus(TreeViewWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-324287"></a>

## UE::SequenceNavigator::SNavigationToolView::OnMouseEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 513 · function

```
void UE::SequenceNavigator::SNavigationToolView::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 513–520

```
515 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
517   Вызывает ToolView->UpdateRecentViews()
519 Вызывает SCompoundWidget::OnMouseEnter(InGeometry, InPointerEvent)
```

<a id="sym-324288"></a>

## UE::SequenceNavigator::SNavigationToolView::OnKeyDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 522 · function

```
FReply UE::SequenceNavigator::SNavigationToolView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 522–536

```
524 Записывает в bIsEnterLastKeyPressed значение InKeyEvent.GetKey() == EKeys::Enter
525 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
527   Вызывает ToolView->UpdateRecentViews()
529   Объявляет — TSharedPtr<FUICommandList> CommandList = ToolView->GetBaseCommandList();
530   Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
532     Возвращает FReply::Handled()
535 Возвращает SCompoundWidget::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-324289"></a>

## UE::SequenceNavigator::SNavigationToolView::OnDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 538 · function

```
FReply UE::SequenceNavigator::SNavigationToolView::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 538–547

```
540 Объявляет — const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin();
541 Если (!ToolView.IsValid())
543   Возвращает FReply::Unhandled()
546 Возвращает ToolView->OnDrop(InDragDropEvent, EItemDropZone::OntoItem, nullptr)
```

<a id="sym-324290"></a>

## UE::SequenceNavigator::SNavigationToolView::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 549 · function

```
void UE::SequenceNavigator::SNavigationToolView::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 549–569

```
551 Если (TSharedPtr<FNavigationToolItemDragDropOp> ItemDragDropOp = InDragDropEvent.GetOperationAs<FNavigationToolItemDragDropOp>())
553   Объявляет — bool bIsDragFromThisToolView = ItemDragDropOp->GetToolView() == WeakToolView;
554   Объявляет — bool bContainedItemDragDropOp = ItemDragDropOps.Remove(ItemDragDropOp) > 0;
559   Если (bIsDragFromThisToolView && !bContainedItemDragDropOp)
561     Завершает вызов без значения
565 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
567   Вызывает ToolView->OnDragEnter(InDragDropEvent, nullptr)
```

<a id="sym-324291"></a>

## UE::SequenceNavigator::SNavigationToolView::OnDragLeave

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 571 · function

```
void UE::SequenceNavigator::SNavigationToolView::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

AST · строки 571–582

```
573 Если (const TSharedPtr<FNavigationToolItemDragDropOp> ItemDragDropOp = InDragDropEvent.GetOperationAs<FNavigationToolItemDragDropOp>())
575   Вызывает ItemDragDropOps.Add(ItemDragDropOp)
578 Если (const TSharedPtr<FNavigationToolView> ToolView = WeakToolView.Pin())
580   Вызывает ToolView->OnDragLeave(InDragDropEvent, nullptr)
```

<a id="sym-324292"></a>

## UE::SequenceNavigator::SNavigationToolView::SetTreeBorderVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 584 · function

```
void UE::SequenceNavigator::SNavigationToolView::SetTreeBorderVisibility(const bool bInVisible)
```

Передаёт управление TreeBorder->SetVisibility с аргументами bInVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает TreeBorder->SetVisibility(bInVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden)
```

<a id="sym-324293"></a>

## UE::SequenceNavigator::SNavigationToolView::GenerateColumnState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 589 · function

```
void UE::SequenceNavigator::SNavigationToolView::GenerateColumnState(const FName InColumnId,FNavigationToolViewColumnSaveState & OutColumnState)
```

AST · строки 589–600

```
591 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRowWidget->GetColumns())
593   Если (Column.ColumnId == InColumnId)
595     Записывает в OutColumnState.bVisible значение Column.bIsVisible
596     Записывает в OutColumnState.Size значение Column.GetWidth()
597     Завершает вызов без значения
```

<a id="sym-324294"></a>

## UE::SequenceNavigator::SNavigationToolView::GenerateColumnStateMap

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 602 · function

```
void UE::SequenceNavigator::SNavigationToolView::GenerateColumnStateMap(TMap<FName,FNavigationToolViewColumnSaveState> & OutStateMap)
```

AST · строки 602–614

```
604 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = HeaderRowWidget->GetColumns();
605 Вызывает OutStateMap.Empty(Columns.Num())
607 Перебор — for (const SHeaderRow::FColumn& Column : Columns)
609   Объявляет — FNavigationToolViewColumnSaveState NewColumnState;
610   Записывает в NewColumnState.bVisible значение Column.bIsVisible
611   Записывает в NewColumnState.Size значение Column.GetWidth()
612   Вызывает OutStateMap.Add(Column.ColumnId, NewColumnState)
```

<a id="sym-324295"></a>

## UE::SequenceNavigator::SNavigationToolView::GetFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 616 · function

```
EFilterBarLayout UE::SequenceNavigator::SNavigationToolView::GetFilterBarLayout() const
```

AST · строки 616–624

```
618 Объявляет — const UNavigationToolSettings* const ToolSettings = GetDefault<UNavigationToolSettings>();
619 Если (ensure(ToolSettings))
621   Возвращает ToolSettings->GetFilterBarLayout()
623 Возвращает EFilterBarLayout::Vertical
```

<a id="sym-324296"></a>

## UE::SequenceNavigator::SNavigationToolView::SetFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 626 · function

```
void UE::SequenceNavigator::SNavigationToolView::SetFilterBarLayout(const EFilterBarLayout InLayout)
```

AST · строки 626–635

```
628 Объявляет — UNavigationToolSettings* const ToolSettings = GetMutableDefault<UNavigationToolSettings>();
629 Если (ensure(ToolSettings))
631   Вызывает ToolSettings->SetFilterBarLayout(InLayout)
634 Вызывает RebuildWidget()
```

<a id="sym-324297"></a>

## UE::SequenceNavigator::SNavigationToolView::OnFilterActivationChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 637 · function

```
void UE::SequenceNavigator::SNavigationToolView::OnFilterActivationChanged()
```

Передаёт управление RebuildWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 637–640

```
639 Вызывает RebuildWidget()
```

<a id="sym-324298"></a>

## UE::SequenceNavigator::SNavigationToolView::OnFilterVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 642 · function

```
void UE::SequenceNavigator::SNavigationToolView::OnFilterVisibilityChanged(bool bInIsVisible)
```

Передаёт управление RebuildWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 642–645

```
644 Вызывает RebuildWidget()
```

<a id="sym-324299"></a>

## UE::SequenceNavigator::SNavigationToolView::OnFilterLayoutChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 647 · function

```
void UE::SequenceNavigator::SNavigationToolView::OnFilterLayoutChanged(EFilterBarLayout InLayout)
```

Передаёт управление RebuildWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 647–650

```
649 Вызывает RebuildWidget()
```

<a id="sym-324300"></a>

## UE::SequenceNavigator::SNavigationToolView::OnFiltersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.cpp, строка 652 · function

```
void UE::SequenceNavigator::SNavigationToolView::OnFiltersChanged(const ENavigationToolFilterChange InChangeType,const TSharedRef<FNavigationToolFilter> & InFilter)
```

Передаёт управление RebuildWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 652–656

```
655 Вызывает RebuildWidget()
```

<a id="sym-324301"></a>

## UE::SequenceNavigator::SNavigationToolView::SLATE_BEGIN_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 30 · function

```
UE::SequenceNavigator::SNavigationToolView::SLATE_BEGIN_ARGS(SNavigationToolView)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-324302"></a>

## UE::SequenceNavigator::SNavigationToolView::SLATE_END_ARGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 31 · prototype

```
UE::SequenceNavigator::SNavigationToolView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-324303"></a>

## UE::SequenceNavigator::SNavigationToolView::GetTreeView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 35 · function

```
TSharedPtr<SNavigationToolTreeView> UE::SequenceNavigator::SNavigationToolView::GetTreeView() const
```

AST · строки 35–35

```
35 Возвращает TreeView
```

<a id="sym-324304"></a>

## UE::SequenceNavigator::SNavigationToolView::RebuildWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 38 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::RebuildWidget(const bool bInReconstructColumns=false)
```

[Разбор связанной реализации](symbols-0325.md#sym-324264)

Комментарий исходника

```
Rebuilds the entire widget. Needs to be called when the filter bar layout changes.
```

<a id="sym-324305"></a>

## UE::SequenceNavigator::SNavigationToolView::ReconstructColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 40 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::ReconstructColumns()
```

[Разбор связанной реализации](symbols-0325.md#sym-324272)

<a id="sym-324306"></a>

## UE::SequenceNavigator::SNavigationToolView::IsColumnVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 42 · prototype

```
bool UE::SequenceNavigator::SNavigationToolView::IsColumnVisible(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324275)

<a id="sym-324307"></a>

## UE::SequenceNavigator::SNavigationToolView::ShowHideColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 43 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::ShowHideColumn(const FName InColumnId,const bool bInVisible)
```

[Разбор связанной реализации](symbols-0325.md#sym-324276)

<a id="sym-324308"></a>

## UE::SequenceNavigator::SNavigationToolView::SetColumnWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 45 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::SetColumnWidth(const FName InColumnId,const float InWidth)
```

[Разбор связанной реализации](symbols-0325.md#sym-324277)

<a id="sym-324309"></a>

## UE::SequenceNavigator::SNavigationToolView::RequestTreeRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 47 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::RequestTreeRefresh()
```

[Разбор связанной реализации](symbols-0325.md#sym-324278)

<a id="sym-324310"></a>

## UE::SequenceNavigator::SNavigationToolView::SetItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 49 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::SetItemSelection(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const bool bInSignalSelectionChange)
```

[Разбор связанной реализации](symbols-0325.md#sym-324279)

<a id="sym-324311"></a>

## UE::SequenceNavigator::SNavigationToolView::OnItemSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 52 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::OnItemSelectionChanged(const FNavigationToolViewModelWeakPtr InWeakItem,const ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0325.md#sym-324280)

<a id="sym-324312"></a>

## UE::SequenceNavigator::SNavigationToolView::ScrollItemIntoView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 55 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::ScrollItemIntoView(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324281)

<a id="sym-324313"></a>

## UE::SequenceNavigator::SNavigationToolView::IsItemExpanded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 57 · prototype

```
bool UE::SequenceNavigator::SNavigationToolView::IsItemExpanded(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324282)

<a id="sym-324314"></a>

## UE::SequenceNavigator::SNavigationToolView::SetItemExpansion

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 58 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::SetItemExpansion(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInExpand) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324283)

<a id="sym-324315"></a>

## UE::SequenceNavigator::SNavigationToolView::UpdateItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 60 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::UpdateItemExpansions(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

[Разбор связанной реализации](symbols-0325.md#sym-324284)

<a id="sym-324316"></a>

## UE::SequenceNavigator::SNavigationToolView::OnItemGenerateRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 62 · prototype

```
TSharedRef<ITableRow> UE::SequenceNavigator::SNavigationToolView::OnItemGenerateRow(const FNavigationToolViewModelWeakPtr InWeakItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0325.md#sym-324285)

<a id="sym-324317"></a>

## UE::SequenceNavigator::SNavigationToolView::SetKeyboardFocus

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 65 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::SetKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324286)

<a id="sym-324318"></a>

## UE::SequenceNavigator::SNavigationToolView::OnMouseEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 68 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::OnMouseEnter(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324287)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-324319"></a>

## UE::SequenceNavigator::SNavigationToolView::OnKeyDown

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 69 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324288)

<a id="sym-324320"></a>

## UE::SequenceNavigator::SNavigationToolView::OnDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 70 · prototype

```
FReply UE::SequenceNavigator::SNavigationToolView::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324289)

<a id="sym-324321"></a>

## UE::SequenceNavigator::SNavigationToolView::OnDragEnter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 71 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::OnDragEnter(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324290)

<a id="sym-324322"></a>

## UE::SequenceNavigator::SNavigationToolView::OnDragLeave

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 72 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0325.md#sym-324291)

<a id="sym-324323"></a>

## UE::SequenceNavigator::SNavigationToolView::SetTreeBorderVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 75 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::SetTreeBorderVisibility(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0325.md#sym-324292)

<a id="sym-324324"></a>

## UE::SequenceNavigator::SNavigationToolView::GenerateColumnState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 77 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::GenerateColumnState(const FName InColumnId,FNavigationToolViewColumnSaveState & OutColumnState)
```

[Разбор связанной реализации](symbols-0325.md#sym-324293)

<a id="sym-324325"></a>

## UE::SequenceNavigator::SNavigationToolView::GenerateColumnStateMap

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 78 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::GenerateColumnStateMap(TMap<FName,FNavigationToolViewColumnSaveState> & OutStateMap)
```

[Разбор связанной реализации](symbols-0325.md#sym-324294)

<a id="sym-324326"></a>

## UE::SequenceNavigator::SNavigationToolView::GetFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 80 · prototype

```
EFilterBarLayout UE::SequenceNavigator::SNavigationToolView::GetFilterBarLayout() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324295)

<a id="sym-324327"></a>

## UE::SequenceNavigator::SNavigationToolView::SetFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 81 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::SetFilterBarLayout(const EFilterBarLayout InLayout)
```

[Разбор связанной реализации](symbols-0325.md#sym-324296)

<a id="sym-324328"></a>

## UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 84 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolView::ConstructSplitterContent()
```

[Разбор связанной реализации](symbols-0325.md#sym-324265)

<a id="sym-324329"></a>

## UE::SequenceNavigator::SNavigationToolView::ConstructMainContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 85 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::SNavigationToolView::ConstructMainContent()
```

[Разбор связанной реализации](symbols-0325.md#sym-324269)

<a id="sym-324330"></a>

## UE::SequenceNavigator::SNavigationToolView::RebuildSearchAndFilterRow

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 87 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::RebuildSearchAndFilterRow()
```

[Разбор связанной реализации](symbols-0325.md#sym-324271)

<a id="sym-324331"></a>

## UE::SequenceNavigator::SNavigationToolView::OnFilterActivationChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 89 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::OnFilterActivationChanged()
```

[Разбор связанной реализации](symbols-0325.md#sym-324297)

<a id="sym-324332"></a>

## UE::SequenceNavigator::SNavigationToolView::OnFilterVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 90 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::OnFilterVisibilityChanged(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-0325.md#sym-324298)

<a id="sym-324333"></a>

## UE::SequenceNavigator::SNavigationToolView::OnFilterLayoutChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 91 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::OnFilterLayoutChanged(EFilterBarLayout InLayout)
```

[Разбор связанной реализации](symbols-0325.md#sym-324299)

<a id="sym-324334"></a>

## UE::SequenceNavigator::SNavigationToolView::OnFiltersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 92 · prototype

```
void UE::SequenceNavigator::SNavigationToolView::OnFiltersChanged(const ENavigationToolFilterChange InChangeType,const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0325.md#sym-324300)

<a id="sym-324335"></a>

## UE::SequenceNavigator::SNavigationToolView::GetFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/SNavigationToolView.h, строка 94 · prototype

```
TSharedPtr<FNavigationToolFilterBar> UE::SequenceNavigator::SNavigationToolView::GetFilterBar() const
```

[Разбор связанной реализации](symbols-0325.md#sym-324274)

<a id="sym-324336"></a>

## UE::SequenceNavigator::FStyleUtils::GetSlimToolBarStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.cpp, строка 13 · function

```
const FToolBarStyle & UE::SequenceNavigator::FStyleUtils::GetSlimToolBarStyle()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static const FToolBarStyle& SlimToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(TEXT("SlimToolBar"));
16 Возвращает SlimToolBarStyle
```

<a id="sym-324337"></a>

## UE::SequenceNavigator::FStyleUtils::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.cpp, строка 19 · function

```
const FSlateBrush & UE::SequenceNavigator::FStyleUtils::GetBrush(EStyleType InStyleType,bool bIsSelected)
```

Границы Ctags · строки 19–40

```
21 Объявляет — const FCheckBoxStyle& Style = GetSlimToolBarStyle().ToggleButton;
23 Выбор ветви — switch (InStyleType)
25   Ветка EStyleType::Normal
26     Возвращает bIsSelected ? Style.CheckedImage : Style.UncheckedImage
28   Ветка EStyleType::Hovered
29     Возвращает bIsSelected ? Style.CheckedHoveredImage : Style.UncheckedHoveredImage
31   Ветка EStyleType::Pressed
32     Возвращает bIsSelected ? Style.CheckedPressedImage : Style.UncheckedPressedImage
34   Ветка default
35     Выходит из ближайшего цикла или switch — break;
38 Объявляет — static const FSlateNoResource NullBrush;
39 Возвращает NullBrush
```

<a id="sym-324338"></a>

## UE::SequenceNavigator::FStyleUtils::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.cpp, строка 42 · function

```
FSlateColor UE::SequenceNavigator::FStyleUtils::GetColor(EStyleType InStyleType,bool bIsSelected)
```

AST · строки 42–45

```
44 Возвращает GetBrush(InStyleType, bIsSelected).TintColor
```

<a id="sym-324339"></a>

## UE::SequenceNavigator::FStyleUtils::GetColorBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.cpp, строка 47 · function

```
FSlateColorBrush UE::SequenceNavigator::FStyleUtils::GetColorBrush(EStyleType InStyleType,bool bIsSelected)
```

AST · строки 47–50

```
49 Возвращает FSlateColorBrush(GetColor(InStyleType, bIsSelected))
```

<a id="sym-324340"></a>

## UE::SequenceNavigator::GetFilterItemMenuButtonStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.cpp, строка 52 · function

```
const FButtonStyle & UE::SequenceNavigator::GetFilterItemMenuButtonStyle()
```

Границы Ctags · строки 52–59

```
54 Объявляет — static const FButtonStyle FilterItemMenuButtonStyle = FButtonStyle() .SetNormal(FStyleUtils::GetColorBrush(EStyleType::Normal, true)) .SetHovered(FStyleUtils::GetColorBrush(EStyleType::Hovered, true)) .SetPressed(FStyleUtils::GetColorBrush(EStyleType::Pressed, true));
58 Возвращает FilterItemMenuButtonStyle
```

<a id="sym-324341"></a>

## UE::SequenceNavigator::GetFilterItemCheckboxStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.cpp, строка 61 · function

```
const FCheckBoxStyle & UE::SequenceNavigator::GetFilterItemCheckboxStyle()
```

Границы Ctags · строки 61–71

```
63 Объявляет — static const FCheckBoxStyle ItemFilterCheckboxStyle = FCheckBoxStyle(FStyleUtils::GetSlimToolBarStyle().ToggleButton) .SetPadding(FMargin(8.f, 4.f, 8.f, 4.f)) .SetCheckedImage(FStyleUtils::GetColorBrush(EStyleType::Normal, true)) .SetCheckedHoveredImage(FStyleUtils::GetColorBrush(EStyleType::Hovered, true)) .SetUncheckedHoveredImage(FStyleUtils::GetColorBrush(EStyleType::Hovered, false)) .SetCheckedPressedImage(FStyleUtils::GetColorBrush(EStyleType::Pressed, true)) .SetUncheckedPressedImage(FStyleUtils::GetColorBrush(EStyleType::Pressed, false));
70 Возвращает ItemFilterCheckboxStyle
```

<a id="sym-324342"></a>

## UE::SequenceNavigator::FStyleUtils::GetSlimToolBarStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.h, строка 24 · prototype

```
const FToolBarStyle & UE::SequenceNavigator::FStyleUtils::GetSlimToolBarStyle()
```

[Разбор связанной реализации](symbols-0325.md#sym-324336)

<a id="sym-324343"></a>

## UE::SequenceNavigator::FStyleUtils::GetBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.h, строка 26 · prototype

```
const FSlateBrush & UE::SequenceNavigator::FStyleUtils::GetBrush(EStyleType InStyleType,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0325.md#sym-324337)

<a id="sym-324344"></a>

## UE::SequenceNavigator::FStyleUtils::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.h, строка 28 · prototype

```
FSlateColor UE::SequenceNavigator::FStyleUtils::GetColor(EStyleType InStyleType,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0325.md#sym-324338)

<a id="sym-324345"></a>

## UE::SequenceNavigator::FStyleUtils::GetColorBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.h, строка 30 · prototype

```
FSlateColorBrush UE::SequenceNavigator::FStyleUtils::GetColorBrush(EStyleType InStyleType,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0325.md#sym-324339)

<a id="sym-324346"></a>

## UE::SequenceNavigator::GetFilterItemMenuButtonStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.h, строка 33 · prototype

```
const FButtonStyle & UE::SequenceNavigator::GetFilterItemMenuButtonStyle()
```

[Разбор связанной реализации](symbols-0325.md#sym-324340)

<a id="sym-324347"></a>

## UE::SequenceNavigator::GetFilterItemCheckboxStyle

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Private/Widgets/Styling/NavigationToolStyleUtils.h, строка 34 · prototype

```
const FCheckBoxStyle & UE::SequenceNavigator::GetFilterItemCheckboxStyle()
```

[Разбор связанной реализации](symbols-0325.md#sym-324341)

<a id="sym-324348"></a>

## UE::SequenceNavigator::INavigationToolColumn::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 19 · prototype

```
UE::SequenceNavigator::INavigationToolColumn::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,INavigationToolColumn)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-324349"></a>

## UE::SequenceNavigator::INavigationToolColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 23 · prototype

```
FName UE::SequenceNavigator::INavigationToolColumn::GetColumnId() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324350"></a>

## UE::SequenceNavigator::INavigationToolColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 25 · prototype

```
FText UE::SequenceNavigator::INavigationToolColumn::GetColumnDisplayNameText() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324351"></a>

## UE::SequenceNavigator::INavigationToolColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 27 · function

```
const FSlateBrush * UE::SequenceNavigator::INavigationToolColumn::GetIconBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–27

```
27 Возвращает nullptr
```

<a id="sym-324352"></a>

## UE::SequenceNavigator::INavigationToolColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 29 · prototype

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::INavigationToolColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InToolView,const float InFillSize)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324353"></a>

## UE::SequenceNavigator::INavigationToolColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 31 · function

```
float UE::SequenceNavigator::INavigationToolColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 0.f
```

<a id="sym-324354"></a>

## UE::SequenceNavigator::INavigationToolColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 37 · function

```
bool UE::SequenceNavigator::INavigationToolColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-324355"></a>

## UE::SequenceNavigator::INavigationToolColumn::CanHideColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 39 · function

```
bool UE::SequenceNavigator::INavigationToolColumn::CanHideColumn(const FName InColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-324356"></a>

## UE::SequenceNavigator::INavigationToolColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::INavigationToolColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324357"></a>

## UE::SequenceNavigator::INavigationToolColumn::Tick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/INavigationToolColumn.h, строка 45 · function

```
void UE::SequenceNavigator::INavigationToolColumn::Tick(const float InDeltaTime)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-324358"></a>

## UE::SequenceNavigator::FNavigationToolColorColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColorColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolColorColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolColorColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "Color". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("Color")
```

<a id="sym-324359"></a>

## UE::SequenceNavigator::FNavigationToolColorColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColorColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolColorColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324360"></a>

## UE::SequenceNavigator::FNavigationToolColorColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColorColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolColorColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324361"></a>

## UE::SequenceNavigator::FNavigationToolColorColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColorColumn.h, строка 29 · function

```
bool UE::SequenceNavigator::FNavigationToolColorColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-324362"></a>

## UE::SequenceNavigator::FNavigationToolColorColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColorColumn.h, строка 30 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolColorColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322230)

<a id="sym-324363"></a>

## UE::SequenceNavigator::FNavigationToolColorColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColorColumn.h, строка 31 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolColorColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322231)

<a id="sym-324364"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColumnExtender.h, строка 31 · function

```
void UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn()
```

AST · строки 31–34

```
33 Вызывает AddColumn(MakeShared<InColumnType>(), InExtensionPosition, InRefColumnType::GetStaticTypeName())
```

<a id="sym-324365"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColumnExtender.h, строка 38 · function

```
void UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn()
```

AST · строки 38–41

```
40 Вызывает AddColumn(MakeShared<InColumnType>(), ENavigationToolExtensionPosition::Before, NAME_None)
```

<a id="sym-324366"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColumnExtender.h, строка 43 · function

```
void UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn(const TSharedPtr<FNavigationToolColumn> & InNewColumn,const ENavigationToolExtensionPosition InPosition=ENavigationToolExtensionPosition::After)
```

Передаёт управление AddColumn с аргументами InNewColumn, InPosition, NAME_None. Сам вызов записан как отдельная инструкция.

AST · строки 43–47

```
46 Вызывает AddColumn(InNewColumn, InPosition, NAME_None)
```

<a id="sym-324367"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::GetColumns

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColumnExtender.h, строка 49 · function

```
const TArray<TSharedPtr<FNavigationToolColumn>> & UE::SequenceNavigator::FNavigationToolColumnExtender::GetColumns() const
```

Границы Ctags · строки 49–49

```
49 Возвращает Columns
```

<a id="sym-324368"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColumnExtender.h, строка 52 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolColumnExtender::AddColumn(const TSharedPtr<FNavigationToolColumn> & InColumn,const ENavigationToolExtensionPosition InExtensionPosition,const FName InReferenceColumnId)
```

[Разбор связанной реализации](symbols-0323.md#sym-322232)

<a id="sym-324369"></a>

## UE::SequenceNavigator::FNavigationToolColumnExtender::FindColumnIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolColumnExtender.h, строка 56 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolColumnExtender::FindColumnIndex(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322233)

<a id="sym-324370"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolCommentColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolCommentColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolCommentColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "Comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("Comment")
```

<a id="sym-324371"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolCommentColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolCommentColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324372"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolCommentColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolCommentColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324373"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolCommentColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolCommentColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322236)

<a id="sym-324374"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolCommentColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolCommentColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-324375"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolCommentColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolCommentColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 5.f
```

<a id="sym-324376"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolCommentColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolCommentColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322237)

<a id="sym-324377"></a>

## UE::SequenceNavigator::FNavigationToolCommentColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolCommentColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolCommentColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322238)

<a id="sym-324378"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolDeactiveStateColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolDeactiveStateColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "DeactiveState". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("DeactiveState")
```

<a id="sym-324379"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolDeactiveStateColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324380"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolDeactiveStateColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324381"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolDeactiveStateColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322240)

<a id="sym-324382"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolDeactiveStateColumn.h, строка 30 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322241)

<a id="sym-324383"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolDeactiveStateColumn.h, строка 32 · function

```
bool UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-324384"></a>

## UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolDeactiveStateColumn.h, строка 33 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolDeactiveStateColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322242)

<a id="sym-324385"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolHBiasColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolHBiasColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolHBiasColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "HBias". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("HBias")
```

<a id="sym-324386"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolHBiasColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolHBiasColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324387"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolHBiasColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolHBiasColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324388"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolHBiasColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolHBiasColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322244)

<a id="sym-324389"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolHBiasColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolHBiasColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-324390"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolHBiasColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolHBiasColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 5.f
```

<a id="sym-324391"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolHBiasColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolHBiasColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322245)

<a id="sym-324392"></a>

## UE::SequenceNavigator::FNavigationToolHBiasColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolHBiasColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolHBiasColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322246)

<a id="sym-324393"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolIdColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolIdColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolIdColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "Id". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("Id")
```

<a id="sym-324394"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolIdColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolIdColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324395"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolIdColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolIdColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324396"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolIdColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolIdColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322248)

<a id="sym-324397"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolIdColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolIdColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-324398"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolIdColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolIdColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 5.f
```

<a id="sym-324399"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolIdColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolIdColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322249)

<a id="sym-324400"></a>

## UE::SequenceNavigator::FNavigationToolIdColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolIdColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolIdColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322250)

<a id="sym-324401"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolInTimeColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolInTimeColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolInTimeColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "InTime". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("InTime")
```

<a id="sym-324402"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolInTimeColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolInTimeColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324403"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolInTimeColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolInTimeColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324404"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolInTimeColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolInTimeColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322252)

<a id="sym-324405"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolInTimeColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolInTimeColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-324406"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolInTimeColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolInTimeColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 5.f
```

<a id="sym-324407"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolInTimeColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolInTimeColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322253)

<a id="sym-324408"></a>

## UE::SequenceNavigator::FNavigationToolInTimeColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolInTimeColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolInTimeColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322254)

<a id="sym-324409"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolItemsColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolItemsColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolItemsColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "Items". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("Items")
```

<a id="sym-324410"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolItemsColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolItemsColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324411"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolItemsColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolItemsColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324412"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolItemsColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolItemsColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322256)

<a id="sym-324413"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolItemsColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolItemsColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-324414"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolItemsColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolItemsColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 3.f
```

<a id="sym-324415"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolItemsColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolItemsColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322257)

<a id="sym-324416"></a>

## UE::SequenceNavigator::FNavigationToolItemsColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolItemsColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolItemsColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322258)

<a id="sym-324417"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLabelColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolLabelColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolLabelColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "Label". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("Label")
```

<a id="sym-324418"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLabelColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolLabelColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324419"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLabelColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolLabelColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324420"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLabelColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolLabelColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322260)

<a id="sym-324421"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLabelColumn.h, строка 30 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolLabelColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322261)

<a id="sym-324422"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLabelColumn.h, строка 32 · function

```
float UE::SequenceNavigator::FNavigationToolLabelColumn::GetFillWidth() const
```

AST · строки 32–32

```
32 Возвращает 10.f
```

<a id="sym-324423"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::CanHideColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLabelColumn.h, строка 33 · function

```
bool UE::SequenceNavigator::FNavigationToolLabelColumn::CanHideColumn(const FName InColumnId) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-324424"></a>

## UE::SequenceNavigator::FNavigationToolLabelColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLabelColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolLabelColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322262)

<a id="sym-324425"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLengthColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolLengthColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolLengthColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "Length". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("Length")
```

<a id="sym-324426"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLengthColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolLengthColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324427"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLengthColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolLengthColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324428"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLengthColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolLengthColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322264)

<a id="sym-324429"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLengthColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolLengthColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-324430"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLengthColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolLengthColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 5.f
```

<a id="sym-324431"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLengthColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolLengthColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322265)

<a id="sym-324432"></a>

## UE::SequenceNavigator::FNavigationToolLengthColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLengthColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolLengthColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322266)

<a id="sym-324433"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLockColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolLockColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolLockColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "Lock". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("Lock")
```

<a id="sym-324434"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLockColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolLockColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324435"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLockColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolLockColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324436"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLockColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolLockColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322268)

<a id="sym-324437"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLockColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolLockColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-324438"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLockColumn.h, строка 31 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolLockColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322269)

<a id="sym-324439"></a>

## UE::SequenceNavigator::FNavigationToolLockColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolLockColumn.h, строка 33 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolLockColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322270)

<a id="sym-324440"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolMarkerVisibilityColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolMarkerVisibilityColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "MarkerVisibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("MarkerVisibility")
```

<a id="sym-324441"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolMarkerVisibilityColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324442"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolMarkerVisibilityColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324443"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolMarkerVisibilityColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322272)

<a id="sym-324444"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolMarkerVisibilityColumn.h, строка 30 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322273)

<a id="sym-324445"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolMarkerVisibilityColumn.h, строка 32 · function

```
bool UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-324446"></a>

## UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolMarkerVisibilityColumn.h, строка 33 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolMarkerVisibilityColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322274)

<a id="sym-324447"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolOutTimeColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolOutTimeColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolOutTimeColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "OutTime". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("OutTime")
```

<a id="sym-324448"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolOutTimeColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324449"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolOutTimeColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324450"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolOutTimeColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322276)

<a id="sym-324451"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolOutTimeColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolOutTimeColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-324452"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolOutTimeColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolOutTimeColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 5.f
```

<a id="sym-324453"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolOutTimeColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolOutTimeColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322277)

<a id="sym-324454"></a>

## UE::SequenceNavigator::FNavigationToolOutTimeColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolOutTimeColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolOutTimeColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322278)

<a id="sym-324455"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolPlayheadColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolPlayheadColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolPlayheadColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "Playhead". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("Playhead")
```

<a id="sym-324456"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolPlayheadColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolPlayheadColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324457"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolPlayheadColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolPlayheadColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324458"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolPlayheadColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolPlayheadColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322280)

<a id="sym-324459"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolPlayheadColumn.h, строка 30 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolPlayheadColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322281)

<a id="sym-324460"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolPlayheadColumn.h, строка 32 · function

```
bool UE::SequenceNavigator::FNavigationToolPlayheadColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-324461"></a>

## UE::SequenceNavigator::FNavigationToolPlayheadColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolPlayheadColumn.h, строка 33 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolPlayheadColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322282)

<a id="sym-324462"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolRevisionControlColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolRevisionControlColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolRevisionControlColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "RevisionControl". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("RevisionControl")
```

<a id="sym-324463"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolRevisionControlColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolRevisionControlColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324464"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolRevisionControlColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolRevisionControlColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324465"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolRevisionControlColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolRevisionControlColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322284)

<a id="sym-324466"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolRevisionControlColumn.h, строка 30 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322285)

<a id="sym-324467"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolRevisionControlColumn.h, строка 32 · function

```
bool UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-324468"></a>

## UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolRevisionControlColumn.h, строка 33 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolRevisionControlColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322286)

<a id="sym-324469"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolStartFrameOffsetColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolStartFrameOffsetColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "StartFrameOffset". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("StartFrameOffset")
```

<a id="sym-324470"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolStartFrameOffsetColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324471"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolStartFrameOffsetColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324472"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolStartFrameOffsetColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322288)

<a id="sym-324473"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolStartFrameOffsetColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-324474"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolStartFrameOffsetColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 5.f
```

<a id="sym-324475"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolStartFrameOffsetColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322289)

<a id="sym-324476"></a>

## UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolStartFrameOffsetColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolStartFrameOffsetColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322290)

<a id="sym-324477"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolTakeColumn.h, строка 20 · function

```
UE::SequenceNavigator::FNavigationToolTakeColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolTakeColumn,FNavigationToolColumn)
```

Возвращает результат TEXT с аргументами "ShotTake". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
23 Возвращает TEXT("ShotTake")
```

<a id="sym-324478"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::GetColumnId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolTakeColumn.h, строка 27 · function

```
FName UE::SequenceNavigator::FNavigationToolTakeColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает StaticColumnId()
```

<a id="sym-324479"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::GetColumnDisplayNameText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolTakeColumn.h, строка 28 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolTakeColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-324480"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolTakeColumn.h, строка 29 · prototype

```
UE_API const FSlateBrush * UE::SequenceNavigator::FNavigationToolTakeColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322292)

<a id="sym-324481"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::ShouldShowColumnByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolTakeColumn.h, строка 30 · function

```
bool UE::SequenceNavigator::FNavigationToolTakeColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-324482"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::GetFillWidth

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolTakeColumn.h, строка 31 · function

```
float UE::SequenceNavigator::FNavigationToolTakeColumn::GetFillWidth() const
```

AST · строки 31–31

```
31 Возвращает 5.f
```

<a id="sym-324483"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::ConstructHeaderRowColumn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolTakeColumn.h, строка 32 · prototype

```
UE_API SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FNavigationToolTakeColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0323.md#sym-322293)

<a id="sym-324484"></a>

## UE::SequenceNavigator::FNavigationToolTakeColumn::ConstructRowWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Columns/NavigationToolTakeColumn.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> UE::SequenceNavigator::FNavigationToolTakeColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0323.md#sym-322294)

<a id="sym-324485"></a>

## UE::SequenceNavigator::INavigationToolIconCustomization::~INavigationToolIconCustomization

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Customization/INavigationToolIconCustomization.h, строка 19 · prototype

```
UE::SequenceNavigator::INavigationToolIconCustomization::~INavigationToolIconCustomization()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324486"></a>

## UE::SequenceNavigator::INavigationToolIconCustomization::GetToolItemIdentifier

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Customization/INavigationToolIconCustomization.h, строка 21 · prototype

```
FName UE::SequenceNavigator::INavigationToolIconCustomization::GetToolItemIdentifier() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324487"></a>

## UE::SequenceNavigator::INavigationToolIconCustomization::HasOverrideIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Customization/INavigationToolIconCustomization.h, строка 23 · prototype

```
bool UE::SequenceNavigator::INavigationToolIconCustomization::HasOverrideIcon(const FNavigationToolViewModelPtr & InItem) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324488"></a>

## UE::SequenceNavigator::INavigationToolIconCustomization::GetOverrideIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Customization/INavigationToolIconCustomization.h, строка 25 · prototype

```
FSlateIcon UE::SequenceNavigator::INavigationToolIconCustomization::GetOverrideIcon(const FNavigationToolViewModelPtr & InItem) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324489"></a>

## UE::SequenceNavigator::FNavigationToolItemDropHandler::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/Handlers/NavigationToolItemDropHandler.h, строка 30 · function

```
UE::SequenceNavigator::FNavigationToolItemDropHandler::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolItemDropHandler,Sequencer::FViewModel)
```

Границы Ctags · строки 30–36

```
35 Возвращает WeakItems
```

<a id="sym-324490"></a>

## UE::SequenceNavigator::FNavigationToolItemDropHandler::Initialize

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/Handlers/NavigationToolItemDropHandler.h, строка 41 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolItemDropHandler::Initialize(const FNavigationToolItemDragDropOp & InDragDropOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-324491"></a>

## UE::SequenceNavigator::FNavigationToolItemDropHandler::IsDraggedItemSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/Handlers/NavigationToolItemDropHandler.h, строка 43 · prototype

```
bool UE::SequenceNavigator::FNavigationToolItemDropHandler::IsDraggedItemSupported(const FNavigationToolViewModelPtr & InDraggedItem) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324492"></a>

## UE::SequenceNavigator::FNavigationToolItemDropHandler::CanDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/Handlers/NavigationToolItemDropHandler.h, строка 45 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolItemDropHandler::CanDrop(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324493"></a>

## UE::SequenceNavigator::FNavigationToolItemDropHandler::Drop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/Handlers/NavigationToolItemDropHandler.h, строка 47 · prototype

```
bool UE::SequenceNavigator::FNavigationToolItemDropHandler::Drop(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324494"></a>

## UE::SequenceNavigator::FNavigationToolItemDropHandler::ForEachItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/Handlers/NavigationToolItemDropHandler.h, строка 55 · function

```
void UE::SequenceNavigator::FNavigationToolItemDropHandler::ForEachItem(const TFunctionRef<EIterationResult (InItemType &)> & InFunc) const
```

AST · строки 55–79

```
57 Объявляет — using namespace Sequencer;
59 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakItems)
61   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
62   Если (!Item.IsValid())
64     Переходит к следующей итерации — continue;
67   Объявляет — const TViewModelPtr<InItemType> CastedItem = Item.ImplicitCast();
68   Если (!CastedItem)
70     Переходит к следующей итерации — continue;
73   Объявляет — const EIterationResult IterationResult = InFunc(*CastedItem);
74   Если (IterationResult == EIterationResult::Break)
76     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-324495"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/NavigationToolItemDragDropOp.h, строка 21 · prototype

```
UE::SequenceNavigator::FNavigationToolItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FNavigationToolItemDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-324496"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::GetToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/NavigationToolItemDragDropOp.h, строка 27 · function

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::FNavigationToolItemDragDropOp::GetToolView() const
```

Возвращает результат WeakToolView.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает WeakToolView.Pin()
```

<a id="sym-324497"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::GetItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/NavigationToolItemDragDropOp.h, строка 32 · function

```
TConstArrayView<FNavigationToolViewModelWeakPtr> UE::SequenceNavigator::FNavigationToolItemDragDropOp::GetItems() const
```

AST · строки 32–35

```
34 Возвращает WeakItems
```

<a id="sym-324498"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::GetActionType

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/NavigationToolItemDragDropOp.h, строка 37 · function

```
ENavigationToolDragDropActionType UE::SequenceNavigator::FNavigationToolItemDragDropOp::GetActionType() const
```

AST · строки 37–40

```
39 Возвращает ActionType
```

<a id="sym-324499"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::AddDropHandler

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/NavigationToolItemDragDropOp.h, строка 45 · function

```
void UE::SequenceNavigator::FNavigationToolItemDragDropOp::AddDropHandler(InArgTypes &&...InArgs)
```

AST · строки 45–50

```
47 Объявляет — const TSharedRef<FNavigationToolItemDropHandler> DropHandler = MakeShared<InDropHandlerType>(Forward<InArgTypes>(InArgs)...);
48 Вызывает DropHandler->Initialize(*this)
49 Вызывает DropHandlers.Add(DropHandler)
```

<a id="sym-324500"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::Drop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/NavigationToolItemDragDropOp.h, строка 52 · prototype

```
FReply UE::SequenceNavigator::FNavigationToolItemDragDropOp::Drop(EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

[Разбор связанной реализации](symbols-0323.md#sym-322308)

<a id="sym-324501"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::CanDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/NavigationToolItemDragDropOp.h, строка 54 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolItemDragDropOp::CanDrop(const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322309)

<a id="sym-324502"></a>

## UE::SequenceNavigator::FNavigationToolItemDragDropOp::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/DragDropOps/NavigationToolItemDragDropOp.h, строка 57 · prototype

```
void UE::SequenceNavigator::FNavigationToolItemDragDropOp::Init(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const TSharedPtr<FNavigationToolView> & InToolView,const ENavigationToolDragDropActionType InActionType)
```

[Разбор связанной реализации](symbols-0323.md#sym-322310)

<a id="sym-324503"></a>

## UE::SequenceNavigator::IColorExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IColorExtension.h, строка 16 · prototype

```
UE::SequenceNavigator::IColorExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IColorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-324504"></a>

## UE::SequenceNavigator::IColorExtension::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IColorExtension.h, строка 20 · prototype

```
TOptional<FColor> UE::SequenceNavigator::IColorExtension::GetColor() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324505"></a>

## UE::SequenceNavigator::IColorExtension::SetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IColorExtension.h, строка 22 · prototype

```
void UE::SequenceNavigator::IColorExtension::SetColor(const TOptional<FColor> & InColor)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324506"></a>

## UE::SequenceNavigator::IIdExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IIdExtension.h, строка 16 · prototype

```
UE::SequenceNavigator::IIdExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IIdExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-324507"></a>

## UE::SequenceNavigator::IIdExtension::GetId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IIdExtension.h, строка 20 · prototype

```
FText UE::SequenceNavigator::IIdExtension::GetId() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324508"></a>

## UE::SequenceNavigator::IInTimeExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IInTimeExtension.h, строка 16 · prototype

```
UE::SequenceNavigator::IInTimeExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IInTimeExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-324509"></a>

## UE::SequenceNavigator::IInTimeExtension::GetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IInTimeExtension.h, строка 20 · prototype

```
FFrameNumber UE::SequenceNavigator::IInTimeExtension::GetInTime() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324510"></a>

## UE::SequenceNavigator::IInTimeExtension::SetInTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IInTimeExtension.h, строка 22 · prototype

```
void UE::SequenceNavigator::IInTimeExtension::SetInTime(const FFrameNumber & InTime)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324511"></a>

## UE::SequenceNavigator::IMarkerVisibilityExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IMarkerVisibilityExtension.h, строка 23 · prototype

```
UE::SequenceNavigator::IMarkerVisibilityExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IMarkerVisibilityExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-324512"></a>

## UE::SequenceNavigator::IMarkerVisibilityExtension::GetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IMarkerVisibilityExtension.h, строка 27 · prototype

```
EItemMarkerVisibility UE::SequenceNavigator::IMarkerVisibilityExtension::GetMarkerVisibility() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324513"></a>

## UE::SequenceNavigator::IMarkerVisibilityExtension::SetMarkerVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IMarkerVisibilityExtension.h, строка 29 · prototype

```
void UE::SequenceNavigator::IMarkerVisibilityExtension::SetMarkerVisibility(const bool bInVisible)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324514"></a>

## UE::SequenceNavigator::IOutTimeExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IOutTimeExtension.h, строка 16 · prototype

```
UE::SequenceNavigator::IOutTimeExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IOutTimeExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-324515"></a>

## UE::SequenceNavigator::IOutTimeExtension::GetOutTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IOutTimeExtension.h, строка 20 · prototype

```
FFrameNumber UE::SequenceNavigator::IOutTimeExtension::GetOutTime() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324516"></a>

## UE::SequenceNavigator::IOutTimeExtension::SetOutTime

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IOutTimeExtension.h, строка 22 · prototype

```
void UE::SequenceNavigator::IOutTimeExtension::SetOutTime(const FFrameNumber & InTime)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324517"></a>

## UE::SequenceNavigator::IPlayheadExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IPlayheadExtension.h, строка 23 · prototype

```
UE::SequenceNavigator::IPlayheadExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IPlayheadExtension)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-324518"></a>

## UE::SequenceNavigator::IPlayheadExtension::ContainsPlayhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IPlayheadExtension.h, строка 27 · prototype

```
EItemContainsPlayhead UE::SequenceNavigator::IPlayheadExtension::ContainsPlayhead() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324519"></a>

## UE::SequenceNavigator::IRevisionControlExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IRevisionControlExtension.h, строка 28 · function

```
UE::SequenceNavigator::IRevisionControlExtension::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,IRevisionControlExtension)
```

Передаёт управление QueueRevisionControlStatusUpdate с аргументами InObject. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 28–33

```
32 Вызывает QueueRevisionControlStatusUpdate(InObject)
```

<a id="sym-324520"></a>

## UE::SequenceNavigator::IRevisionControlExtension::~IRevisionControlExtension

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IRevisionControlExtension.h, строка 34 · prototype

```
UE::SequenceNavigator::IRevisionControlExtension::~IRevisionControlExtension()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324521"></a>

## UE::SequenceNavigator::IRevisionControlExtension::GetRevisionControlState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IRevisionControlExtension.h, строка 36 · prototype

```
EItemRevisionControlState UE::SequenceNavigator::IRevisionControlExtension::GetRevisionControlState() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324522"></a>

## UE::SequenceNavigator::IRevisionControlExtension::GetRevisionControlStatusIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IRevisionControlExtension.h, строка 38 · prototype

```
const FSlateBrush * UE::SequenceNavigator::IRevisionControlExtension::GetRevisionControlStatusIcon() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324523"></a>

## UE::SequenceNavigator::IRevisionControlExtension::GetRevisionControlStatusText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IRevisionControlExtension.h, строка 40 · prototype

```
FText UE::SequenceNavigator::IRevisionControlExtension::GetRevisionControlStatusText() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324524"></a>

## UE::SequenceNavigator::IRevisionControlExtension::QueueRevisionControlStatusUpdate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Extensions/IRevisionControlExtension.h, строка 42 · function

```
void UE::SequenceNavigator::IRevisionControlExtension::QueueRevisionControlStatusUpdate(const UObject * const InObject)
```

AST · строки 42–58

```
44 Если (!InObject)
46   Завершает вызов без значения
49 Объявляет — UPackage* const InPackage = InObject->GetPackage();
50 Если (!InPackage)
52   Завершает вызов без значения
55 Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(InPackage->GetName() , FPackageName::GetAssetPackageExtension());
57 Вызывает ISourceControlModule::Get().QueueStatusUpdate(PackageFilename)
```

<a id="sym-324525"></a>

## FNavigationToolBuiltInFilterParams::CreateSequenceFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 19 · prototype

```
UE_API FNavigationToolBuiltInFilterParams FNavigationToolBuiltInFilterParams::CreateSequenceFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322356)

<a id="sym-324526"></a>

## FNavigationToolBuiltInFilterParams::CreateTrackFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 20 · prototype

```
UE_API FNavigationToolBuiltInFilterParams FNavigationToolBuiltInFilterParams::CreateTrackFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322357)

<a id="sym-324527"></a>

## FNavigationToolBuiltInFilterParams::CreateBindingFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 21 · prototype

```
UE_API FNavigationToolBuiltInFilterParams FNavigationToolBuiltInFilterParams::CreateBindingFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322358)

<a id="sym-324528"></a>

## FNavigationToolBuiltInFilterParams::CreateMarkerFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 22 · prototype

```
UE_API FNavigationToolBuiltInFilterParams FNavigationToolBuiltInFilterParams::CreateMarkerFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322359)

<a id="sym-324529"></a>

## FNavigationToolBuiltInFilterParams::FNavigationToolBuiltInFilterParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 24 · prototype

```
FNavigationToolBuiltInFilterParams::FNavigationToolBuiltInFilterParams()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324530"></a>

## FNavigationToolBuiltInFilterParams::FNavigationToolBuiltInFilterParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 26 · prototype

```
UE_API FNavigationToolBuiltInFilterParams::FNavigationToolBuiltInFilterParams(const FName InFilterId,const TSet<UE::Sequencer::FViewModelTypeID> & InItemClasses,const TArray<TSubclassOf<UObject>> & InFilterClasses,const ENavigationToolFilterMode InMode=ENavigationToolFilterMode::MatchesType,const FSlateBrush * const InIconBrush=nullptr,const FText & InDisplayName=FText::GetEmpty (),const FText & InTooltipText=FText::GetEmpty (),const TSharedPtr<FUICommandInfo> & InToggleCommand=nullptr,const bool InEnabledByDefault=true,const EClassFlags InRequiredClassFlags=CLASS_None,const EClassFlags InRestrictedClassFlags=CLASS_None)
```

[Разбор связанной реализации](symbols-0323.md#sym-322342)

<a id="sym-324531"></a>

## FNavigationToolBuiltInFilterParams::HasValidFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 38 · prototype

```
bool FNavigationToolBuiltInFilterParams::HasValidFilterData() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322343)

<a id="sym-324532"></a>

## FNavigationToolBuiltInFilterParams::GetFilterId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 40 · prototype

```
FName FNavigationToolBuiltInFilterParams::GetFilterId() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322344)

<a id="sym-324533"></a>

## FNavigationToolBuiltInFilterParams::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 42 · prototype

```
FText FNavigationToolBuiltInFilterParams::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322345)

<a id="sym-324534"></a>

## FNavigationToolBuiltInFilterParams::GetTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 44 · prototype

```
FText FNavigationToolBuiltInFilterParams::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322346)

<a id="sym-324535"></a>

## FNavigationToolBuiltInFilterParams::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 46 · prototype

```
const FSlateBrush * FNavigationToolBuiltInFilterParams::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322347)

<a id="sym-324536"></a>

## FNavigationToolBuiltInFilterParams::GetFilterMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 48 · prototype

```
ENavigationToolFilterMode FNavigationToolBuiltInFilterParams::GetFilterMode() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322348)

<a id="sym-324537"></a>

## FNavigationToolBuiltInFilterParams::IsEnabledByDefault

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 50 · prototype

```
bool FNavigationToolBuiltInFilterParams::IsEnabledByDefault() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322349)

<a id="sym-324538"></a>

## FNavigationToolBuiltInFilterParams::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 52 · prototype

```
TSharedPtr<FUICommandInfo> FNavigationToolBuiltInFilterParams::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322350)

<a id="sym-324539"></a>

## FNavigationToolBuiltInFilterParams::SetOverrideIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 54 · prototype

```
void FNavigationToolBuiltInFilterParams::SetOverrideIconColor(const FSlateColor & InNewIconColor)
```

[Разбор связанной реализации](symbols-0323.md#sym-322351)

<a id="sym-324540"></a>

## FNavigationToolBuiltInFilterParams::IsValidItemClass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 56 · prototype

```
bool FNavigationToolBuiltInFilterParams::IsValidItemClass(const UE::Sequencer::FViewModelTypeID & InClassTypeId) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322352)

<a id="sym-324541"></a>

## FNavigationToolBuiltInFilterParams::IsValidObjectClass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 57 · prototype

```
bool FNavigationToolBuiltInFilterParams::IsValidObjectClass(const UClass * const InClass) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322353)

<a id="sym-324542"></a>

## FNavigationToolBuiltInFilterParams::SetFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 59 · prototype

```
void FNavigationToolBuiltInFilterParams::SetFilterText(const FText & InText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322354)

<a id="sym-324543"></a>

## FNavigationToolBuiltInFilterParams::PassesFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolBuiltInFilterParams.h, строка 61 · prototype

```
bool FNavigationToolBuiltInFilterParams::PassesFilterText(const UE::SequenceNavigator::FNavigationToolViewModelPtr & InItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322355)

<a id="sym-324544"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterBase.h, строка 27 · prototype

```
ENUM_CLASS_FLAGS(ENavigationToolFilterMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-324545"></a>

## UE::SequenceNavigator::FNavigationToolFilter::FNavigationToolFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterBase.h, строка 35 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolFilter::FNavigationToolFilter(INavigationToolFilterBar & InOutFilterInterface,TSharedPtr<FFilterCategory> && InCategory=nullptr)
```

[Разбор связанной реализации](symbols-0323.md#sym-322360)

<a id="sym-324546"></a>

## UE::SequenceNavigator::FNavigationToolFilter::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterBase.h, строка 38 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-324547"></a>

## UE::SequenceNavigator::FNavigationToolFilter::GetFilterInterface

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterBase.h, строка 42 · prototype

```
UE_API INavigationToolFilterBar & UE::SequenceNavigator::FNavigationToolFilter::GetFilterInterface() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322361)

Комментарий исходника

```
~ Begin FSequencerFilterBase
```

<a id="sym-324548"></a>

## UE::SequenceNavigator::FNavigationToolFilter_ItemType::FNavigationToolFilter_ItemType

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterBase.h, строка 54 · function

```
UE::SequenceNavigator::FNavigationToolFilter_ItemType::FNavigationToolFilter_ItemType(INavigationToolFilterBar & InOutFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 54–56

```
55 Инициализирует — : FNavigationToolFilter(InOutFilterInterface, MoveTemp(InCategory))
56 Пустое тело функции.
```

<a id="sym-324549"></a>

## UE::SequenceNavigator::FNavigationToolFilter_ItemType::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterBase.h, строка 59 · function

```
bool UE::SequenceNavigator::FNavigationToolFilter_ItemType::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

AST · строки 59–62

```
61 Возвращает InItem.AsModel()->CastThis<InItemType>() != nullptr
```

<a id="sym-324550"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::FNavigationToolFilterCollection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 21 · prototype

```
UE::SequenceNavigator::FNavigationToolFilterCollection::FNavigationToolFilterCollection(ISequencerFilterBar & InFilterInterface)
```

[Разбор связанной реализации](symbols-0323.md#sym-322362)

<a id="sym-324551"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::ContainsFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 24 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::ContainsFilter(const TSharedRef<FNavigationToolFilter> & InItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322363)

Комментарий исходника

```
@todo Maybe this should get moved in to TFilterCollection
```

<a id="sym-324552"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::RemoveAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 27 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterCollection::RemoveAll()
```

[Разбор связанной реализации](symbols-0323.md#sym-322365)

Комментарий исходника

```
@todo Maybe this should get moved in to TFilterCollection
```

<a id="sym-324553"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Add

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 36 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolFilterCollection::Add(const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0323.md#sym-322366)

Комментарий исходника

```
Adds the specified Filter to the collection

@param InFilter The filter object to add to the collection

@return The index in the collection at which the filter was added
```

<a id="sym-324554"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Remove

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 45 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolFilterCollection::Remove(const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0323.md#sym-322367)

Комментарий исходника

```
Removes as many instances of the specified Filter as there are in the collection

@param InFilter The filter object to remove from the collection

@return The number of Filters removed from the collection
```

<a id="sym-324555"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterAtIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 54 · prototype

```
TSharedRef<FNavigationToolFilter> UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterAtIndex(const int32 InIndex)
```

[Разбор связанной реализации](symbols-0323.md#sym-322368)

Комментарий исходника

```
Gets the filter at the specified index

@param InIndex The index of the requested filter in the ChildFilters array

@return Filter at the specified index
```

<a id="sym-324556"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Num

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 57 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolFilterCollection::Num() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322369)

Комментарий исходника

```
Returns the number of Filters in the collection
```

<a id="sym-324557"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::IsEmpty

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 59 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322370)

<a id="sym-324558"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::Sort

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 62 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterCollection::Sort()
```

[Разбор связанной реализации](symbols-0323.md#sym-322371)

Комментарий исходника

```
Sorts the filters by display string
```

<a id="sym-324559"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterDisplayNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 65 · prototype

```
TArray<FText> UE::SequenceNavigator::FNavigationToolFilterCollection::GetFilterDisplayNames() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322374)

Комментарий исходника

```
Gets all the available track filter names
```

<a id="sym-324560"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetAllFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 67 · prototype

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterCollection::GetAllFilters(const TArray<TSharedRef<FFilterCategory>> & InCategories={}) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322376)

<a id="sym-324561"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 69 · prototype

```
TSet<TSharedRef<FFilterCategory>> UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategories(const TSet<TSharedRef<FNavigationToolFilter>> * InFilters=nullptr) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322378)

<a id="sym-324562"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategoryFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 72 · prototype

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterCollection::GetCategoryFilters(const TSharedRef<FFilterCategory> & InCategory) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322380)

Комментарий исходника

```
@return List of filters that match the specified category
```

<a id="sym-324563"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::ForEachFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 74 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterCollection::ForEachFilter(const TFunctionRef<bool (const TSharedRef<FNavigationToolFilter> &)> & InFunction,const TArray<TSharedRef<FFilterCategory>> & InCategories={}) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322382)

<a id="sym-324564"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::OnChildFilterChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 82 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterCollection::OnChildFilterChanged()
```

[Разбор связанной реализации](symbols-0323.md#sym-322373)

Комментарий исходника

```
Called when a child filter restrictions change and broadcasts the FilterChanged delegate
for the collection
```

<a id="sym-324565"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::begin

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 91 · function

```
TArray<TSharedPtr<IFilter<FNavigationToolViewModelPtr>>>::RangedForIteratorType UE::SequenceNavigator::FNavigationToolFilterCollection::begin()
```

Возвращает результат ChildFilters.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает ChildFilters.begin()
```

<a id="sym-324566"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::begin

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 92 · function

```
TArray<TSharedPtr<IFilter<FNavigationToolViewModelPtr>>>::RangedForConstIteratorType UE::SequenceNavigator::FNavigationToolFilterCollection::begin() const
```

Возвращает результат ChildFilters.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает ChildFilters.begin()
```

<a id="sym-324567"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::end

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 93 · function

```
TArray<TSharedPtr<IFilter<FNavigationToolViewModelPtr>>>::RangedForIteratorType UE::SequenceNavigator::FNavigationToolFilterCollection::end()
```

Возвращает результат ChildFilters.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает ChildFilters.end()
```

<a id="sym-324568"></a>

## UE::SequenceNavigator::FNavigationToolFilterCollection::end

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterCollection.h, строка 94 · function

```
TArray<TSharedPtr<IFilter<FNavigationToolViewModelPtr>>>::RangedForConstIteratorType UE::SequenceNavigator::FNavigationToolFilterCollection::end() const
```

Возвращает результат ChildFilters.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает ChildFilters.end()
```

<a id="sym-324569"></a>

## UNavigationToolFilterExtension::AddFilterExtensions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilterExtension.h, строка 30 · function

```
void UNavigationToolFilterExtension::AddFilterExtensions(UE::SequenceNavigator::INavigationToolFilterBar & InOutFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<UE::SequenceNavigator::FNavigationToolFilter>> & InOutFilterList) const
```

AST · строки 30–33

```
33 Пустое тело функции.
```

<a id="sym-324570"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::FNavigationToolFilter_CustomText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 19 · prototype

```
UE::SequenceNavigator::FNavigationToolFilter_CustomText::FNavigationToolFilter_CustomText(INavigationToolFilterBar & InFilterInterface)
```

[Разбор связанной реализации](symbols-0323.md#sym-322383)

<a id="sym-324571"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::SetFromCustomTextFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 22 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_CustomText::SetFromCustomTextFilterData(const FCustomTextFilterData & InFilterData)
```

[Разбор связанной реализации](symbols-0323.md#sym-322384)

Комментарий исходника

```
~ Begin ICustomTextFilter
```

<a id="sym-324572"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::CreateCustomTextFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 23 · prototype

```
FCustomTextFilterData UE::SequenceNavigator::FNavigationToolFilter_CustomText::CreateCustomTextFilterData() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322385)

<a id="sym-324573"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 24 · prototype

```
TSharedPtr<FFilterBase<FNavigationToolViewModelPtr>> UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322386)

<a id="sym-324574"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::IsCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 28 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_CustomText::IsCustomTextFilter() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322387)

Комментарий исходника

```
~ Begin FNavigationToolFilter
```

<a id="sym-324575"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 29 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322388)

<a id="sym-324576"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 30 · prototype

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322389)

<a id="sym-324577"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 34 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322390)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324578"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 35 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322391)

<a id="sym-324579"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 36 · prototype

```
FLinearColor UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetColor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322392)

<a id="sym-324580"></a>

## UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_CustomText.h, строка 40 · prototype

```
FString UE::SequenceNavigator::FNavigationToolFilter_CustomText::GetName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322393)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324581"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::StaticName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 14 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Dirty::StaticName()
```

Возвращает результат TEXT с аргументами "Dirty". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает TEXT("Dirty")
```

<a id="sym-324582"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::FNavigationToolFilter_Dirty

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 16 · prototype

```
UE::SequenceNavigator::FNavigationToolFilter_Dirty::FNavigationToolFilter_Dirty(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-0323.md#sym-322394)

<a id="sym-324583"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 19 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322395)

Комментарий исходника

```
~ Begin FNavigationToolFilter
```

<a id="sym-324584"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 20 · prototype

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322396)

<a id="sym-324585"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 24 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322397)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324586"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 25 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322398)

<a id="sym-324587"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 29 · prototype

```
FString UE::SequenceNavigator::FNavigationToolFilter_Dirty::GetName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322399)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-324588"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 30 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Dirty::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322400)

<a id="sym-324589"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Dirty::IsObjectPackageDirty

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Dirty.h, строка 34 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Dirty::IsObjectPackageDirty(const UObject * const InObject)
```

[Разбор связанной реализации](symbols-0323.md#sym-322401)

<a id="sym-324590"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::StaticName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Marks.h, строка 14 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Marks::StaticName()
```

Возвращает результат TEXT с аргументами "Marks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает TEXT("Marks")
```

<a id="sym-324591"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::FNavigationToolFilter_Marks

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Marks.h, строка 16 · prototype

```
UE::SequenceNavigator::FNavigationToolFilter_Marks::FNavigationToolFilter_Marks(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-0323.md#sym-322402)

<a id="sym-324592"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Marks.h, строка 19 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Marks::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322403)

Комментарий исходника

```
~ Begin FNavigationToolFilter
```

<a id="sym-324593"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Marks.h, строка 20 · prototype

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Marks::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322404)

<a id="sym-324594"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Marks.h, строка 24 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Marks::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322405)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324595"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Marks.h, строка 25 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Marks::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322406)

<a id="sym-324596"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Marks.h, строка 29 · prototype

```
FString UE::SequenceNavigator::FNavigationToolFilter_Marks::GetName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322407)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-324597"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Marks::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Marks.h, строка 30 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Marks::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322408)

<a id="sym-324598"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::StaticName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 14 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Playhead::StaticName()
```

Возвращает результат TEXT с аргументами "Playhead". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает TEXT("Playhead")
```

<a id="sym-324599"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::FNavigationToolFilter_Playhead

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 16 · prototype

```
UE::SequenceNavigator::FNavigationToolFilter_Playhead::FNavigationToolFilter_Playhead(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-0323.md#sym-322409)

<a id="sym-324600"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 20 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322413)

Комментарий исходника

```
~ Begin FNavigationToolFilter
```

<a id="sym-324601"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 21 · prototype

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322414)

<a id="sym-324602"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::ActiveStateChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 22 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::ActiveStateChanged(const bool bInActive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322415)

<a id="sym-324603"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 26 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322416)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324604"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 27 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322417)

<a id="sym-324605"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 31 · prototype

```
FString UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322418)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-324606"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 32 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Playhead::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322419)

<a id="sym-324607"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::BindEvents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 36 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::BindEvents()
```

[Разбор связанной реализации](symbols-0323.md#sym-322411)

<a id="sym-324608"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::UnbindEvents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 37 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::UnbindEvents()
```

[Разбор связанной реализации](symbols-0323.md#sym-322412)

<a id="sym-324609"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnPlayEvent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 39 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnPlayEvent()
```

[Разбор связанной реализации](symbols-0323.md#sym-322420)

<a id="sym-324610"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnStopEvent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 40 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnStopEvent()
```

[Разбор связанной реализации](symbols-0323.md#sym-322421)

<a id="sym-324611"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnBeginScrubbingEvent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 42 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnBeginScrubbingEvent()
```

[Разбор связанной реализации](symbols-0323.md#sym-322422)

<a id="sym-324612"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnEndScrubbingEvent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 43 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::OnEndScrubbingEvent()
```

[Разбор связанной реализации](symbols-0323.md#sym-322423)

<a id="sym-324613"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetTimerManager

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 45 · prototype

```
FTimerManager * UE::SequenceNavigator::FNavigationToolFilter_Playhead::GetTimerManager() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322424)

<a id="sym-324614"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::StartRefreshTimer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 47 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::StartRefreshTimer()
```

[Разбор связанной реализации](symbols-0323.md#sym-322425)

<a id="sym-324615"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Playhead::StopRefreshTimer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Playhead.h, строка 48 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Playhead::StopRefreshTimer()
```

[Разбор связанной реализации](symbols-0323.md#sym-322427)

<a id="sym-324616"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::FNavigationToolFilter_Text

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 20 · prototype

```
UE::SequenceNavigator::FNavigationToolFilter_Text::FNavigationToolFilter_Text(INavigationToolFilterBar & InFilterInterface)
```

[Разбор связанной реализации](symbols-0323.md#sym-322428)

<a id="sym-324617"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 23 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Text::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322430)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324618"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 24 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Text::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322431)

<a id="sym-324619"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 28 · prototype

```
FString UE::SequenceNavigator::FNavigationToolFilter_Text::GetName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322432)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-324620"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 29 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322433)

<a id="sym-324621"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::IsActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 32 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::IsActive() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322434)

<a id="sym-324622"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetRawFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 34 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Text::GetRawFilterText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322435)

<a id="sym-324623"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::SetRawFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 35 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilter_Text::SetRawFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322437)

<a id="sym-324624"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetFilterErrorText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 37 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Text::GetFilterErrorText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322436)

<a id="sym-324625"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionEvaluator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 39 · prototype

```
const FTextFilterExpressionEvaluator & UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionEvaluator() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322438)

<a id="sym-324626"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionContexts

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 40 · prototype

```
TArray<TSharedRef<ISequencerTextFilterExpressionContext>> UE::SequenceNavigator::FNavigationToolFilter_Text::GetTextFilterExpressionContexts() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322439)

<a id="sym-324627"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::DoesTextFilterStringContainExpressionPair

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 42 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::DoesTextFilterStringContainExpressionPair(const ISequencerTextFilterExpressionContext & InExpression) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322441)

<a id="sym-324628"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenKey

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 45 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenKey(const FExpressionToken & InToken,const TSet<FName> & InKeys)
```

[Разбор связанной реализации](symbols-0323.md#sym-322442)

<a id="sym-324629"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenOperator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 46 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenOperator(const FExpressionToken & InToken,const ESequencerTextFilterValueType InValueType)
```

[Разбор связанной реализации](symbols-0323.md#sym-322443)

<a id="sym-324630"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenValueValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Text.h, строка 47 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Text::IsTokenValueValid(const FExpressionToken & InToken,const ESequencerTextFilterValueType InValueType)
```

[Разбор связанной реализации](symbols-0323.md#sym-322444)

<a id="sym-324631"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::StaticName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Unbound.h, строка 14 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Unbound::StaticName()
```

Возвращает результат TEXT с аргументами "Unbound". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает TEXT("Unbound")
```

<a id="sym-324632"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::FNavigationToolFilter_Unbound

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Unbound.h, строка 16 · prototype

```
UE::SequenceNavigator::FNavigationToolFilter_Unbound::FNavigationToolFilter_Unbound(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-0323.md#sym-322445)

<a id="sym-324633"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Unbound.h, строка 19 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322446)

Комментарий исходника

```
~ Begin FNavigationToolFilter
```

<a id="sym-324634"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Unbound.h, строка 20 · prototype

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322447)

<a id="sym-324635"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Unbound.h, строка 24 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322448)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324636"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Unbound.h, строка 25 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322449)

<a id="sym-324637"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Unbound.h, строка 29 · prototype

```
FString UE::SequenceNavigator::FNavigationToolFilter_Unbound::GetName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322450)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-324638"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Unbound::PassesFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilter_Unbound.h, строка 30 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Unbound::PassesFilter(const FNavigationToolViewModelPtr InItem) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322451)

<a id="sym-324639"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::StaticName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 20 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Sequence::StaticName()
```

Возвращает результат TEXT с аргументами "Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("Sequence")
```

<a id="sym-324640"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::FNavigationToolFilter_Sequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 22 · prototype

```
UE::SequenceNavigator::FNavigationToolFilter_Sequence::FNavigationToolFilter_Sequence(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-0323.md#sym-322452)

<a id="sym-324641"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 25 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает StaticName()
```

<a id="sym-324642"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 29 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322453)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324643"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 30 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322454)

<a id="sym-324644"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 34 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322455)

Комментарий исходника

```
~ Begin FSequencerTrackFilter
```

<a id="sym-324645"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 35 · prototype

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Sequence::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322456)

<a id="sym-324646"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Sequence::SupportsSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 36 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Sequence::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322457)

<a id="sym-324647"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::StaticName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 46 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Track::StaticName()
```

Возвращает результат TEXT с аргументами "Track". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("Track")
```

<a id="sym-324648"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::FNavigationToolFilter_Track

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 48 · prototype

```
UE::SequenceNavigator::FNavigationToolFilter_Track::FNavigationToolFilter_Track(INavigationToolFilterBar & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

[Разбор связанной реализации](symbols-0323.md#sym-322458)

<a id="sym-324649"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 51 · function

```
FString UE::SequenceNavigator::FNavigationToolFilter_Track::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает StaticName()
```

<a id="sym-324650"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 55 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Track::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322459)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-324651"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 56 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolFilter_Track::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322460)

<a id="sym-324652"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetDefaultToolTipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 60 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilter_Track::GetDefaultToolTipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322461)

Комментарий исходника

```
~ Begin FSequencerTrackFilter
```

<a id="sym-324653"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::GetToggleCommand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 61 · prototype

```
TSharedPtr<FUICommandInfo> UE::SequenceNavigator::FNavigationToolFilter_Track::GetToggleCommand() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322462)

<a id="sym-324654"></a>

## UE::SequenceNavigator::FNavigationToolFilter_Track::SupportsSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/Filters/NavigationToolFilters.h, строка 62 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilter_Track::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322463)

<a id="sym-324655"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::~INavigationToolFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 20 · prototype

```
UE::SequenceNavigator::INavigationToolFilterBar::~INavigationToolFilterBar()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324656"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::GetFilterCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 22 · prototype

```
TSet<TSharedRef<FFilterCategory>> UE::SequenceNavigator::INavigationToolFilterBar::GetFilterCategories(const TSet<TSharedRef<FNavigationToolFilter>> * InFilters=nullptr) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324657"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::GetCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 24 · prototype

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::INavigationToolFilterBar::GetCommonFilters(const TArray<TSharedRef<FFilterCategory>> & InCategories={}) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324658"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::IsFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 26 · prototype

```
bool UE::SequenceNavigator::INavigationToolFilterBar::IsFilterEnabled(TSharedRef<FNavigationToolFilter> InFilter) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324659"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::SetFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 27 · prototype

```
bool UE::SequenceNavigator::INavigationToolFilterBar::SetFilterEnabled(const TSharedRef<FNavigationToolFilter> InFilter,const bool bInEnabled,const bool bInRequestFilterUpdate=true)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324660"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::IsFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 29 · prototype

```
bool UE::SequenceNavigator::INavigationToolFilterBar::IsFilterActive(const TSharedRef<FNavigationToolFilter> InFilter) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324661"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::SetFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 30 · prototype

```
bool UE::SequenceNavigator::INavigationToolFilterBar::SetFilterActive(const TSharedRef<FNavigationToolFilter> & InFilter,const bool bInActive,const bool bInRequestFilterUpdate=true)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324662"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::AddCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 32 · prototype

```
bool UE::SequenceNavigator::INavigationToolFilterBar::AddCustomTextFilter(const TSharedRef<FNavigationToolFilter_CustomText> & InFilter,const bool bInAddToConfig)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324663"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::RemoveCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 33 · prototype

```
bool UE::SequenceNavigator::INavigationToolFilterBar::RemoveCustomTextFilter(const TSharedRef<FNavigationToolFilter_CustomText> & InFilter,const bool bInAddToConfig)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324664"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::FindFilterByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 35 · prototype

```
TSharedPtr<FNavigationToolFilter> UE::SequenceNavigator::INavigationToolFilterBar::FindFilterByDisplayName(const FString & InFilterName) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324665"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::FindCustomTextFilterByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 36 · prototype

```
TSharedPtr<FNavigationToolFilter_CustomText> UE::SequenceNavigator::INavigationToolFilterBar::FindCustomTextFilterByDisplayName(const FString & InFilterName) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324666"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::GetFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 38 · prototype

```
FNavigationToolFilterData & UE::SequenceNavigator::INavigationToolFilterBar::GetFilterData()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324667"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::EnableCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 40 · prototype

```
void UE::SequenceNavigator::INavigationToolFilterBar::EnableCustomTextFilters(const bool bInEnable,const TArray<TSharedRef<FNavigationToolFilter_CustomText>> InExceptions={})
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324668"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::CreateWindow_AddCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 42 · prototype

```
void UE::SequenceNavigator::INavigationToolFilterBar::CreateWindow_AddCustomTextFilter(const FCustomTextFilterData & InCustomTextFilterData=FCustomTextFilterData ())
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324669"></a>

## UE::SequenceNavigator::INavigationToolFilterBar::CreateWindow_EditCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/INavigationToolFilterBar.h, строка 43 · prototype

```
void UE::SequenceNavigator::INavigationToolFilterBar::CreateWindow_EditCustomTextFilter(const TSharedPtr<FNavigationToolFilter_CustomText> & InCustomTextFilter)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324670"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DECLARE_EVENT_TwoParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 45 · prototype

```
UE::SequenceNavigator::FNavigationToolFilterBar::DECLARE_EVENT_TwoParams(ISequencerFilterBar,FNavigationToolFiltersChanged,const ENavigationToolFilterChange,const TSharedRef<FNavigationToolFilter> &)
```

Явное объявление · строки 45–45

```
Объявляет событие. Аргументы объявления — (ISequencerFilterBar,FNavigationToolFiltersChanged,const ENavigationToolFilterChange,const TSharedRef<FNavigationToolFilter> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-324671"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DECLARE_EVENT_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 46 · prototype

```
UE::SequenceNavigator::FNavigationToolFilterBar::DECLARE_EVENT_OneParam(ISequencerFilterBar,FOnLayoutChanged,EFilterBarLayout)
```

Явное объявление · строки 46–46

```
Объявляет событие. Аргументы объявления — (ISequencerFilterBar,FOnLayoutChanged,EFilterBarLayout). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-324672"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 47 · prototype

```
UE::SequenceNavigator::FNavigationToolFilterBar::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVisibilityChanged,bool)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisibilityChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-324673"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FNavigationToolFilterBar

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 51 · prototype

```
UE::SequenceNavigator::FNavigationToolFilterBar::FNavigationToolFilterBar(FNavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0323.md#sym-322464)

<a id="sym-324674"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::Init

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 54 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::Init()
```

[Разбор связанной реализации](symbols-0323.md#sym-322466)

<a id="sym-324675"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::BindCommands

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 56 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::BindCommands(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

[Разбор связанной реализации](symbols-0323.md#sym-322470)

<a id="sym-324676"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 58 · prototype

```
TSharedPtr<ICustomTextFilter<FNavigationToolViewModelPtr>> UE::SequenceNavigator::FNavigationToolFilterBar::CreateTextFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322467)

<a id="sym-324677"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetOrCreateSearchBoxWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 60 · prototype

```
TSharedRef<SSequencerSearchBox> UE::SequenceNavigator::FNavigationToolFilterBar::GetOrCreateSearchBoxWidget()
```

[Разбор связанной реализации](symbols-0323.md#sym-322476)

<a id="sym-324678"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GenerateWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 62 · prototype

```
TSharedRef<SNavigationToolFilterBar> UE::SequenceNavigator::FNavigationToolFilterBar::GenerateWidget()
```

[Разбор связанной реализации](symbols-0323.md#sym-322477)

<a id="sym-324679"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AreFiltersMuted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 64 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AreFiltersMuted() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322478)

<a id="sym-324680"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MuteFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 65 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::MuteFilters(const bool bInMute)
```

[Разбор связанной реализации](symbols-0323.md#sym-322479)

<a id="sym-324681"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleMuteFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 66 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleMuteFilters()
```

[Разбор связанной реализации](symbols-0323.md#sym-322480)

<a id="sym-324682"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CanResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 68 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::CanResetFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322482)

<a id="sym-324683"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ResetFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 69 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ResetFilters()
```

[Разбор связанной реализации](symbols-0323.md#sym-322481)

<a id="sym-324684"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnFiltersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 71 · function

```
FNavigationToolFiltersChanged & UE::SequenceNavigator::FNavigationToolFilterBar::OnFiltersChanged()
```

Границы Ctags · строки 71–71

```
71 Возвращает FiltersChangedEvent
```

<a id="sym-324685"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnLayoutChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 72 · function

```
FOnLayoutChanged & UE::SequenceNavigator::FNavigationToolFilterBar::OnLayoutChanged()
```

Границы Ctags · строки 72–72

```
72 Возвращает LayoutChangedEvent
```

<a id="sym-324686"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnActivationStateChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 73 · function

```
FSimpleMulticastDelegate & UE::SequenceNavigator::FNavigationToolFilterBar::OnActivationStateChanged()
```

Границы Ctags · строки 73–73

```
73 Возвращает ActivationStateChangedEvent
```

<a id="sym-324687"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 74 · function

```
FOnVisibilityChanged & UE::SequenceNavigator::FNavigationToolFilterBar::OnVisibilityChanged()
```

Границы Ctags · строки 74–74

```
74 Возвращает VisibilityChangedEvent
```

<a id="sym-324688"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnRequestUpdate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 75 · function

```
FSimpleMulticastDelegate & UE::SequenceNavigator::FNavigationToolFilterBar::OnRequestUpdate()
```

Границы Ctags · строки 75–75

```
75 Возвращает RequestUpdateEvent
```

<a id="sym-324689"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnTextFilterTextChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 76 · function

```
FSimpleMulticastDelegate & UE::SequenceNavigator::FNavigationToolFilterBar::OnTextFilterTextChanged()
```

Границы Ctags · строки 76–76

```
76 Возвращает TextFilterTextChangedEvent
```

<a id="sym-324690"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnMuteFiltersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 77 · function

```
FMuteStateChangedDelegate & UE::SequenceNavigator::FNavigationToolFilterBar::OnMuteFiltersChanged()
```

Границы Ctags · строки 77–77

```
77 Возвращает MuteFiltersChangedEvent
```

<a id="sym-324691"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 79 · prototype

```
TSharedRef<FNavigationToolFilter_Text> UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilter() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322487)

<a id="sym-324692"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterErrorText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 80 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterErrorText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322488)

<a id="sym-324693"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FindFilterByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 82 · prototype

```
TSharedPtr<FNavigationToolFilter> UE::SequenceNavigator::FNavigationToolFilterBar::FindFilterByDisplayName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322490)

<a id="sym-324694"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FindCustomTextFilterByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 83 · prototype

```
TSharedPtr<FNavigationToolFilter_CustomText> UE::SequenceNavigator::FNavigationToolFilterBar::FindCustomTextFilterByDisplayName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322492)

<a id="sym-324695"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFiltersEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 85 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFiltersEnabled() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322493)

<a id="sym-324696"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetIdentifier

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 89 · prototype

```
FName UE::SequenceNavigator::FNavigationToolFilterBar::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322475)

<a id="sym-324697"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 91 · prototype

```
ISequencer & UE::SequenceNavigator::FNavigationToolFilterBar::GetSequencer() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322473)

<a id="sym-324698"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommandList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 93 · prototype

```
TSharedPtr<FUICommandList> UE::SequenceNavigator::FNavigationToolFilterBar::GetCommandList() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322474)

<a id="sym-324699"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 95 · prototype

```
FText UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322483)

<a id="sym-324700"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterString

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 96 · prototype

```
FString UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterString() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322484)

<a id="sym-324701"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetTextFilterString

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 97 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::SetTextFilterString(const FString & InText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322485)

<a id="sym-324702"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DoesTextFilterStringContainExpressionPair

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 99 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::DoesTextFilterStringContainExpressionPair(const ISequencerTextFilterExpressionContext & InExpression) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322486)

<a id="sym-324703"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::RequestFilterUpdate

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 101 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::RequestFilterUpdate()
```

[Разбор связанной реализации](symbols-0323.md#sym-322489)

<a id="sym-324704"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::EnableAllFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 103 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::EnableAllFilters(const bool bInEnable,const TArray<FString> & InExceptionFilterNames)
```

[Разбор связанной реализации](symbols-0323.md#sym-322503)

<a id="sym-324705"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 105 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters(const bool bInActivate,const TArray<FString> & InExceptionFilterNames)
```

[Разбор связанной реализации](symbols-0323.md#sym-322505)

<a id="sym-324706"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AreAllEnabledFiltersActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 107 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AreAllEnabledFiltersActive(const bool bInActive,const TArray<FString> InExceptionFilterNames) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322508)

<a id="sym-324707"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateAllEnabledFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 108 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ActivateAllEnabledFilters(const bool bInActivate,const TArray<FString> InExceptionFilterNames)
```

[Разбор связанной реализации](symbols-0323.md#sym-322509)

<a id="sym-324708"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleActivateAllEnabledFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 109 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleActivateAllEnabledFilters()
```

[Разбор связанной реализации](symbols-0323.md#sym-322510)

<a id="sym-324709"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterActiveByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 111 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterActiveByDisplayName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322494)

<a id="sym-324710"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterEnabledByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 112 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterEnabledByDisplayName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322495)

<a id="sym-324711"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterActiveByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 113 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterActiveByDisplayName(const FString & InFilterName,const bool bInActive,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-0323.md#sym-322496)

<a id="sym-324712"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterEnabledByDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 114 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterEnabledByDisplayName(const FString & InFilterName,const bool bInEnabled,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-0323.md#sym-322497)

<a id="sym-324713"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterDisplayNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 116 · prototype

```
TArray<FText> UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterDisplayNames() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322527)

<a id="sym-324714"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCustomTextFilterNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 117 · prototype

```
TArray<FText> UE::SequenceNavigator::FNavigationToolFilterBar::GetCustomTextFilterNames() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322528)

<a id="sym-324715"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTotalDisplayNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 119 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolFilterBar::GetTotalDisplayNodeCount() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322529)

<a id="sym-324716"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilteredDisplayNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 120 · prototype

```
int32 UE::SequenceNavigator::FNavigationToolFilterBar::GetFilteredDisplayNodeCount() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322530)

<a id="sym-324717"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterExpressionEvaluator

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 122 · prototype

```
const FTextFilterExpressionEvaluator & UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterExpressionEvaluator() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322550)

<a id="sym-324718"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterExpressionContexts

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 123 · prototype

```
TArray<TSharedRef<ISequencerTextFilterExpressionContext>> UE::SequenceNavigator::FNavigationToolFilterBar::GetTextFilterExpressionContexts() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322551)

<a id="sym-324719"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GenerateTextFilterStringFromEnabledFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 124 · prototype

```
FString UE::SequenceNavigator::FNavigationToolFilterBar::GenerateTextFilterStringFromEnabledFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322552)

<a id="sym-324720"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 129 · prototype

```
FNavigationToolFilterData & UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterData()
```

[Разбор связанной реализации](symbols-0323.md#sym-322549)

Комментарий исходника

```
~ Begin INavigationToolFilterBar
```

<a id="sym-324721"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AnyCommonFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 134 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AnyCommonFilterActive() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322498)

<a id="sym-324722"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 135 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFilterActive(const bool bCheckTextFilter=true,const bool bInCheckHideIsolateFilter=true,const bool bInCheckCommonFilters=true,const bool bInCheckInternalFilters=true,const bool bInCheckCustomTextFilters=true) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322500)

<a id="sym-324723"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 140 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterActive(const TSharedRef<FNavigationToolFilter> InFilter) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322501)

<a id="sym-324724"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 141 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterActive(const TSharedRef<FNavigationToolFilter> & InFilter,const bool bInActive,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-0323.md#sym-322502)

<a id="sym-324725"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 142 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCommonFilters(const bool bInActivate,const TArray<TSharedRef<FFilterCategory>> & InMatchCategories,const TArray<TSharedRef<FNavigationToolFilter>> & InExceptions)
```

[Разбор связанной реализации](symbols-0323.md#sym-322506)

<a id="sym-324726"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetActiveFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 145 · prototype

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterBar::GetActiveFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322511)

<a id="sym-324727"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 149 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCommonFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322513)

<a id="sym-324728"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 150 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledFilter(const TArray<TSharedRef<FNavigationToolFilter>> & InFilters={}) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322515)

<a id="sym-324729"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 151 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyFilterEnabled() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322516)

<a id="sym-324730"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 152 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterEnabled(const TSharedRef<FNavigationToolFilter> InFilter) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322517)

<a id="sym-324731"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 153 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::SetFilterEnabled(const TSharedRef<FNavigationToolFilter> InFilter,const bool bInEnabled,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-0323.md#sym-322518)

<a id="sym-324732"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::EnableFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 154 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::EnableFilters(const bool bInEnable,const TArray<TSharedRef<FFilterCategory>> InMatchCategories={} ,const TArray<TSharedRef<FNavigationToolFilter>> InExceptions={})
```

[Разбор связанной реализации](symbols-0323.md#sym-322519)

<a id="sym-324733"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterEnabled

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 157 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterEnabled(const TSharedRef<FNavigationToolFilter> InFilter)
```

[Разбор связанной реализации](symbols-0323.md#sym-322521)

<a id="sym-324734"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 158 · prototype

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322522)

<a id="sym-324735"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 162 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasAnyCommonFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322524)

<a id="sym-324736"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AddFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 163 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AddFilter(const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0323.md#sym-322525)

<a id="sym-324737"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::RemoveFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 164 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::RemoveFilter(const TSharedRef<FNavigationToolFilter> & InFilter)
```

[Разбор связанной реализации](symbols-0323.md#sym-322526)

<a id="sym-324738"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 166 · prototype

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilters(const TArray<TSharedRef<FFilterCategory>> & InCategories={}) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322531)

<a id="sym-324739"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AnyCustomTextFilterActive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 170 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AnyCustomTextFilterActive() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322532)

<a id="sym-324740"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 171 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::HasEnabledCustomTextFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322533)

<a id="sym-324741"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetAllCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 172 · prototype

```
TArray<TSharedRef<FNavigationToolFilter_CustomText>> UE::SequenceNavigator::FNavigationToolFilterBar::GetAllCustomTextFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322534)

<a id="sym-324742"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::AddCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 173 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::AddCustomTextFilter(const TSharedRef<FNavigationToolFilter_CustomText> & InFilter,const bool bInAddToConfig)
```

[Разбор связанной реализации](symbols-0323.md#sym-322535)

<a id="sym-324743"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::RemoveCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 174 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::RemoveCustomTextFilter(const TSharedRef<FNavigationToolFilter_CustomText> & InFilter,const bool bInRemoveFromConfig)
```

[Разбор связанной реализации](symbols-0323.md#sym-322536)

<a id="sym-324744"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 175 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ActivateCustomTextFilters(const bool bInActivate,const TArray<TSharedRef<FNavigationToolFilter_CustomText>> InExceptions={})
```

[Разбор связанной реализации](symbols-0323.md#sym-322537)

<a id="sym-324745"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::EnableCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 176 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::EnableCustomTextFilters(const bool bInEnable,const TArray<TSharedRef<FNavigationToolFilter_CustomText>> InExceptions={})
```

[Разбор связанной реализации](symbols-0323.md#sym-322538)

<a id="sym-324746"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 177 · prototype

```
TArray<TSharedRef<FNavigationToolFilter_CustomText>> UE::SequenceNavigator::FNavigationToolFilterBar::GetEnabledCustomTextFilters() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322539)

<a id="sym-324747"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 181 · prototype

```
TSet<TSharedRef<FFilterCategory>> UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterCategories(const TSet<TSharedRef<FNavigationToolFilter>> * InFilters=nullptr) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322540)

<a id="sym-324748"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetConfigCategories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 182 · prototype

```
TSet<TSharedRef<FFilterCategory>> UE::SequenceNavigator::FNavigationToolFilterBar::GetConfigCategories() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322541)

<a id="sym-324749"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetClassTypeCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 183 · prototype

```
TSharedRef<FFilterCategory> UE::SequenceNavigator::FNavigationToolFilterBar::GetClassTypeCategory() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322542)

<a id="sym-324750"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetComponentTypeCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 184 · prototype

```
TSharedRef<FFilterCategory> UE::SequenceNavigator::FNavigationToolFilterBar::GetComponentTypeCategory() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322543)

<a id="sym-324751"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetMiscCategory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 185 · prototype

```
TSharedRef<FFilterCategory> UE::SequenceNavigator::FNavigationToolFilterBar::GetMiscCategory() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322544)

<a id="sym-324752"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FilterNodes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 189 · prototype

```
const FNavigationToolFilterData & UE::SequenceNavigator::FNavigationToolFilterBar::FilterNodes()
```

[Разбор связанной реализации](symbols-0323.md#sym-322548)

<a id="sym-324753"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ShouldUpdateOnTrackValueChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 191 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::ShouldUpdateOnTrackValueChanged() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322555)

<a id="sym-324754"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 193 · prototype

```
TSharedRef<SComboButton> UE::SequenceNavigator::FNavigationToolFilterBar::MakeAddFilterButton()
```

[Разбор связанной реализации](symbols-0323.md#sym-322556)

<a id="sym-324755"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ShouldShowFilterBarWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 195 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::ShouldShowFilterBarWidget() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322562)

<a id="sym-324756"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterBarVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 196 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterBarVisible() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322563)

<a id="sym-324757"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterBarVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 197 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterBarVisibility()
```

[Разбор связанной реализации](symbols-0323.md#sym-322564)

<a id="sym-324758"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 199 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterBarLayout(const EFilterBarLayout InLayout) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322565)

<a id="sym-324759"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetToVerticalLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 200 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::SetToVerticalLayout()
```

[Разбор связанной реализации](symbols-0323.md#sym-322566)

<a id="sym-324760"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SetToHorizontalLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 201 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::SetToHorizontalLayout()
```

[Разбор связанной реализации](symbols-0323.md#sym-322567)

<a id="sym-324761"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterBarLayout

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 202 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::ToggleFilterBarLayout()
```

[Разбор связанной реализации](symbols-0323.md#sym-322568)

<a id="sym-324762"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateWindow_AddCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 204 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateWindow_AddCustomTextFilter(const FCustomTextFilterData & InCustomTextFilterData=FCustomTextFilterData ())
```

[Разбор связанной реализации](symbols-0323.md#sym-322569)

<a id="sym-324763"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateWindow_EditCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 205 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateWindow_EditCustomTextFilter(const TSharedPtr<FNavigationToolFilter_CustomText> & InCustomTextFilter)
```

[Разбор связанной реализации](symbols-0323.md#sym-322570)

<a id="sym-324764"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 207 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported(const TSharedRef<FNavigationToolFilter> & InFilter) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322581)

<a id="sym-324765"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 208 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsFilterSupported(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322582)

<a id="sym-324766"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OpenTextExpressionHelp

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 210 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::OpenTextExpressionHelp()
```

[Разбор связанной реализации](symbols-0323.md#sym-322584)

<a id="sym-324767"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::SaveCurrentFilterSetAsCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 211 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::SaveCurrentFilterSetAsCustomTextFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322585)

<a id="sym-324768"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateNewTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 212 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateNewTextFilter()
```

[Разбор связанной реализации](symbols-0323.md#sym-322586)

<a id="sym-324769"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::DoesCommonFilterPass

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 214 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::DoesCommonFilterPass(const Sequencer::TViewModelPtr<Sequencer::FViewModel> & InViewModel,const FString & InFilterName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-324770"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilterKeySuggestions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 216 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilterKeySuggestions(TArray<FSequencerFilterSuggestion> & OutSuggestions) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322589)

<a id="sym-324771"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilterValueSuggestions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 217 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFilterValueSuggestions(const FString & InKey,TArray<FSequencerFilterSuggestion> & OutSuggestions) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322590)

<a id="sym-324772"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::IsCommonFilterName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 219 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::IsCommonFilterName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322591)

<a id="sym-324773"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFiltersImpl

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 222 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::GetCommonFiltersImpl(TArray<TSharedPtr<void>> & OutTypeErasedFilters) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322504)

<a id="sym-324774"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateDefaultFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 224 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateDefaultFilters()
```

[Разбор связанной реализации](symbols-0323.md#sym-322468)

<a id="sym-324775"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CreateCustomTextFiltersFromConfig

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 225 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::CreateCustomTextFiltersFromConfig()
```

[Разбор связанной реализации](symbols-0323.md#sym-322472)

<a id="sym-324776"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::PassesAnyCommonFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 227 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::PassesAnyCommonFilter(const FNavigationToolViewModelPtr & InNode)
```

[Разбор связанной реализации](symbols-0323.md#sym-322545)

<a id="sym-324777"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::PassesAllCustomTextFilters

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 228 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::PassesAllCustomTextFilters(const FNavigationToolViewModelPtr & InNode)
```

[Разбор связанной реализации](symbols-0323.md#sym-322547)

<a id="sym-324778"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 230 · prototype

```
TArray<TSharedRef<FNavigationToolFilter>> UE::SequenceNavigator::FNavigationToolFilterBar::GetFilterList(const bool bInIncludeCustomTextFilters=false) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322554)

<a id="sym-324779"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 232 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322577)

<a id="sym-324780"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextCommitted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 233 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextCommitted(const FText & InFilterText,const ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0323.md#sym-322578)

<a id="sym-324781"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextSaved

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 234 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::OnSearchTextSaved(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322579)

<a id="sym-324782"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::BroadcastFiltersChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 236 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::BroadcastFiltersChanged(const TSharedRef<FNavigationToolFilter> & InFilter,const ENavigationToolFilterChange InChangeType)
```

[Разбор связанной реализации](symbols-0323.md#sym-322580)

<a id="sym-324783"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::FilterNodesRecursive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 278 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::FilterNodesRecursive(INavigationToolView & InToolView,const UNavigationToolSettings & InSettings,const bool bInHasActiveFilter,const FNavigationToolViewModelWeakPtr & InWeakStartNode)
```

[Разбор связанной реализации](symbols-0323.md#sym-322553)

Комментарий исходника

```
Do not call directly! Should only be called by FilterNodes().
```

<a id="sym-324784"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::CheckFilterNameValidity

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 283 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::CheckFilterNameValidity(const FString & InNewFilterName,const FString & InOldFilterName,const bool bInIsEdit,FText & OutErrorText) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322571)

<a id="sym-324785"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::TryCreateCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 285 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::TryCreateCustomTextFilter(const FCustomTextFilterData & InNewFilterData,const FString & InOldFilterName,const bool bInApply,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322572)

<a id="sym-324786"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::TryModifyCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 286 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::TryModifyCustomTextFilter(const FCustomTextFilterData & InNewFilterData,const FString & InOldFilterName,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322575)

<a id="sym-324787"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::TryDeleteCustomTextFilter

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 287 · prototype

```
bool UE::SequenceNavigator::FNavigationToolFilterBar::TryDeleteCustomTextFilter(const FString & InFilterName,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322573)

<a id="sym-324788"></a>

## UE::SequenceNavigator::FNavigationToolFilterBar::HandleTextFilterChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterBar.h, строка 289 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterBar::HandleTextFilterChanged()
```

[Разбор связанной реализации](symbols-0323.md#sym-322574)

<a id="sym-324789"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FNavigationToolFilterData

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 17 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolFilterData::FNavigationToolFilterData(const FString & InRawFilterText)
```

[Разбор связанной реализации](symbols-0323.md#sym-322596)

<a id="sym-324790"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::operator ==

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 19 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolFilterData::operator ==(const FNavigationToolFilterData & InRhs) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322597)

<a id="sym-324791"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::operator !=

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 20 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolFilterData::operator !=(const FNavigationToolFilterData & InRhs) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322598)

<a id="sym-324792"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::Reset

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 22 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolFilterData::Reset()
```

[Разбор связанной реализации](symbols-0323.md#sym-322599)

<a id="sym-324793"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetRawFilterText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 24 · prototype

```
UE_API FString UE::SequenceNavigator::FNavigationToolFilterData::GetRawFilterText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322600)

<a id="sym-324794"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetDisplayNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 26 · prototype

```
UE_API uint32 UE::SequenceNavigator::FNavigationToolFilterData::GetDisplayNodeCount() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322601)

<a id="sym-324795"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetTotalNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 27 · prototype

```
UE_API uint32 UE::SequenceNavigator::FNavigationToolFilterData::GetTotalNodeCount() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322602)

<a id="sym-324796"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetFilterInCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 29 · prototype

```
UE_API uint32 UE::SequenceNavigator::FNavigationToolFilterData::GetFilterInCount() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322603)

<a id="sym-324797"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::GetFilterOutCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 30 · prototype

```
UE_API uint32 UE::SequenceNavigator::FNavigationToolFilterData::GetFilterOutCount() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322604)

<a id="sym-324798"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::IncrementTotalNodeCount

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 32 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolFilterData::IncrementTotalNodeCount()
```

[Разбор связанной реализации](symbols-0323.md#sym-322605)

<a id="sym-324799"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterInNode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 34 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolFilterData::FilterInNode(const FNavigationToolViewModelWeakPtr & InWeakNode)
```

[Разбор связанной реализации](symbols-0323.md#sym-322606)

<a id="sym-324800"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterOutNode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 35 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolFilterData::FilterOutNode(const FNavigationToolViewModelWeakPtr & InWeakNode)
```

[Разбор связанной реализации](symbols-0323.md#sym-322607)

<a id="sym-324801"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterInParentChildNodes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 37 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolFilterData::FilterInParentChildNodes(const FNavigationToolViewModelWeakPtr & InWeakNode,const bool bInIncludeSelf,const bool bInIncludeParents,const bool bInIncludeChildren=false)
```

[Разбор связанной реализации](symbols-0323.md#sym-322608)

<a id="sym-324802"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::FilterInNodeWithAncestors

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 40 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolFilterData::FilterInNodeWithAncestors(const FNavigationToolViewModelWeakPtr & InWeakNode)
```

[Разбор связанной реализации](symbols-0323.md#sym-322610)

<a id="sym-324803"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::ContainsFilterInNodes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 42 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolFilterData::ContainsFilterInNodes(const FNavigationToolFilterData & InOtherData) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322611)

<a id="sym-324804"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::IsFilteredIn

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 44 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolFilterData::IsFilteredIn(const FNavigationToolViewModelWeakPtr & InWeakNode) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322612)

<a id="sym-324805"></a>

## UE::SequenceNavigator::FNavigationToolFilterData::IsFilteredOut

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/NavigationToolFilterData.h, строка 45 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolFilterData::IsFilteredOut(const FNavigationToolViewModelWeakPtr & InWeakNode) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322613)

<a id="sym-324806"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::FNavigationToolFilterTextExpressionContext

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.h, строка 21 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::FNavigationToolFilterTextExpressionContext(INavigationToolFilterBar & InFilterInterface)
```

[Разбор связанной реализации](symbols-0323.md#sym-322614)

<a id="sym-324807"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::SetFilterItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.h, строка 23 · prototype

```
void UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::SetFilterItem(const FNavigationToolViewModelPtr & InFilterItem)
```

[Разбор связанной реализации](symbols-0323.md#sym-322615)

<a id="sym-324808"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::TestBasicStringExpression

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.h, строка 27 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322616)

<a id="sym-324809"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::TestComplexExpression

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.h, строка 30 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322617)

<a id="sym-324810"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::GetFocusedMovieSceneSequence

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.h, строка 38 · prototype

```
UE_API UMovieSceneSequence * UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::GetFocusedMovieSceneSequence() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322618)

<a id="sym-324811"></a>

## UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::GetFocusedGetMovieScene

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/TextExpressions/NavigationToolFilterTextExpressionContext.h, строка 39 · prototype

```
UE_API UMovieScene * UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext::GetFocusedGetMovieScene() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322619)

<a id="sym-324812"></a>

## UNavigationToolFilterTextExpressionExtension::AddFilterTextExpressionExtensions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Filters/TextExpressions/NavigationToolFilterTextExpressionExtension.h, строка 31 · function

```
void UNavigationToolFilterTextExpressionExtension::AddFilterTextExpressionExtensions(UE::SequenceNavigator::INavigationToolFilterBar & InOutFilterInterface,TArray<TSharedRef<UE::SequenceNavigator::FNavigationToolFilterTextExpressionContext>> & InOutExpressionList) const
```

AST · строки 31–33

```
33 Пустое тело функции.
```

<a id="sym-324813"></a>

## UE::SequenceNavigator::INavigationTool::~INavigationTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 42 · prototype

```
UE::SequenceNavigator::INavigationTool::~INavigationTool()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324814"></a>

## UE::SequenceNavigator::INavigationTool::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 44 · prototype

```
UE::SequenceNavigator::INavigationTool::DECLARE_MULTICAST_DELEGATE(FOnToolLoaded)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnToolLoaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-324815"></a>

## UE::SequenceNavigator::INavigationTool::GetOnToolLoaded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 45 · prototype

```
FOnToolLoaded & UE::SequenceNavigator::INavigationTool::GetOnToolLoaded()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324816"></a>

## UE::SequenceNavigator::INavigationTool::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 47 · prototype

```
TSharedPtr<ISequencer> UE::SequenceNavigator::INavigationTool::GetSequencer() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324817"></a>

## UE::SequenceNavigator::INavigationTool::IsToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 49 · prototype

```
bool UE::SequenceNavigator::INavigationTool::IsToolTabVisible() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324818"></a>

## UE::SequenceNavigator::INavigationTool::ShowHideToolTab

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 50 · prototype

```
void UE::SequenceNavigator::INavigationTool::ShowHideToolTab(const bool bInVisible)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324819"></a>

## UE::SequenceNavigator::INavigationTool::ToggleToolTabVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 51 · prototype

```
void UE::SequenceNavigator::INavigationTool::ToggleToolTabVisible()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324820"></a>

## UE::SequenceNavigator::INavigationTool::ForEachProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 53 · prototype

```
void UE::SequenceNavigator::INavigationTool::ForEachProvider(const TFunction<bool (const TSharedRef<FNavigationToolProvider> & InToolProvider)> & InPredicate) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324821"></a>

## UE::SequenceNavigator::INavigationTool::GetBaseCommandList

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 56 · prototype

```
TSharedPtr<FUICommandList> UE::SequenceNavigator::INavigationTool::GetBaseCommandList() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324822"></a>

## UE::SequenceNavigator::INavigationTool::RegisterToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 59 · prototype

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::INavigationTool::RegisterToolView(const int32 InToolViewId)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324823"></a>

## UE::SequenceNavigator::INavigationTool::GetToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 62 · prototype

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::INavigationTool::GetToolView(const int32 InToolViewId) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324824"></a>

## UE::SequenceNavigator::INavigationTool::GetMostRecentToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 65 · prototype

```
TSharedPtr<INavigationToolView> UE::SequenceNavigator::INavigationTool::GetMostRecentToolView() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324825"></a>

## UE::SequenceNavigator::INavigationTool::FindOrAdd

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 69 · function

```
FNavigationToolViewModelPtr UE::SequenceNavigator::INavigationTool::FindOrAdd(const TSharedRef<FNavigationToolProvider> & InProvider,InArgTypes &&...InArgs)
```

AST · строки 69–88

```
71 Объявляет — const Sequencer::TViewModelPtr<InItemType> Item = MakeShared<InItemType>(*this, Forward<InArgTypes>(InArgs)...);
72 Вызывает Item->SetProvider(InProvider)
75 Объявляет — const FNavigationToolItemId ItemId = Item->GetItemId();
76 Объявляет — const FNavigationToolViewModelPtr ExistingItem = FindItem(ItemId);
77 Если (ExistingItem.IsValid() && ExistingItem->IsItemValid() && ExistingItem.AsModel()->IsA<InItemType>())
79   Возвращает ExistingItem
82 Если (Item->IsAllowedInTool())
84   Вызывает RegisterItem(Item)
87 Возвращает Item
```

<a id="sym-324826"></a>

## UE::SequenceNavigator::INavigationTool::GetItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 92 · function

```
INavigationToolItemProxyFactory * UE::SequenceNavigator::INavigationTool::GetItemProxyFactory() const
```

AST · строки 92–102

```
95 Если (INavigationToolItemProxyFactory* Factory = GetItemProxyRegistry().GetItemProxyFactory<InItemProxyType>())
97   Возвращает Factory
101 Возвращает FNavigationToolExtender::GetItemProxyRegistry().GetItemProxyFactory<InItemProxyType>()
```

<a id="sym-324827"></a>

## UE::SequenceNavigator::INavigationTool::GetOrCreateItemProxy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 110 · function

```
TSharedPtr<FNavigationToolItemProxy> UE::SequenceNavigator::INavigationTool::GetOrCreateItemProxy(const FNavigationToolViewModelPtr & InParentItem,InArgTypes &&...InArgs)
```

AST · строки 110–136

```
112 Если (!InParentItem.IsValid() || !InParentItem->IsAllowedInTool())
114   Возвращает nullptr
117 Объявляет — INavigationToolItemProxyFactory* const Factory = GetItemProxyFactory<InItemProxyType>();
118 Если (!Factory)
120   Возвращает nullptr
123 Объявляет — TSharedPtr<FNavigationToolItemProxy> OutItemProxy;
124 Если (const FNavigationToolViewModelPtr ExistingItemProxy = FindItem(FNavigationToolItemId(InParentItem, *Factory)))
126   Вызывает check(ExistingItemProxy.AsModel()->IsA<FNavigationToolItemProxy>())
127   Вызывает ExistingItemProxy->SetParent(InParentItem)
128   Записывает в OutItemProxy значение ExistingItemProxy.ImplicitCast()
130 Иначе
132   Записывает в OutItemProxy значение Factory->CreateItemProxy(*this, InParentItem)
134 Вызывает RegisterItem(OutItemProxy)
135 Возвращает OutItemProxy
```

<a id="sym-324828"></a>

## UE::SequenceNavigator::INavigationTool::GetRegisteredItemProxyTypeNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 139 · prototype

```
TArray<FName> UE::SequenceNavigator::INavigationTool::GetRegisteredItemProxyTypeNames() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324829"></a>

## UE::SequenceNavigator::INavigationTool::IsObjectAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 145 · prototype

```
bool UE::SequenceNavigator::INavigationTool::IsObjectAllowedInTool(const UObject * const InObject) const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324830"></a>

## UE::SequenceNavigator::INavigationTool::RegisterItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 148 · prototype

```
void UE::SequenceNavigator::INavigationTool::RegisterItem(const FNavigationToolViewModelPtr & InItem)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324831"></a>

## UE::SequenceNavigator::INavigationTool::UnregisterItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 151 · prototype

```
void UE::SequenceNavigator::INavigationTool::UnregisterItem(const FNavigationToolItemId & InItemId)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324832"></a>

## UE::SequenceNavigator::INavigationTool::RequestRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 154 · prototype

```
void UE::SequenceNavigator::INavigationTool::RequestRefresh()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324833"></a>

## UE::SequenceNavigator::INavigationTool::Refresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 161 · prototype

```
void UE::SequenceNavigator::INavigationTool::Refresh()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324834"></a>

## UE::SequenceNavigator::INavigationTool::GetTreeRoot

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 164 · prototype

```
FNavigationToolViewModelWeakPtr UE::SequenceNavigator::INavigationTool::GetTreeRoot() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324835"></a>

## UE::SequenceNavigator::INavigationTool::FindItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 170 · prototype

```
FNavigationToolViewModelPtr UE::SequenceNavigator::INavigationTool::FindItem(const FNavigationToolItemId & InItemId) const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324836"></a>

## UE::SequenceNavigator::INavigationTool::TryFindItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 177 · prototype

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::INavigationTool::TryFindItems(const Sequencer::FViewModelPtr & InSequencerOutlinerViewModel) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324837"></a>

## UE::SequenceNavigator::INavigationTool::SetIgnoreNotify

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 184 · prototype

```
void UE::SequenceNavigator::INavigationTool::SetIgnoreNotify(const ENavigationToolIgnoreNotifyFlags InFlag,const bool bInIgnore)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324838"></a>

## UE::SequenceNavigator::INavigationTool::OnSequencerSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 187 · prototype

```
void UE::SequenceNavigator::INavigationTool::OnSequencerSelectionChanged()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324839"></a>

## UE::SequenceNavigator::INavigationTool::GetSelectedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 190 · prototype

```
TArray<FNavigationToolViewModelWeakPtr> UE::SequenceNavigator::INavigationTool::GetSelectedItems(const bool bInNormalizeToTopLevelSelections=false) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324840"></a>

## UE::SequenceNavigator::INavigationTool::SelectItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 197 · prototype

```
void UE::SequenceNavigator::INavigationTool::SelectItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const ENavigationToolItemSelectionFlags InFlags=ENavigationToolItemSelectionFlags::SignalSelectionChange) const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324841"></a>

## UE::SequenceNavigator::INavigationTool::ClearItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 204 · prototype

```
void UE::SequenceNavigator::INavigationTool::ClearItemSelection(const bool bInSignalSelectionChange) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324842"></a>

## UE::SequenceNavigator::INavigationTool::SetItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 207 · prototype

```
void UE::SequenceNavigator::INavigationTool::SetItemColor(const FNavigationToolViewModelPtr & InItem,const FColor & InColor)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324843"></a>

## UE::SequenceNavigator::INavigationTool::RemoveItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 210 · prototype

```
void UE::SequenceNavigator::INavigationTool::RemoveItemColor(const FNavigationToolViewModelPtr & InItem)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324844"></a>

## UE::SequenceNavigator::INavigationTool::FindItemColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 218 · prototype

```
TOptional<FColor> UE::SequenceNavigator::INavigationTool::FindItemColor(const FNavigationToolViewModelPtr & InItem,bool bRecurseParent=true) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324845"></a>

## UE::SequenceNavigator::INavigationTool::NewItemAction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 226 · function

```
TSharedRef<InItemActionType> UE::SequenceNavigator::INavigationTool::NewItemAction(InArgTypes &&...InArgs)
```

AST · строки 226–229

```
228 Возвращает MakeShared<InItemActionType>(Forward<InArgTypes>(InArgs)...)
```

<a id="sym-324846"></a>

## UE::SequenceNavigator::INavigationTool::EnqueueItemAction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 237 · function

```
void UE::SequenceNavigator::INavigationTool::EnqueueItemAction(InArgTypes &&...InArgs)
```

AST · строки 237–240

```
239 Вызывает EnqueueItemActions({ NewItemAction<InItemActionType>(Forward<InArgTypes>(InArgs)...) })
```

<a id="sym-324847"></a>

## UE::SequenceNavigator::INavigationTool::EnqueueItemActions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 243 · prototype

```
void UE::SequenceNavigator::INavigationTool::EnqueueItemActions(TArray<TSharedPtr<INavigationToolItemAction>> && InItemActions)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324848"></a>

## UE::SequenceNavigator::INavigationTool::NotifyToolItemRenamed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 246 · prototype

```
void UE::SequenceNavigator::INavigationTool::NotifyToolItemRenamed(const FNavigationToolViewModelPtr & InItem)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324849"></a>

## UE::SequenceNavigator::INavigationTool::NotifyToolItemDeleted

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 249 · prototype

```
void UE::SequenceNavigator::INavigationTool::NotifyToolItemDeleted(const FNavigationToolViewModelPtr & InItem)
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324850"></a>

## UE::SequenceNavigator::INavigationTool::GetItemProxyRegistry

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationTool.h, строка 252 · prototype

```
const FNavigationToolItemProxyRegistry & UE::SequenceNavigator::INavigationTool::GetItemProxyRegistry() const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324851"></a>

## UE::SequenceNavigator::INavigationToolView::~INavigationToolView

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 27 · prototype

```
UE::SequenceNavigator::INavigationToolView::~INavigationToolView()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324852"></a>

## UE::SequenceNavigator::INavigationToolView::GetOwnerTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 29 · prototype

```
TSharedPtr<INavigationTool> UE::SequenceNavigator::INavigationToolView::GetOwnerTool() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324853"></a>

## UE::SequenceNavigator::INavigationToolView::GetToolWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 32 · prototype

```
TSharedPtr<SWidget> UE::SequenceNavigator::INavigationToolView::GetToolWidget() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324854"></a>

## UE::SequenceNavigator::INavigationToolView::GetSequencer

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 34 · prototype

```
TSharedPtr<ISequencer> UE::SequenceNavigator::INavigationToolView::GetSequencer() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324855"></a>

## UE::SequenceNavigator::INavigationToolView::RequestRefresh

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 37 · prototype

```
void UE::SequenceNavigator::INavigationToolView::RequestRefresh()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324856"></a>

## UE::SequenceNavigator::INavigationToolView::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 39 · prototype

```
UE::SequenceNavigator::INavigationToolView::DECLARE_MULTICAST_DELEGATE(FOnToolViewRefreshed)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnToolViewRefreshed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-324857"></a>

## UE::SequenceNavigator::INavigationToolView::GetOnToolViewRefreshed

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 40 · prototype

```
FOnToolViewRefreshed & UE::SequenceNavigator::INavigationToolView::GetOnToolViewRefreshed()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324858"></a>

## UE::SequenceNavigator::INavigationToolView::SetKeyboardFocus

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 42 · prototype

```
void UE::SequenceNavigator::INavigationToolView::SetKeyboardFocus()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324859"></a>

## UE::SequenceNavigator::INavigationToolView::GetItemDefaultViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 44 · prototype

```
ENavigationToolItemViewMode UE::SequenceNavigator::INavigationToolView::GetItemDefaultViewMode() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324860"></a>

## UE::SequenceNavigator::INavigationToolView::GetItemProxyViewMode

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 46 · prototype

```
ENavigationToolItemViewMode UE::SequenceNavigator::INavigationToolView::GetItemProxyViewMode() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324861"></a>

## UE::SequenceNavigator::INavigationToolView::IsColumnVisible

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 48 · prototype

```
bool UE::SequenceNavigator::INavigationToolView::IsColumnVisible(const TSharedPtr<INavigationToolColumn> & InColumn) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324862"></a>

## UE::SequenceNavigator::INavigationToolView::GetColumnMenuContent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::INavigationToolView::GetColumnMenuContent(const FName InColumnId)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324863"></a>

## UE::SequenceNavigator::INavigationToolView::GetChildrenOfItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 52 · prototype

```
void UE::SequenceNavigator::INavigationToolView::GetChildrenOfItem(const FNavigationToolViewModelWeakPtr InWeakItem,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324864"></a>

## UE::SequenceNavigator::INavigationToolView::GetChildrenOfItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 62 · prototype

```
void UE::SequenceNavigator::INavigationToolView::GetChildrenOfItem(const FNavigationToolViewModelWeakPtr InWeakItem,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const ENavigationToolItemViewMode InViewMode,const TSet<FNavigationToolViewModelWeakPtr> & InWeakRecursionDisallowedItems) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324865"></a>

## UE::SequenceNavigator::INavigationToolView::IsItemReadOnly

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 68 · prototype

```
bool UE::SequenceNavigator::INavigationToolView::IsItemReadOnly(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324866"></a>

## UE::SequenceNavigator::INavigationToolView::CanSelectItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 73 · prototype

```
bool UE::SequenceNavigator::INavigationToolView::CanSelectItem(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324867"></a>

## UE::SequenceNavigator::INavigationToolView::SelectItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 76 · prototype

```
void UE::SequenceNavigator::INavigationToolView::SelectItems(TArray<FNavigationToolViewModelWeakPtr> InWeakItems,const ENavigationToolItemSelectionFlags InFlags=ENavigationToolItemSelectionFlags::SignalSelectionChange)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324868"></a>

## UE::SequenceNavigator::INavigationToolView::ClearItemSelection

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 80 · prototype

```
void UE::SequenceNavigator::INavigationToolView::ClearItemSelection(const bool bInSignalSelectionChange=true)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324869"></a>

## UE::SequenceNavigator::INavigationToolView::IsItemSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 83 · prototype

```
bool UE::SequenceNavigator::INavigationToolView::IsItemSelected(const FNavigationToolViewModelWeakPtr & InWeakItem) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324870"></a>

## UE::SequenceNavigator::INavigationToolView::GetSelectedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 86 · prototype

```
TArray<FNavigationToolViewModelWeakPtr> UE::SequenceNavigator::INavigationToolView::GetSelectedItems() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324871"></a>

## UE::SequenceNavigator::INavigationToolView::OnDragDetected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 91 · prototype

```
FReply UE::SequenceNavigator::INavigationToolView::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324872"></a>

## UE::SequenceNavigator::INavigationToolView::OnDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 96 · prototype

```
FReply UE::SequenceNavigator::INavigationToolView::OnDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone,const FNavigationToolViewModelWeakPtr InWeakTargetItem)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324873"></a>

## UE::SequenceNavigator::INavigationToolView::OnCanDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 101 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::INavigationToolView::OnCanDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone,const FNavigationToolViewModelWeakPtr InWeakTargetItem) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324874"></a>

## UE::SequenceNavigator::INavigationToolView::IsItemExpanded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 107 · prototype

```
bool UE::SequenceNavigator::INavigationToolView::IsItemExpanded(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInUseFilter=true) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324875"></a>

## UE::SequenceNavigator::INavigationToolView::SetItemExpansion

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 111 · prototype

```
void UE::SequenceNavigator::INavigationToolView::SetItemExpansion(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInExpand,const bool bInUseFilter=true)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324876"></a>

## UE::SequenceNavigator::INavigationToolView::SetItemExpansionRecursive

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 115 · prototype

```
void UE::SequenceNavigator::INavigationToolView::SetItemExpansionRecursive(const FNavigationToolViewModelWeakPtr InWeakItem,const bool bInExpand)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324877"></a>

## UE::SequenceNavigator::INavigationToolView::SetParentItemExpansions

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 118 · prototype

```
void UE::SequenceNavigator::INavigationToolView::SetParentItemExpansions(const FNavigationToolViewModelWeakPtr & InWeakItem,const bool bInExpand)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324878"></a>

## UE::SequenceNavigator::INavigationToolView::CanExpandAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 121 · prototype

```
bool UE::SequenceNavigator::INavigationToolView::CanExpandAll() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324879"></a>

## UE::SequenceNavigator::INavigationToolView::ExpandAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 124 · prototype

```
void UE::SequenceNavigator::INavigationToolView::ExpandAll()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324880"></a>

## UE::SequenceNavigator::INavigationToolView::CanCollapseAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 127 · prototype

```
bool UE::SequenceNavigator::INavigationToolView::CanCollapseAll() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324881"></a>

## UE::SequenceNavigator::INavigationToolView::CollapseAll

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/INavigationToolView.h, строка 130 · prototype

```
void UE::SequenceNavigator::INavigationToolView::CollapseAll()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324882"></a>

## UE::SequenceNavigator::INavigationToolItemAction::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/INavigationToolItemAction.h, строка 24 · function

```
UE::SequenceNavigator::INavigationToolItemAction::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,INavigationToolItemAction,Sequencer::FViewModel)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 24–28

```
28 Возвращает false
```

<a id="sym-324883"></a>

## UE::SequenceNavigator::INavigationToolItemAction::Execute

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/INavigationToolItemAction.h, строка 31 · prototype

```
void UE::SequenceNavigator::INavigationToolItemAction::Execute(FNavigationTool & InTool)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324884"></a>

## UE::SequenceNavigator::INavigationToolItemAction::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/INavigationToolItemAction.h, строка 34 · prototype

```
void UE::SequenceNavigator::INavigationToolItemAction::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,const bool bInRecursive)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324885"></a>

## UE::SequenceNavigator::FNavigationToolAddItem::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolAddItem.h, строка 23 · prototype

```
UE::SequenceNavigator::FNavigationToolAddItem::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolAddItem,INavigationToolItemAction)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-324886"></a>

## UE::SequenceNavigator::FNavigationToolAddItem::~FNavigationToolAddItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolAddItem.h, строка 27 · prototype

```
UE::SequenceNavigator::FNavigationToolAddItem::~FNavigationToolAddItem()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324887"></a>

## UE::SequenceNavigator::FNavigationToolAddItem::ShouldTransact

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolAddItem.h, строка 30 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolAddItem::ShouldTransact() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322641)

Комментарий исходника

```
~ Begin INavigationToolAction
```

<a id="sym-324888"></a>

## UE::SequenceNavigator::FNavigationToolAddItem::Execute

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolAddItem.h, строка 31 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolAddItem::Execute(FNavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0323.md#sym-322642)

<a id="sym-324889"></a>

## UE::SequenceNavigator::FNavigationToolAddItem::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolAddItem.h, строка 32 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolAddItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322643)

<a id="sym-324890"></a>

## UE::SequenceNavigator::FNavigationToolRemoveItem::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolRemoveItem.h, строка 22 · prototype

```
UE::SequenceNavigator::FNavigationToolRemoveItem::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolRemoveItem,INavigationToolItemAction)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-324891"></a>

## UE::SequenceNavigator::FNavigationToolRemoveItem::~FNavigationToolRemoveItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolRemoveItem.h, строка 26 · prototype

```
UE::SequenceNavigator::FNavigationToolRemoveItem::~FNavigationToolRemoveItem()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324892"></a>

## UE::SequenceNavigator::FNavigationToolRemoveItem::Execute

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolRemoveItem.h, строка 29 · prototype

```
void UE::SequenceNavigator::FNavigationToolRemoveItem::Execute(FNavigationTool & InTool)
```

[Разбор связанной реализации](symbols-0323.md#sym-322645)

Комментарий исходника

```
~ Begin INavigationToolAction
```

<a id="sym-324893"></a>

## UE::SequenceNavigator::FNavigationToolRemoveItem::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemActions/NavigationToolRemoveItem.h, строка 30 · prototype

```
void UE::SequenceNavigator::FNavigationToolRemoveItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322646)

<a id="sym-324894"></a>

## UE::SequenceNavigator::TNavigationToolItemProxyDefaultFactoryBase::GetItemProxyTypeName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/Factories/NavigationToolItemProxyDefaultFactory.h, строка 20 · function

```
FName UE::SequenceNavigator::TNavigationToolItemProxyDefaultFactoryBase::GetItemProxyTypeName() const
```

AST · строки 20–23

```
22 Возвращает Sequencer::TAutoRegisterViewModelTypeID<InItemProxyType>::GetTypeTable().GetTypeName()
```

<a id="sym-324895"></a>

## UE::SequenceNavigator::TNavigationToolItemProxyDefaultFactoryBase::DefaultCreateItemProxy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/Factories/NavigationToolItemProxyDefaultFactory.h, строка 27 · function

```
TSharedRef<FNavigationToolItemProxy> UE::SequenceNavigator::TNavigationToolItemProxyDefaultFactoryBase::DefaultCreateItemProxy(InArgTypes &&...InArgs)
```

AST · строки 27–32

```
29 Объявляет — const TSharedRef<FNavigationToolItemProxy> ItemProxy = MakeShared<InItemProxyType>(Forward<InArgTypes>(InArgs)...);
30 Вызывает ItemProxy->SetPriority(InItemProxyPriority)
31 Возвращает ItemProxy
```

<a id="sym-324896"></a>

## UE::SequenceNavigator::TNavigationToolItemProxyDefaultFactory::CreateItemProxy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/Factories/NavigationToolItemProxyDefaultFactory.h, строка 40 · function

```
TSharedPtr<FNavigationToolItemProxy> UE::SequenceNavigator::TNavigationToolItemProxyDefaultFactory::CreateItemProxy(INavigationTool & InTool,const FNavigationToolViewModelPtr & InParentItem)
```

Возвращает результат this->DefaultCreateItemProxy с аргументами InTool, InParentItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает this->DefaultCreateItemProxy(InTool, InParentItem)
```

<a id="sym-324897"></a>

## UE::SequenceNavigator::INavigationToolItemProxyFactory::~INavigationToolItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/INavigationToolItemProxyFactory.h, строка 24 · prototype

```
UE::SequenceNavigator::INavigationToolItemProxyFactory::~INavigationToolItemProxyFactory()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324898"></a>

## UE::SequenceNavigator::INavigationToolItemProxyFactory::GetItemProxyTypeName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/INavigationToolItemProxyFactory.h, строка 27 · prototype

```
FName UE::SequenceNavigator::INavigationToolItemProxyFactory::GetItemProxyTypeName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324899"></a>

## UE::SequenceNavigator::INavigationToolItemProxyFactory::CreateItemProxy

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/INavigationToolItemProxyFactory.h, строка 30 · prototype

```
TSharedPtr<FNavigationToolItemProxy> UE::SequenceNavigator::INavigationToolItemProxyFactory::CreateItemProxy(INavigationTool & InTool,const FNavigationToolViewModelPtr & InParentItem)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324900"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolComponentProxy.h, строка 16 · prototype

```
UE::SequenceNavigator::FNavigationToolComponentProxy::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolComponentProxy,FNavigationToolItemProxy)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-324901"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolComponentProxy.h, строка 22 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolComponentProxy::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322648)

Комментарий исходника

```
~ Begin INavigationToolItem
```

<a id="sym-324902"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolComponentProxy.h, строка 23 · prototype

```
UE_API FSlateIcon UE::SequenceNavigator::FNavigationToolComponentProxy::GetIcon() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322649)

<a id="sym-324903"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolComponentProxy.h, строка 24 · prototype

```
UE_API FText UE::SequenceNavigator::FNavigationToolComponentProxy::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322650)

<a id="sym-324904"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolComponentProxy.h, строка 25 · prototype

```
UE_API ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolComponentProxy::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322651)

<a id="sym-324905"></a>

## UE::SequenceNavigator::FNavigationToolComponentProxy::GetProxiedItems

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolComponentProxy.h, строка 29 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolComponentProxy::GetProxiedItems(const FNavigationToolViewModelPtr & InParent,TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322652)

Комментарий исходника

```
~ Begin FNavigationToolItemProxy
```

<a id="sym-324906"></a>

## UE::SequenceNavigator::FNavigationToolItemProxyRegistry::RegisterItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolItemProxyRegistry.h, строка 25 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxyRegistry::RegisterItemProxyFactory(InArgTypes &&...InArgs)
```

AST · строки 25–30

```
27 Объявляет — const TSharedRef<INavigationToolItemProxyFactory> Factory = MakeShared<InItemProxyFactoryType>(Forward<InArgTypes>(InArgs)...);
28 Объявляет — const FName ItemProxyTypeName = Factory->GetItemProxyTypeName();
29 Вызывает ItemProxyFactories.Add(ItemProxyTypeName, Factory)
```

<a id="sym-324907"></a>

## UE::SequenceNavigator::FNavigationToolItemProxyRegistry::RegisterItemProxyWithDefaultFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolItemProxyRegistry.h, строка 37 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxyRegistry::RegisterItemProxyWithDefaultFactory()
```

AST · строки 37–40

```
39 Вызывает RegisterItemProxyFactory<TNavigationToolItemProxyDefaultFactory<InItemProxyType, InItemProxyPriority>>()
```

<a id="sym-324908"></a>

## UE::SequenceNavigator::FNavigationToolItemProxyRegistry::UnregisterItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolItemProxyRegistry.h, строка 44 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxyRegistry::UnregisterItemProxyFactory()
```

AST · строки 44–47

```
46 Вызывает ItemProxyFactories.Remove(Sequencer::TAutoRegisterViewModelTypeID<InItemProxyType>::GetTypeTable().GetTypeName())
```

<a id="sym-324909"></a>

## UE::SequenceNavigator::FNavigationToolItemProxyRegistry::UnregisterItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolItemProxyRegistry.h, строка 49 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxyRegistry::UnregisterItemProxyFactory(FName InItemProxyTypeName)
```

Передаёт управление ItemProxyFactories.Remove с аргументами InItemProxyTypeName. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает ItemProxyFactories.Remove(InItemProxyTypeName)
```

<a id="sym-324910"></a>

## UE::SequenceNavigator::FNavigationToolItemProxyRegistry::UnregisterAllItemProxyFactories

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolItemProxyRegistry.h, строка 55 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxyRegistry::UnregisterAllItemProxyFactories()
```

Передаёт управление ItemProxyFactories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает ItemProxyFactories.Empty()
```

<a id="sym-324911"></a>

## UE::SequenceNavigator::FNavigationToolItemProxyRegistry::GetItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolItemProxyRegistry.h, строка 61 · function

```
INavigationToolItemProxyFactory * UE::SequenceNavigator::FNavigationToolItemProxyRegistry::GetItemProxyFactory(const FName InItemProxyTypeName) const
```

AST · строки 61–68

```
63 Если (const TSharedRef<INavigationToolItemProxyFactory>* const FoundFactory = ItemProxyFactories.Find(InItemProxyTypeName))
65   Возвращает &(FoundFactory->Get())
67 Возвращает nullptr
```

<a id="sym-324912"></a>

## UE::SequenceNavigator::FNavigationToolItemProxyRegistry::GetItemProxyFactory

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolItemProxyRegistry.h, строка 72 · function

```
INavigationToolItemProxyFactory * UE::SequenceNavigator::FNavigationToolItemProxyRegistry::GetItemProxyFactory() const
```

AST · строки 72–75

```
74 Возвращает GetItemProxyFactory(InItemProxyType::ID.GetTypeTable()->GetTypeName())
```

<a id="sym-324913"></a>

## UE::SequenceNavigator::FNavigationToolItemProxyRegistry::GetRegisteredItemProxyTypeNames

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/ItemProxies/NavigationToolItemProxyRegistry.h, строка 78 · function

```
void UE::SequenceNavigator::FNavigationToolItemProxyRegistry::GetRegisteredItemProxyTypeNames(TSet<FName> & OutItemProxyTypeNames) const
```

Передаёт управление ItemProxyFactories.GetKeys с аргументами OutItemProxyTypeNames. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает ItemProxyFactories.GetKeys(OutItemProxyTypeNames)
```

<a id="sym-324914"></a>

## UE::SequenceNavigator::INavigationToolItem::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 45 · prototype

```
UE::SequenceNavigator::INavigationToolItem::UE_SEQUENCER_DECLARE_VIEW_MODEL_TYPE_ID_API(UE_API,INavigationToolItem)
```

[Одноимённые определения макроса](macros.md#macro-1979)

<a id="sym-324915"></a>

## UE::SequenceNavigator::INavigationToolItem::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 48 · prototype

```
UE::SequenceNavigator::INavigationToolItem::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRenameAction,ENavigationToolRenameAction,const TSharedPtr<INavigationToolView> &)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenameAction,ENavigationToolRenameAction,const TSharedPtr<INavigationToolView> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-324916"></a>

## UE::SequenceNavigator::INavigationToolItem::~INavigationToolItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 50 · prototype

```
UE::SequenceNavigator::INavigationToolItem::~INavigationToolItem()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-324917"></a>

## UE::SequenceNavigator::INavigationToolItem::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 53 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::IsItemValid() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324918"></a>

## UE::SequenceNavigator::INavigationToolItem::GetItemObject

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 56 · function

```
UObject * UE::SequenceNavigator::INavigationToolItem::GetItemObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 56–56

```
56 Возвращает nullptr
```

<a id="sym-324919"></a>

## UE::SequenceNavigator::INavigationToolItem::GetProvider

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 59 · prototype

```
TSharedPtr<FNavigationToolProvider> UE::SequenceNavigator::INavigationToolItem::GetProvider() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324920"></a>

## UE::SequenceNavigator::INavigationToolItem::GetProviderSaveState

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 62 · prototype

```
FNavigationToolSaveState * UE::SequenceNavigator::INavigationToolItem::GetProviderSaveState() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324921"></a>

## UE::SequenceNavigator::INavigationToolItem::Select

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 65 · function

```
void UE::SequenceNavigator::INavigationToolItem::Select(FNavigationToolScopedSelection & InSelection) const
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-324922"></a>

## UE::SequenceNavigator::INavigationToolItem::IsSelected

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 68 · function

```
bool UE::SequenceNavigator::INavigationToolItem::IsSelected(const FNavigationToolScopedSelection & InSelection) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-324923"></a>

## UE::SequenceNavigator::INavigationToolItem::IsSelectable

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 71 · function

```
bool UE::SequenceNavigator::INavigationToolItem::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-324924"></a>

## UE::SequenceNavigator::INavigationToolItem::OnSelect

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 74 · function

```
void UE::SequenceNavigator::INavigationToolItem::OnSelect()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-324925"></a>

## UE::SequenceNavigator::INavigationToolItem::OnDoubleClick

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 77 · function

```
void UE::SequenceNavigator::INavigationToolItem::OnDoubleClick()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-324926"></a>

## UE::SequenceNavigator::INavigationToolItem::GetOwnerTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 80 · prototype

```
INavigationTool & UE::SequenceNavigator::INavigationToolItem::GetOwnerTool() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324927"></a>

## UE::SequenceNavigator::INavigationToolItem::OnItemRegistered

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 83 · function

```
void UE::SequenceNavigator::INavigationToolItem::OnItemRegistered()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-324928"></a>

## UE::SequenceNavigator::INavigationToolItem::OnItemUnregistered

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 86 · function

```
void UE::SequenceNavigator::INavigationToolItem::OnItemUnregistered()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-324929"></a>

## UE::SequenceNavigator::INavigationToolItem::OnItemSelectionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 89 · function

```
void UE::SequenceNavigator::INavigationToolItem::OnItemSelectionChanged(const bool bInIsSelected)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-324930"></a>

## UE::SequenceNavigator::INavigationToolItem::RefreshChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 92 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::RefreshChildren()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324931"></a>

## UE::SequenceNavigator::INavigationToolItem::ResetChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 95 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::ResetChildren()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324932"></a>

## UE::SequenceNavigator::INavigationToolItem::ShouldSort

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 102 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::ShouldSort() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324933"></a>

## UE::SequenceNavigator::INavigationToolItem::CanAddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 105 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::CanAddChild(const FNavigationToolViewModelPtr & InChild) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324934"></a>

## UE::SequenceNavigator::INavigationToolItem::AddChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 111 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::AddChild(const FNavigationToolAddItemParams & InAddItemParams)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324935"></a>

## UE::SequenceNavigator::INavigationToolItem::RemoveChild

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 117 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::RemoveChild(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324936"></a>

## UE::SequenceNavigator::INavigationToolItem::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 120 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324937"></a>

## UE::SequenceNavigator::INavigationToolItem::FindValidChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 122 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::FindValidChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324938"></a>

## UE::SequenceNavigator::INavigationToolItem::GetItemProxies

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 125 · function

```
void UE::SequenceNavigator::INavigationToolItem::GetItemProxies(TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-324939"></a>

## UE::SequenceNavigator::INavigationToolItem::FindPath

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 132 · prototype

```
TArray<FNavigationToolViewModelPtr> UE::SequenceNavigator::INavigationToolItem::FindPath(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324940"></a>

## UE::SequenceNavigator::INavigationToolItem::GetFullPath

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 135 · prototype

```
FString UE::SequenceNavigator::INavigationToolItem::GetFullPath() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324941"></a>

## UE::SequenceNavigator::INavigationToolItem::GetChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 138 · prototype

```
const TArray<FNavigationToolViewModelWeakPtr> & UE::SequenceNavigator::INavigationToolItem::GetChildren() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324942"></a>

## UE::SequenceNavigator::INavigationToolItem::GetChildrenMutable

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 141 · prototype

```
TArray<FNavigationToolViewModelWeakPtr> & UE::SequenceNavigator::INavigationToolItem::GetChildrenMutable()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324943"></a>

## UE::SequenceNavigator::INavigationToolItem::GetChildIndex

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 148 · prototype

```
IndexType UE::SequenceNavigator::INavigationToolItem::GetChildIndex(const FNavigationToolViewModelWeakPtr & InWeakChildItem) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324944"></a>

## UE::SequenceNavigator::INavigationToolItem::GetChildAt

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 155 · prototype

```
FNavigationToolViewModelWeakPtr UE::SequenceNavigator::INavigationToolItem::GetChildAt(const IndexType InIndex) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324945"></a>

## UE::SequenceNavigator::INavigationToolItem::GetParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 161 · prototype

```
FNavigationToolViewModelPtr UE::SequenceNavigator::INavigationToolItem::GetParent() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324946"></a>

## UE::SequenceNavigator::INavigationToolItem::GetParents

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 164 · prototype

```
TSet<FNavigationToolViewModelPtr> UE::SequenceNavigator::INavigationToolItem::GetParents(const bool bInIncludeRoot=false) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324947"></a>

## UE::SequenceNavigator::INavigationToolItem::SetParent

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 167 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::SetParent(FNavigationToolViewModelPtr InParent)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324948"></a>

## UE::SequenceNavigator::INavigationToolItem::GetItemId

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 170 · prototype

```
FNavigationToolItemId UE::SequenceNavigator::INavigationToolItem::GetItemId() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324949"></a>

## UE::SequenceNavigator::INavigationToolItem::CanBeTopLevel

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 176 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::CanBeTopLevel() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324950"></a>

## UE::SequenceNavigator::INavigationToolItem::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 179 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::IsAllowedInTool() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324951"></a>

## UE::SequenceNavigator::INavigationToolItem::GetDisplayName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 182 · prototype

```
FText UE::SequenceNavigator::INavigationToolItem::GetDisplayName() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324952"></a>

## UE::SequenceNavigator::INavigationToolItem::GetClassName

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 185 · prototype

```
FText UE::SequenceNavigator::INavigationToolItem::GetClassName() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324953"></a>

## UE::SequenceNavigator::INavigationToolItem::GetItemLabelColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 188 · prototype

```
FSlateColor UE::SequenceNavigator::INavigationToolItem::GetItemLabelColor() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324954"></a>

## UE::SequenceNavigator::INavigationToolItem::GetItemTintColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 191 · prototype

```
FLinearColor UE::SequenceNavigator::INavigationToolItem::GetItemTintColor() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324955"></a>

## UE::SequenceNavigator::INavigationToolItem::GetIcon

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 194 · prototype

```
FSlateIcon UE::SequenceNavigator::INavigationToolItem::GetIcon() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324956"></a>

## UE::SequenceNavigator::INavigationToolItem::GetDefaultIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 196 · function

```
const FSlateBrush * UE::SequenceNavigator::INavigationToolItem::GetDefaultIconBrush() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 196–196

```
196 Возвращает nullptr
```

<a id="sym-324957"></a>

## UE::SequenceNavigator::INavigationToolItem::GetIconBrush

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 198 · prototype

```
const FSlateBrush * UE::SequenceNavigator::INavigationToolItem::GetIconBrush() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324958"></a>

## UE::SequenceNavigator::INavigationToolItem::GetIconColor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 201 · prototype

```
FSlateColor UE::SequenceNavigator::INavigationToolItem::GetIconColor() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324959"></a>

## UE::SequenceNavigator::INavigationToolItem::GetIconTooltipText

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 204 · prototype

```
FText UE::SequenceNavigator::INavigationToolItem::GetIconTooltipText() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324960"></a>

## UE::SequenceNavigator::INavigationToolItem::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 207 · prototype

```
ENavigationToolItemViewMode UE::SequenceNavigator::INavigationToolItem::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324961"></a>

## UE::SequenceNavigator::INavigationToolItem::IsViewModeSupported

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 210 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::IsViewModeSupported(const ENavigationToolItemViewMode InViewMode,const INavigationToolView & InToolView) const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324962"></a>

## UE::SequenceNavigator::INavigationToolItem::OnObjectsReplaced

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 217 · function

```
void UE::SequenceNavigator::INavigationToolItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,const bool bInRecursive)
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-324963"></a>

## UE::SequenceNavigator::INavigationToolItem::GenerateLabelWidget

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 220 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::INavigationToolItem::GenerateLabelWidget(const TSharedRef<SNavigationToolTreeRow> & InRow)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324964"></a>

## UE::SequenceNavigator::INavigationToolItem::ShowVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 223 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::ShowVisibility() const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324965"></a>

## UE::SequenceNavigator::INavigationToolItem::CanReceiveParentVisibilityPropagation

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 226 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::CanReceiveParentVisibilityPropagation() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324966"></a>

## UE::SequenceNavigator::INavigationToolItem::GetVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 229 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::GetVisibility() const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324967"></a>

## UE::SequenceNavigator::INavigationToolItem::OnVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 232 · function

```
void UE::SequenceNavigator::INavigationToolItem::OnVisibilityChanged(const bool bInNewVisibility)
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-324968"></a>

## UE::SequenceNavigator::INavigationToolItem::CanAutoExpand

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 245 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::CanAutoExpand() const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324969"></a>

## UE::SequenceNavigator::INavigationToolItem::CanDelete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 248 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::CanDelete() const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324970"></a>

## UE::SequenceNavigator::INavigationToolItem::Delete

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 251 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::Delete()
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324971"></a>

## UE::SequenceNavigator::INavigationToolItem::AddFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 253 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::AddFlags(const ENavigationToolItemFlags InFlag)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324972"></a>

## UE::SequenceNavigator::INavigationToolItem::RemoveFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 254 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::RemoveFlags(const ENavigationToolItemFlags InFlag)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324973"></a>

## UE::SequenceNavigator::INavigationToolItem::HasAnyFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 256 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::HasAnyFlags(const ENavigationToolItemFlags InFlag) const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324974"></a>

## UE::SequenceNavigator::INavigationToolItem::HasAllFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 257 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::HasAllFlags(const ENavigationToolItemFlags InFlag) const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324975"></a>

## UE::SequenceNavigator::INavigationToolItem::SetFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 259 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::SetFlags(const ENavigationToolItemFlags InFlags)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324976"></a>

## UE::SequenceNavigator::INavigationToolItem::GetFlags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 260 · prototype

```
ENavigationToolItemFlags UE::SequenceNavigator::INavigationToolItem::GetFlags() const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324977"></a>

## UE::SequenceNavigator::INavigationToolItem::GetTags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 263 · function

```
TArray<FName> UE::SequenceNavigator::INavigationToolItem::GetTags() const
```

AST · строки 263–263

```
263 Возвращает TArray<FName>()
```

<a id="sym-324978"></a>

## UE::SequenceNavigator::INavigationToolItem::CanAcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 279 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::INavigationToolItem::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324979"></a>

## UE::SequenceNavigator::INavigationToolItem::AcceptDrop

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 282 · prototype

```
FReply UE::SequenceNavigator::INavigationToolItem::AcceptDrop(const FDragDropEvent & InDragDropEvent,const EItemDropZone InDropZone)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324980"></a>

## UE::SequenceNavigator::INavigationToolItem::IsIgnoringPendingKill

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 285 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::IsIgnoringPendingKill() const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324981"></a>

## UE::SequenceNavigator::INavigationToolItem::IsExpanded

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 288 · prototype

```
bool UE::SequenceNavigator::INavigationToolItem::IsExpanded() const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324982"></a>

## UE::SequenceNavigator::INavigationToolItem::SetExpansion

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 291 · prototype

```
void UE::SequenceNavigator::INavigationToolItem::SetExpansion(const bool bInIsExpanded)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324983"></a>

## UE::SequenceNavigator::INavigationToolItem::MakeSerializedItem

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 294 · prototype

```
FNavigationToolSerializedItem UE::SequenceNavigator::INavigationToolItem::MakeSerializedItem()
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-324984"></a>

## UE::SequenceNavigator::INavigationToolItem::OnRenameAction

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 296 · function

```
FOnRenameAction & UE::SequenceNavigator::INavigationToolItem::OnRenameAction()
```

Границы Ctags · строки 296–296

```
296 Возвращает OnRenameActionDelegate
```

<a id="sym-324985"></a>

## UE::SequenceNavigator::INavigationToolItem::OnExpansionChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/INavigationToolItem.h, строка 298 · function

```
FOnExpansionChanged & UE::SequenceNavigator::INavigationToolItem::OnExpansionChanged()
```

Границы Ctags · строки 298–298

```
298 Возвращает OnExpansionChangedDelegate
```

<a id="sym-324986"></a>

## UE::SequenceNavigator::FNavigationToolActor::UE_SEQUENCER_DECLARE_CASTABLE

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 25 · prototype

```
UE::SequenceNavigator::FNavigationToolActor::UE_SEQUENCER_DECLARE_CASTABLE(FNavigationToolActor,FNavigationToolBinding)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-324987"></a>

## UE::SequenceNavigator::FNavigationToolActor::FindChildren

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 35 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolActor::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0323.md#sym-322654)

<a id="sym-324988"></a>

## UE::SequenceNavigator::FNavigationToolActor::IsAllowedInTool

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 37 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolActor::IsAllowedInTool() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322655)

<a id="sym-324989"></a>

## UE::SequenceNavigator::FNavigationToolActor::GetSupportedViewModes

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 38 · prototype

```
UE_API ENavigationToolItemViewMode UE::SequenceNavigator::FNavigationToolActor::GetSupportedViewModes(const INavigationToolView & InToolView) const
```

[Разбор связанной реализации](symbols-0323.md#sym-322656)

<a id="sym-324990"></a>

## UE::SequenceNavigator::FNavigationToolActor::CanReceiveParentVisibilityPropagation

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 39 · function

```
bool UE::SequenceNavigator::FNavigationToolActor::CanReceiveParentVisibilityPropagation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-324991"></a>

## UE::SequenceNavigator::FNavigationToolActor::GetTags

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 41 · prototype

```
UE_API TArray<FName> UE::SequenceNavigator::FNavigationToolActor::GetTags() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322657)

<a id="sym-324992"></a>

## UE::SequenceNavigator::FNavigationToolActor::ShowVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 43 · function

```
bool UE::SequenceNavigator::FNavigationToolActor::ShowVisibility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-324993"></a>

## UE::SequenceNavigator::FNavigationToolActor::GetVisibility

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 44 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolActor::GetVisibility() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322658)

<a id="sym-324994"></a>

## UE::SequenceNavigator::FNavigationToolActor::OnVisibilityChanged

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 45 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolActor::OnVisibilityChanged(const bool bInNewVisibility)
```

[Разбор связанной реализации](symbols-0323.md#sym-322659)

<a id="sym-324995"></a>

## UE::SequenceNavigator::FNavigationToolActor::CanRename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 50 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolActor::CanRename() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322660)

Комментарий исходника

```
~ Begin IRenameableExtension
```

<a id="sym-324996"></a>

## UE::SequenceNavigator::FNavigationToolActor::Rename

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 51 · prototype

```
UE_API void UE::SequenceNavigator::FNavigationToolActor::Rename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0323.md#sym-322661)

<a id="sym-324997"></a>

## UE::SequenceNavigator::FNavigationToolActor::GetActor

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolActor.h, строка 54 · prototype

```
UE_API AActor * UE::SequenceNavigator::FNavigationToolActor::GetActor() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322662)

<a id="sym-324998"></a>

## UE::SequenceNavigator::FNavigationToolBinding::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 38 · prototype

```
UE::SequenceNavigator::FNavigationToolBinding::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolBinding,FNavigationToolItem,Sequencer::IRenameableExtension,IPlayheadExtension,IIdExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-324999"></a>

## UE::SequenceNavigator::FNavigationToolBinding::FNavigationToolBinding

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 45 · prototype

```
UE_API UE::SequenceNavigator::FNavigationToolBinding::FNavigationToolBinding(INavigationTool & InTool,const FNavigationToolViewModelPtr & InParentItem,const TSharedPtr<FNavigationToolSequence> & InParentSequenceItem,const FMovieSceneBinding & InBinding)
```

Реализация для этой записи пока не установлена.

<a id="sym-325000"></a>

## UE::SequenceNavigator::FNavigationToolBinding::IsItemValid

Plugins/Experimental/SequenceNavigator/Source/SequenceNavigator/Public/Items/NavigationToolBinding.h, строка 52 · prototype

```
UE_API bool UE::SequenceNavigator::FNavigationToolBinding::IsItemValid() const
```

[Разбор связанной реализации](symbols-0323.md#sym-322664)


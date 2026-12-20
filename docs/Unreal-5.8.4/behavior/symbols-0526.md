# Записи 525001–526000

[По модулям](README.md) · [Предыдущий том](symbols-0525.md) · [Следующий том](symbols-0527.md)

<a id="sym-525001"></a>

## FCustomizableObjectNodeTableCompilationFilterEditor::CustomizeHeader

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectNodeTableCompilationFilterEditor.h, строка 17 · prototype

```
void FCustomizableObjectNodeTableCompilationFilterEditor::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0525.md#sym-524993)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-525002"></a>

## FCustomizableObjectNodeTableCompilationFilterEditor::CustomizeChildren

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectNodeTableCompilationFilterEditor.h, строка 18 · prototype

```
void FCustomizableObjectNodeTableCompilationFilterEditor::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0525.md#sym-524994)

<a id="sym-525003"></a>

## FCustomizableObjectNodeTableCompilationFilterEditor::GenerateCompilationFilterColumnComboBoxOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectNodeTableCompilationFilterEditor.h, строка 38 · prototype

```
TSharedPtr<FString> FCustomizableObjectNodeTableCompilationFilterEditor::GenerateCompilationFilterColumnComboBoxOptions()
```

[Разбор связанной реализации](symbols-0525.md#sym-524995)

Комментарий исходника

```
Generates MutableMetadata columns combobox options
Returns the current selected option or a null pointer
```

<a id="sym-525004"></a>

## FCustomizableObjectNodeTableCompilationFilterEditor::OnOpenCompilationFilterColumnComboBox

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectNodeTableCompilationFilterEditor.h, строка 41 · prototype

```
void FCustomizableObjectNodeTableCompilationFilterEditor::OnOpenCompilationFilterColumnComboBox()
```

[Разбор связанной реализации](symbols-0525.md#sym-524996)

Комментарий исходника

```
Callback to regenerate the combobox options
```

<a id="sym-525005"></a>

## FCustomizableObjectNodeTableCompilationFilterEditor::OnCompilationFilterColumnComboBoxSelectionChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectNodeTableCompilationFilterEditor.h, строка 44 · prototype

```
void FCustomizableObjectNodeTableCompilationFilterEditor::OnCompilationFilterColumnComboBoxSelectionChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0525.md#sym-524997)

Комментарий исходника

```
OnComboBoxSelectionChanged Callback for Layout ComboBox
```

<a id="sym-525006"></a>

## FCustomizableObjectNodeTableCompilationFilterEditor::GetCompilationFilterColumnComboBoxTextColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectNodeTableCompilationFilterEditor.h, строка 47 · prototype

```
FSlateColor FCustomizableObjectNodeTableCompilationFilterEditor::GetCompilationFilterColumnComboBoxTextColor() const
```

[Разбор связанной реализации](symbols-0525.md#sym-524998)

Комментарий исходника

```
Sets the combo box selection color
```

<a id="sym-525007"></a>

## FCustomizableObjectNodeTableCompilationFilterEditor::OnCompilationFilterColumnComboBoxSelectionReset

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectNodeTableCompilationFilterEditor.h, строка 50 · prototype

```
void FCustomizableObjectNodeTableCompilationFilterEditor::OnCompilationFilterColumnComboBoxSelectionReset()
```

[Разбор связанной реализации](symbols-0525.md#sym-524999)

Комментарий исходника

```
OnComboBoxSelectionChanged Callback for Layout ComboBox
```

<a id="sym-525008"></a>

## FCustomizableObjectVariationCustomization::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.cpp, строка 25 · function

```
TSharedRef<IPropertyTypeCustomization> FCustomizableObjectVariationCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FCustomizableObjectVariationCustomization>()
```

<a id="sym-525009"></a>

## FCustomizableObjectVariationCustomization::CustomizeHeader

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.cpp, строка 31 · function

```
void FCustomizableObjectVariationCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 31–91

```
33 Объявляет — TArray<UObject*> OuterObjects;
34 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
35 Записывает в PropertyHandle значение StructPropertyHandle
37 Объявляет — constexpr bool bRecurse = false;
38 Записывает в TagPropertyHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCustomizableObjectVariation, Tag), bRecurse)
39 Вызывает check(TagPropertyHandle)
41 Если (OuterObjects.Num())
43   Записывает в BaseObjectNode значение Cast<UCustomizableObjectNode>(OuterObjects[0])
45   Если (!BaseObjectNode.IsValid())
47     Завершает вызов без значения
51 Вызывает InHeaderRow .NameContent().HAlign(EHorizontalAlignment::HAlign_Fill).VAlign(EVerticalAlignment::VAlign_Center) [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent().MinDesiredWidth(300.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::Transparent) [ SNew(SMutableTagComboBox) .Node(BaseObjectNode.Get()) .MenuButtonBrush(FAppStyle::GetBrush(TEXT("Icons.Search"))) .OnSelectionChanged_Lambda([&](const FText& NewText) { TagPropertyHandle->SetValue(NewText.ToString()); }) [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([&]() { FString Value; if (TagPropertyHandle) { TagPropertyHandle->GetValue(Value); } Value = BaseObjectNode->GetTagDisplayName(Value); return FText::FromString(Value); }) .OnTextCommitted_Lambda([&](const FText& NewText, ETextCommit::Type) { TagPropertyHandle->SetValue(NewText.ToString()); }) ] ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create(FSimpleDelegate::CreateSP(this, &FCustomizableObjectVariationCustomization::ResetSelectedParameterButtonClicked)))
```

<a id="sym-525010"></a>

## FCustomizableObjectVariationCustomization::CustomizeHeader::__anond4da73c60102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.cpp, строка 65 · function

```
FCustomizableObjectVariationCustomization::CustomizeHeader::__anond4da73c60102(const FText& NewText)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [&]
66 Вызывает TagPropertyHandle->SetValue(NewText.ToString())
```

<a id="sym-525011"></a>

## FCustomizableObjectVariationCustomization::CustomizeHeader::__anond4da73c60202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.cpp, строка 72 · function

```
FCustomizableObjectVariationCustomization::CustomizeHeader::__anond4da73c60202()
```

Лямбда AST · строки 72–82

```
71 Захват лямбды — [&]
73 Объявляет — FString Value;
74 Если (TagPropertyHandle)
76   Вызывает TagPropertyHandle->GetValue(Value)
79 Записывает в Value значение BaseObjectNode->GetTagDisplayName(Value)
81 Возвращает FText::FromString(Value)
```

<a id="sym-525012"></a>

## FCustomizableObjectVariationCustomization::CustomizeHeader::__anond4da73c60302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.cpp, строка 84 · function

```
FCustomizableObjectVariationCustomization::CustomizeHeader::__anond4da73c60302(const FText& NewText, ETextCommit::Type)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [&]
85 Вызывает TagPropertyHandle->SetValue(NewText.ToString())
```

<a id="sym-525013"></a>

## FCustomizableObjectVariationCustomization::ResetSelectedParameterButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.cpp, строка 94 · function

```
void FCustomizableObjectVariationCustomization::ResetSelectedParameterButtonClicked()
```

AST · строки 94–97

```
96 Вызывает TagPropertyHandle->SetValue(FString())
```

<a id="sym-525014"></a>

## FCustomizableObjectVariationCustomization::MakeInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCustomizableObjectVariationCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0526.md#sym-525008)

<a id="sym-525015"></a>

## FCustomizableObjectVariationCustomization::CustomizeHeader

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.h, строка 22 · prototype

```
void FCustomizableObjectVariationCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0526.md#sym-525009)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-525016"></a>

## FCustomizableObjectVariationCustomization::CustomizeChildren

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.h, строка 23 · function

```
void FCustomizableObjectVariationCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-525017"></a>

## FCustomizableObjectVariationCustomization::ResetSelectedParameterButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/CustomizableObjectVariationCustomization.h, строка 35 · prototype

```
void FCustomizableObjectVariationCustomization::ResetSelectedParameterButtonClicked()
```

[Разбор связанной реализации](symbols-0526.md#sym-525013)

Комментарий исходника

```
Callback of the function OverrideResetToDefault
```

<a id="sym-525018"></a>

## SMutableExpanderArrow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableExpanderArrow.cpp, строка 9 · function

```
void SMutableExpanderArrow::Construct(const FArguments & InArgs,const TSharedPtr<ITableRow> & TableRow)
```

AST · строки 9–12

```
11 Вызывает SExpanderArrow::Construct(SExpanderArrow::FArguments().ShouldDrawWires(true),TableRow)
```

<a id="sym-525019"></a>

## SMutableExpanderArrow::OnPaint

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableExpanderArrow.cpp, строка 15 · function

```
int32 SMutableExpanderArrow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 15–99

```
17 Объявляет — static constexpr float WireThickness = 2.0f;
18 Объявляет — static constexpr float HalfWireThickness = WireThickness / 2.0f;
20 Объявляет — static const FName NAME_VerticalBarBrush = TEXT("WhiteBrush");
21 Объявляет — const float Indent = GetIndentAmount();
22 Объявляет — const FSlateBrush* VerticalBarBrush = (StyleSet == nullptr) ? nullptr : StyleSet->GetBrush(NAME_VerticalBarBrush);
24 Если (ShouldDrawWires.Get() == true && VerticalBarBrush != nullptr)
26   Объявляет — const TSharedPtr<ITableRow> OwnerRow = OwnerRowPtr.Pin();
29   Объявляет — const TBitArray<>& NeedsWireByLevel = OwnerRow->GetWiresNeededByDepth();
30   Объявляет — const int32 NumLevels = NeedsWireByLevel.Num();
31   Цикл — for (int32 Level = 0; Level < NumLevels; ++Level)
33     Если (NeedsWireByLevel[Level])
35       Объявляет — const float CurrentIndent = Indent * Level;
36       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, 0))), VerticalBarBrush, ESlateDrawEffect::None, GetLevelColor(Level) )
47   Объявляет — const float HalfCellHeight = 0.5f * AllottedGeometry.Size.Y;
50   Если (const bool bIsLastChild = OwnerRow->IsLastChild())
52     Объявляет — const float CurrentIndent = Indent * (NumLevels-1);
53     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, HalfCellHeight + HalfWireThickness), FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, 0))), VerticalBarBrush, ESlateDrawEffect::None, GetLevelColor(NumLevels -1) )
64   Если ( const bool bItemAppearsExpanded = OwnerRow->IsItemExpanded() && OwnerRow->DoesItemHaveChildren())
66     Объявляет — const float CurrentIndent = Indent * NumLevels;
67     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, HalfCellHeight+ HalfWireThickness), FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, HalfCellHeight- HalfWireThickness))), VerticalBarBrush, ESlateDrawEffect::None, GetLevelColor(NumLevels) )
79   Если (NumLevels > 1)
81     Объявляет — float LeafDepth = OwnerRow->DoesItemHaveChildren() ? 10.f : 0.0f;
82     Объявляет — const float HorizontalWireStart = (NumLevels - 1)*Indent;
83     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry( FVector2D(AllottedGeometry.Size.X - HorizontalWireStart - WireThickness - LeafDepth, WireThickness), FSlateLayoutTransform(FVector2D(HorizontalWireStart + WireThickness - 3.f, 0.5f*(AllottedGeometry.Size.Y - WireThickness))) ), VerticalBarBrush, ESlateDrawEffect::None, GetLevelColor(NumLevels - 1) )
97 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
98 Возвращает LayerId
```

<a id="sym-525020"></a>

## SMutableExpanderArrow::GetLevelColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableExpanderArrow.cpp, строка 102 · function

```
FLinearColor SMutableExpanderArrow::GetLevelColor(const int32 Level) const
```

AST · строки 102–116

```
104 Объявляет — constexpr float Alpha = 0.6f;
105 Объявляет — constexpr int32 ArraySize = 4;
106 Объявляет — constexpr FLinearColor AvailableColors[ArraySize] = { FLinearColor(0.40784313725490196f,0.5098039215686274f,0.08627450980392157f,Alpha), FLinearColor(0.6549019607843137f,0.3176470588235294f,0.0784313725490196f,Alpha), FLinearColor(0.6666666666666666f,0.10196078431372549f,0.3803921568627451f,Alpha), FLinearColor(0.2f,0.25098039215686274f,0.6392156862745098f, Alpha) };
114 Объявляет — const int ColorIndex = Level % ArraySize;
115 Возвращает AvailableColors[ColorIndex]
```

<a id="sym-525021"></a>

## SMutableExpanderArrow::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableExpanderArrow.h, строка 13 · function

```
SMutableExpanderArrow::SLATE_BEGIN_ARGS(SMutableExpanderArrow)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-525022"></a>

## SMutableExpanderArrow::SLATE_END_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableExpanderArrow.h, строка 14 · prototype

```
SMutableExpanderArrow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-525023"></a>

## SMutableExpanderArrow::OnPaint

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableExpanderArrow.h, строка 20 · prototype

```
int32 SMutableExpanderArrow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0526.md#sym-525019)

<a id="sym-525024"></a>

## SMutableExpanderArrow::GetLevelColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableExpanderArrow.h, строка 29 · prototype

```
FLinearColor SMutableExpanderArrow::GetLevelColor(const int32 Level) const
```

[Разбор связанной реализации](symbols-0526.md#sym-525020)

Комментарий исходника

```
Provided a level value this method will return the color to be used to paint it.
@param Level The level whose draw color we want to know
@return The color to use during the drawing of the provided level index
```

<a id="sym-525025"></a>

## SMutableMultiPageListView::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 24 · function

```
SMutableMultiPageListView::SLATE_BEGIN_ARGS(SMutableMultiPageListView<ItemType>)
```

AST · строки 24–26

```
25 Инициализирует — : _HostedListView(nullptr) , _ElementsToSeparateInPages(nullptr)
26 Пустое тело функции.
```

<a id="sym-525026"></a>

## SMutableMultiPageListView::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 29 · prototype

```
SMutableMultiPageListView::SLATE_ARGUMENT(TSharedPtr<SListView<ItemType>>,HostedListView)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list view we want to manipulate
```

<a id="sym-525027"></a>

## SMutableMultiPageListView::GetPageNavigationBoxVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 45 · prototype

```
EVisibility SMutableMultiPageListView::GetPageNavigationBoxVisibility() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525038)

Комментарий исходника

```
Get the visibility state set for the navigation buttons box. If there is no need for the box existence it will then be collapsed
@return The visibility state to use in the navigation panel
```

<a id="sym-525028"></a>

## SMutableMultiPageListView::OnBackButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 51 · prototype

```
FReply SMutableMultiPageListView::OnBackButtonClicked()
```

[Разбор связанной реализации](symbols-0526.md#sym-525039)

Комментарий исходника

```
Changes the page to the previous one
@return the reply status to know if the operation was handled or not.
```

<a id="sym-525029"></a>

## SMutableMultiPageListView::OnForwardButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 57 · prototype

```
FReply SMutableMultiPageListView::OnForwardButtonClicked()
```

[Разбор связанной реализации](symbols-0526.md#sym-525040)

Комментарий исходника

```
Changes the page to the next one
@return the reply status to know if the operation was handled or not.
```

<a id="sym-525030"></a>

## SMutableMultiPageListView::OnFullBackButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 63 · prototype

```
FReply SMutableMultiPageListView::OnFullBackButtonClicked()
```

[Разбор связанной реализации](symbols-0526.md#sym-525041)

Комментарий исходника

```
Sets the page to the first one
@return the reply status to know if the operation was handled or not.
```

<a id="sym-525031"></a>

## SMutableMultiPageListView::OnFullForwardButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 69 · prototype

```
FReply SMutableMultiPageListView::OnFullForwardButtonClicked()
```

[Разбор связанной реализации](symbols-0526.md#sym-525042)

Комментарий исходника

```
Sets the page to the last one
@return the reply status to know if the operation was handled or not.
```

<a id="sym-525032"></a>

## SMutableMultiPageListView::ShouldBackButtonBeEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 75 · prototype

```
bool SMutableMultiPageListView::ShouldBackButtonBeEnabled() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525043)

Комментарий исходника

```
Controls if the back button should or should not be enabled
@return True if it should, false otherwise.
```

<a id="sym-525033"></a>

## SMutableMultiPageListView::ShouldNextButtonBeEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 81 · prototype

```
bool SMutableMultiPageListView::ShouldNextButtonBeEnabled() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525044)

Комментарий исходника

```
Controls if the forward button should or should not be enabled
@return True if it should, false otherwise.
```

<a id="sym-525034"></a>

## SMutableMultiPageListView::OnDrawCurrentPageText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 87 · prototype

```
FText SMutableMultiPageListView::OnDrawCurrentPageText() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525045)

Комментарий исходника

```
Handles the drawing of the current / total pages UI text.
@return The text representing the currently displayed page
```

<a id="sym-525035"></a>

## SMutableMultiPageListView::RegeneratePage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 92 · prototype

```
void SMutableMultiPageListView::RegeneratePage()
```

[Разбор связанной реализации](symbols-0526.md#sym-525046)

Комментарий исходника

```
Compute the elements to display for the current page
```

<a id="sym-525036"></a>

## SMutableMultiPageListView::ClearSelection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 95 · prototype

```
void SMutableMultiPageListView::ClearSelection()
```

[Разбор связанной реализации](symbols-0526.md#sym-525047)

Комментарий исходника

```
Clear the selected item from the handled list view
```

<a id="sym-525037"></a>

## SMutableMultiPageListView::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 127 · function

```
void SMutableMultiPageListView::Construct(const FArguments & InArgs)
```

AST · строки 127–217

```
129 Записывает в HostedListView значение InArgs._HostedListView
130 Записывает в AllElements значение InArgs._ElementsToSeparateInPages
132 Вызывает check(HostedListView)
133 Вызывает check(AllElements)
136 Записывает в TotalAmountOfPages значение AllElements->Num() / ElementsPerPage
138 Записывает в TotalAmountOfPages значение AllElements->Num() % ElementsPerPage > 0 ? TotalAmountOfPages + 1 : TotalAmountOfPages
140 Операция — this->ChildSlot [ SNew(SVerticalBox) // Buttons being used to change the segment to be displayed +SVerticalBox::Slot() .AutoHeight() .Padding(2,0) [ SNew(SHorizontalBox) .Visibility(this, &SMutableMultiPageListView::GetPageNavigationBoxVisibility) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .AutoWidth() [ SNew(SButton) .Text(FText(INVTEXT("|<"))) .OnClicked(this,&SMutableMultiPageListView::OnFullBackButtonClicked) .IsEnabled(this,&SMutableMultiPageListView::ShouldBackButtonBeEnabled) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .AutoWidth() [ SNew(SButton) .Text(FText(INVTEXT("<"))) .OnClicked(this,&SMutableMultiPageListView::OnBackButtonClicked) .IsEnabled(this,&SMutableMultiPageListView::ShouldBackButtonBeEnabled) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(this,&SMutableMultiPageListView::OnDrawCurrentPageText) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Right) .AutoWidth() [ SNew(SButton) .Text(FText(INVTEXT(">"))) .OnClicked(this,&SMutableMultiPageListView::OnForwardButtonClicked) .IsEnabled(this,&SMutableMultiPageListView::ShouldNextButtonBeEnabled) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Right) .AutoWidth() [ SNew(SButton) .Text(FText(INVTEXT(">|"))) .OnClicked(this,&SMutableMultiPageListView::OnFullForwardButtonClicked) .IsEnabled(this,&SMutableMultiPageListView::ShouldNextButtonBeEnabled) ] ] // List view showing the selected segment of elements + SVerticalBox::Slot() .Padding(2,5) [ HostedListView.ToSharedRef() ] ]
210 Вызывает RegeneratePage()
216 Вызывает HostedListView->SetItemsSource(&CurrentSegmentElements)
```

<a id="sym-525038"></a>

## SMutableMultiPageListView::GetPageNavigationBoxVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 221 · function

```
EVisibility SMutableMultiPageListView::GetPageNavigationBoxVisibility() const
```

AST · строки 221–224

```
223 Возвращает TotalAmountOfPages > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-525039"></a>

## SMutableMultiPageListView::OnBackButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 228 · function

```
FReply SMutableMultiPageListView::OnBackButtonClicked()
```

AST · строки 228–236

```
230 Операция — CurrentSegmentIndex--
233 Вызывает RegeneratePage()
235 Возвращает FReply::Handled()
```

<a id="sym-525040"></a>

## SMutableMultiPageListView::OnForwardButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 240 · function

```
FReply SMutableMultiPageListView::OnForwardButtonClicked()
```

AST · строки 240–248

```
242 Операция — CurrentSegmentIndex++
245 Вызывает RegeneratePage()
247 Возвращает FReply::Handled()
```

<a id="sym-525041"></a>

## SMutableMultiPageListView::OnFullBackButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 252 · function

```
FReply SMutableMultiPageListView::OnFullBackButtonClicked()
```

AST · строки 252–260

```
254 Записывает в CurrentSegmentIndex значение 0
257 Вызывает RegeneratePage()
259 Возвращает FReply::Handled()
```

<a id="sym-525042"></a>

## SMutableMultiPageListView::OnFullForwardButtonClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 264 · function

```
FReply SMutableMultiPageListView::OnFullForwardButtonClicked()
```

AST · строки 264–272

```
266 Записывает в CurrentSegmentIndex значение TotalAmountOfPages - 1
269 Вызывает RegeneratePage()
271 Возвращает FReply::Handled()
```

<a id="sym-525043"></a>

## SMutableMultiPageListView::ShouldBackButtonBeEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 276 · function

```
bool SMutableMultiPageListView::ShouldBackButtonBeEnabled() const
```

Результат определяет оператор > для левого операнда CurrentSegmentIndex и правого операнда 0.

AST · строки 276–279

```
278 Возвращает CurrentSegmentIndex > 0
```

<a id="sym-525044"></a>

## SMutableMultiPageListView::ShouldNextButtonBeEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 283 · function

```
bool SMutableMultiPageListView::ShouldNextButtonBeEnabled() const
```

AST · строки 283–286

```
285 Возвращает TotalAmountOfPages >= 1 && CurrentSegmentIndex < TotalAmountOfPages - 1
```

<a id="sym-525045"></a>

## SMutableMultiPageListView::OnDrawCurrentPageText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 290 · function

```
FText SMutableMultiPageListView::OnDrawCurrentPageText() const
```

AST · строки 290–297

```
292 Объявляет — FString BuiltText = FString::FromInt( CurrentSegmentIndex + 1);
293 Обновляет BuiltText операцией += с FString(" / ")
294 Обновляет BuiltText операцией += с FString::FromInt(TotalAmountOfPages)
296 Возвращает FText::Format(LOCTEXT("PageNumber","Page : {0}"), FText::FromString(BuiltText))
```

<a id="sym-525046"></a>

## SMutableMultiPageListView::RegeneratePage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 301 · function

```
void SMutableMultiPageListView::RegeneratePage()
```

AST · строки 301–320

```
304 Вызывает CurrentSegmentElements.SetNum(0)
305 Вызывает CurrentSegmentElements.Reserve(ElementsPerPage)
307 Объявляет — const uint32 TotalElements = AllElements->Num();
308 Объявляет — const uint32 StartingIndex = CurrentSegmentIndex * ElementsPerPage;
309 Объявляет — const uint32 FinishIndex = StartingIndex + FMath::Min(ElementsPerPage, (TotalElements - StartingIndex));
311 Цикл — for (uint32 MainArrayIndex = StartingIndex ; MainArrayIndex < FinishIndex; ++ MainArrayIndex)
313   Вызывает CurrentSegmentElements.Add(AllElements.Get()->GetData()[MainArrayIndex])
316 Если (HostedListView)
318   Вызывает HostedListView->RequestListRefresh()
```

<a id="sym-525047"></a>

## SMutableMultiPageListView::ClearSelection

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/MutableMultiPageListView.h, строка 324 · function

```
void SMutableMultiPageListView::ClearSelection()
```

AST · строки 324–330

```
326 Если (HostedListView)
328   Вызывает HostedListView->ClearSelection()
```

<a id="sym-525048"></a>

## SMacroLibraryTreeRow::DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 19 · function

```
SMacroLibraryTreeRow::DECLARE_DELEGATE_OneParam(FOnRemoveMacroButtonClickedDelegate,UCustomizableObjectMacro *)
```

Границы Ctags · строки 19–21

```
21 Пустое тело функции.
```

<a id="sym-525049"></a>

## SMacroLibraryTreeRow::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 22 · function

```
SMacroLibraryTreeRow::SLATE_ARGUMENT(FOnRemoveMacroButtonClickedDelegate,OnRemoveMacro)
```

Границы Ctags · строки 22–67

```
27 Записывает в RowItem значение InRowItem
28 Записывает в OnRemoveMacro значение Args._OnRemoveMacro
30 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.0f, 5.0f, 5.0f, 5.0f) .AutoWidth() [ SNew(SImage).Image(FAppStyle::GetBrush(TEXT("GraphEditor.Macro_16x"))) ] + SHorizontalBox::Slot() .Padding(5.0f, 5.0f, 0.0f, 5.0f) .AutoWidth() [ SNew(STextBlock).Text(this, &SMacroLibraryTreeRow::GetMacroName) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Right) .AutoWidth() [ PropertyCustomizationHelpers::MakeClearButton( FSimpleDelegate::CreateSP(this, &SMacroLibraryTreeRow::RemoveMacro), LOCTEXT("RemoveMacroTooltip", "Remove Macro.")) ] ]
62 Вызывает STableRow< TSharedPtr<FMacroTreeEntry> >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "TableView.Row") .ShowSelection(true) , InOwnerTableView)
```

<a id="sym-525050"></a>

## SMacroLibraryTreeRow::GetMacroName

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 70 · function

```
FText SMacroLibraryTreeRow::GetMacroName() const
```

AST · строки 70–74

```
72 Объявляет — FText ErrorMsg = LOCTEXT("NullMacroRowError", "#Error# - Null Macro");
73 Возвращает RowItem->Macro.IsValid() ? FText::FromName(RowItem->Macro->Name) : ErrorMsg
```

<a id="sym-525051"></a>

## SMacroLibraryTreeRow::RemoveMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 77 · function

```
void SMacroLibraryTreeRow::RemoveMacro()
```

AST · строки 77–88

```
79 Если (RowItem && RowItem->Macro.IsValid())
81   Объявляет — FText Msg = LOCTEXT("RemoveMacroTextWindow", "Are you sure you want to remove the Macro?");
83   Если (FMessageDialog::Open(EAppMsgType::OkCancel, Msg) == EAppReturnType::Ok)
85     Вызывает OnRemoveMacro.ExecuteIfBound(RowItem->Macro.Get())
```

<a id="sym-525052"></a>

## SCustomizableObjectMacroLibraryList::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 96 · function

```
void SCustomizableObjectMacroLibraryList::Construct(const FArguments & InArgs)
```

AST · строки 96–159

```
98 Записывает в MacroLibrary значение InArgs._MacroLibrary
99 Записывает в OnAddMacroButtonClicked значение InArgs._OnAddMacroButtonClicked
100 Записывает в OnSelectMacro значение InArgs._OnSelectMacro
101 Записывает в OnRemoveMacro значение InArgs._OnRemoveMacro
103 Вызывает GenerateRowView()
105 Вызывает SAssignNew(ListView, SListView<TSharedPtr<FMacroTreeEntry>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&ListViewSource) .OnGenerateRow_Lambda([this](TSharedPtr<FMacroTreeEntry> InItem, const TSharedRef<STableViewBase>& InOwnerTable) -> TSharedRef<ITableRow> { TSharedRef<SMacroLibraryTreeRow> Row = SNew(SMacroLibraryTreeRow, InOwnerTable, InItem) .OnRemoveMacro(SMacroLibraryTreeRow::FOnRemoveMacroButtonClickedDelegate::CreateSP(this, &SCustomizableObjectMacroLibraryList::OnRemoveCurrentMacro)); return Row; }) .OnSelectionChanged_Lambda([this](TSharedPtr<FMacroTreeEntry> InItem, ESelectInfo::Type SelectInfo) { if (InItem.IsValid() && InItem->Macro.IsValid()) { OnSelectMacro.ExecuteIfBound(InItem->Macro.Get()); } })
124 Если (ListView.IsValid() && ListViewSource.Num())
126   Вызывает ListView->SetSelection(ListViewSource[0])
129 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SPositiveActionButton) .OnClicked_Lambda([this]() { if (OnAddMacroButtonClicked.IsBound()) { OnAddMacroButtonClicked.Execute(); GenerateRowView(); ListView->SetSelection(ListViewSource.Last()); ListView->RequestListRefresh(); return FReply::Handled(); } return FReply::Unhandled(); }) ] + SVerticalBox::Slot() .AutoHeight() [ ListView.ToSharedRef() ] ]
```

<a id="sym-525053"></a>

## SCustomizableObjectMacroLibraryList::Construct::__anon158e3e560102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 109 · function

```
TSharedRef<ITableRow> SCustomizableObjectMacroLibraryList::Construct::__anon158e3e560102(TSharedPtr<FMacroTreeEntry> InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [this]
110 Объявляет — TSharedRef<SMacroLibraryTreeRow> Row = SNew(SMacroLibraryTreeRow, InOwnerTable, InItem) .OnRemoveMacro(SMacroLibraryTreeRow::FOnRemoveMacroButtonClickedDelegate::CreateSP(this, &SCustomizableObjectMacroLibraryList::OnRemoveCurrentMacro));
113 Возвращает Row
```

<a id="sym-525054"></a>

## SCustomizableObjectMacroLibraryList::Construct::__anon158e3e560202

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 116 · function

```
SCustomizableObjectMacroLibraryList::Construct::__anon158e3e560202(TSharedPtr<FMacroTreeEntry> InItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [this]
117 Если (InItem.IsValid() && InItem->Macro.IsValid())
119   Вызывает OnSelectMacro.ExecuteIfBound(InItem->Macro.Get())
```

<a id="sym-525055"></a>

## SCustomizableObjectMacroLibraryList::Construct::__anon158e3e560302

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 137 · function

```
SCustomizableObjectMacroLibraryList::Construct::__anon158e3e560302()
```

Лямбда AST · строки 137–150

```
136 Захват лямбды — [this]
138 Если (OnAddMacroButtonClicked.IsBound())
140   Вызывает OnAddMacroButtonClicked.Execute()
141   Вызывает GenerateRowView()
143   Вызывает ListView->SetSelection(ListViewSource.Last())
144   Вызывает ListView->RequestListRefresh()
146   Возвращает FReply::Handled()
149 Возвращает FReply::Unhandled()
```

<a id="sym-525056"></a>

## SCustomizableObjectMacroLibraryList::GenerateRowView

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 162 · function

```
void SCustomizableObjectMacroLibraryList::GenerateRowView()
```

AST · строки 162–178

```
164 Вызывает ListViewSource.Empty()
166 Перебор — for (UCustomizableObjectMacro* Macro : MacroLibrary->Macros)
168   Объявляет — TSharedPtr<FMacroTreeEntry> NewGraphDefinition = MakeShareable(new FMacroTreeEntry());
169   Записывает в NewGraphDefinition->Macro значение Macro
171   Вызывает ListViewSource.Add(NewGraphDefinition)
174 Если (ListView.IsValid())
176   Вызывает ListView->RequestListRefresh()
```

<a id="sym-525057"></a>

## SCustomizableObjectMacroLibraryList::OnRemoveCurrentMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 180 · function

```
void SCustomizableObjectMacroLibraryList::OnRemoveCurrentMacro(UCustomizableObjectMacro * MacroToDelete)
```

AST · строки 180–187

```
182 Если (MacroToDelete)
184   Вызывает OnRemoveMacro.ExecuteIfBound(MacroToDelete)
185   Вызывает GenerateRowView()
```

<a id="sym-525058"></a>

## SCustomizableObjectMacroLibraryList::SetSelectedMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.cpp, строка 189 · function

```
void SCustomizableObjectMacroLibraryList::SetSelectedMacro(const UCustomizableObjectMacro & MacroToSelect)
```

AST · строки 189–202

```
191 Если (ListView.IsValid())
193   Перебор — for (TSharedPtr<FMacroTreeEntry> MacroElement : ListViewSource)
195     Если (MacroElement->Macro == &MacroToSelect)
197       Вызывает ListView->SetSelection(MacroElement)
198       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-525059"></a>

## SCustomizableObjectMacroLibraryList::DECLARE_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.h, строка 19 · function

```
FOnAddMacroButtonClickedDelegate SCustomizableObjectMacroLibraryList::DECLARE_DELEGATE_OneParam(FOnSelectMacroDelegate,UCustomizableObjectMacro *)
```

Границы Ctags · строки 19–22

```
22 Пустое тело функции.
```

<a id="sym-525060"></a>

## SCustomizableObjectMacroLibraryList::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.h, строка 23 · prototype

```
SCustomizableObjectMacroLibraryList::SLATE_ARGUMENT(TObjectPtr<UCustomizableObjectMacroLibrary>,MacroLibrary)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-525061"></a>

## SCustomizableObjectMacroLibraryList::GenerateRowView

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.h, строка 33 · prototype

```
void SCustomizableObjectMacroLibraryList::GenerateRowView()
```

[Разбор связанной реализации](symbols-0526.md#sym-525056)

Комментарий исходника

```
Generates and Updates the List View widget and its source.
```

<a id="sym-525062"></a>

## SCustomizableObjectMacroLibraryList::OnRemoveCurrentMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.h, строка 36 · prototype

```
void SCustomizableObjectMacroLibraryList::OnRemoveCurrentMacro(UCustomizableObjectMacro * MacroToDelete)
```

[Разбор связанной реализации](symbols-0526.md#sym-525057)

Комментарий исходника

```
Callback to regenerate the List View when a Macro has been removed. It is also used to comunicate the Macro Library editor.
```

<a id="sym-525063"></a>

## SCustomizableObjectMacroLibraryList::SetSelectedMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SCustomizableObjectMacroLibraryList.h, строка 39 · prototype

```
void SCustomizableObjectMacroLibraryList::SetSelectedMacro(const UCustomizableObjectMacro & MacroToSelect)
```

[Разбор связанной реализации](symbols-0526.md#sym-525058)

Комментарий исходника

```
Set the Selected Macro
```

<a id="sym-525064"></a>

## GetRowBackgroundColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.cpp, строка 7 · function

```
FSlateColor GetRowBackgroundColor(const int32 IndentLevel,const bool IsHovered)
```

AST · строки 7–39

```
9 Объявляет — int32 ColorIndex = 0;
10 Объявляет — int32 Increment = 1;
12 Цикл — for (int i = 0; i < IndentLevel; ++i)
14   Обновляет ColorIndex операцией += с Increment
16   Если (ColorIndex == 0 || ColorIndex == 3)
18     Записывает в Increment значение -Increment
22 Объявляет — static const uint8 ColorOffsets[] = { 0, 4, (4 + 2), (6 + 4), (10 + 6) };
27 Объявляет — const FSlateColor BaseSlateColor = IsHovered ? FAppStyle::Get().GetSlateColor("Colors.Header") : FAppStyle::Get().GetSlateColor("Colors.Panel");
31 Объявляет — const FColor BaseColor = BaseSlateColor.GetSpecifiedColor().ToFColor(true);
33 Объявляет — const FColor ColorWithOffset( BaseColor.R + ColorOffsets[ColorIndex], BaseColor.G + ColorOffsets[ColorIndex], BaseColor.B + ColorOffsets[ColorIndex]);
38 Возвращает FSlateColor(FLinearColor::FromSRGBColor(ColorWithOffset))
```

<a id="sym-525065"></a>

## GetRowBackgroundColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 17 · prototype

```
FSlateColor GetRowBackgroundColor(const int32 IndentLevel,const bool IsHovered)
```

[Разбор связанной реализации](symbols-0526.md#sym-525064)

Комментарий исходника

```
Get the background color of the Pin Viewer elements.
@param IndentLevel Element indent level. Returns different colors to distinguish between them.

Copy of PropertyEditorConstants.cpp
```

<a id="sym-525066"></a>

## SMutableExpandableTableRow::GenerateWidgetForColumn

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 36 · prototype

```
TSharedRef<SWidget> SMutableExpandableTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525067"></a>

## SMutableExpandableTableRow::GenerateAdditionalWidgetForRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 39 · function

```
TSharedPtr<SWidget> SMutableExpandableTableRow::GenerateAdditionalWidgetForRow()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–42

```
41 Возвращает nullptr
```

<a id="sym-525068"></a>

## SMutableExpandableTableRow::GetAdditionalWidgetDefaultVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 45 · function

```
EVisibility SMutableExpandableTableRow::GetAdditionalWidgetDefaultVisibility() const
```

AST · строки 45–48

```
47 Возвращает EVisibility::Collapsed
```

<a id="sym-525069"></a>

## SMutableExpandableTableRow::SetAdditionalWidgetVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 51 · function

```
void SMutableExpandableTableRow::SetAdditionalWidgetVisibility(const EVisibility InVisibility)
```

AST · строки 51–57

```
53 Если (AdditionalWidget)
55   Вызывает AdditionalWidget->SetVisibility(InVisibility)
```

<a id="sym-525070"></a>

## SMutableExpandableTableRow::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 66 · function

```
void SMutableExpandableTableRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 66–149

```
68 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
70 Вызывает STableRow<ItemType>::Construct( FTableRowArgs() .Style(InArgs._Style) .ExpanderStyleSet(InArgs._ExpanderStyleSet) .Padding(InArgs._Padding) .ShowSelection(InArgs._ShowSelection) .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .OnDragDetected(InArgs._OnDragDetected) .OnDragEnter(InArgs._OnDragEnter) .OnDragLeave(InArgs._OnDragLeave) .OnDrop(InArgs._OnDrop) .Content() [ SAssignNew(VerticalBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(this, &SMutableExpandableTableRow::GetBackgroundColor) .Padding(0) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SMutableConstrainedBox) .MinWidth(12) .Visibility(this, &SMutableExpandableTableRow::GetExpanderVisibility) [ SAssignNew(ExpanderArrow, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(this, &SMutableExpandableTableRow::OnExpanderClicked) .ContentPadding(0) .IsFocusable(false) [ SNew(SImage) .Image(this, &SMutableExpandableTableRow::GetExpanderImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] +SHorizontalBox::Slot() [ SAssignNew(Box, SHorizontalBox) ] ] ] ] ] , OwnerTableView )
131 Записывает в AdditionalWidget значение GenerateAdditionalWidgetForRow()
132 Если (AdditionalWidget)
134   Операция — VerticalBox->AddSlot() [ AdditionalWidget.ToSharedRef() ]
139   Вызывает AdditionalWidget->SetVisibility(GetAdditionalWidgetDefaultVisibility())
143 Объявляет — TSharedPtr< SHeaderRow > HeaderRow = OwnerTableView->GetHeaderRow();
144 Вызывает check( HeaderRow.IsValid() )
145 Вызывает HeaderRow->OnColumnsChanged()->AddSP( this, &SMutableExpandableTableRow<ItemType>::GenerateColumns )
148 Вызывает this->GenerateColumns( HeaderRow.ToSharedRef() )
```

<a id="sym-525071"></a>

## SMutableExpandableTableRow::ConstructChildren

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 151 · function

```
void SMutableExpandableTableRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 151–161

```
153 Записывает в STableRow<ItemType>::Content значение InContent
156 Операция — this->ChildSlot .Padding( InPadding ) [ InContent ]
```

<a id="sym-525072"></a>

## SMutableExpandableTableRow::GenerateColumns

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 163 · function

```
void SMutableExpandableTableRow::GenerateColumns(const TSharedRef<SHeaderRow> & InColumnHeaders)
```

AST · строки 163–262

```
165 Вызывает Box->ClearChildren()
166 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = InColumnHeaders->GetColumns();
167 Объявляет — const int32 NumColumns = Columns.Num();
168 Объявляет — TMap< FName, TSharedRef< SWidget > > NewColumnIdToSlotContents;
170 Цикл — for( int32 ColumnIndex = 0; ColumnIndex < NumColumns; ++ColumnIndex )
172   Объявляет — const SHeaderRow::FColumn& Column = Columns[ColumnIndex];
173   Если ( InColumnHeaders->ShouldGeneratedColumn(Column.ColumnId) )
175     Объявляет — TSharedRef< SWidget >* ExistingWidget = ColumnIdToSlotContents.Find(Column.ColumnId);
176     Объявляет — TSharedRef< SWidget > CellContents = SNullWidget::NullWidget;
177     Если (ExistingWidget != nullptr)
179       Записывает в CellContents значение *ExistingWidget
181     Иначе
183       Записывает в CellContents значение GenerateWidgetForColumn(Column.ColumnId)
186     Если ( CellContents != SNullWidget::NullWidget )
188       Вызывает CellContents->SetClipping(EWidgetClipping::OnDemand)
191     Выбор ветви — switch (Column.SizeRule)
193       Ветка EColumnSizeMode::Fill
195         Объявляет — TAttribute<float> WidthBinding;
196         Вызывает WidthBinding.BindRaw(&Column, &SHeaderRow::FColumn::GetWidth)
198         Операция — Box->AddSlot() .HAlign(Column.CellHAlignment) .VAlign(Column.CellVAlignment) .FillWidth(WidthBinding) [ CellContents ]
206         Выходит из ближайшего цикла или switch — break;
208       Ветка EColumnSizeMode::Fixed
210         Операция — Box->AddSlot() .AutoWidth() [ SNew(SBox) .WidthOverride(Column.Width.Get()) .HAlign(Column.CellHAlignment) .VAlign(Column.CellVAlignment) .Clipping(EWidgetClipping::OnDemand) [ CellContents ] ]
223         Выходит из ближайшего цикла или switch — break;
225       Ветка EColumnSizeMode::Manual
226       Ветка EColumnSizeMode::FillSized
228         Объявляет — auto GetColumnWidthAsOptionalSize = [&Column]() -> FOptionalSize { const float DesiredWidth = Column.GetWidth(); return FOptionalSize(DesiredWidth); };
234         Объявляет — TAttribute<FOptionalSize> WidthBinding;
235         Вызывает WidthBinding.Bind(TAttribute<FOptionalSize>::FGetter::CreateLambda(GetColumnWidthAsOptionalSize))
237         Операция — Box->AddSlot() .AutoWidth() [ SNew(SBox) .WidthOverride(WidthBinding) .HAlign(Column.CellHAlignment) .VAlign(Column.CellVAlignment) .Clipping(EWidgetClipping::OnDemand) [ CellContents ] ]
250         Выходит из ближайшего цикла или switch — break;
252       Ветка default
253         Вызывает ensure(false)
254         Выходит из ближайшего цикла или switch — break;
257     Вызывает NewColumnIdToSlotContents.Add(Column.ColumnId, CellContents)
261 Записывает в ColumnIdToSlotContents значение NewColumnIdToSlotContents
```

<a id="sym-525073"></a>

## SMutableExpandableTableRow::GenerateColumns::__anon6547698d0102

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 229 · function

```
FOptionalSize SMutableExpandableTableRow::GenerateColumns::__anon6547698d0102()
```

Лямбда AST · строки 229–232

```
228 Захват лямбды — [&Column]
230 Объявляет — const float DesiredWidth = Column.GetWidth();
231 Возвращает FOptionalSize(DesiredWidth)
```

<a id="sym-525074"></a>

## SMutableExpandableTableRow::ClearCellCache

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 264 · function

```
void SMutableExpandableTableRow::ClearCellCache()
```

Передаёт управление ColumnIdToSlotContents.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает ColumnIdToSlotContents.Empty()
```

<a id="sym-525075"></a>

## SMutableExpandableTableRow::GetWidgetFromColumnId

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 269 · function

```
const TSharedRef<SWidget> * SMutableExpandableTableRow::GetWidgetFromColumnId(const FName & ColumnId) const
```

Возвращает результат ColumnIdToSlotContents.Find с аргументами ColumnId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает ColumnIdToSlotContents.Find(ColumnId)
```

<a id="sym-525076"></a>

## SMutableExpandableTableRow::GetBackgroundColor

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 275 · function

```
FSlateColor SMutableExpandableTableRow::GetBackgroundColor() const
```

AST · строки 275–278

```
277 Возвращает GetRowBackgroundColor(0, this->IsHovered())
```

<a id="sym-525077"></a>

## SMutableExpandableTableRow::GetExpanderVisibility

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 281 · function

```
EVisibility SMutableExpandableTableRow::GetExpanderVisibility() const
```

Выбирает возвращаемое выражение по условию AdditionalWidget. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 281–284

```
283 Возвращает AdditionalWidget ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-525078"></a>

## SMutableExpandableTableRow::OnExpanderClicked

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 287 · function

```
FReply SMutableExpandableTableRow::OnExpanderClicked()
```

AST · строки 287–296

```
289 Объявляет — const EVisibility NewVisibility = AdditionalWidget->GetVisibility() == EVisibility::Visible ? EVisibility::Collapsed : EVisibility::Visible;
293 Вызывает SetAdditionalWidgetVisibility(NewVisibility)
295 Возвращает FReply::Handled()
```

<a id="sym-525079"></a>

## SMutableExpandableTableRow::GetExpanderImage

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutableExpandableTableRow.h, строка 299 · function

```
const FSlateBrush * SMutableExpandableTableRow::GetExpanderImage() const
```

AST · строки 299–330

```
301 Объявляет — FName ResourceName;
302 Если (AdditionalWidget && AdditionalWidget->GetVisibility() == EVisibility::Visible)
304   Если (ExpanderArrow->IsHovered())
306     Объявляет — static const FName ExpandedHoveredName = "TreeArrow_Expanded_Hovered";
307     Записывает в ResourceName значение ExpandedHoveredName
309   Иначе
311     Объявляет — static const FName ExpandedName = "TreeArrow_Expanded";
312     Записывает в ResourceName значение ExpandedName
315 Иначе
317   Если (ExpanderArrow->IsHovered())
319     Объявляет — static const FName CollapsedHoveredName = "TreeArrow_Collapsed_Hovered";
320     Записывает в ResourceName значение CollapsedHoveredName
322   Иначе
324     Объявляет — static const FName CollapsedName = "TreeArrow_Collapsed";
325     Записывает в ResourceName значение CollapsedName
329 Возвращает FAppStyle::Get().GetBrush(ResourceName)
```

<a id="sym-525080"></a>

## SMutablePinTypeSelector::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 13 · function

```
void SMutablePinTypeSelector::Construct(const FArguments & InArgs)
```

AST · строки 13–57

```
15 Записывает в PinReference значение InArgs._PinReference
17 Объявляет — const UEdGraphPin* Pin = PinReference.Get();
18 Вызывает check(Pin)
20 Если (UCustomizableObjectNode* OwningNode = Cast<UCustomizableObjectNode>(Pin->GetOwningNode()))
22   Записывает в AllowedPinTypes значение OwningNode->GetPinAllowedTypes(*Pin)
23   Записывает в PinOwner значение MakeWeakObjectPtr(OwningNode)
25 Иначе
27   Вызывает checkNoEntry()
30 Если (AllowedPinTypes.Num() > 1)
32   Операция — ChildSlot [ SNew(SComboBox<FName>) .OptionsSource(&AllowedPinTypes) .InitiallySelectedItem(GetInitiallySelectedPinType()) .IsEnabled(this, &SMutablePinTypeSelector::ShouldVariableTypePropertyBeEnabled) .ToolTipText(this, &SMutablePinTypeSelector::GetToolTipText) .OnGenerateWidget(this, &SMutablePinTypeSelector::OnGenerateVariableTypeRow) .OnSelectionChanged(this, &SMutablePinTypeSelector::OnTypeDropdownSelectionChange) .Content() [ GenerateCurrentSelectedTypeWidget() ] ]
47 Иначе
49   Операция — ChildSlot [ SNew(STextBlock) .Text(UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(GetInitiallySelectedPinType())) ]
```

<a id="sym-525081"></a>

## SMutablePinTypeSelector::GetInitiallySelectedPinType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 60 · function

```
FName SMutablePinTypeSelector::GetInitiallySelectedPinType() const
```

AST · строки 60–70

```
62 Если (UEdGraphPin* PinPointer = PinReference.Get())
64   Возвращает PinPointer->PinType.PinCategory
66 Иначе
68   Возвращает NAME_Name
```

<a id="sym-525082"></a>

## SMutablePinTypeSelector::ShouldVariableTypePropertyBeEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 73 · function

```
bool SMutablePinTypeSelector::ShouldVariableTypePropertyBeEnabled() const
```

AST · строки 73–81

```
75 Если (PinReference.Get())
77   Возвращает PinReference.Get()->LinkedTo.Num() == 0
80 Возвращает false
```

<a id="sym-525083"></a>

## SMutablePinTypeSelector::GetToolTipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 84 · function

```
FText SMutablePinTypeSelector::GetToolTipText() const
```

AST · строки 84–94

```
86 Если (ShouldVariableTypePropertyBeEnabled())
88   Возвращает LOCTEXT("SMutablePinTypeSelector_SelectorTooltip", "Select the type of pin you want for this pin to be.")
90 Иначе
92   Возвращает LOCTEXT("SMutablePinTypeSelector_SelectorTooltip_Disabled", "Unable to change the pin type while connected to another pin.")
```

<a id="sym-525084"></a>

## SMutablePinTypeSelector::OnGenerateVariableTypeRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 97 · function

```
TSharedRef<SWidget> SMutablePinTypeSelector::OnGenerateVariableTypeRow(FName Type)
```

AST · строки 97–119

```
99 Объявляет — const FSlateBrush* IconBrush = FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon"));
101 Объявляет — TSharedPtr<SHorizontalBox> RowWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(IconBrush) .ColorAndOpacity(UEdGraphSchema_CustomizableObject::GetPinTypeColor(Type)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(7.5f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(Type.IsValid() ? GetDefault<UEdGraphSchema_CustomizableObject>()->GetPinCategoryFriendlyName(Type) : FText::FromString("Invalid")) .Font(IDetailLayoutBuilder::GetDetailFont()) ];
118 Возвращает RowWidget.ToSharedRef()
```

<a id="sym-525085"></a>

## SMutablePinTypeSelector::OnTypeDropdownSelectionChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 122 · function

```
void SMutablePinTypeSelector::OnTypeDropdownSelectionChange(FName NewTypeName,ESelectInfo::Type Arg) const
```

AST · строки 122–133

```
124 Если (UEdGraphPin* Pin = PinReference.Get())
126   Записывает в Pin->PinType.PinCategory значение NewTypeName
128   Если (TStrongObjectPtr<UCustomizableObjectNode> Node = PinOwner.Pin())
130     Вызывает Node->ReconstructNode()
```

<a id="sym-525086"></a>

## SMutablePinTypeSelector::GenerateCurrentSelectedTypeWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 136 · function

```
TSharedRef<SWidget> SMutablePinTypeSelector::GenerateCurrentSelectedTypeWidget()
```

AST с фрагментами · строки 136–142

```
138 Объявляет — const FName InitiallySelectedPinType = GetInitiallySelectedPinType();
139 Вызывает check(AllowedPinTypes.Contains(InitiallySelectedPinType))
141 Возвращает OnGenerateVariableTypeRow(InitiallySelectedPinType)
```

<a id="sym-525087"></a>

## SMutablePinSubTypeSelector::Construct

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 146 · function

```
void SMutablePinSubTypeSelector::Construct(const FArguments & InArgs)
```

AST · строки 146–188

```
148 Записывает в PinReference значение InArgs._PinReference
150 Объявляет — const UEdGraphPin* Pin = PinReference.Get();
151 Вызывает check(Pin)
153 Если (UCustomizableObjectNode* OwningNode = Cast<UCustomizableObjectNode>(Pin->GetOwningNode()))
155   Записывает в AllowedPinSubtypes значение OwningNode->GetPinAllowedSubTypes(*Pin)
156   Записывает в PinOwner значение MakeWeakObjectPtr(OwningNode)
158 Иначе
160   Вызывает checkNoEntry()
163 Если (AllowedPinSubtypes.Num() > 1)
165   Операция — ChildSlot [ SNew(SComboBox<FName>) .OptionsSource(&AllowedPinSubtypes) .InitiallySelectedItem(GetInitiallySelectedPinSubType()) .IsEnabled(true) .OnGenerateWidget(this, &SMutablePinSubTypeSelector::OnGenerateVariableSubtypeRow) .OnSelectionChanged(this, &SMutablePinSubTypeSelector::OnTypeDropdownSelectionChange) .Content() [ GenerateCurrentSelectedTypeWidget() ] ]
179 Иначе
181   Операция — ChildSlot [ SNew(STextBlock) .Text(UEdGraphSchema_CustomizableObject::GetPinSubCategoryFriendlyName(GetInitiallySelectedPinSubType())) ]
```

<a id="sym-525088"></a>

## SMutablePinSubTypeSelector::GetInitiallySelectedPinSubType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 191 · function

```
FName SMutablePinSubTypeSelector::GetInitiallySelectedPinSubType() const
```

AST · строки 191–201

```
193 Если (UEdGraphPin* PinPointer = PinReference.Get())
195   Возвращает PinPointer->PinType.PinSubCategory
197 Иначе
199   Возвращает NAME_Name
```

<a id="sym-525089"></a>

## SMutablePinSubTypeSelector::OnGenerateVariableSubtypeRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 204 · function

```
TSharedRef<SWidget> SMutablePinSubTypeSelector::OnGenerateVariableSubtypeRow(FName Subtype)
```

AST · строки 204–212

```
206 Объявляет — TSharedRef<STextBlock> RowWidget = SNew(STextBlock) .Text(Subtype.IsValid() ? UEdGraphSchema_CustomizableObject::GetPinSubCategoryFriendlyName(Subtype) : FText::FromString("Invalid")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(UEdGraphSchema_CustomizableObject::GetSubCategoryTooltipText(Subtype));
211 Возвращает RowWidget
```

<a id="sym-525090"></a>

## SMutablePinSubTypeSelector::OnTypeDropdownSelectionChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 215 · function

```
void SMutablePinSubTypeSelector::OnTypeDropdownSelectionChange(FName NewSubTypeName,ESelectInfo::Type Arg) const
```

AST · строки 215–226

```
217 Если (UEdGraphPin* Pin = PinReference.Get())
219   Записывает в Pin->PinType.PinSubCategory значение NewSubTypeName
221   Если (TStrongObjectPtr<UCustomizableObjectNode> Node = PinOwner.Pin())
223     Вызывает Node->ReconstructNode()
```

<a id="sym-525091"></a>

## SMutablePinSubTypeSelector::GenerateCurrentSelectedTypeWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.cpp, строка 229 · function

```
TSharedRef<SWidget> SMutablePinSubTypeSelector::GenerateCurrentSelectedTypeWidget()
```

AST с фрагментами · строки 229–235

```
231 Объявляет — const FName InitiallySelectedPinSubType = GetInitiallySelectedPinSubType();
232 Вызывает check(AllowedPinSubtypes.Contains(InitiallySelectedPinSubType))
234 Возвращает OnGenerateVariableSubtypeRow(InitiallySelectedPinSubType)
```

<a id="sym-525092"></a>

## SMutablePinTypeSelector::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 22 · function

```
SMutablePinTypeSelector::SLATE_BEGIN_ARGS(SMutablePinTypeSelector)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-525093"></a>

## SMutablePinTypeSelector::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 23 · prototype

```
SMutablePinTypeSelector::SLATE_ARGUMENT(FEdGraphPinReference,PinReference)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-525094"></a>

## SMutablePinTypeSelector::GetInitiallySelectedPinType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 30 · prototype

```
FName SMutablePinTypeSelector::GetInitiallySelectedPinType() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525081)

<a id="sym-525095"></a>

## SMutablePinTypeSelector::ShouldVariableTypePropertyBeEnabled

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 31 · prototype

```
bool SMutablePinTypeSelector::ShouldVariableTypePropertyBeEnabled() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525082)

<a id="sym-525096"></a>

## SMutablePinTypeSelector::GetToolTipText

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 32 · prototype

```
FText SMutablePinTypeSelector::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525083)

<a id="sym-525097"></a>

## SMutablePinTypeSelector::OnGenerateVariableTypeRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 33 · prototype

```
TSharedRef<SWidget> SMutablePinTypeSelector::OnGenerateVariableTypeRow(FName Type)
```

[Разбор связанной реализации](symbols-0526.md#sym-525084)

<a id="sym-525098"></a>

## SMutablePinTypeSelector::OnTypeDropdownSelectionChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 34 · prototype

```
void SMutablePinTypeSelector::OnTypeDropdownSelectionChange(FName NewTypeName,ESelectInfo::Type Arg) const
```

[Разбор связанной реализации](symbols-0526.md#sym-525085)

<a id="sym-525099"></a>

## SMutablePinTypeSelector::GenerateCurrentSelectedTypeWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 35 · prototype

```
TSharedRef<SWidget> SMutablePinTypeSelector::GenerateCurrentSelectedTypeWidget()
```

[Разбор связанной реализации](symbols-0526.md#sym-525086)

<a id="sym-525100"></a>

## SMutablePinSubTypeSelector::SLATE_BEGIN_ARGS

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 53 · function

```
SMutablePinSubTypeSelector::SLATE_BEGIN_ARGS(SMutablePinSubTypeSelector)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-525101"></a>

## SMutablePinSubTypeSelector::SLATE_ARGUMENT

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 54 · prototype

```
SMutablePinSubTypeSelector::SLATE_ARGUMENT(FEdGraphPinReference,PinReference)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-525102"></a>

## SMutablePinSubTypeSelector::GetInitiallySelectedPinSubType

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 61 · prototype

```
FName SMutablePinSubTypeSelector::GetInitiallySelectedPinSubType() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525088)

<a id="sym-525103"></a>

## SMutablePinSubTypeSelector::OnGenerateVariableSubtypeRow

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 62 · prototype

```
TSharedRef<SWidget> SMutablePinSubTypeSelector::OnGenerateVariableSubtypeRow(FName Subtype)
```

[Разбор связанной реализации](symbols-0526.md#sym-525089)

<a id="sym-525104"></a>

## SMutablePinSubTypeSelector::OnTypeDropdownSelectionChange

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 63 · prototype

```
void SMutablePinSubTypeSelector::OnTypeDropdownSelectionChange(FName NewSubTypeName,ESelectInfo::Type Arg) const
```

[Разбор связанной реализации](symbols-0526.md#sym-525090)

<a id="sym-525105"></a>

## SMutablePinSubTypeSelector::GenerateCurrentSelectedTypeWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Private/MuCOE/Widgets/SMutablePinTypeSelector.h, строка 64 · prototype

```
TSharedRef<SWidget> SMutablePinSubTypeSelector::GenerateCurrentSelectedTypeWidget()
```

[Разбор связанной реализации](symbols-0526.md#sym-525091)

<a id="sym-525106"></a>

## UCustomizableObjectEditorFunctionLibrary::CompileCustomizableObjectSynchronously

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectEditorFunctionLibrary.h, строка 66 · prototype

```
UE_API ECustomizableObjectCompilationState UCustomizableObjectEditorFunctionLibrary::CompileCustomizableObjectSynchronously(UCustomizableObject * CustomizableObject,ECustomizableObjectOptimizationLevel OptimizationLevel=ECustomizableObjectOptimizationLevel::None,ECustomizableObjectTextureCompression TextureCompression=ECustomizableObjectTextureCompression::Fast,bool bGatherReferences=false)
```

[Разбор связанной реализации](symbols-0520.md#sym-519534)

Комментарий исходника

```
DEPRECATED. Use UCustomizableObject::Compile instead.

Synchronously compiles the provided CustomizableObject, LogMutable will contain intermittent updates on
progress.

@param CustomizableObject	The CustomizableObject to compile

@return	The final ECustomizableObjectCompilationState - typically Completed or Failed
```

<a id="sym-525107"></a>

## UCustomizableObjectEditorFunctionLibrary::NewCustomizableObject

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectEditorFunctionLibrary.h, строка 74 · prototype

```
UE_API UCustomizableObject * UCustomizableObjectEditorFunctionLibrary::NewCustomizableObject(const FNewCustomizableObjectParameters & Parameters)
```

[Разбор связанной реализации](symbols-0520.md#sym-519536)

Комментарий исходника

```
Create a new Customizable Object inside a package.
```

<a id="sym-525108"></a>

## UCustomizableObjectFactory::UCustomizableObjectFactory

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectFactory.h, строка 31 · prototype

```
UCustomizableObjectFactory::UCustomizableObjectFactory()
```

[Разбор связанной реализации](symbols-0521.md#sym-520047)

<a id="sym-525109"></a>

## UCustomizableObjectFactory::DoesSupportClass

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectFactory.h, строка 35 · prototype

```
bool UCustomizableObjectFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0521.md#sym-520048)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-525110"></a>

## UCustomizableObjectFactory::ResolveSupportedClass

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectFactory.h, строка 36 · prototype

```
UClass * UCustomizableObjectFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-0521.md#sym-520049)

<a id="sym-525111"></a>

## UCustomizableObjectFactory::FactoryCreateNew

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectFactory.h, строка 37 · prototype

```
UObject * UCustomizableObjectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0521.md#sym-520050)

<a id="sym-525112"></a>

## UCustomizableObjectInstanceFactory::SpawnActor

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectInstanceFactory.h, строка 21 · prototype

```
AActor * UCustomizableObjectInstanceFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0521.md#sym-520275)

Комментарий исходника

```
UActorFactory interface
```

<a id="sym-525113"></a>

## UCustomizableObjectInstanceFactory::GetAssetFromActorInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectInstanceFactory.h, строка 22 · prototype

```
UObject * UCustomizableObjectInstanceFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0521.md#sym-520276)

<a id="sym-525114"></a>

## UCustomizableObjectInstanceFactory::CanCreateActorFrom

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectInstanceFactory.h, строка 23 · prototype

```
bool UCustomizableObjectInstanceFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0521.md#sym-520277)

<a id="sym-525115"></a>

## UCustomizableObjectInstanceFactory::AlignObjectToSurfaceNormal

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectInstanceFactory.h, строка 24 · prototype

```
FQuat UCustomizableObjectInstanceFactory::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520278)

<a id="sym-525116"></a>

## ICustomizableObjectVersionBridgeInterface::IsVersionStructIncludedInCurrentRelease

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectVersionBridge.h, строка 31 · function

```
bool ICustomizableObjectVersionBridgeInterface::IsVersionStructIncludedInCurrentRelease(const FInstancedStruct & VersionStruct) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-525117"></a>

## ICustomizableObjectVersionBridgeInterface::IsVersionPropertyIncludedInCurrentRelease

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectVersionBridge.h, строка 43 · function

```
bool ICustomizableObjectVersionBridgeInterface::IsVersionPropertyIncludedInCurrentRelease(const FProperty & VersionProperty,const uint8 * CellData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-525118"></a>

## ICustomizableObjectVersionBridgeInterface::GetCurrentVersionAsString

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/CustomizableObjectVersionBridge.h, строка 48 · function

```
FString ICustomizableObjectVersionBridgeInterface::GetCurrentVersionAsString() const
```

AST · строки 48–48

```
48 Возвращает {}
```

<a id="sym-525119"></a>

## UEdGraphSchema_CustomizableObject::GetAssetsGraphHoverMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 65 · prototype

```
UE_API void UEdGraphSchema_CustomizableObject::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520557)

Комментарий исходника

```
EdGraphSchema interface
```

<a id="sym-525120"></a>

## UEdGraphSchema_CustomizableObject::GetGraphContextActions

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 66 · prototype

```
UE_API void UEdGraphSchema_CustomizableObject::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520532)

<a id="sym-525121"></a>

## UEdGraphSchema_CustomizableObject::CanCreateConnection

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 67 · prototype

```
UE_API const FPinConnectionResponse UEdGraphSchema_CustomizableObject::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520535)

<a id="sym-525122"></a>

## UEdGraphSchema_CustomizableObject::GetPinTypeColor

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 68 · prototype

```
UE_API FLinearColor UEdGraphSchema_CustomizableObject::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520537)

<a id="sym-525123"></a>

## UEdGraphSchema_CustomizableObject::ShouldHidePinDefaultValue

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 69 · prototype

```
UE_API bool UEdGraphSchema_CustomizableObject::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520538)

<a id="sym-525124"></a>

## UEdGraphSchema_CustomizableObject::DroppedAssetsOnGraph

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 70 · prototype

```
UE_API void UEdGraphSchema_CustomizableObject::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520554)

<a id="sym-525125"></a>

## UEdGraphSchema_CustomizableObject::OnPinConnectionDoubleCicked

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 71 · prototype

```
UE_API void UEdGraphSchema_CustomizableObject::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520555)

<a id="sym-525126"></a>

## UEdGraphSchema_CustomizableObject::GetContextMenuActions

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 72 · prototype

```
UE_API void UEdGraphSchema_CustomizableObject::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520542)

<a id="sym-525127"></a>

## UEdGraphSchema_CustomizableObject::BreakNodeLinks

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 73 · prototype

```
UE_API void UEdGraphSchema_CustomizableObject::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520550)

<a id="sym-525128"></a>

## UEdGraphSchema_CustomizableObject::BreakPinLinks

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 74 · prototype

```
UE_API void UEdGraphSchema_CustomizableObject::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520551)

<a id="sym-525129"></a>

## UEdGraphSchema_CustomizableObject::BreakSinglePinLink

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 75 · prototype

```
UE_API void UEdGraphSchema_CustomizableObject::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520552)

<a id="sym-525130"></a>

## UEdGraphSchema_CustomizableObject::TryCreateConnection

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 76 · prototype

```
UE_API bool UEdGraphSchema_CustomizableObject::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520558)

<a id="sym-525131"></a>

## UEdGraphSchema_CustomizableObject::MovePinLinks

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 77 · prototype

```
UE_API FPinConnectionResponse UEdGraphSchema_CustomizableObject::MovePinLinks(UEdGraphPin & MoveFromPin,UEdGraphPin & MoveToPin,bool bIsIntermediateMove,bool bNotifyLinkedNodes) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520559)

<a id="sym-525132"></a>

## UEdGraphSchema_CustomizableObject::CreateConnectionDrawingPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 78 · prototype

```
UE_API FConnectionDrawingPolicy * UEdGraphSchema_CustomizableObject::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0521.md#sym-520556)

<a id="sym-525133"></a>

## UEdGraphSchema_CustomizableObject::GetPinTypeColor

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 81 · prototype

```
UE_API FLinearColor UEdGraphSchema_CustomizableObject::GetPinTypeColor(const FName & PinType)
```

[Разбор связанной реализации](symbols-0521.md#sym-520536)

Комментарий исходника

```
Own interface
```

<a id="sym-525134"></a>

## UEdGraphSchema_CustomizableObject::GetPinCategoryName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 82 · prototype

```
UE_API FName UEdGraphSchema_CustomizableObject::GetPinCategoryName(const FName & PinCategory)
```

[Разбор связанной реализации](symbols-0521.md#sym-520560)

<a id="sym-525135"></a>

## UEdGraphSchema_CustomizableObject::GetPinCategoryName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 83 · prototype

```
UE_API FName UEdGraphSchema_CustomizableObject::GetPinCategoryName(const UScriptStruct * Type)
```

[Разбор связанной реализации](symbols-0521.md#sym-520561)

<a id="sym-525136"></a>

## UEdGraphSchema_CustomizableObject::GetPinSubCategoryName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 84 · prototype

```
UE_API FName UEdGraphSchema_CustomizableObject::GetPinSubCategoryName(const FName & PinSubCategory)
```

[Разбор связанной реализации](symbols-0521.md#sym-520562)

<a id="sym-525137"></a>

## UEdGraphSchema_CustomizableObject::GetPinFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 85 · prototype

```
UE_API FText UEdGraphSchema_CustomizableObject::GetPinFriendlyName(const FName & PinCategory)
```

[Разбор связанной реализации](symbols-0521.md#sym-520563)

<a id="sym-525138"></a>

## UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 86 · prototype

```
UE_API FText UEdGraphSchema_CustomizableObject::GetPinCategoryFriendlyName(const FName & PinCategory)
```

[Разбор связанной реализации](symbols-0521.md#sym-520564)

<a id="sym-525139"></a>

## UEdGraphSchema_CustomizableObject::GetPinSubCategoryFriendlyName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 87 · prototype

```
UE_API FText UEdGraphSchema_CustomizableObject::GetPinSubCategoryFriendlyName(const FName & PinSubcategory)
```

[Разбор связанной реализации](symbols-0521.md#sym-520565)

<a id="sym-525140"></a>

## UEdGraphSchema_CustomizableObject::IsPassthrough

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 88 · prototype

```
UE_API bool UEdGraphSchema_CustomizableObject::IsPassthrough(const FName & PinCategory)
```

[Разбор связанной реализации](symbols-0521.md#sym-520566)

<a id="sym-525141"></a>

## UEdGraphSchema_CustomizableObject::IsTypeNative

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 89 · prototype

```
UE_API bool UEdGraphSchema_CustomizableObject::IsTypeNative(const UScriptStruct * Type)
```

[Разбор связанной реализации](symbols-0521.md#sym-520568)

<a id="sym-525142"></a>

## UEdGraphSchema_CustomizableObject::GetSubCategoryTooltipText

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 90 · prototype

```
UE_API FText UEdGraphSchema_CustomizableObject::GetSubCategoryTooltipText(FName PinSubType)
```

[Разбор связанной реализации](symbols-0521.md#sym-520569)

<a id="sym-525143"></a>

## UEdGraphSchema_CustomizableObject::MakeAssetReferenceFilter

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/EdGraphSchema_CustomizableObject.h, строка 93 · prototype

```
TSharedPtr<IAssetReferenceFilter> UEdGraphSchema_CustomizableObject::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0521.md#sym-520567)

<a id="sym-525144"></a>

## FExtensionDataCompilerInterface::FExtensionDataCompilerInterface

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ExtensionDataCompilerInterface.h, строка 22 · prototype

```
UE_API FExtensionDataCompilerInterface::FExtensionDataCompilerInterface(FMutableGraphGenerationContext & InGenerationContext)
```

[Разбор связанной реализации](symbols-0521.md#sym-520570)

<a id="sym-525145"></a>

## FExtensionDataCompilerInterface::MakeExtensionData

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ExtensionDataCompilerInterface.h, строка 26 · prototype

```
UE_API UE::Mutable::Private::PASSTHROUGH_ID FExtensionDataCompilerInterface::MakeExtensionData(UObject & ExtensionData,bool bDuplicate)
```

[Разбор связанной реализации](symbols-0521.md#sym-520572)

Комментарий исходника

```
Register a new Extension Data. 
@param bDuplicate if true, object will be duplicated during cook.
```

<a id="sym-525146"></a>

## FExtensionDataCompilerInterface::AddGeneratedNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ExtensionDataCompilerInterface.h, строка 31 · prototype

```
UE_API void FExtensionDataCompilerInterface::AddGeneratedNode(const UCustomizableObjectNode * InNode)
```

[Разбор связанной реализации](symbols-0521.md#sym-520571)

Комментарий исходника

```
Adds a node to the Generation Context list of generated nodes. This function is meant to be called
from classes that implement ICustomizableObjectExtensionNode::GenerateMutableNode for any generated nodes
so they are registered against the Mutable compiler
```

<a id="sym-525147"></a>

## FExtensionDataCompilerInterface::CompilerLog

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ExtensionDataCompilerInterface.h, строка 34 · prototype

```
UE_API void FExtensionDataCompilerInterface::CompilerLog(const FText & InLogText,const UCustomizableObjectNode * InNode)
```

[Разбор связанной реализации](symbols-0521.md#sym-520573)

Комментарий исходника

```
Adds a compiler log message to be displayed at the end of the compilation process
```

<a id="sym-525148"></a>

## ICustomizableObjectExtensionNode::GenerateMutableNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectExtensionNode.h, строка 25 · prototype

```
UE::Mutable::Private::Ptr<UE::Mutable::Private::NodeExtensionData> ICustomizableObjectExtensionNode::GenerateMutableNode(FExtensionDataCompilerInterface & CompilerInterface) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525149"></a>

## ICustomizableObjectInstanceEditor::GetPreviewInstance

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 29 · prototype

```
UCustomizableObjectInstance * ICustomizableObjectInstanceEditor::GetPreviewInstance()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525150"></a>

## ICustomizableObjectInstanceEditor::GetViewport

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 32 · prototype

```
TSharedPtr<SCustomizableObjectEditorViewportTabBody> ICustomizableObjectInstanceEditor::GetViewport()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525151"></a>

## ICustomizableObjectInstanceEditor::RefreshTool

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 35 · prototype

```
void ICustomizableObjectInstanceEditor::RefreshTool()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525152"></a>

## ICustomizableObjectInstanceEditor::GetProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 38 · prototype

```
UProjectorParameter * ICustomizableObjectInstanceEditor::GetProjectorParameter()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525153"></a>

## ICustomizableObjectInstanceEditor::GetCustomSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 40 · prototype

```
UCustomSettings * ICustomizableObjectInstanceEditor::GetCustomSettings()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525154"></a>

## ICustomizableObjectInstanceEditor::HideGizmo

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 44 · prototype

```
void ICustomizableObjectInstanceEditor::HideGizmo()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525155"></a>

## ICustomizableObjectInstanceEditor::ShowGizmoProjectorNodeProjectorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 48 · function

```
void ICustomizableObjectInstanceEditor::ShowGizmoProjectorNodeProjectorConstant(UCustomizableObjectNodeProjectorConstant & Node)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-525156"></a>

## ICustomizableObjectInstanceEditor::HideGizmoProjectorNodeProjectorConstant

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 52 · function

```
void ICustomizableObjectInstanceEditor::HideGizmoProjectorNodeProjectorConstant()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-525157"></a>

## ICustomizableObjectInstanceEditor::ShowGizmoProjectorNodeProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 56 · function

```
void ICustomizableObjectInstanceEditor::ShowGizmoProjectorNodeProjectorParameter(UCustomizableObjectNodeProjectorParameter & Node)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-525158"></a>

## ICustomizableObjectInstanceEditor::HideGizmoProjectorNodeProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 60 · function

```
void ICustomizableObjectInstanceEditor::HideGizmoProjectorNodeProjectorParameter()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-525159"></a>

## ICustomizableObjectInstanceEditor::ShowGizmoProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 64 · prototype

```
void ICustomizableObjectInstanceEditor::ShowGizmoProjectorParameter(const FString & ParamName,int32 RangeIndex=-1)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525160"></a>

## ICustomizableObjectInstanceEditor::HideGizmoProjectorParameter

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 68 · prototype

```
void ICustomizableObjectInstanceEditor::HideGizmoProjectorParameter()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525161"></a>

## ICustomizableObjectInstanceEditor::ShowGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 72 · function

```
void ICustomizableObjectInstanceEditor::ShowGizmoClipMorph(UCustomizableObjectNodeModifierClipMorph & ClipPlainNode)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-525162"></a>

## ICustomizableObjectInstanceEditor::HideGizmoClipMorph

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 77 · function

```
void ICustomizableObjectInstanceEditor::HideGizmoClipMorph(bool bClearGraphSelectionSet=true)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-525163"></a>

## ICustomizableObjectInstanceEditor::ShowGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 80 · function

```
void ICustomizableObjectInstanceEditor::ShowGizmoClipMesh(UCustomizableObjectNode & Node,FTransform * Transform,const UEdGraphPin & MeshPin)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-525164"></a>

## ICustomizableObjectInstanceEditor::HideGizmoClipMesh

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 84 · function

```
void ICustomizableObjectInstanceEditor::HideGizmoClipMesh()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-525165"></a>

## ICustomizableObjectInstanceEditor::ShowGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 88 · function

```
void ICustomizableObjectInstanceEditor::ShowGizmoLight(ULightComponent & SelectedLight)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-525166"></a>

## ICustomizableObjectInstanceEditor::HideGizmoLight

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 92 · function

```
void ICustomizableObjectInstanceEditor::HideGizmoLight()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-525167"></a>

## ICustomizableObjectInstanceEditor::GetEditorProperties

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 95 · prototype

```
UCustomizableObjectEditorProperties * ICustomizableObjectInstanceEditor::GetEditorProperties()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525168"></a>

## ICustomizableObjectInstanceEditor::GetAdvancedPreviewSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 97 · prototype

```
TSharedPtr<SCustomizableObjectEditorAdvancedPreviewSettings> ICustomizableObjectInstanceEditor::GetAdvancedPreviewSettings()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525169"></a>

## ICustomizableObjectInstanceEditor::ShowLightingSettings

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 99 · prototype

```
bool ICustomizableObjectInstanceEditor::ShowLightingSettings()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525170"></a>

## ICustomizableObjectInstanceEditor::ShowProfileManagementOptions

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 101 · prototype

```
bool ICustomizableObjectInstanceEditor::ShowProfileManagementOptions()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525171"></a>

## ICustomizableObjectInstanceEditor::GetObjectBeingEdited

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 103 · prototype

```
const UObject * ICustomizableObjectInstanceEditor::GetObjectBeingEdited()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525172"></a>

## ICustomizableObjectInstanceEditor::GetEditorModeTools

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectInstanceEditor.h, строка 108 · function

```
FEditorModeTools * ICustomizableObjectInstanceEditor::GetEditorModeTools()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 108–108

```
108 Возвращает nullptr
```

<a id="sym-525173"></a>

## ICustomizableObjectPopulationModule::Get

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectPopulationModule.h, строка 22 · function

```
ICustomizableObjectPopulationModule & ICustomizableObjectPopulationModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked< ICustomizableObjectPopulationModule >("CustomizableObjectPopulation")
```

<a id="sym-525174"></a>

## ICustomizableObjectPopulationModule::IsAvailable

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectPopulationModule.h, строка 32 · function

```
bool ICustomizableObjectPopulationModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("CustomizableObjectPopulation")
```

<a id="sym-525175"></a>

## ICustomizableObjectPopulationModule::GetPluginVersion

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectPopulationModule.h, строка 38 · prototype

```
FString ICustomizableObjectPopulationModule::GetPluginVersion() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525176"></a>

## ICustomizableObjectPopulationModule::RecompilePopulations

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/ICustomizableObjectPopulationModule.h, строка 41 · function

```
void ICustomizableObjectPopulationModule::RecompilePopulations(UCustomizableObject * Object)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-525177"></a>

## UCustomizableObjectNodePinData::UCustomizableObjectNodePinData

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 90 · prototype

```
UCustomizableObjectNodePinData::UCustomizableObjectNodePinData()
```

[Разбор связанной реализации](symbols-0522.md#sym-521650)

<a id="sym-525178"></a>

## UCustomizableObjectNodePinData::operator ==

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 93 · prototype

```
bool UCustomizableObjectNodePinData::operator ==(const UCustomizableObjectNodePinData & Other) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521651)

Комментарий исходника

```
False if inherited types are different.
```

<a id="sym-525179"></a>

## UCustomizableObjectNodePinData::operator !=

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 95 · prototype

```
bool UCustomizableObjectNodePinData::operator !=(const UCustomizableObjectNodePinData & Other) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521652)

<a id="sym-525180"></a>

## UCustomizableObjectNodePinData::Copy

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 98 · function

```
void UCustomizableObjectNodePinData::Copy(const UCustomizableObjectNodePinData & Other)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-525181"></a>

## UCustomizableObjectNodePinData::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 102 · function

```
void UCustomizableObjectNodePinData::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-525182"></a>

## UCustomizableObjectNodePinData::Equals

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 106 · prototype

```
bool UCustomizableObjectNodePinData::Equals(const UCustomizableObjectNodePinData & Other) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521653)

Комментарий исходника

```
Virtual function used to perform comparision between different UCustomizableObjectNodePinData inherited types.
```

<a id="sym-525183"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 109 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPostEditChangePropertyDelegate,UObject *,FPropertyChangedEvent &)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostEditChangePropertyDelegate,UObject *,FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-525184"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 111 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPostReconstructNodeDelegate)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostReconstructNodeDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-525185"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 113 · prototype

```
DECLARE_MULTICAST_DELEGATE(FNodeConnectionListChangedDelegate)
```

Явное объявление · строки 113–113

```
Объявляет многоадресный делегат. Аргументы объявления — (FNodeConnectionListChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-525186"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 115 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPinConnectionListChangedDelegate,UEdGraphPin *)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FPinConnectionListChangedDelegate,UEdGraphPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-525187"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 117 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPostEditablePinNameChangedDelegate,const UEdGraphPin &,const FText NewContent)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostEditablePinNameChangedDelegate,const UEdGraphPin &,const FText NewContent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-525188"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 119 · prototype

```
DECLARE_MULTICAST_DELEGATE(FDestroyNodeDelegate)
```

Явное объявление · строки 119–119

```
Объявляет многоадресный делегат. Аргументы объявления — (FDestroyNodeDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-525189"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 122 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FRemapPinsDelegate,const FRemapPinsDelegateParameter &)
```

Явное объявление · строки 122–122

```
Объявляет многоадресный делегат. Аргументы объявления — (FRemapPinsDelegate,const FRemapPinsDelegateParameter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-525190"></a>

## UCustomizableObjectNode::Serialize

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 141 · prototype

```
UE_API void UCustomizableObjectNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0522.md#sym-521654)

Комментарий исходника

```
UObject interface
```

<a id="sym-525191"></a>

## UCustomizableObjectNode::PostLoad

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 142 · prototype

```
UE_API void UCustomizableObjectNode::PostLoad()
```

[Разбор связанной реализации](symbols-0522.md#sym-521655)

<a id="sym-525192"></a>

## UCustomizableObjectNode::AutowireNewNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 145 · prototype

```
UE_API void UCustomizableObjectNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521621)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-525193"></a>

## UCustomizableObjectNode::NodeConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 146 · prototype

```
UE_API void UCustomizableObjectNode::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-0522.md#sym-521622)

<a id="sym-525194"></a>

## UCustomizableObjectNode::PinConnectionListChanged

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 147 · prototype

```
UE_API void UCustomizableObjectNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521623)

<a id="sym-525195"></a>

## UCustomizableObjectNode::DestroyNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 148 · prototype

```
UE_API void UCustomizableObjectNode::DestroyNode()
```

[Разбор связанной реализации](symbols-0522.md#sym-521618)

<a id="sym-525196"></a>

## UCustomizableObjectNode::CreateVisualWidget

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 149 · prototype

```
UE_API TSharedPtr<SGraphNode> UCustomizableObjectNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0522.md#sym-521619)

<a id="sym-525197"></a>

## UCustomizableObjectNode::GetCanRenameNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 150 · prototype

```
UE_API bool UCustomizableObjectNode::GetCanRenameNode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521620)

<a id="sym-525198"></a>

## UCustomizableObjectNode::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 153 · prototype

```
UE_API void UCustomizableObjectNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0522.md#sym-521615)

Комментарий исходника

```
Allocates the default pins using the empty remap pins action. Usually called from CreateNode.
```

<a id="sym-525199"></a>

## UCustomizableObjectNode::ReconstructNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 156 · prototype

```
UE_API void UCustomizableObjectNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0522.md#sym-521616)

Комментарий исходника

```
Reconstructs the node using its default remap pins action.
```

<a id="sym-525200"></a>

## UCustomizableObjectNode::PostInitProperties

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 157 · prototype

```
UE_API void UCustomizableObjectNode::PostInitProperties()
```

[Разбор связанной реализации](symbols-0522.md#sym-521624)

<a id="sym-525201"></a>

## UCustomizableObjectNode::BeginConstruct

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 161 · function

```
void UCustomizableObjectNode::BeginConstruct()
```

Границы Ctags · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-525202"></a>

## UCustomizableObjectNode::BackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 165 · prototype

```
UE_API void UCustomizableObjectNode::BackwardsCompatibleFixup(int32 CustomizableObjectCustomVersion)
```

[Разбор связанной реализации](symbols-0522.md#sym-521625)

Комментарий исходника

```
Add backwards compatible code here.
When called, it is guaranteed that all nodes in this graph will have executed the PostLoad function.
```

<a id="sym-525203"></a>

## UCustomizableObjectNode::FixupReconstructPins

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 173 · prototype

```
UE_API void UCustomizableObjectNode::FixupReconstructPins(UCustomizableObjectNodeRemapPins * RemapPinsAction,TFunction<void (UCustomizableObjectNode *,UCustomizableObjectNodeRemapPins *)> AllocateDefaultPins)
```

[Разбор связанной реализации](symbols-0522.md#sym-521617)

Комментарий исходника

```
Reconstructs the node pins using the provided AllocateDefaultPins function.
Safe to call in BackwardsCompatibleFixup.
Notice that this function will not call the node AllocateDefaultPins function nor the ReconstructNode overrides.

Since this function is used BackwardsCompatibleFixup, it should not have major changes (or they will break existing fixups).
If changes are needed, duplicate this function so old fixups remain unchanged.
```

<a id="sym-525204"></a>

## UCustomizableObjectNode::PostBackwardsCompatibleFixup

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 178 · function

```
void UCustomizableObjectNode::PostBackwardsCompatibleFixup()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-525205"></a>

## UCustomizableObjectNode::CustomRemovePin

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 182 · prototype

```
UE_API bool UCustomizableObjectNode::CustomRemovePin(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521611)

Комментарий исходника

```
Virtual implementation of RemovePin. Allows to do work before removing a pin.
Use this function instead of RemovePin. RemovePin does not remove possible attached PinData.
```

<a id="sym-525206"></a>

## UCustomizableObjectNode::ShouldAddToContextMenu

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 190 · prototype

```
UE_API bool UCustomizableObjectNode::ShouldAddToContextMenu(FText & OutCategory) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521612)

Комментарий исходника

```
Subclasses should override this to return true and set OutCategory if this node should be
auto-added to the right-click context menu in the graph editor.

Some nodes are added manually in the graph editor code and don't need to do this.
```

<a id="sym-525207"></a>

## UCustomizableObjectNode::IsNodeOutDatedAndNeedsRefresh

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 192 · function

```
bool UCustomizableObjectNode::IsNodeOutDatedAndNeedsRefresh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-525208"></a>

## UCustomizableObjectNode::GetRefreshMessage

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 193 · function

```
FString UCustomizableObjectNode::GetRefreshMessage() const
```

AST · строки 193–193

```
193 Возвращает "Refresh Node."
```

<a id="sym-525209"></a>

## UCustomizableObjectNode::SetRefreshNodeWarning

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 194 · prototype

```
UE_API void UCustomizableObjectNode::SetRefreshNodeWarning()
```

[Разбор связанной реализации](symbols-0522.md#sym-521613)

<a id="sym-525210"></a>

## UCustomizableObjectNode::RemoveWarnings

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 195 · prototype

```
UE_API void UCustomizableObjectNode::RemoveWarnings()
```

[Разбор связанной реализации](symbols-0522.md#sym-521614)

<a id="sym-525211"></a>

## UCustomizableObjectNode::UpdateReferencedNodeId

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 198 · function

```
void UCustomizableObjectNode::UpdateReferencedNodeId(const FGuid & NewGuid)
```

Границы Ctags · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-525212"></a>

## UCustomizableObjectNode::GetGraphEditor

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 200 · prototype

```
UE_API TSharedPtr<FCustomizableObjectGraphEditorToolkit> UCustomizableObjectNode::GetGraphEditor() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521610)

<a id="sym-525213"></a>

## UCustomizableObjectNode::ProvidesCustomPinRelevancyTest

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 202 · function

```
bool UCustomizableObjectNode::ProvidesCustomPinRelevancyTest() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-525214"></a>

## UCustomizableObjectNode::IsPinRelevant

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 203 · function

```
bool UCustomizableObjectNode::IsPinRelevant(const UEdGraphPin *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–203

```
203 Возвращает true
```

<a id="sym-525215"></a>

## UCustomizableObjectNode::CanConnect

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 219 · prototype

```
UE_API bool UCustomizableObjectNode::CanConnect(const UEdGraphPin * InOwnedInputPin,const UEdGraphPin * InOutputPin,bool & bOutIsOtherNodeBlocklisted,bool & bOutArePinsCompatible) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521628)

Комментарий исходника

```
Check if two pins can be connected.

@param	InOwnedInputPin	Input pin which belongs to this node.
@param	InOutputPin		Output pin which belongs to another node. If the node connects to iself, it could belong to this node.
@param	bOutIsOtherNodeBlocklisted		Is the other node of a type we are not allowed to connect?
@param	bOutArePinsCompatible		Does InOutputPin pin share the same type as the InOwnedInputPin?
@return	True if the pin types match and if the other node is not one of the Blocklisted types.
```

<a id="sym-525216"></a>

## UCustomizableObjectNode::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 222 · prototype

```
UE_API bool UCustomizableObjectNode::IsAffectedByLOD() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521629)

Комментарий исходника

```
Used during compilation process to cache the node for all LODs, or generate it specifically for each of them.
```

<a id="sym-525217"></a>

## UCustomizableObjectNode::GetEnableTags

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 225 · prototype

```
UE_API TArray<FString> UCustomizableObjectNode::GetEnableTags(TArray<const UCustomizableObjectNodeMacroInstance * > * MacroContext=nullptr)
```

[Разбор связанной реализации](symbols-0522.md#sym-521630)

Комментарий исходника

```
Return an array of tags that this node will enable and apply to its data. This tags can come from the node details or string nodes linked to the "Enable tags" pin.
```

<a id="sym-525218"></a>

## UCustomizableObjectNode::GetEnableTagsArray

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 228 · prototype

```
UE_API TArray<FString> * UCustomizableObjectNode::GetEnableTagsArray()
```

[Разбор связанной реализации](symbols-0522.md#sym-521631)

Комментарий исходника

```
Return an array with all tags defined in the node's details panel. Null if none, or of it doesn't apply.
```

<a id="sym-525219"></a>

## UCustomizableObjectNode::GetInternalTag

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 234 · prototype

```
UE_API FString UCustomizableObjectNode::GetInternalTag() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521632)

Комментарий исходника

```
Return the unique internal tag that can identify this node across all objects.
Internal tags are automatically added to some nodes that can be then referred to from other nodes.
They are usually shown differently in the UI, to represent them as tags that will be defined in a single node.
```

<a id="sym-525220"></a>

## UCustomizableObjectNode::GetInternalTagNodeId

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 237 · prototype

```
UE_API FGuid UCustomizableObjectNode::GetInternalTagNodeId(const FString & Tag)
```

[Разбор связанной реализации](symbols-0522.md#sym-521633)

Комментарий исходника

```
Return a valid GUID if a tag represents an internal tag.
```

<a id="sym-525221"></a>

## UCustomizableObjectNode::IsInternalTag

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 238 · prototype

```
UE_API bool UCustomizableObjectNode::IsInternalTag(const FString & Tag)
```

[Разбор связанной реализации](symbols-0522.md#sym-521634)

<a id="sym-525222"></a>

## UCustomizableObjectNode::FindNodeForInternalTag

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 241 · prototype

```
UE_API bool UCustomizableObjectNode::FindNodeForInternalTag(const FString & Tag,UCustomizableObjectNode * & OutNode,UCustomizableObject * & OutObject)
```

[Разбор связанной реализации](symbols-0522.md#sym-521635)

Комментарий исходника

```
Find the object and node that a given tag refers to, if it belongs to the same CO hierarchy that this node.
```

<a id="sym-525223"></a>

## UCustomizableObjectNode::GetInternalTagDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 244 · prototype

```
UE_API FString UCustomizableObjectNode::GetInternalTagDisplayName()
```

[Разбор связанной реализации](symbols-0522.md#sym-521636)

Комментарий исходника

```
Return a non-unique, non-persistent UI-ready text to represent the interna tag of this node. It includes some node information for the user to identify the tag.
```

<a id="sym-525224"></a>

## UCustomizableObjectNode::GetTagDisplayName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 249 · prototype

```
UE_API FString UCustomizableObjectNode::GetTagDisplayName(const FString & Tag)
```

[Разбор связанной реализации](symbols-0522.md#sym-521637)

Комментарий исходника

```
Return a UI-ready text to represent the given tag. For most cases this is just the tag, but if it is an internal tag
of any node related to this one (in the same CO hierarchy) a more descriptive (non-persitent) name is build with node information.
```

<a id="sym-525225"></a>

## UCustomizableObjectNode::GetCustomizableObjectGraph

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 252 · prototype

```
UE_API class UCustomizableObjectGraph * UCustomizableObjectNode::GetCustomizableObjectGraph() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521604)

Комментарий исходника

```
Get the CustomizableObject graph that owns this node
```

<a id="sym-525226"></a>

## UCustomizableObjectNode::IsSingleOutputNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 255 · prototype

```
UE_API bool UCustomizableObjectNode::IsSingleOutputNode() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521605)

Комментарий исходника

```
If returns true, only a single link can go out of every output pin. False by default.
```

<a id="sym-525227"></a>

## UCustomizableObjectNode::CustomCreatePin

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 258 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNode::CustomCreatePin(EEdGraphPinDirection Direction,const FName & Category,UCustomizableObjectNodePinData * PinData=nullptr)
```

[Разбор связанной реализации](symbols-0522.md#sym-521606)

Комментарий исходника

```
Wrapper of the pin creation method. Will use the PinName and PinFriendlyName returned by the "UEdGraphSchema_CustomizableObject"
```

<a id="sym-525228"></a>

## UCustomizableObjectNode::CustomCreatePin

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 261 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNode::CustomCreatePin(EEdGraphPinDirection Direction,const FName & Category,const FName & Name,const FText & FriendlyName,UCustomizableObjectNodePinData * PinData=nullptr)
```

[Разбор связанной реализации](symbols-0522.md#sym-521607)

Комментарий исходника

```
Wrapper of the pin creation method, to cope with multiple Unreal Engine versions
```

<a id="sym-525229"></a>

## UCustomizableObjectNode::AddAttachedErrorData

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 263 · function

```
void UCustomizableObjectNode::AddAttachedErrorData(const FAttachedErrorDataView &)
```

Границы Ctags · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-525230"></a>

## UCustomizableObjectNode::ResetAttachedErrorData

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 264 · function

```
void UCustomizableObjectNode::ResetAttachedErrorData()
```

Границы Ctags · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-525231"></a>

## UCustomizableObjectNode::ShouldBreakExistingConnections

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 271 · prototype

```
UE_API bool UCustomizableObjectNode::ShouldBreakExistingConnections(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521608)

Комментарий исходника

```
When creating a new connection, break all previous connections. This method can be overridden.

@return false by default.
```

<a id="sym-525232"></a>

## UCustomizableObjectNode::PostEditChangeProperty

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 273 · prototype

```
UE_API void UCustomizableObjectNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0522.md#sym-521609)

<a id="sym-525233"></a>

## UCustomizableObjectNode::BeginPostDuplicate

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 276 · function

```
void UCustomizableObjectNode::BeginPostDuplicate(bool bDuplicateForPIE)
```

Границы Ctags · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-525234"></a>

## UCustomizableObjectNode::GetAllNonOrphanPins

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 279 · prototype

```
UE_API TArray<UEdGraphPin * > UCustomizableObjectNode::GetAllNonOrphanPins() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521649)

Комментарий исходника

```
Gets all non orphan pins this node owns.
```

<a id="sym-525235"></a>

## UCustomizableObjectNode::GetAllOrphanPins

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 282 · prototype

```
UE_API TArray<UEdGraphPin * > UCustomizableObjectNode::GetAllOrphanPins() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521648)

Комментарий исходника

```
Gets all orphan pins this node owns.
```

<a id="sym-525236"></a>

## UCustomizableObjectNode::ReconstructNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 289 · prototype

```
UE_API void UCustomizableObjectNode::ReconstructNode(UCustomizableObjectNodeRemapPins * RemapPinsMode)
```

[Разбор связанной реализации](symbols-0522.md#sym-521626)

Комментарий исходника

```
Specialization of ReconstructNode UEdGraphNode function.

@param RemapPinsMode pointer to a remap pins action. Remap pins action which will be used once the node has been reconstructed. Can be null.
```

<a id="sym-525237"></a>

## UCustomizableObjectNode::SetPinHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 292 · prototype

```
UE_API void UCustomizableObjectNode::SetPinHidden(UEdGraphPin & InPin,bool bHidden)
```

[Разбор связанной реализации](symbols-0522.md#sym-521656)

Комментарий исходника

```
Set a pin to be hidden or not.
```

<a id="sym-525238"></a>

## UCustomizableObjectNode::SetPinHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 298 · prototype

```
UE_API void UCustomizableObjectNode::SetPinHidden(const TArray<UEdGraphPin * > & Pins,bool bHidden)
```

[Разбор связанной реализации](symbols-0522.md#sym-521657)

Комментарий исходника

```
Set an array of pins to be hidden or not. 

@param Pins Input pins. All pins must be non null.
```

<a id="sym-525239"></a>

## UCustomizableObjectNode::CanPinBeHidden

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 301 · prototype

```
UE_API bool UCustomizableObjectNode::CanPinBeHidden(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521658)

Комментарий исходника

```
Return true if a pin can be hidden.
```

<a id="sym-525240"></a>

## UCustomizableObjectNode::CanRenamePin

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 304 · prototype

```
UE_API bool UCustomizableObjectNode::CanRenamePin(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521659)

Комментарий исходника

```
Determines if a pin can be renamed or not which determines if the pin will spawn with a TextBox slate at the side of the pin.
```

<a id="sym-525241"></a>

## UCustomizableObjectNode::GetEditablePinNameVisibilityPolicy

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 307 · prototype

```
UE_API EEditablePinNameBoxVisibilityPolicy UCustomizableObjectNode::GetEditablePinNameVisibilityPolicy(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521660)

Комментарий исходника

```
Determines the policy to use when drawing the pin slate.
```

<a id="sym-525242"></a>

## UCustomizableObjectNode::ShouldPinViewerShowPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 310 · prototype

```
UE_API bool UCustomizableObjectNode::ShouldPinViewerShowPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521661)

Комментарий исходника

```
Determines if the Pin Viewer is allowed to include the Pin Editable Name as part of the PinName string shown.
```

<a id="sym-525243"></a>

## UCustomizableObjectNode::GetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 312 · prototype

```
UE_API FText UCustomizableObjectNode::GetPinEditableName(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521662)

<a id="sym-525244"></a>

## UCustomizableObjectNode::SetPinEditableName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 314 · prototype

```
UE_API void UCustomizableObjectNode::SetPinEditableName(const UEdGraphPin & Pin,const FText & Value)
```

[Разбор связанной реализации](symbols-0522.md#sym-521663)

<a id="sym-525245"></a>

## UCustomizableObjectNode::GetPinColor

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 316 · prototype

```
UE_API FLinearColor UCustomizableObjectNode::GetPinColor(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521664)

<a id="sym-525246"></a>

## UCustomizableObjectNode::HasPinViewer

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 319 · prototype

```
UE_API bool UCustomizableObjectNode::HasPinViewer() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521665)

Комментарий исходника

```
@return true if the details should spawn a Pin Viewer.
```

<a id="sym-525247"></a>

## UCustomizableObjectNode::GetAddPinButtonNodeSide

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 322 · prototype

```
UE_API EAddPinNodeButtonLocation UCustomizableObjectNode::GetAddPinButtonNodeSide() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521666)

Комментарий исходника

```
Determines to which side the "Add Pin" button should be added to
```

<a id="sym-525248"></a>

## UCustomizableObjectNode::AddPinFromUI

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 328 · prototype

```
UE_API void UCustomizableObjectNode::AddPinFromUI()
```

[Разбор связанной реализации](symbols-0522.md#sym-521667)

Комментарий исходника

```
Will request the generation of a new pin and, if successful, will notify the graph of the change.
@note Method called when the Add Pins button is pressed.
```

<a id="sym-525249"></a>

## UCustomizableObjectNode::CanPinBeRemoved

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 335 · prototype

```
UE_API bool UCustomizableObjectNode::CanPinBeRemoved(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521668)

Комментарий исходника

```
Determines if a pin of this node can or can not be removed.
Override this method to handle the removal of your node pins.
@return True if the pin can be removed, false otherwise.
```

<a id="sym-525250"></a>

## UCustomizableObjectNode::CustomizePinDetails

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 338 · prototype

```
UE_API TSharedPtr<IDetailsView> UCustomizableObjectNode::CustomizePinDetails(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521669)

Комментарий исходника

```
Returns pin custom details. Override if required.
```

<a id="sym-525251"></a>

## UCustomizableObjectNode::GetPin

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 341 · prototype

```
UE_API UEdGraphPin * UCustomizableObjectNode::GetPin(const UCustomizableObjectNodePinData & PinData)
```

[Разбор связанной реализации](symbols-0522.md#sym-521670)

Комментарий исходника

```
Given the pin data, returns its associated pin.
```

<a id="sym-525252"></a>

## UCustomizableObjectNode::GetPinData

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 344 · prototype

```
UE_API UCustomizableObjectNodePinData * UCustomizableObjectNode::GetPinData(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521671)

Комментарий исходника

```
See GetPinData(const FEdGraphPinReference&).
```

<a id="sym-525253"></a>

## UCustomizableObjectNode::GetPinData

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 350 · function

```
T & UCustomizableObjectNode::GetPinData(const UEdGraphPin & Pin) const
```

Границы Ctags · строки 350–353

```
352 Возвращает *CastChecked<T>(PinsDataId[Pin.PinId])
```

<a id="sym-525254"></a>

## UCustomizableObjectNode::IsNodeSupportedInMacros

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 356 · prototype

```
UE_API bool UCustomizableObjectNode::IsNodeSupportedInMacros() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521672)

Комментарий исходника

```
Returns true if this node can be added to a COMacro Graph
```

<a id="sym-525255"></a>

## UCustomizableObjectNode::IsInMacro

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 359 · prototype

```
UE_API bool UCustomizableObjectNode::IsInMacro() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521673)

Комментарий исходника

```
Returns true if this node is inside a Macro Graph
```

<a id="sym-525256"></a>

## UCustomizableObjectNode::GetAllowedPinViewerCreationTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 362 · prototype

```
UE_API TArray<FName> UCustomizableObjectNode::GetAllowedPinViewerCreationTypes() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521674)

Комментарий исходника

```
Returns an array with all the PC_Types that can be created from the pin viewer
```

<a id="sym-525257"></a>

## UCustomizableObjectNode::GetPinAllowedTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 369 · prototype

```
UE_API TArray<FName> UCustomizableObjectNode::GetPinAllowedTypes(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521675)

Комментарий исходника

```
Get the types the provided pin can changed to. 
@param Pin The pin you whant to know the types it can be changed to. 
@return A list of pin category names.
```

<a id="sym-525258"></a>

## UCustomizableObjectNode::GetPinAllowedSubTypes

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 371 · prototype

```
UE_API TArray<FName> UCustomizableObjectNode::GetPinAllowedSubTypes(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0522.md#sym-521676)

<a id="sym-525259"></a>

## UCustomizableObjectNode::IsCompatibleWithGraph

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 373 · prototype

```
UE_API bool UCustomizableObjectNode::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

Реализация для этой записи пока не установлена.

<a id="sym-525260"></a>

## UCustomizableObjectNode::AllocateDefaultPins

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 397 · function

```
void UCustomizableObjectNode::AllocateDefaultPins(UCustomizableObjectNodeRemapPins * RemapPins)
```

AST · строки 397–397

```
397 Пустое тело функции.
```

<a id="sym-525261"></a>

## UCustomizableObjectNode::CreateRemapPinsDefault

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 404 · prototype

```
UE_API UCustomizableObjectNodeRemapPins * UCustomizableObjectNode::CreateRemapPinsDefault() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521638)

Комментарий исходника

```
Creates and returns the node default node remap pins action.

By default all nodes remap by name. Override if a node requires a different default remap pins action.
```

<a id="sym-525262"></a>

## UCustomizableObjectNode::CreateRemapPinsByName

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 411 · prototype

```
UE_API UCustomizableObjectNodeRemapPinsByName * UCustomizableObjectNode::CreateRemapPinsByName() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521639)

Комментарий исходника

```
Creates and returns a remap pins by name action. 

Override a if a node requires an specialized remap pins by name.
```

<a id="sym-525263"></a>

## UCustomizableObjectNode::CreateRemapPinsByPosition

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 418 · prototype

```
UE_API UCustomizableObjectNodeRemapPinsByPosition * UCustomizableObjectNode::CreateRemapPinsByPosition() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521641)

Комментарий исходника

```
Creates and returns a remap pins by position action.

Override a if a node requires an specialized remap pins by position.
```

<a id="sym-525264"></a>

## UCustomizableObjectNode::RemapPin

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 422 · prototype

```
UE_API void UCustomizableObjectNode::RemapPin(UEdGraphPin & NewPin,const UEdGraphPin & OldPin)
```

[Разбор связанной реализации](symbols-0522.md#sym-521640)

Комментарий исходника

```
Allows to perform work when remapping a pin.
Copies pin data from old pin to new pin. Keeps the id of the new pin.
```

<a id="sym-525265"></a>

## UCustomizableObjectNode::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 425 · prototype

```
UE_API void UCustomizableObjectNode::RemapPins(const TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap)
```

[Разбор связанной реализации](symbols-0522.md#sym-521642)

Комментарий исходника

```
Allows to perform work when remapping a pin.
```

<a id="sym-525266"></a>

## UCustomizableObjectNode::RemapPinsData

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 428 · prototype

```
UE_API void UCustomizableObjectNode::RemapPinsData(const TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap)
```

[Разбор связанной реализации](symbols-0522.md#sym-521643)

Комментарий исходника

```
* Allows to perform work when remapping the pin data.
```

<a id="sym-525267"></a>

## UCustomizableObjectNode::AddPinData

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 431 · prototype

```
UE_API void UCustomizableObjectNode::AddPinData(const UEdGraphPin & Pin,UCustomizableObjectNodePinData & PinData)
```

[Разбор связанной реализации](symbols-0522.md#sym-521644)

Комментарий исходника

```
Attach data to a given pin.
```

<a id="sym-525268"></a>

## UCustomizableObjectNode::IsExperimental

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 435 · prototype

```
UE_API bool UCustomizableObjectNode::IsExperimental() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521645)

Комментарий исходника

```
Return true to mark this node as experimental.
```

<a id="sym-525269"></a>

## UCustomizableObjectNode::IsDeprecated

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 438 · prototype

```
UE_API bool UCustomizableObjectNode::IsDeprecated() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521646)

Комментарий исходника

```
Return true to mark this node as deprecated. Deprecated nodes emit a compile-time warning.
```

<a id="sym-525270"></a>

## UCustomizableObjectNode::IsLoaded

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 440 · prototype

```
UE_API bool UCustomizableObjectNode::IsLoaded() const
```

[Разбор связанной реализации](symbols-0522.md#sym-521647)

<a id="sym-525271"></a>

## GetCustomizableObjectExternalNode

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNode.h, строка 463 · function

```
FNodeType * GetCustomizableObjectExternalNode(UCustomizableObject * Object,const FGuid & NodeGuid)
```

AST · строки 463–483

```
465 Объявляет — FNodeType* Result = nullptr;
467 Если (Object && Object->GetPrivate()->GetSource() && NodeGuid.IsValid())
469   Объявляет — TArray<FNodeType*> GroupNodes;
470   Вызывает Object->GetPrivate()->GetSource()->GetNodesOfClass<FNodeType>(GroupNodes)
472   Перебор — for (FNodeType* GroupNode : GroupNodes)
474     Если (NodeGuid == GroupNode->NodeGuid)
476       Записывает в Result значение GroupNode
477       Выходит из ближайшего цикла или switch — break;
482 Возвращает Result
```

<a id="sym-525272"></a>

## UCustomizableObjectNodeExtensionDataConstant::IsAffectedByLOD

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/Nodes/CustomizableObjectNodeExtensionDataConstant.h, строка 20 · function

```
bool UCustomizableObjectNodeExtensionDataConstant::IsAffectedByLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-525273"></a>

## UCustomizableObjectNodeRemapPins::RemapPins

Plugins/Mutable/Source/CustomizableObjectEditor/Public/MuCOE/RemapPins/CustomizableObjectNodeRemapPins.h, строка 35 · function

```
void UCustomizableObjectNodeRemapPins::RemapPins(const UCustomizableObjectNode & Node,const TArray<UEdGraphPin * > & OldPins,const TArray<UEdGraphPin * > & NewPins,TMap<UEdGraphPin *,UEdGraphPin * > & PinsToRemap,TArray<UEdGraphPin * > & PinsToOrphan)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает check(false)
```

<a id="sym-525274"></a>

## miro::initialize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 39 · prototype

```
void miro::initialize()
```

[Разбор связанной реализации](symbols-0527.md#sym-526993)

<a id="sym-525275"></a>

## miro::finalize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 40 · prototype

```
void miro::finalize()
```

[Разбор связанной реализации](symbols-0527.md#sym-526994)

<a id="sym-525276"></a>

## miro::RGB_to_BC1

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 45 · prototype

```
void miro::RGB_to_BC1(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0527.md#sym-526995)

Комментарий исходника

```
! BC1 support
```

<a id="sym-525277"></a>

## miro::RGBA_to_BC1

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 46 · prototype

```
void miro::RGBA_to_BC1(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0527.md#sym-526997)

<a id="sym-525278"></a>

## miro::BC1_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 47 · prototype

```
void miro::BC1_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0527.md#sym-526999)

<a id="sym-525279"></a>

## miro::BC1_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 48 · prototype

```
void miro::BC1_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527001)

<a id="sym-525280"></a>

## miro::RGB_to_BC2

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 51 · prototype

```
void miro::RGB_to_BC2(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527003)

Комментарий исходника

```
! BC2 support
```

<a id="sym-525281"></a>

## miro::RGBA_to_BC2

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 52 · prototype

```
void miro::RGBA_to_BC2(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527005)

<a id="sym-525282"></a>

## miro::BC2_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 53 · prototype

```
void miro::BC2_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527009)

<a id="sym-525283"></a>

## miro::BC2_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 54 · prototype

```
void miro::BC2_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527007)

<a id="sym-525284"></a>

## miro::RGB_to_BC3

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 57 · prototype

```
void miro::RGB_to_BC3(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527011)

Комментарий исходника

```
! BC3 support
```

<a id="sym-525285"></a>

## miro::RGBA_to_BC3

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 58 · prototype

```
void miro::RGBA_to_BC3(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527013)

<a id="sym-525286"></a>

## miro::BC3_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 59 · prototype

```
void miro::BC3_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527017)

<a id="sym-525287"></a>

## miro::BC3_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 60 · prototype

```
void miro::BC3_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527015)

<a id="sym-525288"></a>

## miro::BC1_to_BC3

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 61 · prototype

```
void miro::BC1_to_BC3(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527019)

<a id="sym-525289"></a>

## miro::L_to_BC4

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 64 · prototype

```
void miro::L_to_BC4(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527021)

Комментарий исходника

```
! BC4 support
```

<a id="sym-525290"></a>

## miro::BC4_to_L

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 65 · prototype

```
void miro::BC4_to_L(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527023)

<a id="sym-525291"></a>

## miro::BC4_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 66 · prototype

```
void miro::BC4_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527025)

<a id="sym-525292"></a>

## miro::BC4_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 67 · prototype

```
void miro::BC4_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527027)

<a id="sym-525293"></a>

## miro::RGBA_to_BC5

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 70 · prototype

```
void miro::RGBA_to_BC5(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527029)

Комментарий исходника

```
! BC5 support
```

<a id="sym-525294"></a>

## miro::RGB_to_BC5

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 71 · prototype

```
void miro::RGB_to_BC5(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527031)

<a id="sym-525295"></a>

## miro::BC5_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 72 · prototype

```
void miro::BC5_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527033)

<a id="sym-525296"></a>

## miro::BC5_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 73 · prototype

```
void miro::BC5_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527035)

<a id="sym-525297"></a>

## miro::RGBA_to_ASTC4x4RGBAL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 81 · prototype

```
void miro::RGBA_to_ASTC4x4RGBAL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527061)

Комментарий исходника

```
! ASTC 4x4 support
```

<a id="sym-525298"></a>

## miro::RGB_to_ASTC4x4RGBAL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 82 · prototype

```
void miro::RGB_to_ASTC4x4RGBAL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527062)

<a id="sym-525299"></a>

## miro::ASTC4x4RGBAL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 83 · prototype

```
void miro::ASTC4x4RGBAL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527063)

<a id="sym-525300"></a>

## miro::ASTC4x4RGBAL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 84 · prototype

```
void miro::ASTC4x4RGBAL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527064)

<a id="sym-525301"></a>

## miro::RGB_to_ASTC4x4RGBL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 86 · prototype

```
void miro::RGB_to_ASTC4x4RGBL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527065)

<a id="sym-525302"></a>

## miro::RGBA_to_ASTC4x4RGBL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 87 · prototype

```
void miro::RGBA_to_ASTC4x4RGBL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527066)

<a id="sym-525303"></a>

## miro::ASTC4x4RGBL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 88 · prototype

```
void miro::ASTC4x4RGBL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527067)

<a id="sym-525304"></a>

## miro::ASTC4x4RGBL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 89 · prototype

```
void miro::ASTC4x4RGBL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527068)

<a id="sym-525305"></a>

## miro::L_to_ASTC4x4RGBL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 90 · prototype

```
void miro::L_to_ASTC4x4RGBL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527069)

<a id="sym-525306"></a>

## miro::RGB_to_ASTC4x4RGL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 92 · prototype

```
void miro::RGB_to_ASTC4x4RGL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527070)

<a id="sym-525307"></a>

## miro::RGBA_to_ASTC4x4RGL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 93 · prototype

```
void miro::RGBA_to_ASTC4x4RGL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527071)

<a id="sym-525308"></a>

## miro::ASTC4x4RGL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 94 · prototype

```
void miro::ASTC4x4RGL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527072)

<a id="sym-525309"></a>

## miro::ASTC4x4RGL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 95 · prototype

```
void miro::ASTC4x4RGL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527073)

<a id="sym-525310"></a>

## miro::ASTC4x4RGBL_to_ASTC4x4RGBAL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 97 · prototype

```
void miro::ASTC4x4RGBL_to_ASTC4x4RGBAL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527059)

<a id="sym-525311"></a>

## miro::ASTC4x4RGBAL_to_ASTC4x4RGBL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 98 · prototype

```
void miro::ASTC4x4RGBAL_to_ASTC4x4RGBL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527060)

<a id="sym-525312"></a>

## miro::RGBA_to_ASTC6x6RGBAL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 101 · prototype

```
void miro::RGBA_to_ASTC6x6RGBAL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527074)

Комментарий исходника

```
! ASTC 6x6 support
```

<a id="sym-525313"></a>

## miro::RGB_to_ASTC6x6RGBAL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 102 · prototype

```
void miro::RGB_to_ASTC6x6RGBAL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527075)

<a id="sym-525314"></a>

## miro::ASTC6x6RGBAL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 103 · prototype

```
void miro::ASTC6x6RGBAL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527076)

<a id="sym-525315"></a>

## miro::ASTC6x6RGBAL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 104 · prototype

```
void miro::ASTC6x6RGBAL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527077)

<a id="sym-525316"></a>

## miro::RGB_to_ASTC6x6RGBL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 106 · prototype

```
void miro::RGB_to_ASTC6x6RGBL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527078)

<a id="sym-525317"></a>

## miro::RGBA_to_ASTC6x6RGBL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 107 · prototype

```
void miro::RGBA_to_ASTC6x6RGBL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527079)

<a id="sym-525318"></a>

## miro::ASTC6x6RGBL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 108 · prototype

```
void miro::ASTC6x6RGBL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527080)

<a id="sym-525319"></a>

## miro::ASTC6x6RGBL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 109 · prototype

```
void miro::ASTC6x6RGBL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527081)

<a id="sym-525320"></a>

## miro::RGB_to_ASTC6x6RGL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 111 · prototype

```
void miro::RGB_to_ASTC6x6RGL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527082)

<a id="sym-525321"></a>

## miro::RGBA_to_ASTC6x6RGL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 112 · prototype

```
void miro::RGBA_to_ASTC6x6RGL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527083)

<a id="sym-525322"></a>

## miro::ASTC6x6RGL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 113 · prototype

```
void miro::ASTC6x6RGL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527084)

<a id="sym-525323"></a>

## miro::ASTC6x6RGL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 114 · prototype

```
void miro::ASTC6x6RGL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527085)

<a id="sym-525324"></a>

## miro::RGBA_to_ASTC8x8RGBAL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 117 · prototype

```
void miro::RGBA_to_ASTC8x8RGBAL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527086)

Комментарий исходника

```
! ASTC 8x8 support
```

<a id="sym-525325"></a>

## miro::RGB_to_ASTC8x8RGBAL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 118 · prototype

```
void miro::RGB_to_ASTC8x8RGBAL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527087)

<a id="sym-525326"></a>

## miro::ASTC8x8RGBAL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 119 · prototype

```
void miro::ASTC8x8RGBAL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527088)

<a id="sym-525327"></a>

## miro::ASTC8x8RGBAL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 120 · prototype

```
void miro::ASTC8x8RGBAL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527089)

<a id="sym-525328"></a>

## miro::RGB_to_ASTC8x8RGBL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 122 · prototype

```
void miro::RGB_to_ASTC8x8RGBL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527090)

<a id="sym-525329"></a>

## miro::RGBA_to_ASTC8x8RGBL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 123 · prototype

```
void miro::RGBA_to_ASTC8x8RGBL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527091)

<a id="sym-525330"></a>

## miro::ASTC8x8RGBL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 124 · prototype

```
void miro::ASTC8x8RGBL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527092)

<a id="sym-525331"></a>

## miro::ASTC8x8RGBL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 125 · prototype

```
void miro::ASTC8x8RGBL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527093)

<a id="sym-525332"></a>

## miro::RGB_to_ASTC8x8RGL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 127 · prototype

```
void miro::RGB_to_ASTC8x8RGL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527094)

<a id="sym-525333"></a>

## miro::RGBA_to_ASTC8x8RGL

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 128 · prototype

```
void miro::RGBA_to_ASTC8x8RGL(uint32 sx,uint32 sy,const uint8 * From,uint8 * To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527095)

<a id="sym-525334"></a>

## miro::ASTC8x8RGL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 129 · prototype

```
void miro::ASTC8x8RGL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527096)

<a id="sym-525335"></a>

## miro::ASTC8x8RGL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 130 · prototype

```
void miro::ASTC8x8RGL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527097)

<a id="sym-525336"></a>

## miro::ASTC10x10RGBAL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 133 · prototype

```
void miro::ASTC10x10RGBAL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527098)

Комментарий исходника

```
! ASTC 10x10 support
```

<a id="sym-525337"></a>

## miro::ASTC10x10RGBAL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 134 · prototype

```
void miro::ASTC10x10RGBAL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527099)

<a id="sym-525338"></a>

## miro::ASTC10x10RGBL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 135 · prototype

```
void miro::ASTC10x10RGBL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527100)

<a id="sym-525339"></a>

## miro::ASTC10x10RGBL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 136 · prototype

```
void miro::ASTC10x10RGBL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527101)

<a id="sym-525340"></a>

## miro::ASTC10x10RGL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 137 · prototype

```
void miro::ASTC10x10RGL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527102)

<a id="sym-525341"></a>

## miro::ASTC10x10RGL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 138 · prototype

```
void miro::ASTC10x10RGL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527103)

<a id="sym-525342"></a>

## miro::ASTC12x12RGBAL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 141 · prototype

```
void miro::ASTC12x12RGBAL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527104)

Комментарий исходника

```
! ASTC 12x12 support
```

<a id="sym-525343"></a>

## miro::ASTC12x12RGBAL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 142 · prototype

```
void miro::ASTC12x12RGBAL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527105)

<a id="sym-525344"></a>

## miro::ASTC12x12RGBL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 143 · prototype

```
void miro::ASTC12x12RGBL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527106)

<a id="sym-525345"></a>

## miro::ASTC12x12RGBL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 144 · prototype

```
void miro::ASTC12x12RGBL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527107)

<a id="sym-525346"></a>

## miro::ASTC12x12RGL_to_RGB

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 145 · prototype

```
void miro::ASTC12x12RGL_to_RGB(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527108)

<a id="sym-525347"></a>

## miro::ASTC12x12RGL_to_RGBA

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 146 · prototype

```
void miro::ASTC12x12RGL_to_RGBA(uint32 sx,uint32 sy,const uint8 * From,uint8 * To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527109)

<a id="sym-525348"></a>

## miro::SubImageCompression::RGB_To_BC3SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 157 · prototype

```
void miro::SubImageCompression::RGB_To_BC3SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

Реализация для этой записи пока не установлена.

<a id="sym-525349"></a>

## miro::SubImageCompression::RGBA_To_BC3SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 158 · prototype

```
void miro::SubImageCompression::RGBA_To_BC3SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

Реализация для этой записи пока не установлена.

<a id="sym-525350"></a>

## miro::SubImageCompression::RGB_To_BC1SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 160 · prototype

```
void miro::SubImageCompression::RGB_To_BC1SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527110)

<a id="sym-525351"></a>

## miro::SubImageCompression::RGBA_To_BC1SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 161 · prototype

```
void miro::SubImageCompression::RGBA_To_BC1SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527111)

<a id="sym-525352"></a>

## miro::SubImageCompression::RGB_To_BC2SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 163 · prototype

```
void miro::SubImageCompression::RGB_To_BC2SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

Реализация для этой записи пока не установлена.

<a id="sym-525353"></a>

## miro::SubImageCompression::RGBA_To_BC2SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 164 · prototype

```
void miro::SubImageCompression::RGBA_To_BC2SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

Реализация для этой записи пока не установлена.

<a id="sym-525354"></a>

## miro::SubImageCompression::L_To_BC4SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 166 · prototype

```
void miro::SubImageCompression::L_To_BC4SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

Реализация для этой записи пока не установлена.

<a id="sym-525355"></a>

## miro::SubImageCompression::RGB_To_BC5SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 168 · prototype

```
void miro::SubImageCompression::RGB_To_BC5SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

Реализация для этой записи пока не установлена.

<a id="sym-525356"></a>

## miro::SubImageCompression::RGBA_To_BC5SubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 169 · prototype

```
void miro::SubImageCompression::RGBA_To_BC5SubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

Реализация для этой записи пока не установлена.

<a id="sym-525357"></a>

## miro::SubImageCompression::RGBA_To_ASTC4x4RGBALSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 176 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC4x4RGBALSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527126)

Комментарий исходника

```
ASTC 4x4 support
```

<a id="sym-525358"></a>

## miro::SubImageCompression::RGB_To_ASTC4x4RGBALSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 177 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC4x4RGBALSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527127)

<a id="sym-525359"></a>

## miro::SubImageCompression::RGB_To_ASTC4x4RGBLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 179 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC4x4RGBLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527128)

<a id="sym-525360"></a>

## miro::SubImageCompression::RGBA_To_ASTC4x4RGBLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 180 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC4x4RGBLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527129)

<a id="sym-525361"></a>

## miro::SubImageCompression::L_To_ASTC4x4RGBLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 181 · prototype

```
void miro::SubImageCompression::L_To_ASTC4x4RGBLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527130)

<a id="sym-525362"></a>

## miro::SubImageCompression::RGB_To_ASTC4x4RGLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 182 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC4x4RGLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527131)

<a id="sym-525363"></a>

## miro::SubImageCompression::RGBA_To_ASTC4x4RGLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 183 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC4x4RGLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527132)

<a id="sym-525364"></a>

## miro::SubImageCompression::RGBA_To_ASTC6x6RGBALSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 186 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC6x6RGBALSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527133)

Комментарий исходника

```
ASTC 6x6 support
```

<a id="sym-525365"></a>

## miro::SubImageCompression::RGB_To_ASTC6x6RGBALSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 187 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC6x6RGBALSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527134)

<a id="sym-525366"></a>

## miro::SubImageCompression::RGB_To_ASTC6x6RGBLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 188 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC6x6RGBLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527135)

<a id="sym-525367"></a>

## miro::SubImageCompression::RGBA_To_ASTC6x6RGBLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 189 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC6x6RGBLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527136)

<a id="sym-525368"></a>

## miro::SubImageCompression::RGB_To_ASTC6x6RGLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 190 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC6x6RGLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527137)

<a id="sym-525369"></a>

## miro::SubImageCompression::RGBA_To_ASTC6x6RGLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 191 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC6x6RGLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527138)

<a id="sym-525370"></a>

## miro::SubImageCompression::RGBA_To_ASTC8x8RGBALSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 194 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC8x8RGBALSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527139)

Комментарий исходника

```
ASTC 8x8 support
```

<a id="sym-525371"></a>

## miro::SubImageCompression::RGB_To_ASTC8x8RGBALSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 195 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC8x8RGBALSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527140)

<a id="sym-525372"></a>

## miro::SubImageCompression::RGB_To_ASTC8x8RGBLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 196 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC8x8RGBLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527141)

<a id="sym-525373"></a>

## miro::SubImageCompression::RGBA_To_ASTC8x8RGBLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 197 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC8x8RGBLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527142)

<a id="sym-525374"></a>

## miro::SubImageCompression::RGB_To_ASTC8x8RGLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 198 · prototype

```
void miro::SubImageCompression::RGB_To_ASTC8x8RGLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527143)

<a id="sym-525375"></a>

## miro::SubImageCompression::RGBA_To_ASTC8x8RGLSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 199 · prototype

```
void miro::SubImageCompression::RGBA_To_ASTC8x8RGLSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To,int32 Quality)
```

[Разбор связанной реализации](symbols-0528.md#sym-527144)

<a id="sym-525376"></a>

## miro::SubImageDecompression::ASTC4x4RGBAL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 211 · prototype

```
void miro::SubImageDecompression::ASTC4x4RGBAL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525377"></a>

## miro::SubImageDecompression::ASTC4x4RGBAL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 212 · prototype

```
void miro::SubImageDecompression::ASTC4x4RGBAL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525378"></a>

## miro::SubImageDecompression::ASTC4x4RGBL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 213 · prototype

```
void miro::SubImageDecompression::ASTC4x4RGBL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525379"></a>

## miro::SubImageDecompression::ASTC4x4RGBL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 214 · prototype

```
void miro::SubImageDecompression::ASTC4x4RGBL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525380"></a>

## miro::SubImageDecompression::ASTC4x4RGL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 215 · prototype

```
void miro::SubImageDecompression::ASTC4x4RGL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525381"></a>

## miro::SubImageDecompression::ASTC4x4RGL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 216 · prototype

```
void miro::SubImageDecompression::ASTC4x4RGL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525382"></a>

## miro::SubImageDecompression::ASTC6x6RGBAL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 218 · prototype

```
void miro::SubImageDecompression::ASTC6x6RGBAL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525383"></a>

## miro::SubImageDecompression::ASTC6x6RGBAL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 219 · prototype

```
void miro::SubImageDecompression::ASTC6x6RGBAL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525384"></a>

## miro::SubImageDecompression::ASTC6x6RGBL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 220 · prototype

```
void miro::SubImageDecompression::ASTC6x6RGBL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525385"></a>

## miro::SubImageDecompression::ASTC6x6RGBL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 221 · prototype

```
void miro::SubImageDecompression::ASTC6x6RGBL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525386"></a>

## miro::SubImageDecompression::ASTC6x6RGL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 222 · prototype

```
void miro::SubImageDecompression::ASTC6x6RGL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525387"></a>

## miro::SubImageDecompression::ASTC6x6RGL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 223 · prototype

```
void miro::SubImageDecompression::ASTC6x6RGL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525388"></a>

## miro::SubImageDecompression::ASTC8x8RGBAL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 225 · prototype

```
void miro::SubImageDecompression::ASTC8x8RGBAL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525389"></a>

## miro::SubImageDecompression::ASTC8x8RGBAL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 226 · prototype

```
void miro::SubImageDecompression::ASTC8x8RGBAL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525390"></a>

## miro::SubImageDecompression::ASTC8x8RGBL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 227 · prototype

```
void miro::SubImageDecompression::ASTC8x8RGBL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525391"></a>

## miro::SubImageDecompression::ASTC8x8RGBL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 228 · prototype

```
void miro::SubImageDecompression::ASTC8x8RGBL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525392"></a>

## miro::SubImageDecompression::ASTC8x8RGL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 229 · prototype

```
void miro::SubImageDecompression::ASTC8x8RGL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525393"></a>

## miro::SubImageDecompression::ASTC8x8RGL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 230 · prototype

```
void miro::SubImageDecompression::ASTC8x8RGL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525394"></a>

## miro::SubImageDecompression::ASTC10x10RGBAL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 232 · prototype

```
void miro::SubImageDecompression::ASTC10x10RGBAL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525395"></a>

## miro::SubImageDecompression::ASTC10x10RGBAL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 233 · prototype

```
void miro::SubImageDecompression::ASTC10x10RGBAL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525396"></a>

## miro::SubImageDecompression::ASTC10x10RGBL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 234 · prototype

```
void miro::SubImageDecompression::ASTC10x10RGBL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525397"></a>

## miro::SubImageDecompression::ASTC10x10RGBL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 235 · prototype

```
void miro::SubImageDecompression::ASTC10x10RGBL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525398"></a>

## miro::SubImageDecompression::ASTC10x10RGL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 236 · prototype

```
void miro::SubImageDecompression::ASTC10x10RGL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525399"></a>

## miro::SubImageDecompression::ASTC10x10RGL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 237 · prototype

```
void miro::SubImageDecompression::ASTC10x10RGL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525400"></a>

## miro::SubImageDecompression::ASTC12x12RGBAL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 239 · prototype

```
void miro::SubImageDecompression::ASTC12x12RGBAL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525401"></a>

## miro::SubImageDecompression::ASTC12x12RGBAL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 240 · prototype

```
void miro::SubImageDecompression::ASTC12x12RGBAL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525402"></a>

## miro::SubImageDecompression::ASTC12x12RGBL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 241 · prototype

```
void miro::SubImageDecompression::ASTC12x12RGBL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525403"></a>

## miro::SubImageDecompression::ASTC12x12RGBL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 242 · prototype

```
void miro::SubImageDecompression::ASTC12x12RGBL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525404"></a>

## miro::SubImageDecompression::ASTC12x12RGL_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 243 · prototype

```
void miro::SubImageDecompression::ASTC12x12RGL_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525405"></a>

## miro::SubImageDecompression::ASTC12x12RGL_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 244 · prototype

```
void miro::SubImageDecompression::ASTC12x12RGL_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

Реализация для этой записи пока не установлена.

<a id="sym-525406"></a>

## miro::SubImageDecompression::BC1_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 250 · prototype

```
void miro::SubImageDecompression::BC1_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527181)

<a id="sym-525407"></a>

## miro::SubImageDecompression::BC1_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 251 · prototype

```
void miro::SubImageDecompression::BC1_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527182)

<a id="sym-525408"></a>

## miro::SubImageDecompression::BC2_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 252 · prototype

```
void miro::SubImageDecompression::BC2_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527183)

<a id="sym-525409"></a>

## miro::SubImageDecompression::BC2_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 253 · prototype

```
void miro::SubImageDecompression::BC2_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527184)

<a id="sym-525410"></a>

## miro::SubImageDecompression::BC3_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 254 · prototype

```
void miro::SubImageDecompression::BC3_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527185)

<a id="sym-525411"></a>

## miro::SubImageDecompression::BC3_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 255 · prototype

```
void miro::SubImageDecompression::BC3_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527186)

<a id="sym-525412"></a>

## miro::SubImageDecompression::BC4_To_LSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 256 · prototype

```
void miro::SubImageDecompression::BC4_To_LSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527187)

<a id="sym-525413"></a>

## miro::SubImageDecompression::BC4_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 257 · prototype

```
void miro::SubImageDecompression::BC4_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527188)

<a id="sym-525414"></a>

## miro::SubImageDecompression::BC4_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 258 · prototype

```
void miro::SubImageDecompression::BC4_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527189)

<a id="sym-525415"></a>

## miro::SubImageDecompression::BC5_To_RGBASubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 259 · prototype

```
void miro::SubImageDecompression::BC5_To_RGBASubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527190)

<a id="sym-525416"></a>

## miro::SubImageDecompression::BC5_To_RGBSubImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/BlockCompression/Miro/Miro.h, строка 260 · prototype

```
void miro::SubImageDecompression::BC5_To_RGBSubImage(FImageSize FromSize,FImageSize ToSize,FImageSize SubSize,const uint8 * RESTRICT From,uint8 * RESTRICT To)
```

[Разбор связанной реализации](symbols-0528.md#sym-527191)

<a id="sym-525417"></a>

## UE::Mutable::Private::FCloth::FCloth

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Cloth.h, строка 20 · prototype

```
UE::Mutable::Private::FCloth::FCloth()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-525418"></a>

## UE::Mutable::Private::FCloth::FCloth

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Cloth.h, строка 22 · prototype

```
UE::Mutable::Private::FCloth::FCloth(const FCloth & Other)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-525419"></a>

## UE::Mutable::Private::FCloth::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Cloth.h, строка 24 · prototype

```
FCloth & UE::Mutable::Private::FCloth::operator =(const FCloth & Other)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525420"></a>

## UE::Mutable::Private::FCloth::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Cloth.h, строка 26 · prototype

```
UE_API bool UE::Mutable::Private::FCloth::operator ==(const FCloth & Other) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527192)

<a id="sym-525421"></a>

## UE::Mutable::Private::FCloth::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Cloth.h, строка 28 · prototype

```
UE_API int32 UE::Mutable::Private::FCloth::GetDataSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527193)

<a id="sym-525422"></a>

## UE::Mutable::Private::FCloth::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Cloth.h, строка 30 · prototype

```
UE_API void UE::Mutable::Private::FCloth::Serialise(FOutputArchive & Ar) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527194)

<a id="sym-525423"></a>

## UE::Mutable::Private::FCloth::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Cloth.h, строка 31 · prototype

```
UE_API void UE::Mutable::Private::FCloth::Unserialise(FInputArchive & Ar)
```

[Разбор связанной реализации](symbols-0528.md#sym-527195)

<a id="sym-525424"></a>

## UE::Mutable::Private::FCloth::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Cloth.h, строка 33 · prototype

```
UE_API bool UE::Mutable::Private::FCloth::IsValid() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527196)

<a id="sym-525425"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::UniqueConstCodeVisitorIterative

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 28 · function

```
UE::Mutable::Private::UniqueConstCodeVisitorIterative::UniqueConstCodeVisitorIterative()
```

AST · строки 28–33

```
31 Вызывает States.Add(STATE())
32 Записывает в CurrentState значение 0
```

<a id="sym-525426"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::~UniqueConstCodeVisitorIterative

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 36 · prototype

```
UE::Mutable::Private::UniqueConstCodeVisitorIterative::~UniqueConstCodeVisitorIterative()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-525427"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::SetDefaultState

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 41 · function

```
void UE::Mutable::Private::UniqueConstCodeVisitorIterative::SetDefaultState(const STATE & State)
```

AST · строки 41–44

```
43 Записывает в States[0] значение State
```

<a id="sym-525428"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::GetDefaultState

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 47 · function

```
const STATE & UE::Mutable::Private::UniqueConstCodeVisitorIterative::GetDefaultState() const
```

Возвращает результат индексирования States значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа States.

Границы Ctags · строки 47–50

```
49 Возвращает States[0]
```

<a id="sym-525429"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::GetCurrentState

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 54 · function

```
STATE UE::Mutable::Private::UniqueConstCodeVisitorIterative::GetCurrentState() const
```

Возвращает результат индексирования States значением CurrentState. Проверка допустимости индекса внутри оператора [] зависит от типа States.

AST · строки 54–57

```
56 Возвращает States[CurrentState]
```

<a id="sym-525430"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::RecurseWithState

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 60 · function

```
void UE::Mutable::Private::UniqueConstCodeVisitorIterative::RecurseWithState(FOperation::ADDRESS Address,const STATE & NewState)
```

AST · строки 60–68

```
62 Объявляет — int32 StateIndex = States.Find(NewState);
63 Если (StateIndex==INDEX_NONE)
65   Записывает в StateIndex значение States.Add(NewState)
67 Вызывает Pending.Emplace( Address, StateIndex )
```

<a id="sym-525431"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::RecurseWithCurrentState

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 71 · function

```
void UE::Mutable::Private::UniqueConstCodeVisitorIterative::RecurseWithCurrentState(FOperation::ADDRESS Address)
```

Передаёт управление Pending.Emplace с аргументами  Address, CurrentState . Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает Pending.Emplace( Address, CurrentState )
```

<a id="sym-525432"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::SetCurrentState

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 77 · function

```
void UE::Mutable::Private::UniqueConstCodeVisitorIterative::SetCurrentState(const STATE & NewState)
```

AST · строки 77–84

```
79 Записывает в CurrentState значение States.Find(NewState)
80 Если (CurrentState ==INDEX_NONE)
82   Записывает в CurrentState значение States.Add(NewState)
```

<a id="sym-525433"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::Traverse

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 87 · function

```
void UE::Mutable::Private::UniqueConstCodeVisitorIterative::Traverse(FOperation::ADDRESS Root,const FProgram & Program)
```

AST · строки 87–93

```
89 Вызывает Pending.Reserve(Program.NumOps)
91 Вызывает Pending.Emplace(Root, 0)
92 Вызывает Recurse(Program)
```

<a id="sym-525434"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::FullTraverse

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 95 · function

```
void UE::Mutable::Private::UniqueConstCodeVisitorIterative::FullTraverse(const FProgram & Program)
```

AST · строки 95–103

```
98 Цикл — for (int32 StateIndex = 0; StateIndex<Program.States.Num(); ++StateIndex)
100   Вызывает Pending.Add(FPending(Program.States[StateIndex].Root, 0))
101   Вызывает Recurse(Program)
```

<a id="sym-525435"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::Visit

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 111 · prototype

```
bool UE::Mutable::Private::UniqueConstCodeVisitorIterative::Visit(FOperation::ADDRESS,const FProgram &)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525436"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::FPending::FPending

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 116 · function

```
UE::Mutable::Private::UniqueConstCodeVisitorIterative::FPending::FPending()
```

AST · строки 116–120

```
118 Записывает в Address значение 0
119 Записывает в StateIndex значение 0
```

<a id="sym-525437"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::FPending::FPending

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 122 · function

```
UE::Mutable::Private::UniqueConstCodeVisitorIterative::FPending::FPending(FOperation::ADDRESS InAddress,int32 InStateIndex)
```

AST · строки 122–126

```
124 Записывает в Address значение InAddress
125 Записывает в StateIndex значение InStateIndex
```

<a id="sym-525438"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::Recurse

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 144 · function

```
void UE::Mutable::Private::UniqueConstCodeVisitorIterative::Recurse(const FProgram & Program)
```

AST · строки 144–177

```
146 Вызывает Visited.Empty()
147 Вызывает Visited.Reserve(Program.NumOps)
149 Цикл с условием — while ( Pending.Num() )
151   Объявляет — FOperation::ADDRESS Address = Pending.Last().Address;
152   Записывает в CurrentState значение Pending.Last().StateIndex
153   Вызывает Pending.Pop()
155   Объявляет — bool bRecurse = false;
157   Объявляет — bool bVisitedInThisState = Visited.FindOrAdd(Address).Contains(CurrentState);
158   Если (!bVisitedInThisState)
160     Вызывает Visited[Address].Add(CurrentState)
163     Записывает в bRecurse значение Visit(Address, Program)
166   Если (bRecurse)
168     Вызывает ForEachReference( Program, Address, [&](FOperation::ADDRESS Ref) { if (Ref) { Pending.Emplace(Ref, CurrentState); } })
```

<a id="sym-525439"></a>

## UE::Mutable::Private::UniqueConstCodeVisitorIterative::Recurse::__anon2d0be85c0102

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 169 · function

```
UE::Mutable::Private::UniqueConstCodeVisitorIterative::Recurse::__anon2d0be85c0102(FOperation::ADDRESS Ref)
```

Лямбда AST · строки 169–174

```
168 Захват лямбды — [&]
170 Если (Ref)
172   Вызывает Pending.Emplace(Ref, CurrentState)
```

<a id="sym-525440"></a>

## UE::Mutable::Private::DiscreteCoveredCodeVisitorBase::DiscreteCoveredCodeVisitorBase

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 199 · function

```
UE::Mutable::Private::DiscreteCoveredCodeVisitorBase::DiscreteCoveredCodeVisitorBase(FSystem * InSystem,const TSharedRef<FLiveInstance> & InLiveInstance)
```

AST · строки 199–206

```
199 Инициализирует — : LiveInstance(InLiveInstance)
201 Записывает в System значение InSystem
202 Записывает в Model значение InLiveInstance->Model
205 Вызывает PARENT::SetDefaultState( STATE() )
```

<a id="sym-525441"></a>

## UE::Mutable::Private::DiscreteCoveredCodeVisitorBase::Run

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 208 · function

```
void UE::Mutable::Private::DiscreteCoveredCodeVisitorBase::Run(FOperation::ADDRESS at)
```

AST · строки 208–213

```
210 Вызывает PARENT::SetDefaultState( STATE() )
212 Вызывает PARENT::Traverse( at, Model->GetProgram() )
```

<a id="sym-525442"></a>

## UE::Mutable::Private::DiscreteCoveredCodeVisitorBase::Visit

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 217 · function

```
bool UE::Mutable::Private::DiscreteCoveredCodeVisitorBase::Visit(FOperation::ADDRESS Address,const FProgram & Program)
```

AST · строки 217–350

```
219 Объявляет — bool bRecurse = true;
221 Объявляет — EOpType Type = Program.GetOpType(Address);
223 Выбор ветви — switch ( Type )
225   Ветка EOpType::NU_CONDITIONAL
226   Ветка EOpType::SC_CONDITIONAL
227   Ветка EOpType::CO_CONDITIONAL
228   Ветка EOpType::IM_CONDITIONAL
229   Ветка EOpType::ME_CONDITIONAL
230   Ветка EOpType::LA_CONDITIONAL
231   Ветка EOpType::IN_CONDITIONAL
232   Ветка EOpType::ED_CONDITIONAL
233   Ветка EOpType::MI_CONDITIONAL
234   Ветка EOpType::SK_CONDITIONAL
235   Ветка EOpType::LD_CONDITIONAL
236   Ветка EOpType::IS_CONDITIONAL
238     Объявляет — FOperation::ConditionalArgs Args = Program.GetOpArgs<FOperation::ConditionalArgs>(Address);
240     Записывает в bRecurse значение false
242     Вызывает PARENT::RecurseWithCurrentState( Args.condition )
245     Объявляет — bool bValue = true;
247     Если (Args.condition)
249       Записывает в bValue значение System->BuildBool(LiveInstance, Args.condition)
252     Если (bValue)
254       Вызывает PARENT::RecurseWithCurrentState( Args.yes )
256     Иначе
258       Вызывает PARENT::RecurseWithCurrentState( Args.no )
260     Выходит из ближайшего цикла или switch — break;
263   Ветка EOpType::NU_SWITCH
264   Ветка EOpType::SC_SWITCH
265   Ветка EOpType::CO_SWITCH
266   Ветка EOpType::IM_SWITCH
267   Ветка EOpType::ME_SWITCH
268   Ветка EOpType::LA_SWITCH
269   Ветка EOpType::IN_SWITCH
270   Ветка EOpType::ED_SWITCH
271   Ветка EOpType::SK_SWITCH
272   Ветка EOpType::LD_SWITCH
273   Ветка EOpType::MI_SWITCH
275     Записывает в bRecurse значение false
277     Объявляет — const uint8* Data = Program.GetOpArgsPointer(Address);
279     Объявляет — FOperation::ADDRESS VarAddress;
280     Вызывает FMemory::Memcpy(&VarAddress, Data, sizeof(FOperation::ADDRESS))
281     Обновляет Data операцией += с sizeof(FOperation::ADDRESS)
283     Если (VarAddress)
285       Объявляет — FOperation::ADDRESS DefAddress;
286       Вызывает FMemory::Memcpy(&DefAddress, Data, sizeof(FOperation::ADDRESS))
287       Обновляет Data операцией += с sizeof(FOperation::ADDRESS)
289       Объявляет — FOperation::FSwitchCaseDescriptor CaseDesc;
290       Вызывает FMemory::Memcpy(&CaseDesc, Data, sizeof(FOperation::FSwitchCaseDescriptor))
291       Обновляет Data операцией += с sizeof(FOperation::FSwitchCaseDescriptor)
293       Вызывает PARENT::RecurseWithCurrentState( VarAddress )
295       Объявляет — int32 Var = System->BuildInt(LiveInstance, VarAddress );
297       Объявляет — FOperation::ADDRESS ValueAt = DefAddress;
299       Если (!CaseDesc.bUseRanges)
301         Цикл — for (uint32 CaseIndex = 0; CaseIndex < CaseDesc.Count; ++CaseIndex)
303           Объявляет — int32 Condition;
304           Вызывает FMemory::Memcpy(&Condition, Data, sizeof(int32))
305           Обновляет Data операцией += с sizeof(int32)
307           Объявляет — FOperation::ADDRESS CaseAt;
308           Вызывает FMemory::Memcpy(&CaseAt, Data, sizeof(FOperation::ADDRESS))
309           Обновляет Data операцией += с sizeof(FOperation::ADDRESS)
311           Если (CaseAt && Var == (int32)Condition)
313             Записывает в ValueAt значение CaseAt
314             Выходит из ближайшего цикла или switch — break;
318       Иначе
320         Цикл — for (uint32 C = 0; C < CaseDesc.Count; ++C)
322           Объявляет — int32 ConditionStart;
323           Вызывает FMemory::Memcpy(&ConditionStart, Data, sizeof(int32))
324           Обновляет Data операцией += с sizeof(int32)
326           Объявляет — uint32 RangeSize;
327           Вызывает FMemory::Memcpy(&RangeSize, Data, sizeof(uint32))
328           Обновляет Data операцией += с sizeof(uint32)
330           Объявляет — FOperation::ADDRESS CaseAt;
331           Вызывает FMemory::Memcpy(&CaseAt, Data, sizeof(FOperation::ADDRESS))
332           Обновляет Data операцией += с sizeof(FOperation::ADDRESS)
334           Если (CaseAt && Var >= ConditionStart && Var < int32(ConditionStart + RangeSize))
336             Записывает в ValueAt значение CaseAt
337             Выходит из ближайшего цикла или switch — break;
342       Вызывает PARENT::RecurseWithCurrentState(ValueAt)
345     Выходит из ближайшего цикла или switch — break;
349 Возвращает bRecurse
```

<a id="sym-525443"></a>

## UE::Mutable::Private::UniqueDiscreteCoveredCodeVisitor::UniqueDiscreteCoveredCodeVisitor

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/CodeVisitor.h, строка 374 · function

```
UE::Mutable::Private::UniqueDiscreteCoveredCodeVisitor::UniqueDiscreteCoveredCodeVisitor(FSystem * InSystem,const TSharedRef<FLiveInstance> & InLiveInstance)
```

AST · строки 374–381

```
379 Инициализирует — : PARENT(InSystem, InLiveInstance)
380 Пустое тело функции.
```

<a id="sym-525444"></a>

## UE::Mutable::Private::ConvertData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ConvertData.h, строка 17 · function

```
void UE::Mutable::Private::ConvertData(int channel,void * pResult,EMeshBufferFormat resultFormat,const void * pSource,EMeshBufferFormat sourceFormat)
```

AST · строки 17–1379

```
24 Выбор ветви — switch ( resultFormat )
26   Ветка EMeshBufferFormat::Float64
28     Объявляет — double* pTypedResult = reinterpret_cast<double*>(pResult);
29     Объявляет — uint8* pByteResult = reinterpret_cast<uint8*>(pResult);
30     Объявляет — const uint8* pByteSource = reinterpret_cast<const uint8*>(pSource);
32     Выбор ветви — switch (sourceFormat)
34       Ветка EMeshBufferFormat::Float64
38         Вызывает memcpy(pByteResult + 8 * channel, pByteSource + 8* channel, 8)
39         Выходит из ближайшего цикла или switch — break;
42       Ветка EMeshBufferFormat::Float32
44         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>(pSource);
45         Записывает в pTypedResult[channel] значение pTypedSource[channel]
46         Выходит из ближайшего цикла или switch — break;
49       Ветка EMeshBufferFormat::Float16
51         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>(pSource);
52         Записывает в pTypedResult[channel] значение pTypedSource[channel]
53         Выходит из ближайшего цикла или switch — break;
56       Ветка EMeshBufferFormat::Int32
58         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>(pSource);
59         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
60         Выходит из ближайшего цикла или switch — break;
63       Ветка EMeshBufferFormat::UInt32
65         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>(pSource);
66         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
67         Выходит из ближайшего цикла или switch — break;
70       Ветка EMeshBufferFormat::Int16
72         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>(pSource);
73         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
74         Выходит из ближайшего цикла или switch — break;
77       Ветка EMeshBufferFormat::UInt16
79         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>(pSource);
80         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
81         Выходит из ближайшего цикла или switch — break;
84       Ветка EMeshBufferFormat::Int8
86         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>(pSource);
87         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
88         Выходит из ближайшего цикла или switch — break;
91       Ветка EMeshBufferFormat::UInt8
93         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>(pSource);
94         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
95         Выходит из ближайшего цикла или switch — break;
98       Ветка EMeshBufferFormat::NInt32
100         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>(pSource);
101         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
102         Обновляет pTypedResult[channel] операцией /= с 65536.0f * 65536.0f / 2.0f
103         Выходит из ближайшего цикла или switch — break;
106       Ветка EMeshBufferFormat::NUInt32
108         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>(pSource);
109         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
110         Обновляет pTypedResult[channel] операцией /= с 65536.0f * 65536.0f - 1.0f
111         Выходит из ближайшего цикла или switch — break;
114       Ветка EMeshBufferFormat::NInt16
116         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>(pSource);
117         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
118         Обновляет pTypedResult[channel] операцией /= с 32768.0f
119         Выходит из ближайшего цикла или switch — break;
122       Ветка EMeshBufferFormat::NUInt16
124         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>(pSource);
125         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
126         Обновляет pTypedResult[channel] операцией /= с 65535.0f
127         Выходит из ближайшего цикла или switch — break;
130       Ветка EMeshBufferFormat::NInt8
132         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>(pSource);
133         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
134         Обновляет pTypedResult[channel] операцией /= с 128.0f
135         Выходит из ближайшего цикла или switch — break;
138       Ветка EMeshBufferFormat::NUInt8
140         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>(pSource);
141         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
142         Обновляет pTypedResult[channel] операцией /= с 255.0f
143         Выходит из ближайшего цикла или switch — break;
146       Ветка EMeshBufferFormat::PackedDir8
147       Ветка EMeshBufferFormat::PackedDir8_W_TangentSign
149         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>(pSource);
150         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
151         Обновляет pTypedResult[channel] операцией /= с 127.5f
152         Обновляет pTypedResult[channel] операцией -= с 1.0f
153         Выходит из ближайшего цикла или switch — break;
156       Ветка EMeshBufferFormat::PackedDirS8
157       Ветка EMeshBufferFormat::PackedDirS8_W_TangentSign
159         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>(pSource);
160         Записывает в pTypedResult[channel] значение (double)(pTypedSource[channel])
161         Обновляет pTypedResult[channel] операцией /= с 127.5f
162         Выходит из ближайшего цикла или switch — break;
165       Ветка default
166         Вызывает checkf(false, TEXT("Conversion not implemented."))
167         Выходит из ближайшего цикла или switch — break;
169     Выходит из ближайшего цикла или switch — break;
172   Ветка EMeshBufferFormat::Float32
174     Объявляет — float* pTypedResult = reinterpret_cast<float*>( pResult );
175     Объявляет — uint8* pByteResult = reinterpret_cast<uint8*>( pResult );
176     Объявляет — const uint8* pByteSource = reinterpret_cast<const uint8*>( pSource );
178     Выбор ветви — switch ( sourceFormat )
180       Ветка EMeshBufferFormat::Float64
182         Объявляет — const double* pTypedSource = reinterpret_cast<const double*>(pSource);
183         Записывает в pTypedResult[channel] значение float(pTypedSource[channel])
184         Выходит из ближайшего цикла или switch — break;
187       Ветка EMeshBufferFormat::Float32
191         Вызывает memcpy(pByteResult + 4 * channel, pByteSource + 4 * channel, 4)
192         Выходит из ближайшего цикла или switch — break;
195       Ветка EMeshBufferFormat::Float16
197         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
198         Записывает в pTypedResult[channel] значение pTypedSource[channel]
199         Выходит из ближайшего цикла или switch — break;
202       Ветка EMeshBufferFormat::Int32
204         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>( pSource );
205         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
206         Выходит из ближайшего цикла или switch — break;
209       Ветка EMeshBufferFormat::UInt32
211         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>( pSource );
212         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
213         Выходит из ближайшего цикла или switch — break;
216       Ветка EMeshBufferFormat::Int16
218         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>( pSource );
219         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
220         Выходит из ближайшего цикла или switch — break;
223       Ветка EMeshBufferFormat::UInt16
225         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>( pSource );
226         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
227         Выходит из ближайшего цикла или switch — break;
230       Ветка EMeshBufferFormat::Int8
232         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
233         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
234         Выходит из ближайшего цикла или switch — break;
237       Ветка EMeshBufferFormat::UInt8
239         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
240         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
241         Выходит из ближайшего цикла или switch — break;
244       Ветка EMeshBufferFormat::NInt32
246         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>( pSource );
247         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
248         Обновляет pTypedResult[channel] операцией /= с 65536.0f*65536.0f/2.0f
249         Выходит из ближайшего цикла или switch — break;
252       Ветка EMeshBufferFormat::NUInt32
254         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>( pSource );
255         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
256         Обновляет pTypedResult[channel] операцией /= с 65536.0f*65536.0f-1.0f
257         Выходит из ближайшего цикла или switch — break;
260       Ветка EMeshBufferFormat::NInt16
262         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>( pSource );
263         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
264         Обновляет pTypedResult[channel] операцией /= с 32768.0f
265         Выходит из ближайшего цикла или switch — break;
268       Ветка EMeshBufferFormat::NUInt16
270         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>( pSource );
271         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
272         Обновляет pTypedResult[channel] операцией /= с 65535.0f
273         Выходит из ближайшего цикла или switch — break;
276       Ветка EMeshBufferFormat::NInt8
278         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
279         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
280         Обновляет pTypedResult[channel] операцией /= с 128.0f
281         Выходит из ближайшего цикла или switch — break;
284       Ветка EMeshBufferFormat::NUInt8
286         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
287         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
288         Обновляет pTypedResult[channel] операцией /= с 255.0f
289         Выходит из ближайшего цикла или switch — break;
292       Ветка EMeshBufferFormat::PackedDir8
293       Ветка EMeshBufferFormat::PackedDir8_W_TangentSign
295         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
296         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
297         Обновляет pTypedResult[channel] операцией /= с 127.5f
298         Обновляет pTypedResult[channel] операцией -= с 1.0f
299         Выходит из ближайшего цикла или switch — break;
302       Ветка EMeshBufferFormat::PackedDirS8
303       Ветка EMeshBufferFormat::PackedDirS8_W_TangentSign
305         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
306         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
307         Обновляет pTypedResult[channel] операцией /= с 127.5f
308         Выходит из ближайшего цикла или switch — break;
311       Ветка default
312         Вызывает checkf( false, TEXT("Conversion not implemented.") )
313         Выходит из ближайшего цикла или switch — break;
315     Выходит из ближайшего цикла или switch — break;
319   Ветка EMeshBufferFormat::Float16
321     Объявляет — FFloat16* pTypedResult = reinterpret_cast<FFloat16*>( pResult );
323     Выбор ветви — switch ( sourceFormat )
325       Ветка EMeshBufferFormat::Float32
327         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
328         Записывает в pTypedResult[channel] значение pTypedSource[channel]
329         Выходит из ближайшего цикла или switch — break;
332       Ветка EMeshBufferFormat::Float16
334         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
335         Записывает в pTypedResult[channel] значение pTypedSource[channel]
336         Выходит из ближайшего цикла или switch — break;
339       Ветка EMeshBufferFormat::UInt32
341         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>( pSource );
342         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
343         Выходит из ближайшего цикла или switch — break;
346       Ветка EMeshBufferFormat::Int32
348         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>( pSource );
349         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
350         Выходит из ближайшего цикла или switch — break;
353       Ветка EMeshBufferFormat::UInt16
355         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>( pSource );
356         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
357         Выходит из ближайшего цикла или switch — break;
360       Ветка EMeshBufferFormat::Int16
362         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>( pSource );
363         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
364         Выходит из ближайшего цикла или switch — break;
367       Ветка EMeshBufferFormat::UInt8
369         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
370         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
371         Выходит из ближайшего цикла или switch — break;
374       Ветка EMeshBufferFormat::Int8
376         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
377         Записывает в pTypedResult[channel] значение (float)(pTypedSource[channel])
378         Выходит из ближайшего цикла или switch — break;
381       Ветка default
382         Вызывает checkf( false, TEXT("Conversion not implemented.") )
383         Выходит из ближайшего цикла или switch — break;
385     Выходит из ближайшего цикла или switch — break;
389   Ветка EMeshBufferFormat::UInt8
391     Объявляет — uint8* pTypedResult = reinterpret_cast<uint8*>( pResult );
393     Выбор ветви — switch ( sourceFormat )
395       Ветка EMeshBufferFormat::Float32
397         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
398         Записывает в pTypedResult[channel] значение (uint8) FMath::Min<uint32>( 0xFF, FMath::Max<uint32>( 0, (uint32)(pTypedSource[channel]) ) )
406         Выходит из ближайшего цикла или switch — break;
409       Ветка EMeshBufferFormat::Float16
411         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
412         Записывает в pTypedResult[channel] значение (uint8) FMath::Min<uint32>( 0xFF, FMath::Max<uint32>( 0, (uint32)float(pTypedSource[channel]) ) )
420         Выходит из ближайшего цикла или switch — break;
423       Ветка EMeshBufferFormat::Int8
425         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
426         Записывает в pTypedResult[channel] значение (uint8)FMath::Max<int8>( 0, pTypedSource[channel] )
427         Выходит из ближайшего цикла или switch — break;
430       Ветка EMeshBufferFormat::UInt8
432         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
433         Записывает в pTypedResult[channel] значение pTypedSource[channel]
434         Выходит из ближайшего цикла или switch — break;
437       Ветка EMeshBufferFormat::Int16
439         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>( pSource );
440         Записывает в pTypedResult[channel] значение (uint8) FMath::Min<int16>( 0xFF, FMath::Max<int16>( 0, pTypedSource[channel] ) )
448         Выходит из ближайшего цикла или switch — break;
451       Ветка EMeshBufferFormat::UInt16
454         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>( pSource );
455         Записывает в pTypedResult[channel] значение (uint8) FMath::Min<uint16>( 0xFF, FMath::Max<uint16>( 0, pTypedSource[channel] ) )
463         Выходит из ближайшего цикла или switch — break;
466       Ветка EMeshBufferFormat::Int32
468         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>( pSource );
469         Записывает в pTypedResult[channel] значение (uint8) FMath::Min<int32>( 0xFF, FMath::Max<int32>( 0, pTypedSource[channel] ) )
477         Выходит из ближайшего цикла или switch — break;
480       Ветка EMeshBufferFormat::UInt32
483         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>( pSource );
484         Записывает в pTypedResult[channel] значение (uint8) FMath::Min<uint32>( 0xFF, FMath::Max<uint32>( 0, pTypedSource[channel] ) )
492         Выходит из ближайшего цикла или switch — break;
495       Ветка EMeshBufferFormat::NUInt8
496       Ветка EMeshBufferFormat::NUInt16
497       Ветка EMeshBufferFormat::NUInt32
498       Ветка EMeshBufferFormat::NInt8
499       Ветка EMeshBufferFormat::NInt16
500       Ветка EMeshBufferFormat::NInt32
501         Записывает в pTypedResult значение 0
502         Выходит из ближайшего цикла или switch — break;
504       Ветка default
505         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
506         Выходит из ближайшего цикла или switch — break;
508     Выходит из ближайшего цикла или switch — break;
511   Ветка EMeshBufferFormat::UInt16
513     Объявляет — uint16* pTypedResult = reinterpret_cast<uint16*>( pResult );
515     Выбор ветви — switch ( sourceFormat )
517       Ветка EMeshBufferFormat::Float32
519         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
520         Записывает в pTypedResult[channel] значение (uint16) FMath::Min<uint32>( 0xFFFF, FMath::Max<uint32>( 0, (uint32)(pTypedSource[channel]) ) )
528         Выходит из ближайшего цикла или switch — break;
531       Ветка EMeshBufferFormat::Float16
533         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
534         Записывает в pTypedResult[channel] значение (uint16) FMath::Min<uint32>( 0xFF, FMath::Max<uint32>( 0, (uint32)float(pTypedSource[channel]) ) )
542         Выходит из ближайшего цикла или switch — break;
545       Ветка EMeshBufferFormat::UInt8
547         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
548         Записывает в pTypedResult[channel] значение pTypedSource[channel]
549         Выходит из ближайшего цикла или switch — break;
552       Ветка EMeshBufferFormat::Int8
554         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
555         Записывает в pTypedResult[channel] значение (uint16)FMath::Max<int8>( 0, pTypedSource[channel] )
556         Выходит из ближайшего цикла или switch — break;
559       Ветка EMeshBufferFormat::UInt16
561         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>( pSource );
562         Записывает в pTypedResult[channel] значение pTypedSource[channel]
563         Выходит из ближайшего цикла или switch — break;
566       Ветка EMeshBufferFormat::Int16
568         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>( pSource );
569         Записывает в pTypedResult[channel] значение (uint16)FMath::Max<int16>( 0, pTypedSource[channel] )
570         Выходит из ближайшего цикла или switch — break;
573       Ветка EMeshBufferFormat::UInt32
576         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>( pSource );
577         Записывает в pTypedResult[channel] значение (uint16) FMath::Min<uint32>( 0xFFFF, FMath::Max<uint32>( 0, pTypedSource[channel] ) )
585         Выходит из ближайшего цикла или switch — break;
588       Ветка EMeshBufferFormat::Int32
591         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>( pSource );
592         Записывает в pTypedResult[channel] значение (uint16) FMath::Min<int32>( 0xFFFF, FMath::Max<int32>( 0, pTypedSource[channel] ) )
600         Выходит из ближайшего цикла или switch — break;
603       Ветка EMeshBufferFormat::NUInt8
604       Ветка EMeshBufferFormat::NUInt16
605       Ветка EMeshBufferFormat::NUInt32
606       Ветка EMeshBufferFormat::NInt8
607       Ветка EMeshBufferFormat::NInt16
608       Ветка EMeshBufferFormat::NInt32
609         Записывает в pTypedResult значение 0
610         Выходит из ближайшего цикла или switch — break;
612       Ветка default
613         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
614         Выходит из ближайшего цикла или switch — break;
616     Выходит из ближайшего цикла или switch — break;
619   Ветка EMeshBufferFormat::UInt32
621     Объявляет — uint32* pTypedResult = reinterpret_cast<uint32*>( pResult );
623     Выбор ветви — switch ( sourceFormat )
625       Ветка EMeshBufferFormat::Float32
627         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
628         Записывает в pTypedResult[channel] значение FMath::Min<uint32>( 0xFFFF, FMath::Max<uint32>( 0, (uint32)(pTypedSource[channel]) ) )
636         Выходит из ближайшего цикла или switch — break;
639       Ветка EMeshBufferFormat::Float16
641         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
642         Записывает в pTypedResult[channel] значение FMath::Min<uint32>( 0xFF, FMath::Max<uint32>( 0, (uint32)float(pTypedSource[channel]) ) )
650         Выходит из ближайшего цикла или switch — break;
653       Ветка EMeshBufferFormat::UInt8
655         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
656         Записывает в pTypedResult[channel] значение pTypedSource[channel]
657         Выходит из ближайшего цикла или switch — break;
660       Ветка EMeshBufferFormat::Int8
662         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
663         Записывает в pTypedResult[channel] значение (uint16)FMath::Max<int8>( 0, pTypedSource[channel] )
664         Выходит из ближайшего цикла или switch — break;
667       Ветка EMeshBufferFormat::UInt16
669         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>( pSource );
670         Записывает в pTypedResult[channel] значение pTypedSource[channel]
671         Выходит из ближайшего цикла или switch — break;
674       Ветка EMeshBufferFormat::Int16
676         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>( pSource );
677         Записывает в pTypedResult[channel] значение (uint16)FMath::Max<int16>( 0, pTypedSource[channel] )
678         Выходит из ближайшего цикла или switch — break;
681       Ветка EMeshBufferFormat::UInt32
683         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>( pSource );
684         Записывает в pTypedResult[channel] значение pTypedSource[channel]
685         Выходит из ближайшего цикла или switch — break;
688       Ветка EMeshBufferFormat::Int32
691         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>( pSource );
692         Записывает в pTypedResult[channel] значение (uint32)FMath::Max<int32>( 0, pTypedSource[channel] )
693         Выходит из ближайшего цикла или switch — break;
696       Ветка EMeshBufferFormat::NUInt8
697       Ветка EMeshBufferFormat::NUInt16
698       Ветка EMeshBufferFormat::NUInt32
699       Ветка EMeshBufferFormat::NInt8
700       Ветка EMeshBufferFormat::NInt16
701       Ветка EMeshBufferFormat::NInt32
702         Записывает в pTypedResult значение 0
703         Выходит из ближайшего цикла или switch — break;
705       Ветка default
706         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
707         Выходит из ближайшего цикла или switch — break;
709     Выходит из ближайшего цикла или switch — break;
712   Ветка EMeshBufferFormat::UInt64
714     Объявляет — uint64* pTypedResult = reinterpret_cast<uint64*>(pResult);
716     Выбор ветви — switch (sourceFormat)
718       Ветка EMeshBufferFormat::UInt8
720         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>(pSource);
721         Записывает в pTypedResult[channel] значение pTypedSource[channel]
722         Выходит из ближайшего цикла или switch — break;
725       Ветка EMeshBufferFormat::UInt16
727         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>(pSource);
728         Записывает в pTypedResult[channel] значение pTypedSource[channel]
729         Выходит из ближайшего цикла или switch — break;
732       Ветка EMeshBufferFormat::UInt32
734         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>(pSource);
735         Записывает в pTypedResult[channel] значение pTypedSource[channel]
736         Выходит из ближайшего цикла или switch — break;
739       Ветка EMeshBufferFormat::UInt64
741         Объявляет — const uint64* pTypedSource = reinterpret_cast<const uint64*>(pSource);
742         Записывает в pTypedResult[channel] значение pTypedSource[channel]
743         Выходит из ближайшего цикла или switch — break;
746       Ветка default
747         Вызывает checkf(false, TEXT("Conversion not implemented."))
748         Выходит из ближайшего цикла или switch — break;
750     Выходит из ближайшего цикла или switch — break;
753   Ветка EMeshBufferFormat::Int8
755     Объявляет — int8* pTypedResult = reinterpret_cast<int8*>( pResult );
757     Выбор ветви — switch ( sourceFormat )
759       Ветка EMeshBufferFormat::Float32
761         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
762         Записывает в pTypedResult[channel] значение (int8) FMath::Min<int32>( 127, FMath::Max<int32>( -128, (int32)(pTypedSource[channel]) ) )
770         Выходит из ближайшего цикла или switch — break;
773       Ветка EMeshBufferFormat::Float16
775         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
776         Записывает в pTypedResult[channel] значение (int8) FMath::Min<int32>( 127, FMath::Max<int32>( -128, (int32)float(pTypedSource[channel]) ) )
784         Выходит из ближайшего цикла или switch — break;
787       Ветка EMeshBufferFormat::Int8
789         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
790         Записывает в pTypedResult[channel] значение pTypedSource[channel]
791         Выходит из ближайшего цикла или switch — break;
794       Ветка EMeshBufferFormat::NUInt8
795       Ветка EMeshBufferFormat::NUInt16
796       Ветка EMeshBufferFormat::NUInt32
797       Ветка EMeshBufferFormat::NInt8
798       Ветка EMeshBufferFormat::NInt16
799       Ветка EMeshBufferFormat::NInt32
800         Записывает в pTypedResult значение 0
801         Выходит из ближайшего цикла или switch — break;
803       Ветка default
804         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
805         Выходит из ближайшего цикла или switch — break;
807     Выходит из ближайшего цикла или switch — break;
810   Ветка EMeshBufferFormat::Int16
812     Объявляет — int16* pTypedResult = reinterpret_cast<int16*>( pResult );
814     Выбор ветви — switch ( sourceFormat )
816       Ветка EMeshBufferFormat::Float32
818         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
819         Записывает в pTypedResult[channel] значение (int16) FMath::Min<int32>( 32767, FMath::Max<int32>( -32768, (int32)(pTypedSource[channel]) ) )
827         Выходит из ближайшего цикла или switch — break;
830       Ветка EMeshBufferFormat::Float16
832         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
833         Записывает в pTypedResult[channel] значение (int16) FMath::Min<int32>( 32767, FMath::Max<int32>( -32768, (int32)float(pTypedSource[channel]) ) )
841         Выходит из ближайшего цикла или switch — break;
844       Ветка EMeshBufferFormat::Int8
846         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
847         Записывает в pTypedResult[channel] значение (int16)pTypedSource[channel]
848         Выходит из ближайшего цикла или switch — break;
851       Ветка EMeshBufferFormat::UInt8
853         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
854         Записывает в pTypedResult[channel] значение (int16)pTypedSource[channel]
855         Выходит из ближайшего цикла или switch — break;
858       Ветка EMeshBufferFormat::UInt16
860         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>( pSource );
861         Записывает в pTypedResult[channel] значение (int16) FMath::Min<int32>( 32767, (int32)pTypedSource[channel] )
865         Выходит из ближайшего цикла или switch — break;
868       Ветка EMeshBufferFormat::Int32
870         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>( pSource );
871         Записывает в pTypedResult[channel] значение (int16) FMath::Min<int32>( 32767, FMath::Max<int32>( -32768, pTypedSource[channel] ) )
879         Выходит из ближайшего цикла или switch — break;
882       Ветка EMeshBufferFormat::UInt32
884         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>( pSource );
885         Записывает в pTypedResult[channel] значение (int16) FMath::Min<int32>( 32767, pTypedSource[channel] )
889         Выходит из ближайшего цикла или switch — break;
892       Ветка EMeshBufferFormat::NUInt8
893       Ветка EMeshBufferFormat::NUInt16
894       Ветка EMeshBufferFormat::NUInt32
895       Ветка EMeshBufferFormat::NInt8
896       Ветка EMeshBufferFormat::NInt16
897       Ветка EMeshBufferFormat::NInt32
898         Записывает в pTypedResult значение 0
899         Выходит из ближайшего цикла или switch — break;
901       Ветка default
902         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
903         Выходит из ближайшего цикла или switch — break;
905     Выходит из ближайшего цикла или switch — break;
908   Ветка EMeshBufferFormat::Int32
910     Объявляет — int32* pTypedResult = reinterpret_cast<int32*>( pResult );
912     Выбор ветви — switch ( sourceFormat )
914       Ветка EMeshBufferFormat::Float32
916         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
917         Записывает в pTypedResult[channel] значение (int32)(pTypedSource[channel])
918         Выходит из ближайшего цикла или switch — break;
921       Ветка EMeshBufferFormat::Float16
923         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
924         Записывает в pTypedResult[channel] значение (int32)float(pTypedSource[channel])
925         Выходит из ближайшего цикла или switch — break;
928       Ветка EMeshBufferFormat::Int8
930         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
931         Записывает в pTypedResult[channel] значение (int32)pTypedSource[channel]
932         Выходит из ближайшего цикла или switch — break;
935       Ветка EMeshBufferFormat::UInt8
937         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
938         Записывает в pTypedResult[channel] значение (int32)pTypedSource[channel]
939         Выходит из ближайшего цикла или switch — break;
942       Ветка EMeshBufferFormat::Int16
944         Объявляет — const int16* pTypedSource = reinterpret_cast<const int16*>( pSource );
945         Записывает в pTypedResult[channel] значение (int32)pTypedSource[channel]
946         Выходит из ближайшего цикла или switch — break;
949       Ветка EMeshBufferFormat::UInt16
951         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>( pSource );
952         Записывает в pTypedResult[channel] значение (int32)pTypedSource[channel]
953         Выходит из ближайшего цикла или switch — break;
956       Ветка EMeshBufferFormat::UInt32
958         Объявляет — const uint32* pTypedSource = reinterpret_cast<const uint32*>( pSource );
959         Записывает в pTypedResult[channel] значение (int32)pTypedSource[channel]
960         Выходит из ближайшего цикла или switch — break;
963       Ветка EMeshBufferFormat::Int32
965         Объявляет — const int32* pTypedSource = reinterpret_cast<const int32*>( pSource );
966         Записывает в pTypedResult[channel] значение pTypedSource[channel]
967         Выходит из ближайшего цикла или switch — break;
970       Ветка EMeshBufferFormat::NUInt8
971       Ветка EMeshBufferFormat::NUInt16
972       Ветка EMeshBufferFormat::NUInt32
973       Ветка EMeshBufferFormat::NInt8
974       Ветка EMeshBufferFormat::NInt16
975       Ветка EMeshBufferFormat::NInt32
976         Записывает в pTypedResult значение 0
977         Выходит из ближайшего цикла или switch — break;
979       Ветка default
980         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
981         Выходит из ближайшего цикла или switch — break;
983     Выходит из ближайшего цикла или switch — break;
987   Ветка EMeshBufferFormat::NUInt8
989     Объявляет — uint8* pTypedResult = reinterpret_cast<uint8*>( pResult );
991     Выбор ветви — switch ( sourceFormat )
993       Ветка EMeshBufferFormat::NUInt8
995         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>(pSource);
996         Записывает в pTypedResult[channel] значение pTypedSource[channel]
997         Выходит из ближайшего цикла или switch — break;
1000       Ветка EMeshBufferFormat::NUInt16
1002         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>(pSource);
1003         Записывает в pTypedResult[channel] значение pTypedSource[channel] / (65535 / 255)
1004         Выходит из ближайшего цикла или switch — break;
1007       Ветка EMeshBufferFormat::Float32
1009         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>(pSource);
1010         Записывает в pTypedResult[channel] значение (uint8) FMath::Min<uint32>( 0xFF, FMath::Max<uint32>( 0, (uint32)(((float)0xFF)*pTypedSource[channel] + 0.5f) ) )
1018         Выходит из ближайшего цикла или switch — break;
1021       Ветка EMeshBufferFormat::Float16
1023         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
1024         Записывает в pTypedResult[channel] значение (uint8) FMath::Min<uint32>( 0xFF, FMath::Max<uint32>( 0, (uint32)(((float)0xFF)*float(pTypedSource[channel])+0.5f) ) )
1032         Выходит из ближайшего цикла или switch — break;
1035       Ветка EMeshBufferFormat::UInt8
1036       Ветка EMeshBufferFormat::UInt16
1037       Ветка EMeshBufferFormat::UInt32
1038       Ветка EMeshBufferFormat::Int8
1039       Ветка EMeshBufferFormat::Int16
1040       Ветка EMeshBufferFormat::Int32
1042         Записывает в pTypedResult значение 0
1043         Выходит из ближайшего цикла или switch — break;
1045       Ветка default
1046         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1047         Выходит из ближайшего цикла или switch — break;
1049     Выходит из ближайшего цикла или switch — break;
1052   Ветка EMeshBufferFormat::NUInt16
1054     Объявляет — uint16* pTypedResult = reinterpret_cast<uint16*>( pResult );
1056     Выбор ветви — switch ( sourceFormat )
1058       Ветка EMeshBufferFormat::NUInt16
1060         Объявляет — const uint16* pTypedSource = reinterpret_cast<const uint16*>(pSource);
1061         Записывает в pTypedResult[channel] значение pTypedSource[channel]
1062         Выходит из ближайшего цикла или switch — break;
1065       Ветка EMeshBufferFormat::NUInt8
1067         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>(pSource);
1068         Записывает в pTypedResult[channel] значение pTypedSource[channel] * (65535 / 255)
1069         Выходит из ближайшего цикла или switch — break;
1072       Ветка EMeshBufferFormat::Float32
1074         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
1075         Записывает в pTypedResult[channel] значение (uint16) FMath::Min<uint32>( 0xFFFF, FMath::Max<uint32>( 0, (uint32)(((float)0xFFFF)*pTypedSource[channel]+0.5f) ) )
1083         Выходит из ближайшего цикла или switch — break;
1086       Ветка EMeshBufferFormat::Float16
1088         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
1089         Записывает в pTypedResult[channel] значение (uint16) FMath::Min<uint32>( 0xFFFF, FMath::Max<uint32>( 0, (uint32)(((float)0xFFFF)*float(pTypedSource[channel])+0.5f) ) )
1097         Выходит из ближайшего цикла или switch — break;
1100       Ветка EMeshBufferFormat::UInt8
1101       Ветка EMeshBufferFormat::UInt16
1102       Ветка EMeshBufferFormat::UInt32
1103       Ветка EMeshBufferFormat::Int8
1104       Ветка EMeshBufferFormat::Int16
1105       Ветка EMeshBufferFormat::Int32
1107         Записывает в pTypedResult значение 0
1108         Выходит из ближайшего цикла или switch — break;
1110       Ветка default
1111         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1112         Выходит из ближайшего цикла или switch — break;
1114     Выходит из ближайшего цикла или switch — break;
1117   Ветка EMeshBufferFormat::NUInt32
1119     Объявляет — uint32* pTypedResult = reinterpret_cast<uint32*>( pResult );
1121     Выбор ветви — switch ( sourceFormat )
1123       Ветка EMeshBufferFormat::Float32
1125         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
1126         Записывает в pTypedResult[channel] значение (uint32) FMath::Min<uint32>( 0xFFFFFFFF, FMath::Max<uint32>( 0, (uint32)(((float)0xFFFFFFFF)*pTypedSource[channel]) ) )
1134         Выходит из ближайшего цикла или switch — break;
1137       Ветка EMeshBufferFormat::Float16
1139         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
1140         Записывает в pTypedResult[channel] значение (uint32) FMath::Min<uint32>( 0xFFFFFFFF, FMath::Max<uint32>( 0, (uint32)(((float)0xFFFFFFFF)*float(pTypedSource[channel])+0.5f) ) )
1148         Выходит из ближайшего цикла или switch — break;
1151       Ветка EMeshBufferFormat::UInt8
1152       Ветка EMeshBufferFormat::UInt16
1153       Ветка EMeshBufferFormat::UInt32
1154       Ветка EMeshBufferFormat::Int8
1155       Ветка EMeshBufferFormat::Int16
1156       Ветка EMeshBufferFormat::Int32
1158         Записывает в pTypedResult значение 0
1159         Выходит из ближайшего цикла или switch — break;
1161       Ветка default
1162         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1163         Выходит из ближайшего цикла или switch — break;
1165     Выходит из ближайшего цикла или switch — break;
1168   Ветка EMeshBufferFormat::NInt8
1170     Объявляет — int8* pTypedResult = reinterpret_cast<int8*>( pResult );
1172     Выбор ветви — switch ( sourceFormat )
1174       Ветка EMeshBufferFormat::Float32
1176         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
1177         Записывает в pTypedResult[channel] значение (int8) FMath::Min<int32>( 127, FMath::Max<int32>( -128, (int32)(128.0f*pTypedSource[channel]+0.5f) ) )
1185         Выходит из ближайшего цикла или switch — break;
1188       Ветка EMeshBufferFormat::Float16
1190         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
1191         Записывает в pTypedResult[channel] значение (int8) FMath::Min<int32>( 127, FMath::Max<int32>( -128, (int32)(128.0f*float(pTypedSource[channel])+0.5f) ) )
1199         Выходит из ближайшего цикла или switch — break;
1202       Ветка EMeshBufferFormat::UInt8
1203       Ветка EMeshBufferFormat::UInt16
1204       Ветка EMeshBufferFormat::UInt32
1205       Ветка EMeshBufferFormat::Int8
1206       Ветка EMeshBufferFormat::Int16
1207       Ветка EMeshBufferFormat::Int32
1209         Записывает в pTypedResult значение 0
1210         Выходит из ближайшего цикла или switch — break;
1212       Ветка default
1213         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1214         Выходит из ближайшего цикла или switch — break;
1216     Выходит из ближайшего цикла или switch — break;
1219   Ветка EMeshBufferFormat::NInt16
1221     Объявляет — int16* pTypedResult = reinterpret_cast<int16*>( pResult );
1223     Выбор ветви — switch ( sourceFormat )
1225       Ветка EMeshBufferFormat::Float32
1227         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
1228         Записывает в pTypedResult[channel] значение (int16) FMath::Min<int32>( 32767, FMath::Max<int32>( -32768, (int32)(32768.0f*pTypedSource[channel]+0.5f) ) )
1236         Выходит из ближайшего цикла или switch — break;
1239       Ветка EMeshBufferFormat::Float16
1241         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
1242         Записывает в pTypedResult[channel] значение (int16) FMath::Min<int32>( 32767, FMath::Max<int32>( -32768, (int32)(32768.0f*float(pTypedSource[channel])+0.5f) ) )
1250         Выходит из ближайшего цикла или switch — break;
1253       Ветка EMeshBufferFormat::UInt8
1254       Ветка EMeshBufferFormat::UInt16
1255       Ветка EMeshBufferFormat::UInt32
1256       Ветка EMeshBufferFormat::Int8
1257       Ветка EMeshBufferFormat::Int16
1258       Ветка EMeshBufferFormat::Int32
1260         Записывает в pTypedResult значение 0
1261         Выходит из ближайшего цикла или switch — break;
1263       Ветка default
1264         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1265         Выходит из ближайшего цикла или switch — break;
1267     Выходит из ближайшего цикла или switch — break;
1271   Ветка EMeshBufferFormat::NInt32
1273     Объявляет — int32* pTypedResult = reinterpret_cast<int32*>( pResult );
1275     Выбор ветви — switch ( sourceFormat )
1277       Ветка EMeshBufferFormat::Float32
1279         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
1280         Записывает в pTypedResult[channel] значение (int32)(2147483648.0f*pTypedSource[channel]+0.5f)
1281         Выходит из ближайшего цикла или switch — break;
1284       Ветка EMeshBufferFormat::Float16
1286         Объявляет — const FFloat16* pTypedSource = reinterpret_cast<const FFloat16*>( pSource );
1287         Записывает в pTypedResult[channel] значение (int32)(2147483648.0f*float(pTypedSource[channel])+0.5f)
1288         Выходит из ближайшего цикла или switch — break;
1291       Ветка EMeshBufferFormat::UInt8
1292       Ветка EMeshBufferFormat::UInt16
1293       Ветка EMeshBufferFormat::UInt32
1294       Ветка EMeshBufferFormat::Int8
1295       Ветка EMeshBufferFormat::Int16
1296       Ветка EMeshBufferFormat::Int32
1298         Записывает в pTypedResult значение 0
1299         Выходит из ближайшего цикла или switch — break;
1301       Ветка default
1302         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1303         Выходит из ближайшего цикла или switch — break;
1305     Выходит из ближайшего цикла или switch — break;
1308   Ветка EMeshBufferFormat::PackedDir8
1309   Ветка EMeshBufferFormat::PackedDir8_W_TangentSign
1311     Объявляет — uint8* pTypedResult = reinterpret_cast<uint8*>( pResult );
1313     Выбор ветви — switch ( sourceFormat )
1315       Ветка EMeshBufferFormat::PackedDir8
1316       Ветка EMeshBufferFormat::PackedDir8_W_TangentSign
1318         Объявляет — const uint8* pTypedSource = reinterpret_cast<const uint8*>( pSource );
1319         Объявляет — uint8 source = pTypedSource[channel];
1320         Записывает в pTypedResult[channel] значение source
1321         Выходит из ближайшего цикла или switch — break;
1324       Ветка EMeshBufferFormat::Float32
1326         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
1327         Объявляет — float source = pTypedSource[channel];
1328         Записывает в source значение (source*0.5f+0.5f)*255.0f
1329         Записывает в pTypedResult[channel] значение (uint8)FMath::Min<float>( 255.0f, FMath::Max<float>( 0.0f, source ) )
1331         Выходит из ближайшего цикла или switch — break;
1334       Ветка default
1335         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1336         Выходит из ближайшего цикла или switch — break;
1338     Выходит из ближайшего цикла или switch — break;
1341   Ветка EMeshBufferFormat::PackedDirS8
1342   Ветка EMeshBufferFormat::PackedDirS8_W_TangentSign
1344     Объявляет — int8* pTypedResult = reinterpret_cast<int8*>( pResult );
1346     Выбор ветви — switch ( sourceFormat )
1348       Ветка EMeshBufferFormat::PackedDirS8
1349       Ветка EMeshBufferFormat::PackedDirS8_W_TangentSign
1351         Объявляет — const int8* pTypedSource = reinterpret_cast<const int8*>( pSource );
1352         Объявляет — int8 source = pTypedSource[channel];
1353         Записывает в pTypedResult[channel] значение source
1354         Выходит из ближайшего цикла или switch — break;
1357       Ветка EMeshBufferFormat::Float32
1359         Объявляет — const float* pTypedSource = reinterpret_cast<const float*>( pSource );
1360         Объявляет — float source = pTypedSource[channel];
1361         Записывает в source значение source*0.5f*255.0f
1362         Записывает в pTypedResult[channel] значение (int8)FMath::Min<float>( 127.0f, FMath::Max<float>( -128.0f, source ) )
1364         Выходит из ближайшего цикла или switch — break;
1367       Ветка default
1368         Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1369         Выходит из ближайшего цикла или switch — break;
1371     Выходит из ближайшего цикла или switch — break;
1374   Ветка default
1375     Вызывает checkf( false, TEXT("Conversion not implemented." ) )
1376     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-525445"></a>

## UE::Mutable::Private::IExternalOperationProvider::~IExternalOperationProvider

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ExternalOperationProvider.h, строка 14 · prototype

```
UE::Mutable::Private::IExternalOperationProvider::~IExternalOperationProvider()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-525446"></a>

## UE::Mutable::Private::IExternalOperationProvider::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ExternalOperationProvider.h, строка 16 · prototype

```
const FInstancedStruct & UE::Mutable::Private::IExternalOperationProvider::Get(FOperation::ADDRESS Address) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525447"></a>

## UE::Mutable::Private::FImage::FImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 38 · prototype

```
UE_API UE::Mutable::Private::FImage::FImage()
```

[Разбор связанной реализации](symbols-0528.md#sym-527545)

<a id="sym-525448"></a>

## UE::Mutable::Private::FImage::FImage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 48 · prototype

```
UE_API UE::Mutable::Private::FImage::FImage(uint32 SizeX,uint32 SizeY,uint32 Lods,EImageFormat Format,EInitializationType InitType)
```

[Разбор связанной реализации](symbols-0528.md#sym-527546)

Комментарий исходника

```
! Constructor from the size and format.
! It will allocate the memory for the image, but its content will be undefined.
! \param sizeX Width of the image.
! \param sizeY Height of the image.
! \param lods Number of levels of detail (mipmaps) to include in the image, inclduing the
!         base level. It must be a number between 1 and the maximum possible levels, which
!         depends on the image size.
! \param format Pixel format.
```

<a id="sym-525449"></a>

## UE::Mutable::Private::FImage::CreateAsReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 51 · prototype

```
UE_API TManagedRef<FImage> UE::Mutable::Private::FImage::CreateAsReference(const TPassthroughObjectPtr<UTexture> & ExternalObject,const FImageDesc & Desc,bool bForceLoad)
```

[Разбор связанной реализации](symbols-0528.md#sym-527549)

Комментарий исходника

```
Create a new empty image that repreents an external resource image.
```

<a id="sym-525450"></a>

## UE::Mutable::Private::FImage::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 54 · prototype

```
UE_API void UE::Mutable::Private::FImage::Serialise(const FImage *,FOutputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527550)

Комментарий исходника

```
! Serialisation
```

<a id="sym-525451"></a>

## UE::Mutable::Private::FImage::StaticUnserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 55 · prototype

```
UE_API TManagedRef<FImage> UE::Mutable::Private::FImage::StaticUnserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527553)

<a id="sym-525452"></a>

## UE::Mutable::Private::FImage::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 58 · prototype

```
UE_API int32 UE::Mutable::Private::FImage::GetDataSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527554)

Комментарий исходника

```
Resource interface
```

<a id="sym-525453"></a>

## UE::Mutable::Private::FImage::Init

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 65 · prototype

```
UE_API void UE::Mutable::Private::FImage::Init(uint32 SizeX,uint32 SizeY,uint32 Lods,EImageFormat Format,EInitializationType InitType)
```

[Разбор связанной реализации](symbols-0528.md#sym-527547)

<a id="sym-525454"></a>

## UE::Mutable::Private::FImage::InitToBlack

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 68 · prototype

```
UE_API void UE::Mutable::Private::FImage::InitToBlack()
```

[Разбор связанной реализации](symbols-0528.md#sym-527548)

Комментарий исходника

```
Clear the image to black color.
```

<a id="sym-525455"></a>

## UE::Mutable::Private::FImage::IsReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 71 · prototype

```
UE_API bool UE::Mutable::Private::FImage::IsReference() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527564)

Комментарий исходника

```
Return true if this is a reference to an engine image.
```

<a id="sym-525456"></a>

## UE::Mutable::Private::FImage::IsForceLoad

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 74 · prototype

```
UE_API bool UE::Mutable::Private::FImage::IsForceLoad() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527565)

Комментарий исходника

```
If true, this is a reference that must be resolved at compile time.
```

<a id="sym-525457"></a>

## UE::Mutable::Private::FImage::GetSizeX

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 77 · prototype

```
UE_API uint16 UE::Mutable::Private::FImage::GetSizeX() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527556)

Комментарий исходника

```
! Return the width of the image.
```

<a id="sym-525458"></a>

## UE::Mutable::Private::FImage::GetSizeY

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 80 · prototype

```
UE_API uint16 UE::Mutable::Private::FImage::GetSizeY() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527557)

Комментарий исходника

```
! Return the height of the image.
```

<a id="sym-525459"></a>

## UE::Mutable::Private::FImage::GetSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 82 · prototype

```
UE_API const FImageSize & UE::Mutable::Private::FImage::GetSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527558)

<a id="sym-525460"></a>

## UE::Mutable::Private::FImage::GetFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 85 · prototype

```
UE_API EImageFormat UE::Mutable::Private::FImage::GetFormat() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527559)

Комментарий исходника

```
! Return the pixel format of the image.
```

<a id="sym-525461"></a>

## UE::Mutable::Private::FImage::GetLODCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 89 · prototype

```
UE_API int32 UE::Mutable::Private::FImage::GetLODCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527560)

Комментарий исходника

```
! Return the number of levels of detail (mipmaps) in the texture. The base lavel is also
! counted, so the minimum is 1.
```

<a id="sym-525462"></a>

## UE::Mutable::Private::FImage::GetLODData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 92 · prototype

```
UE_API const uint8 * UE::Mutable::Private::FImage::GetLODData(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527561)

Комментарий исходника

```
! Return a pointer to a instance-owned buffer where the image pixels are.
```

<a id="sym-525463"></a>

## UE::Mutable::Private::FImage::GetLODData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 93 · prototype

```
UE_API uint8 * UE::Mutable::Private::FImage::GetLODData(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0528.md#sym-527562)

<a id="sym-525464"></a>

## UE::Mutable::Private::FImage::GetLODDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 96 · prototype

```
UE_API int32 UE::Mutable::Private::FImage::GetLODDataSize(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527563)

Комментарий исходника

```
! Return the size in bytes of a specific LOD of the image.
```

<a id="sym-525465"></a>

## UE::Mutable::Private::FImage::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 139 · function

```
TManagedPtr<FImage> UE::Mutable::Private::FImage::Clone() const
```

AST с фрагментами · строки 139–153

```
141 Вызывает LLM_SCOPE_BYNAME(TEXT("MutableRuntime"))
142 Вызывает MUTABLE_CPUPROFILER_SCOPE(ImageClone)
144 Объявляет — TManagedPtr<FImage> Result = MakeManaged<FImage>();
146 Записывает в Result->Flags значение Flags
147 Записывает в Result->RelevancyMinY значение RelevancyMinY
148 Записывает в Result->RelevancyMaxY значение RelevancyMaxY
149 Записывает в Result->DataStorage значение DataStorage
150 Записывает в Result->PassthroughObject значение PassthroughObject
152 Возвращает Result
```

<a id="sym-525466"></a>

## UE::Mutable::Private::FImage::Copy

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 156 · function

```
void UE::Mutable::Private::FImage::Copy(const FImage * Other)
```

AST · строки 156–171

```
158 Вызывает LLM_SCOPE_BYNAME(TEXT("MutableRuntime"))
159 Вызывает MUTABLE_CPUPROFILER_SCOPE(Copy)
161 Если (Other == this)
163   Завершает вызов без значения
166 Записывает в Flags значение Other->Flags
167 Записывает в RelevancyMinY значение Other->RelevancyMinY
168 Записывает в RelevancyMaxY значение Other->RelevancyMaxY
169 Записывает в DataStorage значение Other->DataStorage
170 Записывает в PassthroughObject значение Other->PassthroughObject
```

<a id="sym-525467"></a>

## UE::Mutable::Private::FImage::CopyMove

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 173 · function

```
void UE::Mutable::Private::FImage::CopyMove(FImage * Other)
```

AST · строки 173–189

```
175 Вызывает LLM_SCOPE_BYNAME(TEXT("MutableRuntime"))
176 Вызывает MUTABLE_CPUPROFILER_SCOPE(CopyMove)
178 Если (Other == this)
180   Завершает вызов без значения
183 Записывает в Flags значение Other->Flags
184 Записывает в RelevancyMinY значение Other->RelevancyMinY
185 Записывает в RelevancyMaxY значение Other->RelevancyMaxY
186 Записывает в PassthroughObject значение Other->PassthroughObject
188 Записывает в DataStorage значение MoveTemp(Other->DataStorage)
```

<a id="sym-525468"></a>

## UE::Mutable::Private::FImage::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 193 · prototype

```
UE_API void UE::Mutable::Private::FImage::Serialise(FOutputArchive &) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527551)

Комментарий исходника

```
!
```

<a id="sym-525469"></a>

## UE::Mutable::Private::FImage::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 196 · prototype

```
UE_API void UE::Mutable::Private::FImage::Unserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527552)

Комментарий исходника

```
!
```

<a id="sym-525470"></a>

## UE::Mutable::Private::FImage::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 199 · function

```
bool UE::Mutable::Private::FImage::operator ==(const FImage & Other) const
```

AST · строки 199–204

```
201 Возвращает DataStorage == Other.DataStorage && PassthroughObject == Other.PassthroughObject
```

<a id="sym-525471"></a>

## UE::Mutable::Private::FImage::Sample

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 209 · prototype

```
UE_API FVector4f UE::Mutable::Private::FImage::Sample(FVector2f Coords) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527572)

Комментарий исходника

```
! Sample the image and return an RGB color.
```

<a id="sym-525472"></a>

## UE::Mutable::Private::FImage::CalculateDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 214 · prototype

```
UE_API int32 UE::Mutable::Private::FImage::CalculateDataSize(int32 SizeX,int32 SizeY,int32 LodCount,EImageFormat Format)
```

[Разбор связанной реализации](symbols-0528.md#sym-527566)

Комментарий исходника

```
! Calculate the size of the image data in bytes, regardless of what is allocated in
! m_data, only using the image descriptions. For non-block-compressed images, it returns
! 0.
```

<a id="sym-525473"></a>

## UE::Mutable::Private::FImage::CalculateMipSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 218 · prototype

```
UE_API FIntVector2 UE::Mutable::Private::FImage::CalculateMipSize(int32 LOD) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527567)

Комментарий исходника

```
! Calculate the size in pixels of a particular mipmap of this image. The size doesn't
! include pixels necessary for completing blocks in block-compressed formats.
```

<a id="sym-525474"></a>

## UE::Mutable::Private::FImage::GetMipData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 221 · prototype

```
UE_API uint8 * UE::Mutable::Private::FImage::GetMipData(int32 Mip)
```

[Разбор связанной реализации](symbols-0528.md#sym-527570)

Комментарий исходника

```
! Return a pointer to the beginning of the data for a particular mip.
```

<a id="sym-525475"></a>

## UE::Mutable::Private::FImage::GetMipData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 222 · prototype

```
UE_API const uint8 * UE::Mutable::Private::FImage::GetMipData(int32 Mip) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527569)

<a id="sym-525476"></a>

## UE::Mutable::Private::FImage::GetMipsDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 226 · prototype

```
UE_API int32 UE::Mutable::Private::FImage::GetMipsDataSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527571)

Комментарий исходника

```
! Return the size of the resident mips. for block-compressed images the result is the same as in CalculateDataSize()
! for non-block-compressed images, the sizes encoded in the image data is used to compute the final size.
```

<a id="sym-525477"></a>

## UE::Mutable::Private::FImage::IsPlainColor

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 229 · prototype

```
UE_API bool UE::Mutable::Private::FImage::IsPlainColor(FVector4f & Color) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527573)

Комментарий исходника

```
! See if all the pixels in the image are equal and return the color.
```

<a id="sym-525478"></a>

## UE::Mutable::Private::FImage::IsFullAlpha

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 233 · prototype

```
UE_API bool UE::Mutable::Private::FImage::IsFullAlpha() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527574)

Комментарий исходника

```
! See if all the pixels in the alpha channel are the max value of the pixel format
! (white).
```

<a id="sym-525479"></a>

## UE::Mutable::Private::FImage::ReduceLODsTo

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 237 · prototype

```
UE_API void UE::Mutable::Private::FImage::ReduceLODsTo(int32 NewLODCount)
```

[Разбор связанной реализации](symbols-0528.md#sym-527578)

Комментарий исходника

```
! Reduce the LODs of the image to the given amount. Don't do anything if there are already
! less LODs than specified.
```

<a id="sym-525480"></a>

## UE::Mutable::Private::FImage::ReduceLODs

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 238 · prototype

```
UE_API void UE::Mutable::Private::FImage::ReduceLODs(int32 LODsToSkip)
```

[Разбор связанной реализации](symbols-0528.md#sym-527579)

<a id="sym-525481"></a>

## UE::Mutable::Private::FImage::GetMipmapCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 241 · prototype

```
UE_API int32 UE::Mutable::Private::FImage::GetMipmapCount(int32 SizeX,int32 SizeY)
```

[Разбор связанной реализации](symbols-0528.md#sym-527568)

Комментарий исходника

```
! Calculate the number of mipmaps for a particular image size.
```

<a id="sym-525482"></a>

## UE::Mutable::Private::FImage::GetNonBlackRect

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 244 · prototype

```
UE_API void UE::Mutable::Private::FImage::GetNonBlackRect(FImageRect & OutRect) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527577)

Комментарий исходника

```
! Get the rect inside the image bounding the non-black content of the image.
```

<a id="sym-525483"></a>

## UE::Mutable::Private::FImage::GetNonBlackRect_Reference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 245 · prototype

```
UE_API void UE::Mutable::Private::FImage::GetNonBlackRect_Reference(FImageRect & OutRect) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527576)

<a id="sym-525484"></a>

## UE::Mutable::Private::FImageOperator::FImageOperator

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 266 · function

```
UE::Mutable::Private::FImageOperator::FImageOperator(FImageCreateFunc Create,FImageCloneFunc Clone,FImagePixelFormatFunc FormatOverride)
```

AST · строки 266–271

```
267 Инициализирует — : CreateImage(Create) , CloneImage(Clone) , FormatImageOverride(FormatOverride)
270 Пустое тело функции.
```

<a id="sym-525485"></a>

## UE::Mutable::Private::FImageOperator::GetDefault

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 274 · function

```
FImageOperator UE::Mutable::Private::FImageOperator::GetDefault(const FImagePixelFormatFunc & InFormatOverride)
```

AST · строки 274–281

```
276 Возвращает FImageOperator( [](int32 SizeX, int32 SizeY, int32 NumLODs, EImageFormat Format, EInitializationType InitType) { return MakeManaged<FImage>(SizeX, SizeY, NumLODs, Format, InitType); }, [](const FImage* In) { return In->Clone(); }, InFormatOverride )
```

<a id="sym-525486"></a>

## UE::Mutable::Private::FImageOperator::GetDefault::__anon0d3b37340202

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 277 · function

```
UE::Mutable::Private::FImageOperator::GetDefault::__anon0d3b37340202(int32 SizeX, int32 SizeY, int32 NumLODs, EImageFormat Format, EInitializationType InitType)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — []
277 Возвращает MakeManaged<FImage>(SizeX, SizeY, NumLODs, Format, InitType)
```

<a id="sym-525487"></a>

## UE::Mutable::Private::FImageOperator::GetDefault::__anon0d3b37340302

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 278 · function

```
UE::Mutable::Private::FImageOperator::GetDefault::__anon0d3b37340302(const FImage* In)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — []
278 Возвращает In->Clone()
```

<a id="sym-525488"></a>

## UE::Mutable::Private::FImageOperator::ImagePixelFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 289 · prototype

```
TManagedPtr<FImage> UE::Mutable::Private::FImageOperator::ImagePixelFormat(int32 Quality,const FImage * Base,EImageFormat TargetFormat,int32 OnlyLOD=-1)
```

[Разбор связанной реализации](symbols-0529.md#sym-528204)

Комментарий исходника

```
Convert an image to another pixel format.
Allocates the destination image.
\warning Not all format conversions are implemented.
\param onlyLOD If different than -1, only the specified lod level will be converted in the returned image.
\return nullptr if the conversion failed, usually because not enough memory was allocated in the result. This is only checked for RLE compression.
```

<a id="sym-525489"></a>

## UE::Mutable::Private::FImageOperator::ImagePixelFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 296 · prototype

```
void UE::Mutable::Private::FImageOperator::ImagePixelFormat(bool & bOutSuccess,int32 Quality,FImage * Result,const FImage * Base,int32 OnlyLOD=-1)
```

[Разбор связанной реализации](symbols-0529.md#sym-528209)

Комментарий исходника

```
Convert an image to another pixel format.
\warning Not all format conversions are implemented.
\param onlyLOD If different than -1, only the specified lod level will be converted in the returned image.
\return false if the conversion failed, usually because not enough memory was allocated in the result. This is only checked for RLE compression.
```

<a id="sym-525490"></a>

## UE::Mutable::Private::FImageOperator::ImagePixelFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 297 · prototype

```
void UE::Mutable::Private::FImageOperator::ImagePixelFormat(bool & bOutSuccess,int32 Quality,FImage * Result,const FImage * Base,int32 BeginResultLOD,int32 BeginBaseLOD,int32 NumLODs)
```

[Разбор связанной реализации](symbols-0529.md#sym-528210)

<a id="sym-525491"></a>

## UE::Mutable::Private::FImageOperator::ImageSwizzle

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 299 · prototype

```
TManagedPtr<FImage> UE::Mutable::Private::FImageOperator::ImageSwizzle(EImageFormat Format,const TManagedPtr<const FImage> Sources[],const uint8 Channels[])
```

[Разбор связанной реализации](symbols-0529.md#sym-528321)

<a id="sym-525492"></a>

## UE::Mutable::Private::FImageOperator::ExtractMip

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 302 · prototype

```
TManagedPtr<FImage> UE::Mutable::Private::FImageOperator::ExtractMip(const FImage * From,int32 Mip)
```

[Разбор связанной реализации](symbols-0528.md#sym-527555)

<a id="sym-525493"></a>

## UE::Mutable::Private::FImageOperator::ImageResizeLinear

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 305 · prototype

```
void UE::Mutable::Private::FImageOperator::ImageResizeLinear(FImage * Dest,int32 ImageCompressionQuality,const FImage * Base)
```

[Разбор связанной реализации](symbols-0529.md#sym-528313)

Комментарий исходника

```
Bilinear filter image resize.
```

<a id="sym-525494"></a>

## UE::Mutable::Private::FImageOperator::FillColor

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 308 · prototype

```
void UE::Mutable::Private::FImageOperator::FillColor(FImage * Image,FVector4f Color)
```

[Разбор связанной реализации](symbols-0528.md#sym-527580)

Комментарий исходника

```
Fill the image with a plain color.
```

<a id="sym-525495"></a>

## UE::Mutable::Private::FImageOperator::ImageMipmap

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 323 · prototype

```
void UE::Mutable::Private::FImageOperator::ImageMipmap(int32 CompressionQuality,FImage * Dest,const FImage * Base,int32 StartLevel,int32 LevelCount,const FMipmapGenerationSettings &,bool bGenerateOnlyTail=false)
```

[Разбор связанной реализации](symbols-0529.md#sym-528186)

Комментарий исходника

```
Generate the mipmaps for images.
if bGenerateOnlyTail is true, generates the mips missing from Base to LevelCount and sets
them in Dest (the full chain is spit in two images). Otherwise generate the mips missing
from Base up to LevelCount and append them in Dest to the already generated Base's mips.
```

<a id="sym-525496"></a>

## UE::Mutable::Private::FImageOperator::ImageMipmap_PrepareScratch

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 328 · prototype

```
void UE::Mutable::Private::FImageOperator::ImageMipmap_PrepareScratch(const FImage * DestImage,int32 StartLevel,int32 LevelCount,FScratchImageMipmap &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528184)

Комментарий исходника

```
Mipmap separating the worst case treatment in 3 steps to manage allocations of temp data.
```

<a id="sym-525497"></a>

## UE::Mutable::Private::FImageOperator::ImageMipmap

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 329 · prototype

```
void UE::Mutable::Private::FImageOperator::ImageMipmap(FImageOperator::FScratchImageMipmap &,int32 CompressionQuality,FImage * Dest,const FImage * Base,int32 LevelStart,int32 LevelCount,const FMipmapGenerationSettings &,bool bGenerateOnlyTail=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-525498"></a>

## UE::Mutable::Private::FImageOperator::ImageCrop

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 334 · prototype

```
bool UE::Mutable::Private::FImageOperator::ImageCrop(TManagedPtr<FImage> & OutCropped,int32 CompressionQuality,const FImage * Base,const box<FIntVector2> & Rect)
```

[Разбор связанной реализации](symbols-0529.md#sym-528056)

<a id="sym-525499"></a>

## UE::Mutable::Private::FImageOperator::ImageCompose

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 337 · prototype

```
void UE::Mutable::Private::FImageOperator::ImageCompose(FImage * Base,const FImage * Block,const box<FIntVector2> & Rect)
```

[Разбор связанной реализации](symbols-0529.md#sym-528055)

<a id="sym-525500"></a>

## UE::Mutable::Private::ImageMipmapInPlace

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 344 · prototype

```
void UE::Mutable::Private::ImageMipmapInPlace(int32 CompressionQuality,FImage * Base,const FMipmapGenerationSettings &)
```

[Разбор связанной реализации](symbols-0529.md#sym-528187)

Комментарий исходника

```
Update all the mipmaps in the image from the data in the base one.
Only the mipmaps already existing in the image are updated.
```

<a id="sym-525501"></a>

## UE::Mutable::Private::ImageSwizzle

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 347 · prototype

```
void UE::Mutable::Private::ImageSwizzle(FImage * Result,const TManagedPtr<const FImage> Sources[],const uint8 Channels[])
```

[Разбор связанной реализации](symbols-0529.md#sym-528316)

<a id="sym-525502"></a>

## UE::Mutable::Private::GetUncompressedFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 349 · function

```
EImageFormat UE::Mutable::Private::GetUncompressedFormat(EImageFormat Format)
```

AST · строки 349–385

```
351 Вызывает check(Format < EImageFormat::Count)
353 Объявляет — EImageFormat Result = Format;
355 Выбор ветви — switch (Result)
357   Ветка EImageFormat::L_UBitRLE
357     Записывает в Result значение EImageFormat::L_UByte
357     Выходит из ближайшего цикла или switch — break;
358   Ветка EImageFormat::L_UByteRLE
358     Записывает в Result значение EImageFormat::L_UByte
358     Выходит из ближайшего цикла или switch — break;
359   Ветка EImageFormat::RGB_UByteRLE
359     Записывает в Result значение EImageFormat::RGB_UByte
359     Выходит из ближайшего цикла или switch — break;
360   Ветка EImageFormat::RGBA_UByteRLE
360     Записывает в Result значение EImageFormat::RGBA_UByte
360     Выходит из ближайшего цикла или switch — break;
361   Ветка EImageFormat::BC1
361     Записывает в Result значение EImageFormat::RGBA_UByte
361     Выходит из ближайшего цикла или switch — break;
362   Ветка EImageFormat::BC2
362     Записывает в Result значение EImageFormat::RGBA_UByte
362     Выходит из ближайшего цикла или switch — break;
363   Ветка EImageFormat::BC3
363     Записывает в Result значение EImageFormat::RGBA_UByte
363     Выходит из ближайшего цикла или switch — break;
364   Ветка EImageFormat::BC4
364     Записывает в Result значение EImageFormat::L_UByte
364     Выходит из ближайшего цикла или switch — break;
365   Ветка EImageFormat::BC5
365     Записывает в Result значение EImageFormat::RGB_UByte
365     Выходит из ближайшего цикла или switch — break;
366   Ветка EImageFormat::ASTC_4x4_RGB_LDR
366     Записывает в Result значение EImageFormat::RGB_UByte
366     Выходит из ближайшего цикла или switch — break;
367   Ветка EImageFormat::ASTC_4x4_RGBA_LDR
367     Записывает в Result значение EImageFormat::RGBA_UByte
367     Выходит из ближайшего цикла или switch — break;
368   Ветка EImageFormat::ASTC_4x4_RG_LDR
368     Записывает в Result значение EImageFormat::RGB_UByte
368     Выходит из ближайшего цикла или switch — break;
369   Ветка EImageFormat::ASTC_6x6_RGB_LDR
369     Записывает в Result значение EImageFormat::RGB_UByte
369     Выходит из ближайшего цикла или switch — break;
370   Ветка EImageFormat::ASTC_6x6_RGBA_LDR
370     Записывает в Result значение EImageFormat::RGBA_UByte
370     Выходит из ближайшего цикла или switch — break;
371   Ветка EImageFormat::ASTC_6x6_RG_LDR
371     Записывает в Result значение EImageFormat::RGB_UByte
371     Выходит из ближайшего цикла или switch — break;
372   Ветка EImageFormat::ASTC_8x8_RGB_LDR
372     Записывает в Result значение EImageFormat::RGB_UByte
372     Выходит из ближайшего цикла или switch — break;
373   Ветка EImageFormat::ASTC_8x8_RGBA_LDR
373     Записывает в Result значение EImageFormat::RGBA_UByte
373     Выходит из ближайшего цикла или switch — break;
374   Ветка EImageFormat::ASTC_8x8_RG_LDR
374     Записывает в Result значение EImageFormat::RGB_UByte
374     Выходит из ближайшего цикла или switch — break;
375   Ветка EImageFormat::ASTC_10x10_RGB_LDR
375     Записывает в Result значение EImageFormat::RGB_UByte
375     Выходит из ближайшего цикла или switch — break;
376   Ветка EImageFormat::ASTC_10x10_RGBA_LDR
376     Записывает в Result значение EImageFormat::RGBA_UByte
376     Выходит из ближайшего цикла или switch — break;
377   Ветка EImageFormat::ASTC_10x10_RG_LDR
377     Записывает в Result значение EImageFormat::RGB_UByte
377     Выходит из ближайшего цикла или switch — break;
378   Ветка EImageFormat::ASTC_12x12_RGB_LDR
378     Записывает в Result значение EImageFormat::RGB_UByte
378     Выходит из ближайшего цикла или switch — break;
379   Ветка EImageFormat::ASTC_12x12_RGBA_LDR
379     Записывает в Result значение EImageFormat::RGBA_UByte
379     Выходит из ближайшего цикла или switch — break;
380   Ветка EImageFormat::ASTC_12x12_RG_LDR
380     Записывает в Result значение EImageFormat::RGB_UByte
380     Выходит из ближайшего цикла или switch — break;
381   Ветка default
381     Выходит из ближайшего цикла или switch — break;
384 Возвращает Result
```

<a id="sym-525503"></a>

## UE::Mutable::Private::CloneOrTakeOver

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 389 · function

```
TManagedPtr<T> UE::Mutable::Private::CloneOrTakeOver(TManagedPtr<T> && Source)
```

AST · строки 389–406

```
391 Объявляет — TManagedPtr<T> Result;
392 Если (Source.IsUniqueReference())
394   Записывает в Result значение ConstCastManagedPtr<T>(Source)
396 Иначе
398   Если (Source)
400     Записывает в Result значение Source->Clone()
404 Записывает в Source значение nullptr
405 Возвращает Result
```

<a id="sym-525504"></a>

## UE::Mutable::Private::CloneOrTakeOver

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Image.h, строка 410 · function

```
TManagedPtr<T> UE::Mutable::Private::CloneOrTakeOver(TManagedPtr<const T> && Source)
```

AST · строки 410–427

```
412 Объявляет — TManagedPtr<T> Result;
413 Если (Source.IsUniqueReference())
415   Записывает в Result значение ConstCastManagedPtr<T>(Source)
417 Иначе
419   Если (Source)
421     Записывает в Result значение Source->Clone()
425 Записывает в Source значение nullptr
426 Возвращает Result
```

<a id="sym-525505"></a>

## UE::Mutable::Private::MemoryCounters::FImageMemoryCounter::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 20 · prototype

```
UE_API std::atomic<SSIZE_T> & UE::Mutable::Private::MemoryCounters::FImageMemoryCounter::Get()
```

[Разбор связанной реализации](symbols-0528.md#sym-527647)

<a id="sym-525506"></a>

## UE::Mutable::Private::FImageDataStorageInternal::ComputeNumLODsForSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 32 · function

```
int32 UE::Mutable::Private::FImageDataStorageInternal::ComputeNumLODsForSize(FImageSize Size)
```

AST · строки 32–35

```
34 Возвращает static_cast<int32>(FMath::CeilLogTwo(FMath::Max(Size.X, Size.Y))) + 1
```

<a id="sym-525507"></a>

## UE::Mutable::Private::FImageDataStorage::FImageDataStorage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 57 · prototype

```
UE::Mutable::Private::FImageDataStorage::FImageDataStorage()
```

[Разбор связанной реализации](symbols-0528.md#sym-527648)

<a id="sym-525508"></a>

## UE::Mutable::Private::FImageDataStorage::FImageDataStorage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 58 · prototype

```
UE::Mutable::Private::FImageDataStorage::FImageDataStorage(const FImageDesc & Desc)
```

[Разбор связанной реализации](symbols-0528.md#sym-527649)

<a id="sym-525509"></a>

## UE::Mutable::Private::FImageDataStorage::FImageDataStorage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 60 · prototype

```
UE::Mutable::Private::FImageDataStorage::FImageDataStorage(const FImageDataStorage & Other)
```

[Разбор связанной реализации](symbols-0528.md#sym-527650)

<a id="sym-525510"></a>

## UE::Mutable::Private::FImageDataStorage::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 61 · prototype

```
FImageDataStorage & UE::Mutable::Private::FImageDataStorage::operator =(const FImageDataStorage & Other)
```

[Разбор связанной реализации](symbols-0528.md#sym-527651)

<a id="sym-525511"></a>

## UE::Mutable::Private::FImageDataStorage::FImageDataStorage

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 63 · prototype

```
UE::Mutable::Private::FImageDataStorage::FImageDataStorage(FImageDataStorage && Other)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-525512"></a>

## UE::Mutable::Private::FImageDataStorage::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 64 · prototype

```
FImageDataStorage & UE::Mutable::Private::FImageDataStorage::operator =(FImageDataStorage && Other)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525513"></a>

## UE::Mutable::Private::FImageDataStorage::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 66 · prototype

```
bool UE::Mutable::Private::FImageDataStorage::operator ==(const FImageDataStorage & Other) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527652)

<a id="sym-525514"></a>

## UE::Mutable::Private::FImageDataStorage::MakeImageDesc

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 68 · function

```
FImageDesc UE::Mutable::Private::FImageDataStorage::MakeImageDesc() const
```

Возвращает результат FImageDesc с аргументами ImageSize, ImageFormat, ImageFormat, NumLODs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FImageDesc(ImageSize, ImageFormat, ImageFormat, NumLODs)
```

<a id="sym-525515"></a>

## UE::Mutable::Private::FImageDataStorage::InitVoid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 73 · function

```
void UE::Mutable::Private::FImageDataStorage::InitVoid(const FImageDesc & Desc)
```

AST · строки 73–81

```
75 Вызывает Buffers.Empty()
76 Записывает в CompactedTailOffsets[0] значение TNumericLimits<uint16>::Max()
78 Записывает в ImageSize значение Desc.m_size
79 Записывает в ImageFormat значение Desc.m_format
80 Записывает в NumLODs значение Desc.m_lods
```

<a id="sym-525516"></a>

## UE::Mutable::Private::FImageDataStorage::IsVoid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 83 · function

```
bool UE::Mutable::Private::FImageDataStorage::IsVoid() const
```

AST · строки 83–86

```
85 Возвращает Buffers.IsEmpty() && CompactedTailOffsets[0] == TNumericLimits<uint16>::Max()
```

<a id="sym-525517"></a>

## UE::Mutable::Private::FImageDataStorage::InitInternalArray

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 88 · prototype

```
void UE::Mutable::Private::FImageDataStorage::InitInternalArray(int32 Index,int32 Size,EInitializationType InitType)
```

[Разбор связанной реализации](symbols-0528.md#sym-527653)

<a id="sym-525518"></a>

## UE::Mutable::Private::FImageDataStorage::Init

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 89 · prototype

```
void UE::Mutable::Private::FImageDataStorage::Init(const FImageDesc & ImageDesc,EInitializationType InitType)
```

[Разбор связанной реализации](symbols-0528.md#sym-527654)

<a id="sym-525519"></a>

## UE::Mutable::Private::FImageDataStorage::CopyFrom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 91 · prototype

```
void UE::Mutable::Private::FImageDataStorage::CopyFrom(const FImageDataStorage & Other)
```

[Разбор связанной реализации](symbols-0528.md#sym-527655)

<a id="sym-525520"></a>

## UE::Mutable::Private::FImageDataStorage::GetNumLODs

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 93 · function

```
int32 UE::Mutable::Private::FImageDataStorage::GetNumLODs() const
```

AST · строки 93–96

```
95 Возвращает NumLODs
```

<a id="sym-525521"></a>

## UE::Mutable::Private::FImageDataStorage::GetLOD

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 101 · prototype

```
TArrayView<const uint8> UE::Mutable::Private::FImageDataStorage::GetLOD(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527659)

Комментарий исходника

```
Get a const view to the data containing the LODIndex.
```

<a id="sym-525522"></a>

## UE::Mutable::Private::FImageDataStorage::GetLOD

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 106 · prototype

```
TArrayView<uint8> UE::Mutable::Private::FImageDataStorage::GetLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0528.md#sym-527660)

Комментарий исходника

```
Get a view to the data containing the LODIndex.
```

<a id="sym-525523"></a>

## UE::Mutable::Private::FImageDataStorage::SetNumLODs

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 112 · prototype

```
void UE::Mutable::Private::FImageDataStorage::SetNumLODs(int32 InNumLODs,EInitializationType InitType=EInitializationType::NotInitialized)
```

[Разбор связанной реализации](symbols-0528.md#sym-527656)

Комментарий исходника

```
Change the number of lods in the image. If InNumLODs is smaller than the current lod count, 
LODs are dropped from the tail up.
```

<a id="sym-525524"></a>

## UE::Mutable::Private::FImageDataStorage::DropLODs

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 117 · prototype

```
void UE::Mutable::Private::FImageDataStorage::DropLODs(int32 NumLODsToDrop)
```

[Разбор связанной реализации](symbols-0528.md#sym-527657)

Комментарий исходника

```
Remove NumLODsToDrop starting form LOD 0. The resulting image will be smaller.
```

<a id="sym-525525"></a>

## UE::Mutable::Private::FImageDataStorage::ResizeLOD

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 122 · prototype

```
void UE::Mutable::Private::FImageDataStorage::ResizeLOD(int32 LODIndex,int32 NewSizeBytes,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

[Разбор связанной реализации](symbols-0528.md#sym-527658)

Комментарий исходника

```
Resizes LODIndex Data to NewSizeBytes
```

<a id="sym-525526"></a>

## UE::Mutable::Private::FImageDataStorage::GetInternalArray

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 124 · function

```
const FImageArray & UE::Mutable::Private::FImageDataStorage::GetInternalArray(int32 LODIndex) const
```

Границы Ctags · строки 124–129

```
126 Вызывает check(!IsVoid())
127 Вызывает check(LODIndex < NumLODs)
128 Возвращает Buffers[FMath::Min(LODIndex, ComputeFirstCompactedTailLOD())]
```

<a id="sym-525527"></a>

## UE::Mutable::Private::FImageDataStorage::GetInternalArray

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 131 · function

```
FImageArray & UE::Mutable::Private::FImageDataStorage::GetInternalArray(int32 LODIndex)
```

Границы Ctags · строки 131–136

```
133 Вызывает check(!IsVoid())
134 Вызывает check(LODIndex < NumLODs)
135 Возвращает Buffers[FMath::Min(LODIndex, ComputeFirstCompactedTailLOD())]
```

<a id="sym-525528"></a>

## UE::Mutable::Private::FImageDataStorage::ComputeFirstCompactedTailLOD

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 138 · function

```
int32 UE::Mutable::Private::FImageDataStorage::ComputeFirstCompactedTailLOD() const
```

AST · строки 138–142

```
140 Объявляет — using namespace FImageDataStorageInternal;
141 Возвращает FMath::Max(0, ComputeNumLODsForSize(ImageSize) - NumLODsInCompactedTail)
```

<a id="sym-525529"></a>

## UE::Mutable::Private::FImageDataStorage::GetNumBatches

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 147 · prototype

```
int32 UE::Mutable::Private::FImageDataStorage::GetNumBatches(int32 BatchSizeInElems,int32 BatchElemSizeInBytes) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527662)

Комментарий исходника

```
Stateless iteration in batches.
```

<a id="sym-525530"></a>

## UE::Mutable::Private::FImageDataStorage::GetBatch

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 148 · prototype

```
TArrayView<const uint8> UE::Mutable::Private::FImageDataStorage::GetBatch(int32 BatchId,int32 BatchSizeInElems,int32 BatchElemSizeInBytes) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527663)

<a id="sym-525531"></a>

## UE::Mutable::Private::FImageDataStorage::GetBatch

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 149 · prototype

```
TArrayView<uint8> UE::Mutable::Private::FImageDataStorage::GetBatch(int32 BatchId,int32 BatchSizeInElems,int32 BatchElemSizeInBytes)
```

[Разбор связанной реализации](symbols-0528.md#sym-527664)

<a id="sym-525532"></a>

## UE::Mutable::Private::FImageDataStorage::GetNumBatchesFirstLODOffset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 159 · prototype

```
int32 UE::Mutable::Private::FImageDataStorage::GetNumBatchesFirstLODOffset(int32 BatchSizeInElems,int32 BatchElemSizeInBytes,int32 OffsetInBytes) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527665)

Комментарий исходника

```
Returns the number of batches GetBatchFirtsLODOffet will admit and that will cover
the first LOD buffer with OffsetInBytes removed from the front. 

A batch cannot be larger than BatchElemsSize. The last batch of a buffer will be smaller if 
BatchSizeInElems*BatchElemSizeInBytes is not multiple of the buffer size.
```

<a id="sym-525533"></a>

## UE::Mutable::Private::FImageDataStorage::GetBatchFirstLODOffset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 168 · prototype

```
TArrayView<const uint8> UE::Mutable::Private::FImageDataStorage::GetBatchFirstLODOffset(int32 BatchId,int32 BatchSizeInElems,int32 BatchElemSizeInBytes,int32 OffsetInBytes) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527666)

Комментарий исходника

```
Returns a non modifiable view to the portion of the first LOD buffer with OffsetInBytes for the BatchId 

A batch cannot be larger than BatchElemsSize. The last batch of a buffer will be smaller if 
BatchSizeInElems*BatchElemSizeInBytes is not multiple of the buffer size.
```

<a id="sym-525534"></a>

## UE::Mutable::Private::FImageDataStorage::GetBatchFirstLODOffset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 173 · prototype

```
TArrayView<uint8> UE::Mutable::Private::FImageDataStorage::GetBatchFirstLODOffset(int32 BatchId,int32 BatchSizeInElems,int32 BatchElemSizeInBytes,int32 OffsetInBytes=0)
```

[Разбор связанной реализации](symbols-0528.md#sym-527667)

Комментарий исходника

```
Non const version of GetBatchFirstLODOffset().
```

<a id="sym-525535"></a>

## UE::Mutable::Private::FImageDataStorage::GetNumBatchesLODRange

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 180 · prototype

```
int32 UE::Mutable::Private::FImageDataStorage::GetNumBatchesLODRange(int32 BatchSizeInElems,int32 BatchElemSizeInBytes,int32 LODBegin,int32 LODEnd) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527661)

Комментарий исходника

```
Returns the number of batches GetBatchLODRange will admit and that will cover
the [LODBegin, LODEnd) range.
```

<a id="sym-525536"></a>

## UE::Mutable::Private::FImageDataStorage::GetBatchLODRange

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 189 · prototype

```
TArrayView<const uint8> UE::Mutable::Private::FImageDataStorage::GetBatchLODRange(int32 BatchId,int32 BatchSizeInElems,int32 BatchElemSizeInBytes,int32 LODBegin,int32 LODEnd) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527668)

Комментарий исходника

```
Returns a non modifiable view to the portion of the [LODBegin, LODEnd) for the BatchId. 

A batch cannot be larger than BatchElemsSize. The last batch of a buffer will be smaller if 
BatchSizeInElems*BatchElemSizeInBytes is not multiple of the buffer size.
```

<a id="sym-525537"></a>

## UE::Mutable::Private::FImageDataStorage::GetBatchLODRange

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 194 · prototype

```
TArrayView<uint8> UE::Mutable::Private::FImageDataStorage::GetBatchLODRange(int32 BatchId,int32 BatchSizeInElems,int32 BatchElemSizeInBytes,int32 LODBegin,int32 LODEnd)
```

[Разбор связанной реализации](symbols-0528.md#sym-527669)

Комментарий исходника

```
Non const version of GetBatchLODRange().
```

<a id="sym-525538"></a>

## UE::Mutable::Private::FImageDataStorage::GetAllocatedSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 196 · prototype

```
int32 UE::Mutable::Private::FImageDataStorage::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527670)

<a id="sym-525539"></a>

## UE::Mutable::Private::FImageDataStorage::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 197 · prototype

```
int32 UE::Mutable::Private::FImageDataStorage::GetDataSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527671)

<a id="sym-525540"></a>

## UE::Mutable::Private::FImageDataStorage::IsEmpty

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 203 · prototype

```
bool UE::Mutable::Private::FImageDataStorage::IsEmpty() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527672)

Комментарий исходника

```
Returns true if all buffers are empty. This can be true after initialization for image formats that report 
BytesPerBlock 0, e.g., RLE formats. If not initialized will also return true.
```

<a id="sym-525541"></a>

## UE::Mutable::Private::FImageDataStorage::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 205 · prototype

```
void UE::Mutable::Private::FImageDataStorage::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527673)

<a id="sym-525542"></a>

## UE::Mutable::Private::FImageDataStorage::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageDataStorage.h, строка 206 · prototype

```
void UE::Mutable::Private::FImageDataStorage::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527674)

<a id="sym-525543"></a>

## UE::Mutable::Private::GetMostGenericFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImagePrivate.h, строка 10 · function

```
EImageFormat UE::Mutable::Private::GetMostGenericFormat(EImageFormat FormatA,EImageFormat FormatB)
```

AST · строки 10–51

```
12 Если (FormatA == FormatB)
14   Возвращает FormatA
17 Если (FormatA == EImageFormat::None)
19   Возвращает FormatA
22 Если (FormatB == EImageFormat::None)
24   Возвращает FormatB
27 Если (GetImageFormatData(FormatA).Channels > GetImageFormatData(FormatB).Channels)
29   Возвращает FormatA
32 Если (GetImageFormatData(FormatB).Channels > GetImageFormatData(FormatA).Channels)
34   Возвращает FormatB
37 Если (FormatA == EImageFormat::BC2 || FormatA == EImageFormat::BC3 || FormatA == EImageFormat::ASTC_4x4_RGBA_LDR || FormatA == EImageFormat::ASTC_6x6_RGBA_LDR || FormatA == EImageFormat::ASTC_8x8_RGBA_LDR || FormatA == EImageFormat::ASTC_10x10_RGBA_LDR)
40   Возвращает FormatA
43 Если (FormatB == EImageFormat::BC2 || FormatB == EImageFormat::BC3 || FormatB == EImageFormat::ASTC_4x4_RGBA_LDR || FormatB == EImageFormat::ASTC_6x6_RGBA_LDR || FormatB == EImageFormat::ASTC_8x8_RGBA_LDR || FormatB == EImageFormat::ASTC_10x10_RGBA_LDR)
47   Возвращает FormatB
50 Возвращает FormatA
```

<a id="sym-525544"></a>

## UE::Mutable::Private::GetRGBOrRGBAFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImagePrivate.h, строка 53 · function

```
EImageFormat UE::Mutable::Private::GetRGBOrRGBAFormat(EImageFormat InFormat)
```

AST · строки 53–81

```
55 Записывает в InFormat значение GetUncompressedFormat(InFormat)
57 Если (InFormat == EImageFormat::None)
59   Возвращает InFormat
62 Выбор ветви — switch (InFormat)
64   Ветка EImageFormat::L_UByte
66     Возвращает EImageFormat::RGB_UByte
68   Ветка EImageFormat::RGB_UByte
69   Ветка EImageFormat::RGBA_UByte
70   Ветка EImageFormat::BGRA_UByte
72     Возвращает InFormat
74   Ветка default
76     Вызывает unimplemented()
80 Возвращает EImageFormat::None
```

<a id="sym-525545"></a>

## UE::Mutable::Private::IsCompressedFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImagePrivate.h, строка 86 · function

```
bool UE::Mutable::Private::IsCompressedFormat(EImageFormat Format)
```

AST · строки 86–89

```
88 Возвращает Format != GetUncompressedFormat(Format)
```

<a id="sym-525546"></a>

## UE::Mutable::Private::IsBlockCompressedFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImagePrivate.h, строка 92 · function

```
bool UE::Mutable::Private::IsBlockCompressedFormat(EImageFormat Format)
```

AST · строки 92–95

```
94 Возвращает GetImageFormatData(Format).PixelsPerBlockX > 1 && Format != GetUncompressedFormat(Format)
```

<a id="sym-525547"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 72 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(EImageFormat)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525548"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 74 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const EImageFormat & Format)
```

AST · строки 74–77

```
76 Возвращает static_cast<uint32>(Format)
```

<a id="sym-525549"></a>

## UE::Mutable::Private::FImageDesc::FImageDesc

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 81 · function

```
UE::Mutable::Private::FImageDesc::FImageDesc()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-525550"></a>

## UE::Mutable::Private::FImageDesc::FImageDesc

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 85 · function

```
UE::Mutable::Private::FImageDesc::FImageDesc(const FImageSize & InSize,EImageFormat InFormat,EImageFormat InFormatIfAlpha,uint8 InLods)
```

AST · строки 85–91

```
86 Инициализирует — : m_size(InSize) , m_format(InFormat) , FormatIfAlpha(InFormatIfAlpha) , m_lods(InLods)
90 Пустое тело функции.
```

<a id="sym-525551"></a>

## UE::Mutable::Private::FImageDesc::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 106 · function

```
bool UE::Mutable::Private::FImageDesc::operator ==(const FImageDesc & Other) const
```

AST · строки 106–113

```
108 Возвращает m_size == Other.m_size && m_format == Other.m_format && FormatIfAlpha == Other.FormatIfAlpha && m_lods == Other.m_lods
```

<a id="sym-525552"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 115 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FImageDesc & Desc)
```

AST · строки 115–123

```
117 Объявляет — uint32 Result = GetTypeHash(Desc.m_size);
118 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Desc.m_format))
119 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Desc.FormatIfAlpha))
120 Записывает в Result значение HashCombineFast(Result, GetTypeHash(Desc.m_lods))
122 Возвращает Result
```

<a id="sym-525553"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 153 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(EBlendType)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525554"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 162 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(EAddressMode)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525555"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 164 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const EAddressMode & Mode)
```

AST · строки 164–167

```
166 Возвращает static_cast<uint32>(Mode)
```

<a id="sym-525556"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 174 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(EMipmapFilterType)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525557"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 185 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(ECompositeImageMode)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525558"></a>

## UE::Mutable::Private::uint32

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 193 · prototype

```
static_assert (<=(1<<3),"ESampligMethod enum cannot hold more than 8 values") UE::Mutable::Private::uint32(ESamplingMethod::MaxValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-525559"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 194 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(ESamplingMethod)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525560"></a>

## UE::Mutable::Private::uint32

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 208 · prototype

```
static_assert (<=(1<<3),"EMinFilterMethod enum cannot hold more than 8 values") UE::Mutable::Private::uint32(EMinFilterMethod::MaxValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-525561"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 209 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(EMinFilterMethod)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525562"></a>

## UE::Mutable::Private::FImageFormatData::FImageFormatData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 216 · function

```
UE::Mutable::Private::FImageFormatData::FImageFormatData(uint8 InPixelsPerBlockX=0,uint8 InPixelsPerBlockY=0,uint16 InBytesPerBlock=0,uint16 InChannels=0)
```

AST · строки 216–228

```
224 Записывает в PixelsPerBlockX значение InPixelsPerBlockX
225 Записывает в PixelsPerBlockY значение InPixelsPerBlockY
226 Записывает в BytesPerBlock значение InBytesPerBlock
227 Записывает в Channels значение InChannels
```

<a id="sym-525563"></a>

## UE::Mutable::Private::FImageFormatData::FImageFormatData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 230 · function

```
UE::Mutable::Private::FImageFormatData::FImageFormatData(uint8 InPixelsPerBlockX,uint8 InPixelsPerBlockY,uint16 InBytesPerBlock,uint16 InChannels,std::initializer_list<uint8> BlackBlockInit)
```

AST · строки 230–244

```
238 Инициализирует — : FImageFormatData(InPixelsPerBlockX, InPixelsPerBlockY, InBytesPerBlock, InChannels)
240 Вызывает check(MAX_BYTES_PER_BLOCK >= BlackBlockInit.size())
242 Объявляет — const SIZE_T SanitizedBlockSize = FMath::Min<SIZE_T>(MAX_BYTES_PER_BLOCK, BlackBlockInit.size());
243 Вызывает FMemory::Memcpy(BlackBlock, BlackBlockInit.begin(), SanitizedBlockSize)
```

<a id="sym-525564"></a>

## UE::Mutable::Private::GetImageFormatData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 261 · prototype

```
const FImageFormatData & UE::Mutable::Private::GetImageFormatData(EImageFormat format)
```

[Разбор связанной реализации](symbols-0528.md#sym-527739)

<a id="sym-525565"></a>

## UE::Mutable::Private::FMipmapGenerationSettings::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 268 · prototype

```
UE_API void UE::Mutable::Private::FMipmapGenerationSettings::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527740)

<a id="sym-525566"></a>

## UE::Mutable::Private::FMipmapGenerationSettings::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ImageTypes.h, строка 269 · prototype

```
UE_API void UE::Mutable::Private::FMipmapGenerationSettings::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527741)

<a id="sym-525567"></a>

## UE::Mutable::Private::FInstance::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 59 · prototype

```
UE_API UE::Mutable::Private::TManagedPtr<FInstance> UE::Mutable::Private::FInstance::Clone() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527742)

Комментарий исходника

```
! Clone this instance
```

<a id="sym-525568"></a>

## UE::Mutable::Private::FInstance::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 62 · prototype

```
UE_API int32 UE::Mutable::Private::FInstance::GetDataSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527743)

Комментарий исходника

```
Resource interface
```

<a id="sym-525569"></a>

## UE::Mutable::Private::FInstance::GetComponentCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 69 · prototype

```
UE_API int32 UE::Mutable::Private::FInstance::GetComponentCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527744)

Комментарий исходника

```
! Get the number of components of this instance.
```

<a id="sym-525570"></a>

## UE::Mutable::Private::FInstance::GetComponentId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 73 · prototype

```
UE_API FComponentId UE::Mutable::Private::FInstance::GetComponentId(int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527745)

Комментарий исходника

```
! Get the Id of a component
! \param ComponentIndex Index of the component, from 0 to GetComponentCount()-1
```

<a id="sym-525571"></a>

## UE::Mutable::Private::FInstance::GetSkeletalMeshId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 75 · prototype

```
UE_API FSkeletalMeshId UE::Mutable::Private::FInstance::GetSkeletalMeshId(int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527746)

<a id="sym-525572"></a>

## UE::Mutable::Private::FInstance::GetOverlayMaterialId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 79 · prototype

```
UE_API FMaterialId UE::Mutable::Private::FInstance::GetOverlayMaterialId(int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527747)

Комментарий исходника

```
! Get the index of the overlay material.
! \param ComponentIndex Index of the component, from 0 to GetComponentCount()-1
```

<a id="sym-525573"></a>

## UE::Mutable::Private::FInstance::GetOverrideMaterialCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 81 · prototype

```
UE_API int32 UE::Mutable::Private::FInstance::GetOverrideMaterialCount(int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527748)

<a id="sym-525574"></a>

## UE::Mutable::Private::FInstance::GetOverrideMaterialSlotSlotName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 83 · prototype

```
UE_API FName UE::Mutable::Private::FInstance::GetOverrideMaterialSlotSlotName(int32 ComponentIndex,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527749)

<a id="sym-525575"></a>

## UE::Mutable::Private::FInstance::GetOverrideMaterialId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 85 · prototype

```
UE_API FMaterialId UE::Mutable::Private::FInstance::GetOverrideMaterialId(int32 ComponentIndex,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527750)

<a id="sym-525576"></a>

## UE::Mutable::Private::FInstance::GetOverlayMaterialCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 87 · prototype

```
UE_API int32 UE::Mutable::Private::FInstance::GetOverlayMaterialCount(int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527751)

<a id="sym-525577"></a>

## UE::Mutable::Private::FInstance::GetOverlayMaterialSlotSlotName

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 89 · prototype

```
UE_API FName UE::Mutable::Private::FInstance::GetOverlayMaterialSlotSlotName(int32 ComponentIndex,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527752)

<a id="sym-525578"></a>

## UE::Mutable::Private::FInstance::GetOverlayMaterialId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 91 · prototype

```
UE_API FMaterialId UE::Mutable::Private::FInstance::GetOverlayMaterialId(int32 ComponentIndex,int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527753)

<a id="sym-525579"></a>

## UE::Mutable::Private::FInstance::GetExtensionDataCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 94 · prototype

```
UE_API int32 UE::Mutable::Private::FInstance::GetExtensionDataCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527754)

Комментарий исходника

```
! Get the number of ExtensionData values in a component
```

<a id="sym-525580"></a>

## UE::Mutable::Private::FInstance::AddComponent

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 96 · prototype

```
int32 UE::Mutable::Private::FInstance::AddComponent()
```

[Разбор связанной реализации](symbols-0528.md#sym-527755)

<a id="sym-525581"></a>

## UE::Mutable::Private::FInstance::SetSkeletalMeshId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 98 · prototype

```
void UE::Mutable::Private::FInstance::SetSkeletalMeshId(int32 ComponentIndex,const FSkeletalMeshId & SkeletalMeshId)
```

[Разбор связанной реализации](symbols-0528.md#sym-527756)

<a id="sym-525582"></a>

## UE::Mutable::Private::FInstance::SetOverlayMaterialId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 100 · prototype

```
void UE::Mutable::Private::FInstance::SetOverlayMaterialId(int32 ComponentIndex,const FMaterialId & MaterialId)
```

[Разбор связанной реализации](symbols-0528.md#sym-527757)

<a id="sym-525583"></a>

## UE::Mutable::Private::FInstance::AddOverrideMaterial

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 102 · prototype

```
void UE::Mutable::Private::FInstance::AddOverrideMaterial(int32 ComponentIndex,const FName & SlotName,const FMaterialId & MaterialId)
```

[Разбор связанной реализации](symbols-0528.md#sym-527758)

<a id="sym-525584"></a>

## UE::Mutable::Private::FInstance::AddOverlayMaterial

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Instance.h, строка 104 · prototype

```
void UE::Mutable::Private::FInstance::AddOverlayMaterial(int32 ComponentIndex,const FName & SlotName,const FMaterialId & MaterialId)
```

[Разбор связанной реализации](symbols-0528.md#sym-527759)

<a id="sym-525585"></a>

## UE::Mutable::Private::FLOD::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/LOD.h, строка 17 · function

```
int32 UE::Mutable::Private::FLOD::GetDataSize() const
```

AST · строки 17–17

```
17 Возвращает 0
```

<a id="sym-525586"></a>

## UE::Mutable::Private::FLOD::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/LOD.h, строка 19 · function

```
TManagedPtr<FLOD> UE::Mutable::Private::FLOD::Clone() const
```

AST · строки 19–25

```
21 Объявляет — TManagedPtr<FLOD> New = MakeManaged<FLOD>();
22 Записывает в New->Meshes значение Meshes
24 Возвращает New
```

<a id="sym-525587"></a>

## UE::Mutable::Private::FLayoutBlock::FLayoutBlock

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 73 · function

```
UE::Mutable::Private::FLayoutBlock::FLayoutBlock(FIntVector2 InMin={},FIntVector2 InSize={})
```

AST · строки 73–82

```
75 Записывает в Min значение InMin
76 Записывает в Size значение InSize
77 Записывает в Id значение InvalidBlockId
78 Записывает в Priority значение 0
79 Записывает в bReduceBothAxes значение false
80 Записывает в bReduceByTwo значение false
81 Записывает в UnusedPadding значение 0
```

<a id="sym-525588"></a>

## UE::Mutable::Private::FLayoutBlock::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 85 · function

```
bool UE::Mutable::Private::FLayoutBlock::operator ==(const FLayoutBlock & o) const
```

AST · строки 85–88

```
87 Возвращает (Id == o.Id) && IsSimilar(o)
```

<a id="sym-525589"></a>

## UE::Mutable::Private::FLayoutBlock::IsSimilar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 90 · function

```
bool UE::Mutable::Private::FLayoutBlock::IsSimilar(const FLayoutBlock & o) const
```

AST · строки 90–99

```
93 Возвращает (Min == o.Min) && (Size == o.Size) && (Priority == o.Priority) && (bReduceBothAxes == o.bReduceBothAxes) && (bReduceByTwo == o.bReduceByTwo) && (MaskIndex==o.MaskIndex)
```

<a id="sym-525590"></a>

## UE::Mutable::Private::FLayout::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 141 · prototype

```
UE_API TManagedPtr<FLayout> UE::Mutable::Private::FLayout::Clone() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527764)

Комментарий исходника

```
! Deep clone this layout.
```

<a id="sym-525591"></a>

## UE::Mutable::Private::FLayout::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 144 · prototype

```
UE_API void UE::Mutable::Private::FLayout::Serialise(const FLayout * p,FOutputArchive & arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527762)

Комментарий исходника

```
! Serialisation
```

<a id="sym-525592"></a>

## UE::Mutable::Private::FLayout::StaticUnserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 145 · prototype

```
UE_API TManagedRef<FLayout> UE::Mutable::Private::FLayout::StaticUnserialise(FInputArchive & arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527763)

<a id="sym-525593"></a>

## UE::Mutable::Private::FLayout::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 148 · prototype

```
UE_API bool UE::Mutable::Private::FLayout::operator ==(const FLayout & other) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527765)

Комментарий исходника

```
! Full compare
```

<a id="sym-525594"></a>

## UE::Mutable::Private::FLayout::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 151 · prototype

```
UE_API int32 UE::Mutable::Private::FLayout::GetDataSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527766)

Комментарий исходника

```
Resource interface
```

<a id="sym-525595"></a>

## UE::Mutable::Private::FLayout::GetGridSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 158 · prototype

```
UE_API FIntPoint UE::Mutable::Private::FLayout::GetGridSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527767)

Комментарий исходника

```
! Get the resolution of the grid where the blocks are defined.
```

<a id="sym-525596"></a>

## UE::Mutable::Private::FLayout::SetGridSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 164 · prototype

```
UE_API void UE::Mutable::Private::FLayout::SetGridSize(int32 SizeX,int32 SizeY)
```

[Разбор связанной реализации](symbols-0528.md#sym-527768)

Комментарий исходника

```
! Get the resolution of the grid where the blocks are defined. It must be bigger than 0
! on each axis.
! \param sizeX width of the grid.
! \param sizeY height of the grid.
```

<a id="sym-525597"></a>

## UE::Mutable::Private::FLayout::GetMaxGridSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 169 · prototype

```
UE_API void UE::Mutable::Private::FLayout::GetMaxGridSize(int32 * SizeX,int32 * SizeY) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527769)

Комментарий исходника

```
! Get the maximum resolution of the grid where the blocks are defined.
! \param[out] pSizeX The integer pointed by this will be set to the width of the grid.
! \param[out] pSizeY The integer pointed by this will be set to the height of the grid.
```

<a id="sym-525598"></a>

## UE::Mutable::Private::FLayout::SetMaxGridSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 175 · prototype

```
UE_API void UE::Mutable::Private::FLayout::SetMaxGridSize(int32 SizeX,int32 SizeY)
```

[Разбор связанной реализации](symbols-0528.md#sym-527770)

Комментарий исходника

```
! Get the maximum resolution of the grid where the blocks are defined. It must be bigger than 0
! on each axis.
! \param sizeX width of the grid.
! \param sizeY height of the grid.
```

<a id="sym-525599"></a>

## UE::Mutable::Private::FLayout::GetBlockCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 178 · prototype

```
UE_API int32 UE::Mutable::Private::FLayout::GetBlockCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527771)

Комментарий исходника

```
! Return the number of blocks in this layout.
```

<a id="sym-525600"></a>

## UE::Mutable::Private::FLayout::SetBlockCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 182 · prototype

```
UE_API void UE::Mutable::Private::FLayout::SetBlockCount(int32)
```

[Разбор связанной реализации](symbols-0528.md#sym-527772)

Комментарий исходника

```
! Set the number of blocks in this layout.
! The existing blocks will be kept as much as possible. The new blocks will be undefined.
```

<a id="sym-525601"></a>

## UE::Mutable::Private::FLayout::SetLayoutPackingStrategy

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 186 · prototype

```
UE_API void UE::Mutable::Private::FLayout::SetLayoutPackingStrategy(EPackStrategy)
```

[Разбор связанной реализации](symbols-0528.md#sym-527773)

Комментарий исходника

```
! Set the texture layout packing strategy
! By default the texture layout packing strategy is set to resizable layout
```

<a id="sym-525602"></a>

## UE::Mutable::Private::FLayout::GetLayoutPackingStrategy

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 189 · prototype

```
UE_API EPackStrategy UE::Mutable::Private::FLayout::GetLayoutPackingStrategy() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527774)

Комментарий исходника

```
! Set the texture layout packing strategy
```

<a id="sym-525603"></a>

## UE::Mutable::Private::FLayout::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 196 · prototype

```
UE_API void UE::Mutable::Private::FLayout::Serialise(FOutputArchive & arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527775)

Комментарий исходника

```
!
```

<a id="sym-525604"></a>

## UE::Mutable::Private::FLayout::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 199 · prototype

```
UE_API void UE::Mutable::Private::FLayout::Unserialise(FInputArchive & arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527776)

Комментарий исходника

```
!
```

<a id="sym-525605"></a>

## UE::Mutable::Private::FLayout::IsSimilar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 202 · prototype

```
UE_API bool UE::Mutable::Private::FLayout::IsSimilar(const FLayout & o) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527777)

Комментарий исходника

```
!
```

<a id="sym-525606"></a>

## UE::Mutable::Private::FLayout::FindBlock

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 205 · prototype

```
UE_API int32 UE::Mutable::Private::FLayout::FindBlock(uint64 Id) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527778)

Комментарий исходника

```
Find a block by id. This converts the "absolute" id to a relative index to the layout blocks. Return -1 if not found.
```

<a id="sym-525607"></a>

## UE::Mutable::Private::FLayout::IsSingleBlockAndFull

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 208 · prototype

```
UE_API bool UE::Mutable::Private::FLayout::IsSingleBlockAndFull() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527779)

Комментарий исходника

```
! Return true if the layout is a single block filling all area.
```

<a id="sym-525608"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 211 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FLayoutBlock)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-525609"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Layout.h, строка 212 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FLayoutBlock)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-525610"></a>

## UE::Mutable::Private::ManagedPointerInternal::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 54 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::ENUM_CLASS_FLAGS(EReferenceControllerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-525611"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::~FReferenceControllerBase

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 71 · function

```
UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::~FReferenceControllerBase()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-525612"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::DeleteObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 75 · prototype

```
void UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::DeleteObject()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-525613"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsUniqueReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 77 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsUniqueReference() const
```

AST · строки 77–82

```
79 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
81 Возвращает StrongRefCount + WeakRefCount == 1
```

<a id="sym-525614"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsUniqueStrong

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 84 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsUniqueStrong() const
```

AST · строки 84–89

```
86 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
88 Возвращает StrongRefCount == 1
```

<a id="sym-525615"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsUniqueWeak

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 91 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsUniqueWeak() const
```

AST · строки 91–96

```
93 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
95 Возвращает WeakRefCount == 1 && StrongRefCount == 0
```

<a id="sym-525616"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::AddStrongReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 98 · function

```
void UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::AddStrongReference()
```

AST · строки 98–103

```
100 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
102 Операция — ++StrongRefCount
```

<a id="sym-525617"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::ConditionallyAddStrongReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 105 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::ConditionallyAddStrongReference()
```

AST · строки 105–116

```
107 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
109 Если (EnumHasAnyFlags(Flags, EReferenceControllerFlags::Deleted))
111   Возвращает false
114 Операция — ++StrongRefCount
115 Возвращает true
```

<a id="sym-525618"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::GetStrongReferenceCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 118 · function

```
int32 UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::GetStrongReferenceCount()
```

AST · строки 118–128

```
120 Объявляет — int32 Result = 0;
123 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
124 Записывает в Result значение StrongRefCount
127 Возвращает Result
```

<a id="sym-525619"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::ReleaseStrongReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 130 · function

```
void UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::ReleaseStrongReference()
```

AST · строки 130–155

```
132 Объявляет — bool bDeleteObject = false;
133 Объявляет — bool bDeleteThisController = false;
135 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
136 Операция — --StrongRefCount
138 Если (StrongRefCount + WeakRefCount == 0)
140   Записывает в bDeleteThisController значение true
141   Записывает в bDeleteObject значение !EnumHasAnyFlags(Flags, EReferenceControllerFlags::Deleted)
142   Вызывает EnumAddFlags(Flags, EReferenceControllerFlags::Deleted)
146 Если (bDeleteObject)
148   Вызывает DeleteObject()
151 Если (bDeleteThisController)
153   Операция — delete this
```

<a id="sym-525620"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::AddWeakReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 157 · function

```
void UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::AddWeakReference()
```

AST · строки 157–162

```
159 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
161 Операция — ++WeakRefCount
```

<a id="sym-525621"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::ReleaseWeakReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 164 · function

```
void UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::ReleaseWeakReference()
```

AST · строки 164–189

```
166 Объявляет — bool bDeleteObject = false;
167 Объявляет — bool bDeleteThisController = false;
169 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
170 Операция — --WeakRefCount
172 Если (StrongRefCount + WeakRefCount == 0)
174   Записывает в bDeleteObject значение !EnumHasAnyFlags(Flags, EReferenceControllerFlags::Deleted)
175   Записывает в bDeleteThisController значение true
176   Вызывает EnumAddFlags(Flags, EReferenceControllerFlags::Deleted)
180 Если (bDeleteObject)
182   Вызывает DeleteObject()
185 Если (bDeleteThisController)
187   Операция — delete this
```

<a id="sym-525622"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::TryDeleteObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 191 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::TryDeleteObject()
```

AST · строки 191–212

```
193 Объявляет — bool bDeleteObject = false;
195 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
197 Если (StrongRefCount == 1)
199   Вызывает checkSlow(!EnumHasAnyFlags(Flags, EReferenceControllerFlags::Deleted))
201   Записывает в bDeleteObject значение true
202   Вызывает EnumAddFlags(Flags, EReferenceControllerFlags::Deleted)
206 Если (bDeleteObject)
208   Вызывает DeleteObject()
211 Возвращает bDeleteObject
```

<a id="sym-525623"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsDeleted

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 214 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsDeleted() const
```

AST · строки 214–219

```
216 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
218 Возвращает EnumHasAnyFlags(Flags, EReferenceControllerFlags::Deleted)
```

<a id="sym-525624"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::SetNull

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 221 · function

```
void UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::SetNull()
```

AST · строки 221–227

```
224 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
226 Возвращает EnumAddFlags(Flags, EReferenceControllerFlags::Null)
```

<a id="sym-525625"></a>

## UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsNull

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 229 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FReferenceControllerBase::IsNull() const
```

AST · строки 229–234

```
231 Объявляет — UE::TScopeLock<UE::FMutex> LockGuard(Lock);
233 Возвращает EnumHasAnyFlags(Flags, EReferenceControllerFlags::Null)
```

<a id="sym-525626"></a>

## UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::TIntrusiveReferenceController

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 245 · function

```
UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::TIntrusiveReferenceController(ArgTypes &&...Args)
```

AST · строки 245–248

```
247 Операция — ::new ((void*)&ObjectStorage) ObjectType(Forward<ArgTypes>(Args)...)
```

<a id="sym-525627"></a>

## UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::DeleteObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 250 · function

```
void UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::DeleteObject()
```

AST · строки 250–253

```
252 Вызывает DestructItem((ObjectType*)&ObjectStorage)
```

<a id="sym-525628"></a>

## UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::GetObjectPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 255 · function

```
ObjectType * UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::GetObjectPtr() const
```

AST · строки 255–258

```
257 Возвращает (ObjectType*)&ObjectStorage
```

<a id="sym-525629"></a>

## UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::TIntrusiveReferenceController

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 261 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::TIntrusiveReferenceController(const TIntrusiveReferenceController &)
```

Явное объявление · строки 261–261

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-525630"></a>

## UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 262 · prototype

```
TIntrusiveReferenceController & UE::Mutable::Private::ManagedPointerInternal::TIntrusiveReferenceController::operator =(const TIntrusiveReferenceController &)
```

Явное объявление · строки 262–262

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-525631"></a>

## UE::Mutable::Private::ManagedPointerInternal::TNullReferenceController::TNullReferenceController

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 270 · function

```
UE::Mutable::Private::ManagedPointerInternal::TNullReferenceController::TNullReferenceController()
```

Передаёт управление SetNull без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает SetNull()
```

<a id="sym-525632"></a>

## UE::Mutable::Private::ManagedPointerInternal::TNullReferenceController::DeleteObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 275 · function

```
void UE::Mutable::Private::ManagedPointerInternal::TNullReferenceController::DeleteObject()
```

AST · строки 275–277

```
276 Пустое тело функции.
```

<a id="sym-525633"></a>

## UE::Mutable::Private::ManagedPointerInternal::TNullReferenceController::GetObjectPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 279 · function

```
ObjectType * UE::Mutable::Private::ManagedPointerInternal::TNullReferenceController::GetObjectPtr() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 279–282

```
281 Возвращает nullptr
```

<a id="sym-525634"></a>

## UE::Mutable::Private::ManagedPointerInternal::NewIntrusiveReferenceController

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 286 · function

```
TIntrusiveReferenceController<ObjectType> * UE::Mutable::Private::ManagedPointerInternal::NewIntrusiveReferenceController(ArgsTypes &&...Args)
```

AST · строки 286–289

```
288 Возвращает new TIntrusiveReferenceController<ObjectType>(Forward<ArgsTypes>(Args)...)
```

<a id="sym-525635"></a>

## UE::Mutable::Private::ManagedPointerInternal::NewNullReferenceController

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 292 · function

```
TNullReferenceController<ObjectType> * UE::Mutable::Private::ManagedPointerInternal::NewNullReferenceController()
```

AST · строки 292–295

```
294 Возвращает new TNullReferenceController<ObjectType>()
```

<a id="sym-525636"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 310 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer()
```

[Разбор связанной реализации](symbols-0526.md#sym-525661)

Комментарий исходника

```
Constructor for an empty strong referencer object
```

<a id="sym-525637"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 313 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(FReferenceControllerBase * InReferenceController)
```

[Разбор связанной реализации](symbols-0526.md#sym-525662)

Комментарий исходника

```
Constructor that counts a single reference to the specified object
```

<a id="sym-525638"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 316 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(const FStrongReferencer & Other)
```

[Разбор связанной реализации](symbols-0526.md#sym-525663)

Комментарий исходника

```
Copy constructor creates a new reference to the existing object
```

<a id="sym-525639"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 319 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(FStrongReferencer && Other)
```

[Разбор связанной реализации](symbols-0526.md#sym-525664)

Комментарий исходника

```
Move constructor creates no new references
```

<a id="sym-525640"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 325 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(const FWeakReferencer & OtherWeak)
```

[Разбор связанной реализации](symbols-0526.md#sym-525665)

Комментарий исходника

```
Creates a strong referencer object from a weak referencer object.  This will only result
in a valid object reference if the object already has at least one other strong referencer.
```

<a id="sym-525641"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 331 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(FWeakReferencer && OtherWeak)
```

[Разбор связанной реализации](symbols-0526.md#sym-525666)

Комментарий исходника

```
Creates a strong referencer object from a weak referencer object.  This will only result
in a valid object reference if the object already has at least one other strong referencer.
```

<a id="sym-525642"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::~FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 334 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::~FStrongReferencer()
```

[Разбор связанной реализации](symbols-0526.md#sym-525667)

Комментарий исходника

```
Destructor.
```

<a id="sym-525643"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 338 · prototype

```
FStrongReferencer & UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::operator =(const FStrongReferencer & Other)
```

[Разбор связанной реализации](symbols-0526.md#sym-525668)

Комментарий исходника

```
Assignment operator adds a reference to the assigned object.  If this counter was previously
referencing an object, that reference will be released.
```

<a id="sym-525644"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 343 · prototype

```
FStrongReferencer & UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::operator =(FStrongReferencer && Other)
```

[Разбор связанной реализации](symbols-0526.md#sym-525669)

Комментарий исходника

```
Move assignment operator adds no references to the assigned object.  If this counter was previously
referencing an object, that reference will be released.
```

<a id="sym-525645"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 350 · prototype

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsValid() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525671)

Комментарий исходника

```
Tests to see whether or not this strong counter contains a valid reference

@return  True if reference is valid
```

<a id="sym-525646"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsNull

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 352 · prototype

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsNull() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525672)

<a id="sym-525647"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::GetStrongReferenceCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 359 · prototype

```
int32 UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::GetStrongReferenceCount() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525673)

Комментарий исходника

```
Returns the number of strong references to this object (including this reference.)

@return  Number of strong references to the object (including this reference.)
```

<a id="sym-525648"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsUniqueReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 366 · prototype

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsUniqueReference() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525674)

Комментарий исходника

```
Returns true if this is the only reference to this object, weak or strong.

@return  True if there is only one reference to the object.
```

<a id="sym-525649"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsUniqueStrong

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 373 · prototype

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsUniqueStrong() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525675)

Комментарий исходника

```
Returns true if this the only strong reference to this object.

@return True if there is only one strong reference to the object.
```

<a id="sym-525650"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::TryDeleteObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 375 · prototype

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::TryDeleteObject()
```

[Разбор связанной реализации](symbols-0526.md#sym-525670)

<a id="sym-525651"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 397 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer()
```

[Разбор связанной реализации](symbols-0526.md#sym-525676)

Комментарий исходника

```
Default constructor with empty counter
```

<a id="sym-525652"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 400 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer(const FWeakReferencer & Other)
```

[Разбор связанной реализации](symbols-0526.md#sym-525677)

Комментарий исходника

```
Construct a weak referencer object from another weak referencer
```

<a id="sym-525653"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 403 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer(FWeakReferencer && Other)
```

[Разбор связанной реализации](symbols-0526.md#sym-525678)

Комментарий исходника

```
Construct a weak referencer object from an rvalue weak referencer
```

<a id="sym-525654"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 406 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer(const FStrongReferencer & OtherStrongRef)
```

[Разбор связанной реализации](symbols-0526.md#sym-525679)

Комментарий исходника

```
Construct a weak referencer object from a strong referencer object
```

<a id="sym-525655"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::~FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 409 · prototype

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::~FWeakReferencer()
```

[Разбор связанной реализации](symbols-0526.md#sym-525680)

Комментарий исходника

```
Destructor.
```

<a id="sym-525656"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 413 · prototype

```
FWeakReferencer & UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =(const FWeakReferencer & Other)
```

[Разбор связанной реализации](symbols-0526.md#sym-525681)

Комментарий исходника

```
Assignment operator from a weak referencer object.  If this counter was previously referencing an
object, that reference will be released.
```

<a id="sym-525657"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 417 · prototype

```
FWeakReferencer & UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =(FWeakReferencer && Other)
```

[Разбор связанной реализации](symbols-0526.md#sym-525682)

Комментарий исходника

```
Assignment operator from an rvalue weak referencer object.  If this counter was previously referencing an
object, that reference will be released.
```

<a id="sym-525658"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 421 · prototype

```
FWeakReferencer & UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =(const FStrongReferencer & OtherStrongRef)
```

[Разбор связанной реализации](symbols-0526.md#sym-525683)

Комментарий исходника

```
Assignment operator from a strong reference counter.  If this counter was previously referencing an
object, that reference will be released.
```

<a id="sym-525659"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 428 · prototype

```
bool UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::IsValid() const
```

[Разбор связанной реализации](symbols-0526.md#sym-525684)

Комментарий исходника

```
Tests to see whether or not this weak counter contains a valid reference

@return  True if reference is valid
```

<a id="sym-525660"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::AssignReferenceController

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 434 · prototype

```
void UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::AssignReferenceController(FReferenceControllerBase * NewReferenceController)
```

[Разбор связанной реализации](symbols-0526.md#sym-525685)

Комментарий исходника

```
Assigns a new reference controller to this counter object, first adding a reference to it, then
releasing the previous object.
```

<a id="sym-525661"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 447 · function

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer()
```

AST · строки 447–450

```
448 Инициализирует — : ReferenceController(nullptr)
449 Пустое тело функции.
```

<a id="sym-525662"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 452 · function

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(FReferenceControllerBase * InReferenceController)
```

AST · строки 452–455

```
453 Инициализирует — : ReferenceController(InReferenceController)
454 Пустое тело функции.
```

<a id="sym-525663"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 457 · function

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(const FStrongReferencer & Other)
```

AST · строки 457–466

```
458 Инициализирует — : ReferenceController(Other.ReferenceController)
462 Если (ReferenceController != nullptr)
464   Вызывает ReferenceController->AddStrongReference()
```

<a id="sym-525664"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 468 · function

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(FStrongReferencer && Other)
```

AST · строки 468–472

```
469 Инициализирует — : ReferenceController(Other.ReferenceController)
471 Записывает в Other.ReferenceController значение nullptr
```

<a id="sym-525665"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 474 · function

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(const FWeakReferencer & OtherWeak)
```

AST · строки 474–489

```
475 Инициализирует — : ReferenceController(OtherWeak.ReferenceController)
479 Если (ReferenceController != nullptr)
484   Если (!ReferenceController->ConditionallyAddStrongReference())
486     Записывает в ReferenceController значение nullptr
```

<a id="sym-525666"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 491 · function

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::FStrongReferencer(FWeakReferencer && OtherWeak)
```

AST · строки 491–511

```
492 Инициализирует — : ReferenceController(OtherWeak.ReferenceController)
496 Если (ReferenceController != nullptr)
501   Если (!ReferenceController->ConditionallyAddStrongReference())
503     Записывает в ReferenceController значение nullptr
508   Вызывает OtherWeak.ReferenceController->ReleaseWeakReference()
509   Записывает в OtherWeak.ReferenceController значение nullptr
```

<a id="sym-525667"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::~FStrongReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 513 · function

```
UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::~FStrongReferencer()
```

AST · строки 513–519

```
515 Если (ReferenceController != nullptr)
517   Вызывает ReferenceController->ReleaseStrongReference()
```

<a id="sym-525668"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 521 · function

```
FStrongReferencer & UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::operator =(const FStrongReferencer & Other)
```

Границы Ctags · строки 521–544

```
524 Объявляет — FReferenceControllerBase* NewReferenceController = Other.ReferenceController;
525 Если (NewReferenceController != ReferenceController)
528   Если (NewReferenceController != nullptr)
530     Вызывает NewReferenceController->AddStrongReference()
534   Если (ReferenceController != nullptr)
536     Вызывает ReferenceController->ReleaseStrongReference()
540   Записывает в ReferenceController значение NewReferenceController
543 Возвращает *this
```

<a id="sym-525669"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 546 · function

```
FStrongReferencer & UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::operator =(FStrongReferencer && Other)
```

Границы Ctags · строки 546–566

```
549 Объявляет — FReferenceControllerBase* NewReferenceController = Other.ReferenceController;
550 Объявляет — FReferenceControllerBase* OldReferenceController = ReferenceController;
552 Если (NewReferenceController != OldReferenceController)
555   Записывает в Other.ReferenceController значение nullptr
556   Записывает в ReferenceController значение NewReferenceController
559   Если (OldReferenceController != nullptr)
561     Вызывает OldReferenceController->ReleaseStrongReference()
565 Возвращает *this
```

<a id="sym-525670"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::TryDeleteObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 568 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::TryDeleteObject()
```

AST · строки 568–576

```
570 Если (ReferenceController)
572   Возвращает ReferenceController->TryDeleteObject()
575 Возвращает false
```

<a id="sym-525671"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 578 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsValid() const
```

Результат определяет оператор != для левого операнда ReferenceController и правого операнда nullptr.

AST · строки 578–581

```
580 Возвращает ReferenceController != nullptr
```

<a id="sym-525672"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsNull

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 583 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsNull() const
```

AST · строки 583–591

```
585 Если (ReferenceController)
587   Возвращает ReferenceController->IsNull()
590 Возвращает false
```

<a id="sym-525673"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::GetStrongReferenceCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 593 · function

```
int32 UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::GetStrongReferenceCount() const
```

AST · строки 593–596

```
595 Возвращает ReferenceController != nullptr ? ReferenceController->GetStrongReferenceCount() : 0
```

<a id="sym-525674"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsUniqueReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 598 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsUniqueReference() const
```

AST · строки 598–601

```
600 Возвращает ReferenceController != nullptr && ReferenceController->IsUniqueReference()
```

<a id="sym-525675"></a>

## UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsUniqueStrong

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 603 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FStrongReferencer::IsUniqueStrong() const
```

AST · строки 603–606

```
605 Возвращает ReferenceController != nullptr && ReferenceController->IsUniqueStrong()
```

<a id="sym-525676"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 609 · function

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer()
```

AST · строки 609–612

```
610 Инициализирует — : ReferenceController(nullptr)
611 Пустое тело функции.
```

<a id="sym-525677"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 614 · function

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer(const FWeakReferencer & Other)
```

AST · строки 614–622

```
615 Инициализирует — : ReferenceController(Other.ReferenceController)
618 Если (ReferenceController != nullptr)
620   Вызывает ReferenceController->AddWeakReference()
```

<a id="sym-525678"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 624 · function

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer(FWeakReferencer && Other)
```

AST · строки 624–628

```
625 Инициализирует — : ReferenceController(Other.ReferenceController)
627 Записывает в Other.ReferenceController значение nullptr
```

<a id="sym-525679"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 630 · function

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::FWeakReferencer(const FStrongReferencer & OtherStrongRef)
```

AST · строки 630–638

```
631 Инициализирует — : ReferenceController(OtherStrongRef.ReferenceController)
634 Если (ReferenceController != nullptr)
636   Вызывает ReferenceController->AddWeakReference()
```

<a id="sym-525680"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::~FWeakReferencer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 640 · function

```
UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::~FWeakReferencer()
```

AST · строки 640–648

```
642 Если (ReferenceController != nullptr)
646   Вызывает ReferenceController->ReleaseWeakReference()
```

<a id="sym-525681"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 650 · function

```
FWeakReferencer & UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =(const FWeakReferencer & Other)
```

Границы Ctags · строки 650–655

```
652 Вызывает AssignReferenceController(Other.ReferenceController)
654 Возвращает *this
```

<a id="sym-525682"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 657 · function

```
FWeakReferencer & UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =(FWeakReferencer && Other)
```

Границы Ctags · строки 657–669

```
659 Объявляет — FReferenceControllerBase* Temp = ReferenceController;
660 Записывает в ReferenceController значение Other.ReferenceController
661 Записывает в Other.ReferenceController значение nullptr
663 Если (Temp != nullptr)
665   Вызывает Temp->ReleaseWeakReference()
668 Возвращает *this
```

<a id="sym-525683"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 671 · function

```
FWeakReferencer & UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::operator =(const FStrongReferencer & OtherStrongRef)
```

Границы Ctags · строки 671–676

```
673 Вызывает AssignReferenceController(OtherStrongRef.ReferenceController)
675 Возвращает *this
```

<a id="sym-525684"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 678 · function

```
bool UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::IsValid() const
```

AST · строки 678–681

```
680 Возвращает ReferenceController != nullptr && !ReferenceController->IsDeleted()
```

<a id="sym-525685"></a>

## UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::AssignReferenceController

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 683 · function

```
void UE::Mutable::Private::ManagedPointerInternal::FWeakReferencer::AssignReferenceController(FReferenceControllerBase * NewReferenceController)
```

AST · строки 683–703

```
686 Если (NewReferenceController != ReferenceController)
689   Если (NewReferenceController != nullptr)
691     Вызывает NewReferenceController->AddWeakReference()
695   Если (ReferenceController != nullptr)
697     Вызывает ReferenceController->ReleaseWeakReference()
701   Записывает в ReferenceController значение NewReferenceController
```

<a id="sym-525686"></a>

## UE::Mutable::Private::ManagedPointerInternal::MakeManagedStrongRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 715 · function

```
TManagedRef<ObjectType> UE::Mutable::Private::ManagedPointerInternal::MakeManagedStrongRef(ObjectType * Object,FReferenceControllerBase * Controller)
```

AST · строки 715–718

```
717 Возвращает TManagedRef<ObjectType>(Object, Controller)
```

<a id="sym-525687"></a>

## UE::Mutable::Private::ManagedPointerInternal::MakeManagedNullPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 721 · function

```
TManagedPtr<ObjectType> UE::Mutable::Private::ManagedPointerInternal::MakeManagedNullPtr(FReferenceControllerBase * Controller)
```

AST · строки 721–724

```
723 Возвращает TManagedPtr<ObjectType>(Controller, FNullWithControllerTag{})
```

<a id="sym-525688"></a>

## UE::Mutable::Private::TManagedRef::TManagedRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 744 · function

```
UE::Mutable::Private::TManagedRef::TManagedRef(const TManagedRef<OtherType> & Other)
```

AST · строки 744–748

```
745 Инициализирует — : Object(Other.Object) , StrongReferenceState(Other.StrongReferenceState)
747 Пустое тело функции.
```

<a id="sym-525689"></a>

## UE::Mutable::Private::TManagedRef::TManagedRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 751 · function

```
UE::Mutable::Private::TManagedRef::TManagedRef(const TManagedRef & Other)
```

AST · строки 751–755

```
752 Инициализирует — : Object(Other.Object) , StrongReferenceState(Other.StrongReferenceState)
754 Пустое тело функции.
```

<a id="sym-525690"></a>

## UE::Mutable::Private::TManagedRef::TManagedRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 757 · function

```
UE::Mutable::Private::TManagedRef::TManagedRef(TManagedRef && Other)
```

AST · строки 757–764

```
758 Инициализирует — : Object(Other.Object) , StrongReferenceState(Other.StrongReferenceState)
760 Пустое тело функции.
```

<a id="sym-525691"></a>

## UE::Mutable::Private::TManagedRef::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 773 · function

```
TManagedRef & UE::Mutable::Private::TManagedRef::operator =(const TManagedRef & Other)
```

Границы Ctags · строки 773–778

```
775 Объявляет — TManagedRef Temp = Other;
776 Вызывает ::Swap(Temp, *this)
777 Возвращает *this
```

<a id="sym-525692"></a>

## UE::Mutable::Private::TManagedRef::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 780 · function

```
TManagedRef & UE::Mutable::Private::TManagedRef::operator =(TManagedRef && Other)
```

Границы Ctags · строки 780–784

```
782 Вызывает ::Swap(*this, Other)
783 Возвращает *this
```

<a id="sym-525693"></a>

## UE::Mutable::Private::TManagedRef::ToStrongPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 791 · function

```
UE_FORCEINLINE_HINT TManagedPtr<ObjectType> UE::Mutable::Private::TManagedRef::ToStrongPtr() const
```

AST · строки 791–794

```
793 Возвращает TManagedPtr<ObjectType>(*this)
```

<a id="sym-525694"></a>

## UE::Mutable::Private::TManagedRef::ToWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 801 · function

```
UE_FORCEINLINE_HINT TManagedWeakPtr<ObjectType> UE::Mutable::Private::TManagedRef::ToWeakPtr() const
```

AST · строки 801–804

```
803 Возвращает TManagedWeakPtr<ObjectType>(*this)
```

<a id="sym-525695"></a>

## UE::Mutable::Private::TManagedRef::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 811 · function

```
ObjectType & UE::Mutable::Private::TManagedRef::Get() const
```

Границы Ctags · строки 811–816

```
814 Вызывает checkSlow(IsValid())
815 Возвращает *Object
```

<a id="sym-525696"></a>

## UE::Mutable::Private::TManagedRef::operator *

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 823 · function

```
ObjectType & UE::Mutable::Private::TManagedRef::operator *() const
```

Границы Ctags · строки 823–828

```
826 Вызывает checkSlow(IsValid())
827 Возвращает *Object
```

<a id="sym-525697"></a>

## UE::Mutable::Private::TManagedRef::operator ->

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 835 · function

```
ObjectType * UE::Mutable::Private::TManagedRef::operator ->() const
```

AST · строки 835–840

```
838 Вызывает checkSlow(IsValid())
839 Возвращает Object
```

<a id="sym-525698"></a>

## UE::Mutable::Private::TManagedRef::IsUniqueReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 847 · function

```
UE_FORCEINLINE_HINT bool UE::Mutable::Private::TManagedRef::IsUniqueReference() const
```

Возвращает результат StrongReferenceState.IsUniqueReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–850

```
849 Возвращает StrongReferenceState.IsUniqueReference()
```

<a id="sym-525699"></a>

## UE::Mutable::Private::TManagedRef::UEOpEquals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 853 · function

```
bool UE::Mutable::Private::TManagedRef::UEOpEquals(const TManagedRef<OtherType> & Rhs) const
```

AST · строки 853–856

```
855 Возвращает this->Object == &Rhs.Get()
```

<a id="sym-525700"></a>

## UE::Mutable::Private::TManagedRef::UEOpEquals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 859 · function

```
bool UE::Mutable::Private::TManagedRef::UEOpEquals(const TManagedPtr<OtherType> & Rhs) const
```

AST · строки 859–864

```
862 Объявляет — OtherType* RhsPtr = Rhs.Get();
863 Возвращает RhsPtr && RhsPtr == this->Object
```

<a id="sym-525701"></a>

## UE::Mutable::Private::TManagedRef::UEOpEquals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 867 · function

```
bool UE::Mutable::Private::TManagedRef::UEOpEquals(const TManagedWeakPtr<OtherType> & Rhs) const
```

AST · строки 867–870

```
869 Возвращает this->Object == Rhs.Pin().Get()
```

<a id="sym-525702"></a>

## UE::Mutable::Private::TManagedRef::UEOpLessThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 873 · function

```
bool UE::Mutable::Private::TManagedRef::UEOpLessThan(const TManagedRef<OtherType> & Rhs) const
```

AST · строки 873–876

```
875 Возвращает this->Object < &Rhs.Get()
```

<a id="sym-525703"></a>

## UE::Mutable::Private::TManagedRef::TManagedRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 890 · function

```
UE::Mutable::Private::TManagedRef::TManagedRef(const TManagedPtr<OtherType> & Other)
```

AST · строки 890–897

```
891 Инициализирует — : Object(Other.Object) , StrongReferenceState(Other.StrongReferenceState)
896 Вызывает check(IsValid())
```

<a id="sym-525704"></a>

## UE::Mutable::Private::TManagedRef::TManagedRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 903 · function

```
UE::Mutable::Private::TManagedRef::TManagedRef(TManagedPtr<OtherType> && Other)
```

AST · строки 903–912

```
904 Инициализирует — : Object(Other.Object) , StrongReferenceState(MoveTemp(Other.StrongReferenceState))
907 Записывает в Other.Object значение nullptr
911 Вызывает check(IsValid())
```

<a id="sym-525705"></a>

## UE::Mutable::Private::TManagedRef::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 920 · function

```
UE_FORCEINLINE_HINT bool UE::Mutable::Private::TManagedRef::IsValid() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 920–923

```
922 Возвращает Object != nullptr
```

<a id="sym-525706"></a>

## UE::Mutable::Private::TManagedRef::TManagedRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 943 · function

```
UE::Mutable::Private::TManagedRef::TManagedRef(ObjectType * InObject,ManagedPointerInternal::FReferenceControllerBase * InController)
```

AST · строки 943–947

```
944 Инициализирует — : Object(InObject) , StrongReferenceState(InController)
946 Пустое тело функции.
```

<a id="sym-525707"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 960 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(ManagedPointerInternal::FNullTag * =nullptr)
```

AST · строки 960–964

```
961 Инициализирует — : Object(nullptr) , StrongReferenceState()
963 Пустое тело функции.
```

<a id="sym-525708"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 976 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(const TManagedPtr<OtherType> & Other)
```

AST · строки 976–980

```
977 Инициализирует — : Object(Other.Object) , StrongReferenceState(Other.StrongReferenceState)
979 Пустое тело функции.
```

<a id="sym-525709"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 982 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(const TManagedPtr & Other)
```

AST · строки 982–986

```
983 Инициализирует — : Object(Other.Object) , StrongReferenceState(Other.StrongReferenceState)
985 Пустое тело функции.
```

<a id="sym-525710"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 988 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(TManagedPtr && Other)
```

AST · строки 988–993

```
989 Инициализирует — : Object(Other.Object) , StrongReferenceState(MoveTemp(Other.StrongReferenceState))
992 Записывает в Other.Object значение nullptr
```

<a id="sym-525711"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1005 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(const TManagedRef<OtherType> & OtherRef)
```

AST · строки 1005–1011

```
1006 Инициализирует — : Object(OtherRef.Object) , StrongReferenceState(OtherRef.StrongReferenceState)
1008 Пустое тело функции.
```

<a id="sym-525712"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1022 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(const TManagedPtr<OtherType> & Other,ManagedPointerInternal::FStaticCastTag)
```

AST · строки 1022–1026

```
1023 Инициализирует — : Object(static_cast<ObjectType*>(Other.Object)) , StrongReferenceState(Other.StrongReferenceState)
1025 Пустое тело функции.
```

<a id="sym-525713"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1037 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(const TManagedPtr<OtherType> & Other,ManagedPointerInternal::FConstCastTag)
```

AST · строки 1037–1041

```
1038 Инициализирует — : Object(const_cast<ObjectType*>(Other.Object)) , StrongReferenceState(Other.StrongReferenceState)
1040 Пустое тело функции.
```

<a id="sym-525714"></a>

## UE::Mutable::Private::TManagedPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1050 · function

```
TManagedPtr & UE::Mutable::Private::TManagedPtr::operator =(const TManagedPtr & Other)
```

Границы Ctags · строки 1050–1055

```
1052 Объявляет — TManagedPtr Temp = Other;
1053 Вызывает ::Swap(Temp, *this)
1054 Возвращает *this
```

<a id="sym-525715"></a>

## UE::Mutable::Private::TManagedPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1062 · function

```
TManagedPtr & UE::Mutable::Private::TManagedPtr::operator =(TManagedPtr && Other)
```

Границы Ctags · строки 1062–1072

```
1064 Если (this != &Other)
1066   Записывает в Object значение Other.Object
1067   Записывает в Other.Object значение nullptr
1068   Записывает в StrongReferenceState значение MoveTemp(Other.StrongReferenceState)
1071 Возвращает *this
```

<a id="sym-525716"></a>

## UE::Mutable::Private::TManagedPtr::ToStrongRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1080 · function

```
TManagedRef<ObjectType> UE::Mutable::Private::TManagedPtr::ToStrongRef() const
```

AST · строки 1080–1086

```
1084 Вызывает check(IsValid())
1085 Возвращает TManagedRef<ObjectType>(*this)
```

<a id="sym-525717"></a>

## UE::Mutable::Private::TManagedPtr::ToStrongRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1093 · function

```
TManagedRef<ObjectType> UE::Mutable::Private::TManagedPtr::ToStrongRef()
```

AST · строки 1093–1099

```
1097 Вызывает check(IsValid())
1098 Возвращает TManagedRef<ObjectType>(MoveTemp(*this))
```

<a id="sym-525718"></a>

## UE::Mutable::Private::TManagedPtr::ToWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1106 · function

```
UE_FORCEINLINE_HINT TManagedWeakPtr<ObjectType> UE::Mutable::Private::TManagedPtr::ToWeakPtr() const
```

AST · строки 1106–1109

```
1108 Возвращает TManagedWeakPtr<ObjectType>(*this)
```

<a id="sym-525719"></a>

## UE::Mutable::Private::TManagedPtr::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1116 · function

```
UE_FORCEINLINE_HINT ObjectType * UE::Mutable::Private::TManagedPtr::Get() const
```

AST · строки 1116–1119

```
1118 Возвращает Object
```

<a id="sym-525720"></a>

## UE::Mutable::Private::TManagedPtr::operator bool

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1126 · function

```
UE_FORCEINLINE_HINT UE::Mutable::Private::TManagedPtr::operator bool() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

Границы Ctags · строки 1126–1129

```
1128 Возвращает Object != nullptr
```

<a id="sym-525721"></a>

## UE::Mutable::Private::TManagedPtr::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1136 · function

```
UE_FORCEINLINE_HINT const bool UE::Mutable::Private::TManagedPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 1136–1139

```
1138 Возвращает Object != nullptr
```

<a id="sym-525722"></a>

## UE::Mutable::Private::TManagedPtr::IsSet

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1147 · function

```
UE_FORCEINLINE_HINT const bool UE::Mutable::Private::TManagedPtr::IsSet() const
```

AST · строки 1147–1150

```
1149 Возвращает Object != nullptr || StrongReferenceState.IsNull()
```

<a id="sym-525723"></a>

## UE::Mutable::Private::TManagedPtr::operator *

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1162 · function

```
U & UE::Mutable::Private::TManagedPtr::operator *() const
```

Границы Ctags · строки 1162–1166

```
1164 Вызывает check(IsValid())
1165 Возвращает *Object
```

<a id="sym-525724"></a>

## UE::Mutable::Private::TManagedPtr::operator ->

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1173 · function

```
ObjectType * UE::Mutable::Private::TManagedPtr::operator ->() const
```

AST · строки 1173–1177

```
1175 Вызывает check(IsValid())
1176 Возвращает Object
```

<a id="sym-525725"></a>

## UE::Mutable::Private::TManagedPtr::Reset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1183 · function

```
UE_FORCEINLINE_HINT void UE::Mutable::Private::TManagedPtr::Reset()
```

AST · строки 1183–1186

```
1185 Записывает в *this значение TManagedPtr<ObjectType>()
```

<a id="sym-525726"></a>

## UE::Mutable::Private::TManagedPtr::IsUniqueReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1193 · function

```
UE_FORCEINLINE_HINT bool UE::Mutable::Private::TManagedPtr::IsUniqueReference() const
```

Возвращает результат StrongReferenceState.IsUniqueReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1193–1196

```
1195 Возвращает StrongReferenceState.IsUniqueReference()
```

<a id="sym-525727"></a>

## UE::Mutable::Private::TManagedPtr::UEOpEquals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1199 · function

```
bool UE::Mutable::Private::TManagedPtr::UEOpEquals(const TManagedPtr<OtherType> & Rhs) const
```

AST · строки 1199–1202

```
1201 Возвращает this->Object == Rhs.Get()
```

<a id="sym-525728"></a>

## UE::Mutable::Private::TManagedPtr::UEOpEquals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1205 · function

```
UE_REWRITE bool UE::Mutable::Private::TManagedPtr::UEOpEquals(const TManagedWeakPtr<OtherType> & Rhs) const
```

AST · строки 1205–1208

```
1207 Возвращает this->Object == Rhs.Pin().Get()
```

<a id="sym-525729"></a>

## UE::Mutable::Private::TManagedPtr::UEOpEquals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1210 · function

```
UE_REWRITE bool UE::Mutable::Private::TManagedPtr::UEOpEquals(TYPE_OF_NULLPTR) const
```

Возвращает результат применения оператора ! к this->Object.

AST · строки 1210–1213

```
1212 Возвращает !this->Object
```

<a id="sym-525730"></a>

## UE::Mutable::Private::TManagedPtr::UEOpLessThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1216 · function

```
bool UE::Mutable::Private::TManagedPtr::UEOpLessThan(const TManagedPtr<OtherType> & Rhs) const
```

AST · строки 1216–1219

```
1218 Возвращает this->Object < Rhs.Get()
```

<a id="sym-525731"></a>

## UE::Mutable::Private::TManagedPtr::TryDeleteObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1222 · function

```
bool UE::Mutable::Private::TManagedPtr::TryDeleteObject()
```

AST · строки 1222–1232

```
1224 Объявляет — const bool bSuccess = StrongReferenceState.TryDeleteObject();
1226 Если (bSuccess)
1228   Записывает в Object значение nullptr
1231 Возвращает bSuccess
```

<a id="sym-525732"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1248 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(const TManagedWeakPtr<OtherType> & OtherWeak)
```

AST · строки 1248–1258

```
1249 Инициализирует — : Object(nullptr) , StrongReferenceState(OtherWeak.WeakReferenceState)
1254 Если (StrongReferenceState.IsValid())
1256   Записывает в Object значение OtherWeak.Object
```

<a id="sym-525733"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1273 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(TManagedWeakPtr<OtherType> && OtherWeak)
```

AST · строки 1273–1284

```
1274 Инициализирует — : Object(nullptr) , StrongReferenceState(MoveTemp(OtherWeak.WeakReferenceState))
1279 Если (StrongReferenceState.IsValid())
1281   Записывает в Object значение OtherWeak.Object
1282   Записывает в OtherWeak.Object значение nullptr
```

<a id="sym-525734"></a>

## UE::Mutable::Private::TManagedPtr::TManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1305 · function

```
UE::Mutable::Private::TManagedPtr::TManagedPtr(ManagedPointerInternal::FReferenceControllerBase * InController,ManagedPointerInternal::FNullWithControllerTag)
```

AST · строки 1305–1309

```
1306 Инициализирует — : Object(nullptr) , StrongReferenceState(InController)
1308 Пустое тело функции.
```

<a id="sym-525735"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1324 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(ManagedPointerInternal::FNullTag * =nullptr)
```

AST · строки 1324–1328

```
1325 Инициализирует — : Object(nullptr) , WeakReferenceState()
1327 Пустое тело функции.
```

<a id="sym-525736"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1339 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(const TManagedRef<OtherType> & OtherStrongRef)
```

AST · строки 1339–1343

```
1340 Инициализирует — : Object(OtherStrongRef.Object) , WeakReferenceState(OtherStrongRef.StrongReferenceState)
1342 Пустое тело функции.
```

<a id="sym-525737"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1354 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(const TManagedPtr<OtherType> & OtherStrong)
```

AST · строки 1354–1358

```
1355 Инициализирует — : Object(OtherStrong.Object ) , WeakReferenceState(OtherStrong.StrongReferenceState)
1357 Пустое тело функции.
```

<a id="sym-525738"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1369 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(const TManagedWeakPtr<OtherType> & Other,ManagedPointerInternal::FStaticCastTag)
```

AST · строки 1369–1373

```
1370 Инициализирует — : Object(static_cast<ObjectType*>(Other.Object)) , WeakReferenceState(Other.WeakReferenceState)
1372 Пустое тело функции.
```

<a id="sym-525739"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1384 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(TManagedWeakPtr<OtherType> const & Other,ManagedPointerInternal::FConstCastTag)
```

AST · строки 1384–1388

```
1385 Инициализирует — : Object(const_cast<ObjectType*>(Other.Object)) , WeakReferenceState(Other.WeakReferenceState)
1387 Пустое тело функции.
```

<a id="sym-525740"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1400 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(const TManagedWeakPtr<OtherType> & Other)
```

AST · строки 1400–1404

```
1401 Инициализирует — : Object(Other.Object) , WeakReferenceState(Other.WeakReferenceState)
1403 Пустое тело функции.
```

<a id="sym-525741"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1410 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(TManagedWeakPtr<OtherType> && Other)
```

AST · строки 1410–1415

```
1411 Инициализирует — : Object(Other.Object) , WeakReferenceState(MoveTemp(Other.WeakReferenceState))
1414 Записывает в Other.Object значение nullptr
```

<a id="sym-525742"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1417 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(const TManagedWeakPtr & Other)
```

AST · строки 1417–1421

```
1418 Инициализирует — : Object(Other.Object) , WeakReferenceState(Other.WeakReferenceState)
1420 Пустое тело функции.
```

<a id="sym-525743"></a>

## UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1423 · function

```
UE::Mutable::Private::TManagedWeakPtr::TManagedWeakPtr(TManagedWeakPtr && Other)
```

AST · строки 1423–1428

```
1424 Инициализирует — : Object(Other.Object) , WeakReferenceState(MoveTemp(Other.WeakReferenceState))
1427 Записывает в Other.Object значение nullptr
```

<a id="sym-525744"></a>

## UE::Mutable::Private::TManagedWeakPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1433 · function

```
TManagedWeakPtr & UE::Mutable::Private::TManagedWeakPtr::operator =(ManagedPointerInternal::FNullTag *)
```

Границы Ctags · строки 1433–1438

```
1435 Вызывает Reset()
1437 Возвращает *this
```

<a id="sym-525745"></a>

## UE::Mutable::Private::TManagedWeakPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1445 · function

```
TManagedWeakPtr & UE::Mutable::Private::TManagedWeakPtr::operator =(const TManagedWeakPtr & Other)
```

Границы Ctags · строки 1445–1451

```
1447 Объявляет — TManagedWeakPtr Temp = Other;
1448 Вызывает ::Swap(Temp, *this)
1450 Возвращает *this
```

<a id="sym-525746"></a>

## UE::Mutable::Private::TManagedWeakPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1453 · function

```
TManagedWeakPtr & UE::Mutable::Private::TManagedWeakPtr::operator =(TManagedWeakPtr && OtherPtr)
```

Границы Ctags · строки 1453–1463

```
1455 Если (this != &OtherPtr)
1457   Записывает в Object значение OtherPtr.Object
1458   Записывает в OtherPtr.Object значение nullptr
1459   Записывает в WeakReferenceState значение MoveTemp(OtherPtr.WeakReferenceState)
1462 Возвращает *this
```

<a id="sym-525747"></a>

## UE::Mutable::Private::TManagedWeakPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1475 · function

```
TManagedWeakPtr & UE::Mutable::Private::TManagedWeakPtr::operator =(const TManagedWeakPtr<OtherType> & Other)
```

Границы Ctags · строки 1475–1481

```
1477 Записывает в Object значение Other.Pin().Get()
1478 Записывает в WeakReferenceState значение Other.WeakReferenceState
1480 Возвращает *this
```

<a id="sym-525748"></a>

## UE::Mutable::Private::TManagedWeakPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1487 · function

```
TManagedWeakPtr & UE::Mutable::Private::TManagedWeakPtr::operator =(TManagedWeakPtr<OtherType> && OtherPtr)
```

Границы Ctags · строки 1487–1494

```
1489 Записывает в Object значение OtherPtr.Object
1490 Записывает в OtherPtr.Object значение nullptr
1491 Записывает в WeakReferenceState значение MoveTemp(OtherPtr.WeakReferenceState)
1493 Возвращает *this
```

<a id="sym-525749"></a>

## UE::Mutable::Private::TManagedWeakPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1505 · function

```
TManagedWeakPtr & UE::Mutable::Private::TManagedWeakPtr::operator =(const TManagedRef<OtherType> & OtherStrongRef)
```

Границы Ctags · строки 1505–1510

```
1507 Записывает в Object значение OtherStrongRef.Object
1508 Записывает в WeakReferenceState значение OtherStrongRef.StrongReferenceState
1509 Возвращает *this
```

<a id="sym-525750"></a>

## UE::Mutable::Private::TManagedWeakPtr::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1521 · function

```
TManagedWeakPtr & UE::Mutable::Private::TManagedWeakPtr::operator =(const TManagedPtr<OtherType> & OtherStrongPtr)
```

Границы Ctags · строки 1521–1527

```
1523 Записывает в Object значение OtherStrongPtr.Object
1524 Записывает в WeakReferenceState значение OtherStrongPtr.StrongReferenceState
1526 Возвращает *this
```

<a id="sym-525751"></a>

## UE::Mutable::Private::TManagedWeakPtr::Pin

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1538 · function

```
UE_FORCEINLINE_HINT TManagedPtr<ObjectType> UE::Mutable::Private::TManagedWeakPtr::Pin() const
```

AST · строки 1538–1541

```
1540 Возвращает TManagedPtr<ObjectType>(*this)
```

<a id="sym-525752"></a>

## UE::Mutable::Private::TManagedWeakPtr::Pin

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1552 · function

```
UE_FORCEINLINE_HINT TManagedPtr<ObjectType> UE::Mutable::Private::TManagedWeakPtr::Pin()
```

AST · строки 1552–1555

```
1554 Возвращает TManagedPtr<ObjectType>(MoveTemp(*this))
```

<a id="sym-525753"></a>

## UE::Mutable::Private::TManagedWeakPtr::IsValid

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1562 · function

```
UE_FORCEINLINE_HINT bool UE::Mutable::Private::TManagedWeakPtr::IsValid() const
```

AST · строки 1562–1565

```
1564 Возвращает Object != nullptr && WeakReferenceState.IsValid()
```

<a id="sym-525754"></a>

## UE::Mutable::Private::TManagedWeakPtr::Reset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1571 · function

```
UE_FORCEINLINE_HINT void UE::Mutable::Private::TManagedWeakPtr::Reset()
```

AST · строки 1571–1574

```
1573 Записывает в *this значение TManagedWeakPtr<ObjectType>()
```

<a id="sym-525755"></a>

## UE::Mutable::Private::TManagedWeakPtr::HasSameObject

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1579 · function

```
UE_FORCEINLINE_HINT bool UE::Mutable::Private::TManagedWeakPtr::HasSameObject(const void * InOtherPtr) const
```

AST · строки 1579–1582

```
1581 Возвращает Pin().Get() == InOtherPtr
```

<a id="sym-525756"></a>

## UE::Mutable::Private::TManagedWeakPtr::GetWeakPtrTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1584 · function

```
UE_FORCEINLINE_HINT uint32 UE::Mutable::Private::TManagedWeakPtr::GetWeakPtrTypeHash() const
```

AST · строки 1584–1587

```
1586 Возвращает ::PointerHash( Object )
```

<a id="sym-525757"></a>

## UE::Mutable::Private::TManagedWeakPtr::UEOpEquals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1590 · function

```
bool UE::Mutable::Private::TManagedWeakPtr::UEOpEquals(const TManagedWeakPtr<OtherType> & Rhs) const
```

AST · строки 1590–1593

```
1592 Возвращает this->Pin().Get() == Rhs.Pin().Get()
```

<a id="sym-525758"></a>

## UE::Mutable::Private::TManagedWeakPtr::UEOpEquals

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1595 · function

```
UE_REWRITE bool UE::Mutable::Private::TManagedWeakPtr::UEOpEquals(TYPE_OF_NULLPTR) const
```

AST · строки 1595–1598

```
1597 Возвращает !this->IsValid()
```

<a id="sym-525759"></a>

## UE::Mutable::Private::TManagedWeakPtr::UEOpLessThan

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1601 · function

```
bool UE::Mutable::Private::TManagedWeakPtr::UEOpLessThan(const TManagedWeakPtr<OtherType> & Rhs) const
```

AST · строки 1601–1604

```
1603 Возвращает this->Pin().Get() < Rhs.Pin().Get()
```

<a id="sym-525760"></a>

## UE::Mutable::Private::MakeManaged

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1625 · function

```
TManagedRef<ObjectType> UE::Mutable::Private::MakeManaged(ArgTypes &&...Args)
```

AST · строки 1625–1631

```
1627 Объявляет — ManagedPointerInternal::TIntrusiveReferenceController<ObjectType>* Controller = ManagedPointerInternal::NewIntrusiveReferenceController<ObjectType>(Forward<ArgTypes>(Args)...);
1630 Возвращает ManagedPointerInternal::MakeManagedStrongRef<ObjectType>(Controller->GetObjectPtr(), (ManagedPointerInternal::FReferenceControllerBase*)Controller)
```

<a id="sym-525761"></a>

## UE::Mutable::Private::MakeManagedNull

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1635 · function

```
TManagedPtr<ObjectType> UE::Mutable::Private::MakeManagedNull()
```

AST · строки 1635–1641

```
1637 Объявляет — ManagedPointerInternal::TNullReferenceController<ObjectType>* Controller = ManagedPointerInternal::NewNullReferenceController<ObjectType>();
1640 Возвращает ManagedPointerInternal::MakeManagedNullPtr<ObjectType>((ManagedPointerInternal::FReferenceControllerBase*)Controller)
```

<a id="sym-525762"></a>

## UE::Mutable::Private::StaticCastManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1649 · function

```
UE_FORCEINLINE_HINT TManagedPtr<CastToType> UE::Mutable::Private::StaticCastManagedPtr(const TManagedPtr<CastFromType> & Other)
```

AST · строки 1649–1652

```
1651 Возвращает TManagedPtr<CastToType>(Other, ManagedPointerInternal::FStaticCastTag())
```

<a id="sym-525763"></a>

## UE::Mutable::Private::StaticCastManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1661 · function

```
UE_FORCEINLINE_HINT TManagedWeakPtr<CastToType> UE::Mutable::Private::StaticCastManagedWeakPtr(const TManagedWeakPtr<CastFromType> & Other)
```

AST · строки 1661–1664

```
1663 Возвращает TManagedWeakPtr<CastToType>(Other, ManagedPointerInternal::FStaticCastTag())
```

<a id="sym-525764"></a>

## UE::Mutable::Private::ConstCastManagedStrongRef

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1673 · function

```
UE_FORCEINLINE_HINT TManagedRef<CastToType> UE::Mutable::Private::ConstCastManagedStrongRef(const TManagedRef<CastFromType> & Other)
```

AST · строки 1673–1676

```
1675 Возвращает TManagedRef<CastToType>(Other, ManagedPointerInternal::FConstCastTag())
```

<a id="sym-525765"></a>

## UE::Mutable::Private::ConstCastManagedPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1685 · function

```
UE_FORCEINLINE_HINT TManagedPtr<CastToType> UE::Mutable::Private::ConstCastManagedPtr(const TManagedPtr<CastFromType> & Other)
```

AST · строки 1685–1688

```
1687 Возвращает TManagedPtr<CastToType>(Other, ManagedPointerInternal::FConstCastTag())
```

<a id="sym-525766"></a>

## UE::Mutable::Private::ConstCastManagedWeakPtr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1697 · function

```
UE_FORCEINLINE_HINT TManagedWeakPtr<CastToType> UE::Mutable::Private::ConstCastManagedWeakPtr(const TManagedWeakPtr<CastFromType> & Other)
```

AST · строки 1697–1700

```
1699 Возвращает TManagedWeakPtr<CastToType>(Other, ManagedPointerInternal::FConstCastTag())
```

<a id="sym-525767"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1711 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const TManagedRef<ObjectType> & InStrongRef)
```

AST · строки 1711–1714

```
1713 Возвращает ::PointerHash(&InStrongRef.Get())
```

<a id="sym-525768"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1724 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const TManagedPtr<ObjectType> & InStrongPtr)
```

AST · строки 1724–1727

```
1726 Возвращает ::PointerHash(InStrongPtr.Get())
```

<a id="sym-525769"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/ManagedPointer.h, строка 1737 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const TManagedWeakPtr<ObjectType> & InWeakPtr)
```

Возвращает результат InWeakPtr.GetWeakPtrTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1737–1740

```
1739 Возвращает InWeakPtr.GetWeakPtrTypeHash()
```

<a id="sym-525770"></a>

## UE::Mutable::Private::FParameterKey::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 28 · prototype

```
void UE::Mutable::Private::FParameterKey::Serialise(FOutputArchive & arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527788)

<a id="sym-525771"></a>

## UE::Mutable::Private::FParameterKey::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 29 · prototype

```
void UE::Mutable::Private::FParameterKey::Unserialise(FInputArchive & arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527789)

<a id="sym-525772"></a>

## UE::Mutable::Private::FParameterKey::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 31 · prototype

```
bool UE::Mutable::Private::FParameterKey::operator ==(const FParameterKey & Other) const
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525773"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 35 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const FParameterKey & Key)
```

AST · строки 35–41

```
37 Объявляет — uint32 GuidHash = ::GetTypeHash(Key.LayerIndex);
38 Записывает в GuidHash значение HashCombineFast(GuidHash, GetTypeHash(Key.ParameterName))
40 Возвращает GuidHash
```

<a id="sym-525774"></a>

## UE::Mutable::Private::FMaterial::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 53 · prototype

```
UE_API void UE::Mutable::Private::FMaterial::Serialise(const FMaterial * MaterialPtr,FOutputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527780)

Комментарий исходника

```
! Serialisation
```

<a id="sym-525775"></a>

## UE::Mutable::Private::FMaterial::StaticUnserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 54 · prototype

```
UE_API TManagedPtr<FMaterial> UE::Mutable::Private::FMaterial::StaticUnserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527781)

<a id="sym-525776"></a>

## UE::Mutable::Private::FMaterial::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 57 · prototype

```
UE_API TManagedPtr<FMaterial> UE::Mutable::Private::FMaterial::Clone() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527784)

Комментарий исходника

```
! Clone this material
```

<a id="sym-525777"></a>

## UE::Mutable::Private::FMaterial::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 60 · function

```
int32 UE::Mutable::Private::FMaterial::GetDataSize() const
```

AST · строки 60–60

```
60 Возвращает 0
```

<a id="sym-525778"></a>

## UE::Mutable::Private::FMaterial::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 65 · prototype

```
UE_API bool UE::Mutable::Private::FMaterial::operator ==(const FMaterial & Other) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527785)

Комментарий исходника

```
-----------------------------------------------------------------------------------------
Own interface
-----------------------------------------------------------------------------------------
```

<a id="sym-525779"></a>

## UE::Mutable::Private::FMaterial::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 66 · prototype

```
UE_API void UE::Mutable::Private::FMaterial::Serialise(FOutputArchive &) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527782)

<a id="sym-525780"></a>

## UE::Mutable::Private::FMaterial::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 67 · prototype

```
UE_API void UE::Mutable::Private::FMaterial::Unserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527783)

<a id="sym-525781"></a>

## UE::Mutable::Private::FMaterial::FImageParameterData::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 77 · prototype

```
void UE::Mutable::Private::FMaterial::FImageParameterData::Serialise(FOutputArchive & arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527786)

<a id="sym-525782"></a>

## UE::Mutable::Private::FMaterial::FImageParameterData::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 78 · prototype

```
void UE::Mutable::Private::FMaterial::FImageParameterData::Unserialise(FInputArchive & arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527787)

<a id="sym-525783"></a>

## UE::Mutable::Private::FMaterial::FImageParameterData::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Material.h, строка 80 · prototype

```
bool UE::Mutable::Private::FMaterial::FImageParameterData::operator ==(const FImageParameterData & Other) const
```

Явное объявление · строки 80–80

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525784"></a>

## UE::Mutable::Private::MemoryCounters::FInternalMemoryCounter::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryCounters.h, строка 12 · prototype

```
std::atomic<SSIZE_T> & UE::Mutable::Private::MemoryCounters::FInternalMemoryCounter::Get()
```

[Разбор связанной реализации](symbols-0529.md#sym-528861)

<a id="sym-525785"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::ForAnyElementType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 48 · function

```
UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::ForAnyElementType()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-525786"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::~ForAnyElementType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 53 · function

```
UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::~ForAnyElementType()
```

AST · строки 53–62

```
55 Вызывает CounterType::Get().fetch_sub(AllocSize, std::memory_order_relaxed)
57 Ветка препроцессора — #if UE_MUTABLE_TRACK_ALLOCATOR_MEMORY_PEAK
58   Вызывает FGlobalMemoryCounter::Update(-AllocSize)
61 Записывает в AllocSize значение 0
```

<a id="sym-525787"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::ForAnyElementType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 64 · prototype

```
UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-525788"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 65 · prototype

```
ForAnyElementType & UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::operator =(const ForAnyElementType &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-525789"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::MoveToEmpty

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 67 · function

```
void UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 67–79

```
69 Вызывает BaseAlloc::ForAnyElementType::MoveToEmpty(Other)
71 Вызывает CounterType::Get().fetch_sub(AllocSize, std::memory_order_relaxed)
73 Ветка препроцессора — #if UE_MUTABLE_TRACK_ALLOCATOR_MEMORY_PEAK
74   Вызывает FGlobalMemoryCounter::Update(-AllocSize)
77 Записывает в AllocSize значение Other.AllocSize
78 Записывает в Other.AllocSize значение 0
```

<a id="sym-525790"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::ResizeAllocation

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 81 · function

```
void UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement)
```

AST · строки 81–99

```
87 Вызывает BaseAlloc::ForAnyElementType::ResizeAllocation(CurrentNum, NewMax, NumBytesPerElement)
89 Объявляет — const SSIZE_T AllocatedSize = (SSIZE_T)BaseAlloc::ForAnyElementType::GetAllocatedSize(NewMax, NumBytesPerElement);
90 Объявляет — const SSIZE_T Differential = AllocatedSize - AllocSize;
91 Объявляет — const SSIZE_T PrevCounterValue = CounterType::Get().fetch_add(Differential, std::memory_order_relaxed);
92 Вызывает check(PrevCounterValue >= AllocSize)
94 Ветка препроцессора — #if UE_MUTABLE_TRACK_ALLOCATOR_MEMORY_PEAK
95   Вызывает FGlobalMemoryCounter::Update(Differential)
98 Записывает в AllocSize значение AllocatedSize
```

<a id="sym-525791"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::ResizeAllocation

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 105 · function

```
void UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 105–124

```
112 Вызывает BaseAlloc::ForAnyElementType::ResizeAllocation(CurrentNum, NewMax, NumBytesPerElement, AlignmentOfElement)
114 Объявляет — const SSIZE_T AllocatedSize = (SSIZE_T)BaseAlloc::ForAnyElementType::GetAllocatedSize(NewMax, NumBytesPerElement);
115 Объявляет — const SSIZE_T Differential = AllocatedSize - AllocSize;
116 Объявляет — const SSIZE_T PrevCounterValue = CounterType::Get().fetch_add(Differential, std::memory_order_relaxed);
117 Вызывает check(PrevCounterValue >= AllocSize)
119 Ветка препроцессора — #if UE_MUTABLE_TRACK_ALLOCATOR_MEMORY_PEAK
120   Вызывает FGlobalMemoryCounter::Update(Differential)
123 Записывает в AllocSize значение AllocatedSize
```

<a id="sym-525792"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForElementType::ForElementType

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 147 · function

```
UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForElementType::ForElementType()
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-525793"></a>

## UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForElementType::GetAllocation

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingAllocationPolicy.h, строка 151 · function

```
ElementType * UE::Mutable::Private::TMemoryTrackingAllocatorWrapper::ForElementType::GetAllocation() const
```

AST · строки 151–154

```
153 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-525794"></a>

## UE::Mutable::Private::FGlobalMemoryCounter::Update

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingUtils.h, строка 33 · prototype

```
UE_API void UE::Mutable::Private::FGlobalMemoryCounter::Update(SSIZE_T Differential)
```

[Разбор связанной реализации](symbols-0528.md#sym-527791)

<a id="sym-525795"></a>

## UE::Mutable::Private::FGlobalMemoryCounter::Zero

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingUtils.h, строка 34 · prototype

```
UE_API void UE::Mutable::Private::FGlobalMemoryCounter::Zero()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0528.md#sym-527792) · [вариант 2](symbols-0528.md#sym-527798)

<a id="sym-525796"></a>

## UE::Mutable::Private::FGlobalMemoryCounter::Restore

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingUtils.h, строка 35 · prototype

```
UE_API void UE::Mutable::Private::FGlobalMemoryCounter::Restore()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0528.md#sym-527793) · [вариант 2](symbols-0528.md#sym-527799)

<a id="sym-525797"></a>

## UE::Mutable::Private::FGlobalMemoryCounter::GetPeak

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingUtils.h, строка 36 · prototype

```
UE_API SSIZE_T UE::Mutable::Private::FGlobalMemoryCounter::GetPeak()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0528.md#sym-527794) · [вариант 2](symbols-0528.md#sym-527800)

<a id="sym-525798"></a>

## UE::Mutable::Private::FGlobalMemoryCounter::GetCounter

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingUtils.h, строка 37 · prototype

```
UE_API SSIZE_T UE::Mutable::Private::FGlobalMemoryCounter::GetCounter()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0528.md#sym-527795) · [вариант 2](symbols-0528.md#sym-527801)

<a id="sym-525799"></a>

## UE::Mutable::Private::FGlobalMemoryCounter::GetAbsolutePeak

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingUtils.h, строка 38 · prototype

```
UE_API SSIZE_T UE::Mutable::Private::FGlobalMemoryCounter::GetAbsolutePeak()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0528.md#sym-527796) · [вариант 2](symbols-0528.md#sym-527802)

<a id="sym-525800"></a>

## UE::Mutable::Private::FGlobalMemoryCounter::GetAbsoluteCounter

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MemoryTrackingUtils.h, строка 39 · prototype

```
UE_API SSIZE_T UE::Mutable::Private::FGlobalMemoryCounter::GetAbsoluteCounter()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0528.md#sym-527797) · [вариант 2](symbols-0528.md#sym-527803)

<a id="sym-525801"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 53 · function

```
bool UE::Mutable::Private::operator ==(const FSurfaceSubMesh & Lhs,const FSurfaceSubMesh & Rhs)
```

AST · строки 53–56

```
55 Возвращает FMemory::Memcmp(&Lhs, &Rhs, sizeof(FSurfaceSubMesh)) == 0
```

<a id="sym-525802"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 60 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FSurfaceSubMesh)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-525803"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 61 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FSurfaceSubMesh)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-525804"></a>

## UE::Mutable::Private::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 76 · prototype

```
UE::Mutable::Private::ENUM_CLASS_FLAGS(EMorphUsageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-525805"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 77 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(EMorphUsageFlags)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-525806"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 78 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(EMorphUsageFlags)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-525807"></a>

## UE::Mutable::Private::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 91 · function

```
bool UE::Mutable::Private::operator ==(const FMeshSurface & Lhs,const FMeshSurface & Rhs)
```

AST · строки 91–100

```
93 Возвращает Lhs.Id == Rhs.Id && Lhs.BoneMapIndex == Rhs.BoneMapIndex && Lhs.BoneMapCount == Rhs.BoneMapCount && Lhs.SubMeshes == Rhs.SubMeshes && Lhs.bCastShadow == Rhs.bCastShadow && Lhs.bRecomputeTangent == Rhs.bRecomputeTangent
```

<a id="sym-525808"></a>

## UE::Mutable::Private::FMeshSurface::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 102 · prototype

```
void UE::Mutable::Private::FMeshSurface::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527870)

<a id="sym-525809"></a>

## UE::Mutable::Private::FMeshSurface::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 103 · prototype

```
void UE::Mutable::Private::FMeshSurface::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527871)

<a id="sym-525810"></a>

## UE::Mutable::Private::FMeshMorph::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 140 · prototype

```
bool UE::Mutable::Private::FMeshMorph::operator ==(const FMeshMorph &) const
```

Явное объявление · строки 140–140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525811"></a>

## UE::Mutable::Private::FMeshMorph::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 142 · prototype

```
void UE::Mutable::Private::FMeshMorph::Serialise(FOutputArchive &) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527872)

<a id="sym-525812"></a>

## UE::Mutable::Private::FMeshMorph::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 143 · prototype

```
void UE::Mutable::Private::FMeshMorph::Unserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527873)

<a id="sym-525813"></a>

## UE::Mutable::Private::FSkinWeightProfile::FVertexInfo::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 166 · prototype

```
bool UE::Mutable::Private::FSkinWeightProfile::FVertexInfo::operator ==(const FVertexInfo &) const
```

Явное объявление · строки 166–166

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525814"></a>

## UE::Mutable::Private::FSkinWeightProfile::CopyMetadata

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 170 · prototype

```
void UE::Mutable::Private::FSkinWeightProfile::CopyMetadata(const FSkinWeightProfile & From)
```

[Разбор связанной реализации](symbols-0528.md#sym-527874)

<a id="sym-525815"></a>

## UE::Mutable::Private::FSkinWeightProfile::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 172 · prototype

```
bool UE::Mutable::Private::FSkinWeightProfile::operator ==(const FSkinWeightProfile &) const
```

Явное объявление · строки 172–172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525816"></a>

## UE::Mutable::Private::FSkinWeightProfile::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 174 · prototype

```
void UE::Mutable::Private::FSkinWeightProfile::Serialise(FOutputArchive &) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527875)

<a id="sym-525817"></a>

## UE::Mutable::Private::FSkinWeightProfile::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 175 · prototype

```
void UE::Mutable::Private::FSkinWeightProfile::Unserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527876)

<a id="sym-525818"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 179 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FSkinWeightProfile::FVertexInfo)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-525819"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 180 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FSkinWeightProfile::FVertexInfo)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-525820"></a>

## UE::Mutable::Private::FMeshSocket::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 194 · prototype

```
bool UE::Mutable::Private::FMeshSocket::operator ==(const FMeshSocket &) const
```

Явное объявление · строки 194–194

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525821"></a>

## UE::Mutable::Private::FMeshSocket::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 196 · prototype

```
void UE::Mutable::Private::FMeshSocket::Serialise(FOutputArchive &) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527879)

<a id="sym-525822"></a>

## UE::Mutable::Private::FMeshSocket::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 197 · prototype

```
void UE::Mutable::Private::FMeshSocket::Unserialise(FInputArchive &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527880)

<a id="sym-525823"></a>

## UE::Mutable::Private::GetUVIsland

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 202 · prototype

```
void UE::Mutable::Private::GetUVIsland(TArray<FTriangleInfo> & InTriangles,const uint32 InFirstTriangle,TArray<uint32> & OutTriangleIndices,const TArray<FVector2f> & InUVs,const TMultiMap<int32,uint32> & InVertexToTriangleMap)
```

[Разбор связанной реализации](symbols-0528.md#sym-527893)

Комментарий исходника

```
Fill an array with the indices of all triangles belonging to the same UV island as InFirstTriangle.
```

<a id="sym-525824"></a>

## UE::Mutable::Private::MeshCreateCollapsedVertexMap

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 209 · prototype

```
void UE::Mutable::Private::MeshCreateCollapsedVertexMap(const FMesh * Mesh,TArray<int32> & CollapsedVertices)
```

Комментарий исходника

```
Create a map from vertices into vertices, collapsing vertices that have the same position.
```

<a id="sym-525825"></a>

## UE::Mutable::Private::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 225 · prototype

```
UE::Mutable::Private::ENUM_CLASS_FLAGS(EBoneUsageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-525826"></a>

## UE::Mutable::Private::GetTypeHash

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 269 · function

```
uint32 UE::Mutable::Private::GetTypeHash(const EVertexColorUsage & Usage)
```

AST · строки 269–272

```
271 Возвращает GetTypeHash(static_cast<uint32>(Usage))
```

<a id="sym-525827"></a>

## UE::Mutable::Private::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 303 · prototype

```
UE::Mutable::Private::ENUM_CLASS_FLAGS(EMeshCopyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-525828"></a>

## UE::Mutable::Private::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 316 · prototype

```
UE::Mutable::Private::ENUM_CLASS_FLAGS(EMeshContentFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-525829"></a>

## UE::Mutable::Private::FMesh::CreateAsReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 349 · prototype

```
UE_API TManagedRef<FMesh> UE::Mutable::Private::FMesh::CreateAsReference(const TPassthroughObjectPtr<USkeletalMesh> & PasstroughObjectPtr)
```

[Разбор связанной реализации](symbols-0528.md#sym-527814)

Комментарий исходника

```
Create a new empty mesh that repreents an external resource mesh.
```

<a id="sym-525830"></a>

## UE::Mutable::Private::FMesh::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 352 · prototype

```
UE_API TManagedPtr<FMesh> UE::Mutable::Private::FMesh::Clone() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527818)

Комментарий исходника

```
Deep clone this mesh.
```

<a id="sym-525831"></a>

## UE::Mutable::Private::FMesh::Clone

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 355 · prototype

```
UE_API TManagedPtr<FMesh> UE::Mutable::Private::FMesh::Clone(EMeshCopyFlags Flags) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527819)

Комментарий исходника

```
Clone with flags allowing to not include some parts in the cloned mesh
```

<a id="sym-525832"></a>

## UE::Mutable::Private::FMesh::CopyFrom

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 358 · prototype

```
UE_API void UE::Mutable::Private::FMesh::CopyFrom(const FMesh & From,EMeshCopyFlags Flags=EMeshCopyFlags::AllFlags)
```

[Разбор связанной реализации](symbols-0528.md#sym-527820)

Комментарий исходника

```
Copy form another mesh.
```

<a id="sym-525833"></a>

## UE::Mutable::Private::FMesh::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 361 · prototype

```
UE_API void UE::Mutable::Private::FMesh::Serialise(const FMesh * InMesh,FOutputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527812)

Комментарий исходника

```
Serialisation
```

<a id="sym-525834"></a>

## UE::Mutable::Private::FMesh::StaticUnserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 362 · prototype

```
UE_API TManagedPtr<FMesh> UE::Mutable::Private::FMesh::StaticUnserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527813)

<a id="sym-525835"></a>

## UE::Mutable::Private::FMesh::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 365 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::GetDataSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527859)

Комментарий исходника

```
Resource interface
```

<a id="sym-525836"></a>

## UE::Mutable::Private::FMesh::IsReference

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 372 · prototype

```
UE_API bool UE::Mutable::Private::FMesh::IsReference() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527815)

Комментарий исходника

```
Return true if this is a reference to an engine image.
```

<a id="sym-525837"></a>

## UE::Mutable::Private::FMesh::SetReferencedMorph

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 375 · prototype

```
UE_API void UE::Mutable::Private::FMesh::SetReferencedMorph(const FString & MorphName)
```

[Разбор связанной реализации](symbols-0528.md#sym-527816)

Комментарий исходника

```
Mesh references can actually reference a morphed mesh. In that case you can set and get the morph with these functions.
```

<a id="sym-525838"></a>

## UE::Mutable::Private::FMesh::GetReferencedMorph

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 376 · prototype

```
UE_API const FString & UE::Mutable::Private::FMesh::GetReferencedMorph() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527817)

<a id="sym-525839"></a>

## UE::Mutable::Private::FMesh::GetIndexCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 382 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::GetIndexCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527839)

Комментарий исходника

```
!
```

<a id="sym-525840"></a>

## UE::Mutable::Private::FMesh::GetIndexBuffers

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 385 · prototype

```
UE_API FMeshBufferSet & UE::Mutable::Private::FMesh::GetIndexBuffers()
```

[Разбор связанной реализации](symbols-0528.md#sym-527840)

Комментарий исходника

```
Index buffers. They are owned by this mesh.
```

<a id="sym-525841"></a>

## UE::Mutable::Private::FMesh::GetIndexBuffers

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 386 · prototype

```
UE_API const FMeshBufferSet & UE::Mutable::Private::FMesh::GetIndexBuffers() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527841)

<a id="sym-525842"></a>

## UE::Mutable::Private::FMesh::GetVertexCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 389 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::GetVertexCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-525843"></a>

## UE::Mutable::Private::FMesh::GetVertexBuffers

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 392 · prototype

```
UE_API FMeshBufferSet & UE::Mutable::Private::FMesh::GetVertexBuffers()
```

[Разбор связанной реализации](symbols-0528.md#sym-527825)

Комментарий исходника

```
Vertex buffers. They are owned by this mesh.
```

<a id="sym-525844"></a>

## UE::Mutable::Private::FMesh::GetVertexBuffers

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 393 · prototype

```
UE_API const FMeshBufferSet & UE::Mutable::Private::FMesh::GetVertexBuffers() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527826)

<a id="sym-525845"></a>

## UE::Mutable::Private::FMesh::GetFaceCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 395 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::GetFaceCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527838)

<a id="sym-525846"></a>

## UE::Mutable::Private::FMesh::GetSurfaceCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 401 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::GetSurfaceCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527842)

Комментарий исходника

```
Get the number of surfaces defined in this mesh. Surfaces are buffer-contiguous mesh
fragments that share common properties (usually material)
```

<a id="sym-525847"></a>

## UE::Mutable::Private::FMesh::GetSurface

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 402 · prototype

```
UE_API void UE::Mutable::Private::FMesh::GetSurface(int32 SurfaceIndex,int32 & OutFirstVertex,int32 & OutVertexCount,int32 & OutFirstIndex,int32 & OutIndexCount,int32 & OutFirstBone,int32 & OutBoneCount) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527843)

<a id="sym-525848"></a>

## UE::Mutable::Private::FMesh::GetSurfaceId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 411 · prototype

```
UE_API uint32 UE::Mutable::Private::FMesh::GetSurfaceId(int32 SurfaceIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527844)

Комментарий исходника

```
Return an internal id that can be used to match mesh surfaces and instance surfaces.
Only valid for meshes that are part of instances.
```

<a id="sym-525849"></a>

## UE::Mutable::Private::FMesh::AreVertexIdsImplicit

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 418 · prototype

```
UE_API bool UE::Mutable::Private::FMesh::AreVertexIdsImplicit() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527827)

Комментарий исходника

```
Return true if the mesh has unique vertex IDs and they stored in an implicit way. 
This is relevant for some mesh operations that will need to make them explicit so that the result is still correct.
```

<a id="sym-525850"></a>

## UE::Mutable::Private::FMesh::AreVertexIdsExplicit

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 419 · prototype

```
UE_API bool UE::Mutable::Private::FMesh::AreVertexIdsExplicit() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527828)

<a id="sym-525851"></a>

## UE::Mutable::Private::FMesh::MakeVertexIdsRelative

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 422 · prototype

```
UE_API void UE::Mutable::Private::FMesh::MakeVertexIdsRelative()
```

[Разбор связанной реализации](symbols-0528.md#sym-527829)

Комментарий исходника

```
Create an explicit vertex buffer for vertex IDs if they are implicit.
```

<a id="sym-525852"></a>

## UE::Mutable::Private::FMesh::MakeIdsExplicit

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 425 · prototype

```
UE_API void UE::Mutable::Private::FMesh::MakeIdsExplicit()
```

[Разбор связанной реализации](symbols-0528.md#sym-527830)

Комментарий исходника

```
Ensure the format of an empty mesh includes explicit IDs. The mesh cannot have any vertex data.
```

<a id="sym-525853"></a>

## UE::Mutable::Private::FMesh::AddLayout

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 431 · prototype

```
UE_API void UE::Mutable::Private::FMesh::AddLayout(TManagedPtr<const FLayout>)
```

[Разбор связанной реализации](symbols-0528.md#sym-527845)

Комментарий исходника

```
!
```

<a id="sym-525854"></a>

## UE::Mutable::Private::FMesh::GetLayoutCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 434 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::GetLayoutCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527846)

Комментарий исходника

```
!
```

<a id="sym-525855"></a>

## UE::Mutable::Private::FMesh::GetLayout

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 437 · prototype

```
UE_API TManagedPtr<const FLayout> UE::Mutable::Private::FMesh::GetLayout(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527847)

Комментарий исходника

```
!
```

<a id="sym-525856"></a>

## UE::Mutable::Private::FMesh::SetLayout

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 440 · prototype

```
UE_API void UE::Mutable::Private::FMesh::SetLayout(int32 Index,TManagedPtr<const FLayout>)
```

[Разбор связанной реализации](symbols-0528.md#sym-527848)

Комментарий исходника

```
!
```

<a id="sym-525857"></a>

## UE::Mutable::Private::FMesh::SetSkeleton

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 446 · prototype

```
UE_API void UE::Mutable::Private::FMesh::SetSkeleton(const TManagedPtr<const FSkeleton> &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527832)

<a id="sym-525858"></a>

## UE::Mutable::Private::FMesh::GetSkeleton

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 447 · prototype

```
UE_API TManagedPtr<const FSkeleton> UE::Mutable::Private::FMesh::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527831)

<a id="sym-525859"></a>

## UE::Mutable::Private::FMesh::ConvertBoneIdsToIndices

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 449 · prototype

```
UE_API void UE::Mutable::Private::FMesh::ConvertBoneIdsToIndices()
```

[Разбор связанной реализации](symbols-0528.md#sym-527833)

<a id="sym-525860"></a>

## UE::Mutable::Private::FMesh::SetPhysicsBody

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 456 · prototype

```
UE_API void UE::Mutable::Private::FMesh::SetPhysicsBody(const TManagedPtr<const FPhysicsBody> &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527835)

<a id="sym-525861"></a>

## UE::Mutable::Private::FMesh::GetPhysicsBody

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 457 · prototype

```
UE_API TManagedPtr<const FPhysicsBody> UE::Mutable::Private::FMesh::GetPhysicsBody() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527834)

<a id="sym-525862"></a>

## UE::Mutable::Private::FMesh::AddAdditionalPhysicsBody

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 459 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::AddAdditionalPhysicsBody(const TManagedPtr<const FPhysicsBody> &)
```

[Разбор связанной реализации](symbols-0528.md#sym-527836)

<a id="sym-525863"></a>

## UE::Mutable::Private::FMesh::GetAdditionalPhysicsBody

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 460 · prototype

```
UE_API TManagedPtr<const FPhysicsBody> UE::Mutable::Private::FMesh::GetAdditionalPhysicsBody(int32 I) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527837)

<a id="sym-525864"></a>

## UE::Mutable::Private::FMesh::FindBonePoseByBoneIndex

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 464 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::FindBonePoseByBoneIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527849)

Комментарий исходника

```
!
```

<a id="sym-525865"></a>

## UE::Mutable::Private::FMesh::SetBonePoseCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 467 · prototype

```
UE_API void UE::Mutable::Private::FMesh::SetBonePoseCount(int32 Count)
```

Комментарий исходника

```
!
```

<a id="sym-525866"></a>

## UE::Mutable::Private::FMesh::GetBonePoseCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 470 · prototype

```
UE_API int32 UE::Mutable::Private::FMesh::GetBonePoseCount() const
```

Комментарий исходника

```
!
```

<a id="sym-525867"></a>

## UE::Mutable::Private::FMesh::SetBonePose

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 473 · prototype

```
UE_API void UE::Mutable::Private::FMesh::SetBonePose(int32 Index,FBoneIdOrIndex BoneName,FTransform3f Transform,EBoneUsageFlags BoneUsageFlags,int8 Priority=0)
```

Комментарий исходника

```
!
```

<a id="sym-525868"></a>

## UE::Mutable::Private::FMesh::GetBonePoseId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 476 · prototype

```
UE_API FBoneIdOrIndex UE::Mutable::Private::FMesh::GetBonePoseId(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527854)

Комментарий исходника

```
! @return - Bone identifier of the pose at 'Index'.
```

<a id="sym-525869"></a>

## UE::Mutable::Private::FMesh::GetBonePoseTransform

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 479 · prototype

```
UE_API void UE::Mutable::Private::FMesh::GetBonePoseTransform(int32 BoneIndex,FTransform3f & Transform) const
```

Комментарий исходника

```
! Return a matrix stored per bone. It is a set of 16-float values.
```

<a id="sym-525870"></a>

## UE::Mutable::Private::FMesh::GetBoneUsageFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 482 · prototype

```
UE_API EBoneUsageFlags UE::Mutable::Private::FMesh::GetBoneUsageFlags(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527856)

Комментарий исходника

```
!
```

<a id="sym-525871"></a>

## UE::Mutable::Private::FMesh::SetBoneMap

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 485 · prototype

```
UE_API void UE::Mutable::Private::FMesh::SetBoneMap(const TArray<FBoneIdOrIndex> & InBoneMap)
```

[Разбор связанной реализации](symbols-0528.md#sym-527857)

Комментарий исходника

```
! Set the bonemap of this mesh
```

<a id="sym-525872"></a>

## UE::Mutable::Private::FMesh::GetBoneMap

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 488 · prototype

```
UE_API const TArray<FBoneIdOrIndex> & UE::Mutable::Private::FMesh::GetBoneMap() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527858)

Комментарий исходника

```
! Return an array containing the bonemaps of all surfaces in the mesh.
```

<a id="sym-525873"></a>

## UE::Mutable::Private::FMesh::GetId

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 494 · prototype

```
UE_API uint32 UE::Mutable::Private::FMesh::GetId() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527821)

Комментарий исходника

```
Get an internal identifier used to reference this mesh in operations like deferred
mesh building, or instance updating.
```

<a id="sym-525874"></a>

## UE::Mutable::Private::FMesh::HasMorphs

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 496 · prototype

```
UE_API bool UE::Mutable::Private::FMesh::HasMorphs() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527822)

<a id="sym-525875"></a>

## UE::Mutable::Private::FMesh::HasClothing

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 498 · prototype

```
UE_API bool UE::Mutable::Private::FMesh::HasClothing() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527823)

<a id="sym-525876"></a>

## UE::Mutable::Private::FMesh::FBonePose::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 586 · prototype

```
void UE::Mutable::Private::FMesh::FBonePose::Serialise(FOutputArchive & arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527881)

<a id="sym-525877"></a>

## UE::Mutable::Private::FMesh::FBonePose::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 587 · prototype

```
void UE::Mutable::Private::FMesh::FBonePose::Unserialise(FInputArchive & arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527882)

<a id="sym-525878"></a>

## UE::Mutable::Private::FMesh::FBonePose::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 589 · function

```
bool UE::Mutable::Private::FMesh::FBonePose::operator ==(const FBonePose & Other) const
```

AST · строки 589–595

```
591 Возвращает BoneUsageFlags == Other.BoneUsageFlags && BoneId == Other.BoneId && BonePosePriority == Other.BonePosePriority && BoneTransform.Equals(Other.BoneTransform)
```

<a id="sym-525879"></a>

## UE::Mutable::Private::FMesh::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 610 · prototype

```
void UE::Mutable::Private::FMesh::Serialise(FOutputArchive & arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527883)

<a id="sym-525880"></a>

## UE::Mutable::Private::FMesh::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 612 · prototype

```
void UE::Mutable::Private::FMesh::Unserialise(FInputArchive & arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527884)

<a id="sym-525881"></a>

## UE::Mutable::Private::FMesh::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 615 · function

```
bool UE::Mutable::Private::FMesh::operator ==(const FMesh & Other) const
```

AST · строки 615–687

```
617 Объявляет — bool bEqual = true;
619 Если (bEqual)
619   Записывает в bEqual значение (PassthroughObject == Other.PassthroughObject)
620 Если (bEqual)
620   Записывает в bEqual значение (MeshIDPrefix == Other.MeshIDPrefix)
621 Если (bEqual)
621   Записывает в bEqual значение (IndexBuffers == Other.IndexBuffers)
622 Если (bEqual)
622   Записывает в bEqual значение (VertexBuffers == Other.VertexBuffers)
623 Если (bEqual)
623   Записывает в bEqual значение (Layouts.Num() == Other.Layouts.Num())
624 Если (bEqual)
624   Записывает в bEqual значение (BonePoses.Num() == Other.BonePoses.Num())
625 Если (bEqual)
625   Записывает в bEqual значение (BoneMap.Num() == Other.BoneMap.Num())
626 Если (bEqual && Skeleton != Other.Skeleton)
628   Если (Skeleton && Other.Skeleton)
630     Записывает в bEqual значение (*Skeleton == *Other.Skeleton)
632   Иначе
634     Записывает в bEqual значение false
637 Если (bEqual && PhysicsBody != Other.PhysicsBody)
639   Если (PhysicsBody && Other.PhysicsBody)
641     Записывает в bEqual значение (*PhysicsBody == *Other.PhysicsBody)
643   Иначе
645     Записывает в bEqual значение false
648 Если (bEqual)
648   Записывает в bEqual значение (AssetUserData == Other.AssetUserData)
649 Если (bEqual)
649   Записывает в bEqual значение (AnimationSlots == Other.AnimationSlots)
650 Если (bEqual)
650   Записывает в bEqual значение (Surfaces == Other.Surfaces)
651 Если (bEqual)
651   Записывает в bEqual значение (GameplayTags == Other.GameplayTags)
652 Если (bEqual)
652   Записывает в bEqual значение (SkeletonObjects == Other.SkeletonObjects)
654 Цикл — for (int32 i = 0; bEqual && i < Layouts.Num(); ++i)
656   Обновляет bEqual операцией &= с (*Layouts[i]) == (*Other.Layouts[i])
659 Обновляет bEqual операцией &= с AdditionalBuffers.Num() == Other.AdditionalBuffers.Num()
660 Цикл — for (int32 i = 0; bEqual && i < AdditionalBuffers.Num(); ++i)
662   Обновляет bEqual операцией &= с AdditionalBuffers[i] == Other.AdditionalBuffers[i]
665 Обновляет bEqual операцией &= с BonePoses.Num() == Other.BonePoses.Num()
666 Цикл — for (int32 i = 0; bEqual && i < BonePoses.Num(); ++i)
668   Обновляет bEqual операцией &= с BonePoses[i] == Other.BonePoses[i]
671 Обновляет bEqual операцией &= с Sockets == Other.Sockets
673 Если (bEqual)
673   Записывает в bEqual значение BoneMap == Other.BoneMap
675 Обновляет bEqual операцией &= с AdditionalPhysicsBodies.Num() == Other.AdditionalPhysicsBodies.Num()
676 Цикл — for (int32 i = 0; bEqual && i < AdditionalPhysicsBodies.Num(); ++i)
678   Обновляет bEqual операцией &= с *AdditionalPhysicsBodies[i] == *Other.AdditionalPhysicsBodies[i]
681 Записывает в bEqual значение bEqual && ClothSections == Other.ClothSections
682 Записывает в bEqual значение bEqual && Morph == Other.Morph
683 Записывает в bEqual значение bEqual && MorphDataBuffer == Other.MorphDataBuffer
684 Записывает в bEqual значение bEqual && SkinWeightProfiles == Other.SkinWeightProfiles
686 Возвращает bEqual
```

<a id="sym-525882"></a>

## UE::Mutable::Private::FMesh::IsSimilar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 690 · prototype

```
UE_API bool UE::Mutable::Private::FMesh::IsSimilar(const FMesh & Other) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527885)

Комментарий исходника

```
Compare the mesh with another one, but ignore internal data like generated vertex indices.
```

<a id="sym-525883"></a>

## UE::Mutable::Private::FMesh::FVertexMatchMap::DoMatch

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 705 · prototype

```
bool UE::Mutable::Private::FMesh::FVertexMatchMap::DoMatch(int32 Vertex,int32 OtherVertex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527862)

<a id="sym-525884"></a>

## UE::Mutable::Private::FMesh::GetVertexMap

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 708 · prototype

```
UE_API void UE::Mutable::Private::FMesh::GetVertexMap(const FMesh & Other,FVertexMatchMap & VertexMap,float Tolerance=1e-3f) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527863)

<a id="sym-525885"></a>

## UE::Mutable::Private::FMesh::GetFaceVertexIndices

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 711 · prototype

```
UE_API UE::Math::TIntVector3<uint32> UE::Mutable::Private::FMesh::GetFaceVertexIndices(int32 FaceIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527861)

Комментарий исходника

```
Compare the vertex attributes to check if they match.
```

<a id="sym-525886"></a>

## UE::Mutable::Private::FMesh::HasCompatibleFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 717 · prototype

```
UE_API bool UE::Mutable::Private::FMesh::HasCompatibleFormat(const FMesh * Other) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527860)

Комментарий исходника

```
Return true if the given mesh has the same vertex and index formats, and in the same
buffer structure.
```

<a id="sym-525887"></a>

## UE::Mutable::Private::FMesh::ResetStaticFormatFlags

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 720 · prototype

```
UE_API void UE::Mutable::Private::FMesh::ResetStaticFormatFlags() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527890)

Комментарий исходника

```
Update the flags identifying the mesh format as some of the optimised formats.
```

<a id="sym-525888"></a>

## UE::Mutable::Private::FMesh::EnsureSurfaceData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 723 · prototype

```
UE_API void UE::Mutable::Private::FMesh::EnsureSurfaceData()
```

[Разбор связанной реализации](symbols-0528.md#sym-527864)

Комментарий исходника

```
Create the surface data if not present.
```

<a id="sym-525889"></a>

## UE::Mutable::Private::FMesh::CheckIntegrity

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 726 · prototype

```
UE_API void UE::Mutable::Private::FMesh::CheckIntegrity() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527886)

Комментарий исходника

```
Check mesh buffer data for possible inconsistencies
```

<a id="sym-525890"></a>

## UE::Mutable::Private::FMesh::IsClosed

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 729 · prototype

```
UE_API bool UE::Mutable::Private::FMesh::IsClosed() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527887)

Комментарий исходника

```
Return true if this mesh is closed. It is still closed if it has dangling vertices.
```

<a id="sym-525891"></a>

## UE::Mutable::Private::FMesh::ResetBufferIndices

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 735 · prototype

```
UE_API void UE::Mutable::Private::FMesh::ResetBufferIndices()
```

[Разбор связанной реализации](symbols-0528.md#sym-527865)

Комментарий исходника

```
Change the buffer descriptions so that all buffer indices start at 0 and are in the
same order than memory.
```

<a id="sym-525892"></a>

## UE::Mutable::Private::FMesh::Log

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/Mesh.h, строка 738 · prototype

```
UE_API void UE::Mutable::Private::FMesh::Log(FString & Out,int32 VertexLimit) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527892)

Комментарий исходника

```
Debug: get a text representation of the mesh
```

<a id="sym-525893"></a>

## UE::Mutable::Private::MemoryCounters::FMeshMemoryCounter::Get

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 17 · prototype

```
std::atomic<SSIZE_T> & UE::Mutable::Private::MemoryCounters::FMeshMemoryCounter::Get()
```

[Разбор связанной реализации](symbols-0528.md#sym-527896)

<a id="sym-525894"></a>

## UE::Mutable::Private::GetMeshFormatData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 87 · prototype

```
const FMeshBufferFormatData & UE::Mutable::Private::GetMeshFormatData(EMeshBufferFormat Format)
```

[Разбор связанной реализации](symbols-0528.md#sym-527902)

<a id="sym-525895"></a>

## UE::Mutable::Private::FMeshBufferChannel::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 154 · function

```
bool UE::Mutable::Private::FMeshBufferChannel::operator ==(const FMeshBufferChannel & Other) const
```

AST · строки 154–161

```
156 Возвращает (Semantic == Other.Semantic) && (Format == Other.Format) && (SemanticIndex == Other.SemanticIndex) && (Offset == Other.Offset) && (ComponentCount == Other.ComponentCount)
```

<a id="sym-525896"></a>

## UE::Mutable::Private::FMeshBuffer::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 175 · prototype

```
void UE::Mutable::Private::FMeshBuffer::Serialise(UE::Mutable::Private::FOutputArchive & Arch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-525897"></a>

## UE::Mutable::Private::FMeshBuffer::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 176 · prototype

```
void UE::Mutable::Private::FMeshBuffer::Unserialise(UE::Mutable::Private::FInputArchive & Arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-525898"></a>

## UE::Mutable::Private::FMeshBuffer::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 178 · function

```
bool UE::Mutable::Private::FMeshBuffer::operator ==(const FMeshBuffer & Other) const
```

AST · строки 178–185

```
180 Объявляет — bool bEqual = (Channels == Other.Channels);
181 Записывает в bEqual значение bEqual && (ElementSize == Other.ElementSize)
182 Записывает в bEqual значение bEqual && (Data == Other.Data)
184 Возвращает bEqual
```

<a id="sym-525899"></a>

## UE::Mutable::Private::FMeshBuffer::HasSemantic

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 188 · function

```
bool UE::Mutable::Private::FMeshBuffer::HasSemantic(EMeshBufferSemantic Semantic) const
```

AST · строки 188–198

```
190 Перебор — for (const FMeshBufferChannel& Channel : Channels)
192   Если (Channel.Semantic == Semantic)
194     Возвращает true
197 Возвращает false
```

<a id="sym-525900"></a>

## UE::Mutable::Private::FMeshBuffer::HasSameFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 200 · function

```
bool UE::Mutable::Private::FMeshBuffer::HasSameFormat(const FMeshBuffer & Other) const
```

AST · строки 200–203

```
202 Возвращает (Channels == Other.Channels && ElementSize == Other.ElementSize)
```

<a id="sym-525901"></a>

## UE::Mutable::Private::FMeshBuffer::HasPadding

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 205 · function

```
bool UE::Mutable::Private::FMeshBuffer::HasPadding() const
```

AST · строки 205–214

```
207 Объявляет — uint32 ActualElementSize = 0;
208 Перебор — for (const FMeshBufferChannel& Channel : Channels)
210   Обновляет ActualElementSize операцией += с Channel.ComponentCount * GetMeshFormatData(Channel.Format).SizeInBytes
212 Вызывает check(ActualElementSize <= ElementSize)
213 Возвращает ActualElementSize < ElementSize
```

<a id="sym-525902"></a>

## UE::Mutable::Private::ENUM_CLASS_FLAGS

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 223 · prototype

```
UE::Mutable::Private::ENUM_CLASS_FLAGS(EMeshBufferSetFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-525903"></a>

## UE::Mutable::Private::FMeshBufferSet::Serialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 234 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::Serialise(FOutputArchive & Arch) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527903)

<a id="sym-525904"></a>

## UE::Mutable::Private::FMeshBufferSet::Unserialise

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 235 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::Unserialise(FInputArchive & Arch)
```

[Разбор связанной реализации](symbols-0528.md#sym-527904)

<a id="sym-525905"></a>

## UE::Mutable::Private::FMeshBufferSet::operator ==

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 237 · function

```
bool UE::Mutable::Private::FMeshBufferSet::operator ==(const FMeshBufferSet & Other) const
```

AST · строки 237–243

```
239 Возвращает ElementCount == Other.ElementCount && Buffers == Other.Buffers && Flags == Other.Flags
```

<a id="sym-525906"></a>

## UE::Mutable::Private::FMeshBufferSet::GetElementCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 248 · prototype

```
UE_API int32 UE::Mutable::Private::FMeshBufferSet::GetElementCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527905)

Комментарий исходника

```
Get the number of elements in the buffers
```

<a id="sym-525907"></a>

## UE::Mutable::Private::FMeshBufferSet::SetElementCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 254 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::SetElementCount(int32 Count,EMemoryInitPolicy MemoryInitPolicy=EMemoryInitPolicy::Uninitialized)
```

[Разбор связанной реализации](symbols-0528.md#sym-527906)

Комментарий исходника

```
Set the number of vertices in the mesh. This will resize the vertex buffers keeping the
previous data when possible. New data content is defined by MemoryInitPolicy.
```

<a id="sym-525908"></a>

## UE::Mutable::Private::FMeshBufferSet::GetElementSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 260 · prototype

```
UE_API int32 UE::Mutable::Private::FMeshBufferSet::GetElementSize(int32 Buffer) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527917)

Комментарий исходника

```
Get the size in bytes of a buffer element.
@param buffer index of the buffer from 0 to GetBufferCount()-1
```

<a id="sym-525909"></a>

## UE::Mutable::Private::FMeshBufferSet::GetBufferCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 263 · prototype

```
UE_API int32 UE::Mutable::Private::FMeshBufferSet::GetBufferCount() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527907)

Комментарий исходника

```
Get the number of vertex buffers in the mesh
```

<a id="sym-525910"></a>

## UE::Mutable::Private::FMeshBufferSet::SetBufferCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 266 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::SetBufferCount(int32 Count)
```

[Разбор связанной реализации](symbols-0528.md#sym-527908)

Комментарий исходника

```
Set the number of vertex buffers in the mesh.
```

<a id="sym-525911"></a>

## UE::Mutable::Private::FMeshBufferSet::GetBufferChannelCount

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 272 · prototype

```
UE_API int32 UE::Mutable::Private::FMeshBufferSet::GetBufferChannelCount(int32 BufferIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527909)

Комментарий исходника

```
Get the number of channels in a vertex buffer.
\param buffer index of the vertex buffer from 0 to GetBufferCount()-1
```

<a id="sym-525912"></a>

## UE::Mutable::Private::FMeshBufferSet::GetChannel

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 285 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::GetChannel(int32 BufferIndex,int32 ChannelIndex,EMeshBufferSemantic * SemanticPtr,int32 * SemanticIndexPtr,EMeshBufferFormat * FormatPtr,int32 * ComponentCountPtr,int32 * OffsetPtr) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527910)

Комментарий исходника

```
Get a channel of a buffer by index
\param buffer index of the vertex buffer from 0 to GetBufferCount()-1
\param channel index of the channel from 0 to GetBufferChannelCount( buffer )-1
\param[out] pSemantic semantic of the channel
\param[out] pSemanticIndex index of the semantic in case of having more than one of the
			same type.
\param[out] pFormat data format of the channel
\param[out] pComponentCount components of an element of the channel
\param[out] pOffset offset in bytes from the beginning of an element of the buffer
```

<a id="sym-525913"></a>

## UE::Mutable::Private::FMeshBufferSet::SetBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 306 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::SetBuffer(int32 BufferIndex,int32 ElementSize,int32 ChannelCount,const EMeshBufferSemantic * SemanticsPtr=nullptr,const int32 * SemanticIndicesPtr=nullptr,const EMeshBufferFormat * FormatsPtr=nullptr,const int32 * ComponentCountsPtr=nullptr,const int32 * OffsetsPtr=nullptr,EMemoryInitPolicy MemoryInitPolicy=EMemoryInitPolicy::Uninitialized)
```

[Разбор связанной реализации](symbols-0528.md#sym-527911)

Комментарий исходника

```
Set all the channels of a buffer
\param buffer index of the buffer from 0 to GetBufferCount()-1
\param elementSize sizei n bytes of a vertex element in this buffer
\param channelCount number of channels to set in the buffer
\param pSemantics buffer of channelCount semantics
\param pSemanticIndices buffer of indices for the semantic of every channel
\param pFormats buffer of channelCount formats
\param pComponentCounts buffer of channelCount component counts
\param pOffsets offsets in bytes of every particular channel inside the buffer element
```

<a id="sym-525914"></a>

## UE::Mutable::Private::FMeshBufferSet::SetBufferChannel

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 323 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::SetBufferChannel(int32 BufferIndex,int32 ChannelIndex,EMeshBufferSemantic Semantic,int32 SemanticIndex,EMeshBufferFormat Format,int32 ComponentCount,int32 Offset)
```

[Разбор связанной реализации](symbols-0528.md#sym-527912)

Комментарий исходника

```
Set one  channels of a buffer
\param buffer index of the buffer from 0 to GetBufferCount()-1
\param elementSize sizei n bytes of a vertex element in this buffer
\param channelIndex number of channels to set in the buffer
```

<a id="sym-525915"></a>

## UE::Mutable::Private::FMeshBufferSet::GetBufferData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 340 · prototype

```
UE_API uint8 * UE::Mutable::Private::FMeshBufferSet::GetBufferData(int32 Buffer)
```

[Разбор связанной реализации](symbols-0528.md#sym-527913)

Комментарий исходника

```
Get a pointer to the object-owned data of a buffer.
Channel data is interleaved for every element and packed in the order it was set
without any padding.
\param buffer index of the buffer from 0 to GetBufferCount()-1
\todo Add padding support for better alignment of buffer elements.
```

<a id="sym-525916"></a>

## UE::Mutable::Private::FMeshBufferSet::GetBufferData

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 341 · prototype

```
UE_API const uint8 * UE::Mutable::Private::FMeshBufferSet::GetBufferData(int32 Buffer) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527914)

<a id="sym-525917"></a>

## UE::Mutable::Private::FMeshBufferSet::GetBufferDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 342 · prototype

```
UE_API uint32 UE::Mutable::Private::FMeshBufferSet::GetBufferDataSize(int32 Buffer) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527915)

<a id="sym-525918"></a>

## UE::Mutable::Private::FMeshBufferSet::FindChannel

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 356 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::FindChannel(EMeshBufferSemantic Semantic,int32 SemanticIndex,int32 * BufferPtr,int32 * ChannelPtr) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527916)

Комментарий исходника

```
Find the index of a buffer channel by semantic and relative index inside the semantic.
\param semantic Semantic of the channel we are searching.
\param semanticIndex Index of the semantic of the channel we are searching. e.g. if we
        want the second set of texture coordinates, it should be 1.
\param[out] pBuffer -1 if the channel is not found, otherwise it will contain the index
of the buffer where the channel was found.
\param[out] pChannel -1 if the channel is not found, otherwise it will contain the
channel index of the channel inside the buffer returned at [buffer]
```

<a id="sym-525919"></a>

## UE::Mutable::Private::FMeshBufferSet::GetChannelOffset

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 363 · prototype

```
UE_API int32 UE::Mutable::Private::FMeshBufferSet::GetChannelOffset(int32 Buffer,int32 Channel) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527918)

Комментарий исходника

```
Get the offset in bytes of the data of this channel inside an element data.
\param buffer index of the buffer from 0 to GetBufferCount()-1
\param channel index of the channel from 0 to GetBufferChannelCount( buffer )-1
```

<a id="sym-525920"></a>

## UE::Mutable::Private::FMeshBufferSet::AddBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 369 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::AddBuffer(const FMeshBufferSet & Other,int32 BufferIndex)
```

[Разбор связанной реализации](symbols-0528.md#sym-527919)

Комментарий исходника

```
Add a new buffer by cloning a buffer from another set.
The buffers must have the same number of elements.
```

<a id="sym-525921"></a>

## UE::Mutable::Private::FMeshBufferSet::HasSameFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 372 · prototype

```
UE_API bool UE::Mutable::Private::FMeshBufferSet::HasSameFormat(const FMeshBufferSet & Other) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527921)

Комментарий исходника

```
Return true if the formats of the two vertex buffers set match. *
```

<a id="sym-525922"></a>

## UE::Mutable::Private::FMeshBufferSet::RemoveBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 378 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::RemoveBuffer(int32 BufferIndex)
```

[Разбор связанной реализации](symbols-0528.md#sym-527920)

Комментарий исходника

```
Remove the buffer at the specified position. This "invalidates" any buffer index that
was referencing buffers after the removed one.
```

<a id="sym-525923"></a>

## UE::Mutable::Private::FMeshBufferSet::CopyElement

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 386 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::CopyElement(uint32 FromIndex,uint32 ToIndex)
```

[Разбор связанной реализации](symbols-0528.md#sym-527925)

Комментарий исходника

```
Copy an element from one position to another, overwriting the other element.
Both positions must be valid, buffer size won't change.
```

<a id="sym-525924"></a>

## UE::Mutable::Private::FMeshBufferSet::HasSameFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 389 · prototype

```
UE_API bool UE::Mutable::Private::FMeshBufferSet::HasSameFormat(int32 ThisBufferIndex,const FMeshBufferSet & pOther,int32 OtherBufferIndex) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527922)

Комментарий исходника

```
Compare the format of the two buffers at index buffer and return true if they match. *
```

<a id="sym-525925"></a>

## UE::Mutable::Private::FMeshBufferSet::GetDataSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 392 · prototype

```
UE_API int32 UE::Mutable::Private::FMeshBufferSet::GetDataSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527923)

Комментарий исходника

```
Get the total memory size of the buffers and this struct
```

<a id="sym-525926"></a>

## UE::Mutable::Private::FMeshBufferSet::GetAllocatedSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 395 · prototype

```
UE_API int32 UE::Mutable::Private::FMeshBufferSet::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527924)

<a id="sym-525927"></a>

## UE::Mutable::Private::FMeshBufferSet::IsSpecialBufferToIgnoreInSimilar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 401 · prototype

```
UE_API bool UE::Mutable::Private::FMeshBufferSet::IsSpecialBufferToIgnoreInSimilar(const FMeshBuffer & Buffer) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527926)

Комментарий исходника

```
Compare the mesh buffer with another one, but ignore internal data like generated
vertex indices.
```

<a id="sym-525928"></a>

## UE::Mutable::Private::FMeshBufferSet::IsSimilar

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 409 · prototype

```
UE_API bool UE::Mutable::Private::FMeshBufferSet::IsSimilar(const FMeshBufferSet & Other) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527928)

Комментарий исходника

```
Compare the mesh buffer with another one, but ignore internal data like generated
vertex indices. Be aware this method compares the data byte by byte without checking
if the data belong to the buffer components and could give false negatives if unset 
padding data is present.
```

<a id="sym-525929"></a>

## UE::Mutable::Private::FMeshBufferSet::IsSimilarRobust

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 416 · prototype

```
UE_API bool UE::Mutable::Private::FMeshBufferSet::IsSimilarRobust(const FMeshBufferSet & Other,bool bCompareUVs) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527927)

Комментарий исходника

```
Compare the mesh buffer with another one, but ignore internal data like generated
vertex indices. This version compares the data component-wise, skipping any memory
not specified in the buffer description.
```

<a id="sym-525930"></a>

## UE::Mutable::Private::FMeshBufferSet::ResetBufferIndices

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 422 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::ResetBufferIndices()
```

[Разбор связанной реализации](symbols-0528.md#sym-527929)

Комментарий исходника

```
Change the buffer descriptions so that all buffer indices start at 0 and are in the
same order than memory.
```

<a id="sym-525931"></a>

## UE::Mutable::Private::FMeshBufferSet::UpdateOffsets

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 425 · prototype

```
UE_API void UE::Mutable::Private::FMeshBufferSet::UpdateOffsets(int32 BufferIndex)
```

[Разбор связанной реализации](symbols-0528.md#sym-527930)

<a id="sym-525932"></a>

## UE::Mutable::Private::FMeshBufferSet::HasAnySemanticWithDifferentFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 428 · prototype

```
UE_API bool UE::Mutable::Private::FMeshBufferSet::HasAnySemanticWithDifferentFormat(EMeshBufferSemantic Semantic,EMeshBufferFormat ExpectedFormat) const
```

[Разбор связанной реализации](symbols-0528.md#sym-527931)

Комментарий исходника

```
Check that all channels of a specific semantic use the provided format.
```

<a id="sym-525933"></a>

## UE::Mutable::Private::FMeshBufferSet::IsDescriptor

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 431 · prototype

```
UE_API bool UE::Mutable::Private::FMeshBufferSet::IsDescriptor() const
```

[Разбор связанной реализации](symbols-0528.md#sym-527932)

Комментарий исходника

```
Check if this buffer set is only a format descriptor, e.i. reports num elements larger than 0 but does not hold any data
```

<a id="sym-525934"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 435 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_SERIALISABLE(FMeshBufferChannel)
```

[Одноимённые определения макроса](macros.md#macro-1571)

<a id="sym-525935"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 436 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_POD_VECTOR_SERIALISABLE(FMeshBufferChannel)
```

[Одноимённые определения макроса](macros.md#macro-1572)

<a id="sym-525936"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 437 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(EMeshBufferFormat)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525937"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 438 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(EMeshBufferSemantic)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525938"></a>

## UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferSet.h, строка 439 · prototype

```
UE::Mutable::Private::MUTABLE_DEFINE_ENUM_SERIALISABLE(EMeshBufferSetFlags)
```

[Одноимённые определения макроса](macros.md#macro-1570)

<a id="sym-525939"></a>

## UE::Mutable::Private::MeshBufferUtils::SetupVertexPositionsBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferUtils.h, строка 28 · prototype

```
UE_API void UE::Mutable::Private::MeshBufferUtils::SetupVertexPositionsBuffer(const int32 & InCurrentVertexBuffer,FMeshBufferSet & OutTargetVertexBuffers)
```

[Разбор связанной реализации](symbols-0528.md#sym-527935)

Комментарий исходника

```
Sets up all the channels that ought to be part of the Vertex Position Buffer of the Mutable mesh owning the provided MeshBufferSet
@param InCurrentVertexBuffer Index of the Vertex Buffer being set up inside the OutTargetVertexBuffers.
@param OutTargetVertexBuffers Mesh buffer to be set up.
```

<a id="sym-525940"></a>

## UE::Mutable::Private::MeshBufferUtils::SetupTangentBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferUtils.h, строка 35 · prototype

```
UE_API void UE::Mutable::Private::MeshBufferUtils::SetupTangentBuffer(const int32 & InCurrentVertexBuffer,FMeshBufferSet & OutTargetVertexBuffers)
```

[Разбор связанной реализации](symbols-0528.md#sym-527936)

Комментарий исходника

```
Sets up all the channels that ought to be part of the Vertex Tangent Buffer of the Mutable mesh owning the provided MeshBufferSet
@param InCurrentVertexBuffer Index of the Vertex Buffer being set up inside the OutTargetVertexBuffers.
@param OutTargetVertexBuffers Mesh buffer to be set up.
```

<a id="sym-525941"></a>

## UE::Mutable::Private::MeshBufferUtils::SetupTexCoordinatesBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferUtils.h, строка 44 · prototype

```
UE_API void UE::Mutable::Private::MeshBufferUtils::SetupTexCoordinatesBuffer(const int32 & InCurrentVertexBuffer,const int32 & InChannelCount,bool bHighPrecision,FMeshBufferSet & OutTargetVertexBuffers,const int32 * InTextureSemanticIndicesOverride=nullptr)
```

[Разбор связанной реализации](symbols-0528.md#sym-527937)

Комментарий исходника

```
Sets up all the channels that ought to be part of the Vertex Texture Coordinates Buffer of the Mutable mesh owning the provided MeshBufferSet
@param InCurrentVertexBuffer Index of the Vertex Buffer being set up inside the OutTargetVertexBuffers.
@param InChannelCount Determines the amount of TexCord channels able to be added onto the buffer.
@param OutTargetVertexBuffers Mesh buffer to be set up.
@param InTextureSemanticIndicesOverride (Optional) If you are certain of the texture semantic indices that should be used populate this argument, if not, leave it as null
```

<a id="sym-525942"></a>

## UE::Mutable::Private::MeshBufferUtils::SetupSkinBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferUtils.h, строка 53 · prototype

```
UE_API void UE::Mutable::Private::MeshBufferUtils::SetupSkinBuffer(const int32 & InCurrentVertexBuffer,const int32 & MaxBoneIndexTypeSizeBytes,const int32 & MaxBoneWeightTypeSizeBytes,const int32 & MaxNumBonesPerVertex,FMeshBufferSet & OutTargetVertexBuffers)
```

[Разбор связанной реализации](symbols-0528.md#sym-527938)

Комментарий исходника

```
Sets up all the channels that ought to be part of the Vertex Skin Buffer of the Mutable mesh owning the provided MeshBufferSet
@param InCurrentVertexBuffer Index of the Vertex Buffer being set up inside the OutTargetVertexBuffers.
@param MaxBoneIndexTypeSizeBytes Maximum size of the vertex bone index type.
@param MaxNumBonesPerVertex Amount of bone influences a vertex can have.
@param OutTargetVertexBuffers Mesh buffer to be set up.
```

<a id="sym-525943"></a>

## UE::Mutable::Private::MeshBufferUtils::SetupVertexColorBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferUtils.h, строка 61 · prototype

```
UE_API void UE::Mutable::Private::MeshBufferUtils::SetupVertexColorBuffer(const int32 & InCurrentVertexBuffer,FMeshBufferSet & OutTargetVertexBuffers)
```

[Разбор связанной реализации](symbols-0528.md#sym-527939)

Комментарий исходника

```
Sets up all the channels that ought to be part of the Vertex Color Buffer of the Mutable mesh owning the provided MeshBufferSet
@param InCurrentVertexBuffer Index of the Vertex Buffer being set up inside the OutTargetVertexBuffers.
@param OutTargetVertexBuffers Mesh buffer to be set up.
```

<a id="sym-525944"></a>

## UE::Mutable::Private::MeshBufferUtils::SetupIndexBuffer

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshBufferUtils.h, строка 69 · prototype

```
UE_API void UE::Mutable::Private::MeshBufferUtils::SetupIndexBuffer(FMeshBufferSet & OutTargetIndexBuffers,EMeshBufferFormat InFormat)
```

[Разбор связанной реализации](symbols-0528.md#sym-527940)

Комментарий исходника

```
Sets up all the channels that ought to be part of the Index Buffer of the Mutable mesh owning the provided MeshBufferSet
@param OutTargetIndexBuffers Index buffer to be set up.
```

<a id="sym-525945"></a>

## UE::Mutable::Private::GetMeshBuf

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 18 · function

```
void UE::Mutable::Private::GetMeshBuf(FMesh * Mesh,EMeshBufferSemantic Semantic,EMeshBufferFormat expectedFormat,int32 expectedComponents,uint8 * & pBuf,int32 & elemSize)
```

AST · строки 18–49

```
29 Операция — (void)expectedFormat
30 Операция — (void)expectedComponents
32 Объявляет — int32 BufferIndex = -1;
33 Объявляет — int32 ChannelIndex = -1;
34 Вызывает Mesh->GetVertexBuffers().FindChannel( Semantic, 0, &BufferIndex, &ChannelIndex )
35 Вызывает check( BufferIndex>=0 && ChannelIndex>=0 )
37 Объявляет — EMeshBufferSemantic realSemantic = EMeshBufferSemantic::None;
38 Объявляет — int32 realSemanticIndex = 0;
39 Объявляет — EMeshBufferFormat format = EMeshBufferFormat::None;
40 Объявляет — int32 components = 0;
41 Объявляет — int32 offset = 0;
42 Вызывает Mesh->GetVertexBuffers().GetChannel( BufferIndex, ChannelIndex, &realSemantic, &realSemanticIndex, &format, &components, &offset )
43 Вызывает check( realSemantic == Semantic )
44 Вызывает check( format == expectedFormat )
45 Вызывает check( components == expectedComponents )
46 Записывает в elemSize значение Mesh->GetVertexBuffers().GetElementSize( BufferIndex )
47 Записывает в pBuf значение Mesh->GetVertexBuffers().GetBufferData( BufferIndex )
48 Обновляет pBuf операцией += с offset
```

<a id="sym-525946"></a>

## UE::Mutable::Private::GetMeshBuf

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 53 · function

```
void UE::Mutable::Private::GetMeshBuf(const FMesh * Mesh,EMeshBufferSemantic Semantic,EMeshBufferFormat expectedFormat,int32 expectedComponents,const uint8 * & pBuf,int32 & elemSize)
```

AST · строки 53–85

```
64 Операция — (void)expectedFormat
65 Операция — (void)expectedComponents
67 Объявляет — int32 BufferIndex = -1;
68 Объявляет — int32 ChannelIndex = -1;
69 Вызывает Mesh->GetVertexBuffers().FindChannel( Semantic, 0, &BufferIndex, &ChannelIndex )
70 Вызывает check( BufferIndex>=0 && ChannelIndex>=0 )
72 Объявляет — EMeshBufferSemantic realSemantic = EMeshBufferSemantic::None;
73 Объявляет — int32 realSemanticIndex = 0;
74 Объявляет — EMeshBufferFormat format = EMeshBufferFormat::None;
75 Объявляет — int32 components = 0;
76 Объявляет — int32 offset = 0;
77 Вызывает Mesh->GetVertexBuffers().GetChannel ( BufferIndex, ChannelIndex, &realSemantic, &realSemanticIndex, &format, &components, &offset )
79 Вызывает check( realSemantic == Semantic )
80 Вызывает check( format == expectedFormat )
81 Вызывает check( components == expectedComponents )
82 Записывает в elemSize значение Mesh->GetVertexBuffers().GetElementSize( BufferIndex )
83 Записывает в pBuf значение Mesh->GetVertexBuffers().GetBufferData( BufferIndex )
84 Обновляет pBuf операцией += с offset
```

<a id="sym-525947"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::UntypedMeshBufferIterator

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 96 · function

```
UE::Mutable::Private::UntypedMeshBufferIterator::UntypedMeshBufferIterator()
```

AST · строки 96–102

```
98 Записывает в Format значение EMeshBufferFormat::None
99 Записывает в Components значение 0
100 Записывает в ElementSize значение 0
101 Записывает в Buffer значение nullptr
```

<a id="sym-525948"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::UntypedMeshBufferIterator

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 105 · function

```
UE::Mutable::Private::UntypedMeshBufferIterator::UntypedMeshBufferIterator(FMeshBufferSet & BufferSet,EMeshBufferSemantic Semantic,int32 SemanticIndex=0)
```

AST · строки 105–145

```
112 Объявляет — int32 BufferIndex = -1;
113 Объявляет — int32 ChannelIndex = -1;
114 Вызывает BufferSet.FindChannel( Semantic, SemanticIndex, &BufferIndex, &ChannelIndex )
116 Если ( BufferIndex>=0 && ChannelIndex>=0 )
118   Объявляет — EMeshBufferSemantic realSemantic = EMeshBufferSemantic::None;
119   Объявляет — int32 realSemanticIndex = 0;
120   Записывает в Format значение EMeshBufferFormat::None
121   Записывает в Components значение 0
122   Объявляет — int32 offset = 0;
123   Вызывает BufferSet.GetChannel ( BufferIndex, ChannelIndex, &realSemantic, &realSemanticIndex, &Format, &Components, &offset )
130   Вызывает check( realSemantic == Semantic )
131   Вызывает check( realSemanticIndex == SemanticIndex )
133   Записывает в ElementSize значение BufferSet.GetElementSize( BufferIndex )
135   Записывает в Buffer значение BufferSet.GetBufferData( BufferIndex )
136   Обновляет Buffer операцией += с offset
138 Иначе
140   Записывает в Format значение EMeshBufferFormat::None
141   Записывает в Components значение 0
142   Записывает в ElementSize значение 0
143   Записывает в Buffer значение nullptr
```

<a id="sym-525949"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::ptr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 147 · function

```
uint8 * UE::Mutable::Private::UntypedMeshBufferIterator::ptr() const
```

AST · строки 147–150

```
149 Возвращает Buffer
```

<a id="sym-525950"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::operator ++

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 152 · function

```
void UE::Mutable::Private::UntypedMeshBufferIterator::operator ++()
```

AST · строки 152–155

```
154 Обновляет Buffer операцией += с ElementSize
```

<a id="sym-525951"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::operator ++

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 157 · function

```
void UE::Mutable::Private::UntypedMeshBufferIterator::operator ++(int32)
```

AST · строки 157–160

```
159 Обновляет Buffer операцией += с ElementSize
```

<a id="sym-525952"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::operator +=

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 162 · function

```
void UE::Mutable::Private::UntypedMeshBufferIterator::operator +=(int32 c)
```

AST · строки 162–165

```
164 Обновляет Buffer операцией += с c*ElementSize
```

<a id="sym-525953"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::operator +

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 167 · function

```
UntypedMeshBufferIterator UE::Mutable::Private::UntypedMeshBufferIterator::operator +(int32 c) const
```

AST · строки 167–173

```
169 Объявляет — UntypedMeshBufferIterator res = *this;
170 Обновляет res операцией += с c
172 Возвращает res
```

<a id="sym-525954"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::operator -

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 175 · function

```
SIZE_T UE::Mutable::Private::UntypedMeshBufferIterator::operator -(const UntypedMeshBufferIterator & Other) const
```

AST · строки 175–185

```
178 Если (ElementSize == 0)
180   Возвращает 0
182 Вызывает check( Other.ElementSize == ElementSize )
183 Вызывает check( (ptr()-Other.ptr()) % ElementSize == 0 )
184 Возвращает (ptr()-Other.ptr()) / ElementSize
```

<a id="sym-525955"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetElementSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 187 · function

```
int32 UE::Mutable::Private::UntypedMeshBufferIterator::GetElementSize() const
```

AST · строки 187–190

```
189 Возвращает ElementSize
```

<a id="sym-525956"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 192 · function

```
EMeshBufferFormat UE::Mutable::Private::UntypedMeshBufferIterator::GetFormat() const
```

AST · строки 192–195

```
194 Возвращает Format
```

<a id="sym-525957"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetComponents

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 197 · function

```
int32 UE::Mutable::Private::UntypedMeshBufferIterator::GetComponents() const
```

AST · строки 197–200

```
199 Возвращает Components
```

<a id="sym-525958"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetAsVec4f

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 202 · function

```
FVector4f UE::Mutable::Private::UntypedMeshBufferIterator::GetAsVec4f() const
```

AST · строки 202–212

```
204 Объявляет — FVector4f res;
206 Цикл — for (int32 c=0; c< FMath::Min(Components,4); ++c)
208   Вызывает ConvertData( c, &res[0], EMeshBufferFormat::Float32, ptr(), Format )
211 Возвращает res
```

<a id="sym-525959"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetAsVec3f

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 214 · function

```
FVector3f UE::Mutable::Private::UntypedMeshBufferIterator::GetAsVec3f() const
```

AST · строки 214–222

```
216 Объявляет — FVector3f res = { 0,0,0 };
217 Цикл — for (int32 c = 0; c < FMath::Min(Components, 3); ++c)
219   Вызывает ConvertData(c, &res[0], EMeshBufferFormat::Float32, ptr(), Format)
221 Возвращает res
```

<a id="sym-525960"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetAsVec3d

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 224 · function

```
FVector3d UE::Mutable::Private::UntypedMeshBufferIterator::GetAsVec3d() const
```

AST · строки 224–232

```
226 Объявляет — FVector3d res = { 0,0,0 };
227 Цикл — for (int32 c = 0; c < FMath::Min(Components, 3); ++c)
229   Вызывает ConvertData(c, &res[0], EMeshBufferFormat::Float64, ptr(), Format)
231 Возвращает res
```

<a id="sym-525961"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetAsVec2f

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 234 · function

```
FVector2f UE::Mutable::Private::UntypedMeshBufferIterator::GetAsVec2f() const
```

AST · строки 234–243

```
236 Объявляет — FVector2f res = {0.0f, 0.0f};
237 Цикл — for (int32 c = 0; c < FMath::Min(Components, 2); ++c)
239   Вызывает ConvertData(c, &res[0], EMeshBufferFormat::Float32, ptr(), Format)
242 Возвращает res
```

<a id="sym-525962"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetAsUINT32

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 245 · function

```
uint32 UE::Mutable::Private::UntypedMeshBufferIterator::GetAsUINT32() const
```

AST · строки 245–250

```
247 Объявляет — uint32 res;
248 Вызывает ConvertData(0, &res, EMeshBufferFormat::UInt32, ptr(), Format)
249 Возвращает res
```

<a id="sym-525963"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::GetAsUINT64

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 252 · function

```
uint64 UE::Mutable::Private::UntypedMeshBufferIterator::GetAsUINT64() const
```

AST · строки 252–257

```
254 Объявляет — uint64 res;
255 Вызывает ConvertData(0, &res, EMeshBufferFormat::UInt64, ptr(), Format)
256 Возвращает res
```

<a id="sym-525964"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::SetFromUINT32

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 259 · function

```
void UE::Mutable::Private::UntypedMeshBufferIterator::SetFromUINT32(uint32 v)
```

AST · строки 259–262

```
261 Вызывает ConvertData(0, ptr(), Format, &v, EMeshBufferFormat::UInt32)
```

<a id="sym-525965"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::SetFromVec3f

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 264 · function

```
void UE::Mutable::Private::UntypedMeshBufferIterator::SetFromVec3f(const FVector3f & v)
```

AST · строки 264–270

```
266 Цикл — for (int32 c = 0; c < FMath::Min(Components, 3); ++c)
268   Вызывает ConvertData(c, ptr(), Format, &v, EMeshBufferFormat::Float32)
```

<a id="sym-525966"></a>

## UE::Mutable::Private::UntypedMeshBufferIterator::SetFromVec3d

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 272 · function

```
void UE::Mutable::Private::UntypedMeshBufferIterator::SetFromVec3d(const FVector3d & v)
```

AST · строки 272–278

```
274 Цикл — for (int32 c = 0; c < FMath::Min(Components, 3); ++c)
276   Вызывает ConvertData(c, ptr(), Format, &v, EMeshBufferFormat::Float64)
```

<a id="sym-525967"></a>

## UE::Mutable::Private::MeshBufferIterator::MeshBufferIterator

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 299 · function

```
UE::Mutable::Private::MeshBufferIterator::MeshBufferIterator(FMeshBufferSet & BufferSet,EMeshBufferSemantic Semantic,int32 SemanticIndex=0)
```

AST · строки 299–347

```
305 Инициализирует — : UntypedMeshBufferIterator( BufferSet, Semantic, SemanticIndex )
307 Если (Buffer)
310   Объявляет — int32 BufferIndex = -1;
311   Объявляет — int32 ChannelIndex = -1;
312   Вызывает BufferSet.FindChannel(Semantic, SemanticIndex, &BufferIndex, &ChannelIndex)
314   Если (BufferIndex >= 0 && ChannelIndex >= 0)
316     Объявляет — EMeshBufferSemantic realSemantic = EMeshBufferSemantic::None;
317     Объявляет — int32 realSemanticIndex = 0;
318     Объявляет — EMeshBufferFormat format = EMeshBufferFormat::None;
319     Объявляет — int32 components = 0;
320     Объявляет — int32 offset = 0;
321     Вызывает BufferSet.GetChannel ( BufferIndex, ChannelIndex, &realSemantic, &realSemanticIndex, &format, &components, &offset )
329     Если (format!=FORMAT || components!=COMPONENTS)
332       Записывает в Format значение EMeshBufferFormat::None
333       Записывает в Components значение 0
334       Записывает в ElementSize значение 0
335       Записывает в Buffer значение nullptr
338   Иначе
341     Записывает в Format значение EMeshBufferFormat::None
342     Записывает в Components значение 0
343     Записывает в ElementSize значение 0
344     Записывает в Buffer значение nullptr
```

<a id="sym-525968"></a>

## UE::Mutable::Private::MeshBufferIterator::operator *

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 350 · function

```
CTYPE * UE::Mutable::Private::MeshBufferIterator::operator *()
```

AST · строки 350–353

```
352 Возвращает reinterpret_cast<CTYPE*>(Buffer)
```

<a id="sym-525969"></a>

## UE::Mutable::Private::MeshBufferIterator::operator +

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 355 · function

```
MeshBufferIterator<FORMAT,CTYPE,COMPONENTS> UE::Mutable::Private::MeshBufferIterator::operator +(int32 c) const
```

AST · строки 355–360

```
357 Объявляет — MeshBufferIterator<FORMAT,CTYPE,COMPONENTS> res = *this;
358 Обновляет res операцией += с c
359 Возвращает res
```

<a id="sym-525970"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::UntypedMeshBufferIteratorConst

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 372 · prototype

```
UE::Mutable::Private::UntypedMeshBufferIteratorConst::UntypedMeshBufferIteratorConst()
```

Явное объявление · строки 372–372

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-525971"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::UntypedMeshBufferIteratorConst

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 373 · prototype

```
UE::Mutable::Private::UntypedMeshBufferIteratorConst::UntypedMeshBufferIteratorConst(UntypedMeshBufferIteratorConst &&)
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-525972"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::UntypedMeshBufferIteratorConst

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 374 · prototype

```
UE::Mutable::Private::UntypedMeshBufferIteratorConst::UntypedMeshBufferIteratorConst(const UntypedMeshBufferIteratorConst &)
```

Явное объявление · строки 374–374

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-525973"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 375 · prototype

```
UntypedMeshBufferIteratorConst & UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator =(UntypedMeshBufferIteratorConst &&)
```

Явное объявление · строки 375–375

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525974"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator =

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 376 · prototype

```
UntypedMeshBufferIteratorConst & UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator =(const UntypedMeshBufferIteratorConst &)
```

Явное объявление · строки 376–376

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-525975"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::UntypedMeshBufferIteratorConst

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 378 · function

```
UE::Mutable::Private::UntypedMeshBufferIteratorConst::UntypedMeshBufferIteratorConst(const FMeshBufferSet & BufferSet,EMeshBufferSemantic Semantic,int32 SemanticIndex=0)
```

AST · строки 378–418

```
385 Объявляет — int32 BufferIndex = -1;
386 Объявляет — int32 ChannelIndex = -1;
387 Вызывает BufferSet.FindChannel( Semantic, SemanticIndex, &BufferIndex, &ChannelIndex )
389 Если ( BufferIndex>=0 && ChannelIndex>=0 )
391   Объявляет — EMeshBufferSemantic RealSemantic = EMeshBufferSemantic::None;
392   Объявляет — int32 RealSemanticIndex = 0;
393   Записывает в Format значение EMeshBufferFormat::None
394   Записывает в Components значение 0
395   Объявляет — int32 offset = 0;
396   Вызывает BufferSet.GetChannel ( BufferIndex, ChannelIndex, &RealSemantic, &RealSemanticIndex, &Format, &Components, &offset )
403   Вызывает check( RealSemantic == Semantic )
404   Вызывает check( RealSemanticIndex == SemanticIndex )
406   Записывает в ElementSize значение BufferSet.GetElementSize( BufferIndex )
408   Записывает в Buffer значение BufferSet.GetBufferData( BufferIndex )
409   Обновляет Buffer операцией += с offset
411 Иначе
413   Записывает в Format значение EMeshBufferFormat::None
414   Записывает в Components значение 0
415   Записывает в ElementSize значение 0
416   Записывает в Buffer значение nullptr
```

<a id="sym-525976"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::ptr

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 420 · function

```
const uint8 * UE::Mutable::Private::UntypedMeshBufferIteratorConst::ptr() const
```

AST · строки 420–423

```
422 Возвращает Buffer
```

<a id="sym-525977"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator ++

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 425 · function

```
void UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator ++()
```

AST · строки 425–428

```
427 Обновляет Buffer операцией += с ElementSize
```

<a id="sym-525978"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator ++

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 430 · function

```
void UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator ++(int32)
```

AST · строки 430–433

```
432 Обновляет Buffer операцией += с ElementSize
```

<a id="sym-525979"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator +=

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 435 · function

```
void UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator +=(int32 c)
```

AST · строки 435–438

```
437 Обновляет Buffer операцией += с c*ElementSize
```

<a id="sym-525980"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator -

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 440 · function

```
SIZE_T UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator -(const UntypedMeshBufferIterator & Other) const
```

AST · строки 440–450

```
443 Если (ElementSize == 0)
445   Возвращает 0
447 Вызывает check( Other.GetElementSize() == ElementSize )
448 Вызывает check( (ptr()-Other.ptr()) % ElementSize == 0 )
449 Возвращает (ptr()-Other.ptr()) / ElementSize
```

<a id="sym-525981"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator -

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 452 · function

```
SIZE_T UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator -(const UntypedMeshBufferIteratorConst & Other) const
```

AST · строки 452–462

```
455 Если (ElementSize == 0)
457   Возвращает 0
459 Вызывает check( Other.GetElementSize() == ElementSize )
460 Вызывает check( (ptr()-Other.ptr()) % ElementSize == 0 )
461 Возвращает (ptr()-Other.ptr()) / ElementSize
```

<a id="sym-525982"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetElementSize

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 464 · function

```
int32 UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetElementSize() const
```

AST · строки 464–467

```
466 Возвращает ElementSize
```

<a id="sym-525983"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetFormat

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 469 · function

```
EMeshBufferFormat UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetFormat() const
```

AST · строки 469–472

```
471 Возвращает Format
```

<a id="sym-525984"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetComponents

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 474 · function

```
int32 UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetComponents() const
```

AST · строки 474–477

```
476 Возвращает Components
```

<a id="sym-525985"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsVec4f

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 479 · function

```
FVector4f UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsVec4f() const
```

AST · строки 479–487

```
481 Объявляет — FVector4f res(0.0f,0.0f,0.0f,0.0f);
482 Цикл — for (int32 c = 0; c < FMath::Min(Components, 4); ++c)
484   Вызывает ConvertData(c, &res[0], EMeshBufferFormat::Float32, ptr(), Format)
486 Возвращает res
```

<a id="sym-525986"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsVec3f

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 489 · function

```
FVector3f UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsVec3f() const
```

AST · строки 489–497

```
491 Объявляет — FVector3f res = { 0,0,0 };
492 Цикл — for (int32 c = 0; c < FMath::Min(Components, 3); ++c)
494   Вызывает ConvertData(c, &res[0], EMeshBufferFormat::Float32, ptr(), Format)
496 Возвращает res
```

<a id="sym-525987"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsVec3d

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 499 · function

```
FVector3d UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsVec3d() const
```

AST · строки 499–507

```
501 Объявляет — FVector3d res = { 0,0,0 };
502 Цикл — for (int32 c = 0; c < FMath::Min(Components, 3); ++c)
504   Вызывает ConvertData(c, &res[0], EMeshBufferFormat::Float64, ptr(), Format)
506 Возвращает res
```

<a id="sym-525988"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsVec2f

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 509 · function

```
FVector2f UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsVec2f() const
```

AST · строки 509–518

```
511 Объявляет — FVector2f res = {0.0f, 0.0f};
512 Цикл — for (int32 c = 0; c < FMath::Min(Components, 2); ++c)
514   Вызывает ConvertData(c, &res[0], EMeshBufferFormat::Float32, ptr(), Format)
517 Возвращает res
```

<a id="sym-525989"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsUINT32

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 520 · function

```
uint32 UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsUINT32() const
```

AST · строки 520–525

```
522 Объявляет — uint32 res = 0;
523 Вызывает ConvertData(0, &res, EMeshBufferFormat::UInt32, ptr(), Format)
524 Возвращает res
```

<a id="sym-525990"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsUINT64

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 527 · function

```
uint64 UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsUINT64() const
```

AST · строки 527–532

```
529 Объявляет — uint64 res;
530 Вызывает ConvertData(0, &res, EMeshBufferFormat::UInt64, ptr(), Format)
531 Возвращает res
```

<a id="sym-525991"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsInt32Vec

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 534 · function

```
void UE::Mutable::Private::UntypedMeshBufferIteratorConst::GetAsInt32Vec(int32 * Data,int32 Count) const
```

AST · строки 534–540

```
536 Цикл — for (int32 c = 0; c < FMath::Min(Components, Count); ++c)
538   Вызывает ConvertData(c, Data, EMeshBufferFormat::Int32, ptr(), Format)
```

<a id="sym-525992"></a>

## UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator +

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 542 · function

```
UntypedMeshBufferIteratorConst UE::Mutable::Private::UntypedMeshBufferIteratorConst::operator +(int32 c) const
```

AST · строки 542–547

```
544 Объявляет — UntypedMeshBufferIteratorConst res = *this;
545 Обновляет res операцией += с c
546 Возвращает res
```

<a id="sym-525993"></a>

## UE::Mutable::Private::MeshBufferIteratorConst::MeshBufferIteratorConst

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 568 · function

```
UE::Mutable::Private::MeshBufferIteratorConst::MeshBufferIteratorConst()
```

AST · строки 568–570

```
569 Пустое тело функции.
```

<a id="sym-525994"></a>

## UE::Mutable::Private::MeshBufferIteratorConst::MeshBufferIteratorConst

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 573 · function

```
UE::Mutable::Private::MeshBufferIteratorConst::MeshBufferIteratorConst(const FMeshBufferSet & BufferSet,EMeshBufferSemantic Semantic,int32 SemanticIndex=0)
```

AST · строки 573–621

```
579 Инициализирует — : UntypedMeshBufferIteratorConst( BufferSet, Semantic, SemanticIndex )
581 Если (Buffer)
584   Объявляет — int32 BufferIndex = -1;
585   Объявляет — int32 ChannelIndex = -1;
586   Вызывает BufferSet.FindChannel(Semantic, SemanticIndex, &BufferIndex, &ChannelIndex)
588   Если (BufferIndex >= 0 && ChannelIndex >= 0)
590     Объявляет — EMeshBufferSemantic realSemantic = EMeshBufferSemantic::None;
591     Объявляет — int32 realSemanticIndex = 0;
592     Объявляет — EMeshBufferFormat format = EMeshBufferFormat::None;
593     Объявляет — int32 components = 0;
594     Объявляет — int32 offset = 0;
595     Вызывает BufferSet.GetChannel ( BufferIndex, ChannelIndex, &realSemantic, &realSemanticIndex, &format, &components, &offset )
603     Если (format!=FORMAT || components!=COMPONENTS)
606       Записывает в Format значение EMeshBufferFormat::None
607       Записывает в Components значение 0
608       Записывает в ElementSize значение 0
609       Записывает в Buffer значение nullptr
612   Иначе
615     Записывает в Format значение EMeshBufferFormat::None
616     Записывает в Components значение 0
617     Записывает в ElementSize значение 0
618     Записывает в Buffer значение nullptr
```

<a id="sym-525995"></a>

## UE::Mutable::Private::MeshBufferIteratorConst::operator *

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 623 · function

```
const CTYPE * UE::Mutable::Private::MeshBufferIteratorConst::operator *() const
```

AST · строки 623–626

```
625 Возвращает reinterpret_cast<const CTYPE*>(Buffer)
```

<a id="sym-525996"></a>

## UE::Mutable::Private::MeshBufferIteratorConst::operator +

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 628 · function

```
MeshBufferIteratorConst<FORMAT,CTYPE,COMPONENTS> UE::Mutable::Private::MeshBufferIteratorConst::operator +(int32 c) const
```

AST · строки 628–633

```
630 Объявляет — MeshBufferIteratorConst<FORMAT,CTYPE,COMPONENTS> res = *this;
631 Обновляет res операцией += с c
632 Возвращает res
```

<a id="sym-525997"></a>

## UE::Mutable::Private::MeshVertexIdIteratorConst::MeshVertexIdIteratorConst

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 656 · function

```
UE::Mutable::Private::MeshVertexIdIteratorConst::MeshVertexIdIteratorConst()
```

AST · строки 656–658

```
657 Пустое тело функции.
```

<a id="sym-525998"></a>

## UE::Mutable::Private::MeshVertexIdIteratorConst::MeshVertexIdIteratorConst

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 660 · function

```
UE::Mutable::Private::MeshVertexIdIteratorConst::MeshVertexIdIteratorConst(const FMesh * InMesh)
```

AST · строки 660–670

```
662 Если (!InMesh)
664   Завершает вызов без значения
667 Записывает в NumVertices значение InMesh->GetVertexCount()
668 Записывает в MeshIDPrefix значение (uint64(InMesh->MeshIDPrefix) << 32)
669 Записывает в BufferIterator значение UntypedMeshBufferIteratorConst(InMesh->VertexBuffers, EMeshBufferSemantic::VertexIndex, 0)
```

<a id="sym-525999"></a>

## UE::Mutable::Private::MeshVertexIdIteratorConst::operator ++

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 672 · function

```
void UE::Mutable::Private::MeshVertexIdIteratorConst::operator ++()
```

AST · строки 672–680

```
674 Операция — CurrentIdIndex++
676 Если (BufferIterator.ptr())
678   Операция — BufferIterator++
```

<a id="sym-526000"></a>

## UE::Mutable::Private::MeshVertexIdIteratorConst::operator ++

Plugins/Mutable/Source/MutableRuntime/Internal/MuR/MeshPrivate.h, строка 682 · function

```
void UE::Mutable::Private::MeshVertexIdIteratorConst::operator ++(int32)
```

AST · строки 682–690

```
684 Операция — CurrentIdIndex++
686 Если (BufferIterator.ptr())
688   Операция — BufferIterator++
```


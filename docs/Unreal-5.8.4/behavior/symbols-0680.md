# Записи 679001–680000

[По модулям](README.md) · [Предыдущий том](symbols-0679.md) · [Следующий том](symbols-0681.md)

<a id="sym-679001"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::FindEdgeStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 364 · function

```
FMetasoundFrontendEdgeStyle * Metasound::Editor::FMetasoundNumericDebugLineItem::FindEdgeStyle()
```

AST · строки 364–380

```
366 Объявляет — using namespace Frontend;
368 Объявляет — FGuid NodeID;
369 Объявляет — FName OutputName;
370 Если (GetNodeIDAndOutputName(NodeID, OutputName))
372   Если (const UMetasoundEditorGraphNode* Node = GetReroutedNode())
374     Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Node->GetBuilderChecked().GetBuilder();
375     Возвращает Builder.FindEdgeStyle(NodeID, OutputName)
379 Возвращает nullptr
```

<a id="sym-679002"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::FindOrAddEdgeStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 382 · function

```
FMetasoundFrontendEdgeStyle * Metasound::Editor::FMetasoundNumericDebugLineItem::FindOrAddEdgeStyle()
```

AST · строки 382–398

```
384 Объявляет — using namespace Frontend;
386 Объявляет — FGuid NodeID;
387 Объявляет — FName OutputName;
388 Если (GetNodeIDAndOutputName(NodeID, OutputName))
390   Если (const UMetasoundEditorGraphNode* Node = GetReroutedNode())
392     Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Node->GetBuilderChecked().GetBuilder();
393     Возвращает &Builder.FindOrAddEdgeStyle(NodeID, OutputName)
397 Возвращает nullptr
```

<a id="sym-679003"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::Update

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 400 · function

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::Update()
```

AST · строки 400–427

```
402 Объявляет — using namespace Frontend;
404 Записывает в bIsValueColorizationEnabled значение false
406 Объявляет — FGuid NodeID;
407 Объявляет — FName OutputName;
408 Если (GetNodeIDAndOutputName(NodeID, OutputName))
410   Если (const FMetasoundFrontendEdgeStyle* EdgeStyle = FindConstEdgeStyle())
412     Если (ensure(EdgeStyle->LiteralColorPairs.Num() == 2))
414       Объявляет — const FMetasoundFrontendLiteral& CurrentMin = EdgeStyle->LiteralColorPairs[0].Value;
415       Записывает в ColorLiterals[0] значение CurrentMin
416       Объявляет — const FMetasoundFrontendLiteral& CurrentMax = EdgeStyle->LiteralColorPairs[1].Value;
417       Записывает в ColorLiterals[1] значение CurrentMax
418       Записывает в bIsValueColorizationEnabled значение true
422   Если (const FGraphConnectionManager* ConnectionManager = GetConnectionManager())
424     Записывает в Message значение FString::Format(TEXT("Value: {0}"), { GetValueStringFunction(*ConnectionManager, NodeID, OutputName) })
```

<a id="sym-679004"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::OnColorBoxClicked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 429 · function

```
FReply Metasound::Editor::FMetasoundNumericDebugLineItem::OnColorBoxClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const FLinearColor & InInitColor,int32 InIndex)
```

AST · строки 429–451

```
431 Объявляет — using namespace Frontend;
433 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
435   Возвращает FReply::Unhandled()
438 Объявляет — const FMetasoundFrontendEdgeStyle* EdgeStyle = FindEdgeStyle();
439 Если (!EdgeStyle)
441   Возвращает FReply::Unhandled()
444 Объявляет — FColorPickerArgs PickerArgs = InitPickerArgs();
445 Записывает в PickerArgs.InitialColor значение InInitColor
446 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FMetasoundNumericDebugLineItem::OnColorCommitted, InIndex)
448 Вызывает OpenColorPicker(PickerArgs)
450 Возвращает FReply::Handled()
```

<a id="sym-679005"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 453 · function

```
FText Metasound::Editor::FMetasoundNumericDebugLineItem::GetDescription() const
```

Возвращает результат FText::FromString с аргументами Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает FText::FromString(Message)
```

<a id="sym-679006"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateNameWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 458 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 458–468

```
460 Если (!GraphPinObj)
462   Возвращает SNullWidget::NullWidget
465 Возвращает SNew(STextBlock) .Text(DisplayName) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-679007"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 470 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateValueWidget(TSharedPtr<FString> InSearchString)
```

AST · строки 470–497

```
472 Объявляет — using namespace Frontend;
473 Объявляет — const FSlateFontInfo FontInfo = FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"));
475 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
476 Операция — SAssignNew(VerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(1.0f, 1.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(Message); }) .Font(FontInfo) ]
487 Объявляет — const FName DataType = GetConstReroutedOutputHandle()->GetDataType();
488 Объявляет — const bool bConnectionAnimationsEnabled = GetDefault<UMetasoundEditorSettings>()->AnalyzerAnimationSettings.bAnimateConnections;
489 Объявляет — const bool bIsTypeSupported = PinValueInspectorPrivate::IsMetasoundPrimitiveValueColorizationSupported(DataType);
490 Если (bConnectionAnimationsEnabled && bIsTypeSupported)
492   Вызывает AddValueColorizationWidgets(VerticalBox)
495 Записывает в ValueWidget значение VerticalBox
496 Возвращает ValueWidget->AsShared()
```

<a id="sym-679008"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateValueWidget::__anon758bf9a70102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 483 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateValueWidget::__anon758bf9a70102()
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — [this]
483 Возвращает FText::FromString(Message)
```

<a id="sym-679009"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 499 · function

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets(TSharedPtr<SVerticalBox> VerticalBox)
```

AST · строки 499–630

```
501 Объявляет — using namespace Frontend;
502 Объявляет — const FSlateFontInfo FontInfo = FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"));
504 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(1.0f, 1.0f, 0.0f, 1.0f) .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked_Lambda([this]() { bIsValueColorizationEnabled ? DisableValueColorization() : EnableValueColorization(); return FReply::Handled(); }) [ SNew(STextBlock) .Text_Lambda([this]() { return bIsValueColorizationEnabled ? PinValueInspectorPrivate::DisableValueColorizationText : PinValueInspectorPrivate::EnableValueColorizationText; }) .ToolTipText(LOCTEXT("EnableConnectionVisualizationToolTip", "Enable or disable if connection has fill colorization interpolating between provided min and max values.")) .Font(FontInfo) ] ]
526 Объявляет — auto CreateColorLabel = [this, &FontInfo](const FText& InLabel) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(InLabel) .Font(FontInfo) .MinDesiredWidth(40) .Visibility_Lambda([this]() { return bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed; }); };
535 Объявляет — auto CreateColorValueWidget = [this, &FontInfo](int32 InIndex) -> TSharedRef<SWidget> { TSharedRef<SWidget> ColorValueWidget = SNew(SEditableTextBox) .Text_Lambda([this, InIndex]() { return FText::FromString(ColorLiterals[InIndex].ToString()); }) .OnTextCommitted_Lambda([this, InIndex](const FText& InValueText, ETextCommit::Type InTextCommit) { OnValueCommitted(InValueText, ColorLiterals[InIndex], InIndex); }) .SelectAllTextWhenFocused(true) .MinDesiredWidth(30) .Font(FontInfo) .Visibility_Lambda([this]() { return bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed; }); // Boolean values only have two states that default to true & false, so no reason to allow user to edit. if (ColorLiterals[InIndex].GetType() == EMetasoundFrontendLiteralType::Boolean) { ColorValueWidget->SetEnabled(false); } return ColorValueWidget; };
560 Объявляет — auto CreateColorPickerBlock = [this](int32 InIndex) -> TSharedRef<SWidget> { return SNew(SColorBlock) .Color_Lambda([this, InIndex] () { return GetEdgeStyleColorAtIndex(InIndex); }) .ShowBackgroundForAlpha(true) .OnMouseButtonDown_Lambda([this, InIndex](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { const FLinearColor InitColor = GetEdgeStyleColorAtIndex(InIndex); return OnColorBoxClicked(MyGeometry, MouseEvent, InitColor, InIndex); }) .Visibility_Lambda([this]() { return bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed; }); };
573 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(1.0f, 1.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Center) [ CreateColorLabel(FText::Format(PinValueInspectorPrivate::ColorRowNameFormat, PinValueInspectorPrivate::MinNameText)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Center) [ CreateColorPickerBlock(0) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f, 0.0f, 0.0f, 1.0f) .HAlign(HAlign_Center) [ CreateColorValueWidget(0) ] ]
602 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(1.0f, 1.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Center) [ CreateColorLabel(FText::Format(PinValueInspectorPrivate::ColorRowNameFormat, PinValueInspectorPrivate::MaxNameText)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Center) [ CreateColorPickerBlock(1) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f, 0.0f, 0.0f, 1.0f) .HAlign(HAlign_Center) [ CreateColorValueWidget(1) ] ]
```

<a id="sym-679010"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 511 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70202()
```

Лямбда AST · строки 511–514

```
510 Захват лямбды — [this]
512 Операция — bIsValueColorizationEnabled ? DisableValueColorization() : EnableValueColorization()
513 Возвращает FReply::Handled()
```

<a id="sym-679011"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 518 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70302()
```

Лямбда AST · строки 518–520

```
517 Захват лямбды — [this]
519 Возвращает bIsValueColorizationEnabled ? PinValueInspectorPrivate::DisableValueColorizationText : PinValueInspectorPrivate::EnableValueColorizationText
```

<a id="sym-679012"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 527 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70402(const FText& InLabel)
```

Лямбда AST · строки 527–533

```
526 Захват лямбды — [this, &FontInfo]
528 Возвращает SNew(STextBlock) .Text(InLabel) .Font(FontInfo) .MinDesiredWidth(40) .Visibility_Lambda([this]() { return bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed; })
```

<a id="sym-679013"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70402::__anon758bf9a70502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 532 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70402::__anon758bf9a70502()
```

Лямбда AST · строки 532–532

```
532 Захват лямбды — [this]
532 Возвращает bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-679014"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 536 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70602(int32 InIndex)
```

Лямбда AST · строки 536–558

```
535 Захват лямбды — [this, &FontInfo]
537 Объявляет — TSharedRef<SWidget> ColorValueWidget = SNew(SEditableTextBox) .Text_Lambda([this, InIndex]() { return FText::FromString(ColorLiterals[InIndex].ToString()); }) .OnTextCommitted_Lambda([this, InIndex](const FText& InValueText, ETextCommit::Type InTextCommit) { OnValueCommitted(InValueText, ColorLiterals[InIndex], InIndex); }) .SelectAllTextWhenFocused(true) .MinDesiredWidth(30) .Font(FontInfo) .Visibility_Lambda([this]() { return bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed; });
552 Если (ColorLiterals[InIndex].GetType() == EMetasoundFrontendLiteralType::Boolean)
554   Вызывает ColorValueWidget->SetEnabled(false)
557 Возвращает ColorValueWidget
```

<a id="sym-679015"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70602::__anon758bf9a70702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 539 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70602::__anon758bf9a70702()
```

Лямбда AST · строки 539–541

```
538 Захват лямбды — [this, InIndex]
540 Возвращает FText::FromString(ColorLiterals[InIndex].ToString())
```

<a id="sym-679016"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70602::__anon758bf9a70802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 543 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70602::__anon758bf9a70802(const FText& InValueText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — [this, InIndex]
544 Вызывает OnValueCommitted(InValueText, ColorLiterals[InIndex], InIndex)
```

<a id="sym-679017"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70602::__anon758bf9a70902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 549 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70602::__anon758bf9a70902()
```

Лямбда AST · строки 549–549

```
549 Захват лямбды — [this]
549 Возвращает bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-679018"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 561 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70a02(int32 InIndex)
```

Лямбда AST · строки 561–571

```
560 Захват лямбды — [this]
562 Возвращает SNew(SColorBlock) .Color_Lambda([this, InIndex] () { return GetEdgeStyleColorAtIndex(InIndex); }) .ShowBackgroundForAlpha(true) .OnMouseButtonDown_Lambda([this, InIndex](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { const FLinearColor InitColor = GetEdgeStyleColorAtIndex(InIndex); return OnColorBoxClicked(MyGeometry, MouseEvent, InitColor, InIndex); }) .Visibility_Lambda([this]() { return bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed; })
```

<a id="sym-679019"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70a02::__anon758bf9a70b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 563 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70a02::__anon758bf9a70b02()
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — [this, InIndex]
563 Возвращает GetEdgeStyleColorAtIndex(InIndex)
```

<a id="sym-679020"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70a02::__anon758bf9a70c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 566 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70a02::__anon758bf9a70c02(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 566–569

```
565 Захват лямбды — [this, InIndex]
567 Объявляет — const FLinearColor InitColor = GetEdgeStyleColorAtIndex(InIndex);
568 Возвращает OnColorBoxClicked(MyGeometry, MouseEvent, InitColor, InIndex)
```

<a id="sym-679021"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70a02::__anon758bf9a70d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 570 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets::__anon758bf9a70a02::__anon758bf9a70d02()
```

Лямбда AST · строки 570–570

```
570 Захват лямбды — [this]
570 Возвращает bIsValueColorizationEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-679022"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::Duplicate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 632 · function

```
FDebugLineItem * Metasound::Editor::FMetasoundNumericDebugLineItem::Duplicate() const
```

AST · строки 632–636

```
634 Объявляет — FGetValueStringFunction DuplicateGetValueStringFunction = GetValueStringFunction;
635 Возвращает new FMetasoundNumericDebugLineItem(GraphPinObj, MoveTemp(DuplicateGetValueStringFunction))
```

<a id="sym-679023"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::Compare

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 638 · function

```
bool Metasound::Editor::FMetasoundNumericDebugLineItem::Compare(const FDebugLineItem * BaseOther) const
```

AST · строки 638–642

```
640 Объявляет — const FMetasoundNumericDebugLineItem* Other = static_cast<const FMetasoundNumericDebugLineItem*>(BaseOther);
641 Возвращает Message == Other->Message
```

<a id="sym-679024"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetHash

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 644 · function

```
uint32 Metasound::Editor::FMetasoundNumericDebugLineItem::GetHash() const
```

Возвращает результат GetTypeHash с аргументами Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает GetTypeHash(Message)
```

<a id="sym-679025"></a>

## Metasound::Editor::SMetasoundPinValueInspector::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 649 · function

```
void Metasound::Editor::SMetasoundPinValueInspector::Construct(const FArguments & InArgs)
```

AST · строки 649–653

```
651 Объявляет — SPinValueInspector::FArguments InspectorArgs;
652 Вызывает SPinValueInspector::Construct(InspectorArgs)
```

<a id="sym-679026"></a>

## Metasound::Editor::SMetasoundPinValueInspector::UpdateMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 655 · function

```
void Metasound::Editor::SMetasoundPinValueInspector::UpdateMessage()
```

AST · строки 655–661

```
657 Если (LineItem.IsValid())
659   Вызывает LineItem->Update()
```

<a id="sym-679027"></a>

## Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 663 · function

```
void Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView()
```

AST · строки 663–729

```
666 Объявляет — UEdGraphPin* GraphPinObj = PinValueInspectorPrivate::ResolvePinObjectAsOutput(GetPinRef().Get());
669 Если (!GraphPinObj || GraphPinObj->LinkedTo.IsEmpty())
671   Вызывает LineItem.Reset()
672   Завершает вызов без значения
675 Объявляет — TSharedPtr<FMetasoundNumericDebugLineItem> NewLine;
677 Объявляет — static const FString UnsetValueString = TEXT("Unset");
678 Если (GraphPinObj->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryFloat)
680   Записывает в NewLine значение MakeShared<FMetasoundNumericDebugLineItem>(GraphPinObj, [&](const FGraphConnectionManager& ConnectionManager, const FGuid& NodeID, const FName OutputName) { float Value = 0.0f; if (ConnectionManager.GetValue(NodeID, OutputName, Value)) { return FString::Printf(TEXT("%.6f"), Value); } return UnsetValueString; })
690 Иначе
690   Если (GraphPinObj->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryInt32)
692     Записывает в NewLine значение MakeShared<FMetasoundNumericDebugLineItem>(GraphPinObj, [&](const FGraphConnectionManager& ConnectionManager, const FGuid& NodeID, const FName OutputName) { int32 Value = 0; if (ConnectionManager.GetValue(NodeID, OutputName, Value)) { return FString::Printf(TEXT("%d"), Value); } return UnsetValueString; })
702   Иначе
702     Если (GraphPinObj->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryString)
704       Записывает в NewLine значение MakeShared<FMetasoundNumericDebugLineItem>(GraphPinObj, [&](const FGraphConnectionManager& ConnectionManager, const FGuid& NodeID, const FName OutputName) { FString Value = UnsetValueString; ConnectionManager.GetValue(NodeID, OutputName, Value); return Value; })
711     Иначе
711       Если (GraphPinObj->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryBoolean)
713         Записывает в NewLine значение MakeShared<FMetasoundNumericDebugLineItem>(GraphPinObj, [&](const FGraphConnectionManager& ConnectionManager, const FGuid& NodeID, const FName OutputName) { bool Value = false; if (ConnectionManager.GetValue(NodeID, OutputName, Value)) { return FString::Printf(TEXT("%s"), Value ? TEXT("true") : TEXT("false")); } return UnsetValueString; })
724 Если (NewLine.IsValid())
726   Записывает в LineItem значение NewLine
727   Вызывает AddTreeItemUnique(NewLine)
```

<a id="sym-679028"></a>

## Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView::__anon758bf9a70e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 681 · function

```
Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView::__anon758bf9a70e02(const FGraphConnectionManager& ConnectionManager, const FGuid& NodeID, const FName OutputName)
```

Лямбда AST · строки 681–688

```
680 Захват лямбды — [&]
682 Объявляет — float Value = 0.0f;
683 Если (ConnectionManager.GetValue(NodeID, OutputName, Value))
685   Возвращает FString::Printf(TEXT("%.6f"), Value)
687 Возвращает UnsetValueString
```

<a id="sym-679029"></a>

## Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView::__anon758bf9a70f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 693 · function

```
Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView::__anon758bf9a70f02(const FGraphConnectionManager& ConnectionManager, const FGuid& NodeID, const FName OutputName)
```

Лямбда AST · строки 693–700

```
692 Захват лямбды — [&]
694 Объявляет — int32 Value = 0;
695 Если (ConnectionManager.GetValue(NodeID, OutputName, Value))
697   Возвращает FString::Printf(TEXT("%d"), Value)
699 Возвращает UnsetValueString
```

<a id="sym-679030"></a>

## Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView::__anon758bf9a71002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 705 · function

```
Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView::__anon758bf9a71002(const FGraphConnectionManager& ConnectionManager, const FGuid& NodeID, const FName OutputName)
```

Лямбда AST · строки 705–709

```
704 Захват лямбды — [&]
706 Объявляет — FString Value = UnsetValueString;
707 Вызывает ConnectionManager.GetValue(NodeID, OutputName, Value)
708 Возвращает Value
```

<a id="sym-679031"></a>

## Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView::__anon758bf9a71102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 714 · function

```
Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView::__anon758bf9a71102(const FGraphConnectionManager& ConnectionManager, const FGuid& NodeID, const FName OutputName)
```

Лямбда AST · строки 714–721

```
713 Захват лямбды — [&]
715 Объявляет — bool Value = false;
716 Если (ConnectionManager.GetValue(NodeID, OutputName, Value))
718   Возвращает FString::Printf(TEXT("%s"), Value ? TEXT("true") : TEXT("false"))
720 Возвращает UnsetValueString
```

<a id="sym-679032"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::InitPickerArgs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 44 · prototype

```
FColorPickerArgs Metasound::Editor::FMetasoundNumericDebugLineItem::InitPickerArgs()
```

[Разбор связанной реализации](symbols-0679.md#sym-678987)

<a id="sym-679033"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::FMetasoundNumericDebugLineItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 57 · prototype

```
Metasound::Editor::FMetasoundNumericDebugLineItem::FMetasoundNumericDebugLineItem(UEdGraphPin * InGraphPinObj,FGetValueStringFunction && InGetValueStringFunction)
```

[Разбор связанной реализации](symbols-0679.md#sym-678986)

<a id="sym-679034"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::~FMetasoundNumericDebugLineItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 58 · prototype

```
Metasound::Editor::FMetasoundNumericDebugLineItem::~FMetasoundNumericDebugLineItem()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679035"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetReroutedNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 60 · prototype

```
const UMetasoundEditorGraphNode * Metasound::Editor::FMetasoundNumericDebugLineItem::GetReroutedNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678988)

<a id="sym-679036"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetReroutedNodeChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 62 · prototype

```
const UMetasoundEditorGraphNode & Metasound::Editor::FMetasoundNumericDebugLineItem::GetReroutedNodeChecked() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678989)

<a id="sym-679037"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetOutermostObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 64 · prototype

```
UObject * Metasound::Editor::FMetasoundNumericDebugLineItem::GetOutermostObject()
```

[Разбор связанной реализации](symbols-0679.md#sym-678990)

<a id="sym-679038"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetConstReroutedOutputHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 66 · prototype

```
Frontend::FConstOutputHandle Metasound::Editor::FMetasoundNumericDebugLineItem::GetConstReroutedOutputHandle() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678991)

<a id="sym-679039"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetConstGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 68 · prototype

```
Frontend::FConstGraphHandle Metasound::Editor::FMetasoundNumericDebugLineItem::GetConstGraphHandle() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678998)

<a id="sym-679040"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 70 · prototype

```
const FGraphConnectionManager * Metasound::Editor::FMetasoundNumericDebugLineItem::GetConnectionManager() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678999)

<a id="sym-679041"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::FindConstEdgeStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 72 · prototype

```
const FMetasoundFrontendEdgeStyle * Metasound::Editor::FMetasoundNumericDebugLineItem::FindConstEdgeStyle() const
```

[Разбор связанной реализации](symbols-0679.md#sym-679000)

<a id="sym-679042"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::Update

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 74 · prototype

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::Update()
```

[Разбор связанной реализации](symbols-0680.md#sym-679003)

<a id="sym-679043"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 76 · prototype

```
FText Metasound::Editor::FMetasoundNumericDebugLineItem::GetDescription() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679005)

<a id="sym-679044"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateNameWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 78 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateNameWidget(TSharedPtr<FString> InSearchString)
```

[Разбор связанной реализации](symbols-0680.md#sym-679006)

<a id="sym-679045"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 80 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundNumericDebugLineItem::GenerateValueWidget(TSharedPtr<FString> InSearchString)
```

[Разбор связанной реализации](symbols-0680.md#sym-679007)

<a id="sym-679046"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 83 · prototype

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::AddValueColorizationWidgets(TSharedPtr<SVerticalBox> VerticalBox)
```

[Разбор связанной реализации](symbols-0680.md#sym-679009)

<a id="sym-679047"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::Duplicate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 85 · prototype

```
FDebugLineItem * Metasound::Editor::FMetasoundNumericDebugLineItem::Duplicate() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679022)

<a id="sym-679048"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::Compare

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 87 · prototype

```
bool Metasound::Editor::FMetasoundNumericDebugLineItem::Compare(const FDebugLineItem * BaseOther) const
```

[Разбор связанной реализации](symbols-0680.md#sym-679023)

<a id="sym-679049"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetHash

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 89 · prototype

```
uint32 Metasound::Editor::FMetasoundNumericDebugLineItem::GetHash() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679024)

<a id="sym-679050"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetEdgeStyleColorAtIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 92 · prototype

```
FLinearColor Metasound::Editor::FMetasoundNumericDebugLineItem::GetEdgeStyleColorAtIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678993)

<a id="sym-679051"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::FindOrAddEdgeStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 93 · prototype

```
FMetasoundFrontendEdgeStyle * Metasound::Editor::FMetasoundNumericDebugLineItem::FindOrAddEdgeStyle()
```

[Разбор связанной реализации](symbols-0680.md#sym-679002)

<a id="sym-679052"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::FindEdgeStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 94 · prototype

```
FMetasoundFrontendEdgeStyle * Metasound::Editor::FMetasoundNumericDebugLineItem::FindEdgeStyle()
```

[Разбор связанной реализации](symbols-0680.md#sym-679001)

<a id="sym-679053"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetNodeIDAndOutputName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 95 · prototype

```
bool Metasound::Editor::FMetasoundNumericDebugLineItem::GetNodeIDAndOutputName(FGuid & OutNodeID,FName & OutName) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678992)

<a id="sym-679054"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::DisableValueColorization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 97 · prototype

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::DisableValueColorization()
```

[Разбор связанной реализации](symbols-0679.md#sym-678994)

<a id="sym-679055"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::EnableValueColorization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 98 · prototype

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::EnableValueColorization()
```

[Разбор связанной реализации](symbols-0679.md#sym-678995)

<a id="sym-679056"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::OnColorCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 100 · prototype

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::OnColorCommitted(FLinearColor InColor,int32 InIndex)
```

[Разбор связанной реализации](symbols-0679.md#sym-678996)

<a id="sym-679057"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::OnColorBoxClicked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 101 · prototype

```
FReply Metasound::Editor::FMetasoundNumericDebugLineItem::OnColorBoxClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const FLinearColor & InInitColor,int32 InIndex)
```

[Разбор связанной реализации](symbols-0680.md#sym-679004)

<a id="sym-679058"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::OnValueCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 102 · prototype

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::OnValueCommitted(const FText & InValueText,FMetasoundFrontendLiteral & OutNewLiteral,int32 InIndex)
```

[Разбор связанной реализации](symbols-0679.md#sym-678997)

<a id="sym-679059"></a>

## Metasound::Editor::SMetasoundPinValueInspector::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 110 · function

```
Metasound::Editor::SMetasoundPinValueInspector::SLATE_BEGIN_ARGS(SMetasoundPinValueInspector)
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-679060"></a>

## Metasound::Editor::SMetasoundPinValueInspector::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 113 · prototype

```
Metasound::Editor::SMetasoundPinValueInspector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-679061"></a>

## Metasound::Editor::SMetasoundPinValueInspector::UpdateMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 117 · prototype

```
UE_API void Metasound::Editor::SMetasoundPinValueInspector::UpdateMessage()
```

[Разбор связанной реализации](symbols-0680.md#sym-679026)

<a id="sym-679062"></a>

## Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.h, строка 119 · prototype

```
UE_API void Metasound::Editor::SMetasoundPinValueInspector::PopulateTreeView()
```

[Разбор связанной реализации](symbols-0680.md#sym-679027)

<a id="sym-679063"></a>

## Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::~SMetaSoundSpectrumAnalyzerGraphNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundSpectrumAnalyzerGraphNode.cpp, строка 14 · function

```
Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::~SMetaSoundSpectrumAnalyzerGraphNode()
```

AST · строки 14–25

```
16 Если (AnalyzerInstanceID.IsValid())
18   Если (TSharedPtr<FEditor> Editor = FGraphBuilder::GetEditorForNode(GetMetaSoundNode()))
20     Вызывает Editor->GetConnectionManager().RemoveAudioBusWriter(AnalyzerInstanceID)
23   Вызывает AnalyzerInstanceID.Invalidate()
```

<a id="sym-679064"></a>

## Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::Tick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundSpectrumAnalyzerGraphNode.cpp, строка 27 · function

```
void Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 27–57

```
29 Вызывает SMetaSoundGraphNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
31 Объявляет — const UMetasoundEditorGraphNode& MetaSoundNode = GetMetaSoundNode();
32 Если (SpectrumAnalyzer.IsValid() && ensure(MetaSoundNode.Pins.Num() == 1))
34   Объявляет — const UEdGraphPin* Pin = MetaSoundNode.Pins.Last();
35   Если (!Pin->LinkedTo.IsEmpty() && ensure(Pin->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryAudio && Pin->Direction == EGPD_Input))
38     Объявляет — UEdGraphPin* SourcePin = Pin->LinkedTo.Last();
39     Вызывает ensure(SourcePin->Direction == EGPD_Output)
41     Объявляет — TSharedPtr<FEditor> Editor = FGraphBuilder::GetEditorForNode(MetaSoundNode);
42     Если (Editor.IsValid() && ensure(GEditor))
45       Объявляет — FGraphConnectionManager& ConnectionManager = Editor->GetConnectionManager();
46       Если (!AnalyzerInstanceID.IsValid() || !ConnectionManager.HasAudioBusWriter(AnalyzerInstanceID))
48         Объявляет — const Frontend::FConstOutputHandle OutputHandle = FGraphBuilder::FindReroutedConstOutputHandleFromPin(SourcePin);
49         Объявляет — const FGuid NodeID = OutputHandle->GetOwningNodeID();
50         Объявляет — const FName OutputName = OutputHandle->GetName();
51         Объявляет — const Audio::FDeviceId DeviceId = GEditor->GetMainAudioDeviceID();
52         Записывает в AnalyzerInstanceID значение ConnectionManager.AddAudioBusWriter(NodeID, OutputName, DeviceId, SpectrumAnalyzer->GetAudioBus())
```

<a id="sym-679065"></a>

## Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::CreateBelowPinControls

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundSpectrumAnalyzerGraphNode.cpp, строка 59 · function

```
void Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 59–89

```
61 Объявляет — using namespace AudioWidgets;
63 Если (ensure(GEditor))
65   Если (!SpectrumAnalyzer.IsValid())
67     Объявляет — FAudioSpectrumAnalyzerParams Params;
68     Записывает в Params.NumChannels значение 1
69     Записывает в Params.AudioDeviceId значение GEditor->GetMainAudioDeviceID()
70     Если (const ISlateStyle* StyleSet = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
72       Записывает в Params.PlotStyle значение &StyleSet->GetWidgetStyle<FAudioSpectrumPlotStyle>("AudioSpectrumPlot.Style")
74     Записывает в SpectrumAnalyzer значение MakeShared<FAudioSpectrumAnalyzer>(Params)
77   Операция — MainBox->AddSlot() .AutoHeight() .Padding(1.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(250.0f) .MinDesiredHeight(250.0f) [ SpectrumAnalyzer->GetWidget() ] ]
```

<a id="sym-679066"></a>

## Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::~SMetaSoundSpectrumAnalyzerGraphNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundSpectrumAnalyzerGraphNode.h, строка 17 · prototype

```
Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::~SMetaSoundSpectrumAnalyzerGraphNode()
```

[Разбор связанной реализации](symbols-0680.md#sym-679063)

<a id="sym-679067"></a>

## Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::Tick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundSpectrumAnalyzerGraphNode.h, строка 20 · prototype

```
void Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0680.md#sym-679064)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-679068"></a>

## Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::CreateBelowPinControls

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundSpectrumAnalyzerGraphNode.h, строка 24 · prototype

```
void Metasound::Editor::SMetaSoundSpectrumAnalyzerGraphNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0680.md#sym-679065)

<a id="sym-679069"></a>

## Metasound::Editor::SPageStats::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.cpp, строка 31 · function

```
void Metasound::Editor::SPageStats::Construct(const FArguments & InArgs)
```

AST · строки 31–72

```
33 Вызывает SVerticalBox::Construct(SVerticalBox::FArguments())
35 Записывает в DisplayedPageID значение Metasound::Frontend::DefaultPageID
36 Записывает в DisplayedPageName значение Metasound::Frontend::DefaultPageName
38 Операция — AddSlot().HAlign(HAlign_Left) [ SAssignNew(AuditionPageTextWidget, STextBlock) .Visibility(EVisibility::Collapsed) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .ColorAndOpacity(StatsPrivate::BaseTextColor) ]
46 Операция — AddSlot().HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.0f) .HAlign(HAlign_Center) [ SAssignNew(GraphPageTextWidget, STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .ColorAndOpacity(StatsPrivate::BaseTextColor) ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(ExecImageWidget, SImage) .Image(Style::CreateSlateIcon("MetasoundEditor.Page.Executing").GetIcon()) .DesiredSizeOverride(FVector2D(24.f, 24.f)) .ColorAndOpacity(Style::GetPageExecutingColor()) .Visibility(EVisibility::Collapsed) ] ]
```

<a id="sym-679070"></a>

## Metasound::Editor::SPageStats::SetExecVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.cpp, строка 74 · function

```
void Metasound::Editor::SPageStats::SetExecVisibility(TAttribute<EVisibility> InVisibility)
```

AST · строки 74–77

```
76 Вызывает ExecImageWidget->SetVisibility(MoveTemp(InVisibility))
```

<a id="sym-679071"></a>

## Metasound::Editor::SPageStats::Update

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.cpp, строка 79 · function

```
void Metasound::Editor::SPageStats::Update(const FMetaSoundPageSettings * AuditionPageSettings,const FMetaSoundPageSettings * GraphPageSettings,const FSlateColor * ActiveColor)
```

AST · строки 79–112

```
81 Объявляет — using namespace Engine;
83 Объявляет — const FText PageStatsFormat = LOCTEXT("PageStatsFormat", "{0}: {1}");
86 Объявляет — FText PageInfo;
87 Объявляет — EVisibility Visibility = EVisibility::Collapsed;
88 Если (AuditionPageTextWidget.IsValid() && AuditionPageSettings)
90   Объявляет — const FText Header = LOCTEXT("AuditionPageHeader", "Auditioning Page");
91   Записывает в PageInfo значение FText::Format(PageStatsFormat, Header, FText::FromString(AuditionPageSettings->Name.ToString()))
92   Записывает в Visibility значение EVisibility::Visible
94 Вызывает AuditionPageTextWidget->SetText(PageInfo)
98 Объявляет — FText PageInfo;
99 Объявляет — EVisibility Visibility = EVisibility::Collapsed;
100 Если (GraphPageTextWidget.IsValid() && GraphPageSettings)
102   Объявляет — const FText Header = LOCTEXT("GraphPageTargetHeader", "Graph Page");
103   Записывает в PageInfo значение FText::Format(PageStatsFormat, Header, FText::FromString(GraphPageSettings->Name.ToString()))
104   Записывает в Visibility значение EVisibility::Visible
106 Вызывает GraphPageTextWidget->SetText(PageInfo)
107 Вызывает GraphPageTextWidget->SetColorAndOpacity(ActiveColor ? *ActiveColor : StatsPrivate::BaseTextColor)
110 Записывает в DisplayedPageID значение GraphPageSettings ? GraphPageSettings->UniqueId : Metasound::Frontend::DefaultPageID
111 Записывает в DisplayedPageName значение GraphPageSettings ? GraphPageSettings->Name : Metasound::Frontend::DefaultPageName
```

<a id="sym-679072"></a>

## Metasound::Editor::SPageStats::GetDisplayedPageID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.cpp, строка 114 · function

```
const FGuid & Metasound::Editor::SPageStats::GetDisplayedPageID() const
```

Границы Ctags · строки 114–117

```
116 Возвращает DisplayedPageID
```

<a id="sym-679073"></a>

## Metasound::Editor::SPageStats::GetDisplayedPageName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.cpp, строка 119 · function

```
FName Metasound::Editor::SPageStats::GetDisplayedPageName() const
```

AST · строки 119–122

```
121 Возвращает DisplayedPageName
```

<a id="sym-679074"></a>

## Metasound::Editor::SRenderStats::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.cpp, строка 124 · function

```
void Metasound::Editor::SRenderStats::Construct(const FArguments & InArgs)
```

AST · строки 124–146

```
126 Вызывает SVerticalBox::Construct(SVerticalBox::FArguments())
128 Объявляет — auto AddTextWidgetSlot = [this](TSharedPtr<STextBlock>& OutBlock) { AddSlot() .HAlign(HAlign_Left) .AutoHeight() [ SAssignNew(OutBlock, STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "GraphPreview.CornerText") .ColorAndOpacity(FLinearColor(1, 1, 1, 0.30f)) ]; };
141 Вызывает AddTextWidgetSlot(PlayTimeWidget)
142 Вызывает AddTextWidgetSlot(RenderStatsCostWidget)
143 Вызывает AddTextWidgetSlot(RenderStatsCPUWidget)
144 Вызывает AddTextWidgetSlot(AuditionPageWidget)
145 Вызывает AddTextWidgetSlot(AuditionPlatformWidget)
```

<a id="sym-679075"></a>

## Metasound::Editor::SRenderStats::Construct::__anon6143331b0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.cpp, строка 129 · function

```
Metasound::Editor::SRenderStats::Construct::__anon6143331b0102(TSharedPtr<STextBlock>& OutBlock)
```

Лямбда AST · строки 129–139

```
128 Захват лямбды — [this]
130 Операция — AddSlot() .HAlign(HAlign_Left) .AutoHeight() [ SAssignNew(OutBlock, STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "GraphPreview.CornerText") .ColorAndOpacity(FLinearColor(1, 1, 1, 0.30f)) ]
```

<a id="sym-679076"></a>

## Metasound::Editor::SRenderStats::Update

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.cpp, строка 148 · function

```
void Metasound::Editor::SRenderStats::Update(bool bIsPlaying,double InDeltaTime,const UMetaSoundSource * InSource)
```

AST · строки 148–238

```
150 Объявляет — using namespace Metasound;
153 Объявляет — const bool bPlayStateChanged = bIsPlaying != bPreviousIsPlaying;
154 Если (bIsPlaying)
156   Если (!bPreviousIsPlaying)
158     Записывает в MaxRelativeRenderCost значение 0.f
159     Записывает в MaxCPUCoreUtilization значение 0
161   Обновляет PlayTime операцией += с InDeltaTime
163 Иначе
165   Записывает в PlayTime значение 0.0
168 Записывает в bPreviousIsPlaying значение bIsPlaying
170 Если (!RenderStatsCPUWidget.IsValid() || !RenderStatsCostWidget.IsValid() || !PlayTimeWidget.IsValid() || !AuditionPageWidget.IsValid() || !AuditionPlatformWidget.IsValid())
176   Завершает вызов без значения
179 Объявляет — double CPUCoreUtilization = 0;
180 Объявляет — float RelativeRenderCost = 0.f;
182 Если (bIsPlaying && InSource)
184   Если (const UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent())
186     Объявляет — TSharedPtr<FMetasoundGenerator> Generator = InSource->GetGeneratorForAudioComponent(PreviewComponent->GetAudioComponentID()).Pin();
187     Если (Generator.IsValid())
190       Записывает в CPUCoreUtilization значение Generator->GetCPUCoreUtilization()
191       Записывает в MaxCPUCoreUtilization значение FMath::Max(MaxCPUCoreUtilization, CPUCoreUtilization)
193       Записывает в RelativeRenderCost значение Generator->GetRelativeRenderCost()
194       Записывает в MaxRelativeRenderCost значение FMath::Max(MaxRelativeRenderCost, RelativeRenderCost)
200 Объявляет — FString PlayTimeString = FTimespan::FromSeconds(PlayTime).ToString();
201 Вызывает PlayTimeString.ReplaceInline(TEXT("+"), TEXT(""))
202 Вызывает PlayTimeWidget->SetText(FText::FromString(MoveTemp(PlayTimeString)))
204 Объявляет — FString RenderCostString = FString::Printf(TEXT("Relative Render Cost: %3.2f (%3.2f Max)"), RelativeRenderCost, MaxRelativeRenderCost);
205 Вызывает RenderStatsCostWidget->SetText(FText::FromString(MoveTemp(RenderCostString)))
207 Объявляет — FString CPUCoreUtilizationString = FString::Printf(TEXT("CPU Core: %3.2f%% (%3.2f%% Max)"), 100. * CPUCoreUtilization, 100. * MaxCPUCoreUtilization);
208 Вызывает RenderStatsCPUWidget->SetText(FText::FromString(MoveTemp(CPUCoreUtilizationString)))
210 Если (bPlayStateChanged)
212   Объявляет — FText AuditionPage;
213   Объявляет — FText AuditionPlatform;
215   Если (bIsPlaying)
217     Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
219       Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
221         Если (!Settings->GetProjectPageSettings().IsEmpty())
223           Объявляет — const FText AuditionPageHeader = LOCTEXT("AuditionPageActive_DebugFormat", "Auditioning Page: {0}");
224           Записывает в AuditionPage значение FText::Format(AuditionPageHeader, FText::FromName(EditorSettings->GetAuditionPage()))
226           Если (EditorSettings->GetAuditionPlatform() != "Editor")
228             Объявляет — const FText AuditionPlatformHeader = LOCTEXT("AuditionPlatformActive_DebugFormat", "Auditioning Platform: {0}");
229             Записывает в AuditionPlatform значение FText::Format(AuditionPlatformHeader, FText::FromName(EditorSettings->GetAuditionPlatform()))
235   Вызывает AuditionPageWidget->SetText(AuditionPage)
236   Вызывает AuditionPlatformWidget->SetText(AuditionPlatform)
```

<a id="sym-679077"></a>

## Metasound::Editor::SPageStats::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 26 · function

```
Metasound::Editor::SPageStats::SLATE_BEGIN_ARGS(SPageStats)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-679078"></a>

## Metasound::Editor::SPageStats::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 27 · prototype

```
Metasound::Editor::SPageStats::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-679079"></a>

## Metasound::Editor::SPageStats::SetExecVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 30 · prototype

```
void Metasound::Editor::SPageStats::SetExecVisibility(TAttribute<EVisibility> InVisibility)
```

[Разбор связанной реализации](symbols-0680.md#sym-679070)

<a id="sym-679080"></a>

## Metasound::Editor::SPageStats::Update

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 31 · prototype

```
void Metasound::Editor::SPageStats::Update(const FMetaSoundPageSettings * AuditionPageSettings,const FMetaSoundPageSettings * GraphPageSettings,const FSlateColor * ActiveColor)
```

[Разбор связанной реализации](symbols-0680.md#sym-679071)

<a id="sym-679081"></a>

## Metasound::Editor::SPageStats::GetDisplayedPageID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 33 · prototype

```
const FGuid & Metasound::Editor::SPageStats::GetDisplayedPageID() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679072)

<a id="sym-679082"></a>

## Metasound::Editor::SPageStats::GetDisplayedPageName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 34 · prototype

```
FName Metasound::Editor::SPageStats::GetDisplayedPageName() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679073)

<a id="sym-679083"></a>

## Metasound::Editor::SRenderStats::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 50 · function

```
Metasound::Editor::SRenderStats::SLATE_BEGIN_ARGS(SRenderStats)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-679084"></a>

## Metasound::Editor::SRenderStats::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 51 · prototype

```
Metasound::Editor::SRenderStats::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-679085"></a>

## Metasound::Editor::SRenderStats::Update

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundStats.h, строка 54 · prototype

```
void Metasound::Editor::SRenderStats::Update(bool bIsPlaying,double InDeltaTime,const UMetaSoundSource * InSource)
```

[Разбор связанной реализации](symbols-0680.md#sym-679076)

<a id="sym-679086"></a>

## UMetaSoundTemplateViewModelBase::ConstructWidgetViewModel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/MetasoundTemplateViewModelBase.cpp, строка 8 · function

```
void UMetaSoundTemplateViewModelBase::ConstructWidgetViewModel(UUserWidget * UserWidget,UMetaSoundBuilderBase & InBuilder,TConstStructView<FMetaSoundFrontendDocumentTemplate> Config,TSubclassOf<UMetaSoundTemplateViewModelBase> VMClass)
```

AST · строки 8–35

```
14 Объявляет — using namespace Metasound::Engine;
16 Если (!UserWidget)
18   Завершает вызов без значения
21 Объявляет — UMVVMView* View = UserWidget->GetExtension<UMVVMView>();
22 Объявляет — const UScriptStruct* ConfigStruct = Config.GetScriptStruct();
24 Если (View && ConfigStruct && VMClass.Get() != nullptr)
26   Если (UMetaSoundTemplateViewModelBase* ViewModel = NewObject<UMetaSoundTemplateViewModelBase>(GetTransientPackage(), VMClass))
28     Если (ViewModel->IsSupportedTemplate(*ConfigStruct))
30       Вызывает ViewModel->Initialize(&InBuilder)
31       Вызывает View->SetViewModelByClass(ViewModel)
```

<a id="sym-679087"></a>

## UMetaSoundTemplateViewModelBase::IsSupportedTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/MetasoundTemplateViewModelBase.cpp, строка 37 · function

```
bool UMetaSoundTemplateViewModelBase::IsSupportedTemplate(const UScriptStruct & InStruct) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-679088"></a>

## UMetaSoundTemplateViewModelBase::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/MetasoundTemplateViewModelBase.cpp, строка 42 · function

```
void UMetaSoundTemplateViewModelBase::Initialize(UMetaSoundBuilderBase * InBuilder)
```

AST · строки 42–51

```
44 Объявляет — using namespace Metasound::Frontend;
45 Записывает в Builder значение InBuilder
47 Записывает в BuilderListener значение MakeShared<FBuilderListener>(this)
48 Вызывает Builder->AddTransactionListener(BuilderListener->AsShared())
50 Вызывает Reload()
```

<a id="sym-679089"></a>

## UMetaSoundTemplateViewModelBase::Reload

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/MetasoundTemplateViewModelBase.cpp, строка 53 · function

```
void UMetaSoundTemplateViewModelBase::Reload()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-679090"></a>

## UMetaSoundTemplateViewModelBase::FBuilderListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/MetasoundTemplateViewModelBase.cpp, строка 57 · function

```
void UMetaSoundTemplateViewModelBase::FBuilderListener::OnBuilderReloaded(Metasound::Frontend::FDocumentModifyDelegates & OutDelegates)
```

Границы Ctags · строки 57–66

```
59 Если (TStrongObjectPtr<UMetaSoundTemplateViewModelBase> PinnedParent = Parent.Pin())
61   Вызывает PinnedParent->Reload()
64 Вызывает OutDelegates.OnDocumentTemplateChanged.Remove(TemplateChangeDelegateHandle)
65 Записывает в TemplateChangeDelegateHandle значение OutDelegates.OnDocumentTemplateChanged.AddSP(this, &UMetaSoundTemplateViewModelBase::FBuilderListener::OnTemplateChanged)
```

<a id="sym-679091"></a>

## UMetaSoundTemplateViewModelBase::FBuilderListener::OnTemplateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/MetasoundTemplateViewModelBase.cpp, строка 68 · function

```
void UMetaSoundTemplateViewModelBase::FBuilderListener::OnTemplateChanged(const Metasound::Frontend::FDocumentTemplateChangedArgs & InArgs)
```

Границы Ctags · строки 68–98

```
70 Объявляет — using namespace Metasound::Frontend;
75 Если (InArgs.Type != Metasound::Frontend::EDocumentTemplateChangeType::Property)
77   Если (TStrongObjectPtr<UMetaSoundTemplateViewModelBase> PinnedParent = Parent.Pin())
79     Если (UMetaSoundBuilderBase* ThisBuilder = PinnedParent->Builder.Get())
81       Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = ThisBuilder->GetBuilder();
82       Объявляет — TConstStructView<FMetaSoundTemplate> DocTemplate = DocBuilder.GetConstDocumentTemplate();
83       Если (const UScriptStruct* ScriptStruct = DocTemplate.GetScriptStruct(); ScriptStruct && PinnedParent->IsSupportedTemplate(*ScriptStruct))
86         Вызывает PinnedParent->Reload()
88       Иначе
93         Вызывает DocBuilder.GetDocumentDelegates().OnDocumentTemplateChanged.Remove(TemplateChangeDelegateHandle)
```

<a id="sym-679092"></a>

## UMetaSoundRandomizerViewModel::IsSupportedTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 8 · function

```
bool UMetaSoundRandomizerViewModel::IsSupportedTemplate(const UScriptStruct & InStruct) const
```

AST · строки 8–11

```
10 Возвращает InStruct.IsChildOf(FMetaSoundRandomizerTemplate::StaticStruct())
```

<a id="sym-679093"></a>

## UMetaSoundRandomizerViewModel::GetIsOneShot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 13 · function

```
bool UMetaSoundRandomizerViewModel::GetIsOneShot() const
```

AST · строки 13–16

```
15 Возвращает bIsOneShot
```

<a id="sym-679094"></a>

## UMetaSoundRandomizerViewModel::GetSounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 18 · function

```
const TArray<TObjectPtr<USoundWave>> & UMetaSoundRandomizerViewModel::GetSounds() const
```

Границы Ctags · строки 18–21

```
20 Возвращает Sounds
```

<a id="sym-679095"></a>

## UMetaSoundRandomizerViewModel::Reload

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 23 · function

```
void UMetaSoundRandomizerViewModel::Reload()
```

AST · строки 23–36

```
25 Вызывает Super::Reload()
27 Если (const FMetaSoundRandomizerTemplate* Template = GetConstTemplate<FMetaSoundRandomizerTemplate>())
29   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsOneShot, Template->bIsOneShot)
30   Вызывает UE_MVVM_SET_PROPERTY_VALUE(Pitch, Template->Pitch)
31   Вызывает UE_MVVM_SET_PROPERTY_VALUE(Sounds, Template->Sounds)
33   Вызывает Template->GetPropertyChangedDelegate().Remove(PropertyChangedHandle)
34   Записывает в PropertyChangedHandle значение Template->GetPropertyChangedDelegate().AddUObject(this, &UMetaSoundRandomizerViewModel::OnPropertyChanged)
```

<a id="sym-679096"></a>

## UMetaSoundRandomizerViewModel::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 38 · function

```
void UMetaSoundRandomizerViewModel::OnPropertyChanged(const FPropertyChangedEvent & InEvent)
```

AST · строки 38–65

```
40 Если (const FMetaSoundRandomizerTemplate* Template = GetConstTemplate<FMetaSoundRandomizerTemplate>())
42   Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FMetaSoundRandomizerTemplate, bIsOneShot))
44     Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsOneShot, Template->bIsOneShot)
46   Иначе
46     Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FMetaSoundRandomizerTemplate, Pitch))
48       Вызывает UE_MVVM_SET_PROPERTY_VALUE(Pitch, Template->Pitch)
50     Иначе
50       Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FVector2f, X))
52         Вызывает UE_MVVM_SET_PROPERTY_VALUE(Pitch, Template->Pitch)
53         Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMin)
55       Иначе
55         Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FVector2f, Y))
57           Вызывает UE_MVVM_SET_PROPERTY_VALUE(Pitch, Template->Pitch)
58           Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMax)
60         Иначе
60           Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FMetaSoundRandomizerTemplate, Sounds))
62             Вызывает UE_MVVM_SET_PROPERTY_VALUE(Sounds, Template->Sounds)
```

<a id="sym-679097"></a>

## UMetaSoundRandomizerViewModel::GetPitch

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 67 · function

```
FVector2f UMetaSoundRandomizerViewModel::GetPitch() const
```

AST · строки 67–70

```
69 Возвращает Pitch
```

<a id="sym-679098"></a>

## UMetaSoundRandomizerViewModel::GetPitchMin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 72 · function

```
float UMetaSoundRandomizerViewModel::GetPitchMin() const
```

AST · строки 72–75

```
74 Возвращает Pitch.X
```

<a id="sym-679099"></a>

## UMetaSoundRandomizerViewModel::GetPitchMax

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 77 · function

```
float UMetaSoundRandomizerViewModel::GetPitchMax() const
```

AST · строки 77–80

```
79 Возвращает Pitch.Y
```

<a id="sym-679100"></a>

## UMetaSoundRandomizerViewModel::SetIsOneShot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 82 · function

```
void UMetaSoundRandomizerViewModel::SetIsOneShot(bool bInIsOneShot)
```

AST · строки 82–91

```
84 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(bIsOneShot, bInIsOneShot))
86   Вызывает Builder->SetTemplateProperties<FMetaSoundRandomizerTemplate>([this](FMetaSoundRandomizerTemplate& RandomTemplate) { RandomTemplate.bIsOneShot = bIsOneShot; })
```

<a id="sym-679101"></a>

## UMetaSoundRandomizerViewModel::SetIsOneShot::__anon0075bdd60102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 87 · function

```
UMetaSoundRandomizerViewModel::SetIsOneShot::__anon0075bdd60102(FMetaSoundRandomizerTemplate& RandomTemplate)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [this]
88 Записывает в RandomTemplate.bIsOneShot значение bIsOneShot
```

<a id="sym-679102"></a>

## UMetaSoundRandomizerViewModel::SetPitch

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 93 · function

```
void UMetaSoundRandomizerViewModel::SetPitch(const FVector2f & InPitch)
```

AST · строки 93–104

```
95 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(Pitch, InPitch))
97   Вызывает Builder->SetTemplateProperties<FMetaSoundRandomizerTemplate>([this](FMetaSoundRandomizerTemplate& RandomTemplate) { RandomTemplate.Pitch = Pitch; BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMin); BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMax); })
```

<a id="sym-679103"></a>

## UMetaSoundRandomizerViewModel::SetPitch::__anon0075bdd60202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 98 · function

```
UMetaSoundRandomizerViewModel::SetPitch::__anon0075bdd60202(FMetaSoundRandomizerTemplate& RandomTemplate)
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — [this]
99 Записывает в RandomTemplate.Pitch значение Pitch
100 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMin)
101 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMax)
```

<a id="sym-679104"></a>

## UMetaSoundRandomizerViewModel::SetPitchMax

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 106 · function

```
void UMetaSoundRandomizerViewModel::SetPitchMax(float PitchMax)
```

AST · строки 106–118

```
108 Объявляет — FVector2f NewPitch = Pitch;
109 Записывает в NewPitch.Y значение PitchMax
110 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(Pitch, NewPitch))
112   Вызывает Builder->SetTemplateProperties<FMetaSoundRandomizerTemplate>([this](FMetaSoundRandomizerTemplate& RandomTemplate) { RandomTemplate.Pitch = Pitch; BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMax); })
```

<a id="sym-679105"></a>

## UMetaSoundRandomizerViewModel::SetPitchMax::__anon0075bdd60302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 113 · function

```
UMetaSoundRandomizerViewModel::SetPitchMax::__anon0075bdd60302(FMetaSoundRandomizerTemplate& RandomTemplate)
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [this]
114 Записывает в RandomTemplate.Pitch значение Pitch
115 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMax)
```

<a id="sym-679106"></a>

## UMetaSoundRandomizerViewModel::SetPitchMin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 120 · function

```
void UMetaSoundRandomizerViewModel::SetPitchMin(float PitchMin)
```

AST · строки 120–132

```
122 Объявляет — FVector2f NewPitch = Pitch;
123 Записывает в NewPitch.X значение PitchMin
124 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(Pitch, NewPitch))
126   Вызывает Builder->SetTemplateProperties<FMetaSoundRandomizerTemplate>([this](FMetaSoundRandomizerTemplate& RandomTemplate) { RandomTemplate.Pitch = Pitch; BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMin); })
```

<a id="sym-679107"></a>

## UMetaSoundRandomizerViewModel::SetPitchMin::__anon0075bdd60402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 127 · function

```
UMetaSoundRandomizerViewModel::SetPitchMin::__anon0075bdd60402(FMetaSoundRandomizerTemplate& RandomTemplate)
```

Лямбда AST · строки 127–130

```
126 Захват лямбды — [this]
128 Записывает в RandomTemplate.Pitch значение Pitch
129 Вызывает BroadcastFieldValueChanged(FFieldNotificationClassDescriptor::GetPitchMin)
```

<a id="sym-679108"></a>

## UMetaSoundRandomizerViewModel::SetNumSounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 134 · function

```
void UMetaSoundRandomizerViewModel::SetNumSounds(int32 NumSounds)
```

AST · строки 134–144

```
136 Если (NumSounds < 0)
138   Завершает вызов без значения
141 Объявляет — TArray<TObjectPtr<USoundWave>> NewSounds = Sounds;
142 Вызывает NewSounds.SetNumZeroed(NumSounds)
143 Вызывает SetSounds(MoveTemp(NewSounds))
```

<a id="sym-679109"></a>

## UMetaSoundRandomizerViewModel::SetSounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 146 · function

```
void UMetaSoundRandomizerViewModel::SetSounds(TArray<TObjectPtr<USoundWave>> InSounds)
```

AST · строки 146–159

```
148 Если (Builder)
150   Вызывает FMetaSoundRandomizerTemplate::RemoveInvalidSounds(Builder->GetConstBuilder(), true /* bRemoveNullEntries */, InSounds)
151   Если (UE_MVVM_SET_PROPERTY_VALUE(Sounds, InSounds))
153     Вызывает Builder->SetTemplateProperties<FMetaSoundRandomizerTemplate>([this](FMetaSoundRandomizerTemplate& RandomTemplate) { RandomTemplate.Sounds = Sounds; })
```

<a id="sym-679110"></a>

## UMetaSoundRandomizerViewModel::SetSounds::__anon0075bdd60502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/TemplateViewModels/RandomizerTemplateViewModel.cpp, строка 154 · function

```
UMetaSoundRandomizerViewModel::SetSounds::__anon0075bdd60502(FMetaSoundRandomizerTemplate& RandomTemplate)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [this]
155 Записывает в RandomTemplate.Sounds значение Sounds
```

<a id="sym-679111"></a>

## Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 23 · prototype

```
Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult(const FString & InResultName)
```

[Разбор связанной реализации](symbols-0677.md#sym-676513)

Комментарий исходника

```
Create a root (or only text) result
```

<a id="sym-679112"></a>

## Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 26 · prototype

```
Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult(const FString & InResultName,TSharedPtr<FFindInMetasoundResult> & InParent,UClass * InClass,int InDuplicationIndex)
```

[Разбор связанной реализации](symbols-0677.md#sym-676514)

Комментарий исходника

```
Create a listing for a search result
```

<a id="sym-679113"></a>

## Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 29 · prototype

```
Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult(const FString & InResultName,TSharedPtr<FFindInMetasoundResult> & InParent,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0677.md#sym-676515)

Комментарий исходника

```
Create a listing for a pin result
```

<a id="sym-679114"></a>

## Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 32 · prototype

```
Metasound::Editor::FFindInMetasoundResult::FFindInMetasoundResult(const FString & InResultName,TSharedPtr<FFindInMetasoundResult> & InParent,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0677.md#sym-676516)

Комментарий исходника

```
Create a listing for a node result
```

<a id="sym-679115"></a>

## Metasound::Editor::FFindInMetasoundResult::OnClick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 35 · prototype

```
FReply Metasound::Editor::FFindInMetasoundResult::OnClick(TWeakPtr<class FEditor> MetasoundEditor)
```

[Разбор связанной реализации](symbols-0677.md#sym-676517)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-679116"></a>

## Metasound::Editor::FFindInMetasoundResult::GetCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 38 · prototype

```
FText Metasound::Editor::FFindInMetasoundResult::GetCategory() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676518)

Комментарий исходника

```
Get Category for this search result
```

<a id="sym-679117"></a>

## Metasound::Editor::FFindInMetasoundResult::CreateIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 41 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FFindInMetasoundResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676519)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-679118"></a>

## Metasound::Editor::FFindInMetasoundResult::GetCommentText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 44 · prototype

```
FString Metasound::Editor::FFindInMetasoundResult::GetCommentText() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676520)

Комментарий исходника

```
Gets the comment on this node if any
```

<a id="sym-679119"></a>

## Metasound::Editor::FFindInMetasoundResult::GetValueText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 47 · prototype

```
FText Metasound::Editor::FFindInMetasoundResult::GetValueText()
```

[Разбор связанной реализации](symbols-0677.md#sym-676521)

Комментарий исходника

```
Gets the value of the pin or node if any
```

<a id="sym-679120"></a>

## Metasound::Editor::FFindInMetasoundResult::GetValueTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 50 · prototype

```
FText Metasound::Editor::FFindInMetasoundResult::GetValueTooltipText()
```

[Разбор связанной реализации](symbols-0677.md#sym-676523)

Комментарий исходника

```
Gets the value tooltip (longer version of value text) of the pin or node if any
```

<a id="sym-679121"></a>

## Metasound::Editor::FFindInMetasoundResult::GetMetaSoundGraphMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 80 · prototype

```
const UMetasoundEditorGraphMember * Metasound::Editor::FFindInMetasoundResult::GetMetaSoundGraphMember(const UEdGraphNode * EdGraphNode)
```

[Разбор связанной реализации](symbols-0677.md#sym-676524)

Комментарий исходника

```
Helper function to get MetaSound graph member from an ed graph node
```

<a id="sym-679122"></a>

## Metasound::Editor::SFindInMetasound::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 88 · function

```
Metasound::Editor::SFindInMetasound::SLATE_BEGIN_ARGS(SFindInMetasound)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-679123"></a>

## Metasound::Editor::SFindInMetasound::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 89 · prototype

```
Metasound::Editor::SFindInMetasound::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-679124"></a>

## Metasound::Editor::SFindInMetasound::FocusForUse

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 94 · prototype

```
void Metasound::Editor::SFindInMetasound::FocusForUse()
```

[Разбор связанной реализации](symbols-0677.md#sym-676526)

Комментарий исходника

```
Focuses this widget's search box
```

<a id="sym-679125"></a>

## Metasound::Editor::SFindInMetasound::FocusForUse

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 96 · prototype

```
void Metasound::Editor::SFindInMetasound::FocusForUse(const FString & NewSearchTerms)
```

[Разбор связанной реализации](symbols-0677.md#sym-676527)

Комментарий исходника

```
Focuses this widget's search box, and Initiates a search with given SearchTerms
```

<a id="sym-679126"></a>

## Metasound::Editor::SFindInMetasound::OnSearchTextChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 103 · prototype

```
void Metasound::Editor::SFindInMetasound::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0677.md#sym-676528)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-679127"></a>

## Metasound::Editor::SFindInMetasound::OnSearchTextCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 106 · prototype

```
void Metasound::Editor::SFindInMetasound::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0677.md#sym-676529)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-679128"></a>

## Metasound::Editor::SFindInMetasound::OnGetChildren

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 109 · prototype

```
void Metasound::Editor::SFindInMetasound::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

[Разбор связанной реализации](symbols-0677.md#sym-676535)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-679129"></a>

## Metasound::Editor::SFindInMetasound::OnTreeSelectionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 112 · prototype

```
void Metasound::Editor::SFindInMetasound::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0677.md#sym-676536)

Комментарий исходника

```
Called when user clicks on a new result
```

<a id="sym-679130"></a>

## Metasound::Editor::SFindInMetasound::OnTreeSelectionDoubleClick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 115 · prototype

```
void Metasound::Editor::SFindInMetasound::OnTreeSelectionDoubleClick(FSearchResult Item)
```

[Разбор связанной реализации](symbols-0677.md#sym-676537)

Комментарий исходника

```
Called when user double clicks on a new result
```

<a id="sym-679131"></a>

## Metasound::Editor::SFindInMetasound::OnGenerateRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 118 · prototype

```
TSharedRef<ITableRow> Metasound::Editor::SFindInMetasound::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0677.md#sym-676534)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-679132"></a>

## Metasound::Editor::SFindInMetasound::InitiateSearch

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 121 · prototype

```
void Metasound::Editor::SFindInMetasound::InitiateSearch()
```

[Разбор связанной реализации](symbols-0677.md#sym-676530)

Комментарий исходника

```
Begins the search based on the SearchValue
```

<a id="sym-679133"></a>

## Metasound::Editor::SFindInMetasound::MatchTokens

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 124 · prototype

```
void Metasound::Editor::SFindInMetasound::MatchTokens(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-0677.md#sym-676532)

Комментарий исходника

```
Find any results that contain all of the tokens
```

<a id="sym-679134"></a>

## Metasound::Editor::SFindInMetasound::MatchTokensInGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 127 · prototype

```
void Metasound::Editor::SFindInMetasound::MatchTokensInGraph(const UEdGraph * Graph,const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-0677.md#sym-676533)

Комментарий исходника

```
Find any results that contain all of the tokens in provided graph and subgraphs
```

<a id="sym-679135"></a>

## Metasound::Editor::SFindInMetasound::StringMatchesSearchTokens

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/FindInMetasound.h, строка 130 · prototype

```
bool Metasound::Editor::SFindInMetasound::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

[Разбор связанной реализации](symbols-0677.md#sym-676538)

Комментарий исходника

```
Determines if a string matches the search tokens
```

<a id="sym-679136"></a>

## Metasound::Editor::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 15 · prototype

```
Metasound::Editor::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SGraphPin>,FOnCreateMetaSoundPinWidget,UEdGraphPin *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SGraphPin>,FOnCreateMetaSoundPinWidget,UEdGraphPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-679137"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::RegisterCategoryPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 52 · prototype

```
UE_API void Metasound::Editor::IMetaSoundGraphPanelPinFactory::RegisterCategoryPin(FName InPinCategory,FOnCreateMetaSoundPinWidget InCreateDelegate)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679138"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::UnregisterCategoryPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 55 · prototype

```
UE_API void Metasound::Editor::IMetaSoundGraphPanelPinFactory::UnregisterCategoryPin(FName InPinCategory)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679139"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::RegisterDataTypePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 59 · prototype

```
UE_API void Metasound::Editor::IMetaSoundGraphPanelPinFactory::RegisterDataTypePin(FName InDataTypeName,FOnCreateMetaSoundPinWidget InCreateDelegate)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679140"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::UnregisterDataTypePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 62 · prototype

```
UE_API void Metasound::Editor::IMetaSoundGraphPanelPinFactory::UnregisterDataTypePin(FName InDataTypeName)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679141"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::RegisterPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 65 · prototype

```
UE_API void Metasound::Editor::IMetaSoundGraphPanelPinFactory::RegisterPin(FName InDataTypeName,const FGraphPinParams & Params=FGraphPinParams{ })
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679142"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::UnregisterPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 68 · prototype

```
UE_API void Metasound::Editor::IMetaSoundGraphPanelPinFactory::UnregisterPin(FName InDataTypeName)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679143"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::FindPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 71 · prototype

```
UE_API const FEdGraphPinType * Metasound::Editor::IMetaSoundGraphPanelPinFactory::FindPinType(FName InDataTypeName) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679144"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 74 · prototype

```
UE_API bool Metasound::Editor::IMetaSoundGraphPanelPinFactory::GetCustomPinIcons(UEdGraphPin * InPin,const FSlateBrush * & OutConnectedIcon,const FSlateBrush * & OutDisconnectedIcon) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679145"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 77 · prototype

```
UE_API bool Metasound::Editor::IMetaSoundGraphPanelPinFactory::GetCustomPinIcons(FName InDataType,const FSlateBrush * & OutConnectedIcon,const FSlateBrush * & OutDisconnectedIcon) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679146"></a>

## Metasound::Editor::IMetaSoundGraphPanelPinFactory::GetPinColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetaSoundGraphPanelPinFactory.h, строка 81 · prototype

```
UE_API FLinearColor Metasound::Editor::IMetaSoundGraphPanelPinFactory::GetPinColor(const FEdGraphPinType & InPinType) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679147"></a>

## IMetasoundEditor::GetMetasoundObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetasoundEditor.h, строка 15 · prototype

```
UObject * IMetasoundEditor::GetMetasoundObject() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679148"></a>

## IMetasoundEditor::SetSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetasoundEditor.h, строка 18 · prototype

```
void IMetasoundEditor::SetSelection(const TArray<UObject * > & SelectedObjects,bool bInvokeTabOnSelectionSet=true)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679149"></a>

## IMetasoundEditor::GetBoundsForSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetasoundEditor.h, строка 21 · prototype

```
bool IMetasoundEditor::GetBoundsForSelectedNodes(FSlateRect & OutRect,float Padding)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679150"></a>

## IMetasoundEditor::Play

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetasoundEditor.h, строка 24 · prototype

```
void IMetasoundEditor::Play()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679151"></a>

## IMetasoundEditor::Stop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetasoundEditor.h, строка 27 · prototype

```
void IMetasoundEditor::Stop()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679152"></a>

## IMetasoundEditor::IsPlaying

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/IMetasoundEditor.h, строка 30 · prototype

```
bool IMetasoundEditor::IsPlaying() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679153"></a>

## Metasound::Editor::LiteralCustomization::GetGuidPropertyValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 29 · prototype

```
FGuid Metasound::Editor::LiteralCustomization::GetGuidPropertyValue(TSharedPtr<IPropertyHandle> GuidProperty)
```

[Разбор связанной реализации](symbols-0677.md#sym-676678)

<a id="sym-679154"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::FMetasoundDefaultLiteralCustomizationBase

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 40 · prototype

```
UE_API Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::FMetasoundDefaultLiteralCustomizationBase(IDetailCategoryBuilder & InDefaultCategoryBuilder)
```

[Разбор связанной реализации](symbols-0677.md#sym-676680)

<a id="sym-679155"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::~FMetasoundDefaultLiteralCustomizationBase

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 41 · prototype

```
UE_API Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::~FMetasoundDefaultLiteralCustomizationBase()
```

[Разбор связанной реализации](symbols-0677.md#sym-676681)

<a id="sym-679156"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizeDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 43 · prototype

```
UE_API void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizeDefaults(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0677.md#sym-676691)

<a id="sym-679157"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizeLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 46 · prototype

```
UE_API TArray<IDetailPropertyRow * > Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizeLiteral(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0677.md#sym-676694)

<a id="sym-679158"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 48 · prototype

```
UE_API TAttribute<EVisibility> Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::GetDefaultVisibility() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676695)

<a id="sym-679159"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::GetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 49 · prototype

```
UE_API TAttribute<bool> Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::GetEnabled() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676696)

<a id="sym-679160"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 51 · prototype

```
UE_API void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetDefaultVisibility(TAttribute<EVisibility> VisibilityAttribute)
```

[Разбор связанной реализации](symbols-0677.md#sym-676697)

<a id="sym-679161"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 52 · prototype

```
UE_API void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetEnabled(TAttribute<bool> EnableAttribute)
```

[Разбор связанной реализации](symbols-0677.md#sym-676698)

<a id="sym-679162"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetResetOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 53 · prototype

```
UE_API void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::SetResetOverride(const TOptional<FResetToDefaultOverride> & InResetOverride)
```

[Разбор связанной реализации](symbols-0677.md#sym-676699)

<a id="sym-679163"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizePageDefaultRows

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 56 · prototype

```
UE_API void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::CustomizePageDefaultRows(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0677.md#sym-676692)

<a id="sym-679164"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildDefaultValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 57 · prototype

```
UE_API void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildDefaultValueWidget(IDetailPropertyRow & ValueRow,TSharedPtr<IPropertyHandle> ValueProperty)
```

[Разбор связанной реализации](symbols-0677.md#sym-676693)

<a id="sym-679165"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultNameWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 62 · prototype

```
UE_API TSharedRef<SWidget> Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultNameWidget(UMetasoundEditorGraphMemberDefaultLiteral & Literal,TSharedRef<IPropertyHandle> ElementProperty)
```

[Разбор связанной реализации](symbols-0677.md#sym-676688)

<a id="sym-679166"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 63 · prototype

```
UE_API void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::BuildPageDefaultComboBox(UMetasoundEditorGraphMemberDefaultLiteral & Literal,FText RowName)
```

[Разбор связанной реализации](symbols-0677.md#sym-676682)

<a id="sym-679167"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 64 · prototype

```
UE_API void Metasound::Editor::FMetasoundDefaultLiteralCustomizationBase::UpdatePagePickerNames(TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultLiteral> LiteralPtr)
```

[Разбор связанной реализации](symbols-0677.md#sym-676700)

<a id="sym-679168"></a>

## Metasound::Editor::IMemberDefaultLiteralCustomizationFactory::~IMemberDefaultLiteralCustomizationFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 79 · prototype

```
Metasound::Editor::IMemberDefaultLiteralCustomizationFactory::~IMemberDefaultLiteralCustomizationFactory()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679169"></a>

## Metasound::Editor::IMemberDefaultLiteralCustomizationFactory::CreateLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundDefaultLiteralCustomization.h, строка 81 · prototype

```
TUniquePtr<FMetasoundDefaultLiteralCustomizationBase> Metasound::Editor::IMemberDefaultLiteralCustomizationFactory::CreateLiteralCustomization(IDetailCategoryBuilder & DefaultCategoryBuilder) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679170"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 32 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMetaSoundBuilderDocumentMetadataTextChanged,FText,NewText)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderDocumentMetadataTextChanged,FText,NewText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-679171"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 33 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMetaSoundBuilderDocumentMetadataTextArrayChanged,TArray<FText>,NewTextArray)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderDocumentMetadataTextArrayChanged,TArray<FText>,NewTextArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-679172"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 34 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMetaSoundBuilderDocumentMetadataStringChanged,FString,NewString)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderDocumentMetadataStringChanged,FString,NewString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-679173"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 35 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMetaSoundBuilderDocumentMetadataBoolChanged,bool,NewBool)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderDocumentMetadataBoolChanged,bool,NewBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-679174"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 36 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMetaSoundBuilderPageMutate,FName,PageName)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderPageMutate,FName,PageName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-679175"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 37 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMetaSoundBuilderGraphInterfaceMutate,FName,VertexName,FName,DataType)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderGraphInterfaceMutate,FName,VertexName,FName,DataType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-679176"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 38 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnMetaSoundBuilderGraphLiteralMutate,FName,VertexName,FMetasoundFrontendLiteral,LiteralValue,FName,PageName)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderGraphLiteralMutate,FName,VertexName,FMetasoundFrontendLiteral,LiteralValue,FName,PageName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-679177"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 39 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMetaSoundBuilderGraphInputDefaultChanged,const FGraphInputDefaultChangedArgs &,GraphInputDefaultChangedArgs)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderGraphInputDefaultChanged,const FGraphInputDefaultChangedArgs &,GraphInputDefaultChangedArgs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-679178"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 40 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMetaSoundBuilderGraphVertexRename,FName,OldName,FName,NewName)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderGraphVertexRename,FName,OldName,FName,NewName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-679179"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 41 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMetaSoundBuilderGraphVertexBoolChanged,FName,VertexName,bool,bNewBool)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderGraphVertexBoolChanged,FName,VertexName,bool,bNewBool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-679180"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 42 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMetaSoundBuilderGraphVertexIntChanged,FName,VertexName,int32,NewInt)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderGraphVertexIntChanged,FName,VertexName,int32,NewInt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-679181"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 43 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMetaSoundBuilderGraphVertexTextChanged,FName,VertexName,FText,NewText)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetaSoundBuilderGraphVertexTextChanged,FName,VertexName,FText,NewText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-679182"></a>

## UMetaSoundEditorBuilderListener::~UMetaSoundEditorBuilderListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 51 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UMetaSoundEditorBuilderListener::~UMetaSoundEditorBuilderListener()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679183"></a>

## UMetaSoundEditorBuilderListener::Init

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 54 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UMetaSoundEditorBuilderListener::Init(const TWeakObjectPtr<UMetaSoundBuilderBase> InBuilder)
```

[Разбор связанной реализации](symbols-0678.md#sym-677316)

<a id="sym-679184"></a>

## UMetaSoundEditorBuilderListener::OnDocumentDisplayNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 56 · prototype

```
void UMetaSoundEditorBuilderListener::OnDocumentDisplayNameChanged()
```

[Разбор связанной реализации](symbols-0678.md#sym-677317)

<a id="sym-679185"></a>

## UMetaSoundEditorBuilderListener::OnDocumentDescriptionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 57 · prototype

```
void UMetaSoundEditorBuilderListener::OnDocumentDescriptionChanged()
```

[Разбор связанной реализации](symbols-0678.md#sym-677318)

<a id="sym-679186"></a>

## UMetaSoundEditorBuilderListener::OnDocumentAuthorChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 58 · prototype

```
void UMetaSoundEditorBuilderListener::OnDocumentAuthorChanged()
```

[Разбор связанной реализации](symbols-0678.md#sym-677319)

<a id="sym-679187"></a>

## UMetaSoundEditorBuilderListener::OnDocumentKeywordsChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 59 · prototype

```
void UMetaSoundEditorBuilderListener::OnDocumentKeywordsChanged()
```

[Разбор связанной реализации](symbols-0678.md#sym-677320)

<a id="sym-679188"></a>

## UMetaSoundEditorBuilderListener::OnDocumentCategoryHierarchyChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 60 · prototype

```
void UMetaSoundEditorBuilderListener::OnDocumentCategoryHierarchyChanged()
```

[Разбор связанной реализации](symbols-0678.md#sym-677321)

<a id="sym-679189"></a>

## UMetaSoundEditorBuilderListener::OnDocumentIsDeprecatedChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 61 · prototype

```
void UMetaSoundEditorBuilderListener::OnDocumentIsDeprecatedChanged()
```

[Разбор связанной реализации](symbols-0678.md#sym-677322)

<a id="sym-679190"></a>

## UMetaSoundEditorBuilderListener::OnPageAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 63 · prototype

```
void UMetaSoundEditorBuilderListener::OnPageAdded(const Metasound::Frontend::FDocumentMutatePageArgs & PageArgs)
```

[Разбор связанной реализации](symbols-0678.md#sym-677323)

<a id="sym-679191"></a>

## UMetaSoundEditorBuilderListener::OnRemovingPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 64 · prototype

```
void UMetaSoundEditorBuilderListener::OnRemovingPage(const Metasound::Frontend::FDocumentMutatePageArgs & PageArgs)
```

[Разбор связанной реализации](symbols-0678.md#sym-677324)

<a id="sym-679192"></a>

## UMetaSoundEditorBuilderListener::OnBuildPageChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 65 · prototype

```
void UMetaSoundEditorBuilderListener::OnBuildPageChanged(const Metasound::Frontend::FDocumentMutatePageArgs & PageArgs)
```

[Разбор связанной реализации](symbols-0678.md#sym-677325)

<a id="sym-679193"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 67 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputAdded(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677326)

<a id="sym-679194"></a>

## UMetaSoundEditorBuilderListener::OnRemovingGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 68 · prototype

```
void UMetaSoundEditorBuilderListener::OnRemovingGraphInput(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677330)

<a id="sym-679195"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 69 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputNameChanged(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677345)

<a id="sym-679196"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDisplayNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 70 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputDisplayNameChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677334)

<a id="sym-679197"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDataTypeChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 71 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputDataTypeChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677333)

<a id="sym-679198"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDescriptionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 72 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputDescriptionChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677335)

<a id="sym-679199"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputSortOrderIndexChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 73 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputSortOrderIndexChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677336)

<a id="sym-679200"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputIsConstructorPinChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 74 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputIsConstructorPinChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677337)

<a id="sym-679201"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputIsAdvancedDisplayChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 75 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputIsAdvancedDisplayChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677338)

<a id="sym-679202"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 77 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677327)

<a id="sym-679203"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 78 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged(const Metasound::Frontend::FDocumentArrayPagedInputArgs & Args)
```

[Разбор связанной реализации](symbols-0678.md#sym-677328)

<a id="sym-679204"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputInheritsDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 79 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphInputInheritsDefaultChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677329)

<a id="sym-679205"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 81 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphOutputAdded(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677331)

<a id="sym-679206"></a>

## UMetaSoundEditorBuilderListener::OnRemovingGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 82 · prototype

```
void UMetaSoundEditorBuilderListener::OnRemovingGraphOutput(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677332)

<a id="sym-679207"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 83 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphOutputNameChanged(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677346)

<a id="sym-679208"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputDisplayNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 84 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphOutputDisplayNameChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677340)

<a id="sym-679209"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputDataTypeChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 85 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphOutputDataTypeChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677339)

<a id="sym-679210"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputDescriptionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 86 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphOutputDescriptionChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677341)

<a id="sym-679211"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputSortOrderIndexChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 87 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphOutputSortOrderIndexChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677342)

<a id="sym-679212"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputIsConstructorPinChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 88 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphOutputIsConstructorPinChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677343)

<a id="sym-679213"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputIsAdvancedDisplayChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 89 · prototype

```
void UMetaSoundEditorBuilderListener::OnGraphOutputIsAdvancedDisplayChanged(int32 Index)
```

[Разбор связанной реализации](symbols-0678.md#sym-677344)

<a id="sym-679214"></a>

## UMetaSoundEditorBuilderListener::RemoveAllDelegates

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 92 · prototype

```
void UMetaSoundEditorBuilderListener::RemoveAllDelegates()
```

[Разбор связанной реализации](symbols-0678.md#sym-677347)

<a id="sym-679215"></a>

## UMetaSoundEditorBuilderListener::FEditorBuilderListener::FEditorBuilderListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 229 · prototype

```
UMetaSoundEditorBuilderListener::FEditorBuilderListener::FEditorBuilderListener()
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679216"></a>

## UMetaSoundEditorBuilderListener::FEditorBuilderListener::FEditorBuilderListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 230 · function

```
UMetaSoundEditorBuilderListener::FEditorBuilderListener::FEditorBuilderListener(TObjectPtr<UMetaSoundEditorBuilderListener> InParent)
```

AST · строки 230–233

```
231 Инициализирует — : Parent(InParent)
232 Пустое тело функции.
```

<a id="sym-679217"></a>

## UMetaSoundEditorBuilderListener::FEditorBuilderListener::~FEditorBuilderListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 235 · prototype

```
UMetaSoundEditorBuilderListener::FEditorBuilderListener::~FEditorBuilderListener()
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679218"></a>

## UMetaSoundEditorBuilderListener::FEditorBuilderListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorBuilderListener.h, строка 238 · prototype

```
void UMetaSoundEditorBuilderListener::FEditorBuilderListener::OnBuilderReloaded(Metasound::Frontend::FDocumentModifyDelegates & OutDelegates)
```

[Разбор связанной реализации](symbols-0678.md#sym-677348)

Комментарий исходника

```
IDocumentBuilderTransactionListener
```

<a id="sym-679219"></a>

## Metasound::Editor::FEditorCommands::FEditorCommands

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorCommands.h, строка 17 · function

```
Metasound::Editor::FEditorCommands::FEditorCommands()
```

AST · строки 17–20

```
18 Инициализирует — : TCommands<FEditorCommands>("MetaSoundEditor", NSLOCTEXT("Contexts", "MetaSoundEditor", "MetaSound Graph Editor"), NAME_None, "MetaSoundStyle")
19 Пустое тело функции.
```

<a id="sym-679220"></a>

## Metasound::Editor::FEditorCommands::RegisterCommands

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorCommands.h, строка 86 · prototype

```
void Metasound::Editor::FEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0678.md#sym-677349)

Комментарий исходника

```
Initialize commands
```

<a id="sym-679221"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 87 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMetasoundMemberNameChanged,FGuid)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetasoundMemberNameChanged,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-679222"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 88 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMetasoundMemberRenameRequested)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetasoundMemberRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-679223"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::GetDefaultAs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 99 · function

```
T UMetasoundEditorGraphMemberDefaultLiteral::GetDefaultAs(const FGuid & InPageID=Metasound::Frontend::DefaultPageID) const
```

AST · строки 99–108

```
101 Объявляет — T Value;
102 Объявляет — FMetasoundFrontendLiteral Val;
103 Объявляет — bool bSuccess = TryFindDefault(Val, &InPageID);
104 Вызывает checkf(bSuccess, TEXT("Value assigned to PageID not found"))
105 Записывает в bSuccess значение Val.TryGet(Value)
106 Вызывает checkf(bSuccess, TEXT("Literal type not supported"))
107 Возвращает Value
```

<a id="sym-679224"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::ForceRefresh

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 110 · prototype

```
UE_API void UMetasoundEditorGraphMemberDefaultLiteral::ForceRefresh()
```

[Разбор связанной реализации](symbols-0678.md#sym-677415)

<a id="sym-679225"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 111 · prototype

```
UE_API FName UMetasoundEditorGraphMemberDefaultLiteral::GetDataType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677416)

<a id="sym-679226"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 112 · prototype

```
UE_API EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultLiteral::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677417)

<a id="sym-679227"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 113 · prototype

```
UE_API void UMetasoundEditorGraphMemberDefaultLiteral::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677418)

<a id="sym-679228"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 114 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::Initialize()
```

Границы Ctags · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-679229"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 115 · prototype

```
UE_API void UMetasoundEditorGraphMemberDefaultLiteral::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677419)

<a id="sym-679230"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 116 · prototype

```
UE_API bool UMetasoundEditorGraphMemberDefaultLiteral::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677420)

<a id="sym-679231"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 117 · prototype

```
UE_API void UMetasoundEditorGraphMemberDefaultLiteral::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677421)

<a id="sym-679232"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 118 · prototype

```
UE_API void UMetasoundEditorGraphMemberDefaultLiteral::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677422)

<a id="sym-679233"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 119 · prototype

```
UE_API bool UMetasoundEditorGraphMemberDefaultLiteral::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677423)

<a id="sym-679234"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 121 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 121–123

```
122 Пустое тело функции.
```

<a id="sym-679235"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 129 · prototype

```
UE_API void UMetasoundEditorGraphMemberDefaultLiteral::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0678.md#sym-677424)

<a id="sym-679236"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::PostEditChangeChainProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 130 · prototype

```
UE_API void UMetasoundEditorGraphMemberDefaultLiteral::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0678.md#sym-677425)

<a id="sym-679237"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 131 · prototype

```
UE_API void UMetasoundEditorGraphMemberDefaultLiteral::PostEditUndo()
```

[Разбор связанной реализации](symbols-0678.md#sym-677426)

<a id="sym-679238"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 136 · function

```
bool UMetasoundEditorGraphMemberDefaultLiteral::Synchronize()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–136

```
136 Возвращает false
```

<a id="sym-679239"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::FindMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 138 · prototype

```
UE_API UMetasoundEditorGraphMember * UMetasoundEditorGraphMemberDefaultLiteral::FindMember() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677414)

<a id="sym-679240"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::GetDefaultsPropertyName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 140 · function

```
FName UMetasoundEditorGraphMemberDefaultLiteral::GetDefaultsPropertyName()
```

AST · строки 140–143

```
142 Возвращает "Defaults"
```

<a id="sym-679241"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 146 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::ResolvePageDefaults()
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-679242"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 147 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::SortPageDefaults()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-679243"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::TryGetPreviewPageID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 148 · prototype

```
UE_API bool UMetasoundEditorGraphMemberDefaultLiteral::TryGetPreviewPageID(FGuid & OutPreviewPageID) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677427)

<a id="sym-679244"></a>

## UMetasoundEditorGraphMember::GetSectionID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 163 · prototype

```
Metasound::Editor::ENodeSection UMetasoundEditorGraphMember::GetSectionID() const
```

Явное объявление · строки 163–163

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679245"></a>

## UMetasoundEditorGraphMember::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 166 · prototype

```
TArray<UMetasoundEditorGraphMemberNode * > UMetasoundEditorGraphMember::GetNodes() const
```

Явное объявление · строки 166–166

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679246"></a>

## UMetasoundEditorGraphMember::SetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 169 · prototype

```
void UMetasoundEditorGraphMember::SetDataType(FName InNewType,bool bPostTransaction=true)
```

Явное объявление · строки 169–169

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679247"></a>

## UMetasoundEditorGraphMember::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 173 · prototype

```
bool UMetasoundEditorGraphMember::CanRename(const FText & InNewName,FText & OutError) const
```

Явное объявление · строки 173–173

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679248"></a>

## UMetasoundEditorGraphMember::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 176 · prototype

```
void UMetasoundEditorGraphMember::SetDisplayName(const FText & InNewName,bool bPostTransaction)
```

Явное объявление · строки 176–176

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679249"></a>

## UMetasoundEditorGraphMember::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 179 · prototype

```
FText UMetasoundEditorGraphMember::GetDisplayName() const
```

Явное объявление · строки 179–179

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679250"></a>

## UMetasoundEditorGraphMember::SetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 182 · prototype

```
void UMetasoundEditorGraphMember::SetMemberName(const FName & InNewName,bool bPostTransaction)
```

Явное объявление · строки 182–182

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679251"></a>

## UMetasoundEditorGraphMember::GetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 185 · prototype

```
FName UMetasoundEditorGraphMember::GetMemberName() const
```

Явное объявление · строки 185–185

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679252"></a>

## UMetasoundEditorGraphMember::GetMemberID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 188 · prototype

```
FGuid UMetasoundEditorGraphMember::GetMemberID() const
```

Явное объявление · строки 188–188

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679253"></a>

## UMetasoundEditorGraphMember::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 191 · prototype

```
void UMetasoundEditorGraphMember::SetDescription(const FText & InDescription,bool bPostTransaction)
```

Явное объявление · строки 191–191

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679254"></a>

## UMetasoundEditorGraphMember::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 194 · prototype

```
FText UMetasoundEditorGraphMember::GetDescription() const
```

Явное объявление · строки 194–194

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679255"></a>

## UMetasoundEditorGraphMember::GetGraphMemberLabel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 197 · prototype

```
const FText & UMetasoundEditorGraphMember::GetGraphMemberLabel() const
```

Явное объявление · строки 197–197

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679256"></a>

## UMetasoundEditorGraphMember::ResetToClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 200 · prototype

```
void UMetasoundEditorGraphMember::ResetToClassDefault()
```

Явное объявление · строки 200–200

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679257"></a>

## UMetasoundEditorGraphMember::UpdateFrontendDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 205 · prototype

```
void UMetasoundEditorGraphMember::UpdateFrontendDefaultLiteral(bool bPostTransaction,const FGuid * InPageID=nullptr,EMetaSoundLiteralChangeType InChangeType=EMetaSoundLiteralChangeType::Set)
```

Явное объявление · строки 205–205

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679258"></a>

## UMetasoundEditorGraphMember::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 208 · prototype

```
UE_API bool UMetasoundEditorGraphMember::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677393)

Комментарий исходника

```
Synchronizes cached data with the frontend representation on the represented document.
```

<a id="sym-679259"></a>

## UMetasoundEditorGraphMember::GetFrontendBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 210 · prototype

```
UE_API FMetaSoundFrontendDocumentBuilder & UMetasoundEditorGraphMember::GetFrontendBuilderChecked() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677387)

<a id="sym-679260"></a>

## UMetasoundEditorGraphMember::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 214 · prototype

```
UE_API UMetasoundEditorGraph * UMetasoundEditorGraphMember::GetOwningGraph()
```

[Разбор связанной реализации](symbols-0678.md#sym-677388)

Комментарий исходника

```
Returns the parent MetaSound Graph. If the Outer object of the member is non
a UMetasoundEditorGraph, returns a nullptr.
```

<a id="sym-679261"></a>

## UMetasoundEditorGraphMember::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 218 · prototype

```
UE_API const UMetasoundEditorGraph * UMetasoundEditorGraphMember::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677389)

Комментарий исходника

```
Returns the parent MetaSound Graph. If the Outer object of the member is non
a UMetasoundEditorGraph, returns a nullptr.
```

<a id="sym-679262"></a>

## UMetasoundEditorGraphMember::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 221 · prototype

```
bool UMetasoundEditorGraphMember::CanRename() const
```

Явное объявление · строки 221–221

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679263"></a>

## UMetasoundEditorGraphMember::IsDefaultPaged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 224 · function

```
bool UMetasoundEditorGraphMember::IsDefaultPaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–224

```
224 Возвращает false
```

<a id="sym-679264"></a>

## UMetasoundEditorGraphMember::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 227 · function

```
void UMetasoundEditorGraphMember::CacheBreadcrumb()
```

Границы Ctags · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-679265"></a>

## UMetasoundEditorGraphMember::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 230 · prototype

```
UE_API void UMetasoundEditorGraphMember::PostEditUndo()
```

[Разбор связанной реализации](symbols-0678.md#sym-677392)

<a id="sym-679266"></a>

## UMetasoundEditorGraphMember::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 234 · prototype

```
UE_API FName UMetasoundEditorGraphMember::GetDataType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677391)

Комментарий исходника

```
Returns the current data type
```

<a id="sym-679267"></a>

## UMetasoundEditorGraphMember::GetLiteralPropertyName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 236 · function

```
FName UMetasoundEditorGraphMember::GetLiteralPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMetasoundEditorGraphMember, Literal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMember, Literal)
```

<a id="sym-679268"></a>

## UMetasoundEditorGraphMember::GetLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 242 · function

```
UMetasoundEditorGraphMemberDefaultLiteral * UMetasoundEditorGraphMember::GetLiteral() const
```

AST · строки 242–242

```
242 Возвращает Literal
```

<a id="sym-679269"></a>

## UMetasoundEditorGraphMember::InitializeLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 246 · prototype

```
UE_API void UMetasoundEditorGraphMember::InitializeLiteral(bool bForceRebind=false)
```

[Разбор связанной реализации](symbols-0678.md#sym-677390)

Комментарий исходника

```
Creates new literal if there is none or conforms literal object type to member's DataType if not matching.
If force rebind is true, will always attempt to reinitialize with updated data from frontend literal.
```

<a id="sym-679270"></a>

## UMetasoundEditorGraphVertex::GetFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 268 · prototype

```
UE_API const FMetasoundFrontendNode * UMetasoundEditorGraphVertex::GetFrontendNode() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677395)

<a id="sym-679271"></a>

## UMetasoundEditorGraphVertex::NameContainsInterfaceNamespace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 271 · prototype

```
UE_API bool UMetasoundEditorGraphVertex::NameContainsInterfaceNamespace(FMetasoundFrontendInterface * OutInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677409)

Комментарий исходника

```
If the vertex's name contains an interface namespace, return true and set OutInterface to that interface if provided.
```

<a id="sym-679272"></a>

## UMetasoundEditorGraphVertex::InitMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 278 · prototype

```
UE_API void UMetasoundEditorGraphVertex::InitMember(FName InDataType,const FMetasoundFrontendLiteral & InDefaultLiteral,FGuid InNodeID,FMetasoundFrontendClassName && InClassName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677394)

Комментарий исходника

```
Initializes all properties with the given parameters required to identify the frontend member from this editor graph member.
```

<a id="sym-679273"></a>

## UMetasoundEditorGraphVertex::GetMemberID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 289 · prototype

```
UE_API FGuid UMetasoundEditorGraphVertex::GetMemberID() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677398)

Комментарий исходника

```
~Begin UMetasoundEditorGraphMember interface
```

<a id="sym-679274"></a>

## UMetasoundEditorGraphVertex::GetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 290 · prototype

```
UE_API FName UMetasoundEditorGraphVertex::GetMemberName() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677399)

<a id="sym-679275"></a>

## UMetasoundEditorGraphVertex::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 291 · prototype

```
UE_API FText UMetasoundEditorGraphVertex::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677402)

<a id="sym-679276"></a>

## UMetasoundEditorGraphVertex::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 293 · prototype

```
UE_API bool UMetasoundEditorGraphVertex::CanRename(const FText & InNewName,FText & OutError) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677411)

<a id="sym-679277"></a>

## UMetasoundEditorGraphVertex::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 294 · prototype

```
UE_API TArray<UMetasoundEditorGraphMemberNode * > UMetasoundEditorGraphVertex::GetNodes() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677396)

<a id="sym-679278"></a>

## UMetasoundEditorGraphVertex::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 295 · prototype

```
UE_API void UMetasoundEditorGraphVertex::SetDescription(const FText & InDescription,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677397)

<a id="sym-679279"></a>

## UMetasoundEditorGraphVertex::SetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 296 · prototype

```
UE_API void UMetasoundEditorGraphVertex::SetMemberName(const FName & InNewName,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677400)

<a id="sym-679280"></a>

## UMetasoundEditorGraphVertex::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 297 · prototype

```
UE_API bool UMetasoundEditorGraphVertex::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677413)

<a id="sym-679281"></a>

## UMetasoundEditorGraphVertex::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 298 · prototype

```
UE_API void UMetasoundEditorGraphVertex::CacheBreadcrumb()
```

[Разбор связанной реализации](symbols-0678.md#sym-677404)

<a id="sym-679282"></a>

## UMetasoundEditorGraphVertex::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 302 · function

```
const FMetasoundEditorGraphVertexBreadcrumb & UMetasoundEditorGraphVertex::GetBreadcrumb() const
```

Границы Ctags · строки 302–302

```
302 Возвращает Breadcrumb
```

<a id="sym-679283"></a>

## UMetasoundEditorGraphVertex::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 305 · prototype

```
UE_API const FMetasoundFrontendVersion & UMetasoundEditorGraphVertex::GetInterfaceVersion() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677407)

Комментарий исходника

```
Version of interface membership, or invalid version if not an interface member.
```

<a id="sym-679284"></a>

## UMetasoundEditorGraphVertex::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 308 · prototype

```
UE_API bool UMetasoundEditorGraphVertex::IsInterfaceMember(FMetasoundFrontendInterface * OutInterface=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677408)

Комментарий исходника

```
Returns true if member is part of an interface. If supplied interface pointer, sets pointer's data to the interface vertex is member of.
```

<a id="sym-679285"></a>

## UMetasoundEditorGraphVertex::GetClassType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 311 · prototype

```
EMetasoundFrontendClassType UMetasoundEditorGraphVertex::GetClassType() const
```

Явное объявление · строки 311–311

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679286"></a>

## UMetasoundEditorGraphVertex::GetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 316 · prototype

```
int32 UMetasoundEditorGraphVertex::GetSortOrderIndex() const
```

Явное объявление · строки 316–316

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679287"></a>

## UMetasoundEditorGraphVertex::GetNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 333 · prototype

```
UE_API Metasound::Frontend::FNodeHandle UMetasoundEditorGraphVertex::GetNodeHandle()
```

[Разбор связанной реализации](symbols-0678.md#sym-677405)

<a id="sym-679288"></a>

## UMetasoundEditorGraphVertex::GetConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 336 · prototype

```
UE_API Metasound::Frontend::FConstNodeHandle UMetasoundEditorGraphVertex::GetConstNodeHandle() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677406)

Комментарий исходника

```
Returns the node handle associated with the vertex.
```

<a id="sym-679289"></a>

## UMetasoundEditorGraphVertex::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 338 · prototype

```
EMetasoundFrontendVertexAccessType UMetasoundEditorGraphVertex::GetVertexAccessType() const
```

Явное объявление · строки 338–338

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-679290"></a>

## UMetasoundEditorGraphVertex::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 340 · prototype

```
UE_API bool UMetasoundEditorGraphVertex::CanRename() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677410)

<a id="sym-679291"></a>

## UMetasoundEditorGraphVertex::SetMemberNameInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 345 · prototype

```
UE_API void UMetasoundEditorGraphVertex::SetMemberNameInternal(const FName & InNewName,bool bPropagateToPinNames,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677401)

<a id="sym-679292"></a>

## UMetasoundEditorGraphInput::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 357 · prototype

```
UE_API FText UMetasoundEditorGraphInput::GetDescription() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677431)

<a id="sym-679293"></a>

## UMetasoundEditorGraphInput::GetFrontendClassVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 358 · prototype

```
UE_API const FMetasoundFrontendClassVertex * UMetasoundEditorGraphInput::GetFrontendClassVertex() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677430)

<a id="sym-679294"></a>

## UMetasoundEditorGraphInput::GetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 359 · prototype

```
UE_API int32 UMetasoundEditorGraphInput::GetSortOrderIndex() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677432)

<a id="sym-679295"></a>

## UMetasoundEditorGraphInput::SetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 360 · prototype

```
UE_API void UMetasoundEditorGraphInput::SetSortOrderIndex(int32 InSortOrderIndex)
```

[Разбор связанной реализации](symbols-0678.md#sym-677439)

<a id="sym-679296"></a>

## UMetasoundEditorGraphInput::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 361 · prototype

```
UE_API TArray<UMetasoundEditorGraphMemberNode * > UMetasoundEditorGraphInput::GetNodes() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677433)

<a id="sym-679297"></a>

## UMetasoundEditorGraphInput::GetGraphMemberLabel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 363 · prototype

```
UE_API const FText & UMetasoundEditorGraphInput::GetGraphMemberLabel() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677429)

<a id="sym-679298"></a>

## UMetasoundEditorGraphInput::IsDefaultPaged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 364 · prototype

```
UE_API bool UMetasoundEditorGraphInput::IsDefaultPaged() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677436)

<a id="sym-679299"></a>

## UMetasoundEditorGraphInput::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 365 · prototype

```
UE_API bool UMetasoundEditorGraphInput::IsInterfaceMember(FMetasoundFrontendInterface * OutInterface=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677437)

<a id="sym-679300"></a>

## UMetasoundEditorGraphInput::ResetToClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 366 · prototype

```
UE_API void UMetasoundEditorGraphInput::ResetToClassDefault()
```

[Разбор связанной реализации](symbols-0678.md#sym-677440)

<a id="sym-679301"></a>

## UMetasoundEditorGraphInput::SetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 367 · prototype

```
UE_API void UMetasoundEditorGraphInput::SetDataType(FName InNewType,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677441)

<a id="sym-679302"></a>

## UMetasoundEditorGraphInput::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 368 · prototype

```
UE_API void UMetasoundEditorGraphInput::SetDescription(const FText & InDescription,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677442)

<a id="sym-679303"></a>

## UMetasoundEditorGraphInput::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 369 · prototype

```
UE_API void UMetasoundEditorGraphInput::SetDisplayName(const FText & InNewName,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677443)

<a id="sym-679304"></a>

## UMetasoundEditorGraphInput::SetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 370 · prototype

```
UE_API void UMetasoundEditorGraphInput::SetMemberName(const FName & InNewName,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677445)

<a id="sym-679305"></a>

## UMetasoundEditorGraphInput::SetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 371 · prototype

```
UE_API void UMetasoundEditorGraphInput::SetVertexAccessType(EMetasoundFrontendVertexAccessType InNewAccessType,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677444)

<a id="sym-679306"></a>

## UMetasoundEditorGraphInput::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 372 · prototype

```
UE_API bool UMetasoundEditorGraphInput::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677447)

<a id="sym-679307"></a>

## UMetasoundEditorGraphInput::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 373 · prototype

```
UE_API void UMetasoundEditorGraphInput::CacheBreadcrumb()
```

[Разбор связанной реализации](symbols-0678.md#sym-677448)

<a id="sym-679308"></a>

## UMetasoundEditorGraphInput::UpdateFrontendDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 374 · prototype

```
UE_API void UMetasoundEditorGraphInput::UpdateFrontendDefaultLiteral(bool bPostTransaction,const FGuid * InPageID=nullptr,EMetaSoundLiteralChangeType InChangeType=EMetaSoundLiteralChangeType::Set)
```

[Разбор связанной реализации](symbols-0678.md#sym-677450)

<a id="sym-679309"></a>

## UMetasoundEditorGraphInput::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 375 · prototype

```
UE_API EMetasoundFrontendVertexAccessType UMetasoundEditorGraphInput::GetVertexAccessType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677452)

<a id="sym-679310"></a>

## UMetasoundEditorGraphInput::RenameFrontendMemberInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 378 · prototype

```
UE_API bool UMetasoundEditorGraphInput::RenameFrontendMemberInternal(FMetaSoundFrontendDocumentBuilder & Builder,FName OldName,FName InNewName) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677446)

<a id="sym-679311"></a>

## UMetasoundEditorGraphInput::GetClassType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 380 · function

```
EMetasoundFrontendClassType UMetasoundEditorGraphInput::GetClassType() const
```

AST · строки 380–380

```
380 Возвращает EMetasoundFrontendClassType::Input
```

<a id="sym-679312"></a>

## UMetasoundEditorGraphInput::GetSectionID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 381 · prototype

```
UE_API Metasound::Editor::ENodeSection UMetasoundEditorGraphInput::GetSectionID() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677428)

<a id="sym-679313"></a>

## UMetasoundEditorGraphOutput::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 391 · prototype

```
UE_API FText UMetasoundEditorGraphOutput::GetDescription() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677453)

<a id="sym-679314"></a>

## UMetasoundEditorGraphOutput::GetFrontendClassVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 392 · prototype

```
UE_API const FMetasoundFrontendClassVertex * UMetasoundEditorGraphOutput::GetFrontendClassVertex() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677454)

<a id="sym-679315"></a>

## UMetasoundEditorGraphOutput::GetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 393 · prototype

```
UE_API int32 UMetasoundEditorGraphOutput::GetSortOrderIndex() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677455)

<a id="sym-679316"></a>

## UMetasoundEditorGraphOutput::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 394 · prototype

```
UE_API bool UMetasoundEditorGraphOutput::IsInterfaceMember(FMetasoundFrontendInterface * OutInterface=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677456)

<a id="sym-679317"></a>

## UMetasoundEditorGraphOutput::SetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 395 · prototype

```
UE_API void UMetasoundEditorGraphOutput::SetSortOrderIndex(int32 InSortOrderIndex)
```

[Разбор связанной реализации](symbols-0678.md#sym-677458)

<a id="sym-679318"></a>

## UMetasoundEditorGraphOutput::GetGraphMemberLabel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 396 · prototype

```
UE_API const FText & UMetasoundEditorGraphOutput::GetGraphMemberLabel() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677459)

<a id="sym-679319"></a>

## UMetasoundEditorGraphOutput::ResetToClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 397 · prototype

```
UE_API void UMetasoundEditorGraphOutput::ResetToClassDefault()
```

[Разбор связанной реализации](symbols-0678.md#sym-677460)

<a id="sym-679320"></a>

## UMetasoundEditorGraphOutput::SetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 398 · prototype

```
UE_API void UMetasoundEditorGraphOutput::SetDataType(FName InNewType,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677461)

<a id="sym-679321"></a>

## UMetasoundEditorGraphOutput::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 399 · prototype

```
UE_API void UMetasoundEditorGraphOutput::SetDescription(const FText & InDescription,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677462)

<a id="sym-679322"></a>

## UMetasoundEditorGraphOutput::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 400 · prototype

```
UE_API void UMetasoundEditorGraphOutput::SetDisplayName(const FText & InNewName,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677463)

<a id="sym-679323"></a>

## UMetasoundEditorGraphOutput::SetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 401 · prototype

```
UE_API void UMetasoundEditorGraphOutput::SetVertexAccessType(EMetasoundFrontendVertexAccessType InNewAccessType,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677464)

<a id="sym-679324"></a>

## UMetasoundEditorGraphOutput::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 402 · prototype

```
UE_API bool UMetasoundEditorGraphOutput::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677468)

<a id="sym-679325"></a>

## UMetasoundEditorGraphOutput::UpdateFrontendDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 403 · prototype

```
UE_API void UMetasoundEditorGraphOutput::UpdateFrontendDefaultLiteral(bool bPostTransaction,const FGuid * InPageID=nullptr,EMetaSoundLiteralChangeType InChangeType=EMetaSoundLiteralChangeType::Set)
```

[Разбор связанной реализации](symbols-0678.md#sym-677465)

<a id="sym-679326"></a>

## UMetasoundEditorGraphOutput::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 404 · prototype

```
UE_API EMetasoundFrontendVertexAccessType UMetasoundEditorGraphOutput::GetVertexAccessType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677466)

<a id="sym-679327"></a>

## UMetasoundEditorGraphOutput::RenameFrontendMemberInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 407 · prototype

```
UE_API bool UMetasoundEditorGraphOutput::RenameFrontendMemberInternal(FMetaSoundFrontendDocumentBuilder & Builder,FName OldName,FName InNewName) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677469)

<a id="sym-679328"></a>

## UMetasoundEditorGraphOutput::GetClassType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 409 · function

```
EMetasoundFrontendClassType UMetasoundEditorGraphOutput::GetClassType() const
```

AST · строки 409–409

```
409 Возвращает EMetasoundFrontendClassType::Output
```

<a id="sym-679329"></a>

## UMetasoundEditorGraphOutput::GetSectionID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 410 · prototype

```
UE_API Metasound::Editor::ENodeSection UMetasoundEditorGraphOutput::GetSectionID() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677467)

<a id="sym-679330"></a>

## UMetasoundEditorGraphVariable::InitMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 422 · prototype

```
UE_API void UMetasoundEditorGraphVariable::InitMember(FName InDataType,const FMetasoundFrontendLiteral & InDefaultLiteral,FGuid InVariableID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677470)

<a id="sym-679331"></a>

## UMetasoundEditorGraphVariable::GetSectionID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 425 · prototype

```
UE_API Metasound::Editor::ENodeSection UMetasoundEditorGraphVariable::GetSectionID() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677478)

Комментарий исходника

```
~Begin UMetasoundEditorGraphMember interface
```

<a id="sym-679332"></a>

## UMetasoundEditorGraphVariable::SetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 426 · prototype

```
UE_API void UMetasoundEditorGraphVariable::SetDataType(FName InNewType,bool bPostTransaction=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677486)

<a id="sym-679333"></a>

## UMetasoundEditorGraphVariable::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 428 · prototype

```
UE_API FText UMetasoundEditorGraphVariable::GetDescription() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677479)

<a id="sym-679334"></a>

## UMetasoundEditorGraphVariable::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 429 · prototype

```
UE_API void UMetasoundEditorGraphVariable::SetDescription(const FText & InDescription,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677480)

<a id="sym-679335"></a>

## UMetasoundEditorGraphVariable::GetMemberID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 431 · prototype

```
UE_API FGuid UMetasoundEditorGraphVariable::GetMemberID() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677476)

<a id="sym-679336"></a>

## UMetasoundEditorGraphVariable::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 432 · prototype

```
UE_API bool UMetasoundEditorGraphVariable::CanRename(const FText & InNewName,FText & OutError) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677482)

<a id="sym-679337"></a>

## UMetasoundEditorGraphVariable::SetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 433 · prototype

```
UE_API void UMetasoundEditorGraphVariable::SetMemberName(const FName & InNewName,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677475)

<a id="sym-679338"></a>

## UMetasoundEditorGraphVariable::GetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 434 · prototype

```
UE_API FName UMetasoundEditorGraphVariable::GetMemberName() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677477)

<a id="sym-679339"></a>

## UMetasoundEditorGraphVariable::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 436 · prototype

```
UE_API FText UMetasoundEditorGraphVariable::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677484)

<a id="sym-679340"></a>

## UMetasoundEditorGraphVariable::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 437 · prototype

```
UE_API void UMetasoundEditorGraphVariable::SetDisplayName(const FText & InNewName,bool bPostTransaction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677485)

<a id="sym-679341"></a>

## UMetasoundEditorGraphVariable::ResetToClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 439 · prototype

```
UE_API void UMetasoundEditorGraphVariable::ResetToClassDefault()
```

[Разбор связанной реализации](symbols-0678.md#sym-677497)

<a id="sym-679342"></a>

## UMetasoundEditorGraphVariable::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 440 · prototype

```
UE_API bool UMetasoundEditorGraphVariable::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677498)

<a id="sym-679343"></a>

## UMetasoundEditorGraphVariable::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 441 · prototype

```
UE_API void UMetasoundEditorGraphVariable::CacheBreadcrumb()
```

[Разбор связанной реализации](symbols-0678.md#sym-677472)

<a id="sym-679344"></a>

## UMetasoundEditorGraphVariable::UpdateFrontendDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 442 · prototype

```
UE_API void UMetasoundEditorGraphVariable::UpdateFrontendDefaultLiteral(bool bPostTransaction,const FGuid * InPageID=nullptr,EMetaSoundLiteralChangeType InChangeType=EMetaSoundLiteralChangeType::Set)
```

[Разбор связанной реализации](symbols-0678.md#sym-677499)

<a id="sym-679345"></a>

## UMetasoundEditorGraphVariable::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 444 · prototype

```
UE_API TArray<UMetasoundEditorGraphMemberNode * > UMetasoundEditorGraphVariable::GetNodes() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677483)

<a id="sym-679346"></a>

## UMetasoundEditorGraphVariable::GetGraphMemberLabel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 446 · prototype

```
UE_API const FText & UMetasoundEditorGraphVariable::GetGraphMemberLabel() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677471)

<a id="sym-679347"></a>

## UMetasoundEditorGraphVariable::GetVariableID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 449 · prototype

```
UE_API const FGuid & UMetasoundEditorGraphVariable::GetVariableID() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677495)

<a id="sym-679348"></a>

## UMetasoundEditorGraphVariable::GetFrontendVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 450 · prototype

```
UE_API const FMetasoundFrontendVariable * UMetasoundEditorGraphVariable::GetFrontendVariable() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677496)

<a id="sym-679349"></a>

## UMetasoundEditorGraphVariable::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 453 · function

```
const FMetasoundEditorGraphVariableBreadcrumb & UMetasoundEditorGraphVariable::GetBreadcrumb() const
```

Границы Ctags · строки 453–453

```
453 Возвращает Breadcrumb
```

<a id="sym-679350"></a>

## UMetasoundEditorGraphVariable::GetVariableHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 456 · prototype

```
UE_API Metasound::Frontend::FVariableHandle UMetasoundEditorGraphVariable::GetVariableHandle()
```

[Разбор связанной реализации](symbols-0678.md#sym-677473)

<a id="sym-679351"></a>

## UMetasoundEditorGraphVariable::GetConstVariableHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 458 · prototype

```
UE_API Metasound::Frontend::FConstVariableHandle UMetasoundEditorGraphVariable::GetConstVariableHandle() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677474)

<a id="sym-679352"></a>

## UMetasoundEditorGraphVariable::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 460 · prototype

```
UE_API bool UMetasoundEditorGraphVariable::CanRename() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677481)

<a id="sym-679353"></a>

## UMetasoundEditorGraphVariable::GetVariableNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 483 · prototype

```
UE_API FVariableEditorNodes UMetasoundEditorGraphVariable::GetVariableNodes() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677487)

<a id="sym-679354"></a>

## UMetasoundEditorGraphVariable::GetVariableNodeLocations

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 484 · prototype

```
UE_API FVariableNodeLocations UMetasoundEditorGraphVariable::GetVariableNodeLocations() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677491)

<a id="sym-679355"></a>

## UMetasoundEditorGraphVariable::AddVariableNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 485 · prototype

```
UE_API void UMetasoundEditorGraphVariable::AddVariableNodes(UObject & InMetaSound,const FVariableNodeLocations & InNodeLocs)
```

[Разбор связанной реализации](symbols-0678.md#sym-677493)

<a id="sym-679356"></a>

## UMetasoundEditorGraph::CreateInputNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 495 · prototype

```
UE_API UMetasoundEditorGraphInputNode * UMetasoundEditorGraph::CreateInputNode(Metasound::Frontend::FNodeHandle InNodeHandle,bool bInSelectNewNode)
```

[Разбор связанной реализации](symbols-0678.md#sym-677501)

<a id="sym-679357"></a>

## UMetasoundEditorGraph::GetDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 498 · prototype

```
UE_API Metasound::Frontend::FDocumentHandle UMetasoundEditorGraph::GetDocumentHandle()
```

[Разбор связанной реализации](symbols-0678.md#sym-677502)

<a id="sym-679358"></a>

## UMetasoundEditorGraph::GetDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 500 · prototype

```
UE_API Metasound::Frontend::FConstDocumentHandle UMetasoundEditorGraph::GetDocumentHandle() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677503)

<a id="sym-679359"></a>

## UMetasoundEditorGraph::GetGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 503 · prototype

```
UE_API Metasound::Frontend::FGraphHandle UMetasoundEditorGraph::GetGraphHandle()
```

[Разбор связанной реализации](symbols-0678.md#sym-677504)

<a id="sym-679360"></a>

## UMetasoundEditorGraph::GetGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 505 · prototype

```
UE_API Metasound::Frontend::FConstGraphHandle UMetasoundEditorGraph::GetGraphHandle() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677505)

<a id="sym-679361"></a>

## UMetasoundEditorGraph::PreSave

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 507 · prototype

```
UE_API void UMetasoundEditorGraph::PreSave(FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-0678.md#sym-677506)

<a id="sym-679362"></a>

## UMetasoundEditorGraph::GetBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 509 · prototype

```
UE_API UMetaSoundBuilderBase & UMetasoundEditorGraph::GetBuilderChecked() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677507)

<a id="sym-679363"></a>

## UMetasoundEditorGraph::GetMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 510 · prototype

```
UE_API UObject * UMetasoundEditorGraph::GetMetasound() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677508)

<a id="sym-679364"></a>

## UMetasoundEditorGraph::GetMetasoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 511 · prototype

```
UE_API UObject & UMetasoundEditorGraph::GetMetasoundChecked() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677509)

<a id="sym-679365"></a>

## UMetasoundEditorGraph::IterateInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 513 · prototype

```
UE_API void UMetasoundEditorGraph::IterateInputs(TFunctionRef<void (UMetasoundEditorGraphInput &)> InFunction) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677541)

<a id="sym-679366"></a>

## UMetasoundEditorGraph::IterateOutputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 514 · prototype

```
UE_API void UMetasoundEditorGraph::IterateOutputs(TFunctionRef<void (UMetasoundEditorGraphOutput &)> InFunction) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677542)

<a id="sym-679367"></a>

## UMetasoundEditorGraph::IterateVariables

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 515 · prototype

```
UE_API void UMetasoundEditorGraph::IterateVariables(TFunctionRef<void (UMetasoundEditorGraphVariable &)> InFunction) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677543)

<a id="sym-679368"></a>

## UMetasoundEditorGraph::IterateMembers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 516 · prototype

```
UE_API void UMetasoundEditorGraph::IterateMembers(TFunctionRef<void (UMetasoundEditorGraphMember &)> InFunction) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677544)

<a id="sym-679369"></a>

## UMetasoundEditorGraph::ContainsInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 518 · prototype

```
UE_API bool UMetasoundEditorGraph::ContainsInput(const UMetasoundEditorGraphInput & InInput) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677532)

<a id="sym-679370"></a>

## UMetasoundEditorGraph::ContainsOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 519 · prototype

```
UE_API bool UMetasoundEditorGraph::ContainsOutput(const UMetasoundEditorGraphOutput & InOutput) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677533)

<a id="sym-679371"></a>

## UMetasoundEditorGraph::ContainsVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 520 · prototype

```
UE_API bool UMetasoundEditorGraph::ContainsVariable(const UMetasoundEditorGraphVariable & InVariable) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677534)

<a id="sym-679372"></a>

## UMetasoundEditorGraph::SetPreviewID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 522 · prototype

```
UE_API void UMetasoundEditorGraph::SetPreviewID(uint32 InPreviewID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677538)

<a id="sym-679373"></a>

## UMetasoundEditorGraph::IsPreviewing

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 523 · prototype

```
UE_API bool UMetasoundEditorGraph::IsPreviewing() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677539)

<a id="sym-679374"></a>

## UMetasoundEditorGraph::IsEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 524 · prototype

```
UE_API bool UMetasoundEditorGraph::IsEditable() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677540)

<a id="sym-679375"></a>

## UMetasoundEditorGraph::RegisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 527 · prototype

```
UE_API void UMetasoundEditorGraph::RegisterGraphWithFrontend(Metasound::Frontend::FMetaSoundAssetRegistrationOptions * RegOptions=nullptr)
```

[Разбор связанной реализации](symbols-0678.md#sym-677510)

Комментарий исходника

```
UMetasoundEditorGraphBase Implementation
```

<a id="sym-679376"></a>

## UMetasoundEditorGraph::MigrateEditorDocumentData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 528 · prototype

```
UE_API void UMetasoundEditorGraph::MigrateEditorDocumentData(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

[Разбор связанной реализации](symbols-0678.md#sym-677535)

<a id="sym-679377"></a>

## UMetasoundEditorGraph::ValidateInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 531 · prototype

```
UE_API void UMetasoundEditorGraph::ValidateInternal(Metasound::Editor::FGraphValidationResults & OutResults)
```

[Разбор связанной реализации](symbols-0678.md#sym-677545)

<a id="sym-679378"></a>

## UMetasoundEditorGraph::FindInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 553 · prototype

```
UE_API UMetasoundEditorGraphInput * UMetasoundEditorGraph::FindInput(FGuid InNodeID) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677511)

<a id="sym-679379"></a>

## UMetasoundEditorGraph::FindInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 554 · prototype

```
UE_API UMetasoundEditorGraphInput * UMetasoundEditorGraph::FindInput(FName InName) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677513)

<a id="sym-679380"></a>

## UMetasoundEditorGraph::FindOrAddInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 555 · prototype

```
UE_API UMetasoundEditorGraphInput * UMetasoundEditorGraph::FindOrAddInput(const FGuid & InNodeID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677515)

<a id="sym-679381"></a>

## UMetasoundEditorGraph::FindOrAddInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 558 · prototype

```
UE_API UMetasoundEditorGraphInput * UMetasoundEditorGraph::FindOrAddInput(Metasound::Frontend::FConstNodeHandle InNodeHandle)
```

[Разбор связанной реализации](symbols-0678.md#sym-677516)

<a id="sym-679382"></a>

## UMetasoundEditorGraph::FindOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 560 · prototype

```
UE_API UMetasoundEditorGraphOutput * UMetasoundEditorGraph::FindOutput(FGuid InNodeID) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677518)

<a id="sym-679383"></a>

## UMetasoundEditorGraph::FindOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 561 · prototype

```
UE_API UMetasoundEditorGraphOutput * UMetasoundEditorGraph::FindOutput(FName InName) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677520)

<a id="sym-679384"></a>

## UMetasoundEditorGraph::FindOrAddOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 562 · prototype

```
UE_API UMetasoundEditorGraphOutput * UMetasoundEditorGraph::FindOrAddOutput(const FGuid & InNodeID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677522)

<a id="sym-679385"></a>

## UMetasoundEditorGraph::FindOrAddOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 565 · prototype

```
UE_API UMetasoundEditorGraphOutput * UMetasoundEditorGraph::FindOrAddOutput(Metasound::Frontend::FConstNodeHandle InNodeHandle)
```

[Разбор связанной реализации](symbols-0678.md#sym-677523)

<a id="sym-679386"></a>

## UMetasoundEditorGraph::FindVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 567 · prototype

```
UE_API UMetasoundEditorGraphVariable * UMetasoundEditorGraph::FindVariable(const FGuid & InVariableID) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677525)

<a id="sym-679387"></a>

## UMetasoundEditorGraph::FindOrAddVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 568 · prototype

```
UE_API UMetasoundEditorGraphVariable * UMetasoundEditorGraph::FindOrAddVariable(FName VariableName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677527)

<a id="sym-679388"></a>

## UMetasoundEditorGraph::FindOrAddVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 571 · prototype

```
UE_API UMetasoundEditorGraphVariable * UMetasoundEditorGraph::FindOrAddVariable(const Metasound::Frontend::FConstVariableHandle & InVariableHandle)
```

[Разбор связанной реализации](symbols-0678.md#sym-677528)

<a id="sym-679389"></a>

## UMetasoundEditorGraph::FindMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 573 · prototype

```
UE_API UMetasoundEditorGraphMember * UMetasoundEditorGraph::FindMember(FGuid InMemberID) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677529)

<a id="sym-679390"></a>

## UMetasoundEditorGraph::FindAdjacentMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 574 · prototype

```
UE_API UMetasoundEditorGraphMember * UMetasoundEditorGraph::FindAdjacentMember(const UMetasoundEditorGraphMember & InMember)
```

[Разбор связанной реализации](symbols-0678.md#sym-677530)

<a id="sym-679391"></a>

## UMetasoundEditorGraph::FindAdjacentMemberFromSorted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 584 · function

```
TObjectPtr<T> UMetasoundEditorGraph::FindAdjacentMemberFromSorted(const TArray<TObjectPtr<T>> & InMembers,TFunction<bool (const TObjectPtr<UMetasoundEditorGraphMember> &)> InPredicate)
```

AST · строки 584–606

```
586 Объявляет — auto SortMembers = [](const UMetasoundEditorGraphMember& InFirstMember, const UMetasoundEditorGraphMember& InSecondMember) { return InFirstMember.GetMemberName().ToString() < InSecondMember.GetMemberName().ToString(); };
591 Объявляет — TArray<TObjectPtr<T>> MembersCopy = InMembers;
592 Вызывает MembersCopy.Sort(SortMembers)
594 Объявляет — int32 IndexInArray = MembersCopy.IndexOfByPredicate(InPredicate);
596 Если (IndexInArray < (InMembers.Num() - 1))
598   Возвращает MembersCopy[IndexInArray + 1]
600 Иначе
600   Если (IndexInArray > 0)
602     Возвращает MembersCopy[IndexInArray - 1]
605 Возвращает nullptr
```

<a id="sym-679392"></a>

## UMetasoundEditorGraph::FindAdjacentMemberFromSorted::__anon11d5af5b0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 587 · function

```
UMetasoundEditorGraph::FindAdjacentMemberFromSorted::__anon11d5af5b0102(const UMetasoundEditorGraphMember& InFirstMember, const UMetasoundEditorGraphMember& InSecondMember)
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — []
588 Возвращает InFirstMember.GetMemberName().ToString() < InSecondMember.GetMemberName().ToString()
```

<a id="sym-679393"></a>

## UMetasoundEditorGraph::RemoveMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 610 · function

```
bool UMetasoundEditorGraph::RemoveMember(UMetasoundEditorGraphMember & InGraphMember)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 610–610

```
610 Возвращает false
```

<a id="sym-679394"></a>

## UMetasoundEditorGraph::RemoveMemberNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 613 · function

```
bool UMetasoundEditorGraph::RemoveMemberNodes(UMetasoundEditorGraphMember & InGraphMember)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 613–613

```
613 Возвращает false
```

<a id="sym-679395"></a>

## UMetasoundEditorGraph::RemoveFrontendMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraph.h, строка 616 · function

```
bool UMetasoundEditorGraph::RemoveFrontendMember(UMetasoundEditorGraphMember & InGraphMember)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 616–616

```
616 Возвращает false
```

<a id="sym-679396"></a>

## UMetasoundEditorGraphCommentNode::ConvertToFrontendComment

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 34 · prototype

```
void UMetasoundEditorGraphCommentNode::ConvertToFrontendComment(const UEdGraphNode_Comment & InEdNode,FMetaSoundFrontendGraphComment & OutComment)
```

[Разбор связанной реализации](symbols-0678.md#sym-677695)

Комментарий исходника

```
Convenience function to convert underlying ed-graph properties to a frontend graph comment
```

<a id="sym-679397"></a>

## UMetasoundEditorGraphCommentNode::ConvertFromFrontendComment

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 37 · prototype

```
void UMetasoundEditorGraphCommentNode::ConvertFromFrontendComment(const FMetaSoundFrontendGraphComment & InComment,UEdGraphNode_Comment & OutEdNode)
```

[Разбор связанной реализации](symbols-0678.md#sym-677696)

Комментарий исходника

```
Convenience function to convert underlying ed-graph properties from a frontend graph comment
```

<a id="sym-679398"></a>

## UMetasoundEditorGraphCommentNode::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 40 · prototype

```
void UMetasoundEditorGraphCommentNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0678.md#sym-677697)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-679399"></a>

## UMetasoundEditorGraphCommentNode::CanUserDeleteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 44 · prototype

```
bool UMetasoundEditorGraphCommentNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677694)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-679400"></a>

## UMetasoundEditorGraphCommentNode::OnRenameNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 45 · prototype

```
void UMetasoundEditorGraphCommentNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677705)

<a id="sym-679401"></a>

## UMetasoundEditorGraphCommentNode::ResizeNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 46 · prototype

```
void UMetasoundEditorGraphCommentNode::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-0678.md#sym-677698)

<a id="sym-679402"></a>

## UMetasoundEditorGraphCommentNode::SetBounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 50 · prototype

```
void UMetasoundEditorGraphCommentNode::SetBounds(const class FSlateRect & Rect)
```

[Разбор связанной реализации](symbols-0678.md#sym-677703)

Комментарий исходника

```
Set the Bounds for the comment node
```

<a id="sym-679403"></a>

## UMetasoundEditorGraphCommentNode::GetBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 52 · prototype

```
UMetaSoundBuilderBase & UMetasoundEditorGraphCommentNode::GetBuilderChecked() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677699)

<a id="sym-679404"></a>

## UMetasoundEditorGraphCommentNode::GetCommentID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 55 · prototype

```
FGuid UMetasoundEditorGraphCommentNode::GetCommentID() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677700)

Комментарий исходника

```
Get/Set frontend comment ID
```

<a id="sym-679405"></a>

## UMetasoundEditorGraphCommentNode::SetCommentID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 56 · prototype

```
void UMetasoundEditorGraphCommentNode::SetCommentID(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0678.md#sym-677704)

<a id="sym-679406"></a>

## UMetasoundEditorGraphCommentNode::GetMetasoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 59 · prototype

```
UObject & UMetasoundEditorGraphCommentNode::GetMetasoundChecked() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677701)

Комментарий исходника

```
Get this node's MetaSound
```

<a id="sym-679407"></a>

## UMetasoundEditorGraphCommentNode::RemoveFromDocument

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 61 · prototype

```
bool UMetasoundEditorGraphCommentNode::RemoveFromDocument() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677702)

<a id="sym-679408"></a>

## UMetasoundEditorGraphCommentNode::UpdateFrontendNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 64 · prototype

```
void UMetasoundEditorGraphCommentNode::UpdateFrontendNodeLocation()
```

[Разбор связанной реализации](symbols-0678.md#sym-677706)

Комментарий исходника

```
Update the frontend location with this editor node location
```

<a id="sym-679409"></a>

## UMetasoundEditorGraphCommentNode::GetAssetChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphCommentNode.h, строка 67 · prototype

```
FMetasoundAssetBase & UMetasoundEditorGraphCommentNode::GetAssetChecked()
```

[Разбор связанной реализации](symbols-0678.md#sym-677693)

<a id="sym-679410"></a>

## UMetasoundEditorGraphInputNode::~UMetasoundEditorGraphInputNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 28 · prototype

```
UMetasoundEditorGraphInputNode::~UMetasoundEditorGraphInputNode()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679411"></a>

## UMetasoundEditorGraphInputNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 37 · prototype

```
UE_API const FMetasoundEditorGraphVertexNodeBreadcrumb & UMetasoundEditorGraphInputNode::GetBreadcrumb() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677793)

<a id="sym-679412"></a>

## UMetasoundEditorGraphInputNode::CacheTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 39 · prototype

```
UE_API void UMetasoundEditorGraphInputNode::CacheTitle()
```

[Разбор связанной реализации](symbols-0678.md#sym-677792)

<a id="sym-679413"></a>

## UMetasoundEditorGraphInputNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 41 · prototype

```
UE_API void UMetasoundEditorGraphInputNode::CacheBreadcrumb()
```

[Разбор связанной реализации](symbols-0678.md#sym-677794)

<a id="sym-679414"></a>

## UMetasoundEditorGraphInputNode::GetMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 42 · prototype

```
UE_API UMetasoundEditorGraphMember * UMetasoundEditorGraphInputNode::GetMember() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677796)

<a id="sym-679415"></a>

## UMetasoundEditorGraphInputNode::ReconstructNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 43 · prototype

```
UE_API void UMetasoundEditorGraphInputNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0678.md#sym-677804)

<a id="sym-679416"></a>

## UMetasoundEditorGraphInputNode::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 45 · prototype

```
UE_API void UMetasoundEditorGraphInputNode::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677798)

<a id="sym-679417"></a>

## UMetasoundEditorGraphInputNode::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 46 · prototype

```
UE_API FMetasoundFrontendClassName UMetasoundEditorGraphInputNode::GetClassName() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677797)

<a id="sym-679418"></a>

## UMetasoundEditorGraphInputNode::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 48 · prototype

```
UE_API FText UMetasoundEditorGraphInputNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677799)

<a id="sym-679419"></a>

## UMetasoundEditorGraphInputNode::GetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 49 · prototype

```
UE_API FGuid UMetasoundEditorGraphInputNode::GetNodeID() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677800)

<a id="sym-679420"></a>

## UMetasoundEditorGraphInputNode::GetNodeTitleTextColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 50 · prototype

```
UE_API FLinearColor UMetasoundEditorGraphInputNode::GetNodeTitleTextColor() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677801)

<a id="sym-679421"></a>

## UMetasoundEditorGraphInputNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 51 · prototype

```
UE_API const FSlateBrush * UMetasoundEditorGraphInputNode::GetNodeTitleIconBrush() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677802)

<a id="sym-679422"></a>

## UMetasoundEditorGraphInputNode::GetPinHoverText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 52 · prototype

```
UE_API void UMetasoundEditorGraphInputNode::GetPinHoverText(const UEdGraphPin & Pin,FString & OutHoverText) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677803)

<a id="sym-679423"></a>

## UMetasoundEditorGraphInputNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 53 · prototype

```
UE_API void UMetasoundEditorGraphInputNode::Validate(const FMetaSoundFrontendDocumentBuilder & InBuilder,Metasound::Editor::FGraphNodeValidationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677805)

<a id="sym-679424"></a>

## UMetasoundEditorGraphInputNode::EnableInteractWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 54 · prototype

```
UE_API bool UMetasoundEditorGraphInputNode::EnableInteractWidgets() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677808)

<a id="sym-679425"></a>

## UMetasoundEditorGraphInputNode::GetTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphInputNode.h, строка 55 · prototype

```
UE_API FText UMetasoundEditorGraphInputNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677806)

<a id="sym-679426"></a>

## FMetasoundEditorMemberPageDefault::FMetasoundEditorMemberPageDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 40 · prototype

```
FMetasoundEditorMemberPageDefault::FMetasoundEditorMemberPageDefault()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679427"></a>

## FMetasoundEditorMemberPageDefault::FMetasoundEditorMemberPageDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 41 · function

```
FMetasoundEditorMemberPageDefault::FMetasoundEditorMemberPageDefault(const FGuid & InPageID)
```

AST · строки 41–44

```
42 Инициализирует — : PageID(InPageID)
43 Пустое тело функции.
```

<a id="sym-679428"></a>

## FMetasoundEditorMemberPageDefault::GetNewEntryID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 49 · prototype

```
const FGuid & FMetasoundEditorMemberPageDefault::GetNewEntryID()
```

[Разбор связанной реализации](symbols-0678.md#sym-677942)

Комментарий исходника

```
Unique ID used to determine if this default is a newly created and uninitialized member
of a given collection.  ID is transient per application cycle, so non-deterministic
between editor sessions.
```

<a id="sym-679429"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 63 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMetasoundBoolStateChangedEvent,bool,const FGuid &)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetasoundBoolStateChangedEvent,bool,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-679430"></a>

## FMetasoundEditorMemberPageDefaultBool::FMetasoundEditorMemberPageDefaultBool

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 81 · prototype

```
FMetasoundEditorMemberPageDefaultBool::FMetasoundEditorMemberPageDefaultBool()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679431"></a>

## FMetasoundEditorMemberPageDefaultBool::FMetasoundEditorMemberPageDefaultBool

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 82 · function

```
FMetasoundEditorMemberPageDefaultBool::FMetasoundEditorMemberPageDefaultBool(const FGuid & InPageID)
```

AST · строки 82–85

```
83 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
84 Пустое тело функции.
```

<a id="sym-679432"></a>

## UMetasoundEditorGraphMemberDefaultBool::~UMetasoundEditorGraphMemberDefaultBool

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 102 · prototype

```
UMetasoundEditorGraphMemberDefaultBool::~UMetasoundEditorGraphMemberDefaultBool()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679433"></a>

## UMetasoundEditorGraphMemberDefaultBool::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 110 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultBool::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677837)

<a id="sym-679434"></a>

## UMetasoundEditorGraphMemberDefaultBool::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 111 · prototype

```
void UMetasoundEditorGraphMemberDefaultBool::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677838)

<a id="sym-679435"></a>

## UMetasoundEditorGraphMemberDefaultBool::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 112 · prototype

```
void UMetasoundEditorGraphMemberDefaultBool::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677839)

<a id="sym-679436"></a>

## UMetasoundEditorGraphMemberDefaultBool::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 113 · prototype

```
bool UMetasoundEditorGraphMemberDefaultBool::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677841)

<a id="sym-679437"></a>

## UMetasoundEditorGraphMemberDefaultBool::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 114 · prototype

```
void UMetasoundEditorGraphMemberDefaultBool::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677842)

<a id="sym-679438"></a>

## UMetasoundEditorGraphMemberDefaultBool::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 115 · prototype

```
void UMetasoundEditorGraphMemberDefaultBool::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677844)

<a id="sym-679439"></a>

## UMetasoundEditorGraphMemberDefaultBool::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 116 · prototype

```
bool UMetasoundEditorGraphMemberDefaultBool::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677847)

<a id="sym-679440"></a>

## UMetasoundEditorGraphMemberDefaultBool::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 117 · prototype

```
bool UMetasoundEditorGraphMemberDefaultBool::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677850)

<a id="sym-679441"></a>

## UMetasoundEditorGraphMemberDefaultBool::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 118 · prototype

```
void UMetasoundEditorGraphMemberDefaultBool::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677852)

<a id="sym-679442"></a>

## UMetasoundEditorGraphMemberDefaultBool::SetDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 121 · function

```
void UMetasoundEditorGraphMemberDefaultBool::SetDefault(const bool InDefault)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-679443"></a>

## UMetasoundEditorGraphMemberDefaultBool::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 126 · prototype

```
void UMetasoundEditorGraphMemberDefaultBool::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677843)

<a id="sym-679444"></a>

## UMetasoundEditorGraphMemberDefaultBool::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 127 · prototype

```
void UMetasoundEditorGraphMemberDefaultBool::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677846)

<a id="sym-679445"></a>

## FMetasoundEditorMemberPageDefaultBoolArray::FMetasoundEditorMemberPageDefaultBoolArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 136 · prototype

```
FMetasoundEditorMemberPageDefaultBoolArray::FMetasoundEditorMemberPageDefaultBoolArray()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679446"></a>

## FMetasoundEditorMemberPageDefaultBoolArray::FMetasoundEditorMemberPageDefaultBoolArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 137 · function

```
FMetasoundEditorMemberPageDefaultBoolArray::FMetasoundEditorMemberPageDefaultBoolArray(const FGuid & InPageID)
```

AST · строки 137–140

```
138 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
139 Пустое тело функции.
```

<a id="sym-679447"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::~UMetasoundEditorGraphMemberDefaultBoolArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 157 · prototype

```
UMetasoundEditorGraphMemberDefaultBoolArray::~UMetasoundEditorGraphMemberDefaultBoolArray()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679448"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 162 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultBoolArray::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677853)

<a id="sym-679449"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 163 · prototype

```
void UMetasoundEditorGraphMemberDefaultBoolArray::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677854)

<a id="sym-679450"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 164 · prototype

```
void UMetasoundEditorGraphMemberDefaultBoolArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677855)

<a id="sym-679451"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 165 · prototype

```
bool UMetasoundEditorGraphMemberDefaultBoolArray::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677858)

<a id="sym-679452"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 166 · prototype

```
void UMetasoundEditorGraphMemberDefaultBoolArray::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677859)

<a id="sym-679453"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 167 · prototype

```
void UMetasoundEditorGraphMemberDefaultBoolArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677861)

<a id="sym-679454"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 168 · prototype

```
bool UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677865)

<a id="sym-679455"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 169 · prototype

```
bool UMetasoundEditorGraphMemberDefaultBoolArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677870)

<a id="sym-679456"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 170 · prototype

```
void UMetasoundEditorGraphMemberDefaultBoolArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677873)

<a id="sym-679457"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 173 · prototype

```
void UMetasoundEditorGraphMemberDefaultBoolArray::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677860)

<a id="sym-679458"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 174 · prototype

```
void UMetasoundEditorGraphMemberDefaultBoolArray::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677864)

<a id="sym-679459"></a>

## FMetasoundEditorMemberPageDefaultInt::FMetasoundEditorMemberPageDefaultInt

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 194 · prototype

```
FMetasoundEditorMemberPageDefaultInt::FMetasoundEditorMemberPageDefaultInt()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679460"></a>

## FMetasoundEditorMemberPageDefaultInt::FMetasoundEditorMemberPageDefaultInt

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 195 · function

```
FMetasoundEditorMemberPageDefaultInt::FMetasoundEditorMemberPageDefaultInt(const FGuid & InPageID)
```

AST · строки 195–198

```
196 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
197 Пустое тело функции.
```

<a id="sym-679461"></a>

## UMetasoundEditorGraphMemberDefaultInt::~UMetasoundEditorGraphMemberDefaultInt

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 215 · prototype

```
UMetasoundEditorGraphMemberDefaultInt::~UMetasoundEditorGraphMemberDefaultInt()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679462"></a>

## UMetasoundEditorGraphMemberDefaultInt::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 220 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultInt::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677905)

<a id="sym-679463"></a>

## UMetasoundEditorGraphMemberDefaultInt::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 221 · prototype

```
void UMetasoundEditorGraphMemberDefaultInt::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677906)

<a id="sym-679464"></a>

## UMetasoundEditorGraphMemberDefaultInt::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 222 · prototype

```
void UMetasoundEditorGraphMemberDefaultInt::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677907)

<a id="sym-679465"></a>

## UMetasoundEditorGraphMemberDefaultInt::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 223 · prototype

```
bool UMetasoundEditorGraphMemberDefaultInt::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677909)

<a id="sym-679466"></a>

## UMetasoundEditorGraphMemberDefaultInt::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 224 · prototype

```
void UMetasoundEditorGraphMemberDefaultInt::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677910)

<a id="sym-679467"></a>

## UMetasoundEditorGraphMemberDefaultInt::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 225 · prototype

```
void UMetasoundEditorGraphMemberDefaultInt::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677912)

<a id="sym-679468"></a>

## UMetasoundEditorGraphMemberDefaultInt::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 226 · prototype

```
bool UMetasoundEditorGraphMemberDefaultInt::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677915)

<a id="sym-679469"></a>

## UMetasoundEditorGraphMemberDefaultInt::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 227 · prototype

```
bool UMetasoundEditorGraphMemberDefaultInt::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677918)

<a id="sym-679470"></a>

## UMetasoundEditorGraphMemberDefaultInt::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 228 · prototype

```
void UMetasoundEditorGraphMemberDefaultInt::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677920)

<a id="sym-679471"></a>

## UMetasoundEditorGraphMemberDefaultInt::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 231 · prototype

```
void UMetasoundEditorGraphMemberDefaultInt::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677911)

<a id="sym-679472"></a>

## UMetasoundEditorGraphMemberDefaultInt::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 232 · prototype

```
void UMetasoundEditorGraphMemberDefaultInt::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677914)

<a id="sym-679473"></a>

## FMetasoundEditorMemberPageDefaultIntArray::FMetasoundEditorMemberPageDefaultIntArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 241 · prototype

```
FMetasoundEditorMemberPageDefaultIntArray::FMetasoundEditorMemberPageDefaultIntArray()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679474"></a>

## FMetasoundEditorMemberPageDefaultIntArray::FMetasoundEditorMemberPageDefaultIntArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 242 · function

```
FMetasoundEditorMemberPageDefaultIntArray::FMetasoundEditorMemberPageDefaultIntArray(const FGuid & InPageID)
```

AST · строки 242–245

```
243 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
244 Пустое тело функции.
```

<a id="sym-679475"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::~UMetasoundEditorGraphMemberDefaultIntArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 262 · prototype

```
UMetasoundEditorGraphMemberDefaultIntArray::~UMetasoundEditorGraphMemberDefaultIntArray()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679476"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 267 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultIntArray::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677921)

<a id="sym-679477"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 268 · prototype

```
void UMetasoundEditorGraphMemberDefaultIntArray::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677922)

<a id="sym-679478"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 269 · prototype

```
void UMetasoundEditorGraphMemberDefaultIntArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677923)

<a id="sym-679479"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 270 · prototype

```
bool UMetasoundEditorGraphMemberDefaultIntArray::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677926)

<a id="sym-679480"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 271 · prototype

```
void UMetasoundEditorGraphMemberDefaultIntArray::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677927)

<a id="sym-679481"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 272 · prototype

```
void UMetasoundEditorGraphMemberDefaultIntArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677929)

<a id="sym-679482"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 273 · prototype

```
bool UMetasoundEditorGraphMemberDefaultIntArray::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677933)

<a id="sym-679483"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 274 · prototype

```
bool UMetasoundEditorGraphMemberDefaultIntArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677938)

<a id="sym-679484"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 275 · prototype

```
void UMetasoundEditorGraphMemberDefaultIntArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677941)

<a id="sym-679485"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 278 · prototype

```
void UMetasoundEditorGraphMemberDefaultIntArray::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677928)

<a id="sym-679486"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 279 · prototype

```
void UMetasoundEditorGraphMemberDefaultIntArray::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677932)

<a id="sym-679487"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 284 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMetasoundInputValueChangedEvent,FGuid,float)
```

Явное объявление · строки 284–284

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetasoundInputValueChangedEvent,FGuid,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-679488"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 285 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMetasoundRangeChangedEvent,FVector2D)
```

Явное объявление · строки 285–285

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetasoundRangeChangedEvent,FVector2D). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-679489"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 286 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMetasoundInputClampDefaultChangedEvent,bool)
```

Явное объявление · строки 286–286

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetasoundInputClampDefaultChangedEvent,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-679490"></a>

## FMetasoundEditorMemberPageDefaultFloat::FMetasoundEditorMemberPageDefaultFloat

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 303 · prototype

```
FMetasoundEditorMemberPageDefaultFloat::FMetasoundEditorMemberPageDefaultFloat()
```

Явное объявление · строки 303–303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679491"></a>

## FMetasoundEditorMemberPageDefaultFloat::FMetasoundEditorMemberPageDefaultFloat

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 304 · function

```
FMetasoundEditorMemberPageDefaultFloat::FMetasoundEditorMemberPageDefaultFloat(const FGuid & InPageID)
```

AST · строки 304–307

```
305 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
306 Пустое тело функции.
```

<a id="sym-679492"></a>

## UMetasoundEditorGraphMemberDefaultFloat::~UMetasoundEditorGraphMemberDefaultFloat

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 327 · prototype

```
UMetasoundEditorGraphMemberDefaultFloat::~UMetasoundEditorGraphMemberDefaultFloat()
```

Явное объявление · строки 327–327

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679493"></a>

## UMetasoundEditorGraphMemberDefaultFloat::ForceRefresh

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 364 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::ForceRefresh()
```

[Разбор связанной реализации](symbols-0678.md#sym-677880)

<a id="sym-679494"></a>

## UMetasoundEditorGraphMemberDefaultFloat::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 365 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultFloat::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677875)

<a id="sym-679495"></a>

## UMetasoundEditorGraphMemberDefaultFloat::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 366 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677876)

<a id="sym-679496"></a>

## UMetasoundEditorGraphMemberDefaultFloat::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 367 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::Initialize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677878)

<a id="sym-679497"></a>

## UMetasoundEditorGraphMemberDefaultFloat::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 368 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677879)

<a id="sym-679498"></a>

## UMetasoundEditorGraphMemberDefaultFloat::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 369 · prototype

```
bool UMetasoundEditorGraphMemberDefaultFloat::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677884)

<a id="sym-679499"></a>

## UMetasoundEditorGraphMemberDefaultFloat::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 370 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677885)

<a id="sym-679500"></a>

## UMetasoundEditorGraphMemberDefaultFloat::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 371 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677887)

<a id="sym-679501"></a>

## UMetasoundEditorGraphMemberDefaultFloat::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 372 · prototype

```
bool UMetasoundEditorGraphMemberDefaultFloat::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677889)

<a id="sym-679502"></a>

## UMetasoundEditorGraphMemberDefaultFloat::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 373 · prototype

```
bool UMetasoundEditorGraphMemberDefaultFloat::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677891)

<a id="sym-679503"></a>

## UMetasoundEditorGraphMemberDefaultFloat::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 374 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677881)

<a id="sym-679504"></a>

## UMetasoundEditorGraphMemberDefaultFloat::PostEditChangeChainProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 375 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0678.md#sym-677882)

<a id="sym-679505"></a>

## UMetasoundEditorGraphMemberDefaultFloat::MigrateProperties

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 378 · prototype

```
bool UMetasoundEditorGraphMemberDefaultFloat::MigrateProperties()
```

[Разбор связанной реализации](symbols-0678.md#sym-677877)

<a id="sym-679506"></a>

## UMetasoundEditorGraphMemberDefaultFloat::SetInitialRange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 382 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::SetInitialRange()
```

[Разбор связанной реализации](symbols-0678.md#sym-677890)

Комментарий исходника

```
Set Range to reasonable limit given current Default value
```

<a id="sym-679507"></a>

## UMetasoundEditorGraphMemberDefaultFloat::GetRange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 384 · prototype

```
FVector2D UMetasoundEditorGraphMemberDefaultFloat::GetRange() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677892)

<a id="sym-679508"></a>

## UMetasoundEditorGraphMemberDefaultFloat::SetRange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 385 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::SetRange(const FVector2D InRange)
```

[Разбор связанной реализации](symbols-0678.md#sym-677893)

<a id="sym-679509"></a>

## UMetasoundEditorGraphMemberDefaultFloat::ClampDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 388 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::ClampDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677874)

<a id="sym-679510"></a>

## UMetasoundEditorGraphMemberDefaultFloat::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 389 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677886)

<a id="sym-679511"></a>

## UMetasoundEditorGraphMemberDefaultFloat::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 390 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloat::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677888)

<a id="sym-679512"></a>

## FMetasoundEditorMemberPageDefaultFloatArray::FMetasoundEditorMemberPageDefaultFloatArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 399 · prototype

```
FMetasoundEditorMemberPageDefaultFloatArray::FMetasoundEditorMemberPageDefaultFloatArray()
```

Явное объявление · строки 399–399

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679513"></a>

## FMetasoundEditorMemberPageDefaultFloatArray::FMetasoundEditorMemberPageDefaultFloatArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 400 · function

```
FMetasoundEditorMemberPageDefaultFloatArray::FMetasoundEditorMemberPageDefaultFloatArray(const FGuid & InPageID)
```

AST · строки 400–403

```
401 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
402 Пустое тело функции.
```

<a id="sym-679514"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::~UMetasoundEditorGraphMemberDefaultFloatArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 420 · prototype

```
UMetasoundEditorGraphMemberDefaultFloatArray::~UMetasoundEditorGraphMemberDefaultFloatArray()
```

Явное объявление · строки 420–420

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679515"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 425 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultFloatArray::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677894)

<a id="sym-679516"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 426 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloatArray::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677895)

<a id="sym-679517"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 427 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloatArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677896)

<a id="sym-679518"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 428 · prototype

```
bool UMetasoundEditorGraphMemberDefaultFloatArray::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677897)

<a id="sym-679519"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 429 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloatArray::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677898)

<a id="sym-679520"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 430 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloatArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677900)

<a id="sym-679521"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 431 · prototype

```
bool UMetasoundEditorGraphMemberDefaultFloatArray::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677902)

<a id="sym-679522"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 432 · prototype

```
bool UMetasoundEditorGraphMemberDefaultFloatArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677903)

<a id="sym-679523"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 433 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloatArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677904)

<a id="sym-679524"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 436 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloatArray::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677899)

<a id="sym-679525"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 437 · prototype

```
void UMetasoundEditorGraphMemberDefaultFloatArray::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677901)

<a id="sym-679526"></a>

## FMetasoundEditorMemberPageDefaultString::FMetasoundEditorMemberPageDefaultString

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 446 · prototype

```
FMetasoundEditorMemberPageDefaultString::FMetasoundEditorMemberPageDefaultString()
```

Явное объявление · строки 446–446

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679527"></a>

## FMetasoundEditorMemberPageDefaultString::FMetasoundEditorMemberPageDefaultString

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 447 · function

```
FMetasoundEditorMemberPageDefaultString::FMetasoundEditorMemberPageDefaultString(const FGuid & InPageID)
```

AST · строки 447–450

```
448 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
449 Пустое тело функции.
```

<a id="sym-679528"></a>

## UMetasoundEditorGraphMemberDefaultString::~UMetasoundEditorGraphMemberDefaultString

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 463 · prototype

```
UMetasoundEditorGraphMemberDefaultString::~UMetasoundEditorGraphMemberDefaultString()
```

Явное объявление · строки 463–463

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679529"></a>

## UMetasoundEditorGraphMemberDefaultString::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 472 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultString::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677943)

<a id="sym-679530"></a>

## UMetasoundEditorGraphMemberDefaultString::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 473 · prototype

```
void UMetasoundEditorGraphMemberDefaultString::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677944)

<a id="sym-679531"></a>

## UMetasoundEditorGraphMemberDefaultString::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 474 · prototype

```
void UMetasoundEditorGraphMemberDefaultString::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677945)

<a id="sym-679532"></a>

## UMetasoundEditorGraphMemberDefaultString::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 475 · prototype

```
bool UMetasoundEditorGraphMemberDefaultString::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677947)

<a id="sym-679533"></a>

## UMetasoundEditorGraphMemberDefaultString::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 476 · prototype

```
void UMetasoundEditorGraphMemberDefaultString::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677948)

<a id="sym-679534"></a>

## UMetasoundEditorGraphMemberDefaultString::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 477 · prototype

```
void UMetasoundEditorGraphMemberDefaultString::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677950)

<a id="sym-679535"></a>

## UMetasoundEditorGraphMemberDefaultString::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 478 · prototype

```
bool UMetasoundEditorGraphMemberDefaultString::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677952)

<a id="sym-679536"></a>

## UMetasoundEditorGraphMemberDefaultString::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 479 · prototype

```
bool UMetasoundEditorGraphMemberDefaultString::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677953)

<a id="sym-679537"></a>

## UMetasoundEditorGraphMemberDefaultString::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 480 · prototype

```
void UMetasoundEditorGraphMemberDefaultString::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677946)

<a id="sym-679538"></a>

## UMetasoundEditorGraphMemberDefaultString::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 483 · prototype

```
void UMetasoundEditorGraphMemberDefaultString::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677949)

<a id="sym-679539"></a>

## UMetasoundEditorGraphMemberDefaultString::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 484 · prototype

```
void UMetasoundEditorGraphMemberDefaultString::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677951)

<a id="sym-679540"></a>

## FMetasoundEditorMemberPageDefaultStringArray::FMetasoundEditorMemberPageDefaultStringArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 493 · prototype

```
FMetasoundEditorMemberPageDefaultStringArray::FMetasoundEditorMemberPageDefaultStringArray()
```

Явное объявление · строки 493–493

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679541"></a>

## FMetasoundEditorMemberPageDefaultStringArray::FMetasoundEditorMemberPageDefaultStringArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 494 · function

```
FMetasoundEditorMemberPageDefaultStringArray::FMetasoundEditorMemberPageDefaultStringArray(const FGuid & InPageID)
```

AST · строки 494–497

```
495 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
496 Пустое тело функции.
```

<a id="sym-679542"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::~UMetasoundEditorGraphMemberDefaultStringArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 514 · prototype

```
UMetasoundEditorGraphMemberDefaultStringArray::~UMetasoundEditorGraphMemberDefaultStringArray()
```

Явное объявление · строки 514–514

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679543"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 519 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultStringArray::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677954)

<a id="sym-679544"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 520 · prototype

```
void UMetasoundEditorGraphMemberDefaultStringArray::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677955)

<a id="sym-679545"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 521 · prototype

```
void UMetasoundEditorGraphMemberDefaultStringArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677956)

<a id="sym-679546"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 522 · prototype

```
bool UMetasoundEditorGraphMemberDefaultStringArray::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677957)

<a id="sym-679547"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 523 · prototype

```
void UMetasoundEditorGraphMemberDefaultStringArray::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677958)

<a id="sym-679548"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 524 · prototype

```
void UMetasoundEditorGraphMemberDefaultStringArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677960)

<a id="sym-679549"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 525 · prototype

```
bool UMetasoundEditorGraphMemberDefaultStringArray::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677962)

<a id="sym-679550"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 526 · prototype

```
bool UMetasoundEditorGraphMemberDefaultStringArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677963)

<a id="sym-679551"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 527 · prototype

```
void UMetasoundEditorGraphMemberDefaultStringArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677964)

<a id="sym-679552"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 530 · prototype

```
void UMetasoundEditorGraphMemberDefaultStringArray::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677959)

<a id="sym-679553"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 531 · prototype

```
void UMetasoundEditorGraphMemberDefaultStringArray::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677961)

<a id="sym-679554"></a>

## FMetasoundEditorMemberPageDefaultObjectRef::FMetasoundEditorMemberPageDefaultObjectRef

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 549 · prototype

```
FMetasoundEditorMemberPageDefaultObjectRef::FMetasoundEditorMemberPageDefaultObjectRef()
```

Явное объявление · строки 549–549

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679555"></a>

## FMetasoundEditorMemberPageDefaultObjectRef::FMetasoundEditorMemberPageDefaultObjectRef

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 550 · function

```
FMetasoundEditorMemberPageDefaultObjectRef::FMetasoundEditorMemberPageDefaultObjectRef(const FGuid & InPageID)
```

AST · строки 550–553

```
551 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
552 Пустое тело функции.
```

<a id="sym-679556"></a>

## UMetasoundEditorGraphMemberDefaultObject::~UMetasoundEditorGraphMemberDefaultObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 565 · prototype

```
UMetasoundEditorGraphMemberDefaultObject::~UMetasoundEditorGraphMemberDefaultObject()
```

Явное объявление · строки 565–565

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679557"></a>

## UMetasoundEditorGraphMemberDefaultObject::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 573 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultObject::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677965)

<a id="sym-679558"></a>

## UMetasoundEditorGraphMemberDefaultObject::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 574 · prototype

```
void UMetasoundEditorGraphMemberDefaultObject::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677966)

<a id="sym-679559"></a>

## UMetasoundEditorGraphMemberDefaultObject::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 575 · prototype

```
void UMetasoundEditorGraphMemberDefaultObject::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677967)

<a id="sym-679560"></a>

## UMetasoundEditorGraphMemberDefaultObject::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 576 · prototype

```
bool UMetasoundEditorGraphMemberDefaultObject::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677969)

<a id="sym-679561"></a>

## UMetasoundEditorGraphMemberDefaultObject::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 577 · prototype

```
void UMetasoundEditorGraphMemberDefaultObject::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677970)

<a id="sym-679562"></a>

## UMetasoundEditorGraphMemberDefaultObject::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 578 · prototype

```
void UMetasoundEditorGraphMemberDefaultObject::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677972)

<a id="sym-679563"></a>

## UMetasoundEditorGraphMemberDefaultObject::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 579 · prototype

```
bool UMetasoundEditorGraphMemberDefaultObject::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677975)

<a id="sym-679564"></a>

## UMetasoundEditorGraphMemberDefaultObject::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 580 · prototype

```
bool UMetasoundEditorGraphMemberDefaultObject::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677978)

<a id="sym-679565"></a>

## UMetasoundEditorGraphMemberDefaultObject::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 581 · prototype

```
void UMetasoundEditorGraphMemberDefaultObject::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677980)

<a id="sym-679566"></a>

## UMetasoundEditorGraphMemberDefaultObject::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 584 · prototype

```
void UMetasoundEditorGraphMemberDefaultObject::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677971)

<a id="sym-679567"></a>

## UMetasoundEditorGraphMemberDefaultObject::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 585 · prototype

```
void UMetasoundEditorGraphMemberDefaultObject::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677974)

<a id="sym-679568"></a>

## FMetasoundEditorMemberPageDefaultObjectArray::FMetasoundEditorMemberPageDefaultObjectArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 593 · prototype

```
FMetasoundEditorMemberPageDefaultObjectArray::FMetasoundEditorMemberPageDefaultObjectArray()
```

Явное объявление · строки 593–593

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679569"></a>

## FMetasoundEditorMemberPageDefaultObjectArray::FMetasoundEditorMemberPageDefaultObjectArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 594 · function

```
FMetasoundEditorMemberPageDefaultObjectArray::FMetasoundEditorMemberPageDefaultObjectArray(const FGuid & InPageID)
```

AST · строки 594–597

```
595 Инициализирует — : FMetasoundEditorMemberPageDefault(InPageID)
596 Пустое тело функции.
```

<a id="sym-679570"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::~UMetasoundEditorGraphMemberDefaultObjectArray

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 612 · prototype

```
UMetasoundEditorGraphMemberDefaultObjectArray::~UMetasoundEditorGraphMemberDefaultObjectArray()
```

Явное объявление · строки 612–612

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679571"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 617 · prototype

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultObjectArray::GetLiteralType() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677981)

<a id="sym-679572"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 618 · prototype

```
void UMetasoundEditorGraphMemberDefaultObjectArray::InitDefault(const FGuid & InPageID=Metasound::Frontend::DefaultPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677982)

<a id="sym-679573"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 619 · prototype

```
void UMetasoundEditorGraphMemberDefaultObjectArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677983)

<a id="sym-679574"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 620 · prototype

```
bool UMetasoundEditorGraphMemberDefaultObjectArray::RemoveDefault(const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677986)

<a id="sym-679575"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 621 · prototype

```
void UMetasoundEditorGraphMemberDefaultObjectArray::ResetDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677987)

<a id="sym-679576"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 622 · prototype

```
void UMetasoundEditorGraphMemberDefaultObjectArray::ResolvePageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677988)

<a id="sym-679577"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 623 · prototype

```
void UMetasoundEditorGraphMemberDefaultObjectArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677989)

<a id="sym-679578"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 624 · prototype

```
void UMetasoundEditorGraphMemberDefaultObjectArray::SortPageDefaults()
```

[Разбор связанной реализации](symbols-0678.md#sym-677992)

<a id="sym-679579"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 625 · prototype

```
bool UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize()
```

[Разбор связанной реализации](symbols-0678.md#sym-677993)

<a id="sym-679580"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 626 · prototype

```
bool UMetasoundEditorGraphMemberDefaultObjectArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677998)

<a id="sym-679581"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphMemberDefaults.h, строка 627 · prototype

```
void UMetasoundEditorGraphMemberDefaultObjectArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678001)

<a id="sym-679582"></a>

## UMetasoundEditorGraphNode::CreateInputPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 104 · prototype

```
void UMetasoundEditorGraphNode::CreateInputPin()
```

[Разбор связанной реализации](symbols-0679.md#sym-678010)

Комментарий исходника

```
Create a new input pin for this node
```

<a id="sym-679583"></a>

## UMetasoundEditorGraphNode::EstimateNodeWidth

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 107 · prototype

```
int32 UMetasoundEditorGraphNode::EstimateNodeWidth() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678011)

Комментарий исходника

```
Estimate the width of this Node from the length of its title
```

<a id="sym-679584"></a>

## UMetasoundEditorGraphNode::IteratePins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 109 · prototype

```
void UMetasoundEditorGraphNode::IteratePins(TUniqueFunction<void (UEdGraphPin &,int32)> Func,EEdGraphPinDirection InPinDirection=EGPD_MAX)
```

[Разбор связанной реализации](symbols-0679.md#sym-678025)

<a id="sym-679585"></a>

## UMetasoundEditorGraphNode::AllocateDefaultPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 112 · prototype

```
void UMetasoundEditorGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0679.md#sym-678026)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-679586"></a>

## UMetasoundEditorGraphNode::AutowireNewNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 113 · prototype

```
void UMetasoundEditorGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0679.md#sym-678032)

<a id="sym-679587"></a>

## UMetasoundEditorGraphNode::CanCreateUnderSpecifiedSchema

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 114 · prototype

```
bool UMetasoundEditorGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678033)

<a id="sym-679588"></a>

## UMetasoundEditorGraphNode::CanUserDeleteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 115 · prototype

```
bool UMetasoundEditorGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678034)

<a id="sym-679589"></a>

## UMetasoundEditorGraphNode::GetNodeTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 116 · prototype

```
FText UMetasoundEditorGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678036)

<a id="sym-679590"></a>

## UMetasoundEditorGraphNode::GetPinHoverText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 117 · prototype

```
void UMetasoundEditorGraphNode::GetPinHoverText(const UEdGraphPin & Pin,FString & OutHoverText) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678037)

<a id="sym-679591"></a>

## UMetasoundEditorGraphNode::GetDocumentationExcerptName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 118 · prototype

```
FString UMetasoundEditorGraphNode::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678053)

<a id="sym-679592"></a>

## UMetasoundEditorGraphNode::GetDocumentationLink

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 119 · prototype

```
FString UMetasoundEditorGraphNode::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678035)

<a id="sym-679593"></a>

## UMetasoundEditorGraphNode::GetNodeContextMenuActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 120 · prototype

```
void UMetasoundEditorGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678049)

<a id="sym-679594"></a>

## UMetasoundEditorGraphNode::GetTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 121 · prototype

```
FText UMetasoundEditorGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678051)

<a id="sym-679595"></a>

## UMetasoundEditorGraphNode::PinDefaultValueChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 122 · prototype

```
void UMetasoundEditorGraphNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0679.md#sym-678038)

<a id="sym-679596"></a>

## UMetasoundEditorGraphNode::ReconstructNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 123 · prototype

```
void UMetasoundEditorGraphNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0679.md#sym-678031)

<a id="sym-679597"></a>

## UMetasoundEditorGraphNode::GetPinMetaData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 124 · prototype

```
FString UMetasoundEditorGraphNode::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-0679.md#sym-678041)

<a id="sym-679598"></a>

## UMetasoundEditorGraphNode::OnUpdateCommentText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 125 · prototype

```
void UMetasoundEditorGraphNode::OnUpdateCommentText(const FString & NewComment)
```

[Разбор связанной реализации](symbols-0679.md#sym-678042)

<a id="sym-679599"></a>

## UMetasoundEditorGraphNode::PreSave

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 129 · prototype

```
void UMetasoundEditorGraphNode::PreSave(FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-0679.md#sym-678043)

Комментарий исходника

```
UObject interface
```

<a id="sym-679600"></a>

## UMetasoundEditorGraphNode::PostLoad

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 131 · prototype

```
void UMetasoundEditorGraphNode::PostLoad()
```

[Разбор связанной реализации](symbols-0679.md#sym-678009)

<a id="sym-679601"></a>

## UMetasoundEditorGraphNode::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 132 · prototype

```
void UMetasoundEditorGraphNode::PostEditChangeProperty(struct FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0679.md#sym-678045)

<a id="sym-679602"></a>

## UMetasoundEditorGraphNode::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 133 · prototype

```
void UMetasoundEditorGraphNode::PostEditUndo()
```

[Разбор связанной реализации](symbols-0679.md#sym-678046)

<a id="sym-679603"></a>

## UMetasoundEditorGraphNode::PostEditImport

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 135 · prototype

```
void UMetasoundEditorGraphNode::PostEditImport()
```

[Разбор связанной реализации](symbols-0679.md#sym-678044)

<a id="sym-679604"></a>

## UMetasoundEditorGraphNode::PostDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 136 · prototype

```
void UMetasoundEditorGraphNode::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0679.md#sym-678047)

<a id="sym-679605"></a>

## UMetasoundEditorGraphNode::ShouldShowTitleIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 139 · function

```
bool UMetasoundEditorGraphNode::ShouldShowTitleIcon() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–139

```
139 Возвращает true
```

<a id="sym-679606"></a>

## UMetasoundEditorGraphNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 140 · prototype

```
const FSlateBrush * UMetasoundEditorGraphNode::GetNodeTitleIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678048)

<a id="sym-679607"></a>

## UMetasoundEditorGraphNode::GetNodeTitleIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 141 · function

```
FLinearColor UMetasoundEditorGraphNode::GetNodeTitleIconColor() const
```

AST · строки 141–141

```
141 Возвращает FLinearColor::White
```

<a id="sym-679608"></a>

## UMetasoundEditorGraphNode::GetNodeTitleIconTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 142 · function

```
FText UMetasoundEditorGraphNode::GetNodeTitleIconTooltipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает FText()
```

<a id="sym-679609"></a>

## UMetasoundEditorGraphNode::GetCornerIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 143 · function

```
FName UMetasoundEditorGraphNode::GetCornerIcon() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает FName()
```

<a id="sym-679610"></a>

## UMetasoundEditorGraphNode::CanAddInputPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 144 · function

```
bool UMetasoundEditorGraphNode::CanAddInputPin() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-679611"></a>

## UMetasoundEditorGraphNode::GetBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 146 · prototype

```
UMetaSoundBuilderBase & UMetasoundEditorGraphNode::GetBuilderChecked() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678012)

<a id="sym-679612"></a>

## UMetasoundEditorGraphNode::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 151 · prototype

```
const FMetasoundFrontendClass * UMetasoundEditorGraphNode::GetFrontendClass() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678013)

Комментарий исходника

```
Returns document's cached Frontend Node Class (as defined by the
document's dependency array). If node or class is not found on
document, returns null.
```

<a id="sym-679613"></a>

## UMetasoundEditorGraphNode::GetFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 155 · prototype

```
const FMetasoundFrontendNode * UMetasoundEditorGraphNode::GetFrontendNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678014)

Комментарий исходника

```
Returns document's cached Frontend Node.
If node is not found on document, returns null.
```

<a id="sym-679614"></a>

## UMetasoundEditorGraphNode::GetFrontendNodeChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 156 · prototype

```
const FMetasoundFrontendNode & UMetasoundEditorGraphNode::GetFrontendNodeChecked() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678015)

<a id="sym-679615"></a>

## UMetasoundEditorGraphNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 158 · prototype

```
const FMetasoundEditorGraphNodeBreadcrumb & UMetasoundEditorGraphNode::GetBreadcrumb() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678016)

<a id="sym-679616"></a>

## UMetasoundEditorGraphNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 164 · function

```
void UMetasoundEditorGraphNode::CacheBreadcrumb()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-679617"></a>

## UMetasoundEditorGraphNode::GetMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 166 · prototype

```
UObject * UMetasoundEditorGraphNode::GetMetasound() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678017)

<a id="sym-679618"></a>

## UMetasoundEditorGraphNode::GetMetasoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 167 · prototype

```
UObject & UMetasoundEditorGraphNode::GetMetasoundChecked() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678018)

<a id="sym-679619"></a>

## UMetasoundEditorGraphNode::GetNodeFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 169 · prototype

```
const FMetasoundFrontendClass * UMetasoundEditorGraphNode::GetNodeFrontendClass() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678019)

<a id="sym-679620"></a>

## UMetasoundEditorGraphNode::GetNodeAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 170 · prototype

```
const UClass * UMetasoundEditorGraphNode::GetNodeAssetClass() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678020)

<a id="sym-679621"></a>

## UMetasoundEditorGraphNode::RemoveFromDocument

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 172 · prototype

```
bool UMetasoundEditorGraphNode::RemoveFromDocument() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678005)

<a id="sym-679622"></a>

## UMetasoundEditorGraphNode::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 175 · prototype

```
void UMetasoundEditorGraphNode::SetNodeLocation(const FVector2D & InLocation)
```

[Разбор связанной реализации](symbols-0679.md#sym-678006)

<a id="sym-679623"></a>

## UMetasoundEditorGraphNode::SyncCommentFromFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 178 · prototype

```
void UMetasoundEditorGraphNode::SyncCommentFromFrontendNode()
```

[Разбор связанной реализации](symbols-0679.md#sym-678007)

Комментарий исходника

```
Finds the associated node with the given ID and sets this EdGraphNode's comment and comment visibility boolean.
```

<a id="sym-679624"></a>

## UMetasoundEditorGraphNode::SyncLocationFromFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 182 · prototype

```
bool UMetasoundEditorGraphNode::SyncLocationFromFrontendNode(bool bUpdateEditorNodeID=false)
```

[Разбор связанной реализации](symbols-0679.md#sym-678008)

Комментарий исходника

```
Finds the associated node with the given ID and sets this EdGraphNode's location.
Returns whether or not node ID entry exists and if location was set.
```

<a id="sym-679625"></a>

## UMetasoundEditorGraphNode::UpdateFrontendNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 185 · prototype

```
void UMetasoundEditorGraphNode::UpdateFrontendNodeLocation(const FVector2D & InLocation)
```

[Разбор связанной реализации](symbols-0679.md#sym-678003)

Комментарий исходника

```
Helper function that sets the associated frontend node's location. Does NOT set this EdGraphNode's location.
```

<a id="sym-679626"></a>

## UMetasoundEditorGraphNode::GetRootGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 187 · prototype

```
Metasound::Frontend::FGraphHandle UMetasoundEditorGraphNode::GetRootGraphHandle() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678022)

<a id="sym-679627"></a>

## UMetasoundEditorGraphNode::GetConstRootGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 188 · prototype

```
Metasound::Frontend::FConstGraphHandle UMetasoundEditorGraphNode::GetConstRootGraphHandle() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678021)

<a id="sym-679628"></a>

## UMetasoundEditorGraphNode::GetNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 191 · prototype

```
Metasound::Frontend::FNodeHandle UMetasoundEditorGraphNode::GetNodeHandle() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678024)

<a id="sym-679629"></a>

## UMetasoundEditorGraphNode::GetConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 193 · prototype

```
Metasound::Frontend::FConstNodeHandle UMetasoundEditorGraphNode::GetConstNodeHandle() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678023)

<a id="sym-679630"></a>

## UMetasoundEditorGraphNode::GetPinDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 194 · prototype

```
Metasound::Frontend::FDataTypeRegistryInfo UMetasoundEditorGraphNode::GetPinDataTypeInfo(const UEdGraphPin & InPin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678039)

<a id="sym-679631"></a>

## UMetasoundEditorGraphNode::GetDisallowedPinClassNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 196 · prototype

```
TSet<FString> UMetasoundEditorGraphNode::GetDisallowedPinClassNames(const UEdGraphPin & InPin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678040)

<a id="sym-679632"></a>

## UMetasoundEditorGraphNode::GetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 198 · function

```
FGuid UMetasoundEditorGraphNode::GetNodeID() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает FGuid()
```

<a id="sym-679633"></a>

## UMetasoundEditorGraphNode::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 199 · prototype

```
FText UMetasoundEditorGraphNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678052)

<a id="sym-679634"></a>

## UMetasoundEditorGraphNode::CacheTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 200 · prototype

```
void UMetasoundEditorGraphNode::CacheTitle()
```

[Разбор связанной реализации](symbols-0679.md#sym-678028)

<a id="sym-679635"></a>

## UMetasoundEditorGraphNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 203 · function

```
void UMetasoundEditorGraphNode::Validate(Metasound::Editor::FGraphNodeValidationResult & OutResult)
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-679636"></a>

## UMetasoundEditorGraphNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 205 · prototype

```
void UMetasoundEditorGraphNode::Validate(const FMetaSoundFrontendDocumentBuilder & Builder,Metasound::Editor::FGraphNodeValidationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678029)

<a id="sym-679637"></a>

## UMetasoundEditorGraphNode::SyncChangeIDs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 208 · prototype

```
void UMetasoundEditorGraphNode::SyncChangeIDs()
```

[Разбор связанной реализации](symbols-0679.md#sym-678027)

Комментарий исходника

```
Mark node for refresh
```

<a id="sym-679638"></a>

## UMetasoundEditorGraphNode::GetCachedTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 210 · function

```
FText UMetasoundEditorGraphNode::GetCachedTitle() const
```

AST · строки 210–210

```
210 Возвращает CachedTitle
```

<a id="sym-679639"></a>

## UMetasoundEditorGraphNode::ContainsClassChange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 213 · prototype

```
bool UMetasoundEditorGraphNode::ContainsClassChange() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678030)

Комментарий исходника

```
Returns whether or not the class interface, metadata, or style has been changed since the last node refresh
```

<a id="sym-679640"></a>

## UMetasoundEditorGraphNode::TryGetPinVisualizationValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 216 · prototype

```
bool UMetasoundEditorGraphNode::TryGetPinVisualizationValue(FName InPinName,bool & OutValue) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678054)

Комментарий исходника

```
Graph node visualization widgets can attempt to get the current value of the given named input pin. For connected input pins, a value may not be returned unless sound preview is active.
```

<a id="sym-679641"></a>

## UMetasoundEditorGraphNode::TryGetPinVisualizationValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 217 · prototype

```
bool UMetasoundEditorGraphNode::TryGetPinVisualizationValue(FName InPinName,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678055)

<a id="sym-679642"></a>

## UMetasoundEditorGraphNode::TryGetPinVisualizationValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 218 · prototype

```
bool UMetasoundEditorGraphNode::TryGetPinVisualizationValue(FName InPinName,float & OutValue) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678056)

<a id="sym-679643"></a>

## UMetasoundEditorGraphNode::GetPinVisualizationValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 221 · function

```
TOptional<T> UMetasoundEditorGraphNode::GetPinVisualizationValue(FName InPinName) const
```

AST · строки 221–241

```
223 Если (std::is_enum_v<T>)
225   Объявляет — int32 Result;
226   Если (TryGetPinVisualizationValue(InPinName, Result))
228     Возвращает static_cast<T>(Result)
230   Возвращает NullOpt
232 Иначе
234   Объявляет — T Result;
235   Если (TryGetPinVisualizationValue(InPinName, Result))
237     Возвращает Result
239   Возвращает NullOpt
```

<a id="sym-679644"></a>

## UMetasoundEditorGraphNode::ShowNodeDebugData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 252 · prototype

```
bool UMetasoundEditorGraphNode::ShowNodeDebugData()
```

[Разбор связанной реализации](symbols-0679.md#sym-678004)

<a id="sym-679645"></a>

## UMetasoundEditorGraphNode::SetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 255 · function

```
void UMetasoundEditorGraphNode::SetNodeID(FGuid InNodeID)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-679646"></a>

## UMetasoundEditorGraphMemberNode::GetMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 266 · function

```
UMetasoundEditorGraphMember * UMetasoundEditorGraphMemberNode::GetMember() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 266–272

```
271 Возвращает true
```

<a id="sym-679647"></a>

## UMetasoundEditorGraphMemberNode::ClampFloatLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 276 · prototype

```
bool UMetasoundEditorGraphMemberNode::ClampFloatLiteral(const UMetasoundEditorGraphMemberDefaultFloat * DefaultFloatLiteral,FMetasoundFrontendLiteral & LiteralValue)
```

[Разбор связанной реализации](symbols-0679.md#sym-678057)

Комментарий исходника

```
Clamp float literal value based on the given default float literal.
Returns whether the literal was clamped.
```

<a id="sym-679648"></a>

## UMetasoundEditorGraphMemberNode::GetFindReferenceSearchString_Impl

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 279 · prototype

```
FString UMetasoundEditorGraphMemberNode::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678058)

<a id="sym-679649"></a>

## UMetasoundEditorGraphMemberNode::GetNodeTitleColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 281 · prototype

```
FLinearColor UMetasoundEditorGraphMemberNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678059)

<a id="sym-679650"></a>

## UMetasoundEditorGraphMemberNode::GetNodeTitleIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 282 · prototype

```
FLinearColor UMetasoundEditorGraphMemberNode::GetNodeTitleIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678060)

<a id="sym-679651"></a>

## UMetasoundEditorGraphOutputNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 295 · prototype

```
const FMetasoundEditorGraphVertexNodeBreadcrumb & UMetasoundEditorGraphOutputNode::GetBreadcrumb() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678068)

<a id="sym-679652"></a>

## UMetasoundEditorGraphOutputNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 297 · prototype

```
void UMetasoundEditorGraphOutputNode::CacheBreadcrumb()
```

[Разбор связанной реализации](symbols-0679.md#sym-678069)

<a id="sym-679653"></a>

## UMetasoundEditorGraphOutputNode::GetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 299 · prototype

```
FGuid UMetasoundEditorGraphOutputNode::GetNodeID() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678070)

<a id="sym-679654"></a>

## UMetasoundEditorGraphOutputNode::GetMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 300 · prototype

```
UMetasoundEditorGraphMember * UMetasoundEditorGraphOutputNode::GetMember() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678075)

<a id="sym-679655"></a>

## UMetasoundEditorGraphOutputNode::CanUserDeleteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 307 · prototype

```
bool UMetasoundEditorGraphOutputNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678071)

Комментарий исходника

```
Disallow deleting outputs as they require being connected to some
part of the graph by the Frontend Graph Builder (which is enforced
even when the Editor Graph Node does not have a visible input by
way of a literal input.
```

<a id="sym-679656"></a>

## UMetasoundEditorGraphOutputNode::PinDefaultValueChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 309 · prototype

```
void UMetasoundEditorGraphOutputNode::PinDefaultValueChanged(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0679.md#sym-678061)

<a id="sym-679657"></a>

## UMetasoundEditorGraphOutputNode::ReconstructNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 310 · prototype

```
void UMetasoundEditorGraphOutputNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0679.md#sym-678062)

<a id="sym-679658"></a>

## UMetasoundEditorGraphOutputNode::RemoveFromDocument

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 311 · prototype

```
bool UMetasoundEditorGraphOutputNode::RemoveFromDocument() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678064)

<a id="sym-679659"></a>

## UMetasoundEditorGraphOutputNode::EnableInteractWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 314 · prototype

```
bool UMetasoundEditorGraphOutputNode::EnableInteractWidgets() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678065)

Комментарий исходника

```
Disables interact widgets (ex. sliders, knobs) when input is connected
```

<a id="sym-679660"></a>

## UMetasoundEditorGraphOutputNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 316 · prototype

```
void UMetasoundEditorGraphOutputNode::Validate(const FMetaSoundFrontendDocumentBuilder & InBuilder,Metasound::Editor::FGraphNodeValidationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678067)

<a id="sym-679661"></a>

## UMetasoundEditorGraphOutputNode::GetNodeTitleTextColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 323 · prototype

```
FLinearColor UMetasoundEditorGraphOutputNode::GetNodeTitleTextColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678073)

<a id="sym-679662"></a>

## UMetasoundEditorGraphOutputNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 324 · prototype

```
const FSlateBrush * UMetasoundEditorGraphOutputNode::GetNodeTitleIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678074)

<a id="sym-679663"></a>

## UMetasoundEditorGraphOutputNode::SetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 325 · prototype

```
void UMetasoundEditorGraphOutputNode::SetNodeID(FGuid InNodeID)
```

[Разбор связанной реализации](symbols-0679.md#sym-678072)

<a id="sym-679664"></a>

## UMetasoundEditorGraphExternalNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 351 · prototype

```
const FMetasoundEditorGraphNodeBreadcrumb & UMetasoundEditorGraphExternalNode::GetBreadcrumb() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678087)

<a id="sym-679665"></a>

## UMetasoundEditorGraphExternalNode::GetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 352 · function

```
FGuid UMetasoundEditorGraphExternalNode::GetNodeID() const
```

AST · строки 352–352

```
352 Возвращает NodeID
```

<a id="sym-679666"></a>

## UMetasoundEditorGraphExternalNode::GetNodeTitleColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 353 · prototype

```
FLinearColor UMetasoundEditorGraphExternalNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678088)

<a id="sym-679667"></a>

## UMetasoundEditorGraphExternalNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 354 · prototype

```
const FSlateBrush * UMetasoundEditorGraphExternalNode::GetNodeTitleIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678089)

<a id="sym-679668"></a>

## UMetasoundEditorGraphExternalNode::GetNodeTitleIconTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 355 · prototype

```
FText UMetasoundEditorGraphExternalNode::GetNodeTitleIconTooltipText() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678090)

<a id="sym-679669"></a>

## UMetasoundEditorGraphExternalNode::ShouldDrawNodeAsControlPointOnly

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 356 · prototype

```
bool UMetasoundEditorGraphExternalNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678091)

<a id="sym-679670"></a>

## UMetasoundEditorGraphExternalNode::ReconstructNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 358 · prototype

```
void UMetasoundEditorGraphExternalNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0679.md#sym-678076)

<a id="sym-679671"></a>

## UMetasoundEditorGraphExternalNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 359 · prototype

```
void UMetasoundEditorGraphExternalNode::CacheBreadcrumb()
```

[Разбор связанной реализации](symbols-0679.md#sym-678079)

<a id="sym-679672"></a>

## UMetasoundEditorGraphExternalNode::CacheTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 360 · prototype

```
void UMetasoundEditorGraphExternalNode::CacheTitle()
```

[Разбор связанной реализации](symbols-0679.md#sym-678080)

<a id="sym-679673"></a>

## UMetasoundEditorGraphExternalNode::GetPinHoverText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 361 · prototype

```
void UMetasoundEditorGraphExternalNode::GetPinHoverText(const UEdGraphPin & Pin,FString & OutHoverText) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678081)

<a id="sym-679674"></a>

## UMetasoundEditorGraphExternalNode::FindHighestVersionInRegistry

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 363 · prototype

```
FMetasoundFrontendVersionNumber UMetasoundEditorGraphExternalNode::FindHighestVersionInRegistry() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678077)

<a id="sym-679675"></a>

## UMetasoundEditorGraphExternalNode::CanAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 364 · prototype

```
bool UMetasoundEditorGraphExternalNode::CanAutoUpdate() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678078)

<a id="sym-679676"></a>

## UMetasoundEditorGraphExternalNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 367 · prototype

```
void UMetasoundEditorGraphExternalNode::Validate(const FMetaSoundFrontendDocumentBuilder & InBuilder,Metasound::Editor::FGraphNodeValidationResult & OutResult) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678082)

Комментарий исходника

```
Validates node and returns whether or not the node is valid.
```

<a id="sym-679677"></a>

## UMetasoundEditorGraphExternalNode::HideUnconnectedPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 370 · prototype

```
void UMetasoundEditorGraphExternalNode::HideUnconnectedPins(const bool InHidePins)
```

[Разбор связанной реализации](symbols-0679.md#sym-678086)

Комментарий исходника

```
Set Unconnected Pins hidden/Unhidden
```

<a id="sym-679678"></a>

## UMetasoundEditorGraphVariableNode::CacheTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 403 · function

```
void UMetasoundEditorGraphVariableNode::CacheTitle()
```

AST · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-679679"></a>

## UMetasoundEditorGraphVariableNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 405 · prototype

```
const FMetasoundEditorGraphNodeBreadcrumb & UMetasoundEditorGraphVariableNode::GetBreadcrumb() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678093)

<a id="sym-679680"></a>

## UMetasoundEditorGraphVariableNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 407 · prototype

```
void UMetasoundEditorGraphVariableNode::CacheBreadcrumb()
```

[Разбор связанной реализации](symbols-0679.md#sym-678092)

<a id="sym-679681"></a>

## UMetasoundEditorGraphVariableNode::GetMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 408 · prototype

```
UMetasoundEditorGraphMember * UMetasoundEditorGraphVariableNode::GetMember() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678094)

<a id="sym-679682"></a>

## UMetasoundEditorGraphVariableNode::EnableInteractWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 409 · prototype

```
bool UMetasoundEditorGraphVariableNode::EnableInteractWidgets() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678095)

<a id="sym-679683"></a>

## UMetasoundEditorGraphVariableNode::GetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 411 · prototype

```
FGuid UMetasoundEditorGraphVariableNode::GetNodeID() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678098)

<a id="sym-679684"></a>

## UMetasoundEditorGraphVariableNode::GetCornerIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 412 · prototype

```
FName UMetasoundEditorGraphVariableNode::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678099)

<a id="sym-679685"></a>

## UMetasoundEditorGraphVariableNode::GetPinHoverText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 413 · prototype

```
void UMetasoundEditorGraphVariableNode::GetPinHoverText(const UEdGraphPin & Pin,FString & OutHoverText) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678100)

<a id="sym-679686"></a>

## UMetasoundEditorGraphVariableNode::PinDefaultValueChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 414 · prototype

```
void UMetasoundEditorGraphVariableNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0679.md#sym-678101)

<a id="sym-679687"></a>

## UMetasoundEditorGraphVariableNode::GetClassType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 416 · prototype

```
EMetasoundFrontendClassType UMetasoundEditorGraphVariableNode::GetClassType() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678097)

<a id="sym-679688"></a>

## UMetasoundEditorGraphVariableNode::GetNodeTitleColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 423 · prototype

```
FLinearColor UMetasoundEditorGraphVariableNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678102)

<a id="sym-679689"></a>

## UMetasoundEditorGraphVariableNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 424 · prototype

```
const FSlateBrush * UMetasoundEditorGraphVariableNode::GetNodeTitleIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678103)

<a id="sym-679690"></a>

## UMetasoundEditorGraphVariableNode::SetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphNode.h, строка 425 · prototype

```
void UMetasoundEditorGraphVariableNode::SetNodeID(FGuid InNodeID)
```

[Разбор связанной реализации](symbols-0679.md#sym-678104)

<a id="sym-679691"></a>

## Metasound::Editor::GetContextGroupDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 47 · prototype

```
const FText & Metasound::Editor::GetContextGroupDisplayName(EPrimaryContextGroup InContextGroup)
```

[Разбор связанной реализации](symbols-0679.md#sym-678116)

<a id="sym-679692"></a>

## Metasound::Editor::ISchemaQueryResult::~ISchemaQueryResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 52 · prototype

```
Metasound::Editor::ISchemaQueryResult::~ISchemaQueryResult()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679693"></a>

## Metasound::Editor::ISchemaQueryResult::CanConnectInputOfTypeAndAccess

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 54 · prototype

```
bool Metasound::Editor::ISchemaQueryResult::CanConnectInputOfTypeAndAccess(FName TypeName,EMetasoundFrontendVertexAccessType AccessType) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679694"></a>

## Metasound::Editor::ISchemaQueryResult::CanConnectOutputOfTypeAndAccess

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 55 · prototype

```
bool Metasound::Editor::ISchemaQueryResult::CanConnectOutputOfTypeAndAccess(FName TypeName,EMetasoundFrontendVertexAccessType AccessType) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679695"></a>

## Metasound::Editor::ISchemaQueryResult::GenerateClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 57 · prototype

```
FMetasoundFrontendClassMetadata Metasound::Editor::ISchemaQueryResult::GenerateClassMetadata() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679696"></a>

## Metasound::Editor::ISchemaQueryResult::GetAccessFlags

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 58 · prototype

```
EMetasoundFrontendClassAccessFlags Metasound::Editor::ISchemaQueryResult::GetAccessFlags() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679697"></a>

## Metasound::Editor::ISchemaQueryResult::GetAssetKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 59 · prototype

```
FMetaSoundAssetKey Metasound::Editor::ISchemaQueryResult::GetAssetKey() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679698"></a>

## Metasound::Editor::ISchemaQueryResult::GetCategoryHierarchy

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 60 · prototype

```
const TArray<FText> & Metasound::Editor::ISchemaQueryResult::GetCategoryHierarchy() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679699"></a>

## Metasound::Editor::ISchemaQueryResult::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 61 · prototype

```
FText Metasound::Editor::ISchemaQueryResult::GetDisplayName() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679700"></a>

## Metasound::Editor::ISchemaQueryResult::GetKeywords

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 62 · prototype

```
const TArray<FText> & Metasound::Editor::ISchemaQueryResult::GetKeywords() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679701"></a>

## Metasound::Editor::ISchemaQueryResult::GetRegistryClassType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 63 · prototype

```
EMetasoundFrontendClassType Metasound::Editor::ISchemaQueryResult::GetRegistryClassType() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679702"></a>

## Metasound::Editor::ISchemaQueryResult::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 64 · prototype

```
FText Metasound::Editor::ISchemaQueryResult::GetTooltip() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679703"></a>

## Metasound::Editor::ISchemaQueryResult::IsNative

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 66 · prototype

```
bool Metasound::Editor::ISchemaQueryResult::IsNative() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679704"></a>

## Metasound::Editor::FActionVertexFilters::HasInputFilters

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 76 · function

```
bool Metasound::Editor::FActionVertexFilters::HasInputFilters() const
```

AST · строки 76–79

```
78 Возвращает !InputTypeName.IsNone() && InputAccessType != EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-679705"></a>

## Metasound::Editor::FActionVertexFilters::HasOutputFilters

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 84 · function

```
bool Metasound::Editor::FActionVertexFilters::HasOutputFilters() const
```

AST · строки 84–87

```
86 Возвращает !OutputTypeName.IsNone() && OutputAccessType != EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-679706"></a>

## Metasound::Editor::SchemaUtils::PromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 92 · prototype

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToInput(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode,TOptional<FMetasoundFrontendLiteral> Literal={})
```

[Разбор связанной реализации](symbols-0679.md#sym-678145)

<a id="sym-679707"></a>

## Metasound::Editor::SchemaUtils::PromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 93 · prototype

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToOutput(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-0679.md#sym-678148)

<a id="sym-679708"></a>

## Metasound::Editor::SchemaUtils::PromoteToVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 94 · prototype

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToVariable(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-0679.md#sym-678149)

<a id="sym-679709"></a>

## Metasound::Editor::SchemaUtils::PromoteToDeferredVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 95 · prototype

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToDeferredVariable(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-0679.md#sym-678150)

<a id="sym-679710"></a>

## Metasound::Editor::SchemaUtils::PromoteToMutatorVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 96 · prototype

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToMutatorVariable(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-0679.md#sym-678151)

<a id="sym-679711"></a>

## FMetasoundGraphSchemaAction::StaticGetTypeId

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 108 · function

```
FName FMetasoundGraphSchemaAction::StaticGetTypeId()
```

AST · строки 108–108

```
108 Возвращает Metasound::Editor::SchemaUtils::MetasoundGraphSchemaActionType
```

<a id="sym-679712"></a>

## FMetasoundGraphSchemaAction::GetTypeId

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 109 · function

```
FName FMetasoundGraphSchemaAction::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает StaticGetTypeId()
```

<a id="sym-679713"></a>

## FMetasoundGraphSchemaAction::FMetasoundGraphSchemaAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 111 · function

```
FMetasoundGraphSchemaAction::FMetasoundGraphSchemaAction()
```

AST · строки 111–114

```
112 Инициализирует — : FEdGraphSchemaAction()
113 Пустое тело функции.
```

<a id="sym-679714"></a>

## FMetasoundGraphSchemaAction::FMetasoundGraphSchemaAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 116 · function

```
FMetasoundGraphSchemaAction::FMetasoundGraphSchemaAction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup,FText InKeywords=FText::GetEmpty ())
```

AST · строки 116–124

```
117 Инициализирует — : FEdGraphSchemaAction( MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), static_cast<int32>(InGroup), MoveTemp(InKeywords))
123 Пустое тело функции.
```

<a id="sym-679715"></a>

## FMetasoundGraphSchemaAction::~FMetasoundGraphSchemaAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 126 · prototype

```
FMetasoundGraphSchemaAction::~FMetasoundGraphSchemaAction()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679716"></a>

## FMetasoundGraphSchemaAction::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 128 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "NoBrush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает FAppStyle::GetBrush("NoBrush")
```

<a id="sym-679717"></a>

## FMetasoundGraphSchemaAction::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 133 · function

```
const FLinearColor & FMetasoundGraphSchemaAction::GetIconColor() const
```

Границы Ctags · строки 133–137

```
135 Объявляет — static const FLinearColor DefaultColor = FLinearColor::Black;
136 Возвращает DefaultColor
```

<a id="sym-679718"></a>

## FMetasoundGraphSchemaAction::GetUniqueStableFavoriteKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 140 · function

```
FString FMetasoundGraphSchemaAction::GetUniqueStableFavoriteKey() const
```

AST · строки 140–144

```
143 Возвращает GetMenuDescription().ToString()
```

<a id="sym-679719"></a>

## FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::FMetasoundGraphSchemaAction_NodeWithMultipleOutputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 153 · function

```
FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::FMetasoundGraphSchemaAction_NodeWithMultipleOutputs()
```

AST · строки 153–155

```
154 Инициализирует — : FMetasoundGraphSchemaAction()
155 Пустое тело функции.
```

<a id="sym-679720"></a>

## FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::FMetasoundGraphSchemaAction_NodeWithMultipleOutputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 157 · function

```
FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::FMetasoundGraphSchemaAction_NodeWithMultipleOutputs(FText InNodeCategory,FText InMenuDesc,FText InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup,FText InKeywords=FText::GetEmpty ())
```

AST · строки 157–159

```
158 Инициализирует — : FMetasoundGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InGroup, InKeywords)
159 Пустое тело функции.
```

<a id="sym-679721"></a>

## FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::~FMetasoundGraphSchemaAction_NodeWithMultipleOutputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 161 · prototype

```
FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::~FMetasoundGraphSchemaAction_NodeWithMultipleOutputs()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679722"></a>

## FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 165 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678153)

<a id="sym-679723"></a>

## FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 166 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 166–166

```
166 Возвращает nullptr
```

<a id="sym-679724"></a>

## FMetasoundGraphSchemaAction_NewInput::FMetasoundGraphSchemaAction_NewInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 179 · function

```
FMetasoundGraphSchemaAction_NewInput::FMetasoundGraphSchemaAction_NewInput()
```

AST · строки 179–181

```
180 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs()
181 Пустое тело функции.
```

<a id="sym-679725"></a>

## FMetasoundGraphSchemaAction_NewInput::FMetasoundGraphSchemaAction_NewInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 183 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewInput::FMetasoundGraphSchemaAction_NewInput(FText InNodeCategory,FText InDisplayName,FGuid InInputNodeID,FText InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup)
```

[Разбор связанной реализации](symbols-0679.md#sym-678160)

<a id="sym-679726"></a>

## FMetasoundGraphSchemaAction_NewInput::~FMetasoundGraphSchemaAction_NewInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 185 · prototype

```
FMetasoundGraphSchemaAction_NewInput::~FMetasoundGraphSchemaAction_NewInput()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679727"></a>

## FMetasoundGraphSchemaAction_NewInput::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 188 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewInput::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678161)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679728"></a>

## FMetasoundGraphSchemaAction_NewInput::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 190 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewInput::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678162)

<a id="sym-679729"></a>

## FMetasoundGraphSchemaAction_NewInput::GetUniqueStableFavoriteKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 192 · function

```
FString FMetasoundGraphSchemaAction_NewInput::GetUniqueStableFavoriteKey() const
```

Возвращает результат NodeID.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает NodeID.ToString()
```

<a id="sym-679730"></a>

## FMetasoundGraphSchemaAction_NewInput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 200 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewInput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678163)

<a id="sym-679731"></a>

## FMetasoundGraphSchemaAction_NewGraphMember::FMetasoundGraphSchemaAction_NewGraphMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 210 · function

```
FMetasoundGraphSchemaAction_NewGraphMember::FMetasoundGraphSchemaAction_NewGraphMember()
```

AST · строки 210–212

```
211 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs()
212 Пустое тело функции.
```

<a id="sym-679732"></a>

## FMetasoundGraphSchemaAction_NewGraphMember::FMetasoundGraphSchemaAction_NewGraphMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 214 · function

```
UE_API FMetasoundGraphSchemaAction_NewGraphMember::FMetasoundGraphSchemaAction_NewGraphMember(FName InDataType,FMetasoundFrontendLiteral InLiteral,FText InNodeCategory,FText InMenuDesc,FText InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup)
```

Границы Ctags · строки 214–218

```
218 Пустое тело функции.
```

<a id="sym-679733"></a>

## FMetasoundGraphSchemaAction_NewGraphMember::~FMetasoundGraphSchemaAction_NewGraphMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 220 · prototype

```
FMetasoundGraphSchemaAction_NewGraphMember::~FMetasoundGraphSchemaAction_NewGraphMember()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679734"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::FMetasoundGraphSchemaAction_NewGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 233 · function

```
FMetasoundGraphSchemaAction_NewGraphInput::FMetasoundGraphSchemaAction_NewGraphInput()
```

AST · строки 233–235

```
234 Инициализирует — : FMetasoundGraphSchemaAction_NewGraphMember()
235 Пустое тело функции.
```

<a id="sym-679735"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::FMetasoundGraphSchemaAction_NewGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 237 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewGraphInput::FMetasoundGraphSchemaAction_NewGraphInput(FName DataType,FMetasoundFrontendLiteral InLiteral)
```

[Разбор связанной реализации](symbols-0679.md#sym-678164)

<a id="sym-679736"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::~FMetasoundGraphSchemaAction_NewGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 239 · prototype

```
FMetasoundGraphSchemaAction_NewGraphInput::~FMetasoundGraphSchemaAction_NewGraphInput()
```

Явное объявление · строки 239–239

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679737"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 242 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewGraphInput::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678165)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679738"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 243 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewGraphInput::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678166)

<a id="sym-679739"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 248 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewGraphInput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678167)

<a id="sym-679740"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::FMetasoundGraphSchemaAction_NewGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 258 · function

```
FMetasoundGraphSchemaAction_NewGraphOutput::FMetasoundGraphSchemaAction_NewGraphOutput()
```

AST · строки 258–260

```
259 Инициализирует — : FMetasoundGraphSchemaAction_NewGraphMember()
260 Пустое тело функции.
```

<a id="sym-679741"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::FMetasoundGraphSchemaAction_NewGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 262 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewGraphOutput::FMetasoundGraphSchemaAction_NewGraphOutput(FName DataType,FMetasoundFrontendLiteral InLiteral)
```

[Разбор связанной реализации](symbols-0679.md#sym-678168)

<a id="sym-679742"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::~FMetasoundGraphSchemaAction_NewGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 264 · prototype

```
FMetasoundGraphSchemaAction_NewGraphOutput::~FMetasoundGraphSchemaAction_NewGraphOutput()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679743"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 267 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewGraphOutput::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678169)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679744"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 268 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewGraphOutput::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678170)

<a id="sym-679745"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 273 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewGraphOutput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678171)

<a id="sym-679746"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::FMetasoundGraphSchemaAction_NewGraphVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 283 · function

```
FMetasoundGraphSchemaAction_NewGraphVariable::FMetasoundGraphSchemaAction_NewGraphVariable()
```

AST · строки 283–285

```
284 Инициализирует — : FMetasoundGraphSchemaAction_NewGraphMember()
285 Пустое тело функции.
```

<a id="sym-679747"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::FMetasoundGraphSchemaAction_NewGraphVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 287 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewGraphVariable::FMetasoundGraphSchemaAction_NewGraphVariable(FName DataType,FMetasoundFrontendLiteral InLiteral)
```

[Разбор связанной реализации](symbols-0679.md#sym-678172)

<a id="sym-679748"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::~FMetasoundGraphSchemaAction_NewGraphVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 289 · prototype

```
FMetasoundGraphSchemaAction_NewGraphVariable::~FMetasoundGraphSchemaAction_NewGraphVariable()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679749"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 292 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewGraphVariable::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678173)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679750"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 293 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewGraphVariable::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678174)

<a id="sym-679751"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 298 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewGraphVariable::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678175)

<a id="sym-679752"></a>

## FMetasoundGraphSchemaAction_PromoteToInput::FMetasoundGraphSchemaAction_PromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 308 · prototype

```
UE_API FMetasoundGraphSchemaAction_PromoteToInput::FMetasoundGraphSchemaAction_PromoteToInput()
```

[Разбор связанной реализации](symbols-0679.md#sym-678176)

<a id="sym-679753"></a>

## FMetasoundGraphSchemaAction_PromoteToInput::~FMetasoundGraphSchemaAction_PromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 310 · prototype

```
FMetasoundGraphSchemaAction_PromoteToInput::~FMetasoundGraphSchemaAction_PromoteToInput()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679754"></a>

## FMetasoundGraphSchemaAction_PromoteToInput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 314 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToInput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678177)

<a id="sym-679755"></a>

## FMetasoundGraphSchemaAction_NewOutput::FMetasoundGraphSchemaAction_NewOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 327 · function

```
FMetasoundGraphSchemaAction_NewOutput::FMetasoundGraphSchemaAction_NewOutput()
```

AST · строки 327–329

```
328 Инициализирует — : FMetasoundGraphSchemaAction()
329 Пустое тело функции.
```

<a id="sym-679756"></a>

## FMetasoundGraphSchemaAction_NewOutput::FMetasoundGraphSchemaAction_NewOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 331 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewOutput::FMetasoundGraphSchemaAction_NewOutput(FText InNodeCategory,FText InDisplayName,FGuid InOutputNodeID,FText InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup)
```

[Разбор связанной реализации](symbols-0679.md#sym-678184)

<a id="sym-679757"></a>

## FMetasoundGraphSchemaAction_NewOutput::~FMetasoundGraphSchemaAction_NewOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 333 · prototype

```
FMetasoundGraphSchemaAction_NewOutput::~FMetasoundGraphSchemaAction_NewOutput()
```

Явное объявление · строки 333–333

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679758"></a>

## FMetasoundGraphSchemaAction_NewOutput::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 336 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewOutput::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678185)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679759"></a>

## FMetasoundGraphSchemaAction_NewOutput::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 338 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewOutput::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678186)

<a id="sym-679760"></a>

## FMetasoundGraphSchemaAction_NewOutput::GetUniqueStableFavoriteKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 340 · function

```
FString FMetasoundGraphSchemaAction_NewOutput::GetUniqueStableFavoriteKey() const
```

Возвращает результат NodeID.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает NodeID.ToString()
```

<a id="sym-679761"></a>

## FMetasoundGraphSchemaAction_NewOutput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 348 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewOutput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678187)

<a id="sym-679762"></a>

## FMetasoundGraphSchemaAction_PromoteToOutput::FMetasoundGraphSchemaAction_PromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 358 · prototype

```
UE_API FMetasoundGraphSchemaAction_PromoteToOutput::FMetasoundGraphSchemaAction_PromoteToOutput()
```

[Разбор связанной реализации](symbols-0679.md#sym-678188)

<a id="sym-679763"></a>

## FMetasoundGraphSchemaAction_PromoteToOutput::~FMetasoundGraphSchemaAction_PromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 360 · prototype

```
FMetasoundGraphSchemaAction_PromoteToOutput::~FMetasoundGraphSchemaAction_PromoteToOutput()
```

Явное объявление · строки 360–360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679764"></a>

## FMetasoundGraphSchemaAction_PromoteToOutput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 364 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToOutput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678189)

<a id="sym-679765"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::FMetasoundGraphSchemaAction_NewVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 377 · function

```
FMetasoundGraphSchemaAction_NewVariableNode::FMetasoundGraphSchemaAction_NewVariableNode()
```

AST · строки 377–379

```
378 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs()
379 Пустое тело функции.
```

<a id="sym-679766"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::FMetasoundGraphSchemaAction_NewVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 381 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewVariableNode::FMetasoundGraphSchemaAction_NewVariableNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableID,FText InToolTip)
```

[Разбор связанной реализации](symbols-0679.md#sym-678190)

<a id="sym-679767"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::~FMetasoundGraphSchemaAction_NewVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 383 · prototype

```
FMetasoundGraphSchemaAction_NewVariableNode::~FMetasoundGraphSchemaAction_NewVariableNode()
```

Явное объявление · строки 383–383

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679768"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 387 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewVariableNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678191)

<a id="sym-679769"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 391 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewVariableNode::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678192)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679770"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 393 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewVariableNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678193)

<a id="sym-679771"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::GetUniqueStableFavoriteKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 395 · function

```
FString FMetasoundGraphSchemaAction_NewVariableNode::GetUniqueStableFavoriteKey() const
```

Возвращает результат VariableID.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает VariableID.ToString()
```

<a id="sym-679772"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::CreateFrontendVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 403 · function

```
Metasound::Frontend::FNodeHandle FMetasoundGraphSchemaAction_NewVariableNode::CreateFrontendVariableNode(const Metasound::Frontend::FGraphHandle & InFrontendGraph,const FGuid & InVariableID) const
```

Возвращает результат Metasound::Frontend::INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает Metasound::Frontend::INodeController::GetInvalidHandle()
```

<a id="sym-679773"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::CreateFrontendVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 408 · function

```
const FMetasoundFrontendNode * FMetasoundGraphSchemaAction_NewVariableNode::CreateFrontendVariableNode(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 408–411

```
410 Возвращает nullptr
```

<a id="sym-679774"></a>

## FMetasoundGraphSchemaAction_NewVariableAccessorNode::FMetasoundGraphSchemaAction_NewVariableAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 420 · function

```
FMetasoundGraphSchemaAction_NewVariableAccessorNode::FMetasoundGraphSchemaAction_NewVariableAccessorNode()
```

AST · строки 420–422

```
421 Инициализирует — : FMetasoundGraphSchemaAction_NewVariableNode()
422 Пустое тело функции.
```

<a id="sym-679775"></a>

## FMetasoundGraphSchemaAction_NewVariableAccessorNode::FMetasoundGraphSchemaAction_NewVariableAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 424 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewVariableAccessorNode::FMetasoundGraphSchemaAction_NewVariableAccessorNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableID,FText InToolTip)
```

[Разбор связанной реализации](symbols-0679.md#sym-678194)

<a id="sym-679776"></a>

## FMetasoundGraphSchemaAction_NewVariableAccessorNode::~FMetasoundGraphSchemaAction_NewVariableAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 426 · prototype

```
FMetasoundGraphSchemaAction_NewVariableAccessorNode::~FMetasoundGraphSchemaAction_NewVariableAccessorNode()
```

Явное объявление · строки 426–426

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679777"></a>

## FMetasoundGraphSchemaAction_NewVariableAccessorNode::CreateFrontendVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 429 · prototype

```
UE_API const FMetasoundFrontendNode * FMetasoundGraphSchemaAction_NewVariableAccessorNode::CreateFrontendVariableNode(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678195)

<a id="sym-679778"></a>

## FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 439 · function

```
FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode()
```

AST · строки 439–441

```
440 Инициализирует — : FMetasoundGraphSchemaAction_NewVariableNode()
441 Пустое тело функции.
```

<a id="sym-679779"></a>

## FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::~FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 443 · prototype

```
FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::~FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode()
```

Явное объявление · строки 443–443

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679780"></a>

## FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 445 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableID,FText InToolTip)
```

[Разбор связанной реализации](symbols-0679.md#sym-678196)

<a id="sym-679781"></a>

## FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::CreateFrontendVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 448 · prototype

```
UE_API const FMetasoundFrontendNode * FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::CreateFrontendVariableNode(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678197)

<a id="sym-679782"></a>

## FMetasoundGraphSchemaAction_NewVariableMutatorNode::FMetasoundGraphSchemaAction_NewVariableMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 457 · function

```
FMetasoundGraphSchemaAction_NewVariableMutatorNode::FMetasoundGraphSchemaAction_NewVariableMutatorNode()
```

AST · строки 457–459

```
458 Инициализирует — : FMetasoundGraphSchemaAction_NewVariableNode()
459 Пустое тело функции.
```

<a id="sym-679783"></a>

## FMetasoundGraphSchemaAction_NewVariableMutatorNode::~FMetasoundGraphSchemaAction_NewVariableMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 461 · prototype

```
FMetasoundGraphSchemaAction_NewVariableMutatorNode::~FMetasoundGraphSchemaAction_NewVariableMutatorNode()
```

Явное объявление · строки 461–461

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679784"></a>

## FMetasoundGraphSchemaAction_NewVariableMutatorNode::FMetasoundGraphSchemaAction_NewVariableMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 463 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewVariableMutatorNode::FMetasoundGraphSchemaAction_NewVariableMutatorNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableID,FText InToolTip)
```

[Разбор связанной реализации](symbols-0679.md#sym-678198)

<a id="sym-679785"></a>

## FMetasoundGraphSchemaAction_NewVariableMutatorNode::CreateFrontendVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 466 · prototype

```
UE_API const FMetasoundFrontendNode * FMetasoundGraphSchemaAction_NewVariableMutatorNode::CreateFrontendVariableNode(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678199)

<a id="sym-679786"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 475 · prototype

```
UE_API FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode()
```

[Разбор связанной реализации](symbols-0679.md#sym-678178)

<a id="sym-679787"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::~FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 477 · prototype

```
FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::~FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode()
```

Явное объявление · строки 477–477

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679788"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 481 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678179)

<a id="sym-679789"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 491 · prototype

```
UE_API FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode()
```

[Разбор связанной реализации](symbols-0679.md#sym-678182)

<a id="sym-679790"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::~FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 493 · prototype

```
FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::~FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode()
```

Явное объявление · строки 493–493

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679791"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 497 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678183)

<a id="sym-679792"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 507 · prototype

```
UE_API FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode()
```

[Разбор связанной реализации](symbols-0679.md#sym-678180)

<a id="sym-679793"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::~FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 509 · prototype

```
FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::~FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode()
```

Явное объявление · строки 509–509

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679794"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 513 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678181)

<a id="sym-679795"></a>

## FMetasoundGraphSchemaAction_NewNode::FMetasoundGraphSchemaAction_NewNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 526 · function

```
FMetasoundGraphSchemaAction_NewNode::FMetasoundGraphSchemaAction_NewNode()
```

AST · строки 526–528

```
527 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs()
528 Пустое тело функции.
```

<a id="sym-679796"></a>

## FMetasoundGraphSchemaAction_NewNode::FMetasoundGraphSchemaAction_NewNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 530 · function

```
FMetasoundGraphSchemaAction_NewNode::FMetasoundGraphSchemaAction_NewNode(const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup,FText InKeywords=FText::GetEmpty (),TOptional<Metasound::Editor::FDroppedObjectsInfo> InDroppedObjectsInfo={})
```

AST · строки 530–533

```
531 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs(InNodeCategory, InMenuDesc, InToolTip, InGroup, InKeywords) , DroppedObjectsInfo(InDroppedObjectsInfo)
533 Пустое тело функции.
```

<a id="sym-679797"></a>

## FMetasoundGraphSchemaAction_NewNode::~FMetasoundGraphSchemaAction_NewNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 535 · prototype

```
FMetasoundGraphSchemaAction_NewNode::~FMetasoundGraphSchemaAction_NewNode()
```

Явное объявление · строки 535–535

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679798"></a>

## FMetasoundGraphSchemaAction_NewNode::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 538 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewNode::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678154)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679799"></a>

## FMetasoundGraphSchemaAction_NewNode::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 540 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewNode::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678155)

<a id="sym-679800"></a>

## FMetasoundGraphSchemaAction_NewNode::GetUniqueStableFavoriteKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 542 · prototype

```
UE_API FString FMetasoundGraphSchemaAction_NewNode::GetUniqueStableFavoriteKey() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678156)

<a id="sym-679801"></a>

## FMetasoundGraphSchemaAction_NewNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 547 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678157)

<a id="sym-679802"></a>

## FMetasoundGraphSchemaAction_NewFromSelected::FMetasoundGraphSchemaAction_NewFromSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 559 · function

```
FMetasoundGraphSchemaAction_NewFromSelected::FMetasoundGraphSchemaAction_NewFromSelected()
```

AST · строки 559–561

```
560 Инициализирует — : FMetasoundGraphSchemaAction_NewNode()
561 Пустое тело функции.
```

<a id="sym-679803"></a>

## FMetasoundGraphSchemaAction_NewFromSelected::FMetasoundGraphSchemaAction_NewFromSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 563 · function

```
FMetasoundGraphSchemaAction_NewFromSelected::FMetasoundGraphSchemaAction_NewFromSelected(FText InNodeCategory,FText InMenuDesc,FText InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup)
```

AST · строки 563–565

```
564 Инициализирует — : FMetasoundGraphSchemaAction_NewNode(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGroup)
565 Пустое тело функции.
```

<a id="sym-679804"></a>

## FMetasoundGraphSchemaAction_NewFromSelected::~FMetasoundGraphSchemaAction_NewFromSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 567 · prototype

```
FMetasoundGraphSchemaAction_NewFromSelected::~FMetasoundGraphSchemaAction_NewFromSelected()
```

Явное объявление · строки 567–567

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679805"></a>

## FMetasoundGraphSchemaAction_NewFromSelected::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 571 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewFromSelected::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678200)

<a id="sym-679806"></a>

## FMetasoundGraphSchemaAction_NewAudioAnalyzer::FMetasoundGraphSchemaAction_NewAudioAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 581 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewAudioAnalyzer::FMetasoundGraphSchemaAction_NewAudioAnalyzer()
```

[Разбор связанной реализации](symbols-0679.md#sym-678201)

<a id="sym-679807"></a>

## FMetasoundGraphSchemaAction_NewAudioAnalyzer::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 584 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewAudioAnalyzer::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678204)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679808"></a>

## FMetasoundGraphSchemaAction_NewAudioAnalyzer::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 589 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewAudioAnalyzer::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678202)

<a id="sym-679809"></a>

## FMetasoundGraphSchemaAction_NewReroute::FMetasoundGraphSchemaAction_NewReroute

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 599 · prototype

```
FMetasoundGraphSchemaAction_NewReroute::FMetasoundGraphSchemaAction_NewReroute()
```

Явное объявление · строки 599–599

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679810"></a>

## FMetasoundGraphSchemaAction_NewReroute::FMetasoundGraphSchemaAction_NewReroute

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 600 · prototype

```
UE_API FMetasoundGraphSchemaAction_NewReroute::FMetasoundGraphSchemaAction_NewReroute(const FLinearColor * InIconColor,bool bInShouldTransact=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678205)

<a id="sym-679811"></a>

## FMetasoundGraphSchemaAction_NewReroute::~FMetasoundGraphSchemaAction_NewReroute

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 602 · prototype

```
FMetasoundGraphSchemaAction_NewReroute::~FMetasoundGraphSchemaAction_NewReroute()
```

Явное объявление · строки 602–602

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679812"></a>

## FMetasoundGraphSchemaAction_NewReroute::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 605 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewReroute::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678207)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679813"></a>

## FMetasoundGraphSchemaAction_NewReroute::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 607 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewReroute::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678208)

<a id="sym-679814"></a>

## FMetasoundGraphSchemaAction_NewReroute::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 612 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewReroute::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678206)

<a id="sym-679815"></a>

## FMetasoundGraphSchemaAction_NewComment::FMetasoundGraphSchemaAction_NewComment

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 626 · function

```
FMetasoundGraphSchemaAction_NewComment::FMetasoundGraphSchemaAction_NewComment()
```

AST · строки 626–628

```
627 Инициализирует — : FMetasoundGraphSchemaAction()
628 Пустое тело функции.
```

<a id="sym-679816"></a>

## FMetasoundGraphSchemaAction_NewComment::FMetasoundGraphSchemaAction_NewComment

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 630 · function

```
FMetasoundGraphSchemaAction_NewComment::FMetasoundGraphSchemaAction_NewComment(const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup)
```

AST · строки 630–632

```
631 Инициализирует — : FMetasoundGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InGroup)
632 Пустое тело функции.
```

<a id="sym-679817"></a>

## FMetasoundGraphSchemaAction_NewComment::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 635 · prototype

```
UE_API const FSlateBrush * FMetasoundGraphSchemaAction_NewComment::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678210)

Комментарий исходника

```
~ Begin FMetasoundGraphSchemaAction Interface
```

<a id="sym-679818"></a>

## FMetasoundGraphSchemaAction_NewComment::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 637 · prototype

```
UE_API const FLinearColor & FMetasoundGraphSchemaAction_NewComment::GetIconColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678211)

<a id="sym-679819"></a>

## FMetasoundGraphSchemaAction_NewComment::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 642 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678209)

<a id="sym-679820"></a>

## FMetasoundGraphSchemaAction_Paste::FMetasoundGraphSchemaAction_Paste

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 652 · function

```
FMetasoundGraphSchemaAction_Paste::FMetasoundGraphSchemaAction_Paste()
```

AST · строки 652–654

```
653 Инициализирует — : FMetasoundGraphSchemaAction()
654 Пустое тело функции.
```

<a id="sym-679821"></a>

## FMetasoundGraphSchemaAction_Paste::FMetasoundGraphSchemaAction_Paste

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 656 · function

```
FMetasoundGraphSchemaAction_Paste::FMetasoundGraphSchemaAction_Paste(const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup)
```

AST · строки 656–658

```
657 Инициализирует — : FMetasoundGraphSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InGroup)
658 Пустое тело функции.
```

<a id="sym-679822"></a>

## FMetasoundGraphSchemaAction_Paste::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 661 · prototype

```
UE_API UEdGraphNode * FMetasoundGraphSchemaAction_Paste::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678212)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction Interface
```

<a id="sym-679823"></a>

## UMetasoundEditorGraphSchema::ConnectionCausesLoop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 672 · prototype

```
bool UMetasoundEditorGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678214)

Комментарий исходника

```
Check whether connecting these pins would cause a loop
```

<a id="sym-679824"></a>

## UMetasoundEditorGraphSchema::GetPaletteActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 675 · prototype

```
void UMetasoundEditorGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678217)

Комментарий исходника

```
Helper method to add items valid to the palette list
```

<a id="sym-679825"></a>

## UMetasoundEditorGraphSchema::GetGraphContextActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 678 · prototype

```
void UMetasoundEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678218)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-679826"></a>

## UMetasoundEditorGraphSchema::GetContextMenuActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 679 · prototype

```
void UMetasoundEditorGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678223)

<a id="sym-679827"></a>

## UMetasoundEditorGraphSchema::GetPinDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 680 · prototype

```
FText UMetasoundEditorGraphSchema::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678233)

<a id="sym-679828"></a>

## UMetasoundEditorGraphSchema::GetActionFilteredWeight

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 681 · prototype

```
float UMetasoundEditorGraphSchema::GetActionFilteredWeight(const FEdGraphSchemaAction & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678235)

<a id="sym-679829"></a>

## UMetasoundEditorGraphSchema::CreateDefaultNodesForGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 682 · prototype

```
void UMetasoundEditorGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678224)

<a id="sym-679830"></a>

## UMetasoundEditorGraphSchema::CanCreateConnection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 683 · prototype

```
const FPinConnectionResponse UMetasoundEditorGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678225)

<a id="sym-679831"></a>

## UMetasoundEditorGraphSchema::TryCreateConnection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 684 · prototype

```
bool UMetasoundEditorGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678228)

<a id="sym-679832"></a>

## UMetasoundEditorGraphSchema::TrySetDefaultObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 685 · prototype

```
void UMetasoundEditorGraphSchema::TrySetDefaultObject(UEdGraphPin & Pin,UObject * NewDefaultObject,bool bInMarkAsModified) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678229)

<a id="sym-679833"></a>

## UMetasoundEditorGraphSchema::TrySetDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 686 · prototype

```
void UMetasoundEditorGraphSchema::TrySetDefaultValue(UEdGraphPin & Pin,const FString & InNewDefaultValue,bool bInMarkAsModified) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678230)

<a id="sym-679834"></a>

## UMetasoundEditorGraphSchema::SafeDeleteNodeFromGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 687 · prototype

```
bool UMetasoundEditorGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * InNodeToDelete) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678231)

<a id="sym-679835"></a>

## UMetasoundEditorGraphSchema::ShouldHidePinDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 688 · prototype

```
bool UMetasoundEditorGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678232)

<a id="sym-679836"></a>

## UMetasoundEditorGraphSchema::GetPinTypeColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 689 · prototype

```
FLinearColor UMetasoundEditorGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678236)

<a id="sym-679837"></a>

## UMetasoundEditorGraphSchema::BreakNodeLinks

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 690 · prototype

```
void UMetasoundEditorGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678237)

<a id="sym-679838"></a>

## UMetasoundEditorGraphSchema::BreakPinLinks

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 691 · prototype

```
void UMetasoundEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678239)

<a id="sym-679839"></a>

## UMetasoundEditorGraphSchema::BreakSinglePinLink

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 692 · prototype

```
void UMetasoundEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678240)

<a id="sym-679840"></a>

## UMetasoundEditorGraphSchema::GetAssetsGraphHoverMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 693 · prototype

```
void UMetasoundEditorGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678243)

<a id="sym-679841"></a>

## UMetasoundEditorGraphSchema::GetAssetsPinHoverMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 694 · prototype

```
void UMetasoundEditorGraphSchema::GetAssetsPinHoverMessage(const TArray<FAssetData> & Assets,const UEdGraphPin * HoverPin,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678244)

<a id="sym-679842"></a>

## UMetasoundEditorGraphSchema::DroppedAssetsOnGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 695 · prototype

```
void UMetasoundEditorGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678245)

<a id="sym-679843"></a>

## UMetasoundEditorGraphSchema::DroppedAssetsOnPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 696 · prototype

```
void UMetasoundEditorGraphSchema::DroppedAssetsOnPin(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678252)

<a id="sym-679844"></a>

## UMetasoundEditorGraphSchema::GetNodeSelectionCount

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 697 · prototype

```
int32 UMetasoundEditorGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678264)

<a id="sym-679845"></a>

## UMetasoundEditorGraphSchema::GetCreateCommentAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 698 · prototype

```
TSharedPtr<FEdGraphSchemaAction> UMetasoundEditorGraphSchema::GetCreateCommentAction() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678265)

<a id="sym-679846"></a>

## UMetasoundEditorGraphSchema::OnPinConnectionDoubleCicked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 699 · prototype

```
void UMetasoundEditorGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678226)

<a id="sym-679847"></a>

## UMetasoundEditorGraphSchema::SetNodePosition

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 700 · prototype

```
void UMetasoundEditorGraphSchema::SetNodePosition(UEdGraphNode * Node,const FVector2f & Position) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678266)

<a id="sym-679848"></a>

## UMetasoundEditorGraphSchema::BreakNodeLinks

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 703 · prototype

```
void UMetasoundEditorGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode,bool bShouldActuallyTransact) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678238)

<a id="sym-679849"></a>

## UMetasoundEditorGraphSchema::QueryNodeClasses

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 706 · prototype

```
void UMetasoundEditorGraphSchema::QueryNodeClasses(TFunctionRef<void (TUniquePtr<Metasound::Editor::ISchemaQueryResult> &&)> OnClassFound) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678267)

<a id="sym-679850"></a>

## UMetasoundEditorGraphSchema::GetConversionActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 709 · prototype

```
void UMetasoundEditorGraphSchema::GetConversionActions(FGraphActionMenuBuilder & ActionMenuBuilder,Metasound::Editor::FActionVertexFilters InFilters=Metasound::Editor::FActionVertexFilters (),bool bShowSelectedActions=true) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678254)

Комментарий исходника

```
Adds actions for creating actions associated with graph DataTypes
```

<a id="sym-679851"></a>

## UMetasoundEditorGraphSchema::GetFunctionActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 710 · prototype

```
void UMetasoundEditorGraphSchema::GetFunctionActions(FGraphActionMenuBuilder & ActionMenuBuilder,Metasound::Editor::FActionVertexFilters InFilters=Metasound::Editor::FActionVertexFilters (),bool bShowSelectedActions=true,Metasound::Frontend::FConstGraphHandle InGraphHandle=Metasound::Frontend::IGraphController::GetInvalidHandle (),const UEdGraph * CurrentGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678258)

<a id="sym-679852"></a>

## UMetasoundEditorGraphSchema::GetVariableActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 711 · prototype

```
void UMetasoundEditorGraphSchema::GetVariableActions(FGraphActionMenuBuilder & ActionMenuBuilder,Metasound::Editor::FActionVertexFilters InFilters=Metasound::Editor::FActionVertexFilters (),bool bShowSelectedActions=true,Metasound::Frontend::FConstGraphHandle InGraphHandle=Metasound::Frontend::IGraphController::GetInvalidHandle ()) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678261)

<a id="sym-679853"></a>

## UMetasoundEditorGraphSchema::BreakSinglePinLink

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 713 · prototype

```
void UMetasoundEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin,bool bShouldTransact) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678241)

<a id="sym-679854"></a>

## UMetasoundEditorGraphSchema::GetDataTypeInputNodeActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 715 · prototype

```
void UMetasoundEditorGraphSchema::GetDataTypeInputNodeActions(FGraphContextMenuBuilder & InMenuBuilder,Metasound::Frontend::FConstGraphHandle InGraphHandle,Metasound::Editor::FInterfaceNodeFilterFunction InFilter=Metasound::Editor::FInterfaceNodeFilterFunction (),bool bShowSelectedActions=true) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678256)

<a id="sym-679855"></a>

## UMetasoundEditorGraphSchema::GetDataTypeOutputNodeActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 716 · prototype

```
void UMetasoundEditorGraphSchema::GetDataTypeOutputNodeActions(FGraphContextMenuBuilder & InMenuBuilder,Metasound::Frontend::FConstGraphHandle InGraphHandle,Metasound::Editor::FInterfaceNodeFilterFunction InFilter=Metasound::Editor::FInterfaceNodeFilterFunction (),bool bShowSelectedActions=true) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678257)

<a id="sym-679856"></a>

## UMetasoundEditorGraphSchema::GetCommentAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 719 · prototype

```
void UMetasoundEditorGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678263)

Комментарий исходника

```
Adds action for creating a comment
```

<a id="sym-679857"></a>

## UMetasoundEditorGraphSchema::DroppedMetaSoundAssetsOnGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 722 · prototype

```
void UMetasoundEditorGraphSchema::DroppedMetaSoundAssetsOnGraph(const TArray<FMetasoundAssetBase * > & MetaSoundAssets,const FVector2f & GraphPosition,UMetasoundEditorGraph * MetaSoundGraph) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678248)

Комментарий исходника

```
Process dropped assets
```

<a id="sym-679858"></a>

## UMetasoundEditorGraphSchema::DroppedNonMetaSoundAssetsOnGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 723 · prototype

```
void UMetasoundEditorGraphSchema::DroppedNonMetaSoundAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UMetasoundEditorGraph * MetaSoundGraph) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678249)

<a id="sym-679859"></a>

## UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 726 · prototype

```
bool UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString * OutTooltipText=nullptr) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678242)

Комментарий исходника

```
Validate dropped assets, returning true if valid
```

<a id="sym-679860"></a>

## UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 727 · prototype

```
bool UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnPin(const TArray<FAssetData> & Assets,const UEdGraphPin * Pin,FString * OutTooltipText=nullptr) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678250)

<a id="sym-679861"></a>

## UMetasoundEditorGraphSchema::MakeAssetReferenceFilter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphSchema.h, строка 729 · prototype

```
TSharedPtr<IAssetReferenceFilter> UMetasoundEditorGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0679.md#sym-678268)

<a id="sym-679862"></a>

## Metasound::Editor::FGraphNodeValidationResult::FGraphNodeValidationResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 20 · prototype

```
UE_API Metasound::Editor::FGraphNodeValidationResult::FGraphNodeValidationResult(UMetasoundEditorGraphNode & InNode)
```

[Разбор связанной реализации](symbols-0679.md#sym-678269)

<a id="sym-679863"></a>

## Metasound::Editor::FGraphNodeValidationResult::GetHasDirtiedNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 26 · prototype

```
UE_API bool Metasound::Editor::FGraphNodeValidationResult::GetHasDirtiedNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678270)

Комментарий исходника

```
Whether or not validation operations on result have
dirtied the associated Node (Validation doesn't mark
node as dirtied to avoid resave being required at
asset level)
```

<a id="sym-679864"></a>

## Metasound::Editor::FGraphNodeValidationResult::GetNodeChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 28 · prototype

```
UE_API UMetasoundEditorGraphNode & Metasound::Editor::FGraphNodeValidationResult::GetNodeChecked() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678272)

<a id="sym-679865"></a>

## Metasound::Editor::FGraphNodeValidationResult::GetIsInvalid

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 32 · prototype

```
UE_API bool Metasound::Editor::FGraphNodeValidationResult::GetIsInvalid() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678271)

Комментарий исходника

```
Whether associated node is in invalid state, i.e.
may fail to build or may result in undefined behavior.
```

<a id="sym-679866"></a>

## Metasound::Editor::FGraphNodeValidationResult::SetMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 34 · prototype

```
UE_API void Metasound::Editor::FGraphNodeValidationResult::SetMessage(EMessageSeverity::Type InSeverity,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0679.md#sym-678273)

<a id="sym-679867"></a>

## Metasound::Editor::FGraphNodeValidationResult::SetPinOrphaned

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 35 · prototype

```
UE_API void Metasound::Editor::FGraphNodeValidationResult::SetPinOrphaned(UEdGraphPin & Pin,bool bIsOrphaned)
```

[Разбор связанной реализации](symbols-0679.md#sym-678274)

<a id="sym-679868"></a>

## Metasound::Editor::FGraphNodeValidationResult::SetUpgradeMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 36 · prototype

```
UE_API void Metasound::Editor::FGraphNodeValidationResult::SetUpgradeMessage(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0679.md#sym-678275)

<a id="sym-679869"></a>

## Metasound::Editor::FGraphValidationResults::GetResults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 51 · prototype

```
UE_API const TArray<FGraphNodeValidationResult> & Metasound::Editor::FGraphValidationResults::GetResults() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678277)

Комментарий исходника

```
Results corresponding with node validation
```

<a id="sym-679870"></a>

## Metasound::Editor::FGraphValidationResults::GetHighestMessageSeverity

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorGraphValidation.h, строка 54 · prototype

```
UE_API EMessageSeverity::Type Metasound::Editor::FGraphValidationResults::GetHighestMessageSeverity() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678276)

Комментарий исходника

```
Returns highest message severity of validated nodes
```

<a id="sym-679871"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 41 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetasoundEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-679872"></a>

## Metasound::Editor::Style::CreateSlateIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 48 · prototype

```
FSlateIcon Metasound::Editor::Style::CreateSlateIcon(FName InName)
```

[Разбор связанной реализации](symbols-0679.md#sym-678303)

<a id="sym-679873"></a>

## Metasound::Editor::Style::GetSlateBrushSafe

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 49 · prototype

```
const FSlateBrush & Metasound::Editor::Style::GetSlateBrushSafe(FName InName)
```

[Разбор связанной реализации](symbols-0679.md#sym-678304)

<a id="sym-679874"></a>

## Metasound::Editor::Style::GetPageExecutingColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 51 · prototype

```
const FSlateColor & Metasound::Editor::Style::GetPageExecutingColor()
```

[Разбор связанной реализации](symbols-0679.md#sym-678305)

<a id="sym-679875"></a>

## Metasound::Editor::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 66 · prototype

```
Metasound::Editor::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnCreateGraphNodeVisualizationWidget,const FCreateGraphNodeVisualizationWidgetParams &)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnCreateGraphNodeVisualizationWidget,const FCreateGraphNodeVisualizationWidgetParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-679876"></a>

## Metasound::Editor::IMetasoundEditorModule::IsExplicitProxyClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 76 · prototype

```
bool Metasound::Editor::IMetasoundEditorModule::IsExplicitProxyClass(const UClass & InClass) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679877"></a>

## Metasound::Editor::IMetasoundEditorModule::RegisterExplicitProxyClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 79 · prototype

```
void Metasound::Editor::IMetasoundEditorModule::RegisterExplicitProxyClass(const UClass & InClass)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679878"></a>

## Metasound::Editor::IMetasoundEditorModule::IsMetaSoundAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 82 · prototype

```
bool Metasound::Editor::IMetasoundEditorModule::IsMetaSoundAssetClass(const FTopLevelAssetPath & InClassName) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679879"></a>

## Metasound::Editor::IMetasoundEditorModule::PrimeAssetRegistryAsync

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 85 · function

```
void Metasound::Editor::IMetasoundEditorModule::PrimeAssetRegistryAsync()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-679880"></a>

## Metasound::Editor::IMetasoundEditorModule::GetAssetRegistryPrimeStatus

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 88 · prototype

```
UE_API EAssetPrimeStatus Metasound::Editor::IMetasoundEditorModule::GetAssetRegistryPrimeStatus() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678279)

<a id="sym-679881"></a>

## Metasound::Editor::IMetasoundEditorModule::GetAssetRegistryScanStatus

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 91 · prototype

```
UE_API EAssetScanStatus Metasound::Editor::IMetasoundEditorModule::GetAssetRegistryScanStatus() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678280)

<a id="sym-679882"></a>

## Metasound::Editor::IMetasoundEditorModule::CreateMemberDefaultLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 93 · prototype

```
TUniquePtr<FMetasoundDefaultLiteralCustomizationBase> Metasound::Editor::IMetasoundEditorModule::CreateMemberDefaultLiteralCustomization(UClass & InClass,IDetailCategoryBuilder & DefaultCategoryBuilder) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679883"></a>

## Metasound::Editor::IMetasoundEditorModule::FindCreateCustomNodeConfigurationDetailsCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 96 · prototype

```
UE_EXPERIMENTAL (5.6,"Node configuration custom details customizations are experimental.")const FCreateNodeConfigurationDetails * Metasound::Editor::IMetasoundEditorModule::FindCreateCustomNodeConfigurationDetailsCustomization(FName InNodeConfigurationStructType) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679884"></a>

## Metasound::Editor::IMetasoundEditorModule::FindDefaultLiteralClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 98 · prototype

```
const TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> Metasound::Editor::IMetasoundEditorModule::FindDefaultLiteralClass(EMetasoundFrontendLiteralType InLiteralType) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679885"></a>

## Metasound::Editor::IMetasoundEditorModule::FindPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 101 · prototype

```
const FEdGraphPinType * Metasound::Editor::IMetasoundEditorModule::FindPinType(FName InDataTypeName) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679886"></a>

## Metasound::Editor::IMetasoundEditorModule::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 103 · prototype

```
const FSlateBrush * Metasound::Editor::IMetasoundEditorModule::GetIconBrush(FName InDataType,const bool bIsConstructorType) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679887"></a>

## Metasound::Editor::IMetasoundEditorModule::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 106 · prototype

```
bool Metasound::Editor::IMetasoundEditorModule::GetCustomPinIcons(UEdGraphPin * InPin,const FSlateBrush * & PinConnectedIcon,const FSlateBrush * & PinDisconnectedIcon) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679888"></a>

## Metasound::Editor::IMetasoundEditorModule::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 109 · prototype

```
bool Metasound::Editor::IMetasoundEditorModule::GetCustomPinIcons(FName InDataType,const FSlateBrush * & PinConnectedIcon,const FSlateBrush * & PinDisconnectedIcon) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679889"></a>

## Metasound::Editor::IMetasoundEditorModule::GetGraphPanelPinFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 112 · prototype

```
UE_API TSharedRef<IMetaSoundGraphPanelPinFactory> Metasound::Editor::IMetasoundEditorModule::GetGraphPanelPinFactory() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679890"></a>

## Metasound::Editor::IMetasoundEditorModule::RegisterPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 115 · prototype

```
void Metasound::Editor::IMetasoundEditorModule::RegisterPinType(FName InDataTypeName,FName InPinCategory={ },FName InPinSubCategory={ },const FSlateBrush * InPinConnectedIcon=nullptr,const FSlateBrush * InPinDisconnectedIcon=nullptr)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679891"></a>

## Metasound::Editor::IMetasoundEditorModule::RegisterCustomPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 119 · prototype

```
void Metasound::Editor::IMetasoundEditorModule::RegisterCustomPinType(FName InDataTypeName,const FGraphPinParams & Params)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679892"></a>

## Metasound::Editor::IMetasoundEditorModule::RegisterCustomNodeConfigurationDetailsCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 125 · prototype

```
UE_EXPERIMENTAL (5.6,"Node configuration custom details customizations are experimental.")void Metasound::Editor::IMetasoundEditorModule::RegisterCustomNodeConfigurationDetailsCustomization(FName InNodeConfigurationStructType,FCreateNodeConfigurationDetails InCreateDetailsFunc)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679893"></a>

## Metasound::Editor::IMetasoundEditorModule::UnregisterCustomNodeConfigurationDetailsCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 129 · prototype

```
UE_EXPERIMENTAL (5.6,"Node configuration custom details customizations are experimental.")void Metasound::Editor::IMetasoundEditorModule::UnregisterCustomNodeConfigurationDetailsCustomization(FName InNodeConfigurationStructType)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679894"></a>

## Metasound::Editor::IMetasoundEditorModule::RegisterGraphNodeVisualization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 132 · prototype

```
void Metasound::Editor::IMetasoundEditorModule::RegisterGraphNodeVisualization(FName InNodeClassName,FOnCreateGraphNodeVisualizationWidget OnCreateGraphNodeVisualizationWidget)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679895"></a>

## Metasound::Editor::IMetasoundEditorModule::IsRestrictedMode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 135 · prototype

```
bool Metasound::Editor::IMetasoundEditorModule::IsRestrictedMode() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679896"></a>

## Metasound::Editor::IMetasoundEditorModule::SetRestrictedMode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorModule.h, строка 138 · prototype

```
void Metasound::Editor::IMetasoundEditorModule::SetRestrictedMode(bool bInRestricted)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-679897"></a>

## UMetaSoundEditorSubsystem::BindMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 45 · prototype

```
UE_API bool UMetaSoundEditorSubsystem::BindMemberMetadata(FMetaSoundFrontendDocumentBuilder & Builder,UMetasoundEditorGraphMember & InMember,TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass,UMetasoundEditorGraphMemberDefaultLiteral * TemplateObject=nullptr)
```

[Разбор связанной реализации](symbols-0679.md#sym-678395)

Комментарий исходника

```
Binds literal editor Metadata to the given member.  If the literal already exists, adds literal
reference to given member (asserts that existing literal is of similar subclass provided).  If
it does not exist, or an optional template object is provided, metadata is generated then bound.
Returns true if new literal metadata was generated, false if not. Asserts if bind failed.
```

<a id="sym-679898"></a>

## UMetaSoundEditorSubsystem::BuildToAsset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 58 · prototype

```
UE_API TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundEditorSubsystem::BuildToAsset(UMetaSoundBuilderBase * InBuilder,const FString & Author,const FString & AssetName,const FString & PackagePath,EMetaSoundBuilderResult & OutResult,const USoundWave * TemplateSoundWave=nullptr)
```

[Разбор связанной реализации](symbols-0679.md#sym-678392)

Комментарий исходника

```
Build the given builder to a MetaSound asset
@param Author - Sets the author on the given builder's document.
@param AssetName - Name of the asset to build.
@param PackagePath - Path of package to build asset to.
@param TemplateSoundWave - SoundWave settings such as attenuation, modulation, and sound class will be copied from the optional TemplateSoundWave.
For preset builders, TemplateSoundWave will override the template values from the referenced asset.
```

<a id="sym-679899"></a>

## UMetaSoundEditorSubsystem::CreateMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 67 · prototype

```
UE_API UMetasoundEditorGraphMemberDefaultLiteral * UMetaSoundEditorSubsystem::CreateMemberMetadata(FMetaSoundFrontendDocumentBuilder & Builder,FName InMemberName,TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678393)

<a id="sym-679900"></a>

## UMetaSoundEditorSubsystem::FindOrBeginBuilding

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 72 · prototype

```
UE_API UMetaSoundBuilderBase * UMetaSoundEditorSubsystem::FindOrBeginBuilding(TScriptInterface<IMetaSoundDocumentInterface> MetaSound,EMetaSoundBuilderResult & OutResult) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678396)

Комментарий исходника

```
Returns a builder for the given MetaSound asset. Returns null if provided a transient MetaSound. For finding builders for transient
MetaSounds, use the UMetaSoundBuilderSubsystem's API (FindPatchBuilder, FindSourceBuilder, FindBuilderByName etc.)
```

<a id="sym-679901"></a>

## UMetaSoundEditorSubsystem::FindOrCreateGraphInputMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 76 · prototype

```
UE_API UMetaSoundFrontendMemberMetadata * UMetaSoundEditorSubsystem::FindOrCreateGraphInputMetadata(UMetaSoundBuilderBase * InBuilder,FName InputName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0679.md#sym-678397)

Комментарий исходника

```
Find graph input metadata (which includes editor only range information for floats) for a given input. If the metadata does not exist, create it.
```

<a id="sym-679902"></a>

## UMetaSoundEditorSubsystem::GetLiteralClassForType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 80 · prototype

```
UE_API TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> UMetaSoundEditorSubsystem::GetLiteralClassForType(FName TypeName) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678399)

Комментарий исходника

```
Returns the corresponding literal class for a given type
```

<a id="sym-679903"></a>

## UMetaSoundEditorSubsystem::GetBuildPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 84 · prototype

```
UE_API FName UMetaSoundEditorSubsystem::GetBuildPage(UMetaSoundBuilderBase * Builder) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678398)

Комментарий исходника

```
Get the build page
```

<a id="sym-679904"></a>

## UMetaSoundEditorSubsystem::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 88 · prototype

```
UE_API void UMetaSoundEditorSubsystem::SetNodeLocation(UMetaSoundBuilderBase * InBuilder,const FMetaSoundNodeHandle & InNode,const FVector2D & InLocation,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0679.md#sym-678418)

Комментарий исходника

```
Sets the visual location to InLocation of a given node InNode of a given builder's document.
```

<a id="sym-679905"></a>

## UMetaSoundEditorSubsystem::InitAsset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 96 · prototype

```
UE_API void UMetaSoundEditorSubsystem::InitAsset(UObject & InNewMetaSound,FInitAssetArgs InitAssetArgs={ })
```

Комментарий исходника

```
Initialize the UObject asset with optional initialization arguments to be applied.
Clears the existing MetaSound document (for the case of duplicated assets).
```

<a id="sym-679906"></a>

## UMetaSoundEditorSubsystem::InitAsset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 99 · prototype

```
UE_API void UMetaSoundEditorSubsystem::InitAsset(UObject & InNewMetaSound,UObject * InReferencedMetaSound=nullptr,const bool bClearDocument=false)
```

[Разбор связанной реализации](symbols-0679.md#sym-678404)

<a id="sym-679907"></a>

## UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 103 · prototype

```
UE_API bool UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget(FName InPageName) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678406)

Комментарий исходника

```
Returns whether or not a page with the given name both exists and is set as
a valid, cooked target for the currently set audition platform in editor.
```

<a id="sym-679908"></a>

## UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 104 · prototype

```
UE_API bool UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget(const FGuid & InPageID) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678407)

<a id="sym-679909"></a>

## UMetaSoundEditorSubsystem::AddBuilderDelegateListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 108 · prototype

```
UE_API UMetaSoundEditorBuilderListener * UMetaSoundEditorSubsystem::AddBuilderDelegateListener(UMetaSoundBuilderBase * InBuilder,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0679.md#sym-678411)

Комментарий исходника

```
Add a builder listener for a builder which is used to add and remove custom editor builder delegates.
```

<a id="sym-679910"></a>

## UMetaSoundEditorSubsystem::RegisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 114 · prototype

```
UE_API void UMetaSoundEditorSubsystem::RegisterGraphWithFrontend(UObject & InMetaSound,bool bInForceViewSynchronization=false) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678409)

Комментарий исходника

```
Wraps RegisterGraphWithFrontend logic in Frontend with any additional logic required to refresh editor & respective editor object state.
@param InMetaSound - MetaSound to register
@param bInForceSynchronize - Forces the synchronize flag for all open graphs being registered by this call (all referenced graphs and
referencing graphs open in editors)
```

<a id="sym-679911"></a>

## UMetaSoundEditorSubsystem::RegisterToolbarExtender

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 117 · prototype

```
UE_API void UMetaSoundEditorSubsystem::RegisterToolbarExtender(TSharedRef<FExtender> InExtender)
```

[Разбор связанной реализации](symbols-0679.md#sym-678410)

Комментарий исходника

```
Register toolbar extender that will be displayed in the MetaSound Asset Editor.
```

<a id="sym-679912"></a>

## UMetaSoundEditorSubsystem::SetFocusedPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 124 · prototype

```
UE_API void UMetaSoundEditorSubsystem::SetFocusedPage(UMetaSoundBuilderBase * Builder,FName PageName,bool bOpenEditor,EMetaSoundBuilderResult & OutResult) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678413)

Комментарий исходника

```
If the given page name is implemented on the provided builder, sets the focused (and build) page of
the provided builder to the associated page and sets the audition page to
the provided name. If the given builder has an asset editor open, optionally opens or brings
that editor's associated PageID into user focus.
```

<a id="sym-679913"></a>

## UMetaSoundEditorSubsystem::SetBuildPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 130 · prototype

```
UE_API void UMetaSoundEditorSubsystem::SetBuildPage(UMetaSoundBuilderBase * Builder,FName PageName,EMetaSoundBuilderResult & OutResult) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678412)

Комментарий исходника

```
If the given page name is implemented on the provided builder, sets the build page.
This page will be the page that graph operations (ex. node add)
will be applied to by default if a page name is not specified.
```

<a id="sym-679914"></a>

## UMetaSoundEditorSubsystem::SetFocusedPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 137 · prototype

```
UE_API bool UMetaSoundEditorSubsystem::SetFocusedPage(UMetaSoundBuilderBase & Builder,const FGuid & InPageID,bool bOpenEditor,bool bPostTransaction=true) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678414)

Комментарий исходника

```
If the given PageID is implemented on the provided builder, sets the focused page of
the provided builder to the associated page and sets the audition target page to
the provided ID. If the given builder has an asset editor open, optionally opens or brings
that editor's associated PageID into user focus. Returns whether or not the audition page
was set to the provided focus page.
```

<a id="sym-679915"></a>

## UMetaSoundEditorSubsystem::UnregisterToolbarExtender

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 140 · prototype

```
UE_API bool UMetaSoundEditorSubsystem::UnregisterToolbarExtender(TSharedRef<FExtender> InExtender)
```

[Разбор связанной реализации](symbols-0679.md#sym-678416)

Комментарий исходника

```
Unregisters toolbar extender that is displayed in the MetaSound Asset Editor.
```

<a id="sym-679916"></a>

## UMetaSoundEditorSubsystem::GetDefaultAuthor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 143 · prototype

```
UE_API const FString UMetaSoundEditorSubsystem::GetDefaultAuthor()
```

[Разбор связанной реализации](symbols-0679.md#sym-678402)

Комментарий исходника

```
Get the default author for a MetaSound asset
```

<a id="sym-679917"></a>

## UMetaSoundEditorSubsystem::GetToolbarExtenders

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 146 · prototype

```
UE_API const TArray<TSharedRef<FExtender>> & UMetaSoundEditorSubsystem::GetToolbarExtenders() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678403)

Комментарий исходника

```
Returns all currently toolbar extenders registered to be displayed within the MetaSound Asset Editor.
```

<a id="sym-679918"></a>

## UMetaSoundEditorSubsystem::SetSoundWaveSettingsFromTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 149 · prototype

```
UE_API void UMetaSoundEditorSubsystem::SetSoundWaveSettingsFromTemplate(USoundWave & NewMetasound,const USoundWave & TemplateSoundWave) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678419)

Комментарий исходника

```
Copy over sound wave settings such as attenuation, modulation, and sound class from the template sound wave to the MetaSound
```

<a id="sym-679919"></a>

## UMetaSoundEditorSubsystem::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 151 · prototype

```
UE_API UMetaSoundEditorSubsystem & UMetaSoundEditorSubsystem::GetChecked()
```

[Разбор связанной реализации](symbols-0679.md#sym-678400)

<a id="sym-679920"></a>

## UMetaSoundEditorSubsystem::GetConstChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 152 · prototype

```
UE_API const UMetaSoundEditorSubsystem & UMetaSoundEditorSubsystem::GetConstChecked()
```

[Разбор связанной реализации](symbols-0679.md#sym-678401)

<a id="sym-679921"></a>

## UMetaSoundEditorSubsystem::CreateMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 155 · prototype

```
UE_API UMetasoundEditorGraphMemberDefaultLiteral * UMetaSoundEditorSubsystem::CreateMemberMetadata(FMetaSoundFrontendDocumentBuilder & Builder,TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678394)

<a id="sym-679922"></a>

## UMetaSoundEditorSubsystem::SetFocusedPageInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundEditorSubsystem.h, строка 157 · prototype

```
UE_API bool UMetaSoundEditorSubsystem::SetFocusedPageInternal(FName PageName,const FGuid & InPageID,UMetaSoundBuilderBase & Builder,bool bOpenEditor,bool bPostTransaction,bool bSetAuditionPage=true) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678415)

<a id="sym-679923"></a>

## UMetaSoundFactory::FactoryCreateNew

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundFactory.h, строка 41 · prototype

```
UObject * UMetaSoundFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InFeedbackContext)
```

[Разбор связанной реализации](symbols-0679.md#sym-678422)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-679924"></a>

## UMetaSoundSourceFactory::FactoryCreateNew

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundFactory.h, строка 51 · prototype

```
UObject * UMetaSoundSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InFeedbackContext)
```

[Разбор связанной реализации](symbols-0679.md#sym-678424)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-679925"></a>

## Metasound::Editor::FMetaSoundNodeConfigurationCustomization::FMetaSoundNodeConfigurationCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundNodeConfigurationCustomization.h, строка 20 · function

```
Metasound::Editor::FMetaSoundNodeConfigurationCustomization::FMetaSoundNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

AST · строки 20–24

```
21 Инициализирует — : FInstancedStructDataDetails(InStructProperty) , GraphNode(InNode)
23 Пустое тело функции.
```

<a id="sym-679926"></a>

## Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildRowAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundNodeConfigurationCustomization.h, строка 26 · prototype

```
UE_API void Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0679.md#sym-678425)

<a id="sym-679927"></a>

## Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundNodeConfigurationCustomization.h, строка 29 · prototype

```
UE_API void Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0679.md#sym-678426)

<a id="sym-679928"></a>

## IMetaSoundPresetWidgetInterface::GetSupportedMetaSounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundPresetWidgetInterface.h, строка 33 · prototype

```
void IMetaSoundPresetWidgetInterface::GetSupportedMetaSounds(bool & bSupportAllPresets,TArray<TScriptInterface<IMetaSoundDocumentInterface>> & ExcludedMetaSounds,TArray<TScriptInterface<IMetaSoundDocumentInterface>> & IncludedMetaSounds) const
```

Явное объявление · строки 33–33

```
33 Объявляет событие IMetaSoundPresetWidgetInterface::GetSupportedMetaSounds для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-679929"></a>

## IMetaSoundPresetWidgetInterface::OnConstructed

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundPresetWidgetInterface.h, строка 37 · prototype

```
void IMetaSoundPresetWidgetInterface::OnConstructed(UMetaSoundBuilderBase * Builder)
```

Явное объявление · строки 37–37

```
37 Объявляет событие IMetaSoundPresetWidgetInterface::OnConstructed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-679930"></a>

## IMetaSoundPresetWidgetInterface::OnAuditionStateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundPresetWidgetInterface.h, строка 41 · prototype

```
void IMetaSoundPresetWidgetInterface::OnAuditionStateChanged(UAudioComponent * AudioComponent,bool bIsAuditioning)
```

Явное объявление · строки 41–41

```
41 Событие IMetaSoundPresetWidgetInterface::OnAuditionStateChanged допускает переопределение в Blueprint. Нативная точка реализации — OnAuditionStateChanged_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-679931"></a>

## IMetaSoundPresetWidgetInterface::OnInitializingTab

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundPresetWidgetInterface.h, строка 45 · prototype

```
void IMetaSoundPresetWidgetInterface::OnInitializingTab(FMetaSoundTemplateWidgetTabInfo & TabInfo)
```

Явное объявление · строки 45–45

```
45 Объявляет событие IMetaSoundPresetWidgetInterface::OnInitializingTab для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-679932"></a>

## IMetaSoundTemplateWidgetInterface::IsSupportedTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundTemplateWidgetInterface.h, строка 58 · prototype

```
void IMetaSoundTemplateWidgetInterface::IsSupportedTemplate(FName ConfigName,const UMetaSoundBuilderBase * Builder,bool & bOutIsSupported)
```

Явное объявление · строки 58–58

```
58 Объявляет событие IMetaSoundTemplateWidgetInterface::IsSupportedTemplate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-679933"></a>

## IMetaSoundTemplateWidgetInterface::OnAuditionStateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundTemplateWidgetInterface.h, строка 62 · prototype

```
void IMetaSoundTemplateWidgetInterface::OnAuditionStateChanged(UAudioComponent * AudioComponent,bool bIsAuditioning)
```

Явное объявление · строки 62–62

```
62 Объявляет событие IMetaSoundTemplateWidgetInterface::OnAuditionStateChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-679934"></a>

## IMetaSoundTemplateWidgetInterface::OnBuilderSet

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundTemplateWidgetInterface.h, строка 66 · prototype

```
void IMetaSoundTemplateWidgetInterface::OnBuilderSet(UMetaSoundBuilderBase * Builder)
```

Явное объявление · строки 66–66

```
66 Объявляет событие IMetaSoundTemplateWidgetInterface::OnBuilderSet для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-679935"></a>

## IMetaSoundTemplateWidgetInterface::OnInitializingTab

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundTemplateWidgetInterface.h, строка 70 · prototype

```
void IMetaSoundTemplateWidgetInterface::OnInitializingTab(FMetaSoundTemplateWidgetTabInfo & TabInfo)
```

Явное объявление · строки 70–70

```
70 Объявляет событие IMetaSoundTemplateWidgetInterface::OnInitializingTab для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-679936"></a>

## IMetaSoundTemplateWidgetInterface::OnInitializingViewModel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/MetasoundTemplateWidgetInterface.h, строка 74 · prototype

```
void IMetaSoundTemplateWidgetInterface::OnInitializingViewModel(TSubclassOf<UMetaSoundTemplateViewModelBase> & Class)
```

Явное объявление · строки 74–74

```
74 Объявляет событие IMetaSoundTemplateWidgetInterface::OnInitializingViewModel для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-679937"></a>

## UMetaSoundTemplateViewModelBase::ConstructWidgetViewModel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 29 · prototype

```
void UMetaSoundTemplateViewModelBase::ConstructWidgetViewModel(UUserWidget * UserWidget,UMetaSoundBuilderBase & InBuilder,TConstStructView<FMetaSoundFrontendDocumentTemplate> Config,TSubclassOf<UMetaSoundTemplateViewModelBase> VMClass)
```

[Разбор связанной реализации](symbols-0680.md#sym-679086)

Комментарий исходника

```
Constructs a view model
```

<a id="sym-679938"></a>

## UMetaSoundTemplateViewModelBase::IsSupportedTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 35 · prototype

```
UE_API bool UMetaSoundTemplateViewModelBase::IsSupportedTemplate(const UScriptStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0680.md#sym-679087)

<a id="sym-679939"></a>

## UMetaSoundTemplateViewModelBase::GetConstTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 39 · function

```
const TemplateType * UMetaSoundTemplateViewModelBase::GetConstTemplate() const
```

AST · строки 39–46

```
41 Если (Builder)
43   Возвращает Builder->GetConstBuilder().GetConstTemplateAs<TemplateType>()
45 Возвращает nullptr
```

<a id="sym-679940"></a>

## UMetaSoundTemplateViewModelBase::Reload

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 51 · prototype

```
UE_API void UMetaSoundTemplateViewModelBase::Reload()
```

[Разбор связанной реализации](symbols-0680.md#sym-679089)

Комментарий исходника

```
Enables responding to the builder reloading or the model view requiring a full
resynchronization of configuration properties to view (i.e. when user transactions
are applied that require a full resync of the view such as undo, redo, etc.)
```

<a id="sym-679941"></a>

## UMetaSoundTemplateViewModelBase::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 57 · prototype

```
void UMetaSoundTemplateViewModelBase::Initialize(UMetaSoundBuilderBase * InBuilder)
```

[Разбор связанной реализации](symbols-0680.md#sym-679088)

<a id="sym-679942"></a>

## UMetaSoundTemplateViewModelBase::FBuilderListener::FBuilderListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 64 · prototype

```
UMetaSoundTemplateViewModelBase::FBuilderListener::FBuilderListener()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679943"></a>

## UMetaSoundTemplateViewModelBase::FBuilderListener::FBuilderListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 65 · function

```
UMetaSoundTemplateViewModelBase::FBuilderListener::FBuilderListener(UMetaSoundTemplateViewModelBase * InParent)
```

AST · строки 65–68

```
66 Инициализирует — : Parent(InParent)
67 Пустое тело функции.
```

<a id="sym-679944"></a>

## UMetaSoundTemplateViewModelBase::FBuilderListener::~FBuilderListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 70 · prototype

```
UMetaSoundTemplateViewModelBase::FBuilderListener::~FBuilderListener()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-679945"></a>

## UMetaSoundTemplateViewModelBase::FBuilderListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 73 · prototype

```
void UMetaSoundTemplateViewModelBase::FBuilderListener::OnBuilderReloaded(Metasound::Frontend::FDocumentModifyDelegates & OutDelegates)
```

[Разбор связанной реализации](symbols-0680.md#sym-679090)

<a id="sym-679946"></a>

## UMetaSoundTemplateViewModelBase::FBuilderListener::OnTemplateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/MetasoundTemplateViewModelBase.h, строка 74 · prototype

```
void UMetaSoundTemplateViewModelBase::FBuilderListener::OnTemplateChanged(const Metasound::Frontend::FDocumentTemplateChangedArgs & Args)
```

[Разбор связанной реализации](symbols-0680.md#sym-679091)

<a id="sym-679947"></a>

## UMetaSoundRandomizerViewModel::GetIsOneShot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 24 · prototype

```
UE_API bool UMetaSoundRandomizerViewModel::GetIsOneShot() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679093)

<a id="sym-679948"></a>

## UMetaSoundRandomizerViewModel::GetPitch

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 25 · prototype

```
UE_API FVector2f UMetaSoundRandomizerViewModel::GetPitch() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679097)

<a id="sym-679949"></a>

## UMetaSoundRandomizerViewModel::GetSounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 27 · prototype

```
UE_API const TArray<TObjectPtr<USoundWave>> & UMetaSoundRandomizerViewModel::GetSounds() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679094)

<a id="sym-679950"></a>

## UMetaSoundRandomizerViewModel::GetPitchMin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 30 · prototype

```
UE_API float UMetaSoundRandomizerViewModel::GetPitchMin() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679098)

<a id="sym-679951"></a>

## UMetaSoundRandomizerViewModel::GetPitchMax

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 33 · prototype

```
UE_API float UMetaSoundRandomizerViewModel::GetPitchMax() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679099)

<a id="sym-679952"></a>

## UMetaSoundRandomizerViewModel::SetNumSounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 36 · prototype

```
UE_API void UMetaSoundRandomizerViewModel::SetNumSounds(int32 NumSounds)
```

[Разбор связанной реализации](symbols-0680.md#sym-679108)

<a id="sym-679953"></a>

## UMetaSoundRandomizerViewModel::SetPitchMin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 39 · prototype

```
UE_API void UMetaSoundRandomizerViewModel::SetPitchMin(float PitchMin)
```

[Разбор связанной реализации](symbols-0680.md#sym-679106)

<a id="sym-679954"></a>

## UMetaSoundRandomizerViewModel::SetPitchMax

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 42 · prototype

```
UE_API void UMetaSoundRandomizerViewModel::SetPitchMax(float PitchMax)
```

[Разбор связанной реализации](symbols-0680.md#sym-679104)

<a id="sym-679955"></a>

## UMetaSoundRandomizerViewModel::SetIsOneShot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 44 · prototype

```
UE_API void UMetaSoundRandomizerViewModel::SetIsOneShot(bool bInIsOneShot)
```

[Разбор связанной реализации](symbols-0680.md#sym-679100)

<a id="sym-679956"></a>

## UMetaSoundRandomizerViewModel::SetPitch

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 45 · prototype

```
UE_API void UMetaSoundRandomizerViewModel::SetPitch(const FVector2f & InPitch)
```

[Разбор связанной реализации](symbols-0680.md#sym-679102)

<a id="sym-679957"></a>

## UMetaSoundRandomizerViewModel::SetSounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 47 · prototype

```
UE_API void UMetaSoundRandomizerViewModel::SetSounds(TArray<TObjectPtr<USoundWave>> InSounds)
```

[Разбор связанной реализации](symbols-0680.md#sym-679109)

<a id="sym-679958"></a>

## UMetaSoundRandomizerViewModel::IsSupportedTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 49 · prototype

```
UE_API bool UMetaSoundRandomizerViewModel::IsSupportedTemplate(const UScriptStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0680.md#sym-679092)

<a id="sym-679959"></a>

## UMetaSoundRandomizerViewModel::Reload

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 50 · prototype

```
UE_API void UMetaSoundRandomizerViewModel::Reload()
```

[Разбор связанной реализации](symbols-0680.md#sym-679095)

<a id="sym-679960"></a>

## UMetaSoundRandomizerViewModel::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Public/TemplateViewModels/RandomizerConfigurationViewModel.h, строка 53 · prototype

```
void UMetaSoundRandomizerViewModel::OnPropertyChanged(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0680.md#sym-679096)

<a id="sym-679961"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Analysis/MetasoundVertexAnalyzerAudioBusWriter.cpp, строка 13 · function

```
const FName & Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerName()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static const FName AnalyzerName = "UE.Audio.AudioBusWriter";
16 Возвращает AnalyzerName
```

<a id="sym-679962"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Analysis/MetasoundVertexAnalyzerAudioBusWriter.cpp, строка 19 · function

```
const FName & Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetDataType()
```

Границы Ctags · строки 19–22

```
21 Возвращает GetMetasoundDataTypeName<FAudioBuffer>()
```

<a id="sym-679963"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerMemberName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Analysis/MetasoundVertexAnalyzerAudioBusWriter.cpp, строка 24 · function

```
FName Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerMemberName(const Audio::FDeviceId InDeviceID,const uint32 InAudioBusID)
```

AST · строки 24–32

```
26 Объявляет — const FBusAddress BusAddress { .DeviceID = InDeviceID, .AudioBusID = InAudioBusID, };
31 Возвращает FName(BusAddress.ToString())
```

<a id="sym-679964"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::FVertexAnalyzerAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Analysis/MetasoundVertexAnalyzerAudioBusWriter.cpp, строка 34 · function

```
Metasound::Engine::FVertexAnalyzerAudioBusWriter::FVertexAnalyzerAudioBusWriter(const Frontend::FCreateAnalyzerParams & InParams)
```

AST · строки 34–51

```
35 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference)
38 Объявляет — const FBusAddress BusAddress = FBusAddress::FromString(InParams.AnalyzerAddress.AnalyzerMemberName.ToString());
40 Если (FAudioDeviceManager* ADM = FAudioDeviceManager::Get())
42   Если (const FAudioDevice* AudioDevice = ADM->GetAudioDeviceRaw(BusAddress.DeviceID))
44     Объявляет — UAudioBusSubsystem* AudioBusSubsystem = AudioDevice->GetSubsystem<UAudioBusSubsystem>();
46     Объявляет — const int32 Frames = InParams.OperatorSettings.GetNumFramesPerBlock();
47     Объявляет — constexpr int32 Channels = 1;
48     Записывает в AudioBusPatchInput значение AudioBusSubsystem->AddPatchInputForAudioBus(BusAddress.AudioBusID, Frames, Channels)
```

<a id="sym-679965"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Analysis/MetasoundVertexAnalyzerAudioBusWriter.cpp, строка 53 · function

```
void Metasound::Engine::FVertexAnalyzerAudioBusWriter::Execute()
```

AST · строки 53–57

```
55 Объявляет — const FAudioBuffer& AudioBuffer = GetVertexData<FAudioBuffer>();
56 Вызывает AudioBusPatchInput.PushAudio(AudioBuffer.GetData(), AudioBuffer.Num())
```

<a id="sym-679966"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::FBusAddress::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Analysis/MetasoundVertexAnalyzerAudioBusWriter.cpp, строка 59 · function

```
FString Metasound::Engine::FVertexAnalyzerAudioBusWriter::FBusAddress::ToString() const
```

Границы Ctags · строки 59–67

```
61 Возвращает FString::Join(TArray<FString> { FString::FromInt(DeviceID), FString::FromInt(AudioBusID), } , TEXT(","))
```

<a id="sym-679967"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::FBusAddress::FromString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Analysis/MetasoundVertexAnalyzerAudioBusWriter.cpp, строка 69 · function

```
FVertexAnalyzerAudioBusWriter::FBusAddress Metasound::Engine::FVertexAnalyzerAudioBusWriter::FBusAddress::FromString(const FString & InAnalyzerMemberName)
```

Границы Ctags · строки 69–81

```
71 Объявляет — FBusAddress BusAddress;
73 Объявляет — TArray<FString> Tokens;
74 Если (ensure(InAnalyzerMemberName.ParseIntoArray(Tokens, TEXT(",")) == 2))
76   Записывает в BusAddress.DeviceID значение FCString::Atoi(*Tokens[0])
77   Записывает в BusAddress.AudioBusID значение FCString::Atoi(*Tokens[1])
80 Возвращает BusAddress
```

<a id="sym-679968"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FormatLiteralArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 37 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FormatLiteralArray(const FMetasoundFrontendLiteral & Literal,FStringBuilderBase & OutBuilder)
```

AST · строки 37–56

```
39 Если (Literal.GetArrayNum() == 0)
41   Обновляет OutBuilder операцией += с TEXT(" )")
42   Завершает вызов без значения
45 Обновляет OutBuilder операцией += с TEXT("\n\t\t{")
47 Объявляет — TArray<EntryType> ArrayEntries;
48 Объявляет — TArray<int32> Entries;
49 Вызывает ensure(Literal.TryGet(ArrayEntries))
50 Перебор — for (EntryType& Entry : ArrayEntries)
52   Вызывает OutBuilder.Appendf(TEXT("\n\t\t\t%s,"), *LexToString(Entry))
55 Обновляет OutBuilder операцией += с TEXT("\n\t\t})\n\t")
```

<a id="sym-679969"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FormatLiteralArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 59 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FormatLiteralArray(const FMetasoundFrontendLiteral & Literal,FStringBuilderBase & OutBuilder,TFunctionRef<FString (EntryType &)> GetEntryString)
```

AST · строки 59–78

```
61 Если (Literal.GetArrayNum() == 0)
63   Обновляет OutBuilder операцией += с TEXT(" )")
64   Завершает вызов без значения
67 Обновляет OutBuilder операцией += с TEXT("\n\t\t{")
69 Объявляет — TArray<EntryType> ArrayEntries;
70 Вызывает ensure(Literal.TryGet(ArrayEntries))
71 Перебор — for (EntryType& Entry : ArrayEntries)
73   Объявляет — const FString EntryString = GetEntryString(Entry);
74   Вызывает OutBuilder.Appendf(TEXT("\n\t\t\t%s,"), *EntryString)
77 Обновляет OutBuilder операцией += с TEXT("\n\t\t})\n\t")
```

<a id="sym-679970"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::CacheDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 115 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::CacheDependencies()
```

AST · строки 115–121

```
117 Вызывает Algo::Transform(Layer.Dependencies, ClassIDToInfo, [](const FMetasoundFrontendClass& Dependency) { return TPair<FGuid, FConfigClassInfo>(Dependency.ID, FConfigClassInfo { &Dependency }); })
```

<a id="sym-679971"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::CacheDependencies::__anona22ebad70102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 118 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::CacheDependencies::__anona22ebad70102(const FMetasoundFrontendClass& Dependency)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — []
119 Возвращает TPair<FGuid, FConfigClassInfo>(Dependency.ID, FConfigClassInfo { &Dependency })
```

<a id="sym-679972"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FindConnectedInputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 123 · function

```
FName Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FindConnectedInputName(const FGuid & InTemplateNodeID)
```

AST · строки 123–141

```
125 Перебор — for (const FMetasoundFrontendEdge& Edge : Layer.Graph.Edges)
127   Если (Edge.ToNodeID == InTemplateNodeID)
129     Объявляет — auto IsInput = [&Edge](const FMetasoundFrontendClassInput& Input) { return Input.NodeID == Edge.FromNodeID; };
133     Если (const FMetasoundFrontendClassInput* Input = Layer.Inputs.FindByPredicate(IsInput))
135       Возвращает Input->Name
140 Возвращает NAME_None
```

<a id="sym-679973"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FindConnectedInputName::__anona22ebad70202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 130 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FindConnectedInputName::__anona22ebad70202(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [&Edge]
131 Возвращает Input.NodeID == Edge.FromNodeID
```

<a id="sym-679974"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::CacheInputNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 144 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::CacheInputNodes()
```

AST · строки 144–162

```
146 Объявляет — using namespace Frontend;
148 Перебор — for (const FMetasoundFrontendNode& Node: Layer.Graph.Nodes)
150   Если (const FConfigClassInfo* ClassInfo = ClassIDToInfo.Find(Node.ClassID))
152     Если (ClassInfo->Class->Metadata.GetClassName() == FInputNodeTemplate::GetChecked().GetClassName())
154       Объявляет — const FName InputName = FindConnectedInputName(Node.GetID());
155       Если (!InputName.IsNone())
157         Вызывает TemplateNodeIDToInputName.Add(Node.GetID(), InputName)
```

<a id="sym-679975"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FindOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 165 · function

```
const FMetasoundFrontendClassOutput * Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FindOutput(const FGuid & InNodeID) const
```

AST · строки 165–179

```
167 Объявляет — auto IsOutput = [&InNodeID](const FMetasoundFrontendClassOutput& Output) { return Output.NodeID == InNodeID; };
168 Если (const FMetasoundFrontendClassOutput* Output = Layer.Outputs.FindByPredicate(IsOutput))
170   Возвращает Output
173 Если (const FMetasoundFrontendClassOutput* Output = InterfaceOutputs.FindByPredicate(IsOutput))
175   Возвращает Output
178 Возвращает nullptr
```

<a id="sym-679976"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FindOutput::__anona22ebad70302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 167 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FindOutput::__anona22ebad70302(const FMetasoundFrontendClassOutput& Output)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [&InNodeID]
167 Возвращает Output.NodeID == InNodeID
```

<a id="sym-679977"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FormatDefaultCode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 181 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FormatDefaultCode(const FMetasoundFrontendLiteral & Literal,FStringBuilderBase & OutBuilder)
```

AST · строки 181–265

```
183 Вызывает OutBuilder.Append(TEXT("MakeFrontendLiteral("))
185 Объявляет — auto FormatAsLoadedPath = [](const FString& InPathString) { return FString::Printf(TEXT("FSoftObjectPath(TEXT(\"%s\")).TryLoad()"), *InPathString); };
190 Выбор ветви — switch (Literal.GetType())
192   Ветка EMetasoundFrontendLiteralType::Boolean
193   Ветка EMetasoundFrontendLiteralType::Integer
195     Вызывает OutBuilder.Appendf(TEXT("%s) "), *Literal.ToString())
197     Выходит из ближайшего цикла или switch — break;
199   Ветка EMetasoundFrontendLiteralType::Float
201     Объявляет — float Value = 0.f;
202     Вызывает ensure(Literal.TryGet(Value))
203     Вызывает OutBuilder.Appendf(TEXT("%sf) "), *FString::SanitizeFloat(Value))
205     Выходит из ближайшего цикла или switch — break;
207   Ветка EMetasoundFrontendLiteralType::String
209     Вызывает OutBuilder.Appendf(TEXT("TEXT(\"%s\")) "), *Literal.ToString())
211     Выходит из ближайшего цикла или switch — break;
213   Ветка EMetasoundFrontendLiteralType::UObject
215     Вызывает OutBuilder.Appendf(TEXT("%s) "), *FormatAsLoadedPath(Literal.ToString()))
217     Выходит из ближайшего цикла или switch — break;
219   Ветка EMetasoundFrontendLiteralType::BooleanArray
221     Вызывает FormatLiteralArray<bool>(Literal, OutBuilder)
223     Выходит из ближайшего цикла или switch — break;
225   Ветка EMetasoundFrontendLiteralType::IntegerArray
227     Вызывает FormatLiteralArray<int32>(Literal, OutBuilder)
229     Выходит из ближайшего цикла или switch — break;
231   Ветка EMetasoundFrontendLiteralType::FloatArray
233     Вызывает FormatLiteralArray<float>(Literal, OutBuilder, [&](float& Value) { return FString::SanitizeFloat(Value); })
238     Выходит из ближайшего цикла или switch — break;
240   Ветка EMetasoundFrontendLiteralType::StringArray
242     Вызывает FormatLiteralArray<FString>(Literal, OutBuilder)
244     Выходит из ближайшего цикла или switch — break;
246   Ветка EMetasoundFrontendLiteralType::UObjectArray
248     Вызывает FormatLiteralArray<UObject*>(Literal, OutBuilder, [&](UObject*& Object) { const FSoftObjectPath Path(Object); return FormatAsLoadedPath(Path.ToString()); })
254     Выходит из ближайшего цикла или switch — break;
256   Ветка EMetasoundFrontendLiteralType::None
257   Ветка EMetasoundFrontendLiteralType::NoneArray
258   Ветка EMetasoundFrontendLiteralType::Invalid
260     Обновляет OutBuilder операцией += с TEXT(")")
262   Ветка default
263     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-679978"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FormatDefaultCode::__anona22ebad70402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 186 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FormatDefaultCode::__anona22ebad70402(const FString& InPathString)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — []
187 Возвращает FString::Printf(TEXT("FSoftObjectPath(TEXT(\"%s\")).TryLoad()"), *InPathString)
```

<a id="sym-679979"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FormatDefaultCode::__anona22ebad70502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 234 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FormatDefaultCode::__anona22ebad70502(float& Value)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [&]
235 Возвращает FString::SanitizeFloat(Value)
```

<a id="sym-679980"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FormatDefaultCode::__anona22ebad70602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 249 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FormatDefaultCode::__anona22ebad70602(UObject*& Object)
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [&]
250 Объявляет — const FSoftObjectPath Path(Object);
251 Возвращает FormatAsLoadedPath(Path.ToString())
```

<a id="sym-679981"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 267 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables()
```

AST · строки 267–378

```
269 Если (Layer.Graph.Variables.IsEmpty())
271   Завершает вызов без значения
274 Записывает в VariableCode значение TEXT("\n// Variables\n")
275 Обновляет VariableCode операцией += с TEXT(".Add<FDC::FVariable>(\n{\n")
277 Перебор — for (const FMetasoundFrontendVariable& Variable : Layer.Graph.Variables)
281   Обновляет VariableCode операцией += с TEXT("\t{ ")
283   Вызывает VariableCode.Appendf(TEXT(".Name = \"%s\", "), *Variable.Name.ToString())
284   Вызывает VariableCode.Appendf(TEXT(".DataType = \"%s\", "), *Variable.TypeName.ToString())
285   Вызывает VariableCode.Appendf(TEXT(".DefaultValue = "))
285   Вызывает FormatDefaultCode(Variable.Literal, VariableCode)
287   Обновляет VariableCode операцией += с TEXT("},\n")
290 Обновляет VariableCode операцией += с TEXT("})")
293 Объявляет — bool bHasSetNodes = false;
294 Объявляет — bool bHasGetNodes = false;
295 Объявляет — bool bHasGetDelayedNodes = false;
297 Записывает в VariableSetNodeCode значение TEXT("\n// Variable Set Nodes\n")
298 Обновляет VariableSetNodeCode операцией += с TEXT(".Add<FDC::FVariableSetNode>(\n{\n")
300 Записывает в VariableGetNodeCode значение TEXT("\n// Variable Get Nodes\n")
301 Обновляет VariableGetNodeCode операцией += с TEXT(".Add<FDC::FVariableGetNode>(\n{\n")
303 Записывает в VariableGetDelayedNodeCode значение TEXT("\n// Variable Get Delayed Nodes\n")
304 Обновляет VariableGetDelayedNodeCode операцией += с TEXT(".Add<FDC::FVariableGetDelayedNode>(\n{\n")
306 Объявляет — auto CacheNodeInfo = [this](const FString& BaseName, const FMetasoundFrontendNode& Node) { int32 Index = 0; FString FullName = BaseName; while (NodeInstanceNames.Contains(FullName)) { FullName = FString::Printf(TEXT("%s_%i"), *BaseName, ++Index); } NodeInstanceNames.Add(FullName); NodeIDToInfo.Add(Node.GetID(), FConfigNodeInfo { .InstanceName = FullName, .Node = &Node }); return FullName; };
319 Перебор — for (const FMetasoundFrontendVariable& Variable : Layer.Graph.Variables)
321   Объявляет — auto ReflectVariableNode = [&](const FGuid& InNodeID, FStringBuilderBase& OutCode, bool& bOutHasNodes, const TCHAR* StructName) { auto IsNodeWithID = [&InNodeID](const FMetasoundFrontendNode& Node) { return Node.GetID() == InNodeID; }; if (const FMetasoundFrontendNode* Node = Layer.Graph.Nodes.FindByPredicate(IsNodeWithID)) { FVector2D Location = FVector2D::Zero(); if (!Node->Style.Display.Locations.IsEmpty()) { Location = Node->Style.Display.Locations.Array().Last().Value; } const FString NodeName = CacheNodeInfo(FString::Printf(TEXT("%s_%s"), StructName, *Variable.Name.ToString()), *Node); bOutHasNodes = true; OutCode.Appendf( TEXT("\t{ .Name = \"%s\", .VariableName = \"%s\", .Location = FVector2D(%sf, %sf) },\n"), *NodeName, *Variable.Name.ToString(), *FString::SanitizeFloat(Location.X), *FString::SanitizeFloat(Location.Y) ); } };
345   Если (Variable.MutatorNodeID.IsValid())
347     Вызывает ReflectVariableNode(Variable.MutatorNodeID, VariableSetNodeCode, bHasSetNodes, TEXT("Set"))
351   Перебор — for (const FGuid& AccessorID : Variable.AccessorNodeIDs)
353     Вызывает ReflectVariableNode(AccessorID, VariableGetNodeCode, bHasGetNodes, TEXT("Get"))
357   Перебор — for (const FGuid& DeferredID : Variable.DeferredAccessorNodeIDs)
359     Вызывает ReflectVariableNode(DeferredID, VariableGetDelayedNodeCode, bHasGetDelayedNodes, TEXT("GetDelayed"))
363 Объявляет — auto FinishCode = [](bool bHadContent, FStringBuilderBase& CodeBuilder) { if (bHadContent) { CodeBuilder += TEXT("})"); } else { CodeBuilder = { }; } };
375 Вызывает FinishCode(bHasSetNodes, VariableSetNodeCode)
376 Вызывает FinishCode(bHasGetNodes, VariableGetNodeCode)
377 Вызывает FinishCode(bHasGetDelayedNodes, VariableGetDelayedNodeCode)
```

<a id="sym-679982"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables::__anona22ebad70702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 307 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables::__anona22ebad70702(const FString& BaseName, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 307–317

```
306 Захват лямбды — [this]
308 Объявляет — int32 Index = 0;
309 Объявляет — FString FullName = BaseName;
310 Цикл с условием — while (NodeInstanceNames.Contains(FullName))
312   Записывает в FullName значение FString::Printf(TEXT("%s_%i"), *BaseName, ++Index)
314 Вызывает NodeInstanceNames.Add(FullName)
315 Вызывает NodeIDToInfo.Add(Node.GetID(), FConfigNodeInfo { .InstanceName = FullName, .Node = &Node })
316 Возвращает FullName
```

<a id="sym-679983"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables::__anona22ebad70802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 322 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables::__anona22ebad70802(const FGuid& InNodeID, FStringBuilderBase& OutCode, bool& bOutHasNodes, const TCHAR* StructName)
```

Лямбда AST · строки 322–342

```
321 Захват лямбды — [&]
323 Объявляет — auto IsNodeWithID = [&InNodeID](const FMetasoundFrontendNode& Node) { return Node.GetID() == InNodeID; };
324 Если (const FMetasoundFrontendNode* Node = Layer.Graph.Nodes.FindByPredicate(IsNodeWithID))
326   Объявляет — FVector2D Location = FVector2D::Zero();
327   Если (!Node->Style.Display.Locations.IsEmpty())
329     Записывает в Location значение Node->Style.Display.Locations.Array().Last().Value
332   Объявляет — const FString NodeName = CacheNodeInfo(FString::Printf(TEXT("%s_%s"), StructName, *Variable.Name.ToString()), *Node);
333   Записывает в bOutHasNodes значение true
334   Вызывает OutCode.Appendf( TEXT("\t{ .Name = \"%s\", .VariableName = \"%s\", .Location = FVector2D(%sf, %sf) },\n"), *NodeName, *Variable.Name.ToString(), *FString::SanitizeFloat(Location.X), *FString::SanitizeFloat(Location.Y) )
```

<a id="sym-679984"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables::__anona22ebad70802::__anona22ebad70902

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 323 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables::__anona22ebad70802::__anona22ebad70902(const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [&InNodeID]
323 Возвращает Node.GetID() == InNodeID
```

<a id="sym-679985"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables::__anona22ebad70a02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 364 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectVariables::__anona22ebad70a02(bool bHadContent, FStringBuilderBase& CodeBuilder)
```

Лямбда AST · строки 364–373

```
363 Захват лямбды — []
365 Если (bHadContent)
367   Обновляет CodeBuilder операцией += с TEXT("})")
369 Иначе
371   Записывает в CodeBuilder значение { }
```

<a id="sym-679986"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 382 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges()
```

AST · строки 382–488

```
384 Если (Layer.Graph.Edges.IsEmpty())
386   Завершает вызов без значения
389 Объявляет — bool bHasNodeEdges = false;
390 Записывает в EdgesCode значение TEXT("\n// Edges\n")
391 Обновляет EdgesCode операцией += с TEXT(".Add<FDC::FEdge>(\n{\n")
393 Объявляет — bool bHasOutputEdges = false;
394 Записывает в OutputEdgesCode значение TEXT("\n// Output Edges\n")
395 Обновляет OutputEdgesCode операцией += с TEXT(".Add<FDC::FEdgeToOutput>(\n{\n")
397 Перебор — for (const FMetasoundFrontendEdge& Edge : Layer.Graph.Edges)
404   Если (TemplateNodeIDToInputName.Contains(Edge.ToNodeID))
406     Переходит к следующей итерации — continue;
409   Если (const FConfigNodeInfo* FromNodeInfo = NodeIDToInfo.Find(Edge.FromNodeID))
411     Объявляет — const FMetasoundFrontendNode* FromNode = FromNodeInfo->Node;
412     Вызывает check(FromNode)
414     Объявляет — auto IsFromVertex = [&Edge](const FMetasoundFrontendVertex& Vertex) { return Vertex.VertexID == Edge.FromVertexID; };
415     Объявляет — const FMetasoundFrontendVertex* FromVertex = FromNode->Interface.Outputs.FindByPredicate(IsFromVertex);
416     Если (!FromVertex)
418       Переходит к следующей итерации — continue;
421     Если (const FConfigNodeInfo* ToNodeInfo = NodeIDToInfo.Find(Edge.ToNodeID))
423       Объявляет — auto GetClassInfoIfOfType = [this](const FConfigNodeInfo& NodeInfo, EMetasoundFrontendClassType Type) -> const FConfigClassInfo* { check(NodeInfo.Node); if (const FConfigClassInfo* ClassInfo = ClassIDToInfo.Find(NodeInfo.Node->ClassID)) { const FMetasoundFrontendClass* Class = ClassInfo->Class; check(Class); if (Class && Class->Metadata.GetType() == Type) { return ClassInfo; } } return nullptr; };
437       Если (const FConfigClassInfo* ClassInfo = GetClassInfoIfOfType(*ToNodeInfo, EMetasoundFrontendClassType::Output))
439         Если (const FMetasoundFrontendClassOutput* Output = FindOutput(Edge.ToNodeID))
441           Записывает в bHasOutputEdges значение true
442           Вызывает OutputEdgesCode.Appendf( TEXT("\t{ .Node = \"%s\", .NodeOutput = \"%s\", .GraphOutput = \"%s\" },\n"), *ToNodeInfo->InstanceName, *FromVertex->Name.ToString(), *Output->Name.ToString() )
449         Переходит к следующей итерации — continue;
452       Объявляет — const FMetasoundFrontendNode* ToNode = ToNodeInfo->Node;
453       Вызывает check(ToNode)
455       Объявляет — auto IsToVertex = [&Edge](const FMetasoundFrontendVertex& Vertex) { return Vertex.VertexID == Edge.ToVertexID; };
456       Объявляет — const FMetasoundFrontendVertex* ToVertex = ToNode->Interface.Inputs.FindByPredicate(IsToVertex);
457       Если (!ToVertex)
459         Переходит к следующей итерации — continue;
462       Записывает в bHasNodeEdges значение true
463       Вызывает EdgesCode.Appendf( TEXT("\t{ .OutputNode = \"%s\", .Output = \"%s\", .InputNode = \"%s\", .Input = \"%s\" },\n"), *FromNodeInfo->InstanceName, *FromVertex->Name.ToString(), *ToNodeInfo->InstanceName, *ToVertex->Name.ToString() )
474 Объявляет — auto FinishEdgeCode = [](bool bHadContent, FStringBuilderBase& CodeBuilder) { if (bHadContent) { CodeBuilder += TEXT("})"); } else { CodeBuilder = { }; } };
486 Вызывает FinishEdgeCode(bHasNodeEdges, EdgesCode)
487 Вызывает FinishEdgeCode(bHasOutputEdges, OutputEdgesCode)
```

<a id="sym-679987"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges::__anona22ebad70b02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 414 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges::__anona22ebad70b02(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — [&Edge]
414 Возвращает Vertex.VertexID == Edge.FromVertexID
```

<a id="sym-679988"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges::__anona22ebad70c02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 424 · function

```
const FConfigClassInfo * Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges::__anona22ebad70c02(const FConfigNodeInfo& NodeInfo, EMetasoundFrontendClassType Type)
```

Лямбда AST · строки 424–436

```
423 Захват лямбды — [this]
425 Вызывает check(NodeInfo.Node)
426 Если (const FConfigClassInfo* ClassInfo = ClassIDToInfo.Find(NodeInfo.Node->ClassID))
428   Объявляет — const FMetasoundFrontendClass* Class = ClassInfo->Class;
429   Вызывает check(Class)
430   Если (Class && Class->Metadata.GetType() == Type)
432     Возвращает ClassInfo
435 Возвращает nullptr
```

<a id="sym-679989"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges::__anona22ebad70d02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 455 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges::__anona22ebad70d02(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 455–455

```
455 Захват лямбды — [&Edge]
455 Возвращает Vertex.VertexID == Edge.ToVertexID
```

<a id="sym-679990"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges::__anona22ebad70e02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 475 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectEdges::__anona22ebad70e02(bool bHadContent, FStringBuilderBase& CodeBuilder)
```

Лямбда AST · строки 475–484

```
474 Захват лямбды — []
476 Если (bHadContent)
478   Обновляет CodeBuilder операцией += с TEXT("})")
480 Иначе
482   Записывает в CodeBuilder значение { }
```

<a id="sym-679991"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectInterfaces

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 490 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectInterfaces()
```

AST · строки 490–563

```
492 Объявляет — using namespace Frontend;
494 Если (Layer.Inputs.IsEmpty() && Layer.Outputs.IsEmpty())
496   Завершает вызов без значения
499 Объявляет — TSet<FMetasoundFrontendVersion> Interfaces;
501 Объявляет — IInterfaceRegistry& InterfaceRegistry = IInterfaceRegistry::Get();
503 Объявляет — auto GetMemberInterface = [&InterfaceRegistry](FName MemberName) -> TOptional<FMetasoundFrontendVersion> { FName InterfaceNamespace; FName ParamName; Audio::FParameterPath::SplitName(MemberName, InterfaceNamespace, ParamName); if (!InterfaceNamespace.IsNone()) { FMetasoundFrontendVersion InterfaceVersion; const bool bFoundVersion = ISearchEngine::Get().FindHighestInterfaceVersion(InterfaceNamespace, InterfaceVersion); if (bFoundVersion) { return InterfaceVersion; } } return { }; };
522 Цикл — for (int32 Index = Layer.Inputs.Num() - 1; Index >= 0; --Index)
524   Объявляет — FMetasoundFrontendClassInput& Input = Layer.Inputs[Index];
525   Объявляет — TOptional<FMetasoundFrontendVersion> InterfaceVersion = GetMemberInterface(Input.Name);
526   Если (InterfaceVersion.IsSet() && InterfaceRegistry.ContainsInput(InterfaceVersion.GetValue(), Input))
528     Вызывает Interfaces.Add(InterfaceVersion.GetValue())
529     Вызывает Layer.Inputs.RemoveAtSwap(Index, EAllowShrinking::No)
532 Вызывает Layer.Inputs.Shrink()
534 Цикл — for (int32 Index = Layer.Outputs.Num() - 1; Index >= 0; --Index)
536   Объявляет — FMetasoundFrontendClassOutput& Output = Layer.Outputs[Index];
537   Объявляет — TOptional<FMetasoundFrontendVersion> InterfaceVersion = GetMemberInterface(Output.Name);
538   Если (InterfaceVersion.IsSet() && InterfaceRegistry.ContainsOutput(InterfaceVersion.GetValue(), Output))
540     Вызывает Interfaces.Add(InterfaceVersion.GetValue())
541     Вызывает InterfaceOutputs.Add(MoveTemp(Layer.Outputs[Index]))
542     Вызывает Layer.Outputs.RemoveAtSwap(Index, EAllowShrinking::No)
545 Вызывает Layer.Outputs.Shrink()
547 Если (!Interfaces.IsEmpty())
549   Записывает в InterfaceCode значение TEXT("\n// Interfaces\n")
550   Обновляет InterfaceCode операцией += с TEXT(".Add<FDC::FInterface>(\n{\n")
551   Перебор — for (const FMetasoundFrontendVersion& Version : Interfaces)
553     Обновляет InterfaceCode операцией += с FString::Format(TEXT("\t{ .Version = { .Name = \"{0}\", .Number = { .Major = {1}, .Minor = {2} } } },\n"), { *Version.Name.ToString(), Version.Number.Major, Version.Number.Minor })
561   Обновляет InterfaceCode операцией += с TEXT("})")
```

<a id="sym-679992"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectInterfaces::__anona22ebad70f02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 504 · function

```
TOptional<FMetasoundFrontendVersion> Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectInterfaces::__anona22ebad70f02(FName MemberName)
```

Лямбда AST · строки 504–520

```
503 Захват лямбды — [&InterfaceRegistry]
505 Объявляет — FName InterfaceNamespace;
506 Объявляет — FName ParamName;
507 Вызывает Audio::FParameterPath::SplitName(MemberName, InterfaceNamespace, ParamName)
509 Если (!InterfaceNamespace.IsNone())
511   Объявляет — FMetasoundFrontendVersion InterfaceVersion;
512   Объявляет — const bool bFoundVersion = ISearchEngine::Get().FindHighestInterfaceVersion(InterfaceNamespace, InterfaceVersion);
513   Если (bFoundVersion)
515     Возвращает InterfaceVersion
519 Возвращает { }
```

<a id="sym-679993"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 565 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectInputs()
```

AST · строки 565–602

```
567 Если (Layer.Inputs.IsEmpty())
569   Завершает вызов без значения
572 Записывает в InputCode значение TEXT("\n// Inputs\n")
573 Обновляет InputCode операцией += с TEXT(".Add<FDC::FInput>(\n{\n")
575 Объявляет — FMetaSoundAssetManager& AssetManager = FMetaSoundAssetManager::GetChecked();
576 Перебор — for (FMetasoundFrontendClassInput& Input : Layer.Inputs)
581   Объявляет — FMetasoundFrontendLiteral InitValue = FMetasoundFrontendLiteral::GetInvalid();
582   Вызывает Input.IterateDefaults([&InitValue](const FGuid& PageID, FMetasoundFrontendLiteral& Literal) { if (PageID == Frontend::DefaultPageID || !InitValue.IsValid()) { InitValue = MoveTemp(Literal); } })
590   Обновляет InputCode операцией += с TEXT("\t{ ")
592   Вызывает InputCode.Appendf(TEXT(".Name = \"%s\", "), *Input.Name.ToString())
593   Вызывает InputCode.Appendf(TEXT(".DataType = \"%s\", "), *Input.TypeName.ToString())
594   Вызывает InputCode.Appendf(TEXT(".DefaultValue = "))
594   Вызывает FormatDefaultCode(InitValue, InputCode)
595   Вызывает InputCode.Appendf(TEXT(".bIsConstructorInput = %s"), Input.AccessType == EMetasoundFrontendVertexAccessType::Value ? TEXT("true") : TEXT("false"))
597   Обновляет InputCode операцией += с TEXT("},\n")
601 Обновляет InputCode операцией += с TEXT("})")
```

<a id="sym-679994"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectInputs::__anona22ebad71002

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 583 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectInputs::__anona22ebad71002(const FGuid& PageID, FMetasoundFrontendLiteral& Literal)
```

Лямбда AST · строки 583–588

```
582 Захват лямбды — [&InitValue]
584 Если (PageID == Frontend::DefaultPageID || !InitValue.IsValid())
586   Записывает в InitValue значение MoveTemp(Literal)
```

<a id="sym-679995"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodeInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 604 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodeInputDefaults()
```

AST · строки 604–637

```
606 Объявляет — TStringBuilder<0> LiteralsCode;
608 Перебор — for (const FMetasoundFrontendNode& Node : Layer.Graph.Nodes)
610   Если (const FConfigNodeInfo* NodeInfo = NodeIDToInfo.Find(Node.GetID()))
612     Перебор — for (const FMetasoundFrontendVertexLiteral& VertexLiteral : Node.InputLiterals)
614       Объявляет — auto IsVertexWithID = [&VertexLiteral](const FMetasoundFrontendVertex& Vertex) { return Vertex.VertexID == VertexLiteral.VertexID; };
615       Если (const FMetasoundFrontendVertex* InputVertex = Node.Interface.Inputs.FindByPredicate(IsVertexWithID))
617         Обновляет LiteralsCode операцией += с TEXT("\t{ ")
619         Вызывает LiteralsCode.Appendf(TEXT(".Node = \"%s\", "), *NodeInfo->InstanceName)
620         Вызывает LiteralsCode.Appendf(TEXT(".Input = \"%s\", "), *InputVertex->Name.ToString())
621         Вызывает LiteralsCode.Appendf(TEXT(".Value = "))
621         Вызывает FormatDefaultCode(VertexLiteral.Value, LiteralsCode)
623         Обновляет LiteralsCode операцией += с TEXT("},\n")
629 Объявляет — FStringView LiteralsView = LiteralsCode.ToView();
630 Если (!LiteralsView.IsEmpty())
632   Записывает в NodeInputDefaultsCode значение TEXT("\n// Node Input Defaults\n")
633   Обновляет NodeInputDefaultsCode операцией += с TEXT(".Set<FDC::FNodeInputDefault>(\n{\n")
634   Обновляет NodeInputDefaultsCode операцией += с LiteralsView
635   Обновляет NodeInputDefaultsCode операцией += с TEXT("})")
```

<a id="sym-679996"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodeInputDefaults::__anona22ebad71102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 614 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodeInputDefaults::__anona22ebad71102(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 614–614

```
614 Захват лямбды — [&VertexLiteral]
614 Возвращает Vertex.VertexID == VertexLiteral.VertexID
```

<a id="sym-679997"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 639 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodes()
```

AST · строки 639–789

```
641 Объявляет — using namespace Frontend;
643 Если (Layer.Graph.Nodes.IsEmpty())
645   Завершает вызов без значения
648 Объявляет — auto CacheNodeInfo = [this](const FString& BaseName, const FMetasoundFrontendNode& Node) { int32 Index = 0; FString FullName = BaseName; while (NodeInstanceNames.Contains(FullName)) { FullName = FString::Printf(TEXT("%s_%i"), *BaseName, ++Index); } NodeInstanceNames.Add(FullName); NodeIDToInfo.Add(Node.GetID(), FConfigNodeInfo { .InstanceName = FullName, .Node = &Node }); return FullName; };
662 Записывает в NodeCode значение TEXT("\n// Nodes\n")
663 Обновляет NodeCode операцией += с TEXT(".Add<FDC::FNode>(\n{\n")
665 Ветка препроцессора — #if WITH_EDITORONLY_DATA
666   Записывает в InputNodeCode значение TEXT("\n// Input (Template) Nodes\n")
667   Обновляет InputNodeCode операцией += с TEXT(".Add<FDC::FInputNode>(\n{\n")
670 Объявляет — bool bHasNodes = false;
671 Объявляет — bool bHasInputNodes = false;
672 Объявляет — FMetaSoundAssetManager& AssetManager = FMetaSoundAssetManager::GetChecked();
673 Перебор — for (const FMetasoundFrontendNode& Node : Layer.Graph.Nodes)
675   Если (const FConfigClassInfo* ClassInfo = ClassIDToInfo.Find(Node.ClassID))
677     Объявляет — const FMetasoundFrontendClass* Class = ClassInfo->Class;
678     Вызывает check(Class)
680     Объявляет — FVector2D Location = FVector2D::Zero();
681     Если (!Node.Style.Display.Locations.IsEmpty())
683       Записывает в Location значение Node.Style.Display.Locations.Array().Last().Value
686     Объявляет — const FMetasoundFrontendClassName& ClassName = Class->Metadata.GetClassName();
687     Объявляет — const EMetasoundFrontendClassType ClassType = Class->Metadata.GetType();
688     Выбор ветви — switch (ClassType)
690       Ветка EMetasoundFrontendClassType::Template
692         Если (ClassName != FInputNodeTemplate::GetChecked().ClassName)
694           Вызывает UE_LOGF(LogMetaSound, Error, "Template node of class '%ls' currently not supported for configuration reflection" , *Class->Metadata.GetClassName().ToString())
697           Переходит к следующей итерации — continue;
700         Если (const FName* InputName = TemplateNodeIDToInputName.Find(Node.GetID()))
702           Записывает в bHasInputNodes значение true
703           Вызывает InputNodeCode.Appendf( TEXT("\t{ .NodeName = \"%s\", .InputName = \"%s\", .Location = FVector2D(%sf, %sf) },\n"), *CacheNodeInfo(InputName->ToString(), Node), *InputName->ToString(), *FString::SanitizeFloat(Location.X), *FString::SanitizeFloat(Location.Y) )
712         Выходит из ближайшего цикла или switch — break;
714       Ветка EMetasoundFrontendClassType::External
716         Объявляет — FString ClassString;
717         Объявляет — FString BaseName;
718         Если (AssetManager.IsAssetClass(Class->Metadata))
720           Объявляет — const FTopLevelAssetPath AssetPath = AssetManager.FindAssetPath(FMetaSoundAssetKey(Class->Metadata));
721           Вызывает check(AssetPath.IsValid())
723           Записывает в BaseName значение AssetPath.GetAssetName().ToString()
724           Записывает в ClassString значение FString::Printf(TEXT(".AssetPath = FTopLevelAssetPath(TEXT(\"%s\"))"), *AssetPath.ToString())
726         Иначе
728           Записывает в BaseName значение ClassName.Name.ToString()
729           Записывает в ClassString значение FString::Printf(TEXT(".ClassName = { \"%s\", \"%s\", \"%s\" }"), *ClassName.Namespace.ToString(), *ClassName.Name.ToString(), *ClassName.Variant.ToString() )
736         Записывает в bHasNodes значение true
737         Вызывает NodeCode.Appendf( TEXT("\t{ .Name = \"%s\", %s, .Location = FVector2D(%sf, %sf) },\n"), *CacheNodeInfo(BaseName, Node), *ClassString, *FString::SanitizeFloat(Location.X), *FString::SanitizeFloat(Location.Y) )
744         Выходит из ближайшего цикла или switch — break;
747       Ветка EMetasoundFrontendClassType::Input
748       Ветка EMetasoundFrontendClassType::Output
750         Объявляет — FString NodeName = FString::Printf(TEXT("%s_%s"), LexToString(ClassType), *Node.Name.ToString());
754         Вызывает CacheNodeInfo(NodeName, Node)
756         Выходит из ближайшего цикла или switch — break;
758       Ветка EMetasoundFrontendClassType::Variable
759       Ветка EMetasoundFrontendClassType::VariableAccessor
760       Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
761       Ветка EMetasoundFrontendClassType::VariableMutator
765         Выходит из ближайшего цикла или switch — break;
767       Ветка default
769         Выходит из ближайшего цикла или switch — break;
775 Объявляет — auto FinishNodeCode = [](bool bHadContent, FStringBuilderBase& CodeBuilder) { if (bHadContent) { CodeBuilder += TEXT("})"); } else { CodeBuilder = { }; } };
787 Вызывает FinishNodeCode(bHasNodes, NodeCode)
788 Вызывает FinishNodeCode(bHasInputNodes, InputNodeCode)
```

<a id="sym-679998"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodes::__anona22ebad71202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 649 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodes::__anona22ebad71202(const FString& BaseName, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 649–660

```
648 Захват лямбды — [this]
650 Объявляет — int32 Index = 0;
651 Объявляет — FString FullName = BaseName;
652 Цикл с условием — while (NodeInstanceNames.Contains(FullName))
654   Записывает в FullName значение FString::Printf(TEXT("%s_%i"), *BaseName, ++Index)
656 Вызывает NodeInstanceNames.Add(FullName)
657 Вызывает NodeIDToInfo.Add(Node.GetID(), FConfigNodeInfo { .InstanceName = FullName, .Node = &Node })
659 Возвращает FullName
```

<a id="sym-679999"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodes::__anona22ebad71302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 776 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectNodes::__anona22ebad71302(bool bHadContent, FStringBuilderBase& CodeBuilder)
```

Лямбда AST · строки 776–785

```
775 Захват лямбды — []
777 Если (bHadContent)
779   Обновляет CodeBuilder операцией += с TEXT("})")
781 Иначе
783   Записывает в CodeBuilder значение { }
```

<a id="sym-680000"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 791 · function

```
void Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::ReflectOutputs()
```

AST · строки 791–828

```
793 Если (Layer.Outputs.IsEmpty())
795   Завершает вызов без значения
798 Записывает в OutputCode значение TEXT("\n// Outputs\n")
799 Обновляет OutputCode операцией += с TEXT(".Add<FDC::FOutput>(\n{\n")
801 Объявляет — FMetaSoundAssetManager& AssetManager = FMetaSoundAssetManager::GetChecked();
802 Перебор — for (const FMetasoundFrontendClassOutput& Output : Layer.Outputs)
804   Объявляет — FVector2D Location = FVector2D::Zero();
806   Если (const FConfigNodeInfo* NodeInfo = NodeIDToInfo.Find(Output.NodeID))
808     Объявляет — const FMetasoundFrontendNode* Node = NodeInfo->Node;
809     Вызывает check(Node)
811     Если (!Node->Style.Display.Locations.IsEmpty())
813       Записывает в Location значение Node->Style.Display.Locations.Array().Last().Value
816     Вызывает OutputCode.Appendf( TEXT("\t{ .Name = \"%s\", .DataType = \"%s\", .Location = FVector2D(%sf, %sf), .bIsConstructorOutput = %s }\n"), *Output.Name.ToString(), *Output.TypeName.ToString(), *FString::SanitizeFloat(FMath::RoundHalfToEven(Location.X)), *FString::SanitizeFloat(FMath::RoundHalfToEven(Location.Y)), Output.AccessType == EMetasoundFrontendVertexAccessType::Value ? TEXT("true") : TEXT("false") )
827 Обновляет OutputCode операцией += с TEXT("})")
```


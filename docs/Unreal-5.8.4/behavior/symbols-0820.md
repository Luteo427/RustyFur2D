# Записи 819001–820000

[По модулям](README.md) · [Предыдущий том](symbols-0819.md) · [Следующий том](symbols-0821.md)

<a id="sym-819001"></a>

## STG_EditorGraphNode::FindOrCreateThumbWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 769 · function

```
TSharedPtr<STG_NodeThumbnail> STG_EditorGraphNode::FindOrCreateThumbWidget(FTG_Id PinId)
```

AST · строки 769–782

```
771 Объявляет — TSharedPtr<STG_NodeThumbnail> ThumbWidget;
772 Если (PinThumbWidgetMap.Contains(PinId))
774   Записывает в ThumbWidget значение PinThumbWidgetMap[PinId]
776 Иначе
778   Записывает в ThumbWidget значение SNew(STG_NodeThumbnail)
779   Вызывает PinThumbWidgetMap.Add(PinId, ThumbWidget)
781 Возвращает ThumbWidget
```

<a id="sym-819002"></a>

## STG_EditorGraphNode::AddPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 784 · function

```
void STG_EditorGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 784–890

```
786 Вызывает PinToAdd->SetOwner(SharedThis(this))
788 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
789 Объявляет — const bool bAdvancedParameter = PinObj && PinObj->bAdvancedView;
790 Если (bAdvancedParameter)
792   Вызывает PinToAdd->SetVisibility( TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced) )
795 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
797   Если (bAdvancedParameter)
799     Если (PinToAdd->GetIsConnectable())
801       Операция — ParametersBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ PinToAdd ]
810       Операция — LowDetailParametersBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ PinToAdd ]
819     Иначе
821       Операция — NotConnectableParametersBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ PinToAdd ]
830     Вызывает InputPins.Add(PinToAdd)
832   Иначе
834     Если (PinToAdd->GetIsConnectable())
836       Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ PinToAdd ]
845     Иначе
847       Операция — NotConnectableInputPinBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ PinToAdd ]
856     Вызывает InputPins.Add(PinToAdd)
859   Вызывает UpdateInputPinLayout(PinToAdd)
861 Иначе
863   Объявляет — TSharedPtr<SHorizontalBox> OutputPinBox = SNew(SHorizontalBox);
866   Операция — OutputPinBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SBox) .HAlign(HAlign_Right) .MinDesiredWidth(20.0f) [ PinToAdd ] ]
880   Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(Settings->GetOutputPinPadding()) [ OutputPinBox.ToSharedRef() ]
888   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-819003"></a>

## STG_EditorGraphNode::UpdateInputPinLayout

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 892 · function

```
void STG_EditorGraphNode::UpdateInputPinLayout(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 892–942

```
896 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
898   Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
899   Объявляет — auto HorizontalBox = SNew(SHorizontalBox);
900   Объявляет — auto WrapBox = PinToAdd->GetLabelAndValue();
901   Объявляет — auto WrapBoxChildren = WrapBox->GetAllChildren();
902   Объявляет — auto FullRow = PinToAdd->GetFullPinHorizontalRowWidget();
904   Объявляет — auto FullRowChildren = FullRow.Pin()->GetAllChildren();
906   Объявляет — auto NumChild = WrapBoxChildren->NumSlot();
908   Если (NumChild > 0)
910     Объявляет — auto Label = WrapBoxChildren->GetChildAt(0);
911     Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0, 0, 5, 0) [ Label ]
921   Цикл — for (int i = 1; i < WrapBoxChildren->NumSlot(); i++)
923     Объявляет — auto Child = WrapBoxChildren->GetChildAt(i);
925     Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ Child ]
933   Объявляет — auto LabelAndValueWidget = FullRowChildren->GetChildAt(1);
934   Вызывает FullRow.Pin()->RemoveSlot(LabelAndValueWidget)
936   Операция — FullRow.Pin()->AddSlot() [ HorizontalBox ]
```

<a id="sym-819004"></a>

## STG_EditorGraphNode::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 944 · function

```
void STG_EditorGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 944–948

```
946 Вызывает SGraphNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
947 Вызывает RefreshErrorInfo()
```

<a id="sym-819005"></a>

## STG_EditorGraphNode::GetPinThumbSelectionColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 950 · function

```
FLinearColor STG_EditorGraphNode::GetPinThumbSelectionColor()
```

Возвращает результат FLinearColor с аргументами 0.828f, 0.364f, 0.003f, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–953

```
952 Возвращает FLinearColor(0.828f, 0.364f, 0.003f, 1)
```

<a id="sym-819006"></a>

## STG_EditorGraphNode::GetPinThumbDeselectionColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 955 · function

```
FLinearColor STG_EditorGraphNode::GetPinThumbDeselectionColor()
```

Возвращает результат FLinearColor с аргументами 0.828f, 0.364f, 0.003f, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–958

```
957 Возвращает FLinearColor(0.828f, 0.364f, 0.003f, 0)
```

<a id="sym-819007"></a>

## STG_EditorGraphNode::OnOutputIconClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 960 · function

```
FReply STG_EditorGraphNode::OnOutputIconClick(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 960–963

```
962 Возвращает FReply::Handled()
```

<a id="sym-819008"></a>

## STG_EditorGraphNode::CreateTitleRightWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 965 · function

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateTitleRightWidget()
```

AST · строки 965–1010

```
967 Объявляет — auto TGNode = TGEditorGraphNode->GetNode();
968 Объявляет — TArray<UTG_Pin*> Pins;
969 Вызывает TGNode->GetOutputPins(Pins)
970 Объявляет — TSharedPtr<SWidget> Thumb = SNullWidget::NullWidget;
973 Перебор — for (auto Pin : Pins)
976   Объявляет — FTG_Texture Texture;
977   Если (Pin->GetValue(Texture))
979     Объявляет — auto ThumbnailWidget = FindOrCreateThumbWidget(Pin->GetId());
982     Объявляет — UTG_EdGraph* EdGraph = Cast<UTG_EdGraph>(TGEditorGraphNode->GetGraph());
983     Если (TiledBlobPtr CachedThumb = EdGraph->GetCachedThumbBlob(Pin->GetId()))
985       Если (CachedThumb->IsFinalised())
987         Если (ThumbnailWidget.IsValid())
989           Вызывает ThumbnailWidget->UpdateBlob(CachedThumb)
994     Если (Thumb == SNullWidget::NullWidget)
996       Объявляет — constexpr int ThumbSize = 44;
998       Записывает в Thumb значение PreviewWidgetBox = SNew(SBox) .WidthOverride(ThumbSize) .HeightOverride(ThumbSize) .Visibility(this, &STG_EditorGraphNode::IsTitleDetailVisible) [ ThumbnailWidget.ToSharedRef() ]
1009 Возвращает Thumb.ToSharedRef()
```

<a id="sym-819009"></a>

## STG_EditorGraphNode::SetPinIcon

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 1012 · function

```
void STG_EditorGraphNode::SetPinIcon(const TSharedRef<SGraphPin> PinToAdd)
```

AST · строки 1012–1039

```
1014 Вызывает check(TGEditorGraphNode)
1015 Объявляет — UTG_Node* TSNode = TGEditorGraphNode->GetNode();
1016 Объявляет — UEdGraphPin* EdPin = PinToAdd->GetPinObj();
1018 Если (TSNode && EdPin)
1021   Если (EdPin->bNotConnectable)
1023     Объявляет — const FSlateBrush* ConnectedBrush = FTG_Style::Get().GetBrush(TSEditorStyleConstants::Pin_Generic_Image_C);
1024     Вызывает PinToAdd->SetCustomPinIcon(ConnectedBrush, ConnectedBrush)
1026   Иначе
1028     Объявляет — const bool bIsInPin = EdPin->Direction == EEdGraphPinDirection::EGPD_Input;
1029     Объявляет — const FName& PinName = EdPin->PinName;
1031     Если (UTG_Pin* Pin = (bIsInPin ? TSNode->GetInputPin(PinName) : TSNode->GetOutputPin(PinName)))
1033       Объявляет — const FSlateBrush* ConnectedBrush = FTG_Style::Get().GetBrush( TSEditorStyleConstants::Pin_Generic_Image_C );
1034       Объявляет — const FSlateBrush* DisconnectedBrush = FTG_Style::Get().GetBrush( TSEditorStyleConstants::Pin_Generic_Image_DC);
1035       Вызывает PinToAdd->SetCustomPinIcon(ConnectedBrush, DisconnectedBrush)
```

<a id="sym-819010"></a>

## STG_EditorGraphNode::CreatePreviewWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 1041 · function

```
TSharedRef<SWidget> STG_EditorGraphNode::CreatePreviewWidget(UTG_Pin * Pin,const TSharedPtr<SWidget> & ThumbWidget)
```

AST · строки 1041–1053

```
1043 Объявляет — constexpr int ThumbSize = 42;
1045 Объявляет — TSharedPtr<SWidget> PinThumbHolder = SNew(SBox) .WidthOverride(ThumbSize) .HeightOverride(ThumbSize) [ ThumbWidget.ToSharedRef() ];
1052 Возвращает PinThumbHolder.ToSharedRef()
```

<a id="sym-819011"></a>

## STG_EditorGraphNode::OnNodeReconstruct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 1054 · function

```
void STG_EditorGraphNode::OnNodeReconstruct()
```

AST · строки 1054–1059

```
1057 Вызывает PinThumbWidgetMap.Reset()
1058 Вызывает UpdateGraphNode()
```

<a id="sym-819012"></a>

## STG_EditorGraphNode::OnNodePostEvaluate

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 1061 · function

```
void STG_EditorGraphNode::OnNodePostEvaluate(const FTG_EvaluationContext * InContext)
```

AST · строки 1061–1063

```
1062 Пустое тело функции.
```

<a id="sym-819013"></a>

## STG_EditorGraphNode::OnPinSelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 1065 · function

```
void STG_EditorGraphNode::OnPinSelectionChanged(UEdGraphPin * EdPin)
```

AST · строки 1065–1078

```
1067 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(TGEditorGraphNode->GetSchema());
1068 Объявляет — UTG_Pin* Pin = Schema->GetTGPinFromEdPin(EdPin);
1070 Если (Pin)
1072   Объявляет — auto PinThumbWidget = PinThumbWidgetMap.Find(Pin->GetId());
1073   Если (PinThumbWidget && PreviewWidgetBox.IsValid())
1075     Вызывает PreviewWidgetBox->SetContent(PinThumbWidget->ToSharedRef())
```

<a id="sym-819014"></a>

## STG_EditorGraphNode::ApplyThumbToWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 1081 · function

```
void STG_EditorGraphNode::ApplyThumbToWidget()
```

AST · строки 1081–1094

```
1083 Объявляет — UTG_EdGraph* EdGraph = Cast<UTG_EdGraph>(TGEditorGraphNode->GetGraph());
1084 Объявляет — TArray<UTG_Pin*> Pins;
1085 Вызывает TGEditorGraphNode->GetNode()->GetOutputPins(Pins)
1086 Перебор — for(const UTG_Pin* Pin : Pins)
1088   Объявляет — auto ThumbWidget = FindOrCreateThumbWidget(Pin->GetId());
1089   Если (ThumbWidget.IsValid())
1091     Вызывает ThumbWidget->UpdateBlob(EdGraph->GetCachedThumbBlob(Pin->GetId()))
```

<a id="sym-819015"></a>

## STG_EditorGraphNode::OnUpdateThumbnail

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.cpp, строка 1096 · function

```
void STG_EditorGraphNode::OnUpdateThumbnail(JobBatchPtr JobBatch)
```

AST · строки 1096–1103

```
1099 Если (JobBatch->GetCycle()->GetMix() == TGEditorGraphNode->GetOutermostObject())
1101   Вызывает ApplyThumbToWidget()
```

<a id="sym-819016"></a>

## STG_EditorGraphNode::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 24 · function

```
STG_EditorGraphNode::SLATE_BEGIN_ARGS(STG_EditorGraphNode)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-819017"></a>

## STG_EditorGraphNode::~STG_EditorGraphNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 27 · prototype

```
SLATE_END_ARGS () STG_EditorGraphNode::~STG_EditorGraphNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-819018"></a>

## STG_EditorGraphNode::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 29 · prototype

```
void STG_EditorGraphNode::Construct(const FArguments & InArgs,UTG_EdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0819.md#sym-818980)

<a id="sym-819019"></a>

## STG_EditorGraphNode::UpdateGraphNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 30 · prototype

```
void STG_EditorGraphNode::UpdateGraphNode()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 80](symbols-0819.md#sym-818980) · [строка 1058](symbols-0820.md#sym-819011)

<a id="sym-819020"></a>

## STG_EditorGraphNode::CreatePinWidgets

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 39 · prototype

```
void STG_EditorGraphNode::CreatePinWidgets()
```

[Разбор связанной реализации](symbols-0819.md#sym-819000)

<a id="sym-819021"></a>

## STG_EditorGraphNode::CreateTitleRightWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 40 · prototype

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819008)

<a id="sym-819022"></a>

## STG_EditorGraphNode::AddPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 42 · prototype

```
void STG_EditorGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0820.md#sym-819002)

Комментарий исходника

```
virtual TSharedPtr<SGraphPin> CreatePinWidget(UEdGraphPin* Pin) const;
```

<a id="sym-819023"></a>

## STG_EditorGraphNode::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 44 · prototype

```
void STG_EditorGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0820.md#sym-819004)

Комментарий исходника

```
~ End SGraphNode Interface
```

<a id="sym-819024"></a>

## STG_EditorGraphNode::OnPaint

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 45 · prototype

```
int32 STG_EditorGraphNode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-819025"></a>

## STG_EditorGraphNode::UpdateInputPinLayout

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 46 · prototype

```
void STG_EditorGraphNode::UpdateInputPinLayout(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0820.md#sym-819003)

<a id="sym-819026"></a>

## STG_EditorGraphNode::CreatePreviewWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 48 · prototype

```
TSharedRef<SWidget> STG_EditorGraphNode::CreatePreviewWidget(UTG_Pin * Pin,const TSharedPtr<SWidget> & ThumbWidget)
```

[Разбор связанной реализации](symbols-0820.md#sym-819010)

Комментарий исходника

```
Thumbnail Widget
```

<a id="sym-819027"></a>

## STG_EditorGraphNode::SetPinIcon

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 50 · prototype

```
void STG_EditorGraphNode::SetPinIcon(const TSharedRef<SGraphPin> Shared)
```

[Разбор связанной реализации](symbols-0820.md#sym-819009)

<a id="sym-819028"></a>

## STG_EditorGraphNode::GetShadowBrush

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 52 · prototype

```
const FSlateBrush * STG_EditorGraphNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0819.md#sym-818983)

<a id="sym-819029"></a>

## STG_EditorGraphNode::GetContentAreaBorderThickness

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 69 · prototype

```
int STG_EditorGraphNode::GetContentAreaBorderThickness()
```

[Разбор связанной реализации](symbols-0819.md#sym-818984)

<a id="sym-819030"></a>

## STG_EditorGraphNode::CreateNodeSettingsLayout

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 71 · prototype

```
void STG_EditorGraphNode::CreateNodeSettingsLayout()
```

[Разбор связанной реализации](symbols-0819.md#sym-818988)

<a id="sym-819031"></a>

## STG_EditorGraphNode::CreateNodeSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 72 · prototype

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateNodeSettings()
```

[Разбор связанной реализации](symbols-0819.md#sym-818989)

<a id="sym-819032"></a>

## STG_EditorGraphNode::CreateNodeContentArea

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 73 · prototype

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0819.md#sym-818985)

<a id="sym-819033"></a>

## STG_EditorGraphNode::ShowParameters

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 74 · prototype

```
EVisibility STG_EditorGraphNode::ShowParameters() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818986)

<a id="sym-819034"></a>

## STG_EditorGraphNode::ShowOverrideSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 75 · prototype

```
EVisibility STG_EditorGraphNode::ShowOverrideSettings() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818987)

<a id="sym-819035"></a>

## STG_EditorGraphNode::OnNodeReconstruct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 76 · prototype

```
void STG_EditorGraphNode::OnNodeReconstruct()
```

[Разбор связанной реализации](symbols-0820.md#sym-819011)

<a id="sym-819036"></a>

## STG_EditorGraphNode::OnNodePostEvaluate

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 77 · prototype

```
void STG_EditorGraphNode::OnNodePostEvaluate(const FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0820.md#sym-819012)

<a id="sym-819037"></a>

## STG_EditorGraphNode::OnPinSelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 78 · prototype

```
void STG_EditorGraphNode::OnPinSelectionChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0820.md#sym-819013)

<a id="sym-819038"></a>

## STG_EditorGraphNode::GetNodeTitleColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 80 · prototype

```
FSlateColor STG_EditorGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818993)

<a id="sym-819039"></a>

## STG_EditorGraphNode::GetNodeBodyBrush

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 81 · prototype

```
const FSlateBrush * STG_EditorGraphNode::GetNodeBodyBrush() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818994)

<a id="sym-819040"></a>

## STG_EditorGraphNode::CreateTitleDetailsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 82 · prototype

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateTitleDetailsWidget()
```

[Разбор связанной реализации](symbols-0819.md#sym-818998)

<a id="sym-819041"></a>

## STG_EditorGraphNode::IsTitleDetailVisible

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 83 · prototype

```
EVisibility STG_EditorGraphNode::IsTitleDetailVisible() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818999)

<a id="sym-819042"></a>

## STG_EditorGraphNode::UseLowDetailNodeTitles

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 84 · prototype

```
bool STG_EditorGraphNode::UseLowDetailNodeTitles() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818991)

<a id="sym-819043"></a>

## STG_EditorGraphNode::CreateTitleWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 85 · prototype

```
TSharedRef<SWidget> STG_EditorGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-0819.md#sym-818990)

<a id="sym-819044"></a>

## STG_EditorGraphNode::GetPinThumbSelectionColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 97 · prototype

```
FLinearColor STG_EditorGraphNode::GetPinThumbSelectionColor()
```

[Разбор связанной реализации](symbols-0820.md#sym-819005)

<a id="sym-819045"></a>

## STG_EditorGraphNode::GetPinThumbDeselectionColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 98 · prototype

```
FLinearColor STG_EditorGraphNode::GetPinThumbDeselectionColor()
```

[Разбор связанной реализации](symbols-0820.md#sym-819006)

<a id="sym-819046"></a>

## STG_EditorGraphNode::FindOrCreateThumbWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 99 · prototype

```
TSharedPtr<STG_NodeThumbnail> STG_EditorGraphNode::FindOrCreateThumbWidget(FTG_Id PinId)
```

[Разбор связанной реализации](symbols-0820.md#sym-819001)

<a id="sym-819047"></a>

## STG_EditorGraphNode::ApplyThumbToWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 100 · prototype

```
void STG_EditorGraphNode::ApplyThumbToWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819014)

<a id="sym-819048"></a>

## STG_EditorGraphNode::OnUpdateThumbnail

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 101 · prototype

```
void STG_EditorGraphNode::OnUpdateThumbnail(std::shared_ptr<JobBatch> JobBatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-819049"></a>

## STG_EditorGraphNode::GetTextureFromBuffer

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 102 · prototype

```
UTexture * STG_EditorGraphNode::GetTextureFromBuffer(DeviceBufferPtr Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-819050"></a>

## STG_EditorGraphNode::OnOutputIconClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 103 · prototype

```
FReply STG_EditorGraphNode::OnOutputIconClick(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819007)

<a id="sym-819051"></a>

## STG_EditorGraphNode::GetTitleDetailTextLines

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 104 · prototype

```
TArray<FString> STG_EditorGraphNode::GetTitleDetailTextLines() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818995)

<a id="sym-819052"></a>

## STG_EditorGraphNode::GetLeftTitleText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 105 · prototype

```
FText STG_EditorGraphNode::GetLeftTitleText() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818996)

<a id="sym-819053"></a>

## STG_EditorGraphNode::GetRightTitleText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 106 · prototype

```
FText STG_EditorGraphNode::GetRightTitleText() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818997)

<a id="sym-819054"></a>

## STG_EditorGraphNode::UseLowDetailParameters

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_EditorGraphNode.h, строка 107 · prototype

```
bool STG_EditorGraphNode::UseLowDetailParameters() const
```

[Разбор связанной реализации](symbols-0819.md#sym-818992)

<a id="sym-819055"></a>

## STG_NodeThumbnail::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.cpp, строка 12 · function

```
void STG_NodeThumbnail::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BrushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Collector.AddReferencedObject(BrushMaterial)
```

<a id="sym-819056"></a>

## STG_NodeThumbnail::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.cpp, строка 17 · function

```
FString STG_NodeThumbnail::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STG_NodeThumbnail". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("STG_NodeThumbnail")
```

<a id="sym-819057"></a>

## STG_NodeThumbnail::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.cpp, строка 23 · function

```
void STG_NodeThumbnail::Construct(const FArguments & InArgs)
```

AST · строки 23–42

```
25 Записывает в BrushName значение InArgs._BrushName
26 Записывает в Brush значение MakeShareable( new FSlateDynamicImageBrush( (UTexture2D*) nullptr, FVector2D(RenderMaterial_Thumbnail::GThumbWidth, RenderMaterial_Thumbnail::GThumbHeight), //desiredSize, BrushName, FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), ESlateBrushTileType::NoTile, ESlateBrushImageType::Linear ) )
37 Объявляет — UMaterial* material = GetMaterial();
38 Записывает в BrushMaterial значение (UMaterialInstanceDynamic::Create(material, nullptr))
40 Записывает в Position значение FVector2D(100.0f, 100.0f)
41 Вызывает UpdateBlob(InArgs._Blob)
```

<a id="sym-819058"></a>

## STG_NodeThumbnail::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.cpp, строка 44 · function

```
UMaterial * STG_NodeThumbnail::GetMaterial()
```

AST · строки 44–47

```
46 Возвращает LoadObject<UMaterial>(nullptr, TEXT("/TextureGraph/Materials/Util/RoundedThumb"))
```

<a id="sym-819059"></a>

## STG_NodeThumbnail::GetTextureFromBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.cpp, строка 49 · function

```
UTexture * STG_NodeThumbnail::GetTextureFromBlob(TiledBlobPtr InBlob)
```

AST · строки 49–77

```
51 Объявляет — UTexture* BlobTexture = nullptr;
53 Если (InBlob)
55   Вызывает check(InBlob->IsFinalised())
56   Объявляет — DeviceBufferPtr Buffer = InBlob->GetBufferRef().GetPtr();
58   Вызывает checkSlow(Buffer)
60   Объявляет — auto FXBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Buffer);
64   Если (FXBuffer)
66     Объявляет — auto Tex = FXBuffer->GetTexture();
67     Вызывает check(Tex)
68     Вызывает Tex->SetFilter(TextureFilter::TF_Nearest)
69     Записывает в BlobTexture значение Tex->GetTexture()
76 Возвращает BlobTexture
```

<a id="sym-819060"></a>

## STG_NodeThumbnail::UpdateParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.cpp, строка 79 · function

```
void STG_NodeThumbnail::UpdateParams(TiledBlobPtr InBlob)
```

AST · строки 79–131

```
81 Если (!InBlob)
82   Завершает вызов без значения
86 Если (InBlob->IsFinalised())
88   Объявляет — UTexture* BlobTexture = GetTextureFromBlob(InBlob);
89   Вызывает check(BlobTexture)
92   Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(BlobTexture);
93   Объявляет — UTextureRenderTarget2D* TextureRT2D = Cast<UTextureRenderTarget2D>(BlobTexture);
95   Объявляет — float ShowChecker = 1.0;
97   Объявляет — FLinearColor NormalizedDimensions(0.9f, 0.9f, 0.0f);
99   Если (BlobTexture)
101     Записывает в ShowChecker значение 0.0
102     Вызывает BrushMaterial->SetTextureParameterValue("ThumbTex", BlobTexture)
104     Объявляет — int32 Width = BlobTexture->GetSurfaceWidth();
105     Объявляет — int32 Height = BlobTexture->GetSurfaceHeight();
107     Объявляет — float MaxDimension = FMath::Max(Width, Height);
109     Обновляет NormalizedDimensions.R операцией *= с Width / MaxDimension
110     Обновляет NormalizedDimensions.G операцией *= с Height / MaxDimension
113   Объявляет — float SingleChannel = 0.0;
115   Если (Texture2D)
117     Записывает в SingleChannel значение GPixelFormats[Texture2D->GetPixelFormat()].NumComponents == 1 ? 1.0 : 0.0
120   Если (TextureRT2D)
122     Записывает в SingleChannel значение GPixelFormats[TextureRT2D->GetFormat()].NumComponents == 1 ? 1.0 : 0.0
125   Вызывает BrushMaterial->SetScalarParameterValue("ShowChecker", ShowChecker)
126   Вызывает BrushMaterial->SetScalarParameterValue("SingleChannel", SingleChannel)
128   Вызывает BrushMaterial->SetVectorParameterValue("NormalizedDimensions", NormalizedDimensions)
129   Вызывает Brush->SetResourceObject(BrushMaterial)
```

<a id="sym-819061"></a>

## STG_NodeThumbnail::UpdateBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.cpp, строка 133 · function

```
void STG_NodeThumbnail::UpdateBlob(TiledBlobPtr InBlob)
```

AST · строки 133–147

```
135 Вызывает UpdateParams(InBlob)
137 Объявляет — TSharedPtr<SOverlay> overlay;
138 Операция — ChildSlot [ SAssignNew(overlay, SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(Brush.Get()) ] ]
```

<a id="sym-819062"></a>

## STG_NodeThumbnail::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.h, строка 16 · function

```
STG_NodeThumbnail::SLATE_BEGIN_ARGS(STG_NodeThumbnail)
```

AST · строки 16–19

```
17 Инициализирует — :_Blob(nullptr) ,_BrushName("NodeThumb")
19 Пустое тело функции.
```

<a id="sym-819063"></a>

## STG_NodeThumbnail::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.h, строка 21 · prototype

```
STG_NodeThumbnail::SLATE_ARGUMENT(TiledBlobPtr,Blob)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-819064"></a>

## STG_NodeThumbnail::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.h, строка 26 · prototype

```
FString STG_NodeThumbnail::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819056)

<a id="sym-819065"></a>

## STG_NodeThumbnail::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.h, строка 29 · prototype

```
void STG_NodeThumbnail::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819057)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-819066"></a>

## STG_NodeThumbnail::UpdateBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.h, строка 31 · prototype

```
void STG_NodeThumbnail::UpdateBlob(TiledBlobPtr InBlob)
```

[Разбор связанной реализации](symbols-0820.md#sym-819061)

<a id="sym-819067"></a>

## STG_NodeThumbnail::UpdateParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.h, строка 32 · prototype

```
void STG_NodeThumbnail::UpdateParams(TiledBlobPtr InBlob)
```

[Разбор связанной реализации](symbols-0820.md#sym-819060)

<a id="sym-819068"></a>

## STG_NodeThumbnail::GetMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.h, строка 33 · prototype

```
UMaterial * STG_NodeThumbnail::GetMaterial()
```

[Разбор связанной реализации](symbols-0820.md#sym-819058)

<a id="sym-819069"></a>

## STG_NodeThumbnail::GetTextureFromBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/STG_NodeThumbnail.h, строка 34 · prototype

```
UTexture * STG_NodeThumbnail::GetTextureFromBlob(TiledBlobPtr InBlob)
```

[Разбор связанной реализации](symbols-0820.md#sym-819059)

<a id="sym-819070"></a>

## UTG_EdGraph::InitializeFromTextureGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 15 · function

```
void UTG_EdGraph::InitializeFromTextureGraph(UTextureGraph * InTextureGraph,TWeakPtr<FTG_Editor> InTGEditor)
```

AST · строки 15–22

```
17 Записывает в TextureGraph значение InTextureGraph
18 Записывает в TGEditor значение InTGEditor
21 Вызывает BuildEdGraphViewmodel()
```

<a id="sym-819071"></a>

## UTG_EdGraph::CreateViewModelLinkFromModelPins

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 24 · function

```
bool UTG_EdGraph::CreateViewModelLinkFromModelPins(const UTG_Pin * pinFrom,const UTG_Pin * pinTo)
```

AST с фрагментами · строки 24–48

```
26 Если (!(pinFrom && pinTo))
27   Возвращает false
29 Объявляет — FTG_Id pinFromId = pinFrom->GetNodeId();
30 Объявляет — FTG_Id pinToId = pinTo->GetNodeId();
32 Объявляет — UEdGraphNode* edNodeFrom = this->GetViewModelNode(pinFromId);
33 Объявляет — UEdGraphNode* edNodeTo = this->GetViewModelNode(pinToId);
35 Объявляет — auto edPinFrom = edNodeFrom->FindPin(pinFrom->GetArgumentName(), EGPD_Output);
36 Объявляет — auto edPinTo = edNodeTo->FindPin(pinTo->GetArgumentName(), EGPD_Input);
38 Если (edPinFrom && edPinTo)
40   Вызывает edPinFrom->Modify()
41   Вызывает edPinTo->Modify()
42   Вызывает edPinFrom->MakeLinkTo(edPinTo)
43   Возвращает true
46 Вызывает UE_LOGF(LogTemp, Warning, "UTG_EdGraph::CreateViewModelLinkFromModelPins Invalid Link attempted %ls => %ls", *pinFrom->GetArgumentName().ToString(), *pinTo->GetArgumentName().ToString())
47 Возвращает false
```

<a id="sym-819072"></a>

## UTG_EdGraph::CacheThumbBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 50 · function

```
void UTG_EdGraph::CacheThumbBlob(FTG_Id PinId,TiledBlobPtr InBlob)
```

AST · строки 50–53

```
52 Записывает в PinThumbBlobMap.FindOrAdd(PinId) значение InBlob
```

<a id="sym-819073"></a>

## UTG_EdGraph::GetCachedThumbBlob

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 55 · function

```
TiledBlobPtr UTG_EdGraph::GetCachedThumbBlob(FTG_Id PinId)
```

AST · строки 55–58

```
57 Возвращает (PinThumbBlobMap.IsEmpty() || !PinThumbBlobMap.Contains(PinId)) ? nullptr : *PinThumbBlobMap.Find(PinId)
```

<a id="sym-819074"></a>

## UTG_EdGraph::BuildEdGraphViewmodel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 60 · function

```
void UTG_EdGraph::BuildEdGraphViewmodel()
```

AST · строки 60–91

```
63 Вызывает TextureGraph->Graph()->ForEachNodes( [&](const UTG_Node* node, uint32 index) { if (node) AddModelNode(const_cast<UTG_Node*> (node), false, FVector2D(node->EditorData.PosX, node->EditorData.PosY)); } )
72 Вызывает TextureGraph->Graph()->ForEachEdges( [&](const UTG_Pin* pinFrom, const UTG_Pin* pinTo) { CreateViewModelLinkFromModelPins(pinFrom, pinTo); } )
78 Перебор — for (const UObject* ExtraNode : TextureGraph->Graph()->GetExtraEditorNodes())
80   Если (const UEdGraphNode* ExtraGraphNode = Cast<UEdGraphNode>(ExtraNode))
82     Объявляет — UEdGraphNode* NewNode = DuplicateObject(ExtraGraphNode, /*Outer=*/this);
83     Вызывает AddNode(NewNode)
88 Вызывает TextureGraph->Graph()->OnNodeSignatureChangedDelegate.AddUObject(this, &UTG_EdGraph::OnNodeSignatureChanged)
89 Вызывает TextureGraph->Graph()->OnNodePostEvaluateDelegate.AddUObject(this, &UTG_EdGraph::OnNodePostEvaluation)
90 Вызывает TextureGraph->Graph()->OnGraphChangedDelegate.AddUObject(this, &UTG_EdGraph::GraphChanged)
```

<a id="sym-819075"></a>

## UTG_EdGraph::BuildEdGraphViewmodel::__anon55ae1a9b0102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 65 · function

```
UTG_EdGraph::BuildEdGraphViewmodel::__anon55ae1a9b0102(const UTG_Node* node, uint32 index)
```

Лямбда AST · строки 65–68

```
64 Захват лямбды — [&]
66 Если (node)
67   Вызывает AddModelNode(const_cast<UTG_Node*> (node), false, FVector2D(node->EditorData.PosX, node->EditorData.PosY))
```

<a id="sym-819076"></a>

## UTG_EdGraph::BuildEdGraphViewmodel::__anon55ae1a9b0202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 73 · function

```
UTG_EdGraph::BuildEdGraphViewmodel::__anon55ae1a9b0202(const UTG_Pin* pinFrom, const UTG_Pin* pinTo)
```

Лямбда AST · строки 73–75

```
73 Захват лямбды — [&]
74 Вызывает CreateViewModelLinkFromModelPins(pinFrom, pinTo)
```

<a id="sym-819077"></a>

## UTG_EdGraph::AddModelNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 94 · function

```
UTG_EdGraphNode * UTG_EdGraph::AddModelNode(UTG_Node * ModelNode,bool bUserInvoked,const FVector2D & Location)
```

AST · строки 94–113

```
96 Объявляет — UTG_EdGraphNode* newEdNode = nullptr;
98 Объявляет — FGraphNodeCreator<UTG_EdGraphNode> NodeCreator(*this);
99 Если (bUserInvoked)
101   Записывает в newEdNode значение NodeCreator.CreateUserInvokedNode()
102 Иначе
104   Записывает в newEdNode значение NodeCreator.CreateNode(false)
107 Вызывает newEdNode->Construct(ModelNode)
108 Записывает в newEdNode->NodePosX значение Location.X
109 Записывает в newEdNode->NodePosY значение Location.Y
110 Вызывает NodeCreator.Finalize()
112 Возвращает newEdNode
```

<a id="sym-819078"></a>

## UTG_EdGraph::GetViewModelNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 115 · function

```
UTG_EdGraphNode * UTG_EdGraph::GetViewModelNode(FTG_Id NodeId)
```

AST · строки 115–126

```
117 Объявляет — auto Predicate = [NodeId](const UEdGraphNode* Element) { auto TSEdNode = Cast<UTG_EdGraphNode>(Element); if (TSEdNode && TSEdNode->GetNode()) return (TSEdNode->GetNode()->GetId() == NodeId); return false; };
124 Объявляет — auto Result = Nodes.FindByPredicate(Predicate);
125 Возвращает (Result ? Cast<UTG_EdGraphNode>(Result->Get()) : nullptr)
```

<a id="sym-819079"></a>

## UTG_EdGraph::GetViewModelNode::__anon55ae1a9b0302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 118 · function

```
UTG_EdGraph::GetViewModelNode::__anon55ae1a9b0302(const UEdGraphNode* Element)
```

Лямбда AST · строки 118–123

```
117 Захват лямбды — [NodeId]
119 Объявляет — auto TSEdNode = Cast<UTG_EdGraphNode>(Element);
120 Если (TSEdNode && TSEdNode->GetNode())
121   Возвращает (TSEdNode->GetNode()->GetId() == NodeId)
122 Возвращает false
```

<a id="sym-819080"></a>

## UTG_EdGraph::RefreshEditorDetails

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 128 · function

```
void UTG_EdGraph::RefreshEditorDetails() const
```

AST · строки 128–135

```
131 Если (TGEditor.IsValid())
133   Вызывает TGEditor.Pin()->RefreshDetailsView()
```

<a id="sym-819081"></a>

## UTG_EdGraph::OnNodeCreateThumbnail

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 137 · function

```
void UTG_EdGraph::OnNodeCreateThumbnail(UTG_Node * InNode,const FTG_EvaluationContext * InContext)
```

AST · строки 137–180

```
139 Если (!InContext->Cycle->GetDetails().bExporting)
141   Объявляет — UTG_EdGraphNode* EdGraphNode = GetViewModelNode(InNode->GetId());
142   Если (EdGraphNode)
144     Объявляет — TArray<UTG_Pin*> OutputPins;
145     Вызывает InNode->GetOutputPins(OutputPins)
147     Перебор — for (UTG_Pin* Pin : OutputPins)
149       Вызывает check (Pin)
150       Объявляет — FTG_Texture OutTexture;
152       Если (Pin->IsArgArray())
154         Объявляет — FTG_VariantArray OutVarArray;
155         Вызывает Pin->GetValue(OutVarArray)
156         Записывает в OutTexture значение OutVarArray.GetViewTexture()
158       Иначе
158         Если (Pin->IsArgTexture())
160           Вызывает Pin->GetValue(OutTexture)
163       Если (OutTexture)
165         Объявляет — UMixInterface* Mix = InContext->Cycle->GetMix();
166         Объявляет — int32 TargetId = InContext->TargetId;
168         Если (!OutTexture.RasterBlob)
170           Записывает в OutTexture значение FTG_Texture::GetBlack()
173         Объявляет — TiledBlobPtr ThumbBlob = T_Thumbnail::Bind(Mix, Pin, OutTexture.RasterBlob, TargetId);
175         Вызывает CacheThumbBlob(Pin->GetId(), ThumbBlob)
```

<a id="sym-819082"></a>

## UTG_EdGraph::GraphChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 182 · function

```
void UTG_EdGraph::GraphChanged(UTG_Graph * InGraph,UTG_Node * InNode,bool Tweaking)
```

AST · строки 182–192

```
184 Если (InNode)
186   Объявляет — UTG_EdGraphNode* EdGraphNode = GetViewModelNode(InNode->GetId());
187   Если (EdGraphNode)
189     Вызывает EdGraphNode->OnNodeChanged(InNode)
```

<a id="sym-819083"></a>

## UTG_EdGraph::FixDuplicatedNodesPinConnections

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 194 · function

```
void UTG_EdGraph::FixDuplicatedNodesPinConnections(TSet<UEdGraphNode * > & PastedNodes)
```

AST · строки 194–212

```
197 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
199   Объявляет — UEdGraphNode* EdNode = *It;
201   Перебор — for(UEdGraphPin* SourceEdGraphPin : EdNode->Pins)
203     Если (SourceEdGraphPin->Direction == EGPD_Output)
205       Перебор — for (UEdGraphPin* DestEdGraphPin : SourceEdGraphPin->LinkedTo)
207         Вызывает GetSchema()->TryCreateConnection(SourceEdGraphPin, DestEdGraphPin)
```

<a id="sym-819084"></a>

## UTG_EdGraph::OnNodeSignatureChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 214 · function

```
void UTG_EdGraph::OnNodeSignatureChanged(UTG_Node * InNode)
```

AST с фрагментами · строки 214–225

```
216 Объявляет — UTG_EdGraphNode* EdGraphNode = GetViewModelNode(InNode->GetId());
217 Если (EdGraphNode)
219   Вызывает EdGraphNode->ReconstructNode()
221 Иначе
223   Вызывает UE_LOGF(LogTemp, Warning, "UTG_EdGraph::OnNodeSignatureChanged TG_Node not found in the EdNodes? this should not happen.")
```

<a id="sym-819085"></a>

## UTG_EdGraph::OnNodePostEvaluation

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraph.cpp, строка 227 · function

```
void UTG_EdGraph::OnNodePostEvaluation(UTG_Node * InNode,const FTG_EvaluationContext * Context)
```

AST · строки 227–235

```
229 Объявляет — UTG_EdGraphNode* EdGraphNode = GetViewModelNode(InNode->GetId());
230 Если (EdGraphNode)
232   Вызывает EdGraphNode->OnNodePostEvaluate(Context)
234 Вызывает OnNodeCreateThumbnail(InNode, Context)
```

<a id="sym-819086"></a>

## UTG_EdGraphNode::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 34 · function

```
void UTG_EdGraphNode::Construct(UTG_Node * InNode)
```

AST · строки 34–44

```
36 Вызывает check(InNode)
37 Записывает в Node значение InNode
38 Записывает в NodePosX значение InNode->EditorData.PosX
39 Записывает в NodePosY значение InNode->EditorData.PosY
40 Записывает в NodeComment значение InNode->EditorData.NodeComment
41 Записывает в bCommentBubblePinned значение InNode->EditorData.bCommentBubblePinned
42 Записывает в bCommentBubbleVisible значение InNode->EditorData.bCommentBubbleVisible
43 Записывает в bCanRenameNode значение InNode->GetExpression()->CanRenameTitle()
```

<a id="sym-819087"></a>

## UTG_EdGraphNode::BeginDestroy

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 46 · function

```
void UTG_EdGraphNode::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Super::BeginDestroy()
```

<a id="sym-819088"></a>

## UTG_EdGraphNode::GetDetailsObject

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 51 · function

```
UObject * UTG_EdGraphNode::GetDetailsObject()
```

AST · строки 51–54

```
53 Возвращает GetNode()->GetExpression()
```

<a id="sym-819089"></a>

## UTG_EdGraphNode::GetTooltipText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 56 · function

```
FText UTG_EdGraphNode::GetTooltipText() const
```

AST · строки 56–62

```
58 Объявляет — auto Expr = GetNode()->GetExpression();
59 Если (Expr)
60   Возвращает Expr->GetTooltipText()
61 Возвращает Super::GetTooltipText()
```

<a id="sym-819090"></a>

## UTG_EdGraphNode::SelectPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 64 · function

```
void UTG_EdGraphNode::SelectPin(UEdGraphPin * Pin,bool IsSelected)
```

AST · строки 64–75

```
66 Записывает в SelectedPin значение nullptr
68 Если (IsSelected)
70   Записывает в SelectedPin значение Pin
73 Если (OnPinSelectionChangeDelegate.IsBound())
74   Вызывает OnPinSelectionChangeDelegate.Broadcast(SelectedPin)
```

<a id="sym-819091"></a>

## UTG_EdGraphNode::GetSelectedPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 77 · function

```
const UEdGraphPin * UTG_EdGraphNode::GetSelectedPin() const
```

AST · строки 77–83

```
79 Если (SelectedPin && Pins.Contains(SelectedPin))
80   Возвращает SelectedPin
81 Иначе
82   Возвращает nullptr
```

<a id="sym-819092"></a>

## UTG_EdGraphNode::GetNodeContextMenuActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 85 · function

```
void UTG_EdGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 85–147

```
87 Если (!Context->Node)
89   Завершает вызов без значения
93 Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaNodeActions", LOCTEXT("NodeActionsHeader", "Node Actions"));
95 Объявляет — UTG_Expression_InputParam* InputParamExpression = Cast< UTG_Expression_InputParam>(Node->GetExpression());
96 Если (InputParamExpression)
98   Если (InputParamExpression->bIsConstant)
99     Вызывает Section.AddMenuEntry(FTG_EditorCommands::Get().ConvertInputParameterFromConstant)
100   Иначе
101     Вызывает Section.AddMenuEntry(FTG_EditorCommands::Get().ConvertInputParameterToConstant)
107 Если (Context->Pin && Context->Pin->Direction == EEdGraphPinDirection::EGPD_Output)
109   Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaPinActions", LOCTEXT("PinActionsMenuHeader", "Pin Actions"));
111   Вызывает Section.AddMenuEntry("SetPreview", LOCTEXT("SelectPin", "Set as preview"), LOCTEXT("SelectPinTooltip", "Set this pin as thumb and preview"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Pin = Context->Pin, InNode = Context->Node, this] { const UTG_EdGraphNode* TGEdNode = Cast<UTG_EdGraphNode>(InNode); if (TGEdNode) { const_cast<UTG_EdGraphNode*>(TGEdNode)->SelectPin(const_cast<UEdGraphPin*>(Pin), true); // assign the current selected pin ion the node UTG_EdGraph* TSEdGraph = Cast<UTG_EdGraph>(InNode->GetGraph()); TSEdGraph->PinSelectionManager.UpdateSelection(const_cast<UEdGraphPin*>(Pin)); } }), FCanExecuteAction::CreateLambda([Pin = Context->Pin, this] { return Pin != GetSelectedPin(); })))
134 Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaGeneral", LOCTEXT("GeneralHeader", "General"));
135 Если (this->GetCanRenameNode())
137   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Rename)
139 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
141 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
142 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
143 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
146 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
```

<a id="sym-819093"></a>

## UTG_EdGraphNode::GetNodeContextMenuActions::__anon656b5da10102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 117 · function

```
UTG_EdGraphNode::GetNodeContextMenuActions::__anon656b5da10102
```

Лямбда AST · строки 117–125

```
116 Захват лямбды — [Pin = Context->Pin, InNode = Context->Node, this]
118 Объявляет — const UTG_EdGraphNode* TGEdNode = Cast<UTG_EdGraphNode>(InNode);
119 Если (TGEdNode)
121   Вызывает const_cast<UTG_EdGraphNode*>(TGEdNode)->SelectPin(const_cast<UEdGraphPin*>(Pin), true)
122   Объявляет — UTG_EdGraph* TSEdGraph = Cast<UTG_EdGraph>(InNode->GetGraph());
123   Вызывает TSEdGraph->PinSelectionManager.UpdateSelection(const_cast<UEdGraphPin*>(Pin))
```

<a id="sym-819094"></a>

## UTG_EdGraphNode::GetNodeContextMenuActions::__anon656b5da10202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 127 · function

```
UTG_EdGraphNode::GetNodeContextMenuActions::__anon656b5da10202
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [Pin = Context->Pin, this]
128 Возвращает Pin != GetSelectedPin()
```

<a id="sym-819095"></a>

## UTG_EdGraphNode::AllocateDefaultPins

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 149 · function

```
void UTG_EdGraphNode::AllocateDefaultPins()
```

AST с фрагментами · строки 149–221

```
151 Объявляет — bool showAdvancedPinDisplay = false;
152 Перебор — for (auto Pin : GetNode()->Pins)
155   Если (Pin // Need a valid Pin obviously && !(Pin->IsPrivate()) // Not PRIVATE && !(Pin->IsParam() && Pin->IsOutput()) // Not PARAM OUTPUT && !(Pin->IsParam() && Pin->IsInput() && (Pin->GetArgumentCPPTypeName() == TEXT("FTG_Texture"))) // Not Input Param of type FTG_Texture (special case of the InputTextureParam) )
163     Объявляет — TWeakObjectPtr<UObject> PinSubCategoryObject = nullptr;
164     Объявляет — FName PinCategory = GetPinCategory(Pin, PinSubCategoryObject);
165     Объявляет — FName PinSubCategory(Pin->GetArgumentCPPTypeName());
166     Объявляет — FName PinName(Pin->GetArgumentName());
169     Если (PinCategory.IsNone())
170       Переходит к следующей итерации — continue;
172     Объявляет — UEdGraphPin* NewPin = nullptr;
173     Если (Pin->IsInput())
175       Записывает в NewPin значение CreatePin(EGPD_Input, PinCategory, PinSubCategory, PinSubCategoryObject.Get(), PinName)
177     Иначе
177       Если (Pin->IsOutput())
179         Записывает в NewPin значение CreatePin(EGPD_Output, PinCategory, PinSubCategory, PinSubCategoryObject.Get(), PinName)
180         Объявляет — FProperty* Property = Pin->GetExpressionProperty();
182         Если (Property && !Property->HasMetaData("HideInnerPropertiesInNode"))
184           Обновляет showAdvancedPinDisplay операцией |= с Pin->IsOutput() && Pin->GetArgument().IsTexture()
187       Иначе
189         Вызывает UE_LOGF(LogTemp, Warning, "UTG_EdGraphNode::AllocateDefaultPins Unimplemented type: %ls", *Pin->GetArgumentCPPTypeName().ToString())
193     Записывает в NewPin->bAdvancedView значение Pin->IsSetting()
194     Обновляет showAdvancedPinDisplay операцией |= с Pin->IsSetting()
196     Записывает в NewPin->bNotConnectable значение Pin->IsNotConnectable() || Pin->IsParam()
199     Объявляет — FString DefaultValue = Pin->GetEvaluatedVarValue();
200     Записывает в NewPin->DefaultValue значение DefaultValue
204     Объявляет — FProperty* Property = Pin->GetExpressionProperty();
207     Если (Property && Property->GetClass()->IsChildOf(FObjectProperty::StaticClass()))
209       Записывает в NewPin->DefaultObject значение Pin->EditSelfVar()->GetAs<TObjectPtr<UObject>>()
212     Записывает в NewPin->PinFriendlyName значение FText::FromName(Pin->GetAliasName())
213     Записывает в NewPin->PinToolTip значение Pin->LogTooltip()
215     Ветка препроцессора — #if WITH_EDITOR
216       Вызывает UpdatePinVisibility(NewPin, Pin)
220 Записывает в AdvancedPinDisplay значение showAdvancedPinDisplay ? ENodeAdvancedPins::Hidden : ENodeAdvancedPins::NoPins
```

<a id="sym-819096"></a>

## UTG_EdGraphNode::GetPinCategory

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 223 · function

```
FName UTG_EdGraphNode::GetPinCategory(UTG_Pin * Pin,TWeakObjectPtr<UObject> & SubCategoryObj)
```

AST · строки 223–333

```
225 Объявляет — FName PinCategory("PinCategory");
228 Объявляет — FProperty* Property = Pin->GetExpressionProperty();
229 Если (Property)
231   Объявляет — FFieldClass* PropertyClass = Property->GetClass();
232   Если (PropertyClass == FFloatProperty::StaticClass())
234     Записывает в PinCategory значение UTG_EdGraphSchema::PC_Float
236   Иначе
236     Если (PropertyClass == FDoubleProperty::StaticClass())
238       Записывает в PinCategory значение UTG_EdGraphSchema::PC_Double
240     Иначе
240       Если (PropertyClass == FIntProperty::StaticClass())
242         Записывает в PinCategory значение UTG_EdGraphSchema::PC_Int
244       Иначе
244         Если (PropertyClass == FUInt32Property::StaticClass())
246           Записывает в PinCategory значение UTG_EdGraphSchema::PC_Int
248         Иначе
248           Если (PropertyClass == FEnumProperty::StaticClass())
250             Записывает в PinCategory значение UTG_EdGraphSchema::PC_Enum
251             Записывает в SubCategoryObj значение CastField<FEnumProperty>(Property)->GetEnum()
253           Иначе
253             Если (PropertyClass == FByteProperty::StaticClass())
255               Записывает в PinCategory значение UTG_EdGraphSchema::PC_Byte
256               Записывает в SubCategoryObj значение CastField<FByteProperty>(Property)->GetIntPropertyEnum()
258             Иначе
258               Если (PropertyClass == FBoolProperty::StaticClass())
260                 Записывает в PinCategory значение UTG_EdGraphSchema::PC_Boolean
262               Иначе
262                 Если (PropertyClass == FStructProperty::StaticClass())
264                   Записывает в PinCategory значение UTG_EdGraphSchema::PC_Struct
265                   Объявляет — UScriptStruct* Struct = CastField<FStructProperty>(Property)->Struct;
267                   Если (Struct)
269                     Записывает в SubCategoryObj значение Struct
272                 Иначе
272                   Если (PropertyClass == FArrayProperty::StaticClass())
274                     Записывает в PinCategory значение UTG_EdGraphSchema::PC_Array
276                     Объявляет — FArrayProperty* ArrayProperty = static_cast<FArrayProperty*>( Property );
277                     Объявляет — FProperty* ArrayTypeProperty = ArrayProperty->Inner;
279                     Если (ArrayTypeProperty->IsA(FStructProperty::StaticClass()))
281                       Объявляет — UScriptStruct* Struct = CastField<FStructProperty>(ArrayTypeProperty)->Struct;
283                       Если (Struct)
285                         Записывает в SubCategoryObj значение Struct
289                   Иначе
289                     Если (PropertyClass->IsChildOf(FObjectProperty::StaticClass()))
291                       Объявляет — UClass* ObjPropertyClass = CastField<FObjectProperty>(Property)->PropertyClass;
294                       Если (ObjPropertyClass == UMaterial::StaticClass())
296                         Возвращает NAME_None
299                       Записывает в PinCategory значение UTG_EdGraphSchema::PC_Object
300                       Записывает в SubCategoryObj значение TWeakObjectPtr<UClass>(ObjPropertyClass)
304 Иначе
308   Объявляет — auto ArgCPPType = Pin->GetArgumentCPPTypeName();
309   Если (ArgCPPType == TG_TypeUtils::FloatTypeName)
311     Записывает в PinCategory значение UTG_EdGraphSchema::PC_Float
313   Иначе
313     Если (ArgCPPType == TG_TypeUtils::Int32TypeName)
315       Записывает в PinCategory значение UTG_EdGraphSchema::PC_Int
317     Иначе
317       Если ( ArgCPPType == TG_TypeUtils::Int64TypeName)
319         Записывает в PinCategory значение UTG_EdGraphSchema::PC_Int64
321       Иначе
321         Если ( ArgCPPType == TG_TypeUtils::BoolTypeName)
323           Записывает в PinCategory значение UTG_EdGraphSchema::PC_Boolean
325         Иначе
325           Если (ArgCPPType == TG_TypeUtils::DoubleTypeName)
327             Записывает в PinCategory значение UTG_EdGraphSchema::PC_Double
332 Возвращает PinCategory
```

<a id="sym-819097"></a>

## UTG_EdGraphNode::ReconstructNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 335 · function

```
void UTG_EdGraphNode::ReconstructNode()
```

AST · строки 335–391

```
337 Вызывает Modify()
338 Объявляет — const UEdGraphPin* SelectedPinPtr = GetSelectedPin();
339 Объявляет — const FName SelectedPinName = (SelectedPinPtr) ? SelectedPinPtr->PinName : FName();
341 Записывает в SelectedPin значение nullptr
343 Объявляет — UEdGraphPin* NewSelectedPin = nullptr;
345 Объявляет — TArray<UEdGraphPin*> OldPins = MoveTemp(Pins);
346 Вызывает Pins.Reset()
349 Вызывает AllocateDefaultPins()
352 Перебор — for (UEdGraphPin* OldPin : OldPins)
355   Объявляет — const FName& OldPinName = OldPin->PinName;
356   Объявляет — UEdGraphPin** NewPin = Pins.FindByPredicate([&OldPinName](UEdGraphPin* InPin) { return InPin->PinName == OldPinName; });
357   Если (NewPin)
360     Объявляет — UTG_Pin* TGPin = Node->GetPin(Node->GetPinId(OldPinName));
361     Если (TGPin->IsConnected() || OldPin->HasAnyConnections())
363       Вызывает (*NewPin)->MovePersistentDataFromOldPin(*OldPin)
366     Если ((*NewPin)->PinName == SelectedPinName)
368       Записывает в NewSelectedPin значение (*NewPin)
374 Перебор — for (UEdGraphPin* OldPin : OldPins)
376   Вызывает RemovePin(OldPin)
380 Вызывает OnNodeReconstructDelegate.Broadcast()
383 Если (!NewSelectedPin && GetOutputPins().Num() > 0)
385   Записывает в NewSelectedPin значение GetOutputPins()[0]
388 Вызывает SelectPin(NewSelectedPin, true)
389 Объявляет — UTG_EdGraph* TSEdGraph = Cast<UTG_EdGraph>(GetGraph());
390 Вызывает TSEdGraph->PinSelectionManager.UpdateSelection(NewSelectedPin)
```

<a id="sym-819098"></a>

## UTG_EdGraphNode::ReconstructNode::__anon656b5da10302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 356 · function

```
UTG_EdGraphNode::ReconstructNode::__anon656b5da10302(UEdGraphPin* InPin)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — [&OldPinName]
356 Возвращает InPin->PinName == OldPinName
```

<a id="sym-819099"></a>

## UTG_EdGraphNode::GetTitleDetail

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 393 · function

```
FString UTG_EdGraphNode::GetTitleDetail()
```

AST · строки 393–451

```
395 Объявляет — FString Details = "";
396 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GetSchema());
397 Объявляет — TArray<const UTG_Pin*> OutPins;
398 Вызывает GetNode()->GetOutputPins(OutPins)
399 Объявляет — UTG_Expression* Expression = GetNode()->GetExpression();
401 Объявляет — const UEdGraphPin* SelectedPinPtr = GetSelectedPin();
403 Перебор — for (auto Pin : OutPins)
405   Объявляет — const UTG_Pin* TGPin = Pin;
407   Если (SelectedPinPtr)
409     Записывает в TGPin значение Schema->GetTGPinFromEdPin(SelectedPinPtr)
413   Объявляет — FTG_Texture Texture;
414   Если ((Pin == TGPin) && Pin->GetValue(Texture))
416     Если (Texture.RasterBlob)
418       Объявляет — FString ArrayInfo;
420       Если (Pin->IsArgTextureArray())
422         Объявляет — FTG_VariantArray VarArray;
423         Вызывает Pin->GetValue(VarArray)
424         Записывает в ArrayInfo значение FString::Printf(TEXT("[%d]"), VarArray.Num())
427       Объявляет — const auto Desc = Texture.RasterBlob->GetDescriptor();
428       Объявляет — FStringFormatNamedArguments Args;
430       Объявляет — bool bIsSRGB = Desc.bIsSRGB;
432       Объявляет — FTG_TextureDescriptor OutputSettings;
434       Если (Expression)
436         Записывает в bIsSRGB значение Expression->BaseOutputSettings.bIsSRGB
439       Вызывает Args.Add(TEXT("Channels"), TextureHelper::GetChannelsTextFromItemsPerPoint(Desc.ItemsPerPoint))
440       Вызывает Args.Add(TEXT("Format"), Desc.FormatToString(Desc.Format))
441       Вызывает Args.Add(TEXT("IsSRGB"), bIsSRGB ? "sRGB" : "Linear")
442       Вызывает Args.Add(TEXT("ArrayInfo"), ArrayInfo)
443       Вызывает Args.Add(TEXT("Width"), FString::FromInt(Desc.Width))
444       Вызывает Args.Add(TEXT("Height"), FString::FromInt(Desc.Height))
445       Записывает в Details значение FString::Format(TEXT("{Channels}_{Format}, {IsSRGB} {ArrayInfo}\n{Width}x{Height}"), Args)
446       Выходит из ближайшего цикла или switch — break;
450 Возвращает Details
```

<a id="sym-819100"></a>

## UTG_EdGraphNode::PrepareForCopying

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 453 · function

```
void UTG_EdGraphNode::PrepareForCopying()
```

AST · строки 453–460

```
455 Если (Node)
458   Вызывает Node->Rename(NULL, this, REN_DontCreateRedirectors)
```

<a id="sym-819101"></a>

## UTG_EdGraphNode::CanUserDeleteNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 462 · function

```
bool UTG_EdGraphNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 462–465

```
464 Возвращает true
```

<a id="sym-819102"></a>

## UTG_EdGraphNode::PostCopyNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 467 · function

```
void UTG_EdGraphNode::PostCopyNode()
```

AST · строки 467–476

```
469 Если (Node)
471   Объявляет — UTG_EdGraph* EdGraph = CastChecked<UTG_EdGraph>(GetGraph());
472   Объявляет — UTG_Graph* Graph = EdGraph->TextureGraph->Graph();
473   Вызывает check(Graph)
474   Вызывает Node->Rename(nullptr, Graph, REN_DontCreateRedirectors | REN_DoNotDirty)
```

<a id="sym-819103"></a>

## UTG_EdGraphNode::PostPasteNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 478 · function

```
void UTG_EdGraphNode::PostPasteNode()
```

AST · строки 478–490

```
480 Объявляет — UTG_EdGraph* EdGraph = CastChecked<UTG_EdGraph>(GetGraph());
481 Объявляет — UTG_Graph* Graph = EdGraph->TextureGraph->Graph();
482 Вызывает check(Graph)
484 Вызывает Node->Pins.Empty()
485 Вызывает Node->Rename(nullptr, Graph, REN_DontCreateRedirectors | REN_DoNotDirty)
488 Вызывает Graph->AddPostPasteNode(Node)
```

<a id="sym-819104"></a>

## UTG_EdGraphNode::UpdatePinVisibility

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 493 · function

```
void UTG_EdGraphNode::UpdatePinVisibility(UEdGraphPin * Pin,UTG_Pin * TGPin) const
```

AST · строки 493–520

```
495 Объявляет — UTG_Expression* Expression = GetNode()->GetExpression();
496 Объявляет — bool bCanEditChange = !TGPin->IsConnected();
497 Объявляет — bool bEditConditionHides = false;
500 Объявляет — FProperty* Property = TGPin->GetExpressionProperty();
501 Если (Property)
503   Записывает в bCanEditChange значение Expression->CanEditChange(Property)
504   Записывает в bEditConditionHides значение Property->HasMetaData("EditConditionHides")
507   Объявляет — FName NAME_EditCondition(TEXT("EditCondition"));
508   Вызывает Property->SetMetaData(NAME_EditCondition, bCanEditChange ? TEXT("true") : TEXT("false"))
511 Записывает в Pin->bHidden значение !bCanEditChange && bEditConditionHides
512 Записывает в Pin->bDefaultValueIsReadOnly значение !bCanEditChange
516 Если (Pin->bHidden && !GIsTransacting)
518   Вызывает Pin->GetSchema()->BreakPinLinks(*Pin, false)
```

<a id="sym-819105"></a>

## UTG_EdGraphNode::UpdateInputPinsVisibility

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 522 · function

```
void UTG_EdGraphNode::UpdateInputPinsVisibility() const
```

AST · строки 522–540

```
524 Объявляет — auto Expression = Node->GetExpression();
526 Перебор — for (FTG_Id OtherPinId : Node->GetInputPinIds())
528   Объявляет — TObjectPtr<UTG_Pin> TGPin = Node->GetGraph()->GetPin(OtherPinId);
529   Вызывает check(TGPin)
531   Объявляет — const FName& OtherPinName = TGPin->GetArgumentName();
532   Объявляет — UEdGraphPin* EdPin = FindPin(OtherPinName, EEdGraphPinDirection::EGPD_Input);
535   Если (EdPin)
537     Вызывает UpdatePinVisibility(EdPin, TGPin)
```

<a id="sym-819106"></a>

## UTG_EdGraphNode::UpdatePinsEditCondition

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 542 · function

```
void UTG_EdGraphNode::UpdatePinsEditCondition() const
```

AST · строки 542–565

```
544 Объявляет — auto Expression = Node->GetExpression();
546 Перебор — for (FTG_Id OtherPinId : Node->GetInputPinIds())
548   Объявляет — TObjectPtr<UTG_Pin> TGPin = Node->GetGraph()->GetPin(OtherPinId);
551   Если (TGPin)
554     Объявляет — FProperty* Property = TGPin->GetExpressionProperty();
555     Если (Property)
557       Объявляет — bool bCanEditChange = Expression->CanEditChange(Property);
560       Объявляет — FName NAME_EditCondition(TEXT("EditCondition"));
561       Вызывает Property->SetMetaData(NAME_EditCondition, bCanEditChange ? TEXT("true") : TEXT("false"))
```

<a id="sym-819107"></a>

## UTG_EdGraphNode::PinDefaultValueChangedWithTweaking

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 568 · function

```
void UTG_EdGraphNode::PinDefaultValueChangedWithTweaking(UEdGraphPin * Pin,bool bIsTweaking)
```

AST · строки 568–589

```
570 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GetSchema());
571 Объявляет — UTG_Pin* TGPin = Schema->GetTGPinFromEdPin(Pin);
573 Вызывает TGPin->FromString(Pin->DefaultValue, bIsTweaking)
576 Объявляет — FProperty* Property = TGPin->GetExpressionProperty();
577 Если (Property && Property->GetClass()->IsChildOf(FObjectProperty::StaticClass()))
579   Записывает в Pin->DefaultObject значение TGPin->EditSelfVar()->GetAs<TObjectPtr<UObject>>()
582 Ветка препроцессора — #if WITH_EDITOR
584   Если (Property != nullptr && Property->HasMetaData("RegenPinsOnChange"))
586     Вызывает UpdatePinsAndReconstructNode()
```

<a id="sym-819108"></a>

## UTG_EdGraphNode::PinConnectionListChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 591 · function

```
void UTG_EdGraphNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 591–595

```
593 Вызывает Super::PinConnectionListChanged(Pin)
594 Записывает в Pin->bDefaultValueIsReadOnly значение Pin->HasAnyConnections()
```

<a id="sym-819109"></a>

## UTG_EdGraphNode::AutowireNewNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 597 · function

```
void UTG_EdGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 597–634

```
599 Если (Node == nullptr || FromPin == nullptr)
601   Завершает вызов без значения
604 Объявляет — const bool bFromPinIsInput = FromPin->Direction == EEdGraphPinDirection::EGPD_Input;
605 Объявляет — TArray<FTG_Id> OtherPinsList;
606 Если (bFromPinIsInput)
608   Вызывает OtherPinsList.Append(Node->GetOutputPinIds())
610 Иначе
612   Вызывает OtherPinsList.Append(Node->GetInputPinIds())
616 Перебор — for (FTG_Id OtherPinId : OtherPinsList)
618   Объявляет — TObjectPtr<UTG_Pin> OtherPin = Node->GetGraph()->GetPin(OtherPinId);
619   Вызывает check(OtherPin)
621   Если (!OtherPin->IsNotConnectable() && !OtherPin->IsParam())
623     Объявляет — const FName& OtherPinName = OtherPin->GetArgumentName();
624     Объявляет — UEdGraphPin* ToPin = FindPinChecked(OtherPinName, bFromPinIsInput ? EEdGraphPinDirection::EGPD_Output : EEdGraphPinDirection::EGPD_Input);
625     Если (ToPin && GetSchema()->TryCreateConnection(FromPin, ToPin))
628       Выходит из ближайшего цикла или switch — break;
633 Вызывает NodeConnectionListChanged()
```

<a id="sym-819110"></a>

## UTG_EdGraphNode::GetNodeTitle

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 636 · function

```
FText UTG_EdGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 636–639

```
638 Возвращает FText::FromString(GetNode()->GetNodeName().ToString())
```

<a id="sym-819111"></a>

## UTG_EdGraphNode::OnRenameNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 641 · function

```
void UTG_EdGraphNode::OnRenameNode(const FString & NewName)
```

AST · строки 641–645

```
643 Вызывает Node->GetExpression()->Modify()
644 Вызывает Node->GetExpression()->SetTitleName(FName(NewName))
```

<a id="sym-819112"></a>

## UTG_EdGraphNode::GetNodeAlpha

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 647 · function

```
float UTG_EdGraphNode::GetNodeAlpha() const
```

AST · строки 647–650

```
649 Возвращает CVarTGNodeOpacity.GetValueOnGameThread() == 1 ? 1.0f : 0.7f
```

<a id="sym-819113"></a>

## UTG_EdGraphNode::GetTitleColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 652 · function

```
FLinearColor UTG_EdGraphNode::GetTitleColor() const
```

AST · строки 652–656

```
654 Объявляет — FName ExpressionCategory = GetNode()->GetExpression()->GetCategory();
655 Возвращает UTG_EdGraphSchema::GetCategoryColor(ExpressionCategory)
```

<a id="sym-819114"></a>

## UTG_EdGraphNode::GetNodeTitleColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 658 · function

```
FLinearColor UTG_EdGraphNode::GetNodeTitleColor() const
```

AST · строки 658–664

```
660 Объявляет — auto TitleColor = GetTitleColor();
661 Записывает в TitleColor.A значение GetNodeAlpha()
663 Возвращает TitleColor
```

<a id="sym-819115"></a>

## UTG_EdGraphNode::GetNodeBodyTintColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 666 · function

```
FLinearColor UTG_EdGraphNode::GetNodeBodyTintColor() const
```

AST · строки 666–671

```
668 Объявляет — FLinearColor BodyColor = UTG_EdGraphSchema::NodeBodyColor;
669 Записывает в BodyColor.A значение GetNodeAlpha()
670 Возвращает BodyColor
```

<a id="sym-819116"></a>

## UTG_EdGraphNode::UpdatePosition

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 673 · function

```
void UTG_EdGraphNode::UpdatePosition()
```

AST · строки 673–681

```
675 Если (Node)
677   Вызывает Node->Modify()
678   Записывает в Node->EditorData.PosX значение NodePosX
679   Записывает в Node->EditorData.PosY значение NodePosY
```

<a id="sym-819117"></a>

## UTG_EdGraphNode::OnNodePostEvaluate

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 683 · function

```
void UTG_EdGraphNode::OnNodePostEvaluate(const FTG_EvaluationContext * EvaluationContext)
```

AST · строки 683–690

```
685 Если (OnNodePostEvaluateDelegate.IsBound())
687   Вызывает OnNodePostEvaluateDelegate.Broadcast(EvaluationContext)
688 Операция — ;
689 Вызывает OnNodeChanged(GetNode())
```

<a id="sym-819118"></a>

## UTG_EdGraphNode::UpdateEdPinDefaultValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 692 · function

```
bool UTG_EdGraphNode::UpdateEdPinDefaultValue(UEdGraphPin * EdPin,const UTG_EdGraphSchema * Schema)
```

AST · строки 692–723

```
694 Объявляет — bool bShouldUpdatePinsVisibility = false;
695 Объявляет — UTG_Pin* TSPin = Schema->GetTGPinFromEdPin(EdPin);
696 Если (TSPin)
698   Объявляет — UTG_EdGraph* EdGraph = CastChecked<UTG_EdGraph>(GetGraph());
701   Объявляет — FString DefaultValue = TSPin->GetEvaluatedVarValue();
704   Объявляет — FProperty* Property = TSPin->GetExpressionProperty();
706   Ветка препроцессора — #if WITH_EDITOR
708     Записывает в bShouldUpdatePinsVisibility значение (Property != nullptr && Property->HasMetaData("RegenPinsOnChange")) && EdPin->DefaultValue != DefaultValue
712   Записывает в EdPin->bDefaultValueIsReadOnly значение false
713   Записывает в EdPin->DefaultValue значение DefaultValue
716   Если (Property && Property->GetClass()->IsChildOf(FObjectProperty::StaticClass()))
718     Записывает в EdPin->DefaultObject значение TSPin->EditSelfVar()->GetAs<TObjectPtr<UObject>>()
720   Записывает в EdPin->bDefaultValueIsReadOnly значение EdPin->HasAnyConnections()
722 Возвращает bShouldUpdatePinsVisibility
```

<a id="sym-819119"></a>

## UTG_EdGraphNode::UpdatePinsAndReconstructNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 725 · function

```
void UTG_EdGraphNode::UpdatePinsAndReconstructNode()
```

AST · строки 725–736

```
727 Вызывает UpdateInputPinsVisibility()
730 Объявляет — TEnumAsByte<ENodeAdvancedPins::Type> CachedAdvancedPinDisplay = this->AdvancedPinDisplay;
731 Вызывает ReconstructNode()
732 Записывает в this->AdvancedPinDisplay значение CachedAdvancedPinDisplay
735 Вызывает Cast<UTG_EdGraph>(GetGraph())->RefreshEditorDetails()
```

<a id="sym-819120"></a>

## UTG_EdGraphNode::OnNodeChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 738 · function

```
void UTG_EdGraphNode::OnNodeChanged(UTG_Node * InNode)
```

AST · строки 738–755

```
740 Объявляет — bool bShouldUpdatePinsVisibility = false;
742 Перебор — for(UEdGraphPin* EdPin : Pins)
744   Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GetSchema());
745   Обновляет bShouldUpdatePinsVisibility операцией |= с UpdateEdPinDefaultValue(EdPin, Schema)
747 Ветка препроцессора — #if WITH_EDITOR
749   Если (bShouldUpdatePinsVisibility)
751     Вызывает UpdatePinsAndReconstructNode()
```

<a id="sym-819121"></a>

## UTG_EdGraphNode::PostTransacted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 757 · function

```
void UTG_EdGraphNode::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 757–772

```
759 Вызывает Super::PostTransacted(TransactionEvent)
761 Объявляет — TArray<FName> PropertiesChanged = TransactionEvent.GetChangedProperties();
763 Если (PropertiesChanged.Contains(TEXT("bCommentBubblePinned")))
765   Вызывает UpdateCommentBubblePinned()
768 Если (PropertiesChanged.Contains(TEXT("NodePosX")) || PropertiesChanged.Contains(TEXT("NodePosY")))
770   Вызывает UpdatePosition()
```

<a id="sym-819122"></a>

## UTG_EdGraphNode::OnUpdateCommentText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 774 · function

```
void UTG_EdGraphNode::OnUpdateCommentText(const FString & NewComment)
```

AST · строки 774–782

```
776 Вызывает Super::OnUpdateCommentText(NewComment)
777 Если (Node && Node->EditorData.NodeComment != NewComment)
779   Вызывает Node->Modify()
780   Записывает в Node->EditorData.NodeComment значение NewComment
```

<a id="sym-819123"></a>

## UTG_EdGraphNode::OnCommentBubbleToggled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 784 · function

```
void UTG_EdGraphNode::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

AST · строки 784–793

```
786 Вызывает Super::OnCommentBubbleToggled(bInCommentBubbleVisible)
788 Если (Node && Node->EditorData.bCommentBubbleVisible != bInCommentBubbleVisible)
790   Вызывает Node->Modify()
791   Записывает в Node->EditorData.bCommentBubbleVisible значение bInCommentBubbleVisible
```

<a id="sym-819124"></a>

## UTG_EdGraphNode::UpdateCommentBubblePinned

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 795 · function

```
void UTG_EdGraphNode::UpdateCommentBubblePinned()
```

AST · строки 795–802

```
797 Если (Node)
799   Вызывает Node->Modify()
800   Записывает в Node->EditorData.bCommentBubblePinned значение bCommentBubblePinned
```

<a id="sym-819125"></a>

## UTG_EdGraphNode::GetOutputPins

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 804 · function

```
TArray<UEdGraphPin * > UTG_EdGraphNode::GetOutputPins() const
```

AST · строки 804–815

```
806 Объявляет — TArray<UEdGraphPin*> OutputPins;
807 Перебор — for (auto Pin : Pins)
809   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
811     Вызывает OutputPins.Add(Pin)
814 Возвращает MoveTemp(OutputPins)
```

<a id="sym-819126"></a>

## UTG_EdGraphNode::GetTextureOutputPins

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphNode.cpp, строка 817 · function

```
TArray<UEdGraphPin * > UTG_EdGraphNode::GetTextureOutputPins() const
```

AST · строки 817–834

```
819 Объявляет — TArray<UEdGraphPin*> TexturedOutputPins;
820 Объявляет — auto OutputPins = GetOutputPins();
821 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GetSchema());
823 Перебор — for (auto Pin : OutputPins)
825   Объявляет — UTG_Pin* TGPin = Schema->GetTGPinFromEdPin(Pin);
827   Если (TGPin->GetArgument().IsTexture())
830     Вызывает TexturedOutputPins.Add(Pin)
833 Возвращает MoveTemp(TexturedOutputPins)
```

<a id="sym-819127"></a>

## UTG_EdGraphSchema::GetGraphContextActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 70 · function

```
void UTG_EdGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 70–77

```
72 Вызывает Super::GetGraphContextActions(ContextMenuBuilder)
74 Вызывает GetTG_ExpressionsActions(ContextMenuBuilder)
76 Вызывает GetCommentAction(ContextMenuBuilder, ContextMenuBuilder.CurrentGraph)
```

<a id="sym-819128"></a>

## UTG_EdGraphSchema::GetTG_ExpressionsActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 79 · function

```
void UTG_EdGraphSchema::GetTG_ExpressionsActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

AST · строки 79–115

```
81 Объявляет — TArray<UClass*> TG_ExpressionClasses;
82 Цикл — for (TObjectIterator<UClass> It; It; ++It)
84   Объявляет — UClass* Class = *It;
86   Если (Class->IsChildOf(UTG_Expression::StaticClass()) && !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_Hidden))
89     Вызывает TG_ExpressionClasses.Add(Class)
93 Перебор — for (UClass* TG_ExpressionClass : TG_ExpressionClasses)
95   Если (const UTG_Expression* TG_Expression = TG_ExpressionClass->GetDefaultObject<UTG_Expression>())
97     Объявляет — static const FName DefaultCategory = TG_Category::Default;
99     Объявляет — const FText MenuDesc = FText::FromString(TG_Expression->GetDefaultName().ToString());
100     Объявляет — FName Category = TG_Expression->GetCategory();
102     Если (Category.IsNone())
103       Записывает в Category значение DefaultCategory
105     Если (!MenuDesc.IsEmpty())
107       Объявляет — const FText Description = TG_Expression->GetTooltipText();
109       Объявляет — TSharedPtr<FTG_EdGraphSchemaAction_NewNode> NewAction(new FTG_EdGraphSchemaAction_NewNode(FText::FromString(Category.ToString()), MenuDesc, Description,0));
110       Записывает в NewAction->TG_ExpressionClass значение TG_ExpressionClass
111       Вызывает ActionMenuBuilder.AddAction(NewAction)
```

<a id="sym-819129"></a>

## UTG_EdGraphSchema::GetCommentAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 116 · function

```
void UTG_EdGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph) const
```

AST · строки 116–128

```
118 Если (!ActionMenuBuilder.FromPin)
121   Объявляет — const FText CommentMenuDesc = LOCTEXT("CommentDesc", "New Comment");
122   Объявляет — const FText CommentCategory;
123   Объявляет — const FText CommentDescription = LOCTEXT("CommentToolTip", "Creates a comment.");
125   Объявляет — const TSharedPtr<FTG_EdGraphSchemaAction_NewComment> NewCommentAction(new FTG_EdGraphSchemaAction_NewComment(CommentCategory, CommentMenuDesc, CommentDescription, 0));
126   Вызывает ActionMenuBuilder.AddAction(NewCommentAction)
```

<a id="sym-819130"></a>

## UTG_EdGraphSchema::GetTGNodeFromEdPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 129 · function

```
UTG_Node * UTG_EdGraphSchema::GetTGNodeFromEdPin(const UEdGraphPin * InPin) const
```

AST · строки 129–140

```
131 Если (InPin)
133   Объявляет — UTG_EdGraphNode* EdNode = CastChecked<UTG_EdGraphNode>(InPin->GetOwningNode());
134   Если (EdNode)
136     Возвращает EdNode->GetNode()
139 Возвращает nullptr
```

<a id="sym-819131"></a>

## UTG_EdGraphSchema::GetTGPinFromEdPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 142 · function

```
UTG_Pin * UTG_EdGraphSchema::GetTGPinFromEdPin(const UEdGraphPin * InPin) const
```

AST · строки 142–151

```
144 Объявляет — UTG_Node* Node = GetTGNodeFromEdPin(InPin);
145 Если (Node)
148   Возвращает Node->GetPin(Node->GetPinId(InPin->GetFName()))
150 Возвращает nullptr
```

<a id="sym-819132"></a>

## UTG_EdGraphSchema::TrySetDefaultValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 152 · function

```
void UTG_EdGraphSchema::TrySetDefaultValue(UEdGraphPin & Pin,const FString & NewDefaultValue,bool bMarkAsModified) const
```

AST · строки 152–162

```
154 Записывает в Pin.DefaultValue значение NewDefaultValue
156 Ветка препроцессора — #if WITH_EDITOR
157   Объявляет — UTG_EdGraphNode* Node = Cast<UTG_EdGraphNode>(Pin.GetOwningNode());
158   Вызывает check(Node)
159   Вызывает Node->PinDefaultValueChangedWithTweaking(&Pin, !bMarkAsModified)
```

<a id="sym-819133"></a>

## UTG_EdGraphSchema::TrySetDefaultObject

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 164 · function

```
void UTG_EdGraphSchema::TrySetDefaultObject(UEdGraphPin & Pin,UObject * NewDefaultObject,bool bMarkAsModified) const
```

AST · строки 164–175

```
166 Записывает в Pin.DefaultObject значение NewDefaultObject
167 Ветка препроцессора — #if WITH_EDITOR
168   Объявляет — UTG_EdGraphNode* Node = Cast<UTG_EdGraphNode>(Pin.GetOwningNode());
169   Вызывает check(Node)
172   Вызывает TrySetDefaultValue(Pin, NewDefaultObject ? NewDefaultObject->GetPathName() : FString(), bMarkAsModified)
```

<a id="sym-819134"></a>

## UTG_EdGraphSchema::CanCreateConnection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 177 · function

```
const FPinConnectionResponse UTG_EdGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

AST · строки 177–254

```
182 Если (A->GetOwningNode() == B->GetOwningNode())
184   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameNode", "Both are on the same node"))
188 Объявляет — const UEdGraphPin* InputPin = nullptr;
189 Объявляет — const UEdGraphPin* OutputPin = nullptr;
191 Если (!CategorizePinsByDirection(A, B, /*out*/ InputPin, /*out*/ OutputPin))
193   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionDirectionsNotCompatible", "Directions are not compatible"))
197 Объявляет — FText ResponseMessage;
198 Если (ConnectionCausesLoop(OutputPin, InputPin))
200   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionLoop", "Connection would cause loop").ToString())
204 Если (!ArePinsCompatible_Internal(OutputPin, InputPin))
206   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionPinsNotCompatible", "Pins are not compatible").ToString())
210 Если (InputPin->LinkedTo.Num() > 0)
212   Объявляет — const EMaterialValueType InputType = MCT_Float1;
213   Если (!(InputType & MCT_Execution))
215     Объявляет — ECanCreateConnectionResponse ReplyBreakOutputs;
216     Если (InputPin == A)
218       Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_A
219     Иначе
221       Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_B
223     Если (ResponseMessage.IsEmpty())
225       Записывает в ResponseMessage значение LOCTEXT("ConnectionReplace", "Replace existing connections")
227     Возвращает FPinConnectionResponse(ReplyBreakOutputs, ResponseMessage)
232 Если (OutputPin->LinkedTo.Num() > 0)
234   Объявляет — const EMaterialValueType OutputType = MCT_Float1;
235   Если (OutputType & MCT_Execution)
237     Объявляет — ECanCreateConnectionResponse ReplyBreakInputs;
238     Если (OutputPin == A)
240       Записывает в ReplyBreakInputs значение CONNECT_RESPONSE_BREAK_OTHERS_A
241     Иначе
243       Записывает в ReplyBreakInputs значение CONNECT_RESPONSE_BREAK_OTHERS_B
245     Если (ResponseMessage.IsEmpty())
247       Записывает в ResponseMessage значение LOCTEXT("ConnectionReplace", "Replace existing connections")
249     Возвращает FPinConnectionResponse(ReplyBreakInputs, ResponseMessage)
253 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, ResponseMessage)
```

<a id="sym-819135"></a>

## UTG_EdGraphSchema::ConnectionCausesLoop

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 256 · function

```
bool UTG_EdGraphSchema::ConnectionCausesLoop(const UEdGraphPin * FromPin,const UEdGraphPin * ToPin) const
```

AST · строки 256–268

```
258 Объявляет — UTG_Pin* TSPinA = GetTGPinFromEdPin(FromPin);
259 Объявляет — UTG_Pin* TSPinB = GetTGPinFromEdPin(ToPin);
260 Если (TSPinA && TSPinB)
262   Если (UTG_Graph::ConnectionCausesLoop(TSPinA, TSPinB))
264     Возвращает true
267 Возвращает false
```

<a id="sym-819136"></a>

## UTG_EdGraphSchema::ArePinsCompatible_Internal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 270 · function

```
bool UTG_EdGraphSchema::ArePinsCompatible_Internal(const UEdGraphPin * InA,const UEdGraphPin * InB) const
```

AST · строки 270–283

```
272 Объявляет — UTG_Pin* TSPinA = GetTGPinFromEdPin(InA);
273 Объявляет — UTG_Pin* TSPinB = GetTGPinFromEdPin(InB);
274 Если (TSPinA && TSPinB)
276   Объявляет — FName ConverterKey;
277   Если (UTG_Graph::ArePinsCompatible(TSPinA, TSPinB, ConverterKey))
279     Возвращает true
282 Возвращает false
```

<a id="sym-819137"></a>

## UTG_EdGraphSchema::TryCreateConnection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 285 · function

```
bool UTG_EdGraphSchema::TryCreateConnection(UEdGraphPin * InA,UEdGraphPin * InB) const
```

AST · строки 285–309

```
287 Объявляет — const bool bModified = Super::TryCreateConnection(InA, InB);
289 Если (bModified)
291   Вызывает check(InA && InB)
292   Объявляет — const UEdGraphPin* A = (InA->Direction == EGPD_Output) ? InA : InB;
293   Объявляет — const UEdGraphPin* B = (InA->Direction == EGPD_Input) ? InA : InB;
294   Вызывает check(A->Direction == EGPD_Output && B->Direction == EGPD_Input)
296   Объявляет — UTG_Node* TG_NodeA = GetTGNodeFromEdPin(A);
297   Объявляет — UTG_Node* TG_NodeB = GetTGNodeFromEdPin(B);
298   Вызывает check(TG_NodeA && TG_NodeB)
300   Объявляет — UTG_Graph* TG_Graph = TG_NodeA->GetGraph();
301   Вызывает check(TG_Graph)
303   Вызывает FTG_PinConnectionChange::StoreChange(TG_Graph, *TG_NodeB, B->PinName)
305   Объявляет — auto edge = TG_Graph->Connect(*TG_NodeA, A->PinName, *TG_NodeB, B->PinName);
308 Возвращает bModified
```

<a id="sym-819138"></a>

## UTG_EdGraphSchema::GetPinTypeColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 311 · function

```
FLinearColor UTG_EdGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 311–330

```
317 Если (PinType.PinSubCategory == TEXT("FTG_Texture"))
319   Возвращает ImagePinColor
321 Иначе
321   Если (PinType.PinSubCategory == TEXT("float") || PinType.PinSubCategory == TEXT("int32"))
323     Возвращает ScalarPinColor
325   Иначе
325     Если (PinType.PinSubCategory == TEXT("FLinearColor"))
327       Возвращает VectorPinColor
329 Возвращает ActivePinColor
```

<a id="sym-819139"></a>

## UTG_EdGraphSchema::GetSecondaryPinTypeColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 331 · function

```
FLinearColor UTG_EdGraphSchema::GetSecondaryPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 331–334

```
333 Возвращает FLinearColor::Black
```

<a id="sym-819140"></a>

## UTG_EdGraphSchema::BreakNodeLinks

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 336 · function

```
void UTG_EdGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

Передаёт управление Super::BreakNodeLinks с аргументами TargetNode. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает Super::BreakNodeLinks(TargetNode)
```

<a id="sym-819141"></a>

## UTG_EdGraphSchema::BreakPinLinks

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 341 · function

```
void UTG_EdGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

AST · строки 341–360

```
343 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "TG_EdGraphSchema_BreakPinLinks", "Break Pin Links"));
345 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotification)
347 Объявляет — UEdGraphNode* GraphNode = TargetPin.GetOwningNode();
349 Объявляет — UTG_EdGraphNode* TextureGraphNode = CastChecked<UTG_EdGraphNode>(GraphNode);
351 Объявляет — UTG_Node* TSNode = TextureGraphNode->GetNode();
352 Вызывает check(TSNode)
354 Объявляет — UTG_Graph* TextureGraph = TSNode->GetGraph();
355 Вызывает check(TextureGraph)
357 Вызывает FTG_PinConnectionBreakChange::StoreChange(TextureGraph, *TSNode, TargetPin.PinName)
359 Вызывает TextureGraph->RemovePinEdges(*TSNode, TargetPin.PinName)
```

<a id="sym-819142"></a>

## UTG_EdGraphSchema::BreakSinglePinLink

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 362 · function

```
void UTG_EdGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 362–383

```
364 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "TG_EdGraphSchema_BreakSinglePinLink", "Break Single Pin Links"));
366 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
368 Объявляет — UEdGraphNode* SourceGraphNode = SourcePin->GetOwningNode();
369 Объявляет — UEdGraphNode* TargetGraphNode = TargetPin->GetOwningNode();
371 Объявляет — UTG_EdGraphNode* SourceTextureGraphNode = CastChecked<UTG_EdGraphNode>(SourceGraphNode);
372 Объявляет — UTG_EdGraphNode* TargetTextureGraphNode = CastChecked<UTG_EdGraphNode>(TargetGraphNode);
374 Объявляет — UTG_Node* SourceTSNode = SourceTextureGraphNode->GetNode();
375 Объявляет — UTG_Node* TargetTSNode = TargetTextureGraphNode->GetNode();
376 Вызывает check(SourceTSNode && TargetTSNode)
378 Объявляет — UTG_Graph* TextureGraph = SourceTSNode->GetGraph();
379 Вызывает check(TextureGraph)
381 Вызывает FTG_PinConnectionBreakChange::StoreChange(TextureGraph, *TargetTSNode, TargetPin->PinName)
382 Вызывает TextureGraph->RemoveEdge(*SourceTSNode, SourcePin->PinName, *TargetTSNode, TargetPin->PinName)
```

<a id="sym-819143"></a>

## UTG_EdGraphSchema::DroppedAssetsOnGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 385 · function

```
void UTG_EdGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 385–447

```
387 Объявляет — UTG_EdGraph* TG_Graph = CastChecked<UTG_EdGraph>(Graph);
389 Объявляет — const int32 LocOffsetBetweenNodes = 32;
391 Объявляет — FVector2f ExpressionPosition = GraphPosition;
393 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Graph);
394 Перебор — for (const FAssetData& AssetData : Assets)
396   Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData))
398     Переходит к следующей итерации — continue;
401   Объявляет — UObject* Asset = AssetData.GetAsset();
402   Объявляет — UEdGraphNode* ExpressionNode = nullptr;
404   Объявляет — auto Tex = Cast<UTexture>(Asset);
405   Если (TextureHelper::CanSupportTexture(Tex))
408     Объявляет — UTG_Expression_Texture* TextureExpression = NewObject<UTG_Expression_Texture>();
409     Записывает в TextureExpression->Source значение Tex
411     Записывает в ExpressionNode значение FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode(TG_Graph, TextureExpression, nullptr, ExpressionPosition, true)
413   Иначе
413     Если (UMaterialInterface* Material = Cast<UMaterialInterface>(Asset); Material != nullptr)
415       Объявляет — UTG_Expression_Material* MaterialExpression = NewObject<UTG_Expression_Material>();
416       Записывает в ExpressionNode значение FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode(TG_Graph, MaterialExpression, nullptr, ExpressionPosition, true)
421       Вызывает MaterialExpression->SetAsset(Material)
423     Иначе
423       Если (UMaterialFunctionInterface* MaterialFunction = Cast<UMaterialFunctionInterface>(Asset); MaterialFunction != nullptr)
425         Объявляет — UTG_Expression_MaterialFunction* MaterialFunctionExpression = NewObject<UTG_Expression_MaterialFunction>();
426         Записывает в ExpressionNode значение FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode(TG_Graph, MaterialFunctionExpression, nullptr, ExpressionPosition, true)
429         Вызывает MaterialFunctionExpression->SetAsset(MaterialFunction)
431       Иначе
431         Если (UTextureGraph* TextureGraph = Cast<UTextureGraph>(Asset); TextureGraph != nullptr)
433           Объявляет — UTG_Expression_TextureGraph* TextureScriptExpression = NewObject<UTG_Expression_TextureGraph>();
434           Записывает в ExpressionNode значение FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode(TG_Graph, TextureScriptExpression, nullptr, ExpressionPosition, true)
437           Вызывает TextureScriptExpression->SetAsset(TextureGraph)
441   Если (ExpressionNode)
443     Обновляет ExpressionPosition.X операцией += с LocOffsetBetweenNodes
444     Обновляет ExpressionPosition.Y операцией += с LocOffsetBetweenNodes
```

<a id="sym-819144"></a>

## UTG_EdGraphSchema::DroppedAssetsOnNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 449 · function

```
void UTG_EdGraphSchema::DroppedAssetsOnNode(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

AST · строки 449–471

```
451 Объявляет — const UTG_EdGraphNode* EdNode = Cast<UTG_EdGraphNode>(Node);
453 Если (EdNode)
455   Объявляет — const FAssetData& AssetData = Assets.Last();
456   Объявляет — UObject* Asset = AssetData.GetAsset();
457   Объявляет — UTG_Expression* Expression = EdNode->GetNode()->GetExpression();
459   Если (Expression->CanHandleAsset(Asset))
461     Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(EdNode->GetGraph());
462     Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(AssetData))
464       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UTG_EdGraphSchema", "DroppedAssetsOnNode", "Dropped Assets OnNode"));
465       Вызывает Expression->Modify()
467       Вызывает Expression->SetAsset(Asset)
```

<a id="sym-819145"></a>

## UTG_EdGraphSchema::GetAssetsGraphHoverMessage

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 473 · function

```
void UTG_EdGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 473–507

```
476 Вызывает OutTooltipText.Reset()
477 Записывает в OutOkIcon значение false
479 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverGraph);
480 Перебор — for (const FAssetData& AssetData : Assets)
482   Объявляет — UObject* Asset = AssetData.GetAsset();
484   Если (TextureHelper::CanSupportTexture(Cast<UTexture>(Asset)) || Cast<UMaterialInterface>(Asset) != nullptr || Cast<UMaterialFunctionInterface>(Asset) != nullptr || Cast<UTextureGraph>(Asset) != nullptr)
489     Если (AssetReferenceFilter)
491       Объявляет — FText FailureReason;
492       Если (!AssetReferenceFilter->PassesFilter(AssetData, &FailureReason))
494         Если (OutTooltipText.IsEmpty())
496           Записывает в OutTooltipText значение FailureReason.ToString()
498         Переходит к следующей итерации — continue;
502     Вызывает OutTooltipText.Reset()
503     Записывает в OutOkIcon значение true
504     Завершает вызов без значения
```

<a id="sym-819146"></a>

## UTG_EdGraphSchema::GetAssetsNodeHoverMessage

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 509 · function

```
void UTG_EdGraphSchema::GetAssetsNodeHoverMessage(const TArray<FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 509–537

```
511 Вызывает OutTooltipText.Reset()
512 Записывает в OutOkIcon значение false
514 Объявляет — const UTG_EdGraphNode* EdNode = Cast<UTG_EdGraphNode>(HoverNode);
516 Если (EdNode)
518   Объявляет — const FAssetData& AssetData = Assets.Last();
519   Объявляет — UObject* Asset = AssetData.GetAsset();
520   Объявляет — UTG_Expression* Expression = EdNode->GetNode()->GetExpression();
522   Если (Expression->CanHandleAsset(Asset))
524     Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(EdNode->GetGraph());
525     Объявляет — FText FailureReason;
526     Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData, &FailureReason))
528       Записывает в OutTooltipText значение FailureReason.ToString()
530     Иначе
532       Вызывает OutTooltipText.Reset()
533       Записывает в OutOkIcon значение true
```

<a id="sym-819147"></a>

## UTG_EdGraphSchema::GetPaletteActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 539 · function

```
void UTG_EdGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FString & CategoryName) const
```

Передаёт управление GetTG_ExpressionsActions с аргументами ActionMenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает GetTG_ExpressionsActions(ActionMenuBuilder)
```

<a id="sym-819148"></a>

## UTG_EdGraphSchema::GetCategoryColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 544 · function

```
FLinearColor UTG_EdGraphSchema::GetCategoryColor(FName Category)
```

AST · строки 544–590

```
546 Если (Category == TG_Category::Output)
548   Возвращает UTG_EdGraphSchema::OutputNodesColor
550 Если (Category == TG_Category::Input)
552   Возвращает UTG_EdGraphSchema::InputNodesColor
554 Если (Category == TG_Category::Maths)
556   Возвращает UTG_EdGraphSchema::MathsNodesColor
558 Если (Category == TG_Category::Procedural)
560   Возвращает UTG_EdGraphSchema::ProceduralNodesColor
562 Если (Category == TG_Category::Adjustment)
564   Возвращает UTG_EdGraphSchema::OperatorNodesColor
566 Если (Category == TG_Category::Filter)
568   Возвращает UTG_EdGraphSchema::FilterNodesColor
570 Если (Category == TG_Category::Channel)
572   Возвращает UTG_EdGraphSchema::ChannelNodesColor
574 Если (Category == TG_Category::Utilities)
576   Возвращает UTG_EdGraphSchema::UtilitiesNodesColor
579 Если (Category == TG_Category::DevOnly)
581   Возвращает UTG_EdGraphSchema::DevOnlyNodesColor
583 Если (Category == TG_Category::Custom || Category == TG_Category::Default)
586   Возвращает UTG_EdGraphSchema::CustomNodesColor
589 Возвращает UTG_EdGraphSchema::TGNodeColor
```

<a id="sym-819149"></a>

## UTG_EdGraphSchema::MakeAssetReferenceFilter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.cpp, строка 592 · function

```
TSharedPtr<IAssetReferenceFilter> UTG_EdGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 592–603

```
594 Если (const UTG_EdGraph* EdNode = Cast<const UTG_EdGraph>(Graph))
596   Если (TSharedPtr<FTG_Editor> TGEditor = EdNode->TGEditor.Pin())
598     Возвращает TGEditor->MakeAssetReferenceFilter()
602 Возвращает {}
```

<a id="sym-819150"></a>

## UTG_EdGraphSchema::GetGraphContextActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 61 · prototype

```
void UTG_EdGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819127)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-819151"></a>

## UTG_EdGraphSchema::CanCreateConnection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 63 · prototype

```
const FPinConnectionResponse UTG_EdGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819134)

<a id="sym-819152"></a>

## UTG_EdGraphSchema::TryCreateConnection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 64 · prototype

```
bool UTG_EdGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819137)

<a id="sym-819153"></a>

## UTG_EdGraphSchema::GetPinTypeColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 66 · prototype

```
FLinearColor UTG_EdGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819138)

<a id="sym-819154"></a>

## UTG_EdGraphSchema::GetSecondaryPinTypeColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 67 · prototype

```
FLinearColor UTG_EdGraphSchema::GetSecondaryPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819139)

<a id="sym-819155"></a>

## UTG_EdGraphSchema::BreakNodeLinks

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 69 · prototype

```
void UTG_EdGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819140)

<a id="sym-819156"></a>

## UTG_EdGraphSchema::BreakPinLinks

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 70 · prototype

```
void UTG_EdGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819141)

<a id="sym-819157"></a>

## UTG_EdGraphSchema::BreakSinglePinLink

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 71 · prototype

```
void UTG_EdGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819142)

<a id="sym-819158"></a>

## UTG_EdGraphSchema::DroppedAssetsOnGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 73 · prototype

```
void UTG_EdGraphSchema::DroppedAssetsOnGraph(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819143)

<a id="sym-819159"></a>

## UTG_EdGraphSchema::DroppedAssetsOnNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 74 · prototype

```
void UTG_EdGraphSchema::DroppedAssetsOnNode(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819144)

<a id="sym-819160"></a>

## UTG_EdGraphSchema::GetAssetsGraphHoverMessage

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 75 · prototype

```
void UTG_EdGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819145)

<a id="sym-819161"></a>

## UTG_EdGraphSchema::GetAssetsNodeHoverMessage

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 76 · prototype

```
void UTG_EdGraphSchema::GetAssetsNodeHoverMessage(const TArray<struct FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819146)

<a id="sym-819162"></a>

## UTG_EdGraphSchema::TrySetDefaultValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 77 · prototype

```
void UTG_EdGraphSchema::TrySetDefaultValue(UEdGraphPin & Pin,const FString & NewDefaultValue,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819132)

<a id="sym-819163"></a>

## UTG_EdGraphSchema::TrySetDefaultObject

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 78 · prototype

```
void UTG_EdGraphSchema::TrySetDefaultObject(UEdGraphPin & Pin,UObject * NewDefaultObject,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819133)

<a id="sym-819164"></a>

## UTG_EdGraphSchema::GetTGPinFromEdPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 81 · prototype

```
UTG_Pin * UTG_EdGraphSchema::GetTGPinFromEdPin(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819131)

<a id="sym-819165"></a>

## UTG_EdGraphSchema::GetPaletteActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 83 · prototype

```
void UTG_EdGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FString & CategoryName) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819147)

<a id="sym-819166"></a>

## UTG_EdGraphSchema::GetCategoryColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 84 · prototype

```
FLinearColor UTG_EdGraphSchema::GetCategoryColor(FName Category)
```

[Разбор связанной реализации](symbols-0820.md#sym-819148)

<a id="sym-819167"></a>

## UTG_EdGraphSchema::GetTG_ExpressionsActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 87 · prototype

```
void UTG_EdGraphSchema::GetTG_ExpressionsActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819128)

<a id="sym-819168"></a>

## UTG_EdGraphSchema::GetCommentAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 88 · prototype

```
void UTG_EdGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819129)

<a id="sym-819169"></a>

## UTG_EdGraphSchema::GetTGNodeFromEdPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 91 · prototype

```
UTG_Node * UTG_EdGraphSchema::GetTGNodeFromEdPin(const UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819130)

Комментарий исходника

```
From a Pin to its corresponding UTG_Node
```

<a id="sym-819170"></a>

## UTG_EdGraphSchema::ConnectionCausesLoop

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 95 · prototype

```
bool UTG_EdGraphSchema::ConnectionCausesLoop(const UEdGraphPin * FromPin,const UEdGraphPin * ToPin) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819135)

Комментарий исходника

```
Check whether connecting these pins would cause a loop
```

<a id="sym-819171"></a>

## UTG_EdGraphSchema::ArePinsCompatible_Internal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 98 · prototype

```
bool UTG_EdGraphSchema::ArePinsCompatible_Internal(const UEdGraphPin * InA,const UEdGraphPin * InB) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819136)

Комментарий исходника

```
Internal check that 2 pins are compatible for connection
```

<a id="sym-819172"></a>

## UTG_EdGraphSchema::MakeAssetReferenceFilter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchema.h, строка 100 · prototype

```
TSharedPtr<IAssetReferenceFilter> UTG_EdGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0820.md#sym-819149)

<a id="sym-819173"></a>

## FTG_EdGraphSchemaAction_NewNode::PerformAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.cpp, строка 18 · function

```
UEdGraphNode * FTG_EdGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 18–21

```
20 Возвращает CreateExpressionNode(ParentGraph, TG_ExpressionClass.Get(), FromPin, Location, bSelectNewNode)
```

<a id="sym-819174"></a>

## FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.cpp, строка 23 · function

```
UEdGraphNode * FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode(UEdGraph * ParentGraph,const UClass * ExpressionClass,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & Location,bool bSelectNewNode)
```

AST · строки 23–50

```
25 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "TSEditorNewNode", "TS Editor: New Node"));
27 Объявляет — UTG_EdGraph* TG_EdGraph = Cast<UTG_EdGraph>(ParentGraph);
28 Вызывает TG_EdGraph->Modify()
29 Вызывает TG_EdGraph->TextureGraph->Modify()
30 Вызывает TG_EdGraph->TextureGraph->Graph()->Modify()
33 Объявляет — UTG_Node* NewExpressionNode = TG_EdGraph->TextureGraph->Graph()->CreateExpressionNode(ExpressionClass);
35 Если (NewExpressionNode)
37   Объявляет — UTG_EdGraphNode* NewNode = TG_EdGraph->AddModelNode(NewExpressionNode, true, FDeprecateSlateVector2D(Location));
45   Вызывает NewNode->AutowireNewNode(FromPin)
47   Возвращает NewNode
49 Возвращает nullptr
```

<a id="sym-819175"></a>

## FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.cpp, строка 52 · function

```
UEdGraphNode * FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode(UEdGraph * ParentGraph,UTG_Expression * Expression,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & Location,bool bSelectNewNode)
```

AST · строки 52–72

```
54 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "TSEditorNewNode", "TS Editor: New Node"));
56 Объявляет — UTG_EdGraph* TG_EdGraph = Cast<UTG_EdGraph>(ParentGraph);
57 Вызывает TG_EdGraph->Modify()
58 Вызывает TG_EdGraph->TextureGraph->Modify()
59 Вызывает TG_EdGraph->TextureGraph->Graph()->Modify()
62 Объявляет — UTG_Node* NewExpressionNode = TG_EdGraph->TextureGraph->Graph()->CreateExpressionNode(Expression);
64 Если (NewExpressionNode)
66   Объявляет — UTG_EdGraphNode* NewNode = TG_EdGraph->AddModelNode(NewExpressionNode, true, FDeprecateSlateVector2D(Location));
67   Вызывает NewNode->AutowireNewNode(FromPin)
68   Возвращает NewNode
71 Возвращает nullptr
```

<a id="sym-819176"></a>

## FTG_EdGraphSchemaAction_NewComment::PerformAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.cpp, строка 74 · function

```
UEdGraphNode * FTG_EdGraphSchemaAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 74–99

```
77 Объявляет — UEdGraphNode_Comment* CommentTemplate = NewObject<UEdGraphNode_Comment>();
79 Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(ParentGraph);
81 Объявляет — FVector2f SpawnLocation = Location;
82 Объявляет — FSlateRect Bounds;
83 Если (GraphEditorPtr && GraphEditorPtr->GetBoundsForSelectedNodes(Bounds, 50.0f))
85   Вызывает CommentTemplate->SetBounds(Bounds)
86   Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
87   Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
90 Объявляет — UTG_EdGraph* TG_EdGraph = Cast<UTG_EdGraph>(ParentGraph);
91 Вызывает TG_EdGraph->Modify()
92 Вызывает TG_EdGraph->TextureGraph->Modify()
93 Вызывает TG_EdGraph->TextureGraph->Graph()->Modify()
96 Объявляет — UEdGraphNode_Comment* NewNode = FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate<UEdGraphNode_Comment>(ParentGraph, CommentTemplate, SpawnLocation, bSelectNewNode);
98 Возвращает NewNode
```

<a id="sym-819177"></a>

## FTG_EdGraphSchemaAction_NewNode::PerformAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.h, строка 29 · prototype

```
UEdGraphNode * FTG_EdGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0820.md#sym-819173)

<a id="sym-819178"></a>

## FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.h, строка 32 · prototype

```
UEdGraphNode * FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode(UEdGraph * ParentGraph,const UClass * ExpressionClass,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0820.md#sym-819174)

<a id="sym-819179"></a>

## FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.h, строка 33 · prototype

```
UEdGraphNode * FTG_EdGraphSchemaAction_NewNode::CreateExpressionNode(UEdGraph * ParentGraph,UTG_Expression * Expression,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0820.md#sym-819175)

<a id="sym-819180"></a>

## FTG_EdGraphSchemaAction_NewComment::StaticGetTypeId

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.h, строка 46 · function

```
FName FTG_EdGraphSchemaAction_NewComment::StaticGetTypeId()
```

AST · строки 46–50

```
48 Объявляет — static FName Type("FTG_EdGraphSchemaAction_NewComment");
49 Возвращает Type
```

<a id="sym-819181"></a>

## FTG_EdGraphSchemaAction_NewComment::GetTypeId

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.h, строка 53 · function

```
FName FTG_EdGraphSchemaAction_NewComment::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает StaticGetTypeId()
```

<a id="sym-819182"></a>

## FTG_EdGraphSchemaAction_NewComment::PerformAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EdGraphSchemaActions.h, строка 55 · prototype

```
UEdGraphNode * FTG_EdGraphSchemaAction_NewComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0820.md#sym-819176)

<a id="sym-819183"></a>

## FTG_EditorErrorReporter::ReportLog

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.cpp, строка 10 · function

```
FTextureGraphErrorReport FTG_EditorErrorReporter::ReportLog(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj)
```

AST · строки 10–13

```
12 Возвращает {ErrorId, ErrorMsg, ReferenceObj}
```

<a id="sym-819184"></a>

## FTG_EditorErrorReporter::Report

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.cpp, строка 15 · function

```
FTextureGraphErrorReport FTG_EditorErrorReporter::Report(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj,EMessageSeverity::Type ErrorType)
```

AST · строки 15–57

```
17 Объявляет — FTextureGraphErrorReport Report {ErrorId, ErrorMsg, ReferenceObj};
20 Если (UTG_Node* NodeObj = Cast<UTG_Node>(ReferenceObj))
23   Объявляет — auto FormattedMsg = Report.GetFormattedMessage();
24   Если (Editor && IsValid(Editor->TG_EdGraph))
26     Объявляет — auto EdNode = Editor->TG_EdGraph->GetViewModelNode(NodeObj->GetId());
28     Если (EdNode)
30       Записывает в EdNode->ErrorMsg значение FormattedMsg
31       Записывает в EdNode->bHasCompilerMessage значение true
32       Записывает в EdNode->ErrorType значение ErrorType
36 Иначе
36   Если (ReferenceObj == nullptr)
40     Объявляет — const FText Message = FText::FromString(ErrorMsg);
41     Объявляет — EAppMsgCategory MsgCategory = GetMsgAppCategoryFromEMessageSeverity(ErrorType);
42     Вызывает FMessageDialog::Open(MsgCategory, EAppMsgType::Ok, Message)
44 Объявляет — TArray<FTextureGraphErrorReport>& ErrorEntry = CompilationErrors.FindOrAdd(ErrorId);
47 Объявляет — const bool ReportAlreadyExists = ErrorEntry.ContainsByPredicate([&](const FTextureGraphErrorReport& InReport) -> bool { return InReport.ReferenceObj == ReferenceObj; });
51 Если (!ReportAlreadyExists)
54   Вызывает ErrorEntry.Add(Report)
56 Возвращает Report
```

<a id="sym-819185"></a>

## FTG_EditorErrorReporter::Report::__anon9fe9e5c40102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.cpp, строка 48 · function

```
bool FTG_EditorErrorReporter::Report::__anon9fe9e5c40102(const FTextureGraphErrorReport& InReport)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&]
49 Возвращает InReport.ReferenceObj == ReferenceObj
```

<a id="sym-819186"></a>

## FTG_EditorErrorReporter::ReportWarning

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.cpp, строка 59 · function

```
FTextureGraphErrorReport FTG_EditorErrorReporter::ReportWarning(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj)
```

Возвращает результат Report с аргументами ErrorId, ErrorMsg, ReferenceObj, EMessageSeverity::Warning. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Report(ErrorId, ErrorMsg, ReferenceObj, EMessageSeverity::Warning)
```

<a id="sym-819187"></a>

## FTG_EditorErrorReporter::ReportError

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.cpp, строка 64 · function

```
FTextureGraphErrorReport FTG_EditorErrorReporter::ReportError(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj)
```

Возвращает результат Report с аргументами ErrorId, ErrorMsg, ReferenceObj, EMessageSeverity::Error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Report(ErrorId, ErrorMsg, ReferenceObj, EMessageSeverity::Error)
```

<a id="sym-819188"></a>

## FTG_EditorErrorReporter::Clear

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.cpp, строка 69 · function

```
void FTG_EditorErrorReporter::Clear()
```

AST · строки 69–93

```
71 Перебор — for(auto ErrorEntries : CompilationErrors)
73   Перебор — for(const FTextureGraphErrorReport& Error : ErrorEntries.Value)
76     Объявляет — const UTG_Node* NodeObj = Cast<UTG_Node>(Error.ReferenceObj);
78     Если (NodeObj && Editor && IsValid(Editor->TG_EdGraph))
80       Объявляет — auto EdNode = Editor->TG_EdGraph->GetViewModelNode(NodeObj->GetId());
82       Если (EdNode)
84         Записывает в EdNode->bHasCompilerMessage значение false
85         Записывает в EdNode->ErrorMsg значение ""
86         Записывает в EdNode->ErrorType значение -1
92 Вызывает FTextureGraphErrorReporter::Clear()
```

<a id="sym-819189"></a>

## FTG_EditorErrorReporter::GetMsgAppCategoryFromEMessageSeverity

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.cpp, строка 95 · function

```
EAppMsgCategory FTG_EditorErrorReporter::GetMsgAppCategoryFromEMessageSeverity(EMessageSeverity::Type ErrorType)
```

AST · строки 95–109

```
97 Выбор ветви — switch (ErrorType)
99   Ветка EMessageSeverity::Info
100   Ветка default
101     Возвращает EAppMsgCategory::Info
103   Ветка EMessageSeverity::Warning
104     Возвращает EAppMsgCategory::Warning
106   Ветка EMessageSeverity::Error
107     Возвращает EAppMsgCategory::Error
```

<a id="sym-819190"></a>

## FTG_EditorErrorReporter::FTG_EditorErrorReporter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.h, строка 11 · function

```
FTG_EditorErrorReporter::FTG_EditorErrorReporter(FTG_Editor * InEditor)
```

AST · строки 11–15

```
12 Инициализирует — : FTextureGraphErrorReporter() , Editor(InEditor)
14 Пустое тело функции.
```

<a id="sym-819191"></a>

## FTG_EditorErrorReporter::~FTG_EditorErrorReporter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.h, строка 16 · prototype

```
FTG_EditorErrorReporter::~FTG_EditorErrorReporter()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-819192"></a>

## FTG_EditorErrorReporter::ReportLog

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.h, строка 18 · prototype

```
FTextureGraphErrorReport FTG_EditorErrorReporter::ReportLog(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj=nullptr)
```

[Разбор связанной реализации](symbols-0820.md#sym-819183)

<a id="sym-819193"></a>

## FTG_EditorErrorReporter::ReportWarning

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.h, строка 20 · prototype

```
FTextureGraphErrorReport FTG_EditorErrorReporter::ReportWarning(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj=nullptr)
```

[Разбор связанной реализации](symbols-0820.md#sym-819186)

<a id="sym-819194"></a>

## FTG_EditorErrorReporter::ReportError

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.h, строка 22 · prototype

```
FTextureGraphErrorReport FTG_EditorErrorReporter::ReportError(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj=nullptr)
```

[Разбор связанной реализации](symbols-0820.md#sym-819187)

<a id="sym-819195"></a>

## FTG_EditorErrorReporter::Clear

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.h, строка 24 · prototype

```
void FTG_EditorErrorReporter::Clear()
```

[Разбор связанной реализации](symbols-0820.md#sym-819188)

<a id="sym-819196"></a>

## FTG_EditorErrorReporter::GetMsgAppCategoryFromEMessageSeverity

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.h, строка 27 · prototype

```
EAppMsgCategory FTG_EditorErrorReporter::GetMsgAppCategoryFromEMessageSeverity(EMessageSeverity::Type ErrorType)
```

[Разбор связанной реализации](symbols-0820.md#sym-819189)

<a id="sym-819197"></a>

## FTG_EditorErrorReporter::Report

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorErrorReporter.h, строка 29 · prototype

```
FTextureGraphErrorReport FTG_EditorErrorReporter::Report(int32 ErrorId,const FString & ErrorMsg,UObject * ReferenceObj,EMessageSeverity::Type ErrorType)
```

[Разбор связанной реализации](symbols-0820.md#sym-819184)

<a id="sym-819198"></a>

## FTG_EditorGraphNodeFactory::CreateNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorGraphNodeFactory.cpp, строка 8 · function

```
TSharedPtr<SGraphNode> FTG_EditorGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

AST · строки 8–21

```
10 Если (UTG_EdGraphNode* GraphNode = Cast<UTG_EdGraphNode>(InNode))
12   Объявляет — TSharedRef<SGraphNode> VisualNode = SNew(STG_EditorGraphNode, GraphNode);
15   Вызывает VisualNode->SlatePrepass()
17   Возвращает VisualNode
20 Возвращает nullptr
```

<a id="sym-819199"></a>

## FTG_EditorGraphPanelPinFactory::CreatePin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorGraphPanelPinFactory.cpp, строка 44 · function

```
TSharedPtr<class SGraphPin> FTG_EditorGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 44–169

```
46 Если (InPin->GetSchema()->IsA<UTG_EdGraphSchema>())
49   Объявляет — const UTG_EdGraphNode* TSEdGraphNode = Cast<UTG_EdGraphNode>(InPin->GetOwningNode());
50   Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(TSEdGraphNode->GetSchema());
51   Объявляет — UTG_Pin* TSPin = Schema->GetTGPinFromEdPin(InPin);
53   Объявляет — FProperty* Property = TSPin->GetExpressionProperty();
55   Объявляет — float MinDesiredWidth = 60.0f;
57   Если (InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Int)
59     Возвращает SNew(SGraphPinNumSlider<int32>, InPin, Property) .MinDesiredBoxWidth(MinDesiredWidth) .ShouldShowDisabledWhenConnected(true)
63   Иначе
63     Если (InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Int64)
65       Возвращает SNew(SGraphPinNumSlider<int64>, InPin, Property) .MinDesiredBoxWidth(MinDesiredWidth) .ShouldShowDisabledWhenConnected(true)
69     Иначе
69       Если (InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Boolean)
71         Возвращает SNew(SGraphPinBool, InPin)
73       Иначе
73         Если (InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Double)
75           Возвращает SNew(SGraphPinNumSlider<double>, InPin, Property) .MinDesiredBoxWidth(MinDesiredWidth) .ShouldShowDisabledWhenConnected(true)
79         Иначе
79           Если (InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Float)
81             Возвращает SNew(SGraphPinNumSlider<float>, InPin, Property) .MinDesiredBoxWidth(MinDesiredWidth) .ShouldShowDisabledWhenConnected(true)
85           Иначе
85             Если ( InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Byte || InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Enum)
89               Если ((InPin->PinType.PinSubCategoryObject != NULL) && (InPin->PinType.PinSubCategoryObject->IsA(UEnum::StaticClass())))
91                 Возвращает CreateEnumPin(InPin)
93               Иначе
95                 Возвращает SNew(SGraphPinNumSlider<int32>, InPin, Property) .MinDesiredBoxWidth(MinDesiredWidth) .ShouldShowDisabledWhenConnected(true)
100             Иначе
100               Если (InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Struct)
103                 Объявляет — UScriptStruct* ColorStruct = TBaseStructure<FLinearColor>::Get();
104                 Объявляет — UScriptStruct* Vector4fStruct = TVariantStructure<FVector4f>::Get();
105                 Объявляет — UScriptStruct* VectorStruct = TBaseStructure<FVector>::Get();
106                 Объявляет — UScriptStruct* Vector3fStruct = TVariantStructure<FVector3f>::Get();
107                 Объявляет — UScriptStruct* Vector2fStruct = TVariantStructure<FVector2f>::Get();
108                 Объявляет — UScriptStruct* Vector2DStruct = TBaseStructure<FVector2D>::Get();
109                 Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
110                 Объявляет — UScriptStruct* OutputSettingsStruct = TBaseStructure<FTG_OutputSettings>::Get();
111                 Объявляет — UScriptStruct* TextureDescSettingsStruct = TBaseStructure<FTG_TextureDescriptor>::Get();
112                 Объявляет — UScriptStruct* TG_Material = TBaseStructure<FTG_Material>::Get();
114                 Если (InPin->PinType.PinSubCategoryObject == ColorStruct)
116                   Возвращает SNew(SGraphPinColor, InPin)
118                 Иначе
118                   Если (InPin->PinType.PinSubCategoryObject == Vector4fStruct)
120                     Возвращает SNew(SGraphPinVector4Slider<float>, InPin, Property)
122                   Иначе
122                     Если ((InPin->PinType.PinSubCategoryObject == VectorStruct) || (InPin->PinType.PinSubCategoryObject == Vector3fStruct) || (InPin->PinType.PinSubCategoryObject == RotatorStruct))
124                       Возвращает SNew(SGraphPinVectorSlider<double>, InPin, Property)
126                     Иначе
126                       Если (InPin->PinType.PinSubCategoryObject == Vector2fStruct)
128                         Возвращает SNew(SGraphPinVector2DSlider<float>, InPin, Property)
130                       Иначе
130                         Если (InPin->PinType.PinSubCategoryObject == Vector2DStruct)
132                           Возвращает SNew(SGraphPinVector2DSlider<double>, InPin, Property)
134                         Иначе
134                           Если (InPin->PinType.PinSubCategoryObject == OutputSettingsStruct)
136                             Возвращает SNew(STG_GraphPinOutputSettings, InPin)
138                           Иначе
138                             Если (InPin->PinType.PinSubCategoryObject == TextureDescSettingsStruct)
140                               Возвращает SNew(STG_GraphPinTextureDescriptor, InPin)
142                             Иначе
142                               Если (InPin->PinType.PinSubCategoryObject == TG_Material)
144                                 Возвращает SNew(STG_GraphPinMaterial, InPin)
147               Иначе
147                 Если (InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Array)
149                   Если (InPin->PinType.PinSubCategoryObject == FMaterialIDMaskInfo::StaticStruct())
151                     Возвращает SNew(STextureGraphMaterialIdMaskInfos, InPin)
154                 Иначе
154                   Если (InPin->PinType.PinCategory == UTG_EdGraphSchema::PC_Object)
157                     Возвращает SNew(SGraphPinObject, InPin)
159                   Иначе
159                     Если (InPin->PinType.PinCategory == "PinCategory")
161                       Если (InPin->PinType.PinSubCategory == "FName")
163                         Возвращает SNew(STG_GraphPinString, InPin)
166   Возвращает SNew(SGraphPin, InPin)
168 Возвращает nullptr
```

<a id="sym-819200"></a>

## TG_GraphPinEnum::GetDefaultValueVisibility

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorGraphPanelPinFactory.cpp, строка 174 · function

```
EVisibility TG_GraphPinEnum::GetDefaultValueVisibility() const
```

AST · строки 174–177

```
176 Возвращает EVisibility::Visible
```

<a id="sym-819201"></a>

## FTG_EditorGraphPanelPinFactory::CreateEnumPin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorGraphPanelPinFactory.cpp, строка 180 · function

```
TSharedPtr<class SGraphPin> FTG_EditorGraphPanelPinFactory::CreateEnumPin(class UEdGraphPin * InPin) const
```

AST · строки 180–198

```
182 Объявляет — TSharedPtr<SGraphPin> PinEnum = SNew(TG_GraphPinEnum, InPin);
186 Объявляет — TSharedPtr<SWidget> FoundComboButton = FindWidgetInChildren(PinEnum, "SComboButton");
187 Если (FoundComboButton.IsValid())
189   Объявляет — TSharedPtr<SWidget> FoundBox = FindWidgetInChildren(FoundComboButton, "SBox");
190   Если (FoundBox.IsValid())
192     Объявляет — TSharedPtr<SBox> Box = StaticCastSharedPtr<SBox>(FoundBox);
193     Вызывает Box->SetMinDesiredWidth(20)
197 Возвращает PinEnum
```

<a id="sym-819202"></a>

## FTG_EditorGraphPanelPinFactory::FindWidgetInChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_EditorGraphPanelPinFactory.cpp, строка 200 · function

```
TSharedPtr<SWidget> FTG_EditorGraphPanelPinFactory::FindWidgetInChildren(TSharedPtr<SWidget> Parent,FName ChildType) const
```

AST · строки 200–220

```
202 Объявляет — TSharedPtr<SWidget> FoundWidget = TSharedPtr<SWidget>();
203 Цикл — for (int32 ChildIndex = 0; ChildIndex < Parent->GetAllChildren()->Num(); ++ChildIndex)
205   Объявляет — TSharedRef<SWidget> ChildWidget = Parent->GetAllChildren()->GetChildAt(ChildIndex);
206   Если (ChildWidget->GetType() == ChildType)
208     Возвращает ChildWidget.ToSharedPtr()
210   Иначе
210     Если (ChildWidget->GetAllChildren()->Num() > 0)
212       Записывает в FoundWidget значение FindWidgetInChildren(ChildWidget, ChildType)
213       Если (FoundWidget.IsValid() && FoundWidget->GetType() == ChildType)
215         Возвращает FoundWidget
219 Возвращает FoundWidget
```

<a id="sym-819203"></a>

## FTG_PinSelectionManager::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_PinSelectionManager.cpp, строка 6 · function

```
void FTG_PinSelectionManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 6–9

```
7 Пустое тело функции.
```

<a id="sym-819204"></a>

## FTG_PinSelectionManager::UpdateSelection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/EdGraph/TG_PinSelectionManager.cpp, строка 11 · function

```
void FTG_PinSelectionManager::UpdateSelection(UEdGraphPin * Pin)
```

Передаёт управление OnPinSelectionUpdated.Broadcast с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает OnPinSelectionUpdated.Broadcast(Pin)
```

<a id="sym-819205"></a>

## STextureGraphMaterialIdMaskInfos::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 24 · function

```
STextureGraphMaterialIdMaskInfos::SLATE_BEGIN_ARGS(STextureGraphMaterialIdMaskInfos)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-819206"></a>

## STextureGraphMaterialIdMaskInfos::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 25 · function

```
STextureGraphMaterialIdMaskInfos::SLATE_END_ARGS()
```

Границы Ctags · строки 25–32

```
29 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
31 Вызывает HandleSelectionUpdate()
```

<a id="sym-819207"></a>

## STextureGraphMaterialIdMaskInfos::HandleOutputText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 39 · function

```
FText STextureGraphMaterialIdMaskInfos::HandleOutputText() const
```

AST · строки 39–42

```
41 Возвращает FText::Format(NSLOCTEXT("STextureGraphMaterialIdMaskInfos", "SelectedIds", "{0}"), FText::FromString(SelectedIdsText))
```

<a id="sym-819208"></a>

## STextureGraphMaterialIdMaskInfos::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 44 · function

```
TSharedRef<SWidget> STextureGraphMaterialIdMaskInfos::GetDefaultValueWidget()
```

AST · строки 44–60

```
46 Возвращает SNew(SBox) .MinDesiredWidth(18) .MaxDesiredWidth(400) [ SNew(SComboButton) .OnGetMenuContent(this, &STextureGraphMaterialIdMaskInfos::GenerateMaterialIdMaskInfos) .ButtonContent() [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(this, &STextureGraphMaterialIdMaskInfos::HandleOutputText) ] ]
```

<a id="sym-819209"></a>

## STextureGraphMaterialIdMaskInfos::GenerateMaterialIdMaskInfos

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 62 · function

```
TSharedRef<SWidget> STextureGraphMaterialIdMaskInfos::GenerateMaterialIdMaskInfos()
```

AST · строки 62–113

```
64 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
66 Объявляет — TArray<FMaterialIDMaskInfo> Infos = GetMaterialIdMaskInfos();
68 Перебор — for (const FMaterialIDMaskInfo& Info : Infos)
70   Если (Info.bIsEnabled)
72     Если (!SelectedIds.Contains(Info.MaterialIdReferenceId))
74       Вызывает SelectedIds.Add(Info.MaterialIdReferenceId)
77   Иначе
79     Если (SelectedIds.Contains(Info.MaterialIdReferenceId))
81       Вызывает SelectedIds.Remove(Info.MaterialIdReferenceId)
85   Объявляет — TSharedRef<SHorizontalBox> MenuOverlayBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2, 0) .AutoWidth() [ SNew( SColorBlock ) .Color(Info.Color) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text(FText::FromString(GetColorName(Info))) ];
99   Вызывает MenuBuilder.AddMenuEntry( FUIAction( FExecuteAction::CreateSP(this, &STextureGraphMaterialIdMaskInfos::HandleOnMaterialIdClicked, Info.MaterialIdReferenceId), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, Info]() {return SelectedIds.Contains(Info.MaterialIdReferenceId); }) ), MenuOverlayBox, NAME_None, FText::Format(NSLOCTEXT("STG_MaterialIdMaskInfo", "MaterialMaskId", "{0}"), FText::FromString(GetColorName(Info))), EUserInterfaceActionType::Check )
112 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819210"></a>

## STextureGraphMaterialIdMaskInfos::GenerateMaterialIdMaskInfos::__anondc65fe700102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 103 · function

```
STextureGraphMaterialIdMaskInfos::GenerateMaterialIdMaskInfos::__anondc65fe700102()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [this, Info]
103 Возвращает SelectedIds.Contains(Info.MaterialIdReferenceId)
```

<a id="sym-819211"></a>

## STextureGraphMaterialIdMaskInfos::HandleSelectionUpdate

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 115 · function

```
void STextureGraphMaterialIdMaskInfos::HandleSelectionUpdate()
```

AST · строки 115–151

```
117 Объявляет — const TArray<FMaterialIDMaskInfo> Infos = GetMaterialIdMaskInfos();
119 Перебор — for (const FMaterialIDMaskInfo& Info : Infos)
121   Если (Info.bIsEnabled)
123     Если (!SelectedIds.Contains(Info.MaterialIdReferenceId))
125       Вызывает SelectedIds.Add(Info.MaterialIdReferenceId)
128   Иначе
130     Если (SelectedIds.Contains(Info.MaterialIdReferenceId))
132       Вызывает SelectedIds.Remove(Info.MaterialIdReferenceId)
137 Если (SelectedIds.Num() > 1)
139   Записывает в SelectedIdsText значение "Multiple Values"
141 Иначе
141   Если (SelectedIds.Num() == 0)
143     Записывает в SelectedIdsText значение "None"
145   Иначе
147     Объявляет — UTG_Expression_MaterialID* MaterialIdExpression = GetMaterialIDExpression();
149     Записывает в SelectedIdsText значение MaterialIdExpression->MaterialIDInfoCollection.GetColorName(SelectedIds[0])
```

<a id="sym-819212"></a>

## STextureGraphMaterialIdMaskInfos::HandleOnMaterialIdClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 153 · function

```
void STextureGraphMaterialIdMaskInfos::HandleOnMaterialIdClicked(const int32 Id)
```

AST · строки 153–163

```
155 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("STG_MaterialIdMaskInfo", "Enabled", "Edit Is Enabled"));
157 Объявляет — UTG_Expression_MaterialID* MaterialIdExpression = GetMaterialIDExpression();
159 Объявляет — const bool NewValue = !MaterialIdExpression->MaterialIDMaskInfos[Id].bIsEnabled;
161 Вызывает MaterialIdExpression->SetMaterialIdMask(Id, NewValue)
162 Вызывает HandleSelectionUpdate()
```

<a id="sym-819213"></a>

## STextureGraphMaterialIdMaskInfos::GetMaterialIdMaskInfos

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 165 · function

```
TArray<FMaterialIDMaskInfo> STextureGraphMaterialIdMaskInfos::GetMaterialIdMaskInfos() const
```

AST · строки 165–170

```
167 Объявляет — UTG_Expression_MaterialID* MaterialIdExpression = GetMaterialIDExpression();
169 Возвращает MaterialIdExpression->MaterialIDMaskInfos
```

<a id="sym-819214"></a>

## STextureGraphMaterialIdMaskInfos::GetMaterialIDExpression

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 172 · function

```
UTG_Expression_MaterialID * STextureGraphMaterialIdMaskInfos::GetMaterialIDExpression() const
```

AST · строки 172–176

```
174 Объявляет — const UTG_EdGraphNode* Node = Cast<UTG_EdGraphNode>(GraphPinObj->GetOwningNode());
175 Возвращает Cast<UTG_Expression_MaterialID>(Node->GetNode()->GetExpression())
```

<a id="sym-819215"></a>

## STextureGraphMaterialIdMaskInfos::GetColorName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphMaterialIdMaskInfos.h, строка 178 · function

```
FString STextureGraphMaterialIdMaskInfos::GetColorName(const FMaterialIDMaskInfo & MaskInfo) const
```

AST · строки 178–183

```
180 Объявляет — UTG_Expression_MaterialID* MaterialIdExpression = GetMaterialIDExpression();
182 Возвращает MaterialIdExpression->MaterialIDInfoCollection.GetColorName(MaskInfo.MaterialIdReferenceId)
```

<a id="sym-819216"></a>

## STG_GraphPinMaterial::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.cpp, строка 20 · function

```
void STG_GraphPinMaterial::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 20–23

```
22 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-819217"></a>

## STG_GraphPinMaterial::GetCurrentAssetPath

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.cpp, строка 25 · function

```
FString STG_GraphPinMaterial::GetCurrentAssetPath() const
```

AST · строки 25–30

```
27 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GraphPinObj->GetOwningNode()->GetSchema());
28 Объявляет — UTG_Pin* TSPin = Schema->GetTGPinFromEdPin(GraphPinObj);
29 Возвращает TSPin->GetSelfVar()->GetAs<FTG_Material>().AssetPath.GetAssetPathString()
```

<a id="sym-819218"></a>

## STG_GraphPinMaterial::OnAssetSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.cpp, строка 32 · function

```
void STG_GraphPinMaterial::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 32–40

```
34 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GraphPinObj->GetOwningNode()->GetSchema());
35 Объявляет — UTG_Pin* TSPin = Schema->GetTGPinFromEdPin(GraphPinObj);
37 Объявляет — FTG_Material NewMaterial;
38 Записывает в NewMaterial.AssetPath значение AssetData.GetObjectPathString()
39 Вызывает TSPin->SetValue(NewMaterial)
```

<a id="sym-819219"></a>

## STG_GraphPinMaterial::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.cpp, строка 42 · function

```
TSharedRef<SWidget> STG_GraphPinMaterial::GetDefaultValueWidget()
```

AST · строки 42–53

```
44 Возвращает SNew(SObjectPropertyEntryBox) .ObjectPath(this, &STG_GraphPinMaterial::GetCurrentAssetPath) .AllowedClass(UMaterialInterface::StaticClass()) .OnObjectChanged(this, &STG_GraphPinMaterial::OnAssetSelected) .AllowCreate(true) .AllowClear(true) .DisplayUseSelected(true) .DisplayBrowse(true)
```

<a id="sym-819220"></a>

## STG_GraphPinMaterial::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.h, строка 20 · function

```
STG_GraphPinMaterial::SLATE_BEGIN_ARGS(STG_GraphPinMaterial)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-819221"></a>

## STG_GraphPinMaterial::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.h, строка 21 · prototype

```
STG_GraphPinMaterial::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819222"></a>

## STG_GraphPinMaterial::GetCurrentAssetPath

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.h, строка 26 · prototype

```
FString STG_GraphPinMaterial::GetCurrentAssetPath() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819217)

<a id="sym-819223"></a>

## STG_GraphPinMaterial::OnAssetSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.h, строка 27 · prototype

```
void STG_GraphPinMaterial::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0820.md#sym-819218)

<a id="sym-819224"></a>

## STG_GraphPinMaterial::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinMaterial.h, строка 30 · prototype

```
TSharedRef<SWidget> STG_GraphPinMaterial::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819219)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-819225"></a>

## STG_GraphPinOutputSettings::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 16 · function

```
void STG_GraphPinOutputSettings::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 16–37

```
18 Вызывает SGraphPin::Construct( SGraphPin::FArguments(), InGraphPinObj )
20 Записывает в bIsUIHidden значение !ShowChildProperties()
22 Если (GetDirection() == EEdGraphPinDirection::EGPD_Input)
24   Если (!CollapsibleChildProperties() && ShowChildProperties())
26     Вызывает PinImage->SetVisibility(EVisibility::Collapsed)
29   Записывает в GetPinObj()->bAdvancedView значение ShowChildProperties()
30   Если (GetPinObj()->GetOwningNode()->AdvancedPinDisplay != ENodeAdvancedPins::Shown)
32     Записывает в GetPinObj()->GetOwningNode()->AdvancedPinDisplay значение GetPinObj()->bAdvancedView ? ENodeAdvancedPins::Hidden : ENodeAdvancedPins::NoPins
36 Записывает в CachedImg_Pin_BackgroundHovered значение CachedImg_Pin_Background
```

<a id="sym-819226"></a>

## STG_GraphPinOutputSettings::OnOutputSettingsChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 39 · function

```
void STG_GraphPinOutputSettings::OnOutputSettingsChanged(const FTG_OutputSettings & NewOutputSettings)
```

AST · строки 39–50

```
41 Записывает в OutputSettings значение NewOutputSettings
42 Объявляет — const FString OutputSettingsExportText = OutputSettings.ToString();
44 Если (OutputSettingsExportText != GraphPinObj->GetDefaultAsString())
47   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
48   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, OutputSettingsExportText)
```

<a id="sym-819227"></a>

## STG_GraphPinOutputSettings::GetPinProperty

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 52 · function

```
FProperty * STG_GraphPinOutputSettings::GetPinProperty() const
```

AST · строки 52–58

```
54 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GraphPinObj->GetOwningNode()->GetSchema());
55 Объявляет — UTG_Pin* TSPin = Schema->GetTGPinFromEdPin(GraphPinObj);
56 Объявляет — FProperty* Property = TSPin->GetExpressionProperty();
57 Возвращает Property
```

<a id="sym-819228"></a>

## STG_GraphPinOutputSettings::ShowChildProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 60 · function

```
bool STG_GraphPinOutputSettings::ShowChildProperties() const
```

AST · строки 60–70

```
62 Объявляет — FProperty* Property = GetPinProperty();
63 Объявляет — bool ShowChildProperties = true;
65 Если (Property && Property->HasMetaData("HideChildProperties"))
67   Записывает в ShowChildProperties значение false
69 Возвращает ShowChildProperties
```

<a id="sym-819229"></a>

## STG_GraphPinOutputSettings::CollapsibleChildProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 72 · function

```
bool STG_GraphPinOutputSettings::CollapsibleChildProperties() const
```

AST · строки 72–82

```
74 Объявляет — FProperty* Property = GetPinProperty();
75 Объявляет — bool Collapsible = false;
77 Если (Property && Property->HasMetaData("CollapsableChildProperties"))
79   Записывает в Collapsible значение true
81 Возвращает Collapsible
```

<a id="sym-819230"></a>

## STG_GraphPinOutputSettings::ShowLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 84 · function

```
EVisibility STG_GraphPinOutputSettings::ShowLabel() const
```

AST · строки 84–95

```
86 Объявляет — bool bOutput = GetDirection() == EEdGraphPinDirection::EGPD_Output;
87 Объявляет — bool bHide = ShowChildProperties() && !bOutput;
89 Если ((GraphPinObj->GetOwningNode()->AdvancedPinDisplay == ENodeAdvancedPins::Type::Hidden && GraphPinObj->LinkedTo.Num() > 0))
91   Записывает в bHide значение false
94 Возвращает bHide ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-819231"></a>

## STG_GraphPinOutputSettings::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 97 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettings::GetDefaultValueWidget()
```

AST · строки 97–114

```
99 Если (ShowChildProperties())
101   Вызывает ParseDefaultValueData()
103   Возвращает SNew(STG_GraphPinOutputSettingsWidget, GraphPinObj) .Visibility(this, &STG_GraphPinOutputSettings::IsUIEnabled) .DescriptionMaxWidth(250.0f) .OutputSettings(this, &STG_GraphPinOutputSettings::GetOutputSettings) .OnOutputSettingsChanged(this, &STG_GraphPinOutputSettings::OnOutputSettingsChanged) .IsEnabled(this, &STG_GraphPinOutputSettings::GetDefaultValueIsEnabled)
110 Иначе
112   Возвращает SGraphPin::GetDefaultValueWidget()
```

<a id="sym-819232"></a>

## STG_GraphPinOutputSettings::GetLabelWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 116 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettings::GetLabelWidget(const FName & InLabelStyle)
```

AST · строки 116–123

```
118 Возвращает SNew(STextBlock) .Text(this, &STG_GraphPinOutputSettings::GetPinLabel) .TextStyle(FAppStyle::Get(), InLabelStyle) .Visibility(this, &STG_GraphPinOutputSettings::ShowLabel) .ColorAndOpacity(this, &STG_GraphPinOutputSettings::GetPinTextColor)
```

<a id="sym-819233"></a>

## STG_GraphPinOutputSettings::OnAdvancedViewChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 125 · function

```
void STG_GraphPinOutputSettings::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 125–128

```
127 Записывает в bIsUIHidden значение NewCheckedState != ECheckBoxState::Checked
```

<a id="sym-819234"></a>

## STG_GraphPinOutputSettings::IsAdvancedViewChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 130 · function

```
ECheckBoxState STG_GraphPinOutputSettings::IsAdvancedViewChecked() const
```

Выбирает возвращаемое выражение по условию bIsUIHidden. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 130–133

```
132 Возвращает bIsUIHidden ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-819235"></a>

## STG_GraphPinOutputSettings::IsUIEnabled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 135 · function

```
EVisibility STG_GraphPinOutputSettings::IsUIEnabled() const
```

Выбирает возвращаемое выражение по условию bIsUIHidden. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 135–138

```
137 Возвращает bIsUIHidden ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-819236"></a>

## STG_GraphPinOutputSettings::GetAdvancedViewArrow

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 140 · function

```
const FSlateBrush * STG_GraphPinOutputSettings::GetAdvancedViewArrow() const
```

AST · строки 140–143

```
142 Возвращает FAppStyle::GetBrush(bIsUIHidden ? TEXT("Icons.ChevronDown") : TEXT("Icons.ChevronUp"))
```

<a id="sym-819237"></a>

## STG_GraphPinOutputSettings::GetOutputSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 145 · function

```
FTG_OutputSettings STG_GraphPinOutputSettings::GetOutputSettings() const
```

AST · строки 145–148

```
147 Возвращает OutputSettings
```

<a id="sym-819238"></a>

## STG_GraphPinOutputSettings::ParseDefaultValueData

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.cpp, строка 150 · function

```
void STG_GraphPinOutputSettings::ParseDefaultValueData()
```

AST · строки 150–154

```
152 Объявляет — FString const OutputSettingsString = GraphPinObj->GetDefaultAsString();
153 Вызывает OutputSettings.InitFromString(OutputSettingsString)
```

<a id="sym-819239"></a>

## STG_GraphPinOutputSettings::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 13 · function

```
STG_GraphPinOutputSettings::SLATE_BEGIN_ARGS(STG_GraphPinOutputSettings)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-819240"></a>

## STG_GraphPinOutputSettings::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 14 · prototype

```
STG_GraphPinOutputSettings::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819241"></a>

## STG_GraphPinOutputSettings::GetPinProperty

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 17 · prototype

```
FProperty * STG_GraphPinOutputSettings::GetPinProperty() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819227)

<a id="sym-819242"></a>

## STG_GraphPinOutputSettings::ShowChildProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 18 · prototype

```
bool STG_GraphPinOutputSettings::ShowChildProperties() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819228)

<a id="sym-819243"></a>

## STG_GraphPinOutputSettings::CollapsibleChildProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 19 · prototype

```
bool STG_GraphPinOutputSettings::CollapsibleChildProperties() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819229)

<a id="sym-819244"></a>

## STG_GraphPinOutputSettings::ShowLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 20 · prototype

```
EVisibility STG_GraphPinOutputSettings::ShowLabel() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819230)

<a id="sym-819245"></a>

## STG_GraphPinOutputSettings::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 22 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettings::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819231)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-819246"></a>

## STG_GraphPinOutputSettings::GetLabelWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 23 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettings::GetLabelWidget(const FName & InLabelStyle)
```

[Разбор связанной реализации](symbols-0820.md#sym-819232)

<a id="sym-819247"></a>

## STG_GraphPinOutputSettings::ParseDefaultValueData

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 28 · prototype

```
void STG_GraphPinOutputSettings::ParseDefaultValueData()
```

[Разбор связанной реализации](symbols-0820.md#sym-819238)

Комментарий исходника

```
Parses the Data from the pin to fill in the names of the array.
```

<a id="sym-819248"></a>

## STG_GraphPinOutputSettings::GetDefaultValueIsEnabled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 30 · function

```
bool STG_GraphPinOutputSettings::GetDefaultValueIsEnabled() const
```

Возвращает результат применения оператора ! к GraphPinObj->bDefaultValueIsReadOnly.

AST · строки 30–33

```
32 Возвращает !GraphPinObj->bDefaultValueIsReadOnly
```

<a id="sym-819249"></a>

## STG_GraphPinOutputSettings::GetAdvancedViewArrow

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 35 · prototype

```
const FSlateBrush * STG_GraphPinOutputSettings::GetAdvancedViewArrow() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819236)

<a id="sym-819250"></a>

## STG_GraphPinOutputSettings::OnAdvancedViewChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 36 · prototype

```
void STG_GraphPinOutputSettings::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0820.md#sym-819233)

<a id="sym-819251"></a>

## STG_GraphPinOutputSettings::IsAdvancedViewChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 37 · prototype

```
ECheckBoxState STG_GraphPinOutputSettings::IsAdvancedViewChecked() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819234)

<a id="sym-819252"></a>

## STG_GraphPinOutputSettings::IsUIEnabled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 38 · prototype

```
EVisibility STG_GraphPinOutputSettings::IsUIEnabled() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819235)

<a id="sym-819253"></a>

## STG_GraphPinOutputSettings::GetOutputSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 40 · prototype

```
FTG_OutputSettings STG_GraphPinOutputSettings::GetOutputSettings() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819237)

<a id="sym-819254"></a>

## STG_GraphPinOutputSettings::OnOutputSettingsChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettings.h, строка 41 · prototype

```
void STG_GraphPinOutputSettings::OnOutputSettingsChanged(const FTG_OutputSettings & NewOutputSettings)
```

[Разбор связанной реализации](symbols-0820.md#sym-819226)

<a id="sym-819255"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 23 · function

```
SLATE_IMPLEMENT_WIDGET(STG_GraphPinOutputSettingsWidget)
```

Границы Ctags · строки 23–31

```
26 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "OutputSettings", OutputSettingsAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { //static_cast<STG_GraphPinOutputSettingsWidget&>(Widget).CacheQueryList(); }))
```

<a id="sym-819256"></a>

## SLATE_IMPLEMENT_WIDGET::__anon150dc6510102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 28 · function

```
SLATE_IMPLEMENT_WIDGET::__anon150dc6510102(SWidget& Widget)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
28 Пустое тело функции.
```

<a id="sym-819257"></a>

## STG_GraphPinOutputSettingsWidget::STG_GraphPinOutputSettingsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 33 · function

```
STG_GraphPinOutputSettingsWidget::STG_GraphPinOutputSettingsWidget()
```

AST · строки 33–37

```
34 Инициализирует — : OutputSettingsAttribute(*this)
35 Пустое тело функции.
```

<a id="sym-819258"></a>

## STG_GraphPinOutputSettingsWidget::~STG_GraphPinOutputSettingsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 39 · function

```
STG_GraphPinOutputSettingsWidget::~STG_GraphPinOutputSettingsWidget()
```

AST · строки 39–45

```
40 Пустое тело функции.
```

<a id="sym-819259"></a>

## STG_GraphPinOutputSettingsWidget::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 47 · function

```
void STG_GraphPinOutputSettingsWidget::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 47–170

```
49 Вызывает GetPathDelegate.BindRaw(this, &STG_GraphPinOutputSettingsWidget::GetPathAsText)
50 Вызывает PathCommitted.BindRaw(this, &STG_GraphPinOutputSettingsWidget::OnPathCommitted)
51 Вызывает GetNameDelegate.BindRaw(this, &STG_GraphPinOutputSettingsWidget::GetNameAsText)
52 Вызывает NameCommitted.BindRaw(this, &STG_GraphPinOutputSettingsWidget::OnNameCommitted)
53 Вызывает OnGenerateWidthMenu.BindRaw(this, &STG_GraphPinOutputSettingsWidget::OnGenerateWidthEnumMenu)
54 Вызывает GetWidthDelegate.BindRaw(this, &STG_GraphPinOutputSettingsWidget::HandleWidthText)
55 Вызывает OnGenerateHeightMenu.BindRaw(this, &STG_GraphPinOutputSettingsWidget::OnGenerateHeightEnumMenu)
56 Вызывает GetHeightDelegate.BindRaw(this, &STG_GraphPinOutputSettingsWidget::HandleHeightText)
57 Вызывает OnGenerateFormatMenu.BindRaw(this, &STG_GraphPinOutputSettingsWidget::OnGenerateFormatEnumMenu)
58 Вызывает GetFormatDelegate.BindRaw(this, &STG_GraphPinOutputSettingsWidget::HandleFormatText)
59 Вызывает OnGenerateTexturePresetTypeMenu.BindRaw(this, &STG_GraphPinOutputSettingsWidget::OnGenerateTexturePresetTypeEnumMenu)
60 Вызывает GetTexturePresetTypeDelegate.BindRaw(this, &STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeText)
61 Вызывает OnGenerateLodGroupMenu.BindRaw(this, &STG_GraphPinOutputSettingsWidget::OnGenerateLodGroupEnumMenu)
62 Вызывает GetLodGroupDelegate.BindRaw(this, &STG_GraphPinOutputSettingsWidget::HandleLodGroupText)
63 Вызывает OnGenerateCompressionMenu.BindRaw(this, &STG_GraphPinOutputSettingsWidget::OnGenerateCompressionEnumMenu)
64 Вызывает GetCompressionDelegate.BindRaw(this, &STG_GraphPinOutputSettingsWidget::HandleCompressionText)
66 Записывает в GraphPinObj значение InGraphPinObj
68 Записывает в OnOutputSettingsChanged значение InArgs._OnOutputSettingsChanged
70 Вызывает OutputSettingsAttribute.Assign(*this, InArgs._OutputSettings)
72 Объявляет — const int UniformPadding = 2;
74 Операция — ChildSlot [ //Param Box hidden when pin is connected and Advanced view is collapsed SNew(SBox) .MinDesiredWidth(250) .MaxDesiredWidth(450) .Visibility(this, &STG_GraphPinOutputSettingsWidget::ShowParameters) [ SNew(SVerticalBox) //Path Slot + SVerticalBox::Slot() .Padding(UniformPadding) .AutoHeight() [ AddEditBoxWithBrowseButton(LOCTEXT("OutputPath", "Path"), GetPathDelegate, PathCommitted) ] //Name Slot + SVerticalBox::Slot() //.HAlign(HAlign_Fill) .Padding(UniformPadding) .AutoHeight() [ AddEditBox(LOCTEXT("OutputName", "File Name"), GetNameDelegate, NameCommitted) ] //Path Width + SVerticalBox::Slot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputWidth", "Width"), GetWidthDelegate, OnGenerateWidthMenu) ] //Path Height + SVerticalBox::Slot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputHeight", "Height"), GetHeightDelegate, OnGenerateHeightMenu) ] //Path Format + SVerticalBox::Slot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputFormat", "Format"), GetFormatDelegate, OnGenerateFormatMenu) ] //Texture Preset Type + SVerticalBox::Slot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("TextureType", "Texture Type"), GetTexturePresetTypeDelegate, OnGenerateTexturePresetTypeMenu) ] //Lod Group + SVerticalBox::Slot() .Padding(UniformPadding) [ SNew(SHorizontalBox) .IsEnabled(this, &STG_GraphPinOutputSettingsWidget::IsDefaultPreset) + SHorizontalBox::Slot() [ AddEnumComobox(LOCTEXT("LodGroup", "LOD Group"), GetLodGroupDelegate, OnGenerateLodGroupMenu) ] ] //Compression Settings + SVerticalBox::Slot() .Padding(UniformPadding) [ SNew(SHorizontalBox) .IsEnabled(this, &STG_GraphPinOutputSettingsWidget::IsDefaultPreset) + SHorizontalBox::Slot() [ AddEnumComobox(LOCTEXT("CompressionSettings", "Compression Settings"), GetCompressionDelegate, OnGenerateCompressionMenu) ] ] //SRGB + SVerticalBox::Slot() .Padding(UniformPadding) [ SNew(SHorizontalBox) .IsEnabled(this, &STG_GraphPinOutputSettingsWidget::IsDefaultPreset) + SHorizontalBox::Slot() [ AddSRGBWidget().ToSharedRef() ] ] ] ]
```

<a id="sym-819260"></a>

## STG_GraphPinOutputSettingsWidget::ShowPinLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 172 · function

```
EVisibility STG_GraphPinOutputSettingsWidget::ShowPinLabel() const
```

AST · строки 172–175

```
174 Возвращает ShowParameters() == EVisibility::Collapsed ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-819261"></a>

## STG_GraphPinOutputSettingsWidget::ShowParameters

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 177 · function

```
EVisibility STG_GraphPinOutputSettingsWidget::ShowParameters() const
```

AST · строки 177–180

```
179 Возвращает (GraphPinObj->GetOwningNode()->AdvancedPinDisplay == ENodeAdvancedPins::Type::Hidden && GraphPinObj->LinkedTo.Num() > 0) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-819262"></a>

## STG_GraphPinOutputSettingsWidget::AddEditBoxWithBrowseButton

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 182 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::AddEditBoxWithBrowseButton(FText Label,FGetTextDelegate GetText,FTextCommitted OnTextCommitted)
```

AST · строки 182–236

```
184 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(LabelSize) .MaxDesiredWidth(LabelSize) [ SNew(STextBlock) .Text(Label) .TextStyle(FAppStyle::Get(), TEXT("Graph.Node.PinName")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SEditableTextBox) .Text_Lambda([GetText]() { return GetText.Execute(); }) .SelectAllTextWhenFocused(true) .SelectAllTextOnCommit(true) .OnTextCommitted_Lambda([OnTextCommitted](const FText& InText, ETextCommit::Type InCommitType) { OnTextCommitted.ExecuteIfBound(InText, InCommitType); }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &STG_GraphPinOutputSettingsWidget::OnBrowseClick) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("Browsepath_ToolTip", "Select the path for the output")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.BrowseContent")) ] ] ]
```

<a id="sym-819263"></a>

## STG_GraphPinOutputSettingsWidget::AddEditBoxWithBrowseButton::__anon150dc6510202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 210 · function

```
STG_GraphPinOutputSettingsWidget::AddEditBoxWithBrowseButton::__anon150dc6510202()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [GetText]
210 Возвращает GetText.Execute()
```

<a id="sym-819264"></a>

## STG_GraphPinOutputSettingsWidget::AddEditBoxWithBrowseButton::__anon150dc6510302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 213 · function

```
STG_GraphPinOutputSettingsWidget::AddEditBoxWithBrowseButton::__anon150dc6510302(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 213–215

```
213 Захват лямбды — [OnTextCommitted]
214 Вызывает OnTextCommitted.ExecuteIfBound(InText, InCommitType)
```

<a id="sym-819265"></a>

## STG_GraphPinOutputSettingsWidget::AddEditBox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 238 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::AddEditBox(FText Label,FGetTextDelegate GetText,FTextCommitted OnTextCommitted)
```

AST · строки 238–266

```
240 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(LabelSize) .MaxDesiredWidth(LabelSize) [ SNew(STextBlock) .Text(Label) .TextStyle(FAppStyle::Get(), TEXT("Graph.Node.PinName")) ] ] + SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text_Lambda([GetText]() { return GetText.Execute(); }) .SelectAllTextWhenFocused(true) .SelectAllTextOnCommit(true) .OnTextCommitted_Lambda([OnTextCommitted](const FText& InText, ETextCommit::Type InCommitType) { OnTextCommitted.ExecuteIfBound(InText, InCommitType); }) ]
```

<a id="sym-819266"></a>

## STG_GraphPinOutputSettingsWidget::AddEditBox::__anon150dc6510402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 259 · function

```
STG_GraphPinOutputSettingsWidget::AddEditBox::__anon150dc6510402()
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [GetText]
259 Возвращает GetText.Execute()
```

<a id="sym-819267"></a>

## STG_GraphPinOutputSettingsWidget::AddEditBox::__anon150dc6510502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 262 · function

```
STG_GraphPinOutputSettingsWidget::AddEditBox::__anon150dc6510502(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 262–264

```
262 Захват лямбды — [OnTextCommitted]
263 Вызывает OnTextCommitted.ExecuteIfBound(InText, InCommitType)
```

<a id="sym-819268"></a>

## STG_GraphPinOutputSettingsWidget::AddEnumComobox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 268 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::AddEnumComobox(FText Label,FGetTextDelegate GetText,FGenerateEnumMenu OnGenerateEnumMenu)
```

AST · строки 268–297

```
270 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(LabelSize) .MaxDesiredWidth(LabelSize) [ SNew(STextBlock) .Text(Label) .TextStyle(FAppStyle::Get(), TEXT("Graph.Node.PinName")) ] ] + SHorizontalBox::Slot() [ SNew(SComboButton) .OnGetMenuContent(OnGenerateEnumMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([GetText]() { return GetText.Execute(); }) ] ]
```

<a id="sym-819269"></a>

## STG_GraphPinOutputSettingsWidget::AddEnumComobox::__anon150dc6510602

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 294 · function

```
STG_GraphPinOutputSettingsWidget::AddEnumComobox::__anon150dc6510602()
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [GetText]
294 Возвращает GetText.Execute()
```

<a id="sym-819270"></a>

## STG_GraphPinOutputSettingsWidget::OnBrowseClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 299 · function

```
FReply STG_GraphPinOutputSettingsWidget::OnBrowseClick()
```

AST · строки 299–307

```
301 Объявляет — FString PackagePath;
302 Вызывает FTG_OutputSettingsCustomization::BrowseFolderPath("", "/Output", PackagePath)
303 Объявляет — auto Settings = GetSettings();
304 Записывает в Settings.FolderPath значение *PackagePath
305 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
306 Возвращает FReply::Handled()
```

<a id="sym-819271"></a>

## STG_GraphPinOutputSettingsWidget::AddSRGBWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 309 · function

```
TSharedPtr<SWidget> STG_GraphPinOutputSettingsWidget::AddSRGBWidget()
```

AST · строки 309–335

```
311 Объявляет — TSharedPtr<SWidget> SRGB = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(LabelSize) .MaxDesiredWidth(LabelSize) [ SNew(STextBlock) .Text(FText::FromString("sRGB")) ] ] + SHorizontalBox::Slot() [ SNew(SCheckBox) .IsChecked(this, &STG_GraphPinOutputSettingsWidget::HandleSRGBIsChecked) .OnCheckStateChanged(this, &STG_GraphPinOutputSettingsWidget::HandleSRGBExecute) ];
334 Возвращает SRGB
```

<a id="sym-819272"></a>

## STG_GraphPinOutputSettingsWidget::HandleSRGBIsChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 337 · function

```
ECheckBoxState STG_GraphPinOutputSettingsWidget::HandleSRGBIsChecked() const
```

AST · строки 337–341

```
339 Объявляет — auto Settings = GetSettings();
340 Возвращает Settings.bSRGB ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-819273"></a>

## STG_GraphPinOutputSettingsWidget::HandleSRGBExecute

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 343 · function

```
void STG_GraphPinOutputSettingsWidget::HandleSRGBExecute(ECheckBoxState InNewState)
```

AST · строки 343–349

```
345 Записывает в bSRGB значение InNewState == ECheckBoxState::Checked
346 Объявляет — auto Settings = GetSettings();
347 Записывает в Settings.bSRGB значение bSRGB
348 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
```

<a id="sym-819274"></a>

## STG_GraphPinOutputSettingsWidget::GetSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 351 · function

```
FTG_OutputSettings STG_GraphPinOutputSettingsWidget::GetSettings() const
```

AST · строки 351–358

```
353 Объявляет — FString OutputSettingString = GraphPinObj->GetDefaultAsString();
354 Объявляет — FTG_OutputSettings Settings;
355 Вызывает Settings.InitFromString(OutputSettingString)
357 Возвращает Settings
```

<a id="sym-819275"></a>

## STG_GraphPinOutputSettingsWidget::GenerateStringsFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 360 · function

```
void STG_GraphPinOutputSettingsWidget::GenerateStringsFromEnum(TArray<FString> & OutEnumNames,const FString & EnumPathName)
```

AST · строки 360–376

```
362 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName);
363 Если (EnumPtr)
365   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums() - 1; ++i)
367     Если (!EnumPtr->HasMetaData(TEXT("Hidden"), i))
369       Объявляет — FString DisplayName = EnumPtr->GetDisplayNameTextByIndex(i).ToString();
370       Объявляет — uint8 EnumValue = EnumPtr->GetValueByIndex(i);
371       Вызывает UE_LOGF(LogTemp, Warning, "Enum Value: %d, Display Name: %ls", EnumValue, *DisplayName)
372       Вызывает OutEnumNames.Add(DisplayName)
```

<a id="sym-819276"></a>

## STG_GraphPinOutputSettingsWidget::GenerateValuesFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 379 · function

```
void STG_GraphPinOutputSettingsWidget::GenerateValuesFromEnum(TArray<T> & OutEnumValues,const FString & EnumPathName) const
```

AST · строки 379–395

```
381 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName);
382 Если (EnumPtr)
384   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums() - 1; ++i)
386     Если (!EnumPtr->HasMetaData(TEXT("Hidden"), i))
388       Объявляет — FString DisplayName = EnumPtr->GetDisplayNameTextByIndex(i).ToString();
389       Объявляет — T EnumValue = EnumPtr->GetValueByIndex(i);
390       Вызывает UE_LOGF(LogTemp, Warning, "Enum Value: %d, Display Name: %ls", EnumValue, *DisplayName)
391       Вызывает OutEnumValues.Add(EnumValue)
```

<a id="sym-819277"></a>

## STG_GraphPinOutputSettingsWidget::GetValueFromIndex

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 398 · function

```
int STG_GraphPinOutputSettingsWidget::GetValueFromIndex(const FString & EnumPathName,int Index) const
```

AST · строки 398–412

```
400 Объявляет — int Value = 0;
401 Объявляет — TArray<T> EnumValues;
402 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName);
403 Если (EnumPtr)
405   Вызывает GenerateValuesFromEnum<T>(EnumValues, EnumPathName)
406   Если (EnumValues.Num() > Index)
408     Записывает в Value значение EnumValues[Index]
411 Возвращает Value
```

<a id="sym-819278"></a>

## STG_GraphPinOutputSettingsWidget::GetEnumValueDisplayName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 414 · function

```
FString STG_GraphPinOutputSettingsWidget::GetEnumValueDisplayName(const FString & EnumPathName,int EnumValue) const
```

AST · строки 414–423

```
416 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName, EFindObjectFlags::ExactClass);
417 Если (EnumPtr)
419   Объявляет — FString DisplayName = EnumPtr->GetDisplayNameTextByValue(EnumValue).ToString();
420   Возвращает DisplayName
422 Возвращает FString()
```

<a id="sym-819279"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateWidthEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 425 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateWidthEnumMenu()
```

AST · строки 425–448

```
427 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
429 Объявляет — TArray<FString> ResolutionEnumItems;
430 Объявляет — UEnum* Resolution = StaticEnum<EResolution>();
431 Вызывает GenerateStringsFromEnum(ResolutionEnumItems, Resolution->GetPathName())
433 Цикл — for (int i =0;i< ResolutionEnumItems.Num();i++)
435   Объявляет — auto Item = ResolutionEnumItems[i];
436   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinOutputSettingsWidget::HandleWidthChanged, Item , i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedWidthIndex == i; }) ))
447 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819280"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateWidthEnumMenu::__anon150dc6510702

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 443 · function

```
STG_GraphPinOutputSettingsWidget::OnGenerateWidthEnumMenu::__anon150dc6510702()
```

Лямбда AST · строки 443–443

```
443 Захват лямбды — [this, i]
443 Возвращает SelectedWidthIndex == i
```

<a id="sym-819281"></a>

## STG_GraphPinOutputSettingsWidget::HandleWidthChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 450 · function

```
void STG_GraphPinOutputSettingsWidget::HandleWidthChanged(FString Name,int Index)
```

AST · строки 450–459

```
452 Объявляет — auto Settings = GetSettings();
453 Записывает в Settings.Width значение (EResolution)GetValueFromIndex<int>(StaticEnum<EResolution>()->GetPathName(), Index)
455 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
457 Записывает в SelectedWidthIndex значение Index
458 Записывает в SelectedWidthName значение Name
```

<a id="sym-819282"></a>

## STG_GraphPinOutputSettingsWidget::HandleWidthText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 461 · function

```
FText STG_GraphPinOutputSettingsWidget::HandleWidthText() const
```

AST · строки 461–464

```
463 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<EResolution>()->GetPathName(), (int)GetSettings().Width))
```

<a id="sym-819283"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateHeightEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 466 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateHeightEnumMenu()
```

AST · строки 466–488

```
468 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
470 Объявляет — TArray<FString> ResolutionEnumItems;
471 Вызывает GenerateStringsFromEnum(ResolutionEnumItems, StaticEnum<EResolution>()->GetPathName())
473 Цикл — for (int i = 0; i < ResolutionEnumItems.Num(); i++)
475   Объявляет — auto Item = ResolutionEnumItems[i];
476   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinOutputSettingsWidget::HandleHeightChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedHeightIndex == i; }) ))
487 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819284"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateHeightEnumMenu::__anon150dc6510802

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 483 · function

```
STG_GraphPinOutputSettingsWidget::OnGenerateHeightEnumMenu::__anon150dc6510802()
```

Лямбда AST · строки 483–483

```
483 Захват лямбды — [this, i]
483 Возвращает SelectedHeightIndex == i
```

<a id="sym-819285"></a>

## STG_GraphPinOutputSettingsWidget::HandleHeightChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 490 · function

```
void STG_GraphPinOutputSettingsWidget::HandleHeightChanged(FString Name,int Index)
```

AST · строки 490–497

```
492 Объявляет — auto Settings = GetSettings();
493 Записывает в Settings.Height значение (EResolution)GetValueFromIndex<int>(StaticEnum<EResolution>()->GetPathName(), Index)
494 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
496 Записывает в SelectedHeightIndex значение Index
```

<a id="sym-819286"></a>

## STG_GraphPinOutputSettingsWidget::HandleHeightText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 499 · function

```
FText STG_GraphPinOutputSettingsWidget::HandleHeightText() const
```

AST · строки 499–502

```
501 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<EResolution>()->GetPathName(), (int)GetSettings().Height))
```

<a id="sym-819287"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateFormatEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 504 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateFormatEnumMenu()
```

AST · строки 504–526

```
506 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
508 Объявляет — TArray<FString> ResolutionEnumItems;
509 Вызывает GenerateStringsFromEnum(ResolutionEnumItems, StaticEnum<ETG_TextureFormat>()->GetPathName())
511 Цикл — for (int i = 0; i < ResolutionEnumItems.Num(); i++)
513   Объявляет — auto Item = ResolutionEnumItems[i];
514   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinOutputSettingsWidget::HandleFormatChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedFormatIndex == i; }) ))
525 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819288"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateFormatEnumMenu::__anon150dc6510902

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 521 · function

```
STG_GraphPinOutputSettingsWidget::OnGenerateFormatEnumMenu::__anon150dc6510902()
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [this, i]
521 Возвращает SelectedFormatIndex == i
```

<a id="sym-819289"></a>

## STG_GraphPinOutputSettingsWidget::HandleFormatChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 528 · function

```
void STG_GraphPinOutputSettingsWidget::HandleFormatChanged(FString Name,int Index)
```

AST · строки 528–536

```
530 Объявляет — auto Settings = GetSettings();
531 Записывает в Settings.TextureFormat значение (ETG_TextureFormat)GetValueFromIndex<uint8>(StaticEnum<ETG_TextureFormat>()->GetPathName(), Index)
533 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
535 Записывает в SelectedFormatIndex значение Index
```

<a id="sym-819290"></a>

## STG_GraphPinOutputSettingsWidget::HandleFormatText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 538 · function

```
FText STG_GraphPinOutputSettingsWidget::HandleFormatText() const
```

AST · строки 538–541

```
540 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<ETG_TextureFormat>()->GetPathName(), (int)GetSettings().TextureFormat))
```

<a id="sym-819291"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateTexturePresetTypeEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 543 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateTexturePresetTypeEnumMenu()
```

AST · строки 543–565

```
545 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
547 Объявляет — TArray<FString> EnumItems;
548 Вызывает GenerateStringsFromEnum(EnumItems, StaticEnum<ETG_TexturePresetType>()->GetPathName())
550 Цикл — for (int i = 0; i < EnumItems.Num(); i++)
552   Объявляет — auto Item = EnumItems[i];
553   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedTextureTypeIndex == i; }) ))
564 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819292"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateTexturePresetTypeEnumMenu::__anon150dc6510a02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 560 · function

```
STG_GraphPinOutputSettingsWidget::OnGenerateTexturePresetTypeEnumMenu::__anon150dc6510a02()
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [this, i]
560 Возвращает SelectedTextureTypeIndex == i
```

<a id="sym-819293"></a>

## STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 567 · function

```
void STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeChanged(FString Name,int Index)
```

AST · строки 567–577

```
569 Объявляет — auto Settings = GetSettings();
570 Записывает в Settings.TexturePresetType значение (ETG_TexturePresetType)GetValueFromIndex<uint8>(StaticEnum<ETG_TexturePresetType>()->GetPathName(), Index)
572 Вызывает Settings.OnSetTexturePresetType(Settings.TexturePresetType)
574 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
576 Записывает в SelectedFormatIndex значение Index
```

<a id="sym-819294"></a>

## STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 579 · function

```
FText STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeText() const
```

AST · строки 579–582

```
581 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<ETG_TexturePresetType>()->GetPathName(), (int)GetSettings().TexturePresetType))
```

<a id="sym-819295"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateLodGroupEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 584 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateLodGroupEnumMenu()
```

AST · строки 584–606

```
586 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
588 Объявляет — TArray<FString> EnumItems;
589 Вызывает GenerateStringsFromEnum(EnumItems, StaticEnum<TextureGroup>()->GetPathName())
591 Цикл — for (int i = 0; i < EnumItems.Num(); i++)
593   Объявляет — auto Item = EnumItems[i];
594   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinOutputSettingsWidget::HandleLodGroupChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedLodGroupIndex == i; }) ))
605 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819296"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateLodGroupEnumMenu::__anon150dc6510b02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 601 · function

```
STG_GraphPinOutputSettingsWidget::OnGenerateLodGroupEnumMenu::__anon150dc6510b02()
```

Лямбда AST · строки 601–601

```
601 Захват лямбды — [this, i]
601 Возвращает SelectedLodGroupIndex == i
```

<a id="sym-819297"></a>

## STG_GraphPinOutputSettingsWidget::HandleLodGroupChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 608 · function

```
void STG_GraphPinOutputSettingsWidget::HandleLodGroupChanged(FString Name,int Index)
```

AST · строки 608–616

```
610 Объявляет — auto Settings = GetSettings();
611 Записывает в Settings.LODGroup значение (TextureGroup)GetValueFromIndex<int>(StaticEnum<TextureGroup>()->GetPathName(), Index)
613 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
615 Записывает в SelectedFormatIndex значение Index
```

<a id="sym-819298"></a>

## STG_GraphPinOutputSettingsWidget::HandleLodGroupText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 618 · function

```
FText STG_GraphPinOutputSettingsWidget::HandleLodGroupText() const
```

AST · строки 618–621

```
620 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<TextureGroup>()->GetPathName(), (int)GetSettings().LODGroup))
```

<a id="sym-819299"></a>

## STG_GraphPinOutputSettingsWidget::GetNameAsText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 623 · function

```
FText STG_GraphPinOutputSettingsWidget::GetNameAsText() const
```

AST · строки 623–626

```
625 Возвращает FText::FromName(GetSettings().BaseName)
```

<a id="sym-819300"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateCompressionEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 628 · function

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateCompressionEnumMenu()
```

AST · строки 628–650

```
630 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
632 Объявляет — TArray<FString> EnumItems;
633 Вызывает GenerateStringsFromEnum(EnumItems, StaticEnum<TextureCompressionSettings>()->GetPathName())
635 Цикл — for (int i = 0; i < EnumItems.Num(); i++)
637   Объявляет — auto Item = EnumItems[i];
638   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinOutputSettingsWidget::HandleCompressionChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedCompressionIndex == i; }) ))
649 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819301"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateCompressionEnumMenu::__anon150dc6510c02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 645 · function

```
STG_GraphPinOutputSettingsWidget::OnGenerateCompressionEnumMenu::__anon150dc6510c02()
```

Лямбда AST · строки 645–645

```
645 Захват лямбды — [this, i]
645 Возвращает SelectedCompressionIndex == i
```

<a id="sym-819302"></a>

## STG_GraphPinOutputSettingsWidget::HandleCompressionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 652 · function

```
void STG_GraphPinOutputSettingsWidget::HandleCompressionChanged(FString Name,int Index)
```

AST · строки 652–660

```
654 Объявляет — auto Settings = GetSettings();
655 Записывает в Settings.Compression значение (TextureCompressionSettings)GetValueFromIndex<int>(StaticEnum<TextureCompressionSettings>()->GetPathName(), Index)
657 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
659 Записывает в SelectedFormatIndex значение Index
```

<a id="sym-819303"></a>

## STG_GraphPinOutputSettingsWidget::HandleCompressionText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 662 · function

```
FText STG_GraphPinOutputSettingsWidget::HandleCompressionText() const
```

AST · строки 662–665

```
664 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<TextureCompressionSettings>()->GetPathName(), (int)GetSettings().Compression))
```

<a id="sym-819304"></a>

## STG_GraphPinOutputSettingsWidget::OnNameCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 667 · function

```
void STG_GraphPinOutputSettingsWidget::OnNameCommitted(const FText & NewText,ETextCommit::Type)
```

AST · строки 667–674

```
669 Объявляет — auto Settings = GetSettings();
670 Объявляет — FName BaseName(*NewText.ToString());
671 Записывает в Settings.BaseName значение BaseName
673 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
```

<a id="sym-819305"></a>

## STG_GraphPinOutputSettingsWidget::GetPathAsText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 676 · function

```
FText STG_GraphPinOutputSettingsWidget::GetPathAsText() const
```

AST · строки 676–679

```
678 Возвращает FText::FromName(GetSettings().FolderPath)
```

<a id="sym-819306"></a>

## STG_GraphPinOutputSettingsWidget::OnPathCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 681 · function

```
void STG_GraphPinOutputSettingsWidget::OnPathCommitted(const FText & NewText,ETextCommit::Type)
```

AST · строки 681–687

```
683 Объявляет — FName PathName(*NewText.ToString());
684 Объявляет — auto Settings = GetSettings();
685 Записывает в Settings.FolderPath значение PathName
686 Вызывает OnOutputSettingsChanged.ExecuteIfBound(Settings)
```

<a id="sym-819307"></a>

## STG_GraphPinOutputSettingsWidget::IsDefaultPreset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 689 · function

```
bool STG_GraphPinOutputSettingsWidget::IsDefaultPreset() const
```

AST · строки 689–693

```
691 Объявляет — auto Settings = GetSettings();
692 Возвращает Settings.TexturePresetType == ETG_TexturePresetType::None
```

<a id="sym-819308"></a>

## STG_GraphPinOutputSettingsWidget::PostUndo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 695 · function

```
void STG_GraphPinOutputSettingsWidget::PostUndo(bool bSuccess)
```

AST · строки 695–698

```
696 Пустое тело функции.
```

<a id="sym-819309"></a>

## STG_GraphPinOutputSettingsWidget::PostRedo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.cpp, строка 700 · function

```
void STG_GraphPinOutputSettingsWidget::PostRedo(bool bSuccess)
```

AST · строки 700–703

```
701 Пустое тело функции.
```

<a id="sym-819310"></a>

## STG_GraphPinOutputSettingsWidget::DECLARE_DELEGATE_RetVal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 24 · prototype

```
STG_GraphPinOutputSettingsWidget::DECLARE_DELEGATE_RetVal(FText,FGetTextDelegate)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetTextDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-819311"></a>

## STG_GraphPinOutputSettingsWidget::DECLARE_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 25 · prototype

```
STG_GraphPinOutputSettingsWidget::DECLARE_DELEGATE_TwoParams(FTextCommitted,const FText &,ETextCommit::Type)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FTextCommitted,const FText &,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-819312"></a>

## STG_GraphPinOutputSettingsWidget::DECLARE_DELEGATE_RetVal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 26 · prototype

```
STG_GraphPinOutputSettingsWidget::DECLARE_DELEGATE_RetVal(TSharedRef<SWidget>,FGenerateEnumMenu)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGenerateEnumMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-819313"></a>

## STG_GraphPinOutputSettingsWidget::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 30 · function

```
STG_GraphPinOutputSettingsWidget::DECLARE_DELEGATE_OneParam(FOnOutputSettingsChanged,const FTG_OutputSettings &)
```

Границы Ctags · строки 30–36

```
36 Пустое тело функции.
```

<a id="sym-819314"></a>

## STG_GraphPinOutputSettingsWidget::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 39 · prototype

```
STG_GraphPinOutputSettingsWidget::SLATE_ARGUMENT(float,DescriptionMaxWidth)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Maximum with of the query description field.
```

<a id="sym-819315"></a>

## STG_GraphPinOutputSettingsWidget::STG_GraphPinOutputSettingsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 50 · prototype

```
STG_GraphPinOutputSettingsWidget::STG_GraphPinOutputSettingsWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819257)

<a id="sym-819316"></a>

## STG_GraphPinOutputSettingsWidget::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 53 · prototype

```
void STG_GraphPinOutputSettingsWidget::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0820.md#sym-819259)

<a id="sym-819317"></a>

## STG_GraphPinOutputSettingsWidget::AddEditBoxWithBrowseButton

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 54 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::AddEditBoxWithBrowseButton(FText Label,FGetTextDelegate GetText,FTextCommitted OnTextCommitted)
```

[Разбор связанной реализации](symbols-0820.md#sym-819262)

<a id="sym-819318"></a>

## STG_GraphPinOutputSettingsWidget::AddEditBox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 55 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::AddEditBox(FText Label,FGetTextDelegate GetText,FTextCommitted OnTextCommitted)
```

[Разбор связанной реализации](symbols-0820.md#sym-819265)

<a id="sym-819319"></a>

## STG_GraphPinOutputSettingsWidget::AddEnumComobox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 56 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::AddEnumComobox(FText Label,FGetTextDelegate GetText,FGenerateEnumMenu OnGenerateEnumMenu)
```

[Разбор связанной реализации](symbols-0820.md#sym-819268)

<a id="sym-819320"></a>

## STG_GraphPinOutputSettingsWidget::AddSRGBWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 57 · prototype

```
TSharedPtr<SWidget> STG_GraphPinOutputSettingsWidget::AddSRGBWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819271)

<a id="sym-819321"></a>

## STG_GraphPinOutputSettingsWidget::GetSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 58 · prototype

```
FTG_OutputSettings STG_GraphPinOutputSettingsWidget::GetSettings() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819274)

<a id="sym-819322"></a>

## STG_GraphPinOutputSettingsWidget::GenerateStringsFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 59 · prototype

```
void STG_GraphPinOutputSettingsWidget::GenerateStringsFromEnum(TArray<FString> & OutEnumNames,const FString & EnumPathName)
```

[Разбор связанной реализации](symbols-0820.md#sym-819275)

<a id="sym-819323"></a>

## STG_GraphPinOutputSettingsWidget::GenerateValuesFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 62 · prototype

```
void STG_GraphPinOutputSettingsWidget::GenerateValuesFromEnum(TArray<T> & OutEnumValues,const FString & EnumPathName) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819276)

<a id="sym-819324"></a>

## STG_GraphPinOutputSettingsWidget::GetValueFromIndex

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 65 · prototype

```
int STG_GraphPinOutputSettingsWidget::GetValueFromIndex(const FString & EnumPathName,int Index) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819277)

<a id="sym-819325"></a>

## STG_GraphPinOutputSettingsWidget::GetEnumValueDisplayName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 66 · prototype

```
FString STG_GraphPinOutputSettingsWidget::GetEnumValueDisplayName(const FString & EnumPathName,int EnumValue) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819278)

<a id="sym-819326"></a>

## STG_GraphPinOutputSettingsWidget::ShowParameters

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 67 · prototype

```
EVisibility STG_GraphPinOutputSettingsWidget::ShowParameters() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819261)

<a id="sym-819327"></a>

## STG_GraphPinOutputSettingsWidget::ShowPinLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 68 · prototype

```
EVisibility STG_GraphPinOutputSettingsWidget::ShowPinLabel() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819260)

<a id="sym-819328"></a>

## STG_GraphPinOutputSettingsWidget::PostUndo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 72 · prototype

```
void STG_GraphPinOutputSettingsWidget::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0820.md#sym-819308)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-819329"></a>

## STG_GraphPinOutputSettingsWidget::PostRedo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 73 · prototype

```
void STG_GraphPinOutputSettingsWidget::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0820.md#sym-819309)

<a id="sym-819330"></a>

## STG_GraphPinOutputSettingsWidget::GetNameAsText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 109 · prototype

```
FText STG_GraphPinOutputSettingsWidget::GetNameAsText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819299)

<a id="sym-819331"></a>

## STG_GraphPinOutputSettingsWidget::OnNameCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 110 · prototype

```
void STG_GraphPinOutputSettingsWidget::OnNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0820.md#sym-819304)

<a id="sym-819332"></a>

## STG_GraphPinOutputSettingsWidget::GetPathAsText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 112 · prototype

```
FText STG_GraphPinOutputSettingsWidget::GetPathAsText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819305)

<a id="sym-819333"></a>

## STG_GraphPinOutputSettingsWidget::OnPathCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 113 · prototype

```
void STG_GraphPinOutputSettingsWidget::OnPathCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0820.md#sym-819306)

<a id="sym-819334"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateWidthEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 115 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateWidthEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819279)

<a id="sym-819335"></a>

## STG_GraphPinOutputSettingsWidget::HandleWidthChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 116 · prototype

```
void STG_GraphPinOutputSettingsWidget::HandleWidthChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819281)

<a id="sym-819336"></a>

## STG_GraphPinOutputSettingsWidget::HandleWidthText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 117 · prototype

```
FText STG_GraphPinOutputSettingsWidget::HandleWidthText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819282)

<a id="sym-819337"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateHeightEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 119 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateHeightEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819283)

<a id="sym-819338"></a>

## STG_GraphPinOutputSettingsWidget::HandleHeightChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 120 · prototype

```
void STG_GraphPinOutputSettingsWidget::HandleHeightChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819285)

<a id="sym-819339"></a>

## STG_GraphPinOutputSettingsWidget::HandleHeightText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 121 · prototype

```
FText STG_GraphPinOutputSettingsWidget::HandleHeightText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819286)

<a id="sym-819340"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateFormatEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 123 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateFormatEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819287)

<a id="sym-819341"></a>

## STG_GraphPinOutputSettingsWidget::HandleFormatChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 124 · prototype

```
void STG_GraphPinOutputSettingsWidget::HandleFormatChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819289)

<a id="sym-819342"></a>

## STG_GraphPinOutputSettingsWidget::HandleFormatText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 125 · prototype

```
FText STG_GraphPinOutputSettingsWidget::HandleFormatText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819290)

<a id="sym-819343"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateTexturePresetTypeEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 127 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateTexturePresetTypeEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819291)

<a id="sym-819344"></a>

## STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 128 · prototype

```
void STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819293)

<a id="sym-819345"></a>

## STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 129 · prototype

```
FText STG_GraphPinOutputSettingsWidget::HandleTexturePresetTypeText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819294)

<a id="sym-819346"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateLodGroupEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 131 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateLodGroupEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819295)

<a id="sym-819347"></a>

## STG_GraphPinOutputSettingsWidget::HandleLodGroupChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 132 · prototype

```
void STG_GraphPinOutputSettingsWidget::HandleLodGroupChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819297)

<a id="sym-819348"></a>

## STG_GraphPinOutputSettingsWidget::HandleLodGroupText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 133 · prototype

```
FText STG_GraphPinOutputSettingsWidget::HandleLodGroupText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819298)

<a id="sym-819349"></a>

## STG_GraphPinOutputSettingsWidget::OnGenerateCompressionEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 135 · prototype

```
TSharedRef<SWidget> STG_GraphPinOutputSettingsWidget::OnGenerateCompressionEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819300)

<a id="sym-819350"></a>

## STG_GraphPinOutputSettingsWidget::HandleCompressionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 136 · prototype

```
void STG_GraphPinOutputSettingsWidget::HandleCompressionChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819302)

<a id="sym-819351"></a>

## STG_GraphPinOutputSettingsWidget::HandleCompressionText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 137 · prototype

```
FText STG_GraphPinOutputSettingsWidget::HandleCompressionText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819303)

<a id="sym-819352"></a>

## STG_GraphPinOutputSettingsWidget::HandleSRGBIsChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 139 · prototype

```
ECheckBoxState STG_GraphPinOutputSettingsWidget::HandleSRGBIsChecked() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819272)

<a id="sym-819353"></a>

## STG_GraphPinOutputSettingsWidget::HandleSRGBExecute

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 140 · prototype

```
void STG_GraphPinOutputSettingsWidget::HandleSRGBExecute(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0820.md#sym-819273)

<a id="sym-819354"></a>

## STG_GraphPinOutputSettingsWidget::OnBrowseClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 142 · prototype

```
FReply STG_GraphPinOutputSettingsWidget::OnBrowseClick()
```

[Разбор связанной реализации](symbols-0820.md#sym-819270)

<a id="sym-819355"></a>

## STG_GraphPinOutputSettingsWidget::IsDefaultPreset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinOutputSettingsWidget.h, строка 144 · prototype

```
bool STG_GraphPinOutputSettingsWidget::IsDefaultPreset() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819307)

<a id="sym-819356"></a>

## STG_GraphPinString::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 28 · function

```
void STG_GraphPinString::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 28–31

```
30 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-819357"></a>

## STG_GraphPinString::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 33 · function

```
TSharedRef<SWidget> STG_GraphPinString::GetDefaultValueWidget()
```

AST · строки 33–54

```
35 Объявляет — const TSharedPtr<SWidget> DropdownWidget = TryBuildComboBoxWidget();
36 Если (DropdownWidget.Get())
38   Возвращает DropdownWidget.ToSharedRef()
41 Возвращает SNew(SBox) .MinDesiredWidth(18) .MaxDesiredWidth(400) [ SNew(SEditableTextBox) .Style(FAppStyle::Get(), "Graph.EditableTextBox") .Text(this, &STG_GraphPinString::GetTypeInValue) .SelectAllTextWhenFocused(true) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsReadOnly(this, &STG_GraphPinString::GetDefaultValueIsReadOnly) .OnTextCommitted(this, &STG_GraphPinString::SetTypeInValue) .ForegroundColor(FSlateColor::UseForeground()) ]
```

<a id="sym-819358"></a>

## STG_GraphPinString::GetTypeInValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 56 · function

```
FText STG_GraphPinString::GetTypeInValue() const
```

AST · строки 56–59

```
58 Возвращает FText::FromString( GraphPinObj->GetDefaultAsString() )
```

<a id="sym-819359"></a>

## STG_GraphPinString::SetTypeInValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 61 · function

```
void STG_GraphPinString::SetTypeInValue(const FText & NewTypeInValue,ETextCommit::Type)
```

AST · строки 61–75

```
63 Если (GraphPinObj->IsPendingKill())
65   Завершает вызов без значения
68 Если (!GraphPinObj->GetDefaultAsString().Equals(NewTypeInValue.ToString()))
70   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeStringPinValue", "Change String Pin Value" ) );
71   Вызывает GraphPinObj->Modify()
73   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, NewTypeInValue.ToString())
```

<a id="sym-819360"></a>

## STG_GraphPinString::GetDefaultValueIsReadOnly

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 77 · function

```
bool STG_GraphPinString::GetDefaultValueIsReadOnly() const
```

AST · строки 77–80

```
79 Возвращает GraphPinObj->bDefaultValueIsReadOnly
```

<a id="sym-819361"></a>

## STG_GraphPinString::GenerateComboBoxEntry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 82 · function

```
TSharedRef<SWidget> STG_GraphPinString::GenerateComboBoxEntry(const TSharedPtr<FString> Value)
```

AST · строки 82–87

```
84 Возвращает SNew(STextBlock) .Text(FText::FromString(*Value)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
```

<a id="sym-819362"></a>

## STG_GraphPinString::HandleComboBoxSelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 89 · function

```
void STG_GraphPinString::HandleComboBoxSelectionChanged(const TSharedPtr<FString> Value,const ESelectInfo::Type InSelectInfo)
```

AST · строки 89–106

```
92 Если (GraphPinObj->IsPendingKill())
94   Завершает вызов без значения
97 Если (!GraphPinObj->GetDefaultAsString().Equals(*Value))
99   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ChangeStringPinValue", "Change String Pin Value") );
103   Вызывает GraphPinObj->Modify()
104   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, *Value)
```

<a id="sym-819363"></a>

## STG_GraphPinString::TryBuildComboBoxWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 108 · function

```
TSharedPtr<SWidget> STG_GraphPinString::TryBuildComboBoxWidget()
```

AST · строки 108–158

```
110 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GraphPinObj->GetOwningNode()->GetSchema());
111 Объявляет — UTG_Pin* TSPin = Schema->GetTGPinFromEdPin(GraphPinObj);
112 Объявляет — UTG_Expression* PropObject = TSPin->GetNodePtr()->GetExpression();
113 Объявляет — FProperty* PinProperty = TSPin->GetExpressionProperty();
115 Объявляет — FString GetOptionsFunctionName = PinProperty->GetMetaData("GetOptions");
117 Если (GetOptionsFunctionName.IsEmpty())
119   Возвращает nullptr
123 Объявляет — UFunction* GetOpetionsFunction = PropObject->GetClass()->FindFunctionByName(FName(GetOptionsFunctionName));
124 Если (!GetOpetionsFunction)
126   Возвращает nullptr
129 Вызывает ComboBoxOptions.Empty()
131 Объявляет — TArray<UObject*> PropertyContainers = { PropObject };
132 Вызывает PropertyEditorUtils::GetPropertyOptions(PropertyContainers, GetOptionsFunctionName, ComboBoxOptions)
134 Объявляет — const FString DefaultString = GraphPinObj->GetDefaultAsString();
135 Объявляет — const TSharedPtr<FString>* DefaultValue = ComboBoxOptions.FindByPredicate([&DefaultString]( const TSharedPtr<FString>& Value) { return Value.IsValid() ? *Value == DefaultString : false; });
141 Возвращает SNew(SBox) .MinDesiredWidth(18) .MaxDesiredWidth(400) [ SNew(SSearchableComboBox) .OptionsSource(&ComboBoxOptions) .OnGenerateWidget(this, &STG_GraphPinString::GenerateComboBoxEntry) .OnSelectionChanged(this, &STG_GraphPinString::HandleComboBoxSelectionChanged) .ContentPadding(3.0f) .InitiallySelectedItem(DefaultValue ? *DefaultValue : nullptr) .Content() [ SNew(STextBlock) .Text(this, &STG_GraphPinString::GetTypeInValue) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] ]
```

<a id="sym-819364"></a>

## STG_GraphPinString::TryBuildComboBoxWidget::__anonf86f46420102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.cpp, строка 137 · function

```
STG_GraphPinString::TryBuildComboBoxWidget::__anonf86f46420102( const TSharedPtr<FString>& Value)
```

Лямбда AST · строки 137–139

```
135 Захват лямбды — [&DefaultString]
138 Возвращает Value.IsValid() ? *Value == DefaultString : false
```

<a id="sym-819365"></a>

## STG_GraphPinString::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 19 · function

```
STG_GraphPinString::SLATE_BEGIN_ARGS(STG_GraphPinString)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-819366"></a>

## STG_GraphPinString::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 20 · prototype

```
STG_GraphPinString::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819367"></a>

## STG_GraphPinString::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 26 · prototype

```
TSharedRef<SWidget> STG_GraphPinString::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819357)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-819368"></a>

## STG_GraphPinString::GetTypeInValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 29 · prototype

```
FText STG_GraphPinString::GetTypeInValue() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819358)

<a id="sym-819369"></a>

## STG_GraphPinString::SetTypeInValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 30 · prototype

```
void STG_GraphPinString::SetTypeInValue(const FText & NewTypeInValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0820.md#sym-819359)

<a id="sym-819370"></a>

## STG_GraphPinString::GetDefaultValueIsReadOnly

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 33 · prototype

```
bool STG_GraphPinString::GetDefaultValueIsReadOnly() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819360)

Комментарий исходника

```
@return True if the pin default value field is read-only
```

<a id="sym-819371"></a>

## STG_GraphPinString::GenerateComboBoxEntry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 36 · prototype

```
TSharedRef<SWidget> STG_GraphPinString::GenerateComboBoxEntry(TSharedPtr<FString> Value)
```

[Разбор связанной реализации](symbols-0820.md#sym-819361)

<a id="sym-819372"></a>

## STG_GraphPinString::HandleComboBoxSelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 37 · prototype

```
void STG_GraphPinString::HandleComboBoxSelectionChanged(TSharedPtr<FString> Value,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0820.md#sym-819362)

<a id="sym-819373"></a>

## STG_GraphPinString::TryBuildComboBoxWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinString.h, строка 38 · prototype

```
TSharedPtr<SWidget> STG_GraphPinString::TryBuildComboBoxWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819363)

<a id="sym-819374"></a>

## STG_GraphPinTextureDescriptor::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 15 · function

```
void STG_GraphPinTextureDescriptor::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 15–36

```
17 Вызывает SGraphPin::Construct( SGraphPin::FArguments(), InGraphPinObj )
19 Записывает в bIsUIHidden значение !ShowChildProperties()
21 Если (GetDirection() == EEdGraphPinDirection::EGPD_Input)
23   Если (!CollapsibleChildProperties() && ShowChildProperties())
25     Вызывает PinImage->SetVisibility(EVisibility::Collapsed)
28   Записывает в GetPinObj()->bAdvancedView значение ShowChildProperties()
29   Если (GetPinObj()->GetOwningNode()->AdvancedPinDisplay != ENodeAdvancedPins::Shown)
31     Записывает в GetPinObj()->GetOwningNode()->AdvancedPinDisplay значение GetPinObj()->bAdvancedView ? ENodeAdvancedPins::Hidden : ENodeAdvancedPins::NoPins
35 Записывает в CachedImg_Pin_BackgroundHovered значение CachedImg_Pin_Background
```

<a id="sym-819375"></a>

## STG_GraphPinTextureDescriptor::OnTextureDescriptorChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 38 · function

```
void STG_GraphPinTextureDescriptor::OnTextureDescriptorChanged(const FTG_TextureDescriptor & NewTextureDescriptor)
```

AST · строки 38–49

```
40 Записывает в TextureDescriptor значение NewTextureDescriptor
41 Объявляет — const FString TextureDescriptorExportText = TextureDescriptor.ToString();
43 Если (TextureDescriptorExportText != GraphPinObj->GetDefaultAsString())
46   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangePinValue", "Change Pin Value"));
47   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, TextureDescriptorExportText)
```

<a id="sym-819376"></a>

## STG_GraphPinTextureDescriptor::GetPinProperty

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 51 · function

```
FProperty * STG_GraphPinTextureDescriptor::GetPinProperty() const
```

AST · строки 51–57

```
53 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GraphPinObj->GetOwningNode()->GetSchema());
54 Объявляет — UTG_Pin* TSPin = Schema->GetTGPinFromEdPin(GraphPinObj);
55 Объявляет — FProperty* Property = TSPin->GetExpressionProperty();
56 Возвращает Property
```

<a id="sym-819377"></a>

## STG_GraphPinTextureDescriptor::ShowChildProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 59 · function

```
bool STG_GraphPinTextureDescriptor::ShowChildProperties() const
```

AST · строки 59–69

```
61 Объявляет — FProperty* Property = GetPinProperty();
62 Объявляет — bool ShowChildProperties = true;
64 Если (Property && Property->HasMetaData("HideChildProperties"))
66   Записывает в ShowChildProperties значение false
68 Возвращает ShowChildProperties
```

<a id="sym-819378"></a>

## STG_GraphPinTextureDescriptor::CollapsibleChildProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 71 · function

```
bool STG_GraphPinTextureDescriptor::CollapsibleChildProperties() const
```

AST · строки 71–81

```
73 Объявляет — FProperty* Property = GetPinProperty();
74 Объявляет — bool Collapsible = false;
76 Если (Property && Property->HasMetaData("CollapsableChildProperties"))
78   Записывает в Collapsible значение true
80 Возвращает Collapsible
```

<a id="sym-819379"></a>

## STG_GraphPinTextureDescriptor::ShowLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 83 · function

```
EVisibility STG_GraphPinTextureDescriptor::ShowLabel() const
```

AST · строки 83–94

```
85 Объявляет — bool bOutput = GetDirection() == EEdGraphPinDirection::EGPD_Output;
86 Объявляет — bool bHide = ShowChildProperties() && !bOutput;
88 Если ((GraphPinObj->GetOwningNode()->AdvancedPinDisplay == ENodeAdvancedPins::Type::Hidden && GraphPinObj->LinkedTo.Num() > 0))
90   Записывает в bHide значение false
93 Возвращает bHide ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-819380"></a>

## STG_GraphPinTextureDescriptor::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 96 · function

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptor::GetDefaultValueWidget()
```

AST · строки 96–113

```
98 Если (ShowChildProperties())
100   Вызывает ParseDefaultValueData()
102   Возвращает SNew(STG_GraphPinTextureDescriptorWidget, GraphPinObj) .Visibility(this, &STG_GraphPinTextureDescriptor::IsUIEnabled) .DescriptionMaxWidth(250.0f) .TextureDescriptor(this, &STG_GraphPinTextureDescriptor::GetTextureDescriptor) .OnTextureDescriptorChanged(this, &STG_GraphPinTextureDescriptor::OnTextureDescriptorChanged) .IsEnabled(this, &STG_GraphPinTextureDescriptor::GetDefaultValueIsEnabled)
109 Иначе
111   Возвращает SGraphPin::GetDefaultValueWidget()
```

<a id="sym-819381"></a>

## STG_GraphPinTextureDescriptor::GetLabelWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 115 · function

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptor::GetLabelWidget(const FName & InLabelStyle)
```

AST · строки 115–122

```
117 Возвращает SNew(STextBlock) .Text(this, &STG_GraphPinTextureDescriptor::GetPinLabel) .TextStyle(FAppStyle::Get(), InLabelStyle) .Visibility(this, &STG_GraphPinTextureDescriptor::ShowLabel) .ColorAndOpacity(this, &STG_GraphPinTextureDescriptor::GetPinTextColor)
```

<a id="sym-819382"></a>

## STG_GraphPinTextureDescriptor::OnAdvancedViewChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 124 · function

```
void STG_GraphPinTextureDescriptor::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 124–127

```
126 Записывает в bIsUIHidden значение NewCheckedState != ECheckBoxState::Checked
```

<a id="sym-819383"></a>

## STG_GraphPinTextureDescriptor::IsAdvancedViewChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 129 · function

```
ECheckBoxState STG_GraphPinTextureDescriptor::IsAdvancedViewChecked() const
```

Выбирает возвращаемое выражение по условию bIsUIHidden. При истинном условии вычисляется ECheckBoxState::Unchecked, при ложном — ECheckBoxState::Checked.

AST · строки 129–132

```
131 Возвращает bIsUIHidden ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-819384"></a>

## STG_GraphPinTextureDescriptor::IsUIEnabled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 134 · function

```
EVisibility STG_GraphPinTextureDescriptor::IsUIEnabled() const
```

Выбирает возвращаемое выражение по условию bIsUIHidden. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 134–137

```
136 Возвращает bIsUIHidden ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-819385"></a>

## STG_GraphPinTextureDescriptor::GetAdvancedViewArrow

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 139 · function

```
const FSlateBrush * STG_GraphPinTextureDescriptor::GetAdvancedViewArrow() const
```

AST · строки 139–142

```
141 Возвращает FAppStyle::GetBrush(bIsUIHidden ? TEXT("Icons.ChevronDown") : TEXT("Icons.ChevronUp"))
```

<a id="sym-819386"></a>

## STG_GraphPinTextureDescriptor::GetTextureDescriptor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 144 · function

```
FTG_TextureDescriptor STG_GraphPinTextureDescriptor::GetTextureDescriptor() const
```

AST · строки 144–147

```
146 Возвращает TextureDescriptor
```

<a id="sym-819387"></a>

## STG_GraphPinTextureDescriptor::ParseDefaultValueData

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.cpp, строка 149 · function

```
void STG_GraphPinTextureDescriptor::ParseDefaultValueData()
```

AST · строки 149–153

```
151 Объявляет — FString const TextureDescriptorString = GraphPinObj->GetDefaultAsString();
152 Вызывает TextureDescriptor.InitFromString(TextureDescriptorString)
```

<a id="sym-819388"></a>

## STG_GraphPinTextureDescriptor::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 13 · function

```
STG_GraphPinTextureDescriptor::SLATE_BEGIN_ARGS(STG_GraphPinTextureDescriptor)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-819389"></a>

## STG_GraphPinTextureDescriptor::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 14 · prototype

```
STG_GraphPinTextureDescriptor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819390"></a>

## STG_GraphPinTextureDescriptor::GetPinProperty

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 17 · prototype

```
FProperty * STG_GraphPinTextureDescriptor::GetPinProperty() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819376)

<a id="sym-819391"></a>

## STG_GraphPinTextureDescriptor::ShowChildProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 18 · prototype

```
bool STG_GraphPinTextureDescriptor::ShowChildProperties() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819377)

<a id="sym-819392"></a>

## STG_GraphPinTextureDescriptor::CollapsibleChildProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 19 · prototype

```
bool STG_GraphPinTextureDescriptor::CollapsibleChildProperties() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819378)

<a id="sym-819393"></a>

## STG_GraphPinTextureDescriptor::ShowLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 20 · prototype

```
EVisibility STG_GraphPinTextureDescriptor::ShowLabel() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819379)

<a id="sym-819394"></a>

## STG_GraphPinTextureDescriptor::GetDefaultValueWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 22 · prototype

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptor::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819380)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-819395"></a>

## STG_GraphPinTextureDescriptor::GetLabelWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 23 · prototype

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptor::GetLabelWidget(const FName & InLabelStyle)
```

[Разбор связанной реализации](symbols-0820.md#sym-819381)

<a id="sym-819396"></a>

## STG_GraphPinTextureDescriptor::ParseDefaultValueData

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 28 · prototype

```
void STG_GraphPinTextureDescriptor::ParseDefaultValueData()
```

[Разбор связанной реализации](symbols-0820.md#sym-819387)

Комментарий исходника

```
Parses the Data from the pin to fill in the names of the array.
```

<a id="sym-819397"></a>

## STG_GraphPinTextureDescriptor::GetDefaultValueIsEnabled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 30 · function

```
bool STG_GraphPinTextureDescriptor::GetDefaultValueIsEnabled() const
```

Возвращает результат применения оператора ! к GraphPinObj->bDefaultValueIsReadOnly.

AST · строки 30–33

```
32 Возвращает !GraphPinObj->bDefaultValueIsReadOnly
```

<a id="sym-819398"></a>

## STG_GraphPinTextureDescriptor::GetAdvancedViewArrow

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 35 · prototype

```
const FSlateBrush * STG_GraphPinTextureDescriptor::GetAdvancedViewArrow() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819385)

<a id="sym-819399"></a>

## STG_GraphPinTextureDescriptor::OnAdvancedViewChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 36 · prototype

```
void STG_GraphPinTextureDescriptor::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0820.md#sym-819382)

<a id="sym-819400"></a>

## STG_GraphPinTextureDescriptor::IsAdvancedViewChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 37 · prototype

```
ECheckBoxState STG_GraphPinTextureDescriptor::IsAdvancedViewChecked() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819383)

<a id="sym-819401"></a>

## STG_GraphPinTextureDescriptor::IsUIEnabled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 38 · prototype

```
EVisibility STG_GraphPinTextureDescriptor::IsUIEnabled() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819384)

<a id="sym-819402"></a>

## STG_GraphPinTextureDescriptor::GetTextureDescriptor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 40 · prototype

```
FTG_TextureDescriptor STG_GraphPinTextureDescriptor::GetTextureDescriptor() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819386)

<a id="sym-819403"></a>

## STG_GraphPinTextureDescriptor::OnTextureDescriptorChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptor.h, строка 41 · prototype

```
void STG_GraphPinTextureDescriptor::OnTextureDescriptorChanged(const FTG_TextureDescriptor & NewTextureDescriptor)
```

[Разбор связанной реализации](symbols-0820.md#sym-819375)

<a id="sym-819404"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 23 · function

```
SLATE_IMPLEMENT_WIDGET(STG_GraphPinTextureDescriptorWidget)
```

Границы Ctags · строки 23–31

```
26 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "TextureDescriptor", TextureDescriptorAttribute, EInvalidateWidgetReason::Layout) .OnValueChanged(FSlateAttributeDescriptor::FAttributeValueChangedDelegate::CreateLambda([](SWidget& Widget) { //static_cast<STG_GraphPinTextureDescriptorWidget&>(Widget).CacheQueryList(); }))
```

<a id="sym-819405"></a>

## SLATE_IMPLEMENT_WIDGET::__anonc84c907f0102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 28 · function

```
SLATE_IMPLEMENT_WIDGET::__anonc84c907f0102(SWidget& Widget)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
28 Пустое тело функции.
```

<a id="sym-819406"></a>

## STG_GraphPinTextureDescriptorWidget::STG_GraphPinTextureDescriptorWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 33 · function

```
STG_GraphPinTextureDescriptorWidget::STG_GraphPinTextureDescriptorWidget()
```

AST · строки 33–37

```
34 Инициализирует — : TextureDescriptorAttribute(*this)
35 Пустое тело функции.
```

<a id="sym-819407"></a>

## STG_GraphPinTextureDescriptorWidget::~STG_GraphPinTextureDescriptorWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 39 · function

```
STG_GraphPinTextureDescriptorWidget::~STG_GraphPinTextureDescriptorWidget()
```

AST · строки 39–45

```
40 Пустое тело функции.
```

<a id="sym-819408"></a>

## STG_GraphPinTextureDescriptorWidget::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 47 · function

```
void STG_GraphPinTextureDescriptorWidget::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 47–122

```
49 Вызывает OnGenerateWidthMenu.BindRaw(this, &STG_GraphPinTextureDescriptorWidget::OnGenerateWidthEnumMenu)
50 Вызывает GetWidthDelegate.BindRaw(this, &STG_GraphPinTextureDescriptorWidget::HandleWidthText)
51 Вызывает OnGenerateHeightMenu.BindRaw(this, &STG_GraphPinTextureDescriptorWidget::OnGenerateHeightEnumMenu)
52 Вызывает GetHeightDelegate.BindRaw(this, &STG_GraphPinTextureDescriptorWidget::HandleHeightText)
53 Вызывает OnGenerateFormatMenu.BindRaw(this, &STG_GraphPinTextureDescriptorWidget::OnGenerateFormatEnumMenu)
54 Вызывает GetFormatDelegate.BindRaw(this, &STG_GraphPinTextureDescriptorWidget::HandleFormatText)
56 Записывает в GraphPinObj значение InGraphPinObj
58 Записывает в OnTextureDescriptorChanged значение InArgs._OnTextureDescriptorChanged
60 Вызывает TextureDescriptorAttribute.Assign(*this, InArgs._TextureDescriptor)
62 Объявляет — const int UniformPadding = 2;
64 Операция — ChildSlot [ //Param Box hidden when pin is connected and Advanced view is collapsed SNew(SBox) .MinDesiredWidth(LabelSize * 2) .MaxDesiredWidth(LabelSize * 4) .Visibility(this, &STG_GraphPinTextureDescriptorWidget::ShowParameters) [ SNew(SVerticalBox) //Separator +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(2) ] //Path Width +SVerticalBox::Slot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputWidth", "Width"), GetWidthDelegate, OnGenerateWidthMenu) ] //Path Height + SVerticalBox::Slot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputHeight", "Height"), GetHeightDelegate, OnGenerateHeightMenu) ] //Path Format + SVerticalBox::Slot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputFormat", "Format"), GetFormatDelegate, OnGenerateFormatMenu) ] //SRGB + SVerticalBox::Slot() .Padding(UniformPadding) [ AddSRGBWidget() ] //Separator +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(2) ] ] ]
```

<a id="sym-819409"></a>

## STG_GraphPinTextureDescriptorWidget::ShowPinLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 124 · function

```
EVisibility STG_GraphPinTextureDescriptorWidget::ShowPinLabel() const
```

AST · строки 124–127

```
126 Возвращает ShowParameters() == EVisibility::Collapsed ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-819410"></a>

## STG_GraphPinTextureDescriptorWidget::ShowParameters

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 129 · function

```
EVisibility STG_GraphPinTextureDescriptorWidget::ShowParameters() const
```

AST · строки 129–132

```
131 Возвращает (GraphPinObj->GetOwningNode()->AdvancedPinDisplay == ENodeAdvancedPins::Type::Hidden && GraphPinObj->LinkedTo.Num() > 0) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-819411"></a>

## STG_GraphPinTextureDescriptorWidget::AddEnumComobox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 134 · function

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::AddEnumComobox(FText Label,FGetTextDelegate GetText,FGenerateEnumMenu OnGenerateEnumMenu)
```

AST · строки 134–168

```
136 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .MinSize(LabelSize) .FillWidth(1.0f) [ SNew(SBox) .MinDesiredWidth(LabelSize) .MaxDesiredWidth(LabelSize) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(Label) .TextStyle(FAppStyle::Get(), TEXT("Graph.Node.PinName")) ] ] + SHorizontalBox::Slot() .MaxWidth(LabelSize * 3) [ SNew(SComboButton) .HAlign(HAlign_Right) .OnGetMenuContent(OnGenerateEnumMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([GetText]() { return GetText.Execute(); }) ] ]
```

<a id="sym-819412"></a>

## STG_GraphPinTextureDescriptorWidget::AddEnumComobox::__anonc84c907f0202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 165 · function

```
STG_GraphPinTextureDescriptorWidget::AddEnumComobox::__anonc84c907f0202()
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — [GetText]
165 Возвращает GetText.Execute()
```

<a id="sym-819413"></a>

## STG_GraphPinTextureDescriptorWidget::AddSRGBWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 170 · function

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::AddSRGBWidget()
```

AST · строки 170–199

```
172 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .MinSize(LabelSize) .FillWidth(1.0f) [ SNew(SBox) .MinDesiredWidth(LabelSize) .MaxDesiredWidth(LabelSize) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString("sRGB")) .TextStyle(FAppStyle::Get(), TEXT("Graph.Node.PinName")) ] ] + SHorizontalBox::Slot() .MaxWidth(LabelSize * 3) [ SNew(SCheckBox) .IsChecked(this, &STG_GraphPinTextureDescriptorWidget::HandleSRGBIsChecked) .OnCheckStateChanged(this, &STG_GraphPinTextureDescriptorWidget::HandleSRGBExecute) ]
```

<a id="sym-819414"></a>

## STG_GraphPinTextureDescriptorWidget::HandleSRGBIsChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 201 · function

```
ECheckBoxState STG_GraphPinTextureDescriptorWidget::HandleSRGBIsChecked() const
```

AST · строки 201–205

```
203 Объявляет — auto Settings = GetSettings();
204 Возвращает Settings.bIsSRGB ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-819415"></a>

## STG_GraphPinTextureDescriptorWidget::HandleSRGBExecute

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 207 · function

```
void STG_GraphPinTextureDescriptorWidget::HandleSRGBExecute(ECheckBoxState InNewState)
```

AST · строки 207–213

```
209 Записывает в bSRGB значение InNewState == ECheckBoxState::Checked
210 Объявляет — auto Settings = GetSettings();
211 Записывает в Settings.bIsSRGB значение bSRGB
212 Вызывает OnTextureDescriptorChanged.ExecuteIfBound(Settings)
```

<a id="sym-819416"></a>

## STG_GraphPinTextureDescriptorWidget::GetSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 215 · function

```
FTG_TextureDescriptor STG_GraphPinTextureDescriptorWidget::GetSettings() const
```

AST · строки 215–222

```
217 Объявляет — FString TextureDescriptorString = GraphPinObj->GetDefaultAsString();
218 Объявляет — FTG_TextureDescriptor Settings;
219 Вызывает Settings.InitFromString(TextureDescriptorString)
221 Возвращает Settings
```

<a id="sym-819417"></a>

## STG_GraphPinTextureDescriptorWidget::GenerateStringsFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 224 · function

```
void STG_GraphPinTextureDescriptorWidget::GenerateStringsFromEnum(TArray<FString> & OutEnumNames,const FString & EnumPathName)
```

AST · строки 224–240

```
226 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName);
227 Если (EnumPtr)
229   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums() - 1; ++i)
231     Если (!EnumPtr->HasMetaData(TEXT("Hidden"), i))
233       Объявляет — FString DisplayName = EnumPtr->GetDisplayNameTextByIndex(i).ToString();
234       Объявляет — uint8 EnumValue = EnumPtr->GetValueByIndex(i);
235       Вызывает UE_LOGF(LogTemp, Warning, "Enum Value: %d, Display Name: %ls", EnumValue, *DisplayName)
236       Вызывает OutEnumNames.Add(DisplayName)
```

<a id="sym-819418"></a>

## STG_GraphPinTextureDescriptorWidget::GenerateValuesFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 243 · function

```
void STG_GraphPinTextureDescriptorWidget::GenerateValuesFromEnum(TArray<T> & OutEnumValues,const FString & EnumPathName) const
```

AST · строки 243–259

```
245 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName);
246 Если (EnumPtr)
248   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums() - 1; ++i)
250     Если (!EnumPtr->HasMetaData(TEXT("Hidden"), i))
252       Объявляет — FString DisplayName = EnumPtr->GetDisplayNameTextByIndex(i).ToString();
253       Объявляет — T EnumValue = EnumPtr->GetValueByIndex(i);
254       Вызывает UE_LOGF(LogTemp, Warning, "Enum Value: %d, Display Name: %ls", EnumValue, *DisplayName)
255       Вызывает OutEnumValues.Add(EnumValue)
```

<a id="sym-819419"></a>

## STG_GraphPinTextureDescriptorWidget::GetValueFromIndex

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 262 · function

```
int STG_GraphPinTextureDescriptorWidget::GetValueFromIndex(const FString & EnumPathName,int Index) const
```

AST · строки 262–276

```
264 Объявляет — int Value = 0;
265 Объявляет — TArray<T> EnumValues;
266 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName);
267 Если (EnumPtr)
269   Вызывает GenerateValuesFromEnum<T>(EnumValues, EnumPathName)
270   Если (EnumValues.Num() > Index)
272     Записывает в Value значение EnumValues[Index]
275 Возвращает Value
```

<a id="sym-819420"></a>

## STG_GraphPinTextureDescriptorWidget::GetEnumValueDisplayName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 278 · function

```
FString STG_GraphPinTextureDescriptorWidget::GetEnumValueDisplayName(const FString & EnumPathName,int EnumValue) const
```

AST · строки 278–287

```
280 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName, EFindObjectFlags::ExactClass);
281 Если (EnumPtr)
283   Объявляет — FString DisplayName = EnumPtr->GetDisplayNameTextByValue(EnumValue).ToString();
284   Возвращает DisplayName
286 Возвращает FString()
```

<a id="sym-819421"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateWidthEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 289 · function

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::OnGenerateWidthEnumMenu()
```

AST · строки 289–312

```
291 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
293 Объявляет — TArray<FString> ResolutionEnumItems;
294 Объявляет — UEnum* Resolution = StaticEnum<EResolution>();
295 Вызывает GenerateStringsFromEnum(ResolutionEnumItems, Resolution->GetPathName())
297 Цикл — for (int i = 0; i < ResolutionEnumItems.Num(); i++)
299   Объявляет — auto Item = ResolutionEnumItems[i];
300   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinTextureDescriptorWidget::HandleWidthChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedWidthIndex == i; }) ))
311 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819422"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateWidthEnumMenu::__anonc84c907f0302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 307 · function

```
STG_GraphPinTextureDescriptorWidget::OnGenerateWidthEnumMenu::__anonc84c907f0302()
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — [this, i]
307 Возвращает SelectedWidthIndex == i
```

<a id="sym-819423"></a>

## STG_GraphPinTextureDescriptorWidget::HandleWidthChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 314 · function

```
void STG_GraphPinTextureDescriptorWidget::HandleWidthChanged(FString Name,int Index)
```

AST · строки 314–323

```
316 Объявляет — auto Settings = GetSettings();
317 Записывает в Settings.Width значение (EResolution)GetValueFromIndex<int>(StaticEnum<EResolution>()->GetPathName(), Index)
319 Вызывает OnTextureDescriptorChanged.ExecuteIfBound(Settings)
321 Записывает в SelectedWidthIndex значение Index
322 Записывает в SelectedWidthName значение Name
```

<a id="sym-819424"></a>

## STG_GraphPinTextureDescriptorWidget::HandleWidthText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 325 · function

```
FText STG_GraphPinTextureDescriptorWidget::HandleWidthText() const
```

AST · строки 325–328

```
327 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<EResolution>()->GetPathName(), (int)GetSettings().Width))
```

<a id="sym-819425"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateHeightEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 330 · function

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::OnGenerateHeightEnumMenu()
```

AST · строки 330–352

```
332 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
334 Объявляет — TArray<FString> ResolutionEnumItems;
335 Вызывает GenerateStringsFromEnum(ResolutionEnumItems, StaticEnum<EResolution>()->GetPathName())
337 Цикл — for (int i = 0; i < ResolutionEnumItems.Num(); i++)
339   Объявляет — auto Item = ResolutionEnumItems[i];
340   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinTextureDescriptorWidget::HandleHeightChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedHeightIndex == i; }) ))
351 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819426"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateHeightEnumMenu::__anonc84c907f0402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 347 · function

```
STG_GraphPinTextureDescriptorWidget::OnGenerateHeightEnumMenu::__anonc84c907f0402()
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — [this, i]
347 Возвращает SelectedHeightIndex == i
```

<a id="sym-819427"></a>

## STG_GraphPinTextureDescriptorWidget::HandleHeightChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 354 · function

```
void STG_GraphPinTextureDescriptorWidget::HandleHeightChanged(FString Name,int Index)
```

AST · строки 354–361

```
356 Объявляет — auto Settings = GetSettings();
357 Записывает в Settings.Height значение (EResolution)GetValueFromIndex<int>(StaticEnum<EResolution>()->GetPathName(), Index)
358 Вызывает OnTextureDescriptorChanged.ExecuteIfBound(Settings)
360 Записывает в SelectedHeightIndex значение Index
```

<a id="sym-819428"></a>

## STG_GraphPinTextureDescriptorWidget::HandleHeightText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 363 · function

```
FText STG_GraphPinTextureDescriptorWidget::HandleHeightText() const
```

AST · строки 363–366

```
365 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<EResolution>()->GetPathName(), (int)GetSettings().Height))
```

<a id="sym-819429"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateFormatEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 368 · function

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::OnGenerateFormatEnumMenu()
```

AST · строки 368–390

```
370 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
372 Объявляет — TArray<FString> ResolutionEnumItems;
373 Вызывает GenerateStringsFromEnum(ResolutionEnumItems, StaticEnum<ETG_TextureFormat>()->GetPathName())
375 Цикл — for (int i = 0; i < ResolutionEnumItems.Num(); i++)
377   Объявляет — auto Item = ResolutionEnumItems[i];
378   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_GraphPinTextureDescriptorWidget::HandleFormatChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedFormatIndex == i; }) ))
389 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819430"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateFormatEnumMenu::__anonc84c907f0502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 385 · function

```
STG_GraphPinTextureDescriptorWidget::OnGenerateFormatEnumMenu::__anonc84c907f0502()
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [this, i]
385 Возвращает SelectedFormatIndex == i
```

<a id="sym-819431"></a>

## STG_GraphPinTextureDescriptorWidget::HandleFormatChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 392 · function

```
void STG_GraphPinTextureDescriptorWidget::HandleFormatChanged(FString Name,int Index)
```

AST · строки 392–400

```
394 Объявляет — auto Settings = GetSettings();
395 Записывает в Settings.TextureFormat значение (ETG_TextureFormat)GetValueFromIndex<uint8>(StaticEnum<ETG_TextureFormat>()->GetPathName(), Index)
397 Вызывает OnTextureDescriptorChanged.ExecuteIfBound(Settings)
399 Записывает в SelectedFormatIndex значение Index
```

<a id="sym-819432"></a>

## STG_GraphPinTextureDescriptorWidget::HandleFormatText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 402 · function

```
FText STG_GraphPinTextureDescriptorWidget::HandleFormatText() const
```

AST · строки 402–405

```
404 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<ETG_TextureFormat>()->GetPathName(), (int)GetSettings().TextureFormat))
```

<a id="sym-819433"></a>

## STG_GraphPinTextureDescriptorWidget::PostUndo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 407 · function

```
void STG_GraphPinTextureDescriptorWidget::PostUndo(bool bSuccess)
```

AST · строки 407–409

```
408 Пустое тело функции.
```

<a id="sym-819434"></a>

## STG_GraphPinTextureDescriptorWidget::PostRedo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.cpp, строка 411 · function

```
void STG_GraphPinTextureDescriptorWidget::PostRedo(bool bSuccess)
```

AST · строки 411–413

```
412 Пустое тело функции.
```

<a id="sym-819435"></a>

## STG_GraphPinTextureDescriptorWidget::DECLARE_DELEGATE_RetVal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 24 · prototype

```
STG_GraphPinTextureDescriptorWidget::DECLARE_DELEGATE_RetVal(FText,FGetTextDelegate)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetTextDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-819436"></a>

## STG_GraphPinTextureDescriptorWidget::DECLARE_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 25 · prototype

```
STG_GraphPinTextureDescriptorWidget::DECLARE_DELEGATE_TwoParams(FTextCommitted,const FText &,ETextCommit::Type)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FTextCommitted,const FText &,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-819437"></a>

## STG_GraphPinTextureDescriptorWidget::DECLARE_DELEGATE_RetVal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 26 · prototype

```
STG_GraphPinTextureDescriptorWidget::DECLARE_DELEGATE_RetVal(TSharedRef<SWidget>,FGenerateEnumMenu)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGenerateEnumMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-819438"></a>

## STG_GraphPinTextureDescriptorWidget::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 30 · function

```
STG_GraphPinTextureDescriptorWidget::DECLARE_DELEGATE_OneParam(FOnTextureDescriptorChanged,const FTG_TextureDescriptor &)
```

Границы Ctags · строки 30–36

```
36 Пустое тело функции.
```

<a id="sym-819439"></a>

## STG_GraphPinTextureDescriptorWidget::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 39 · prototype

```
STG_GraphPinTextureDescriptorWidget::SLATE_ARGUMENT(float,DescriptionMaxWidth)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Maximum with of the query description field.
```

<a id="sym-819440"></a>

## STG_GraphPinTextureDescriptorWidget::STG_GraphPinTextureDescriptorWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 50 · prototype

```
STG_GraphPinTextureDescriptorWidget::STG_GraphPinTextureDescriptorWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819406)

<a id="sym-819441"></a>

## STG_GraphPinTextureDescriptorWidget::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 53 · prototype

```
void STG_GraphPinTextureDescriptorWidget::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0820.md#sym-819408)

<a id="sym-819442"></a>

## STG_GraphPinTextureDescriptorWidget::AddEnumComobox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 54 · prototype

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::AddEnumComobox(FText Label,FGetTextDelegate GetText,FGenerateEnumMenu OnGenerateEnumMenu)
```

[Разбор связанной реализации](symbols-0820.md#sym-819411)

<a id="sym-819443"></a>

## STG_GraphPinTextureDescriptorWidget::AddSRGBWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 55 · prototype

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::AddSRGBWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819413)

<a id="sym-819444"></a>

## STG_GraphPinTextureDescriptorWidget::GetSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 56 · prototype

```
FTG_TextureDescriptor STG_GraphPinTextureDescriptorWidget::GetSettings() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819416)

<a id="sym-819445"></a>

## STG_GraphPinTextureDescriptorWidget::GenerateStringsFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 57 · prototype

```
void STG_GraphPinTextureDescriptorWidget::GenerateStringsFromEnum(TArray<FString> & OutEnumNames,const FString & EnumPathName)
```

[Разбор связанной реализации](symbols-0820.md#sym-819417)

<a id="sym-819446"></a>

## STG_GraphPinTextureDescriptorWidget::GenerateValuesFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 60 · prototype

```
void STG_GraphPinTextureDescriptorWidget::GenerateValuesFromEnum(TArray<T> & OutEnumValues,const FString & EnumPathName) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819418)

<a id="sym-819447"></a>

## STG_GraphPinTextureDescriptorWidget::GetValueFromIndex

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 63 · prototype

```
int STG_GraphPinTextureDescriptorWidget::GetValueFromIndex(const FString & EnumPathName,int Index) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819419)

<a id="sym-819448"></a>

## STG_GraphPinTextureDescriptorWidget::GetEnumValueDisplayName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 64 · prototype

```
FString STG_GraphPinTextureDescriptorWidget::GetEnumValueDisplayName(const FString & EnumPathName,int EnumValue) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819420)

<a id="sym-819449"></a>

## STG_GraphPinTextureDescriptorWidget::ShowParameters

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 65 · prototype

```
EVisibility STG_GraphPinTextureDescriptorWidget::ShowParameters() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819410)

<a id="sym-819450"></a>

## STG_GraphPinTextureDescriptorWidget::ShowPinLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 66 · prototype

```
EVisibility STG_GraphPinTextureDescriptorWidget::ShowPinLabel() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819409)

<a id="sym-819451"></a>

## STG_GraphPinTextureDescriptorWidget::PostUndo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 70 · prototype

```
void STG_GraphPinTextureDescriptorWidget::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0820.md#sym-819433)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-819452"></a>

## STG_GraphPinTextureDescriptorWidget::PostRedo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 71 · prototype

```
void STG_GraphPinTextureDescriptorWidget::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0820.md#sym-819434)

<a id="sym-819453"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateWidthEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 94 · prototype

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::OnGenerateWidthEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819421)

<a id="sym-819454"></a>

## STG_GraphPinTextureDescriptorWidget::HandleWidthChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 95 · prototype

```
void STG_GraphPinTextureDescriptorWidget::HandleWidthChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819423)

<a id="sym-819455"></a>

## STG_GraphPinTextureDescriptorWidget::HandleWidthText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 96 · prototype

```
FText STG_GraphPinTextureDescriptorWidget::HandleWidthText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819424)

<a id="sym-819456"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateHeightEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 98 · prototype

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::OnGenerateHeightEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819425)

<a id="sym-819457"></a>

## STG_GraphPinTextureDescriptorWidget::HandleHeightChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 99 · prototype

```
void STG_GraphPinTextureDescriptorWidget::HandleHeightChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819427)

<a id="sym-819458"></a>

## STG_GraphPinTextureDescriptorWidget::HandleHeightText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 100 · prototype

```
FText STG_GraphPinTextureDescriptorWidget::HandleHeightText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819428)

<a id="sym-819459"></a>

## STG_GraphPinTextureDescriptorWidget::OnGenerateFormatEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 102 · prototype

```
TSharedRef<SWidget> STG_GraphPinTextureDescriptorWidget::OnGenerateFormatEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819429)

<a id="sym-819460"></a>

## STG_GraphPinTextureDescriptorWidget::HandleFormatChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 103 · prototype

```
void STG_GraphPinTextureDescriptorWidget::HandleFormatChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819431)

<a id="sym-819461"></a>

## STG_GraphPinTextureDescriptorWidget::HandleFormatText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 104 · prototype

```
FText STG_GraphPinTextureDescriptorWidget::HandleFormatText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819432)

<a id="sym-819462"></a>

## STG_GraphPinTextureDescriptorWidget::HandleSRGBIsChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 106 · prototype

```
ECheckBoxState STG_GraphPinTextureDescriptorWidget::HandleSRGBIsChecked() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819414)

<a id="sym-819463"></a>

## STG_GraphPinTextureDescriptorWidget::HandleSRGBExecute

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_GraphPinTextureDescriptorWidget.h, строка 107 · prototype

```
void STG_GraphPinTextureDescriptorWidget::HandleSRGBExecute(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0820.md#sym-819415)

<a id="sym-819464"></a>

## STG_TextureDescriptor::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 26 · function

```
void STG_TextureDescriptor::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 26–92

```
28 Вызывает OnGenerateWidthMenu.BindRaw(this, &STG_TextureDescriptor::OnGenerateWidthEnumMenu)
29 Вызывает GetWidthDelegate.BindRaw(this, &STG_TextureDescriptor::HandleWidthText)
30 Вызывает OnGenerateHeightMenu.BindRaw(this, &STG_TextureDescriptor::OnGenerateHeightEnumMenu)
31 Вызывает GetHeightDelegate.BindRaw(this, &STG_TextureDescriptor::HandleHeightText)
32 Вызывает OnGenerateFormatMenu.BindRaw(this, &STG_TextureDescriptor::OnGenerateFormatEnumMenu)
33 Вызывает GetFormatDelegate.BindRaw(this, &STG_TextureDescriptor::HandleFormatText)
35 Записывает в GraphPinObj значение InGraphPinObj
36 Записывает в OnTextureDescriptorChanged значение InArgs._OnTextureDescriptorChanged
38 Объявляет — TSharedPtr<SVerticalBox> VerticalBox = SNew(SVerticalBox);
41 Объявляет — float UniformPadding = 5;
42 Объявляет — float SeperatorMargin = 0;
44 Операция — VerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0, 3) [ SNew(STextBlock) .Text(FText::FromString("Output Settings")) .TextStyle(FAppStyle::Get(), TEXT("Graph.Node.PinName")) ]
55 Операция — VerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(2) ]
64 Операция — VerticalBox->AddSlot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputWidth", "Width"), GetWidthDelegate, OnGenerateWidthMenu) ]
70 Вызывает AddVerticalSeperation(VerticalBox, SeperatorMargin)
72 Операция — VerticalBox->AddSlot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputHeight", "Height"), GetHeightDelegate, OnGenerateHeightMenu) ]
78 Вызывает AddVerticalSeperation(VerticalBox, SeperatorMargin)
80 Операция — VerticalBox->AddSlot() .Padding(UniformPadding) [ AddEnumComobox(LOCTEXT("OutputFormat", "TextureFormat"), GetFormatDelegate, OnGenerateFormatMenu) ]
86 Вызывает AddVerticalSeperation(VerticalBox, SeperatorMargin)
88 Операция — ChildSlot [ VerticalBox.ToSharedRef() ]
```

<a id="sym-819465"></a>

## STG_TextureDescriptor::AddVerticalSeperation

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 94 · function

```
void STG_TextureDescriptor::AddVerticalSeperation(TSharedPtr<SVerticalBox> VBox,FMargin Padding)
```

AST · строки 94–104

```
96 Операция — VBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SSeparator) .Thickness(2) ]
```

<a id="sym-819466"></a>

## STG_TextureDescriptor::AddEditBox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 106 · function

```
TSharedRef<SWidget> STG_TextureDescriptor::AddEditBox(FText Label,FGetTextDelegate GetText,FTextCommitted OnTextCommitted)
```

AST · строки 106–138

```
108 Возвращает SNew(SBox) .MinDesiredWidth(100) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Text(Label) .TextStyle(FAppStyle::Get(), TEXT("Graph.Node.PinName")) ] + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(250) [ SNew(SEditableTextBox) .Text_Lambda([GetText]() { return GetText.Execute(); }) .SelectAllTextWhenFocused(true) .SelectAllTextOnCommit(true) .OnTextCommitted_Lambda([OnTextCommitted](const FText& InText, ETextCommit::Type InCommitType) { OnTextCommitted.ExecuteIfBound(InText, InCommitType); }) ] ]
```

<a id="sym-819467"></a>

## STG_TextureDescriptor::AddEditBox::__anon0eab6bc20102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 130 · function

```
STG_TextureDescriptor::AddEditBox::__anon0eab6bc20102()
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — [GetText]
130 Возвращает GetText.Execute()
```

<a id="sym-819468"></a>

## STG_TextureDescriptor::AddEditBox::__anon0eab6bc20202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 133 · function

```
STG_TextureDescriptor::AddEditBox::__anon0eab6bc20202(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 133–135

```
133 Захват лямбды — [OnTextCommitted]
134 Вызывает OnTextCommitted.ExecuteIfBound(InText, InCommitType)
```

<a id="sym-819469"></a>

## STG_TextureDescriptor::AddEnumComobox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 140 · function

```
TSharedRef<SWidget> STG_TextureDescriptor::AddEnumComobox(FText Label,FGetTextDelegate GetText,FGenerateEnumMenu OnGenerateEnumMenu)
```

AST · строки 140–170

```
142 Возвращает SNew(SBox) .MinDesiredWidth(100) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.0) .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Text(Label) .TextStyle(FAppStyle::Get(), TEXT("Graph.Node.PinName")) ] + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(250) [ SNew(SComboButton) .OnGetMenuContent(OnGenerateEnumMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([GetText]() { return GetText.Execute(); }) ] ] ]
```

<a id="sym-819470"></a>

## STG_TextureDescriptor::AddEnumComobox::__anon0eab6bc20302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 166 · function

```
STG_TextureDescriptor::AddEnumComobox::__anon0eab6bc20302()
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [GetText]
166 Возвращает GetText.Execute()
```

<a id="sym-819471"></a>

## STG_TextureDescriptor::GetTextureDescriptor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 172 · function

```
FTG_TextureDescriptor STG_TextureDescriptor::GetTextureDescriptor() const
```

AST · строки 172–181

```
174 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GraphPinObj->GetSchema());
175 Объявляет — UTG_Pin* TGPin = Schema->GetTGPinFromEdPin(GraphPinObj);
176 Вызывает check(TGPin->GetArgument().IsTexture())
177 Объявляет — FTG_Texture OutTexture;
178 Вызывает TGPin->GetValue(OutTexture)
180 Возвращает OutTexture.Descriptor
```

<a id="sym-819472"></a>

## STG_TextureDescriptor::SetValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 183 · function

```
void STG_TextureDescriptor::SetValue(FTG_TextureDescriptor Descriptor)
```

AST · строки 183–195

```
185 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("STG_TextureDescriptor", "SetValue", "Output Settings Pin Changed"));
187 Объявляет — const UTG_EdGraphSchema* Schema = Cast<const UTG_EdGraphSchema>(GraphPinObj->GetSchema());
188 Объявляет — UTG_Pin* TGPin = Schema->GetTGPinFromEdPin(GraphPinObj);
189 Вызывает check(TGPin->GetArgument().IsTexture())
190 Вызывает TGPin->Modify()
192 Вызывает TGPin->SetValue(Descriptor)
194 Вызывает Schema->TrySetDefaultObject(*GraphPinObj, TGPin)
```

<a id="sym-819473"></a>

## STG_TextureDescriptor::GenerateStringsFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 197 · function

```
void STG_TextureDescriptor::GenerateStringsFromEnum(TArray<FString> & OutEnumNames,const FString & EnumPathName)
```

AST · строки 197–213

```
199 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName);
200 Если (EnumPtr)
202   Цикл — for (int32 i = 0; i < EnumPtr->NumEnums() - 1; ++i)
204     Если (!EnumPtr->HasMetaData(TEXT("Hidden"), i))
206       Объявляет — FString DisplayName = EnumPtr->GetDisplayNameTextByIndex(i).ToString();
207       Объявляет — uint8 EnumValue = EnumPtr->GetValueByIndex(i);
208       Вызывает UE_LOGF(LogTemp, Warning, "Enum Value: %d, Display Name: %ls", EnumValue, *DisplayName)
209       Вызывает OutEnumNames.Add(DisplayName)
```

<a id="sym-819474"></a>

## STG_TextureDescriptor::GetValueFromIndex

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 215 · function

```
int STG_TextureDescriptor::GetValueFromIndex(const FString & EnumPathName,int Index) const
```

AST · строки 215–224

```
217 Объявляет — int Value = 0;
218 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName);
219 Если (EnumPtr)
221   Записывает в Value значение EnumPtr->GetValueByIndex(Index)
223 Возвращает Value
```

<a id="sym-819475"></a>

## STG_TextureDescriptor::GetEnumValueDisplayName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 226 · function

```
FString STG_TextureDescriptor::GetEnumValueDisplayName(const FString & EnumPathName,int EnumValue) const
```

AST · строки 226–235

```
228 Объявляет — UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPathName, EFindObjectFlags::ExactClass);
229 Если (EnumPtr)
231   Объявляет — FString DisplayName = EnumPtr->GetDisplayNameTextByValue(EnumValue).ToString();
232   Возвращает DisplayName
234 Возвращает FString()
```

<a id="sym-819476"></a>

## STG_TextureDescriptor::OnGenerateWidthEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 237 · function

```
TSharedRef<SWidget> STG_TextureDescriptor::OnGenerateWidthEnumMenu()
```

AST · строки 237–260

```
239 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
241 Объявляет — TArray<FString> ResolutionEnumItems;
242 Объявляет — UEnum* Resolution = StaticEnum<EResolution>();
243 Вызывает GenerateStringsFromEnum(ResolutionEnumItems, Resolution->GetPathName())
245 Цикл — for (int i =0;i< ResolutionEnumItems.Num();i++)
247   Объявляет — auto Item = ResolutionEnumItems[i];
248   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_TextureDescriptor::HandleWidthChanged, Item , i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedWidthIndex == i; }) ))
259 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819477"></a>

## STG_TextureDescriptor::OnGenerateWidthEnumMenu::__anon0eab6bc20402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 255 · function

```
STG_TextureDescriptor::OnGenerateWidthEnumMenu::__anon0eab6bc20402()
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [this, i]
255 Возвращает SelectedWidthIndex == i
```

<a id="sym-819478"></a>

## STG_TextureDescriptor::HandleWidthChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 262 · function

```
void STG_TextureDescriptor::HandleWidthChanged(FString Name,int Index)
```

AST · строки 262–272

```
264 Объявляет — auto TextureDescriptor = GetTextureDescriptor();
265 Записывает в TextureDescriptor.Width значение (EResolution)GetValueFromIndex(StaticEnum<EResolution>()->GetPathName(), Index)
267 Вызывает SetValue(TextureDescriptor)
268 Вызывает OnTextureDescriptorChanged.ExecuteIfBound(TextureDescriptor)
270 Записывает в SelectedWidthIndex значение Index
271 Записывает в SelectedWidthName значение Name
```

<a id="sym-819479"></a>

## STG_TextureDescriptor::HandleWidthText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 274 · function

```
FText STG_TextureDescriptor::HandleWidthText() const
```

AST · строки 274–277

```
276 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<EResolution>()->GetPathName(), (int)GetTextureDescriptor().Width))
```

<a id="sym-819480"></a>

## STG_TextureDescriptor::OnGenerateHeightEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 279 · function

```
TSharedRef<SWidget> STG_TextureDescriptor::OnGenerateHeightEnumMenu()
```

AST · строки 279–301

```
281 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
283 Объявляет — TArray<FString> ResolutionEnumItems;
284 Вызывает GenerateStringsFromEnum(ResolutionEnumItems, StaticEnum<EResolution>()->GetPathName())
286 Цикл — for (int i = 0; i < ResolutionEnumItems.Num(); i++)
288   Объявляет — auto Item = ResolutionEnumItems[i];
289   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_TextureDescriptor::HandleHeightChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedHeightIndex == i; }) ))
300 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819481"></a>

## STG_TextureDescriptor::OnGenerateHeightEnumMenu::__anon0eab6bc20502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 296 · function

```
STG_TextureDescriptor::OnGenerateHeightEnumMenu::__anon0eab6bc20502()
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — [this, i]
296 Возвращает SelectedHeightIndex == i
```

<a id="sym-819482"></a>

## STG_TextureDescriptor::HandleHeightChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 303 · function

```
void STG_TextureDescriptor::HandleHeightChanged(FString Name,int Index)
```

AST · строки 303–312

```
305 Объявляет — auto TextureDescriptor = GetTextureDescriptor();
306 Записывает в TextureDescriptor.Height значение (EResolution)GetValueFromIndex(StaticEnum<EResolution>()->GetPathName(), Index)
308 Вызывает SetValue(TextureDescriptor)
309 Вызывает OnTextureDescriptorChanged.ExecuteIfBound(TextureDescriptor)
311 Записывает в SelectedHeightIndex значение Index
```

<a id="sym-819483"></a>

## STG_TextureDescriptor::HandleHeightText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 314 · function

```
FText STG_TextureDescriptor::HandleHeightText() const
```

AST · строки 314–317

```
316 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<EResolution>()->GetPathName(), (int)GetTextureDescriptor().Height))
```

<a id="sym-819484"></a>

## STG_TextureDescriptor::OnGenerateFormatEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 319 · function

```
TSharedRef<SWidget> STG_TextureDescriptor::OnGenerateFormatEnumMenu()
```

AST · строки 319–341

```
321 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
323 Объявляет — TArray<FString> TGTextureFormatEnumItems;
324 Вызывает GenerateStringsFromEnum(TGTextureFormatEnumItems, StaticEnum<ETG_TextureFormat>()->GetPathName())
326 Цикл — for (int i = 0; i < TGTextureFormatEnumItems.Num(); i++)
328   Объявляет — auto Item = TGTextureFormatEnumItems[i];
329   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Item), FText::FromString(Item), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_TextureDescriptor::HandleFormatChanged, Item, i), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, i]() {return SelectedFormatIndex == i; }) ))
340 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819485"></a>

## STG_TextureDescriptor::OnGenerateFormatEnumMenu::__anon0eab6bc20602

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 336 · function

```
STG_TextureDescriptor::OnGenerateFormatEnumMenu::__anon0eab6bc20602()
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [this, i]
336 Возвращает SelectedFormatIndex == i
```

<a id="sym-819486"></a>

## STG_TextureDescriptor::HandleFormatChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 343 · function

```
void STG_TextureDescriptor::HandleFormatChanged(FString Name,int Index)
```

AST · строки 343–352

```
345 Объявляет — auto TextureDescriptor = GetTextureDescriptor();
346 Записывает в TextureDescriptor.TextureFormat значение (ETG_TextureFormat)GetValueFromIndex(StaticEnum<ETG_TextureFormat>()->GetPathName(), Index)
348 Вызывает SetValue(TextureDescriptor)
349 Вызывает OnTextureDescriptorChanged.ExecuteIfBound(TextureDescriptor)
351 Записывает в SelectedFormatIndex значение Index
```

<a id="sym-819487"></a>

## STG_TextureDescriptor::HandleFormatText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 354 · function

```
FText STG_TextureDescriptor::HandleFormatText() const
```

AST · строки 354–357

```
356 Возвращает FText::FromString(GetEnumValueDisplayName(StaticEnum<ETG_TextureFormat>()->GetPathName(), (int)GetTextureDescriptor().TextureFormat))
```

<a id="sym-819488"></a>

## STG_TextureDescriptor::PostUndo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 359 · function

```
void STG_TextureDescriptor::PostUndo(bool bSuccess)
```

AST · строки 359–362

```
360 Пустое тело функции.
```

<a id="sym-819489"></a>

## STG_TextureDescriptor::PostRedo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.cpp, строка 364 · function

```
void STG_TextureDescriptor::PostRedo(bool bSuccess)
```

AST · строки 364–367

```
365 Пустое тело функции.
```

<a id="sym-819490"></a>

## STG_TextureDescriptor::DECLARE_DELEGATE_RetVal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 22 · prototype

```
STG_TextureDescriptor::DECLARE_DELEGATE_RetVal(FText,FGetTextDelegate)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetTextDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-819491"></a>

## STG_TextureDescriptor::DECLARE_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 23 · prototype

```
STG_TextureDescriptor::DECLARE_DELEGATE_TwoParams(FTextCommitted,const FText &,ETextCommit::Type)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FTextCommitted,const FText &,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-819492"></a>

## STG_TextureDescriptor::DECLARE_DELEGATE_RetVal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 24 · prototype

```
STG_TextureDescriptor::DECLARE_DELEGATE_RetVal(TSharedRef<SWidget>,FGenerateEnumMenu)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGenerateEnumMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-819493"></a>

## STG_TextureDescriptor::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 28 · function

```
STG_TextureDescriptor::DECLARE_DELEGATE_OneParam(FOnTextureDescriptorChanged,const FTG_TextureDescriptor &)
```

Границы Ctags · строки 28–35

```
35 Пустое тело функции.
```

<a id="sym-819494"></a>

## STG_TextureDescriptor::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 38 · prototype

```
STG_TextureDescriptor::SLATE_ARGUMENT(float,DescriptionMaxWidth)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Maximum with of the query description field.
```

<a id="sym-819495"></a>

## STG_TextureDescriptor::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 49 · prototype

```
void STG_TextureDescriptor::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0820.md#sym-819464)

<a id="sym-819496"></a>

## STG_TextureDescriptor::AddEditBox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 50 · prototype

```
TSharedRef<SWidget> STG_TextureDescriptor::AddEditBox(FText Label,FGetTextDelegate GetText,FTextCommitted OnTextCommitted)
```

[Разбор связанной реализации](symbols-0820.md#sym-819466)

<a id="sym-819497"></a>

## STG_TextureDescriptor::AddEnumComobox

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 51 · prototype

```
TSharedRef<SWidget> STG_TextureDescriptor::AddEnumComobox(FText Label,FGetTextDelegate GetText,FGenerateEnumMenu OnGenerateEnumMenu)
```

[Разбор связанной реализации](symbols-0820.md#sym-819469)

<a id="sym-819498"></a>

## STG_TextureDescriptor::GetTextureDescriptor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 52 · prototype

```
FTG_TextureDescriptor STG_TextureDescriptor::GetTextureDescriptor() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819471)

<a id="sym-819499"></a>

## STG_TextureDescriptor::SetValue

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 53 · prototype

```
void STG_TextureDescriptor::SetValue(FTG_TextureDescriptor Settings)
```

[Разбор связанной реализации](symbols-0820.md#sym-819472)

<a id="sym-819500"></a>

## STG_TextureDescriptor::GenerateStringsFromEnum

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 54 · prototype

```
void STG_TextureDescriptor::GenerateStringsFromEnum(TArray<FString> & OutEnumNames,const FString & EnumPathName)
```

[Разбор связанной реализации](symbols-0820.md#sym-819473)

<a id="sym-819501"></a>

## STG_TextureDescriptor::GetValueFromIndex

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 55 · prototype

```
int STG_TextureDescriptor::GetValueFromIndex(const FString & EnumPathName,int Index) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819474)

<a id="sym-819502"></a>

## STG_TextureDescriptor::GetEnumValueDisplayName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 56 · prototype

```
FString STG_TextureDescriptor::GetEnumValueDisplayName(const FString & EnumPathName,int EnumValue) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819475)

<a id="sym-819503"></a>

## STG_TextureDescriptor::PostUndo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 60 · prototype

```
void STG_TextureDescriptor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0820.md#sym-819488)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-819504"></a>

## STG_TextureDescriptor::PostRedo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 61 · prototype

```
void STG_TextureDescriptor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0820.md#sym-819489)

<a id="sym-819505"></a>

## STG_TextureDescriptor::OnGenerateWidthEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 84 · prototype

```
TSharedRef<SWidget> STG_TextureDescriptor::OnGenerateWidthEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819476)

<a id="sym-819506"></a>

## STG_TextureDescriptor::HandleWidthChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 85 · prototype

```
void STG_TextureDescriptor::HandleWidthChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819478)

<a id="sym-819507"></a>

## STG_TextureDescriptor::HandleWidthText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 86 · prototype

```
FText STG_TextureDescriptor::HandleWidthText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819479)

<a id="sym-819508"></a>

## STG_TextureDescriptor::OnGenerateHeightEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 88 · prototype

```
TSharedRef<SWidget> STG_TextureDescriptor::OnGenerateHeightEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819480)

<a id="sym-819509"></a>

## STG_TextureDescriptor::HandleHeightChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 89 · prototype

```
void STG_TextureDescriptor::HandleHeightChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819482)

<a id="sym-819510"></a>

## STG_TextureDescriptor::HandleHeightText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 90 · prototype

```
FText STG_TextureDescriptor::HandleHeightText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819483)

<a id="sym-819511"></a>

## STG_TextureDescriptor::OnGenerateFormatEnumMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 92 · prototype

```
TSharedRef<SWidget> STG_TextureDescriptor::OnGenerateFormatEnumMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819484)

<a id="sym-819512"></a>

## STG_TextureDescriptor::HandleFormatChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 93 · prototype

```
void STG_TextureDescriptor::HandleFormatChanged(FString OuputName,int Index)
```

[Разбор связанной реализации](symbols-0820.md#sym-819486)

<a id="sym-819513"></a>

## STG_TextureDescriptor::HandleFormatText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 94 · prototype

```
FText STG_TextureDescriptor::HandleFormatText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819487)

<a id="sym-819514"></a>

## STG_TextureDescriptor::AddVerticalSeperation

Plugins/TextureGraph/Source/TextureGraphEditor/Private/Pins/STG_TextureDescriptor.h, строка 96 · prototype

```
void STG_TextureDescriptor::AddVerticalSeperation(TSharedPtr<SVerticalBox> VBox,FMargin Padding)
```

[Разбор связанной реализации](symbols-0820.md#sym-819465)

<a id="sym-819515"></a>

## SBlobTile::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.cpp, строка 19 · function

```
void SBlobTile::Construct(const FArguments & InArgs)
```

AST · строки 19–99

```
21 Объявляет — bool withToolTip = InArgs._withToolTip;
22 Объявляет — bool withDescription = InArgs._withDescription;
23 Вызывает SetPadding(InArgs._padding)
24 Вызывает SetBorderBackgroundColor(InArgs._borderColor)
26 Объявляет — uint32_t SIMAGE_WIDTH = 512;
27 Объявляет — uint32_t SIMAGE_HEIGHT = 512;
29 Записывает в ImageWidth значение SIMAGE_WIDTH
30 Записывает в ImageHeight значение SIMAGE_HEIGHT
33 Объявляет — BlobPtr Blob = InArgs._blob;
34 Объявляет — auto Padding = InArgs._padding;
35 Объявляет — bool bShowChecker = Blob == nullptr;
37 Вызывает MakeWidgetMaterial(bShowChecker)
40 Объявляет — TSharedPtr<SOverlay> overlay;
41 Операция — ChildSlot [ SAssignNew(overlay, SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(Brush.Get()) ] ]
52 Если (!Blob)
53   Завершает вызов без значения
55 Объявляет — DeviceBufferPtr Buffer = Blob->GetBufferRef().GetPtr();
58 Если (!Buffer)
59   Завершает вызов без значения
61 Объявляет — bool blobContentInBrush = false;
63 Записывает в ImageWidth значение std::min(Blob->GetWidth(), SIMAGE_WIDTH)
64 Записывает в ImageHeight значение std::min(Blob->GetHeight(), SIMAGE_HEIGHT)
66 Объявляет — auto DynamicBrush = StaticCastSharedPtr<FSlateDynamicImageBrush>(Brush);
67 Вызывает DynamicBrush->SetImageSize(FVector2D(ImageWidth, ImageHeight))
69 Вызывает SetPercentageBorderSize(Padding)
71 Объявляет — auto FXBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Buffer);
75 Если (FXBuffer)
80   Если (!FXBuffer->IsNull())
82     Объявляет — auto Tex = FXBuffer->GetTexture();
83     Вызывает check(Tex)
84     Вызывает Tex->SetFilter(TextureFilter::TF_Nearest)
85     Объявляет — UTexture* BlobTexture = Tex->GetTexture();
86     Вызывает CreateWidgetBrush(BlobTexture)
88   Иначе
90     Вызывает UE_LOGF(LogTemp, Warning, "Buffer is not an FXBuffer")
93 Иначе
95   Вызывает UE_LOGF(LogTemp, Warning, "BlobTexture failed to find the buffer ?")
```

<a id="sym-819516"></a>

## SBlobTile::CreateWidgetBrush

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.cpp, строка 101 · function

```
void SBlobTile::CreateWidgetBrush(UTexture * blobTexture)
```

AST · строки 101–106

```
103 Если (blobTexture && Brush && BrushMaterial)
104   Вызывает BrushMaterial->SetTextureParameterValue("BlobTex", blobTexture)
```

<a id="sym-819517"></a>

## SBlobTile::MakeWidgetMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.cpp, строка 108 · function

```
void SBlobTile::MakeWidgetMaterial(bool bShowChecker)
```

AST · строки 108–133

```
110 Записывает в Brush значение MakeShareable( new FSlateDynamicImageBrush( (UTexture2D*) nullptr, FVector2D(ImageWidth, ImageHeight), //desiredSize, FName(ImageName), FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), ESlateBrushTileType::NoTile, ESlateBrushImageType::Linear ) )
122 Если (bShowChecker)
124   Объявляет — UMaterial* material = LoadObject<UMaterial>(nullptr, TEXT("/TextureGraph/UI/Materials/CheckerPattern"));
125   Записывает в BrushMaterial значение (UMaterialInstanceDynamic::Create(material, nullptr))
127 Иначе
129   Объявляет — UMaterial* material = LoadObject<UMaterial>(nullptr, TEXT("/TextureGraph/UI/Materials/RHSView"));
130   Записывает в BrushMaterial значение (UMaterialInstanceDynamic::Create(material, nullptr))
132 Вызывает Brush->SetResourceObject(BrushMaterial)
```

<a id="sym-819518"></a>

## SBlobTile::SetPercentageBorderSize

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.cpp, строка 135 · function

```
void SBlobTile::SetPercentageBorderSize(FMargin margin)
```

AST · строки 135–141

```
137 Объявляет — const float Left = ImageWidth * (margin.Left / 100.0f);
138 Объявляет — const float Top = ImageHeight * (margin.Top / 100.0f);
139 Объявляет — float Margin = FMath::Min(Left, Top);
140 Вызывает SetPadding(FMargin(Margin))
```

<a id="sym-819519"></a>

## SBlobTile::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.h, строка 14 · function

```
SBlobTile::SLATE_BEGIN_ARGS(SBlobTile)
```

AST · строки 14–19

```
14 Инициализирует — : _withToolTip(false), _withDescription(false), _padding(FMargin(0,0,0,0)), _borderColor(FLinearColor(1.0f, 0.0f, 0.0f, 1.0f)), _blob(nullptr)
19 Пустое тело функции.
```

<a id="sym-819520"></a>

## SBlobTile::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.h, строка 20 · prototype

```
SBlobTile::SLATE_ARGUMENT(bool,withToolTip)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-819521"></a>

## SBlobTile::CreateWidgetBrush

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.h, строка 29 · prototype

```
void SBlobTile::CreateWidgetBrush(UTexture * BlobTexture)
```

[Разбор связанной реализации](symbols-0820.md#sym-819516)

<a id="sym-819522"></a>

## SBlobTile::MakeWidgetMaterial

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.h, строка 30 · prototype

```
void SBlobTile::MakeWidgetMaterial(bool bShowChecker)
```

[Разбор связанной реализации](symbols-0820.md#sym-819517)

<a id="sym-819523"></a>

## SBlobTile::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.h, строка 32 · function

```
void SBlobTile::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами BrushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Collector.AddReferencedObject(BrushMaterial)
```

<a id="sym-819524"></a>

## SBlobTile::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.h, строка 37 · function

```
FString SBlobTile::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SBlobTile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TEXT("SBlobTile")
```

<a id="sym-819525"></a>

## SBlobTile::SetPercentageBorderSize

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTile.h, строка 44 · prototype

```
void SBlobTile::SetPercentageBorderSize(FMargin margin)
```

[Разбор связанной реализации](symbols-0820.md#sym-819518)

<a id="sym-819526"></a>

## SBlobTileView::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.cpp, строка 19 · function

```
void SBlobTileView::Construct(const FArguments & InArgs)
```

AST · строки 19–80

```
21 Объявляет — BlobPtr Blob = InArgs._blob;
23 Записывает в _brush значение MakeShareable(new FSlateColorBrush(FLinearColor(1, 1, 1, 1)))
24 Записывает в _brush->ImageSize значение FVector2D(100.0f, 100.0f)
25 Записывает в _brush->DrawAs значение ESlateBrushDrawType::Image
27 Объявляет — TSharedPtr<SUniformGridPanel> GridPanel;
28 Объявляет — TSharedPtr<SOverlay> OverLaySlot;
30 Операция — ChildSlot [ SAssignNew(OverLaySlot, SOverlay) + SOverlay::Slot() [ SAssignNew(GridPanel, SUniformGridPanel) ] ]
39 Если (Blob == nullptr)
42   Операция — GridPanel->AddSlot(0, 0) [ SNew(SBlobTile) ]
46   Завершает вызов без значения
49 Если (Blob->IsTiled())
51   Если (!InArgs._finalized)
53     Вызывает Blob->OnFinalise().then([this, InArgs, Blob, GridPanel]() { // OnFinalise can sometimes occur after the editor is closed and thus can potentially // deallocate all corresponding slate objects if (DoesSharedInstanceExist()) { InArgs._OnFinalizeBlob.ExecuteIfBound(); CreateTiles(Blob, GridPanel, InArgs._padding); } })
64   Иначе
66     Вызывает CreateTiles(Blob, GridPanel, InArgs._padding)
70 Иначе
72   Операция — GridPanel->AddSlot(0, 0) [ SNew(SBlobTile) .blob(Blob) .padding(FMargin(0)) ]
```

<a id="sym-819527"></a>

## SBlobTileView::Construct::__anon6e2424d70102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.cpp, строка 54 · function

```
SBlobTileView::Construct::__anon6e2424d70102()
```

Лямбда AST · строки 54–62

```
53 Захват лямбды — [this, InArgs, Blob, GridPanel]
57 Если (DoesSharedInstanceExist())
59   Вызывает InArgs._OnFinalizeBlob.ExecuteIfBound()
60   Вызывает CreateTiles(Blob, GridPanel, InArgs._padding)
```

<a id="sym-819528"></a>

## SBlobTileView::CreateTiles

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.cpp, строка 82 · function

```
void SBlobTileView::CreateTiles(BlobPtr Blob,TSharedPtr<SUniformGridPanel> GridPanel,FMargin Padding)
```

AST · строки 82–109

```
84 Объявляет — TiledBlobPtr tiledBlob = std::static_pointer_cast<TiledBlob>(Blob);
86 Цикл — for (int i = 0; i < tiledBlob->Rows(); i++)
88   Цикл — for (int j = 0; j < tiledBlob->Cols(); j++)
90     Операция — GridPanel->AddSlot(i, j) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(_brush.Get()) ] + SOverlay::Slot() [ SNew(SBlobTile) .borderColor(FLinearColor(0, 0, 0, 0.0)) .padding(Padding) .blob(tiledBlob->GetTile(i, j)) ] ]
```

<a id="sym-819529"></a>

## DECLARE_DELEGATE

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.h, строка 13 · prototype

```
DECLARE_DELEGATE(FOnFinalizeBlobEvent)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFinalizeBlobEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-819530"></a>

## SBlobTileView::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.h, строка 18 · function

```
SBlobTileView::SLATE_BEGIN_ARGS(SBlobTileView)
```

AST · строки 18–24

```
18 Инициализирует — : _withToolTip(false), _withDescription(false), _finalized(true), _padding(FMargin(0, 0, 0, 0)), _blob(nullptr), _OnFinalizeBlob()
24 Пустое тело функции.
```

<a id="sym-819531"></a>

## SBlobTileView::SLATE_ARGUMENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.h, строка 25 · prototype

```
SBlobTileView::SLATE_ARGUMENT(bool,withToolTip)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-819532"></a>

## SBlobTileView::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.h, строка 35 · function

```
void SBlobTileView::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами _brushMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Collector.AddReferencedObject(_brushMaterial)
```

<a id="sym-819533"></a>

## SBlobTileView::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.h, строка 40 · function

```
FString SBlobTileView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SBlobTileView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("SBlobTileView")
```

<a id="sym-819534"></a>

## SBlobTileView::CreateTiles

Plugins/TextureGraph/Source/TextureGraphEditor/Private/SBlobTileView.h, строка 46 · prototype

```
void SBlobTileView::CreateTiles(BlobPtr Blob,TSharedPtr<SUniformGridPanel> GridPanel,FMargin Padding)
```

[Разбор связанной реализации](symbols-0820.md#sym-819528)

<a id="sym-819535"></a>

## FTG_EditorViewportClient::FTG_EditorViewportClient

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 54 · prototype

```
FTG_EditorViewportClient::FTG_EditorViewportClient(TObjectPtr<UTextureGraphBase> InTextureGraphPtr,FAdvancedPreviewScene & InPreviewScene,const TSharedRef<STG_EditorViewport> & InTG_AssetEditorViewport)
```

[Разбор связанной реализации](symbols-0820.md#sym-819543)

<a id="sym-819536"></a>

## FTG_EditorViewportClient::InputKey

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 57 · prototype

```
bool FTG_EditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819547)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-819537"></a>

## FTG_EditorViewportClient::InputAxis

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 58 · prototype

```
bool FTG_EditorViewportClient::InputAxis(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819548)

<a id="sym-819538"></a>

## FTG_EditorViewportClient::GetBackgroundColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 60 · prototype

```
FLinearColor FTG_EditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819549)

<a id="sym-819539"></a>

## FTG_EditorViewportClient::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 62 · prototype

```
void FTG_EditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0820.md#sym-819544)

<a id="sym-819540"></a>

## FTG_EditorViewportClient::Draw

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 63 · prototype

```
void FTG_EditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0820.md#sym-819545)

<a id="sym-819541"></a>

## FTG_EditorViewportClient::ShouldOrbitCamera

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 64 · prototype

```
bool FTG_EditorViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819546)

<a id="sym-819542"></a>

## FTG_EditorViewportClient::FocusViewportOnBounds

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 72 · prototype

```
void FTG_EditorViewportClient::FocusViewportOnBounds(const FBoxSphereBounds Bounds,bool bInstant=false)
```

[Разбор связанной реализации](symbols-0820.md#sym-819550)

Комментарий исходника

```
Focuses the viewport to the center of the bounding box/sphere ensuring that the entire bounds are in view

@param Bounds   The bounds to focus
@param bInstant Whether or not to focus the viewport instantly or over time
```

<a id="sym-819543"></a>

## FTG_EditorViewportClient::FTG_EditorViewportClient

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 84 · function

```
FTG_EditorViewportClient::FTG_EditorViewportClient(TObjectPtr<UTextureGraphBase> InTextureGraphPtr,FAdvancedPreviewScene & InPreviewScene,const TSharedRef<STG_EditorViewport> & InTG_EditorViewport)
```

AST · строки 84–113

```
85 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InTG_EditorViewport)) , TextureGraphPtr(InTextureGraphPtr)
88 Записывает в bUsesDrawHelper значение true
90 Записывает в DrawHelper.bDrawPivot значение false
91 Записывает в DrawHelper.bDrawWorldBox значение false
92 Записывает в DrawHelper.bDrawKillZ значение false
93 Записывает в DrawHelper.bDrawGrid значение true
94 Записывает в DrawHelper.GridColorAxis значение FColor(80, 80, 80)
95 Записывает в DrawHelper.GridColorMajor значение FColor(72, 72, 72)
96 Записывает в DrawHelper.GridColorMinor значение FColor(64, 64, 64)
97 Записывает в DrawHelper.PerspectiveGridSize значение static_cast<float>(HALF_WORLD_MAX1)
101 Вызывает EngineShowFlags.DisableAdvancedFeatures()
102 Вызывает EngineShowFlags.SetSnap(0)
103 Вызывает EngineShowFlags.SetSeparateTranslucency(true)
106 Записывает в bUsingOrbitCamera значение true
111 Записывает в AdvancedPreviewScene значение &InPreviewScene
```

<a id="sym-819544"></a>

## FTG_EditorViewportClient::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 117 · function

```
void FTG_EditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 117–126

```
119 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
122 Если (!GIntraFrameDebuggingGameThread)
124   Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-819545"></a>

## FTG_EditorViewportClient::Draw

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 129 · function

```
void FTG_EditorViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

Передаёт управление FEditorViewportClient::Draw с аргументами InViewport, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
```

<a id="sym-819546"></a>

## FTG_EditorViewportClient::ShouldOrbitCamera

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 134 · function

```
bool FTG_EditorViewportClient::ShouldOrbitCamera() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–138

```
137 Возвращает true
```

<a id="sym-819547"></a>

## FTG_EditorViewportClient::InputKey

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 140 · function

```
bool FTG_EditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 140–150

```
142 Объявляет — bool bHandled = FEditorViewportClient::InputKey(EventArgs);
145 Обновляет bHandled операцией |= с InputTakeScreenshot(EventArgs.Viewport, EventArgs.Key, EventArgs.Event)
147 Обновляет bHandled операцией |= с AdvancedPreviewScene->HandleInputKey(EventArgs)
149 Возвращает bHandled
```

<a id="sym-819548"></a>

## FTG_EditorViewportClient::InputAxis

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 152 · function

```
bool FTG_EditorViewportClient::InputAxis(const FInputKeyEventArgs & EventArgs)
```

AST · строки 152–170

```
154 Объявляет — bool bResult = true;
156 Если (!bDisableInput)
158   Записывает в bResult значение AdvancedPreviewScene->HandleViewportInput(EventArgs.Viewport, EventArgs.InputDevice, EventArgs.Key, EventArgs.AmountDepressed, EventArgs.DeltaTime, EventArgs.NumSamples, EventArgs.IsGamepad())
159   Если (bResult)
161     Вызывает Invalidate()
163   Иначе
165     Записывает в bResult значение FEditorViewportClient::InputAxis(EventArgs)
169 Возвращает bResult
```

<a id="sym-819549"></a>

## FTG_EditorViewportClient::GetBackgroundColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 172 · function

```
FLinearColor FTG_EditorViewportClient::GetBackgroundColor() const
```

AST · строки 172–184

```
174 Если (AdvancedPreviewScene != nullptr)
176   Возвращает AdvancedPreviewScene->GetBackgroundColor()
178 Иначе
180   Объявляет — FLinearColor BackgroundColor = FColor(64, 64, 64);
182   Возвращает BackgroundColor
```

<a id="sym-819550"></a>

## FTG_EditorViewportClient::FocusViewportOnBounds

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 186 · function

```
void FTG_EditorViewportClient::FocusViewportOnBounds(const FBoxSphereBounds Bounds,bool bInstant)
```

AST · строки 186–227

```
188 Объявляет — const FVector Position = Bounds.Origin;
189 Объявляет — float Radius = Bounds.SphereRadius;
191 Объявляет — float AspectToUse = AspectRatio;
192 Объявляет — FIntPoint ViewportSize = Viewport->GetSizeXY();
193 Если (!bUseControllingActorViewInfo && ViewportSize.X > 0 && ViewportSize.Y > 0)
195   Записывает в AspectToUse значение Viewport->GetDesiredAspectRatio()
198 Объявляет — const bool bEnable = false;
199 Вызывает ToggleOrbitCamera(bEnable)
206 Если (AspectToUse > 1.0f)
208   Обновляет Radius операцией *= с AspectToUse
217 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians(ViewFOV / 2.0f);
218 Объявляет — const float DistanceFromSphere = Radius / FMath::Sin(HalfFOVRadians);
219 Объявляет — FViewportCameraTransform& ViewTransform = GetViewTransform();
220 Объявляет — FVector CameraOffsetVector = ViewTransform.GetRotation().Vector() * -DistanceFromSphere;
222 Вызывает ViewTransform.SetLookAt(Position)
223 Вызывает ViewTransform.TransitionToLocation(Position + CameraOffsetVector, EditorViewportWidget, bInstant)
226 Вызывает Invalidate()
```

<a id="sym-819551"></a>

## STG_EditorViewport::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 232 · function

```
void STG_EditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 232–271

```
234 Записывает в TextureGraphPtr значение InArgs._InTextureGraph
236 Записывает в PreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
239 Объявляет — UWorld* World = PreviewScene->GetWorld();
240 Если (World != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
242   Вызывает World->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
245 Объявляет — UEditorEngine* Editor = CastChecked<UEditorEngine>(GEngine);
246 Записывает в PreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda([this](EShaderPlatform NewShaderPlatform) { PreviewScene->GetWorld()->ShaderPlatformChanged(NewShaderPlatform); })
251 Записывает в CurrentViewMode значение VMI_Lit
253 Вызывает FTG_EditorCommands::Register()
255 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
257 Записывает в PreviewMeshComponent значение nullptr
259 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
260 Объявляет — const int32 ProfileIndex = PreviewScene->GetCurrentProfileIndex();
261 Если (Settings->Profiles.IsValidIndex(ProfileIndex))
263   Вызывает PreviewScene->SetEnvironmentVisibility(Settings->Profiles[ProfileIndex].bShowEnvironment, true)
266 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &STG_EditorViewport::OnObjectPropertyChanged)
268 Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(PreviewScene, EditorViewportClient)
270 Вызывает GenerateRendermodeToolbar()
```

<a id="sym-819552"></a>

## STG_EditorViewport::Construct::__anon672f1a900102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 247 · function

```
STG_EditorViewport::Construct::__anon672f1a900102(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [this]
248 Вызывает PreviewScene->GetWorld()->ShaderPlatformChanged(NewShaderPlatform)
```

<a id="sym-819553"></a>

## STG_EditorViewport::SetTextureGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 273 · function

```
void STG_EditorViewport::SetTextureGraph(const TObjectPtr<UTextureGraphBase> & InTextureGraph)
```

AST · строки 273–277

```
275 Записывает в TextureGraphPtr значение InTextureGraph
276 Вызывает GenerateRendermodeToolbar()
```

<a id="sym-819554"></a>

## STG_EditorViewport::STG_EditorViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 279 · function

```
STG_EditorViewport::STG_EditorViewport()
```

AST · строки 279–283

```
280 Инициализирует — : PreviewScene(MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues())))
281 Пустое тело функции.
```

<a id="sym-819555"></a>

## STG_EditorViewport::~STG_EditorViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 285 · function

```
STG_EditorViewport::~STG_EditorViewport()
```

AST · строки 285–295

```
287 Если (PreviewFeatureLevelChangedHandle.IsValid())
289   Если (UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine))
291     Вызывает EditorEngine->OnPreviewShaderPlatformChanged().Remove(PreviewFeatureLevelChangedHandle)
294 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-819556"></a>

## STG_EditorViewport::OnObjectPropertyChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 297 · function

```
void STG_EditorViewport::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 297–303

```
299 Если (!ensure(ObjectBeingModified))
301   Завершает вызов без значения
```

<a id="sym-819557"></a>

## STG_EditorViewport::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 305 · function

```
void STG_EditorViewport::RefreshViewport()
```

Передаёт управление SceneViewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–309

```
308 Вызывает SceneViewport->Invalidate()
```

<a id="sym-819558"></a>

## STG_EditorViewport::GetViewportClient

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 311 · function

```
FEditorViewportClient & STG_EditorViewport::GetViewportClient()
```

Границы Ctags · строки 311–314

```
313 Возвращает *EditorViewportClient
```

<a id="sym-819559"></a>

## STG_EditorViewport::GetViewportWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 316 · function

```
TSharedRef<SEditorViewport> STG_EditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает SharedThis(this)
```

<a id="sym-819560"></a>

## STG_EditorViewport::MakeEditorViewportClient

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 321 · function

```
TSharedRef<FEditorViewportClient> STG_EditorViewport::MakeEditorViewportClient()
```

AST · строки 321–337

```
323 Записывает в EditorViewportClient значение MakeShareable(new FTG_EditorViewportClient(TextureGraphPtr, *PreviewScene.Get(), SharedThis(this)))
324 Вызывает EditorViewportClient->SetViewLocation(FVector::ZeroVector)
325 Вызывает EditorViewportClient->SetViewRotation(FRotator(-25.0f, -135.0f, 0.0f))
326 Вызывает EditorViewportClient->SetViewLocationForOrbiting(FVector::ZeroVector, 500)
327 Записывает в EditorViewportClient->bSetListenerPosition значение false
328 Вызывает EditorViewportClient->EngineShowFlags.EnableAdvancedFeatures()
329 Вызывает EditorViewportClient->EngineShowFlags.SetGrid(false)
330 Вызывает EditorViewportClient->EngineShowFlags.SetLighting(true)
331 Вызывает EditorViewportClient->EngineShowFlags.SetIndirectLightingCache(true)
332 Вызывает EditorViewportClient->EngineShowFlags.SetPostProcessing(true)
333 Вызывает EditorViewportClient->Invalidate()
336 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-819561"></a>

## STG_EditorViewport::BuildViewportToolbar

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 339 · function

```
TSharedPtr<SWidget> STG_EditorViewport::BuildViewportToolbar()
```

AST с фрагментами · строки 339–394

```
341 Объявляет — const FName ToolbarName = FName("TextureGraph.ViewportToolbar");
343 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
345   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(ToolbarName);
346   Записывает в Menu->MenuType значение EMultiBoxType::SlimHorizontalToolBar
347   Записывает в Menu->StyleName значение "ViewportToolbar"
349   Вызывает Menu->AddSection("Left")
351   Объявляет — FToolMenuSection& RightSection = Menu->AddSection("Right");
352   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
354   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
355   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
357   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateShowSubmenu( FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { auto Commands = FTG_EditorCommands::Get(); FToolMenuSection& Section = Submenu->AddSection(NAME_None); Section.AddMenuEntry(Commands.TogglePreviewGrid); Section.AddMenuEntry(Commands.TogglePreviewBackground); }) ))
367   Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
368   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
371 Объявляет — FToolMenuContext Context;
373 Вызывает Context.AppendCommandList(GetCommandList())
374 Объявляет — UUnrealEdViewportToolbarContext* ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
375 Вызывает ContextObject->IsViewModeSupported.BindLambda([](EViewModeIndex ViewModeIndex) { switch (ViewModeIndex) { case VMI_PrimitiveDistanceAccuracy: case VMI_MeshUVDensityAccuracy: case VMI_RequiredTextureResolution: PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS return false; default: return true; } })
390 Вызывает Context.AddObject(ContextObject)
393 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-819562"></a>

## STG_EditorViewport::BuildViewportToolbar::__anon672f1a900202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 359 · function

```
STG_EditorViewport::BuildViewportToolbar::__anon672f1a900202(UToolMenu* Submenu)
```

Лямбда AST · строки 359–364

```
358 Захват лямбды — []
360 Объявляет — auto Commands = FTG_EditorCommands::Get();
361 Объявляет — FToolMenuSection& Section = Submenu->AddSection(NAME_None);
362 Вызывает Section.AddMenuEntry(Commands.TogglePreviewGrid)
363 Вызывает Section.AddMenuEntry(Commands.TogglePreviewBackground)
```

<a id="sym-819563"></a>

## STG_EditorViewport::BuildViewportToolbar::__anon672f1a900302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 376 · function

```
STG_EditorViewport::BuildViewportToolbar::__anon672f1a900302(EViewModeIndex ViewModeIndex)
```

Лямбда AST с фрагментами · строки 376–389

```
375 Захват лямбды — []
377 Выбор ветви — switch (ViewModeIndex)
379   Ветка VMI_PrimitiveDistanceAccuracy
380   Ветка VMI_MeshUVDensityAccuracy
381   Ветка VMI_RequiredTextureResolution
382     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
386   Ветка default
387     Возвращает true
```

<a id="sym-819564"></a>

## STG_EditorViewport::CreatePreviewProfileController

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 396 · function

```
TSharedPtr<IPreviewProfileController> STG_EditorViewport::CreatePreviewProfileController()
```

AST · строки 396–399

```
398 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-819565"></a>

## STG_EditorViewport::PopulateViewportOverlays

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 401 · function

```
void STG_EditorViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

AST · строки 401–425

```
403 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) .Padding(2.0f) [ SAssignNew(RenderModeToolBar,STG_EditorViewportRenderModeToolBar, SharedThis(this)) ]
411 Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) [ SNew(STG_EditorViewportPreviewShapeToolBar, SharedThis(this)) ]
418 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Right) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
```

<a id="sym-819566"></a>

## STG_EditorViewport::BindCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 427 · function

```
void STG_EditorViewport::BindCommands()
```

AST · строки 427–475

```
429 Вызывает SEditorViewport::BindCommands()
431 Объявляет — const FTG_EditorCommands& Commands = FTG_EditorCommands::Get();
434 Вызывает CommandList->MapAction( Commands.SetCylinderPreview, FExecuteAction::CreateSP(this, &STG_EditorViewport::OnSetPreviewPrimitive, TPT_Cylinder, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STG_EditorViewport::IsPreviewPrimitiveChecked, TPT_Cylinder))
440 Вызывает CommandList->MapAction( Commands.SetSpherePreview, FExecuteAction::CreateSP(this, &STG_EditorViewport::OnSetPreviewPrimitive, TPT_Sphere, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STG_EditorViewport::IsPreviewPrimitiveChecked, TPT_Sphere))
446 Вызывает CommandList->MapAction( Commands.SetPlanePreview, FExecuteAction::CreateSP(this, &STG_EditorViewport::OnSetPreviewPrimitive, TPT_Plane, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STG_EditorViewport::IsPreviewPrimitiveChecked, TPT_Plane))
452 Вызывает CommandList->MapAction( Commands.SetCubePreview, FExecuteAction::CreateSP(this, &STG_EditorViewport::OnSetPreviewPrimitive, TPT_Cube, false), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STG_EditorViewport::IsPreviewPrimitiveChecked, TPT_Cube))
458 Вызывает CommandList->MapAction( Commands.SetPreviewMeshFromSelection, FExecuteAction::CreateSP(this, &STG_EditorViewport::OnSetPreviewMeshFromSelection), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STG_EditorViewport::IsPreviewMeshFromSelectionChecked))
464 Вызывает CommandList->MapAction( Commands.TogglePreviewGrid, FExecuteAction::CreateSP(this, &STG_EditorViewport::TogglePreviewGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STG_EditorViewport::IsTogglePreviewGridChecked))
470 Вызывает CommandList->MapAction( Commands.TogglePreviewBackground, FExecuteAction::CreateSP(this, &STG_EditorViewport::TogglePreviewBackground), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &STG_EditorViewport::IsTogglePreviewBackgroundChecked))
```

<a id="sym-819567"></a>

## STG_EditorViewport::IsRenderModeEnabled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 477 · function

```
bool STG_EditorViewport::IsRenderModeEnabled(FName InRenderModeName) const
```

Результат определяет оператор == для левого операнда RenderModeName и правого операнда InRenderModeName.

AST · строки 477–480

```
479 Возвращает RenderModeName == InRenderModeName
```

<a id="sym-819568"></a>

## STG_EditorViewport::SetRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 482 · function

```
void STG_EditorViewport::SetRenderMode(FName InRenderModeName)
```

AST · строки 482–502

```
484 Вызывает check(RenderModeMgr)
486 Записывает в RenderModeName значение InRenderModeName
487 Вызывает RenderModeMgr->ChangeRenderMode(RenderModeName, TextureGraphPtr)
490 Ветка препроцессора — #if WITH_EDITOR
491   Объявляет — const bool bIsLit = RenderModeMgr->IsCurrentRenderModelLit();
493   Если (bIsLit)
495     Вызывает Client->SetViewMode(EViewModeIndex::VMI_Lit)
497   Иначе
499     Вызывает Client->SetViewMode(EViewModeIndex::VMI_Unlit)
```

<a id="sym-819569"></a>

## STG_EditorViewport::InitRenderModes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 504 · function

```
void STG_EditorViewport::InitRenderModes(UTextureGraphBase * InTextureGraph)
```

AST · строки 504–512

```
506 Если (!RenderModeMgr)
507   Записывает в RenderModeMgr значение MakeShared<TG_RenderModeManager>()
509 Записывает в TextureGraphPtr значение InTextureGraph
510 Вызывает RenderModeMgr->Clear()
511 Вызывает UpdateRenderMode()
```

<a id="sym-819570"></a>

## STG_EditorViewport::UpdateRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 514 · function

```
void STG_EditorViewport::UpdateRenderMode()
```

AST · строки 514–517

```
516 Вызывает SetRenderMode(GetRenderModeFName())
```

<a id="sym-819571"></a>

## STG_EditorViewport::InitPreviewMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 519 · function

```
void STG_EditorViewport::InitPreviewMesh()
```

AST · строки 519–524

```
521 Объявляет — UStaticMesh* Primitive = GUnrealEd->GetThumbnailManager()->EditorCube;
522 Вызывает SetPreviewAsset(Primitive)
```

<a id="sym-819572"></a>

## STG_EditorViewport::IsPreviewPrimitiveChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 526 · function

```
bool STG_EditorViewport::IsPreviewPrimitiveChecked(EThumbnailPrimType PrimType) const
```

Результат определяет оператор == для левого операнда PreviewPrimType и правого операнда PrimType.

AST · строки 526–529

```
528 Возвращает PreviewPrimType == PrimType
```

<a id="sym-819573"></a>

## STG_EditorViewport::OnSetPreviewPrimitive

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 531 · function

```
void STG_EditorViewport::OnSetPreviewPrimitive(EThumbnailPrimType PrimType,bool bInitialLoad)
```

AST · строки 531–551

```
533 Если (SceneViewport.IsValid())
535   Объявляет — UStaticMesh* Primitive = nullptr;
536   Выбор ветви — switch (PrimType)
538     Ветка TPT_Cylinder
538       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorCylinder
538       Выходит из ближайшего цикла или switch — break;
539     Ветка TPT_Sphere
539       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorSphere
539       Выходит из ближайшего цикла или switch — break;
540     Ветка TPT_Plane
540       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorPlane
540       Выходит из ближайшего цикла или switch — break;
541     Ветка TPT_Cube
541       Записывает в Primitive значение GUnrealEd->GetThumbnailManager()->EditorCube
541       Выходит из ближайшего цикла или switch — break;
544   Если (Primitive != nullptr)
546     Вызывает SetPreviewAsset(Primitive)
548     Вызывает RefreshViewport()
```

<a id="sym-819574"></a>

## STG_EditorViewport::OnSetPreviewMeshFromSelection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 553 · function

```
void STG_EditorViewport::OnSetPreviewMeshFromSelection()
```

AST · строки 553–590

```
555 Объявляет — bool bFoundPreviewMesh = false;
556 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
558 Объявляет — UMixSettings* TextureGraphSettings = TextureGraphPtr->GetSettings();
561 Цикл — for (FSelectionIterator SelectionIt(*GEditor->GetSelectedObjects()); SelectionIt && !bFoundPreviewMesh; ++SelectionIt)
563   Объявляет — UObject* TestAsset = *SelectionIt;
564   Если (TestAsset->IsAsset())
566     Если (TSubclassOf<UActorComponent> ComponentClass = FComponentAssetBrokerage::GetPrimaryComponentForAsset(TestAsset->GetClass()))
568       Если (ComponentClass->IsChildOf(UMeshComponent::StaticClass()))
570         Вызывает SetPreviewAsset(TestAsset)
571         Записывает в bFoundPreviewMesh значение true
577 Если (bFoundPreviewMesh)
579   Вызывает RefreshViewport()
581 Иначе
583   Объявляет — FSuppressableWarningDialog::FSetupInfo Info(NSLOCTEXT("UnrealEd", "Warning_NoPreviewMeshFound_Message", "You need to select a mesh-based asset in the content browser to preview it."), NSLOCTEXT("UnrealEd", "Warning_NoPreviewMeshFound", "Warning: No Preview Mesh Found"), "Warning_NoPreviewMeshFound");
585   Записывает в Info.ConfirmText значение NSLOCTEXT("UnrealEd", "Warning_NoPreviewMeshFound_Confirm", "Continue")
587   Объявляет — FSuppressableWarningDialog NoPreviewMeshWarning(Info);
588   Вызывает NoPreviewMeshWarning.ShowModal()
```

<a id="sym-819575"></a>

## STG_EditorViewport::IsPreviewMeshFromSelectionChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 592 · function

```
bool STG_EditorViewport::IsPreviewMeshFromSelectionChecked() const
```

AST · строки 592–595

```
594 Возвращает (PreviewPrimType == TPT_None && PreviewMeshComponent != nullptr)
```

<a id="sym-819576"></a>

## STG_EditorViewport::TogglePreviewGrid

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 597 · function

```
void STG_EditorViewport::TogglePreviewGrid()
```

AST · строки 597–601

```
599 Вызывает EditorViewportClient->SetShowGrid()
600 Вызывает RefreshViewport()
```

<a id="sym-819577"></a>

## STG_EditorViewport::IsTogglePreviewGridChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 603 · function

```
bool STG_EditorViewport::IsTogglePreviewGridChecked() const
```

Возвращает результат EditorViewportClient->IsSetShowGridChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает EditorViewportClient->IsSetShowGridChecked()
```

<a id="sym-819578"></a>

## STG_EditorViewport::TogglePreviewBackground

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 608 · function

```
void STG_EditorViewport::TogglePreviewBackground()
```

AST · строки 608–617

```
610 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
611 Объявляет — const int32 ProfileIndex = PreviewScene->GetCurrentProfileIndex();
612 Если (Settings->Profiles.IsValidIndex(ProfileIndex))
614   Вызывает PreviewScene->SetEnvironmentVisibility(!Settings->Profiles[ProfileIndex].bShowEnvironment)
616 Вызывает RefreshViewport()
```

<a id="sym-819579"></a>

## STG_EditorViewport::IsTogglePreviewBackgroundChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 619 · function

```
bool STG_EditorViewport::IsTogglePreviewBackgroundChecked() const
```

AST · строки 619–628

```
621 Объявляет — UAssetViewerSettings* Settings = UAssetViewerSettings::Get();
622 Объявляет — const int32 ProfileIndex = PreviewScene->GetCurrentProfileIndex();
623 Если (Settings->Profiles.IsValidIndex(ProfileIndex))
625   Возвращает Settings->Profiles[ProfileIndex].bShowEnvironment
627 Возвращает false
```

<a id="sym-819580"></a>

## STG_EditorViewport::GenerateRendermodeToolbar

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 630 · function

```
void STG_EditorViewport::GenerateRendermodeToolbar()
```

AST · строки 630–635

```
632 Вызывает GenerateRenderModesList()
634 Вызывает RenderModeToolBar->Init()
```

<a id="sym-819581"></a>

## STG_EditorViewport::GetExtenders

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 637 · function

```
TSharedPtr<FExtender> STG_EditorViewport::GetExtenders() const
```

AST · строки 637–641

```
639 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
640 Возвращает Result
```

<a id="sym-819582"></a>

## STG_EditorViewport::OnFloatingButtonClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 643 · function

```
void STG_EditorViewport::OnFloatingButtonClicked()
```

AST · строки 643–645

```
644 Пустое тело функции.
```

<a id="sym-819583"></a>

## STG_EditorViewport::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 647 · function

```
void STG_EditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами PreviewMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 647–650

```
649 Вызывает Collector.AddReferencedObject(PreviewMeshComponent)
```

<a id="sym-819584"></a>

## STG_EditorViewport::SetPreviewAssetByName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 652 · function

```
bool STG_EditorViewport::SetPreviewAssetByName(const TCHAR * InAssetName)
```

AST · строки 652–663

```
654 Объявляет — bool bSuccess = false;
655 Если ((InAssetName != nullptr) && (*InAssetName != 0))
657   Если (UObject* Asset = LoadObject<UObject>(nullptr, InAssetName))
659     Записывает в bSuccess значение SetPreviewAsset(Asset)
662 Возвращает bSuccess
```

<a id="sym-819585"></a>

## STG_EditorViewport::SetPreviewAsset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 665 · function

```
bool STG_EditorViewport::SetPreviewAsset(UObject * InAsset)
```

AST · строки 665–762

```
668 Если (PreviewMeshComponent != nullptr)
670   Вызывает PreviewScene->RemoveComponent(PreviewMeshComponent)
671   Записывает в PreviewMeshComponent значение nullptr
674 Объявляет — FTransform Transform = FTransform::Identity;
676 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(InAsset))
679   Объявляет — UStaticMeshComponent* NewSMComponent = NewObject<UMaterialEditorMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
680   Вызывает NewSMComponent->SetStaticMesh(StaticMesh)
682   Записывает в PreviewMeshComponent значение NewSMComponent
685   Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorCylinder)
687     Записывает в PreviewPrimType значение TPT_Cylinder
689   Иначе
689     Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorCube)
691       Записывает в PreviewPrimType значение TPT_Cube
693     Иначе
693       Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorSphere)
695         Записывает в PreviewPrimType значение TPT_Sphere
697       Иначе
697         Если (StaticMesh == GUnrealEd->GetThumbnailManager()->EditorPlane)
699           Записывает в PreviewPrimType значение TPT_Plane
701         Иначе
703           Записывает в PreviewPrimType значение TPT_None
707   Если (PreviewPrimType == TPT_Plane)
709     Объявляет — const FRotator PlaneRotation(-90.0f, 180.0f, 0.0f);
710     Вызывает Transform.SetRotation(FQuat(PlaneRotation))
712   Если (TextureGraphPtr)
714     Вызывает TextureGraphPtr->GetSettings()->SetPreviewMesh(StaticMesh)
717 Иначе
717   Если (InAsset != nullptr)
720     Если (TSubclassOf<UActorComponent> ComponentClass = FComponentAssetBrokerage::GetPrimaryComponentForAsset(InAsset->GetClass()))
722       Если (ComponentClass->IsChildOf(UMeshComponent::StaticClass()))
724         Записывает в PreviewMeshComponent значение NewObject<UMeshComponent>(GetTransientPackage(), ComponentClass, NAME_None, RF_Transient)
725         Вызывает FComponentAssetBrokerage::AssignAssetToComponent(PreviewMeshComponent, InAsset)
726         Записывает в PreviewPrimType значение TPT_None
732 Если (PreviewMeshComponent != nullptr)
734   Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() <= ERHIFeatureLevel::ES3_1)
736     Вызывает PreviewMeshComponent->SetMobility(EComponentMobility::Static)
738   Вызывает PreviewScene->AddComponent(PreviewMeshComponent, Transform)
739   Вызывает PreviewScene->SetFloorOffset(-PreviewMeshComponent->Bounds.Origin.Z + PreviewMeshComponent->Bounds.BoxExtent.Z)
742 Если (IsValid(TextureGraphPtr))
744   Защищённый блок — try
746     Вызывает TextureGraphPtr->SetEditorMesh(Cast<UStaticMeshComponent>(PreviewMeshComponent), PreviewScene->GetWorld()) .then([this]() { this->InitRenderModes(TextureGraphPtr); }) .fail([this]() { int a = 10; })
756     Обработчик исключения — catch (...)
758       Объявляет — int a = 10;
761 Возвращает (PreviewMeshComponent != nullptr)
```

<a id="sym-819586"></a>

## STG_EditorViewport::SetPreviewAsset::__anon672f1a900402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 748 · function

```
STG_EditorViewport::SetPreviewAsset::__anon672f1a900402()
```

Лямбда AST · строки 748–750

```
747 Захват лямбды — [this]
749 Вызывает this->InitRenderModes(TextureGraphPtr)
```

<a id="sym-819587"></a>

## STG_EditorViewport::SetPreviewAsset::__anon672f1a900502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 752 · function

```
STG_EditorViewport::SetPreviewAsset::__anon672f1a900502()
```

Лямбда AST · строки 752–754

```
751 Захват лямбды — [this]
753 Объявляет — int a = 10;
```

<a id="sym-819588"></a>

## STG_EditorViewport::GenerateRenderModesList

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 764 · function

```
void STG_EditorViewport::GenerateRenderModesList()
```

AST · строки 764–786

```
766 Если (IsValid(TextureGraphPtr))
768   Объявляет — UMixSettings* Settings = TextureGraphPtr->GetSettings();
770   Если (ensure(Settings->GetViewportSettings().Material))
772     Объявляет — const FName MaterialName = Settings->GetViewportSettings().GetMaterialName();
774     Записывает в CurrentMaterialName значение MaterialName
775     Записывает в RenderModeName значение MaterialName
777     Вызывает RenderModesList.Empty()
778     Вызывает RenderModesList.Add(MaterialName)
780     Перебор — for(FMaterialMappingInfo MaterialMappingInfo : Settings->GetViewportSettings().MaterialMappingInfos)
782       Вызывает RenderModesList.Add(MaterialMappingInfo.MaterialInput)
```

<a id="sym-819589"></a>

## STG_EditorViewport::OnDrop

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.cpp, строка 788 · function

```
FReply STG_EditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 788–793

```
791 Вызывает OnSetPreviewMeshFromSelection()
792 Возвращает SAssetEditorViewport::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-819590"></a>

## STG_EditorViewport::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 29 · function

```
STG_EditorViewport::SLATE_BEGIN_ARGS(STG_EditorViewport)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-819591"></a>

## STG_EditorViewport::GenerateRenderModesList

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 55 · prototype

```
void STG_EditorViewport::GenerateRenderModesList()
```

[Разбор связанной реализации](symbols-0820.md#sym-819588)

<a id="sym-819592"></a>

## STG_EditorViewport::OnDrop

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 57 · prototype

```
FReply STG_EditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819589)

<a id="sym-819593"></a>

## STG_EditorViewport::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 59 · prototype

```
void STG_EditorViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819551)

<a id="sym-819594"></a>

## STG_EditorViewport::SetTextureGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 60 · prototype

```
void STG_EditorViewport::SetTextureGraph(const TObjectPtr<UTextureGraphBase> & InTextureGraph)
```

[Разбор связанной реализации](symbols-0820.md#sym-819553)

<a id="sym-819595"></a>

## STG_EditorViewport::STG_EditorViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 62 · prototype

```
STG_EditorViewport::STG_EditorViewport()
```

[Разбор связанной реализации](symbols-0820.md#sym-819554)

<a id="sym-819596"></a>

## STG_EditorViewport::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 65 · prototype

```
void STG_EditorViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-0820.md#sym-819557)

<a id="sym-819597"></a>

## STG_EditorViewport::SetPreviewAsset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 66 · prototype

```
bool STG_EditorViewport::SetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0820.md#sym-819585)

<a id="sym-819598"></a>

## STG_EditorViewport::OnSetPreviewPrimitive

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 67 · prototype

```
void STG_EditorViewport::OnSetPreviewPrimitive(EThumbnailPrimType PrimType,bool bInitialLoad=false)
```

[Разбор связанной реализации](symbols-0820.md#sym-819573)

<a id="sym-819599"></a>

## STG_EditorViewport::IsPreviewPrimitiveChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 68 · prototype

```
bool STG_EditorViewport::IsPreviewPrimitiveChecked(EThumbnailPrimType PrimType) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819572)

<a id="sym-819600"></a>

## STG_EditorViewport::OnSetPreviewMeshFromSelection

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 69 · prototype

```
void STG_EditorViewport::OnSetPreviewMeshFromSelection()
```

[Разбор связанной реализации](symbols-0820.md#sym-819574)

<a id="sym-819601"></a>

## STG_EditorViewport::IsPreviewMeshFromSelectionChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 70 · prototype

```
bool STG_EditorViewport::IsPreviewMeshFromSelectionChecked() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819575)

<a id="sym-819602"></a>

## STG_EditorViewport::TogglePreviewGrid

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 71 · prototype

```
void STG_EditorViewport::TogglePreviewGrid()
```

[Разбор связанной реализации](symbols-0820.md#sym-819576)

<a id="sym-819603"></a>

## STG_EditorViewport::IsTogglePreviewGridChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 72 · prototype

```
bool STG_EditorViewport::IsTogglePreviewGridChecked() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819577)

<a id="sym-819604"></a>

## STG_EditorViewport::TogglePreviewBackground

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 73 · prototype

```
void STG_EditorViewport::TogglePreviewBackground()
```

[Разбор связанной реализации](symbols-0820.md#sym-819578)

<a id="sym-819605"></a>

## STG_EditorViewport::IsTogglePreviewBackgroundChecked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 74 · prototype

```
bool STG_EditorViewport::IsTogglePreviewBackgroundChecked() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819579)

<a id="sym-819606"></a>

## STG_EditorViewport::GenerateRendermodeToolbar

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 76 · prototype

```
void STG_EditorViewport::GenerateRendermodeToolbar()
```

[Разбор связанной реализации](symbols-0820.md#sym-819580)

<a id="sym-819607"></a>

## STG_EditorViewport::GetRenderModesList

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 77 · function

```
TArray<FName> STG_EditorViewport::GetRenderModesList() const
```

AST · строки 77–77

```
77 Возвращает RenderModesList
```

<a id="sym-819608"></a>

## STG_EditorViewport::IsRenderModeEnabled

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 78 · prototype

```
bool STG_EditorViewport::IsRenderModeEnabled(FName RenderModeTypeArg) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819567)

<a id="sym-819609"></a>

## STG_EditorViewport::SetRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 79 · prototype

```
void STG_EditorViewport::SetRenderMode(FName RenderModeTypeArg)
```

[Разбор связанной реализации](symbols-0820.md#sym-819568)

<a id="sym-819610"></a>

## STG_EditorViewport::InitRenderModes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 80 · prototype

```
void STG_EditorViewport::InitRenderModes(UTextureGraphBase * InTextureGraph)
```

[Разбор связанной реализации](symbols-0820.md#sym-819569)

<a id="sym-819611"></a>

## STG_EditorViewport::UpdateRenderMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 81 · prototype

```
void STG_EditorViewport::UpdateRenderMode()
```

[Разбор связанной реализации](symbols-0820.md#sym-819570)

<a id="sym-819612"></a>

## STG_EditorViewport::GetRenderModeName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 82 · function

```
FText STG_EditorViewport::GetRenderModeName()
```

Возвращает результат FText::FromName с аргументами RenderModeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает FText::FromName(RenderModeName)
```

<a id="sym-819613"></a>

## STG_EditorViewport::GetRenderModeFName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 83 · function

```
FName STG_EditorViewport::GetRenderModeFName()
```

AST · строки 83–83

```
83 Возвращает RenderModeName
```

<a id="sym-819614"></a>

## STG_EditorViewport::InitPreviewMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 85 · prototype

```
void STG_EditorViewport::InitPreviewMesh()
```

[Разбор связанной реализации](symbols-0820.md#sym-819571)

<a id="sym-819615"></a>

## STG_EditorViewport::GetViewportClient

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 88 · prototype

```
class:FEditorViewportClient & STG_EditorViewport::GetViewportClient()
```

[Разбор связанной реализации](symbols-0820.md#sym-819558)

Комментарий исходника

```
@return The editor viewport client
```

<a id="sym-819616"></a>

## STG_EditorViewport::OnObjectPropertyChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 89 · prototype

```
void STG_EditorViewport::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819556)

<a id="sym-819617"></a>

## STG_EditorViewport::GetPreviewScene

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 92 · function

```
TSharedRef<FAdvancedPreviewScene> STG_EditorViewport::GetPreviewScene()
```

Возвращает результат PreviewScene.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает PreviewScene.ToSharedRef()
```

<a id="sym-819618"></a>

## STG_EditorViewport::GetViewportWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 95 · prototype

```
TSharedRef<class SEditorViewport> STG_EditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819559)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-819619"></a>

## STG_EditorViewport::GetExtenders

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 96 · prototype

```
TSharedPtr<FExtender> STG_EditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819581)

<a id="sym-819620"></a>

## STG_EditorViewport::OnFloatingButtonClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 97 · prototype

```
void STG_EditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0820.md#sym-819582)

<a id="sym-819621"></a>

## STG_EditorViewport::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 101 · prototype

```
void STG_EditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0820.md#sym-819583)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-819622"></a>

## STG_EditorViewport::SetPreviewAssetByName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 102 · prototype

```
bool STG_EditorViewport::SetPreviewAssetByName(const TCHAR * InAssetName)
```

[Разбор связанной реализации](symbols-0820.md#sym-819584)

<a id="sym-819623"></a>

## STG_EditorViewport::MakeEditorViewportClient

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 104 · prototype

```
TSharedRef<FEditorViewportClient> STG_EditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0820.md#sym-819560)

<a id="sym-819624"></a>

## STG_EditorViewport::BuildViewportToolbar

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 105 · prototype

```
TSharedPtr<SWidget> STG_EditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0820.md#sym-819561)

<a id="sym-819625"></a>

## STG_EditorViewport::CreatePreviewProfileController

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 106 · prototype

```
TSharedPtr<IPreviewProfileController> STG_EditorViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0820.md#sym-819564)

<a id="sym-819626"></a>

## STG_EditorViewport::PopulateViewportOverlays

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 107 · prototype

```
void STG_EditorViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0820.md#sym-819565)

<a id="sym-819627"></a>

## STG_EditorViewport::BindCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 108 · prototype

```
void STG_EditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0820.md#sym-819566)

<a id="sym-819628"></a>

## STG_EditorViewport::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewport.h, строка 112 · function

```
FString STG_EditorViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "STG_EditorViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает TEXT("STG_EditorViewport")
```

<a id="sym-819629"></a>

## STG_EditorViewportPreviewShapeToolBar::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.cpp, строка 23 · function

```
void STG_EditorViewportPreviewShapeToolBar::Construct(const FArguments & InArgs,TSharedPtr<class STG_EditorViewport> InViewport)
```

AST · строки 23–58

```
26 Объявляет — const bool bForceSmallIcons = true;
27 Объявляет — FToolBarBuilder ToolbarBuilder(InViewport->GetCommandList(), FMultiBoxCustomization::None, nullptr, bForceSmallIcons);
30 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "LegacyViewportMenu")
31 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
32 Вызывает ToolbarBuilder.SetIsFocusable(false)
34 Вызывает ToolbarBuilder.BeginSection("Viewport")
36 Вызывает ToolbarBuilder.AddToolBarButton(FTG_EditorCommands::Get().SetCylinderPreview)
37 Вызывает ToolbarBuilder.AddToolBarButton(FTG_EditorCommands::Get().SetSpherePreview)
38 Вызывает ToolbarBuilder.AddToolBarButton(FTG_EditorCommands::Get().SetPlanePreview)
39 Вызывает ToolbarBuilder.AddToolBarButton(FTG_EditorCommands::Get().SetCubePreview)
40 Вызывает ToolbarBuilder.AddToolBarButton(FTG_EditorCommands::Get().SetPreviewMeshFromSelection)
42 Вызывает ToolbarBuilder.EndSection()
44 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
46 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ForegroundColor(FAppStyle::GetSlateColor(DefaultForegroundName)) .HAlign(HAlign_Right) [ ToolbarBuilder.MakeWidget() ] ]
57 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-819630"></a>

## STG_EditorViewportRenderModeToolBar::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.cpp, строка 62 · function

```
void STG_EditorViewportRenderModeToolBar::Construct(const FArguments & InArgs,TSharedPtr<class STG_EditorViewport> InViewport)
```

AST · строки 62–75

```
64 Ветка препроцессора — #if 0
65   Записывает в ViewportRef значение InViewport
67   Объявляет — const FMargin ToolbarSlotPadding(4.0f, 1.0f);
68   Операция — ChildSlot [ SAssignNew(HorizontalBox,SHorizontalBox) ]
73   Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-819631"></a>

## STG_EditorViewportRenderModeToolBar::HandleOnRenderModeChange

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.cpp, строка 77 · function

```
void STG_EditorViewportRenderModeToolBar::HandleOnRenderModeChange(FName UpdatedRenderMode)
```

AST · строки 77–81

```
79 Если (ViewportRef)
80   Вызывает ViewportRef->SetRenderMode(UpdatedRenderMode)
```

<a id="sym-819632"></a>

## STG_EditorViewportRenderModeToolBar::GenerateRenderModes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.cpp, строка 83 · function

```
TSharedRef<SWidget> STG_EditorViewportRenderModeToolBar::GenerateRenderModes()
```

AST · строки 83–106

```
85 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
87 Ветка препроцессора — #if 0
88   Объявляет — auto RenderModesList = ViewportRef.Get()->GetRenderModesList();
90   Перебор — for (FName RenderMode : RenderModesList)
92     Вызывает MenuBuilder.AddMenuEntry( FText::Format(NSLOCTEXT("STG_EditorViewportToolbar", "RenderMode", "{0}"), FText::FromName(RenderMode)), FText::Format(NSLOCTEXT("STG_EditorViewportToolbar", "RenderMode", "{0}"), FText::FromName(RenderMode)), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STG_EditorViewportRenderModeToolBar::HandleOnRenderModeChange, RenderMode), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, RenderMode]() {return CurrentRenderMode == RenderMode; }) ) )
105 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-819633"></a>

## STG_EditorViewportRenderModeToolBar::GetRenderModeLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.cpp, строка 108 · function

```
FText STG_EditorViewportRenderModeToolBar::GetRenderModeLabel() const
```

Возвращает результат ViewportRef->GetRenderModeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает ViewportRef->GetRenderModeName()
```

<a id="sym-819634"></a>

## STG_EditorViewportRenderModeToolBar::Init

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.cpp, строка 113 · function

```
void STG_EditorViewportRenderModeToolBar::Init()
```

AST · строки 113–141

```
115 Ветка препроцессора — #if 0
116   Если (RenderModeToolBar != nullptr)
118     Вызывает HorizontalBox->RemoveSlot(RenderModeToolBar.ToSharedRef())
120   Объявляет — const FMargin ToolbarSlotPadding(4.0f, 1.0f);
122   Операция — StaticCastSharedPtr<SHorizontalBox>(HorizontalBox)->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) .HAlign(HAlign_Right) [ SAssignNew(RenderModeToolBar,SEditorViewportToolbarMenu) .Label(this, &STG_EditorViewportRenderModeToolBar::GetRenderModeLabel) .Cursor(EMouseCursor::Default) .ParentToolBar(SharedThis(this)) .OnGetMenuContent(this, &STG_EditorViewportRenderModeToolBar::GenerateRenderModes) ]
135   Вызывает RenderModeToolBar->SetVisibility(EVisibility::Visible)
138   Объявляет — TSharedRef<SMenuAnchor> menuAnchor = StaticCastSharedRef<SMenuAnchor>( RenderModeToolBar->GetChildren()->GetChildAt(0));
139   Вызывает menuAnchor->SetMenuPlacement(EMenuPlacement::MenuPlacement_BelowRightAnchor)
```

<a id="sym-819635"></a>

## STG_EditorViewportPreviewShapeToolBar::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 19 · function

```
STG_EditorViewportPreviewShapeToolBar::SLATE_BEGIN_ARGS(STG_EditorViewportPreviewShapeToolBar)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-819636"></a>

## STG_EditorViewportPreviewShapeToolBar::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 20 · prototype

```
STG_EditorViewportPreviewShapeToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819637"></a>

## STG_EditorViewportRenderModeToolBar::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 28 · function

```
STG_EditorViewportRenderModeToolBar::SLATE_BEGIN_ARGS(STG_EditorViewportRenderModeToolBar)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-819638"></a>

## STG_EditorViewportRenderModeToolBar::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 29 · prototype

```
STG_EditorViewportRenderModeToolBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819639"></a>

## STG_EditorViewportRenderModeToolBar::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 35 · prototype

```
void STG_EditorViewportRenderModeToolBar::Construct(const FArguments & InArgs,TSharedPtr<class STG_EditorViewport> InViewport)
```

[Разбор связанной реализации](symbols-0820.md#sym-819630)

<a id="sym-819640"></a>

## STG_EditorViewportRenderModeToolBar::HandleOnRenderModeChange

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 36 · prototype

```
void STG_EditorViewportRenderModeToolBar::HandleOnRenderModeChange(FName UpdatedRenderMode)
```

[Разбор связанной реализации](symbols-0820.md#sym-819631)

<a id="sym-819641"></a>

## STG_EditorViewportRenderModeToolBar::GenerateRenderModes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 37 · prototype

```
TSharedRef<SWidget> STG_EditorViewportRenderModeToolBar::GenerateRenderModes()
```

[Разбор связанной реализации](symbols-0820.md#sym-819632)

<a id="sym-819642"></a>

## STG_EditorViewportRenderModeToolBar::GetRenderModeLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 38 · prototype

```
FText STG_EditorViewportRenderModeToolBar::GetRenderModeLabel() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819633)

<a id="sym-819643"></a>

## STG_EditorViewportRenderModeToolBar::Init

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_EditorViewportToolBar.h, строка 39 · prototype

```
void STG_EditorViewportRenderModeToolBar::Init()
```

[Разбор связанной реализации](symbols-0820.md#sym-819634)

<a id="sym-819644"></a>

## FNodeViewer::GetCurrentImageInfo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 21 · function

```
UE::ImageWidgets::IImageViewer::FImageInfo FNodeViewer::GetCurrentImageInfo() const
```

AST · строки 21–29

```
23 Если (NodeTexture)
25   Возвращает {{}, {(int32)NodeTexture->GetSurfaceWidth(), (int32)NodeTexture->GetSurfaceHeight()}, GetNodeTextureNumMips(), true}
28 Возвращает {{}, FIntPoint::ZeroValue, 0, false}
```

<a id="sym-819645"></a>

## FNodeViewer::UpdateTexture

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 31 · function

```
void FNodeViewer::UpdateTexture()
```

AST · строки 31–57

```
33 Если (!CurrentBlob)
34   Завершает вызов без значения
36 Если (CurrentBlob->IsTiled())
38   Вызывает CurrentBlob->OnFinalise() .then([this]() { const TiledBlobPtr BlobTiled = std::static_pointer_cast<TiledBlob>(CurrentBlob); return BlobTiled->CombineTiles(false, false); }) .then([this]() { FIntPoint ImageSize = FIntPoint {(int32)CurrentBlob->GetWidth(), (int32)CurrentBlob->GetHeight()}; SetTexture(CurrentBlob); })
50 Иначе
52   Вызывает CurrentBlob->OnFinalise().then([this]() { SetTexture(CurrentBlob); })
```

<a id="sym-819646"></a>

## FNodeViewer::UpdateTexture::__anon8e0a31510102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 40 · function

```
FNodeViewer::UpdateTexture::__anon8e0a31510102()
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [this]
41 Объявляет — const TiledBlobPtr BlobTiled = std::static_pointer_cast<TiledBlob>(CurrentBlob);
42 Возвращает BlobTiled->CombineTiles(false, false)
```

<a id="sym-819647"></a>

## FNodeViewer::UpdateTexture::__anon8e0a31510202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 45 · function

```
FNodeViewer::UpdateTexture::__anon8e0a31510202()
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [this]
46 Объявляет — FIntPoint ImageSize = FIntPoint {(int32)CurrentBlob->GetWidth(), (int32)CurrentBlob->GetHeight()};
47 Вызывает SetTexture(CurrentBlob)
```

<a id="sym-819648"></a>

## FNodeViewer::UpdateTexture::__anon8e0a31510302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 53 · function

```
FNodeViewer::UpdateTexture::__anon8e0a31510302()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Вызывает SetTexture(CurrentBlob)
```

<a id="sym-819649"></a>

## FNodeViewer::DrawCurrentImage

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 59 · function

```
void FNodeViewer::DrawCurrentImage(FViewport *,FCanvas * Canvas,const FDrawProperties & Properties)
```

AST · строки 59–78

```
61 Вызывает check(NodeTexture)
62 Если (NodeTexture)
64   Объявляет — FTextureResource* TextureResource = NodeTexture->GetResource();
65   Если (TextureResource != nullptr)
67     Записывает в TextureResource->bGreyScaleFormat значение IsSingleChannel()
68     Записывает в TextureResource->bSRGB значение IsSRGB()
70     Вызывает DrawTexture(TextureResource, Canvas, Properties.Placement, Properties.Mip)
71     Завершает вызов без значения
74 Вызывает Util::OnGameThread([this]() { UpdateTexture(); })
```

<a id="sym-819650"></a>

## FNodeViewer::DrawCurrentImage::__anon8e0a31510402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 75 · function

```
FNodeViewer::DrawCurrentImage::__anon8e0a31510402()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this]
76 Вызывает UpdateTexture()
```

<a id="sym-819651"></a>

## FNodeViewer::GetCurrentImagePixelColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 81 · function

```
TOptional<TVariant<FColor,FLinearColor>> FNodeViewer::GetCurrentImagePixelColor(FIntPoint PixelCoords,int32 MipIndex) const
```

AST · строки 81–107

```
83 Объявляет — const uint64 PixelIndex = PixelCoords.Y * NodeDescriptor.Width + PixelCoords.X;
84 Если (NodeTexture && CurrentBlob && CurrentBlob->IsValid())
86   Если (!CurrentBlob->GetBufferRef()->HasRaw())
89     Если (CurrentBlob->GetBufferRef()->IsFetchingRaw())
90       Возвращает {}
92     Вызывает CurrentBlob->GetBufferRef()->Raw()
94   Иначе
96     Объявляет — const FLinearColor LinearColor = CurrentBlob->GetBufferRef()->Raw_Now()->GetAsLinearColor(PixelIndex);
98     Если (NodeDescriptor.Format == BufferFormat::Byte)
100       Возвращает TVariant<FColor, FLinearColor>(TInPlaceType<FColor>(), LinearColor.ToFColor(IsSRGB()))
102     Возвращает TVariant<FColor, FLinearColor>(TInPlaceType<FLinearColor>(), LinearColor)
106 Возвращает {}
```

<a id="sym-819652"></a>

## FNodeViewer::GetDrawSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 109 · function

```
UE::ImageWidgets::SImageViewport::FDrawSettings FNodeViewer::GetDrawSettings() const
```

AST · строки 109–112

```
111 Возвращает DrawSettings
```

<a id="sym-819653"></a>

## FNodeViewer::GetFormatLabelText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 114 · function

```
FText FNodeViewer::GetFormatLabelText() const
```

AST · строки 114–125

```
116 Если (NodeTexture != nullptr)
118   Возвращает FText::Format(FTextFormat::FromString("{0}_{1} {2}"), FText::FromString(TextureHelper::GetChannelsTextFromItemsPerPoint(NodeDescriptor.ItemsPerPoint)), FText::FromString(BufferDescriptor::FormatToString(NodeDescriptor.Format)), FText::FromString(NodeDescriptor.bIsSRGB ? "(sRGB)" : "(Linear)"))
124 Возвращает LabelText
```

<a id="sym-819654"></a>

## FNodeViewer::IsSingleChannel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 127 · function

```
bool FNodeViewer::IsSingleChannel() const
```

Результат определяет оператор == для левого операнда NodeDescriptor.ItemsPerPoint и правого операнда 1.

AST · строки 127–130

```
129 Возвращает NodeDescriptor.ItemsPerPoint == 1
```

<a id="sym-819655"></a>

## FNodeViewer::SetTexture

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 132 · function

```
void FNodeViewer::SetTexture(const BlobPtr & InBlob,const FLinearColor InClearColor)
```

AST · строки 132–150

```
134 Записывает в NodeTexture значение nullptr
135 Записывает в CurrentBlob значение InBlob
137 Записывает в NodeDescriptor значение {}
138 Записывает в DrawSettings.ClearColor значение InClearColor
140 Если (InBlob)
142   Объявляет — const DeviceBufferPtr Buffer = InBlob->GetBufferRef().GetPtr();
143   Вызывает check(Buffer)
145   Записывает в NodeTexture значение GetTextureFromBuffer(Buffer)
146   Записывает в NodeDescriptor значение Buffer->Descriptor()
148   Вызывает check(NodeDescriptor.Width > 0 && NodeDescriptor.Height > 0)
```

<a id="sym-819656"></a>

## FNodeViewer::SetLabelText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 152 · function

```
void FNodeViewer::SetLabelText(FText InText)
```

Выполняет присваивание LabelText из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в LabelText значение InText
```

<a id="sym-819657"></a>

## FNodeViewer::SetRGBA

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 157 · function

```
void FNodeViewer::SetRGBA(bool bR,bool bG,bool bB,bool bA)
```

AST · строки 157–163

```
159 Записывает в bRGBA[0] значение bR
160 Записывает в bRGBA[1] значение bG
161 Записывает в bRGBA[2] значение bB
162 Записывает в bRGBA[3] значение bA
```

<a id="sym-819658"></a>

## FNodeViewer::SetDrawSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 165 · function

```
void FNodeViewer::SetDrawSettings(const UE::ImageWidgets::SImageViewport::FDrawSettings & InDrawSettings)
```

Выполняет присваивание DrawSettings из InDrawSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в DrawSettings значение InDrawSettings
```

<a id="sym-819659"></a>

## FNodeViewer::DrawTexture

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 170 · function

```
void FNodeViewer::DrawTexture(const FTextureResource * TextureResource,FCanvas * Canvas,const FDrawProperties::FPlacement & Placement,const FDrawProperties::FMip & Mip) const
```

AST · строки 170–185

```
173 Вызывает check(GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)
175 Объявляет — const bool bIsNormalMap = NodeTexture->IsNormalMap();
176 Объявляет — const bool bIsVirtualTexture = NodeTexture->IsCurrentlyVirtualTextured();
178 Объявляет — const TRefCountPtr BatchedElementParameters = new FBatchedElementTexture2DPreviewParameters( Mip.MipLevel, 0, 0, bIsNormalMap, false, false, bIsVirtualTexture, false, Placement.ZoomFactor >= 2.0/*Mip.bUsePointSampling*/);
181 Объявляет — FCanvasTileItem Tile(Placement.Offset, TextureResource, Placement.Size, FLinearColor::White);
182 Записывает в Tile.BatchedElementParameters значение BatchedElementParameters.GetReference()
183 Записывает в Tile.BlendMode значение GetBlendMode()
184 Вызывает Canvas->DrawItem(Tile)
```

<a id="sym-819660"></a>

## FNodeViewer::GetBlendMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 187 · function

```
ESimpleElementBlendMode FNodeViewer::GetBlendMode() const
```

AST · строки 187–213

```
189 Если (NodeTexture)
191   Объявляет — const TEnumAsByte<TextureCompressionSettings>& CompressionSettings = NodeTexture->CompressionSettings;
192   Если (CompressionSettings == TC_Grayscale || CompressionSettings == TC_Alpha)
194     Возвращает SE_BLEND_Opaque
198 Объявляет — int32 Result = SE_BLEND_RGBA_MASK_START;
200 Если (IsSingleChannel())
202   Обновляет Result операцией += с bRGBA[0] * 0b00111
204 Иначе
206   Обновляет Result операцией += с bRGBA[0] * 0b00001
207   Обновляет Result операцией += с bRGBA[1] * 0b00010
208   Обновляет Result операцией += с bRGBA[2] * 0b00100
209   Обновляет Result операцией += с bRGBA[3] * 0b01000
212 Возвращает static_cast<ESimpleElementBlendMode>(Result)
```

<a id="sym-819661"></a>

## FNodeViewer::GetTextureFromBuffer

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 215 · function

```
UTexture * FNodeViewer::GetTextureFromBuffer(const DeviceBufferPtr & Buffer) const
```

AST · строки 215–250

```
217 Объявляет — UTexture* OutTexture = nullptr;
219 Если (const std::shared_ptr<DeviceBuffer_FX> FXBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Buffer))
221   Если (!FXBuffer->IsNull())
223     Объявляет — const TexPtr Tex = FXBuffer->GetTexture();
224     Вызывает check(Tex)
225     Объявляет — UTexture* BufferTexture = Tex->GetTexture();
226     Если (UTextureRenderTarget2D* RenderTarget = Cast<UTextureRenderTarget2D>(BufferTexture))
228       Записывает в OutTexture значение RenderTarget
230     Иначе
230       Если (UTexture2D* Texture2D = Cast<UTexture2D>(BufferTexture))
232         Записывает в OutTexture значение Texture2D
234       Иначе
236         Вызывает UE_LOGF(LogTemp, Warning, "Texture is not a UTexture2D | UTextureRenderTarget2D.")
239   Иначе
241     Вызывает UE_LOGF(LogTemp, Warning, "Buffer is not an FXBuffer.")
244 Иначе
246   Вызывает UE_LOGF(LogTemp, Warning, "BlobTexture failed to find the buffer.")
249 Возвращает OutTexture
```

<a id="sym-819662"></a>

## FNodeViewer::GetNodeTextureNumMips

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 252 · function

```
int32 FNodeViewer::GetNodeTextureNumMips() const
```

AST · строки 252–266

```
255 Ветка препроцессора — #if 0
256   Если (UTexture2D* Texture2D = Cast<UTexture2D>(NodeTexture))
258     Возвращает Texture2D->GetNumMips()
260   Иначе
260     Если (UTextureRenderTarget2D* RenderTarget = Cast<UTextureRenderTarget2D>(NodeTexture))
262       Возвращает RenderTarget->GetNumMips()
265 Возвращает 0
```

<a id="sym-819663"></a>

## FNodeViewer::IsSRGB

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 268 · function

```
bool FNodeViewer::IsSRGB() const
```

AST · строки 268–271

```
270 Возвращает NodeDescriptor.bIsSRGB
```

<a id="sym-819664"></a>

## FPreviewViewerCommands::FPreviewViewerCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 276 · function

```
FPreviewViewerCommands::FPreviewViewerCommands()
```

AST · строки 276–279

```
277 Инициализирует — : TCommands(TEXT("NodePreview"), LOCTEXT("ContextDescription", "Node Preview"), NAME_None, FAppStyle::Get().GetStyleSetName())
278 Пустое тело функции.
```

<a id="sym-819665"></a>

## FPreviewViewerCommands::RegisterCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 281 · function

```
void FPreviewViewerCommands::RegisterCommands()
```

AST · строки 281–284

```
283 Вызывает UI_COMMAND(ToggleLock, "Toggle Node Preview Lock", "Toggles the node preview lock.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::L))
```

<a id="sym-819666"></a>

## STG_NodePreviewWidget::~STG_NodePreviewWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 289 · function

```
STG_NodePreviewWidget::~STG_NodePreviewWidget()
```

Передаёт управление FPreviewViewerCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает FPreviewViewerCommands::Unregister()
```

<a id="sym-819667"></a>

## STG_NodePreviewWidget::GetDrawSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 294 · function

```
UE::ImageWidgets::SImageViewport::FDrawSettings STG_NodePreviewWidget::GetDrawSettings() const
```

Возвращает результат NodeViewer->GetDrawSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает NodeViewer->GetDrawSettings()
```

<a id="sym-819668"></a>

## STG_NodePreviewWidget::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 299 · function

```
void STG_NodePreviewWidget::Construct(const FArguments & InArgs)
```

AST · строки 299–355

```
301 Записывает в NodeViewer значение MakeShared<FNodeViewer>()
303 Вызывает NodeViewer->SetDrawSettings(UE::ImageWidgets::SImageViewport::FDrawSettings{ .ClearColor = FVector3f(0.1f), .bBorderEnabled = false, .bBackgroundColorEnabled = true, .BackgroundColor = FLinearColor::Black, .bBackgroundCheckerEnabled = true})
310 Записывает в OnNodeBlobChanged значение InArgs._OnNodeBlobChanged
312 Вызывает FPreviewViewerCommands::Register()
313 Объявляет — const FPreviewViewerCommands Commands = FPreviewViewerCommands::Get();
314 Записывает в CommandList значение MakeShared<FUICommandList>()
315 Вызывает CommandList->MapAction(Commands.ToggleLock, FExecuteAction::CreateSP(this, &STG_NodePreviewWidget::ToggleLock), FCanExecuteAction::CreateLambda([this] { return NodeViewer->GetCurrentImageInfo().bIsValid; }), FIsActionChecked::CreateLambda([this] { return LockedNode != nullptr; }))
320 Объявляет — const TSharedPtr<FExtender> ToolbarExtender = MakeShared<FExtender>();
321 Вызывает ToolbarExtender->AddToolBarExtension("ToolbarLeft", EExtensionHook::Before, CommandList, FToolBarExtensionDelegate::CreateSP(this, &STG_NodePreviewWidget::AddLockButton))
324 Вызывает ToolbarExtender->AddToolBarExtension("ToolbarRight", EExtensionHook::After, CommandList, FToolBarExtensionDelegate::CreateSP(this, &STG_NodePreviewWidget::AddRGBAButtons))
327 Объявляет — const TSharedPtr<UE::ImageWidgets::SImageViewport::FStatusBarExtender> StatusBarExtender = MakeShared< UE::ImageWidgets::SImageViewport::FStatusBarExtender>();
329 Вызывает StatusBarExtender->AddExtension("StatusBarLeft", EExtensionHook::After, CommandList, UE::ImageWidgets::SImageViewport::FStatusBarExtender::FDelegate::CreateSP(this, &STG_NodePreviewWidget::AddFormatLabel))
332 Если (Viewport)
334   Если (const TSharedPtr<FEditorViewportClient>& ViewportClient = Viewport->GetViewportClient())
336     Если (FEditorModeTools* const ModeTools = ViewportClient->GetModeTools())
338       Вызывает ModeTools->SetSupportsViewportITF(false)
343 Операция — ChildSlot .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(Viewport, UE::ImageWidgets::SImageViewport, NodeViewer.ToSharedRef()) .ToolbarExtender(ToolbarExtender) .StatusBarExtender(StatusBarExtender) .DrawSettings(this,&STG_NodePreviewWidget::GetDrawSettings) .ControllerSettings(UE::ImageWidgets::SImageViewport::FControllerSettings{ .DefaultZoomMode = UE::ImageWidgets::SImageViewport::FControllerSettings::EDefaultZoomMode::Fill }) ]
```

<a id="sym-819669"></a>

## STG_NodePreviewWidget::Construct::__anon8e0a31510502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 317 · function

```
STG_NodePreviewWidget::Construct::__anon8e0a31510502
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Возвращает NodeViewer->GetCurrentImageInfo().bIsValid
```

<a id="sym-819670"></a>

## STG_NodePreviewWidget::Construct::__anon8e0a31510602

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 318 · function

```
STG_NodePreviewWidget::Construct::__anon8e0a31510602
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [this]
318 Возвращает LockedNode != nullptr
```

<a id="sym-819671"></a>

## STG_NodePreviewWidget::SelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 357 · function

```
void STG_NodePreviewWidget::SelectionChanged(UTG_Node * Node)
```

AST · строки 357–367

```
359 Объявляет — const bool bUpdatePreview = LockedNode == nullptr && SelectedNode != Node;
361 Записывает в SelectedNode значение Node
363 Если (bUpdatePreview)
365   Вызывает Update()
```

<a id="sym-819672"></a>

## STG_NodePreviewWidget::NodeDeleted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 369 · function

```
void STG_NodePreviewWidget::NodeDeleted(const UTG_Node * Node)
```

AST · строки 369–387

```
371 Объявляет — const bool bPreviewNodeDeleted = LockedNode == Node || (LockedNode == nullptr && SelectedNode == Node);
373 Если (LockedNode == Node)
375   Записывает в LockedNode значение nullptr
378 Если (SelectedNode == Node)
380   Записывает в SelectedNode значение nullptr
383 Если (bPreviewNodeDeleted)
385   Вызывает Update()
```

<a id="sym-819673"></a>

## STG_NodePreviewWidget::Update

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 389 · function

```
void STG_NodePreviewWidget::Update() const
```

AST · строки 389–464

```
391 Объявляет — FTG_Variant Variant;
392 Объявляет — BlobPtr Blob;
393 Объявляет — bool bValidVariant = GetOutputVariantFromNode(Variant);
395 Если (Variant)
397   Объявляет — FIntPoint ImageSize = FIntPoint::ZeroValue;
399   Если (Variant.IsTexture() && Variant.GetTexture() && Variant.GetTexture().RasterBlob)
401     Записывает в Blob значение Variant.GetTexture().RasterBlob
402     Записывает в ImageSize значение FIntPoint {(int32)Blob->GetWidth(), (int32)Blob->GetHeight()}
403     Объявляет — TWeakPtr<FNodeViewer> WeakViewer = NodeViewer;
404     Объявляет — TWeakPtr<UE::ImageWidgets::SImageViewport> WeakViewport = Viewport;
405     Если (Blob->IsTiled())
407       Вызывает Blob->OnFinalise() .then([Blob]() { const TiledBlobPtr BlobTiled = std::static_pointer_cast<TiledBlob>(Blob); return BlobTiled->CombineTiles(false, false); }) .then([WeakViewer, WeakViewport, Blob]() { Util::OnGameThread([WeakViewer, WeakViewport, Blob]() { const auto PinnedViewer = WeakViewer.Pin(); const auto PinnedViewport = WeakViewport.Pin(); if (!PinnedViewer || !PinnedViewport) { return; // widget/editor closed; nothing to do } FIntPoint ImageSize = FIntPoint {(int32)Blob->GetWidth(), (int32)Blob->GetHeight()}; PinnedViewer->SetTexture(Blob); PinnedViewport->ResetZoom(ImageSize); }); })
429     Иначе
431       Вызывает Blob->OnFinalise().then([WeakViewer, Blob]() { Util::OnGameThread([WeakViewer, Blob]() { if (const auto PinnedViewer = WeakViewer.Pin()) { PinnedViewer->SetTexture(Blob); } }); })
443   Иначе
443     Если (Variant.IsColor())
445       Вызывает NodeViewer->SetTexture(nullptr, Variant.GetColor())
447     Иначе
449       Вызывает NodeViewer->SetTexture(nullptr, FLinearColor::Black)
452   Вызывает NodeViewer->SetLabelText(GetLabelText(Variant, bValidVariant))
453   Вызывает Viewport->ResetZoom(ImageSize)
454   Объявляет — [[maybe_unused]] bool Result = OnNodeBlobChanged.ExecuteIfBound(Blob);
456   Завершает вызов без значения
460 Вызывает NodeViewer->SetTexture(nullptr)
463 Объявляет — [[maybe_unused]] bool Result = OnNodeBlobChanged.ExecuteIfBound(Blob);
```

<a id="sym-819674"></a>

## STG_NodePreviewWidget::Update::__anon8e0a31510702

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 409 · function

```
STG_NodePreviewWidget::Update::__anon8e0a31510702()
```

Лямбда AST · строки 409–412

```
408 Захват лямбды — [Blob]
410 Объявляет — const TiledBlobPtr BlobTiled = std::static_pointer_cast<TiledBlob>(Blob);
411 Возвращает BlobTiled->CombineTiles(false, false)
```

<a id="sym-819675"></a>

## STG_NodePreviewWidget::Update::__anon8e0a31510802

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 414 · function

```
STG_NodePreviewWidget::Update::__anon8e0a31510802()
```

Лямбда AST · строки 414–427

```
413 Захват лямбды — [WeakViewer, WeakViewport, Blob]
415 Вызывает Util::OnGameThread([WeakViewer, WeakViewport, Blob]() { const auto PinnedViewer = WeakViewer.Pin(); const auto PinnedViewport = WeakViewport.Pin(); if (!PinnedViewer || !PinnedViewport) { return; // widget/editor closed; nothing to do } FIntPoint ImageSize = FIntPoint {(int32)Blob->GetWidth(), (int32)Blob->GetHeight()}; PinnedViewer->SetTexture(Blob); PinnedViewport->ResetZoom(ImageSize); })
```

<a id="sym-819676"></a>

## STG_NodePreviewWidget::Update::__anon8e0a31510802::__anon8e0a31510902

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 416 · function

```
STG_NodePreviewWidget::Update::__anon8e0a31510802::__anon8e0a31510902()
```

Лямбда AST · строки 416–426

```
415 Захват лямбды — [WeakViewer, WeakViewport, Blob]
417 Объявляет — const auto PinnedViewer = WeakViewer.Pin();
418 Объявляет — const auto PinnedViewport = WeakViewport.Pin();
419 Если (!PinnedViewer || !PinnedViewport)
421   Завершает вызов без значения
423 Объявляет — FIntPoint ImageSize = FIntPoint {(int32)Blob->GetWidth(), (int32)Blob->GetHeight()};
424 Вызывает PinnedViewer->SetTexture(Blob)
425 Вызывает PinnedViewport->ResetZoom(ImageSize)
```

<a id="sym-819677"></a>

## STG_NodePreviewWidget::Update::__anon8e0a31510a02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 432 · function

```
STG_NodePreviewWidget::Update::__anon8e0a31510a02()
```

Лямбда AST · строки 432–440

```
431 Захват лямбды — [WeakViewer, Blob]
433 Вызывает Util::OnGameThread([WeakViewer, Blob]() { if (const auto PinnedViewer = WeakViewer.Pin()) { PinnedViewer->SetTexture(Blob); } })
```

<a id="sym-819678"></a>

## STG_NodePreviewWidget::Update::__anon8e0a31510a02::__anon8e0a31510b02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 434 · function

```
STG_NodePreviewWidget::Update::__anon8e0a31510a02::__anon8e0a31510b02()
```

Лямбда AST · строки 434–439

```
433 Захват лямбды — [WeakViewer, Blob]
435 Если (const auto PinnedViewer = WeakViewer.Pin())
437   Вызывает PinnedViewer->SetTexture(Blob)
```

<a id="sym-819679"></a>

## STG_NodePreviewWidget::GetOutputVariantFromNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 466 · function

```
bool STG_NodePreviewWidget::GetOutputVariantFromNode(FTG_Variant & OutVariant) const
```

AST · строки 466–486

```
468 Объявляет — const UTG_Node* PreviewNode = LockedNode ? LockedNode : SelectedNode;
471 Объявляет — TArray<FTG_Variant> OutVariants;
472 Объявляет — TArray<FName>* OutNames = nullptr;
474 Если (PreviewNode)
476   Вызывает PreviewNode->GetAllOutputValues(OutVariants, OutNames)
478   Если (!OutVariants.IsEmpty())
480     Записывает в OutVariant значение OutVariants[0]
481     Возвращает true
485 Возвращает false
```

<a id="sym-819680"></a>

## STG_NodePreviewWidget::GetLabelText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 488 · function

```
FText STG_NodePreviewWidget::GetLabelText(FTG_Variant & InVariant,bool bValidVariant) const
```

AST · строки 488–520

```
490 Объявляет — const UTG_Node* PreviewNode = LockedNode ? LockedNode : SelectedNode;
491 Объявляет — const bool bInValidTexture = InVariant.IsTexture() && InVariant.GetTexture() && !InVariant.GetTexture()->IsValid();
492 Объявляет — const FText PreviewNotAvailable = FText::FromString("Node preview is not available");
494 Если (!PreviewNode)
496   Возвращает FText::FromString("Select a node to preview")
498 Иначе
498   Если (!bValidVariant)
500     Возвращает PreviewNotAvailable
502   Иначе
502     Если (InVariant.IsColor())
504       Возвращает FText::FromString("Color " + InVariant.GetColor().ToFColor(false).ToString())
506     Иначе
506       Если (InVariant.IsVector())
508         Возвращает FText::FromString("Vector (" + InVariant.GetVector().ToString() + ")")
510       Иначе
510         Если (InVariant.IsScalar())
512           Возвращает FText::FromString(FString::Printf(TEXT("Scalar (%0.3f)"), InVariant.GetScalar()))
514         Иначе
514           Если (bInValidTexture)
516             Возвращает FText::FromString("Texture is not valid")
519 Возвращает PreviewNotAvailable
```

<a id="sym-819681"></a>

## STG_NodePreviewWidget::OnKeyDown

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 522 · function

```
FReply STG_NodePreviewWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 522–530

```
524 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
526   Возвращает FReply::Handled()
529 Возвращает FReply::Unhandled()
```

<a id="sym-819682"></a>

## STG_NodePreviewWidget::AddFormatLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 532 · function

```
void STG_NodePreviewWidget::AddFormatLabel(SHorizontalBox & HorizontalBox)
```

AST · строки 532–540

```
534 Операция — HorizontalBox.AddSlot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Raw(NodeViewer.Get(), &FNodeViewer::GetFormatLabelText) ]
```

<a id="sym-819683"></a>

## STG_NodePreviewWidget::AddLockButton

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 542 · function

```
void STG_NodePreviewWidget::AddLockButton(FToolBarBuilder & ToolbarBuilder) const
```

AST · строки 542–553

```
544 Объявляет — auto GetLockButtonImage = [this] { return FSlateIcon(FAppStyle::Get().GetStyleSetName(), LockedNode ? "PropertyWindow.Locked" : "PropertyWindow.Unlocked"); };
549 Вызывает ToolbarBuilder.AddToolBarButton(FPreviewViewerCommands::Get().ToggleLock, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::CreateLambda(GetLockButtonImage))
552 Вызывает ToolbarBuilder.AddSeparator()
```

<a id="sym-819684"></a>

## STG_NodePreviewWidget::AddLockButton::__anon8e0a31510c02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 545 · function

```
STG_NodePreviewWidget::AddLockButton::__anon8e0a31510c02
```

Лямбда AST · строки 545–547

```
544 Захват лямбды — [this]
546 Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), LockedNode ? "PropertyWindow.Locked" : "PropertyWindow.Unlocked")
```

<a id="sym-819685"></a>

## STG_NodePreviewWidget::AddRGBAButtons

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 555 · function

```
void STG_NodePreviewWidget::AddRGBAButtons(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 555–608

```
557 Вызывает ToolbarBuilder.AddSeparator()
559 Объявляет — auto GetTextButton = [this](const FString& Label, const FCheckBoxStyle* ButtonStyle, bool& bChecked) { return SNew(SCheckBox) .Style(ButtonStyle) .IsEnabled_Lambda([this, &bChecked] { return NodeViewer->GetCurrentImageInfo().bIsValid && (&bChecked == &bRGBA[0] || !NodeViewer->IsSingleChannel()); }) .IsChecked(bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([&bChecked, this](const ECheckBoxState State) { bChecked = State == ECheckBoxState::Checked; NodeViewer->SetRGBA(bRGBA[0], bRGBA[1], bRGBA[2], bRGBA[3]); }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("EditorViewportToolBar.Font")) .Text(FText::FromString(Label)) ]; };
581 Объявляет — const FCheckBoxStyle* ButtonStyleStart = &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Start");
582 Объявляет — const FCheckBoxStyle* ButtonStyleMiddle = &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Middle");
583 Объявляет — const FCheckBoxStyle* ButtonStyleEnd = &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.End");
585 Объявляет — const TSharedRef<SHorizontalBox> RGBA = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ GetTextButton("R", ButtonStyleStart, bRGBA[0]) ] + SHorizontalBox::Slot() .AutoWidth() [ GetTextButton("G", ButtonStyleMiddle, bRGBA[1]) ] + SHorizontalBox::Slot() .AutoWidth() [ GetTextButton("B", ButtonStyleMiddle, bRGBA[2]) ] + SHorizontalBox::Slot() .AutoWidth() [ GetTextButton("A", ButtonStyleEnd, bRGBA[3]) ];
607 Вызывает ToolbarBuilder.AddToolBarWidget(RGBA)
```

<a id="sym-819686"></a>

## STG_NodePreviewWidget::AddRGBAButtons::__anon8e0a31510d02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 560 · function

```
STG_NodePreviewWidget::AddRGBAButtons::__anon8e0a31510d02(const FString& Label, const FCheckBoxStyle* ButtonStyle, bool& bChecked)
```

Лямбда AST · строки 560–579

```
559 Захват лямбды — [this]
561 Возвращает SNew(SCheckBox) .Style(ButtonStyle) .IsEnabled_Lambda([this, &bChecked] { return NodeViewer->GetCurrentImageInfo().bIsValid && (&bChecked == &bRGBA[0] || !NodeViewer->IsSingleChannel()); }) .IsChecked(bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([&bChecked, this](const ECheckBoxState State) { bChecked = State == ECheckBoxState::Checked; NodeViewer->SetRGBA(bRGBA[0], bRGBA[1], bRGBA[2], bRGBA[3]); }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("EditorViewportToolBar.Font")) .Text(FText::FromString(Label)) ]
```

<a id="sym-819687"></a>

## STG_NodePreviewWidget::AddRGBAButtons::__anon8e0a31510d02::__anon8e0a31510e02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 564 · function

```
STG_NodePreviewWidget::AddRGBAButtons::__anon8e0a31510d02::__anon8e0a31510e02
```

Лямбда AST · строки 564–567

```
563 Захват лямбды — [this, &bChecked]
565 Возвращает NodeViewer->GetCurrentImageInfo().bIsValid && (&bChecked == &bRGBA[0] || !NodeViewer->IsSingleChannel())
```

<a id="sym-819688"></a>

## STG_NodePreviewWidget::AddRGBAButtons::__anon8e0a31510d02::__anon8e0a31510f02

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 570 · function

```
STG_NodePreviewWidget::AddRGBAButtons::__anon8e0a31510d02::__anon8e0a31510f02(const ECheckBoxState State)
```

Лямбда AST · строки 570–573

```
569 Захват лямбды — [&bChecked, this]
571 Записывает в bChecked значение State == ECheckBoxState::Checked
572 Вызывает NodeViewer->SetRGBA(bRGBA[0], bRGBA[1], bRGBA[2], bRGBA[3])
```

<a id="sym-819689"></a>

## STG_NodePreviewWidget::ToggleLock

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.cpp, строка 610 · function

```
void STG_NodePreviewWidget::ToggleLock()
```

AST · строки 610–627

```
612 Если (LockedNode)
614   Объявляет — const bool bUpdatePreview = SelectedNode != LockedNode;
616   Записывает в LockedNode значение nullptr
618   Если (bUpdatePreview)
620     Вызывает Update()
623 Иначе
625   Записывает в LockedNode значение SelectedNode
```

<a id="sym-819690"></a>

## FNodeViewer::GetCurrentImageInfo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 29 · prototype

```
FImageInfo FNodeViewer::GetCurrentImageInfo() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819644)

Комментарий исходника

```
IImageViewer overrides - begin
```

<a id="sym-819691"></a>

## FNodeViewer::DrawCurrentImage

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 30 · prototype

```
void FNodeViewer::DrawCurrentImage(FViewport * Viewport,FCanvas * Canvas,const FDrawProperties & Properties)
```

[Разбор связанной реализации](symbols-0820.md#sym-819649)

<a id="sym-819692"></a>

## FNodeViewer::GetCurrentImagePixelColor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 31 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> FNodeViewer::GetCurrentImagePixelColor(FIntPoint PixelCoords,int32 MipIndex) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819651)

<a id="sym-819693"></a>

## FNodeViewer::OnImageSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 32 · function

```
void FNodeViewer::OnImageSelected(const FGuid & ImageGuid)
```

Границы Ctags · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-819694"></a>

## FNodeViewer::IsValidImage

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 33 · function

```
bool FNodeViewer::IsValidImage(const FGuid & Guid) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-819695"></a>

## FNodeViewer::GetImageName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 34 · function

```
FText FNodeViewer::GetImageName(const FGuid & Guid) const
```

AST · строки 34–34

```
34 Возвращает {}
```

<a id="sym-819696"></a>

## FNodeViewer::GetFormatLabelText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 38 · prototype

```
FText FNodeViewer::GetFormatLabelText() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819653)

Комментарий исходника

```
Returns the format label for the status bar
```

<a id="sym-819697"></a>

## FNodeViewer::IsSingleChannel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 41 · prototype

```
bool FNodeViewer::IsSingleChannel() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819654)

Комментарий исходника

```
Indicates that a node is single channel, i.e. grayscale.
```

<a id="sym-819698"></a>

## FNodeViewer::SetTexture

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 44 · prototype

```
void FNodeViewer::SetTexture(const BlobPtr & InBlob,FLinearColor InClearColor=FLinearColor (0.1f,0.1f,0.1f,1))
```

[Разбор связанной реализации](symbols-0820.md#sym-819655)

Комментарий исходника

```
Sets the node buffer to a given node.
```

<a id="sym-819699"></a>

## FNodeViewer::UpdateTexture

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 45 · prototype

```
void FNodeViewer::UpdateTexture()
```

[Разбор связанной реализации](symbols-0820.md#sym-819645)

<a id="sym-819700"></a>

## FNodeViewer::SetLabelText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 48 · prototype

```
void FNodeViewer::SetLabelText(FText InText)
```

[Разбор связанной реализации](symbols-0820.md#sym-819656)

Комментарий исходника

```
Sets the label text.
```

<a id="sym-819701"></a>

## FNodeViewer::SetRGBA

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 51 · prototype

```
void FNodeViewer::SetRGBA(bool bR,bool bG,bool bB,bool bA)
```

[Разбор связанной реализации](symbols-0820.md#sym-819657)

Комментарий исходника

```
Toggles RGBA components for display.
```

<a id="sym-819702"></a>

## FNodeViewer::SetDrawSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 54 · prototype

```
void FNodeViewer::SetDrawSettings(const UE::ImageWidgets::SImageViewport::FDrawSettings & InDrawSettings)
```

[Разбор связанной реализации](symbols-0820.md#sym-819658)

Комментарий исходника

```
Sets the required Draw settings for the viewport.
```

<a id="sym-819703"></a>

## FNodeViewer::GetDrawSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 57 · prototype

```
UE::ImageWidgets::SImageViewport::FDrawSettings FNodeViewer::GetDrawSettings() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819652)

Комментарий исходника

```
Returns the Draw settings for the viewport.
```

<a id="sym-819704"></a>

## FNodeViewer::DrawTexture

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 60 · prototype

```
void FNodeViewer::DrawTexture(const FTextureResource * TextureResource,FCanvas * Canvas,const FDrawProperties::FPlacement & TilePlacementInfo,const FDrawProperties::FMip & Mip) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819659)

Комментарий исходника

```
Draws the node texture in the viewport
```

<a id="sym-819705"></a>

## FNodeViewer::GetBlendMode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 64 · prototype

```
ESimpleElementBlendMode FNodeViewer::GetBlendMode() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819660)

Комментарий исходника

```
Determines the blend mode based on the node texture and the RGBA toggles.
```

<a id="sym-819706"></a>

## FNodeViewer::GetTextureFromBuffer

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 67 · prototype

```
UTexture * FNodeViewer::GetTextureFromBuffer(const DeviceBufferPtr & Buffer) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819661)

Комментарий исходника

```
Retrieves the texture  from a given node buffer.
```

<a id="sym-819707"></a>

## FNodeViewer::GetNodeTextureNumMips

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 70 · prototype

```
int32 FNodeViewer::GetNodeTextureNumMips() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819662)

Комментарий исходника

```
Returns the num mips for node texture
```

<a id="sym-819708"></a>

## FNodeViewer::IsSRGB

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 73 · prototype

```
bool FNodeViewer::IsSRGB() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819663)

Комментарий исходника

```
Indicates that a node is in sRGB format.
```

<a id="sym-819709"></a>

## STG_NodePreviewWidget::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 100 · prototype

```
STG_NodePreviewWidget::DECLARE_DELEGATE_OneParam(FOnNodeBlobChanged,BlobPtr Blob)
```

Явное объявление · строки 100–100

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNodeBlobChanged,BlobPtr Blob). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-819710"></a>

## STG_NodePreviewWidget::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 102 · function

```
STG_NodePreviewWidget::SLATE_BEGIN_ARGS(STG_NodePreviewWidget)
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-819711"></a>

## STG_NodePreviewWidget::SLATE_EVENT

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 107 · prototype

```
STG_NodePreviewWidget::SLATE_EVENT(FOnNodeBlobChanged,OnNodeBlobChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Callback to notify about the node preview texture having changed.
```

<a id="sym-819712"></a>

## STG_NodePreviewWidget::GetDrawSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 112 · prototype

```
UE::ImageWidgets::SImageViewport::FDrawSettings STG_NodePreviewWidget::GetDrawSettings() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819667)

<a id="sym-819713"></a>

## STG_NodePreviewWidget::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 113 · prototype

```
void STG_NodePreviewWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819668)

<a id="sym-819714"></a>

## STG_NodePreviewWidget::SelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 116 · prototype

```
void STG_NodePreviewWidget::SelectionChanged(UTG_Node * Node)
```

[Разбор связанной реализации](symbols-0820.md#sym-819671)

Комментарий исходника

```
Notify the preview about the node selection having changed.
```

<a id="sym-819715"></a>

## STG_NodePreviewWidget::NodeDeleted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 119 · prototype

```
void STG_NodePreviewWidget::NodeDeleted(const UTG_Node * Node)
```

[Разбор связанной реализации](symbols-0820.md#sym-819672)

Комментарий исходника

```
Notify the preview about a node being deleted.
```

<a id="sym-819716"></a>

## STG_NodePreviewWidget::Update

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 122 · prototype

```
void STG_NodePreviewWidget::Update() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819673)

Комментарий исходника

```
Trigger an update of the node preview after the displayed contents changed.
```

<a id="sym-819717"></a>

## STG_NodePreviewWidget::GetOutputVariantFromNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 124 · prototype

```
bool STG_NodePreviewWidget::GetOutputVariantFromNode(FTG_Variant & OutVariant) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819679)

<a id="sym-819718"></a>

## STG_NodePreviewWidget::GetLabelText

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 127 · prototype

```
FText STG_NodePreviewWidget::GetLabelText(FTG_Variant & InVariant,bool bValidVariant) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819680)

Комментарий исходника

```
Get the label text for the node preview
```

<a id="sym-819719"></a>

## STG_NodePreviewWidget::OnKeyDown

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 130 · prototype

```
FReply STG_NodePreviewWidget::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819681)

Комментарий исходника

```
SWidget overrides - begin
```

<a id="sym-819720"></a>

## STG_NodePreviewWidget::AddFormatLabel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 135 · prototype

```
void STG_NodePreviewWidget::AddFormatLabel(SHorizontalBox & HorizontalBox)
```

[Разбор связанной реализации](symbols-0820.md#sym-819682)

Комментарий исходника

```
Add toolbar and status bar extensions to the viewport.
```

<a id="sym-819721"></a>

## STG_NodePreviewWidget::AddLockButton

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 136 · prototype

```
void STG_NodePreviewWidget::AddLockButton(FToolBarBuilder & ToolbarBuilder) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819683)

<a id="sym-819722"></a>

## STG_NodePreviewWidget::AddRGBAButtons

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 137 · prototype

```
void STG_NodePreviewWidget::AddRGBAButtons(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0820.md#sym-819685)

<a id="sym-819723"></a>

## STG_NodePreviewWidget::ToggleLock

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_NodePreview.h, строка 140 · prototype

```
void STG_NodePreviewWidget::ToggleLock()
```

[Разбор связанной реализации](symbols-0820.md#sym-819689)

Комментарий исходника

```
Toggles the node preview lock based on the lock button extension in the viewport toolbar.
```

<a id="sym-819724"></a>

## STG_OutputSelectionDlg::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.cpp, строка 18 · function

```
void STG_OutputSelectionDlg::Construct(const FArguments & InArgs)
```

AST · строки 18–69

```
20 Записывает в EdGraph значение InArgs._EdGraph
21 Вызывает SWindow::Construct(SWindow::FArguments() .Title(InArgs._Title) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(350, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2, 2, 2, 4) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(ScrollBox,SScrollBox) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8.f, 16.f) [ SNew(SUniformGridPanel) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) + SUniformGridPanel::Slot(0, 0) [ SNew(SPrimaryButton) .Text(LOCTEXT("Export", "Export")) .OnClicked(this, &STG_OutputSelectionDlg::OnButtonClick, EAppReturnType::Ok) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &STG_OutputSelectionDlg::OnButtonClick, EAppReturnType::Cancel) ] ] ])
68 Вызывает AddExportItems()
```

<a id="sym-819725"></a>

## STG_OutputSelectionDlg::AddExportItems

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.cpp, строка 70 · function

```
void STG_OutputSelectionDlg::AddExportItems()
```

AST · строки 70–152

```
72 Вызывает ScrollBox->ClearChildren()
73 Объявляет — UTG_EdGraph* TGEdGraph = Cast<UTG_EdGraph>(EdGraph);
74 Вызывает TGEdGraph->TextureGraph->Graph()->ForEachNodes([this](const UTG_Node* Node, uint32 Index) { UTG_Expression_Output* TargetExpression = Cast<UTG_Expression_Output>(Node->GetExpression()); if (TargetExpression) { FTG_OutputSettings& OutputSetting = TargetExpression->OutputSettings; auto OutPinIds = Node->GetOutputPinIds(); for (auto Id : OutPinIds) { //This is a work around for checking the type of the output //Probably we need to have a better solution for checking output type auto Pin = Node->GetGraph()->GetPin(Id); FName OutputName = Pin->GetAliasName(); FTG_Variant Variant; Pin->GetValue(Variant); TSharedPtr<SWidget> ThumbnailWidget; if (Variant.IsTexture()) { TSharedPtr<STG_NodeThumbnail> NodeThumbnail = SNew(STG_NodeThumbnail); TiledBlobPtr CachedThumb = EdGraph->GetCachedThumbBlob(Id); if(!CachedThumb) { CachedThumb = TextureHelper::GetBlack(); } if (CachedThumb->IsFinalised()) { if (NodeThumbnail.IsValid()) { NodeThumbnail->UpdateBlob(CachedThumb); } } ThumbnailWidget = NodeThumbnail; } // else if color do something else if (Variant.IsColor()) { FLinearColor ColorValue; Pin->GetValue(ColorValue); ThumbnailWidget = SNew(SColorBlock) .Color(ColorValue); } else if(Variant.IsVector()) { FVector4f Vector; Pin->GetValue(Vector); ThumbnailWidget = SNew(SColorBlock) .Color(Vector); } else if (Variant.IsScalar()) { float Scalar; Pin->GetValue(Scalar); ThumbnailWidget = SNew(SColorBlock) .Color(FLinearColor(Scalar, Scalar, Scalar, 1)); } ScrollBox->AddSlot() .Padding(5) [ SNew(STG_OutputSelector) .Name(FText::FromString(OutputName.ToString())) .ThumbnailWidget(ThumbnailWidget) .OnOutputSelectionChanged(this, &STG_OutputSelectionDlg::OnOutputSelectionChanged) .bIsSelected(TargetExpression->GetShouldExport()) ]; ScrollBox->AddSlot() [ SNew(SSeparator) .Thickness(1) ]; } } })
```

<a id="sym-819726"></a>

## STG_OutputSelectionDlg::AddExportItems::__anona0b6ed770102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.cpp, строка 75 · function

```
STG_OutputSelectionDlg::AddExportItems::__anona0b6ed770102(const UTG_Node* Node, uint32 Index)
```

Лямбда AST · строки 75–151

```
74 Захват лямбды — [this]
76 Объявляет — UTG_Expression_Output* TargetExpression = Cast<UTG_Expression_Output>(Node->GetExpression());
77 Если (TargetExpression)
79   Объявляет — FTG_OutputSettings& OutputSetting = TargetExpression->OutputSettings;
80   Объявляет — auto OutPinIds = Node->GetOutputPinIds();
81   Перебор — for (auto Id : OutPinIds)
85     Объявляет — auto Pin = Node->GetGraph()->GetPin(Id);
87     Объявляет — FName OutputName = Pin->GetAliasName();
89     Объявляет — FTG_Variant Variant;
90     Вызывает Pin->GetValue(Variant)
91     Объявляет — TSharedPtr<SWidget> ThumbnailWidget;
92     Если (Variant.IsTexture())
94       Объявляет — TSharedPtr<STG_NodeThumbnail> NodeThumbnail = SNew(STG_NodeThumbnail);
95       Объявляет — TiledBlobPtr CachedThumb = EdGraph->GetCachedThumbBlob(Id);
97       Если (!CachedThumb)
99         Записывает в CachedThumb значение TextureHelper::GetBlack()
102       Если (CachedThumb->IsFinalised())
104         Если (NodeThumbnail.IsValid())
106           Вызывает NodeThumbnail->UpdateBlob(CachedThumb)
110       Записывает в ThumbnailWidget значение NodeThumbnail
113     Иначе
113       Если (Variant.IsColor())
115         Объявляет — FLinearColor ColorValue;
116         Вызывает Pin->GetValue(ColorValue)
117         Записывает в ThumbnailWidget значение SNew(SColorBlock) .Color(ColorValue)
120       Иначе
120         Если (Variant.IsVector())
122           Объявляет — FVector4f Vector;
123           Вызывает Pin->GetValue(Vector)
124           Записывает в ThumbnailWidget значение SNew(SColorBlock) .Color(Vector)
127         Иначе
127           Если (Variant.IsScalar())
129             Объявляет — float Scalar;
130             Вызывает Pin->GetValue(Scalar)
131             Записывает в ThumbnailWidget значение SNew(SColorBlock) .Color(FLinearColor(Scalar, Scalar, Scalar, 1))
135     Операция — ScrollBox->AddSlot() .Padding(5) [ SNew(STG_OutputSelector) .Name(FText::FromString(OutputName.ToString())) .ThumbnailWidget(ThumbnailWidget) .OnOutputSelectionChanged(this, &STG_OutputSelectionDlg::OnOutputSelectionChanged) .bIsSelected(TargetExpression->GetShouldExport()) ]
144     Операция — ScrollBox->AddSlot() [ SNew(SSeparator) .Thickness(1) ]
```

<a id="sym-819727"></a>

## STG_OutputSelectionDlg::OnButtonClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.cpp, строка 153 · function

```
FReply STG_OutputSelectionDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 153–167

```
155 Записывает в UserResponse значение ButtonID
156 Если (ButtonID == EAppReturnType::Cancel || ButtonID == EAppReturnType::Ok)
159   Вызывает RequestDestroyWindow()
161 Иначе
164   Записывает в UserResponse значение EAppReturnType::Cancel
166 Возвращает FReply::Handled()
```

<a id="sym-819728"></a>

## STG_OutputSelectionDlg::ShowModal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.cpp, строка 168 · function

```
EAppReturnType::Type STG_OutputSelectionDlg::ShowModal()
```

AST · строки 168–172

```
170 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
171 Возвращает UserResponse
```

<a id="sym-819729"></a>

## STG_OutputSelectionDlg::OnOutputSelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.cpp, строка 173 · function

```
void STG_OutputSelectionDlg::OnOutputSelectionChanged(const FString ItemName,ECheckBoxState NewState)
```

AST · строки 173–191

```
175 Объявляет — UTG_EdGraph* TGEdGraph = Cast<UTG_EdGraph>(EdGraph);
176 Вызывает TGEdGraph->TextureGraph->Graph()->ForEachNodes([=](const UTG_Node* Node, uint32 Index) { UTG_Expression_Output* TargetExpression = Cast<UTG_Expression_Output>(Node->GetExpression()); if (TargetExpression) { UTG_Pin* Pin = Node->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, Output)); FName OutputName = Pin->GetAliasName(); if (OutputName == ItemName) { TargetExpression->SetShouldExport( NewState == ECheckBoxState::Checked); } } })
```

<a id="sym-819730"></a>

## STG_OutputSelectionDlg::OnOutputSelectionChanged::__anona0b6ed770202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.cpp, строка 177 · function

```
STG_OutputSelectionDlg::OnOutputSelectionChanged::__anona0b6ed770202(const UTG_Node* Node, uint32 Index)
```

Лямбда AST · строки 177–190

```
176 Захват лямбды — [=]
178 Объявляет — UTG_Expression_Output* TargetExpression = Cast<UTG_Expression_Output>(Node->GetExpression());
179 Если (TargetExpression)
181   Объявляет — UTG_Pin* Pin = Node->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, Output));
183   Объявляет — FName OutputName = Pin->GetAliasName();
185   Если (OutputName == ItemName)
187     Вызывает TargetExpression->SetShouldExport( NewState == ECheckBoxState::Checked)
```

<a id="sym-819731"></a>

## STG_OutputSelectionDlg::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.h, строка 14 · function

```
STG_OutputSelectionDlg::SLATE_BEGIN_ARGS(STG_OutputSelectionDlg)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-819732"></a>

## STG_OutputSelectionDlg::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.h, строка 22 · prototype

```
void STG_OutputSelectionDlg::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819724)

<a id="sym-819733"></a>

## STG_OutputSelectionDlg::ShowModal

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.h, строка 25 · prototype

```
EAppReturnType::Type STG_OutputSelectionDlg::ShowModal()
```

[Разбор связанной реализации](symbols-0820.md#sym-819728)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-819734"></a>

## STG_OutputSelectionDlg::OnButtonClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.h, строка 28 · prototype

```
FReply STG_OutputSelectionDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0820.md#sym-819727)

<a id="sym-819735"></a>

## STG_OutputSelectionDlg::AddExportItems

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.h, строка 35 · prototype

```
void STG_OutputSelectionDlg::AddExportItems()
```

[Разбор связанной реализации](symbols-0820.md#sym-819725)

<a id="sym-819736"></a>

## STG_OutputSelectionDlg::OnOutputSelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelectionDlg.h, строка 36 · prototype

```
void STG_OutputSelectionDlg::OnOutputSelectionChanged(const FString ItemName,ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0820.md#sym-819729)

<a id="sym-819737"></a>

## STG_OutputSelector::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelector.cpp, строка 8 · function

```
void STG_OutputSelector::Construct(const FArguments & InArgs)
```

AST · строки 8–56

```
10 Записывает в OnOutputSelectionChanged значение InArgs._OnOutputSelectionChanged
11 Записывает в bIsSelected значение InArgs._bIsSelected
12 Объявляет — auto& Name = InArgs._Name;
14 Объявляет — auto OnSelectionChanged = [this, Name](ECheckBoxState NewState) { bIsSelected = NewState == ECheckBoxState::Checked; OnOutputSelectionChanged.ExecuteIfBound(Name.ToString(), NewState); };
20 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SCheckBox) .IsChecked(this, &STG_OutputSelector::OnCheckBoxState) .OnCheckStateChanged_Lambda(OnSelectionChanged) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5) .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(32) .HeightOverride(32) [ InArgs._ThumbnailWidget.ToSharedRef() ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5) [ SNew(STextBlock) .Text(InArgs._Name) ] ] ] ]
```

<a id="sym-819738"></a>

## STG_OutputSelector::Construct::__anon2d93967b0102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelector.cpp, строка 15 · function

```
STG_OutputSelector::Construct::__anon2d93967b0102(ECheckBoxState NewState)
```

Лямбда AST · строки 15–18

```
14 Захват лямбды — [this, Name]
16 Записывает в bIsSelected значение NewState == ECheckBoxState::Checked
17 Вызывает OnOutputSelectionChanged.ExecuteIfBound(Name.ToString(), NewState)
```

<a id="sym-819739"></a>

## STG_OutputSelector::OnCheckBoxState

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelector.cpp, строка 58 · function

```
ECheckBoxState STG_OutputSelector::OnCheckBoxState() const
```

Выбирает возвращаемое выражение по условию bIsSelected. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 58–61

```
60 Возвращает bIsSelected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-819740"></a>

## STG_OutputSelector::DECLARE_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelector.h, строка 12 · prototype

```
STG_OutputSelector::DECLARE_DELEGATE_TwoParams(FOnOutputSelectionChanged,const FString ItemName,ECheckBoxState NewState)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOutputSelectionChanged,const FString ItemName,ECheckBoxState NewState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-819741"></a>

## STG_OutputSelector::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelector.h, строка 14 · function

```
STG_OutputSelector::SLATE_BEGIN_ARGS(STG_OutputSelector)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-819742"></a>

## STG_OutputSelector::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelector.h, строка 23 · prototype

```
void STG_OutputSelector::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819737)

<a id="sym-819743"></a>

## STG_OutputSelector::OnCheckBoxState

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_OutputSelector.h, строка 24 · prototype

```
ECheckBoxState STG_OutputSelector::OnCheckBoxState() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819739)

<a id="sym-819744"></a>

## STG_PaletteItem::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 23 · function

```
void STG_PaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData)
```

AST · строки 23–82

```
25 Вызывает check(InCreateData->Action.IsValid())
27 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
28 Записывает в ActionPtr значение InCreateData->Action
29 Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
31 Объявляет — const FSlateBrush* IconBrush = GetIconBrush();
32 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
33 Объявляет — FText IconToolTip = GraphAction->GetCategory();
34 Объявляет — bool bIsReadOnly = false;
36 Объявляет — TSharedRef<SWidget> IconWidget = CreateIconWidget(IconToolTip, IconBrush, IconColor);
37 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget(InCreateData, bIsReadOnly);
38 Вызывает InlineRenameWidget->SetOverflowPolicy(ETextOverflowPolicy::Ellipsis)
40 Объявляет — auto NameAreaBackground = FAppStyle::Get().GetBrush(FName("ContentBrowser.AssetTileItem.NameAreaBackground"));
41 Объявляет — const int IconWidth = 22;
42 Объявляет — const int IconHeight = 22;
44 Операция — this->ChildSlot [ SNew(SHorizontalBox) .ToolTipText(InCreateData->Action->GetTooltipDescription()) //Icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .Padding(3) .WidthOverride(IconWidth) .HeightOverride(IconHeight) [ IconWidget ] ] + SHorizontalBox::Slot() .Padding(8, 0, 0, 0) .HAlign(HAlign_Left) .AutoWidth() [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .Text(InCreateData->Action->GetMenuDescription()) //.HighlightText(InArgs._HighlightText) ] ]
```

<a id="sym-819745"></a>

## STG_PaletteItem::GetIconBrushName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 84 · function

```
FString STG_PaletteItem::GetIconBrushName()
```

AST · строки 84–88

```
86 Объявляет — FString ActionName = ActionPtr.Pin()->GetCategory().ToString();
87 Возвращает "TG_Editor.Palette." + ActionName + "_Colored"
```

<a id="sym-819746"></a>

## STG_PaletteItem::GetDefaultIconBrushName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 90 · function

```
FString STG_PaletteItem::GetDefaultIconBrushName()
```

AST · строки 90–93

```
92 Возвращает "TG_Editor.Palette.Default_Colored"
```

<a id="sym-819747"></a>

## STG_PaletteItem::GetIconBrush

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 95 · function

```
const FSlateBrush * STG_PaletteItem::GetIconBrush()
```

AST · строки 95–104

```
97 Если (FTG_Style::Get().HasKey(FName(GetIconBrushName())))
99   Объявляет — const FSlateBrush* IconBrush = FTG_Style::Get().GetBrush(FName(GetIconBrushName()));
100   Возвращает IconBrush
103 Возвращает FTG_Style::Get().GetBrush(FName(GetDefaultIconBrushName()))
```

<a id="sym-819748"></a>

## STG_PaletteItem::CreateHotkeyDisplayWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 106 · function

```
TSharedRef<SWidget> STG_PaletteItem::CreateHotkeyDisplayWidget(const TSharedPtr<const FInputChord> HotkeyChord)
```

AST · строки 106–115

```
108 Объявляет — FText HotkeyText;
109 Если (HotkeyChord.IsValid())
111   Записывает в HotkeyText значение HotkeyChord->GetInputText()
113 Возвращает SNew(STextBlock) .Text(HotkeyText)
```

<a id="sym-819749"></a>

## STG_PaletteItem::GetItemTooltip

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 117 · function

```
FText STG_PaletteItem::GetItemTooltip() const
```

AST · строки 117–120

```
119 Возвращает ActionPtr.Pin()->GetTooltipDescription()
```

<a id="sym-819750"></a>

## STG_PaletteItem::OnMouseButtonDown

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 122 · function

```
FReply STG_PaletteItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 122–130

```
124 Если (MouseButtonDownDelegate.IsBound() && MouseButtonDownDelegate.Execute(ActionPtr))
126   Возвращает FReply::Handled()
129 Возвращает FReply::Unhandled()
```

<a id="sym-819751"></a>

## STG_PaletteTileItem::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 134 · function

```
void STG_PaletteTileItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData)
```

AST · строки 134–208

```
136 Вызывает check(InCreateData->Action.IsValid())
138 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
139 Записывает в ActionPtr значение InCreateData->Action
141 Объявляет — const FSlateBrush* IconBrush = GetIconBrush();
142 Объявляет — FText IconToolTip = GraphAction->GetTooltipDescription();
143 Объявляет — bool bIsReadOnly = true;
145 Записывает в IconWidget значение SNew(SImage) .ToolTipText(IconToolTip) .Image(IconBrush) .ColorAndOpacity(FStyleColors::Foreground)
150 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget(InCreateData, bIsReadOnly );
151 Вызывает InlineRenameWidget->SetOverflowPolicy(ETextOverflowPolicy::Ellipsis)
153 Объявляет — FLinearColor Color = UTG_EdGraphSchema::GetCategoryColor(FName(GraphAction->GetCategory().ToString()));
155 Записывает в BackgroundBrush значение *(FTG_Style::Get().GetBrush("TG.Palette.Background"))
156 Записывает в BackgroundBrush.OutlineSettings.Color значение FSlateColor(Color)
158 Объявляет — const int IconWidth = 16;
159 Объявляет — const int IconHeight = 16;
160 Объявляет — const int ItemHeight = 36;
161 Объявляет — const int IconPadding = (ItemHeight - IconHeight) / 2;
163 Операция — this->ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(BackgroundArea, SBox) .Padding(FMargin(2)) .HAlign(HAlign_Fill) .HeightOverride(ItemHeight) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SImage) .Image(&BackgroundBrush) .ColorAndOpacity(Color) ] ] ] +SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(IconPadding) .WidthOverride(ItemHeight) .HeightOverride(ItemHeight) [ IconWidget.ToSharedRef() ] ] + SHorizontalBox::Slot() .Padding(0,0,2,0) [ NameSlotWidget ] ] ]
```

<a id="sym-819752"></a>

## STG_PaletteTileItem::OnMouseEnter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 210 · function

```
void STG_PaletteTileItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 210–216

```
212 Вызывает SGraphPaletteItem::OnMouseEnter(MyGeometry, MouseEvent)
213 Вызывает BackgroundArea->SetPadding(FMargin(0))
214 Вызывает InlineRenameWidget->SetForegroundColor(FStyleColors::White)
215 Вызывает IconWidget->SetColorAndOpacity(FStyleColors::White)
```

<a id="sym-819753"></a>

## STG_PaletteTileItem::OnMouseLeave

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 218 · function

```
void STG_PaletteTileItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 218–224

```
220 Вызывает SGraphPaletteItem::OnMouseLeave(MouseEvent)
221 Вызывает BackgroundArea->SetPadding(FMargin(2))
222 Вызывает InlineRenameWidget->SetForegroundColor(FStyleColors::Foreground)
223 Вызывает IconWidget->SetColorAndOpacity(FStyleColors::Foreground)
```

<a id="sym-819754"></a>

## STG_PaletteTileItem::GetIconBrushName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 226 · function

```
FString STG_PaletteTileItem::GetIconBrushName()
```

AST · строки 226–230

```
228 Объявляет — FString ActionName = ActionPtr.Pin()->GetCategory().ToString();
229 Возвращает "TG_Editor.Palette." + ActionName
```

<a id="sym-819755"></a>

## STG_PaletteTileItem::GetDefaultIconBrushName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 232 · function

```
FString STG_PaletteTileItem::GetDefaultIconBrushName()
```

AST · строки 232–235

```
234 Возвращает "TG_Editor.Palette.Default"
```

<a id="sym-819756"></a>

## STG_Palette::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 239 · function

```
void STG_Palette::Construct(const FArguments & InArgs,TWeakPtr<FTG_Editor> InTGEditorPtr)
```

AST · строки 239–262

```
241 Записывает в TGEditorPtr значение InTGEditorPtr
243 Записывает в BackgroundBrush значение FSlateRoundedBoxBrush(FStyleColors::Input, 4.0f)
244 Записывает в CheckedBrush значение FSlateRoundedBoxBrush(FStyleColors::InputOutline, 4.0f)
245 Записывает в BackgroundHoverBrush значение FSlateRoundedBoxBrush(FStyleColors::Panel, 4.0f)
248 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
249 Объявляет — TSharedRef<SWidget> AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_Vertical);
251 Вызывает CategoryNames.Add(MakeShareable(new FString(TEXT("All"))))
252 Вызывает CategoryNames.Add(MakeShareable(new FString(TEXT("Expressions"))))
253 Вызывает CategoryNames.Add(MakeShareable(new FString(TEXT("Functions"))))
255 Вызывает CreatePaletteMenu()
258 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
259 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &STG_Palette::AddAssetFromAssetRegistry)
260 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &STG_Palette::RemoveAssetFromRegistry)
261 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP(this, &STG_Palette::RenameAssetFromRegistry)
```

<a id="sym-819757"></a>

## STG_Palette::CreatePaletteMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 264 · function

```
void STG_Palette::CreatePaletteMenu()
```

AST · строки 264–337

```
266 Объявляет — const int ToggleMenuHeight = 22;
267 Объявляет — const int ToggleMenuWidth = 47;
268 Объявляет — const int Padding = 5;
270 Объявляет — TSharedPtr<SWidget> Menu = IsTileViewChecked ? CreatePaletteTileMenu() : CreatePaletteListMenu();
272 Объявляет — TSharedPtr<SWidget> FoundSearchBox = FindWidgetInChildren(Menu, "SSearchBox");
273 Если (FoundSearchBox.IsValid())
275   Объявляет — TSharedPtr<SWidget> ParentWidget = FoundSearchBox->GetParentWidget();
276   Объявляет — TSharedPtr<SVerticalBox> Box = StaticCastSharedPtr<SVerticalBox>(ParentWidget);
277   Если (Box)
279     Вызывает Box->RemoveSlot(FoundSearchBox.ToSharedRef())
283 Если (!ToggleButtons)
285   Записывает в ToggleButtons значение CreateViewToggle()
288 Операция — this->ChildSlot [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(Padding) .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0,0, Padding,0) [ FoundSearchBox.IsValid() ? FoundSearchBox.ToSharedRef() : SNullWidget::NullWidget ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBox) .WidthOverride(ToggleMenuWidth) .HeightOverride(ToggleMenuHeight) [ ToggleButtons.ToSharedRef() ] ] ] // Content list +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ Menu.ToSharedRef() ] ] ] ]
```

<a id="sym-819758"></a>

## STG_Palette::FindWidgetInChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 339 · function

```
TSharedPtr<SWidget> STG_Palette::FindWidgetInChildren(TSharedPtr<SWidget> Parent,FName ChildType) const
```

AST · строки 339–359

```
341 Объявляет — TSharedPtr<SWidget> FoundWidget = TSharedPtr<SWidget>();
342 Цикл — for (int32 ChildIndex = 0; ChildIndex < Parent->GetAllChildren()->Num(); ++ChildIndex)
344   Объявляет — TSharedRef<SWidget> ChildWidget = Parent->GetAllChildren()->GetChildAt(ChildIndex);
345   Если (ChildWidget->GetType() == ChildType)
347     Возвращает ChildWidget.ToSharedPtr()
349   Иначе
349     Если (ChildWidget->GetAllChildren()->Num() > 0)
351       Записывает в FoundWidget значение FindWidgetInChildren(ChildWidget, ChildType)
352       Если (FoundWidget.IsValid() && FoundWidget->GetType() == ChildType)
354         Возвращает FoundWidget
358 Возвращает FoundWidget
```

<a id="sym-819759"></a>

## STG_Palette::CreatePaletteTileMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 361 · function

```
TSharedRef<SWidget> STG_Palette::CreatePaletteTileMenu()
```

AST · строки 361–368

```
363 Возвращает SAssignNew(TGActionMenuTileView,STG_ActionMenuTileView) .OnActionDragged(this, &STG_Palette::OnActionDragged) .OnCreateWidgetForAction(this, &STG_Palette::OnCreateWidgetForAction) .OnCollectAllActions(this, &STG_Palette::CollectAllActions) .AutoExpandActionMenu(true)
```

<a id="sym-819760"></a>

## STG_Palette::CreatePaletteListMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 370 · function

```
TSharedRef<SWidget> STG_Palette::CreatePaletteListMenu()
```

AST · строки 370–377

```
372 Возвращает SNew(STG_GraphActionMenu) .OnActionDragged(this, &STG_Palette::OnActionDragged) .AutoExpandActionMenu(true) .bSpwanOnSelect(false) .GraphObj(Cast<UTG_EdGraph>(TGEditorPtr.Pin()->TG_EdGraph))
```

<a id="sym-819761"></a>

## STG_Palette::CreateViewToggle

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 379 · function

```
TSharedRef<SWidget> STG_Palette::CreateViewToggle()
```

AST · строки 379–454

```
381 Объявляет — auto OnToggleChanged = [this](ECheckBoxState NewState, bool IsTileButton) { if (IsTileButton) { IsTileViewChecked = NewState == ECheckBoxState::Checked; IsListViewChecked = !IsTileViewChecked; } else { IsListViewChecked = NewState == ECheckBoxState::Checked; IsTileViewChecked = !IsListViewChecked; } CreatePaletteMenu(); };
397 Возвращает SNew(SBorder) .BorderImage(&BackgroundBrush) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("DetailsView.ChannelToggleButton")) .Type(ESlateCheckBoxType::ToggleButton) .CheckedImage(&CheckedBrush) .CheckedHoveredImage(&CheckedBrush) .UncheckedImage(&BackgroundBrush) .UncheckedHoveredImage(&BackgroundHoverBrush) .OnCheckStateChanged_Lambda(OnToggleChanged, true) .IsChecked(this, &STG_Palette::OnGetToggleCheckState, true) .Visibility(this,&STG_Palette::GetVisibility,true) ] + SOverlay::Slot() [ SNew(SImage) .Image(FTG_Style::Get().GetBrush("TG_Editor.TileIcon")) .Visibility(EVisibility::HitTestInvisible) ] ] + SHorizontalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("DetailsView.ChannelToggleButton")) .Type(ESlateCheckBoxType::ToggleButton) .CheckedImage(&CheckedBrush) .CheckedHoveredImage(&CheckedBrush) .UncheckedImage(&BackgroundBrush) .UncheckedHoveredImage(&BackgroundHoverBrush) .OnCheckStateChanged_Lambda(OnToggleChanged, false) .IsChecked(this, &STG_Palette::OnGetToggleCheckState, false) .Visibility(this, &STG_Palette::GetVisibility, false) ] + SOverlay::Slot() [ SNew(SImage) .Image(FTG_Style::Get().GetBrush("TG_Editor.ListIcon")) .Visibility(EVisibility::HitTestInvisible) ] ] ]
```

<a id="sym-819762"></a>

## STG_Palette::CreateViewToggle::__anon19e49f980102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 382 · function

```
STG_Palette::CreateViewToggle::__anon19e49f980102(ECheckBoxState NewState, bool IsTileButton)
```

Лямбда AST · строки 382–395

```
381 Захват лямбды — [this]
383 Если (IsTileButton)
385   Записывает в IsTileViewChecked значение NewState == ECheckBoxState::Checked
386   Записывает в IsListViewChecked значение !IsTileViewChecked
388 Иначе
390   Записывает в IsListViewChecked значение NewState == ECheckBoxState::Checked
391   Записывает в IsTileViewChecked значение !IsListViewChecked
394 Вызывает CreatePaletteMenu()
```

<a id="sym-819763"></a>

## STG_Palette::GetVisibility

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 456 · function

```
EVisibility STG_Palette::GetVisibility(bool IsTileView) const
```

AST · строки 456–463

```
458 Если (IsTileView)
460   Возвращает IsTileViewChecked ? EVisibility::HitTestInvisible : EVisibility::Visible
462 Иначе
462   Возвращает IsListViewChecked ? EVisibility::HitTestInvisible : EVisibility::Visible
```

<a id="sym-819764"></a>

## STG_Palette::OnGetToggleCheckState

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 465 · function

```
ECheckBoxState STG_Palette::OnGetToggleCheckState(bool IsTileView) const
```

AST · строки 465–472

```
467 Если (IsTileView)
469   Возвращает IsTileViewChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
471 Иначе
471   Возвращает IsListViewChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-819765"></a>

## STG_Palette::OnCreateWidgetForAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 474 · function

```
TSharedRef<SWidget> STG_Palette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

Возвращает результат SNew с аргументами STG_PaletteTileItem, InCreateData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает SNew(STG_PaletteTileItem, InCreateData)
```

<a id="sym-819766"></a>

## STG_Palette::CollectAllActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 479 · function

```
void STG_Palette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 479–490

```
481 Объявляет — const UTG_EdGraphSchema* Schema = GetDefault<UTG_EdGraphSchema>();
483 Объявляет — FGraphActionMenuBuilder ActionMenuBuilder;
486 Вызывает Schema->GetPaletteActions(ActionMenuBuilder, GetFilterCategoryName())
489 Вызывает OutAllActions.Append(ActionMenuBuilder)
```

<a id="sym-819767"></a>

## STG_Palette::GetFilterCategoryName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 492 · function

```
FString STG_Palette::GetFilterCategoryName() const
```

AST · строки 492–502

```
494 Если (CategoryComboBox.IsValid())
496   Возвращает *CategoryComboBox->GetSelectedItem()
498 Иначе
500   Возвращает TEXT("All")
```

<a id="sym-819768"></a>

## STG_Palette::CategorySelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 504 · function

```
void STG_Palette::CategorySelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

Передаёт управление RefreshActionsList с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает RefreshActionsList(true)
```

<a id="sym-819769"></a>

## STG_Palette::AddAssetFromAssetRegistry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 509 · function

```
void STG_Palette::AddAssetFromAssetRegistry(const FAssetData & InAddedAssetData)
```

Передаёт управление RefreshAssetInRegistry с аргументами InAddedAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает RefreshAssetInRegistry(InAddedAssetData)
```

<a id="sym-819770"></a>

## STG_Palette::RemoveAssetFromRegistry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 514 · function

```
void STG_Palette::RemoveAssetFromRegistry(const FAssetData & InAddedAssetData)
```

Передаёт управление RefreshAssetInRegistry с аргументами InAddedAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает RefreshAssetInRegistry(InAddedAssetData)
```

<a id="sym-819771"></a>

## STG_Palette::RenameAssetFromRegistry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 519 · function

```
void STG_Palette::RenameAssetFromRegistry(const FAssetData & InAddedAssetData,const FString & InNewName)
```

Передаёт управление RefreshAssetInRegistry с аргументами InAddedAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 519–522

```
521 Вызывает RefreshAssetInRegistry(InAddedAssetData)
```

<a id="sym-819772"></a>

## STG_Palette::RefreshAssetInRegistry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 524 · function

```
void STG_Palette::RefreshAssetInRegistry(const FAssetData & InAddedAssetData)
```

AST · строки 524–527

```
525 Пустое тело функции.
```

<a id="sym-819773"></a>

## STG_Palette::RefreshActionsList

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.cpp, строка 529 · function

```
void STG_Palette::RefreshActionsList(bool bPreserveExpansion)
```

Передаёт управление TGActionMenuTileView->RefreshAllActions с аргументами bPreserveExpansion. Сам вызов записан как отдельная инструкция.

AST · строки 529–532

```
531 Вызывает TGActionMenuTileView->RefreshAllActions(bPreserveExpansion)
```

<a id="sym-819774"></a>

## STG_PaletteItem::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 25 · function

```
STG_PaletteItem::SLATE_BEGIN_ARGS(STG_PaletteItem)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-819775"></a>

## STG_PaletteItem::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 26 · prototype

```
STG_PaletteItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819776"></a>

## STG_PaletteItem::OnMouseButtonDown

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 30 · prototype

```
FReply STG_PaletteItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819750)

<a id="sym-819777"></a>

## STG_PaletteItem::GetIconBrushName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 33 · prototype

```
FString STG_PaletteItem::GetIconBrushName()
```

[Разбор связанной реализации](symbols-0820.md#sym-819745)

<a id="sym-819778"></a>

## STG_PaletteItem::GetDefaultIconBrushName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 35 · prototype

```
FString STG_PaletteItem::GetDefaultIconBrushName()
```

[Разбор связанной реализации](symbols-0820.md#sym-819746)

<a id="sym-819779"></a>

## STG_PaletteItem::CreateHotkeyDisplayWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 37 · prototype

```
TSharedRef<SWidget> STG_PaletteItem::CreateHotkeyDisplayWidget(const TSharedPtr<const FInputChord> HotkeyChord)
```

[Разбор связанной реализации](symbols-0820.md#sym-819748)

Комментарий исходника

```
Create the hotkey display widget
```

<a id="sym-819780"></a>

## STG_PaletteItem::GetIconBrush

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 39 · prototype

```
const FSlateBrush * STG_PaletteItem::GetIconBrush()
```

[Разбор связанной реализации](symbols-0820.md#sym-819747)

<a id="sym-819781"></a>

## STG_PaletteItem::GetItemTooltip

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 41 · prototype

```
FText STG_PaletteItem::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819749)

<a id="sym-819782"></a>

## STG_PaletteTileItem::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 51 · function

```
STG_PaletteTileItem::SLATE_BEGIN_ARGS(STG_PaletteTileItem)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-819783"></a>

## STG_PaletteTileItem::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 52 · prototype

```
STG_PaletteTileItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819784"></a>

## STG_PaletteTileItem::OnMouseEnter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 56 · prototype

```
void STG_PaletteTileItem::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819752)

<a id="sym-819785"></a>

## STG_PaletteTileItem::OnMouseLeave

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 58 · prototype

```
void STG_PaletteTileItem::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0820.md#sym-819753)

<a id="sym-819786"></a>

## STG_PaletteTileItem::GetIconBrushName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 61 · prototype

```
FString STG_PaletteTileItem::GetIconBrushName()
```

[Разбор связанной реализации](symbols-0820.md#sym-819754)

<a id="sym-819787"></a>

## STG_PaletteTileItem::GetDefaultIconBrushName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 63 · prototype

```
FString STG_PaletteTileItem::GetDefaultIconBrushName()
```

[Разбор связанной реализации](symbols-0820.md#sym-819755)

<a id="sym-819788"></a>

## STG_Palette::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 76 · function

```
STG_Palette::SLATE_BEGIN_ARGS(STG_Palette)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-819789"></a>

## STG_Palette::SLATE_END_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 77 · prototype

```
STG_Palette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-819790"></a>

## STG_Palette::OnCreateWidgetForAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 83 · prototype

```
TSharedRef<SWidget> STG_Palette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0820.md#sym-819765)

Комментарий исходника

```
SGraphPalette Interface
```

<a id="sym-819791"></a>

## STG_Palette::CollectAllActions

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 84 · prototype

```
void STG_Palette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0820.md#sym-819766)

<a id="sym-819792"></a>

## STG_Palette::RefreshActionsList

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 85 · prototype

```
void STG_Palette::RefreshActionsList(bool bPreserveExpansion)
```

[Разбор связанной реализации](symbols-0820.md#sym-819773)

<a id="sym-819793"></a>

## STG_Palette::CreatePaletteMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 88 · prototype

```
void STG_Palette::CreatePaletteMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819757)

<a id="sym-819794"></a>

## STG_Palette::CreatePaletteTileMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 90 · prototype

```
TSharedRef<SWidget> STG_Palette::CreatePaletteTileMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819759)

<a id="sym-819795"></a>

## STG_Palette::FindWidgetInChildren

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 92 · prototype

```
TSharedPtr<SWidget> STG_Palette::FindWidgetInChildren(TSharedPtr<SWidget> Parent,FName ChildType) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819758)

<a id="sym-819796"></a>

## STG_Palette::CreatePaletteListMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 94 · prototype

```
TSharedRef<SWidget> STG_Palette::CreatePaletteListMenu()
```

[Разбор связанной реализации](symbols-0820.md#sym-819760)

<a id="sym-819797"></a>

## STG_Palette::CreateViewToggle

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 96 · prototype

```
TSharedRef<SWidget> STG_Palette::CreateViewToggle()
```

[Разбор связанной реализации](symbols-0820.md#sym-819761)

<a id="sym-819798"></a>

## STG_Palette::GetFilterCategoryName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 99 · prototype

```
FString STG_Palette::GetFilterCategoryName() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819767)

Комментарий исходника

```
Get the currently selected category name
```

<a id="sym-819799"></a>

## STG_Palette::CategorySelectionChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 102 · prototype

```
void STG_Palette::CategorySelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0820.md#sym-819768)

Комментарий исходника

```
Callback for when the selected category changes
```

<a id="sym-819800"></a>

## STG_Palette::AddAssetFromAssetRegistry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 105 · prototype

```
void STG_Palette::AddAssetFromAssetRegistry(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-0820.md#sym-819769)

Комментарий исходника

```
Callback from the Asset Registry when a new asset is added.
```

<a id="sym-819801"></a>

## STG_Palette::RemoveAssetFromRegistry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 108 · prototype

```
void STG_Palette::RemoveAssetFromRegistry(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-0820.md#sym-819770)

Комментарий исходника

```
Callback from the Asset Registry when an asset is removed.
```

<a id="sym-819802"></a>

## STG_Palette::RenameAssetFromRegistry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 111 · prototype

```
void STG_Palette::RenameAssetFromRegistry(const FAssetData & InAddedAssetData,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0820.md#sym-819771)

Комментарий исходника

```
Callback from the Asset Registry when an asset is renamed.
```

<a id="sym-819803"></a>

## STG_Palette::RefreshAssetInRegistry

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 113 · prototype

```
void STG_Palette::RefreshAssetInRegistry(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-0820.md#sym-819772)

<a id="sym-819804"></a>

## STG_Palette::GetVisibility

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 115 · prototype

```
EVisibility STG_Palette::GetVisibility(bool IsTileView) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819763)

<a id="sym-819805"></a>

## STG_Palette::OnGetToggleCheckState

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_Palette.h, строка 117 · prototype

```
ECheckBoxState STG_Palette::OnGetToggleCheckState(bool IsTileView) const
```

[Разбор связанной реализации](symbols-0820.md#sym-819764)

<a id="sym-819806"></a>

## STG_TextureDetails::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 12 · function

```
void STG_TextureDetails::Construct(const FArguments & InArgs)
```

AST · строки 12–22

```
14 Записывает в CheckedBrush значение new FSlateRoundedBoxBrush(FLinearColor(0.039f, 0.039f, 0.039f, 1), CoreStyleConstants::InputFocusRadius)
16 Операция — ChildSlot [ SAssignNew(VerticalBox, SVerticalBox) ]
21 Вызывает MakeControls()
```

<a id="sym-819807"></a>

## STG_TextureDetails::MakeControls

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 24 · function

```
void STG_TextureDetails::MakeControls()
```

AST · строки 24–52

```
26 Объявляет — const float TEXT_PADDING = 2.0;
27 Операция — VerticalBox->AddSlot() .Padding(TEXT_PADDING) .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(5.0f, 1.0f, 3.0f, 1.0f) [ SAssignNew(RGBAButtons,STG_RGBAButtons) ] ]
43 Вызывает AddHistogramWidget()
45 Операция — VerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SSeparator) .Thickness(1) ]
```

<a id="sym-819808"></a>

## STG_TextureDetails::AddHistogramWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 54 · function

```
void STG_TextureDetails::AddHistogramWidget()
```

AST · строки 54–107

```
56 Операция — VerticalBox->AddSlot() .Padding(5, 5, 5, 10) [ SNew(SBox) .MinDesiredHeight(300) // Set your desired minimum height here [ SNew(SOverlay) + SOverlay::Slot() .Padding(2, 10, 2, 2) [ SAssignNew(HistogramBlobWidgetR, STG_HistogramBlob) .Curves(ETG_HistogramCurves::R) .Visibility(this, &STG_TextureDetails::ShowR) ] + SOverlay::Slot() .Padding(2, 10, 2, 2) [ SAssignNew(HistogramBlobWidgetG, STG_HistogramBlob) .Curves(ETG_HistogramCurves::G) .Visibility(this, &STG_TextureDetails::ShowG) ] + SOverlay::Slot() .Padding(2, 10, 2, 2) [ SAssignNew(HistogramBlobWidgetB, STG_HistogramBlob) .Curves(ETG_HistogramCurves::B) .Visibility(this, &STG_TextureDetails::ShowB) ] + SOverlay::Slot() .Padding(2, 10, 2, 2) [ SAssignNew(HistogramBlobWidgetLuma, STG_HistogramBlob) .Curves(ETG_HistogramCurves::Luma) .Visibility(this, &STG_TextureDetails::ShowLuma) ] ] ]
```

<a id="sym-819809"></a>

## STG_TextureDetails::ShowR

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 109 · function

```
EVisibility STG_TextureDetails::ShowR() const
```

AST · строки 109–112

```
111 Возвращает RGBAButtons && RGBAButtons->GetIsRChannel() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-819810"></a>

## STG_TextureDetails::ShowG

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 114 · function

```
EVisibility STG_TextureDetails::ShowG() const
```

AST · строки 114–117

```
116 Возвращает RGBAButtons && RGBAButtons->GetIsGChannel() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-819811"></a>

## STG_TextureDetails::ShowB

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 119 · function

```
EVisibility STG_TextureDetails::ShowB() const
```

AST · строки 119–122

```
121 Возвращает RGBAButtons && RGBAButtons->GetIsBChannel() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-819812"></a>

## STG_TextureDetails::ShowLuma

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 124 · function

```
EVisibility STG_TextureDetails::ShowLuma() const
```

AST · строки 124–127

```
126 Возвращает RGBAButtons && RGBAButtons->GetIsAChannel() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-819813"></a>

## STG_TextureDetails::ClearHistogramWidgets

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 129 · function

```
void STG_TextureDetails::ClearHistogramWidgets()
```

AST · строки 129–138

```
131 Если (UseBlobWidget)
133   Вызывает HistogramBlobWidgetR->Clear()
134   Вызывает HistogramBlobWidgetG->Clear()
135   Вызывает HistogramBlobWidgetB->Clear()
136   Вызывает HistogramBlobWidgetLuma->Clear()
```

<a id="sym-819814"></a>

## STG_TextureDetails::CalculateHistogram

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 140 · function

```
void STG_TextureDetails::CalculateHistogram(BlobPtr InBlob,UTextureGraph * InTextureGraph)
```

AST · строки 140–192

```
143 Если (!InBlob)
145   Вызывает ClearHistogramWidgets()
147   Завершает вызов без значения
151 Если (InBlob->IsTransient())
152   Завершает вызов без значения
154 Вызывает InBlob->OnFinalise() .then([this, InTextureGraph, InBlob]() mutable { // OnFinalise can sometimes occur after the editor is closed and thus can potentially // deallocate all corresponding slate objects if (DoesSharedInstanceExist() && !InBlob->IsTransient()) { T_TextureHistogram::CreateOnService(InTextureGraph, std::static_pointer_cast<TiledBlob>(InBlob), 0); return InBlob->GetHistogram()->OnFinalise(); } return (AsyncBlobResultPtr)(cti::make_ready_continuable<const Blob*>(nullptr)); }) .then([this, InBlob](const Blob* Histogram) mutable { if (DoesSharedInstanceExist() && !InBlob->IsTransient()) { TiledBlobPtr FinalizedHistogram = std::static_pointer_cast<TiledBlob>(InBlob->GetHistogram()); if (HistogramBlobWidgetR.IsValid()) { HistogramBlobWidgetR->Update(FinalizedHistogram); } if (HistogramBlobWidgetG.IsValid()) { HistogramBlobWidgetG->Update(FinalizedHistogram); } if (HistogramBlobWidgetB.IsValid()) { HistogramBlobWidgetB->Update(FinalizedHistogram); } if (HistogramBlobWidgetLuma.IsValid()) { HistogramBlobWidgetLuma->Update(FinalizedHistogram); } } })
```

<a id="sym-819815"></a>

## STG_TextureDetails::CalculateHistogram::__anon8e908fc00102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 156 · function

```
STG_TextureDetails::CalculateHistogram::__anon8e908fc00102()
```

Лямбда AST · строки 156–165

```
155 Захват лямбды — [this, InTextureGraph, InBlob]
159 Если (DoesSharedInstanceExist() && !InBlob->IsTransient())
161   Вызывает T_TextureHistogram::CreateOnService(InTextureGraph, std::static_pointer_cast<TiledBlob>(InBlob), 0)
162   Возвращает InBlob->GetHistogram()->OnFinalise()
164 Возвращает (AsyncBlobResultPtr)(cti::make_ready_continuable<const Blob*>(nullptr))
```

<a id="sym-819816"></a>

## STG_TextureDetails::CalculateHistogram::__anon8e908fc00202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.cpp, строка 167 · function

```
STG_TextureDetails::CalculateHistogram::__anon8e908fc00202(const Blob* Histogram)
```

Лямбда AST · строки 167–191

```
166 Захват лямбды — [this, InBlob]
168 Если (DoesSharedInstanceExist() && !InBlob->IsTransient())
170   Объявляет — TiledBlobPtr FinalizedHistogram = std::static_pointer_cast<TiledBlob>(InBlob->GetHistogram());
171   Если (HistogramBlobWidgetR.IsValid())
173     Вызывает HistogramBlobWidgetR->Update(FinalizedHistogram)
176   Если (HistogramBlobWidgetG.IsValid())
178     Вызывает HistogramBlobWidgetG->Update(FinalizedHistogram)
181   Если (HistogramBlobWidgetB.IsValid())
183     Вызывает HistogramBlobWidgetB->Update(FinalizedHistogram)
186   Если (HistogramBlobWidgetLuma.IsValid())
188     Вызывает HistogramBlobWidgetLuma->Update(FinalizedHistogram)
```

<a id="sym-819817"></a>

## STG_TextureDetails::SLATE_BEGIN_ARGS

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 16 · function

```
STG_TextureDetails::SLATE_BEGIN_ARGS(STG_TextureDetails)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-819818"></a>

## STG_TextureDetails::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 22 · prototype

```
void STG_TextureDetails::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0820.md#sym-819806)

<a id="sym-819819"></a>

## STG_TextureDetails::CalculateHistogram

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 23 · prototype

```
void STG_TextureDetails::CalculateHistogram(BlobPtr InBlob,UTextureGraph * InTextureGraph)
```

[Разбор связанной реализации](symbols-0820.md#sym-819814)

<a id="sym-819820"></a>

## STG_TextureDetails::MakeControls

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 28 · prototype

```
void STG_TextureDetails::MakeControls()
```

[Разбор связанной реализации](symbols-0820.md#sym-819807)

<a id="sym-819821"></a>

## STG_TextureDetails::ClearHistogramWidgets

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 40 · prototype

```
void STG_TextureDetails::ClearHistogramWidgets()
```

[Разбор связанной реализации](symbols-0820.md#sym-819813)

<a id="sym-819822"></a>

## STG_TextureDetails::AddHistogramWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 41 · prototype

```
void STG_TextureDetails::AddHistogramWidget()
```

[Разбор связанной реализации](symbols-0820.md#sym-819808)

<a id="sym-819823"></a>

## STG_TextureDetails::ShowR

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 42 · prototype

```
EVisibility STG_TextureDetails::ShowR() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819809)

<a id="sym-819824"></a>

## STG_TextureDetails::ShowG

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 43 · prototype

```
EVisibility STG_TextureDetails::ShowG() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819810)

<a id="sym-819825"></a>

## STG_TextureDetails::ShowB

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 44 · prototype

```
EVisibility STG_TextureDetails::ShowB() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819811)

<a id="sym-819826"></a>

## STG_TextureDetails::ShowLuma

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STG_TextureDetails.h, строка 45 · prototype

```
EVisibility STG_TextureDetails::ShowLuma() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819812)

<a id="sym-819827"></a>

## STextureHistogram::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 17 · function

```
void STextureHistogram::Construct(const FArguments & InArgs)
```

AST · строки 17–38

```
19 Записывает в bDrawCombined значение InArgs._DrawLayout == ETextureHistogramLayout::Combined
20 Записывает в bDrawBars значение InArgs._DrawStyle == ETextureHistogramStyle::Bar
22 Если (bDrawCombined)
24   Если (bDrawBars)
26     Вызывает DrawCombineBarHistogram(InArgs)
28   Иначе
28     Вызывает DrawCombineHistogramCurves(InArgs)
30 Иначе
32   Если (bDrawBars)
34     Вызывает DrawSplitBarHistogram(InArgs)
36   Иначе
36     Вызывает DrawSplitHistogramCurves(InArgs)
```

<a id="sym-819828"></a>

## STextureHistogram::DrawCombineHistogramCurves

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 40 · function

```
void STextureHistogram::DrawCombineHistogramCurves(const FArguments & InArgs)
```

AST · строки 40–111

```
42 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(ReferenceLinesCombine, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("RGB Channels, Luminance") ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(HistogramCurveR, STextureHistogramCurve) .bShadeCurve(true) .LineColor(InArgs._RCurveColor) .Height(InArgs._Height) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(HistogramCurveG, STextureHistogramCurve) .bShadeCurve(true) .LineColor(InArgs._GCurveColor) .Height(InArgs._Height) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(HistogramCurveA, STextureHistogramCurve) .bShadeCurve(true) .LineColor(InArgs._ACurveColor) .Height(InArgs._Height) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(HistogramCurveB, STextureHistogramCurve) .bShadeCurve(true) .LineColor(InArgs._BCurveColor) .Height(InArgs._Height) ] ]
```

<a id="sym-819829"></a>

## STextureHistogram::DrawSplitHistogramCurves

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 113 · function

```
void STextureHistogram::DrawSplitHistogramCurves(const FArguments & InArgs)
```

AST · строки 113–242

```
115 Операция — ChildSlot [ SAssignNew(SplitBox,SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(0.25f) .Padding(TextureHistogramUtils::Margin) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ReferenceLinesR, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("R - Channel") ] + SOverlay::Slot() [ SAssignNew(HistogramCurveR, STextureHistogramCurve) .bShadeCurve(true) .LineColor(InArgs._RCurveColor) .Height(InArgs._Height) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(0.25f) .Padding(TextureHistogramUtils::Margin) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ReferenceLinesG, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("G - Channel") ] + SOverlay::Slot() [ SAssignNew(HistogramCurveG, STextureHistogramCurve) .bShadeCurve(true) .LineColor(InArgs._GCurveColor) .Height(InArgs._Height) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(0.25f) .Padding(TextureHistogramUtils::Margin) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ReferenceLinesB, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("B - Channel") ] + SOverlay::Slot() [ SAssignNew(HistogramCurveB, STextureHistogramCurve) .bShadeCurve(true) .LineColor(InArgs._BCurveColor) .Height(InArgs._Height) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(0.25f) .Padding(TextureHistogramUtils::Margin) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ReferenceLinesA, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("Luminance") ] + SOverlay::Slot() [ SAssignNew(HistogramCurveA, STextureHistogramCurve) .bShadeCurve(true) .LineColor(InArgs._ACurveColor) .Height(InArgs._Height) ] ] ]
```

<a id="sym-819830"></a>

## STextureHistogram::DrawCombineBarHistogram

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 244 · function

```
void STextureHistogram::DrawCombineBarHistogram(const FArguments & InArgs)
```

AST · строки 244–311

```
246 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(ReferenceLinesCombine, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("RGB Channels, Luminance") ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(HistogramBarsR, STextureHistogramBars) .ShadeColor(InArgs._RCurveColor) .Height(InArgs._Height) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(HistogramBarsG, STextureHistogramBars) .ShadeColor(InArgs._GCurveColor) .Height(InArgs._Height) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(HistogramBarsB, STextureHistogramBars) .ShadeColor(InArgs._BCurveColor) .Height(InArgs._Height) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SAssignNew(HistogramBarsA, STextureHistogramBars) .ShadeColor(InArgs._ACurveColor) .Height(InArgs._Height) ] ]
```

<a id="sym-819831"></a>

## STextureHistogram::DrawSplitBarHistogram

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 313 · function

```
void STextureHistogram::DrawSplitBarHistogram(const FArguments & InArgs)
```

AST · строки 313–433

```
315 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ReferenceLinesR, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("R - Channel") ] + SOverlay::Slot() [ SAssignNew(HistogramBarsR, STextureHistogramBars) .ShadeColor(InArgs._RCurveColor) .Height(InArgs._Height) ] ] + SVerticalBox::Slot() .Padding(TextureHistogramUtils::Margin) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ReferenceLinesG, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("G - Channel") ] + SOverlay::Slot() [ SAssignNew(HistogramBarsG, STextureHistogramBars) .ShadeColor(InArgs._GCurveColor) .Height(InArgs._Height) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ReferenceLinesB, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("B - Channel") ] + SOverlay::Slot() [ SAssignNew(HistogramBarsB, STextureHistogramBars) .ShadeColor(InArgs._BCurveColor) .Height(InArgs._Height) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(TextureHistogramUtils::Margin) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ReferenceLinesA, STextureHistogramReferenceLines) .Color(InArgs._ScaleLineColor) .Height(InArgs._Height) .Label("Luminance") ] + SOverlay::Slot() [ SAssignNew(HistogramBarsA, STextureHistogramBars) .ShadeColor(InArgs._ACurveColor) .Height(InArgs._Height) ] ] ]
```

<a id="sym-819832"></a>

## STextureHistogram::SetHistogramData

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 435 · function

```
void STextureHistogram::SetHistogramData(TArray<FVector4> InHistogramData)
```

AST · строки 435–509

```
437 Записывает в HistogramData значение InHistogramData
439 Если (bDrawBars)
441   Вызывает HistogramBarsR->SetHistogramData(GetRValues())
442   Вызывает HistogramBarsG->SetHistogramData(GetGValues())
443   Вызывает HistogramBarsB->SetHistogramData(GetBValues())
444   Вызывает HistogramBarsA->SetHistogramData(GetLuminanceValues())
446   Если (bDrawCombined)
448     Объявляет — int MaxBin = GetMaxBin();
449     Вызывает HistogramBarsR->SetMax(MaxBin)
450     Вызывает HistogramBarsG->SetMax(MaxBin)
451     Вызывает HistogramBarsB->SetMax(MaxBin)
452     Вызывает HistogramBarsA->SetMax(MaxBin)
454     Вызывает ReferenceLinesCombine->SetMax(MaxBin)
456   Иначе
458     Объявляет — int MaxR = HistogramBarsR->GetMaxBin();
459     Объявляет — int MaxG = HistogramBarsG->GetMaxBin();
460     Объявляет — int MaxB = HistogramBarsB->GetMaxBin();
461     Объявляет — int MaxA = HistogramBarsA->GetMaxBin();
463     Вызывает HistogramBarsR->SetMax(MaxR)
464     Вызывает HistogramBarsG->SetMax(MaxG)
465     Вызывает HistogramBarsB->SetMax(MaxB)
466     Вызывает HistogramBarsA->SetMax(MaxA)
468     Вызывает ReferenceLinesR->SetMax(MaxR)
469     Вызывает ReferenceLinesG->SetMax(MaxG)
470     Вызывает ReferenceLinesB->SetMax(MaxB)
471     Вызывает ReferenceLinesA->SetMax(MaxA)
474 Иначе
476   Вызывает HistogramCurveR->SetHistogramData(GetRValues())
477   Вызывает HistogramCurveG->SetHistogramData(GetGValues())
478   Вызывает HistogramCurveB->SetHistogramData(GetBValues())
479   Вызывает HistogramCurveA->SetHistogramData(GetLuminanceValues())
481   Если (bDrawCombined)
483     Объявляет — int MaxBin = GetMaxBin();
484     Вызывает HistogramCurveR->SetMax(MaxBin)
485     Вызывает HistogramCurveG->SetMax(MaxBin)
486     Вызывает HistogramCurveB->SetMax(MaxBin)
487     Вызывает HistogramCurveA->SetMax(MaxBin)
489     Вызывает ReferenceLinesCombine->SetMax(MaxBin)
491   Иначе
493     Объявляет — int MaxR = HistogramCurveR->GetMaxBin();
494     Объявляет — int MaxG = HistogramCurveG->GetMaxBin();
495     Объявляет — int MaxB = HistogramCurveB->GetMaxBin();
496     Объявляет — int MaxA = HistogramCurveA->GetMaxBin();
498     Вызывает HistogramCurveR->SetMax(MaxR)
499     Вызывает HistogramCurveG->SetMax(MaxG)
500     Вызывает HistogramCurveB->SetMax(MaxB)
501     Вызывает HistogramCurveA->SetMax(MaxA)
503     Вызывает ReferenceLinesR->SetMax(MaxR)
504     Вызывает ReferenceLinesG->SetMax(MaxG)
505     Вызывает ReferenceLinesB->SetMax(MaxB)
506     Вызывает ReferenceLinesA->SetMax(MaxA)
```

<a id="sym-819833"></a>

## STextureHistogram::GetMaxBin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 511 · function

```
int STextureHistogram::GetMaxBin()
```

AST · строки 511–520

```
513 Объявляет — int Max = 0;
514 Перебор — for (auto Data : HistogramData)
516   Записывает в Max значение FMath::Max3(FMath::Max3(Data.X, Data.Y, Data.Z), Data.W,(double)Max)
519 Возвращает Max
```

<a id="sym-819834"></a>

## STextureHistogram::GetRValues

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 522 · function

```
TArray<int32> STextureHistogram::GetRValues() const
```

AST · строки 522–531

```
524 Объявляет — TArray<int32> RValues;
525 Перебор — for (auto Data : HistogramData)
527   Вызывает RValues.Add(Data.X)
530 Возвращает RValues
```

<a id="sym-819835"></a>

## STextureHistogram::GetGValues

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 533 · function

```
TArray<int32> STextureHistogram::GetGValues() const
```

AST · строки 533–542

```
535 Объявляет — TArray<int32> GValues;
536 Перебор — for (auto Data : HistogramData)
538   Вызывает GValues.Add(Data.Y)
541 Возвращает GValues
```

<a id="sym-819836"></a>

## STextureHistogram::GetBValues

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 544 · function

```
TArray<int32> STextureHistogram::GetBValues() const
```

AST · строки 544–553

```
546 Объявляет — TArray<int32> BValues;
547 Перебор — for (auto Data : HistogramData)
549   Вызывает BValues.Add(Data.Z)
552 Возвращает BValues
```

<a id="sym-819837"></a>

## STextureHistogram::GetLuminanceValues

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 555 · function

```
TArray<int32> STextureHistogram::GetLuminanceValues() const
```

AST · строки 555–564

```
557 Объявляет — TArray<int32> AValues;
558 Перебор — for (auto Data : HistogramData)
560   Вызывает AValues.Add(Data.W)
563 Возвращает AValues
```

<a id="sym-819838"></a>

## STextureHistogramCurve::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 566 · function

```
void STextureHistogramCurve::Construct(const FArguments & InArgs)
```

AST · строки 566–592

```
568 Записывает в bShadeCurve значение InArgs._bShadeCurve
569 Записывает в LineColor значение InArgs._LineColor
570 Записывает в ShadeColor значение FColor(LineColor.R * 255, LineColor.G * 255, LineColor.B * 255, LineColor.A * 255)
572 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SBorder) .Padding(5.0f, InArgs._Height) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) [ SAssignNew(Canvas, SCanvas) ] ] ] ]
```

<a id="sym-819839"></a>

## STextureHistogramCurve::SetHistogramData

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 594 · function

```
void STextureHistogramCurve::SetHistogramData(const TArray<int32> & InHistogramData)
```

Выполняет присваивание HistogramData из InHistogramData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 594–597

```
596 Записывает в HistogramData значение InHistogramData
```

<a id="sym-819840"></a>

## STextureHistogramCurve::GetMaxBin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 599 · function

```
int STextureHistogramCurve::GetMaxBin()
```

AST · строки 599–608

```
601 Объявляет — int MaxValue = 0;
602 Перебор — for (auto Data : HistogramData)
604   Записывает в MaxValue значение FMath::Max(Data,(double)MaxValue)
607 Возвращает MaxValue
```

<a id="sym-819841"></a>

## STextureHistogramCurve::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 610 · function

```
void STextureHistogramCurve::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление Canvas->Invalidate с аргументами EInvalidateWidget::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает Canvas->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-819842"></a>

## STextureHistogramCurve::OnPaint

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 615 · function

```
int32 STextureHistogramCurve::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 615–624

```
617 Объявляет — FSlateWindowElementList& ElementList = OutDrawElements;
619 Объявляет — TArray<int32> Values = HistogramData;
621 Вызывает DrawHistogramCurve(AllottedGeometry, ElementList, LayerId, Values)
623 Возвращает LayerId
```

<a id="sym-819843"></a>

## STextureHistogramCurve::DrawHistogramCurve

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 626 · function

```
void STextureHistogramCurve::DrawHistogramCurve(const FGeometry & AllottedGeometry,FSlateWindowElementList & ElementList,int32 LayerId,TArray<int32> Values) const
```

AST · строки 626–676

```
628 Если (Values.IsEmpty())
630   Завершает вызов без значения
634 Объявляет — int32 NumBins = Values.Num();
635 Объявляет — float MaxBarHeight = AllottedGeometry.GetLocalSize().Y;
636 Объявляет — float BarWidth = AllottedGeometry.GetLocalSize().X / NumBins;
639 Объявляет — int32 MaxCount = FMath::Max(100,Max);
640 Объявляет — TArray<float> NormalizedCounts;
641 Перебор — for (int32 Count : Values)
643   Объявляет — float NormalizedCount = Count / static_cast<float>(MaxCount) * MaxBarHeight;
644   Вызывает NormalizedCounts.Add(NormalizedCount)
648 Объявляет — TArray<FVector2D> LinePoints;
649 Цикл — for (int32 BinIndex = 0; BinIndex < NumBins; ++BinIndex)
651   Объявляет — float X = BinIndex * BarWidth + BarWidth * 0.5f;
652   Объявляет — float Y = MaxBarHeight - NormalizedCounts[BinIndex];
653   Вызывает LinePoints.Add(FVector2D(X, Y))
656 Объявляет — TArray<FVector2D> ShadePoints = LinePoints;
657 Вызывает ShadePoints.Insert(FVector2D(LinePoints[0].X, MaxBarHeight), 0)
658 Вызывает ShadePoints.Add(FVector2D(LinePoints[NumBins-1].X, MaxBarHeight))
661 Вызывает FSlateDrawElement::MakeLines( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), ShadePoints, ESlateDrawEffect::None, LineColor, // Line color true, 2.0 )
672 Если (bShadeCurve)
674   Вызывает DrawShadeForCurve(AllottedGeometry, ElementList, LayerId, ShadePoints)
```

<a id="sym-819844"></a>

## STextureHistogramCurve::DrawShadeForCurve

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 678 · function

```
void STextureHistogramCurve::DrawShadeForCurve(const FGeometry & AllottedGeometry,FSlateWindowElementList & ElementList,int32 LayerId,TArray<FVector2D> ShadePoints) const
```

AST · строки 678–735

```
681 Объявляет — TArray<FSlateVertex> Vertices;
682 Объявляет — TArray<SlateIndex> Indices;
683 Вызывает Vertices.Reserve(ShadePoints.Num() * 2)
684 Вызывает Indices.Reserve((ShadePoints.Num()) * 6)
686 Объявляет — int32 StartVertexIndex = 0;
687 Объявляет — int32 BottomVertexIndex = ShadePoints.Num() - 1;
689 Объявляет — FVector2D Offset = AllottedGeometry.GetAccumulatedRenderTransform().GetTranslation();
691 Перебор — for (const FVector2D& Point : ShadePoints)
693   Объявляет — auto AbsolutePosition = AllottedGeometry.LocalToAbsolute(Point);
694   Объявляет — FSlateVertex Vertex;
695   Записывает в Vertex.Position значение AbsolutePosition
697   Записывает в Vertex.TexCoords[0] значение 0
698   Записывает в Vertex.TexCoords[1] значение 0
699   Записывает в Vertex.TexCoords[2] значение Vertex.TexCoords[3] = 1.0f
700   Записывает в Vertex.Color значение ShadeColor
701   Вызывает Vertices.Emplace(Vertex)
703   Объявляет — FSlateVertex Vertex2;
704   Объявляет — FVector2D BasePosition = FVector2D(Point.X, AllottedGeometry.GetLocalSize().Y);
705   Записывает в Vertex2.Position значение AllottedGeometry.LocalToAbsolute(BasePosition)
706   Записывает в Vertex2.TexCoords[0] значение 0
707   Записывает в Vertex2.TexCoords[1] значение 0
708   Записывает в Vertex2.TexCoords[2] значение Vertex.TexCoords[3] = 1.0f
709   Записывает в Vertex2.Color значение ShadeColor
710   Вызывает Vertices.Emplace(Vertex2)
714 Цикл — for (int32 Index = 0; Index < Vertices.Num() - 1 ; Index ++)
716   Вызывает Indices.Add(Index)
717   Вызывает Indices.Add(Index + 1)
718   Вызывает Indices.Add(Index + 2)
721 Объявляет — const FSlateBrush* MyBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
722 Объявляет — FSlateResourceHandle Handle = MyBrush->GetRenderingResource();
725 Вызывает FSlateDrawElement::MakeCustomVerts( ElementList, LayerId, Handle, Vertices, Indices, nullptr, 0, 0 )
```

<a id="sym-819845"></a>

## STextureHistogramBars::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 739 · function

```
void STextureHistogramBars::Construct(const FArguments & InArgs)
```

AST · строки 739–763

```
741 Записывает в ShadeColor значение InArgs._ShadeColor
743 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SBorder) .Padding(5.0f, InArgs._Height) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) [ SAssignNew(Canvas, SCanvas) ] ] ] ]
```

<a id="sym-819846"></a>

## STextureHistogramBars::SetHistogramData

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 765 · function

```
void STextureHistogramBars::SetHistogramData(const TArray<int32> & InHistogramData)
```

AST · строки 765–769

```
767 Записывает в HistogramData значение InHistogramData
768 Записывает в Max значение GetMaxBin()
```

<a id="sym-819847"></a>

## STextureHistogramBars::GetMaxBin

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 771 · function

```
int STextureHistogramBars::GetMaxBin()
```

AST · строки 771–780

```
773 Объявляет — int MaxValue = 0;
774 Перебор — for (auto Data : HistogramData)
776   Записывает в MaxValue значение FMath::Max(Data, (double)MaxValue)
779 Возвращает MaxValue
```

<a id="sym-819848"></a>

## STextureHistogramBars::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 782 · function

```
void STextureHistogramBars::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление Canvas->Invalidate с аргументами EInvalidateWidget::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 782–785

```
784 Вызывает Canvas->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-819849"></a>

## STextureHistogramBars::OnPaint

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 787 · function

```
int32 STextureHistogramBars::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 787–795

```
789 Объявляет — FSlateWindowElementList& ElementList = OutDrawElements;
791 Объявляет — TArray<int32> Values = HistogramData;
793 Вызывает DrawHistogramBars(AllottedGeometry, ElementList, LayerId, Values, ShadeColor)
794 Возвращает LayerId
```

<a id="sym-819850"></a>

## STextureHistogramBars::DrawHistogramBars

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 797 · function

```
void STextureHistogramBars::DrawHistogramBars(const FGeometry & AllottedGeometry,FSlateWindowElementList & ElementList,int32 LayerId,TArray<int32> Values,FLinearColor BarColor) const
```

AST · строки 797–831

```
800 Объявляет — int32 NumBins = Values.Num();
801 Объявляет — float MaxBarHeight = AllottedGeometry.GetLocalSize().Y;
802 Объявляет — float BarWidth = AllottedGeometry.GetLocalSize().X / NumBins;
805 Объявляет — int32 MaxCount = FMath::Max(100, Max);
806 Объявляет — TArray<float> NormalizedCounts;
807 Перебор — for (int32 Count : Values)
809   Объявляет — float NormalizedCount = Count / static_cast<float>(MaxCount) * MaxBarHeight;
810   Вызывает NormalizedCounts.Add(NormalizedCount)
813 Объявляет — const FSlateBrush* MyBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
814 Объявляет — FLinearColor BarTint = FLinearColor(BarColor.R, BarColor.G, BarColor.B, BarColor.A);
817 Объявляет — FVector2D BarPosition(0.0f, MaxBarHeight);
818 Цикл — for (int32 BinIndex = 0; BinIndex < NumBins; ++BinIndex)
820   Вызывает FSlateDrawElement::MakeBox( ElementList, LayerId, AllottedGeometry.ToPaintGeometry( FVector2D(BarWidth, NormalizedCounts[BinIndex]), FSlateLayoutTransform(FVector2D(BarPosition.X, MaxBarHeight - NormalizedCounts[BinIndex]))), MyBrush, ESlateDrawEffect::None, BarTint // Bar color )
829   Обновляет BarPosition.X операцией += с BarWidth
```

<a id="sym-819851"></a>

## STextureHistogramReferenceLines::Construct

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 835 · function

```
void STextureHistogramReferenceLines::Construct(const FArguments & InArgs)
```

AST · строки 835–865

```
837 Записывает в Color значение InArgs._Color
838 Записывает в NumBins значение InArgs._NumBins
839 Записывает в NumHorizontalScaleLines значение InArgs._NumHorizontalScaleLines
840 Записывает в NumVerticalScaleLines значение InArgs._NumVerticalScaleLines
841 Записывает в bDraw значение InArgs._bDraw
842 Записывает в bDrawBackground значение InArgs._bDrawBackground
843 Записывает в Label значение InArgs._Label
845 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SBorder) .Padding(5.0f, InArgs._Height) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) [ SAssignNew(Canvas, SCanvas) ] ] ] ]
```

<a id="sym-819852"></a>

## STextureHistogramReferenceLines::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 867 · function

```
void STextureHistogramReferenceLines::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление Canvas->Invalidate с аргументами EInvalidateWidget::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 867–870

```
869 Вызывает Canvas->Invalidate(EInvalidateWidget::Layout)
```

<a id="sym-819853"></a>

## STextureHistogramReferenceLines::OnPaint

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 872 · function

```
int32 STextureHistogramReferenceLines::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 872–882

```
874 Объявляет — FSlateWindowElementList& ElementList = OutDrawElements;
876 Если (bDraw)
878   Вызывает DrawReferenceLines(AllottedGeometry, ElementList, LayerId)
881 Возвращает LayerId
```

<a id="sym-819854"></a>

## STextureHistogramReferenceLines::DrawReferenceLines

Plugins/TextureGraph/Source/TextureGraphEditor/Private/STextureHistogram.cpp, строка 884 · function

```
void STextureHistogramReferenceLines::DrawReferenceLines(const FGeometry & AllottedGeometry,FSlateWindowElementList & ElementList,int32 LayerId) const
```

AST · строки 884–1045

```
887 Объявляет — int32 TotalBins = NumBins;
888 Объявляет — float MaxBarHeight = AllottedGeometry.GetLocalSize().Y;
889 Объявляет — float BarWidth = AllottedGeometry.GetLocalSize().X / TotalBins;
892 Объявляет — int32 MaxCount = FMath::Max(100, Max);
895 Объявляет — float ReferenceValue1 = MaxBarHeight;
896 Объявляет — float ReferenceValue2 = MaxBarHeight;
897 Объявляет — TArray<FVector2D> ReferenceLinePoints;
898 Вызывает ReferenceLinePoints.Add(FVector2D(0.0f, 0.0f))
899 Вызывает ReferenceLinePoints.Add(FVector2D(0.0f, ReferenceValue1))
900 Вызывает ReferenceLinePoints.Add(FVector2D(AllottedGeometry.GetLocalSize().X, ReferenceValue1))
902 Вызывает FSlateDrawElement::MakeLines( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), ReferenceLinePoints, ESlateDrawEffect::None, FLinearColor::White // Reference line color )
912 Объявляет — int32 NumReferenceLines = NumVerticalScaleLines;
913 Цикл — for (int32 LineIndex = 0; LineIndex < NumReferenceLines; ++LineIndex)
915   Объявляет — int Count = (MaxCount * (LineIndex + 1) / NumReferenceLines);
916   Объявляет — float Y = MaxBarHeight - (MaxBarHeight * (float)Count / MaxCount);
918   Объявляет — TArray<FVector2D> Points = { FVector2D(0.0f, Y), FVector2D(-5, Y) };
923   Вызывает FSlateDrawElement::MakeLines( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, FLinearColor::White // Reference line color )
933   Если (bDrawBackground)
935     Объявляет — auto FadeWhite = FLinearColor::White;
936     Записывает в FadeWhite.A значение 0.1f
937     Объявляет — TArray<FVector2D> Points2 = { FVector2D(0.0f, Y), FVector2D(AllottedGeometry.GetLocalSize().X, Y) };
942     Вызывает FSlateDrawElement::MakeLines( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), Points2, ESlateDrawEffect::PreMultipliedAlpha, FadeWhite // Reference line color )
953   Объявляет — FString UnitText = FString::Printf(TEXT("%d"), Count);
956   Если (Count / 1000 > 0)
958     Записывает в UnitText значение FString::Printf(TEXT("%d K"), Count / 1000)
961   Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", 6);
962   Объявляет — FVector2D TextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(UnitText, FontInfo);
963   Объявляет — FVector2D TextPosition = FVector2D( -TextSize.X - 5.0f, Y - TextSize.Y * 0.5f);
964   Вызывает FSlateDrawElement::MakeText( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(TextSize,FSlateLayoutTransform(TextPosition)), UnitText, FontInfo, ESlateDrawEffect::None, FLinearColor::White // Text color )
976 Записывает в NumReferenceLines значение NumHorizontalScaleLines
977 Цикл — for (int32 LineIndex = 0; LineIndex < NumReferenceLines; ++LineIndex)
979   Объявляет — float X = (AllottedGeometry.GetLocalSize().X * (LineIndex + 1) / NumReferenceLines);
980   Объявляет — float Y = -5;
981   Объявляет — TArray<FVector2D> Points = { FVector2D(X, MaxBarHeight), FVector2D(X, MaxBarHeight - Y) };
986   Вызывает FSlateDrawElement::MakeLines( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None, FLinearColor::White // Reference line color )
997   Если (bDrawBackground)
999     Объявляет — auto FadeWhite = FLinearColor::White;
1000     Записывает в FadeWhite.A значение 0.1f
1001     Объявляет — TArray<FVector2D> Points2 = { FVector2D(X, MaxBarHeight), FVector2D(X, 0) };
1006     Вызывает FSlateDrawElement::MakeLines( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(), Points2, ESlateDrawEffect::PreMultipliedAlpha, FadeWhite // Reference line color )
1016   Объявляет — FString UnitText = FString::Printf(TEXT("%d"), (TotalBins * (LineIndex + 1) / NumReferenceLines));
1017   Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", 6);
1018   Объявляет — FVector2D TextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(UnitText, FontInfo);
1019   Объявляет — FVector2D TextPosition = FVector2D( X - (TextSize.X * 0.5f), MaxBarHeight - (Y * 2) - TextSize.Y * 0.5f);
1020   Вызывает FSlateDrawElement::MakeText( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextPosition)), UnitText, FontInfo, ESlateDrawEffect::None, FLinearColor::White // Text color )
1032 Объявляет — FString UnitText = Label;
1033 Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Bold", 8);
1034 Объявляет — FVector2D TextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(UnitText, FontInfo);
1035 Объявляет — FVector2D TextPosition = FVector2D((AllottedGeometry.GetLocalSize().X / 2) - (TextSize.X * 0.5f), MaxBarHeight + 25 - (TextSize.Y * 0.5f));
1036 Вызывает FSlateDrawElement::MakeText( ElementList, LayerId, AllottedGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextPosition)), UnitText, FontInfo, ESlateDrawEffect::None, FLinearColor::White // Text color )
```

<a id="sym-819855"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 78 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureGraphEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-819856"></a>

## FTG_Editor::RegisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 81 · function

```
void FTG_Editor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 81–147

```
83 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_TG_Editor", "Texture Graph Editor"))
84 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
86 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
88 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::GraphEditorId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_GraphEditor)) .SetDisplayName(LOCTEXT("GraphTab", "Graph")) .SetGroup(WorkspaceMenuCategoryRef)
92 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::ViewportTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_Viewport)) .SetDisplayName(LOCTEXT("ViewportTab", "3D Preview")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
97 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::PropertiesTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_TG_Properties)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
102 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::PaletteTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_Palette)) .SetDisplayName(LOCTEXT("PaletteTab", "Palette")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
112 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::PreviewSceneSettingsTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_PreviewSceneSettings)) .SetDisplayName(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
117 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::ParameterDefaultsTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_ParameterDefaults)) .SetDisplayName(LOCTEXT("ParametersTab", "Parameters")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
122 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::NodePreviewTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_NodePreview)) .SetDisplayName(LOCTEXT("NodePreviewTab", "Node Preview")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
132 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::PreviewSettingsTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_PreviewSettings)) .SetDisplayName(LOCTEXT("PreviewSettingsTab", "3D Preview Settings")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
138 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::ErrorsTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_Errors)) .SetDisplayName(LOCTEXT("ErrorsTab", "Errors")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "MaterialEditor.TogglePlatformStats.Tab"))
143 Вызывает InTabManager->RegisterTabSpawner(FTG_EditorTabs::TextureDetailsTabId, FOnSpawnTab::CreateSP(this, &FTG_Editor::SpawnTab_TextureDetails)) .SetDisplayName(LOCTEXT("TextureDetailsTab", "Node Histogram")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
```

<a id="sym-819857"></a>

## FTG_Editor::UnregisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 149 · function

```
void FTG_Editor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 149–165

```
151 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::GraphEditorId)
152 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::ViewportTabId)
153 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::PropertiesTabId)
154 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::PaletteTabId)
156 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::PreviewSceneSettingsTabId)
157 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::ParameterDefaultsTabId)
158 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::NodePreviewTabId)
159 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::OutputTabId)
160 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::PreviewSettingsTabId)
161 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::ErrorsTabId)
162 Вызывает InTabManager->UnregisterTabSpawner(FTG_EditorTabs::TextureDetailsTabId)
164 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
```

<a id="sym-819858"></a>

## FTG_Editor::OnTextureGraphPreSave

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 167 · function

```
void FTG_Editor::OnTextureGraphPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 167–171

```
169 Если (EditedTextureGraph == Object)
170   Вызывает EditedTextureGraph->TriggerUpdate(false)
```

<a id="sym-819859"></a>

## FTG_Editor::InitEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 173 · function

```
void FTG_Editor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTextureGraph * InTextureGraph)
```

AST · строки 173–363

```
175 Записывает в TG_Parameters значение NewObject<UTG_Parameters>()
176 Записывает в OriginalTextureGraph значение InTextureGraph
182 Объявляет — FName RuntimeGraphName = FName(OriginalTextureGraph->GetFName().ToString() + TEXT("_Runtime"));
183 Объявляет — FObjectDuplicationParameters Params = InitStaticDuplicateObjectParams(OriginalTextureGraph, OriginalTextureGraph->GetOuter(), RuntimeGraphName, ~RF_Standalone, UTextureGraph::StaticClass(), EDuplicateMode::Normal, EInternalObjectFlags::None);
186 Записывает в EditedTextureGraph значение Cast<UTextureGraph>(StaticDuplicateObjectEx(Params))
187 Ветка препроцессора — #ifdef UE_BUILD_DEBUG
188   Записывает в EditedTextureGraph->Graph()->IsRuntime значение 1
190 Вызывает FCoreUObjectDelegates::OnObjectPreSave.AddSP(this, &FTG_Editor::OnTextureGraphPreSave)
193 Вызывает EditedTextureGraph->OnRenderDone.BindRaw(this, &FTG_Editor::OnRenderingDone)
194 Вызывает EditedTextureGraph->OnBatchQueued.BindRaw(this, &FTG_Editor::OnBatchQueued)
196 Объявляет — FViewportSettings& ViewportSettings = EditedTextureGraph->GetSettings()->GetViewportSettings();
198 Вызывает ViewportSettings.OnViewportMaterialChangedEvent.AddSP(this, &FTG_Editor::OnViewportMaterialChanged)
199 Вызывает ViewportSettings.OnMaterialMappingChangedEvent.AddSP(this, &FTG_Editor::OnMaterialMappingChanged)
200 Вызывает EditedTextureGraph->GetSettings()->OnPreviewMeshChangedEvent.AddSP(this, &FTG_Editor::OnPreviewMeshChangedEvent)
202 Вызывает TextureGraphEngine::RegisterErrorReporter(EditedTextureGraph, std::make_shared<FTG_EditorErrorReporter>(this))
204 Записывает в TG_EdGraph значение NewObject<UTG_EdGraph>(EditedTextureGraph, UTG_EdGraph::StaticClass(), NAME_None, RF_Transactional)
205 Записывает в TG_EdGraph->Schema значение UTG_EdGraphSchema::StaticClass()
207 Вызывает TG_EdGraph->InitializeFromTextureGraph(EditedTextureGraph, SharedThis(this))
209 Вызывает TG_EdGraph->PinSelectionManager.OnPinSelectionUpdated.AddSP(this, &FTG_Editor::OnPinSelectionUpdated)
211 Вызывает EditedTextureGraph->Graph()->OnGraphChangedDelegate.AddSP(this, &FTG_Editor::OnGraphChanged)
212 Вызывает EditedTextureGraph->Graph()->OnTGNodeAddedDelegate.AddSP(this, &FTG_Editor::OnNodeAdded)
213 Вызывает EditedTextureGraph->Graph()->OnTGNodeRemovedDelegate.AddSP(this, &FTG_Editor::OnNodeRemoved)
214 Вызывает EditedTextureGraph->Graph()->OnTGNodeRenamedDelegate.AddSP(this, &FTG_Editor::OnNodeRenamed)
216 Записывает в GraphEditorWidget значение CreateGraphEditorWidget()
217 Записывает в NodePreview значение CreateNodePreviewWidget()
218 Записывает в TextureDetails значение CreateTextureDetailsWidget()
219 Записывает в Palette значение SNew(STG_Palette, SharedThis(this))
221 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
223 Объявляет — FDetailsViewArgs DetailsViewArgs;
224 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
225 Записывает в DetailsViewArgs.bShowObjectLabel значение false
226 Записывает в DetailsViewArgs.bHideSelectionTip значение true
227 Записывает в DetailsViewArgs.NotifyHook значение this
228 Записывает в DetailsViewArgs.ColumnWidth значение 0.70f
229 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
230 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FTG_Editor::OnFinishedChangingProperties)
233 Объявляет — FDetailsViewArgs SettingsViewArgs;
234 Записывает в SettingsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
235 Записывает в SettingsViewArgs.bHideSelectionTip значение true
236 Записывает в SettingsViewArgs.NotifyHook значение this
237 Записывает в PreviewSettingsView значение PropertyEditorModule.CreateDetailView(SettingsViewArgs)
239 Вызывает PreviewSettingsView->OnFinishedChangingProperties().AddSP(this, &FTG_Editor::OnFinishedChangingSettings)
242 Объявляет — FDetailsViewArgs OutputViewArgs;
243 Записывает в OutputViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
244 Записывает в OutputViewArgs.bHideSelectionTip значение true
245 Записывает в OutputViewArgs.NotifyHook значение this
246 Записывает в OutputViewArgs.ColumnWidth значение 0.70f
247 Записывает в OutputView значение PropertyEditorModule.CreateDetailView(OutputViewArgs)
249 Вызывает OutputView->OnFinishedChangingProperties().AddSP(this, &FTG_Editor::OnFinishedChangingSettings)
251 Объявляет — FDetailsViewArgs ParameterViewArgs;
252 Записывает в ParameterViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
253 Записывает в ParameterViewArgs.bHideSelectionTip значение true
254 Записывает в ParameterViewArgs.NotifyHook значение this
255 Записывает в ParameterViewArgs.ColumnWidth значение 0.70f
256 Записывает в ParameterView значение PropertyEditorModule.CreateDetailView(ParameterViewArgs)
258 Вызывает UpdateParametersUI()
260 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
261 Объявляет — FMessageLogInitializationOptions LogOptions;
263 Записывает в LogOptions.bShowPages значение false
264 Записывает в LogOptions.bShowFilters значение false
265 Записывает в LogOptions.bAllowClear значение false
266 Записывает в LogOptions.MaxPageCount значение 1
267 Записывает в ErrorsListing значение MessageLogModule.CreateLogListing("TextureGraphLog", LogOptions)
268 Вызывает ErrorsListing->OnMessageTokenClicked().AddSP(this, &FTG_Editor::OnMessageLogLinkActivated)
269 Записывает в ErrorsWidget значение MessageLogModule.CreateLogListingWidget(ErrorsListing.ToSharedRef())
271 Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
273 Вызывает BindCommands()
274 Вызывает RegisterToolbar()
276 Вызывает EditedTextureGraph->SetFlags(RF_Transactional)
277 Вызывает GEditor->RegisterForUndo(this)
280 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_TG_Editor_Layout_v0.0.8") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal)->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(FTG_EditorTabs::PaletteTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->AddTab(FTG_EditorTabs::PropertiesTabId, ETabState::OpenedTab) ->AddTab(FTG_EditorTabs::ParameterDefaultsTabId, ETabState::OpenedTab) ->SetForegroundTab(FTG_EditorTabs::PropertiesTabId) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->SetHideTabWell(true) ->AddTab(FTG_EditorTabs::GraphEditorId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical)->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(FTG_EditorTabs::NodePreviewTabId, ETabState::OpenedTab) ->AddTab(FTG_EditorTabs::TextureDetailsTabId, ETabState::OpenedTab) ->SetForegroundTab(FTG_EditorTabs::NodePreviewTabId) ) ->Split ( FTabManager::NewStack() ->AddTab(FTG_EditorTabs::ViewportTabId, ETabState::OpenedTab) ->AddTab(FTG_EditorTabs::PreviewSettingsTabId, ETabState::OpenedTab) ->AddTab(FTG_EditorTabs::PreviewSceneSettingsTabId, ETabState::ClosedTab) ->SetForegroundTab(FTG_EditorTabs::ViewportTabId) ) ) ) );
333 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, TG_EditorAppIdentifier, StandaloneDefaultLayout, /*bCreateDefaultToolbar*/ true, /*bCreateDefaultStandaloneMenu*/ true, InTextureGraph)
335 Вызывает RegenerateMenusAndToolbars()
337 Объявляет — auto CurrentViewportTab = GetTabManager()->FindExistingLiveTab(FTG_EditorTabs::ViewportTabId);
338 Объявляет — bool bViewportIsOff = CurrentViewportTab == nullptr;
341 Если (bViewportIsOff)
343   Записывает в CurrentViewportTab значение GetTabManager()->TryInvokeTab(FTG_EditorTabs::ViewportTabId)
347 Вызывает SetViewportPreviewMesh()
349 Если (bViewportIsOff)
352   Вызывает CurrentViewportTab->RequestCloseTab()
355 Вызывает EditedTextureGraph->GetPackage()->ClearDirtyFlag()
358 Если (FEngineAnalytics::IsAvailable())
360   Записывает в SessionStartTime значение FDateTime::Now()
361   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.TextureGraph.SessionStarted"))
```

<a id="sym-819860"></a>

## FTG_Editor::FTG_Editor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 365 · function

```
FTG_Editor::FTG_Editor()
```

AST · строки 365–369

```
366 Инициализирует — :EditedTextureGraph(nullptr)
367 Пустое тело функции.
```

<a id="sym-819861"></a>

## FTG_Editor::~FTG_Editor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 371 · function

```
FTG_Editor::~FTG_Editor()
```

AST · строки 371–388

```
374 Вызывает EditedTextureGraph->OnRenderDone.Unbind()
375 Вызывает EditedTextureGraph->OnBatchQueued.Unbind()
378 Записывает в EditedTextureGraph значение nullptr
379 Записывает в OriginalTextureGraph значение nullptr
381 Вызывает TG_Parameters->Parameters.Empty()
382 Записывает в TG_Parameters значение nullptr
384 Вызывает DetailsView.Reset()
385 Вызывает ParameterView.Reset()
387 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-819862"></a>

## FTG_Editor::GetWorldCentricTabColorScale

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 390 · function

```
FLinearColor FTG_Editor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-819863"></a>

## FTG_Editor::GetToolkitFName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 395 · function

```
FName FTG_Editor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "TG_Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает FName("TG_Editor")
```

<a id="sym-819864"></a>

## FTG_Editor::GetBaseToolkitName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 400 · function

```
FText FTG_Editor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "TG_ Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает LOCTEXT("AppLabel", "TG_ Editor")
```

<a id="sym-819865"></a>

## FTG_Editor::GetWorldCentricTabPrefix

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 405 · function

```
FString FTG_Editor::GetWorldCentricTabPrefix() const
```

AST · строки 405–408

```
407 Возвращает LOCTEXT("WorldCentricTabPrefix", "TG_ ").ToString()
```

<a id="sym-819866"></a>

## FTG_Editor::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 410 · function

```
void FTG_Editor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 410–416

```
412 Вызывает Collector.AddReferencedObject(OriginalTextureGraph)
413 Вызывает Collector.AddReferencedObject(EditedTextureGraph)
414 Вызывает Collector.AddReferencedObject(TG_EdGraph)
415 Вызывает Collector.AddReferencedObject(TG_Parameters)
```

<a id="sym-819867"></a>

## FTG_Editor::GetTextureGraphInterface

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 418 · function

```
class:UMixInterface * FTG_Editor::GetTextureGraphInterface() const
```

AST · строки 418–421

```
420 Возвращает EditedTextureGraph
```

<a id="sym-819868"></a>

## FTG_Editor::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 423 · function

```
void FTG_Editor::Tick(float DeltaTime)
```

AST · строки 423–427

```
425 Вызывает RefreshViewport()
426 Вызывает RefreshErrors()
```

<a id="sym-819869"></a>

## FTG_Editor::GetStatId

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 429 · function

```
TStatId FTG_Editor::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает TStatId()
```

<a id="sym-819870"></a>

## FTG_Editor::GetOriginalObjectName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 434 · function

```
FText FTG_Editor::GetOriginalObjectName() const
```

AST · строки 434–437

```
436 Возвращает FText::FromString(GetEditingObjects()[0]->GetName())
```

<a id="sym-819871"></a>

## FTG_Editor::MakeAssetReferenceFilter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 439 · function

```
TSharedPtr<IAssetReferenceFilter> FTG_Editor::MakeAssetReferenceFilter() const
```

AST · строки 439–449

```
441 Если (GEditor)
443   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
444   Вызывает AssetReferenceFilterContext.AddReferencingAssets(GetEditingObjects())
445   Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
448 Возвращает {}
```

<a id="sym-819872"></a>

## FTG_Editor::CreateNewExpression

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 451 · function

```
UTG_Expression * FTG_Editor::CreateNewExpression(UClass * NewExpressionClass,const FVector2D & NodePos,bool bAutoSelect,bool bAutoAssignResource,const class UEdGraph * Graph)
```

AST · строки 451–463

```
453 Вызывает check(NewExpressionClass->IsChildOf(UTG_Expression::StaticClass()))
455 Объявляет — UTG_EdGraph* ExpressionGraph = Graph ? ToRawPtr(CastChecked<UTG_EdGraph>(const_cast<UEdGraph*>(Graph))) : ToRawPtr(TG_EdGraph);
456 Вызывает ExpressionGraph->Modify()
460 Вызывает EditedTextureGraph->Modify()
462 Возвращает nullptr
```

<a id="sym-819873"></a>

## FTG_Editor::RegisterToolbar

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 465 · function

```
void FTG_Editor::RegisterToolbar()
```

AST · строки 465–540

```
467 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
468 Объявляет — FName ParentName;
469 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
471 Объявляет — UToolMenu* ToolBar = ToolMenus->IsMenuRegistered(MenuName) ? ToolMenus->FindMenu(MenuName) : ToolMenus->RegisterMenu(MenuName, ParentName, EMultiBoxType::ToolBar);
473 Объявляет — const FTG_EditorCommands& TG_EditorCommands = FTG_EditorCommands::Get();
475 Объявляет — const FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
477 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("TG_Toolbar", TAttribute<FText>(), InsertAfterAssetSection);
479 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( FTG_EditorCommands::Get().ExportAsUAsset, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Export")))
485 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( FTG_EditorCommands::Get().RunGraph, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Update")))
491 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( FTG_EditorCommands::Get().AutoUpdateGraph, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Update")))
497 Ветка препроцессора — #if UE_BUILD_DEBUG
498   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( FTG_EditorCommands::Get().LogGraph, TAttribute<FText>(), FText::FromString("Log current state of Texture Graph (only available in debug builds)"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FontEditor.Update")))
506 Объявляет — FToolMenuSection& TabsSection = ToolBar->AddSection("Texture Graph Windows", TAttribute<FText>(), InsertAfterAssetSection);
508 Объявляет — FToolMenuEntry TabsMenu = FToolMenuEntry::InitComboButton( "Windows", FUIAction(), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InSubMenu) { FToolMenuSection& Section = InSubMenu->FindOrAddSection("TextureGraphWindowsOptions"); if (WorkspaceMenuCategory) { for (auto& item : WorkspaceMenuCategory->GetChildItems()) { TSharedPtr<FTabSpawnerEntry> Spawner = item->AsSpawnerEntry(); Section.AddMenuEntry(Spawner->GetTabType(), Spawner->GetDisplayName(), Spawner->GetTooltipText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FTG_Editor::HandleTabWindowSelected, Spawner->GetTabType(), Spawner->GetDisplayName().ToString()), FCanExecuteAction(), FIsActionChecked::CreateLambda([this,&item]() {return GetTabSelected(item->AsSpawnerEntry()->GetTabType()); }) ), EUserInterfaceActionType::Check); } } }), LOCTEXT("TextureGraphWindows_Label", "Windows"), LOCTEXT("TextureGraphWindows_Tooltip", "Show/Hide Texture Graph tab windows"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette") );
536 Записывает в TabsMenu.StyleNameOverride значение "CalloutToolbar"
537 Вызывает TabsSection.AddEntry(TabsMenu)
```

<a id="sym-819874"></a>

## FTG_Editor::RegisterToolbar::__anonb4dcf2fd0102

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 512 · function

```
FTG_Editor::RegisterToolbar::__anonb4dcf2fd0102(UToolMenu* InSubMenu)
```

Лямбда AST · строки 512–531

```
511 Захват лямбды — [this]
513 Объявляет — FToolMenuSection& Section = InSubMenu->FindOrAddSection("TextureGraphWindowsOptions");
514 Если (WorkspaceMenuCategory)
516   Перебор — for (auto& item : WorkspaceMenuCategory->GetChildItems())
518     Объявляет — TSharedPtr<FTabSpawnerEntry> Spawner = item->AsSpawnerEntry();
519     Вызывает Section.AddMenuEntry(Spawner->GetTabType(), Spawner->GetDisplayName(), Spawner->GetTooltipText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FTG_Editor::HandleTabWindowSelected, Spawner->GetTabType(), Spawner->GetDisplayName().ToString()), FCanExecuteAction(), FIsActionChecked::CreateLambda([this,&item]() {return GetTabSelected(item->AsSpawnerEntry()->GetTabType()); }) ), EUserInterfaceActionType::Check)
```

<a id="sym-819875"></a>

## FTG_Editor::RegisterToolbar::__anonb4dcf2fd0102::__anonb4dcf2fd0202

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 526 · function

```
FTG_Editor::RegisterToolbar::__anonb4dcf2fd0102::__anonb4dcf2fd0202()
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [this,&item]
526 Возвращает GetTabSelected(item->AsSpawnerEntry()->GetTabType())
```

<a id="sym-819876"></a>

## FTG_Editor::HandleTabWindowSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 542 · function

```
void FTG_Editor::HandleTabWindowSelected(const FName TabID,const FString OuputName)
```

AST · строки 542–553

```
544 Объявляет — TSharedPtr<SDockTab> Tab = GetTabManager()->FindExistingLiveTab(TabID);
545 Если (Tab)
547   Вызывает Tab->RequestCloseTab()
549 Иначе
551   Вызывает GetTabManager()->TryInvokeTab(TabID)
```

<a id="sym-819877"></a>

## FTG_Editor::GetTabSelected

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 555 · function

```
bool FTG_Editor::GetTabSelected(const FName TabID)
```

AST · строки 555–564

```
557 Объявляет — TSharedPtr<SDockTab> Tab = GetTabManager()->FindExistingLiveTab(TabID);
558 Если (Tab)
560   Возвращает true
563 Возвращает false
```

<a id="sym-819878"></a>

## FTG_Editor::IsShowingAutoUpdate

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 566 · function

```
bool FTG_Editor::IsShowingAutoUpdate() const
```

AST · строки 566–569

```
568 Возвращает bAutoRunGraph
```

<a id="sym-819879"></a>

## FTG_Editor::ToggleAutoUpdate

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 571 · function

```
void FTG_Editor::ToggleAutoUpdate()
```

AST · строки 571–578

```
573 Записывает в bAutoRunGraph значение !bAutoRunGraph
574 Если (bAutoRunGraph)
576   Вызывает OnRunGraph_Clicked()
```

<a id="sym-819880"></a>

## FTG_Editor::CanEnableOnRun

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 580 · function

```
bool FTG_Editor::CanEnableOnRun()
```

Возвращает результат применения оператора ! к bAutoRunGraph.

AST · строки 580–583

```
582 Возвращает !bAutoRunGraph
```

<a id="sym-819881"></a>

## FTG_Editor::PostInitAssetEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 585 · function

```
void FTG_Editor::PostInitAssetEditor()
```

AST · строки 585–594

```
589 Если (TSharedPtr<STG_EditorViewport> Viewport = GetEditorViewport())
591   Объявляет — FEditorViewportClient& ViewportClient = Viewport->GetViewportClient();
592   Вызывает ViewportClient.ReceivedFocus(ViewportClient.Viewport)
```

<a id="sym-819882"></a>

## FTG_Editor::BindCommands

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 597 · function

```
void FTG_Editor::BindCommands()
```

AST · строки 597–641

```
599 Объявляет — const FTG_EditorCommands& TGEditorCommands = FTG_EditorCommands::Get();
601 Вызывает ToolkitCommands->MapAction( TGEditorCommands.RunGraph, FExecuteAction::CreateSP(this, &FTG_Editor::OnRunGraph_Clicked), FCanExecuteAction::CreateSP(this, &FTG_Editor::CanEnableOnRun))
606 Вызывает ToolkitCommands->MapAction( TGEditorCommands.AutoUpdateGraph, FExecuteAction::CreateSP(this, &FTG_Editor::ToggleAutoUpdate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTG_Editor::IsShowingAutoUpdate))
612 Вызывает ToolkitCommands->MapAction( TGEditorCommands.LogGraph, FExecuteAction::CreateSP(this, &FTG_Editor::OnLogGraph_Clicked))
616 Вызывает ToolkitCommands->MapAction( TGEditorCommands.ExportAsUAsset, FExecuteAction::CreateSP(this, &FTG_Editor::ExportAsUAsset))
620 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateSP(this, &FTG_Editor::UndoGraphAction))
624 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateSP(this, &FTG_Editor::RedoGraphAction))
628 Вызывает GraphEditorCommands->MapAction( TGEditorCommands.ConvertInputParameterToConstant, FExecuteAction::CreateSP(this, &FTG_Editor::OnConvertInputParameterToFromConstant))
632 Вызывает GraphEditorCommands->MapAction( TGEditorCommands.ConvertInputParameterFromConstant, FExecuteAction::CreateSP(this, &FTG_Editor::OnConvertInputParameterToFromConstant))
636 Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &FTG_Editor::OnRenameNodeClicked), FCanExecuteAction::CreateSP(this, &FTG_Editor::CanRenameNode))
```

<a id="sym-819883"></a>

## FTG_Editor::OnRunGraph_Clicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 643 · function

```
void FTG_Editor::OnRunGraph_Clicked()
```

AST · строки 643–650

```
646 Если (EditedTextureGraph)
648   Вызывает EditedTextureGraph->TriggerUpdate(false)
```

<a id="sym-819884"></a>

## FTG_Editor::OnRenderingDone

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 651 · function

```
void FTG_Editor::OnRenderingDone(UMixInterface * TextureGraph,const FInvalidationDetails * Details)
```

AST · строки 651–656

```
653 Если (TextureGraph != nullptr)
```

<a id="sym-819885"></a>

## FTG_Editor::OnBatchQueued

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 658 · function

```
void FTG_Editor::OnBatchQueued(UMixInterface * TextureGraph,const FInvalidationDetails * Details)
```

AST · строки 658–666

```
660 Если (TextureGraph != nullptr)
662   Вызывает GetEditorViewport()->UpdateRenderMode()
663   Вызывает RefreshNodePreview(GraphEditorWidget->GetSelectedNodes(), Details, true)
664   Вызывает RefreshViewport()
```

<a id="sym-819886"></a>

## FTG_Editor::OnPreviewMeshChangedEvent

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 668 · function

```
void FTG_Editor::OnPreviewMeshChangedEvent()
```

Передаёт управление SetViewportPreviewMesh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 668–671

```
670 Вызывает SetViewportPreviewMesh()
```

<a id="sym-819887"></a>

## FTG_Editor::OnViewportMaterialChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 673 · function

```
void FTG_Editor::OnViewportMaterialChanged()
```

AST · строки 673–696

```
675 Объявляет — const UTG_Node* FirstTargetNode = nullptr;
676 Вызывает EditedTextureGraph->Graph()->ForEachNodes([&](const UTG_Node* node, uint32 index) { if (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(node->GetExpression())) { if (!FirstTargetNode) { FirstTargetNode = node; } } })
687 Объявляет — FViewportSettings& ViewportSettings = EditedTextureGraph->GetSettings()->GetViewportSettings();
689 Если (FirstTargetNode && ViewportSettings.MaterialMappingInfos.Num() > 0)
691   Вызывает ViewportSettings.SetDefaultTarget(FirstTargetNode->GetNodeName())
694 Вызывает GetEditorViewport()->GenerateRendermodeToolbar()
695 Вызывает GetEditorViewport()->InitRenderModes(EditedTextureGraph)
```

<a id="sym-819888"></a>

## FTG_Editor::OnViewportMaterialChanged::__anonb4dcf2fd0302

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 677 · function

```
FTG_Editor::OnViewportMaterialChanged::__anonb4dcf2fd0302(const UTG_Node* node, uint32 index)
```

Лямбда AST · строки 677–685

```
676 Захват лямбды — [&]
678 Если (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(node->GetExpression()))
680   Если (!FirstTargetNode)
682     Записывает в FirstTargetNode значение node
```

<a id="sym-819889"></a>

## FTG_Editor::OnMaterialMappingChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 698 · function

```
void FTG_Editor::OnMaterialMappingChanged()
```

AST · строки 698–701

```
700 Вызывает GetEditorViewport()->UpdateRenderMode()
```

<a id="sym-819890"></a>

## FTG_Editor::OnLogGraph_Clicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 703 · function

```
void FTG_Editor::OnLogGraph_Clicked()
```

AST · строки 703–710

```
706 Если (EditedTextureGraph)
708   Вызывает EditedTextureGraph->Log()
```

<a id="sym-819891"></a>

## FTG_Editor::UndoGraphAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 712 · function

```
void FTG_Editor::UndoGraphAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 712–717

```
716 Вызывает GEditor->UndoTransaction()
```

<a id="sym-819892"></a>

## FTG_Editor::PostUndo

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 719 · function

```
void FTG_Editor::PostUndo(bool bSuccess)
```

AST · строки 719–742

```
721 Если (bSuccess)
723   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditorWidget)
725     Вызывает FocusedGraphEd->ClearSelectionSet()
728   Вызывает OnGraphChanged(EditedTextureGraph->Graph(), nullptr, false)
731   Объявляет — bool bNeedOpenGraphEditor = false;
733   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditorWidget)
736     Вызывает GraphEditorWidget->NotifyGraphChanged()
740   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-819893"></a>

## FTG_Editor::RedoGraphAction

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 744 · function

```
void FTG_Editor::RedoGraphAction()
```

Передаёт управление GEditor->RedoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 744–748

```
747 Вызывает GEditor->RedoTransaction()
```

<a id="sym-819894"></a>

## FTG_Editor::ReplicateExtraNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 750 · function

```
void FTG_Editor::ReplicateExtraNodes() const
```

AST · строки 750–770

```
752 Если (TG_EdGraph)
754   Если (UTG_Graph* Graph = EditedTextureGraph->Graph())
756     Объявляет — TArray<TObjectPtr<const UObject>> ExtraNodes;
757     Перебор — for (const UEdGraphNode* GraphNode : TG_EdGraph->Nodes)
759       Вызывает check(GraphNode)
760       Если (!GraphNode->IsA<UTG_EdGraphNode>())
762         Вызывает ExtraNodes.Add(GraphNode)
767     Вызывает Graph->SetExtraEditorNodes(ExtraNodes)
```

<a id="sym-819895"></a>

## FTG_Editor::OnCreateComment

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 771 · function

```
void FTG_Editor::OnCreateComment()
```

AST · строки 771–786

```
773 Если (TG_EdGraph)
775   Объявляет — FTG_EdGraphSchemaAction_NewComment CommentAction;
777   Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(TG_EdGraph);
778   Объявляет — FVector2f Location = FVector2f::ZeroVector;
779   Если (GraphEditorPtr)
781     Записывает в Location значение GraphEditorPtr->GetPasteLocation2f()
784   Вызывает CommentAction.PerformAction(TG_EdGraph, nullptr, Location)
```

<a id="sym-819896"></a>

## FTG_Editor::GetCurrentSelectedTG_EdGraphNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 788 · function

```
TArray<UTG_EdGraphNode * > FTG_Editor::GetCurrentSelectedTG_EdGraphNodes() const
```

AST · строки 788–804

```
790 Объявляет — TArray<UTG_EdGraphNode*> EdGraphNodes;
791 Если (GraphEditorWidget.IsValid())
793   Объявляет — auto SelectedNodes = GraphEditorWidget->GetSelectedNodes();
794   Перебор — for (const auto SelectedNode : SelectedNodes)
796     Если (UTG_EdGraphNode* EdGraphNode = Cast<UTG_EdGraphNode>(SelectedNode))
798       Вызывает check(EdGraphNode)
799       Вызывает EdGraphNodes.Add(EdGraphNode)
803 Возвращает EdGraphNodes
```

<a id="sym-819897"></a>

## FTG_Editor::OnRenameNodeClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 806 · function

```
void FTG_Editor::OnRenameNodeClicked()
```

AST · строки 806–819

```
808 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditorWidget->GetSelectedNodes();
809 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
811   Объявляет — UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt);
812   Если (SelectedNode != nullptr && SelectedNode->GetCanRenameNode())
814     Объявляет — bool ToRename = true;
815     Вызывает GraphEditorWidget->IsNodeTitleVisible(SelectedNode, ToRename)
816     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-819898"></a>

## FTG_Editor::CanRenameNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 821 · function

```
bool FTG_Editor::CanRenameNode() const
```

AST · строки 821–830

```
823 Объявляет — TArray<UTG_EdGraphNode*> SelectedNodes = GetCurrentSelectedTG_EdGraphNodes();
824 Если ( SelectedNodes.Num() == 1)
826   Возвращает SelectedNodes[0]->bCanRenameNode
829 Возвращает false
```

<a id="sym-819899"></a>

## FTG_Editor::OnConvertInputParameterToFromConstant

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 831 · function

```
void FTG_Editor::OnConvertInputParameterToFromConstant()
```

AST · строки 831–852

```
833 Объявляет — TArray<UTG_EdGraphNode*> EdGraphNodes = GetCurrentSelectedTG_EdGraphNodes();
834 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "TGEditorConvertInputNode", "TS Editor: Convert Input Node"));
836 Перебор — for (auto EdNode : EdGraphNodes)
838   Объявляет — UTG_Node* TGNode = EdNode->GetNode();
839   Если (TGNode && TGNode->GetExpression())
841     Объявляет — UTG_Expression_InputParam* InputParamExp = Cast< UTG_Expression_InputParam>(TGNode->GetExpression());
842     Если (InputParamExp)
844       Объявляет — bool bIsConstant = InputParamExp->bIsConstant;
845       Если (bIsConstant)
846         Вызывает InputParamExp->SetbIsConstant(false)
847       Иначе
848         Вызывает InputParamExp->SetbIsConstant(true)
```

<a id="sym-819900"></a>

## FTG_Editor::OnVerifyNodeTextCommit

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 854 · function

```
bool FTG_Editor::OnVerifyNodeTextCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

AST · строки 854–868

```
856 Объявляет — bool bValid = true;
858 Если (UTG_EdGraphNode* EdNode = Cast<UTG_EdGraphNode>(NodeBeingChanged))
860   Объявляет — UTG_Node* TGNode = EdNode->GetNode();
861   Если ( TGNode && NewText.ToString().Len() >= NAME_SIZE )
863     Записывает в OutErrorMessage значение FText::Format( LOCTEXT("TextureGraphNodeError_NameTooLong", "Node names must be less than {0} characters"), FText::AsNumber(NAME_SIZE))
864     Записывает в bValid значение false
867 Возвращает bValid
```

<a id="sym-819901"></a>

## FTG_Editor::CreateGraphEditorWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 870 · function

```
TSharedRef<class SGraphEditor> FTG_Editor::CreateGraphEditorWidget()
```

AST · строки 870–920

```
872 Если (!GraphEditorCommands)
874   Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList)
877 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
878 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FTG_Editor::OnSelectedNodesChanged)
879 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FTG_Editor::OnNodeDoubleClicked)
880 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FTG_Editor::OnNodeTitleCommitted)
881 Записывает в InEvents.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &FTG_Editor::OnVerifyNodeTextCommit)
882 Записывает в InEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &FTG_Editor::OnCreateGraphActionMenu)
886 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FTG_Editor::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &FTG_Editor::CanDeleteSelectedNodes))
890 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FTG_Editor::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &FTG_Editor::CanCopySelectedNodes))
894 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FTG_Editor::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &FTG_Editor::CanCutSelectedNodes))
898 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FTG_Editor::DuplicateSelectedNodes), FCanExecuteAction::CreateSP(this, &FTG_Editor::CanDuplicateSelectedNodes))
902 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FTG_Editor::PasteNodes), FCanExecuteAction::CreateSP(this, &FTG_Editor::CanPasteNodes))
906 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP(this, &FTG_Editor::OnCreateComment) )
910 Возвращает SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(true) .Appearance(this, &FTG_Editor::GetGraphAppearance) .GraphToEdit(TG_EdGraph) .GraphEvents(InEvents) .ShowGraphStateOverlay(false) .AutoExpandActionMenu(true) .AssetEditorToolkit(this->AsShared())
```

<a id="sym-819902"></a>

## FTG_Editor::OnCreateGraphActionMenu

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 922 · function

```
FActionMenuContent FTG_Editor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 922–934

```
924 Объявляет — TSharedRef<STG_GraphActionMenu> ActionMenu = SNew(STG_GraphActionMenu) .GraphObj(InGraph) .NewNodePosition(FDeprecateSlateVector2D(InNodePosition)) .DraggedFromPins(InDraggedPins) .AutoExpandActionMenu(bAutoExpand) .OnClosedCallback(InOnMenuClosed);
933 Возвращает FActionMenuContent(ActionMenu, ActionMenu->GetFilterTextBox())
```

<a id="sym-819903"></a>

## FTG_Editor::CreateNodePreviewWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 936 · function

```
TSharedRef<STG_NodePreviewWidget> FTG_Editor::CreateNodePreviewWidget()
```

AST · строки 936–940

```
938 Возвращает SNew(STG_NodePreviewWidget) .OnNodeBlobChanged(this, &FTG_Editor::OnSelectedBlobChanged)
```

<a id="sym-819904"></a>

## FTG_Editor::CreateTextureDetailsWidget

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 942 · function

```
TSharedRef<class STG_TextureDetails> FTG_Editor::CreateTextureDetailsWidget()
```

Возвращает результат SNew с аргументами STG_TextureDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–945

```
944 Возвращает SNew(STG_TextureDetails)
```

<a id="sym-819905"></a>

## FTG_Editor::GetGraphAppearance

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 947 · function

```
FGraphAppearanceInfo FTG_Editor::GetGraphAppearance() const
```

AST · строки 947–954

```
949 Объявляет — FGraphAppearanceInfo AppearanceInfo;
951 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_TG_", "TEXTURE GRAPH")
953 Возвращает AppearanceInfo
```

<a id="sym-819906"></a>

## FTG_Editor::BuildSubTools

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 956 · function

```
void FTG_Editor::BuildSubTools()
```

AST · строки 956–968

```
958 Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
960 Объявляет — TArray<FAdvancedPreviewSceneModule::FDetailDelegates> Delegates;
961 Вызывает Delegates.Add({ OnPreviewSceneChangedDelegate })
962 Записывает в AdvancedPreviewSettingsWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(GetEditorViewport()->GetPreviewScene(), nullptr, TArray<FAdvancedPreviewSceneModule::FDetailCustomizationInfo>(), TArray<FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo>(), Delegates)
964 Если (PreviewSceneSettingsDockTab.IsValid())
966   Вызывает PreviewSceneSettingsDockTab.Pin()->SetContent(AdvancedPreviewSettingsWidget.ToSharedRef())
```

<a id="sym-819907"></a>

## FTG_Editor::OnEditorLayoutChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 970 · function

```
void FTG_Editor::OnEditorLayoutChanged()
```

AST · строки 970–975

```
972 Вызывает BuildSubTools()
974 Вызывает OnPreviewSceneChangedDelegate.Broadcast(GetEditorViewport()->GetPreviewScene())
```

<a id="sym-819908"></a>

## FTG_Editor::SpawnTab_GraphEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 977 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_GraphEditor(const FSpawnTabArgs & Args)
```

AST · строки 977–986

```
979 Вызывает check(Args.GetTabId() == FTG_EditorTabs::GraphEditorId)
981 Возвращает SNew(SDockTab) .TabColorScale(GetTabColorScale()) [ GraphEditorWidget.ToSharedRef() ]
```

<a id="sym-819909"></a>

## FTG_Editor::SetViewportPreviewMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 988 · function

```
void FTG_Editor::SetViewportPreviewMesh()
```

AST · строки 988–997

```
990 Объявляет — TObjectPtr<UStaticMesh> PreviewMesh = EditedTextureGraph->GetSettings()->GetPreviewMesh();
992 Если (!PreviewMesh || !SetPreviewAsset(PreviewMesh))
995   Вызывает GetEditorViewport()->InitPreviewMesh()
```

<a id="sym-819910"></a>

## FTG_Editor::SpawnTab_Viewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 999 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Viewport(const FSpawnTabArgs & Args)
```

AST · строки 999–1019

```
1001 Вызывает check(Args.GetTabId() == FTG_EditorTabs::ViewportTabId)
1003 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab);
1005 Записывает в MakeViewportFunc значение [this](const FAssetEditorViewportConstructionArgs& InArgs) { return SNew(STG_EditorViewport) .InTextureGraph(EditedTextureGraph); }
1011 Записывает в ViewportTabContent значение MakeShareable(new FEditorViewportTabContent())
1012 Вызывает ViewportTabContent->OnViewportTabContentLayoutChanged().AddRaw(this, &FTG_Editor::OnEditorLayoutChanged)
1013 Объявляет — const FString LayoutId = FString("TG_EditorViewport");
1014 Вызывает ViewportTabContent->Initialize(MakeViewportFunc, DockableTab, LayoutId)
1016 Вызывает SetViewportPreviewMesh()
1018 Возвращает DockableTab
```

<a id="sym-819911"></a>

## FTG_Editor::SpawnTab_Viewport::__anonb4dcf2fd0402

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1006 · function

```
FTG_Editor::SpawnTab_Viewport::__anonb4dcf2fd0402(const FAssetEditorViewportConstructionArgs& InArgs)
```

Лямбда AST · строки 1006–1009

```
1005 Захват лямбды — [this]
1007 Возвращает SNew(STG_EditorViewport) .InTextureGraph(EditedTextureGraph)
```

<a id="sym-819912"></a>

## FTG_Editor::SpawnTab_TG_Properties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1021 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_TG_Properties(const FSpawnTabArgs & Args)
```

AST · строки 1021–1033

```
1023 Вызывает check(Args.GetTabId() == FTG_EditorTabs::PropertiesTabId)
1025 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) [ DetailsView.ToSharedRef() ];
1030 Записывает в SpawnedDetailsTab значение DetailsTab
1032 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-819913"></a>

## FTG_Editor::SpawnTab_Palette

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1035 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Palette(const FSpawnTabArgs & Args)
```

AST · строки 1035–1045

```
1037 Вызывает check(Args.GetTabId() == FTG_EditorTabs::PaletteTabId)
1039 Объявляет — TSharedRef<SDockTab> DockableTab = SNew(SDockTab) [ Palette.ToSharedRef() ];
1043 Записывает в PaletteTab значение DockableTab
1044 Возвращает DockableTab
```

<a id="sym-819914"></a>

## FTG_Editor::SpawnTab_Find

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1047 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Find(const FSpawnTabArgs & Args)
```

AST · строки 1047–1052

```
1049 Вызывает check(Args.GetTabId() == FTG_EditorTabs::FindTabId)
1051 Возвращает SNew(SDockTab)
```

<a id="sym-819915"></a>

## FTG_Editor::SpawnTab_PreviewSceneSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1054 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_PreviewSceneSettings(const FSpawnTabArgs & Args)
```

AST · строки 1054–1062

```
1056 Вызывает check( Args.GetTabId() == FTG_EditorTabs::PreviewSceneSettingsTabId )
1057 Возвращает SAssignNew(PreviewSceneSettingsDockTab, SDockTab) .Label( LOCTEXT("TG_EditorPreviewSceneSettings_TabTitle", "Preview Scene Settings") ) [ AdvancedPreviewSettingsWidget.IsValid() ? AdvancedPreviewSettingsWidget.ToSharedRef() : SNullWidget::NullWidget ]
```

<a id="sym-819916"></a>

## FTG_Editor::SpawnTab_ParameterDefaults

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1064 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_ParameterDefaults(const FSpawnTabArgs & Args)
```

AST · строки 1064–1075

```
1066 Вызывает check(Args.GetTabId() == FTG_EditorTabs::ParameterDefaultsTabId)
1068 Возвращает SNew(SDockTab) [ SNew(SBox) [ ParameterView.ToSharedRef() ] ]
```

<a id="sym-819917"></a>

## FTG_Editor::SpawnTab_NodePreview

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1077 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_NodePreview(const FSpawnTabArgs & Args)
```

AST · строки 1077–1087

```
1079 Вызывает check(Args.GetTabId() == FTG_EditorTabs::NodePreviewTabId)
1081 Возвращает SNew(SDockTab) // .Label(LOCTEXT("NodeViewer", "Node Viewer")) .TabColorScale(GetTabColorScale()) [ NodePreview.ToSharedRef() ]
```

<a id="sym-819918"></a>

## FTG_Editor::SpawnTab_Output

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1089 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Output(const FSpawnTabArgs & Args)
```

AST · строки 1089–1142

```
1091 Вызывает check(Args.GetTabId() == FTG_EditorTabs::OutputTabId)
1093 Объявляет — TSharedPtr<SDockTab> OutputTab = SNew(SDockTab) .Label(LOCTEXT("Outputs", "Outputs")) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Fill) [ OutputView.ToSharedRef() ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(10) .FillWidth(0.8) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromName("Export Texture Output")) ] + SHorizontalBox::Slot() .Padding(10) .FillWidth(0.2) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SBox) .MinDesiredWidth(300) [ SNew(SPrimaryButton) .Text(LOCTEXT("Export", "Export")) .OnClicked(this, &FTG_Editor::OnExportClick) ] ] ] ] ];
1141 Возвращает OutputTab.ToSharedRef()
```

<a id="sym-819919"></a>

## FTG_Editor::ExportAsUAsset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1144 · function

```
void FTG_Editor::ExportAsUAsset()
```

Передаёт управление OnExportClick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1144–1147

```
1146 Вызывает OnExportClick()
```

<a id="sym-819920"></a>

## FTG_Editor::OnExportClick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1149 · function

```
FReply FTG_Editor::OnExportClick()
```

AST · строки 1149–1161

```
1151 Объявляет — TSharedPtr<STG_OutputSelectionDlg> ExportSelectionWidget = SNew(STG_OutputSelectionDlg) .Title(LOCTEXT("Export Selection", "Choose outputs to export")) .EdGraph(TG_EdGraph);
1156 Если (ExportSelectionWidget->ShowModal() == EAppReturnType::Ok)
1158   Вызывает FTG_HelperFunctions::ExportAsync(EditedTextureGraph, "", "", this->TargetExportSettings, false)
1160 Возвращает FReply::Handled()
```

<a id="sym-819921"></a>

## FTG_Editor::SpawnTab_PreviewSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1163 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 1163–1175

```
1165 Вызывает check(Args.GetTabId() == FTG_EditorTabs::PreviewSettingsTabId)
1167 Объявляет — TSharedPtr<SDockTab> PreviewSettingsTab = SNew(SDockTab) [ PreviewSettingsView.ToSharedRef() ];
1172 Вызывает GetPreviewSettingsView()->SetObject(EditedTextureGraph->GetSettings(), true)
1174 Возвращает PreviewSettingsTab.ToSharedRef()
```

<a id="sym-819922"></a>

## FTG_Editor::SpawnTab_Errors

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1177 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_Errors(const FSpawnTabArgs & Args)
```

AST · строки 1177–1187

```
1179 Вызывает check(Args.GetTabId() == FTG_EditorTabs::ErrorsTabId)
1181 Объявляет — TSharedPtr<SDockTab> ErrorTab = SNew(SDockTab) [ ErrorsWidget.ToSharedRef() ];
1186 Возвращает ErrorTab.ToSharedRef()
```

<a id="sym-819923"></a>

## FTG_Editor::SpawnTab_TextureDetails

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1189 · function

```
TSharedRef<SDockTab> FTG_Editor::SpawnTab_TextureDetails(const FSpawnTabArgs & Args)
```

AST · строки 1189–1201

```
1191 Вызывает check(Args.GetTabId() == FTG_EditorTabs::TextureDetailsTabId)
1193 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .TabColorScale(GetTabColorScale()) [ TextureDetails.ToSharedRef() ];
1199 Записывает в NodeHistogramTab значение SpawnedTab
1200 Возвращает SpawnedTab
```

<a id="sym-819924"></a>

## FTG_Editor::GetEditorViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1203 · function

```
TSharedPtr<STG_EditorViewport> FTG_Editor::GetEditorViewport() const
```

AST · строки 1203–1212

```
1205 Если (ViewportTabContent.IsValid())
1208   Возвращает StaticCastSharedPtr<STG_EditorViewport>(ViewportTabContent->GetFirstViewport())
1211 Возвращает nullptr
```

<a id="sym-819925"></a>

## FTG_Editor::OnSelectedNodesChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1214 · function

```
void FTG_Editor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

AST · строки 1214–1241

```
1216 Объявляет — TArray<UObject*> SelectedObjects;
1218 Объявляет — UObject* EditObject = nullptr;
1224 Цикл — for (TSet<class UObject*>::TConstIterator SetIt(NewSelection); SetIt; ++SetIt)
1226   Если (UTG_EdGraphNode* GraphNode = Cast<UTG_EdGraphNode>(*SetIt))
1228     Вызывает SelectedObjects.Add(GraphNode->GetDetailsObject())
1232     Вызывает GraphNode->UpdatePinsEditCondition()
1236 Вызывает GetDetailView()->SetObjects(SelectedObjects, true)
1237 Вызывает FocusDetailsPanel()
1239 Вызывает RefreshPreviewViewport()
1240 Вызывает RefreshNodePreview(NewSelection, nullptr, false)
```

<a id="sym-819926"></a>

## FTG_Editor::OnNodeDoubleClicked

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1243 · function

```
void FTG_Editor::OnNodeDoubleClicked(UEdGraphNode * Node)
```

AST · строки 1243–1257

```
1245 Объявляет — UTG_EdGraphNode* GraphNode = Cast<UTG_EdGraphNode>(Node);
1246 Объявляет — UTG_Node* TGNode = GraphNode ? GraphNode->GetNode() : nullptr;
1248 Если (TGNode && TGNode->GetExpression())
1250   Объявляет — const UTG_Expression_TextureGraph* TextureGraphExpression = Cast<UTG_Expression_TextureGraph>(TGNode->GetExpression());
1252   Если (TextureGraphExpression && TextureGraphExpression->TextureGraph)
1254     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(TextureGraphExpression->TextureGraph)
```

<a id="sym-819927"></a>

## FTG_Editor::DeleteSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1260 · function

```
void FTG_Editor::DeleteSelectedNodes()
```

AST · строки 1260–1280

```
1262 Если (GraphEditorWidget.IsValid())
1264   Объявляет — auto SelectedNodes = GraphEditorWidget->GetSelectedNodes();
1266   Объявляет — TArray<UEdGraphNode*> EdGraphNodes;
1267   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
1269     Вызывает EdGraphNodes.Add(CastChecked<UEdGraphNode>(*NodeIt))
1272   Объявляет — bool bChanged = DeleteNodes(EdGraphNodes);
1274   Если (bChanged)
1276     Вызывает GraphEditorWidget->ClearSelectionSet()
```

<a id="sym-819928"></a>

## FTG_Editor::DeleteNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1282 · function

```
bool FTG_Editor::DeleteNodes(TArray<UEdGraphNode * > NodesToDelete,bool ForceDelete)
```

AST · строки 1282–1318

```
1284 Объявляет — UTG_Graph* TextureGraph = EditedTextureGraph->Graph();
1285 Вызывает check(TG_EdGraph && TextureGraph)
1287 Объявляет — bool bGraphUpdated = false;
1289 Если (NodesToDelete.Num() > 0)
1291   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "TGEditorDeleteNode", "TG Editor: Delete Node"));
1292   Вызывает TG_EdGraph->Modify()
1294   Перебор — for (UEdGraphNode* EdGraphNode : NodesToDelete)
1296     Если (EdGraphNode->CanUserDeleteNode() || ForceDelete)
1298       Если (const UTG_EdGraphNode* TGEdGraphNode = Cast<UTG_EdGraphNode>(EdGraphNode))
1300         Объявляет — UTG_Node* TGNode = TGEdGraphNode->GetNode();
1301         Вызывает check(TGNode)
1303         Вызывает NodePreview->NodeDeleted(TGNode)
1304         Вызывает TextureGraph->RemoveNode(TGNode)
1306       Вызывает EdGraphNode->DestroyNode()
1307       Записывает в bGraphUpdated значение true
1311   Если (bGraphUpdated)
1313     Вызывает GraphEditorWidget->NotifyGraphChanged()
1317 Возвращает bGraphUpdated
```

<a id="sym-819929"></a>

## FTG_Editor::CanDeleteSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1320 · function

```
bool FTG_Editor::CanDeleteSelectedNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1320–1323

```
1322 Возвращает true
```

<a id="sym-819930"></a>

## FTG_Editor::CopySelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1325 · function

```
void FTG_Editor::CopySelectedNodes()
```

AST · строки 1325–1351

```
1328 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditorWidget->GetSelectedNodes();
1330 Объявляет — FString ExportedText;
1332 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
1334   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
1336     Вызывает Node->PrepareForCopying()
1340 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, /*out*/ ExportedText)
1341 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
1344 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
1346   Если (UTG_EdGraphNode* Node = Cast<UTG_EdGraphNode>(*SelectedIter))
1348     Вызывает Node->PostCopyNode()
```

<a id="sym-819931"></a>

## FTG_Editor::CanCopySelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1353 · function

```
bool FTG_Editor::CanCopySelectedNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1353–1356

```
1355 Возвращает true
```

<a id="sym-819932"></a>

## FTG_Editor::CutSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1358 · function

```
void FTG_Editor::CutSelectedNodes()
```

AST · строки 1358–1363

```
1360 Вызывает CopySelectedNodes()
1362 Вызывает DeleteSelectedDuplicatableNodes()
```

<a id="sym-819933"></a>

## FTG_Editor::CanCutSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1365 · function

```
bool FTG_Editor::CanCutSelectedNodes() const
```

AST · строки 1365–1368

```
1367 Возвращает CanCopySelectedNodes() && CanDeleteSelectedNodes()
```

<a id="sym-819934"></a>

## FTG_Editor::DuplicateSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1370 · function

```
void FTG_Editor::DuplicateSelectedNodes()
```

AST · строки 1370–1375

```
1373 Вызывает CopySelectedNodes()
1374 Вызывает PasteNodes()
```

<a id="sym-819935"></a>

## FTG_Editor::CanDuplicateSelectedNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1377 · function

```
bool FTG_Editor::CanDuplicateSelectedNodes() const
```

Возвращает результат CanCopySelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1377–1380

```
1379 Возвращает CanCopySelectedNodes()
```

<a id="sym-819936"></a>

## FTG_Editor::PasteNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1382 · function

```
void FTG_Editor::PasteNodes()
```

AST · строки 1382–1388

```
1384 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditorWidget)
1386   Вызывает PasteNodesHere(FocusedGraphEd->GetPasteLocation2f(), FocusedGraphEd->GetCurrentGraph())
```

<a id="sym-819937"></a>

## FTG_Editor::PasteNodesHere

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1390 · function

```
void FTG_Editor::PasteNodesHere(const FVector2D & Location,const class UEdGraph * Graph)
```

AST · строки 1390–1456

```
1393 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "TG_EditorPaste", "Texture Graph Editor: Paste"));
1394 Вызывает TG_EdGraph->Modify()
1395 Вызывает EditedTextureGraph->Modify()
1397 Объявляет — UTG_EdGraph* ExpressionGraph = Graph ? ToRawPtr(CastChecked<UTG_EdGraph>(const_cast<UEdGraph*>(Graph))) : ToRawPtr(TG_EdGraph);
1398 Вызывает ExpressionGraph->Modify()
1401 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditorWidget)
1403   Вызывает FocusedGraphEd->ClearSelectionSet()
1407 Объявляет — FString TextToImport;
1408 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1411 Объявляет — TSet<UEdGraphNode*> PastedNodes;
1412 Вызывает FEdGraphUtilities::ImportNodesFromText(ExpressionGraph, TextToImport, /*out*/ PastedNodes)
1413 Вызывает ExpressionGraph->FixDuplicatedNodesPinConnections(PastedNodes)
1416 Объявляет — FVector2D AvgNodePosition(0.0f, 0.0f);
1418 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
1420   Объявляет — UEdGraphNode* Node = *It;
1421   Обновляет AvgNodePosition.X операцией += с Node->NodePosX
1422   Обновляет AvgNodePosition.Y операцией += с Node->NodePosY
1425 Если (PastedNodes.Num() > 0)
1427   Объявляет — float InvNumNodes = 1.0f / float(PastedNodes.Num());
1428   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
1429   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
1432 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
1434   Объявляет — UEdGraphNode* Node = *It;
1437   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditorWidget)
1439     Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
1442   Записывает в Node->NodePosX значение (Node->NodePosX - AvgNodePosition.X) + Location.X
1443   Записывает в Node->NodePosY значение (Node->NodePosY - AvgNodePosition.Y) + Location.Y
1445   Вызывает Node->SnapToGrid(SNodePanel::GetSnapGridSize())
1448   Вызывает Node->CreateNewGuid()
1452 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditorWidget/*FocusedGraphEdPtr.Pin()*/)
1454   Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-819938"></a>

## FTG_Editor::CanPasteNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1458 · function

```
bool FTG_Editor::CanPasteNodes() const
```

AST · строки 1458–1464

```
1460 Объявляет — FString ClipboardContent;
1461 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
1463 Возвращает FEdGraphUtilities::CanImportNodesFromText(TG_EdGraph, ClipboardContent)
```

<a id="sym-819939"></a>

## FTG_Editor::OnNodeTitleCommitted

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1466 · function

```
void FTG_Editor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 1466–1475

```
1469 Если (NodeBeingChanged)
1471   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "TGEditorRenameNode", "TS Editor: Rename Node"));
1472   Вызывает NodeBeingChanged->Modify()
1473   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-819940"></a>

## FTG_Editor::OnSelectedBlobChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1477 · function

```
void FTG_Editor::OnSelectedBlobChanged(BlobPtr Blob)
```

Передаёт управление TextureDetails->CalculateHistogram с аргументами Blob, EditedTextureGraph. Сам вызов записан как отдельная инструкция.

AST · строки 1477–1481

```
1480 Вызывает TextureDetails->CalculateHistogram(Blob, EditedTextureGraph)
```

<a id="sym-819941"></a>

## FTG_Editor::DeleteSelectedDuplicatableNodes

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1483 · function

```
void FTG_Editor::DeleteSelectedDuplicatableNodes()
```

AST · строки 1483–1524

```
1485 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditorWidget;
1486 Если (!FocusedGraphEd)
1488   Завершает вызов без значения
1492 Объявляет — const FGraphPanelSelectionSet OldSelectedNodes = GraphEditorWidget->GetSelectedNodes();
1495 Объявляет — FGraphPanelSelectionSet RemainingNodes;
1496 Вызывает FocusedGraphEd->ClearSelectionSet()
1498 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(OldSelectedNodes); SelectedIter; ++SelectedIter)
1500   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
1501   Если ((Node != NULL) && Node->CanDuplicateNode())
1503     Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
1505   Иначе
1507     Вызывает RemainingNodes.Add(Node)
1512 Вызывает DeleteSelectedNodes()
1515 Вызывает FocusedGraphEd->ClearSelectionSet()
1517 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(RemainingNodes); SelectedIter; ++SelectedIter)
1519   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
1521     Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
```

<a id="sym-819942"></a>

## FTG_Editor::RefreshViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1527 · function

```
void FTG_Editor::RefreshViewport()
```

AST · строки 1527–1533

```
1529 Если (GetEditorViewport().IsValid())
1531   Вызывает GetEditorViewport()->RefreshViewport()
```

<a id="sym-819943"></a>

## FTG_Editor::RefreshTool

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1535 · function

```
void FTG_Editor::RefreshTool()
```

Передаёт управление RefreshViewport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1535–1538

```
1537 Вызывает RefreshViewport()
```

<a id="sym-819944"></a>

## FTG_Editor::RefreshDetailsView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1540 · function

```
void FTG_Editor::RefreshDetailsView() const
```

Передаёт управление DetailsView->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1540–1543

```
1542 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-819945"></a>

## FTG_Editor::SaveAsset_Execute

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1545 · function

```
void FTG_Editor::SaveAsset_Execute()
```

AST · строки 1545–1556

```
1547 Вызывает UE_LOGF(LogTextureGraphEditor, Log, "Saving Texture Graph %ls", *GetEditingObjects()[0]->GetName())
1550 Вызывает ReplicateExtraNodes()
1552 Если (UpdateOriginalTextureGraph())
1554   Вызывает ITG_Editor::SaveAsset_Execute()
```

<a id="sym-819946"></a>

## FTG_Editor::SaveAssetAs_Execute

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1558 · function

```
void FTG_Editor::SaveAssetAs_Execute()
```

AST · строки 1558–1568

```
1560 Вызывает UE_LOGF(LogTextureGraphEditor, Log, "Saving Texture Graph As %ls", *GetEditingObjects()[0]->GetName())
1563 Вызывает ReplicateExtraNodes()
1565 Вызывает UpdateOriginalTextureGraph()
1567 Вызывает ITG_Editor::SaveAssetAs_Execute()
```

<a id="sym-819947"></a>

## FTG_Editor::OnRequestClose

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1569 · function

```
bool FTG_Editor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 1569–1596

```
1571 Если (EditedTextureGraph->GetPackage()->IsDirty())
1574   Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, FText::Format( NSLOCTEXT("UnrealEd", "Prompt_TextureGraphEditorClose", "Would you like to apply the changes of the modified TextureGraph to the original TextureGraph?\n{0}\n(Selecting 'No' will cause all changes to be lost!)"), FText::FromString(OriginalTextureGraph->GetPathName())));
1580   Выбор ветви — switch (YesNoCancelReply)
1582     Ветка EAppReturnType::Yes
1584       Вызывает SaveAsset_Execute()
1585       Выходит из ближайшего цикла или switch — break;
1587     Ветка EAppReturnType::No
1588       Выходит из ближайшего цикла или switch — break;
1590     Ветка EAppReturnType::Cancel
1591       Возвращает false
1595 Возвращает true
```

<a id="sym-819948"></a>

## FTG_Editor::OnClose

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1598 · function

```
void FTG_Editor::OnClose()
```

AST · строки 1598–1619

```
1601 Если (FEngineAnalytics::IsAvailable())
1603   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1604   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("TimeActive.Seconds"), (FDateTime::Now() - SessionStartTime).GetTotalSeconds()))
1607   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.TextureGraph.SessionEnded"), Attributes)
1610 Вызывает ITG_Editor::OnClose()
1612 Если (EditedTextureGraph)
1617   Вызывает EditedTextureGraph->FlushInvalidations()
```

<a id="sym-819949"></a>

## FTG_Editor::UpdateOriginalTextureGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1621 · function

```
bool FTG_Editor::UpdateOriginalTextureGraph()
```

AST · строки 1621–1667

```
1624 Объявляет — FTextureGraphErrorReporter* ErrorReporter = TextureGraphEngine::GetErrorReporter(EditedTextureGraph);
1625 Если (ErrorReporter)
1628   Объявляет — const auto CompileErrors = TextureGraphEngine::GetErrorReporter(EditedTextureGraph)->GetCompilationErrors();
1629   Объявляет — const TArray<FTextureGraphErrorReport>* RecursiveErrors = CompileErrors.Find((int)ETextureGraphErrorType::RECURSIVE_CALL);
1630   Если (RecursiveErrors != nullptr && RecursiveErrors->Num() > 0)
1632     Объявляет — const FText Message = FText::FromString(TEXT("Cannot save as Recursive Errors found.\r\n") + (*RecursiveErrors)[0].ErrorMsg);
1633     Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, Message)
1634     Возвращает false
1637 Если (EditedTextureGraph->GetPackage()->IsDirty())
1640   Объявляет — const TMap<FName, FString>* MetaData = FMetaData::GetMapForObject(OriginalTextureGraph);
1643   Объявляет — FObjectDuplicationParameters Params = InitStaticDuplicateObjectParams(EditedTextureGraph, OriginalTextureGraph->GetOuter(), OriginalTextureGraph->GetFName(), RF_AllFlags, UTextureGraph::StaticClass(), EDuplicateMode::Normal, EInternalObjectFlags::None);
1647   Записывает в OriginalTextureGraph значение Cast<UTextureGraph>(StaticDuplicateObjectEx(Params))
1648   Ветка препроцессора — #ifdef UE_BUILD_DEBUG
1649     Записывает в OriginalTextureGraph->Graph()->IsRuntime значение 0
1652   Если (MetaData)
1654     Объявляет — FMetaData& PackageMetaData = OriginalTextureGraph->GetPackage()->GetMetaData();
1655     Вызывает PackageMetaData.SetObjectValues(OriginalTextureGraph, *MetaData)
1659   Вызывает OriginalTextureGraph->SetFlags(RF_Standalone)
1662   Вызывает EditedTextureGraph->GetPackage()->ClearDirtyFlag()
1663   Возвращает true
1666 Возвращает false
```

<a id="sym-819950"></a>

## FTG_Editor::FocusDetailsPanel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1669 · function

```
void FTG_Editor::FocusDetailsPanel()
```

AST · строки 1669–1675

```
1671 Если (SpawnedDetailsTab.IsValid() && !SpawnedDetailsTab.Pin()->IsForeground())
1673   Вызывает SpawnedDetailsTab.Pin()->DrawAttention()
```

<a id="sym-819951"></a>

## FTG_Editor::RefreshErrors

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1677 · function

```
void FTG_Editor::RefreshErrors()
```

AST · строки 1677–1728

```
1679 Объявляет — TArray< TSharedRef<class FTokenizedMessage> > Messages;
1681 Объявляет — FTextureGraphErrorReporter* ErrorReporter = TextureGraphEngine::GetErrorReporter(EditedTextureGraph);
1683 Если (ErrorReporter)
1686   Объявляет — const auto CompileErrors = TextureGraphEngine::GetErrorReporter(EditedTextureGraph)->GetCompilationErrors();
1689   Объявляет — FString NewErrorHash;
1691   Перебор — for (auto ErrorEntry : CompileErrors)
1693     Перебор — for (const FTextureGraphErrorReport& Error : ErrorEntry.Value)
1695       Обновляет NewErrorHash операцией += с FMD5::HashAnsiString(*Error.ErrorMsg)
1699   Если (NewErrorHash != ErrorHash)
1701     Записывает в ErrorHash значение NewErrorHash
1702     Перебор — for (auto ErrorEntry : CompileErrors)
1705       Перебор — for (FTextureGraphErrorReport& Error : ErrorEntry.Value)
1707         Объявляет — FString ErrorString = Error.GetFormattedMessage();
1708         Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Error);
1709         Если (Error.ReferenceObj != nullptr)
1711           Вызывает Line->SetMessageLink(FUObjectToken::Create(Error.ReferenceObj))
1713         Вызывает Line->AddToken(FTextToken::Create(FText::FromString(ErrorString)))
1715         Вызывает Messages.Add(Line)
1719     Вызывает ErrorsListing->ClearMessages()
1720     Вызывает ErrorsListing->AddMessages(Messages)
1723 Иначе
1725   Вызывает ErrorsListing->ClearMessages()
```

<a id="sym-819952"></a>

## FTG_Editor::OnFinishedChangingProperties

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1730 · function

```
void FTG_Editor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1730–1738

```
1733 Объявляет — bool bRefreshNodePreviews = false;
1734 Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
1736   Вызывает RefreshPreviewViewport()
```

<a id="sym-819953"></a>

## FTG_Editor::OnFinishedChangingSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1740 · function

```
void FTG_Editor::OnFinishedChangingSettings(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1740–1743

```
1741 Пустое тело функции.
```

<a id="sym-819954"></a>

## FTG_Editor::OnFinishedChangingOutput

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1745 · function

```
void FTG_Editor::OnFinishedChangingOutput(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1745–1748

```
1746 Пустое тело функции.
```

<a id="sym-819955"></a>

## FTG_Editor::UpdateParametersUI

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1750 · function

```
void FTG_Editor::UpdateParametersUI()
```

AST · строки 1750–1792

```
1752 Объявляет — auto Graph = EditedTextureGraph->Graph();
1753 Объявляет — auto Ids = Graph->GetParamIds();
1755 Объявляет — uint32 Hash = 0;
1756 Перебор — for (const FTG_Id& Id : Ids)
1758   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Id.IndexRaw()))
1760   Объявляет — UTG_Pin* Pin = Graph->GetPin(Id);
1762   Если (Pin)
1764     Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Pin->GetAliasName()))
1768 Если (Hash == ParametersHash)
1770   Завершает вызов без значения
1774 Записывает в ParametersHash значение Hash
1777 Записывает в TG_Parameters значение NewObject<UTG_Parameters>()
1779 Перебор — for (auto id : Ids)
1781   Объявляет — UTG_Pin* Pin = Graph->GetPin(id);
1783   Если (Pin && (Pin->IsInput() || Pin->IsSetting()))
1785     Объявляет — FTG_ParameterInfo Info{ id, Pin->GetAliasName() };
1786     Вызывает TG_Parameters->Parameters.Add(Info)
1789 Записывает в TG_Parameters->TextureGraph значение Graph
1791 Вызывает GetParameterView()->SetObject(TG_Parameters)
```

<a id="sym-819956"></a>

## FTG_Editor::RunGraph

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1794 · function

```
void FTG_Editor::RunGraph(bool Tweaking)
```

AST · строки 1794–1800

```
1796 Если (EditedTextureGraph && bAutoRunGraph)
1798   Вызывает EditedTextureGraph->TriggerUpdate(Tweaking)
```

<a id="sym-819957"></a>

## FTG_Editor::JumpToNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1802 · function

```
void FTG_Editor::JumpToNode(const UEdGraphNode * Node)
```

AST · строки 1802–1808

```
1804 Если (Node->GetGraph() == GraphEditorWidget->GetCurrentGraph())
1806   Вызывает GraphEditorWidget->JumpToNode(Node, false)
```

<a id="sym-819958"></a>

## FTG_Editor::OnMessageLogLinkActivated

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1810 · function

```
void FTG_Editor::OnMessageLogLinkActivated(const TSharedRef<IMessageToken> & Token)
```

AST · строки 1810–1823

```
1812 Объявляет — const TSharedRef<FUObjectToken> UObjectToken = StaticCastSharedRef<FUObjectToken>(Token);
1813 Если (UObjectToken->GetObject().IsValid())
1815   Объявляет — UTG_Node* Node = Cast<UTG_Node>(UObjectToken->GetObject().Get());
1817   Объявляет — UTG_EdGraphNode* ReferenceEdObj = TG_EdGraph->GetViewModelNode(Node->GetId());
1818   Если (ReferenceEdObj)
1820     Вызывает JumpToNode(ReferenceEdObj)
```

<a id="sym-819959"></a>

## FTG_Editor::OnGraphChanged

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1825 · function

```
void FTG_Editor::OnGraphChanged(UTG_Graph * InGraph,UTG_Node * InNode,bool Tweaking)
```

AST · строки 1825–1835

```
1827 Вызывает RunGraph(Tweaking)
1828 Вызывает UpdateParametersUI()
1830 Если (IsOutputNode(InNode))
1832   Вызывает UpdateMixSettings()
1834 Вызывает RefreshViewport()
```

<a id="sym-819960"></a>

## FTG_Editor::UpdateMixSettings

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1837 · function

```
void FTG_Editor::UpdateMixSettings()
```

AST · строки 1837–1841

```
1839 Вызывает check(EditedTextureGraph)
1840 Вызывает EditedTextureGraph->UpdateGlobalTGSettings()
```

<a id="sym-819961"></a>

## FTG_Editor::OnNodeAdded

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1843 · function

```
void FTG_Editor::OnNodeAdded(UTG_Node * InNode)
```

AST · строки 1843–1851

```
1845 Вызывает check(EditedTextureGraph)
1846 Объявляет — auto TargetExpression = Cast<UTG_Expression_Output>(InNode->GetExpression());
1847 Если (TargetExpression != nullptr)
1849   Вызывает TargetExpression->InitializeOutputSettings()
```

<a id="sym-819962"></a>

## FTG_Editor::OnNodeRemoved

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1853 · function

```
void FTG_Editor::OnNodeRemoved(UTG_Node * InNode,FName Title)
```

AST · строки 1853–1898

```
1855 Вызывает check(EditedTextureGraph)
1856 Если (IsOutputNode(InNode))
1859   Цикл — for (int i = 0; i < EditedTextureGraph->GetSettings()->NumTargets(); i++)
1861     Объявляет — TargetTextureSetPtr& TargetTextureSet = EditedTextureGraph->GetSettings()->Target(i);
1863     Если (TargetTextureSet->ContainsTexture(Title))
1865       Вызывает TargetTextureSet->FreeAt(Title)
1869   Объявляет — FViewportSettings& ViewportSettings = EditedTextureGraph->GetSettings()->GetViewportSettings();
1872   Вызывает ViewportSettings.RemoveMaterialMappingForTarget(Title)
1874   Если (ViewportSettings.MaterialMappingInfos.Num() > 0)
1877     Объявляет — const int AssignedTargets = ViewportSettings.NumAssignedTargets();
1880     Если (AssignedTargets <= 0)
1883       Объявляет — const FName FirstOutputName;
1884       Вызывает EditedTextureGraph->Graph()->ForEachParams([&](const UTG_Pin* Pin, uint32 index) { if(Pin->IsOutput()) { if (FirstOutputName.IsNone()) { ViewportSettings.SetDefaultTarget(Pin->GetAliasName()); GetEditorViewport()->UpdateRenderMode(); } } })
```

<a id="sym-819963"></a>

## FTG_Editor::OnNodeRemoved::__anonb4dcf2fd0502

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1885 · function

```
FTG_Editor::OnNodeRemoved::__anonb4dcf2fd0502(const UTG_Pin* Pin, uint32 index)
```

Лямбда AST · строки 1885–1894

```
1884 Захват лямбды — [&]
1886 Если (Pin->IsOutput())
1888   Если (FirstOutputName.IsNone())
1890     Вызывает ViewportSettings.SetDefaultTarget(Pin->GetAliasName())
1891     Вызывает GetEditorViewport()->UpdateRenderMode()
```

<a id="sym-819964"></a>

## FTG_Editor::OnNodeRenamed

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1900 · function

```
void FTG_Editor::OnNodeRenamed(UTG_Node * InNode,FName OldName)
```

AST · строки 1900–1927

```
1902 Если (IsOutputNode(InNode))
1904   Вызывает check(EditedTextureGraph)
1910   Цикл — for (int i = 0; i < EditedTextureGraph->GetSettings()->NumTargets(); i++)
1912     Объявляет — TargetTextureSetPtr& TargetTextureSet = EditedTextureGraph->GetSettings()->Target(i);
1915     Если (!TargetTextureSet->RenameTexture(OldName, InNode->GetNodeName()))
1916       Завершает вызов без значения
1920   Вызывает EditedTextureGraph->GetSettings()->GetViewportSettings().OnTargetRename(OldName, InNode->GetNodeName())
1926 Вызывает UpdateParametersUI()
```

<a id="sym-819965"></a>

## FTG_Editor::IsOutputNode

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1929 · function

```
bool FTG_Editor::IsOutputNode(UTG_Node * InNode)
```

AST · строки 1929–1941

```
1931 Если (InNode != nullptr)
1933   Объявляет — auto TargetExpression = Cast<UTG_Expression_Output>(InNode->GetExpression());
1934   Если (TargetExpression != nullptr)
1936     Возвращает true
1940 Возвращает false
```

<a id="sym-819966"></a>

## FTG_Editor::OnPinSelectionUpdated

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1943 · function

```
void FTG_Editor::OnPinSelectionUpdated(UEdGraphPin * Pin)
```

AST · строки 1943–1954

```
1945 Если (Pin)
1948   Вызывает GraphEditorWidget->GetGraphPanel()->SelectionManager.SelectSingleNode(Pin->GetOwningNode())
1950 Иначе
1952   Вызывает GraphEditorWidget->GetGraphPanel()->SelectionManager.ClearSelectionSet()
```

<a id="sym-819967"></a>

## FTG_Editor::RefreshPreviewViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1956 · function

```
void FTG_Editor::RefreshPreviewViewport()
```

AST · строки 1956–1959

```
1957 Пустое тело функции.
```

<a id="sym-819968"></a>

## FTG_Editor::RefreshNodePreview

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1961 · function

```
void FTG_Editor::RefreshNodePreview(const TSet<class UObject * > & NewSelection,const FInvalidationDetails * Details,bool bUpdateOnly)
```

AST · строки 1961–1983

```
1963 Объявляет — TArray<UTG_EdGraphNode*> NodesForSelectionPreview;
1964 Цикл — for (TSet<class UObject*>::TConstIterator SetIt(NewSelection); SetIt; ++SetIt)
1966   Если (UTG_EdGraphNode* GraphNode = Cast<UTG_EdGraphNode>(*SetIt))
1968     Вызывает NodesForSelectionPreview.Add(GraphNode)
1973 Объявляет — UTG_EdGraphNode* SelectedNode = NodesForSelectionPreview.Num() > 0 ? NodesForSelectionPreview[0] : nullptr;
1975 Если (bUpdateOnly)
1977   Вызывает NodePreview->Update()
1979 Иначе
1981   Вызывает NodePreview->SelectionChanged(SelectedNode ? SelectedNode->GetNode() : nullptr)
```

<a id="sym-819969"></a>

## FTG_Editor::SetMesh

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1985 · function

```
void FTG_Editor::SetMesh(class UMeshComponent * InPreviewMesh,class UWorld * InWorld)
```

AST · строки 1985–1991

```
1987 Вызывает EditedTextureGraph->SetEditorMesh(Cast<UStaticMeshComponent>(InPreviewMesh), InWorld).then([this]() { GetEditorViewport()->InitRenderModes(EditedTextureGraph); })
```

<a id="sym-819970"></a>

## FTG_Editor::SetMesh::__anonb4dcf2fd0602

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1988 · function

```
FTG_Editor::SetMesh::__anonb4dcf2fd0602()
```

Лямбда AST · строки 1988–1990

```
1987 Захват лямбды — [this]
1989 Вызывает GetEditorViewport()->InitRenderModes(EditedTextureGraph)
```

<a id="sym-819971"></a>

## FTG_Editor::SetPreviewAsset

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 1993 · function

```
bool FTG_Editor::SetPreviewAsset(UObject * InAsset)
```

AST · строки 1993–2000

```
1995 Если (GetEditorViewport().IsValid())
1997   Возвращает GetEditorViewport()->SetPreviewAsset(InAsset)
1999 Возвращает false
```

<a id="sym-819972"></a>

## FTG_Editor::GetCurrentFolderInContentBrowser

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.cpp, строка 2002 · function

```
FString FTG_Editor::GetCurrentFolderInContentBrowser()
```

AST · строки 2002–2007

```
2004 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
2005 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
2006 Возвращает CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : FString()
```

<a id="sym-819973"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureGraphEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-819974"></a>

## FTG_Editor::RegisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 39 · prototype

```
void FTG_Editor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0820.md#sym-819856)

<a id="sym-819975"></a>

## FTG_Editor::UnregisterTabSpawners

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 40 · prototype

```
void FTG_Editor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0820.md#sym-819857)

<a id="sym-819976"></a>

## FTG_Editor::OnTextureGraphPreSave

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 41 · prototype

```
void FTG_Editor::OnTextureGraphPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0820.md#sym-819858)

<a id="sym-819977"></a>

## FTG_Editor::InitEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 49 · prototype

```
void FTG_Editor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UTextureGraph * TG_Script)
```

[Разбор связанной реализации](symbols-0820.md#sym-819859)

Комментарий исходника

```
Edits the specified static TSX Asset object

@param	Mode								Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost						When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectToEdit						The TSX Asset to edit
```

<a id="sym-819978"></a>

## FTG_Editor::FTG_Editor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 52 · prototype

```
FTG_Editor::FTG_Editor()
```

[Разбор связанной реализации](symbols-0820.md#sym-819860)

Комментарий исходника

```
Constructor
```

<a id="sym-819979"></a>

## FTG_Editor::GetWorldCentricTabColorScale

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 57 · prototype

```
FLinearColor FTG_Editor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819862)

Комментарий исходника

```
Inherited via ITG_Editor
```

<a id="sym-819980"></a>

## FTG_Editor::GetToolkitFName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 58 · prototype

```
FName FTG_Editor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819863)

<a id="sym-819981"></a>

## FTG_Editor::GetBaseToolkitName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 59 · prototype

```
FText FTG_Editor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819864)

<a id="sym-819982"></a>

## FTG_Editor::GetWorldCentricTabPrefix

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 60 · prototype

```
FString FTG_Editor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819865)

<a id="sym-819983"></a>

## FTG_Editor::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 63 · prototype

```
void FTG_Editor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0820.md#sym-819866)

Комментарий исходника

```
Inherited via FGCObject
```

<a id="sym-819984"></a>

## FTG_Editor::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 65 · function

```
FString FTG_Editor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTextureScriptEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TEXT("FTextureScriptEditor")
```

<a id="sym-819985"></a>

## FTG_Editor::GetTextureGraphInterface

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 67 · prototype

```
class:UMixInterface * FTG_Editor::GetTextureGraphInterface() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819867)

<a id="sym-819986"></a>

## FTG_Editor::Tick

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 70 · prototype

```
void FTG_Editor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0820.md#sym-819868)

Комментарий исходника

```
Inherited via FTickableGameObject
```

<a id="sym-819987"></a>

## FTG_Editor::GetTickableTickType

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 72 · function

```
ETickableTickType FTG_Editor::GetTickableTickType() const
```

AST · строки 72–72

```
72 Возвращает ETickableTickType::Always
```

<a id="sym-819988"></a>

## FTG_Editor::IsTickableWhenPaused

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 74 · function

```
bool FTG_Editor::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-819989"></a>

## FTG_Editor::IsTickableInEditor

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 76 · function

```
bool FTG_Editor::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-819990"></a>

## FTG_Editor::GetStatId

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 78 · prototype

```
TStatId FTG_Editor::GetStatId() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819869)

<a id="sym-819991"></a>

## FTG_Editor::GetOriginalObjectName

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 80 · prototype

```
FText FTG_Editor::GetOriginalObjectName() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819870)

<a id="sym-819992"></a>

## FTG_Editor::MakeAssetReferenceFilter

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 82 · prototype

```
TSharedPtr<IAssetReferenceFilter> FTG_Editor::MakeAssetReferenceFilter() const
```

[Разбор связанной реализации](symbols-0820.md#sym-819871)

<a id="sym-819993"></a>

## FTG_Editor::CreateNewExpression

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 84 · prototype

```
UTG_Expression * FTG_Editor::CreateNewExpression(UClass * NewExpressionClass,const FVector2D & NodePos,bool bAutoSelect,bool bAutoAssignResource,const class UEdGraph * Graph=nullptr)
```

[Разбор связанной реализации](symbols-0820.md#sym-819872)

<a id="sym-819994"></a>

## FTG_Editor::GetDetailView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 87 · function

```
TSharedRef<class IDetailsView> FTG_Editor::GetDetailView() const
```

Возвращает результат DetailsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-819995"></a>

## FTG_Editor::GetPreviewSettingsView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 90 · function

```
TSharedRef<class IDetailsView> FTG_Editor::GetPreviewSettingsView() const
```

Возвращает результат PreviewSettingsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает PreviewSettingsView.ToSharedRef()
```

<a id="sym-819996"></a>

## FTG_Editor::GetOutputView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 93 · function

```
TSharedRef<class IDetailsView> FTG_Editor::GetOutputView() const
```

Возвращает результат OutputView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает OutputView.ToSharedRef()
```

<a id="sym-819997"></a>

## FTG_Editor::GetParameterView

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 96 · function

```
TSharedRef<class IDetailsView> FTG_Editor::GetParameterView() const
```

Возвращает результат ParameterView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает ParameterView.ToSharedRef()
```

<a id="sym-819998"></a>

## FTG_Editor::FocusDetailsPanel

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 99 · prototype

```
void FTG_Editor::FocusDetailsPanel()
```

[Разбор связанной реализации](symbols-0820.md#sym-819950)

Комментарий исходника

```
Called to bring focus to the details panel
```

<a id="sym-819999"></a>

## FTG_Editor::RefreshErrors

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 102 · prototype

```
void FTG_Editor::RefreshErrors()
```

[Разбор связанной реализации](symbols-0820.md#sym-819951)

Комментарий исходника

```
Refresh Errors and Warnings *
```

<a id="sym-820000"></a>

## FTG_Editor::RefreshPreviewViewport

Plugins/TextureGraph/Source/TextureGraphEditor/Private/TG_Editor.h, строка 105 · prototype

```
void FTG_Editor::RefreshPreviewViewport()
```

[Разбор связанной реализации](symbols-0820.md#sym-819967)

Комментарий исходника

```
Refreshes the viewport containing the preview mesh. *
```


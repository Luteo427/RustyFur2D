# Записи 806001–807000

[По модулям](README.md) · [Предыдущий том](symbols-0806.md) · [Следующий том](symbols-0808.md)

<a id="sym-806001"></a>

## SDisplayClusterConfiguratorBaseNode::BeginUserInteraction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 87 · prototype

```
void SDisplayClusterConfiguratorBaseNode::BeginUserInteraction() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805966)

Комментарий исходника

```
Raised whenever the user begins interacting with this node
```

<a id="sym-806002"></a>

## SDisplayClusterConfiguratorBaseNode::SetNodeSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 95 · prototype

```
void SDisplayClusterConfiguratorBaseNode::SetNodeSize(const FVector2D InLocalSize,bool bFixedAspectRatio)
```

[Разбор связанной реализации](symbols-0806.md#sym-805967)

Комментарий исходника

```
Apply new node size

@param InLocalSize - Size in local space
@param bFixedAspectRatio - Indicates the node should have a fixed aspect ratio
```

<a id="sym-806003"></a>

## SDisplayClusterConfiguratorBaseNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 100 · prototype

```
bool SDisplayClusterConfiguratorBaseNode::IsNodeVisible() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805968)

Комментарий исходника

```
@return true if the node should be visible
```

<a id="sym-806004"></a>

## SDisplayClusterConfiguratorBaseNode::IsNodeEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 105 · prototype

```
bool SDisplayClusterConfiguratorBaseNode::IsNodeEnabled() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805969)

Комментарий исходника

```
@return true if the node should be enabled
```

<a id="sym-806005"></a>

## SDisplayClusterConfiguratorBaseNode::IsNodeUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 110 · prototype

```
bool SDisplayClusterConfiguratorBaseNode::IsNodeUnlocked() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805970)

Комментарий исходника

```
@return true if the node should be locked, meaning it can't be selected, moved, or resized
```

<a id="sym-806006"></a>

## SDisplayClusterConfiguratorBaseNode::GetSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 115 · prototype

```
FVector2D SDisplayClusterConfiguratorBaseNode::GetSize() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805971)

Комментарий исходника

```
@return The intended size of the node, taken from the backing EdGraphNode
```

<a id="sym-806007"></a>

## SDisplayClusterConfiguratorBaseNode::CanNodeBeSnapAligned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 120 · function

```
bool SDisplayClusterConfiguratorBaseNode::CanNodeBeSnapAligned() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–120

```
120 Возвращает false
```

<a id="sym-806008"></a>

## SDisplayClusterConfiguratorBaseNode::CanNodeBeResized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 123 · function

```
bool SDisplayClusterConfiguratorBaseNode::CanNodeBeResized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-806009"></a>

## SDisplayClusterConfiguratorBaseNode::GetNodeMinimumSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 126 · function

```
float SDisplayClusterConfiguratorBaseNode::GetNodeMinimumSize() const
```

AST · строки 126–126

```
126 Возвращает 0
```

<a id="sym-806010"></a>

## SDisplayClusterConfiguratorBaseNode::GetNodeMaximumSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 129 · function

```
float SDisplayClusterConfiguratorBaseNode::GetNodeMaximumSize() const
```

AST · строки 129–129

```
129 Возвращает FLT_MAX
```

<a id="sym-806011"></a>

## SDisplayClusterConfiguratorBaseNode::IsAspectRatioFixed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 132 · function

```
bool SDisplayClusterConfiguratorBaseNode::IsAspectRatioFixed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-806012"></a>

## SDisplayClusterConfiguratorBaseNode::GetNodeVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 135 · prototype

```
EVisibility SDisplayClusterConfiguratorBaseNode::GetNodeVisibility() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805972)

<a id="sym-806013"></a>

## SDisplayClusterConfiguratorBaseNode::GetSelectionVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 136 · prototype

```
EVisibility SDisplayClusterConfiguratorBaseNode::GetSelectionVisibility() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805973)

<a id="sym-806014"></a>

## SDisplayClusterConfiguratorBaseNode::GetCursor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 137 · prototype

```
TOptional<EMouseCursor::Type> SDisplayClusterConfiguratorBaseNode::GetCursor() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805974)

<a id="sym-806015"></a>

## SDisplayClusterConfiguratorBaseNode::GetNodeLogicalLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 139 · prototype

```
int32 SDisplayClusterConfiguratorBaseNode::GetNodeLogicalLayer() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805975)

<a id="sym-806016"></a>

## SDisplayClusterConfiguratorBaseNode::GetNodeVisualLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 140 · prototype

```
int32 SDisplayClusterConfiguratorBaseNode::GetNodeVisualLayer() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805976)

<a id="sym-806017"></a>

## SDisplayClusterConfiguratorBaseNode::GetReizeHandleOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 142 · prototype

```
FVector2f SDisplayClusterConfiguratorBaseNode::GetReizeHandleOffset() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805977)

<a id="sym-806018"></a>

## SDisplayClusterConfiguratorBaseNode::GetResizeHandleVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 143 · prototype

```
EVisibility SDisplayClusterConfiguratorBaseNode::GetResizeHandleVisibility() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805978)

<a id="sym-806019"></a>

## SDisplayClusterConfiguratorBaseNode::CanSnapAlign

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 145 · prototype

```
bool SDisplayClusterConfiguratorBaseNode::CanSnapAlign() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805979)

<a id="sym-806020"></a>

## SDisplayClusterConfiguratorBaseNode::UpdateAlignmentTarget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 146 · prototype

```
void SDisplayClusterConfiguratorBaseNode::UpdateAlignmentTarget(FAlignmentRulerTarget & OutTarget,const FNodeAlignment & Alignment,bool bIsTargetingParent)
```

[Разбор связанной реализации](symbols-0806.md#sym-805980)

<a id="sym-806021"></a>

## SDisplayClusterConfiguratorBaseNode::AddAlignmentRulerToOverlay

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 147 · prototype

```
void SDisplayClusterConfiguratorBaseNode::AddAlignmentRulerToOverlay(TArray<FOverlayWidgetInfo> & OverlayWidgets,TSharedPtr<SAlignmentRuler> RulerWidget,const FAlignmentRulerTarget & Target,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-0806.md#sym-805981)

<a id="sym-806022"></a>

## SDisplayClusterConfiguratorBaseNode::GetGraphNodeChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 150 · function

```
TObjectType * SDisplayClusterConfiguratorBaseNode::GetGraphNodeChecked() const
```

AST · строки 150–155

```
152 Объявляет — TObjectType* CastedNode = Cast<TObjectType>(GraphNode);
153 Вызывает check(CastedNode)
154 Возвращает CastedNode
```

<a id="sym-806023"></a>

## SDisplayClusterConfiguratorBaseNode::IsGraphNodeValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorBaseNode.h, строка 158 · prototype

```
bool SDisplayClusterConfiguratorBaseNode::IsGraphNodeValid() const
```

[Разбор связанной реализации](symbols-0806.md#sym-805982)

Комментарий исходника

```
Checks that the graph node this widget displays is valid and has not been destroyed or garbage collected
```

<a id="sym-806024"></a>

## SDisplayClusterConfiguratorCanvasNode::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 16 · function

```
void SDisplayClusterConfiguratorCanvasNode::Construct(const FArguments & InArgs,UDisplayClusterConfiguratorCanvasNode * InNode,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 16–24

```
18 Вызывает SDisplayClusterConfiguratorBaseNode::Construct(SDisplayClusterConfiguratorBaseNode::FArguments(), InNode, InToolkit)
21 Записывает в CanvasPadding значение FMargin(75, 75, 75, 75)
23 Вызывает UpdateGraphNode()
```

<a id="sym-806025"></a>

## SDisplayClusterConfiguratorCanvasNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 26 · function

```
void SDisplayClusterConfiguratorCanvasNode::UpdateGraphNode()
```

AST · строки 26–76

```
28 Вызывает SDisplayClusterConfiguratorBaseNode::UpdateGraphNode()
30 Объявляет — TAttribute<const FSlateBrush*> SelectedBrush = TAttribute<const FSlateBrush*>::Create(TAttribute<const FSlateBrush*>::FGetter::CreateSP(this, &SDisplayClusterConfiguratorCanvasNode::GetSelectedBrush));
32 Записывает в CanvasSizeTextWidget значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 5.f, 5.f, 2.f) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorCanvasNode::GetCanvasSizeText) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Node.Text.Regular")) .Justification(ETextJustify::Center) ] ] ]
55 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(SelectedBrush) ] ] ] ]
```

<a id="sym-806026"></a>

## SDisplayClusterConfiguratorCanvasNode::MoveTo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 78 · function

```
void SDisplayClusterConfiguratorCanvasNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 78–84

```
81 Вызывает NodeFilter.Add(SharedThis(this))
83 Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
```

<a id="sym-806027"></a>

## SDisplayClusterConfiguratorCanvasNode::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 86 · function

```
FVector2D SDisplayClusterConfiguratorCanvasNode::ComputeDesiredSize(float) const
```

AST · строки 86–90

```
88 Объявляет — const FVector2D NodeSize = GetSize();
89 Возвращает FVector2D(NodeSize.X + CanvasPadding.Left + CanvasPadding.Right, NodeSize.Y + CanvasPadding.Top + CanvasPadding.Bottom)
```

<a id="sym-806028"></a>

## SDisplayClusterConfiguratorCanvasNode::GetPosition2f

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 92 · function

```
FVector2f SDisplayClusterConfiguratorCanvasNode::GetPosition2f() const
```

AST · строки 92–98

```
94 Объявляет — const FVector2f NodePosition = SDisplayClusterConfiguratorBaseNode::GetPosition2f();
97 Возвращает NodePosition - FVector2f(CanvasPadding.Left, CanvasPadding.Top)
```

<a id="sym-806029"></a>

## SDisplayClusterConfiguratorCanvasNode::GetOverlayWidgets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 100 · function

```
TArray<FOverlayWidgetInfo> SDisplayClusterConfiguratorCanvasNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 100–113

```
102 Объявляет — TArray<FOverlayWidgetInfo> Widgets = SDisplayClusterConfiguratorBaseNode::GetOverlayWidgets(bSelected, WidgetSize);
104 Объявляет — const FVector2f TextSize = CanvasSizeTextWidget->GetDesiredSize();
106 Объявляет — FOverlayWidgetInfo Info;
107 Записывает в Info.OverlayOffset значение FVector2f(0.5f * (WidgetSize.X - TextSize.X), WidgetSize.Y)
108 Записывает в Info.Widget значение CanvasSizeTextWidget
110 Вызывает Widgets.Add(Info)
112 Возвращает Widgets
```

<a id="sym-806030"></a>

## SDisplayClusterConfiguratorCanvasNode::GetSelectedBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 115 · function

```
const FSlateBrush * SDisplayClusterConfiguratorCanvasNode::GetSelectedBrush() const
```

AST · строки 115–125

```
117 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GetNodeObj()))
120   Возвращает FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.Selected.Canvas.Brush")
124 Возвращает FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.Regular.Canvas.Brush")
```

<a id="sym-806031"></a>

## SDisplayClusterConfiguratorCanvasNode::GetBackgroundPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 127 · function

```
FMargin SDisplayClusterConfiguratorCanvasNode::GetBackgroundPosition() const
```

AST · строки 127–131

```
129 Объявляет — const FVector2D Size = ComputeDesiredSize(0);
130 Возвращает FMargin(0, 0, Size.X, Size.Y)
```

<a id="sym-806032"></a>

## SDisplayClusterConfiguratorCanvasNode::GetCanvasSizeText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.cpp, строка 133 · function

```
FText SDisplayClusterConfiguratorCanvasNode::GetCanvasSizeText() const
```

AST · строки 133–143

```
135 Если (!IsGraphNodeValid())
137   Возвращает FText::GetEmpty()
140 Объявляет — UDisplayClusterConfiguratorCanvasNode* CanvasNode = GetGraphNodeChecked<UDisplayClusterConfiguratorCanvasNode>();
141 Объявляет — const FVector2D& Resolution = CanvasNode->GetResolution();
142 Возвращает FText::Format(LOCTEXT("ClusterResolution", "Cluster Resolution {0} x {1}"), FText::AsNumber(FMath::RoundToInt(Resolution.X)), FText::AsNumber(FMath::RoundToInt(Resolution.Y)))
```

<a id="sym-806033"></a>

## SDisplayClusterConfiguratorCanvasNode::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 20 · function

```
SDisplayClusterConfiguratorCanvasNode::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorCanvasNode)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-806034"></a>

## SDisplayClusterConfiguratorCanvasNode::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 22 · prototype

```
SDisplayClusterConfiguratorCanvasNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-806035"></a>

## SDisplayClusterConfiguratorCanvasNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 27 · prototype

```
void SDisplayClusterConfiguratorCanvasNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0807.md#sym-806025)

Комментарий исходника

```
~ SGraphNode interface
```

<a id="sym-806036"></a>

## SDisplayClusterConfiguratorCanvasNode::MoveTo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 28 · prototype

```
void SDisplayClusterConfiguratorCanvasNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0807.md#sym-806026)

<a id="sym-806037"></a>

## SDisplayClusterConfiguratorCanvasNode::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 29 · prototype

```
FVector2D SDisplayClusterConfiguratorCanvasNode::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806027)

<a id="sym-806038"></a>

## SDisplayClusterConfiguratorCanvasNode::GetPosition2f

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 30 · prototype

```
FVector2f SDisplayClusterConfiguratorCanvasNode::GetPosition2f() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806028)

<a id="sym-806039"></a>

## SDisplayClusterConfiguratorCanvasNode::GetOverlayWidgets

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 31 · prototype

```
TArray<FOverlayWidgetInfo> SDisplayClusterConfiguratorCanvasNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806029)

<a id="sym-806040"></a>

## SDisplayClusterConfiguratorCanvasNode::CanNodeBeResized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 35 · function

```
bool SDisplayClusterConfiguratorCanvasNode::CanNodeBeResized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-806041"></a>

## SDisplayClusterConfiguratorCanvasNode::GetSelectedBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 39 · prototype

```
const FSlateBrush * SDisplayClusterConfiguratorCanvasNode::GetSelectedBrush() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806030)

<a id="sym-806042"></a>

## SDisplayClusterConfiguratorCanvasNode::GetBackgroundPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 40 · prototype

```
FMargin SDisplayClusterConfiguratorCanvasNode::GetBackgroundPosition() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806031)

<a id="sym-806043"></a>

## SDisplayClusterConfiguratorCanvasNode::GetCanvasSizeText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorCanvasNode.h, строка 41 · prototype

```
FText SDisplayClusterConfiguratorCanvasNode::GetCanvasSizeText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806032)

<a id="sym-806044"></a>

## SCrosshair::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 25 · function

```
SCrosshair::SLATE_BEGIN_ARGS(SCrosshair)
```

AST · строки 25–30

```
26 Инициализирует — : _Thickness(1) , _Size(1) , _Alignment(0.5f) , _ColorAndOpacity(FLinearColor::White)
30 Пустое тело функции.
```

<a id="sym-806045"></a>

## SCrosshair::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 31 · function

```
SCrosshair::SLATE_ARGUMENT(float,Thickness)
```

Границы Ctags · строки 31–44

```
39 Записывает в Thickness значение InArgs._Thickness
40 Записывает в Alignment значение InArgs._Alignment
41 Записывает в ColorAndOpacity значение InArgs._ColorAndOpacity
43 Вызывает SBox::Construct(SBox::FArguments().WidthOverride(InArgs._Size).HeightOverride(InArgs._Size))
```

<a id="sym-806046"></a>

## SCrosshair::OnPaint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 46 · function

```
int32 SCrosshair::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 46–78

```
48 Объявляет — const FVector2D LocalSize = AllottedGeometry.GetLocalSize();
49 Объявляет — const FLinearColor Tint = ColorAndOpacity.Get(FLinearColor::White).GetColor(InWidgetStyle);
51 Операция — ++LayerId
52 Объявляет — TArray<FVector2D> VerticalLine = { FVector2D(Alignment.X * LocalSize.X, 0.0f), FVector2D(Alignment.X * LocalSize.X, LocalSize.Y) };
53 Объявляет — TArray<FVector2D> HorizontalLine = { FVector2D(0.0f, Alignment.Y * LocalSize.Y), FVector2D(LocalSize.X, Alignment.Y * LocalSize.Y) };
55 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), VerticalLine, ESlateDrawEffect::None, Tint, true, Thickness )
66 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), HorizontalLine, ESlateDrawEffect::None, Tint, true, Thickness )
77 Возвращает SBox::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-806047"></a>

## SNodeOrigin::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 89 · function

```
SNodeOrigin::SLATE_BEGIN_ARGS(SNodeOrigin)
```

AST · строки 89–90

```
90 Пустое тело функции.
```

<a id="sym-806048"></a>

## SNodeOrigin::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 91 · function

```
SNodeOrigin::SLATE_END_ARGS()
```

Границы Ctags · строки 91–129

```
95 Записывает в ParentNodePtr значение InParentNode
96 Записывает в bIsMovingOrigin значение false
98 Вызывает SetCursor(EMouseCursor::GrabHandClosed)
100 Объявляет — FVector2D CrosshairAlignment(0.25f);
101 Операция — ChildSlot [ SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Alignment(CrosshairAlignment) .AutoSize(true) [ SNew(SCrosshair) .Size(48) .Thickness(3) .Alignment(CrosshairAlignment) ] + SConstraintCanvas::Slot() .Alignment(FVector2D(0.0f, 1.0f)) .AutoSize(true) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(5) [ SNew(STextBlock) .Text(this, &SNodeOrigin::GetOriginText) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Node.Text.Small")) ] ] ]
```

<a id="sym-806049"></a>

## SNodeOrigin::OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 131 · function

```
FReply SNodeOrigin::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 131–140

```
133 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
135   Записывает в bIsMovingOrigin значение true
136   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
139 Возвращает FReply::Unhandled()
```

<a id="sym-806050"></a>

## SNodeOrigin::OnMouseButtonUp

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 142 · function

```
FReply SNodeOrigin::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 142–152

```
144 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
146   Записывает в bIsMovingOrigin значение false
147   Вызывает ScopedTransaction.Reset()
148   Возвращает FReply::Handled().ReleaseMouseCapture()
151 Возвращает FReply::Unhandled()
```

<a id="sym-806051"></a>

## SNodeOrigin::OnMouseMove

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 154 · function

```
FReply SNodeOrigin::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 154–207

```
156 Если (bIsMovingOrigin)
158   Объявляет — TSharedPtr<SDisplayClusterConfiguratorHostNode> ParentNode = ParentNodePtr.Pin();
159   Вызывает check(ParentNode.IsValid())
161   Объявляет — TSharedPtr<SGraphPanel> GraphPanel = ParentNode->GetOwnerPanel();
162   Вызывает check(GraphPanel.IsValid())
164   Если (!ParentNode->IsGraphNodeValid())
166     Возвращает FReply::Unhandled()
169   Объявляет — const float DPIScale = GetDPIScale();
171   Объявляет — FVector2D NewOrigin = MouseEvent.GetScreenSpacePosition() - ParentNode->GetTickSpaceGeometry().GetAbsolutePosition();
172   Обновляет NewOrigin операцией /= с (GraphPanel->GetZoomAmount() * DPIScale)
173   Обновляет NewOrigin операцией -= с FVector2D(UDisplayClusterConfiguratorHostNode::VisualMargin.Left, UDisplayClusterConfiguratorHostNode::VisualMargin.Top)
176   Объявляет — UDisplayClusterConfiguratorHostNode* HostEdNode = ParentNode->GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
177   Если (NewOrigin.X < 0.f)
179     Записывает в NewOrigin.X значение 0.f
181   Иначе
181     Если (NewOrigin.X > HostEdNode->NodeWidth)
183       Записывает в NewOrigin.X значение HostEdNode->NodeWidth
186   Если (NewOrigin.Y < 0.f)
188     Записывает в NewOrigin.Y значение 0.f
190   Иначе
190     Если (NewOrigin.Y > HostEdNode->NodeHeight)
192       Записывает в NewOrigin.Y значение HostEdNode->NodeHeight
196   Если (!ScopedTransaction.IsValid())
198     Записывает в ScopedTransaction значение MakeShareable(new FScopedTransaction(LOCTEXT("MoveHostOriginAction", "Move Host Origin")))
201   Вызывает HostEdNode->SetHostOrigin(NewOrigin, true)
203   Возвращает FReply::Handled()
206 Возвращает FReply::Unhandled()
```

<a id="sym-806052"></a>

## SNodeOrigin::GetDPIScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 210 · function

```
float SNodeOrigin::GetDPIScale() const
```

AST · строки 210–220

```
212 Объявляет — float DPIScale = 1.0f;
213 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
214 Если (WidgetWindow.IsValid())
216   Записывает в DPIScale значение WidgetWindow->GetNativeWindow()->GetDPIScaleFactor()
219 Возвращает DPIScale
```

<a id="sym-806053"></a>

## SNodeOrigin::GetOriginText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 222 · function

```
FText SNodeOrigin::GetOriginText() const
```

AST · строки 222–235

```
224 Объявляет — TSharedPtr<SDisplayClusterConfiguratorHostNode> ParentNode = ParentNodePtr.Pin();
225 Вызывает check(ParentNode.IsValid())
227 Если (!ParentNode->IsGraphNodeValid())
229   Возвращает FText::GetEmpty()
232 Объявляет — UDisplayClusterConfiguratorHostNode* HostEdNode = ParentNode->GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
233 Объявляет — const FVector2D& Origin = HostEdNode->GetHostOrigin();
234 Возвращает FText::Format(LOCTEXT("OriginLabel", "Host Origin @ {0}, {1}"), FMath::FloorToFloat(Origin.X), FMath::FloorToFloat(Origin.Y))
```

<a id="sym-806054"></a>

## SDisplayClusterConfiguratorHostNode::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 243 · function

```
void SDisplayClusterConfiguratorHostNode::Construct(const FArguments & InArgs,UDisplayClusterConfiguratorHostNode * InHostNode,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 243–250

```
245 Вызывает SDisplayClusterConfiguratorBaseNode::Construct(SDisplayClusterConfiguratorBaseNode::FArguments(), InHostNode, InToolkit)
247 Записывает в BorderThickness значение InArgs._BorderThickness
249 Вызывает UpdateGraphNode()
```

<a id="sym-806055"></a>

## SDisplayClusterConfiguratorHostNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 252 · function

```
void SDisplayClusterConfiguratorHostNode::UpdateGraphNode()
```

AST · строки 252–418

```
254 Вызывает SDisplayClusterConfiguratorBaseNode::UpdateGraphNode()
256 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SDisplayClusterConfiguratorLayeringBox) .LayerOffset(this, &SDisplayClusterConfiguratorHostNode::GetNodeVisualLayer) [ SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Offset(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDisplayClusterConfiguratorHostNode::GetBackgroundPosition))) .Alignment(FVector2D::ZeroVector) [ SNew(SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SImage) .ColorAndOpacity(this, &SDisplayClusterConfiguratorHostNode::GetBorderColor) .Image(FAppStyle::Get().GetBrush("WhiteBrush")) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(BorderThickness.Left, 15, BorderThickness.Right, 10) [ SNew(SScaleBox) .HAlign(HAlign_Fill) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::Both) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .ForegroundColor(this, &SDisplayClusterConfiguratorHostNode::GetTextColor) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(48) .HeightOverride(48) [ SNew(SImage) .Image(FDisplayClusterConfiguratorStyle::Get().GetBrush(TEXT("DisplayClusterConfigurator.TreeItems.Host"))) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(25, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorHostNode::GetHostNameText) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Host.Text.Title")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(25, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(48) .HeightOverride(48) .Visibility(this, &SDisplayClusterConfiguratorHostNode::GetLockIconVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(TEXT("PropertyWindow.Locked"))) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(20, 0) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorHostNode::GetHostResolutionText) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Host.Text.Title")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(20, 0) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorHostNode::GetHostIPText) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Host.Text.Title")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(BorderThickness) [ SNew(SImage) .ColorAndOpacity(FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Host.Inner.Background")) .Image(FAppStyle::Get().GetBrush("WhiteBrush")) ] ] ] + SConstraintCanvas::Slot() .Offset(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDisplayClusterConfiguratorHostNode::GetNodeOriginPosition))) .AutoSize(true) .Alignment(FVector2D::ZeroVector) [ SNew(SDisplayClusterConfiguratorLayeringBox) .LayerOffset(this, &SDisplayClusterConfiguratorHostNode::GetNodeOriginLayerOffset) [ SNew(SNodeOrigin, SharedThis(this)) .Visibility(this, &SDisplayClusterConfiguratorHostNode::GetSelectionVisibility) ] ] ] ]
```

<a id="sym-806056"></a>

## SDisplayClusterConfiguratorHostNode::MoveTo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 420 · function

```
void SDisplayClusterConfiguratorHostNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 420–434

```
422 Если (!IsGraphNodeValid())
424   Завершает вызов без значения
427 Объявляет — UDisplayClusterConfiguratorHostNode* HostEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
428 Если (!HostEdNode->CanUserMoveNode())
430   Вызывает NodeFilter.Add(SharedThis(this))
433 Вызывает SDisplayClusterConfiguratorBaseNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
```

<a id="sym-806057"></a>

## SDisplayClusterConfiguratorHostNode::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 436 · function

```
FVector2D SDisplayClusterConfiguratorHostNode::ComputeDesiredSize(float) const
```

AST · строки 436–439

```
438 Возвращает GetSize() + FVector2D(BorderThickness.Left + BorderThickness.Right, BorderThickness.Top + BorderThickness.Bottom)
```

<a id="sym-806058"></a>

## SDisplayClusterConfiguratorHostNode::GetPosition2f

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 441 · function

```
FVector2f SDisplayClusterConfiguratorHostNode::GetPosition2f() const
```

AST · строки 441–444

```
443 Возвращает SDisplayClusterConfiguratorBaseNode::GetPosition2f() - FVector2f(BorderThickness.Left, BorderThickness.Top)
```

<a id="sym-806059"></a>

## SDisplayClusterConfiguratorHostNode::SetNodeSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 446 · function

```
void SDisplayClusterConfiguratorHostNode::SetNodeSize(const FVector2D InLocalSize,bool bFixedAspectRatio)
```

AST · строки 446–451

```
449 Объявляет — const FVector2D AdjustedSize = InLocalSize - UDisplayClusterConfiguratorHostNode::VisualMargin.GetDesiredSize();
450 Вызывает SDisplayClusterConfiguratorBaseNode::SetNodeSize(AdjustedSize, bFixedAspectRatio)
```

<a id="sym-806060"></a>

## SDisplayClusterConfiguratorHostNode::CanNodeBeResized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 453 · function

```
bool SDisplayClusterConfiguratorHostNode::CanNodeBeResized() const
```

AST · строки 453–462

```
455 Если (!IsGraphNodeValid())
457   Возвращает false
460 Объявляет — UDisplayClusterConfiguratorHostNode* HostEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
461 Возвращает HostEdNode->CanUserResizeNode()
```

<a id="sym-806061"></a>

## SDisplayClusterConfiguratorHostNode::GetBackgroundPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 464 · function

```
FMargin SDisplayClusterConfiguratorHostNode::GetBackgroundPosition() const
```

AST · строки 464–468

```
466 Объявляет — FVector2D NodeSize = ComputeDesiredSize(FSlateApplication::Get().GetApplicationScale());
467 Возвращает FMargin(0.f, 0.f, NodeSize.X, NodeSize.Y)
```

<a id="sym-806062"></a>

## SDisplayClusterConfiguratorHostNode::GetNodeOriginPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 470 · function

```
FMargin SDisplayClusterConfiguratorHostNode::GetNodeOriginPosition() const
```

AST · строки 470–481

```
472 Если (!IsGraphNodeValid())
474   Возвращает FMargin()
477 Объявляет — UDisplayClusterConfiguratorHostNode* HostEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
478 Объявляет — const FVector2D GlobalOrigin = HostEdNode->GetHostOrigin(true);
480 Возвращает FMargin(GlobalOrigin.X + UDisplayClusterConfiguratorHostNode::VisualMargin.Left, GlobalOrigin.Y + UDisplayClusterConfiguratorHostNode::VisualMargin.Top, 0.0f, 0.0f)
```

<a id="sym-806063"></a>

## SDisplayClusterConfiguratorHostNode::GetNodeOriginLayerOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 483 · function

```
int32 SDisplayClusterConfiguratorHostNode::GetNodeOriginLayerOffset() const
```

AST · строки 483–495

```
485 Если (!IsGraphNodeValid())
487   Возвращает 0
490 Объявляет — UDisplayClusterConfiguratorHostNode* HostEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
491 Объявляет — int32 NodeLayerIndex = HostEdNode->GetNodeLayer(ObjectPtrDecay(GetOwnerPanel()->SelectionManager.SelectedNodes));
492 Объявляет — int32 OrnamentLayerIndex = DisplayClusterConfiguratorGraphLayers::OrnamentLayerIndex;
494 Возвращает OrnamentLayerIndex - NodeLayerIndex
```

<a id="sym-806064"></a>

## SDisplayClusterConfiguratorHostNode::GetHostNameVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 497 · function

```
EVisibility SDisplayClusterConfiguratorHostNode::GetHostNameVisibility() const
```

AST · строки 497–508

```
499 Если (!IsGraphNodeValid())
501   Возвращает EVisibility::Collapsed
504 Объявляет — UDisplayClusterConfiguratorHostNode* PCEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
505 Объявляет — const FText HostName = PCEdNode->GetHostName();
507 Возвращает HostName.IsEmptyOrWhitespace() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-806065"></a>

## SDisplayClusterConfiguratorHostNode::GetHostNameText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 510 · function

```
FText SDisplayClusterConfiguratorHostNode::GetHostNameText() const
```

AST · строки 510–519

```
512 Если (!IsGraphNodeValid())
514   Возвращает FText::GetEmpty()
517 Объявляет — UDisplayClusterConfiguratorHostNode* PCEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
518 Возвращает PCEdNode->GetHostName()
```

<a id="sym-806066"></a>

## SDisplayClusterConfiguratorHostNode::GetHostIPText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 521 · function

```
FText SDisplayClusterConfiguratorHostNode::GetHostIPText() const
```

AST · строки 521–531

```
523 Если (!IsGraphNodeValid())
525   Возвращает FText::GetEmpty()
528 Объявляет — UDisplayClusterConfiguratorHostNode* PCEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
529 Объявляет — FString IPAddress = PCEdNode->GetNodeName();
530 Возвращает FText::FromString(*IPAddress)
```

<a id="sym-806067"></a>

## SDisplayClusterConfiguratorHostNode::GetHostResolutionText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 533 · function

```
FText SDisplayClusterConfiguratorHostNode::GetHostResolutionText() const
```

AST · строки 533–543

```
535 Если (!IsGraphNodeValid())
537   Возвращает FText::GetEmpty()
540 Объявляет — UDisplayClusterConfiguratorHostNode* HostEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
541 Объявляет — const FVector2D NodeSize = HostEdNode->GetNodeLocalSize();
542 Возвращает FText::Format(LOCTEXT("HostResolution_Formatted", "[{0} x {1}]"), FText::AsNumber(FMath::RoundToInt(NodeSize.X)), FText::AsNumber(FMath::RoundToInt(NodeSize.Y)))
```

<a id="sym-806068"></a>

## SDisplayClusterConfiguratorHostNode::GetBorderColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 545 · function

```
FSlateColor SDisplayClusterConfiguratorHostNode::GetBorderColor() const
```

AST · строки 545–561

```
547 Если (!IsGraphNodeValid())
549   Возвращает FSlateColor()
552 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
555   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Color.Selected")
559 Объявляет — UDisplayClusterConfiguratorHostNode* PCEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorHostNode>();
560 Возвращает PCEdNode->GetHostColor()
```

<a id="sym-806069"></a>

## SDisplayClusterConfiguratorHostNode::GetTextColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 564 · function

```
FSlateColor SDisplayClusterConfiguratorHostNode::GetTextColor() const
```

AST · строки 564–578

```
566 Если (!IsGraphNodeValid())
568   Возвращает FSlateColor()
571 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
574   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Text.Color.Selected")
577 Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Text.Color.Regular")
```

<a id="sym-806070"></a>

## SDisplayClusterConfiguratorHostNode::GetLockIconVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.cpp, строка 580 · function

```
EVisibility SDisplayClusterConfiguratorHostNode::GetLockIconVisibility() const
```

AST · строки 580–583

```
582 Возвращает !IsNodeUnlocked() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-806071"></a>

## SDisplayClusterConfiguratorHostNode::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 16 · function

```
SDisplayClusterConfiguratorHostNode::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorHostNode)
```

AST · строки 16–18

```
17 Инициализирует — : _BorderThickness(FMargin(1))
18 Пустое тело функции.
```

<a id="sym-806072"></a>

## SDisplayClusterConfiguratorHostNode::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 19 · prototype

```
SDisplayClusterConfiguratorHostNode::SLATE_ARGUMENT(FMargin,BorderThickness)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-806073"></a>

## SDisplayClusterConfiguratorHostNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 25 · prototype

```
void SDisplayClusterConfiguratorHostNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0807.md#sym-806055)

Комментарий исходника

```
~ Begin SGraphNode interface
```

<a id="sym-806074"></a>

## SDisplayClusterConfiguratorHostNode::MoveTo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 26 · prototype

```
void SDisplayClusterConfiguratorHostNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0807.md#sym-806056)

<a id="sym-806075"></a>

## SDisplayClusterConfiguratorHostNode::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 27 · prototype

```
FVector2D SDisplayClusterConfiguratorHostNode::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806057)

<a id="sym-806076"></a>

## SDisplayClusterConfiguratorHostNode::GetPosition2f

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 28 · prototype

```
FVector2f SDisplayClusterConfiguratorHostNode::GetPosition2f() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806058)

<a id="sym-806077"></a>

## SDisplayClusterConfiguratorHostNode::SetNodeSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 32 · prototype

```
void SDisplayClusterConfiguratorHostNode::SetNodeSize(const FVector2D InLocalSize,bool bFixedAspectRatio)
```

[Разбор связанной реализации](symbols-0807.md#sym-806059)

Комментарий исходника

```
~ Begin SDisplayClusterConfiguratorBaseNode interface
```

<a id="sym-806078"></a>

## SDisplayClusterConfiguratorHostNode::CanNodeBeSnapAligned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 33 · function

```
bool SDisplayClusterConfiguratorHostNode::CanNodeBeSnapAligned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-806079"></a>

## SDisplayClusterConfiguratorHostNode::CanNodeBeResized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 34 · prototype

```
bool SDisplayClusterConfiguratorHostNode::CanNodeBeResized() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806060)

<a id="sym-806080"></a>

## SDisplayClusterConfiguratorHostNode::GetBackgroundPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 38 · prototype

```
FMargin SDisplayClusterConfiguratorHostNode::GetBackgroundPosition() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806061)

<a id="sym-806081"></a>

## SDisplayClusterConfiguratorHostNode::GetNodeOriginPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 39 · prototype

```
FMargin SDisplayClusterConfiguratorHostNode::GetNodeOriginPosition() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806062)

<a id="sym-806082"></a>

## SDisplayClusterConfiguratorHostNode::GetNodeOriginLayerOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 40 · prototype

```
int32 SDisplayClusterConfiguratorHostNode::GetNodeOriginLayerOffset() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806063)

<a id="sym-806083"></a>

## SDisplayClusterConfiguratorHostNode::GetHostNameVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 42 · prototype

```
EVisibility SDisplayClusterConfiguratorHostNode::GetHostNameVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806064)

<a id="sym-806084"></a>

## SDisplayClusterConfiguratorHostNode::GetHostNameText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 43 · prototype

```
FText SDisplayClusterConfiguratorHostNode::GetHostNameText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806065)

<a id="sym-806085"></a>

## SDisplayClusterConfiguratorHostNode::GetHostIPText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 44 · prototype

```
FText SDisplayClusterConfiguratorHostNode::GetHostIPText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806066)

<a id="sym-806086"></a>

## SDisplayClusterConfiguratorHostNode::GetHostResolutionText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 45 · prototype

```
FText SDisplayClusterConfiguratorHostNode::GetHostResolutionText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806067)

<a id="sym-806087"></a>

## SDisplayClusterConfiguratorHostNode::GetBorderColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 47 · prototype

```
FSlateColor SDisplayClusterConfiguratorHostNode::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806068)

<a id="sym-806088"></a>

## SDisplayClusterConfiguratorHostNode::GetTextColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 48 · prototype

```
FSlateColor SDisplayClusterConfiguratorHostNode::GetTextColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806069)

<a id="sym-806089"></a>

## SDisplayClusterConfiguratorHostNode::GetLockIconVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorHostNode.h, строка 50 · prototype

```
EVisibility SDisplayClusterConfiguratorHostNode::GetLockIconVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806070)

<a id="sym-806090"></a>

## SDisplayClusterConfiguratorViewportNode::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 27 · function

```
void SDisplayClusterConfiguratorViewportNode::Construct(const FArguments & InArgs,UDisplayClusterConfiguratorViewportNode * InViewportNode,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 27–34

```
31 Вызывает SDisplayClusterConfiguratorBaseNode::Construct(SDisplayClusterConfiguratorBaseNode::FArguments(), InViewportNode, InToolkit)
33 Вызывает UpdateGraphNode()
```

<a id="sym-806091"></a>

## SDisplayClusterConfiguratorViewportNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 36 · function

```
void SDisplayClusterConfiguratorViewportNode::UpdateGraphNode()
```

AST · строки 36–167

```
38 Вызывает SDisplayClusterConfiguratorBaseNode::UpdateGraphNode()
40 Если (!IsGraphNodeValid())
42   Завершает вызов без значения
45 Записывает в BackgroundImage значение SNew(SImage) .ColorAndOpacity(this, &SDisplayClusterConfiguratorViewportNode::GetBackgroundColor) .Image(this, &SDisplayClusterConfiguratorViewportNode::GetBackgroundBrush) .RenderTransform(this, &SDisplayClusterConfiguratorViewportNode::GetBackgroundRenderTransform) .RenderTransformPivot(FVector2D(0.5f, 0.5f))
51 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
53 Вызывает UpdatePreviewTexture()
55 Операция — GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SDisplayClusterConfiguratorLayeringBox) .LayerOffset(this, &SDisplayClusterConfiguratorViewportNode::GetNodeVisualLayer) .ShadowBrush(this, &SDisplayClusterConfiguratorViewportNode::GetNodeShadowBrush) [ SNew(SBox) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SBorder) .Padding(FMargin(0.f)) [ BackgroundImage.ToSharedRef() ] ] + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(15.f, 12.f)) [ SNew(SBox) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::DownOnly) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SDisplayClusterConfiguratorViewportNode::GetTextBoxColor) .ForegroundColor(this, &SDisplayClusterConfiguratorViewportNode::GetTextColor) .Padding(8.0f) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(5.f, 2.f) [ SNew(STextBlock) .Text(FText::FromString(ViewportEdNode->GetNodeName())) .Justification(ETextJustify::Center) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Node.Text.Bold")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(5.f, 2.f) [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorViewportNode::GetPositionAndSizeText) .Justification(ETextJustify::Center) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Node.Text.Regular")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .Padding(5.f, 2.f) [ SNew(STextBlock) .Text(this, &SDisplayClusterConfiguratorViewportNode::GetTransformText) .Justification(ETextJustify::Center) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Node.Text.Regular")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Visibility(this, &SDisplayClusterConfiguratorViewportNode::GetTransformTextVisibility) ] + SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoHeight() .Padding(5.0f, 2.0f) [ SNew(SBox) .WidthOverride(32) .HeightOverride(32) .Visibility(this, &SDisplayClusterConfiguratorViewportNode::GetLockIconVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(TEXT("PropertyWindow.Locked"))) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] ] ] ] + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(this, &SDisplayClusterConfiguratorViewportNode::GetBorderBrush) ] ] ] ] ]
```

<a id="sym-806092"></a>

## SDisplayClusterConfiguratorViewportNode::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 169 · function

```
void SDisplayClusterConfiguratorViewportNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 169–174

```
171 Вызывает SDisplayClusterConfiguratorBaseNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
173 Вызывает UpdatePreviewTexture()
```

<a id="sym-806093"></a>

## SDisplayClusterConfiguratorViewportNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 176 · function

```
bool SDisplayClusterConfiguratorViewportNode::IsNodeVisible() const
```

AST · строки 176–192

```
178 Если (!IsGraphNodeValid())
180   Возвращает false
183 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
184 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
185 Вызывает check(Toolkit.IsValid())
187 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
189 Объявляет — const bool bIsSelected = GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode);
190 Объявляет — const bool bIsVisible = bIsSelected || OutputMapping->GetOutputMappingSettings().bShowOutsideViewports || !ViewportEdNode->IsOutsideParent();
191 Возвращает SDisplayClusterConfiguratorBaseNode::IsNodeVisible() && bIsVisible
```

<a id="sym-806094"></a>

## SDisplayClusterConfiguratorViewportNode::GetNodeMinimumSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 194 · function

```
float SDisplayClusterConfiguratorViewportNode::GetNodeMinimumSize() const
```

AST · строки 194–197

```
196 Возвращает UDisplayClusterConfigurationViewport::ViewportMinimumSize
```

<a id="sym-806095"></a>

## SDisplayClusterConfiguratorViewportNode::GetNodeMaximumSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 199 · function

```
float SDisplayClusterConfiguratorViewportNode::GetNodeMaximumSize() const
```

AST · строки 199–202

```
201 Возвращает UDisplayClusterConfigurationViewport::ViewportMaximumSize
```

<a id="sym-806096"></a>

## SDisplayClusterConfiguratorViewportNode::IsAspectRatioFixed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 204 · function

```
bool SDisplayClusterConfiguratorViewportNode::IsAspectRatioFixed() const
```

AST · строки 204–213

```
206 Если (!IsGraphNodeValid())
208   Возвращает false
211 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
212 Возвращает ViewportEdNode->IsFixedAspectRatio()
```

<a id="sym-806097"></a>

## SDisplayClusterConfiguratorViewportNode::BeginUserInteraction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 215 · function

```
void SDisplayClusterConfiguratorViewportNode::BeginUserInteraction() const
```

AST · строки 215–227

```
217 Вызывает SDisplayClusterConfiguratorBaseNode::BeginUserInteraction()
219 Если (!IsGraphNodeValid())
221   Завершает вызов без значения
224 Объявляет — const UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
225 Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportEdNode->GetObjectChecked<UDisplayClusterConfigurationViewport>();
226 Записывает в bIsManagingPreviewTexture значение Viewport->DisablePreviewTexture()
```

<a id="sym-806098"></a>

## SDisplayClusterConfiguratorViewportNode::EndUserInteraction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 229 · function

```
void SDisplayClusterConfiguratorViewportNode::EndUserInteraction() const
```

AST · строки 229–246

```
231 Вызывает SDisplayClusterConfiguratorBaseNode::EndUserInteraction()
233 Если (!IsGraphNodeValid())
235   Завершает вызов без значения
238 Если (bIsManagingPreviewTexture)
240   Объявляет — const UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
241   Объявляет — UDisplayClusterConfigurationViewport* Viewport = ViewportEdNode->GetObjectChecked<UDisplayClusterConfigurationViewport>();
243   Вызывает Viewport->EnablePreviewTexture()
244   Записывает в bIsManagingPreviewTexture значение false
```

<a id="sym-806099"></a>

## SDisplayClusterConfiguratorViewportNode::GetBackgroundColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 248 · function

```
FSlateColor SDisplayClusterConfiguratorViewportNode::GetBackgroundColor() const
```

AST · строки 248–311

```
250 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
251 Вызывает check(Toolkit.IsValid())
253 Если (!IsGraphNodeValid())
255   Возвращает FSlateColor()
258 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
260 Объявляет — const bool bIsSelected = GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode);
261 Объявляет — const bool bHasImageBackground = BackgroundActiveBrush.GetResourceObject() != nullptr;
262 Объявляет — const bool bIsLocked = !IsNodeUnlocked();
263 Объявляет — const bool bTintBackground = OutputMapping->GetOutputMappingSettings().bTintSelectedViewports;
265 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
266 Если (ViewportEdNode->IsOutsideParentBoundary())
268   Если (bIsSelected)
271     Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Viewport.OutsideBackgroundColor.Selected")
273   Иначе
276     Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Viewport.OutsideBackgroundColor.Regular")
279 Иначе
281   Если (bHasImageBackground)
283     Если (bIsSelected && bTintBackground)
285       Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Viewport.BackgroundImage.Selected")
287     Иначе
287       Если (bIsLocked)
289         Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Viewport.BackgroundImage.Locked")
291       Иначе
293         Возвращает FLinearColor::White
296   Иначе
298     Если (bIsSelected && bTintBackground)
301       Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Viewport.BackgroundColor.Selected")
303     Иначе
306       Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Viewport.BackgroundColor.Regular")
```

<a id="sym-806100"></a>

## SDisplayClusterConfiguratorViewportNode::GetBackgroundBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 313 · function

```
const FSlateBrush * SDisplayClusterConfiguratorViewportNode::GetBackgroundBrush() const
```

AST · строки 313–323

```
315 Если (BackgroundActiveBrush.GetResourceObject() != nullptr)
317   Возвращает &BackgroundActiveBrush
319 Иначе
321   Возвращает FAppStyle::Get().GetBrush("WhiteBrush")
```

<a id="sym-806101"></a>

## SDisplayClusterConfiguratorViewportNode::GetBackgroundRenderTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 325 · function

```
TOptional<FSlateRenderTransform> SDisplayClusterConfiguratorViewportNode::GetBackgroundRenderTransform() const
```

AST · строки 325–362

```
327 Если (!IsGraphNodeValid())
329   Возвращает TOptional<FSlateRenderTransform>()
332 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
333 Объявляет — const FDisplayClusterConfigurationRectangle& Region = ViewportEdNode->GetCfgViewportRegion();
334 Объявляет — const FDisplayClusterConfigurationViewport_RemapData& RemapData = ViewportEdNode->GetCfgViewportRemap();
336 Объявляет — FMatrix2x2 TransformMat = FMatrix2x2();
338 Если (RemapData.IsFlipping())
340   Объявляет — FScale2D Scale = FScale2D(RemapData.bFlipH ? -1.0f : 1.0f, RemapData.bFlipV ? -1.0f : 1.0f);
341   Записывает в TransformMat значение TransformMat.Concatenate(FMatrix2x2(Scale))
344 Если (RemapData.IsRotating())
348   Объявляет — float SinAngle, CosAngle;
349   Вызывает FMath::SinCos(&SinAngle, &CosAngle, FMath::DegreesToRadians(RemapData.Angle))
351   Объявляет — FVector2D RotatedSize;
352   Записывает в RotatedSize.X значение Region.W * FMath::Abs(CosAngle) + Region.H * FMath::Abs(SinAngle)
353   Записывает в RotatedSize.Y значение Region.W * FMath::Abs(SinAngle) + Region.H * FMath::Abs(CosAngle)
355   Объявляет — FMatrix2x2 RotMat = FMatrix2x2(FQuat2D(FMath::DegreesToRadians(RemapData.Angle)));
356   Объявляет — FMatrix2x2 ScaleMat = FMatrix2x2(FScale2D(Region.W / RotatedSize.X, Region.H / RotatedSize.Y));
358   Записывает в TransformMat значение TransformMat.Concatenate(ScaleMat.Concatenate(RotMat))
361 Возвращает FSlateRenderTransform(TransformMat)
```

<a id="sym-806102"></a>

## SDisplayClusterConfiguratorViewportNode::GetNodeShadowBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 364 · function

```
const FSlateBrush * SDisplayClusterConfiguratorViewportNode::GetNodeShadowBrush() const
```

AST · строки 364–367

```
366 Возвращает FAppStyle::GetBrush(TEXT("Graph.Node.Shadow"))
```

<a id="sym-806103"></a>

## SDisplayClusterConfiguratorViewportNode::GetBorderBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 369 · function

```
const FSlateBrush * SDisplayClusterConfiguratorViewportNode::GetBorderBrush() const
```

AST · строки 369–392

```
371 Если (!IsGraphNodeValid())
373   Возвращает nullptr
376 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
378   Возвращает FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.Node.Viewport.Border.Brush.Selected")
380 Иначе
382   Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
383   Если (ViewportEdNode->IsOutsideParentBoundary())
385     Возвращает FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.Node.Viewport.Border.Brush.Outside")
387   Иначе
389     Возвращает FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.Node.Viewport.Border.Brush.Regular")
```

<a id="sym-806104"></a>

## SDisplayClusterConfiguratorViewportNode::GetTextBoxColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 394 · function

```
FSlateColor SDisplayClusterConfiguratorViewportNode::GetTextBoxColor() const
```

AST · строки 394–402

```
396 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
398   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Color.Selected")
401 Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Viewport.Text.Background")
```

<a id="sym-806105"></a>

## SDisplayClusterConfiguratorViewportNode::GetTextColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 404 · function

```
FSlateColor SDisplayClusterConfiguratorViewportNode::GetTextColor() const
```

AST · строки 404–412

```
406 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
408   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Text.Color.Selected")
411 Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Text.Color.Regular")
```

<a id="sym-806106"></a>

## SDisplayClusterConfiguratorViewportNode::GetPositionAndSizeText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 414 · function

```
FText SDisplayClusterConfiguratorViewportNode::GetPositionAndSizeText() const
```

AST · строки 414–425

```
416 Если (!IsGraphNodeValid())
418   Возвращает FText::GetEmpty()
421 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
422 Объявляет — const FDisplayClusterConfigurationRectangle& CfgViewportRegion = ViewportEdNode->GetCfgViewportRegion();
424 Возвращает FText::Format(LOCTEXT("ResAndOffset", "[{0} x {1}] @ {2}, {3}"), CfgViewportRegion.W, CfgViewportRegion.H, CfgViewportRegion.X, CfgViewportRegion.Y)
```

<a id="sym-806107"></a>

## SDisplayClusterConfiguratorViewportNode::GetTransformText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 427 · function

```
FText SDisplayClusterConfiguratorViewportNode::GetTransformText() const
```

AST · строки 427–470

```
429 Если (!IsGraphNodeValid())
431   Возвращает FText::GetEmpty()
434 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
435 Объявляет — const FDisplayClusterConfigurationViewport_RemapData& RemapData = ViewportEdNode->GetCfgViewportRemap();
437 Объявляет — TArray<FText> TransformText;
438 Если (RemapData.IsRotating())
441   Объявляет — const float RotAngle = FRotator::NormalizeAxis(RemapData.Angle);
443   Объявляет — FText RotDirectionText;
444   Если (RotAngle < 0)
446     Записывает в RotDirectionText значение LOCTEXT("ConterClockwiseLabel", "CCW")
448   Иначе
450     Записывает в RotDirectionText значение LOCTEXT("ClockwiseLabel", "CW")
453   Вызывает TransformText.Add(FText::Format(LOCTEXT("RotationFormat", "Rotated {0}\u00b0 {1}"), FMath::Abs(RotAngle), RotDirectionText))
456 Если (RemapData.IsFlipping())
458   Если (RemapData.bFlipH)
460     Вызывает TransformText.Add(LOCTEXT("HorizontalFlip", "Flipped Horizontally"))
463   Если (RemapData.bFlipV)
465     Вызывает TransformText.Add(LOCTEXT("VerticalFlip", "Flipped Vertically"))
469 Возвращает FText::Join(FText::FromString(TEXT(", ")), TransformText)
```

<a id="sym-806108"></a>

## SDisplayClusterConfiguratorViewportNode::GetTransformTextVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 472 · function

```
EVisibility SDisplayClusterConfiguratorViewportNode::GetTransformTextVisibility() const
```

AST · строки 472–482

```
474 Если (!IsGraphNodeValid())
476   Возвращает EVisibility::Collapsed
479 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
480 Объявляет — const FDisplayClusterConfigurationViewport_RemapData& RemapData = ViewportEdNode->GetCfgViewportRemap();
481 Возвращает RemapData.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-806109"></a>

## SDisplayClusterConfiguratorViewportNode::GetBackgroundPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 484 · function

```
FMargin SDisplayClusterConfiguratorViewportNode::GetBackgroundPosition() const
```

AST · строки 484–488

```
486 Объявляет — const FVector2D NodeSize = GetSize();
487 Возвращает FMargin(0.f, 0.f, NodeSize.X, NodeSize.Y)
```

<a id="sym-806110"></a>

## SDisplayClusterConfiguratorViewportNode::GetAreaResizeHandlePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 490 · function

```
FMargin SDisplayClusterConfiguratorViewportNode::GetAreaResizeHandlePosition() const
```

AST · строки 490–494

```
492 Объявляет — const FVector2D NodeSize = GetSize();
493 Возвращает FMargin(NodeSize.X, NodeSize.Y, 0.f, 0.f)
```

<a id="sym-806111"></a>

## SDisplayClusterConfiguratorViewportNode::IsViewportLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 496 · function

```
bool SDisplayClusterConfiguratorViewportNode::IsViewportLocked() const
```

AST · строки 496–503

```
498 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
499 Вызывает check(Toolkit.IsValid())
501 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
502 Возвращает OutputMapping->GetOutputMappingSettings().bLockViewports
```

<a id="sym-806112"></a>

## SDisplayClusterConfiguratorViewportNode::GetLockIconVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 505 · function

```
EVisibility SDisplayClusterConfiguratorViewportNode::GetLockIconVisibility() const
```

AST · строки 505–508

```
507 Возвращает !IsNodeUnlocked() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-806113"></a>

## SDisplayClusterConfiguratorViewportNode::UpdatePreviewTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.cpp, строка 510 · function

```
void SDisplayClusterConfiguratorViewportNode::UpdatePreviewTexture()
```

AST · строки 510–539

```
512 Если (!IsGraphNodeValid())
514   Завершает вызов без значения
517 Объявляет — UDisplayClusterConfiguratorViewportNode* ViewportEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorViewportNode>();
518 Объявляет — UTexture* CurrentTexture = ViewportEdNode->GetPreviewTexture();
520 Если (CachedTexture != CurrentTexture)
522   Записывает в CachedTexture значение CurrentTexture
523   Если (CachedTexture != nullptr)
525     Если (BackgroundActiveBrush.GetResourceObject() != CachedTexture && CachedTexture->GetResource() != nullptr)
527       Записывает в BackgroundActiveBrush значение FSlateBrush()
528       Вызывает BackgroundActiveBrush.SetResourceObject(CachedTexture)
529       Записывает в BackgroundActiveBrush.ImageSize.X значение CachedTexture->GetResource()->GetSizeX()
530       Записывает в BackgroundActiveBrush.ImageSize.Y значение CachedTexture->GetResource()->GetSizeY()
533   Иначе
536     Записывает в BackgroundActiveBrush значение FSlateBrush()
```

<a id="sym-806114"></a>

## SDisplayClusterConfiguratorViewportNode::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 22 · function

```
SDisplayClusterConfiguratorViewportNode::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorViewportNode)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-806115"></a>

## SDisplayClusterConfiguratorViewportNode::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 24 · prototype

```
SDisplayClusterConfiguratorViewportNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-806116"></a>

## SDisplayClusterConfiguratorViewportNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 31 · prototype

```
void SDisplayClusterConfiguratorViewportNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0807.md#sym-806091)

Комментарий исходника

```
~ Begin SGraphNode interface
```

<a id="sym-806117"></a>

## SDisplayClusterConfiguratorViewportNode::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 32 · prototype

```
void SDisplayClusterConfiguratorViewportNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0807.md#sym-806092)

<a id="sym-806118"></a>

## SDisplayClusterConfiguratorViewportNode::IsNodeVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 36 · prototype

```
bool SDisplayClusterConfiguratorViewportNode::IsNodeVisible() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806093)

Комментарий исходника

```
~ Begin SDisplayClusterConfiguratorBaseNode interface
```

<a id="sym-806119"></a>

## SDisplayClusterConfiguratorViewportNode::CanNodeBeSnapAligned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 37 · function

```
bool SDisplayClusterConfiguratorViewportNode::CanNodeBeSnapAligned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-806120"></a>

## SDisplayClusterConfiguratorViewportNode::CanNodeBeResized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 38 · function

```
bool SDisplayClusterConfiguratorViewportNode::CanNodeBeResized() const
```

Возвращает результат IsNodeUnlocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает IsNodeUnlocked()
```

<a id="sym-806121"></a>

## SDisplayClusterConfiguratorViewportNode::GetNodeMinimumSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 39 · prototype

```
float SDisplayClusterConfiguratorViewportNode::GetNodeMinimumSize() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806094)

<a id="sym-806122"></a>

## SDisplayClusterConfiguratorViewportNode::GetNodeMaximumSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 40 · prototype

```
float SDisplayClusterConfiguratorViewportNode::GetNodeMaximumSize() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806095)

<a id="sym-806123"></a>

## SDisplayClusterConfiguratorViewportNode::IsAspectRatioFixed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 41 · prototype

```
bool SDisplayClusterConfiguratorViewportNode::IsAspectRatioFixed() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806096)

<a id="sym-806124"></a>

## SDisplayClusterConfiguratorViewportNode::BeginUserInteraction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 42 · prototype

```
void SDisplayClusterConfiguratorViewportNode::BeginUserInteraction() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806097)

<a id="sym-806125"></a>

## SDisplayClusterConfiguratorViewportNode::EndUserInteraction

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 43 · prototype

```
void SDisplayClusterConfiguratorViewportNode::EndUserInteraction() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806098)

<a id="sym-806126"></a>

## SDisplayClusterConfiguratorViewportNode::GetBackgroundColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 47 · prototype

```
FSlateColor SDisplayClusterConfiguratorViewportNode::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806099)

<a id="sym-806127"></a>

## SDisplayClusterConfiguratorViewportNode::GetBackgroundBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 48 · prototype

```
const FSlateBrush * SDisplayClusterConfiguratorViewportNode::GetBackgroundBrush() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806100)

<a id="sym-806128"></a>

## SDisplayClusterConfiguratorViewportNode::GetBackgroundRenderTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 49 · prototype

```
TOptional<FSlateRenderTransform> SDisplayClusterConfiguratorViewportNode::GetBackgroundRenderTransform() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806101)

<a id="sym-806129"></a>

## SDisplayClusterConfiguratorViewportNode::GetNodeShadowBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 50 · prototype

```
const FSlateBrush * SDisplayClusterConfiguratorViewportNode::GetNodeShadowBrush() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806102)

<a id="sym-806130"></a>

## SDisplayClusterConfiguratorViewportNode::GetBorderBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 51 · prototype

```
const FSlateBrush * SDisplayClusterConfiguratorViewportNode::GetBorderBrush() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806103)

<a id="sym-806131"></a>

## SDisplayClusterConfiguratorViewportNode::GetTextBoxColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 52 · prototype

```
FSlateColor SDisplayClusterConfiguratorViewportNode::GetTextBoxColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806104)

<a id="sym-806132"></a>

## SDisplayClusterConfiguratorViewportNode::GetTextColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 53 · prototype

```
FSlateColor SDisplayClusterConfiguratorViewportNode::GetTextColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806105)

<a id="sym-806133"></a>

## SDisplayClusterConfiguratorViewportNode::GetPositionAndSizeText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 54 · prototype

```
FText SDisplayClusterConfiguratorViewportNode::GetPositionAndSizeText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806106)

<a id="sym-806134"></a>

## SDisplayClusterConfiguratorViewportNode::GetTransformText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 55 · prototype

```
FText SDisplayClusterConfiguratorViewportNode::GetTransformText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806107)

<a id="sym-806135"></a>

## SDisplayClusterConfiguratorViewportNode::GetTransformTextVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 56 · prototype

```
EVisibility SDisplayClusterConfiguratorViewportNode::GetTransformTextVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806108)

<a id="sym-806136"></a>

## SDisplayClusterConfiguratorViewportNode::GetBackgroundPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 57 · prototype

```
FMargin SDisplayClusterConfiguratorViewportNode::GetBackgroundPosition() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806109)

<a id="sym-806137"></a>

## SDisplayClusterConfiguratorViewportNode::GetAreaResizeHandlePosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 58 · prototype

```
FMargin SDisplayClusterConfiguratorViewportNode::GetAreaResizeHandlePosition() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806110)

<a id="sym-806138"></a>

## SDisplayClusterConfiguratorViewportNode::IsViewportLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 59 · prototype

```
bool SDisplayClusterConfiguratorViewportNode::IsViewportLocked() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806111)

<a id="sym-806139"></a>

## SDisplayClusterConfiguratorViewportNode::GetLockIconVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 60 · prototype

```
EVisibility SDisplayClusterConfiguratorViewportNode::GetLockIconVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806112)

<a id="sym-806140"></a>

## SDisplayClusterConfiguratorViewportNode::UpdatePreviewTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorViewportNode.h, строка 62 · prototype

```
void SDisplayClusterConfiguratorViewportNode::UpdatePreviewTexture()
```

[Разбор связанной реализации](symbols-0807.md#sym-806113)

<a id="sym-806141"></a>

## SCornerImage::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 33 · function

```
SCornerImage::SLATE_BEGIN_ARGS(SCornerImage)
```

AST · строки 33–36

```
34 Инициализирует — : _ColorAndOpacity(FLinearColor::White) , _Size(FVector2D(60.f))
36 Пустое тело функции.
```

<a id="sym-806142"></a>

## SCornerImage::SLATE_ATTRIBUTE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 37 · function

```
SCornerImage::SLATE_ATTRIBUTE(FSlateColor,ColorAndOpacity)
```

Границы Ctags · строки 37–58

```
43 Записывает в ParentNode значение InParentNode
45 Вызывает SetCursor(EMouseCursor::CardinalCross)
47 Операция — ChildSlot [ SNew(SBox) .WidthOverride(InArgs._Size.X) .HeightOverride(InArgs._Size.Y) [ SNew(SImage) .ColorAndOpacity(InArgs._ColorAndOpacity) .Image(FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.Node.Brush.Corner")) ] ]
```

<a id="sym-806143"></a>

## SCornerImage::OnMouseEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 60 · function

```
void SCornerImage::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 60–69

```
67 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
68 Записывает в ParentNode->bLayerAboveViewports значение true
```

<a id="sym-806144"></a>

## SCornerImage::OnMouseLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 71 · function

```
void SCornerImage::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 71–75

```
73 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
74 Записывает в ParentNode->bLayerAboveViewports значение false
```

<a id="sym-806145"></a>

## SNodeInfo::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 85 · function

```
SNodeInfo::SLATE_BEGIN_ARGS(SNodeInfo)
```

AST · строки 85–88

```
86 Инициализирует — : _ColorAndOpacity(FLinearColor::White) , _ZIndexOffset(0)
88 Пустое тело функции.
```

<a id="sym-806146"></a>

## SNodeInfo::SLATE_ATTRIBUTE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 89 · function

```
SNodeInfo::SLATE_ATTRIBUTE(FSlateColor,ColorAndOpacity)
```

Границы Ctags · строки 89–201

```
96 Записывает в ParentNode значение InParentNode
97 Записывает в ZIndexOffset значение InArgs._ZIndexOffset
99 Вызывает SetCursor(EMouseCursor::CardinalCross)
101 Операция — ChildSlot [ SNew(SBox) .WidthOverride(this, &SNodeInfo::GetTitleWidth) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SScaleBox) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Stretch(EStretch::ScaleToFill) .StretchDirection(EStretchDirection::DownOnly) [ SNew(SBorder) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(InArgs._ColorAndOpacity) .Padding(FMargin(20, 10, 30, 10)) .ForegroundColor(InArgs._ForegroundColor) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(36) .HeightOverride(36) [ SNew(SImage) .Image(FDisplayClusterConfiguratorStyle::Get().GetBrush(TEXT("DisplayClusterConfigurator.TreeItems.ClusterNode"))) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(15, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SNodeInfo::GetNodeName) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Node.Text.Bold")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(25, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SNodeInfo::GetPositionAndSizeText) .TextStyle(&FDisplayClusterConfiguratorStyle::Get().GetWidgetStyle<FTextBlockStyle>("DisplayClusterConfigurator.Node.Text.Regular")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(25, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(36) .HeightOverride(36) .Visibility(this, &SNodeInfo::GetLockIconVisibility) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush(TEXT("PropertyWindow.Locked"))) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] ] ] ]
```

<a id="sym-806147"></a>

## SNodeInfo::OnMouseEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 203 · function

```
void SNodeInfo::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 203–212

```
210 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
211 Записывает в ParentNode->bLayerAboveViewports значение true
```

<a id="sym-806148"></a>

## SNodeInfo::OnMouseLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 214 · function

```
void SNodeInfo::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 214–218

```
216 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
217 Записывает в ParentNode->bLayerAboveViewports значение false
```

<a id="sym-806149"></a>

## SNodeInfo::GetNodeName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 220 · function

```
FText SNodeInfo::GetNodeName() const
```

AST · строки 220–237

```
222 Если (!ParentNode->IsGraphNodeValid())
224   Возвращает FText::GetEmpty()
227 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = ParentNode->GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
228 Объявляет — const FText NodeName = FText::FromString(WindowEdNode->GetNodeName());
229 Если (WindowEdNode->IsPrimary())
231   Возвращает FText::Format(LOCTEXT("WindowNameWithPrimary", "{0} (Primary)"), NodeName)
233 Иначе
235   Возвращает NodeName
```

<a id="sym-806150"></a>

## SNodeInfo::GetPositionAndSizeText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 239 · function

```
FText SNodeInfo::GetPositionAndSizeText() const
```

AST · строки 239–249

```
241 Если (!ParentNode->IsGraphNodeValid())
243   Возвращает FText::GetEmpty()
246 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = ParentNode->GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
247 Объявляет — FDisplayClusterConfigurationRectangle WindowRect = WindowEdNode->GetCfgWindowRect();
248 Возвращает FText::Format(LOCTEXT("ResAndOffset", "[{0} x {1}] @ {2}, {3}"), WindowRect.W, WindowRect.H, WindowRect.X, WindowRect.Y)
```

<a id="sym-806151"></a>

## SNodeInfo::GetTitleWidth

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 251 · function

```
FOptionalSize SNodeInfo::GetTitleWidth() const
```

AST · строки 251–260

```
253 Если (!ParentNode->IsGraphNodeValid())
255   Возвращает FOptionalSize()
258 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = ParentNode->GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
259 Возвращает WindowEdNode->NodeWidth
```

<a id="sym-806152"></a>

## SNodeInfo::GetLockIconVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 262 · function

```
EVisibility SNodeInfo::GetLockIconVisibility() const
```

AST · строки 262–270

```
264 Если (!ParentNode->IsNodeUnlocked())
266   Возвращает EVisibility::Visible
269 Возвращает EVisibility::Collapsed
```

<a id="sym-806153"></a>

## SDisplayClusterConfiguratorWindowNode::~SDisplayClusterConfiguratorWindowNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 277 · function

```
SDisplayClusterConfiguratorWindowNode::~SDisplayClusterConfiguratorWindowNode()
```

AST · строки 277–286

```
279 Если (!IsGraphNodeValid())
281   Завершает вызов без значения
284 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
285 Вызывает WindowEdNode->UnregisterOnPreviewImageChanged(ImageChangedHandle)
```

<a id="sym-806154"></a>

## SDisplayClusterConfiguratorWindowNode::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 288 · function

```
void SDisplayClusterConfiguratorWindowNode::Construct(const FArguments & InArgs,UDisplayClusterConfiguratorWindowNode * InWindowNode,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 288–300

```
292 Вызывает SDisplayClusterConfiguratorBaseNode::Construct(SDisplayClusterConfiguratorBaseNode::FArguments(), InWindowNode, InToolkit)
294 Записывает в WindowScaleFactor значение FVector2D(1, 1)
296 Вызывает InWindowNode->RegisterOnPreviewImageChanged(UDisplayClusterConfiguratorWindowNode::FOnPreviewImageChangedDelegate::CreateSP(this, &SDisplayClusterConfiguratorWindowNode::OnPreviewImageChanged))
299 Вызывает UpdateGraphNode()
```

<a id="sym-806155"></a>

## SDisplayClusterConfiguratorWindowNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 302 · function

```
void SDisplayClusterConfiguratorWindowNode::UpdateGraphNode()
```

AST · строки 302–374

```
304 Вызывает SDisplayClusterConfiguratorBaseNode::UpdateGraphNode()
307 Операция — GetOrAddSlot(ENodeZone::TopLeft) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SDisplayClusterConfiguratorLayeringBox) .LayerOffset(this, &SDisplayClusterConfiguratorWindowNode::GetNodeTitleLayerOffset) .IsEnabled(this, &SDisplayClusterConfiguratorWindowNode::IsNodeEnabled) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SCornerImage, SharedThis(this)) .Visibility(this, &SDisplayClusterConfiguratorWindowNode::GetCornerImageVisibility) .ColorAndOpacity(this, &SDisplayClusterConfiguratorWindowNode::GetCornerColor) .Size(FVector2D(128)) ] +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SNodeInfo, SharedThis(this)) .Visibility(this, &SDisplayClusterConfiguratorWindowNode::GetNodeInfoVisibility) .ColorAndOpacity(this, &SDisplayClusterConfiguratorWindowNode::GetCornerColor) .ForegroundColor(this, &SDisplayClusterConfiguratorWindowNode::GetTextColor) ] ] ]
339 Операция — GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SDisplayClusterConfiguratorLayeringBox) .LayerOffset(this, &SDisplayClusterConfiguratorWindowNode::GetNodeVisualLayer) .ShadowBrush(this, &SDisplayClusterConfiguratorWindowNode::GetNodeShadowBrush) [ SNew(SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ CreateBackground(FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Window.Inner.Background")) ] + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SDisplayClusterConfiguratorLayeringBox) .LayerOffset(this, &SDisplayClusterConfiguratorWindowNode::GetBorderLayerOffset) [ SNew(SBorder) .BorderImage(this, &SDisplayClusterConfiguratorWindowNode::GetBorderBrush) ] ] ] ] ]
```

<a id="sym-806156"></a>

## SDisplayClusterConfiguratorWindowNode::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 376 · function

```
FVector2D SDisplayClusterConfiguratorWindowNode::ComputeDesiredSize(float) const
```

AST · строки 376–379

```
378 Возвращает GetSize() * WindowScaleFactor
```

<a id="sym-806157"></a>

## SDisplayClusterConfiguratorWindowNode::GetPosition2f

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 381 · function

```
FVector2f SDisplayClusterConfiguratorWindowNode::GetPosition2f() const
```

AST · строки 381–384

```
383 Возвращает SDisplayClusterConfiguratorBaseNode::GetPosition2f() * UE::Slate::CastToVector2f(WindowScaleFactor)
```

<a id="sym-806158"></a>

## SDisplayClusterConfiguratorWindowNode::IsAspectRatioFixed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 386 · function

```
bool SDisplayClusterConfiguratorWindowNode::IsAspectRatioFixed() const
```

AST · строки 386–395

```
388 Если (!IsGraphNodeValid())
390   Возвращает false
393 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
394 Возвращает WindowEdNode->IsFixedAspectRatio()
```

<a id="sym-806159"></a>

## SDisplayClusterConfiguratorWindowNode::GetNodeLogicalLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 397 · function

```
int32 SDisplayClusterConfiguratorWindowNode::GetNodeLogicalLayer() const
```

AST · строки 397–424

```
399 Если (!IsGraphNodeValid())
401   Возвращает 0
404 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
405 Если (bLayerAboveViewports)
407   Возвращает WindowEdNode->GetAuxiliaryLayer(ObjectPtrDecay(GetOwnerPanel()->SelectionManager.SelectedNodes))
410 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
411 Вызывает check(Toolkit.IsValid())
413 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
414 Объявляет — bool bAreViewportsLocked = OutputMapping->GetOutputMappingSettings().bLockViewports;
418 Если (FSlateApplication::Get().GetModifierKeys().IsAltDown() || bAreViewportsLocked)
420   Возвращает WindowEdNode->GetAuxiliaryLayer(ObjectPtrDecay(GetOwnerPanel()->SelectionManager.SelectedNodes))
423 Возвращает SDisplayClusterConfiguratorBaseNode::GetNodeLogicalLayer()
```

<a id="sym-806160"></a>

## SDisplayClusterConfiguratorWindowNode::CreateBackground

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 426 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorWindowNode::CreateBackground(const TAttribute<FSlateColor> & InColorAndOpacity)
```

AST · строки 426–463

```
428 Если (!IsGraphNodeValid())
430   Возвращает SNullWidget::NullWidget
433 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
435 Возвращает SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.f) [ SNew(SImage) .ColorAndOpacity(InColorAndOpacity) .Image(FAppStyle::Get().GetBrush("WhiteBrush")) ] +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::Both) .Visibility(this, &SDisplayClusterConfiguratorWindowNode::GetPreviewImageVisibility) [ SAssignNew(PreviewImageWidget, SDisplayClusterConfiguratorExternalImage) .ImagePath(WindowEdNode->GetPreviewImagePath()) .ShowShadow(false) .MinImageSize(FVector2D::ZeroVector) .MaxImageSize(this, &SDisplayClusterConfiguratorWindowNode::GetPreviewImageSize) ] ]
```

<a id="sym-806161"></a>

## SDisplayClusterConfiguratorWindowNode::GetBorderBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 465 · function

```
const FSlateBrush * SDisplayClusterConfiguratorWindowNode::GetBorderBrush() const
```

AST · строки 465–475

```
467 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
470   Возвращает FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.Node.Window.Border.Brush.Selected")
474 Возвращает FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.Node.Window.Border.Brush.Regular")
```

<a id="sym-806162"></a>

## SDisplayClusterConfiguratorWindowNode::GetBorderLayerOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 477 · function

```
int32 SDisplayClusterConfiguratorWindowNode::GetBorderLayerOffset() const
```

AST · строки 477–499

```
479 Если (!IsGraphNodeValid())
481   Возвращает 0
486 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
490   Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
491   Объявляет — int32 NodeLayerIndex = WindowEdNode->GetNodeLayer(ObjectPtrDecay(GetOwnerPanel()->SelectionManager.SelectedNodes));
492   Объявляет — int32 AuxLayerIndex = WindowEdNode->GetAuxiliaryLayer(ObjectPtrDecay(GetOwnerPanel()->SelectionManager.SelectedNodes));
495   Возвращает AuxLayerIndex - NodeLayerIndex - 100
498 Возвращает 0
```

<a id="sym-806163"></a>

## SDisplayClusterConfiguratorWindowNode::GetNodeShadowBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 501 · function

```
const FSlateBrush * SDisplayClusterConfiguratorWindowNode::GetNodeShadowBrush() const
```

AST · строки 501–504

```
503 Возвращает FAppStyle::GetBrush(TEXT("Graph.Node.Shadow"))
```

<a id="sym-806164"></a>

## SDisplayClusterConfiguratorWindowNode::GetBackgroundPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 506 · function

```
FMargin SDisplayClusterConfiguratorWindowNode::GetBackgroundPosition() const
```

AST · строки 506–510

```
508 Объявляет — FVector2D NodeSize = GetSize();
509 Возвращает FMargin(0.f, 0.f, NodeSize.X, NodeSize.Y)
```

<a id="sym-806165"></a>

## SDisplayClusterConfiguratorWindowNode::GetCornerColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 512 · function

```
FSlateColor SDisplayClusterConfiguratorWindowNode::GetCornerColor() const
```

AST · строки 512–520

```
514 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
516   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Color.Selected")
519 Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Window.Corner.Color")
```

<a id="sym-806166"></a>

## SDisplayClusterConfiguratorWindowNode::GetTextColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 522 · function

```
FSlateColor SDisplayClusterConfiguratorWindowNode::GetTextColor() const
```

AST · строки 522–530

```
524 Если (GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode))
526   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Text.Color.Selected")
529 Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Text.Color.Regular")
```

<a id="sym-806167"></a>

## SDisplayClusterConfiguratorWindowNode::GetPreviewImageSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 532 · function

```
FVector2D SDisplayClusterConfiguratorWindowNode::GetPreviewImageSize() const
```

Возвращает результат GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает GetSize()
```

<a id="sym-806168"></a>

## SDisplayClusterConfiguratorWindowNode::GetPreviewImageVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 537 · function

```
EVisibility SDisplayClusterConfiguratorWindowNode::GetPreviewImageVisibility() const
```

AST · строки 537–547

```
539 Если (!IsGraphNodeValid())
541   Возвращает EVisibility::Collapsed
544 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
545 Объявляет — const FString& PreviewImagePath = WindowEdNode->GetPreviewImagePath();
546 Возвращает !PreviewImagePath.IsEmpty() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-806169"></a>

## SDisplayClusterConfiguratorWindowNode::GetNodeTitleLayerOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 550 · function

```
int32 SDisplayClusterConfiguratorWindowNode::GetNodeTitleLayerOffset() const
```

AST · строки 550–559

```
552 Если (!IsGraphNodeValid())
554   Возвращает 0
557 Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
558 Возвращает WindowEdNode->GetAuxiliaryLayer(ObjectPtrDecay(GetOwnerPanel()->SelectionManager.SelectedNodes))
```

<a id="sym-806170"></a>

## SDisplayClusterConfiguratorWindowNode::GetNodeInfoVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 561 · function

```
EVisibility SDisplayClusterConfiguratorWindowNode::GetNodeInfoVisibility() const
```

AST · строки 561–564

```
563 Возвращает CanShowInfoWidget() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-806171"></a>

## SDisplayClusterConfiguratorWindowNode::GetCornerImageVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 566 · function

```
EVisibility SDisplayClusterConfiguratorWindowNode::GetCornerImageVisibility() const
```

AST · строки 566–569

```
568 Возвращает CanShowCornerImageWidget() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-806172"></a>

## SDisplayClusterConfiguratorWindowNode::CanShowInfoWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 571 · function

```
bool SDisplayClusterConfiguratorWindowNode::CanShowInfoWidget() const
```

AST · строки 571–580

```
573 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
574 Вызывает check(Toolkit.IsValid())
576 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
577 Объявляет — FVector2D NodeSize = GetSize();
579 Возвращает IsNodeVisible() && OutputMapping->GetOutputMappingSettings().bShowWindowInfo && NodeSize.GetMin() > 0
```

<a id="sym-806173"></a>

## SDisplayClusterConfiguratorWindowNode::CanShowCornerImageWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 582 · function

```
bool SDisplayClusterConfiguratorWindowNode::CanShowCornerImageWidget() const
```

AST · строки 582–591

```
584 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
585 Вызывает check(Toolkit.IsValid())
587 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
588 Объявляет — FVector2D NodeSize = GetSize();
590 Возвращает IsNodeVisible() && OutputMapping->GetOutputMappingSettings().bShowWindowCornerImage && NodeSize.GetMin() > 0
```

<a id="sym-806174"></a>

## SDisplayClusterConfiguratorWindowNode::IsClusterNodeLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 593 · function

```
bool SDisplayClusterConfiguratorWindowNode::IsClusterNodeLocked() const
```

AST · строки 593–600

```
595 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
596 Вызывает check(Toolkit.IsValid())
598 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
599 Возвращает OutputMapping->GetOutputMappingSettings().bLockClusterNodes
```

<a id="sym-806175"></a>

## SDisplayClusterConfiguratorWindowNode::OnPreviewImageChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.cpp, строка 602 · function

```
void SDisplayClusterConfiguratorWindowNode::OnPreviewImageChanged()
```

AST · строки 602–614

```
604 Если (!IsGraphNodeValid())
606   Завершает вызов без значения
609 Если (PreviewImageWidget.IsValid())
611   Объявляет — UDisplayClusterConfiguratorWindowNode* WindowEdNode = GetGraphNodeChecked<UDisplayClusterConfiguratorWindowNode>();
612   Вызывает PreviewImageWidget->SetImagePath(WindowEdNode->GetPreviewImagePath())
```

<a id="sym-806176"></a>

## SDisplayClusterConfiguratorWindowNode::~SDisplayClusterConfiguratorWindowNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 24 · prototype

```
SDisplayClusterConfiguratorWindowNode::~SDisplayClusterConfiguratorWindowNode()
```

[Разбор связанной реализации](symbols-0807.md#sym-806153)

<a id="sym-806177"></a>

## SDisplayClusterConfiguratorWindowNode::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 26 · function

```
SDisplayClusterConfiguratorWindowNode::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorWindowNode)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-806178"></a>

## SDisplayClusterConfiguratorWindowNode::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 28 · prototype

```
SDisplayClusterConfiguratorWindowNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-806179"></a>

## SDisplayClusterConfiguratorWindowNode::UpdateGraphNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 35 · prototype

```
void SDisplayClusterConfiguratorWindowNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0807.md#sym-806155)

Комментарий исходника

```
~ Begin SGraphNode interface
```

<a id="sym-806180"></a>

## SDisplayClusterConfiguratorWindowNode::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 36 · prototype

```
FVector2D SDisplayClusterConfiguratorWindowNode::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806156)

<a id="sym-806181"></a>

## SDisplayClusterConfiguratorWindowNode::GetPosition2f

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 37 · prototype

```
FVector2f SDisplayClusterConfiguratorWindowNode::GetPosition2f() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806157)

<a id="sym-806182"></a>

## SDisplayClusterConfiguratorWindowNode::CanNodeBeSnapAligned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 41 · function

```
bool SDisplayClusterConfiguratorWindowNode::CanNodeBeSnapAligned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-806183"></a>

## SDisplayClusterConfiguratorWindowNode::CanNodeBeResized

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 42 · function

```
bool SDisplayClusterConfiguratorWindowNode::CanNodeBeResized() const
```

Возвращает результат IsNodeUnlocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает IsNodeUnlocked()
```

<a id="sym-806184"></a>

## SDisplayClusterConfiguratorWindowNode::IsAspectRatioFixed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 43 · prototype

```
bool SDisplayClusterConfiguratorWindowNode::IsAspectRatioFixed() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806158)

<a id="sym-806185"></a>

## SDisplayClusterConfiguratorWindowNode::GetNodeLogicalLayer

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 46 · prototype

```
int32 SDisplayClusterConfiguratorWindowNode::GetNodeLogicalLayer() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806159)

<a id="sym-806186"></a>

## SDisplayClusterConfiguratorWindowNode::CreateBackground

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 50 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorWindowNode::CreateBackground(const TAttribute<FSlateColor> & ColorAndOpacity)
```

[Разбор связанной реализации](symbols-0807.md#sym-806160)

<a id="sym-806187"></a>

## SDisplayClusterConfiguratorWindowNode::GetBorderBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 52 · prototype

```
const FSlateBrush * SDisplayClusterConfiguratorWindowNode::GetBorderBrush() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806161)

<a id="sym-806188"></a>

## SDisplayClusterConfiguratorWindowNode::GetBorderLayerOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 53 · prototype

```
int32 SDisplayClusterConfiguratorWindowNode::GetBorderLayerOffset() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806162)

<a id="sym-806189"></a>

## SDisplayClusterConfiguratorWindowNode::GetNodeShadowBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 54 · prototype

```
const FSlateBrush * SDisplayClusterConfiguratorWindowNode::GetNodeShadowBrush() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806163)

<a id="sym-806190"></a>

## SDisplayClusterConfiguratorWindowNode::GetBackgroundPosition

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 55 · prototype

```
FMargin SDisplayClusterConfiguratorWindowNode::GetBackgroundPosition() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806164)

<a id="sym-806191"></a>

## SDisplayClusterConfiguratorWindowNode::GetCornerColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 56 · prototype

```
FSlateColor SDisplayClusterConfiguratorWindowNode::GetCornerColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806165)

<a id="sym-806192"></a>

## SDisplayClusterConfiguratorWindowNode::GetTextColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 57 · prototype

```
FSlateColor SDisplayClusterConfiguratorWindowNode::GetTextColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806166)

<a id="sym-806193"></a>

## SDisplayClusterConfiguratorWindowNode::GetPreviewImageSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 58 · prototype

```
FVector2D SDisplayClusterConfiguratorWindowNode::GetPreviewImageSize() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806167)

<a id="sym-806194"></a>

## SDisplayClusterConfiguratorWindowNode::GetPreviewImageVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 59 · prototype

```
EVisibility SDisplayClusterConfiguratorWindowNode::GetPreviewImageVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806168)

<a id="sym-806195"></a>

## SDisplayClusterConfiguratorWindowNode::GetNodeTitleLayerOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 60 · prototype

```
int32 SDisplayClusterConfiguratorWindowNode::GetNodeTitleLayerOffset() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806169)

<a id="sym-806196"></a>

## SDisplayClusterConfiguratorWindowNode::GetNodeInfoVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 61 · prototype

```
EVisibility SDisplayClusterConfiguratorWindowNode::GetNodeInfoVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806170)

<a id="sym-806197"></a>

## SDisplayClusterConfiguratorWindowNode::GetCornerImageVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 62 · prototype

```
EVisibility SDisplayClusterConfiguratorWindowNode::GetCornerImageVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806171)

<a id="sym-806198"></a>

## SDisplayClusterConfiguratorWindowNode::CanShowInfoWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 64 · prototype

```
bool SDisplayClusterConfiguratorWindowNode::CanShowInfoWidget() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806172)

<a id="sym-806199"></a>

## SDisplayClusterConfiguratorWindowNode::CanShowCornerImageWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 65 · prototype

```
bool SDisplayClusterConfiguratorWindowNode::CanShowCornerImageWidget() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806173)

<a id="sym-806200"></a>

## SDisplayClusterConfiguratorWindowNode::IsClusterNodeLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 66 · prototype

```
bool SDisplayClusterConfiguratorWindowNode::IsClusterNodeLocked() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806174)

<a id="sym-806201"></a>

## SDisplayClusterConfiguratorWindowNode::OnPreviewImageChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/GraphNodes/SDisplayClusterConfiguratorWindowNode.h, строка 68 · prototype

```
void SDisplayClusterConfiguratorWindowNode::OnPreviewImageChanged()
```

[Разбор связанной реализации](symbols-0807.md#sym-806175)

<a id="sym-806202"></a>

## SDisplayClusterConfiguratorGraphEditor::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 34 · function

```
void SDisplayClusterConfiguratorGraphEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 34–47

```
36 Вызывает SortNodes()
38 Вызывает SGraphEditor::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
43 Если (ClusterConfiguratorGraph.IsValid())
45   Вызывает ClusterConfiguratorGraph->TickNodePositions()
```

<a id="sym-806203"></a>

## SDisplayClusterConfiguratorGraphEditor::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 49 · function

```
void SDisplayClusterConfiguratorGraphEditor::PostUndo(bool bSuccess)
```

Передаёт управление ClearSelectionSet без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–53

```
52 Вызывает ClearSelectionSet()
```

<a id="sym-806204"></a>

## SDisplayClusterConfiguratorGraphEditor::FindAndSelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 55 · function

```
void SDisplayClusterConfiguratorGraphEditor::FindAndSelectObjects(const TArray<UObject * > & ObjectsToSelect)
```

AST · строки 55–75

```
57 Объявляет — UDisplayClusterConfiguratorGraph* ConfiguratorGraph = ClusterConfiguratorGraph.Get();
58 Вызывает check(ConfiguratorGraph != nullptr)
60 Записывает в bSelectionSetDirectly значение true
62 Вызывает ClearSelectionSet()
63 Вызывает ConfiguratorGraph->ForEachGraphNode([this, &ObjectsToSelect](UDisplayClusterConfiguratorBaseNode* Node) { if (ObjectsToSelect.Contains(Node->GetObject())) { SetNodeSelection(Node, true); } else { SetNodeSelection(Node, false); } })
74 Записывает в bSelectionSetDirectly значение false
```

<a id="sym-806205"></a>

## SDisplayClusterConfiguratorGraphEditor::FindAndSelectObjects::__anond04f0a310102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 64 · function

```
SDisplayClusterConfiguratorGraphEditor::FindAndSelectObjects::__anond04f0a310102(UDisplayClusterConfiguratorBaseNode* Node)
```

Лямбда AST · строки 64–73

```
63 Захват лямбды — [this, &ObjectsToSelect]
65 Если (ObjectsToSelect.Contains(Node->GetObject()))
67   Вызывает SetNodeSelection(Node, true)
69 Иначе
71   Вызывает SetNodeSelection(Node, false)
```

<a id="sym-806206"></a>

## SDisplayClusterConfiguratorGraphEditor::JumpToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 77 · function

```
void SDisplayClusterConfiguratorGraphEditor::JumpToObject(UObject * InObject)
```

AST · строки 77–86

```
79 Объявляет — UDisplayClusterConfiguratorGraph* ConfiguratorGraph = ClusterConfiguratorGraph.Get();
80 Вызывает check(ConfiguratorGraph != nullptr)
82 Если (UDisplayClusterConfiguratorBaseNode* GraphNode = ConfiguratorGraph->GetNodeFromObject(InObject))
84   Вызывает JumpToNode(GraphNode, false, false)
```

<a id="sym-806207"></a>

## SDisplayClusterConfiguratorGraphEditor::OnSelectedNodesChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 88 · function

```
void SDisplayClusterConfiguratorGraphEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

AST · строки 88–106

```
91 Если (bSelectionSetDirectly)
93   Завершает вызов без значения
96 Объявляет — TArray<UObject*> Selection;
97 Перебор — for (UObject* GraphNode : NewSelection)
99   Если (UDisplayClusterConfiguratorBaseNode* BaseNode = Cast<UDisplayClusterConfiguratorBaseNode>(GraphNode))
101     Вызывает Selection.Add(BaseNode->GetObject())
105 Вызывает ToolkitPtr.Pin()->SelectObjects(Selection)
```

<a id="sym-806208"></a>

## SDisplayClusterConfiguratorGraphEditor::OnNodeDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 108 · function

```
void SDisplayClusterConfiguratorGraphEditor::OnNodeDoubleClicked(UEdGraphNode * ClickedNode)
```

Передаёт управление JumpToNode с аргументами ClickedNode, false, false. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает JumpToNode(ClickedNode, false, false)
```

<a id="sym-806209"></a>

## SDisplayClusterConfiguratorGraphEditor::OnObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 113 · function

```
void SDisplayClusterConfiguratorGraphEditor::OnObjectSelected()
```

AST · строки 113–145

```
115 Объявляет — TArray<UObject*> SelectedObjects = ToolkitPtr.Pin()->GetSelectedObjects();
117 Если (!SelectedObjects.Num())
119   Записывает в bSelectionSetDirectly значение true
120   Вызывает ClearSelectionSet()
121   Записывает в bSelectionSetDirectly значение false
123   Завершает вызов без значения
126 Объявляет — UDisplayClusterConfiguratorGraph* ConfiguratorGraph = ClusterConfiguratorGraph.Get();
127 Вызывает check(ConfiguratorGraph != nullptr)
129 Записывает в bSelectionSetDirectly значение true
130 Вызывает ConfiguratorGraph->ForEachGraphNode([this, &SelectedObjects](UDisplayClusterConfiguratorBaseNode* Node) { if (SelectedObjects.Contains(Node->GetObject())) { SetNodeSelection(Node, true); } else { SetNodeSelection(Node, false); } })
141 Записывает в bSelectionSetDirectly значение false
143 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> OutputMapping = ViewOutputMappingPtr.Pin();
144 Вызывает check(OutputMapping.IsValid())
```

<a id="sym-806210"></a>

## SDisplayClusterConfiguratorGraphEditor::OnObjectSelected::__anond04f0a310202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 131 · function

```
SDisplayClusterConfiguratorGraphEditor::OnObjectSelected::__anond04f0a310202(UDisplayClusterConfiguratorBaseNode* Node)
```

Лямбда AST · строки 131–140

```
130 Захват лямбды — [this, &SelectedObjects]
132 Если (SelectedObjects.Contains(Node->GetObject()))
134   Вызывает SetNodeSelection(Node, true)
136 Иначе
138   Вызывает SetNodeSelection(Node, false)
```

<a id="sym-806211"></a>

## SDisplayClusterConfiguratorGraphEditor::OnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 147 · function

```
void SDisplayClusterConfiguratorGraphEditor::OnConfigReloaded()
```

AST · строки 147–153

```
149 Вызывает RebuildGraph()
152 Вызывает FindAndSelectObjects(ToolkitPtr.Pin()->GetSelectedObjects())
```

<a id="sym-806212"></a>

## SDisplayClusterConfiguratorGraphEditor::OnClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 155 · function

```
void SDisplayClusterConfiguratorGraphEditor::OnClusterChanged()
```

AST · строки 155–161

```
157 Вызывает RebuildGraph()
160 Вызывает FindAndSelectObjects(ToolkitPtr.Pin()->GetSelectedObjects())
```

<a id="sym-806213"></a>

## SDisplayClusterConfiguratorGraphEditor::RebuildGraph

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 163 · function

```
void SDisplayClusterConfiguratorGraphEditor::RebuildGraph()
```

AST · строки 163–169

```
165 Объявляет — UDisplayClusterConfiguratorGraph* ConfiguratorGraph = ClusterConfiguratorGraph.Get();
166 Вызывает check(ConfiguratorGraph != nullptr)
168 Вызывает ConfiguratorGraph->RebuildGraph()
```

<a id="sym-806214"></a>

## SDisplayClusterConfiguratorGraphEditor::OnCreateNodeOrPinMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 171 · function

```
FActionMenuContent SDisplayClusterConfiguratorGraphEditor::OnCreateNodeOrPinMenu(UEdGraph * CurrentGraph,const UEdGraphNode * InGraphNode,const UEdGraphPin * InGraphPin,FMenuBuilder * MenuBuilder,bool bIsDebugging)
```

AST · строки 171–255

```
173 Если (InGraphNode->IsA(UDisplayClusterConfiguratorBaseNode::StaticClass()))
175   Вызывает MenuBuilder->BeginSection(FName(TEXT("Add")), LOCTEXT("AddSectionLabel", "Add"))
177   Если (InGraphNode->IsA<UDisplayClusterConfiguratorHostNode>() || InGraphNode->IsA<UDisplayClusterConfiguratorCanvasNode>())
179     Вызывает MenuBuilder->AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().AddNewClusterNode)
182   Если (InGraphNode->IsA<UDisplayClusterConfiguratorWindowNode>() || InGraphNode->IsA<UDisplayClusterConfiguratorCanvasNode>())
184     Вызывает MenuBuilder->AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().AddNewViewport)
187   Вызывает MenuBuilder->EndSection()
189   Вызывает MenuBuilder->BeginSection(FName(TEXT("Documentation")), LOCTEXT("Documentation", "Documentation"))
191   Вызывает MenuBuilder->AddMenuEntry( FDisplayClusterConfiguratorOutputMappingCommands::Get().BrowseDocumentation, NAME_None, LOCTEXT("GoToDocsForActor", "View Documentation"), LOCTEXT("GoToDocsForActor_ToolTip", "Click to open documentation for nDisplay"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Help") )
199   Вызывает MenuBuilder->EndSection()
201   Вызывает MenuBuilder->BeginSection(FName(TEXT("CommonSection")), LOCTEXT("CommonSection", "Common"))
203   Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Copy)
204   Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Cut)
205   Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Paste)
206   Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Duplicate)
207   Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Delete)
209   Вызывает MenuBuilder->EndSection()
211   Вызывает MenuBuilder->BeginSection("EdGraphSchemaOrganization", LOCTEXT("OrganizationHeader", "Organization"))
213   Вызывает MenuBuilder->AddSubMenu(LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewMenuDelegate::CreateLambda([](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.BeginSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align")); { InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft); InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter); InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight); } InSubMenuBuilder.EndSection(); InSubMenuBuilder.BeginSection("EdGraphSchemaSizing", LOCTEXT("SizeHeader", "Size")); { InSubMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().FillParentNode); InSubMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().SizeToChildNodes); } InSubMenuBuilder.EndSection(); }))
234   Вызывает MenuBuilder->EndSection()
236   Вызывает MenuBuilder->BeginSection(FName(TEXT("Transformation")), LOCTEXT("TransformationHeader", "Transform"))
238   Если (InGraphNode->IsA<UDisplayClusterConfiguratorViewportNode>())
240     Вызывает MenuBuilder->AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport90CW)
241     Вызывает MenuBuilder->AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport90CCW)
242     Вызывает MenuBuilder->AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport180)
243     Вызывает MenuBuilder->AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().FlipViewportHorizontal)
244     Вызывает MenuBuilder->AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().FlipViewportVertical)
245     Вызывает MenuBuilder->AddSeparator()
246     Вызывает MenuBuilder->AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ResetViewportTransform)
249   Вызывает MenuBuilder->EndSection()
251   Возвращает FActionMenuContent(MenuBuilder->MakeWidget())
254 Возвращает FActionMenuContent()
```

<a id="sym-806215"></a>

## SDisplayClusterConfiguratorGraphEditor::OnCreateNodeOrPinMenu::__anond04f0a310302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 214 · function

```
SDisplayClusterConfiguratorGraphEditor::OnCreateNodeOrPinMenu::__anond04f0a310302(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 214–232

```
213 Захват лямбды — []
215 Вызывает InSubMenuBuilder.BeginSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align"))
217 Вызывает InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
218 Вызывает InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
219 Вызывает InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
220 Вызывает InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft)
221 Вызывает InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter)
222 Вызывает InSubMenuBuilder.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight)
224 Вызывает InSubMenuBuilder.EndSection()
226 Вызывает InSubMenuBuilder.BeginSection("EdGraphSchemaSizing", LOCTEXT("SizeHeader", "Size"))
228 Вызывает InSubMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().FillParentNode)
229 Вызывает InSubMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().SizeToChildNodes)
231 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-806216"></a>

## SDisplayClusterConfiguratorGraphEditor::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 256 · function

```
void SDisplayClusterConfiguratorGraphEditor::BindCommands()
```

AST · строки 256–396

```
258 Записывает в CommandList значение MakeShareable(new FUICommandList)
260 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorCommands::Get().AddNewClusterNode, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::AddNewClusterNode), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanAddNewClusterNode) )
266 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorCommands::Get().AddNewViewport, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::AddNewViewport), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanAddNewViewport) )
272 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().BrowseDocumentation, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::BrowseDocumentation), FCanExecuteAction() )
278 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanDeleteNodes) )
284 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanCopyNodes) )
290 Вызывает CommandList->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanCutNodes) )
296 Вызывает CommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::PasteNodes), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanPasteNodes) )
302 Вызывает CommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::DuplicateNodes), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanDuplicateNodes) )
308 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::AlignNodes, ENodeAlignment::Top), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanAlignNodes) )
314 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::AlignNodes, ENodeAlignment::Middle), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanAlignNodes) )
320 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::AlignNodes, ENodeAlignment::Bottom), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanAlignNodes) )
326 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::AlignNodes, ENodeAlignment::Left), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanAlignNodes) )
332 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::AlignNodes, ENodeAlignment::Center), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanAlignNodes) )
338 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::AlignNodes, ENodeAlignment::Right), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanAlignNodes) )
344 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().FillParentNode, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::FillParentNode), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanFillParentNode) )
350 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().SizeToChildNodes, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::SizeToChildNodes), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanSizeToChildNodes) )
356 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport90CW, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::RotateNode, 90.0f), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanTransformNode) )
362 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport90CCW, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::RotateNode, -90.0f), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanTransformNode) )
368 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport180, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::RotateNode, 180.0f), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanTransformNode) )
374 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().FlipViewportHorizontal, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::FlipNode, true, false), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanTransformNode) )
380 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().FlipViewportVertical, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::FlipNode, false, true), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanTransformNode) )
386 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().ResetViewportTransform, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::ResetNodeTransform), FCanExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::CanTransformNode) )
392 Вызывает CommandList->MapAction( FDisplayClusterConfiguratorOutputMappingCommands::Get().ZoomToFit, FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::ZoomToFit, false) )
```

<a id="sym-806217"></a>

## SDisplayClusterConfiguratorGraphEditor::AddNewClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 398 · function

```
void SDisplayClusterConfiguratorGraphEditor::AddNewClusterNode()
```

AST · строки 398–424

```
400 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
401 Если (SelectedNodes.Num() == 1)
403   Объявляет — FString Host;
404   Если (const UDisplayClusterConfiguratorHostNode* HostNode = Cast<UDisplayClusterConfiguratorHostNode>(*SelectedNodes.begin()))
406     Записывает в Host значение HostNode->GetNodeName()
409   Объявляет — const TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
410   Объявляет — UDisplayClusterConfigurationCluster* Cluster = Toolkit->GetEditorData()->Cluster;
411   Объявляет — const FVector2D PresetSize = FDisplayClusterConfiguratorPresetSize::CommonPresets[FDisplayClusterConfiguratorPresetSize::DefaultPreset].Size;
412   Объявляет — const FDisplayClusterConfigurationRectangle PresetRect = FDisplayClusterConfigurationRectangle(0, 0, PresetSize.X, PresetSize.Y);
414   Объявляет — TSharedPtr<FScopedTransaction> Transaction;
415   Если (UDisplayClusterConfigurationClusterNode* NewNode = UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog(Toolkit.ToSharedRef(), Cluster, PresetRect,Transaction, Host))
420     Вызывает Toolkit->GetEditorData()->MarkPackageDirty()
421     Вызывает Toolkit->ClusterChanged()
```

<a id="sym-806218"></a>

## SDisplayClusterConfiguratorGraphEditor::CanAddNewClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 426 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanAddNewClusterNode() const
```

AST · строки 426–436

```
428 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
429 Если (SelectedNodes.Num() == 1)
431   Объявляет — UObject* Node = *SelectedNodes.begin();
432   Возвращает Node->IsA<UDisplayClusterConfiguratorHostNode>() || Node->IsA<UDisplayClusterConfiguratorCanvasNode>()
435 Возвращает false
```

<a id="sym-806219"></a>

## SDisplayClusterConfiguratorGraphEditor::AddNewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 438 · function

```
void SDisplayClusterConfiguratorGraphEditor::AddNewViewport()
```

AST · строки 438–462

```
440 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
441 Если (SelectedNodes.Num() == 1)
443   Объявляет — UDisplayClusterConfigurationClusterNode* SelectedClusterNode = nullptr;
444   Если (const UDisplayClusterConfiguratorWindowNode* WindowNode = Cast<UDisplayClusterConfiguratorWindowNode>(*SelectedNodes.begin()))
446     Записывает в SelectedClusterNode значение Cast<UDisplayClusterConfigurationClusterNode>(WindowNode->GetObject())
449   Объявляет — const TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
450   Объявляет — const FVector2D PresetSize = FDisplayClusterConfiguratorPresetSize::CommonPresets[FDisplayClusterConfiguratorPresetSize::DefaultPreset].Size;
451   Объявляет — const FDisplayClusterConfigurationRectangle PresetRect = FDisplayClusterConfigurationRectangle(0, 0, PresetSize.X, PresetSize.Y);
453   Объявляет — TSharedPtr<FScopedTransaction> Transaction;
454   Если (UDisplayClusterConfigurationViewport* NewViewport = UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog(Toolkit.ToSharedRef(), SelectedClusterNode, PresetRect, Transaction))
458     Вызывает Toolkit->GetEditorData()->MarkPackageDirty()
459     Вызывает Toolkit->ClusterChanged()
```

<a id="sym-806220"></a>

## SDisplayClusterConfiguratorGraphEditor::CanAddNewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 464 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanAddNewViewport() const
```

AST · строки 464–475

```
466 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
467 Если (SelectedNodes.Num() == 1)
469   Объявляет — const UObject* Node = *SelectedNodes.begin();
470   Возвращает UE::DisplayClusterConfiguratorClusterEditorUtils::CanAddNewViewportToToolkit(ToolkitPtr) && (Node->IsA<UDisplayClusterConfiguratorWindowNode>() || Node->IsA<UDisplayClusterConfiguratorCanvasNode>())
474 Возвращает false
```

<a id="sym-806221"></a>

## SDisplayClusterConfiguratorGraphEditor::BrowseDocumentation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 477 · function

```
void SDisplayClusterConfiguratorGraphEditor::BrowseDocumentation()
```

AST · строки 477–481

```
479 Объявляет — const static FString NDisplayLink = TEXT("WorkingWithMedia/IntegratingMedia/nDisplay");
480 Вызывает IDocumentation::Get()->Open(NDisplayLink, FDocumentationSourceInfo(TEXT("ndisplay_config")))
```

<a id="sym-806222"></a>

## SDisplayClusterConfiguratorGraphEditor::DeleteSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 483 · function

```
void SDisplayClusterConfiguratorGraphEditor::DeleteSelectedNodes()
```

AST · строки 483–505

```
485 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
486 Если (SelectedNodes.Num() > 0)
488   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("DeleteClusterItems", "Remove Cluster {0}|plural(one=Item, other=Items)"), SelectedNodes.Num()));
490   Перебор — for (UObject* Node : SelectedNodes)
492     Объявляет — UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
493     Если (BaseNode->CanUserDeleteNode())
495       Вызывает BaseNode->DeleteObject()
499   Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
500   Вызывает Toolkit->GetEditorData()->MarkPackageDirty()
501   Объявляет — constexpr bool bStructureChange = true;
502   Вызывает Toolkit->ClusterChanged(bStructureChange)
503   Вызывает ClearSelectionSet()
```

<a id="sym-806223"></a>

## SDisplayClusterConfiguratorGraphEditor::CanDeleteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 507 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanDeleteNodes() const
```

AST · строки 507–526

```
509 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
510 Если (SelectedNodes.Num() > 0)
512   Перебор — for (const UObject* Node : SelectedNodes)
514     Объявляет — const UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
516     Если (BaseNode->CanUserDeleteNode())
518       Возвращает true
522   Возвращает false
525 Возвращает false
```

<a id="sym-806224"></a>

## SDisplayClusterConfiguratorGraphEditor::CopySelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 528 · function

```
void SDisplayClusterConfiguratorGraphEditor::CopySelectedNodes()
```

AST · строки 528–546

```
530 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
531 Если (SelectedNodes.Num() > 0)
533   Объявляет — TArray<UObject*> ObjectsToCopy;
534   Перебор — for (const UObject* Node : SelectedNodes)
536     Объявляет — const UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
538     Если (BaseNode->CanDuplicateNode())
540       Вызывает ObjectsToCopy.Add(BaseNode->GetObject())
544   Вызывает UE::DisplayClusterConfiguratorClusterEditorUtils::CopyClusterItemsToClipboard(ObjectsToCopy)
```

<a id="sym-806225"></a>

## SDisplayClusterConfiguratorGraphEditor::CanCopyNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 548 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanCopyNodes() const
```

AST · строки 548–565

```
550 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
551 Если (SelectedNodes.Num() > 0)
553   Перебор — for (const UObject* Node : SelectedNodes)
555     Объявляет — const UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
557     Если (BaseNode->CanDuplicateNode())
559       Возвращает true
564 Возвращает false
```

<a id="sym-806226"></a>

## SDisplayClusterConfiguratorGraphEditor::CutSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 567 · function

```
void SDisplayClusterConfiguratorGraphEditor::CutSelectedNodes()
```

AST · строки 567–571

```
569 Вызывает CopySelectedNodes()
570 Вызывает DeleteSelectedNodes()
```

<a id="sym-806227"></a>

## SDisplayClusterConfiguratorGraphEditor::CanCutNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 573 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanCutNodes() const
```

AST · строки 573–592

```
575 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
576 Если (SelectedNodes.Num() > 0)
578   Перебор — for (const UObject* Node : SelectedNodes)
580     Объявляет — const UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
582     Если (BaseNode->CanDuplicateNode() && BaseNode->CanUserDeleteNode())
584       Возвращает true
588   Возвращает false
591 Возвращает false
```

<a id="sym-806228"></a>

## SDisplayClusterConfiguratorGraphEditor::PasteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 594 · function

```
void SDisplayClusterConfiguratorGraphEditor::PasteNodes()
```

AST · строки 594–647

```
596 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
597 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewOutputMapping> OutputMapping = Toolkit->GetViewOutputMapping();
598 Объявляет — const float ViewScale = OutputMapping->GetOutputMappingSettings().ViewScale;
600 Объявляет — TArray<UObject*> TargetObjects;
601 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
602 Перебор — for (UObject* Node : SelectedNodes)
604   Объявляет — const UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
605   Если (BaseNode->GetObject())
609     Вызывает TargetObjects.Insert(BaseNode->GetObject(), 0)
614 Если (TargetObjects.Num() == 0)
616   Вызывает TargetObjects.Add(Toolkit->GetEditorData()->Cluster)
619 Объявляет — int32 NumClusterItems;
620 Если (UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard(TargetObjects, NumClusterItems))
622   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("PasteClusterItems", "Paste Cluster {0}|plural(one=Item, other=Items)"), NumClusterItems));
624   Объявляет — FVector2D PasteLocation = GetPasteLocation2f() / ViewScale;
625   Объявляет — TArray<UObject*> PastedObjects = UE::DisplayClusterConfiguratorClusterEditorUtils::PasteClusterItemsFromClipboard(TargetObjects, PasteLocation);
626   Если (PastedObjects.Num() > 0)
628     Вызывает Toolkit->GetEditorData()->MarkPackageDirty()
629     Вызывает Toolkit->ClusterChanged()
630     Вызывает ClearSelectionSet()
632   Иначе
634     Вызывает Transaction.Cancel()
638   Перебор — for (UEdGraphNode* Node : ClusterConfiguratorGraph->Nodes)
640     Объявляет — UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
641     Если (PastedObjects.Contains(BaseNode->GetObject()))
643       Вызывает SetNodeSelection(Node, true)
```

<a id="sym-806229"></a>

## SDisplayClusterConfiguratorGraphEditor::CanPasteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 649 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanPasteNodes() const
```

AST · строки 649–672

```
651 Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
653 Объявляет — TArray<UObject*> TargetObjects;
654 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
655 Перебор — for (UObject* Node : SelectedNodes)
657   Объявляет — const UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
658   Если (BaseNode->GetObject())
660     Вызывает TargetObjects.Add(BaseNode->GetObject())
665 Если (TargetObjects.Num() == 0)
667   Вызывает TargetObjects.Add(Toolkit->GetEditorData()->Cluster)
670 Объявляет — int32 NumClusterItems;
671 Возвращает UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard(TargetObjects, NumClusterItems)
```

<a id="sym-806230"></a>

## SDisplayClusterConfiguratorGraphEditor::DuplicateNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 674 · function

```
void SDisplayClusterConfiguratorGraphEditor::DuplicateNodes()
```

AST · строки 674–678

```
676 Вызывает CopySelectedNodes()
677 Вызывает PasteNodes()
```

<a id="sym-806231"></a>

## SDisplayClusterConfiguratorGraphEditor::CanDuplicateNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 680 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanDuplicateNodes() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает CanCopyNodes()
```

<a id="sym-806232"></a>

## SDisplayClusterConfiguratorGraphEditor::CanAlignNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 685 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanAlignNodes() const
```

AST · строки 685–746

```
689 Объявляет — const FGraphPanelSelectionSet& CurrentlySelectedNodes = GetSelectedNodes();
691 Объявляет — TMap<FGuid, TArray<UDisplayClusterConfiguratorBaseNode*>> SelectionGroupedByParent;
692 Перебор — for (UObject* Node : CurrentlySelectedNodes)
694   Если (UDisplayClusterConfiguratorBaseNode* BaseNode = Cast<UDisplayClusterConfiguratorBaseNode>(Node))
696     Если (BaseNode->IsA<UDisplayClusterConfiguratorCanvasNode>())
700       Возвращает false
703     Если (UDisplayClusterConfiguratorBaseNode* ParentNode = BaseNode->GetParent())
705       Если (!SelectionGroupedByParent.Contains(ParentNode->NodeGuid))
707         Вызывает SelectionGroupedByParent.Add(ParentNode->NodeGuid, TArray<UDisplayClusterConfiguratorBaseNode*>())
710       Вызывает SelectionGroupedByParent[ParentNode->NodeGuid].Add(BaseNode)
715 Если (SelectionGroupedByParent.Num() == 1)
718   Возвращает true
720 Иначе
720   Если (SelectionGroupedByParent.Num() == 2)
724     Объявляет — TArray<FGuid> Keys;
725     Вызывает SelectionGroupedByParent.GenerateKeyArray(Keys)
728     Если (SelectionGroupedByParent[Keys[0]].Num() == 1 && SelectionGroupedByParent[Keys[0]][0]->NodeGuid == Keys[1])
730       Возвращает true
732     Иначе
732       Если (SelectionGroupedByParent[Keys[1]].Num() == 1 && SelectionGroupedByParent[Keys[1]][0]->NodeGuid == Keys[0])
734         Возвращает true
736       Иначе
738         Возвращает false
741   Иначе
744     Возвращает false
```

<a id="sym-806233"></a>

## SDisplayClusterConfiguratorGraphEditor::AlignNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 748 · function

```
void SDisplayClusterConfiguratorGraphEditor::AlignNodes(ENodeAlignment Alignment)
```

AST · строки 748–816

```
750 Объявляет — TArray<UDisplayClusterConfiguratorBaseNode*> NodesToUpdate;
751 Объявляет — const FGraphPanelSelectionSet& CurrentlySelectedNodes = GetSelectedNodes();
754 Объявляет — bool bCanUpdateChildren = true;
756 Перебор — for (UObject* Node : CurrentlySelectedNodes)
758   Если (UDisplayClusterConfiguratorBaseNode* BaseNode = Cast<UDisplayClusterConfiguratorBaseNode>(Node))
760     Вызывает NodesToUpdate.Add(BaseNode)
764     Если (BaseNode->IsA<UDisplayClusterConfiguratorViewportNode>())
766       Записывает в bCanUpdateChildren значение false
775 Объявляет — TSharedPtr<FScopedTransaction> Transaction;
777 Выбор ветви — switch (Alignment)
779   Ветка ENodeAlignment::Top
780     Записывает в Transaction значение MakeShareable(new FScopedTransaction(FGraphEditorCommands::Get().AlignNodesTop->GetLabel()))
781     Вызывает OnAlignTop()
782     Выходит из ближайшего цикла или switch — break;
784   Ветка ENodeAlignment::Middle
785     Записывает в Transaction значение MakeShareable(new FScopedTransaction(FGraphEditorCommands::Get().AlignNodesMiddle->GetLabel()))
786     Вызывает OnAlignMiddle()
787     Выходит из ближайшего цикла или switch — break;
789   Ветка ENodeAlignment::Bottom
790     Записывает в Transaction значение MakeShareable(new FScopedTransaction(FGraphEditorCommands::Get().AlignNodesBottom->GetLabel()))
791     Вызывает OnAlignBottom()
792     Выходит из ближайшего цикла или switch — break;
794   Ветка ENodeAlignment::Left
795     Записывает в Transaction значение MakeShareable(new FScopedTransaction(FGraphEditorCommands::Get().AlignNodesLeft->GetLabel()))
796     Вызывает OnAlignLeft()
797     Выходит из ближайшего цикла или switch — break;
799   Ветка ENodeAlignment::Center
800     Записывает в Transaction значение MakeShareable(new FScopedTransaction(FGraphEditorCommands::Get().AlignNodesCenter->GetLabel()))
801     Вызывает OnAlignCenter()
802     Выходит из ближайшего цикла или switch — break;
804   Ветка ENodeAlignment::Right
805     Записывает в Transaction значение MakeShareable(new FScopedTransaction(FGraphEditorCommands::Get().AlignNodesRight->GetLabel()))
806     Вызывает OnAlignRight()
807     Выходит из ближайшего цикла или switch — break;
810 Перебор — for (UDisplayClusterConfiguratorBaseNode* Node : NodesToUpdate)
812   Вызывает Node->OnNodeAligned(bCanUpdateChildren)
815 Вызывает Transaction.Reset()
```

<a id="sym-806234"></a>

## SDisplayClusterConfiguratorGraphEditor::CanFillParentNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 818 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanFillParentNode() const
```

AST · строки 818–831

```
820 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
821 Перебор — for (UObject* Node : SelectedNodes)
824   Если (Node->IsA<UDisplayClusterConfiguratorWindowNode>() || Node->IsA<UDisplayClusterConfiguratorViewportNode>())
826     Возвращает true
830 Возвращает false
```

<a id="sym-806235"></a>

## SDisplayClusterConfiguratorGraphEditor::FillParentNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 833 · function

```
void SDisplayClusterConfiguratorGraphEditor::FillParentNode()
```

AST · строки 833–854

```
835 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
837 Объявляет — FScopedTransaction Transaction(FDisplayClusterConfiguratorOutputMappingCommands::Get().FillParentNode->GetLabel());
838 Объявляет — bool bNodesChanged = false;
840 Перебор — for (UObject* Node : SelectedNodes)
842   Объявляет — UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
843   Если (BaseNode->IsA<UDisplayClusterConfiguratorWindowNode>() || BaseNode->IsA<UDisplayClusterConfiguratorViewportNode>())
845     Вызывает BaseNode->FillParent()
846     Записывает в bNodesChanged значение true
850 Если (!bNodesChanged)
852   Вызывает Transaction.Cancel()
```

<a id="sym-806236"></a>

## SDisplayClusterConfiguratorGraphEditor::CanSizeToChildNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 856 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanSizeToChildNodes() const
```

AST · строки 856–869

```
858 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
859 Перебор — for (UObject* Node : SelectedNodes)
862   Если (Node->IsA<UDisplayClusterConfiguratorHostNode>() || Node->IsA<UDisplayClusterConfiguratorWindowNode>())
864     Возвращает true
868 Возвращает false
```

<a id="sym-806237"></a>

## SDisplayClusterConfiguratorGraphEditor::SizeToChildNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 871 · function

```
void SDisplayClusterConfiguratorGraphEditor::SizeToChildNodes()
```

AST · строки 871–892

```
873 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
875 Объявляет — FScopedTransaction Transaction(FDisplayClusterConfiguratorOutputMappingCommands::Get().SizeToChildNodes->GetLabel());
876 Объявляет — bool bNodesChanged = false;
878 Перебор — for (UObject* Node : SelectedNodes)
880   Объявляет — UDisplayClusterConfiguratorBaseNode* BaseNode = CastChecked<UDisplayClusterConfiguratorBaseNode>(Node);
881   Если (BaseNode->IsA<UDisplayClusterConfiguratorHostNode>() || BaseNode->IsA<UDisplayClusterConfiguratorWindowNode>())
883     Вызывает BaseNode->SizeToChildren()
884     Записывает в bNodesChanged значение true
888 Если (!bNodesChanged)
890   Вызывает Transaction.Cancel()
```

<a id="sym-806238"></a>

## SDisplayClusterConfiguratorGraphEditor::CanTransformNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 894 · function

```
bool SDisplayClusterConfiguratorGraphEditor::CanTransformNode() const
```

AST · строки 894–913

```
896 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
898 Если (!SelectedNodes.Num())
900   Возвращает false
903 Перебор — for (UObject* Node : SelectedNodes)
906   Если (!Node->IsA<UDisplayClusterConfiguratorViewportNode>())
908     Возвращает false
912 Возвращает true
```

<a id="sym-806239"></a>

## SDisplayClusterConfiguratorGraphEditor::RotateNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 915 · function

```
void SDisplayClusterConfiguratorGraphEditor::RotateNode(float InRotation)
```

AST · строки 915–935

```
917 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
919 Объявляет — FScopedTransaction Transaction(LOCTEXT("RotateNodeTransaction", "Rotate Nodes"));
920 Объявляет — bool bNodesChanged = false;
922 Перебор — for (UObject* Node : SelectedNodes)
924   Если (UDisplayClusterConfiguratorViewportNode* ViewportNode = Cast<UDisplayClusterConfiguratorViewportNode>(Node))
926     Вызывает ViewportNode->RotateViewport(InRotation)
927     Записывает в bNodesChanged значение true
931 Если (!bNodesChanged)
933   Вызывает Transaction.Cancel()
```

<a id="sym-806240"></a>

## SDisplayClusterConfiguratorGraphEditor::FlipNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 937 · function

```
void SDisplayClusterConfiguratorGraphEditor::FlipNode(bool bFlipHorizontal,bool bFlipVertical)
```

AST · строки 937–957

```
939 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
941 Объявляет — FScopedTransaction Transaction(LOCTEXT("FlipNodeTransaction", "Flip Nodes"));
942 Объявляет — bool bNodesChanged = false;
944 Перебор — for (UObject* Node : SelectedNodes)
946   Если (UDisplayClusterConfiguratorViewportNode* ViewportNode = Cast<UDisplayClusterConfiguratorViewportNode>(Node))
948     Вызывает ViewportNode->FlipViewport(bFlipHorizontal, bFlipVertical)
949     Записывает в bNodesChanged значение true
953 Если (!bNodesChanged)
955   Вызывает Transaction.Cancel()
```

<a id="sym-806241"></a>

## SDisplayClusterConfiguratorGraphEditor::ResetNodeTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 959 · function

```
void SDisplayClusterConfiguratorGraphEditor::ResetNodeTransform()
```

AST · строки 959–979

```
961 Объявляет — const TSet<UObject*>& SelectedNodes = GetSelectedNodes();
963 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetNodeTransformTransaction", "Reset Node Transform"));
964 Объявляет — bool bNodesChanged = false;
966 Перебор — for (UObject* Node : SelectedNodes)
968   Если (UDisplayClusterConfiguratorViewportNode* ViewportNode = Cast<UDisplayClusterConfiguratorViewportNode>(Node))
970     Вызывает ViewportNode->ResetTransform()
971     Записывает в bNodesChanged значение true
975 Если (!bNodesChanged)
977   Вызывает Transaction.Cancel()
```

<a id="sym-806242"></a>

## SDisplayClusterConfiguratorGraphEditor::SortNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 981 · function

```
void SDisplayClusterConfiguratorGraphEditor::SortNodes()
```

AST с фрагментами · строки 981–992

```
984 Объявляет — TSlotlessChildren<SNodePanel::SNode>* VisibleChildren = static_cast<TSlotlessChildren<SNodePanel::SNode>*>(GetGraphPanel()->GetVisibleChildren());
986 Операция — struct SNodeLessThanSort { FORCEINLINE bool operator()(const TSharedRef<SNodePanel::SNode>& A, const TSharedRef<SNodePanel::SNode>& B) const { return A.Get() < B.Get(); } }
991 Вызывает VisibleChildren->Sort(SNodeLessThanSort())
```

<a id="sym-806243"></a>

## SDisplayClusterConfiguratorGraphEditor::SortNodes::SNodeLessThanSort::operator ()

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 988 · function

```
bool SDisplayClusterConfiguratorGraphEditor::SortNodes::SNodeLessThanSort::operator ()(const TSharedRef<SNodePanel::SNode> & A,const TSharedRef<SNodePanel::SNode> & B) const
```

AST · строки 988–988

```
988 Возвращает A.Get() < B.Get()
```

<a id="sym-806244"></a>

## SDisplayClusterConfiguratorGraphEditor::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 994 · function

```
void SDisplayClusterConfiguratorGraphEditor::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,const TSharedRef<FDisplayClusterConfiguratorViewOutputMapping> & InViewOutputMapping)
```

AST · строки 994–1027

```
996 Записывает в ToolkitPtr значение InToolkit
997 Записывает в ViewOutputMappingPtr значение InViewOutputMapping
998 Записывает в bSelectionSetDirectly значение false
1000 Вызывает BindCommands()
1002 Вызывает InToolkit->RegisterOnObjectSelected(IDisplayClusterConfiguratorBlueprintEditor::FOnObjectSelectedDelegate::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::OnObjectSelected))
1003 Вызывает InToolkit->RegisterOnConfigReloaded(IDisplayClusterConfiguratorBlueprintEditor::FOnConfigReloadedDelegate::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::OnConfigReloaded))
1004 Вызывает InToolkit->RegisterOnClusterChanged(IDisplayClusterConfiguratorBlueprintEditor::FOnClusterChangedDelegate::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::OnClusterChanged))
1006 Записывает в ClusterConfiguratorGraph значение CastChecked<UDisplayClusterConfiguratorGraph>(InArgs._GraphToEdit)
1008 Объявляет — SGraphEditor::FGraphEditorEvents GraphEvents;
1009 Записывает в GraphEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::OnSelectedNodesChanged)
1010 Записывает в GraphEvents.OnCreateNodeOrPinMenu значение SGraphEditor::FOnCreateNodeOrPinMenu::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::OnCreateNodeOrPinMenu)
1011 Записывает в GraphEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &SDisplayClusterConfiguratorGraphEditor::OnNodeDoubleClicked)
1013 Объявляет — FGraphAppearanceInfo AppearanceInfo;
1014 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText", "STEP 3")
1016 Объявляет — SGraphEditor::FArguments Arguments;
1017 Записывает в Arguments._GraphToEdit значение InArgs._GraphToEdit
1018 Записывает в Arguments._AdditionalCommands значение CommandList
1019 Записывает в Arguments._IsEditable значение true
1020 Записывает в Arguments._GraphEvents значение GraphEvents
1021 Записывает в Arguments._Appearance значение AppearanceInfo
1023 Вызывает SGraphEditor::Construct(Arguments)
1025 Вызывает SetCanTick(true)
1026 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-806245"></a>

## SDisplayClusterConfiguratorGraphEditor::~SDisplayClusterConfiguratorGraphEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.cpp, строка 1029 · function

```
SDisplayClusterConfiguratorGraphEditor::~SDisplayClusterConfiguratorGraphEditor()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1029–1032

```
1031 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-806246"></a>

## SDisplayClusterConfiguratorGraphEditor::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 43 · function

```
SDisplayClusterConfiguratorGraphEditor::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorGraphEditor)
```

AST · строки 43–45

```
44 Инициализирует — : _GraphToEdit(nullptr)
45 Пустое тело функции.
```

<a id="sym-806247"></a>

## SDisplayClusterConfiguratorGraphEditor::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 47 · prototype

```
SDisplayClusterConfiguratorGraphEditor::SLATE_ARGUMENT(UEdGraph *,GraphToEdit)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-806248"></a>

## SDisplayClusterConfiguratorGraphEditor::~SDisplayClusterConfiguratorGraphEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 55 · prototype

```
SDisplayClusterConfiguratorGraphEditor::~SDisplayClusterConfiguratorGraphEditor()
```

[Разбор связанной реализации](symbols-0807.md#sym-806245)

<a id="sym-806249"></a>

## SDisplayClusterConfiguratorGraphEditor::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 58 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0807.md#sym-806202)

Комментарий исходника

```
~ SWidget interface
```

<a id="sym-806250"></a>

## SDisplayClusterConfiguratorGraphEditor::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 62 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0807.md#sym-806203)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-806251"></a>

## SDisplayClusterConfiguratorGraphEditor::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 63 · function

```
void SDisplayClusterConfiguratorGraphEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает PostUndo(bSuccess)
```

<a id="sym-806252"></a>

## SDisplayClusterConfiguratorGraphEditor::FindAndSelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 66 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::FindAndSelectObjects(const TArray<UObject * > & ObjectsToSelect)
```

[Разбор связанной реализации](symbols-0807.md#sym-806204)

<a id="sym-806253"></a>

## SDisplayClusterConfiguratorGraphEditor::JumpToObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 67 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::JumpToObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0807.md#sym-806206)

<a id="sym-806254"></a>

## SDisplayClusterConfiguratorGraphEditor::GetCommandList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 69 · function

```
TSharedPtr<FUICommandList> SDisplayClusterConfiguratorGraphEditor::GetCommandList() const
```

AST · строки 69–69

```
69 Возвращает CommandList
```

<a id="sym-806255"></a>

## SDisplayClusterConfiguratorGraphEditor::OnSelectedNodesChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 72 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0807.md#sym-806207)

<a id="sym-806256"></a>

## SDisplayClusterConfiguratorGraphEditor::OnNodeDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 73 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::OnNodeDoubleClicked(UEdGraphNode * ClickedNode)
```

[Разбор связанной реализации](symbols-0807.md#sym-806208)

<a id="sym-806257"></a>

## SDisplayClusterConfiguratorGraphEditor::OnObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 74 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::OnObjectSelected()
```

[Разбор связанной реализации](symbols-0807.md#sym-806209)

<a id="sym-806258"></a>

## SDisplayClusterConfiguratorGraphEditor::OnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 75 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::OnConfigReloaded()
```

[Разбор связанной реализации](symbols-0807.md#sym-806211)

<a id="sym-806259"></a>

## SDisplayClusterConfiguratorGraphEditor::OnClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 76 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::OnClusterChanged()
```

[Разбор связанной реализации](symbols-0807.md#sym-806212)

<a id="sym-806260"></a>

## SDisplayClusterConfiguratorGraphEditor::RebuildGraph

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 77 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::RebuildGraph()
```

[Разбор связанной реализации](symbols-0807.md#sym-806213)

<a id="sym-806261"></a>

## SDisplayClusterConfiguratorGraphEditor::OnCreateNodeOrPinMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 80 · prototype

```
FActionMenuContent SDisplayClusterConfiguratorGraphEditor::OnCreateNodeOrPinMenu(UEdGraph * CurrentGraph,const UEdGraphNode * InGraphNode,const UEdGraphPin * InGraphPin,FMenuBuilder * MenuBuilder,bool bIsDebugging)
```

[Разбор связанной реализации](symbols-0807.md#sym-806214)

Комментарий исходника

```
Callback to create contextual menu for graph nodes in graph panel
```

<a id="sym-806262"></a>

## SDisplayClusterConfiguratorGraphEditor::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 81 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0807.md#sym-806216)

<a id="sym-806263"></a>

## SDisplayClusterConfiguratorGraphEditor::AddNewClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 83 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::AddNewClusterNode()
```

[Разбор связанной реализации](symbols-0807.md#sym-806217)

<a id="sym-806264"></a>

## SDisplayClusterConfiguratorGraphEditor::CanAddNewClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 84 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanAddNewClusterNode() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806218)

<a id="sym-806265"></a>

## SDisplayClusterConfiguratorGraphEditor::AddNewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 86 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::AddNewViewport()
```

[Разбор связанной реализации](symbols-0807.md#sym-806219)

<a id="sym-806266"></a>

## SDisplayClusterConfiguratorGraphEditor::CanAddNewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 87 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanAddNewViewport() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806220)

<a id="sym-806267"></a>

## SDisplayClusterConfiguratorGraphEditor::BrowseDocumentation

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 89 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::BrowseDocumentation()
```

[Разбор связанной реализации](symbols-0807.md#sym-806221)

<a id="sym-806268"></a>

## SDisplayClusterConfiguratorGraphEditor::DeleteSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 91 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806222)

<a id="sym-806269"></a>

## SDisplayClusterConfiguratorGraphEditor::CanDeleteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 92 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806223)

<a id="sym-806270"></a>

## SDisplayClusterConfiguratorGraphEditor::CopySelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 94 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806224)

<a id="sym-806271"></a>

## SDisplayClusterConfiguratorGraphEditor::CanCopyNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 95 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806225)

<a id="sym-806272"></a>

## SDisplayClusterConfiguratorGraphEditor::CutSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 97 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806226)

<a id="sym-806273"></a>

## SDisplayClusterConfiguratorGraphEditor::CanCutNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 98 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanCutNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806227)

<a id="sym-806274"></a>

## SDisplayClusterConfiguratorGraphEditor::PasteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 100 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806228)

<a id="sym-806275"></a>

## SDisplayClusterConfiguratorGraphEditor::CanPasteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 101 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806229)

<a id="sym-806276"></a>

## SDisplayClusterConfiguratorGraphEditor::DuplicateNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 103 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806230)

<a id="sym-806277"></a>

## SDisplayClusterConfiguratorGraphEditor::CanDuplicateNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 104 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806231)

<a id="sym-806278"></a>

## SDisplayClusterConfiguratorGraphEditor::CanAlignNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 106 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanAlignNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806232)

<a id="sym-806279"></a>

## SDisplayClusterConfiguratorGraphEditor::AlignNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 107 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::AlignNodes(ENodeAlignment Alignment)
```

[Разбор связанной реализации](symbols-0807.md#sym-806233)

<a id="sym-806280"></a>

## SDisplayClusterConfiguratorGraphEditor::CanFillParentNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 109 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanFillParentNode() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806234)

<a id="sym-806281"></a>

## SDisplayClusterConfiguratorGraphEditor::FillParentNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 110 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::FillParentNode()
```

[Разбор связанной реализации](symbols-0807.md#sym-806235)

<a id="sym-806282"></a>

## SDisplayClusterConfiguratorGraphEditor::CanSizeToChildNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 112 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanSizeToChildNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806236)

<a id="sym-806283"></a>

## SDisplayClusterConfiguratorGraphEditor::SizeToChildNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 113 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::SizeToChildNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806237)

<a id="sym-806284"></a>

## SDisplayClusterConfiguratorGraphEditor::CanTransformNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 115 · prototype

```
bool SDisplayClusterConfiguratorGraphEditor::CanTransformNode() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806238)

<a id="sym-806285"></a>

## SDisplayClusterConfiguratorGraphEditor::RotateNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 116 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::RotateNode(float InRotation)
```

[Разбор связанной реализации](symbols-0807.md#sym-806239)

<a id="sym-806286"></a>

## SDisplayClusterConfiguratorGraphEditor::FlipNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 117 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::FlipNode(bool bFlipHorizontal,bool bFlipVertical)
```

[Разбор связанной реализации](symbols-0807.md#sym-806240)

<a id="sym-806287"></a>

## SDisplayClusterConfiguratorGraphEditor::ResetNodeTransform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 118 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::ResetNodeTransform()
```

[Разбор связанной реализации](symbols-0807.md#sym-806241)

<a id="sym-806288"></a>

## SDisplayClusterConfiguratorGraphEditor::SortNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorGraphEditor.h, строка 120 · prototype

```
void SDisplayClusterConfiguratorGraphEditor::SortNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806242)

<a id="sym-806289"></a>

## SDisplayClusterConfiguratorViewOutputMapping::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 21 · function

```
void SDisplayClusterConfiguratorViewOutputMapping::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,const TSharedRef<SDisplayClusterConfiguratorGraphEditor> & InGraphEditor,const TSharedRef<FDisplayClusterConfiguratorViewOutputMapping> InViewOutputMapping)
```

AST · строки 21–108

```
23 Записывает в ToolkitPtr значение InToolkit
24 Записывает в GraphEditorPtr значение InGraphEditor
25 Записывает в ViewOutputMappingPtr значение InViewOutputMapping
27 Вызывает BindCommands()
29 Объявляет — const TSharedPtr<FUICommandList>& AdditionalCommands = InArgs._AdditionalCommands;
30 Если (AdditionalCommands.IsValid())
32   Вызывает CommandList->Append(AdditionalCommands.ToSharedRef())
35 Объявляет — TSharedPtr<FUICommandList> GraphEditorCommands = InGraphEditor->GetCommandList();
36 Если (GraphEditorCommands.IsValid())
38   Вызывает CommandList->Append(GraphEditorCommands.ToSharedRef())
41 Вызывает SDisplayClusterConfiguratorViewBase::Construct( SDisplayClusterConfiguratorViewBase::FArguments() .Content() [ SNew(SGridPanel) .FillColumn(1, 1.0f) .FillRow(1, 1.0f) // Corner + SGridPanel::Slot(0, 0) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("GenericWhiteBox")) .BorderBackgroundColor(FLinearColor(FColor(48, 48, 48))) .Visibility(this, &SDisplayClusterConfiguratorViewOutputMapping::GetRulerVisibility) ] // Top Ruler + SGridPanel::Slot(1, 0) [ SAssignNew(TopRuler, SDisplayClusterConfiguratorRuler) .Orientation(Orient_Horizontal) .Visibility(this, &SDisplayClusterConfiguratorViewOutputMapping::GetRulerVisibility) ] // Side Ruler + SGridPanel::Slot(0, 1) [ SAssignNew(SideRuler, SDisplayClusterConfiguratorRuler) .Orientation(Orient_Vertical) .Visibility(this, &SDisplayClusterConfiguratorViewOutputMapping::GetRulerVisibility) ] // Graph area + SGridPanel::Slot(1, 1) [ SNew(SOverlay) .Visibility(EVisibility::Visible) .Clipping(EWidgetClipping::ClipToBoundsAlways) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(PreviewSurface, SDPIScaler) .DPIScale(1.f) [ InGraphEditor ] ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateOverlayUI() ] ] ], InToolkit)
104 Объявляет — FVector2f GraphEditorLocation = FVector2f::ZeroVector;
105 Объявляет — float GraphEditorZoomAmount = 0;
106 Вызывает InGraphEditor->GetViewLocation(GraphEditorLocation, GraphEditorZoomAmount)
107 Вызывает InGraphEditor->SetViewLocation(GraphEditorLocation, 0.3f)
```

<a id="sym-806290"></a>

## SDisplayClusterConfiguratorViewOutputMapping::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 110 · function

```
void SDisplayClusterConfiguratorViewOutputMapping::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 110–145

```
112 Объявляет — TSharedPtr<SDisplayClusterConfiguratorGraphEditor> GraphEditor = GraphEditorPtr.Pin();
113 Вызывает check(GraphEditor.IsValid())
115 Объявляет — FVector2f GraphEditorLocation = FVector2f::ZeroVector;
116 Объявляет — float GraphEditorZoomAmount = 0;
117 Вызывает GraphEditor->GetViewLocation(GraphEditorLocation, GraphEditorZoomAmount)
119 Объявляет — const float ViewScale = GetViewScale();
120 Объявляет — const float DPIScale = GetDPIScale();
121 Объявляет — const float RulerScale = ViewScale * GraphEditorZoomAmount;
124 Объявляет — FGeometry RootGeometry = PreviewSurface->GetCachedGeometry();
125 Объявляет — FVector2f AbsoluteOrigin = MakeGeometryWindowLocal(RootGeometry).LocalToAbsolute(FVector2f::ZeroVector);
126 Объявляет — FVector2f AbsoluteOriginWithOffset = AbsoluteOrigin - GraphEditorLocation * GraphEditorZoomAmount * DPIScale;
128 Вызывает TopRuler->SetRuling(FDeprecateSlateVector2D(AbsoluteOriginWithOffset), 1.f / RulerScale)
129 Вызывает SideRuler->SetRuling(FDeprecateSlateVector2D(AbsoluteOriginWithOffset), 1.f / RulerScale)
131 Если (IsHovered())
134   Объявляет — FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
135   Записывает в CursorPos значение MakeGeometryWindowLocal(RootGeometry).LocalToAbsolute(RootGeometry.AbsoluteToLocal(CursorPos))
137   Вызывает TopRuler->SetCursor(CursorPos)
138   Вызывает SideRuler->SetCursor(CursorPos)
140 Иначе
142   Вызывает TopRuler->SetCursor(TOptional<FVector2D>())
143   Вызывает SideRuler->SetCursor(TOptional<FVector2D>())
```

<a id="sym-806291"></a>

## SDisplayClusterConfiguratorViewOutputMapping::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 147 · function

```
FReply SDisplayClusterConfiguratorViewOutputMapping::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 147–154

```
149 Если (CommandList->ProcessCommandBindings(InKeyEvent))
151   Возвращает FReply::Handled()
153 Возвращает FReply::Unhandled()
```

<a id="sym-806292"></a>

## SDisplayClusterConfiguratorViewOutputMapping::MakeGeometryWindowLocal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 156 · function

```
FGeometry SDisplayClusterConfiguratorViewOutputMapping::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

AST · строки 156–169

```
158 Объявляет — FGeometry NewGeometry = WidgetGeometry;
160 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
161 Если (WidgetWindow.IsValid())
163   Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
165   Вызывает NewGeometry.AppendTransform(FSlateLayoutTransform(Inverse(CurrentWindowRef->GetPositionInScreen())))
168 Возвращает NewGeometry
```

<a id="sym-806293"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetRulerVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 171 · function

```
EVisibility SDisplayClusterConfiguratorViewOutputMapping::GetRulerVisibility() const
```

AST · строки 171–182

```
173 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
174 Вызывает check(ViewOutputMapping.IsValid())
176 Если (ViewOutputMapping->GetOutputMappingSettings().bShowRuler)
178   Возвращает EVisibility::Visible
181 Возвращает EVisibility::Hidden
```

<a id="sym-806294"></a>

## SDisplayClusterConfiguratorViewOutputMapping::CreateOverlayUI

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 184 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorViewOutputMapping::CreateOverlayUI()
```

AST · строки 184–241

```
186 Возвращает SNew(SOverlay) // Top bar with buttons for changing the designer + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(SDisplayClusterConfiguratorOutputMappingToolbar, ViewOutputMappingPtr) .CommandList(CommandList) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) .Size(FVector2D(1, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 3, 15, 3) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionText) .ColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 0.25f)) .Visibility(this, &SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionTextVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 3, 0, 3) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDisplayClusterConfiguratorViewOutputMapping::GetViewScaleText) .ColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 0.25f)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(100, 1)) ] ]
```

<a id="sym-806295"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 242 · function

```
FText SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionText() const
```

AST · строки 242–262

```
244 Объявляет — TSharedPtr<SDisplayClusterConfiguratorGraphEditor> GraphEditor = GraphEditorPtr.Pin();
245 Вызывает check(GraphEditor.IsValid())
247 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
248 Вызывает check(ViewOutputMapping != nullptr)
250 Объявляет — const float ViewScale = ViewOutputMapping->GetOutputMappingSettings().ViewScale;
252 Объявляет — FGeometry RootGeometry = PreviewSurface->GetCachedGeometry();
253 Объявляет — const FVector2f CursorPos = RootGeometry.AbsoluteToLocal(FSlateApplication::Get().GetCursorPos());
255 Объявляет — FVector2f GraphEditorLocation = FVector2f::ZeroVector;
256 Объявляет — float GraphEditorZoomAmount = 0;
257 Вызывает GraphEditor->GetViewLocation(GraphEditorLocation, GraphEditorZoomAmount)
259 Объявляет — FVector2f GraphPosition = ((CursorPos / GraphEditorZoomAmount) + GraphEditorLocation) / ViewScale;
261 Возвращает FText::Format(LOCTEXT("CursorPositionFormat", "{0} x {1}"), FText::AsNumber(FMath::RoundToInt(GraphPosition.X)), FText::AsNumber(FMath::RoundToInt(GraphPosition.Y)))
```

<a id="sym-806296"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionTextVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 264 · function

```
EVisibility SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionTextVisibility() const
```

AST · строки 264–267

```
266 Возвращает IsHovered() ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-806297"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetViewScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 269 · function

```
float SDisplayClusterConfiguratorViewOutputMapping::GetViewScale() const
```

AST · строки 269–275

```
271 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
272 Вызывает check(ViewOutputMapping != nullptr)
274 Возвращает ViewOutputMapping->GetOutputMappingSettings().ViewScale
```

<a id="sym-806298"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetViewScaleText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 277 · function

```
FText SDisplayClusterConfiguratorViewOutputMapping::GetViewScaleText() const
```

AST · строки 277–285

```
279 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
280 Вызывает check(ViewOutputMapping != nullptr)
282 Объявляет — const float ViewScale = ViewOutputMapping->GetOutputMappingSettings().ViewScale;
284 Возвращает FText::Format(LOCTEXT("ViewScaleFormat", "View Scale x{0}"), FText::AsNumber(ViewScale))
```

<a id="sym-806299"></a>

## SDisplayClusterConfiguratorViewOutputMapping::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 287 · function

```
void SDisplayClusterConfiguratorViewOutputMapping::BindCommands()
```

AST · строки 287–290

```
289 Записывает в CommandList значение MakeShareable(new FUICommandList)
```

<a id="sym-806300"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetDPIScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.cpp, строка 292 · function

```
float SDisplayClusterConfiguratorViewOutputMapping::GetDPIScale() const
```

AST · строки 292–302

```
294 Объявляет — float DPIScale = 1.0f;
295 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
296 Если (WidgetWindow.IsValid())
298   Записывает в DPIScale значение WidgetWindow->GetNativeWindow()->GetDPIScaleFactor()
301 Возвращает DPIScale
```

<a id="sym-806301"></a>

## SDisplayClusterConfiguratorViewOutputMapping::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 23 · function

```
SDisplayClusterConfiguratorViewOutputMapping::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorViewOutputMapping)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-806302"></a>

## SDisplayClusterConfiguratorViewOutputMapping::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 29 · prototype

```
void SDisplayClusterConfiguratorViewOutputMapping::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,const TSharedRef<SDisplayClusterConfiguratorGraphEditor> & InGraphEditor,const TSharedRef<FDisplayClusterConfiguratorViewOutputMapping> InViewOutputMapping)
```

[Разбор связанной реализации](symbols-0807.md#sym-806289)

<a id="sym-806303"></a>

## SDisplayClusterConfiguratorViewOutputMapping::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 36 · prototype

```
void SDisplayClusterConfiguratorViewOutputMapping::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0807.md#sym-806290)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-806304"></a>

## SDisplayClusterConfiguratorViewOutputMapping::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 37 · prototype

```
FReply SDisplayClusterConfiguratorViewOutputMapping::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806291)

<a id="sym-806305"></a>

## SDisplayClusterConfiguratorViewOutputMapping::MakeGeometryWindowLocal

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 41 · prototype

```
FGeometry SDisplayClusterConfiguratorViewOutputMapping::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806292)

<a id="sym-806306"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetRulerVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 43 · prototype

```
EVisibility SDisplayClusterConfiguratorViewOutputMapping::GetRulerVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806293)

<a id="sym-806307"></a>

## SDisplayClusterConfiguratorViewOutputMapping::CreateOverlayUI

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 46 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorViewOutputMapping::CreateOverlayUI()
```

[Разбор связанной реализации](symbols-0807.md#sym-806294)

Комментарий исходника

```
Creates graph controls
```

<a id="sym-806308"></a>

## SDisplayClusterConfiguratorViewOutputMapping::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 48 · prototype

```
void SDisplayClusterConfiguratorViewOutputMapping::BindCommands()
```

[Разбор связанной реализации](symbols-0807.md#sym-806299)

<a id="sym-806309"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 50 · prototype

```
FText SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806295)

<a id="sym-806310"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionTextVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 52 · prototype

```
EVisibility SDisplayClusterConfiguratorViewOutputMapping::GetCursorPositionTextVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806296)

<a id="sym-806311"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetViewScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 54 · prototype

```
float SDisplayClusterConfiguratorViewOutputMapping::GetViewScale() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806297)

<a id="sym-806312"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetViewScaleText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 55 · prototype

```
FText SDisplayClusterConfiguratorViewOutputMapping::GetViewScaleText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806298)

<a id="sym-806313"></a>

## SDisplayClusterConfiguratorViewOutputMapping::GetDPIScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/SDisplayClusterConfiguratorViewOutputMapping.h, строка 57 · prototype

```
float SDisplayClusterConfiguratorViewOutputMapping::GetDPIScale() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806300)

<a id="sym-806314"></a>

## SDisplayClusterConfiguratorExternalImage::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.cpp, строка 19 · function

```
void SDisplayClusterConfiguratorExternalImage::Construct(const FArguments & InArgs)
```

AST · строки 19–57

```
21 Записывает в ImagePath значение InArgs._ImagePath
22 Записывает в MaxImageSize значение InArgs._MaxImageSize
23 Записывает в MinImageSize значение InArgs._MinImageSize
25 Вызывает LoadImage()
27 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(InArgs._ShowShadow ? FAppStyle::Get().GetBrush("ExternalImagePicker.ThumbnailShadow") : FAppStyle::Get().GetBrush("NoBorder")) .Padding(4.0f) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ExternalImagePicker.BlankImage")) .Padding(0.0f) .Content() [ SNew(SBox) .WidthOverride(this, &SDisplayClusterConfiguratorExternalImage::GetImageWidth) .HeightOverride(this, &SDisplayClusterConfiguratorExternalImage::GetImageHeight) [ SNew(SEnableBox) [ SNew(SImage) .Image(this, &SDisplayClusterConfiguratorExternalImage::GetImageBrush) ] ] ] ] ] ]
```

<a id="sym-806315"></a>

## SDisplayClusterConfiguratorExternalImage::SetImagePath

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.cpp, строка 59 · function

```
void SDisplayClusterConfiguratorExternalImage::SetImagePath(const FString & NewImagePath)
```

AST · строки 59–66

```
61 Если (ImagePath != NewImagePath)
63   Записывает в ImagePath значение NewImagePath
64   Вызывает LoadImage()
```

<a id="sym-806316"></a>

## SDisplayClusterConfiguratorExternalImage::LoadImage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.cpp, строка 68 · function

```
void SDisplayClusterConfiguratorExternalImage::LoadImage()
```

AST · строки 68–105

```
70 Если (ImageBrush.IsValid())
72   Вызывает FSlateApplication::Get().GetRenderer()->ReleaseDynamicResource(*ImageBrush.Get())
73   Вызывает ImageBrush.Reset()
76 Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*ImagePath))
78   Завершает вызов без значения
81 Объявляет — TArray64<uint8> RawFileData;
82 Если (FFileHelper::LoadFileToArray(RawFileData, *ImagePath))
84   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
85   Объявляет — EImageFormat Format = ImageWrapperModule.DetectImageFormat(RawFileData.GetData(), RawFileData.Num());
87   Если (Format == EImageFormat::Invalid)
89     Завершает вызов без значения
92   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(Format);
93   Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()))
95     Объявляет — TArray<uint8> RawData;
96     Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, RawData))
98       Если (FSlateApplication::Get().GetRenderer()->GenerateDynamicImageResource(*ImagePath, ImageWrapper->GetWidth(), ImageWrapper->GetHeight(), RawData))
100         Записывает в ImageBrush значение MakeShareable(new FSlateDynamicImageBrush(*ImagePath, FVector2D(ImageWrapper->GetWidth(), ImageWrapper->GetHeight())))
```

<a id="sym-806317"></a>

## SDisplayClusterConfiguratorExternalImage::GetConstrainedImageSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.cpp, строка 107 · function

```
FVector2D SDisplayClusterConfiguratorExternalImage::GetConstrainedImageSize() const
```

AST · строки 107–121

```
109 Объявляет — const FVector2D Size = GetImageBrush()->ImageSize;
111 Объявляет — FVector2D MinSize = MinImageSize.Get(FVector2D(64.0f));
112 Объявляет — FVector2D MaxSize = MaxImageSize.Get(FVector2D(128.0f));
115 Объявляет — const FVector2D ValidSize(FMath::Max(Size.X, MinSize.X), FMath::Max(Size.Y, MinSize.Y));
118 Объявляет — const float ImageAspect = ValidSize.X / ValidSize.Y;
119 Объявляет — const FVector2D ConstrainedSize(FMath::Min(ValidSize.X, MaxSize.X), FMath::Min(ValidSize.Y, MaxSize.Y));
120 Возвращает FVector2D(FMath::Min(ConstrainedSize.X, ConstrainedSize.Y * ImageAspect), FMath::Min(ConstrainedSize.Y, ConstrainedSize.X / ImageAspect))
```

<a id="sym-806318"></a>

## SDisplayClusterConfiguratorExternalImage::GetImageBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.cpp, строка 123 · function

```
const FSlateBrush * SDisplayClusterConfiguratorExternalImage::GetImageBrush() const
```

AST · строки 123–126

```
125 Возвращает ImageBrush.IsValid() ? ImageBrush.Get() : FAppStyle::Get().GetBrush("ExternalImagePicker.BlankImage")
```

<a id="sym-806319"></a>

## SDisplayClusterConfiguratorExternalImage::GetImageWidth

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.cpp, строка 128 · function

```
FOptionalSize SDisplayClusterConfiguratorExternalImage::GetImageWidth() const
```

AST · строки 128–131

```
130 Возвращает GetConstrainedImageSize().X
```

<a id="sym-806320"></a>

## SDisplayClusterConfiguratorExternalImage::GetImageHeight

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.cpp, строка 133 · function

```
FOptionalSize SDisplayClusterConfiguratorExternalImage::GetImageHeight() const
```

AST · строки 133–136

```
135 Возвращает GetConstrainedImageSize().Y
```

<a id="sym-806321"></a>

## SDisplayClusterConfiguratorExternalImage::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 15 · function

```
SDisplayClusterConfiguratorExternalImage::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorExternalImage)
```

AST · строки 15–19

```
16 Инициализирует — : _MaxImageSize(FVector2D(128.0f)) , _MinImageSize(FVector2D(64.0f)) , _ShowShadow(true)
19 Пустое тело функции.
```

<a id="sym-806322"></a>

## SDisplayClusterConfiguratorExternalImage::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 20 · prototype

```
SDisplayClusterConfiguratorExternalImage::SLATE_ARGUMENT(FString,ImagePath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-806323"></a>

## SDisplayClusterConfiguratorExternalImage::GetImagePath

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 28 · function

```
const FString & SDisplayClusterConfiguratorExternalImage::GetImagePath() const
```

Границы Ctags · строки 28–28

```
28 Возвращает ImagePath
```

<a id="sym-806324"></a>

## SDisplayClusterConfiguratorExternalImage::SetImagePath

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 29 · prototype

```
void SDisplayClusterConfiguratorExternalImage::SetImagePath(const FString & NewImagePath)
```

[Разбор связанной реализации](symbols-0807.md#sym-806315)

<a id="sym-806325"></a>

## SDisplayClusterConfiguratorExternalImage::LoadImage

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 32 · prototype

```
void SDisplayClusterConfiguratorExternalImage::LoadImage()
```

[Разбор связанной реализации](symbols-0807.md#sym-806316)

<a id="sym-806326"></a>

## SDisplayClusterConfiguratorExternalImage::GetConstrainedImageSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 34 · prototype

```
FVector2D SDisplayClusterConfiguratorExternalImage::GetConstrainedImageSize() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806317)

<a id="sym-806327"></a>

## SDisplayClusterConfiguratorExternalImage::GetImageBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 36 · prototype

```
const FSlateBrush * SDisplayClusterConfiguratorExternalImage::GetImageBrush() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806318)

<a id="sym-806328"></a>

## SDisplayClusterConfiguratorExternalImage::GetImageWidth

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 37 · prototype

```
FOptionalSize SDisplayClusterConfiguratorExternalImage::GetImageWidth() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806319)

<a id="sym-806329"></a>

## SDisplayClusterConfiguratorExternalImage::GetImageHeight

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImage.h, строка 38 · prototype

```
FOptionalSize SDisplayClusterConfiguratorExternalImage::GetImageHeight() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806320)

<a id="sym-806330"></a>

## SDisplayClusterConfiguratorExternalImagePicker::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.cpp, строка 18 · function

```
void SDisplayClusterConfiguratorExternalImagePicker::Construct(const FArguments & InArgs)
```

AST · строки 18–75

```
20 Записывает в Extensions значение InArgs._Extensions
21 Записывает в OnImagePathPicked значение InArgs._OnImagePathPicked
23 Объявляет — FString ImageExtension = FPaths::GetExtension(InArgs._ImagePath);
24 Если (!ImageExtension.IsEmpty() && !Extensions.Contains(ImageExtension))
26   Вызывает Extensions.Add(ImageExtension)
29 Если (!Extensions.Num())
31   Вызывает Extensions.Add("png")
34 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(ExternalImage, SDisplayClusterConfiguratorExternalImage) .ImagePath(InArgs._ImagePath) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer") ) .OnClicked(FOnClicked::CreateSP(this, &SDisplayClusterConfiguratorExternalImagePicker::OpenFileDialog)) .ContentPadding(2.0f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ExternalImagePicker.PickImageButton")) .ColorAndOpacity( FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) .VAlign(VAlign_Center) [ SNew(SResetToDefaultMenu) .OnResetToDefault(FSimpleDelegate::CreateSP(this, &SDisplayClusterConfiguratorExternalImagePicker::ResetToDefault)) .DiffersFromDefault(this, &SDisplayClusterConfiguratorExternalImagePicker::DiffersFromDefault) ] ]
```

<a id="sym-806331"></a>

## SDisplayClusterConfiguratorExternalImagePicker::OpenFileDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.cpp, строка 77 · function

```
FReply SDisplayClusterConfiguratorExternalImagePicker::OpenFileDialog()
```

AST · строки 77–117

```
79 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
80 Если (DesktopPlatform)
82   Объявляет — FText Title;
83   Объявляет — FString TitleExtensions;
84   Объявляет — FString AssociatedExtensions;
85   Если (Extensions.Num() > 1)
87     Записывает в Title значение LOCTEXT("Image", "Image")
88     Записывает в TitleExtensions значение TEXT("*.") + FString::Join(Extensions, TEXT(", *."))
89     Записывает в AssociatedExtensions значение TitleExtensions.Replace(TEXT(", "), TEXT(";"))
91   Иначе
93     Записывает в Title значение FText::FromString(Extensions[0])
94     Записывает в TitleExtensions значение TEXT("*.") + Extensions[0]
95     Записывает в AssociatedExtensions значение TitleExtensions
98   Объявляет — TArray<FString> OutFiles;
99   Объявляет — const FString Filter = FString::Printf(TEXT("%s files (%s)|%s"), *Title.ToString(), *TitleExtensions, *AssociatedExtensions);
100   Объявляет — const FString DefaultPath = FPaths::GetPath(FPaths::GetProjectFilePath());
102   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
103   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
105   Если (DesktopPlatform->OpenFileDialog(ParentWindowHandle, FText::Format(LOCTEXT("ImagePickerDialogTitle", "Choose a {0} file"), Title).ToString(), DefaultPath, TEXT(""), Filter, EFileDialogFlags::None, OutFiles))
107     Вызывает check(OutFiles.Num() == 1)
109     Объявляет — FString SelectedImagePath = FPaths::ConvertRelativePathToFull(OutFiles[0]);
111     Вызывает OnImagePathPicked.ExecuteIfBound(SelectedImagePath)
112     Вызывает ExternalImage->SetImagePath(SelectedImagePath)
116 Возвращает FReply::Handled()
```

<a id="sym-806332"></a>

## SDisplayClusterConfiguratorExternalImagePicker::ResetToDefault

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.cpp, строка 119 · function

```
void SDisplayClusterConfiguratorExternalImagePicker::ResetToDefault()
```

AST · строки 119–123

```
121 Вызывает OnImagePathPicked.ExecuteIfBound(TEXT(""))
122 Вызывает ExternalImage->SetImagePath(TEXT(""))
```

<a id="sym-806333"></a>

## SDisplayClusterConfiguratorExternalImagePicker::DiffersFromDefault

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.cpp, строка 125 · function

```
bool SDisplayClusterConfiguratorExternalImagePicker::DiffersFromDefault() const
```

AST · строки 125–129

```
127 Объявляет — const FString& CurrentImagePath = ExternalImage->GetImagePath();
128 Возвращает !CurrentImagePath.IsEmpty()
```

<a id="sym-806334"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FOnImagePathPicked,const FString &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImagePathPicked,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-806335"></a>

## SDisplayClusterConfiguratorExternalImagePicker::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.h, строка 17 · function

```
SDisplayClusterConfiguratorExternalImagePicker::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorExternalImagePicker)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-806336"></a>

## SDisplayClusterConfiguratorExternalImagePicker::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.h, строка 18 · prototype

```
SDisplayClusterConfiguratorExternalImagePicker::SLATE_ARGUMENT(FString,ImagePath)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-806337"></a>

## SDisplayClusterConfiguratorExternalImagePicker::OpenFileDialog

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.h, строка 26 · prototype

```
FReply SDisplayClusterConfiguratorExternalImagePicker::OpenFileDialog()
```

[Разбор связанной реализации](symbols-0807.md#sym-806331)

<a id="sym-806338"></a>

## SDisplayClusterConfiguratorExternalImagePicker::ResetToDefault

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.h, строка 27 · prototype

```
void SDisplayClusterConfiguratorExternalImagePicker::ResetToDefault()
```

[Разбор связанной реализации](symbols-0807.md#sym-806332)

<a id="sym-806339"></a>

## SDisplayClusterConfiguratorExternalImagePicker::DiffersFromDefault

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorExternalImagePicker.h, строка 28 · prototype

```
bool SDisplayClusterConfiguratorExternalImagePicker::DiffersFromDefault() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806333)

<a id="sym-806340"></a>

## SDisplayClusterConfiguratorLayeringBox::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorLayeringBox.cpp, строка 7 · function

```
void SDisplayClusterConfiguratorLayeringBox::Construct(const FArguments & InArgs)
```

AST · строки 7–14

```
9 Записывает в LayerOffset значение InArgs._LayerOffset
10 Записывает в ShadowBrush значение InArgs._ShadowBrush
11 Записывает в ShadowSize значение InArgs._ShadowSize
13 Вызывает SBox::Construct(SBox::FArguments().Content()[InArgs._Content.Widget])
```

<a id="sym-806341"></a>

## SDisplayClusterConfiguratorLayeringBox::OnPaint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorLayeringBox.cpp, строка 16 · function

```
int32 SDisplayClusterConfiguratorLayeringBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 16–31

```
18 Объявляет — int32 ContentLayerId = LayerId + LayerOffset.Get(0);
20 Объявляет — const FSlateBrush* ShadowResource = ShadowBrush.Get();
21 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ContentLayerId, AllottedGeometry.ToInflatedPaintGeometry(ShadowSize), ShadowResource, ESlateDrawEffect::None, FLinearColor(1.0f, 1.0f, 1.0f, 1.0f) )
30 Возвращает SBox::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, ContentLayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-806342"></a>

## SDisplayClusterConfiguratorLayeringBox::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorLayeringBox.h, строка 18 · function

```
SDisplayClusterConfiguratorLayeringBox::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorLayeringBox)
```

AST · строки 18–22

```
19 Инициализирует — : _LayerOffset(0) , _ShadowBrush(FAppStyle::GetNoBrush()) , _ShadowSize(FVector2D(12.0f))
22 Пустое тело функции.
```

<a id="sym-806343"></a>

## SDisplayClusterConfiguratorLayeringBox::SLATE_DEFAULT_SLOT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorLayeringBox.h, строка 23 · prototype

```
SDisplayClusterConfiguratorLayeringBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-806344"></a>

## SDisplayClusterConfiguratorLayeringBox::OnPaint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorLayeringBox.h, строка 32 · prototype

```
int32 SDisplayClusterConfiguratorLayeringBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806341)

<a id="sym-806345"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 21 · function

```
void SDisplayClusterConfiguratorOutputMappingToolbar::Construct(const FArguments & InArgs,const TWeakPtr<FDisplayClusterConfiguratorViewOutputMapping> & InViewOutputMapping)
```

AST · строки 21–33

```
23 Записывает в ViewOutputMappingPtr значение InViewOutputMapping
25 Записывает в CommandList значение InArgs._CommandList
27 Операция — ChildSlot [ MakeToolBar(InArgs._Extenders) ]
32 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-806346"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeToolBar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 35 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeToolBar(const TSharedPtr<FExtender> InExtenders)
```

AST · строки 35–120

```
37 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None, InExtenders);
39 Объявляет — FName ToolBarStyle = "EditorViewportToolBar";
40 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), ToolBarStyle)
41 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
43 Вызывает ToolbarBuilder.BeginSection("Advanced")
45 Вызывает ToolbarBuilder.AddWidget( SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Image("EditorViewportToolBar.OptionsDropdown") .OnGetMenuContent(this, &SDisplayClusterConfiguratorOutputMappingToolbar::MakeAdvancedMenu) )
53 Вызывает ToolbarBuilder.EndSection()
55 Вызывает ToolbarBuilder.BeginSection("ClusterItems")
57 Вызывает ToolbarBuilder.AddWidget( SNew(SViewportToolBarIconMenu) .Cursor(EMouseCursor::Default) .Style(ToolBarStyle) .OnGetMenuContent(this, &SDisplayClusterConfiguratorOutputMappingToolbar::MakeWindowDisplayMenu) .Label(this, &SDisplayClusterConfiguratorOutputMappingToolbar::GetWindowDisplayText) .ToolTipText(LOCTEXT("WindowDisplayMenu_ToolTip", "Cluster Node Display")) .Icon(FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.OutputMapping.WindowDisplay")) .ParentToolBar(SharedThis(this)) )
68 Вызывает ToolbarBuilder.AddToolBarButton(FDisplayClusterConfiguratorOutputMappingCommands::Get().ToggleOutsideViewports)
70 Вызывает ToolbarBuilder.EndSection()
72 Вызывает ToolbarBuilder.BeginSection("View")
74 Вызывает ToolbarBuilder.AddToolBarButton(FDisplayClusterConfiguratorOutputMappingCommands::Get().ZoomToFit)
76 Вызывает ToolbarBuilder.AddWidget( SNew(SViewportToolBarIconMenu) .Cursor(EMouseCursor::Default) .Style(ToolBarStyle) .OnGetMenuContent(this, &SDisplayClusterConfiguratorOutputMappingToolbar::MakeViewScaleMenu) .ToolTipText(LOCTEXT("ViewOptionsMenu_ToolTip", "View Scale")) .Icon(FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.OutputMapping.ViewScale")) .Label(this, &SDisplayClusterConfiguratorOutputMappingToolbar::GetViewScaleText) .ParentToolBar(SharedThis(this)) )
87 Вызывает ToolbarBuilder.EndSection()
89 Вызывает ToolbarBuilder.BeginSection("Transform")
91 Вызывает ToolbarBuilder.AddWidget( SNew(SViewportToolBarIconMenu) .Cursor(EMouseCursor::Default) .Style(ToolBarStyle) .OnGetMenuContent(this, &SDisplayClusterConfiguratorOutputMappingToolbar::MakeTransformMenu) .ToolTipText(LOCTEXT("TransformMenu_ToolTip", "Transform Operations")) .Icon(FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.OutputMapping.Transform")) .Label(LOCTEXT("TransformSettings_Label", "Transform")) .ParentToolBar(SharedThis(this)) )
102 Вызывает ToolbarBuilder.EndSection()
104 Вызывает ToolbarBuilder.BeginSection("Snapping")
106 Вызывает ToolbarBuilder.AddWidget( SNew(SViewportToolBarIconMenu) .Cursor(EMouseCursor::Default) .Style(ToolBarStyle) .OnGetMenuContent(this, &SDisplayClusterConfiguratorOutputMappingToolbar::MakeSnappingMenu) .ToolTipText(LOCTEXT("SnappingMenu_ToolTip", "Node Overlap and Snapping")) .Icon(FSlateIcon(FDisplayClusterConfiguratorStyle::Get().GetStyleSetName(), "DisplayClusterConfigurator.OutputMapping.Snapping")) .Label(LOCTEXT("AlignmentSettings_Label", "Overlap & Snapping")) .ParentToolBar(SharedThis(this)) )
117 Вызывает ToolbarBuilder.EndSection()
119 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-806347"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeWindowDisplayMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 122 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeWindowDisplayMenu()
```

AST · строки 122–136

```
124 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
125 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
127 Вызывает MenuBuilder.BeginSection(TEXT("WindowDisplaySection"))
129 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ShowWindowInfo)
130 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ShowWindowCorner)
131 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ShowWindowNone)
133 Вызывает MenuBuilder.EndSection()
135 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806348"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetWindowDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 138 · function

```
FText SDisplayClusterConfiguratorOutputMappingToolbar::GetWindowDisplayText() const
```

AST · строки 138–157

```
140 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
141 Вызывает check(ViewOutputMapping != nullptr)
143 Объявляет — FOutputMappingSettings& OutputMappingSettings = ViewOutputMapping->GetOutputMappingSettings();
145 Если (OutputMappingSettings.bShowWindowInfo)
147   Возвращает LOCTEXT("WindowDisplay_Info", "Info Bar")
149 Иначе
149   Если (OutputMappingSettings.bShowWindowCornerImage)
151     Возвращает LOCTEXT("WindowDisplay_Corner", "Corner")
153   Иначе
155     Возвращает LOCTEXT("WindowDisplay_None", "None")
```

<a id="sym-806349"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeTransformMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 159 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeTransformMenu()
```

AST · строки 159–178

```
161 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
162 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
164 Вызывает MenuBuilder.BeginSection(TEXT("CommonTransformSection"))
166 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport90CCW)
167 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport90CW)
168 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().RotateViewport180)
169 Вызывает MenuBuilder.AddSeparator()
170 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().FlipViewportHorizontal)
171 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().FlipViewportVertical)
172 Вызывает MenuBuilder.AddSeparator()
173 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ResetViewportTransform)
175 Вызывает MenuBuilder.EndSection()
177 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806350"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeSnappingMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 180 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeSnappingMenu()
```

AST · строки 180–257

```
182 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
183 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
185 Вызывает MenuBuilder.BeginSection(TEXT("OverlapBoundsSection"), LOCTEXT("OverlapBoundsSectionLabel", "Overlap & Bounds"))
187 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ToggleClusterItemOverlap)
188 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ToggleLockClusterNodesInHosts)
190 Вызывает MenuBuilder.EndSection()
192 Вызывает MenuBuilder.BeginSection(TEXT("SnappingSection"), LOCTEXT("SnappingSectionLabel", "Snapping (To Activate, hold SHIFT)"))
194 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ToggleAdjacentEdgeSnapping)
196 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SNumericEntryBox<int>) .Value(this, &SDisplayClusterConfiguratorOutputMappingToolbar::GetAdjacentEdgePadding) .OnValueChanged(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetAdjacentEdgePadding) .IsEnabled(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsAdjacentEdgeSnappingEnabled) .MinValue(0) .MaxValue(INT_MAX) .MaxSliderValue(100) .AllowSpin(true) ] ] ], LOCTEXT("AlignmentSettings_AdjacentEdgePadding", "Adjacent Edge Padding") )
224 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ToggleSameEdgeSnapping)
228 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SNumericEntryBox<int>) .Value(this, &SDisplayClusterConfiguratorOutputMappingToolbar::GetSnapProximity) .OnValueChanged(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetSnapProximity) .IsEnabled(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsSnappingEnabled) .MinValue(0) .MaxValue(INT_MAX) .MaxSliderValue(100) .AllowSpin(true) ] ] ], LOCTEXT("AlignmentSettings_SnapProximity", "Snap Proximity") )
254 Вызывает MenuBuilder.EndSection()
256 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806351"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::IsSnappingEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 259 · function

```
bool SDisplayClusterConfiguratorOutputMappingToolbar::IsSnappingEnabled() const
```

AST · строки 259–265

```
261 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
262 Вызывает check(ViewOutputMapping != nullptr)
264 Возвращает ViewOutputMapping->GetNodeAlignmentSettings().bSnapAdjacentEdges || ViewOutputMapping->GetNodeAlignmentSettings().bSnapSameEdges
```

<a id="sym-806352"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::IsAdjacentEdgeSnappingEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 267 · function

```
bool SDisplayClusterConfiguratorOutputMappingToolbar::IsAdjacentEdgeSnappingEnabled() const
```

AST · строки 267–273

```
269 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
270 Вызывает check(ViewOutputMapping != nullptr)
272 Возвращает ViewOutputMapping->GetNodeAlignmentSettings().bSnapAdjacentEdges
```

<a id="sym-806353"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetAdjacentEdgePadding

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 275 · function

```
TOptional<int> SDisplayClusterConfiguratorOutputMappingToolbar::GetAdjacentEdgePadding() const
```

AST · строки 275–281

```
277 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
278 Вызывает check(ViewOutputMapping != nullptr)
280 Возвращает ViewOutputMapping->GetNodeAlignmentSettings().AdjacentEdgesSnapPadding
```

<a id="sym-806354"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetAdjacentEdgePadding

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 283 · function

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetAdjacentEdgePadding(int NewPadding)
```

AST · строки 283–289

```
285 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
286 Вызывает check(ViewOutputMapping != nullptr)
288 Записывает в ViewOutputMapping->GetNodeAlignmentSettings().AdjacentEdgesSnapPadding значение NewPadding
```

<a id="sym-806355"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetSnapProximity

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 291 · function

```
TOptional<int> SDisplayClusterConfiguratorOutputMappingToolbar::GetSnapProximity() const
```

AST · строки 291–297

```
293 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
294 Вызывает check(ViewOutputMapping != nullptr)
296 Возвращает ViewOutputMapping->GetNodeAlignmentSettings().SnapProximity
```

<a id="sym-806356"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetSnapProximity

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 299 · function

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetSnapProximity(int NewSnapProximity)
```

AST · строки 299–305

```
301 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
302 Вызывает check(ViewOutputMapping != nullptr)
304 Записывает в ViewOutputMapping->GetNodeAlignmentSettings().SnapProximity значение NewSnapProximity
```

<a id="sym-806357"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeAdvancedMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 307 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeAdvancedMenu()
```

AST · строки 307–331

```
309 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
310 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
312 Вызывает MenuBuilder.BeginSection(TEXT("General"), LOCTEXT("GeneralSectionLabel", "General"))
314 Вызывает MenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorOutputMappingCommands::Get().ToggleTintViewports)
316 Вызывает MenuBuilder.EndSection()
318 Вызывает MenuBuilder.BeginSection(TEXT("Hosts"), LOCTEXT("HostsSectionLabel", "Hosts"))
320 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("HostArrangementSubMenuLabel", "Host Arrangement"), LOCTEXT("HostArrangementSubMenuToolTip", "Indicates how hosts are arranged on the graph editor"), FNewMenuDelegate::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::MakeHostArrangementTypeSubMenu) )
328 Вызывает MenuBuilder.EndSection()
330 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806358"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeHostArrangementTypeSubMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 333 · function

```
void SDisplayClusterConfiguratorOutputMappingToolbar::MakeHostArrangementTypeSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 333–447

```
335 Вызывает MenuBuilder.BeginSection(TEXT("HostArrangementType"))
337 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HostArrangementHorizontalLabel", "Horizontal"), LOCTEXT("HostArrangementHorizontalToolTip", "Arranges hosts horizontally on the graph editor"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetHostArrangementType, EHostArrangementType::Horizontal), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked, EHostArrangementType::Horizontal) ), NAME_None, EUserInterfaceActionType::RadioButton )
350 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HostArrangementVerticalLabel", "Vertical"), LOCTEXT("HostArrangementVerticalToolTip", "Arranges hosts vertically on the graph editor"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetHostArrangementType, EHostArrangementType::Vertical), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked, EHostArrangementType::Vertical) ), NAME_None, EUserInterfaceActionType::RadioButton )
363 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HostArrangementWrapLabel", "Wrap"), LOCTEXT("HostArrangementWrapToolTip", "Arranges hosts horizontally on the graph editor until the threshold is reached, then wraps them"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetHostArrangementType, EHostArrangementType::Wrap), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked, EHostArrangementType::Wrap) ), NAME_None, EUserInterfaceActionType::RadioButton )
376 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HostArrangementGridLabel", "Grid"), LOCTEXT("HostArrangementGridToolTip", "Arranges hosts in a grid on the graph editor"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetHostArrangementType, EHostArrangementType::Grid), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked, EHostArrangementType::Grid) ), NAME_None, EUserInterfaceActionType::RadioButton )
389 Вызывает MenuBuilder.EndSection()
391 Вызывает MenuBuilder.BeginSection(TEXT("HostArrangementSettings"))
393 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SNumericEntryBox<int>) .Value(this, &SDisplayClusterConfiguratorOutputMappingToolbar::GetHostWrapThreshold) .OnValueChanged(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetHostWrapThreshold) .IsEnabled(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked, EHostArrangementType::Wrap) .MinValue(0) .MaxValue(INT_MAX) .MaxSliderValue(10000) .AllowSpin(true) ] ] ], LOCTEXT("HostArrangementSettings_WrapThreshold", "Wrapping Threshold") )
419 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SNumericEntryBox<int>) .Value(this, &SDisplayClusterConfiguratorOutputMappingToolbar::GetHostGridSize) .OnValueChanged(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetHostGridSize) .IsEnabled(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked, EHostArrangementType::Grid) .MinValue(1) .MaxValue(10) .MinSliderValue(1) .MaxSliderValue(5) .AllowSpin(true) ] ] ], LOCTEXT("HostArrangementSettings_GridSize", "Grid Size") )
446 Вызывает MenuBuilder.EndSection()
```

<a id="sym-806359"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 449 · function

```
bool SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked(EHostArrangementType ArrangementType) const
```

AST · строки 449–455

```
451 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
452 Вызывает check(ViewOutputMapping != nullptr)
454 Возвращает ViewOutputMapping->GetHostArrangementSettings().ArrangementType == ArrangementType
```

<a id="sym-806360"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetHostArrangementType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 457 · function

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetHostArrangementType(EHostArrangementType ArrangementType)
```

AST · строки 457–463

```
459 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
460 Вызывает check(ViewOutputMapping != nullptr)
462 Записывает в ViewOutputMapping->GetHostArrangementSettings().ArrangementType значение ArrangementType
```

<a id="sym-806361"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetHostWrapThreshold

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 465 · function

```
TOptional<int> SDisplayClusterConfiguratorOutputMappingToolbar::GetHostWrapThreshold() const
```

AST · строки 465–471

```
467 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
468 Вызывает check(ViewOutputMapping != nullptr)
470 Возвращает ViewOutputMapping->GetHostArrangementSettings().WrapThreshold
```

<a id="sym-806362"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetHostWrapThreshold

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 473 · function

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetHostWrapThreshold(int NewWrapThreshold)
```

AST · строки 473–479

```
475 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
476 Вызывает check(ViewOutputMapping != nullptr)
478 Записывает в ViewOutputMapping->GetHostArrangementSettings().WrapThreshold значение NewWrapThreshold
```

<a id="sym-806363"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetHostGridSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 481 · function

```
TOptional<int> SDisplayClusterConfiguratorOutputMappingToolbar::GetHostGridSize() const
```

AST · строки 481–487

```
483 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
484 Вызывает check(ViewOutputMapping != nullptr)
486 Возвращает ViewOutputMapping->GetHostArrangementSettings().GridSize
```

<a id="sym-806364"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetHostGridSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 489 · function

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetHostGridSize(int NewGridSize)
```

AST · строки 489–495

```
491 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
492 Вызывает check(ViewOutputMapping != nullptr)
494 Записывает в ViewOutputMapping->GetHostArrangementSettings().GridSize значение NewGridSize
```

<a id="sym-806365"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeViewScaleMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 497 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeViewScaleMenu()
```

AST · строки 497–523

```
499 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = false;
500 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
502 Цикл — for (int Index = 0; Index < ViewScales.Num(); ++Index)
504   Объявляет — const float ViewScale = ViewScales[Index];
506   Объявляет — FUIAction UIAction( FExecuteAction::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::SetViewScale, Index), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDisplayClusterConfiguratorOutputMappingToolbar::IsViewScaleChecked, Index) );
512   Вызывает MenuBuilder.AddMenuEntry( FText::AsNumber(ViewScale), FText::Format(LOCTEXT("PixelRatio_Tooltip", "Sets the visual scale to {0}"), FText::AsNumber(ViewScale)), FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton )
522 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806366"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::IsViewScaleChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 525 · function

```
bool SDisplayClusterConfiguratorOutputMappingToolbar::IsViewScaleChecked(int32 Index) const
```

AST · строки 525–533

```
527 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
528 Вызывает check(ViewOutputMapping != nullptr)
530 Объявляет — const float CurrentViewScale = ViewOutputMapping->GetOutputMappingSettings().ViewScale;
532 Возвращает FMath::IsNearlyEqual(CurrentViewScale, ViewScales[Index])
```

<a id="sym-806367"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetViewScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 535 · function

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetViewScale(int32 Index)
```

AST · строки 535–543

```
537 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
538 Вызывает check(ViewOutputMapping != nullptr)
540 Записывает в ViewOutputMapping->GetOutputMappingSettings().ViewScale значение ViewScales[Index]
542 Вызывает ViewOutputMapping->RefreshNodePositions()
```

<a id="sym-806368"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetViewScaleText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.cpp, строка 545 · function

```
FText SDisplayClusterConfiguratorOutputMappingToolbar::GetViewScaleText() const
```

AST · строки 545–552

```
547 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewOutputMapping> ViewOutputMapping = ViewOutputMappingPtr.Pin();
548 Вызывает check(ViewOutputMapping != nullptr)
550 Объявляет — const float ViewScale = ViewOutputMapping->GetOutputMappingSettings().ViewScale;
551 Возвращает FText::AsNumber(ViewScale)
```

<a id="sym-806369"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 20 · function

```
SDisplayClusterConfiguratorOutputMappingToolbar::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorOutputMappingToolbar)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-806370"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 21 · prototype

```
SDisplayClusterConfiguratorOutputMappingToolbar::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-806371"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeToolBar

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 32 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeToolBar(const TSharedPtr<FExtender> InExtenders)
```

[Разбор связанной реализации](symbols-0807.md#sym-806346)

Комментарий исходника

```
Static: Creates a widget for the main tool bar

@return	New widget
```

<a id="sym-806372"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeWindowDisplayMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 35 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeWindowDisplayMenu()
```

[Разбор связанной реализации](symbols-0807.md#sym-806347)

<a id="sym-806373"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetWindowDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 36 · prototype

```
FText SDisplayClusterConfiguratorOutputMappingToolbar::GetWindowDisplayText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806348)

<a id="sym-806374"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeTransformMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 38 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeTransformMenu()
```

[Разбор связанной реализации](symbols-0807.md#sym-806349)

<a id="sym-806375"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeSnappingMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 40 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeSnappingMenu()
```

[Разбор связанной реализации](symbols-0807.md#sym-806350)

<a id="sym-806376"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::IsSnappingEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 42 · prototype

```
bool SDisplayClusterConfiguratorOutputMappingToolbar::IsSnappingEnabled() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806351)

<a id="sym-806377"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::IsAdjacentEdgeSnappingEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 44 · prototype

```
bool SDisplayClusterConfiguratorOutputMappingToolbar::IsAdjacentEdgeSnappingEnabled() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806352)

<a id="sym-806378"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetAdjacentEdgePadding

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 45 · prototype

```
TOptional<int> SDisplayClusterConfiguratorOutputMappingToolbar::GetAdjacentEdgePadding() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806353)

<a id="sym-806379"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetAdjacentEdgePadding

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 46 · prototype

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetAdjacentEdgePadding(int NewPadding)
```

[Разбор связанной реализации](symbols-0807.md#sym-806354)

<a id="sym-806380"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetSnapProximity

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 48 · prototype

```
TOptional<int> SDisplayClusterConfiguratorOutputMappingToolbar::GetSnapProximity() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806355)

<a id="sym-806381"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetSnapProximity

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 49 · prototype

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetSnapProximity(int NewSnapProximity)
```

[Разбор связанной реализации](symbols-0807.md#sym-806356)

<a id="sym-806382"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeAdvancedMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 51 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeAdvancedMenu()
```

[Разбор связанной реализации](symbols-0807.md#sym-806357)

<a id="sym-806383"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeHostArrangementTypeSubMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 53 · prototype

```
void SDisplayClusterConfiguratorOutputMappingToolbar::MakeHostArrangementTypeSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0807.md#sym-806358)

<a id="sym-806384"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 54 · prototype

```
bool SDisplayClusterConfiguratorOutputMappingToolbar::IsHostArrangementTypeChecked(EHostArrangementType ArrangementType) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806359)

<a id="sym-806385"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetHostArrangementType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 55 · prototype

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetHostArrangementType(EHostArrangementType ArrangementType)
```

[Разбор связанной реализации](symbols-0807.md#sym-806360)

<a id="sym-806386"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetHostWrapThreshold

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 57 · prototype

```
TOptional<int> SDisplayClusterConfiguratorOutputMappingToolbar::GetHostWrapThreshold() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806361)

<a id="sym-806387"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetHostWrapThreshold

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 58 · prototype

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetHostWrapThreshold(int NewWrapThreshold)
```

[Разбор связанной реализации](symbols-0807.md#sym-806362)

<a id="sym-806388"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetHostGridSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 60 · prototype

```
TOptional<int> SDisplayClusterConfiguratorOutputMappingToolbar::GetHostGridSize() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806363)

<a id="sym-806389"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetHostGridSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 61 · prototype

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetHostGridSize(int NewGridSize)
```

[Разбор связанной реализации](symbols-0807.md#sym-806364)

<a id="sym-806390"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::MakeViewScaleMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 63 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorOutputMappingToolbar::MakeViewScaleMenu()
```

[Разбор связанной реализации](symbols-0807.md#sym-806365)

<a id="sym-806391"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::IsViewScaleChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 65 · prototype

```
bool SDisplayClusterConfiguratorOutputMappingToolbar::IsViewScaleChecked(int32 Index) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806366)

<a id="sym-806392"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::SetViewScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 66 · prototype

```
void SDisplayClusterConfiguratorOutputMappingToolbar::SetViewScale(int32 Index)
```

[Разбор связанной реализации](symbols-0807.md#sym-806367)

<a id="sym-806393"></a>

## SDisplayClusterConfiguratorOutputMappingToolbar::GetViewScaleText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorOutputMappingToolbar.h, строка 67 · prototype

```
FText SDisplayClusterConfiguratorOutputMappingToolbar::GetViewScaleText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806368)

<a id="sym-806394"></a>

## SDisplayClusterConfiguratorResizer::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.cpp, строка 16 · function

```
void SDisplayClusterConfiguratorResizer::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,const TSharedRef<SDisplayClusterConfiguratorBaseNode> & InBaseNode)
```

AST · строки 16–36

```
18 Записывает в ToolkitPtr значение InToolkit
19 Записывает в BaseNodePtr значение InBaseNode
20 Записывает в CurrentAspectRatio значение 1
21 Записывает в bResizing значение false
23 Записывает в MinimumSize значение InArgs._MinimumSize
24 Записывает в MaximumSize значение InArgs._MaximumSize
25 Записывает в IsFixedAspectRatio значение InArgs._IsFixedAspectRatio
27 Вызывает ScopedTransaction.Reset()
29 Вызывает SetCursor(EMouseCursor::GrabHandClosed)
31 Операция — ChildSlot [ SNew(SImage) .Image(FDisplayClusterConfiguratorStyle::Get().GetBrush("DisplayClusterConfigurator.OutputMapping.ResizeAreaHandle")) ]
```

<a id="sym-806395"></a>

## SDisplayClusterConfiguratorResizer::OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.cpp, строка 38 · function

```
FReply SDisplayClusterConfiguratorResizer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 38–64

```
40 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
42   Записывает в bResizing значение true
45   Объявляет — TSharedPtr<SDisplayClusterConfiguratorBaseNode> BaseNode = BaseNodePtr.Pin();
46   Вызывает check(BaseNode.IsValid())
48   Вызывает BaseNode->BeginUserInteraction()
50   Объявляет — const FVector2D CurrentNodeSize = BaseNode->GetSize();
51   Если (CurrentNodeSize.Y != 0)
53     Записывает в CurrentAspectRatio значение CurrentNodeSize.X / CurrentNodeSize.Y
55   Иначе
57     Записывает в CurrentAspectRatio значение 1
60   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
63 Возвращает FReply::Unhandled()
```

<a id="sym-806396"></a>

## SDisplayClusterConfiguratorResizer::OnMouseButtonUp

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.cpp, строка 66 · function

```
FReply SDisplayClusterConfiguratorResizer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 66–82

```
68 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
70   Записывает в bResizing значение false
72   Объявляет — TSharedPtr<SDisplayClusterConfiguratorBaseNode> BaseNode = BaseNodePtr.Pin();
73   Вызывает check(BaseNode.IsValid())
75   Вызывает BaseNode->EndUserInteraction()
77   Вызывает ScopedTransaction.Reset()
78   Возвращает FReply::Handled().ReleaseMouseCapture()
81 Возвращает FReply::Unhandled()
```

<a id="sym-806397"></a>

## SDisplayClusterConfiguratorResizer::OnMouseMove

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.cpp, строка 84 · function

```
FReply SDisplayClusterConfiguratorResizer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 84–136

```
86 Если (bResizing)
88   Объявляет — TSharedPtr<SDisplayClusterConfiguratorBaseNode> BaseNode = BaseNodePtr.Pin();
89   Вызывает check(BaseNode.IsValid())
91   Объявляет — TSharedPtr<SGraphPanel> GraphPanel = BaseNode->GetOwnerPanel();
92   Вызывает check(GraphPanel.IsValid())
94   Объявляет — const float DPIScale = GetDPIScale();
96   Объявляет — FVector2D NewNodeSize = MouseEvent.GetScreenSpacePosition() - BaseNode->GetTickSpaceGeometry().GetAbsolutePosition();
98   Объявляет — bool bIsFixedAspectRatio = IsAspectRatioFixed();
99   Если (bIsFixedAspectRatio)
103     Объявляет — const FVector2D CurrentNodeSize = BaseNode->GetSize();
105     Если (NewNodeSize.X > NewNodeSize.Y * CurrentAspectRatio)
107       Записывает в NewNodeSize.X значение NewNodeSize.Y * CurrentAspectRatio
109     Иначе
111       Записывает в NewNodeSize.Y значение NewNodeSize.X / CurrentAspectRatio
115   Обновляет NewNodeSize операцией /= с (GraphPanel->GetZoomAmount() * DPIScale)
118   Объявляет — float Minimum = FMath::Max(MinimumSize.Get(0.0f), 0.0f);
119   Объявляет — float Maximum = FMath::Max(MaximumSize.Get(FLT_MAX), Minimum);
121   Записывает в NewNodeSize.X значение FMath::Clamp(NewNodeSize.X, Minimum, Maximum)
122   Записывает в NewNodeSize.Y значение FMath::Clamp(NewNodeSize.Y, Minimum, Maximum)
125   Если (!ScopedTransaction.IsValid())
127     Записывает в ScopedTransaction значение MakeShareable(new FScopedTransaction(LOCTEXT("ResizeNodeAction", "Resize Node")))
130   Вызывает BaseNode->SetNodeSize(NewNodeSize, bIsFixedAspectRatio)
132   Возвращает FReply::Handled()
135 Возвращает FReply::Unhandled()
```

<a id="sym-806398"></a>

## SDisplayClusterConfiguratorResizer::GetDPIScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.cpp, строка 138 · function

```
float SDisplayClusterConfiguratorResizer::GetDPIScale() const
```

AST · строки 138–148

```
140 Объявляет — float DPIScale = 1.0f;
141 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
142 Если (WidgetWindow.IsValid())
144   Записывает в DPIScale значение WidgetWindow->GetNativeWindow()->GetDPIScaleFactor()
147 Возвращает DPIScale
```

<a id="sym-806399"></a>

## SDisplayClusterConfiguratorResizer::IsAspectRatioFixed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.cpp, строка 150 · function

```
bool SDisplayClusterConfiguratorResizer::IsAspectRatioFixed() const
```

AST · строки 150–156

```
152 Объявляет — bool bIsShiftPressed = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
153 Объявляет — bool bIsFixedAspectRatio = IsFixedAspectRatio.Get(false);
155 Возвращает bIsFixedAspectRatio || bIsShiftPressed
```

<a id="sym-806400"></a>

## SDisplayClusterConfiguratorResizer::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.h, строка 19 · function

```
SDisplayClusterConfiguratorResizer::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorResizer)
```

AST · строки 19–23

```
20 Инициализирует — : _MinimumSize(0) , _MaximumSize(FLT_MAX) , _IsFixedAspectRatio(false)
23 Пустое тело функции.
```

<a id="sym-806401"></a>

## SDisplayClusterConfiguratorResizer::SLATE_ATTRIBUTE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.h, строка 24 · prototype

```
SDisplayClusterConfiguratorResizer::SLATE_ATTRIBUTE(float,MinimumSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-806402"></a>

## SDisplayClusterConfiguratorResizer::OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.h, строка 32 · prototype

```
FReply SDisplayClusterConfiguratorResizer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806395)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-806403"></a>

## SDisplayClusterConfiguratorResizer::OnMouseButtonUp

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.h, строка 33 · prototype

```
FReply SDisplayClusterConfiguratorResizer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806396)

<a id="sym-806404"></a>

## SDisplayClusterConfiguratorResizer::OnMouseMove

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.h, строка 34 · prototype

```
FReply SDisplayClusterConfiguratorResizer::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806397)

<a id="sym-806405"></a>

## SDisplayClusterConfiguratorResizer::GetDPIScale

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.h, строка 38 · prototype

```
float SDisplayClusterConfiguratorResizer::GetDPIScale() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806398)

<a id="sym-806406"></a>

## SDisplayClusterConfiguratorResizer::IsAspectRatioFixed

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorResizer.h, строка 39 · prototype

```
bool SDisplayClusterConfiguratorResizer::IsAspectRatioFixed() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806399)

<a id="sym-806407"></a>

## SDisplayClusterConfiguratorRuler::FScrubRangeToScreen::FScrubRangeToScreen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 32 · function

```
SDisplayClusterConfiguratorRuler::FScrubRangeToScreen::FScrubRangeToScreen(TRange<float> InViewInput,const float InRulerLengthSlateUnits)
```

AST · строки 32–43

```
34 Записывает в RulerLengthSlateUnits значение InRulerLengthSlateUnits
36 Записывает в ViewInput значение InViewInput
37 Записывает в ViewInputRange значение ViewInput.Size<float>()
38 Записывает в PixelsPerInput значение ViewInputRange > 0 ? ( RulerLengthSlateUnits / ViewInputRange ) : 0
42 Записывает в PixelsPerInput значение FMath::RoundToFloat(PixelsPerInput * 10000.0f) / 10000.0f
```

<a id="sym-806408"></a>

## SDisplayClusterConfiguratorRuler::FScrubRangeToScreen::LocalXToInput

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 46 · function

```
float SDisplayClusterConfiguratorRuler::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 46–50

```
48 Объявляет — float LocalX = ScreenX;
49 Возвращает ( LocalX / PixelsPerInput ) + ViewInput.GetLowerBoundValue()
```

<a id="sym-806409"></a>

## SDisplayClusterConfiguratorRuler::FScrubRangeToScreen::InputToLocalX

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 53 · function

```
float SDisplayClusterConfiguratorRuler::FScrubRangeToScreen::InputToLocalX(float Input) const
```

AST · строки 53–56

```
55 Возвращает ( Input - ViewInput.GetLowerBoundValue() ) * PixelsPerInput
```

<a id="sym-806410"></a>

## GetNextSpacing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 86 · function

```
float GetNextSpacing(uint32 CurrentStep)
```

AST · строки 86–98

```
88 Если (CurrentStep & 0x01)
91   Возвращает FMath::Pow( 10.f, 0.5f*((float)(CurrentStep-1)) + 1.f )
93 Иначе
96   Возвращает 0.5f * FMath::Pow( 10.f, 0.5f*((float)(CurrentStep)) + 1.f )
```

<a id="sym-806411"></a>

## SDisplayClusterConfiguratorRuler::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 103 · function

```
void SDisplayClusterConfiguratorRuler::Construct(const SDisplayClusterConfiguratorRuler::FArguments & InArgs)
```

AST · строки 103–110

```
105 Записывает в Orientation значение InArgs._Orientation
106 Записывает в AbsoluteOrigin значение FVector2D(0, 0)
107 Записывает в SlateToUnitScale значение 1
109 Записывает в MouseButtonDownHandler значение InArgs._OnMouseButtonDown
```

<a id="sym-806412"></a>

## SDisplayClusterConfiguratorRuler::DetermineOptimalSpacing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 112 · function

```
float SDisplayClusterConfiguratorRuler::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

AST · строки 112–129

```
114 Если (InPixelsPerInput == 0.0f)
115   Возвращает MinTickSpacing
117 Объявляет — uint32 CurStep = 0;
120 Объявляет — float Spacing = MinTickSpacing;
122 Цикл с условием — while( Spacing * InPixelsPerInput < MinTick )
124   Записывает в Spacing значение MinTickSpacing * GetNextSpacing( CurStep )
125   Операция — CurStep++
128 Возвращает Spacing
```

<a id="sym-806413"></a>

## SDisplayClusterConfiguratorRuler::SetRuling

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 131 · function

```
void SDisplayClusterConfiguratorRuler::SetRuling(FVector2D InAbsoluteOrigin,float InSlateToUnitScale)
```

AST · строки 131–135

```
133 Записывает в AbsoluteOrigin значение InAbsoluteOrigin
134 Записывает в SlateToUnitScale значение InSlateToUnitScale
```

<a id="sym-806414"></a>

## SDisplayClusterConfiguratorRuler::SetCursor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 137 · function

```
void SDisplayClusterConfiguratorRuler::SetCursor(TOptional<FVector2D> InAbsoluteCursor)
```

Выполняет присваивание AbsoluteCursor из InAbsoluteCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в AbsoluteCursor значение InAbsoluteCursor
```

<a id="sym-806415"></a>

## SDisplayClusterConfiguratorRuler::DrawTicks

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 142 · function

```
int32 SDisplayClusterConfiguratorRuler::DrawTicks(FSlateWindowElementList & OutDrawElements,const struct FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 142–286

```
144 Объявляет — const float Spacing = DetermineOptimalSpacing( RangeToScreen.PixelsPerInput, ScrubConstants::MinPixelsPerDisplayTick, ScrubConstants::MinDisplayTickSpacing );
148 Объявляет — const int32 Divider = 10;
150 Объявляет — const int32 HalfDivider = Divider / 2;
152 Объявляет — int32 OffsetNum = FMath::FloorToInt(RangeToScreen.ViewInput.GetLowerBoundValue() / Spacing);
154 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 7);
156 Объявляет — TArray<FVector2D> LinePoints;
157 Вызывает LinePoints.AddUninitialized(2)
160 Объявляет — const bool bAntiAliasLines = false;
162 Объявляет — float Number = 0;
163 Цикл с условием — while ( ( Number = OffsetNum*Spacing ) < RangeToScreen.ViewInput.GetUpperBoundValue() )
166   Объявляет — float XPos = RangeToScreen.InputToLocalX(Number);
167   Объявляет — uint32 AbsOffsetNum = FMath::Abs(OffsetNum);
169   Если ( AbsOffsetNum % Divider == 0 )
171     Объявляет — FVector2D Offset = Orientation == Orient_Horizontal ? FVector2D(XPos, InArgs.TickOffset) : FVector2D(InArgs.TickOffset, XPos);
172     Объявляет — FVector2D TickSize = Orientation == Orient_Horizontal ? FVector2D(1.0f, InArgs.MajorTickHeight) : FVector2D(InArgs.MajorTickHeight, 1.0f);
174     Записывает в LinePoints[0] значение FVector2D(1.0f, 1.0f)
175     Записывает в LinePoints[1] значение TickSize
178     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
188     Если ( !InArgs.bOnlyDrawMajorTicks )
190       Объявляет — float TextNumber = FMath::Abs(Number);
192       Объявляет — FString FrameString = Spacing == ScrubConstants::MinDisplayTickSpacing ? FString::Printf(TEXT("%.1f"), TextNumber) : FString::Printf(TEXT("%.0f"), TextNumber);
195       Если ( Orientation == Orient_Vertical )
197         Цикл — for ( int32 CharIndex = 0; CharIndex < FrameString.Len() - 1; CharIndex += 2 )
199           Вызывает FrameString.InsertAt(CharIndex + 1, '\n')
204       Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
205       Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
206       Объявляет — FVector2D TextOffset = Orientation == Orient_Horizontal ? FVector2D(XPos - ( TextSize.X*0.5f ), FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().Y - ( InArgs.MajorTickHeight + TextSize.Y ))) : FVector2D(FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().X - ( InArgs.MajorTickHeight + TextSize.X )), XPos - ( TextSize.Y*0.5f ));
211       Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TextSize, FSlateLayoutTransform(TextOffset) ), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TextColor )
222   Иначе
222     Если ( !InArgs.bOnlyDrawMajorTicks )
225       Объявляет — const float MinorTickHeight = AbsOffsetNum % HalfDivider == 0 ? 7.0f : 4.0f;
227       Объявляет — FVector2D Offset = Orientation == Orient_Horizontal ? FVector2D(XPos, FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().Y - MinorTickHeight)) : FVector2D(FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().X - MinorTickHeight), XPos);
228       Объявляет — FVector2D TickSize = Orientation == Orient_Horizontal ? FVector2D(1, MinorTickHeight) : FVector2D(MinorTickHeight, 1);
230       Записывает в LinePoints[0] значение FVector2D(1.0f,1.0f)
231       Записывает в LinePoints[1] значение TickSize
234       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
245   Операция — ++OffsetNum
250 Записывает в LinePoints[0] значение Orientation == Orient_Horizontal ? FVector2D(0, InArgs.AllottedGeometry.Size.Y) : FVector2D(InArgs.AllottedGeometry.Size.X, 0)
251 Записывает в LinePoints[1] значение FVector2D(InArgs.AllottedGeometry.Size.X, InArgs.AllottedGeometry.Size.Y)
254 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry(), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
266 Если ( AbsoluteCursor.IsSet() )
268   Объявляет — FVector2D LocalCursor = InArgs.AllottedGeometry.AbsoluteToLocal(AbsoluteCursor.GetValue());
270   Записывает в LinePoints[0] значение Orientation == Orient_Horizontal ? FVector2D(LocalCursor.X, 0) : FVector2D(0, LocalCursor.Y)
271   Записывает в LinePoints[1] значение Orientation == Orient_Horizontal ? FVector2D(LocalCursor.X, InArgs.AllottedGeometry.Size.Y) : FVector2D(InArgs.AllottedGeometry.Size.X, LocalCursor.Y)
274   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry(), LinePoints, InArgs.DrawEffects, FLinearColor(FColor(0x19, 0xD1, 0x19)), bAntiAliasLines )
285 Возвращает InArgs.StartLayer
```

<a id="sym-806416"></a>

## SDisplayClusterConfiguratorRuler::OnPaint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 288 · function

```
int32 SDisplayClusterConfiguratorRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 288–333

```
290 Объявляет — const bool bEnabled = bParentEnabled;
291 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
293 Объявляет — static const FSlateBrush* WhiteBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
296 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), WhiteBrush, DrawEffects, FLinearColor(FColor(48,48,48)) )
305 Объявляет — FVector2D LocalOrigin = AllottedGeometry.AbsoluteToLocal(AbsoluteOrigin);
307 Объявляет — float Scale = SlateToUnitScale < ScrubConstants::MinDisplayTickSpacing ? ScrubConstants::MinDisplayTickSpacing : SlateToUnitScale;
309 Объявляет — float Origin = Orientation == Orient_Horizontal ? LocalOrigin.X : LocalOrigin.Y;
310 Объявляет — float Min = 0 - ( Origin * SlateToUnitScale );
311 Объявляет — float Max = Orientation == Orient_Horizontal ? AllottedGeometry.Size.X : AllottedGeometry.Size.Y;
312 Записывает в Max значение (Max - Origin) * SlateToUnitScale
314 Объявляет — TRange<float> LocalViewRange(Min, Max);
315 Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, Orientation == Orient_Horizontal ? AllottedGeometry.GetLocalSize().X : AllottedGeometry.GetLocalSize().Y);
317 Объявляет — const float MajorTickHeight = 9.0f;
319 Объявляет — FDrawTickArgs TickArgs;
320 Записывает в TickArgs.AllottedGeometry значение AllottedGeometry
321 Записывает в TickArgs.bOnlyDrawMajorTicks значение false
322 Записывает в TickArgs.TickColor значение FLinearColor(FColor(97, 97, 97))
323 Записывает в TickArgs.TextColor значение FLinearColor(FColor(165, 165, 165))
324 Записывает в TickArgs.ClippingRect значение MyCullingRect
325 Записывает в TickArgs.DrawEffects значение DrawEffects
326 Записывает в TickArgs.StartLayer значение LayerId + 1
327 Записывает в TickArgs.TickOffset значение Orientation == Orient_Horizontal ? FMath::Abs(AllottedGeometry.GetLocalSize().Y - MajorTickHeight) : FMath::Abs(AllottedGeometry.GetLocalSize().X - MajorTickHeight)
328 Записывает в TickArgs.MajorTickHeight значение MajorTickHeight
330 Записывает в LayerId значение DrawTicks(OutDrawElements, RangeToScreen, TickArgs)
332 Возвращает LayerId
```

<a id="sym-806417"></a>

## SDisplayClusterConfiguratorRuler::OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 335 · function

```
FReply SDisplayClusterConfiguratorRuler::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 335–347

```
337 Если ( MouseButtonDownHandler.IsBound() )
340   Возвращает MouseButtonDownHandler.Execute(MyGeometry, MouseEvent)
342 Иначе
345   Возвращает FReply::Unhandled()
```

<a id="sym-806418"></a>

## SDisplayClusterConfiguratorRuler::OnMouseButtonUp

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 349 · function

```
FReply SDisplayClusterConfiguratorRuler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает FReply::Unhandled()
```

<a id="sym-806419"></a>

## SDisplayClusterConfiguratorRuler::OnMouseMove

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 354 · function

```
FReply SDisplayClusterConfiguratorRuler::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает FReply::Unhandled()
```

<a id="sym-806420"></a>

## SDisplayClusterConfiguratorRuler::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 359 · function

```
FVector2D SDisplayClusterConfiguratorRuler::ComputeDesiredSize(float) const
```

AST · строки 359–362

```
361 Возвращает Orientation == Orient_Horizontal ? FVector2D(100, 18) : FVector2D(18, 100)
```

<a id="sym-806421"></a>

## SDisplayClusterConfiguratorRuler::OnMouseWheel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.cpp, строка 364 · function

```
FReply SDisplayClusterConfiguratorRuler::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает FReply::Unhandled()
```

<a id="sym-806422"></a>

## SDisplayClusterConfiguratorRuler::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 17 · function

```
SDisplayClusterConfiguratorRuler::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorRuler)
```

AST · строки 17–22

```
18 Инициализирует — : _Orientation(Orient_Horizontal) , _OnMouseButtonDown()
21 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-806423"></a>

## SDisplayClusterConfiguratorRuler::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 24 · prototype

```
SDisplayClusterConfiguratorRuler::SLATE_ARGUMENT(EOrientation,Orientation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-806424"></a>

## SDisplayClusterConfiguratorRuler::DetermineOptimalSpacing

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 47 · prototype

```
float SDisplayClusterConfiguratorRuler::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806412)

Комментарий исходника

```
Determines the optimal spacing between tick marks in the slider for a given pixel density
Increments until a minimum amount of slate units specified by MinTick is reached

@param InPixelsPerInput	The density of pixels between each input
@param MinTick			The minimum slate units per tick allowed
@param MinTickSpacing	The minimum tick spacing in time units allowed
@return the optimal spacing in time units
```

<a id="sym-806425"></a>

## SDisplayClusterConfiguratorRuler::SetRuling

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 56 · prototype

```
void SDisplayClusterConfiguratorRuler::SetRuling(FVector2D AbsoluteOrigin,float SlateToUnitScale)
```

[Разбор связанной реализации](symbols-0807.md#sym-806413)

Комментарий исходника

```
Sets the rules to use when rendering the ruler.

@param AbsoluteOrigin The origin of the ruler in absolute window space.
@param SlateToUnitScale The scaler applied to slate units to get the same number 
of units currently being displayed by the rule marks.
```

<a id="sym-806426"></a>

## SDisplayClusterConfiguratorRuler::SetCursor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 63 · prototype

```
void SDisplayClusterConfiguratorRuler::SetCursor(TOptional<FVector2D> AbsoluteCursor)
```

[Разбор связанной реализации](symbols-0807.md#sym-806414)

Комментарий исходника

```
Sets the cursor position in window absolute space.

@param AbsoluteCursor The position of the cursor in absolute window space.
```

<a id="sym-806427"></a>

## SDisplayClusterConfiguratorRuler::ComputeDesiredSize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 67 · prototype

```
FVector2D SDisplayClusterConfiguratorRuler::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806420)

Комментарий исходника

```
SWidget interface
```

<a id="sym-806428"></a>

## SDisplayClusterConfiguratorRuler::OnPaint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 68 · prototype

```
int32 SDisplayClusterConfiguratorRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806416)

<a id="sym-806429"></a>

## SDisplayClusterConfiguratorRuler::OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 69 · prototype

```
FReply SDisplayClusterConfiguratorRuler::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806417)

<a id="sym-806430"></a>

## SDisplayClusterConfiguratorRuler::OnMouseButtonUp

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 70 · prototype

```
FReply SDisplayClusterConfiguratorRuler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806418)

<a id="sym-806431"></a>

## SDisplayClusterConfiguratorRuler::OnMouseMove

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 71 · prototype

```
FReply SDisplayClusterConfiguratorRuler::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806419)

<a id="sym-806432"></a>

## SDisplayClusterConfiguratorRuler::OnMouseWheel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 72 · prototype

```
FReply SDisplayClusterConfiguratorRuler::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806421)

<a id="sym-806433"></a>

## SDisplayClusterConfiguratorRuler::DrawTicks

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/OutputMapping/Widgets/SDisplayClusterConfiguratorRuler.h, строка 80 · prototype

```
int32 SDisplayClusterConfiguratorRuler::DrawTicks(FSlateWindowElementList & OutDrawElements,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806415)

Комментарий исходника

```
Draws the ticks on the track
```

<a id="sym-806434"></a>

## SDisplayClusterConfiguratorComponentClassCombo::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 36 · function

```
void SDisplayClusterConfiguratorComponentClassCombo::Construct(const FArguments & InArgs)
```

AST · строки 36–97

```
38 Записывает в PrevSelectedIndex значение INDEX_NONE
39 Записывает в OnSubobjectClassSelected значение InArgs._OnSubobjectClassSelected
40 Записывает в TextFilter значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)
42 Вызывает FComponentTypeRegistry::Get().SubscribeToComponentList(ComponentClassListPtr).AddRaw(this, &SDisplayClusterConfiguratorComponentClassCombo::UpdateComponentClassList)
44 Вызывает UpdateComponentClassList()
46 Вызывает SAssignNew(ComponentClassListView, SListView<FComponentClassComboEntryPtr>) .ListItemsSource(&FilteredComponentClassList) .OnSelectionChanged( this, &SDisplayClusterConfiguratorComponentClassCombo::OnAddComponentSelectionChanged ) .OnGenerateRow( this, &SDisplayClusterConfiguratorComponentClassCombo::GenerateAddComponentRow ) .SelectionMode(ESelectionMode::Single)
52 Вызывает SAssignNew(SearchBox, SSearchBox) .HintText( LOCTEXT( "BlueprintAddComponentSearchBoxHint", "Search Components" ) ) .OnTextChanged( this, &SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextChanged ) .OnTextCommitted( this, &SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextCommitted )
57 Операция — ChildSlot [ SAssignNew(AddNewButton, SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddComponent", "Add")) .OnComboBoxOpened(this, &SDisplayClusterConfiguratorComponentClassCombo::ClearSelection) .MenuContent() [ SNew(SListViewSelectorDropdownMenu<FComponentClassComboEntryPtr>, SearchBox, ComponentClassListView) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2) [ SNew(SBox) .WidthOverride(250) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(1.f) .AutoHeight() [ SearchBox.ToSharedRef() ] +SVerticalBox::Slot() .MaxHeight(400) [ ComponentClassListView.ToSharedRef() ] ] ] ] ] ]
94 Вызывает ComponentClassListView->EnableToolTipForceField( true )
96 Вызывает AddNewButton->SetMenuContentWidgetToFocus( SearchBox )
```

<a id="sym-806435"></a>

## SDisplayClusterConfiguratorComponentClassCombo::~SDisplayClusterConfiguratorComponentClassCombo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 99 · function

```
SDisplayClusterConfiguratorComponentClassCombo::~SDisplayClusterConfiguratorComponentClassCombo()
```

AST · строки 99–105

```
101 Вызывает FComponentTypeRegistry::Get().GetOnComponentTypeListChanged().RemoveAll(this)
102 Вызывает FilteredComponentClassList.Empty()
103 Вызывает ComponentClassList.Empty()
104 Записывает в ComponentClassListPtr значение nullptr
```

<a id="sym-806436"></a>

## SDisplayClusterConfiguratorComponentClassCombo::ClearSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 107 · function

```
void SDisplayClusterConfiguratorComponentClassCombo::ClearSelection()
```

AST · строки 107–121

```
109 Вызывает SearchBox->SetText(FText::GetEmpty())
111 Записывает в PrevSelectedIndex значение INDEX_NONE
114 Вызывает ComponentClassListView->SetSelection(nullptr, ESelectInfo::OnNavigation)
117 Если (ComponentClassList.Num() > 0)
119   Вызывает ComponentClassListView->RequestScrollIntoView((ComponentClassList)[0])
```

<a id="sym-806437"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateFilteredComponentList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 123 · function

```
void SDisplayClusterConfiguratorComponentClassCombo::GenerateFilteredComponentList()
```

AST · строки 123–175

```
125 Если ( TextFilter->GetFilterText().IsEmpty() )
127   Записывает в FilteredComponentClassList значение ComponentClassList
129 Иначе
131   Вызывает FilteredComponentClassList.Empty()
133   Объявляет — int32 LastHeadingIndex = INDEX_NONE;
134   Объявляет — FComponentClassComboEntryPtr* LastHeadingPtr = nullptr;
136   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentClassList.Num(); ComponentIndex++)
138     Объявляет — FComponentClassComboEntryPtr& CurrentEntry = (ComponentClassList)[ComponentIndex];
140     Если (CurrentEntry->IsHeading())
142       Записывает в LastHeadingIndex значение FilteredComponentClassList.Num()
143       Записывает в LastHeadingPtr значение &CurrentEntry
145     Иначе
145       Если (CurrentEntry->IsClass() && CurrentEntry->IsIncludedInFilter())
147         Объявляет — FString FriendlyComponentName = SComponentClassCombo::GetSanitizedComponentName( CurrentEntry );
149         Если ( TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(FriendlyComponentName)) )
152           Если (LastHeadingPtr && LastHeadingIndex != INDEX_NONE)
154             Вызывает FilteredComponentClassList.Insert(*LastHeadingPtr, LastHeadingIndex)
155             Записывает в LastHeadingIndex значение INDEX_NONE
156             Записывает в LastHeadingPtr значение nullptr
160           Вызывает FilteredComponentClassList.Add( CurrentEntry )
166   Перебор — for (FComponentClassComboEntryPtr& TestEntry : FilteredComponentClassList)
168     Если (TestEntry->IsClass())
170       Вызывает ComponentClassListView->SetSelection(TestEntry, ESelectInfo::OnNavigation)
171       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-806438"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GetCurrentSearchString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 177 · function

```
FText SDisplayClusterConfiguratorComponentClassCombo::GetCurrentSearchString() const
```

Возвращает результат TextFilter->GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает TextFilter->GetFilterText()
```

<a id="sym-806439"></a>

## SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 182 · function

```
void SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextChanged(const FText & InSearchText)
```

AST · строки 182–192

```
184 Вызывает TextFilter->SetFilterText(InSearchText)
185 Вызывает SearchBox->SetError(TextFilter->GetFilterErrorText())
188 Вызывает GenerateFilteredComponentList()
191 Вызывает ComponentClassListView->RequestListRefresh()
```

<a id="sym-806440"></a>

## SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 194 · function

```
void SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 194–204

```
196 Если (CommitInfo == ETextCommit::OnEnter)
198   Объявляет — auto SelectedItems = ComponentClassListView->GetSelectedItems();
199   Если (SelectedItems.Num() > 0)
201     Вызывает ComponentClassListView->SetSelection(SelectedItems[0])
```

<a id="sym-806441"></a>

## GetAuthoritativeBlueprintClass

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 207 · function

```
UClass * GetAuthoritativeBlueprintClass(UBlueprint const * const Blueprint)
```

AST · строки 207–223

```
209 Объявляет — UClass* BpClass = (Blueprint->SkeletonGeneratedClass != nullptr) ? Blueprint->SkeletonGeneratedClass : Blueprint->GeneratedClass;
212 Если (BpClass == nullptr)
214   Записывает в BpClass значение Blueprint->ParentClass
217 Объявляет — UClass* AuthoritativeClass = BpClass;
218 Если (BpClass != nullptr)
220   Записывает в AuthoritativeClass значение BpClass->GetAuthoritativeClass()
222 Возвращает AuthoritativeClass
```

<a id="sym-806442"></a>

## SDisplayClusterConfiguratorComponentClassCombo::OnAddComponentSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 225 · function

```
void SDisplayClusterConfiguratorComponentClassCombo::OnAddComponentSelectionChanged(FComponentClassComboEntryPtr InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 225–297

```
227 Если ( InItem.IsValid() && InItem->IsClass() && SelectInfo != ESelectInfo::OnNavigation)
230   Вызывает ClearSelection()
232   Если ( InItem->IsClass() )
235     Вызывает AddNewButton->SetIsMenuOpen(false, false)
237     Если ( OnSubobjectClassSelected.IsBound() )
239       Объявляет — UClass* ComponentClass = InItem->GetComponentClass();
240       Если (ComponentClass == nullptr)
243         Если (UObject* LoadedObject = LoadObject<UObject>(nullptr, *InItem->GetComponentPath()))
245           Если (UClass* LoadedClass = Cast<UClass>(LoadedObject))
247             Записывает в ComponentClass значение LoadedClass
249           Иначе
249             Если (const UBlueprint* LoadedBP = Cast<UBlueprint>(LoadedObject))
251               Записывает в ComponentClass значение GetAuthoritativeBlueprintClass(LoadedBP)
256       Объявляет — const FSubobjectDataHandle NewActorCompHandle = OnSubobjectClassSelected.IsBound() ? OnSubobjectClassSelected.Execute(ComponentClass, InItem->GetComponentCreateAction(), InItem->GetAssetOverride()) : FSubobjectDataHandle::InvalidHandle;
260       Если (NewActorCompHandle.IsValid())
262         Вызывает InItem->GetOnSubobjectCreated().ExecuteIfBound(NewActorCompHandle)
267 Иначе
267   Если ( InItem.IsValid() && SelectInfo != ESelectInfo::OnMouseClick )
269     Объявляет — int32 SelectedIdx = INDEX_NONE;
270     Если (FilteredComponentClassList.Find(InItem, /*out*/ SelectedIdx))
272       Если (!InItem->IsClass())
274         Объявляет — int32 SelectionDirection = SelectedIdx - PrevSelectedIndex;
277         Записывает в PrevSelectedIndex значение SelectedIdx
280         Если (SelectionDirection == 0)
282           Записывает в SelectionDirection значение 1
285         Если (SelectedIdx + SelectionDirection >= 0 && SelectedIdx + SelectionDirection < FilteredComponentClassList.Num())
287           Вызывает ComponentClassListView->SetSelection(FilteredComponentClassList[SelectedIdx + SelectionDirection], ESelectInfo::OnNavigation)
290       Иначе
293         Записывает в PrevSelectedIndex значение SelectedIdx
```

<a id="sym-806443"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateAddComponentRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 299 · function

```
TSharedRef<ITableRow> SDisplayClusterConfiguratorComponentClassCombo::GenerateAddComponentRow(FComponentClassComboEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 299–370

```
301 Вызывает check( Entry->IsHeading() || Entry->IsSeparator() || Entry->IsClass() )
303 Если ( Entry->IsHeading() )
305   Возвращает SNew( STableRow< TSharedPtr<FString> >, OwnerTable ) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow")) .ShowSelection(false) [ SNew(SBox) .Padding(1.f) [ SNew(STextBlock) .Text(FText::FromString(Entry->GetHeadingText())) .TextStyle(FAppStyle::Get(), TEXT("Menu.Heading")) ] ]
319 Иначе
319   Если ( Entry->IsSeparator() )
321     Возвращает SNew( STableRow< TSharedPtr<FString> >, OwnerTable ) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow")) .ShowSelection(false) [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Menu.Separator")) .Thickness(1.0f) ]
331   Иначе
334     Возвращает SNew( SComboRow< TSharedPtr<FString> >, OwnerTable ) .ToolTip( GetComponentToolTip(Entry) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(8.0f,1.0f)) ] +SHorizontalBox::Slot() .Padding(1.0f) .AutoWidth() [ SNew(SImage) .Image( FSlateIconFinder::FindIconBrushForClass( Entry->GetIconOverrideBrushName() == NAME_None ? Entry->GetIconClass() : nullptr, Entry->GetIconOverrideBrushName() ) ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(3.0f,1.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .HighlightText(this, &SDisplayClusterConfiguratorComponentClassCombo::GetCurrentSearchString) .Text(this, &SDisplayClusterConfiguratorComponentClassCombo::GetFriendlyComponentName, Entry) ] ]
```

<a id="sym-806444"></a>

## SDisplayClusterConfiguratorComponentClassCombo::UpdateComponentClassList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 372 · function

```
void SDisplayClusterConfiguratorComponentClassCombo::UpdateComponentClassList()
```

AST · строки 372–376

```
374 Вызывает GenerateComponentClassList()
375 Вызывает GenerateFilteredComponentList()
```

<a id="sym-806445"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GetFriendlyComponentName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 378 · function

```
FText SDisplayClusterConfiguratorComponentClassCombo::GetFriendlyComponentName(FComponentClassComboEntryPtr Entry) const
```

AST · строки 378–443

```
381 Объявляет — FString FriendlyComponentName;
383 Если ( Entry->GetComponentCreateAction() == EComponentCreateAction::CreateNewCPPClass )
385   Записывает в FriendlyComponentName значение LOCTEXT("NewCPPComponentFriendlyName", "New C++ Component...").ToString()
387 Иначе
387   Если (Entry->GetComponentCreateAction() == EComponentCreateAction::CreateNewBlueprintClass )
389     Записывает в FriendlyComponentName значение LOCTEXT("NewBlueprintComponentFriendlyName", "New Blueprint Script Component...").ToString()
391   Иначе
393     Записывает в FriendlyComponentName значение SComponentClassCombo::GetSanitizedComponentName(Entry)
396     Если (Entry->GetComponentClass() != USceneComponent::StaticClass() && Entry->GetComponentNameOverride().IsEmpty())
400       Объявляет — FString AssetName;
401       Объявляет — UObject* PreviousMatchingAsset = nullptr;
403       Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
404       Объявляет — USelection* Selection = GEditor->GetSelectedObjects();
405       Цикл — for(FSelectionIterator ObjectIter(*Selection); ObjectIter; ++ObjectIter)
407         Объявляет — UObject* Object = *ObjectIter;
408         Вызывает check(Object)
409         Объявляет — UClass* Class = Object->GetClass();
411         Объявляет — TArray<TSubclassOf<UActorComponent> > ComponentClasses = FComponentAssetBrokerage::GetComponentsForAsset(Object);
412         Цикл — for(int32 ComponentIndex = 0; ComponentIndex < ComponentClasses.Num(); ComponentIndex++)
414           Если (ComponentClasses[ComponentIndex]->IsChildOf(Entry->GetComponentClass()))
416             Если (AssetName.IsEmpty())
419               Записывает в AssetName значение Object->GetName()
420               Записывает в PreviousMatchingAsset значение Object
422             Иначе
426               Если (PreviousMatchingAsset != Object)
428                 Записывает в AssetName значение LOCTEXT("MultipleAssetsForComponentAnnotation", "Multiple Assets").ToString()
429                 Записывает в PreviousMatchingAsset значение Object
436       Если (!AssetName.IsEmpty())
438         Обновляет FriendlyComponentName операцией += с FString(" (") + AssetName + FString(")")
442 Возвращает FText::FromString(FriendlyComponentName)
```

<a id="sym-806446"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 445 · function

```
void SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList()
```

AST · строки 445–515

```
447 Вызывает ComponentClassList.Reset()
449 Объявляет — auto AddDCComp = [this](UClass* InClass) { TSharedPtr<FComponentClassComboEntry> Item = MakeShared<FComponentClassComboEntry>(InClass->GetName(), InClass, true, EComponentCreateAction::SpawnExistingClass); ComponentClassList.Add(Item); };
455 Объявляет — auto AddHeader = [this](const FString& Name) { TSharedPtr<FComponentClassComboEntry> Item = MakeShared<FComponentClassComboEntry>(Name); ComponentClassList.Add(Item); };
461 Объявляет — auto AddSep = [this]() { TSharedPtr<FComponentClassComboEntry> Item = MakeShared<FComponentClassComboEntry>(); ComponentClassList.Add(Item); };
467 Вызывает AddHeader("nDisplay Components")
468 Вызывает AddDCComp(UDisplayClusterXformComponent::StaticClass())
469 Вызывает AddDCComp(UDisplayClusterScreenComponent::StaticClass())
470 Вызывает AddDCComp(UDisplayClusterCameraComponent::StaticClass())
471 Вызывает AddDCComp(UDisplayClusterInFrustumFitCameraComponent::StaticClass())
473 Вызывает AddHeader("nDisplay ICVFX Components")
474 Вызывает AddDCComp(UDisplayClusterICVFXCameraComponent::StaticClass())
476 Вызывает AddHeader("nDisplay Display Device Components")
481 Объявляет — TArray<UClass*> DisplayDeviceClasses;
482 Вызывает GetDerivedClasses(UDisplayClusterDisplayDeviceBaseComponent::StaticClass(), DisplayDeviceClasses)
484 Перебор — for (UClass* Class : DisplayDeviceClasses)
486   Если (!Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
488     Вызывает AddDCComp(Class)
493 Объявляет — int32 CompIterationIdx = 0;
494 Перебор — for (const TSharedPtr<FComponentClassComboEntry>& Comp : *ComponentClassListPtr)
496   Если (CompIterationIdx++ == 0)
499     Переходит к следующей итерации — continue;
502   Если (Comp.IsValid())
504     Если (UClass* Class = Comp->GetComponentClass())
506       Если (Class->HasAnyClassFlags(CLASS_Abstract))
508         Переходит к следующей итерации — continue;
512     Вызывает ComponentClassList.AddUnique(Comp)
```

<a id="sym-806447"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList::__anone2c88e8e0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 450 · function

```
SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList::__anone2c88e8e0102(UClass* InClass)
```

Лямбда AST · строки 450–453

```
449 Захват лямбды — [this]
451 Объявляет — TSharedPtr<FComponentClassComboEntry> Item = MakeShared<FComponentClassComboEntry>(InClass->GetName(), InClass, true, EComponentCreateAction::SpawnExistingClass);
452 Вызывает ComponentClassList.Add(Item)
```

<a id="sym-806448"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList::__anone2c88e8e0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 456 · function

```
SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList::__anone2c88e8e0202(const FString& Name)
```

Лямбда AST · строки 456–459

```
455 Захват лямбды — [this]
457 Объявляет — TSharedPtr<FComponentClassComboEntry> Item = MakeShared<FComponentClassComboEntry>(Name);
458 Вызывает ComponentClassList.Add(Item)
```

<a id="sym-806449"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList::__anone2c88e8e0302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 462 · function

```
SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList::__anone2c88e8e0302()
```

Лямбда AST · строки 462–465

```
461 Захват лямбды — [this]
463 Объявляет — TSharedPtr<FComponentClassComboEntry> Item = MakeShared<FComponentClassComboEntry>();
464 Вызывает ComponentClassList.Add(Item)
```

<a id="sym-806450"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GetComponentToolTip

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.cpp, строка 517 · function

```
TSharedRef<SToolTip> SDisplayClusterConfiguratorComponentClassCombo::GetComponentToolTip(FComponentClassComboEntryPtr Entry) const
```

AST · строки 517–540

```
520 Если (Entry->GetComponentCreateAction() == EComponentCreateAction::CreateNewCPPClass)
522   Возвращает SNew(SToolTip) .Text(LOCTEXT("NewCPPComponentToolTip", "Create a custom actor component using C++"))
525 Иначе
525   Если (Entry->GetComponentCreateAction() == EComponentCreateAction::CreateNewBlueprintClass)
527     Возвращает SNew(SToolTip) .Text(LOCTEXT("NewBlueprintComponentToolTip", "Create a custom actor component using Blueprints"))
532 Если (const UClass* ComponentClass = Entry->GetComponentClass())
534   Возвращает FEditorClassUtils::GetTooltip(ComponentClass)
538 Возвращает SNew(SToolTip) .Text(FText::FromString(""))
```

<a id="sym-806451"></a>

## SDisplayClusterConfiguratorComponentClassCombo::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 14 · function

```
SDisplayClusterConfiguratorComponentClassCombo::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorComponentClassCombo)
```

AST · строки 14–16

```
15 Инициализирует — : _IncludeText(true)
16 Пустое тело функции.
```

<a id="sym-806452"></a>

## SDisplayClusterConfiguratorComponentClassCombo::SLATE_ATTRIBUTE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 18 · prototype

```
SDisplayClusterConfiguratorComponentClassCombo::SLATE_ATTRIBUTE(bool,IncludeText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-806453"></a>

## SDisplayClusterConfiguratorComponentClassCombo::~SDisplayClusterConfiguratorComponentClassCombo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 25 · prototype

```
SDisplayClusterConfiguratorComponentClassCombo::~SDisplayClusterConfiguratorComponentClassCombo()
```

[Разбор связанной реализации](symbols-0807.md#sym-806435)

<a id="sym-806454"></a>

## SDisplayClusterConfiguratorComponentClassCombo::ClearSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 28 · prototype

```
void SDisplayClusterConfiguratorComponentClassCombo::ClearSelection()
```

[Разбор связанной реализации](symbols-0807.md#sym-806436)

Комментарий исходника

```
Clear the current combo list selection
```

<a id="sym-806455"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateFilteredComponentList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 33 · prototype

```
void SDisplayClusterConfiguratorComponentClassCombo::GenerateFilteredComponentList()
```

[Разбор связанной реализации](symbols-0807.md#sym-806437)

Комментарий исходника

```
Updates the filtered list of component names.
```

<a id="sym-806456"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GetCurrentSearchString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 35 · prototype

```
FText SDisplayClusterConfiguratorComponentClassCombo::GetCurrentSearchString() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806438)

<a id="sym-806457"></a>

## SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 41 · prototype

```
void SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0807.md#sym-806439)

Комментарий исходника

```
Called when the user changes the text in the search box.
@param InSearchText The new search string.
```

<a id="sym-806458"></a>

## SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 44 · prototype

```
void SDisplayClusterConfiguratorComponentClassCombo::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0807.md#sym-806440)

Комментарий исходника

```
Callback when the user commits the text in the searchbox
```

<a id="sym-806459"></a>

## SDisplayClusterConfiguratorComponentClassCombo::OnAddComponentSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 46 · prototype

```
void SDisplayClusterConfiguratorComponentClassCombo::OnAddComponentSelectionChanged(FComponentClassComboEntryPtr InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0807.md#sym-806442)

<a id="sym-806460"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateAddComponentRow

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 48 · prototype

```
TSharedRef<ITableRow> SDisplayClusterConfiguratorComponentClassCombo::GenerateAddComponentRow(FComponentClassComboEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806443)

<a id="sym-806461"></a>

## SDisplayClusterConfiguratorComponentClassCombo::UpdateComponentClassList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 51 · prototype

```
void SDisplayClusterConfiguratorComponentClassCombo::UpdateComponentClassList()
```

[Разбор связанной реализации](symbols-0807.md#sym-806444)

Комментарий исходника

```
Update list of component classes
```

<a id="sym-806462"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 55 · prototype

```
void SDisplayClusterConfiguratorComponentClassCombo::GenerateComponentClassList()
```

[Разбор связанной реализации](symbols-0807.md#sym-806446)

Комментарий исходника

```
Generate the source component list to use for nDisplay.
```

<a id="sym-806463"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GetFriendlyComponentName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 57 · prototype

```
FText SDisplayClusterConfiguratorComponentClassCombo::GetFriendlyComponentName(FComponentClassComboEntryPtr Entry) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806445)

<a id="sym-806464"></a>

## SDisplayClusterConfiguratorComponentClassCombo::GetComponentToolTip

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SCSEditor/SDisplayClusterConfiguratorComponentCombo.h, строка 59 · prototype

```
TSharedRef<SToolTip> SDisplayClusterConfiguratorComponentClassCombo::GetComponentToolTip(FComponentClassComboEntryPtr Entry) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806450)

<a id="sym-806465"></a>

## SDisplayClusterConfiguratorViewBase::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SDisplayClusterConfiguratorViewBase.cpp, строка 8 · function

```
void SDisplayClusterConfiguratorViewBase::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 8–16

```
10 Записывает в ToolkitPtr значение InToolkit
12 Вызывает ConstructChildren( InArgs._Padding, InArgs._Content.Widget )
```

<a id="sym-806466"></a>

## SDisplayClusterConfiguratorViewBase::ConstructChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SDisplayClusterConfiguratorViewBase.cpp, строка 18 · function

```
void SDisplayClusterConfiguratorViewBase::ConstructChildren(const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 18–25

```
20 Операция — ChildSlot .Padding(InPadding) [ InContent ]
```

<a id="sym-806467"></a>

## SDisplayClusterConfiguratorViewBase::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SDisplayClusterConfiguratorViewBase.h, строка 18 · function

```
SDisplayClusterConfiguratorViewBase::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorViewBase)
```

AST · строки 18–21

```
19 Инициализирует — : _Padding(FMargin(0)) , _Content()
21 Пустое тело функции.
```

<a id="sym-806468"></a>

## SDisplayClusterConfiguratorViewBase::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SDisplayClusterConfiguratorViewBase.h, строка 30 · prototype

```
void SDisplayClusterConfiguratorViewBase::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0807.md#sym-806465)

<a id="sym-806469"></a>

## SDisplayClusterConfiguratorViewBase::ConstructChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/SDisplayClusterConfiguratorViewBase.h, строка 32 · prototype

```
void SDisplayClusterConfiguratorViewBase::ConstructChildren(const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806466)

<a id="sym-806470"></a>

## FDisplayClusterConfiguratorViewCluster::FDisplayClusterConfiguratorViewCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 30 · function

```
FDisplayClusterConfiguratorViewCluster::FDisplayClusterConfiguratorViewCluster(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 30–34

```
31 Инициализирует — : FDisplayClusterConfiguratorViewTree(InToolkit)
33 Записывает в TreeBuilder значение MakeShared<FDisplayClusterConfiguratorViewClusterBuilder>(InToolkit)
```

<a id="sym-806471"></a>

## FDisplayClusterConfiguratorViewCluster::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 36 · function

```
void FDisplayClusterConfiguratorViewCluster::PostUndo(bool bSuccess)
```

AST · строки 36–39

```
38 Вызывает ToolkitPtr.Pin()->ClusterChanged()
```

<a id="sym-806472"></a>

## FDisplayClusterConfiguratorViewCluster::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 41 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewCluster::CreateWidget()
```

AST · строки 41–46

```
43 Вызывает ToolkitPtr.Pin()->RegisterOnClusterChanged(IDisplayClusterConfiguratorBlueprintEditor::FOnClusterChangedDelegate::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::OnClusterChanged))
45 Возвращает FDisplayClusterConfiguratorViewTree::CreateWidget()
```

<a id="sym-806473"></a>

## FDisplayClusterConfiguratorViewCluster::ConstructColumns

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 48 · function

```
void FDisplayClusterConfiguratorViewCluster::ConstructColumns(TArray<SHeaderRow::FColumn::FArguments> & OutColumnArgs)
```

AST · строки 48–90

```
51 Вызывает OutColumnArgs.Add(SHeaderRow::Column(FDisplayClusterConfiguratorViewCluster::Columns::Host) .DefaultLabel(FText::GetEmpty()) .DefaultTooltip(LOCTEXT("HostColumn_ToolTip", "Host")) .FixedWidth(12) )
57 Вызывает OutColumnArgs.Add(SHeaderRow::Column(FDisplayClusterConfiguratorViewCluster::Columns::Visible) .DefaultLabel(LOCTEXT("VisibleColumn_Label", "Visible")) .FixedWidth(24) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(LOCTEXT("VisibleColumn_ToolTip", "Visible")) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Level.VisibleIcon16x")) ] )
73 Вызывает OutColumnArgs.Add(SHeaderRow::Column(FDisplayClusterConfiguratorViewCluster::Columns::Enabled) .DefaultLabel(LOCTEXT("EnabledColumn_Label", "Locked")) .FixedWidth(24) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(LOCTEXT("EnabledColumn_ToolTip", "Locked")) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("PropertyWindow.Locked")) ] )
89 Вызывает FDisplayClusterConfiguratorViewTree::ConstructColumns(OutColumnArgs)
```

<a id="sym-806474"></a>

## FDisplayClusterConfiguratorViewCluster::FillContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 92 · function

```
void FDisplayClusterConfiguratorViewCluster::FillContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 92–144

```
94 Объявляет — const FDisplayClusterConfiguratorCommands& ConfiguratorCommands = FDisplayClusterConfiguratorCommands::Get();
95 Объявляет — const FDisplayClusterConfiguratorTreeViewCommands& TreeViewCommands = FDisplayClusterConfiguratorTreeViewCommands::Get();
97 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
98 Если (SelectedTreeItems.Num() == 1)
100   Объявляет — UObject* SelectedObject = SelectedTreeItems[0]->GetObject();
101   Вызывает MenuBuilder.BeginSection("Add", LOCTEXT("AddSection", "Add"))
103   Если (SelectedObject->IsA<UDisplayClusterConfigurationCluster>() || SelectedObject->IsA<UDisplayClusterConfigurationHostDisplayData>())
105     Вызывает MenuBuilder.AddMenuEntry(ConfiguratorCommands.AddNewClusterNode)
107   Иначе
107     Если (SelectedObject->IsA<UDisplayClusterConfigurationClusterNode>())
109       Вызывает MenuBuilder.AddMenuEntry(ConfiguratorCommands.AddNewViewport)
112   Вызывает MenuBuilder.EndSection()
115 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditSection", "Edit"))
117 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut, "CutNode", LOCTEXT("CutNode", "Cut"), LOCTEXT("CutNodeToolTip", "Cuts the selected cluster node."))
118 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, "CopyNode", LOCTEXT("CopyNode", "Copy"), LOCTEXT("CopyCompToolTip", "Copies the selected cluster node."))
119 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste, "PasteNode", LOCTEXT("PasteNode", "Paste"), LOCTEXT("PasteCompToolTop", "Adds the copied cluster node."))
120 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate, "DuplicateNode", LOCTEXT("DuplicateNode", "Duplicate"), LOCTEXT("DuplicateCompToolTip", "Duplicates the selected cluster nodes."))
121 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, "DeleteNode", LOCTEXT("DeleteNode", "Delete"), LOCTEXT("DeleteCompToolTip", "Deletes the selected cluster nodes."))
122 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, "RenameNode", LOCTEXT("RenameNode", "Rename"), LOCTEXT("RenameCompToolTip", "Renames the selected cluster nodes."))
124 Вызывает MenuBuilder.EndSection()
126 Вызывает MenuBuilder.BeginSection("Visibility", LOCTEXT("VisibilitySection", "Visibility"))
128 Вызывает MenuBuilder.AddMenuEntry(TreeViewCommands.ShowSelected)
129 Вызывает MenuBuilder.AddMenuEntry(TreeViewCommands.HideSelected)
130 Вызывает MenuBuilder.AddMenuEntry(TreeViewCommands.ShowSelectedOnly)
131 Вызывает MenuBuilder.AddMenuEntry(TreeViewCommands.ShowAll)
133 Вызывает MenuBuilder.EndSection()
135 Если (SelectedTreeItems.Num() == 1)
137   Объявляет — UObject* SelectedObject = SelectedTreeItems[0]->GetObject();
138   Если (SelectedObject->IsA<UDisplayClusterConfigurationClusterNode>())
140     Вызывает MenuBuilder.AddSeparator()
141     Вызывает MenuBuilder.AddMenuEntry(TreeViewCommands.SetAsPrimary)
```

<a id="sym-806475"></a>

## FDisplayClusterConfiguratorViewCluster::BindPinnableCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 146 · function

```
void FDisplayClusterConfiguratorViewCluster::BindPinnableCommands(FUICommandList_Pinnable & CommandList)
```

AST · строки 146–229

```
148 Вызывает CommandList.MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanCutSelectedNodes) )
154 Вызывает CommandList.MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanCopySelectedNodes) )
160 Вызывает CommandList.MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::PasteNodes), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanPasteNodes) )
166 Вызывает CommandList.MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::DuplicateSelectedNodes), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanDuplicateSelectedNodes) )
172 Вызывает CommandList.MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanDeleteSelectedNodes) )
178 Вызывает CommandList.MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::RenameSelectedNode), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanRenameSelectedNode) )
184 Объявляет — const FDisplayClusterConfiguratorCommands& ConfiguratorCommands = FDisplayClusterConfiguratorCommands::Get();
185 Объявляет — const FDisplayClusterConfiguratorTreeViewCommands& TreeViewCommands = FDisplayClusterConfiguratorTreeViewCommands::Get();
186 Объявляет — const FVector2D DefaultPresetSize = FVector2D(1920, 1080);
189 Вызывает CommandList.MapAction( ConfiguratorCommands.AddNewClusterNode, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::AddNewClusterNode, DefaultPresetSize), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanAddNewClusterNode) )
195 Вызывает CommandList.MapAction( ConfiguratorCommands.AddNewViewport, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::AddNewViewport, DefaultPresetSize), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanAddNewViewport) )
201 Вызывает CommandList.MapAction( TreeViewCommands.ShowSelected, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::ShowSelected), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanShowSelected) )
207 Вызывает CommandList.MapAction( TreeViewCommands.HideSelected, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::HideSelected), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanHideSelected) )
213 Вызывает CommandList.MapAction( TreeViewCommands.ShowSelectedOnly, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::ShowSelectedOnly), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanShowSelectedOnly) )
219 Вызывает CommandList.MapAction( TreeViewCommands.ShowAll, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::ShowAll) )
224 Вызывает CommandList.MapAction( TreeViewCommands.SetAsPrimary, FExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::SetAsPrimary), FCanExecuteAction::CreateSP(this, &FDisplayClusterConfiguratorViewCluster::CanSetAsPrimary) )
```

<a id="sym-806476"></a>

## FDisplayClusterConfiguratorViewCluster::FillAddNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 231 · function

```
void FDisplayClusterConfiguratorViewCluster::FillAddNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 231–237

```
233 Объявляет — const FDisplayClusterConfiguratorCommands& ConfiguratorCommands = FDisplayClusterConfiguratorCommands::Get();
235 Вызывает MenuBuilder.AddMenuEntry(ConfiguratorCommands.AddNewClusterNode)
236 Вызывает MenuBuilder.AddMenuEntry(ConfiguratorCommands.AddNewViewport)
```

<a id="sym-806477"></a>

## FDisplayClusterConfiguratorViewCluster::GetCornerText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 239 · function

```
FText FDisplayClusterConfiguratorViewCluster::GetCornerText() const
```

Возвращает результат LOCTEXT с аргументами "CornerText", "STEP 2". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LOCTEXT("CornerText", "STEP 2")
```

<a id="sym-806478"></a>

## FDisplayClusterConfiguratorViewCluster::OnClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 244 · function

```
void FDisplayClusterConfiguratorViewCluster::OnClusterChanged()
```

AST · строки 244–248

```
246 Вызывает ClearSelection()
247 Вызывает ViewTree->Refresh()
```

<a id="sym-806479"></a>

## FDisplayClusterConfiguratorViewCluster::CutSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 250 · function

```
void FDisplayClusterConfiguratorViewCluster::CutSelectedNodes()
```

AST · строки 250–254

```
252 Вызывает CopySelectedNodes()
253 Вызывает DeleteSelectedNodes()
```

<a id="sym-806480"></a>

## FDisplayClusterConfiguratorViewCluster::CanCutSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 256 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanCutSelectedNodes() const
```

AST · строки 256–269

```
258 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
260 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
262   Если (TreeItem->CanDuplicateItem() && TreeItem->CanDeleteItem())
264     Возвращает true
268 Возвращает false
```

<a id="sym-806481"></a>

## FDisplayClusterConfiguratorViewCluster::CopySelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 271 · function

```
void FDisplayClusterConfiguratorViewCluster::CopySelectedNodes()
```

AST · строки 271–285

```
273 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
275 Объявляет — TArray<UObject*> ObjectsToCopy;
276 Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& TreeItem : SelectedTreeItems)
278   Если (TreeItem->CanDuplicateItem())
280     Вызывает ObjectsToCopy.Add(TreeItem->GetObject())
284 Вызывает UE::DisplayClusterConfiguratorClusterEditorUtils::CopyClusterItemsToClipboard(ObjectsToCopy)
```

<a id="sym-806482"></a>

## FDisplayClusterConfiguratorViewCluster::CanCopySelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 287 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanCopySelectedNodes() const
```

AST · строки 287–300

```
289 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
291 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
293   Если (TreeItem->CanDuplicateItem())
295     Возвращает true
299 Возвращает false
```

<a id="sym-806483"></a>

## FDisplayClusterConfiguratorViewCluster::PasteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 302 · function

```
void FDisplayClusterConfiguratorViewCluster::PasteNodes()
```

AST · строки 302–346

```
304 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
305 Объявляет — TArray<UObject*> TargetObjects;
306 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
308   Вызывает TargetObjects.Add(TreeItem->GetObject())
311 Объявляет — int32 NumClusterItems;
312 Если (UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard(TargetObjects, NumClusterItems))
314   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("PasteClusterItems", "Paste Cluster {0}|plural(one=Item, other=Items)"), NumClusterItems));
316   Объявляет — TArray<UObject*> PastedObjects = UE::DisplayClusterConfiguratorClusterEditorUtils::PasteClusterItemsFromClipboard(TargetObjects);
317   Если (PastedObjects.Num() > 0)
321     Вызывает GetEditorData()->MarkPackageDirty()
322     Вызывает ToolkitPtr.Pin()->ClusterChanged()
326     Вызывает ClearSelection()
328     Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> AllItems = ViewTree->GetAllItemsFlattened();
329     Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> CopiedItems;
331     Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : AllItems)
333       Если (PastedObjects.Contains(Item->GetObject()))
335         Вызывает CopiedItems.Add(Item)
339     Вызывает SetSelectedItems(CopiedItems)
341   Иначе
343     Вызывает Transaction.Cancel()
```

<a id="sym-806484"></a>

## FDisplayClusterConfiguratorViewCluster::CanPasteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 348 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanPasteNodes() const
```

AST · строки 348–359

```
350 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
351 Объявляет — TArray<UObject*> TargetObjects;
352 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
354   Вызывает TargetObjects.Add(TreeItem->GetObject())
357 Объявляет — int32 NumClusterItems;
358 Возвращает UE::DisplayClusterConfiguratorClusterEditorUtils::CanPasteClusterItemsFromClipboard(TargetObjects, NumClusterItems)
```

<a id="sym-806485"></a>

## FDisplayClusterConfiguratorViewCluster::DuplicateSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 361 · function

```
void FDisplayClusterConfiguratorViewCluster::DuplicateSelectedNodes()
```

AST · строки 361–365

```
363 Вызывает CopySelectedNodes()
364 Вызывает PasteNodes()
```

<a id="sym-806486"></a>

## FDisplayClusterConfiguratorViewCluster::CanDuplicateSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 367 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanDuplicateSelectedNodes() const
```

Возвращает результат CanCopySelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает CanCopySelectedNodes()
```

<a id="sym-806487"></a>

## FDisplayClusterConfiguratorViewCluster::DeleteSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 372 · function

```
void FDisplayClusterConfiguratorViewCluster::DeleteSelectedNodes()
```

AST · строки 372–397

```
374 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
376 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("DeleteClusterNodes", "Remove Cluster {0}|plural(one=Node, other=Nodes)"), SelectedTreeItems.Num()));
378 Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& TreeItem : SelectedTreeItems)
380   Если (TreeItem->CanDeleteItem())
382     Вызывает TreeItem->DeleteItem()
388 Вызывает GetEditorData()->MarkPackageDirty()
389 Объявляет — constexpr bool bStructureChange = true;
390 Вызывает ToolkitPtr.Pin()->ClusterChanged(bStructureChange)
393 Вызывает ClearSelection()
395 Объявляет — TArray<UObject*> Selection;
396 Вызывает ToolkitPtr.Pin()->SelectObjects(Selection)
```

<a id="sym-806488"></a>

## FDisplayClusterConfiguratorViewCluster::CanDeleteSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 399 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanDeleteSelectedNodes() const
```

AST · строки 399–412

```
401 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
403 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
405   Если (TreeItem->CanDeleteItem())
407     Возвращает true
411 Возвращает false
```

<a id="sym-806489"></a>

## FDisplayClusterConfiguratorViewCluster::RenameSelectedNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 414 · function

```
void FDisplayClusterConfiguratorViewCluster::RenameSelectedNode()
```

AST · строки 414–422

```
416 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
418 Если (SelectedTreeItems.Num() == 1)
420   Вызывает SelectedTreeItems[0]->RequestRename()
```

<a id="sym-806490"></a>

## FDisplayClusterConfiguratorViewCluster::CanRenameSelectedNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 424 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanRenameSelectedNode() const
```

AST · строки 424–434

```
426 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
428 Если (SelectedTreeItems.Num() == 1)
430   Возвращает SelectedTreeItems[0]->CanRenameItem()
433 Возвращает false
```

<a id="sym-806491"></a>

## FDisplayClusterConfiguratorViewCluster::SetAsPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 436 · function

```
void FDisplayClusterConfiguratorViewCluster::SetAsPrimary()
```

AST · строки 436–452

```
438 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
440 Если (SelectedTreeItems.Num() == 1)
442   Если (UDisplayClusterConfigurationClusterNode* ClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(SelectedTreeItems[0]->GetObject()))
444     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPrimaryNode", "Set Primary Node"));
446     Если (!UE::DisplayClusterConfiguratorClusterUtils::SetClusterNodeAsPrimary(ClusterNode))
448       Вызывает Transaction.Cancel()
```

<a id="sym-806492"></a>

## FDisplayClusterConfiguratorViewCluster::HideSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 454 · function

```
void FDisplayClusterConfiguratorViewCluster::HideSelected()
```

AST · строки 454–465

```
456 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
458 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
460   Если (TreeItem->CanHideItem())
462     Вызывает TreeItem->SetItemHidden(true)
```

<a id="sym-806493"></a>

## FDisplayClusterConfiguratorViewCluster::CanHideSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 467 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanHideSelected() const
```

AST · строки 467–480

```
469 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
471 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
473   Если (TreeItem->CanHideItem())
475     Возвращает true
479 Возвращает false
```

<a id="sym-806494"></a>

## FDisplayClusterConfiguratorViewCluster::ShowSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 482 · function

```
void FDisplayClusterConfiguratorViewCluster::ShowSelected()
```

AST · строки 482–493

```
484 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
486 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
488   Если (TreeItem->CanHideItem())
490     Вызывает TreeItem->SetItemHidden(false)
```

<a id="sym-806495"></a>

## FDisplayClusterConfiguratorViewCluster::CanShowSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 495 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanShowSelected() const
```

Возвращает результат CanHideSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает CanHideSelected()
```

<a id="sym-806496"></a>

## FDisplayClusterConfiguratorViewCluster::ShowSelectedOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 500 · function

```
void FDisplayClusterConfiguratorViewCluster::ShowSelectedOnly()
```

AST · строки 500–520

```
502 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> AllTreeItems = ViewTree->GetAllItemsFlattened();
503 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
505 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : AllTreeItems)
507   Если (TreeItem->CanHideItem())
509     Вызывает TreeItem->SetItemHidden(true)
513 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : SelectedTreeItems)
515   Если (TreeItem->CanHideItem())
517     Вызывает TreeItem->SetItemHidden(false)
```

<a id="sym-806497"></a>

## FDisplayClusterConfiguratorViewCluster::CanShowSelectedOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 522 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanShowSelectedOnly() const
```

Возвращает результат CanHideSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает CanHideSelected()
```

<a id="sym-806498"></a>

## FDisplayClusterConfiguratorViewCluster::ShowAll

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 527 · function

```
void FDisplayClusterConfiguratorViewCluster::ShowAll()
```

AST · строки 527–538

```
529 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> AllTreeItems = ViewTree->GetAllItemsFlattened();
531 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : AllTreeItems)
533   Если (TreeItem->CanHideItem())
535     Вызывает TreeItem->SetItemHidden(false)
```

<a id="sym-806499"></a>

## FDisplayClusterConfiguratorViewCluster::CanSetAsPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 540 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanSetAsPrimary() const
```

AST · строки 540–559

```
542 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
544 Если (SelectedTreeItems.Num() == 1)
546   Если (const UDisplayClusterConfigurationClusterNode* ClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(SelectedTreeItems[0]->GetObject()))
548     Объявляет — UDisplayClusterConfigurationCluster* Cluster = ToolkitPtr.Pin()->GetEditorData()->Cluster;
549     Объявляет — const FString PrimaryNodeId = Cluster->PrimaryNode.Id;
551     Если (!Cluster->Nodes.Contains(PrimaryNodeId) || Cluster->Nodes[PrimaryNodeId] != ClusterNode)
553       Возвращает true
558 Возвращает false
```

<a id="sym-806500"></a>

## FDisplayClusterConfiguratorViewCluster::AddNewClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 561 · function

```
void FDisplayClusterConfiguratorViewCluster::AddNewClusterNode(FVector2D PresetSize)
```

AST · строки 561–604

```
563 Объявляет — const TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
564 Объявляет — UDisplayClusterConfigurationCluster* Cluster = Toolkit->GetEditorData()->Cluster;
565 Объявляет — const FDisplayClusterConfigurationRectangle PresetRect = FDisplayClusterConfigurationRectangle(0, 0, PresetSize.X, PresetSize.Y);
567 Объявляет — FString HostAddress = NDISPLAY_DEFAULT_CLUSTER_HOST;
568 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
569 Если (SelectedTreeItems.Num() == 1)
571   Объявляет — UObject* SelectedObject = SelectedTreeItems[0]->GetObject();
572   Если (UDisplayClusterConfigurationHostDisplayData* HostData = Cast<UDisplayClusterConfigurationHostDisplayData>(SelectedObject))
574     Записывает в HostAddress значение UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost(HostData)
578 Объявляет — TSharedPtr<FScopedTransaction> Transaction;
579 Если (UDisplayClusterConfigurationClusterNode* NewNode = UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewClusterNodeFromDialog(Toolkit.ToSharedRef(), Cluster, PresetRect, Transaction, HostAddress))
583   Вызывает Toolkit->GetEditorData()->MarkPackageDirty()
584   Вызывает Toolkit->ClusterChanged()
588   Вызывает ClearSelection()
590   Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> AllTreeItems = ViewTree->GetAllItemsFlattened();
591   Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> TreeItemsToSelect;
593   Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& TreeItem : AllTreeItems)
595     Если (NewNode == TreeItem->GetObject())
597       Вызывает TreeItemsToSelect.Add(TreeItem)
598       Выходит из ближайшего цикла или switch — break;
602   Вызывает SetSelectedItems(TreeItemsToSelect)
```

<a id="sym-806501"></a>

## FDisplayClusterConfiguratorViewCluster::CanAddNewClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 606 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanAddNewClusterNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 606–609

```
608 Возвращает true
```

<a id="sym-806502"></a>

## FDisplayClusterConfiguratorViewCluster::AddNewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 611 · function

```
void FDisplayClusterConfiguratorViewCluster::AddNewViewport(FVector2D PresetSize)
```

AST · строки 611–656

```
613 Объявляет — UDisplayClusterConfigurationClusterNode* SelectedClusterNode = nullptr;
614 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems = ViewTree->GetSelectedItems();
615 Если (SelectedTreeItems.Num() == 1)
617   Если (UDisplayClusterConfigurationClusterNode* ClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(SelectedTreeItems[0]->GetObject()))
619     Записывает в SelectedClusterNode значение ClusterNode
621   Иначе
621     Если (UDisplayClusterConfigurationViewport* Viewport = Cast<UDisplayClusterConfigurationViewport>(SelectedTreeItems[0]->GetObject()))
623       Объявляет — UDisplayClusterConfigurationClusterNode* ParentClusterNode = Cast<UDisplayClusterConfigurationClusterNode>(SelectedTreeItems[0]->GetParent()->GetObject());
624       Записывает в SelectedClusterNode значение ParentClusterNode
628 Объявляет — const TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
629 Объявляет — const FDisplayClusterConfigurationRectangle PresetRect = FDisplayClusterConfigurationRectangle(0, 0, PresetSize.X, PresetSize.Y);
630 Объявляет — TSharedPtr<FScopedTransaction> Transaction;
631 Если (const UDisplayClusterConfigurationViewport* NewViewport = UE::DisplayClusterConfiguratorClusterEditorUtils::CreateNewViewportFromDialog(Toolkit.ToSharedRef(), SelectedClusterNode, PresetRect, Transaction))
635   Вызывает Toolkit->GetEditorData()->MarkPackageDirty()
636   Вызывает Toolkit->ClusterChanged()
640   Вызывает ClearSelection()
642   Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> AllTreeItems = ViewTree->GetAllItemsFlattened();
643   Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> TreeItemsToSelect;
645   Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& TreeItem : AllTreeItems)
647     Если (NewViewport == TreeItem->GetObject())
649       Вызывает TreeItemsToSelect.Add(TreeItem)
650       Выходит из ближайшего цикла или switch — break;
654   Вызывает SetSelectedItems(TreeItemsToSelect)
```

<a id="sym-806503"></a>

## FDisplayClusterConfiguratorViewCluster::CanAddNewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.cpp, строка 658 · function

```
bool FDisplayClusterConfiguratorViewCluster::CanAddNewViewport() const
```

Возвращает результат UE::DisplayClusterConfiguratorClusterEditorUtils::CanAddNewViewportToToolkit с аргументами ToolkitPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–662

```
661 Возвращает UE::DisplayClusterConfiguratorClusterEditorUtils::CanAddNewViewportToToolkit(ToolkitPtr)
```

<a id="sym-806504"></a>

## FDisplayClusterConfiguratorViewCluster::FDisplayClusterConfiguratorViewCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 21 · prototype

```
FDisplayClusterConfiguratorViewCluster::FDisplayClusterConfiguratorViewCluster(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & Toolkit)
```

[Разбор связанной реализации](symbols-0807.md#sym-806470)

<a id="sym-806505"></a>

## FDisplayClusterConfiguratorViewCluster::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 24 · prototype

```
void FDisplayClusterConfiguratorViewCluster::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0807.md#sym-806471)

Комментарий исходника

```
~ Begin FEditorUndoClient interface
```

<a id="sym-806506"></a>

## FDisplayClusterConfiguratorViewCluster::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 28 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewCluster::CreateWidget()
```

[Разбор связанной реализации](symbols-0807.md#sym-806472)

Комментарий исходника

```
~ Begin FDisplayClusterConfiguratorViewTree interface
```

<a id="sym-806507"></a>

## FDisplayClusterConfiguratorViewCluster::ConstructColumns

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 29 · prototype

```
void FDisplayClusterConfiguratorViewCluster::ConstructColumns(TArray<SHeaderRow::FColumn::FArguments> & OutColumnArgs)
```

[Разбор связанной реализации](symbols-0807.md#sym-806473)

<a id="sym-806508"></a>

## FDisplayClusterConfiguratorViewCluster::FillContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 31 · prototype

```
void FDisplayClusterConfiguratorViewCluster::FillContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0807.md#sym-806474)

<a id="sym-806509"></a>

## FDisplayClusterConfiguratorViewCluster::BindPinnableCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 32 · prototype

```
void FDisplayClusterConfiguratorViewCluster::BindPinnableCommands(FUICommandList_Pinnable & CommandList)
```

[Разбор связанной реализации](symbols-0807.md#sym-806475)

<a id="sym-806510"></a>

## FDisplayClusterConfiguratorViewCluster::ShowAddNewButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 33 · function

```
bool FDisplayClusterConfiguratorViewCluster::ShowAddNewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-806511"></a>

## FDisplayClusterConfiguratorViewCluster::FillAddNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 34 · prototype

```
void FDisplayClusterConfiguratorViewCluster::FillAddNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0807.md#sym-806476)

<a id="sym-806512"></a>

## FDisplayClusterConfiguratorViewCluster::GetCornerText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 35 · prototype

```
FText FDisplayClusterConfiguratorViewCluster::GetCornerText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806477)

<a id="sym-806513"></a>

## FDisplayClusterConfiguratorViewCluster::OnClusterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 39 · prototype

```
void FDisplayClusterConfiguratorViewCluster::OnClusterChanged()
```

[Разбор связанной реализации](symbols-0807.md#sym-806478)

<a id="sym-806514"></a>

## FDisplayClusterConfiguratorViewCluster::CutSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 41 · prototype

```
void FDisplayClusterConfiguratorViewCluster::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806479)

<a id="sym-806515"></a>

## FDisplayClusterConfiguratorViewCluster::CanCutSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 42 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanCutSelectedNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806480)

<a id="sym-806516"></a>

## FDisplayClusterConfiguratorViewCluster::CopySelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 44 · prototype

```
void FDisplayClusterConfiguratorViewCluster::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806481)

<a id="sym-806517"></a>

## FDisplayClusterConfiguratorViewCluster::CanCopySelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 45 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanCopySelectedNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806482)

<a id="sym-806518"></a>

## FDisplayClusterConfiguratorViewCluster::PasteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 47 · prototype

```
void FDisplayClusterConfiguratorViewCluster::PasteNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806483)

<a id="sym-806519"></a>

## FDisplayClusterConfiguratorViewCluster::CanPasteNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 48 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806484)

<a id="sym-806520"></a>

## FDisplayClusterConfiguratorViewCluster::DuplicateSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 50 · prototype

```
void FDisplayClusterConfiguratorViewCluster::DuplicateSelectedNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806485)

<a id="sym-806521"></a>

## FDisplayClusterConfiguratorViewCluster::CanDuplicateSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 51 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanDuplicateSelectedNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806486)

<a id="sym-806522"></a>

## FDisplayClusterConfiguratorViewCluster::DeleteSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 53 · prototype

```
void FDisplayClusterConfiguratorViewCluster::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0807.md#sym-806487)

<a id="sym-806523"></a>

## FDisplayClusterConfiguratorViewCluster::CanDeleteSelectedNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 54 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanDeleteSelectedNodes() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806488)

<a id="sym-806524"></a>

## FDisplayClusterConfiguratorViewCluster::RenameSelectedNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 56 · prototype

```
void FDisplayClusterConfiguratorViewCluster::RenameSelectedNode()
```

[Разбор связанной реализации](symbols-0807.md#sym-806489)

<a id="sym-806525"></a>

## FDisplayClusterConfiguratorViewCluster::CanRenameSelectedNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 57 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanRenameSelectedNode() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806490)

<a id="sym-806526"></a>

## FDisplayClusterConfiguratorViewCluster::HideSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 59 · prototype

```
void FDisplayClusterConfiguratorViewCluster::HideSelected()
```

[Разбор связанной реализации](symbols-0807.md#sym-806492)

<a id="sym-806527"></a>

## FDisplayClusterConfiguratorViewCluster::CanHideSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 60 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanHideSelected() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806493)

<a id="sym-806528"></a>

## FDisplayClusterConfiguratorViewCluster::ShowSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 62 · prototype

```
void FDisplayClusterConfiguratorViewCluster::ShowSelected()
```

[Разбор связанной реализации](symbols-0807.md#sym-806494)

<a id="sym-806529"></a>

## FDisplayClusterConfiguratorViewCluster::CanShowSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 63 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanShowSelected() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806495)

<a id="sym-806530"></a>

## FDisplayClusterConfiguratorViewCluster::ShowSelectedOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 65 · prototype

```
void FDisplayClusterConfiguratorViewCluster::ShowSelectedOnly()
```

[Разбор связанной реализации](symbols-0807.md#sym-806496)

<a id="sym-806531"></a>

## FDisplayClusterConfiguratorViewCluster::CanShowSelectedOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 66 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanShowSelectedOnly() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806497)

<a id="sym-806532"></a>

## FDisplayClusterConfiguratorViewCluster::ShowAll

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 68 · prototype

```
void FDisplayClusterConfiguratorViewCluster::ShowAll()
```

[Разбор связанной реализации](symbols-0807.md#sym-806498)

<a id="sym-806533"></a>

## FDisplayClusterConfiguratorViewCluster::SetAsPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 70 · prototype

```
void FDisplayClusterConfiguratorViewCluster::SetAsPrimary()
```

[Разбор связанной реализации](symbols-0807.md#sym-806491)

<a id="sym-806534"></a>

## FDisplayClusterConfiguratorViewCluster::CanSetAsPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 71 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanSetAsPrimary() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806499)

<a id="sym-806535"></a>

## FDisplayClusterConfiguratorViewCluster::AddNewClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 73 · prototype

```
void FDisplayClusterConfiguratorViewCluster::AddNewClusterNode(FVector2D PresetSize)
```

[Разбор связанной реализации](symbols-0807.md#sym-806500)

<a id="sym-806536"></a>

## FDisplayClusterConfiguratorViewCluster::CanAddNewClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 74 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanAddNewClusterNode() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806501)

<a id="sym-806537"></a>

## FDisplayClusterConfiguratorViewCluster::AddNewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 76 · prototype

```
void FDisplayClusterConfiguratorViewCluster::AddNewViewport(FVector2D PresetSize)
```

[Разбор связанной реализации](symbols-0807.md#sym-806502)

<a id="sym-806538"></a>

## FDisplayClusterConfiguratorViewCluster::CanAddNewViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewCluster.h, строка 77 · prototype

```
bool FDisplayClusterConfiguratorViewCluster::CanAddNewViewport() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806503)

<a id="sym-806539"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::FDisplayClusterConfiguratorViewClusterBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.cpp, строка 17 · function

```
FDisplayClusterConfiguratorViewClusterBuilder::FDisplayClusterConfiguratorViewClusterBuilder(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 17–20

```
18 Инициализирует — : FDisplayClusterConfiguratorTreeBuilder(InToolkit)
19 Пустое тело функции.
```

<a id="sym-806540"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.cpp, строка 22 · function

```
void FDisplayClusterConfiguratorViewClusterBuilder::Build(FDisplayClusterConfiguratorTreeBuilderOutput & Output)
```

AST · строки 22–34

```
24 Если (UDisplayClusterConfigurationData* EditorDataPtr = ConfiguratorTreePtr.Pin()->GetEditorData())
26   Если (UDisplayClusterConfigurationData* Config = ToolkitPtr.Pin()->GetConfig())
28     Если (Config->Cluster != nullptr)
30       Вызывает AddCluster(Output, Config, Config->Cluster)
```

<a id="sym-806541"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::AddCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.cpp, строка 36 · function

```
void FDisplayClusterConfiguratorViewClusterBuilder::AddCluster(FDisplayClusterConfiguratorTreeBuilderOutput & Output,UDisplayClusterConfigurationData * InConfig,UObject * InObjectToEdit)
```

AST · строки 36–44

```
38 Объявляет — FName ParentName = NAME_None;
39 Объявляет — const FName NodeName = "Cluster";
40 Объявляет — TSharedRef<IDisplayClusterConfiguratorTreeItem> DisplayNode = MakeShared<FDisplayClusterConfiguratorTreeItemCluster>(NodeName, ConfiguratorTreePtr.Pin().ToSharedRef(), ToolkitPtr.Pin().ToSharedRef(), InObjectToEdit, "DisplayClusterConfigurator.TreeItems.Cluster", true);
41 Вызывает Output.Add(DisplayNode, ParentName, FDisplayClusterConfiguratorTreeItem::GetTypeId())
43 Вызывает AddClusterNodes(Output, InConfig, InObjectToEdit)
```

<a id="sym-806542"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::AddClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.cpp, строка 46 · function

```
void FDisplayClusterConfiguratorViewClusterBuilder::AddClusterNodes(FDisplayClusterConfiguratorTreeBuilderOutput & Output,UDisplayClusterConfigurationData * InConfig,UObject * InObjectToEdit)
```

AST · строки 46–103

```
50 Если (!IsValid(InConfig) || !IsValid(InConfig->Cluster))
52   Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Cannot build the cluster tree: the %ls is null or pending kill. " "Recompile and save the nDisplay config to clear this.", !IsValid(InConfig) ? TEXT("config data") : TEXT("cluster"))
57   Завершает вызов без значения
60 Объявляет — TMap<FString, TMap<FString, UDisplayClusterConfigurationClusterNode*>> SortedClusterNodes;
61 Вызывает UE::DisplayClusterConfiguratorClusterUtils::SortClusterNodesByHost(InConfig->Cluster->Nodes, SortedClusterNodes)
63 Перебор — for (const auto& HostPair : SortedClusterNodes)
65   Объявляет — UDisplayClusterConfigurationHostDisplayData* DisplayData = UE::DisplayClusterConfiguratorClusterUtils::FindOrCreateHostDisplayData(InConfig->Cluster, HostPair.Key);
66   Если (!DisplayData)
68     Переходит к следующей итерации — continue;
71   Объявляет — const FName HostParentName = "Cluster";
72   Объявляет — const FName HostNodeName = *DisplayData->HostName.ToString();
73   Объявляет — TSharedRef<IDisplayClusterConfiguratorTreeItem> HostDisplayNode = MakeShared<FDisplayClusterConfiguratorTreeItemHost>(HostNodeName, ConfiguratorTreePtr.Pin().ToSharedRef(), ToolkitPtr.Pin().ToSharedRef(), DisplayData);
74   Вызывает Output.Add(HostDisplayNode, HostParentName, FDisplayClusterConfiguratorTreeItemCluster::GetTypeId())
78   Перебор — for (const auto& Node : HostPair.Value)
80     Объявляет — const FName ParentName = *HostPair.Key;
81     Объявляет — const FName NodeName = *Node.Key;
82     Объявляет — TSharedRef<IDisplayClusterConfiguratorTreeItem> DisplayNode = MakeShared<FDisplayClusterConfiguratorTreeItemClusterNode>(NodeName, ConfiguratorTreePtr.Pin().ToSharedRef(), ToolkitPtr.Pin().ToSharedRef(), Node.Value, DisplayData);
83     Вызывает Output.Add(DisplayNode, ParentName, FDisplayClusterConfiguratorTreeItemHost::GetTypeId())
85     Перебор — for (const auto& Viewport : Node.Value->Viewports)
89       Если (!IsValid(Viewport.Value) || Viewport.Key.IsEmpty())
91         Вызывает UE_LOGF(DisplayClusterConfiguratorLog, Warning, "Viewport '%ls' on cluster node '%ls' could not be resolved and was left out of " "the cluster tree. Recompile and save the nDisplay config to clear this.", *Viewport.Key, *Node.Key)
96         Переходит к следующей итерации — continue;
99       Вызывает AddClusterNodeViewport(Output, InConfig, Viewport.Key, Node.Key, Viewport.Value)
```

<a id="sym-806543"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::AddClusterNodeViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.cpp, строка 105 · function

```
void FDisplayClusterConfiguratorViewClusterBuilder::AddClusterNodeViewport(FDisplayClusterConfiguratorTreeBuilderOutput & Output,UDisplayClusterConfigurationData * InConfig,const FString & NodeId,const FString & ParentNodeId,UObject * InObjectToEdit)
```

AST · строки 105–111

```
107 Объявляет — const FName ParentName = *ParentNodeId;
108 Объявляет — const FName NodeName = *NodeId;
109 Объявляет — TSharedRef<IDisplayClusterConfiguratorTreeItem> DisplayNode = MakeShared<FDisplayClusterConfiguratorTreeItemViewport>(NodeName, ConfiguratorTreePtr.Pin().ToSharedRef(), ToolkitPtr.Pin().ToSharedRef(), InObjectToEdit);
110 Вызывает Output.Add(DisplayNode, ParentName, FDisplayClusterConfiguratorTreeItemClusterNode::GetTypeId())
```

<a id="sym-806544"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::FDisplayClusterConfiguratorViewClusterBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.h, строка 13 · prototype

```
FDisplayClusterConfiguratorViewClusterBuilder::FDisplayClusterConfiguratorViewClusterBuilder(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0807.md#sym-806539)

<a id="sym-806545"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::Build

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.h, строка 16 · prototype

```
void FDisplayClusterConfiguratorViewClusterBuilder::Build(FDisplayClusterConfiguratorTreeBuilderOutput & Output)
```

[Разбор связанной реализации](symbols-0807.md#sym-806540)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorTreeBuilder Interface
```

<a id="sym-806546"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::AddCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.h, строка 20 · prototype

```
void FDisplayClusterConfiguratorViewClusterBuilder::AddCluster(FDisplayClusterConfiguratorTreeBuilderOutput & Output,UDisplayClusterConfigurationData * InConfigurationTempConfig,UObject * InObjectToEdit)
```

[Разбор связанной реализации](symbols-0807.md#sym-806541)

<a id="sym-806547"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::AddClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.h, строка 21 · prototype

```
void FDisplayClusterConfiguratorViewClusterBuilder::AddClusterNodes(FDisplayClusterConfiguratorTreeBuilderOutput & Output,UDisplayClusterConfigurationData * InConfigurationTempConfig,UObject * InObjectToEdit)
```

[Разбор связанной реализации](symbols-0807.md#sym-806542)

<a id="sym-806548"></a>

## FDisplayClusterConfiguratorViewClusterBuilder::AddClusterNodeViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/DisplayClusterConfiguratorViewClusterBuilder.h, строка 22 · prototype

```
void FDisplayClusterConfiguratorViewClusterBuilder::AddClusterNodeViewport(FDisplayClusterConfiguratorTreeBuilderOutput & Output,UDisplayClusterConfigurationData * InConfigurationTempConfig,const FString & NodeId,const FString & ParentNodeId,UObject * InObjectToEdit)
```

[Разбор связанной реализации](symbols-0807.md#sym-806543)

<a id="sym-806549"></a>

## SToggleStateButton::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 20 · function

```
SToggleStateButton::SLATE_BEGIN_ARGS(SToggleStateButton)
```

AST · строки 20–22

```
21 Инициализирует — : _ToggleState(false)
22 Пустое тело функции.
```

<a id="sym-806550"></a>

## SToggleStateButton::SLATE_ATTRIBUTE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 23 · function

```
SToggleStateButton::SLATE_ATTRIBUTE(const FSlateBrush *,ToggleOnImage)
```

Границы Ctags · строки 23–53

```
31 Записывает в ToggleOnImageAttribute значение InArgs._ToggleOnImage
32 Записывает в ToggleOffImageAttribute значение InArgs._ToggleOffImage
33 Записывает в ToggleStateAttribute значение InArgs._ToggleState
35 Записывает в OnToggled значение InArgs._OnToggled
37 Операция — ChildSlot [ SNew(SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(InArgs._ToolTipText) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SToggleStateButton::OnButtonClicked) .Content() [ SNew(SImage) .Image(this, &SToggleStateButton::GetImageBrush) .ColorAndOpacity(this, &SToggleStateButton::GetImageForegroundColor) ] ]
```

<a id="sym-806551"></a>

## SToggleStateButton::GetToggleState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 56 · function

```
bool SToggleStateButton::GetToggleState() const
```

Возвращает результат ToggleStateAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает ToggleStateAttribute.Get()
```

<a id="sym-806552"></a>

## SToggleStateButton::SetToggleState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 57 · function

```
void SToggleStateButton::SetToggleState(TAttribute<bool> NewToggleState)
```

Выполняет присваивание ToggleStateAttribute из NewToggleState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в ToggleStateAttribute значение NewToggleState
```

<a id="sym-806553"></a>

## SToggleStateButton::OnButtonClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 60 · function

```
FReply SToggleStateButton::OnButtonClicked()
```

AST · строки 60–65

```
62 Вызывает OnToggled.ExecuteIfBound()
64 Возвращает FReply::Handled()
```

<a id="sym-806554"></a>

## SToggleStateButton::GetImageBrush

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 67 · function

```
const FSlateBrush * SToggleStateButton::GetImageBrush() const
```

AST · строки 67–70

```
69 Возвращает ToggleStateAttribute.Get(false) ? ToggleOnImageAttribute.Get() : ToggleOffImageAttribute.Get()
```

<a id="sym-806555"></a>

## SToggleStateButton::GetImageForegroundColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 72 · function

```
FSlateColor SToggleStateButton::GetImageForegroundColor() const
```

AST · строки 72–75

```
74 Возвращает IsHovered() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-806556"></a>

## FDisplayClusterConfiguratorTreeItemCluster::FDisplayClusterConfiguratorTreeItemCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 86 · function

```
FDisplayClusterConfiguratorTreeItemCluster::FDisplayClusterConfiguratorTreeItemCluster(const FName & InName,const TSharedRef<IDisplayClusterConfiguratorViewTree> & InViewTree,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,UObject * InObjectToEdit,FString InIconStyle,bool InbRoot)
```

AST · строки 86–95

```
92 Инициализирует — : FDisplayClusterConfiguratorTreeItem(InViewTree, InToolkit, InObjectToEdit, InbRoot) , Name(InName) , IconStyle(InIconStyle)
95 Пустое тело функции.
```

<a id="sym-806557"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 97 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorTreeItemCluster::GenerateWidgetForColumn(const FName & ColumnName,TSharedPtr<ITableRow> TableRow,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 97–134

```
99 Если (ColumnName == FDisplayClusterConfiguratorViewCluster::Columns::Host && IsClusterItemGrouped())
101   Возвращает SNew(SBox) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(this, &FDisplayClusterConfiguratorTreeItemCluster::GetClusterItemGroupColor) .OnMouseButtonDown(this, &FDisplayClusterConfiguratorTreeItemCluster::OnClusterItemGroupClicked) .Image(FAppStyle::Get().GetBrush("WhiteBrush")) .DesiredSizeOverride(FVector2D(6, 20)) .Cursor(EMouseCursor::Hand) ]
112 Иначе
112   Если (ColumnName == FDisplayClusterConfiguratorViewCluster::Columns::Visible && CanClusterItemBeHidden())
114     Возвращает SNew(SToggleStateButton) .ToggleOnImage(FAppStyle::Get().GetBrush(TEXT("Level.VisibleIcon16x"))) .ToggleOffImage(FAppStyle::Get().GetBrush(TEXT("Level.NotVisibleIcon16x"))) .ToggleState(this, &FDisplayClusterConfiguratorTreeItemCluster::IsClusterItemVisible) .Visibility(this, &FDisplayClusterConfiguratorTreeItemCluster::GetVisibleButtonVisibility) .ToolTipText(LOCTEXT("VisibilityButton_Tooltip", "Hides or shows this cluster item and its children in the Output Mapping editor")) .OnToggled(this, &FDisplayClusterConfiguratorTreeItemCluster::ToggleClusterItemVisibility)
122   Иначе
122     Если (ColumnName == FDisplayClusterConfiguratorViewCluster::Columns::Enabled && CanClusterItemBeLocked())
124       Возвращает SNew(SToggleStateButton) .ToggleOnImage(FAppStyle::Get().GetBrush(TEXT("PropertyWindow.Unlocked"))) .ToggleOffImage(FAppStyle::Get().GetBrush(TEXT("PropertyWindow.Locked"))) .ToggleState(this, &FDisplayClusterConfiguratorTreeItemCluster::IsClusterItemUnlocked) .Visibility(this, &FDisplayClusterConfiguratorTreeItemCluster::GetLockButtonVisibility) .ToolTipText(LOCTEXT("LockButton_Tooltip", "Locks or unlocks this cluster item and its children in the Output Mapping editor")) .OnToggled(this, &FDisplayClusterConfiguratorTreeItemCluster::ToggleClusterItemLock)
133 Возвращает FDisplayClusterConfiguratorTreeItem::GenerateWidgetForColumn(ColumnName, TableRow, FilterText, InIsSelected)
```

<a id="sym-806558"></a>

## FDisplayClusterConfiguratorTreeItemCluster::OnItemDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 136 · function

```
void FDisplayClusterConfiguratorTreeItemCluster::OnItemDoubleClicked()
```

AST · строки 136–143

```
138 Если (ToolkitPtr.IsValid())
140   Объявляет — TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> Toolkit = ToolkitPtr.Pin();
141   Вызывает Toolkit->GetViewOutputMapping()->JumpToObject(GetObject())
```

<a id="sym-806559"></a>

## FDisplayClusterConfiguratorTreeItemCluster::OnMouseEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 145 · function

```
void FDisplayClusterConfiguratorTreeItemCluster::OnMouseEnter()
```

AST · строки 145–148

```
147 Вызывает ViewTreePtr.Pin()->SetHoveredItem(SharedThis(this))
```

<a id="sym-806560"></a>

## FDisplayClusterConfiguratorTreeItemCluster::OnMouseLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 150 · function

```
void FDisplayClusterConfiguratorTreeItemCluster::OnMouseLeave()
```

AST · строки 150–153

```
152 Вызывает ViewTreePtr.Pin()->ClearHoveredItem()
```

<a id="sym-806561"></a>

## FDisplayClusterConfiguratorTreeItemCluster::IsHovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 155 · function

```
bool FDisplayClusterConfiguratorTreeItemCluster::IsHovered() const
```

AST · строки 155–163

```
157 Если (TSharedPtr<IDisplayClusterConfiguratorTreeItem> HoveredItem = ViewTreePtr.Pin()->GetHoveredItem())
159   Возвращает HoveredItem.Get() == this
162 Возвращает false
```

<a id="sym-806562"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GetVisibleButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 165 · function

```
EVisibility FDisplayClusterConfiguratorTreeItemCluster::GetVisibleButtonVisibility() const
```

AST · строки 165–178

```
167 Объявляет — bool bIsHovered = IsHovered();
168 Объявляет — bool bIsSelected = ViewTreePtr.Pin()->GetSelectedItems().Contains(SharedThis(this));
170 Если (bIsHovered || bIsSelected || !IsClusterItemVisible())
172   Возвращает EVisibility::Visible
174 Иначе
176   Возвращает EVisibility::Hidden
```

<a id="sym-806563"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GetLockButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.cpp, строка 180 · function

```
EVisibility FDisplayClusterConfiguratorTreeItemCluster::GetLockButtonVisibility() const
```

AST · строки 180–193

```
182 Объявляет — bool bIsHovered = IsHovered();
183 Объявляет — bool bIsSelected = ViewTreePtr.Pin()->GetSelectedItems().Contains(SharedThis(this));
185 Если (bIsHovered || bIsSelected || !IsClusterItemUnlocked())
187   Возвращает EVisibility::Visible
189 Иначе
191   Возвращает EVisibility::Hidden
```

<a id="sym-806564"></a>

## FDisplayClusterConfiguratorTreeItemCluster::NDISPLAY_TREE_ITEM_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 15 · prototype

```
FDisplayClusterConfiguratorTreeItemCluster::NDISPLAY_TREE_ITEM_TYPE(FDisplayClusterConfiguratorTreeItemCluster,FDisplayClusterConfiguratorTreeItem)
```

[Одноимённые определения макроса](macros.md#macro-1579)

<a id="sym-806565"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 25 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorTreeItemCluster::GenerateWidgetForColumn(const FName & ColumnName,TSharedPtr<ITableRow> TableRow,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0807.md#sym-806557)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorTreeItem Interface
```

<a id="sym-806566"></a>

## FDisplayClusterConfiguratorTreeItemCluster::OnItemDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 26 · prototype

```
void FDisplayClusterConfiguratorTreeItemCluster::OnItemDoubleClicked()
```

[Разбор связанной реализации](symbols-0807.md#sym-806558)

<a id="sym-806567"></a>

## FDisplayClusterConfiguratorTreeItemCluster::OnMouseEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 27 · prototype

```
void FDisplayClusterConfiguratorTreeItemCluster::OnMouseEnter()
```

[Разбор связанной реализации](symbols-0807.md#sym-806559)

<a id="sym-806568"></a>

## FDisplayClusterConfiguratorTreeItemCluster::OnMouseLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 28 · prototype

```
void FDisplayClusterConfiguratorTreeItemCluster::OnMouseLeave()
```

[Разбор связанной реализации](symbols-0807.md#sym-806560)

<a id="sym-806569"></a>

## FDisplayClusterConfiguratorTreeItemCluster::IsHovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 29 · prototype

```
bool FDisplayClusterConfiguratorTreeItemCluster::IsHovered() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806561)

<a id="sym-806570"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GetRowItemName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 31 · function

```
FName FDisplayClusterConfiguratorTreeItemCluster::GetRowItemName() const
```

AST · строки 31–31

```
31 Возвращает Name
```

<a id="sym-806571"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GetIconStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 32 · function

```
FString FDisplayClusterConfiguratorTreeItemCluster::GetIconStyle() const
```

AST · строки 32–32

```
32 Возвращает IconStyle
```

<a id="sym-806572"></a>

## FDisplayClusterConfiguratorTreeItemCluster::CanClusterItemBeHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 36 · function

```
bool FDisplayClusterConfiguratorTreeItemCluster::CanClusterItemBeHidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-806573"></a>

## FDisplayClusterConfiguratorTreeItemCluster::CanClusterItemBeLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 37 · function

```
bool FDisplayClusterConfiguratorTreeItemCluster::CanClusterItemBeLocked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-806574"></a>

## FDisplayClusterConfiguratorTreeItemCluster::IsClusterItemGrouped

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 38 · function

```
bool FDisplayClusterConfiguratorTreeItemCluster::IsClusterItemGrouped() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-806575"></a>

## FDisplayClusterConfiguratorTreeItemCluster::IsClusterItemVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 40 · function

```
bool FDisplayClusterConfiguratorTreeItemCluster::IsClusterItemVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-806576"></a>

## FDisplayClusterConfiguratorTreeItemCluster::IsClusterItemUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 41 · function

```
bool FDisplayClusterConfiguratorTreeItemCluster::IsClusterItemUnlocked() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-806577"></a>

## FDisplayClusterConfiguratorTreeItemCluster::ToggleClusterItemVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 43 · function

```
void FDisplayClusterConfiguratorTreeItemCluster::ToggleClusterItemVisibility()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-806578"></a>

## FDisplayClusterConfiguratorTreeItemCluster::ToggleClusterItemLock

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 44 · function

```
void FDisplayClusterConfiguratorTreeItemCluster::ToggleClusterItemLock()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-806579"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GetClusterItemGroupColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 46 · function

```
FSlateColor FDisplayClusterConfiguratorTreeItemCluster::GetClusterItemGroupColor() const
```

AST · строки 46–46

```
46 Возвращает FLinearColor::Transparent
```

<a id="sym-806580"></a>

## FDisplayClusterConfiguratorTreeItemCluster::OnClusterItemGroupClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 47 · function

```
FReply FDisplayClusterConfiguratorTreeItemCluster::OnClusterItemGroupClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FReply::Unhandled()
```

<a id="sym-806581"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GetVisibleButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 49 · prototype

```
EVisibility FDisplayClusterConfiguratorTreeItemCluster::GetVisibleButtonVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806562)

<a id="sym-806582"></a>

## FDisplayClusterConfiguratorTreeItemCluster::GetLockButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemCluster.h, строка 50 · prototype

```
EVisibility FDisplayClusterConfiguratorTreeItemCluster::GetLockButtonVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806563)

<a id="sym-806583"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::FDisplayClusterConfiguratorTreeItemClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 26 · function

```
FDisplayClusterConfiguratorTreeItemClusterNode::FDisplayClusterConfiguratorTreeItemClusterNode(const FName & InName,const TSharedRef<IDisplayClusterConfiguratorViewTree> & InViewTree,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,UObject * InObjectToEdit,UDisplayClusterConfigurationHostDisplayData * InHostObject)
```

AST · строки 26–33

```
31 Инициализирует — : FDisplayClusterConfiguratorTreeItemCluster(InName, InViewTree, InToolkit, InObjectToEdit, "DisplayClusterConfigurator.TreeItems.ClusterNode", false), HostObject(InHostObject)
33 Пустое тело функции.
```

<a id="sym-806584"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::GetHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 35 · function

```
UDisplayClusterConfigurationHostDisplayData * FDisplayClusterConfiguratorTreeItemClusterNode::GetHostDisplayData()
```

Возвращает результат HostObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает HostObject.Get()
```

<a id="sym-806585"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::SelectHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 40 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::SelectHostDisplayData()
```

AST · строки 40–45

```
43 Объявляет — TArray<UObject*> Objects { HostObject.Get() };
44 Вызывает ToolkitPtr.Pin()->SelectObjects(Objects)
```

<a id="sym-806586"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::SetVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 47 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::SetVisible(bool bIsVisible)
```

AST · строки 47–68

```
49 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
52 Вызывает SaveToTransactionBuffer(ClusterNode, false)
54 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( ClusterNode, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, bIsVisible));
57 Вызывает PropertyView->GetPropertyHandle()->SetValue(bIsVisible)
60 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> Child : Children)
62   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemViewport> ViewportTreeItem = StaticCastSharedPtr<FDisplayClusterConfiguratorTreeItemViewport>(Child);
63   Если (ViewportTreeItem.IsValid())
65     Вызывает ViewportTreeItem->SetVisible(ClusterNode->bIsVisible)
```

<a id="sym-806587"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::SetUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 70 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::SetUnlocked(bool bIsUnlocked)
```

AST · строки 70–91

```
72 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
75 Вызывает SaveToTransactionBuffer(ClusterNode, false)
77 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( ClusterNode, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, bIsUnlocked));
80 Вызывает PropertyView->GetPropertyHandle()->SetValue(bIsUnlocked)
83 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> Child : Children)
85   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemViewport> ViewportTreeItem = StaticCastSharedPtr<FDisplayClusterConfiguratorTreeItemViewport>(Child);
86   Если (ViewportTreeItem.IsValid())
88     Вызывает ViewportTreeItem->SetUnlocked(ClusterNode->bIsUnlocked)
```

<a id="sym-806588"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::DeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 93 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::DeleteItem() const
```

AST · строки 93–97

```
95 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
96 Вызывает UE::DisplayClusterConfiguratorClusterUtils::RemoveClusterNodeFromCluster(ClusterNode)
```

<a id="sym-806589"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 99 · function

```
FReply FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 99–131

```
101 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewTree> ViewTree = GetConfiguratorTree();
102 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
104   Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedItems = ViewTree->GetSelectedItems();
106   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemClusterNode> This = SharedThis(this);
107   Если (!SelectedItems.Contains(This))
109     Вызывает SelectedItems.Insert(This, 0)
112   Объявляет — TArray<UObject*> SelectedObjects;
113   Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> SelectedItem : SelectedItems)
115     Вызывает SelectedObjects.Add(SelectedItem->GetObject())
118   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = UE::DisplayClusterConfiguratorClusterEditorUtils::MakeDragDropOperation(SelectedObjects);
120   Если (DragDropOp.IsValid())
122     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
124   Иначе
126     Возвращает FReply::Unhandled()
130 Возвращает FReply::Unhandled()
```

<a id="sym-806590"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 133 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 133–165

```
135 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorViewportDragDropOp>();
136 Если (ViewportDragDropOp.IsValid())
138   Объявляет — FText ErrorMessage;
139   Если (!CanDropViewports(ViewportDragDropOp, ErrorMessage))
141     Вызывает ViewportDragDropOp->SetDropAsInvalid(ErrorMessage)
143   Иначе
145     Вызывает ViewportDragDropOp->SetDropAsValid(FText::Format(LOCTEXT("ViewportDragDropOp_Message", "Move to Cluster Node {0}"), FText::FromName(Name)))
148   Завершает вызов без значения
151 Объявляет — TSharedPtr<FDisplayClusterConfiguratorClusterNodeDragDropOp> ClusterNodeDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorClusterNodeDragDropOp>();
152 Если (ClusterNodeDragDropOp.IsValid())
156   Объявляет — TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = Parent.Pin();
157   Если (ParentItem.IsValid())
159     Вызывает ParentItem->HandleDragEnter(DragDropEvent)
160     Завершает вызов без значения
164 Вызывает FDisplayClusterConfiguratorTreeItemCluster::HandleDragEnter(DragDropEvent)
```

<a id="sym-806591"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 167 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 167–178

```
169 Объявляет — TSharedPtr<FDisplayClusterConfiguratorValidatedDragDropOp> ValidatedDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorValidatedDragDropOp>();
170 Если (ValidatedDragDropOp.IsValid())
173   Вызывает ValidatedDragDropOp->SetDropAsInvalid()
174   Завершает вызов без значения
177 Вызывает FDisplayClusterConfiguratorTreeItemCluster::HandleDragLeave(DragDropEvent)
```

<a id="sym-806592"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 180 · function

```
TOptional<EItemDropZone> FDisplayClusterConfiguratorTreeItemClusterNode::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 180–209

```
182 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorViewportDragDropOp>();
183 Если (ViewportDragDropOp.IsValid())
185   Если (ViewportDragDropOp->CanBeDropped())
187     Возвращает EItemDropZone::OntoItem
189   Иначе
191     Возвращает TOptional<EItemDropZone>()
195 Объявляет — TSharedPtr<FDisplayClusterConfiguratorClusterNodeDragDropOp> ClusterNodeDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorClusterNodeDragDropOp>();
196 Если (ClusterNodeDragDropOp.IsValid())
198   Если (ClusterNodeDragDropOp->CanBeDropped())
200     Возвращает EItemDropZone::BelowItem
202   Иначе
204     Возвращает TOptional<EItemDropZone>()
208 Возвращает FDisplayClusterConfiguratorTreeItemCluster::HandleCanAcceptDrop(DragDropEvent, DropZone, TargetItem)
```

<a id="sym-806593"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 211 · function

```
FReply FDisplayClusterConfiguratorTreeItemClusterNode::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 211–275

```
213 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorViewportDragDropOp>();
214 Если (ViewportDragDropOp.IsValid())
216   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DropViewports", "Drop {0}|plural(one=Viewport, other=Viewports)"), ViewportDragDropOp->GetDraggedViewports().Num()));
218   Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
222   Если (!IsValid(ClusterNode))
224     Вызывает Transaction.Cancel()
225     Возвращает FReply::Unhandled()
228   Объявляет — bool bClusterModified = false;
229   Перебор — for (TWeakObjectPtr<UDisplayClusterConfigurationViewport> Viewport : ViewportDragDropOp->GetDraggedViewports())
231     Если (Viewport.IsValid())
234       Если (ClusterNode->Viewports.FindKey(Viewport.Get()))
236         Переходит к следующей итерации — continue;
242       Если (UE::DisplayClusterConfiguratorClusterUtils::AddViewportToClusterNode(Viewport.Get(), ClusterNode))
244         Записывает в bClusterModified значение true
249   Если (bClusterModified)
251     Вызывает ClusterNode->MarkPackageDirty()
252     Вызывает ToolkitPtr.Pin()->ClusterChanged()
254     Возвращает FReply::Handled()
256   Иначе
258     Вызывает Transaction.Cancel()
262 Объявляет — TSharedPtr<FDisplayClusterConfiguratorClusterNodeDragDropOp> ClusterNodeDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorClusterNodeDragDropOp>();
263 Если (ClusterNodeDragDropOp.IsValid())
267   Объявляет — TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = Parent.Pin();
268   Если (ParentItem.IsValid())
270     Возвращает ParentItem->HandleAcceptDrop(DragDropEvent, TargetItem)
274 Возвращает FDisplayClusterConfiguratorTreeItemCluster::HandleAcceptDrop(DragDropEvent, TargetItem)
```

<a id="sym-806594"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::FillItemColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 277 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::FillItemColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 277–290

```
279 Вызывает FDisplayClusterConfiguratorTreeItemCluster::FillItemColumn(Box, FilterText, InIsSelected)
281 Операция — Box->AddSlot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NSLOCTEXT("FDisplayClusterConfiguratorTreeItemClusterNode", "PrimaryText", "(Primary)")) .Visibility(this, &FDisplayClusterConfiguratorTreeItemClusterNode::GetPrimaryLabelVisibility) ]
```

<a id="sym-806595"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::OnDisplayNameCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 292 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::OnDisplayNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 292–312

```
296 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
298 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameClusterNode", "Rename Cluster Node"));
299 Объявляет — FString NewName = NewText.ToString();
301 Если (UE::DisplayClusterConfiguratorClusterUtils::RenameClusterNode(ClusterNode, NewName))
303   Записывает в Name значение *NewName
305   Вызывает ClusterNode->MarkPackageDirty()
306   Вызывает ToolkitPtr.Pin()->ClusterChanged()
308 Иначе
310   Вызывает Transaction.Cancel()
```

<a id="sym-806596"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::GetPrimaryLabelVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 314 · function

```
EVisibility FDisplayClusterConfiguratorTreeItemClusterNode::GetPrimaryLabelVisibility() const
```

AST · строки 314–320

```
316 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
317 Объявляет — const bool bIsPrimary = UE::DisplayClusterConfiguratorClusterUtils::IsClusterNodePrimary(ClusterNode);
319 Возвращает bIsPrimary ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-806597"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::CanDropViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 322 · function

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::CanDropViewports(TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp,FText & OutErrorMessage) const
```

AST · строки 322–349

```
324 Если (ViewportDragDropOp.IsValid())
326   Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
327   Объявляет — bool bCanAcceptViewports = true;
330   Перебор — for (TWeakObjectPtr<UDisplayClusterConfigurationViewport> Viewport : ViewportDragDropOp->GetDraggedViewports())
332     Если (Viewport.IsValid())
334       Объявляет — FString ViewportName = UE::DisplayClusterConfiguratorClusterUtils::GetViewportName(Viewport.Get());
336       Если (ClusterNode->Viewports.Contains(ViewportName) && ClusterNode->Viewports[ViewportName] != Viewport.Get())
338         Записывает в bCanAcceptViewports значение false
339         Записывает в OutErrorMessage значение LOCTEXT("ViewportDuplicateName_ErrorMessage", "Can't drop viewport with duplicate name")
340         Выходит из ближайшего цикла или switch — break;
345   Возвращает bCanAcceptViewports
348 Возвращает false
```

<a id="sym-806598"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 351 · function

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemVisible() const
```

AST · строки 351–355

```
353 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
354 Возвращает ClusterNode->bIsVisible
```

<a id="sym-806599"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::ToggleClusterItemVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 357 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::ToggleClusterItemVisibility()
```

AST · строки 357–381

```
359 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleClusterNodeVisibility", "Toggle Cluster Node Visibility"));
361 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
364 Вызывает SaveToTransactionBuffer(ClusterNode, false)
366 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( ClusterNode, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, bIsVisible));
369 Вызывает PropertyView->GetPropertyHandle()->SetValue(!ClusterNode->bIsVisible)
372 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> Child : Children)
374   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemViewport> ViewportTreeItem = StaticCastSharedPtr<FDisplayClusterConfiguratorTreeItemViewport>(Child);
376   Если (ViewportTreeItem.IsValid())
378     Вызывает ViewportTreeItem->SetVisible(ClusterNode->bIsVisible)
```

<a id="sym-806600"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 383 · function

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemUnlocked() const
```

AST · строки 383–387

```
385 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
386 Возвращает ClusterNode->bIsUnlocked
```

<a id="sym-806601"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::ToggleClusterItemLock

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 389 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::ToggleClusterItemLock()
```

AST · строки 389–413

```
391 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleClusterNodeLock", "Toggle Cluster Node Lock"));
393 Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = GetObjectChecked<UDisplayClusterConfigurationClusterNode>();
396 Вызывает SaveToTransactionBuffer(ClusterNode, false)
398 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( ClusterNode, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationClusterNode, bIsUnlocked));
401 Вызывает PropertyView->GetPropertyHandle()->SetValue(!ClusterNode->bIsUnlocked)
404 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> Child : Children)
406   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemViewport> ViewportTreeItem = StaticCastSharedPtr<FDisplayClusterConfiguratorTreeItemViewport>(Child);
408   Если (ViewportTreeItem.IsValid())
410     Вызывает ViewportTreeItem->SetUnlocked(ClusterNode->bIsUnlocked)
```

<a id="sym-806602"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::GetClusterItemGroupColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 415 · function

```
FSlateColor FDisplayClusterConfiguratorTreeItemClusterNode::GetClusterItemGroupColor() const
```

AST · строки 415–430

```
417 Если (!HostObject.IsValid())
419   Возвращает FLinearColor::Transparent
422 Если (ToolkitPtr.Pin()->IsObjectSelected(HostObject.Get()))
424   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Color.Selected")
426 Иначе
428   Возвращает HostObject.Get()->Color
```

<a id="sym-806603"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::OnClusterItemGroupClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.cpp, строка 432 · function

```
FReply FDisplayClusterConfiguratorTreeItemClusterNode::OnClusterItemGroupClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 432–442

```
434 Если (!HostObject.IsValid())
436   Возвращает FReply::Unhandled()
439 Вызывает SelectHostDisplayData()
441 Возвращает FReply::Handled()
```

<a id="sym-806604"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::NDISPLAY_TREE_ITEM_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 16 · prototype

```
FDisplayClusterConfiguratorTreeItemClusterNode::NDISPLAY_TREE_ITEM_TYPE(FDisplayClusterConfiguratorTreeItemClusterNode,FDisplayClusterConfiguratorTreeItemCluster)
```

[Одноимённые определения макроса](macros.md#macro-1579)

<a id="sym-806605"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::GetHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 24 · prototype

```
UDisplayClusterConfigurationHostDisplayData * FDisplayClusterConfiguratorTreeItemClusterNode::GetHostDisplayData()
```

[Разбор связанной реализации](symbols-0807.md#sym-806584)

<a id="sym-806606"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::SelectHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 25 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::SelectHostDisplayData()
```

[Разбор связанной реализации](symbols-0807.md#sym-806585)

<a id="sym-806607"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::SetVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 27 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::SetVisible(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0807.md#sym-806586)

<a id="sym-806608"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::SetUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 28 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::SetUnlocked(bool bIsUnlocked)
```

[Разбор связанной реализации](symbols-0807.md#sym-806587)

<a id="sym-806609"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::DeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 31 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::DeleteItem() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806588)

Комментарий исходника

```
~ Begin FDisplayClusterConfiguratorTreeItem Interface
```

<a id="sym-806610"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::CanHideItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 32 · function

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::CanHideItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-806611"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::SetItemHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 33 · function

```
void FDisplayClusterConfiguratorTreeItemClusterNode::SetItemHidden(bool bIsHidden)
```

Передаёт управление SetVisible с аргументами !bIsHidden. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает SetVisible(!bIsHidden)
```

<a id="sym-806612"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 35 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806589)

<a id="sym-806613"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 36 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806590)

<a id="sym-806614"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 37 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806591)

<a id="sym-806615"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 38 · prototype

```
TOptional<EItemDropZone> FDisplayClusterConfiguratorTreeItemClusterNode::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806592)

<a id="sym-806616"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 39 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemClusterNode::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806593)

<a id="sym-806617"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::FillItemColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 42 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::FillItemColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0807.md#sym-806594)

<a id="sym-806618"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::OnDisplayNameCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 43 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::OnDisplayNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0807.md#sym-806595)

<a id="sym-806619"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::CanClusterItemBeHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 45 · function

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::CanClusterItemBeHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-806620"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::CanClusterItemBeLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 46 · function

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::CanClusterItemBeLocked() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-806621"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemGrouped

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 47 · function

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemGrouped() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-806622"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 49 · prototype

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemVisible() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806598)

<a id="sym-806623"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 50 · prototype

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::IsClusterItemUnlocked() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806600)

<a id="sym-806624"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::ToggleClusterItemVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 52 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::ToggleClusterItemVisibility()
```

[Разбор связанной реализации](symbols-0807.md#sym-806599)

<a id="sym-806625"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::ToggleClusterItemLock

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 53 · prototype

```
void FDisplayClusterConfiguratorTreeItemClusterNode::ToggleClusterItemLock()
```

[Разбор связанной реализации](symbols-0807.md#sym-806601)

<a id="sym-806626"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::GetClusterItemGroupColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 55 · prototype

```
FSlateColor FDisplayClusterConfiguratorTreeItemClusterNode::GetClusterItemGroupColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806602)

<a id="sym-806627"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::OnClusterItemGroupClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 56 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemClusterNode::OnClusterItemGroupClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806603)

<a id="sym-806628"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::GetPrimaryLabelVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 61 · prototype

```
EVisibility FDisplayClusterConfiguratorTreeItemClusterNode::GetPrimaryLabelVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806596)

<a id="sym-806629"></a>

## FDisplayClusterConfiguratorTreeItemClusterNode::CanDropViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemClusterNode.h, строка 62 · prototype

```
bool FDisplayClusterConfiguratorTreeItemClusterNode::CanDropViewports(TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806597)

<a id="sym-806630"></a>

## FDisplayClusterConfiguratorTreeItemHost::FDisplayClusterConfiguratorTreeItemHost

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 20 · function

```
FDisplayClusterConfiguratorTreeItemHost::FDisplayClusterConfiguratorTreeItemHost(const FName & InName,const TSharedRef<IDisplayClusterConfiguratorViewTree> & InViewTree,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,UObject * InObjectToEdit)
```

AST · строки 20–25

```
24 Инициализирует — : FDisplayClusterConfiguratorTreeItemCluster(InName, InViewTree, InToolkit, InObjectToEdit, "DisplayClusterConfigurator.TreeItems.Host", false)
25 Пустое тело функции.
```

<a id="sym-806631"></a>

## FDisplayClusterConfiguratorTreeItemHost::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 27 · function

```
void FDisplayClusterConfiguratorTreeItemHost::Initialize()
```

AST · строки 27–31

```
29 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
30 Вызывает HostDisplayData->OnPostEditChangeChainProperty.Add(UDisplayClusterConfigurationHostDisplayData::FOnPostEditChangeChainProperty::FDelegate::CreateSP(this, &FDisplayClusterConfiguratorTreeItemHost::OnPostEditChangeChainProperty))
```

<a id="sym-806632"></a>

## FDisplayClusterConfiguratorTreeItemHost::DeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 33 · function

```
void FDisplayClusterConfiguratorTreeItemHost::DeleteItem() const
```

AST · строки 33–41

```
35 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
36 Если (UDisplayClusterConfigurationCluster* Cluster = Cast<UDisplayClusterConfigurationCluster>(Host->GetOuter()))
38   Объявляет — FString HostAddress = UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost(Host);
39   Вызывает UE::DisplayClusterConfiguratorClusterUtils::RemoveHost(Cluster, HostAddress)
```

<a id="sym-806633"></a>

## FDisplayClusterConfiguratorTreeItemHost::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 43 · function

```
void FDisplayClusterConfiguratorTreeItemHost::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 43–62

```
45 Объявляет — TSharedPtr<FDisplayClusterConfiguratorClusterNodeDragDropOp> ClusterNodeDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorClusterNodeDragDropOp>();
46 Если (ClusterNodeDragDropOp.IsValid())
48   Объявляет — FText ErrorMessage;
49   Если (!CanDropClusterNodes(ClusterNodeDragDropOp, ErrorMessage))
51     Вызывает ClusterNodeDragDropOp->SetDropAsInvalid(ErrorMessage)
53   Иначе
55     Вызывает ClusterNodeDragDropOp->SetDropAsValid(FText::Format(LOCTEXT("ClusterNodeDragDropOp_Message", "Move to Host {0}"), FText::FromName(Name)))
58   Завершает вызов без значения
61 Вызывает FDisplayClusterConfiguratorTreeItemCluster::HandleDragEnter(DragDropEvent)
```

<a id="sym-806634"></a>

## FDisplayClusterConfiguratorTreeItemHost::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 64 · function

```
void FDisplayClusterConfiguratorTreeItemHost::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 64–75

```
66 Объявляет — TSharedPtr<FDisplayClusterConfiguratorValidatedDragDropOp> ValidatedDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorValidatedDragDropOp>();
67 Если (ValidatedDragDropOp.IsValid())
70   Вызывает ValidatedDragDropOp->SetDropAsInvalid()
71   Завершает вызов без значения
74 Вызывает FDisplayClusterConfiguratorTreeItemCluster::HandleDragLeave(DragDropEvent)
```

<a id="sym-806635"></a>

## FDisplayClusterConfiguratorTreeItemHost::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 77 · function

```
TOptional<EItemDropZone> FDisplayClusterConfiguratorTreeItemHost::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 77–93

```
79 Объявляет — TSharedPtr<FDisplayClusterConfiguratorClusterNodeDragDropOp> ClusterNodeDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorClusterNodeDragDropOp>();
80 Если (ClusterNodeDragDropOp.IsValid())
82   Если (ClusterNodeDragDropOp->CanBeDropped())
84     Возвращает EItemDropZone::OntoItem
86   Иначе
88     Возвращает TOptional<EItemDropZone>()
92 Возвращает FDisplayClusterConfiguratorTreeItemCluster::HandleCanAcceptDrop(DragDropEvent, DropZone, TargetItem)
```

<a id="sym-806636"></a>

## FDisplayClusterConfiguratorTreeItemHost::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 95 · function

```
FReply FDisplayClusterConfiguratorTreeItemHost::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 95–135

```
97 Объявляет — TSharedPtr<FDisplayClusterConfiguratorClusterNodeDragDropOp> ClusterNodeDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorClusterNodeDragDropOp>();
98 Если (ClusterNodeDragDropOp.IsValid())
100   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("DropClusterNodes", "Drop {0}|plural(one=Cluster Node, other=Cluster Nodes)"), ClusterNodeDragDropOp->GetDraggedClusterNodes().Num()));
102   Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
103   Объявляет — const FString HostAddress = UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost(HostDisplayData);
104   Объявляет — bool bClusterModified = false;
105   Перебор — for (TWeakObjectPtr<UDisplayClusterConfigurationClusterNode> ClusterNode : ClusterNodeDragDropOp->GetDraggedClusterNodes())
107     Если (ClusterNode.IsValid())
110       Если (ClusterNode->Host == HostAddress)
112         Переходит к следующей итерации — continue;
115       Вызывает ClusterNode->Modify()
116       Записывает в ClusterNode->Host значение HostAddress
117       Записывает в bClusterModified значение true
121   Если (bClusterModified)
123     Вызывает HostDisplayData->MarkPackageDirty()
124     Вызывает ToolkitPtr.Pin()->ClusterChanged()
126     Возвращает FReply::Handled()
128   Иначе
130     Вызывает Transaction.Cancel()
134 Возвращает FDisplayClusterConfiguratorTreeItemCluster::HandleAcceptDrop(DragDropEvent, TargetItem)
```

<a id="sym-806637"></a>

## FDisplayClusterConfiguratorTreeItemHost::GetAttachName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 137 · function

```
FName FDisplayClusterConfiguratorTreeItemHost::GetAttachName() const
```

AST · строки 137–144

```
141 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
142 Объявляет — FName AttachName = *UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost(Host);
143 Возвращает AttachName
```

<a id="sym-806638"></a>

## FDisplayClusterConfiguratorTreeItemHost::SetItemHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 147 · function

```
void FDisplayClusterConfiguratorTreeItemHost::SetItemHidden(bool bIsHidden)
```

AST · строки 147–164

```
149 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
152 Вызывает SaveToTransactionBuffer(Host, false)
153 Записывает в Host->bIsVisible значение !bIsHidden
156 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> Child : Children)
158   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemClusterNode> ClusterNodeTreeItem = StaticCastSharedPtr<FDisplayClusterConfiguratorTreeItemClusterNode>(Child);
159   Если (ClusterNodeTreeItem.IsValid())
161     Вызывает ClusterNodeTreeItem->SetVisible(Host->bIsVisible)
```

<a id="sym-806639"></a>

## FDisplayClusterConfiguratorTreeItemHost::FillItemColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 166 · function

```
void FDisplayClusterConfiguratorTreeItemHost::FillItemColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 166–178

```
168 Вызывает FDisplayClusterConfiguratorTreeItemCluster::FillItemColumn(Box, FilterText, InIsSelected)
170 Операция — Box->AddSlot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FDisplayClusterConfiguratorTreeItemHost::GetHostAddress) ]
```

<a id="sym-806640"></a>

## FDisplayClusterConfiguratorTreeItemHost::OnDisplayNameCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 180 · function

```
void FDisplayClusterConfiguratorTreeItemHost::OnDisplayNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 180–191

```
182 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameHost", "Rename Host"));
184 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
186 Вызывает Host->Modify()
187 Записывает в Host->HostName значение NewText
188 Вызывает Host->MarkPackageDirty()
190 Записывает в Name значение *NewText.ToString()
```

<a id="sym-806641"></a>

## FDisplayClusterConfiguratorTreeItemHost::IsClusterItemVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 193 · function

```
bool FDisplayClusterConfiguratorTreeItemHost::IsClusterItemVisible() const
```

AST · строки 193–197

```
195 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
196 Возвращает Host->bIsVisible
```

<a id="sym-806642"></a>

## FDisplayClusterConfiguratorTreeItemHost::ToggleClusterItemVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 199 · function

```
void FDisplayClusterConfiguratorTreeItemHost::ToggleClusterItemVisibility()
```

AST · строки 199–218

```
201 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleHostVisibility", "Set Host Visibility"));
203 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
206 Вызывает SaveToTransactionBuffer(Host, false)
207 Записывает в Host->bIsVisible значение !Host->bIsVisible
210 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> Child : Children)
212   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemClusterNode> ClusterNodeTreeItem = StaticCastSharedPtr<FDisplayClusterConfiguratorTreeItemClusterNode>(Child);
213   Если (ClusterNodeTreeItem.IsValid())
215     Вызывает ClusterNodeTreeItem->SetVisible(Host->bIsVisible)
```

<a id="sym-806643"></a>

## FDisplayClusterConfiguratorTreeItemHost::IsClusterItemUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 220 · function

```
bool FDisplayClusterConfiguratorTreeItemHost::IsClusterItemUnlocked() const
```

AST · строки 220–224

```
222 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
223 Возвращает Host->bIsUnlocked
```

<a id="sym-806644"></a>

## FDisplayClusterConfiguratorTreeItemHost::ToggleClusterItemLock

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 226 · function

```
void FDisplayClusterConfiguratorTreeItemHost::ToggleClusterItemLock()
```

AST · строки 226–245

```
228 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleHostEnabled", "Set Host Enabled"));
230 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
233 Вызывает SaveToTransactionBuffer(Host, false)
234 Записывает в Host->bIsUnlocked значение !Host->bIsUnlocked
237 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> Child : Children)
239   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemClusterNode> ClusterNodeTreeItem = StaticCastSharedPtr<FDisplayClusterConfiguratorTreeItemClusterNode>(Child);
240   Если (ClusterNodeTreeItem.IsValid())
242     Вызывает ClusterNodeTreeItem->SetUnlocked(Host->bIsUnlocked)
```

<a id="sym-806645"></a>

## FDisplayClusterConfiguratorTreeItemHost::GetClusterItemGroupColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 247 · function

```
FSlateColor FDisplayClusterConfiguratorTreeItemHost::GetClusterItemGroupColor() const
```

AST · строки 247–258

```
249 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
250 Если (ToolkitPtr.Pin()->IsObjectSelected(Host))
252   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Color.Selected")
254 Иначе
256   Возвращает Host->Color
```

<a id="sym-806646"></a>

## FDisplayClusterConfiguratorTreeItemHost::OnClusterItemGroupClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 260 · function

```
FReply FDisplayClusterConfiguratorTreeItemHost::OnClusterItemGroupClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 260–267

```
262 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
263 Объявляет — TArray<UObject*> Objects { Host };
264 Вызывает ToolkitPtr.Pin()->SelectObjects(Objects)
266 Возвращает FReply::Handled()
```

<a id="sym-806647"></a>

## FDisplayClusterConfiguratorTreeItemHost::GetHostAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 269 · function

```
FText FDisplayClusterConfiguratorTreeItemHost::GetHostAddress() const
```

AST · строки 269–273

```
271 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
272 Возвращает FText::Format(LOCTEXT("HostAddressFormattedLabel", "({0})"), FText::FromString(UE::DisplayClusterConfiguratorClusterUtils::GetAddressForHost(Host)))
```

<a id="sym-806648"></a>

## FDisplayClusterConfiguratorTreeItemHost::CanDropClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 275 · function

```
bool FDisplayClusterConfiguratorTreeItemHost::CanDropClusterNodes(TSharedPtr<FDisplayClusterConfiguratorClusterNodeDragDropOp> ClusterNodeDragDropOp,FText & OutErrorMessage) const
```

AST · строки 275–286

```
277 Если (ClusterNodeDragDropOp.IsValid())
279   Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
280   Объявляет — bool bCanAcceptClusterNodes = true;
282   Возвращает bCanAcceptClusterNodes
285 Возвращает false
```

<a id="sym-806649"></a>

## FDisplayClusterConfiguratorTreeItemHost::OnPostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.cpp, строка 288 · function

```
void FDisplayClusterConfiguratorTreeItemHost::OnPostEditChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 288–298

```
290 Объявляет — UDisplayClusterConfigurationHostDisplayData* Host = GetObjectChecked<UDisplayClusterConfigurationHostDisplayData>();
292 Объявляет — const FName& PropertyName = PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName();
294 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationHostDisplayData, HostName))
296   Записывает в Name значение *Host->HostName.ToString()
```

<a id="sym-806650"></a>

## FDisplayClusterConfiguratorTreeItemHost::NDISPLAY_TREE_ITEM_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 15 · prototype

```
FDisplayClusterConfiguratorTreeItemHost::NDISPLAY_TREE_ITEM_TYPE(FDisplayClusterConfiguratorTreeItemHost,FDisplayClusterConfiguratorTreeItemCluster)
```

[Одноимённые определения макроса](macros.md#macro-1579)

<a id="sym-806651"></a>

## FDisplayClusterConfiguratorTreeItemHost::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 23 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::Initialize()
```

[Разбор связанной реализации](symbols-0807.md#sym-806631)

Комментарий исходника

```
~ Begin FDisplayClusterConfiguratorTreeItem Interface
```

<a id="sym-806652"></a>

## FDisplayClusterConfiguratorTreeItemHost::DeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 24 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::DeleteItem() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806632)

<a id="sym-806653"></a>

## FDisplayClusterConfiguratorTreeItemHost::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 26 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806633)

<a id="sym-806654"></a>

## FDisplayClusterConfiguratorTreeItemHost::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 27 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806634)

<a id="sym-806655"></a>

## FDisplayClusterConfiguratorTreeItemHost::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 28 · prototype

```
TOptional<EItemDropZone> FDisplayClusterConfiguratorTreeItemHost::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806635)

<a id="sym-806656"></a>

## FDisplayClusterConfiguratorTreeItemHost::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 29 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemHost::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806636)

<a id="sym-806657"></a>

## FDisplayClusterConfiguratorTreeItemHost::GetAttachName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 31 · prototype

```
FName FDisplayClusterConfiguratorTreeItemHost::GetAttachName() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806637)

<a id="sym-806658"></a>

## FDisplayClusterConfiguratorTreeItemHost::CanDuplicateItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 33 · function

```
bool FDisplayClusterConfiguratorTreeItemHost::CanDuplicateItem() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-806659"></a>

## FDisplayClusterConfiguratorTreeItemHost::CanHideItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 34 · function

```
bool FDisplayClusterConfiguratorTreeItemHost::CanHideItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-806660"></a>

## FDisplayClusterConfiguratorTreeItemHost::SetItemHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 35 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::SetItemHidden(bool bIsHidden)
```

[Разбор связанной реализации](symbols-0807.md#sym-806638)

<a id="sym-806661"></a>

## FDisplayClusterConfiguratorTreeItemHost::FillItemColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 38 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::FillItemColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0807.md#sym-806639)

<a id="sym-806662"></a>

## FDisplayClusterConfiguratorTreeItemHost::OnDisplayNameCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 39 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::OnDisplayNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0807.md#sym-806640)

<a id="sym-806663"></a>

## FDisplayClusterConfiguratorTreeItemHost::CanClusterItemBeHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 41 · function

```
bool FDisplayClusterConfiguratorTreeItemHost::CanClusterItemBeHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-806664"></a>

## FDisplayClusterConfiguratorTreeItemHost::CanClusterItemBeLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 42 · function

```
bool FDisplayClusterConfiguratorTreeItemHost::CanClusterItemBeLocked() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-806665"></a>

## FDisplayClusterConfiguratorTreeItemHost::IsClusterItemGrouped

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 43 · function

```
bool FDisplayClusterConfiguratorTreeItemHost::IsClusterItemGrouped() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-806666"></a>

## FDisplayClusterConfiguratorTreeItemHost::IsClusterItemVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 45 · prototype

```
bool FDisplayClusterConfiguratorTreeItemHost::IsClusterItemVisible() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806641)

<a id="sym-806667"></a>

## FDisplayClusterConfiguratorTreeItemHost::IsClusterItemUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 46 · prototype

```
bool FDisplayClusterConfiguratorTreeItemHost::IsClusterItemUnlocked() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806643)

<a id="sym-806668"></a>

## FDisplayClusterConfiguratorTreeItemHost::ToggleClusterItemVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 48 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::ToggleClusterItemVisibility()
```

[Разбор связанной реализации](symbols-0807.md#sym-806642)

<a id="sym-806669"></a>

## FDisplayClusterConfiguratorTreeItemHost::ToggleClusterItemLock

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 49 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::ToggleClusterItemLock()
```

[Разбор связанной реализации](symbols-0807.md#sym-806644)

<a id="sym-806670"></a>

## FDisplayClusterConfiguratorTreeItemHost::GetClusterItemGroupColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 51 · prototype

```
FSlateColor FDisplayClusterConfiguratorTreeItemHost::GetClusterItemGroupColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806645)

<a id="sym-806671"></a>

## FDisplayClusterConfiguratorTreeItemHost::OnClusterItemGroupClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 52 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemHost::OnClusterItemGroupClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806646)

<a id="sym-806672"></a>

## FDisplayClusterConfiguratorTreeItemHost::GetHostAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 56 · prototype

```
FText FDisplayClusterConfiguratorTreeItemHost::GetHostAddress() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806647)

<a id="sym-806673"></a>

## FDisplayClusterConfiguratorTreeItemHost::CanDropClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 58 · prototype

```
bool FDisplayClusterConfiguratorTreeItemHost::CanDropClusterNodes(TSharedPtr<FDisplayClusterConfiguratorClusterNodeDragDropOp> ClusterNodeDragDropOp,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806648)

<a id="sym-806674"></a>

## FDisplayClusterConfiguratorTreeItemHost::OnPostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemHost.h, строка 60 · prototype

```
void FDisplayClusterConfiguratorTreeItemHost::OnPostEditChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806649)

<a id="sym-806675"></a>

## FDisplayClusterConfiguratorTreeItemViewport::FDisplayClusterConfiguratorTreeItemViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 25 · function

```
FDisplayClusterConfiguratorTreeItemViewport::FDisplayClusterConfiguratorTreeItemViewport(const FName & InName,const TSharedRef<IDisplayClusterConfiguratorViewTree> & InViewTree,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,UObject * InObjectToEdit)
```

AST · строки 25–30

```
29 Инициализирует — : FDisplayClusterConfiguratorTreeItemCluster(InName, InViewTree, InToolkit, InObjectToEdit, "DisplayClusterConfigurator.TreeItems.Viewport", false)
30 Пустое тело функции.
```

<a id="sym-806676"></a>

## FDisplayClusterConfiguratorTreeItemViewport::SetVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 32 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::SetVisible(bool bIsVisible)
```

AST · строки 32–43

```
34 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
37 Вызывает SaveToTransactionBuffer(Viewport, false)
39 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( Viewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, bIsVisible));
42 Вызывает PropertyView->GetPropertyHandle()->SetValue(bIsVisible)
```

<a id="sym-806677"></a>

## FDisplayClusterConfiguratorTreeItemViewport::SetUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 45 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::SetUnlocked(bool bIsUnlocked)
```

AST · строки 45–56

```
47 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
50 Вызывает SaveToTransactionBuffer(Viewport, false)
52 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( Viewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, bIsUnlocked));
55 Вызывает PropertyView->GetPropertyHandle()->SetValue(bIsUnlocked)
```

<a id="sym-806678"></a>

## FDisplayClusterConfiguratorTreeItemViewport::OnSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 58 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::OnSelection()
```

AST · строки 58–80

```
60 Вызывает FDisplayClusterConfiguratorTreeItemCluster::OnSelection()
62 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
64 Объявляет — TArray<FString> AssociatedComponents;
65 Если (Viewport->ProjectionPolicy.Type.Equals(DisplayClusterProjectionStrings::projection::Mesh, ESearchCase::IgnoreCase) && Viewport->ProjectionPolicy.Parameters.Contains(DisplayClusterProjectionStrings::cfg::mesh::Component))
68   Вызывает AssociatedComponents.Add(Viewport->ProjectionPolicy.Parameters[DisplayClusterProjectionStrings::cfg::mesh::Component])
70 Иначе
70   Если (Viewport->ProjectionPolicy.Type.Equals(DisplayClusterProjectionStrings::projection::Camera, ESearchCase::IgnoreCase) && Viewport->ProjectionPolicy.Parameters.Contains(DisplayClusterProjectionStrings::cfg::camera::Component))
73     Вызывает AssociatedComponents.Add(Viewport->ProjectionPolicy.Parameters[DisplayClusterProjectionStrings::cfg::camera::Component])
76 Если (AssociatedComponents.Num())
78   Вызывает ToolkitPtr.Pin()->SelectAncillaryComponents(AssociatedComponents)
```

<a id="sym-806679"></a>

## FDisplayClusterConfiguratorTreeItemViewport::DeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 82 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::DeleteItem() const
```

AST · строки 82–86

```
84 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
85 Вызывает UE::DisplayClusterConfiguratorClusterUtils::RemoveViewportFromClusterNode(Viewport)
```

<a id="sym-806680"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 88 · function

```
FReply FDisplayClusterConfiguratorTreeItemViewport::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 88–120

```
90 Объявляет — TSharedRef<IDisplayClusterConfiguratorViewTree> ViewTree = GetConfiguratorTree();
91 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
93   Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedItems = ViewTree->GetSelectedItems();
95   Объявляет — TSharedPtr<FDisplayClusterConfiguratorTreeItemViewport> This = SharedThis(this);
96   Если (!SelectedItems.Contains(This))
98     Вызывает SelectedItems.Insert(This, 0)
101   Объявляет — TArray<UObject*> SelectedObjects;
102   Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> SelectedItem : SelectedItems)
104     Вызывает SelectedObjects.Add(SelectedItem->GetObject())
107   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = UE::DisplayClusterConfiguratorClusterEditorUtils::MakeDragDropOperation(SelectedObjects);
109   Если (DragDropOp.IsValid())
111     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
113   Иначе
115     Возвращает FReply::Unhandled()
119 Возвращает FReply::Unhandled()
```

<a id="sym-806681"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 122 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 122–138

```
124 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorViewportDragDropOp>();
125 Если (ViewportDragDropOp.IsValid())
129   Объявляет — TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = Parent.Pin();
130   Если (ParentItem.IsValid())
132     Вызывает ParentItem->HandleDragEnter(DragDropEvent)
133     Завершает вызов без значения
137 Вызывает FDisplayClusterConfiguratorTreeItemCluster::HandleDragEnter(DragDropEvent)
```

<a id="sym-806682"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 140 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 140–151

```
142 Объявляет — TSharedPtr<FDisplayClusterConfiguratorValidatedDragDropOp> ValidatedDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorValidatedDragDropOp>();
143 Если (ValidatedDragDropOp.IsValid())
146   Вызывает ValidatedDragDropOp->SetDropAsInvalid()
147   Завершает вызов без значения
150 Вызывает FDisplayClusterConfiguratorTreeItemCluster::HandleDragLeave(DragDropEvent)
```

<a id="sym-806683"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 153 · function

```
TOptional<EItemDropZone> FDisplayClusterConfiguratorTreeItemViewport::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 153–169

```
155 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorViewportDragDropOp>();
156 Если (ViewportDragDropOp.IsValid())
158   Если (ViewportDragDropOp->CanBeDropped())
160     Возвращает EItemDropZone::BelowItem
162   Иначе
164     Возвращает TOptional<EItemDropZone>()
168 Возвращает FDisplayClusterConfiguratorTreeItemCluster::HandleCanAcceptDrop(DragDropEvent, DropZone, TargetItem)
```

<a id="sym-806684"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 171 · function

```
FReply FDisplayClusterConfiguratorTreeItemViewport::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 171–186

```
173 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorViewportDragDropOp>();
174 Если (ViewportDragDropOp.IsValid())
178   Объявляет — TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = Parent.Pin();
179   Если (ParentItem.IsValid())
181     Возвращает ParentItem->HandleAcceptDrop(DragDropEvent, TargetItem)
185 Возвращает FDisplayClusterConfiguratorTreeItemCluster::HandleAcceptDrop(DragDropEvent, TargetItem)
```

<a id="sym-806685"></a>

## FDisplayClusterConfiguratorTreeItemViewport::OnDisplayNameCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 188 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::OnDisplayNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 188–208

```
192 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
194 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("FDisplayClusterConfiguratorViewCluster", "RenameClusterNode", "Rename Cluster Node"));
195 Объявляет — FString NewName = NewText.ToString();
197 Если (UE::DisplayClusterConfiguratorClusterUtils::RenameViewport(Viewport, NewName))
199   Записывает в Name значение *NewName
201   Вызывает Viewport->MarkPackageDirty()
202   Вызывает ToolkitPtr.Pin()->ClusterChanged()
204 Иначе
206   Вызывает Transaction.Cancel()
```

<a id="sym-806686"></a>

## FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 210 · function

```
bool FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemVisible() const
```

AST · строки 210–214

```
212 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
213 Возвращает Viewport->bIsVisible
```

<a id="sym-806687"></a>

## FDisplayClusterConfiguratorTreeItemViewport::ToggleClusterItemVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 216 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::ToggleClusterItemVisibility()
```

AST · строки 216–229

```
218 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleViewportVisibility", "Toggle Viewport Visibilty"));
220 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
223 Вызывает SaveToTransactionBuffer(Viewport, false)
225 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( Viewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, bIsVisible));
228 Вызывает PropertyView->GetPropertyHandle()->SetValue(!Viewport->bIsVisible)
```

<a id="sym-806688"></a>

## FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 231 · function

```
bool FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemUnlocked() const
```

AST · строки 231–235

```
233 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
234 Возвращает Viewport->bIsUnlocked
```

<a id="sym-806689"></a>

## FDisplayClusterConfiguratorTreeItemViewport::ToggleClusterItemLock

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 237 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::ToggleClusterItemLock()
```

AST · строки 237–250

```
239 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleViewportLock", "Toggle Viewport Lock"));
241 Объявляет — UDisplayClusterConfigurationViewport* Viewport = GetObjectChecked<UDisplayClusterConfigurationViewport>();
244 Вызывает SaveToTransactionBuffer(Viewport, false)
246 Объявляет — const TSharedPtr<ISinglePropertyView> PropertyView = UE::DisplayClusterConfiguratorPropertyUtils::GetPropertyView( Viewport, GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, bIsUnlocked));
249 Вызывает PropertyView->GetPropertyHandle()->SetValue(!Viewport->bIsUnlocked)
```

<a id="sym-806690"></a>

## FDisplayClusterConfiguratorTreeItemViewport::GetClusterItemGroupColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 252 · function

```
FSlateColor FDisplayClusterConfiguratorTreeItemViewport::GetClusterItemGroupColor() const
```

AST · строки 252–276

```
254 Объявляет — TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = Parent.Pin();
255 Объявляет — UDisplayClusterConfigurationHostDisplayData* HostDisplayData = nullptr;
257 Если (ParentItem.IsValid())
259   Объявляет — FDisplayClusterConfiguratorTreeItemClusterNode* ParentClusterNodeItem = StaticCast<FDisplayClusterConfiguratorTreeItemClusterNode*>(ParentItem.Get());
260   Записывает в HostDisplayData значение ParentClusterNodeItem->GetHostDisplayData()
263 Если (!HostDisplayData)
265   Возвращает FLinearColor::Transparent
268 Если (ToolkitPtr.Pin()->IsObjectSelected(HostDisplayData))
270   Возвращает FDisplayClusterConfiguratorStyle::Get().GetColor("DisplayClusterConfigurator.Node.Color.Selected")
272 Иначе
274   Возвращает HostDisplayData->Color
```

<a id="sym-806691"></a>

## FDisplayClusterConfiguratorTreeItemViewport::OnClusterItemGroupClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.cpp, строка 278 · function

```
FReply FDisplayClusterConfiguratorTreeItemViewport::OnClusterItemGroupClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 278–292

```
280 Объявляет — TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = GetParent();
282 Если (ParentItem.IsValid())
284   Если (FDisplayClusterConfiguratorTreeItemClusterNode* ParentClusterNodeItem = StaticCast<FDisplayClusterConfiguratorTreeItemClusterNode*>(ParentItem.Get()))
286     Вызывает ParentClusterNodeItem->SelectHostDisplayData()
287     Возвращает FReply::Handled()
291 Возвращает FReply::Unhandled()
```

<a id="sym-806692"></a>

## FDisplayClusterConfiguratorTreeItemViewport::NDISPLAY_TREE_ITEM_TYPE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 14 · prototype

```
FDisplayClusterConfiguratorTreeItemViewport::NDISPLAY_TREE_ITEM_TYPE(FDisplayClusterConfiguratorTreeItemViewport,FDisplayClusterConfiguratorTreeItemCluster)
```

[Одноимённые определения макроса](macros.md#macro-1579)

<a id="sym-806693"></a>

## FDisplayClusterConfiguratorTreeItemViewport::SetVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 21 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::SetVisible(bool bIsVisible)
```

[Разбор связанной реализации](symbols-0807.md#sym-806676)

<a id="sym-806694"></a>

## FDisplayClusterConfiguratorTreeItemViewport::SetUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 22 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::SetUnlocked(bool bIsUnlocked)
```

[Разбор связанной реализации](symbols-0807.md#sym-806677)

<a id="sym-806695"></a>

## FDisplayClusterConfiguratorTreeItemViewport::OnSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 25 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::OnSelection()
```

[Разбор связанной реализации](symbols-0807.md#sym-806678)

Комментарий исходника

```
~ Begin FDisplayClusterConfiguratorTreeItem Interface
```

<a id="sym-806696"></a>

## FDisplayClusterConfiguratorTreeItemViewport::DeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 27 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::DeleteItem() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806679)

<a id="sym-806697"></a>

## FDisplayClusterConfiguratorTreeItemViewport::CanHideItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 28 · function

```
bool FDisplayClusterConfiguratorTreeItemViewport::CanHideItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-806698"></a>

## FDisplayClusterConfiguratorTreeItemViewport::SetItemHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 29 · function

```
void FDisplayClusterConfiguratorTreeItemViewport::SetItemHidden(bool bIsHidden)
```

Передаёт управление SetVisible с аргументами !bIsHidden. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает SetVisible(!bIsHidden)
```

<a id="sym-806699"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 31 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemViewport::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806680)

<a id="sym-806700"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 32 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806681)

<a id="sym-806701"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 33 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806682)

<a id="sym-806702"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 34 · prototype

```
TOptional<EItemDropZone> FDisplayClusterConfiguratorTreeItemViewport::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806683)

<a id="sym-806703"></a>

## FDisplayClusterConfiguratorTreeItemViewport::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 35 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemViewport::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806684)

<a id="sym-806704"></a>

## FDisplayClusterConfiguratorTreeItemViewport::OnDisplayNameCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 38 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::OnDisplayNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0807.md#sym-806685)

<a id="sym-806705"></a>

## FDisplayClusterConfiguratorTreeItemViewport::CanClusterItemBeHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 40 · function

```
bool FDisplayClusterConfiguratorTreeItemViewport::CanClusterItemBeHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-806706"></a>

## FDisplayClusterConfiguratorTreeItemViewport::CanClusterItemBeLocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 41 · function

```
bool FDisplayClusterConfiguratorTreeItemViewport::CanClusterItemBeLocked() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-806707"></a>

## FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemGrouped

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 42 · function

```
bool FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemGrouped() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-806708"></a>

## FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemVisible

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 44 · prototype

```
bool FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemVisible() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806686)

<a id="sym-806709"></a>

## FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemUnlocked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 45 · prototype

```
bool FDisplayClusterConfiguratorTreeItemViewport::IsClusterItemUnlocked() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806688)

<a id="sym-806710"></a>

## FDisplayClusterConfiguratorTreeItemViewport::ToggleClusterItemVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 47 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::ToggleClusterItemVisibility()
```

[Разбор связанной реализации](symbols-0807.md#sym-806687)

<a id="sym-806711"></a>

## FDisplayClusterConfiguratorTreeItemViewport::ToggleClusterItemLock

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 48 · prototype

```
void FDisplayClusterConfiguratorTreeItemViewport::ToggleClusterItemLock()
```

[Разбор связанной реализации](symbols-0807.md#sym-806689)

<a id="sym-806712"></a>

## FDisplayClusterConfiguratorTreeItemViewport::GetClusterItemGroupColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 50 · prototype

```
FSlateColor FDisplayClusterConfiguratorTreeItemViewport::GetClusterItemGroupColor() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806690)

<a id="sym-806713"></a>

## FDisplayClusterConfiguratorTreeItemViewport::OnClusterItemGroupClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 51 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemViewport::OnClusterItemGroupClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806691)

<a id="sym-806714"></a>

## FDisplayClusterConfiguratorTreeItemViewport::GetHostColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 55 · prototype

```
FSlateColor FDisplayClusterConfiguratorTreeItemViewport::GetHostColor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-806715"></a>

## FDisplayClusterConfiguratorTreeItemViewport::OnHostClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/Cluster/TreeItems/DisplayClusterConfiguratorTreeItemViewport.h, строка 56 · prototype

```
FReply FDisplayClusterConfiguratorTreeItemViewport::OnHostClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-806716"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Add

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeBuilder.cpp, строка 6 · function

```
void FDisplayClusterConfiguratorTreeBuilderOutput::Add(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem,const FName & InParentName,const FName & InParentType,bool bAddToHead)
```

AST · строки 6–9

```
8 Вызывает Add(InItem, InParentName, TArray<FName, TInlineAllocator<1>>({ InParentType }), bAddToHead)
```

<a id="sym-806717"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Add

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeBuilder.cpp, строка 11 · function

```
void FDisplayClusterConfiguratorTreeBuilderOutput::Add(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem,const FName & InParentName,TArrayView<const FName> InParentTypes,bool bAddToHead)
```

AST · строки 11–42

```
13 Объявляет — TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = Find(InParentName, InParentTypes);
14 Если (ParentItem.IsValid())
16   Вызывает InItem->SetParent(ParentItem)
18   Если (bAddToHead)
20     Вызывает ParentItem->GetChildren().Insert(InItem, 0)
22   Иначе
24     Вызывает ParentItem->GetChildren().Add(InItem)
27 Иначе
29   Если (bAddToHead)
31     Вызывает Items.Insert(InItem, 0)
33   Иначе
35     Вызывает Items.Add(InItem)
39 Вызывает LinearItems.Add(InItem)
41 Вызывает InItem->Initialize()
```

<a id="sym-806718"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Find

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeBuilder.cpp, строка 44 · function

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> FDisplayClusterConfiguratorTreeBuilderOutput::Find(const FName & InName,const FName & InType) const
```

AST · строки 44–47

```
46 Возвращает Find(InName, TArray<FName, TInlineAllocator<1>>({ InType }))
```

<a id="sym-806719"></a>

## FDisplayClusterConfiguratorTreeBuilderOutput::Find

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeBuilder.cpp, строка 49 · function

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> FDisplayClusterConfiguratorTreeBuilderOutput::Find(const FName & InName,TArrayView<const FName> InTypes) const
```

AST · строки 49–70

```
51 Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : LinearItems)
53   Объявляет — bool bPassesType = (InTypes.Num() == 0);
54   Перебор — for (const FName& TypeName : InTypes)
56     Если (Item->IsOfTypeByName(TypeName))
58       Записывает в bPassesType значение true
59       Выходит из ближайшего цикла или switch — break;
63   Если (bPassesType && Item->GetAttachName() == InName)
65     Возвращает Item
69 Возвращает nullptr
```

<a id="sym-806720"></a>

## FDisplayClusterConfiguratorTreeBuilder::FDisplayClusterConfiguratorTreeBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeBuilder.cpp, строка 72 · function

```
FDisplayClusterConfiguratorTreeBuilder::FDisplayClusterConfiguratorTreeBuilder(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 72–75

```
73 Инициализирует — : ToolkitPtr(InToolkit)
74 Пустое тело функции.
```

<a id="sym-806721"></a>

## FDisplayClusterConfiguratorTreeBuilder::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeBuilder.cpp, строка 77 · function

```
void FDisplayClusterConfiguratorTreeBuilder::Initialize(const TSharedRef<class IDisplayClusterConfiguratorViewTree> & InConfiguratorTree)
```

Выполняет присваивание ConfiguratorTreePtr из InConfiguratorTree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в ConfiguratorTreePtr значение InConfiguratorTree
```

<a id="sym-806722"></a>

## FDisplayClusterConfiguratorTreeBuilder::FDisplayClusterConfiguratorTreeBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeBuilder.h, строка 17 · prototype

```
FDisplayClusterConfiguratorTreeBuilder::FDisplayClusterConfiguratorTreeBuilder(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

[Разбор связанной реализации](symbols-0807.md#sym-806720)

<a id="sym-806723"></a>

## FDisplayClusterConfiguratorTreeBuilder::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeBuilder.h, строка 20 · prototype

```
void FDisplayClusterConfiguratorTreeBuilder::Initialize(const TSharedRef<IDisplayClusterConfiguratorViewTree> & InConfiguratorTree)
```

[Разбор связанной реализации](symbols-0807.md#sym-806721)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorTreeBuilder interface
```

<a id="sym-806724"></a>

## FDisplayClusterConfiguratorTreeItem::MakeTreeRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 18 · function

```
TSharedRef<ITableRow> FDisplayClusterConfiguratorTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,const TAttribute<FText> & InFilterText)
```

AST · строки 18–23

```
20 Возвращает SNew(SDisplayClusterConfiguratorTreeItemRow, InOwnerTable) .FilterText(InFilterText) .Item(SharedThis(this))
```

<a id="sym-806725"></a>

## FDisplayClusterConfiguratorTreeItem::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 25 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorTreeItem::GenerateWidgetForColumn(const FName & ColumnName,TSharedPtr<ITableRow> TableRow,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 25–54

```
27 Если (ColumnName == IDisplayClusterConfiguratorViewTree::Columns::Item)
29   Объявляет — TSharedPtr<SHorizontalBox> RowBox = SNew(SHorizontalBox);
30   Вызывает FillItemColumn(RowBox, FilterText, InIsSelected)
32   Возвращает SNew(SBox) .MinDesiredHeight(20.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew(SExpanderArrow, TableRow) .IndentAmount(12) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ RowBox.ToSharedRef() ] ]
53 Возвращает SNullWidget::NullWidget
```

<a id="sym-806726"></a>

## FDisplayClusterConfiguratorTreeItem::GetParentObjectsRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 56 · function

```
void FDisplayClusterConfiguratorTreeItem::GetParentObjectsRecursive(TArray<UObject * > & OutObjects) const
```

AST · строки 56–63

```
58 Если (TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = GetParent())
60   Вызывает OutObjects.Add(ParentItem->GetObject())
61   Вызывает ParentItem->GetParentObjectsRecursive(OutObjects)
```

<a id="sym-806727"></a>

## FDisplayClusterConfiguratorTreeItem::GetChildrenObjectsRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 65 · function

```
void FDisplayClusterConfiguratorTreeItem::GetChildrenObjectsRecursive(TArray<UObject * > & OutObjects) const
```

AST · строки 65–73

```
67 Объявляет — const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>>& ItemChildren = GetChildrenConst();
68 Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& TreeItem : ItemChildren)
70   Вызывает OutObjects.Add(TreeItem->GetObject())
71   Вызывает TreeItem->GetChildrenObjectsRecursive(OutObjects)
```

<a id="sym-806728"></a>

## FDisplayClusterConfiguratorTreeItem::CanRenameItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 75 · function

```
bool FDisplayClusterConfiguratorTreeItem::CanRenameItem() const
```

Возвращает результат применения оператора ! к bRoot.

AST · строки 75–78

```
77 Возвращает !bRoot
```

<a id="sym-806729"></a>

## FDisplayClusterConfiguratorTreeItem::CanDeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 80 · function

```
bool FDisplayClusterConfiguratorTreeItem::CanDeleteItem() const
```

Возвращает результат применения оператора ! к bRoot.

AST · строки 80–83

```
82 Возвращает !bRoot
```

<a id="sym-806730"></a>

## FDisplayClusterConfiguratorTreeItem::CanDuplicateItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 85 · function

```
bool FDisplayClusterConfiguratorTreeItem::CanDuplicateItem() const
```

Возвращает результат применения оператора ! к bRoot.

AST · строки 85–88

```
87 Возвращает !bRoot
```

<a id="sym-806731"></a>

## FDisplayClusterConfiguratorTreeItem::RequestRename

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 90 · function

```
void FDisplayClusterConfiguratorTreeItem::RequestRename()
```

AST · строки 90–96

```
92 Если (CanRenameItem())
94   Вызывает DisplayNameTextBlock->EnterEditingMode()
```

<a id="sym-806732"></a>

## FDisplayClusterConfiguratorTreeItem::IsChildOfRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 98 · function

```
bool FDisplayClusterConfiguratorTreeItem::IsChildOfRecursive(const TSharedRef<IDisplayClusterConfiguratorTreeItem> & InTreeItem) const
```

AST · строки 98–110

```
100 Если (TSharedPtr<IDisplayClusterConfiguratorTreeItem> ParentItem = GetParent())
102   Если (ParentItem->GetRowItemName() == InTreeItem->GetRowItemName())
104     Возвращает true
106   Возвращает ParentItem->IsChildOfRecursive(InTreeItem)
109 Возвращает false
```

<a id="sym-806733"></a>

## FDisplayClusterConfiguratorTreeItem::IsSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 112 · function

```
bool FDisplayClusterConfiguratorTreeItem::IsSelected()
```

AST · строки 112–129

```
114 Объявляет — TArray<UObject*> SelectedObjects = ToolkitPtr.Pin()->GetSelectedObjects();
116 Объявляет — UObject* const* SelectedObject = SelectedObjects.FindByPredicate([this](const UObject* InObject) { return InObject == GetObject(); });
121 Если (SelectedObject != nullptr)
123   Объявляет — UObject* Obj = *SelectedObject;
125   Возвращает Obj != nullptr
128 Возвращает false
```

<a id="sym-806734"></a>

## FDisplayClusterConfiguratorTreeItem::IsSelected::__anon1f943e650102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 117 · function

```
FDisplayClusterConfiguratorTreeItem::IsSelected::__anon1f943e650102(const UObject* InObject)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this]
118 Возвращает InObject == GetObject()
```

<a id="sym-806735"></a>

## FDisplayClusterConfiguratorTreeItem::ApplyFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 131 · function

```
EDisplayClusterConfiguratorTreeFilterResult FDisplayClusterConfiguratorTreeItem::ApplyFilter(const TSharedPtr<FTextFilterExpressionEvaluator> & TextFilter)
```

AST · строки 131–150

```
133 Объявляет — EDisplayClusterConfiguratorTreeFilterResult Result = EDisplayClusterConfiguratorTreeFilterResult::Shown;
135 Если (TextFilter.IsValid())
137   Если (TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(GetRowItemName().ToString())))
139     Записывает в Result значение EDisplayClusterConfiguratorTreeFilterResult::ShownHighlighted
141   Иначе
143     Записывает в Result значение EDisplayClusterConfiguratorTreeFilterResult::Hidden
147 Вызывает SetFilterResult(Result)
149 Возвращает Result
```

<a id="sym-806736"></a>

## FDisplayClusterConfiguratorTreeItem::FillItemColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 152 · function

```
void FDisplayClusterConfiguratorTreeItem::FillItemColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 152–179

```
154 Операция — Box->AddSlot() .AutoWidth() .Padding(FMargin(0.f, 1.f, 6.f, 1.f)) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FDisplayClusterConfiguratorStyle::Get().GetBrush(*GetIconStyle())) ] ]
169 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(DisplayNameTextBlock, SInlineEditableTextBlock) .Text(this, &FDisplayClusterConfiguratorTreeItem::GetRowItemText) .HighlightText(FilterText) .IsReadOnly(this, &FDisplayClusterConfiguratorTreeItem::IsReadOnly) .OnTextCommitted(this, &FDisplayClusterConfiguratorTreeItem::OnDisplayNameCommitted) ]
```

<a id="sym-806737"></a>

## FDisplayClusterConfiguratorTreeItem::IsReadOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 181 · function

```
bool FDisplayClusterConfiguratorTreeItem::IsReadOnly() const
```

AST · строки 181–184

```
183 Возвращает !CanRenameItem()
```

<a id="sym-806738"></a>

## FDisplayClusterConfiguratorTreeItem::GetRowItemText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.cpp, строка 186 · function

```
FText FDisplayClusterConfiguratorTreeItem::GetRowItemText() const
```

AST · строки 186–189

```
188 Возвращает FText::FromName(GetRowItemName())
```

<a id="sym-806739"></a>

## FDisplayClusterConfiguratorTreeItem::FDisplayClusterConfiguratorTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 20 · function

```
FDisplayClusterConfiguratorTreeItem::FDisplayClusterConfiguratorTreeItem(const TSharedRef<IDisplayClusterConfiguratorViewTree> & InViewTree,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,UObject * InObjectToEdit,bool InbRoot)
```

AST · строки 20–30

```
25 Инициализирует — : ViewTreePtr(InViewTree) , ToolkitPtr(InToolkit) , FilterResult(EDisplayClusterConfiguratorTreeFilterResult::Shown) , ObjectToEdit(InObjectToEdit) , bRoot(InbRoot)
30 Пустое тело функции.
```

<a id="sym-806740"></a>

## FDisplayClusterConfiguratorTreeItem::OnSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 34 · function

```
void FDisplayClusterConfiguratorTreeItem::OnSelection()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-806741"></a>

## FDisplayClusterConfiguratorTreeItem::GetObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 35 · function

```
UObject * FDisplayClusterConfiguratorTreeItem::GetObject() const
```

Возвращает результат ObjectToEdit.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает ObjectToEdit.Get()
```

<a id="sym-806742"></a>

## FDisplayClusterConfiguratorTreeItem::IsSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 36 · prototype

```
bool FDisplayClusterConfiguratorTreeItem::IsSelected()
```

[Разбор связанной реализации](symbols-0807.md#sym-806733)

<a id="sym-806743"></a>

## FDisplayClusterConfiguratorTreeItem::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 41 · function

```
void FDisplayClusterConfiguratorTreeItem::Initialize()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-806744"></a>

## FDisplayClusterConfiguratorTreeItem::MakeTreeRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 42 · prototype

```
TSharedRef<ITableRow> FDisplayClusterConfiguratorTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,const TAttribute<FText> & InFilterText)
```

[Разбор связанной реализации](symbols-0807.md#sym-806724)

<a id="sym-806745"></a>

## FDisplayClusterConfiguratorTreeItem::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 43 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorTreeItem::GenerateWidgetForColumn(const FName & ColumnName,TSharedPtr<ITableRow> TableRow,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0807.md#sym-806725)

<a id="sym-806746"></a>

## FDisplayClusterConfiguratorTreeItem::GenerateInlineEditWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 44 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorTreeItem::GenerateInlineEditWidget(const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

AST · строки 44–44

```
44 Возвращает SNullWidget::NullWidget
```

<a id="sym-806747"></a>

## FDisplayClusterConfiguratorTreeItem::HasInlineEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 45 · function

```
bool FDisplayClusterConfiguratorTreeItem::HasInlineEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-806748"></a>

## FDisplayClusterConfiguratorTreeItem::ToggleInlineEditorExpansion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 46 · function

```
void FDisplayClusterConfiguratorTreeItem::ToggleInlineEditorExpansion()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-806749"></a>

## FDisplayClusterConfiguratorTreeItem::IsInlineEditorExpanded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 47 · function

```
bool FDisplayClusterConfiguratorTreeItem::IsInlineEditorExpanded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-806750"></a>

## FDisplayClusterConfiguratorTreeItem::GetAttachName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 48 · function

```
FName FDisplayClusterConfiguratorTreeItem::GetAttachName() const
```

Возвращает результат GetRowItemName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает GetRowItemName()
```

<a id="sym-806751"></a>

## FDisplayClusterConfiguratorTreeItem::GetIconStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 49 · function

```
FString FDisplayClusterConfiguratorTreeItem::GetIconStyle() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает FString()
```

<a id="sym-806752"></a>

## FDisplayClusterConfiguratorTreeItem::GetParentObjectsRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 50 · prototype

```
void FDisplayClusterConfiguratorTreeItem::GetParentObjectsRecursive(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806726)

<a id="sym-806753"></a>

## FDisplayClusterConfiguratorTreeItem::GetChildrenObjectsRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 51 · prototype

```
void FDisplayClusterConfiguratorTreeItem::GetChildrenObjectsRecursive(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806727)

<a id="sym-806754"></a>

## FDisplayClusterConfiguratorTreeItem::CanRenameItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 52 · prototype

```
bool FDisplayClusterConfiguratorTreeItem::CanRenameItem() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806728)

<a id="sym-806755"></a>

## FDisplayClusterConfiguratorTreeItem::RequestRename

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 53 · prototype

```
void FDisplayClusterConfiguratorTreeItem::RequestRename()
```

[Разбор связанной реализации](symbols-0807.md#sym-806731)

<a id="sym-806756"></a>

## FDisplayClusterConfiguratorTreeItem::CanDeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 54 · prototype

```
bool FDisplayClusterConfiguratorTreeItem::CanDeleteItem() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806729)

<a id="sym-806757"></a>

## FDisplayClusterConfiguratorTreeItem::DeleteItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 55 · function

```
void FDisplayClusterConfiguratorTreeItem::DeleteItem() const
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-806758"></a>

## FDisplayClusterConfiguratorTreeItem::CanDuplicateItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 56 · prototype

```
bool FDisplayClusterConfiguratorTreeItem::CanDuplicateItem() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806730)

<a id="sym-806759"></a>

## FDisplayClusterConfiguratorTreeItem::CanHideItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 57 · function

```
bool FDisplayClusterConfiguratorTreeItem::CanHideItem() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-806760"></a>

## FDisplayClusterConfiguratorTreeItem::SetItemHidden

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 58 · function

```
void FDisplayClusterConfiguratorTreeItem::SetItemHidden(bool bIsHidden)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-806761"></a>

## FDisplayClusterConfiguratorTreeItem::OnItemDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 60 · function

```
void FDisplayClusterConfiguratorTreeItem::OnItemDoubleClicked()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-806762"></a>

## FDisplayClusterConfiguratorTreeItem::OnMouseEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 61 · function

```
void FDisplayClusterConfiguratorTreeItem::OnMouseEnter()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-806763"></a>

## FDisplayClusterConfiguratorTreeItem::OnMouseLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 62 · function

```
void FDisplayClusterConfiguratorTreeItem::OnMouseLeave()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-806764"></a>

## FDisplayClusterConfiguratorTreeItem::IsHovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 63 · function

```
bool FDisplayClusterConfiguratorTreeItem::IsHovered() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-806765"></a>

## FDisplayClusterConfiguratorTreeItem::IsChildOfRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 64 · prototype

```
bool FDisplayClusterConfiguratorTreeItem::IsChildOfRecursive(const TSharedRef<IDisplayClusterConfiguratorTreeItem> & InParentTreeItem) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806732)

<a id="sym-806766"></a>

## FDisplayClusterConfiguratorTreeItem::IsRoot

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 65 · function

```
bool FDisplayClusterConfiguratorTreeItem::IsRoot() const
```

AST · строки 65–65

```
65 Возвращает bRoot
```

<a id="sym-806767"></a>

## FDisplayClusterConfiguratorTreeItem::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 66 · function

```
FReply FDisplayClusterConfiguratorTreeItem::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает FReply::Unhandled()
```

<a id="sym-806768"></a>

## FDisplayClusterConfiguratorTreeItem::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 67 · function

```
void FDisplayClusterConfiguratorTreeItem::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-806769"></a>

## FDisplayClusterConfiguratorTreeItem::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 68 · function

```
void FDisplayClusterConfiguratorTreeItem::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-806770"></a>

## FDisplayClusterConfiguratorTreeItem::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 69 · function

```
TOptional<EItemDropZone> FDisplayClusterConfiguratorTreeItem::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 69–69

```
69 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-806771"></a>

## FDisplayClusterConfiguratorTreeItem::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 70 · function

```
FReply FDisplayClusterConfiguratorTreeItem::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает FReply::Unhandled()
```

<a id="sym-806772"></a>

## FDisplayClusterConfiguratorTreeItem::HandleDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 71 · function

```
FReply FDisplayClusterConfiguratorTreeItem::HandleDrop(FDragDropEvent const & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FReply::Unhandled()
```

<a id="sym-806773"></a>

## FDisplayClusterConfiguratorTreeItem::GetParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 72 · function

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> FDisplayClusterConfiguratorTreeItem::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает Parent.Pin()
```

<a id="sym-806774"></a>

## FDisplayClusterConfiguratorTreeItem::SetParent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 73 · function

```
void FDisplayClusterConfiguratorTreeItem::SetParent(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InParent)
```

Выполняет присваивание Parent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в Parent значение InParent
```

<a id="sym-806775"></a>

## FDisplayClusterConfiguratorTreeItem::GetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 74 · function

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & FDisplayClusterConfiguratorTreeItem::GetChildren()
```

Границы Ctags · строки 74–74

```
74 Возвращает Children
```

<a id="sym-806776"></a>

## FDisplayClusterConfiguratorTreeItem::GetChildrenConst

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 75 · function

```
const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & FDisplayClusterConfiguratorTreeItem::GetChildrenConst() const
```

Границы Ctags · строки 75–75

```
75 Возвращает Children
```

<a id="sym-806777"></a>

## FDisplayClusterConfiguratorTreeItem::GetFilteredChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 76 · function

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & FDisplayClusterConfiguratorTreeItem::GetFilteredChildren()
```

Границы Ctags · строки 76–76

```
76 Возвращает FilteredChildren
```

<a id="sym-806778"></a>

## FDisplayClusterConfiguratorTreeItem::GetConfiguratorTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 77 · function

```
TSharedRef<IDisplayClusterConfiguratorViewTree> FDisplayClusterConfiguratorTreeItem::GetConfiguratorTree() const
```

AST · строки 77–77

```
77 Возвращает ViewTreePtr.Pin().ToSharedRef()
```

<a id="sym-806779"></a>

## FDisplayClusterConfiguratorTreeItem::ApplyFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 78 · prototype

```
EDisplayClusterConfiguratorTreeFilterResult FDisplayClusterConfiguratorTreeItem::ApplyFilter(const TSharedPtr<FTextFilterExpressionEvaluator> & TextFilter)
```

[Разбор связанной реализации](symbols-0807.md#sym-806735)

<a id="sym-806780"></a>

## FDisplayClusterConfiguratorTreeItem::GetFilterResult

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 79 · function

```
EDisplayClusterConfiguratorTreeFilterResult FDisplayClusterConfiguratorTreeItem::GetFilterResult() const
```

AST · строки 79–79

```
79 Возвращает FilterResult
```

<a id="sym-806781"></a>

## FDisplayClusterConfiguratorTreeItem::SetFilterResult

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 80 · function

```
void FDisplayClusterConfiguratorTreeItem::SetFilterResult(EDisplayClusterConfiguratorTreeFilterResult InResult)
```

Выполняет присваивание FilterResult из InResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в FilterResult значение InResult
```

<a id="sym-806782"></a>

## FDisplayClusterConfiguratorTreeItem::OnDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 81 · function

```
FReply FDisplayClusterConfiguratorTreeItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает FReply::Unhandled()
```

<a id="sym-806783"></a>

## FDisplayClusterConfiguratorTreeItem::IsInitiallyExpanded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 82 · function

```
bool FDisplayClusterConfiguratorTreeItem::IsInitiallyExpanded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-806784"></a>

## FDisplayClusterConfiguratorTreeItem::FillItemColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 86 · prototype

```
void FDisplayClusterConfiguratorTreeItem::FillItemColumn(TSharedPtr<SHorizontalBox> Box,const TAttribute<FText> & FilterText,FIsSelected InIsSelected)
```

[Разбор связанной реализации](symbols-0807.md#sym-806736)

<a id="sym-806785"></a>

## FDisplayClusterConfiguratorTreeItem::IsReadOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 88 · prototype

```
bool FDisplayClusterConfiguratorTreeItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806737)

<a id="sym-806786"></a>

## FDisplayClusterConfiguratorTreeItem::OnDisplayNameCommitted

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 89 · function

```
void FDisplayClusterConfiguratorTreeItem::OnDisplayNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-806787"></a>

## FDisplayClusterConfiguratorTreeItem::GetRowItemText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 91 · prototype

```
FText FDisplayClusterConfiguratorTreeItem::GetRowItemText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806738)

<a id="sym-806788"></a>

## FDisplayClusterConfiguratorTreeItem::GetObjectChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeItem.h, строка 94 · function

```
TObjectType * FDisplayClusterConfiguratorTreeItem::GetObjectChecked() const
```

AST · строки 94–99

```
96 Объявляет — TObjectType* CastedObject = Cast<TObjectType>(ObjectToEdit.Get());
97 Вызывает check(CastedObject)
98 Возвращает CastedObject
```

<a id="sym-806789"></a>

## FDisplayClusterConfiguratorTreeViewCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeViewCommands.cpp, строка 7 · function

```
void FDisplayClusterConfiguratorTreeViewCommands::RegisterCommands()
```

AST · строки 7–21

```
9 Ветка препроцессора — #if PLATFORM_MAC
10   Объявляет — EModifierKey::Type PlatformControlKey = EModifierKey::Command;
11   Ветка препроцессора — #else
12     Объявляет — EModifierKey::Type PlatformControlKey = EModifierKey::Control;
15 Вызывает UI_COMMAND(ShowAll, "Show All Cluster Items", "Shows all cluster items in the configuration", EUserInterfaceActionType::Button, FInputChord(PlatformControlKey, EKeys::H))
16 Вызывает UI_COMMAND(ShowSelectedOnly, "Show Only Selected", "Shows only the selected cluster items", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(ShowSelected, "Show Selected", "Shows the selected cluster items", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::H))
18 Вызывает UI_COMMAND(HideSelected, "Hide Selected", "Hides the selected cluster items", EUserInterfaceActionType::Button, FInputChord(EKeys::H))
20 Вызывает UI_COMMAND(SetAsPrimary, "Set as Primary", "Sets this cluster node as the primary node", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-806790"></a>

## FDisplayClusterConfiguratorTreeViewCommands::FDisplayClusterConfiguratorTreeViewCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeViewCommands.h, строка 15 · function

```
FDisplayClusterConfiguratorTreeViewCommands::FDisplayClusterConfiguratorTreeViewCommands()
```

AST · строки 15–23

```
16 Инициализирует — : TCommands<FDisplayClusterConfiguratorTreeViewCommands> ( TEXT("ConfiguratorViewTree"), // Context name for fast lookup NSLOCTEXT("Contexts", "ConfiguratorViewTree", "Configurator View Tree"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
23 Пустое тело функции.
```

<a id="sym-806791"></a>

## FDisplayClusterConfiguratorTreeViewCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorTreeViewCommands.h, строка 27 · prototype

```
void FDisplayClusterConfiguratorTreeViewCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0807.md#sym-806789)

Комментарий исходника

```
Initialize commands
```

<a id="sym-806792"></a>

## FDisplayClusterConfiguratorViewTree::FDisplayClusterConfiguratorViewTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 16 · function

```
FDisplayClusterConfiguratorViewTree::FDisplayClusterConfiguratorViewTree(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit)
```

AST · строки 16–24

```
17 Инициализирует — : ToolkitPtr(InToolkit) , bEnabled(false)
20 Вызывает GEditor->RegisterForUndo(this)
22 Записывает в SortedColumn значение IDisplayClusterConfiguratorViewTree::Columns::Item
23 Записывает в SortMode значение EColumnSortMode::Ascending
```

<a id="sym-806793"></a>

## FDisplayClusterConfiguratorViewTree::~FDisplayClusterConfiguratorViewTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 26 · function

```
FDisplayClusterConfiguratorViewTree::~FDisplayClusterConfiguratorViewTree()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-806794"></a>

## FDisplayClusterConfiguratorViewTree::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 31 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewTree::CreateWidget()
```

AST · строки 31–44

```
33 Вызывает ToolkitPtr.Pin()->RegisterOnConfigReloaded(IDisplayClusterConfiguratorBlueprintEditor::FOnConfigReloadedDelegate::CreateSP(this, &FDisplayClusterConfiguratorViewTree::OnConfigReloaded))
34 Вызывает ToolkitPtr.Pin()->RegisterOnObjectSelected(IDisplayClusterConfiguratorBlueprintEditor::FOnObjectSelectedDelegate::CreateSP(this, &FDisplayClusterConfiguratorViewTree::OnObjectSelected))
36 Если (!ViewTree.IsValid())
38   Вызывает TreeBuilder->Initialize(SharedThis(this))
40   Вызывает SAssignNew(ViewTree, SDisplayClusterConfiguratorViewTree, ToolkitPtr.Pin().ToSharedRef(), TreeBuilder.ToSharedRef(), SharedThis(this))
43 Возвращает ViewTree.ToSharedRef()
```

<a id="sym-806795"></a>

## FDisplayClusterConfiguratorViewTree::GetWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 46 · function

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewTree::GetWidget()
```

Возвращает результат ViewTree.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает ViewTree.ToSharedRef()
```

<a id="sym-806796"></a>

## FDisplayClusterConfiguratorViewTree::OnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 51 · function

```
void FDisplayClusterConfiguratorViewTree::OnConfigReloaded()
```

Передаёт управление ViewTree->OnConfigReloaded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает ViewTree->OnConfigReloaded()
```

<a id="sym-806797"></a>

## FDisplayClusterConfiguratorViewTree::OnObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 56 · function

```
void FDisplayClusterConfiguratorViewTree::OnObjectSelected()
```

AST · строки 56–79

```
58 Объявляет — TArray<UObject*> SelectedObjects = ToolkitPtr.Pin()->GetSelectedObjects();
60 Если (!SelectedObjects.Num())
62   Вызывает ClearSelection()
63   Завершает вызов без значения
66 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> TreeItems = ViewTree->GetAllItemsFlattened();
68 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedTreeItems;
69 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem : TreeItems)
71   Объявляет — UObject* Object = TreeItem->GetObject();
72   Если (SelectedObjects.Contains(Object))
74     Вызывает SelectedTreeItems.Add(TreeItem)
78 Вызывает SetSelectedItems(SelectedTreeItems)
```

<a id="sym-806798"></a>

## FDisplayClusterConfiguratorViewTree::SetEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 81 · function

```
void FDisplayClusterConfiguratorViewTree::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bEnabled значение bInEnabled
```

<a id="sym-806799"></a>

## FDisplayClusterConfiguratorViewTree::GetEditorData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 86 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorViewTree::GetEditorData() const
```

AST · строки 86–89

```
88 Возвращает ToolkitPtr.Pin()->GetEditorData()
```

<a id="sym-806800"></a>

## FDisplayClusterConfiguratorViewTree::ConstructColumns

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 91 · function

```
void FDisplayClusterConfiguratorViewTree::ConstructColumns(TArray<SHeaderRow::FColumn::FArguments> & OutColumnArgs)
```

AST · строки 91–99

```
93 Вызывает OutColumnArgs.Add(SHeaderRow::Column(IDisplayClusterConfiguratorViewTree::Columns::Item) .DefaultLabel(LOCTEXT("DisplayClusterConfiguratorNameLabel", "Items")) .FillWidth(0.5f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &FDisplayClusterConfiguratorViewTree::GetSortMode, IDisplayClusterConfiguratorViewTree::Columns::Item) .OnSort(this, &FDisplayClusterConfiguratorViewTree::OnSort))
```

<a id="sym-806801"></a>

## FDisplayClusterConfiguratorViewTree::SetHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 101 · function

```
void FDisplayClusterConfiguratorViewTree::SetHoveredItem(const TSharedRef<IDisplayClusterConfiguratorTreeItem> & InTreeItem)
```

AST · строки 101–105

```
103 Записывает в HoveredTreeItemPtr значение InTreeItem
104 Вызывает OnHoveredItemSet.Broadcast(InTreeItem)
```

<a id="sym-806802"></a>

## FDisplayClusterConfiguratorViewTree::ClearHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 107 · function

```
void FDisplayClusterConfiguratorViewTree::ClearHoveredItem()
```

AST · строки 107–111

```
109 Записывает в HoveredTreeItemPtr значение nullptr
110 Вызывает OnHoveredItemCleared.Broadcast()
```

<a id="sym-806803"></a>

## FDisplayClusterConfiguratorViewTree::Filter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 113 · function

```
void FDisplayClusterConfiguratorViewTree::Filter(const FDisplayClusterConfiguratorTreeFilterArgs & InArgs,const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InItems,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutFilteredItems)
```

AST · строки 113–121

```
115 Вызывает OutFilteredItems.Empty()
117 Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : InItems)
119   Вызывает FilterItem(Item, InArgs, OutFilteredItems)
```

<a id="sym-806804"></a>

## FDisplayClusterConfiguratorViewTree::FilterItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 123 · function

```
EDisplayClusterConfiguratorTreeFilterResult FDisplayClusterConfiguratorViewTree::FilterItem(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem,const FDisplayClusterConfiguratorTreeFilterArgs & InArgs,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutFilteredItems)
```

AST · строки 123–164

```
125 Объявляет — const bool bIsFlatteningHierarchy = InArgs.TextFilter.IsValid() && InArgs.bFlattenHierarchyOnFilter;
127 Вызывает InItem->GetFilteredChildren().Empty()
130 Объявляет — EDisplayClusterConfiguratorTreeFilterResult DescendantsFilterResult = EDisplayClusterConfiguratorTreeFilterResult::Hidden;
131 Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : InItem->GetChildren())
133   Объявляет — EDisplayClusterConfiguratorTreeFilterResult ChildResult = FilterItem(Item, InArgs, OutFilteredItems);
135   Если (ChildResult != EDisplayClusterConfiguratorTreeFilterResult::Hidden && !bIsFlatteningHierarchy)
137     Вызывает InItem->GetFilteredChildren().Add(Item)
140   Если (ChildResult > DescendantsFilterResult)
142     Записывает в DescendantsFilterResult значение ChildResult
147 Объявляет — EDisplayClusterConfiguratorTreeFilterResult ItemFilterResult = InItem->ApplyFilter(InArgs.TextFilter);
148 Если (!bIsFlatteningHierarchy && DescendantsFilterResult > ItemFilterResult)
150   Записывает в ItemFilterResult значение EDisplayClusterConfiguratorTreeFilterResult::ShownDescendant
151   Вызывает InItem->SetFilterResult(ItemFilterResult)
155 Если (ItemFilterResult != EDisplayClusterConfiguratorTreeFilterResult::Hidden)
157   Если (bIsFlatteningHierarchy || !InItem->GetParent().IsValid())
159     Вызывает OutFilteredItems.Add(InItem)
163 Возвращает ItemFilterResult
```

<a id="sym-806805"></a>

## FDisplayClusterConfiguratorViewTree::Sort

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 166 · function

```
void FDisplayClusterConfiguratorViewTree::Sort(const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InItems,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutSortedItems)
```

AST · строки 166–186

```
168 Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : InItems)
170   Вызывает SortItem(Item)
171   Вызывает OutSortedItems.Add(Item)
174 Если (SortMode != EColumnSortMode::None)
176   Если (SortedColumn == IDisplayClusterConfiguratorViewTree::Columns::Item)
178     Вызывает Algo::SortBy(OutSortedItems, [this](const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item) { return Item->GetRowItemName(); }, FNameLexicalLess())
181   Если (SortMode == EColumnSortMode::Descending)
183     Вызывает Algo::Reverse(OutSortedItems)
```

<a id="sym-806806"></a>

## FDisplayClusterConfiguratorViewTree::Sort::__anon8e4774110102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 178 · function

```
FDisplayClusterConfiguratorViewTree::Sort::__anon8e4774110102(const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [this]
178 Возвращает Item->GetRowItemName()
```

<a id="sym-806807"></a>

## FDisplayClusterConfiguratorViewTree::SortItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 188 · function

```
void FDisplayClusterConfiguratorViewTree::SortItem(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem)
```

AST · строки 188–207

```
190 Если (InItem.IsValid() && InItem->GetChildren().Num() && SortMode != EColumnSortMode::None)
192   Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Child : InItem->GetChildren())
194     Вызывает SortItem(Child)
197   Если (SortedColumn == IDisplayClusterConfiguratorViewTree::Columns::Item)
199     Вызывает Algo::SortBy(InItem->GetChildren(), [this](const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Child) { return Child->GetRowItemName(); }, FNameLexicalLess())
202   Если (SortMode == EColumnSortMode::Descending)
204     Вызывает Algo::Reverse(InItem->GetChildren())
```

<a id="sym-806808"></a>

## FDisplayClusterConfiguratorViewTree::SortItem::__anon8e4774110202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 199 · function

```
FDisplayClusterConfiguratorViewTree::SortItem::__anon8e4774110202(const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Child)
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [this]
199 Возвращает Child->GetRowItemName()
```

<a id="sym-806809"></a>

## FDisplayClusterConfiguratorViewTree::GetSortMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 209 · function

```
EColumnSortMode::Type FDisplayClusterConfiguratorViewTree::GetSortMode(const FName InColumnId) const
```

AST · строки 209–217

```
211 Если (SortedColumn != InColumnId)
213   Возвращает EColumnSortMode::None
216 Возвращает SortMode
```

<a id="sym-806810"></a>

## FDisplayClusterConfiguratorViewTree::OnSort

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 219 · function

```
void FDisplayClusterConfiguratorViewTree::OnSort(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 219–225

```
221 Записывает в SortedColumn значение InColumnId
222 Записывает в SortMode значение InSortMode
224 Вызывает ViewTree->ApplySortAndFilter()
```

<a id="sym-806811"></a>

## FDisplayClusterConfiguratorViewTree::RebuildTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 227 · function

```
void FDisplayClusterConfiguratorViewTree::RebuildTree()
```

Передаёт управление ViewTree->RebuildTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает ViewTree->RebuildTree()
```

<a id="sym-806812"></a>

## FDisplayClusterConfiguratorViewTree::SetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 232 · function

```
void FDisplayClusterConfiguratorViewTree::SetSelectedItems(const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InTreeItems)
```

AST · строки 232–243

```
234 Если (InTreeItems.Num() > 0)
236   Вызывает ViewTree->ClearSelection()
237   Вызывает ViewTree->SetSelectedItems(InTreeItems)
239 Иначе
241   Вызывает ClearSelection()
```

<a id="sym-806813"></a>

## FDisplayClusterConfiguratorViewTree::ClearSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 245 · function

```
void FDisplayClusterConfiguratorViewTree::ClearSelection()
```

Передаёт управление ViewTree->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает ViewTree->ClearSelection()
```

<a id="sym-806814"></a>

## FDisplayClusterConfiguratorViewTree::GetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 250 · function

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> FDisplayClusterConfiguratorViewTree::GetSelectedItems() const
```

Возвращает результат ViewTree->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает ViewTree->GetSelectedItems()
```

<a id="sym-806815"></a>

## FDisplayClusterConfiguratorViewTree::GetSelectedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 255 · function

```
void FDisplayClusterConfiguratorViewTree::GetSelectedObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 255–267

```
257 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedItems = ViewTree->GetSelectedItems();
259 Вызывает OutObjects.Empty(SelectedItems.Num())
260 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem> SelectedItem : SelectedItems)
262   Если (SelectedItem.IsValid() && SelectedItem->GetObject())
264     Вызывает OutObjects.Add(SelectedItem->GetObject())
```

<a id="sym-806816"></a>

## FDisplayClusterConfiguratorViewTree::FindAndSelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 269 · function

```
void FDisplayClusterConfiguratorViewTree::FindAndSelectObjects(const TArray<UObject * > & ObjectsToSelect)
```

AST · строки 269–283

```
271 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> AllItems = ViewTree->GetAllItemsFlattened();
272 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> ItemsToSelect;
274 Перебор — for (const TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : AllItems)
276   Если (ObjectsToSelect.Contains(Item->GetObject()))
278     Вызывает ItemsToSelect.Add(Item)
282 Вызывает SetSelectedItems(ItemsToSelect)
```

<a id="sym-806817"></a>

## FDisplayClusterConfiguratorViewTree::GetHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 285 · function

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> FDisplayClusterConfiguratorViewTree::GetHoveredItem() const
```

Возвращает результат HoveredTreeItemPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает HoveredTreeItemPtr.Pin()
```

<a id="sym-806818"></a>

## FDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 290 · function

```
FDelegateHandle FDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemSet(const FOnHoveredItemSetDelegate & Delegate)
```

Возвращает результат OnHoveredItemSet.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает OnHoveredItemSet.Add(Delegate)
```

<a id="sym-806819"></a>

## FDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 295 · function

```
void FDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemSet(FDelegateHandle DelegateHandle)
```

Передаёт управление OnHoveredItemSet.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает OnHoveredItemSet.Remove(DelegateHandle)
```

<a id="sym-806820"></a>

## FDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemCleared

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 300 · function

```
FDelegateHandle FDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemCleared(const FOnHoveredItemClearedDelegate & Delegate)
```

Возвращает результат OnHoveredItemCleared.Add с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает OnHoveredItemCleared.Add(Delegate)
```

<a id="sym-806821"></a>

## FDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemCleared

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.cpp, строка 305 · function

```
void FDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemCleared(FDelegateHandle DelegateHandle)
```

Передаёт управление OnHoveredItemCleared.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает OnHoveredItemCleared.Remove(DelegateHandle)
```

<a id="sym-806822"></a>

## FDisplayClusterConfiguratorViewTree::FDisplayClusterConfiguratorViewTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 23 · prototype

```
FDisplayClusterConfiguratorViewTree::FDisplayClusterConfiguratorViewTree(const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & Toolkit)
```

[Разбор связанной реализации](symbols-0807.md#sym-806792)

<a id="sym-806823"></a>

## FDisplayClusterConfiguratorViewTree::~FDisplayClusterConfiguratorViewTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 24 · prototype

```
FDisplayClusterConfiguratorViewTree::~FDisplayClusterConfiguratorViewTree()
```

[Разбор связанной реализации](symbols-0807.md#sym-806793)

<a id="sym-806824"></a>

## FDisplayClusterConfiguratorViewTree::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 28 · function

```
void FDisplayClusterConfiguratorViewTree::PostUndo(bool bSuccess)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-806825"></a>

## FDisplayClusterConfiguratorViewTree::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 29 · function

```
void FDisplayClusterConfiguratorViewTree::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает PostUndo(bSuccess)
```

<a id="sym-806826"></a>

## FDisplayClusterConfiguratorViewTree::CreateWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 33 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewTree::CreateWidget()
```

[Разбор связанной реализации](symbols-0807.md#sym-806794)

Комментарий исходника

```
~ Begin IDisplayClusterConfiguratorView Interface
```

<a id="sym-806827"></a>

## FDisplayClusterConfiguratorViewTree::GetWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 34 · prototype

```
TSharedRef<SWidget> FDisplayClusterConfiguratorViewTree::GetWidget()
```

[Разбор связанной реализации](symbols-0807.md#sym-806795)

<a id="sym-806828"></a>

## FDisplayClusterConfiguratorViewTree::SetEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 35 · prototype

```
void FDisplayClusterConfiguratorViewTree::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0807.md#sym-806798)

<a id="sym-806829"></a>

## FDisplayClusterConfiguratorViewTree::GetIsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 37 · function

```
bool FDisplayClusterConfiguratorViewTree::GetIsEnabled() const
```

AST · строки 37–37

```
37 Возвращает bEnabled
```

<a id="sym-806830"></a>

## FDisplayClusterConfiguratorViewTree::RebuildTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 41 · prototype

```
void FDisplayClusterConfiguratorViewTree::RebuildTree()
```

[Разбор связанной реализации](symbols-0807.md#sym-806811)

Комментарий исходника

```
~ IDisplayClusterConfiguratorViewTree
```

<a id="sym-806831"></a>

## FDisplayClusterConfiguratorViewTree::GetEditorData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 42 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterConfiguratorViewTree::GetEditorData() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806799)

<a id="sym-806832"></a>

## FDisplayClusterConfiguratorViewTree::ConstructColumns

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 43 · prototype

```
void FDisplayClusterConfiguratorViewTree::ConstructColumns(TArray<SHeaderRow::FColumn::FArguments> & OutColumnArgs)
```

[Разбор связанной реализации](symbols-0807.md#sym-806800)

<a id="sym-806833"></a>

## FDisplayClusterConfiguratorViewTree::SetHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 45 · prototype

```
void FDisplayClusterConfiguratorViewTree::SetHoveredItem(const TSharedRef<IDisplayClusterConfiguratorTreeItem> & InTreeItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806801)

<a id="sym-806834"></a>

## FDisplayClusterConfiguratorViewTree::ClearHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 46 · prototype

```
void FDisplayClusterConfiguratorViewTree::ClearHoveredItem()
```

[Разбор связанной реализации](symbols-0807.md#sym-806802)

<a id="sym-806835"></a>

## FDisplayClusterConfiguratorViewTree::GetHoveredItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 47 · prototype

```
TSharedPtr<IDisplayClusterConfiguratorTreeItem> FDisplayClusterConfiguratorViewTree::GetHoveredItem() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806817)

<a id="sym-806836"></a>

## FDisplayClusterConfiguratorViewTree::SetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 48 · prototype

```
void FDisplayClusterConfiguratorViewTree::SetSelectedItems(const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InTreeItems)
```

[Разбор связанной реализации](symbols-0807.md#sym-806812)

<a id="sym-806837"></a>

## FDisplayClusterConfiguratorViewTree::ClearSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 49 · prototype

```
void FDisplayClusterConfiguratorViewTree::ClearSelection()
```

[Разбор связанной реализации](symbols-0807.md#sym-806813)

<a id="sym-806838"></a>

## FDisplayClusterConfiguratorViewTree::GetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 50 · prototype

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> FDisplayClusterConfiguratorViewTree::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806814)

<a id="sym-806839"></a>

## FDisplayClusterConfiguratorViewTree::GetSelectedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 51 · prototype

```
void FDisplayClusterConfiguratorViewTree::GetSelectedObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806815)

<a id="sym-806840"></a>

## FDisplayClusterConfiguratorViewTree::FindAndSelectObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 52 · prototype

```
void FDisplayClusterConfiguratorViewTree::FindAndSelectObjects(const TArray<UObject * > & ObjectsToSelect)
```

[Разбор связанной реализации](symbols-0807.md#sym-806816)

<a id="sym-806841"></a>

## FDisplayClusterConfiguratorViewTree::Filter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 53 · prototype

```
void FDisplayClusterConfiguratorViewTree::Filter(const FDisplayClusterConfiguratorTreeFilterArgs & InArgs,const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InItems,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutFilteredItems)
```

[Разбор связанной реализации](symbols-0807.md#sym-806803)

<a id="sym-806842"></a>

## FDisplayClusterConfiguratorViewTree::Sort

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 54 · prototype

```
void FDisplayClusterConfiguratorViewTree::Sort(const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InItems,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutSortedItems)
```

[Разбор связанной реализации](symbols-0807.md#sym-806805)

<a id="sym-806843"></a>

## FDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 56 · prototype

```
FDelegateHandle FDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemSet(const FOnHoveredItemSetDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0807.md#sym-806818)

<a id="sym-806844"></a>

## FDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemSet

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 57 · prototype

```
void FDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemSet(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0807.md#sym-806819)

<a id="sym-806845"></a>

## FDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemCleared

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 58 · prototype

```
FDelegateHandle FDisplayClusterConfiguratorViewTree::RegisterOnHoveredItemCleared(const FOnHoveredItemClearedDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0807.md#sym-806820)

<a id="sym-806846"></a>

## FDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemCleared

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 59 · prototype

```
void FDisplayClusterConfiguratorViewTree::UnregisterOnHoveredItemCleared(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0807.md#sym-806821)

<a id="sym-806847"></a>

## FDisplayClusterConfiguratorViewTree::FillContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 61 · function

```
void FDisplayClusterConfiguratorViewTree::FillContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-806848"></a>

## FDisplayClusterConfiguratorViewTree::BindPinnableCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 62 · function

```
void FDisplayClusterConfiguratorViewTree::BindPinnableCommands(FUICommandList_Pinnable & CommandList)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-806849"></a>

## FDisplayClusterConfiguratorViewTree::ShowAddNewButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 63 · function

```
bool FDisplayClusterConfiguratorViewTree::ShowAddNewButton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-806850"></a>

## FDisplayClusterConfiguratorViewTree::FillAddNewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 64 · function

```
void FDisplayClusterConfiguratorViewTree::FillAddNewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-806851"></a>

## FDisplayClusterConfiguratorViewTree::ShowFilterOptionsButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 65 · function

```
bool FDisplayClusterConfiguratorViewTree::ShowFilterOptionsButton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-806852"></a>

## FDisplayClusterConfiguratorViewTree::FillFilterOptionsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 66 · function

```
void FDisplayClusterConfiguratorViewTree::FillFilterOptionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-806853"></a>

## FDisplayClusterConfiguratorViewTree::ShowViewOptionsButton

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 67 · function

```
bool FDisplayClusterConfiguratorViewTree::ShowViewOptionsButton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-806854"></a>

## FDisplayClusterConfiguratorViewTree::FillViewOptionsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 68 · function

```
void FDisplayClusterConfiguratorViewTree::FillViewOptionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-806855"></a>

## FDisplayClusterConfiguratorViewTree::GetCornerText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 69 · function

```
FText FDisplayClusterConfiguratorViewTree::GetCornerText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FText::GetEmpty()
```

<a id="sym-806856"></a>

## FDisplayClusterConfiguratorViewTree::OnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 73 · prototype

```
void FDisplayClusterConfiguratorViewTree::OnConfigReloaded()
```

[Разбор связанной реализации](symbols-0807.md#sym-806796)

<a id="sym-806857"></a>

## FDisplayClusterConfiguratorViewTree::OnObjectSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 74 · prototype

```
void FDisplayClusterConfiguratorViewTree::OnObjectSelected()
```

[Разбор связанной реализации](symbols-0807.md#sym-806797)

<a id="sym-806858"></a>

## FDisplayClusterConfiguratorViewTree::FilterItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 76 · prototype

```
EDisplayClusterConfiguratorTreeFilterResult FDisplayClusterConfiguratorViewTree::FilterItem(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem,const FDisplayClusterConfiguratorTreeFilterArgs & InArgs,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutFilteredItems)
```

[Разбор связанной реализации](symbols-0807.md#sym-806804)

<a id="sym-806859"></a>

## FDisplayClusterConfiguratorViewTree::SortItem

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 79 · prototype

```
void FDisplayClusterConfiguratorViewTree::SortItem(const TSharedPtr<IDisplayClusterConfiguratorTreeItem> & InItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806807)

Комментарий исходника

```
Applies the current sort configuration to the specified item, sorting the item's children as necessary
```

<a id="sym-806860"></a>

## FDisplayClusterConfiguratorViewTree::GetSortMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 82 · prototype

```
EColumnSortMode::Type FDisplayClusterConfiguratorViewTree::GetSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806809)

Комментарий исходника

```
Gets the current sort mode for the specified column
```

<a id="sym-806861"></a>

## FDisplayClusterConfiguratorViewTree::OnSort

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/DisplayClusterConfiguratorViewTree.h, строка 85 · prototype

```
void FDisplayClusterConfiguratorViewTree::OnSort(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0807.md#sym-806810)

Комментарий исходника

```
Raised when a column in the tree view is sorted
```

<a id="sym-806862"></a>

## SDisplayClusterConfiguratorTreeItemRow::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 17 · function

```
void SDisplayClusterConfiguratorTreeItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 17–35

```
19 Записывает в Item значение InArgs._Item
20 Записывает в FilterText значение InArgs._FilterText
22 Вызывает SetHover(TAttribute<bool>::CreateSP(this, &SDisplayClusterConfiguratorTreeItemRow::ShouldAppearHovered))
24 Вызывает check(Item.IsValid())
26 Вызывает SMultiColumnTableRow< TSharedPtr<IDisplayClusterConfiguratorTreeItem> >::Construct(FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) .OnCanAcceptDrop(this, &SDisplayClusterConfiguratorTreeItemRow::HandleCanAcceptDrop) .OnAcceptDrop(this, &SDisplayClusterConfiguratorTreeItemRow::HandleAcceptDrop) .OnDragDetected(this, &SDisplayClusterConfiguratorTreeItemRow::HandleDragDetected) .OnDragEnter(this, &SDisplayClusterConfiguratorTreeItemRow::HandleDragEnter) .OnDragLeave(this, &SDisplayClusterConfiguratorTreeItemRow::HandleDragLeave) .OnDrop(this, &SDisplayClusterConfiguratorTreeItemRow::HandleDrop) , InOwnerTableView)
```

<a id="sym-806863"></a>

## SDisplayClusterConfiguratorTreeItemRow::ConstructChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 37 · function

```
void SDisplayClusterConfiguratorTreeItemRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 37–59

```
39 Записывает в STableRow<TSharedPtr<IDisplayClusterConfiguratorTreeItem>>::Content значение InContent
41 Объявляет — TSharedRef<SWidget> InlineEditWidget = Item.Pin()->GenerateInlineEditWidget(FilterText, FIsSelected::CreateSP(this, &STableRow::IsSelected));
44 Операция — ChildSlot .Padding(InPadding) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ InContent ] +SVerticalBox::Slot() .AutoHeight() [ InlineEditWidget ] ]
```

<a id="sym-806864"></a>

## SDisplayClusterConfiguratorTreeItemRow::ShouldAppearHovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 61 · function

```
bool SDisplayClusterConfiguratorTreeItemRow::ShouldAppearHovered() const
```

AST · строки 61–64

```
63 Возвращает Item.Pin()->IsHovered()
```

<a id="sym-806865"></a>

## SDisplayClusterConfiguratorTreeItemRow::OnMouseEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 66 · function

```
void SDisplayClusterConfiguratorTreeItemRow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 66–69

```
68 Вызывает Item.Pin()->OnMouseEnter()
```

<a id="sym-806866"></a>

## SDisplayClusterConfiguratorTreeItemRow::OnMouseLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 71 · function

```
void SDisplayClusterConfiguratorTreeItemRow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 71–74

```
73 Вызывает Item.Pin()->OnMouseLeave()
```

<a id="sym-806867"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 76 · function

```
FReply SDisplayClusterConfiguratorTreeItemRow::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 76–79

```
78 Возвращает Item.Pin()->HandleDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-806868"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 81 · function

```
void SDisplayClusterConfiguratorTreeItemRow::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 81–84

```
83 Вызывает Item.Pin()->HandleDragEnter(DragDropEvent)
```

<a id="sym-806869"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 86 · function

```
void SDisplayClusterConfiguratorTreeItemRow::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 86–89

```
88 Вызывает Item.Pin()->HandleDragLeave(DragDropEvent)
```

<a id="sym-806870"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 91 · function

```
TOptional<EItemDropZone> SDisplayClusterConfiguratorTreeItemRow::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 91–94

```
93 Возвращает Item.Pin()->HandleCanAcceptDrop(DragDropEvent, DropZone, TargetItem)
```

<a id="sym-806871"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 96 · function

```
FReply SDisplayClusterConfiguratorTreeItemRow::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

AST · строки 96–99

```
98 Возвращает Item.Pin()->HandleAcceptDrop(DragDropEvent, TargetItem)
```

<a id="sym-806872"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 101 · function

```
FReply SDisplayClusterConfiguratorTreeItemRow::HandleDrop(FDragDropEvent const & DragDropEvent)
```

AST · строки 101–104

```
103 Возвращает Item.Pin()->HandleDrop(DragDropEvent)
```

<a id="sym-806873"></a>

## SDisplayClusterConfiguratorTreeItemRow::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.cpp, строка 106 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorTreeItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 106–109

```
108 Возвращает Item.Pin()->GenerateWidgetForColumn(ColumnName, SharedThis(this), FilterText, FIsSelected::CreateSP(this, &STableRow::IsSelectedExclusively))
```

<a id="sym-806874"></a>

## SDisplayClusterConfiguratorTreeItemRow::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 22 · function

```
SDisplayClusterConfiguratorTreeItemRow::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorTreeItemRow)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-806875"></a>

## SDisplayClusterConfiguratorTreeItemRow::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 25 · prototype

```
SDisplayClusterConfiguratorTreeItemRow::SLATE_ARGUMENT(TSharedPtr<IDisplayClusterConfiguratorTreeItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-806876"></a>

## SDisplayClusterConfiguratorTreeItemRow::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 30 · prototype

```
SDisplayClusterConfiguratorTreeItemRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-806877"></a>

## SDisplayClusterConfiguratorTreeItemRow::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 35 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorTreeItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0807.md#sym-806873)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-806878"></a>

## SDisplayClusterConfiguratorTreeItemRow::ConstructChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 39 · prototype

```
void SDisplayClusterConfiguratorTreeItemRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806863)

Комментарий исходника

```
~ Begin STableRow interface
```

<a id="sym-806879"></a>

## SDisplayClusterConfiguratorTreeItemRow::OnMouseEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 43 · prototype

```
void SDisplayClusterConfiguratorTreeItemRow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806865)

Комментарий исходника

```
Begin SWidget
```

<a id="sym-806880"></a>

## SDisplayClusterConfiguratorTreeItemRow::OnMouseLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 44 · prototype

```
void SDisplayClusterConfiguratorTreeItemRow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806866)

<a id="sym-806881"></a>

## SDisplayClusterConfiguratorTreeItemRow::ShouldAppearHovered

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 48 · prototype

```
bool SDisplayClusterConfiguratorTreeItemRow::ShouldAppearHovered() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806864)

<a id="sym-806882"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleDragDetected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 50 · prototype

```
FReply SDisplayClusterConfiguratorTreeItemRow::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806867)

<a id="sym-806883"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleDragEnter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 52 · prototype

```
void SDisplayClusterConfiguratorTreeItemRow::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806868)

<a id="sym-806884"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 54 · prototype

```
void SDisplayClusterConfiguratorTreeItemRow::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806869)

<a id="sym-806885"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleCanAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 56 · prototype

```
TOptional<EItemDropZone> SDisplayClusterConfiguratorTreeItemRow::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806870)

<a id="sym-806886"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleAcceptDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 58 · prototype

```
FReply SDisplayClusterConfiguratorTreeItemRow::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<IDisplayClusterConfiguratorTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806871)

<a id="sym-806887"></a>

## SDisplayClusterConfiguratorTreeItemRow::HandleDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorTreeItemRow.h, строка 60 · prototype

```
FReply SDisplayClusterConfiguratorTreeItemRow::HandleDrop(FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806872)

<a id="sym-806888"></a>

## SDisplayClusterConfiguratorViewTree::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 28 · function

```
void SDisplayClusterConfiguratorViewTree::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,const TSharedRef<IDisplayClusterConfiguratorTreeBuilder> & InBuilder,const TSharedRef<IDisplayClusterConfiguratorViewTree> & InViewTree,const FDisplayClusterConfiguratorTreeArgs & InTreeArgs)
```

AST · строки 28–223

```
35 Записывает в BuilderPtr значение InBuilder
36 Записывает в ToolkitPtr значение InToolkit
37 Записывает в ViewTreePtr значение InViewTree
39 Записывает в Mode значение InTreeArgs.Mode
41 Записывает в ContextName значение InTreeArgs.ContextName
43 Записывает в TextFilterPtr значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)
46 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddSP(this, &SDisplayClusterConfiguratorViewTree::HandlePackageReloaded)
49 Объявляет — IPinnedCommandListModule& PinnedCommandListModule = FModuleManager::LoadModuleChecked<IPinnedCommandListModule>(TEXT("PinnedCommandList"));
50 Записывает в PinnedCommands значение PinnedCommandListModule.CreatePinnedCommandList(ContextName)
53 Записывает в UICommandList значение MakeShareable(new FUICommandList_Pinnable)
55 Вызывает FDisplayClusterConfiguratorTreeViewCommands::Register()
56 Вызывает BindCommands()
58 Вызывает SDisplayClusterConfiguratorViewBase::Construct( SDisplayClusterConfiguratorViewBase::FArguments() .Padding(0.0f) .Content() [ SNew( SOverlay ) +SOverlay::Slot() [ // Add a border if we are being used as a picker SNew(SBorder) .Visibility_Lambda([this](){ return Mode == EDisplayClusterConfiguratorTreeMode::Picker ? EVisibility::Visible: EVisibility::Collapsed; }) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) ] +SOverlay::Slot() [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(3.0f, 3.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddNewItem", "Add")) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .ToolTipText(LOCTEXT("AddNewClusterItemTooltip", "Adds a new Cluster Item to the Cluster")) .Visibility(this, &SDisplayClusterConfiguratorViewTree::GetAddNewComboButtonVisibility) .OnGetMenuContent(this, &SDisplayClusterConfiguratorViewTree::CreateAddNewMenuContent) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.0f, 3.0f) [ SAssignNew(FilterComboButton, SComboButton) .ComboButtonStyle(FAppStyle::Get(), "GenericFilters.ComboButtonStyle") .ForegroundColor(FLinearColor::White) .Visibility(this, &SDisplayClusterConfiguratorViewTree::GetFilterOptionsComboButtonVisibility) .ContentPadding(0.0f) .OnGetMenuContent(this, &SDisplayClusterConfiguratorViewTree::CreateFilterMenuContent) .ToolTipText(this, &SDisplayClusterConfiguratorViewTree::GetFilterMenuTooltip) .AddMetaData<FTagMetaData>(TEXT("ConfiguratorViewTree.Items")) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FText::FromString(FString(TEXT("\xf0b0"))) /*fa-filter*/) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Text( LOCTEXT("FilterMenuLabel", "Options") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(3.0f, 3.0f) [ SAssignNew( NameFilterBox, SSearchBox ) .SelectAllTextWhenFocused( true ) .OnTextChanged( this, &SDisplayClusterConfiguratorViewTree::OnFilterTextChanged ) .HintText( LOCTEXT( "SearchBoxHint", "Search Config Tree...") ) .AddMetaData<FTagMetaData>(TEXT("ConfiguratorViewTree.Search")) ] ] ] + SVerticalBox::Slot() .Padding( FMargin( 0.0f, 2.0f, 0.0f, 0.0f ) ) .AutoHeight() [ PinnedCommands.ToSharedRef() ] + SVerticalBox::Slot() .Padding( FMargin( 0.0f, 2.0f, 0.0f, 0.0f ) ) [ SAssignNew(TreeHolder, SOverlay) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 2.0f, 0.0f, 0.0f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "GenericFilters.ComboButtonStyle") .ForegroundColor(FLinearColor::White) .Visibility(this, &SDisplayClusterConfiguratorViewTree::GetViewOptionsComboButtonVisibility) .ContentPadding(0) .OnGetMenuContent(this, &SDisplayClusterConfiguratorViewTree::CreateViewOptionsMenuContent) .HasDownArrow(true) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage).Image(FAppStyle::GetBrush("GenericViewButton")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("ViewOptions", "View Options")) ] ] ] ] ] + SOverlay::Slot() .Padding(10) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "Graph.CornerText") .Text(this, &SDisplayClusterConfiguratorViewTree::GetCornerText) ] ], InToolkit)
222 Вызывает CreateTreeColumns()
```

<a id="sym-806889"></a>

## SDisplayClusterConfiguratorViewTree::Construct::__anon05218fe40102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 68 · function

```
SDisplayClusterConfiguratorViewTree::Construct::__anon05218fe40102()
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [this]
68 Возвращает Mode == EDisplayClusterConfiguratorTreeMode::Picker ? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-806890"></a>

## SDisplayClusterConfiguratorViewTree::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 225 · function

```
FReply SDisplayClusterConfiguratorViewTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 225–232

```
227 Если (UICommandList->ProcessCommandBindings(InKeyEvent))
229   Возвращает FReply::Handled()
231 Возвращает FReply::Unhandled()
```

<a id="sym-806891"></a>

## SDisplayClusterConfiguratorViewTree::Refresh

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 234 · function

```
void SDisplayClusterConfiguratorViewTree::Refresh()
```

Передаёт управление RebuildTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает RebuildTree()
```

<a id="sym-806892"></a>

## SDisplayClusterConfiguratorViewTree::CreateTreeColumns

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 239 · function

```
void SDisplayClusterConfiguratorViewTree::CreateTreeColumns()
```

AST · строки 239–278

```
241 Объявляет — TSharedRef<SHeaderRow> TreeHeaderRow = SNew(SHeaderRow);
243 Объявляет — TArray<SHeaderRow::FColumn::FArguments> Columns;
244 Вызывает ViewTreePtr.Pin()->ConstructColumns(Columns)
246 Перебор — for (const auto& Args : Columns)
248   Вызывает TreeHeaderRow->AddColumn(Args)
252 Записывает в ConfigTreeView значение SNew(STreeView<TSharedPtr<IDisplayClusterConfiguratorTreeItem>>) .TreeItemsSource(&FilteredItems) .OnGenerateRow(this, &SDisplayClusterConfiguratorViewTree::MakeTreeRowWidget) .OnGetChildren(this, &SDisplayClusterConfiguratorViewTree::GetFilteredChildren) .OnContextMenuOpening(this, &SDisplayClusterConfiguratorViewTree::CreateContextMenu) .OnSelectionChanged(this, &SDisplayClusterConfiguratorViewTree::OnSelectionChanged) .OnItemScrolledIntoView(this, &SDisplayClusterConfiguratorViewTree::OnItemScrolledIntoView) .OnMouseButtonDoubleClick(this, &SDisplayClusterConfiguratorViewTree::OnTreeDoubleClick) .OnSetExpansionRecursive(this, &SDisplayClusterConfiguratorViewTree::SetTreeItemExpansionRecursive) .HighlightParentNodesForSelection(true) .HeaderRow ( TreeHeaderRow )
267 Вызывает TreeHolder->ClearChildren()
268 Операция — TreeHolder->AddSlot() [ SNew(SScrollBorder, ConfigTreeView.ToSharedRef()) [ ConfigTreeView.ToSharedRef() ] ]
277 Вызывает RebuildTree()
```

<a id="sym-806893"></a>

## SDisplayClusterConfiguratorViewTree::RebuildTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 280 · function

```
void SDisplayClusterConfiguratorViewTree::RebuildTree()
```

AST · строки 280–290

```
283 Вызывает Items.Empty()
284 Вызывает LinearItems.Empty()
285 Вызывает FilteredItems.Empty()
287 Объявляет — FDisplayClusterConfiguratorTreeBuilderOutput Output(Items, LinearItems);
288 Вызывает BuilderPtr.Pin()->Build(Output)
289 Вызывает ApplySortAndFilter()
```

<a id="sym-806894"></a>

## SDisplayClusterConfiguratorViewTree::ApplySortAndFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 292 · function

```
void SDisplayClusterConfiguratorViewTree::ApplySortAndFilter()
```

AST · строки 292–320

```
294 Вызывает TextFilterPtr->SetFilterText(FilterText)
296 Вызывает FilteredItems.Empty()
298 Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SortedItems;
299 Вызывает ViewTreePtr.Pin()->Sort(Items, SortedItems)
301 Объявляет — FDisplayClusterConfiguratorTreeFilterArgs FilterArgs(!FilterText.IsEmpty() ? TextFilterPtr : nullptr);
302 Вызывает ViewTreePtr.Pin()->Filter(FilterArgs, SortedItems, FilteredItems)
304 Если (!FilterText.IsEmpty())
306   Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : LinearItems)
308     Если (Item->GetFilterResult() > EDisplayClusterConfiguratorTreeFilterResult::Hidden)
310       Вызывает ConfigTreeView->SetItemExpansion(Item, true)
314 Иначе
316   Вызывает SetInitialExpansionState()
319 Вызывает ConfigTreeView->RequestTreeRefresh()
```

<a id="sym-806895"></a>

## SDisplayClusterConfiguratorViewTree::SetInitialExpansionState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 322 · function

```
void SDisplayClusterConfiguratorViewTree::SetInitialExpansionState()
```

AST · строки 322–334

```
324 Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : LinearItems)
326   Вызывает ConfigTreeView->SetItemExpansion(Item, Item->IsInitiallyExpanded())
328   Если (Item->IsSelected())
330     Вызывает ConfigTreeView->SetItemSelection(Item, true, ESelectInfo::Direct)
331     Вызывает ConfigTreeView->RequestScrollIntoView(Item)
```

<a id="sym-806896"></a>

## SDisplayClusterConfiguratorViewTree::GetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 336 · function

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SDisplayClusterConfiguratorViewTree::GetSelectedItems() const
```

Возвращает результат ConfigTreeView->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает ConfigTreeView->GetSelectedItems()
```

<a id="sym-806897"></a>

## SDisplayClusterConfiguratorViewTree::SetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 341 · function

```
void SDisplayClusterConfiguratorViewTree::SetSelectedItems(const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InTreeItems)
```

Передаёт управление ConfigTreeView->SetItemSelection с аргументами InTreeItems, true. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает ConfigTreeView->SetItemSelection(InTreeItems, true)
```

<a id="sym-806898"></a>

## SDisplayClusterConfiguratorViewTree::ClearSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 346 · function

```
void SDisplayClusterConfiguratorViewTree::ClearSelection()
```

Передаёт управление ConfigTreeView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает ConfigTreeView->ClearSelection()
```

<a id="sym-806899"></a>

## SDisplayClusterConfiguratorViewTree::GetAllItemsFlattened

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 351 · function

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SDisplayClusterConfiguratorViewTree::GetAllItemsFlattened() const
```

AST · строки 351–354

```
353 Возвращает LinearItems
```

<a id="sym-806900"></a>

## SDisplayClusterConfiguratorViewTree::MakeTreeRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 356 · function

```
TSharedRef<ITableRow> SDisplayClusterConfiguratorViewTree::MakeTreeRowWidget(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 356–361

```
358 Вызывает check(InInfo.IsValid())
360 Возвращает InInfo->MakeTreeRowWidget(OwnerTable, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this]() { return FilterText; })))
```

<a id="sym-806901"></a>

## SDisplayClusterConfiguratorViewTree::MakeTreeRowWidget::__anon05218fe40202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 360 · function

```
SDisplayClusterConfiguratorViewTree::MakeTreeRowWidget::__anon05218fe40202()
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — [this]
360 Возвращает FilterText
```

<a id="sym-806902"></a>

## SDisplayClusterConfiguratorViewTree::GetFilteredChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 363 · function

```
void SDisplayClusterConfiguratorViewTree::GetFilteredChildren(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InInfo,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutChildren)
```

AST · строки 363–367

```
365 Вызывает check(InInfo.IsValid())
366 Записывает в OutChildren значение InInfo->GetFilteredChildren()
```

<a id="sym-806903"></a>

## SDisplayClusterConfiguratorViewTree::CreateContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 369 · function

```
TSharedPtr<SWidget> SDisplayClusterConfiguratorViewTree::CreateContextMenu()
```

AST · строки 369–377

```
371 Объявляет — const bool CloseAfterSelection = true;
372 Объявляет — FMenuBuilder MenuBuilder(CloseAfterSelection, UICommandList, Extenders);
374 Вызывает ViewTreePtr.Pin()->FillContextMenu(MenuBuilder)
376 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806904"></a>

## SDisplayClusterConfiguratorViewTree::OnSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 379 · function

```
void SDisplayClusterConfiguratorViewTree::OnSelectionChanged(TSharedPtr<IDisplayClusterConfiguratorTreeItem> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 379–397

```
381 Если (SelectInfo != ESelectInfo::Direct)
383   Объявляет — TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SelectedItems = ConfigTreeView->GetSelectedItems();
384   Объявляет — TArray<UObject*> SelectedObjects;
385   Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : SelectedItems)
387     Вызывает SelectedObjects.Add(Item->GetObject())
390   Вызывает ToolkitPtr.Pin()->SelectObjects(SelectedObjects)
392   Перебор — for (TSharedPtr<IDisplayClusterConfiguratorTreeItem>& Item : SelectedItems)
394     Вызывает Item->OnSelection()
```

<a id="sym-806905"></a>

## SDisplayClusterConfiguratorViewTree::OnTreeDoubleClick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 399 · function

```
void SDisplayClusterConfiguratorViewTree::OnTreeDoubleClick(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InItem)
```

AST · строки 399–405

```
401 Если (InItem.IsValid())
403   Вызывает InItem->OnItemDoubleClicked()
```

<a id="sym-806906"></a>

## SDisplayClusterConfiguratorViewTree::SetTreeItemExpansionRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 407 · function

```
void SDisplayClusterConfiguratorViewTree::SetTreeItemExpansionRecursive(TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem,bool bInExpansionState) const
```

AST · строки 407–416

```
409 Вызывает ConfigTreeView->SetItemExpansion(TreeItem, bInExpansionState)
412 Цикл — for (auto It = TreeItem->GetChildren().CreateIterator(); It; ++It)
414   Вызывает SetTreeItemExpansionRecursive(*It, bInExpansionState)
```

<a id="sym-806907"></a>

## SDisplayClusterConfiguratorViewTree::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 418 · function

```
void SDisplayClusterConfiguratorViewTree::BindCommands()
```

AST · строки 418–421

```
420 Вызывает ViewTreePtr.Pin()->BindPinnableCommands(*UICommandList)
```

<a id="sym-806908"></a>

## SDisplayClusterConfiguratorViewTree::OnFilterTextChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 423 · function

```
void SDisplayClusterConfiguratorViewTree::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 423–427

```
425 Записывает в FilterText значение SearchText
426 Вызывает ApplySortAndFilter()
```

<a id="sym-806909"></a>

## SDisplayClusterConfiguratorViewTree::OnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 429 · function

```
void SDisplayClusterConfiguratorViewTree::OnConfigReloaded()
```

Передаёт управление RebuildTree без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает RebuildTree()
```

<a id="sym-806910"></a>

## SDisplayClusterConfiguratorViewTree::GetAddNewComboButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 434 · function

```
EVisibility SDisplayClusterConfiguratorViewTree::GetAddNewComboButtonVisibility() const
```

AST · строки 434–438

```
436 Объявляет — bool showButton = ViewTreePtr.IsValid() && ViewTreePtr.Pin()->ShowAddNewButton();
437 Возвращает showButton ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-806911"></a>

## SDisplayClusterConfiguratorViewTree::CreateAddNewMenuContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 440 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorViewTree::CreateAddNewMenuContent()
```

AST · строки 440–448

```
442 Объявляет — const bool bCloseAfterSelection = true;
443 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, UICommandList, Extenders);
445 Вызывает ViewTreePtr.Pin()->FillAddNewMenu(MenuBuilder)
447 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806912"></a>

## SDisplayClusterConfiguratorViewTree::GetFilterOptionsComboButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 450 · function

```
EVisibility SDisplayClusterConfiguratorViewTree::GetFilterOptionsComboButtonVisibility() const
```

AST · строки 450–454

```
452 Объявляет — bool showButton = ViewTreePtr.IsValid() && ViewTreePtr.Pin()->ShowFilterOptionsButton();
453 Возвращает showButton ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-806913"></a>

## SDisplayClusterConfiguratorViewTree::CreateFilterMenuContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 456 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorViewTree::CreateFilterMenuContent()
```

AST · строки 456–464

```
458 Объявляет — const FDisplayClusterConfiguratorTreeViewCommands& Actions = FDisplayClusterConfiguratorTreeViewCommands::Get();
460 Объявляет — const bool bCloseAfterSelection = true;
461 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, UICommandList, Extenders);
463 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806914"></a>

## SDisplayClusterConfiguratorViewTree::GetFilterMenuTooltip

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 466 · function

```
FText SDisplayClusterConfiguratorViewTree::GetFilterMenuTooltip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает FText::GetEmpty()
```

<a id="sym-806915"></a>

## SDisplayClusterConfiguratorViewTree::GetViewOptionsComboButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 471 · function

```
EVisibility SDisplayClusterConfiguratorViewTree::GetViewOptionsComboButtonVisibility() const
```

AST · строки 471–475

```
473 Объявляет — bool showButton = ViewTreePtr.IsValid() && ViewTreePtr.Pin()->ShowViewOptionsButton();
474 Возвращает showButton ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-806916"></a>

## SDisplayClusterConfiguratorViewTree::CreateViewOptionsMenuContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 477 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorViewTree::CreateViewOptionsMenuContent()
```

AST · строки 477–489

```
479 Объявляет — const bool bCloseAfterSelection = true;
480 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, UICommandList, Extenders);
482 Объявляет — TSharedPtr<IDisplayClusterConfiguratorViewTree> ViewTree = ViewTreePtr.Pin();
483 Если (ViewTree.IsValid())
485   Вызывает ViewTree->FillViewOptionsMenu(MenuBuilder)
488 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-806917"></a>

## SDisplayClusterConfiguratorViewTree::GetCornerText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.cpp, строка 491 · function

```
FText SDisplayClusterConfiguratorViewTree::GetCornerText() const
```

AST · строки 491–500

```
493 Объявляет — TSharedPtr<IDisplayClusterConfiguratorViewTree> ViewTree = ViewTreePtr.Pin();
494 Если (ViewTree.IsValid())
496   Возвращает ViewTree->GetCornerText()
499 Возвращает FText::GetEmpty()
```

<a id="sym-806918"></a>

## SDisplayClusterConfiguratorViewTree::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 40 · function

```
SDisplayClusterConfiguratorViewTree::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorViewTree)
```

AST · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-806919"></a>

## SDisplayClusterConfiguratorViewTree::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 46 · prototype

```
void SDisplayClusterConfiguratorViewTree::Construct(const FArguments & InArgs,const TSharedRef<FDisplayClusterConfiguratorBlueprintEditor> & InToolkit,const TSharedRef<IDisplayClusterConfiguratorTreeBuilder> & InBuilder,const TSharedRef<IDisplayClusterConfiguratorViewTree> & ViewTreePtr,const FDisplayClusterConfiguratorTreeArgs & InTreeArgs=FDisplayClusterConfiguratorTreeArgs ())
```

[Разбор связанной реализации](symbols-0807.md#sym-806888)

<a id="sym-806920"></a>

## SDisplayClusterConfiguratorViewTree::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 54 · prototype

```
FReply SDisplayClusterConfiguratorViewTree::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806890)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-806921"></a>

## SDisplayClusterConfiguratorViewTree::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 58 · function

```
void SDisplayClusterConfiguratorViewTree::PostUndo(bool bSuccess)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-806922"></a>

## SDisplayClusterConfiguratorViewTree::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 59 · function

```
void SDisplayClusterConfiguratorViewTree::PostRedo(bool bSuccess)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-806923"></a>

## SDisplayClusterConfiguratorViewTree::Refresh

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 63 · prototype

```
void SDisplayClusterConfiguratorViewTree::Refresh()
```

[Разбор связанной реализации](symbols-0807.md#sym-806891)

<a id="sym-806924"></a>

## SDisplayClusterConfiguratorViewTree::CreateTreeColumns

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 66 · prototype

```
void SDisplayClusterConfiguratorViewTree::CreateTreeColumns()
```

[Разбор связанной реализации](symbols-0807.md#sym-806892)

Комментарий исходника

```
Creates the tree control and then populates
```

<a id="sym-806925"></a>

## SDisplayClusterConfiguratorViewTree::RebuildTree

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 69 · prototype

```
void SDisplayClusterConfiguratorViewTree::RebuildTree()
```

[Разбор связанной реализации](symbols-0807.md#sym-806893)

Комментарий исходника

```
Function to build the Config tree widgets from the source config object
```

<a id="sym-806926"></a>

## SDisplayClusterConfiguratorViewTree::ApplySortAndFilter

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 72 · prototype

```
void SDisplayClusterConfiguratorViewTree::ApplySortAndFilter()
```

[Разбор связанной реализации](symbols-0807.md#sym-806894)

Комментарий исходника

```
Apply sorting and filtering to the tree
```

<a id="sym-806927"></a>

## SDisplayClusterConfiguratorViewTree::SetInitialExpansionState

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 75 · prototype

```
void SDisplayClusterConfiguratorViewTree::SetInitialExpansionState()
```

[Разбор связанной реализации](symbols-0807.md#sym-806895)

Комментарий исходника

```
Set the initial expansion state of the tree items
```

<a id="sym-806928"></a>

## SDisplayClusterConfiguratorViewTree::GetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 78 · prototype

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SDisplayClusterConfiguratorViewTree::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806896)

Комментарий исходника

```
@return A list of all selected items in the tree view
```

<a id="sym-806929"></a>

## SDisplayClusterConfiguratorViewTree::SetSelectedItems

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 83 · prototype

```
void SDisplayClusterConfiguratorViewTree::SetSelectedItems(const TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & InTreeItems)
```

[Разбор связанной реализации](symbols-0807.md#sym-806897)

Комментарий исходника

```
Sets the currently selected items in the tree view
@param InTreeItems - The items to select
```

<a id="sym-806930"></a>

## SDisplayClusterConfiguratorViewTree::ClearSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 86 · prototype

```
void SDisplayClusterConfiguratorViewTree::ClearSelection()
```

[Разбор связанной реализации](symbols-0807.md#sym-806898)

Комментарий исходника

```
Clears the current selection in the tree view
```

<a id="sym-806931"></a>

## SDisplayClusterConfiguratorViewTree::GetAllItemsFlattened

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 89 · prototype

```
TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> SDisplayClusterConfiguratorViewTree::GetAllItemsFlattened() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806899)

Комментарий исходника

```
@return A list of all items in the tree view, flattened out into a single array
```

<a id="sym-806932"></a>

## SDisplayClusterConfiguratorViewTree::MakeTreeRowWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 93 · prototype

```
TSharedRef<ITableRow> SDisplayClusterConfiguratorViewTree::MakeTreeRowWidget(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0807.md#sym-806900)

Комментарий исходника

```
Create a widget for an entry in the tree from an info
```

<a id="sym-806933"></a>

## SDisplayClusterConfiguratorViewTree::GetFilteredChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 96 · prototype

```
void SDisplayClusterConfiguratorViewTree::GetFilteredChildren(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InInfo,TArray<TSharedPtr<IDisplayClusterConfiguratorTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0807.md#sym-806902)

Комментарий исходника

```
Get all children for a given entry in the list
```

<a id="sym-806934"></a>

## SDisplayClusterConfiguratorViewTree::CreateContextMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 99 · prototype

```
TSharedPtr<SWidget> SDisplayClusterConfiguratorViewTree::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0807.md#sym-806903)

Комментарий исходника

```
Called to display context menu when right clicking on the widget
```

<a id="sym-806935"></a>

## SDisplayClusterConfiguratorViewTree::OnSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 102 · prototype

```
void SDisplayClusterConfiguratorViewTree::OnSelectionChanged(TSharedPtr<IDisplayClusterConfiguratorTreeItem> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0807.md#sym-806904)

Комментарий исходника

```
Callback function to be called when selection changes in the tree view widget.
```

<a id="sym-806936"></a>

## SDisplayClusterConfiguratorViewTree::OnItemScrolledIntoView

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 105 · function

```
void SDisplayClusterConfiguratorViewTree::OnItemScrolledIntoView(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InItem,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-806937"></a>

## SDisplayClusterConfiguratorViewTree::OnTreeDoubleClick

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 108 · prototype

```
void SDisplayClusterConfiguratorViewTree::OnTreeDoubleClick(TSharedPtr<IDisplayClusterConfiguratorTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0807.md#sym-806905)

Комментарий исходника

```
Callback for when the user double-clicks on an item in the tree
```

<a id="sym-806938"></a>

## SDisplayClusterConfiguratorViewTree::SetTreeItemExpansionRecursive

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 111 · prototype

```
void SDisplayClusterConfiguratorViewTree::SetTreeItemExpansionRecursive(TSharedPtr<IDisplayClusterConfiguratorTreeItem> TreeItem,bool bInExpansionState) const
```

[Разбор связанной реализации](symbols-0807.md#sym-806906)

Комментарий исходника

```
Handle recursive expansion/contraction of the tree
```

<a id="sym-806939"></a>

## SDisplayClusterConfiguratorViewTree::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 114 · prototype

```
void SDisplayClusterConfiguratorViewTree::BindCommands()
```

[Разбор связанной реализации](symbols-0807.md#sym-806907)

Комментарий исходника

```
Binds the commands in FDisplayClusterConfiguratorViewTreeCommands to functions in this class
```

<a id="sym-806940"></a>

## SDisplayClusterConfiguratorViewTree::HandlePackageReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 117 · function

```
void SDisplayClusterConfiguratorViewTree::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-806941"></a>

## SDisplayClusterConfiguratorViewTree::OnFilterTextChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 120 · prototype

```
void SDisplayClusterConfiguratorViewTree::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0807.md#sym-806908)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)
```

<a id="sym-806942"></a>

## SDisplayClusterConfiguratorViewTree::OnConfigReloaded

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 122 · prototype

```
void SDisplayClusterConfiguratorViewTree::OnConfigReloaded()
```

[Разбор связанной реализации](symbols-0807.md#sym-806909)

<a id="sym-806943"></a>

## SDisplayClusterConfiguratorViewTree::GetAddNewComboButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 126 · prototype

```
EVisibility SDisplayClusterConfiguratorViewTree::GetAddNewComboButtonVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806910)

Комментарий исходника

```
@return The visibility of the "Add New" combo button
```

<a id="sym-806944"></a>

## SDisplayClusterConfiguratorViewTree::CreateAddNewMenuContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 132 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorViewTree::CreateAddNewMenuContent()
```

[Разбор связанной реализации](symbols-0807.md#sym-806911)

Комментарий исходника

```
Raised when creating the "Add New" combo button menu
@return The widget to show in the menu
```

<a id="sym-806945"></a>

## SDisplayClusterConfiguratorViewTree::GetFilterOptionsComboButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 135 · prototype

```
EVisibility SDisplayClusterConfiguratorViewTree::GetFilterOptionsComboButtonVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806912)

Комментарий исходника

```
@return The visibility of the filter options combo button
```

<a id="sym-806946"></a>

## SDisplayClusterConfiguratorViewTree::CreateFilterMenuContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 141 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorViewTree::CreateFilterMenuContent()
```

[Разбор связанной реализации](symbols-0807.md#sym-806913)

Комментарий исходника

```
Raised when creating the filter options combo button menu
@return The widget to show in the menu
```

<a id="sym-806947"></a>

## SDisplayClusterConfiguratorViewTree::GetFilterMenuTooltip

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 144 · prototype

```
FText SDisplayClusterConfiguratorViewTree::GetFilterMenuTooltip() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806914)

Комментарий исходника

```
@return The current text for the filter button tooltip
```

<a id="sym-806948"></a>

## SDisplayClusterConfiguratorViewTree::GetViewOptionsComboButtonVisibility

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 147 · prototype

```
EVisibility SDisplayClusterConfiguratorViewTree::GetViewOptionsComboButtonVisibility() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806915)

Комментарий исходника

```
@return The visibility of the "View Options" combo button
```

<a id="sym-806949"></a>

## SDisplayClusterConfiguratorViewTree::CreateViewOptionsMenuContent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 153 · prototype

```
TSharedRef<SWidget> SDisplayClusterConfiguratorViewTree::CreateViewOptionsMenuContent()
```

[Разбор связанной реализации](symbols-0807.md#sym-806916)

Комментарий исходника

```
Raised when creating the "View Options" combo button menu
@return The widget to show in the menu
```

<a id="sym-806950"></a>

## SDisplayClusterConfiguratorViewTree::GetCornerText

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/TreeViews/SDisplayClusterConfiguratorViewTree.h, строка 158 · prototype

```
FText SDisplayClusterConfiguratorViewTree::GetCornerText() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806917)

Комментарий исходника

```
@return The watermark text to display in the bottom right corner
```

<a id="sym-806951"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 39 · function

```
SDisplayClusterConfiguratorSCSEditorViewportToolBar::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorSCSEditorViewportToolBar)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-806952"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 40 · function

```
SDisplayClusterConfiguratorSCSEditorViewportToolBar::SLATE_ARGUMENT(TWeakPtr<SEditorViewport>,EditorViewport)
```

Границы Ctags · строки 40–113

```
46 Записывает в ViewportClient значение InViewportClient
47 Записывает в EditorViewport значение InArgs._EditorViewport
49 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
50 Объявляет — const FMargin ToolbarSlotPadding(4.0f, 1.0f);
52 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewportToolBar.Background")) .ForegroundColor(FAppStyle::Get().GetSlateColor(DefaultForegroundName)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Image("EditorViewportToolBar.OptionsDropdown") .OnGetMenuContent(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GeneratePreviewMenu) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew( SEditorViewportToolbarMenu ) .ParentToolBar( SharedThis( this ) ) .Cursor( EMouseCursor::Default ) .Label(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetCameraMenuLabel) .LabelIcon(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetCameraMenuLabelIcon) .OnGetMenuContent(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateCameraMenu) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew( SEditorViewportToolbarMenu ) .ParentToolBar( SharedThis( this ) ) .Cursor( EMouseCursor::Default ) .Label(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewMenuLabel) .LabelIcon(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewMenuLabelIcon) .OnGetMenuContent(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewMenu) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew( SEditorViewportToolbarMenu ) .ParentToolBar( SharedThis( this ) ) .Cursor( EMouseCursor::Default ) .Label(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewportsMenuLabel) .OnGetMenuContent(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewportsMenu) ] + SHorizontalBox::Slot() .Padding(ToolbarSlotPadding) .HAlign(HAlign_Right) [ SNew(STransformViewportToolBar) .Viewport(EditorViewport.Pin().ToSharedRef()) .CommandList(EditorViewport.Pin()->GetCommandList()) ] ] ]
112 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-806953"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GeneratePreviewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 116 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorSCSEditorViewportToolBar::GeneratePreviewMenu() const
```

AST · строки 116–143

```
118 Объявляет — TSharedPtr<const FUICommandList> CommandList = EditorViewport.IsValid()? EditorViewport.Pin()->GetCommandList(): nullptr;
120 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
122 Объявляет — FMenuBuilder PreviewOptionsMenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
124 Вызывает PreviewOptionsMenuBuilder.BeginSection("BlueprintEditorPreviewOptions", NSLOCTEXT("BlueprintEditor", "PreviewOptionsMenuHeader", "Preview Viewport Options"))
126 Вызывает PreviewOptionsMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().ResetCamera)
127 Вызывает PreviewOptionsMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().ShowFloor)
128 Вызывает PreviewOptionsMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().ShowGrid)
129 Вызывает PreviewOptionsMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().ShowOrigin)
130 Вызывает PreviewOptionsMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().EnableAA)
133 Вызывает PreviewOptionsMenuBuilder.AddSubMenu( LOCTEXT("nDisplayConfigLayout", "Layouts"), LOCTEXT("nDisplayConfigsSubMenu", "Layouts"), FNewMenuDelegate::CreateSP(this, &SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewportConfigsMenu))
139 Вызывает PreviewOptionsMenuBuilder.EndSection()
142 Возвращает PreviewOptionsMenuBuilder.MakeWidget()
```

<a id="sym-806954"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetCameraMenuLabel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 145 · function

```
FText SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetCameraMenuLabel() const
```

AST · строки 145–155

```
147 Если (EditorViewport.IsValid())
149   Возвращает UE::UnrealEd::GetCameraSubmenuLabelFromViewportType( EditorViewport.Pin()->GetViewportClient()->GetViewportType() )
154 Возвращает NSLOCTEXT("BlueprintEditor", "CameraMenuTitle_Default", "Camera")
```

<a id="sym-806955"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetCameraMenuLabelIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 157 · function

```
const FSlateBrush * SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetCameraMenuLabelIcon() const
```

AST · строки 157–165

```
159 Если (EditorViewport.IsValid())
161   Возвращает GetCameraMenuLabelIconFromViewportType( EditorViewport.Pin()->GetViewportClient()->GetViewportType() )
164 Возвращает FAppStyle::GetBrush(NAME_None)
```

<a id="sym-806956"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateCameraMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 167 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateCameraMenu() const
```

AST · строки 167–186

```
169 Объявляет — TSharedPtr<const FUICommandList> CommandList = EditorViewport.IsValid()? EditorViewport.Pin()->GetCommandList(): nullptr;
171 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
172 Объявляет — FMenuBuilder CameraMenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
174 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Perspective)
176 Вызывает CameraMenuBuilder.BeginSection("LevelViewportCameraType_Ortho", NSLOCTEXT("BlueprintEditor", "CameraTypeHeader_Ortho", "Orthographic"))
177 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Top)
178 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Bottom)
179 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Left)
180 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Right)
181 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Front)
182 Вызывает CameraMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().Back)
183 Вызывает CameraMenuBuilder.EndSection()
185 Возвращает CameraMenuBuilder.MakeWidget()
```

<a id="sym-806957"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewMenuLabel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 188 · function

```
FText SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewMenuLabel() const
```

AST · строки 188–211

```
190 Объявляет — FText Label = NSLOCTEXT("BlueprintEditor", "ViewMenuTitle_Default", "View");
192 Если (EditorViewport.IsValid())
194   Выбор ветви — switch (EditorViewport.Pin()->GetViewportClient()->GetViewMode())
196     Ветка VMI_Lit
197       Записывает в Label значение NSLOCTEXT("BlueprintEditor", "ViewMenuTitle_Lit", "Lit")
198       Выходит из ближайшего цикла или switch — break;
200     Ветка VMI_Unlit
201       Записывает в Label значение NSLOCTEXT("BlueprintEditor", "ViewMenuTitle_Unlit", "Unlit")
202       Выходит из ближайшего цикла или switch — break;
204     Ветка VMI_BrushWireframe
205       Записывает в Label значение NSLOCTEXT("BlueprintEditor", "ViewMenuTitle_Wireframe", "Wireframe")
206       Выходит из ближайшего цикла или switch — break;
210 Возвращает Label
```

<a id="sym-806958"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewMenuLabelIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 213 · function

```
const FSlateBrush * SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewMenuLabelIcon() const
```

AST с фрагментами · строки 213–247

```
215 Объявляет — static FName LitModeIconName("EditorViewport.LitMode");
216 Объявляет — static FName UnlitModeIconName("EditorViewport.UnlitMode");
217 Объявляет — static FName WireframeModeIconName("EditorViewport.WireframeMode");
218 Объявляет — static FName LitWireframeModeIconName("EditorViewport.LitWireframeMode");
220 Объявляет — FName Icon = NAME_None;
222 Если (EditorViewport.IsValid())
224   Выбор ветви — switch (EditorViewport.Pin()->GetViewportClient()->GetViewMode())
226     Ветка VMI_Lit
227       Записывает в Icon значение LitModeIconName
228       Выходит из ближайшего цикла или switch — break;
230     Ветка VMI_Unlit
231       Записывает в Icon значение UnlitModeIconName
232       Выходит из ближайшего цикла или switch — break;
234     Ветка VMI_BrushWireframe
235       Записывает в Icon значение WireframeModeIconName
236       Выходит из ближайшего цикла или switch — break;
238       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: Icon = LitWireframeModeIconName;
241       Выходит из ближайшего цикла или switch — break;
242       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
246 Возвращает FAppStyle::GetBrush(Icon)
```

<a id="sym-806959"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 249 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewMenu() const
```

AST · строки 249–261

```
251 Объявляет — TSharedPtr<const FUICommandList> CommandList = EditorViewport.IsValid() ? EditorViewport.Pin()->GetCommandList() : nullptr;
253 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
254 Объявляет — FMenuBuilder ViewMenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
256 Вызывает ViewMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().LitMode, NAME_None, NSLOCTEXT("BlueprintEditor", "LitModeMenuOption", "Lit"))
257 Вызывает ViewMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().UnlitMode, NAME_None, NSLOCTEXT("BlueprintEditor", "UnlitModeMenuOption", "Unlit"))
258 Вызывает ViewMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().WireframeMode, NAME_None, NSLOCTEXT("BlueprintEditor", "WireframeModeMenuOption", "Wireframe"))
260 Возвращает ViewMenuBuilder.MakeWidget()
```

<a id="sym-806960"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewportsMenuLabel

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 263 · function

```
FText SDisplayClusterConfiguratorSCSEditorViewportToolBar::GetViewportsMenuLabel() const
```

AST · строки 263–267

```
265 Объявляет — FText Label = NSLOCTEXT("BlueprintEditor", "ViewportsMenuTitle_Default", "Viewports");
266 Возвращает Label
```

<a id="sym-806961"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewportsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 269 · function

```
TSharedRef<SWidget> SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewportsMenu() const
```

AST · строки 269–354

```
271 Объявляет — const TSharedPtr<const FUICommandList> CommandList = EditorViewport.IsValid() ? EditorViewport.Pin()->GetCommandList() : nullptr;
273 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
274 Объявляет — FMenuBuilder ViewportsMenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
276 Вызывает ViewportsMenuBuilder.BeginSection(TEXT("PreviewScale"), LOCTEXT("PreviewScaleSection", "Preview"))
278 Вызывает ViewportsMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().ShowPreview)
279 Вызывает ViewportsMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().Show3DViewportNames)
281 Вызывает ViewportsMenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SNumericEntryBox<float>) .Value(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::GetPreviewResolutionScale) .OnValueChanged(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::SetPreviewResolutionScale) .OnValueCommitted_Lambda([this](const float InValue, ETextCommit::Type) { if (ViewportClient.IsValid()) { ViewportClient->Invalidate(); } }) .MinValue(0.05f) .MaxValue(1.f) .MinSliderValue(0.05f) .MaxSliderValue(1.f) .AllowSpin(true) ] ] ], LOCTEXT("PreviewResolution_Label", "Preview Resolution") )
315 Вызывает ViewportsMenuBuilder.EndSection()
317 Вызывает ViewportsMenuBuilder.BeginSection(TEXT("XformGizmo"), LOCTEXT("XformGizmoSection", "Xform"))
319 Вызывает ViewportsMenuBuilder.AddMenuEntry(FDisplayClusterConfiguratorCommands::Get().ToggleShowXformGizmos)
321 Вызывает ViewportsMenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(8.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SBox) .MinDesiredWidth(64) [ SNew(SNumericEntryBox<float>) .Value(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::GetXformGizmoScale) .OnValueChanged(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::SetXformGizmoScale) .MinValue(0) .MaxValue(FLT_MAX) .MinSliderValue(0) .MaxSliderValue(2) .AllowSpin(true) ] ] ] ], LOCTEXT("XformGizmoScale_Label", "Xform Gizmo Scale") )
351 Вызывает ViewportsMenuBuilder.EndSection()
353 Возвращает ViewportsMenuBuilder.MakeWidget()
```

<a id="sym-806962"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewportsMenu::__anon8bdff7f80102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 297 · function

```
SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewportsMenu::__anon8bdff7f80102(const float InValue, ETextCommit::Type)
```

Лямбда AST · строки 297–302

```
296 Захват лямбды — [this]
298 Если (ViewportClient.IsValid())
300   Вызывает ViewportClient->Invalidate()
```

<a id="sym-806963"></a>

## SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewportConfigsMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 357 · function

```
void SDisplayClusterConfiguratorSCSEditorViewportToolBar::GenerateViewportConfigsMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 357–469

```
359 Вызывает check(EditorViewport.IsValid())
360 Объявляет — TSharedPtr<const FUICommandList> CommandList = EditorViewport.Pin()->GetCommandList();
362 Вызывает MenuBuilder.BeginSection("nDisplayEditorViewportOnePaneConfigs", LOCTEXT("OnePaneConfigHeader", "One Pane"))
364 Объявляет — FToolBarBuilder OnePaneButton(CommandList, FMultiBoxCustomization::None);
365 Вызывает OnePaneButton.SetLabelVisibility(EVisibility::Collapsed)
366 Вызывает OnePaneButton.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
368 Вызывает OnePaneButton.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_OnePane)
370 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ OnePaneButton.MakeWidget() ] + SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ], FText::GetEmpty(), true )
385 Вызывает MenuBuilder.EndSection()
387 Вызывает MenuBuilder.BeginSection("nDisplayEditorViewportTwoPaneConfigs", LOCTEXT("TwoPaneConfigHeader", "Two Panes"))
389 Объявляет — FToolBarBuilder TwoPaneButtons(CommandList, FMultiBoxCustomization::None);
390 Вызывает TwoPaneButtons.SetLabelVisibility(EVisibility::Collapsed)
391 Вызывает TwoPaneButtons.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
393 Вызывает TwoPaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_TwoPanesH, NAME_None, FText())
394 Вызывает TwoPaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_TwoPanesV, NAME_None, FText())
396 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ TwoPaneButtons.MakeWidget() ] + SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ], FText::GetEmpty(), true )
411 Вызывает MenuBuilder.EndSection()
413 Вызывает MenuBuilder.BeginSection("nDisplayEditorViewportThreePaneConfigs", LOCTEXT("ThreePaneConfigHeader", "Three Panes"))
415 Объявляет — FToolBarBuilder ThreePaneButtons(CommandList, FMultiBoxCustomization::None);
416 Вызывает ThreePaneButtons.SetLabelVisibility(EVisibility::Collapsed)
417 Вызывает ThreePaneButtons.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
419 Вызывает ThreePaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_ThreePanesLeft, NAME_None, FText())
420 Вызывает ThreePaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_ThreePanesRight, NAME_None, FText())
421 Вызывает ThreePaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_ThreePanesTop, NAME_None, FText())
422 Вызывает ThreePaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_ThreePanesBottom, NAME_None, FText())
424 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ThreePaneButtons.MakeWidget() ] + SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ], FText::GetEmpty(), true )
439 Вызывает MenuBuilder.EndSection()
441 Вызывает MenuBuilder.BeginSection("nDisplayEditorViewportFourPaneConfigs", LOCTEXT("FourPaneConfigHeader", "Four Panes"))
443 Объявляет — FToolBarBuilder FourPaneButtons(CommandList, FMultiBoxCustomization::None);
444 Вызывает FourPaneButtons.SetLabelVisibility(EVisibility::Collapsed)
445 Вызывает FourPaneButtons.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
447 Вызывает FourPaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_FourPanes2x2, NAME_None, FText())
448 Вызывает FourPaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_FourPanesLeft, NAME_None, FText())
449 Вызывает FourPaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_FourPanesRight, NAME_None, FText())
450 Вызывает FourPaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_FourPanesTop, NAME_None, FText())
451 Вызывает FourPaneButtons.AddToolBarButton(FEditorViewportCommands::Get().ViewportConfig_FourPanesBottom, NAME_None, FText())
453 Вызывает MenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ FourPaneButtons.MakeWidget() ] + SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ], FText::GetEmpty(), true )
468 Вызывает MenuBuilder.EndSection()
```

<a id="sym-806964"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 477 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InViewportConstructionArgs)
```

AST · строки 477–516

```
479 Записывает в bIsActiveTimerRegistered значение false
482 Записывает в BlueprintEditorPtr значение InArgs._BlueprintEditor
483 Записывает в OwnerTab значение InArgs._OwningTab
485 Вызывает SAssetEditorViewport::Construct(SAssetEditorViewport::FArguments(), InViewportConstructionArgs)
488 Если (ViewportClient.IsValid())
490   Объявляет — UWorld* World = ViewportClient->GetPreviewScene()->GetWorld();
491   Если (World != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
493     Вызывает World->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
498 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
499 Записывает в PreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda([this](EShaderPlatform NewShaderPlatform) { if (ViewportClient.IsValid()) { UWorld* World = ViewportClient->GetPreviewScene()->GetWorld(); if (World != nullptr) { World->ShaderPlatformChanged(NewShaderPlatform); // Refresh the preview scene. Don't change the camera. RequestRefresh(false); } } })
515 Вызывает RequestRefresh(true)
```

<a id="sym-806965"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::Construct::__anon8bdff7f80202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 500 · function

```
SDisplayClusterConfiguratorSCSEditorViewport::Construct::__anon8bdff7f80202(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 500–512

```
499 Захват лямбды — [this]
501 Если (ViewportClient.IsValid())
503   Объявляет — UWorld* World = ViewportClient->GetPreviewScene()->GetWorld();
504   Если (World != nullptr)
506     Вызывает World->ShaderPlatformChanged(NewShaderPlatform)
509     Вызывает RequestRefresh(false)
```

<a id="sym-806966"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::~SDisplayClusterConfiguratorSCSEditorViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 518 · function

```
SDisplayClusterConfiguratorSCSEditorViewport::~SDisplayClusterConfiguratorSCSEditorViewport()
```

AST · строки 518–524

```
520 Объявляет — UEditorEngine* Editor = (UEditorEngine*)GEngine;
521 Вызывает Editor->OnPreviewShaderPlatformChanged().Remove(PreviewFeatureLevelChangedHandle)
523 Вызывает OwnerTab.Reset()
```

<a id="sym-806967"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::Invalidate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 526 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::Invalidate()
```

Передаёт управление ViewportClient->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает ViewportClient->Invalidate()
```

<a id="sym-806968"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::RequestRefresh

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 531 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::RequestRefresh(bool bResetCamera,bool bRefreshNow)
```

AST · строки 531–549

```
533 Если (bRefreshNow)
535   Если (ViewportClient.IsValid())
537     Вызывает ViewportClient->InvalidatePreview(bResetCamera)
540 Иначе
543   Если (!bIsActiveTimerRegistered)
545     Записывает в bIsActiveTimerRegistered значение true
546     Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SDisplayClusterConfiguratorSCSEditorViewport::DeferredUpdatePreview, bResetCamera))
```

<a id="sym-806969"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::SetOwnerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 551 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::SetOwnerTab(TSharedRef<SDockTab> Tab)
```

Выполняет присваивание OwnerTab из Tab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–554

```
553 Записывает в OwnerTab значение Tab
```

<a id="sym-806970"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::GetOwnerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 556 · function

```
TSharedPtr<SDockTab> SDisplayClusterConfiguratorSCSEditorViewport::GetOwnerTab() const
```

Возвращает результат OwnerTab.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает OwnerTab.Pin()
```

<a id="sym-806971"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnComponentSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 561 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::OnComponentSelectionChanged()
```

Передаёт управление SceneViewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 561–565

```
564 Вызывает SceneViewport->Invalidate()
```

<a id="sym-806972"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::MakeEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 567 · function

```
TSharedRef<FEditorViewportClient> SDisplayClusterConfiguratorSCSEditorViewport::MakeEditorViewportClient()
```

AST · строки 567–578

```
569 Объявляет — FPreviewScene* PreviewScene = BlueprintEditorPtr.Pin()->GetPreviewScene();
572 Записывает в ViewportClient значение MakeShareable(new FDisplayClusterConfiguratorSCSEditorViewportClient(BlueprintEditorPtr, PreviewScene, SharedThis(this)))
573 Вызывает ViewportClient->SetRealtime(true)
574 Записывает в ViewportClient->bSetListenerPosition значение false
575 Вызывает ViewportClient->VisibilityDelegate.BindSP(this, &SDisplayClusterConfiguratorSCSEditorViewport::IsVisible)
577 Возвращает ViewportClient.ToSharedRef()
```

<a id="sym-806973"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::PopulateViewportOverlays

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 580 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 580–600

```
582 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
584 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) [ SNew(SDisplayClusterConfiguratorSCSEditorViewportToolBar, ViewportClient) .EditorViewport(SharedThis(this)) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) ]
593 Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
```

<a id="sym-806974"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 602 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::BindCommands()
```

AST · строки 602–658

```
604 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = BlueprintEditorPtr.Pin();
605 Вызывает CommandList->Append(BlueprintEditor->GetSubobjectEditor()->GetCommandList().ToSharedRef())
606 Вызывает CommandList->Append(BlueprintEditor->GetToolkitCommands())
608 Объявляет — const FDisplayClusterConfiguratorCommands& Commands = FDisplayClusterConfiguratorCommands::Get();
611 Вызывает CommandList->MapAction( Commands.ResetCamera, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::ResetCamera))
615 Вызывает CommandList->MapAction( Commands.ShowFloor, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowFloor), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowFloor))
621 Вызывает CommandList->MapAction( Commands.ShowGrid, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowGrid), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowGrid))
627 Вызывает CommandList->MapAction( Commands.ShowOrigin, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowOrigin), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowOrigin))
633 Вызывает CommandList->MapAction( Commands.EnableAA, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleEnableAA), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::GetEnableAA))
639 Вызывает CommandList->MapAction( Commands.ShowPreview, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowPreview), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowPreview))
645 Вызывает CommandList->MapAction( Commands.Show3DViewportNames, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowViewportNames), FCanExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::CanToggleViewportNames), FIsActionChecked::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::GetShowViewportNames))
651 Вызывает CommandList->MapAction( Commands.ToggleShowXformGizmos, FExecuteAction::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::ToggleShowXformGizmos), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportClient.Get(), &FDisplayClusterConfiguratorSCSEditorViewportClient::IsShowingXformGizmos))
657 Вызывает SAssetEditorViewport::BindCommands()
```

<a id="sym-806975"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 660 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 660–671

```
662 Объявляет — TSharedPtr<FDisplayClusterConfiguratorValidatedDragDropOp> ValidatedDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorValidatedDragDropOp>();
663 Если (ValidatedDragDropOp.IsValid())
666   Вызывает ValidatedDragDropOp->SetDropAsInvalid()
667   Завершает вызов без значения
670 Вызывает SAssetEditorViewport::OnDragLeave(DragDropEvent)
```

<a id="sym-806976"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnDragOver

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 673 · function

```
FReply SDisplayClusterConfiguratorSCSEditorViewport::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 673–717

```
675 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorViewportDragDropOp>();
676 Если (ViewportDragDropOp.IsValid())
678   Объявляет — FIntPoint ViewportOrigin, ViewportSize;
679   Вызывает ViewportClient->GetViewportDimensions(ViewportOrigin, ViewportSize)
681   Объявляет — const FVector2D MousePos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()) * MyGeometry.Scale - ViewportOrigin;
682   Объявляет — HHitProxy* HitProxy = ViewportClient->GetHitProxyWithoutGizmos(MousePos.X, MousePos.Y);
683   Если (HActor* ActorProxy = HitProxyCast<HActor>(HitProxy))
685     Если (ActorProxy->Actor && ActorProxy->PrimComponent)
687       Если (const UStaticMeshComponent* MeshComponent = Cast<UStaticMeshComponent>(ActorProxy->PrimComponent))
689         Если (const UDisplayClusterScreenComponent* ScreenComponent = Cast<UDisplayClusterScreenComponent>(MeshComponent))
691           Вызывает ViewportDragDropOp->SetDropAsValid(FText::Format(LOCTEXT("ViewportDragDropOp_ScreenMessage", "Project to screen {0}"), FText::FromName(ScreenComponent->GetFName())))
693         Иначе
695           Объявляет — USceneComponent* AttachParent = MeshComponent->GetAttachParent();
696           Объявляет — const bool bIsCamera = AttachParent && (AttachParent->IsA<UCameraComponent>());
698           Если (bIsCamera)
700             Вызывает ViewportDragDropOp->SetDropAsValid(FText::Format(LOCTEXT("ViewportDragDropOp_CameraMessage", "Project to camera {0}"), FText::FromName(AttachParent->GetFName())))
702           Иначе
702             Если (!MeshComponent->IsVisualizationComponent())
704               Вызывает ViewportDragDropOp->SetDropAsValid(FText::Format(LOCTEXT("ViewportDragDropOp_MeshMessage", "Project to mesh {0}"), FText::FromName(MeshComponent->GetFName())))
708         Возвращает FReply::Handled()
713   Вызывает ViewportDragDropOp->SetDropAsInvalid()
716 Возвращает SAssetEditorViewport::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-806977"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 719 · function

```
FReply SDisplayClusterConfiguratorSCSEditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 719–796

```
721 Объявляет — TSharedPtr<FDisplayClusterConfiguratorViewportDragDropOp> ViewportDragDropOp = DragDropEvent.GetOperationAs<FDisplayClusterConfiguratorViewportDragDropOp>();
722 Если (ViewportDragDropOp.IsValid())
724   Объявляет — FIntPoint ViewportOrigin, ViewportSize;
725   Вызывает ViewportClient->GetViewportDimensions(ViewportOrigin, ViewportSize)
727   Объявляет — const FVector2D MousePos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition()) * MyGeometry.Scale - ViewportOrigin;
728   Объявляет — HHitProxy* HitProxy = ViewportClient->GetHitProxyWithoutGizmos(MousePos.X, MousePos.Y);
729   Если (HActor* ActorProxy = HitProxyCast<HActor>(HitProxy))
731     Если (ActorProxy->Actor && ActorProxy->PrimComponent)
733       Если (const UStaticMeshComponent* MeshComponent = Cast<UStaticMeshComponent>(ActorProxy->PrimComponent))
735         Объявляет — FString PolicyType;
736         Объявляет — FString ParameterKey;
737         Объявляет — FString ComponentName;
739         Объявляет — USceneComponent* AttachParent = MeshComponent->GetAttachParent();
740         Объявляет — const bool bIsCamera = AttachParent && (AttachParent->IsA<UCameraComponent>());
742         Если (bIsCamera)
744           Записывает в PolicyType значение DisplayClusterProjectionStrings::projection::Camera
745           Записывает в ParameterKey значение DisplayClusterProjectionStrings::cfg::camera::Component
746           Записывает в ComponentName значение AttachParent->GetName()
748         Иначе
748           Если (!MeshComponent->IsVisualizationComponent())
750             Записывает в PolicyType значение DisplayClusterProjectionStrings::projection::Mesh
751             Записывает в ParameterKey значение DisplayClusterProjectionStrings::cfg::mesh::Component
752             Записывает в ComponentName значение MeshComponent->GetName()
755         Если (!PolicyType.IsEmpty() && !ParameterKey.IsEmpty() && !ComponentName.IsEmpty())
757           Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ProjectViewports", "Project {0}|plural(one=Viewport, other=Viewports)"), ViewportDragDropOp->GetDraggedViewports().Num()));
759           Объявляет — bool bClusterModified = false;
760           Перебор — for (TWeakObjectPtr<UDisplayClusterConfigurationViewport> Viewport : ViewportDragDropOp->GetDraggedViewports())
762             Если (Viewport.IsValid())
764               Записывает в bClusterModified значение true
766               Объявляет — FDisplayClusterConfiguratorProjectionPolicyViewModel PPViewModel(Viewport.Get());
767               Вызывает PPViewModel.ClearParameters()
768               Вызывает PPViewModel.SetPolicyType(PolicyType)
769               Вызывает PPViewModel.SetIsCustom(false)
770               Вызывает PPViewModel.SetParameterValue(ParameterKey, ComponentName)
774           Если (bClusterModified)
776             Если (TSharedPtr<FDisplayClusterConfiguratorBlueprintEditor> DCBlueprintEditor = StaticCastSharedPtr<FDisplayClusterConfiguratorBlueprintEditor>(BlueprintEditorPtr.Pin()))
778               Вызывает DCBlueprintEditor->ClusterChanged()
779               Вызывает DCBlueprintEditor->RefreshDisplayClusterPreviewActor()
780               Вызывает DCBlueprintEditor->RefreshInspector()
783             Возвращает FReply::Handled()
785           Иначе
787             Вызывает Transaction.Cancel()
795 Возвращает SAssetEditorViewport::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-806978"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnFocusViewportToSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 798 · function

```
void SDisplayClusterConfiguratorSCSEditorViewport::OnFocusViewportToSelection()
```

Передаёт управление ViewportClient->FocusViewportToSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 798–801

```
800 Вызывает ViewportClient->FocusViewportToSelection()
```

<a id="sym-806979"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::DeferredUpdatePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.cpp, строка 803 · function

```
EActiveTimerReturnType SDisplayClusterConfiguratorSCSEditorViewport::DeferredUpdatePreview(double InCurrentTime,float InDeltaTime,bool bResetCamera)
```

AST · строки 803–813

```
806 Если (ViewportClient.IsValid())
808   Вызывает ViewportClient->InvalidatePreview(bResetCamera)
811 Записывает в bIsActiveTimerRegistered значение false
812 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-806980"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 13 · function

```
SDisplayClusterConfiguratorSCSEditorViewport::SLATE_BEGIN_ARGS(SDisplayClusterConfiguratorSCSEditorViewport)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-806981"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 14 · prototype

```
SDisplayClusterConfiguratorSCSEditorViewport::SLATE_ARGUMENT(TWeakPtr<FBlueprintEditor>,BlueprintEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-806982"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::~SDisplayClusterConfiguratorSCSEditorViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 20 · prototype

```
SDisplayClusterConfiguratorSCSEditorViewport::~SDisplayClusterConfiguratorSCSEditorViewport()
```

[Разбор связанной реализации](symbols-0807.md#sym-806966)

<a id="sym-806983"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::Invalidate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 25 · prototype

```
void SDisplayClusterConfiguratorSCSEditorViewport::Invalidate()
```

[Разбор связанной реализации](symbols-0807.md#sym-806967)

Комментарий исходника

```
Invalidates the viewport client
```

<a id="sym-806984"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::RequestRefresh

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 33 · prototype

```
void SDisplayClusterConfiguratorSCSEditorViewport::RequestRefresh(bool bResetCamera=false,bool bRefreshNow=false)
```

[Разбор связанной реализации](symbols-0807.md#sym-806968)

Комментарий исходника

```
Request a refresh of the preview scene/world. Will recreate actors as needed.

@param bResetCamera If true, the camera will be reset to its default position based on the preview.
@param bRefreshNow If true, the preview will be refreshed immediately. Otherwise, it will be deferred until the next tick (default behavior).
```

<a id="sym-806985"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnComponentSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 38 · prototype

```
void SDisplayClusterConfiguratorSCSEditorViewport::OnComponentSelectionChanged()
```

[Разбор связанной реализации](symbols-0807.md#sym-806971)

Комментарий исходника

```
Called when the selected component changes in the SCS editor.
```

<a id="sym-806986"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::SetOwnerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 40 · prototype

```
void SDisplayClusterConfiguratorSCSEditorViewport::SetOwnerTab(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-0807.md#sym-806969)

<a id="sym-806987"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::GetOwnerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 41 · prototype

```
TSharedPtr<SDockTab> SDisplayClusterConfiguratorSCSEditorViewport::GetOwnerTab() const
```

[Разбор связанной реализации](symbols-0807.md#sym-806970)

<a id="sym-806988"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::GetDisplayClusterViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 42 · function

```
TSharedPtr<FDisplayClusterConfiguratorSCSEditorViewportClient> SDisplayClusterConfiguratorSCSEditorViewport::GetDisplayClusterViewportClient() const
```

AST · строки 42–42

```
42 Возвращает ViewportClient
```

<a id="sym-806989"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::MakeEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 46 · prototype

```
TSharedRef<FEditorViewportClient> SDisplayClusterConfiguratorSCSEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0807.md#sym-806972)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-806990"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::PopulateViewportOverlays

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 47 · prototype

```
void SDisplayClusterConfiguratorSCSEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0807.md#sym-806973)

<a id="sym-806991"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 48 · prototype

```
void SDisplayClusterConfiguratorSCSEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0807.md#sym-806974)

<a id="sym-806992"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnDragLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 49 · prototype

```
void SDisplayClusterConfiguratorSCSEditorViewport::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806975)

<a id="sym-806993"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnDragOver

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 50 · prototype

```
FReply SDisplayClusterConfiguratorSCSEditorViewport::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806976)

<a id="sym-806994"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnDrop

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 51 · prototype

```
FReply SDisplayClusterConfiguratorSCSEditorViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0807.md#sym-806977)

<a id="sym-806995"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::OnFocusViewportToSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 57 · prototype

```
void SDisplayClusterConfiguratorSCSEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0807.md#sym-806978)

Комментарий исходника

```
Focuses the viewport on the currently selected components
```

<a id="sym-806996"></a>

## SDisplayClusterConfiguratorSCSEditorViewport::DeferredUpdatePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewport.h, строка 61 · prototype

```
EActiveTimerReturnType SDisplayClusterConfiguratorSCSEditorViewport::DeferredUpdatePreview(double InCurrentTime,float InDeltaTime,bool bResetCamera)
```

[Разбор связанной реализации](symbols-0807.md#sym-806979)

Комментарий исходника

```
One-off active timer to update the preview
```

<a id="sym-806997"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::FDisplayClusterConfiguratorSCSEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 41 · function

```
FDisplayClusterConfiguratorSCSEditorViewportClient::FDisplayClusterConfiguratorSCSEditorViewportClient(TWeakPtr<FBlueprintEditor> & InBlueprintEditorPtr,FPreviewScene * InPreviewScene,const TSharedRef<SDisplayClusterConfiguratorSCSEditorViewport> & InSCSEditorViewport)
```

AST · строки 41–163

```
46 Инициализирует — : FEditorViewportClient( InBlueprintEditorPtr.Pin() ? &StaticCastSharedPtr<FDisplayClusterConfiguratorBlueprintEditor>(InBlueprintEditorPtr.Pin())->GetModeTools().Get() : nullptr, InPreviewScene, StaticCastSharedRef<SEditorViewport>(InSCSEditorViewport)) , BlueprintEditorPtr(StaticCastSharedPtr<FDisplayClusterConfiguratorBlueprintEditor>(InBlueprintEditorPtr.Pin())) , PreviewActorBounds(ForceInitToZero) , bIsManipulating(false) , ScopedTransaction(nullptr) , bIsSimulateEnabled(false)
56 Записывает в WidgetMode значение UE::Widget::WM_Translate
57 Записывает в WidgetCoordSystem значение COORD_Local
59 Вызывает check(Widget)
60 Вызывает Widget->SetSnapEnabled(true)
63 Вызывает EngineShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
65 Записывает в DefaultSettings значение UAssetViewerSettings::Get()
66 Вызывает check(DefaultSettings)
68 Объявляет — const UDisplayClusterConfiguratorEditorSettings* DisplayClusterSettings = GetDefault<UDisplayClusterConfiguratorEditorSettings>();
70 Вызывает ShowWidget(true)
72 Вызывает SetViewMode(VMI_Lit)
74 Вызывает SyncEditorSettings()
76 Записывает в EngineShowFlags.AntiAliasing значение DisplayClusterSettings->bEditorEnableAA
77 Записывает в EngineShowFlags.EyeAdaptation значение false
80 Записывает в bUsingOrbitCamera значение true
83 Вызывает SetIsSimulateInEditorViewport(true)
84 Вызывает ResetCamera()
86 Объявляет — const FTransform Transform(FRotator(0, 0, 0), FVector(0, 0, 0), FVector(1));
88 Записывает в CurrentProfileIndex значение DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex) ? GetDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex : 0
89 Вызывает ensureMsgf(DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex), TEXT("Invalid default settings pointer or current profile index"))
90 Объявляет — FPreviewSceneProfile& Profile = DefaultSettings->Profiles[CurrentProfileIndex];
91 Вызывает Profile.LoadEnvironmentMap()
94 Вызывает PreviewScene->SetSkyCubemap(Profile.EnvironmentCubeMap.Get())
95 Вызывает PreviewScene->SetSkyBrightness(Profile.SkyLightIntensity)
98 Объявляет — const FTransform SphereTransform(FRotator(0, 0, 0), FVector(0, 0, 0), FVector(2000));
99 Записывает в SkyComponent значение NewObject<UStaticMeshComponent>(GetTransientPackage())
101 Объявляет — UStaticMesh* SkySphere = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/EditorMeshes/AssetViewer/Sphere_inversenormals.Sphere_inversenormals"), nullptr, LOAD_None, nullptr);
102 Вызывает check(SkySphere)
103 Вызывает SkyComponent->SetStaticMesh(SkySphere)
104 Вызывает SkyComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
105 Записывает в SkyComponent->bVisibleInRayTracing значение false
107 Объявляет — UMaterial* SkyMaterial = LoadObject<UMaterial>(nullptr, TEXT("/Engine/EditorMaterials/AssetViewer/M_SkyBox.M_SkyBox"), nullptr, LOAD_None, nullptr);
108 Вызывает check(SkyMaterial)
110 Записывает в InstancedSkyMaterial значение NewObject<UMaterialInstanceConstant>(GetTransientPackage())
111 Записывает в InstancedSkyMaterial->Parent значение SkyMaterial
113 Объявляет — UTextureCube* DefaultTexture = LoadObject<UTextureCube>(nullptr, TEXT("/Engine/MapTemplates/Sky/SunsetAmbientCubemap.SunsetAmbientCubemap"));
115 Вызывает InstancedSkyMaterial->SetTextureParameterValueEditorOnly(FName("SkyBox"), (Profile.EnvironmentCubeMap.Get() != nullptr) ? Profile.EnvironmentCubeMap.Get() : DefaultTexture)
116 Вызывает InstancedSkyMaterial->SetScalarParameterValueEditorOnly(FName("CubemapRotation"), Profile.LightingRigRotation / 360.0f)
117 Вызывает InstancedSkyMaterial->SetScalarParameterValueEditorOnly(FName("Intensity"), Profile.SkyLightIntensity)
118 Вызывает InstancedSkyMaterial->PostLoad()
119 Вызывает SkyComponent->SetMaterial(0, InstancedSkyMaterial)
120 Вызывает PreviewScene->AddComponent(SkyComponent, SphereTransform)
122 Записывает в PostProcessComponent значение NewObject<UPostProcessComponent>()
123 Записывает в PostProcessComponent->Settings значение Profile.PostProcessingSettings
124 Записывает в PostProcessComponent->bUnbound значение true
125 Вызывает PreviewScene->AddComponent(PostProcessComponent, Transform)
127 Записывает в EditorFloorComp значение NewObject<UStaticMeshComponent>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UStaticMeshComponent::StaticClass(), TEXT("EditorFloorComp")))
130 Ветка препроцессора — #if 0
132   Ветка препроцессора — #if WITH_EDITOR
135     Вызывает EditorFloorComp->SetIsVisualizationComponent(true)
136     Записывает в EditorFloorComp->bHiddenInSceneCapture значение true
137     Записывает в EditorFloorComp->bHiddenInGame значение true
142 Объявляет — UStaticMesh* FloorMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/nDisplay/Meshes/sm_nDisplayGrid.sm_nDisplayGrid"), nullptr, LOAD_None, nullptr);
143 Если (ensure(FloorMesh))
145   Вызывает EditorFloorComp->SetStaticMesh(FloorMesh)
148 Объявляет — UMaterial* Material = LoadObject<UMaterial>(nullptr, TEXT("/nDisplay/Materials/Editor/M_nDisplayGrid.M_nDisplayGrid"), nullptr, LOAD_None, nullptr);
149 Если (ensure(Material))
151   Вызывает EditorFloorComp->SetMaterial(0, Material)
153 Вызывает EditorFloorComp->SetRelativeScale3D(FVector(1.f, 1.f, 1.f))
154 Вызывает EditorFloorComp->SetVisibility(DisplayClusterSettings->bEditorShowFloor)
155 Вызывает EditorFloorComp->SetCollisionEnabled(DisplayClusterSettings->bEditorShowFloor ? ECollisionEnabled::QueryAndPhysics : ECollisionEnabled::NoCollision)
156 Вызывает PreviewScene->AddComponent(EditorFloorComp, FTransform::Identity)
158 Записывает в WorldOriginComponent значение NewObject<UDisplayClusterWorldOriginComponent>(GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UDisplayClusterWorldOriginComponent::StaticClass(), TEXT("WorldOriginComp")))
160 Вызывает WorldOriginComponent->SetVisibility(DisplayClusterSettings->bEditorShowWorldOrigin)
161 Вызывает WorldOriginComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
162 Вызывает PreviewScene->AddComponent(WorldOriginComponent, FTransform::Identity)
```

<a id="sym-806998"></a>

## FDisplayClusterConfiguratorSCSEditorViewportClient::~FDisplayClusterConfiguratorSCSEditorViewportClient

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 165 · function

```
FDisplayClusterConfiguratorSCSEditorViewportClient::~FDisplayClusterConfiguratorSCSEditorViewportClient()
```

Передаёт управление EndTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–169

```
168 Вызывает EndTransaction()
```

<a id="sym-806999"></a>

## __anon6bbe01570111::DrawAngles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 176 · function

```
void __anon6bbe01570111::DrawAngles(FCanvas * Canvas,int32 XPos,int32 YPos,EAxisList::Type ManipAxis,UE::Widget::EWidgetMode MoveMode,const FRotator & Rotation,const FVector & Translation,float DPI)
```

AST · строки 176–222

```
180 Объявляет — FString OutputString(TEXT(""));
181 Если (MoveMode == UE::Widget::WM_Rotate && Rotation.IsZero() == false)
184   Объявляет — const FVector EulerAngles = Rotation.Euler();
185   Если (ManipAxis == EAxisList::X)
187     Обновляет OutputString операцией += с FString::Printf(TEXT("Roll: %0.2f"), EulerAngles.X)
189   Иначе
189     Если (ManipAxis == EAxisList::Y)
191       Обновляет OutputString операцией += с FString::Printf(TEXT("Pitch: %0.2f"), EulerAngles.Y)
193     Иначе
193       Если (ManipAxis == EAxisList::Z)
195         Обновляет OutputString операцией += с FString::Printf(TEXT("Yaw: %0.2f"), EulerAngles.Z)
198 Иначе
198   Если (MoveMode == UE::Widget::WM_Translate && Translation.IsZero() == false)
201     Если (ManipAxis == EAxisList::X)
203       Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.X)
205     Иначе
205       Если (ManipAxis == EAxisList::Y)
207         Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.Y)
209       Иначе
209         Если (ManipAxis == EAxisList::Z)
211           Обновляет OutputString операцией += с FString::Printf(TEXT(" %0.2f"), Translation.Z)
215 Если (OutputString.Len() > 0)
217   Объявляет — const FVector2D AdjustedPosition(XPos / DPI, YPos / DPI);
219   Объявляет — FCanvasTextItem TextItem(AdjustedPosition, FText::FromString(OutputString), GEngine->GetSmallFont(), FLinearColor::White);
220   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-807000"></a>

## __anon6bbe01570111::IsMovableParentNodeSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/Private/Views/Viewport/DisplayClusterConfiguratorSCSEditorViewportClient.cpp, строка 225 · function

```
bool __anon6bbe01570111::IsMovableParentNodeSelected(const FSubobjectEditorTreeNodePtrType & NodePtr,const TArray<FSubobjectEditorTreeNodePtrType> & SelectedNodes)
```

AST · строки 225–248

```
227 Если (NodePtr.IsValid())
230   Объявляет — FSubobjectEditorTreeNodePtrType ParentNodePtr = NodePtr->GetParent();
231   Объявляет — FSubobjectData* ParentData = ParentNodePtr.IsValid() ? ParentNodePtr->GetDataSource() : nullptr;
232   Если (ParentData && !ParentData->IsRootComponent())
234     Если (SelectedNodes.Contains(ParentNodePtr))
237       Возвращает true
239     Иначе
242       Возвращает IsMovableParentNodeSelected(ParentNodePtr, SelectedNodes)
247 Возвращает false
```


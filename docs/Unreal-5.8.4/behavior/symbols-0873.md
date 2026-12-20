# Записи 872001–873000

[По модулям](README.md) · [Предыдущий том](symbols-0872.md) · [Следующий том](symbols-0874.md)

<a id="sym-872001"></a>

## SDMXPixelMappingDesignerView::GetComponentGeometry::__anon47452c2c0602

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1091 · function

```
SDMXPixelMappingDesignerView::GetComponentGeometry::__anon47452c2c0602(const TSharedRef<IDMXPixelMappingOutputComponentWidgetInterface>& ComponentWidget)
```

Лямбда AST · строки 1091–1093

```
1090 Захват лямбды — [InBaseComponent]
1092 Возвращает ComponentWidget->Equals(InBaseComponent)
```

<a id="sym-872002"></a>

## SDMXPixelMappingDesignerView::GetGraphSpaceCursorPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1109 · function

```
bool SDMXPixelMappingDesignerView::GetGraphSpaceCursorPosition(FVector2D & OutGraphSpaceCursorPosition) const
```

AST · строки 1109–1118

```
1111 Если (const FArrangedWidget* PreviewSurface = CachedWidgetGeometry.Find(SourceTextureViewport.ToSharedRef()))
1113   Записывает в OutGraphSpaceCursorPosition значение PreviewSurface->Geometry.AbsoluteToLocal(FSlateApplication::Get().GetCursorPos())
1115   Возвращает true
1117 Возвращает false
```

<a id="sym-872003"></a>

## SDMXPixelMappingDesignerView::GetDesignerGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1120 · function

```
FGeometry SDMXPixelMappingDesignerView::GetDesignerGeometry() const
```

Возвращает результат PreviewHitTestRoot->GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1120–1123

```
1122 Возвращает PreviewHitTestRoot->GetTickSpaceGeometry()
```

<a id="sym-872004"></a>

## SDMXPixelMappingDesignerView::MakeGeometryWindowLocal

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1125 · function

```
FGeometry SDMXPixelMappingDesignerView::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

AST · строки 1125–1138

```
1127 Объявляет — FGeometry NewGeometry = WidgetGeometry;
1129 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
1130 Если (WidgetWindow.IsValid())
1132   Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
1134   Вызывает NewGeometry.AppendTransform(FSlateLayoutTransform(Inverse(CurrentWindowRef->GetPositionInScreen())))
1137 Возвращает NewGeometry
```

<a id="sym-872005"></a>

## SDMXPixelMappingDesignerView::HandleDragEnterFromDetailsOrPalette

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.cpp, строка 1140 · function

```
void SDMXPixelMappingDesignerView::HandleDragEnterFromDetailsOrPalette(const TSharedPtr<FDMXPixelMappingDragDropOp> & TemplateDragDropOp)
```

AST · строки 1140–1223

```
1142 Если (TSharedPtr<FDMXPixelMappingToolkit> ToolkitPtr = WeakToolkit.Pin())
1144   Если (TemplateDragDropOp.IsValid())
1146     Если (UDMXPixelMapping* PixelMapping = ToolkitPtr->GetDMXPixelMapping())
1149       Объявляет — UDMXPixelMappingBaseComponent* Target = (TemplateDragDropOp->Parent.IsValid()) ? TemplateDragDropOp->Parent.Get() : ToolkitPtr->GetActiveRendererComponent();
1151       Если (Target && PixelMapping->RootComponent)
1153         Объявляет — TArray<UDMXPixelMappingBaseComponent*> NewComponents;
1154         Если (TemplateDragDropOp->GetDraggedComponents().Num() == 0)
1157           Записывает в NewComponents значение ToolkitPtr->CreateComponentsFromTemplates(PixelMapping->GetRootComponent(), Target, TemplateDragDropOp->GetTemplates())
1159         Иначе
1162           Перебор — for (const TWeakObjectPtr<UDMXPixelMappingBaseComponent>& BaseComponent : TemplateDragDropOp->GetDraggedComponents())
1164             Если (BaseComponent.IsValid())
1166               Вызывает NewComponents.Add(BaseComponent.Get())
1172         Объявляет — TArray<TWeakObjectPtr<UDMXPixelMappingBaseComponent>> DraggedComponents;
1173         Перебор — for (UDMXPixelMappingBaseComponent* Component : NewComponents)
1175           Вызывает DraggedComponents.Add(Component)
1178         Вызывает TemplateDragDropOp->SetDraggedComponents(DraggedComponents)
1181         Объявляет — TArray<UDMXPixelMappingBaseComponent*> NewMatrices;
1182         Перебор — for (UDMXPixelMappingBaseComponent* NewComponent : NewComponents)
1184           Если (UDMXPixelMappingMatrixComponent* NewMatrix = Cast<UDMXPixelMappingMatrixComponent>(NewComponent))
1186             Вызывает NewMatrices.Add(NewMatrix)
1188           Иначе
1188             Если (UDMXPixelMappingMatrixCellComponent* NewMatrixCell = Cast<UDMXPixelMappingMatrixCellComponent>(NewComponent))
1190               Переходит к следующей итерации — continue;
1192             Иначе
1194               Вызывает NewMatrices.Reset()
1195               Выходит из ближайшего цикла или switch — break;
1200         Объявляет — TSet<FDMXPixelMappingComponentReference> NewSelection;
1201         Если (NewMatrices.Num() > 0)
1204           Перебор — for (UDMXPixelMappingBaseComponent* NewMatrix : NewMatrices)
1206             Вызывает NewSelection.Add(ToolkitPtr->GetReferenceFromComponent(NewMatrix))
1209         Иначе
1212           Перебор — for (UDMXPixelMappingBaseComponent* NewComponent : NewComponents)
1214             Вызывает NewSelection.Add(ToolkitPtr->GetReferenceFromComponent(NewComponent))
1218         Вызывает ToolkitPtr->SelectComponents(NewSelection)
```

<a id="sym-872006"></a>

## SDMXPixelMappingDesignerView::FComponentHitResult::FComponentHitResult

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 39 · function

```
SDMXPixelMappingDesignerView::FComponentHitResult::FComponentHitResult()
```

AST · строки 39–41

```
40 Инициализирует — : WidgetArranged(SNullWidget::NullWidget, FGeometry())
41 Пустое тело функции.
```

<a id="sym-872007"></a>

## SDMXPixelMappingDesignerView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 45 · function

```
SDMXPixelMappingDesignerView::SLATE_BEGIN_ARGS(SDMXPixelMappingDesignerView)
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-872008"></a>

## SDMXPixelMappingDesignerView::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 48 · prototype

```
SDMXPixelMappingDesignerView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-872009"></a>

## SDMXPixelMappingDesignerView::GetGraphTickSpaceGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 58 · prototype

```
const FGeometry & SDMXPixelMappingDesignerView::GetGraphTickSpaceGeometry() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871954)

Комментарий исходника

```
Returns the geometry of the graph
```

<a id="sym-872010"></a>

## SDMXPixelMappingDesignerView::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 62 · prototype

```
int32 SDMXPixelMappingDesignerView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0872.md#sym-871955)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-872011"></a>

## SDMXPixelMappingDesignerView::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 63 · prototype

```
void SDMXPixelMappingDesignerView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0872.md#sym-871956)

<a id="sym-872012"></a>

## SDMXPixelMappingDesignerView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 64 · prototype

```
FReply SDMXPixelMappingDesignerView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871957)

<a id="sym-872013"></a>

## SDMXPixelMappingDesignerView::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 65 · prototype

```
FReply SDMXPixelMappingDesignerView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871959)

<a id="sym-872014"></a>

## SDMXPixelMappingDesignerView::OnKeyDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 66 · prototype

```
FReply SDMXPixelMappingDesignerView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871960)

<a id="sym-872015"></a>

## SDMXPixelMappingDesignerView::OnDragDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 67 · prototype

```
FReply SDMXPixelMappingDesignerView::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871961)

<a id="sym-872016"></a>

## SDMXPixelMappingDesignerView::OnDragEnter

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 68 · prototype

```
void SDMXPixelMappingDesignerView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871963)

<a id="sym-872017"></a>

## SDMXPixelMappingDesignerView::OnDragLeave

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 69 · prototype

```
void SDMXPixelMappingDesignerView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871964)

<a id="sym-872018"></a>

## SDMXPixelMappingDesignerView::OnDragOver

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 70 · prototype

```
FReply SDMXPixelMappingDesignerView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871965)

<a id="sym-872019"></a>

## SDMXPixelMappingDesignerView::OnDrop

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 71 · prototype

```
FReply SDMXPixelMappingDesignerView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871966)

<a id="sym-872020"></a>

## SDMXPixelMappingDesignerView::ComputeAreaBounds

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 75 · prototype

```
FSlateRect SDMXPixelMappingDesignerView::ComputeAreaBounds() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871967)

Комментарий исходника

```
~ Begin SDMXPixelMappingSurface interface
```

<a id="sym-872021"></a>

## SDMXPixelMappingDesignerView::GetGraphRulePeriod

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 76 · prototype

```
int32 SDMXPixelMappingDesignerView::GetGraphRulePeriod() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871968)

<a id="sym-872022"></a>

## SDMXPixelMappingDesignerView::GetGridScaleAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 77 · prototype

```
float SDMXPixelMappingDesignerView::GetGridScaleAmount() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871969)

<a id="sym-872023"></a>

## SDMXPixelMappingDesignerView::GetGridSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 78 · prototype

```
int32 SDMXPixelMappingDesignerView::GetGridSize() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871970)

<a id="sym-872024"></a>

## SDMXPixelMappingDesignerView::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 82 · prototype

```
void SDMXPixelMappingDesignerView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871971)

Комментарий исходника

```
~ Begin FEditorUndoClient interface
```

<a id="sym-872025"></a>

## SDMXPixelMappingDesignerView::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 83 · prototype

```
void SDMXPixelMappingDesignerView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0872.md#sym-871972)

<a id="sym-872026"></a>

## SDMXPixelMappingDesignerView::RebuildDesigner

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 88 · prototype

```
void SDMXPixelMappingDesignerView::RebuildDesigner()
```

[Разбор связанной реализации](symbols-0872.md#sym-871973)

Комментарий исходника

```
Rebuilds the designer widget
```

<a id="sym-872027"></a>

## SDMXPixelMappingDesignerView::CreateExtensionWidgetsForSelection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 91 · prototype

```
void SDMXPixelMappingDesignerView::CreateExtensionWidgetsForSelection()
```

[Разбор связанной реализации](symbols-0872.md#sym-871975)

Комментарий исходника

```
Creates the extension widgets for the selected component
```

<a id="sym-872028"></a>

## SDMXPixelMappingDesignerView::ClearExtensionWidgets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 94 · prototype

```
void SDMXPixelMappingDesignerView::ClearExtensionWidgets()
```

[Разбор связанной реализации](symbols-0872.md#sym-871976)

Комментарий исходника

```
Clears the extension widgets
```

<a id="sym-872029"></a>

## SDMXPixelMappingDesignerView::OpenContextMenu

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 97 · prototype

```
void SDMXPixelMappingDesignerView::OpenContextMenu()
```

[Разбор связанной реализации](symbols-0872.md#sym-871977)

Комментарий исходника

```
Opens the designer context menu
```

<a id="sym-872030"></a>

## SDMXPixelMappingDesignerView::GetExtensionCanvasVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 100 · prototype

```
EVisibility SDMXPixelMappingDesignerView::GetExtensionCanvasVisibility() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871978)

Комментарий исходника

```
Returns if the extension widget canvas should be visible
```

<a id="sym-872031"></a>

## SDMXPixelMappingDesignerView::GetExtensionPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 103 · prototype

```
FVector2D SDMXPixelMappingDesignerView::GetExtensionPosition(TSharedPtr<SDMXPixelMappingTransformHandle> Handle)
```

[Разбор связанной реализации](symbols-0872.md#sym-871979)

Комментарий исходника

```
Gets the positioin of the extension widget
```

<a id="sym-872032"></a>

## SDMXPixelMappingDesignerView::GetExtensionSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 106 · prototype

```
FVector2D SDMXPixelMappingDesignerView::GetExtensionSize(TSharedPtr<SDMXPixelMappingTransformHandle> Handle)
```

[Разбор связанной реализации](symbols-0872.md#sym-871981)

Комментарий исходника

```
Gets the size of the extension widget
```

<a id="sym-872033"></a>

## SDMXPixelMappingDesignerView::GetHoveredComponentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 109 · prototype

```
FText SDMXPixelMappingDesignerView::GetHoveredComponentNameText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871982)

Комментарий исходника

```
Returns text for the currently hovered component
```

<a id="sym-872034"></a>

## SDMXPixelMappingDesignerView::GetHoveredComponentParentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 112 · prototype

```
FText SDMXPixelMappingDesignerView::GetHoveredComponentParentNameText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871983)

Комментарий исходника

```
Returns text for the currently hovered component's parent
```

<a id="sym-872035"></a>

## SDMXPixelMappingDesignerView::GetRulerVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 115 · prototype

```
EVisibility SDMXPixelMappingDesignerView::GetRulerVisibility() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871984)

Комментарий исходника

```
Returns the visibility of the side rulers
```

<a id="sym-872036"></a>

## SDMXPixelMappingDesignerView::GetCursorPositionText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 118 · prototype

```
FText SDMXPixelMappingDesignerView::GetCursorPositionText() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871985)

Комментарий исходника

```
Returns the cursor position as text
```

<a id="sym-872037"></a>

## SDMXPixelMappingDesignerView::GetCursorPositionTextVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 121 · prototype

```
EVisibility SDMXPixelMappingDesignerView::GetCursorPositionTextVisibility() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871986)

Комментарий исходника

```
Returns the visibility of the cursor position text block
```

<a id="sym-872038"></a>

## SDMXPixelMappingDesignerView::GetZoomPanVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 124 · prototype

```
EVisibility SDMXPixelMappingDesignerView::GetZoomPanVisibility() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871987)

Комментарий исходника

```
Returns the visibility of the ZoomPan widget
```

<a id="sym-872039"></a>

## SDMXPixelMappingDesignerView::OnZoomToFitClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 127 · prototype

```
FReply SDMXPixelMappingDesignerView::OnZoomToFitClicked()
```

[Разбор связанной реализации](symbols-0872.md#sym-871988)

Комментарий исходника

```
Called when zoom to fit was clicked
```

<a id="sym-872040"></a>

## SDMXPixelMappingDesignerView::OnComponentAdded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 130 · prototype

```
void SDMXPixelMappingDesignerView::OnComponentAdded(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

[Разбор связанной реализации](symbols-0872.md#sym-871989)

Комментарий исходника

```
Called when a component was added
```

<a id="sym-872041"></a>

## SDMXPixelMappingDesignerView::OnComponentRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 133 · prototype

```
void SDMXPixelMappingDesignerView::OnComponentRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

[Разбор связанной реализации](symbols-0872.md#sym-871990)

Комментарий исходника

```
Called when a component was removed
```

<a id="sym-872042"></a>

## SDMXPixelMappingDesignerView::OnSelectedComponentsChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 136 · prototype

```
void SDMXPixelMappingDesignerView::OnSelectedComponentsChanged()
```

[Разбор связанной реализации](symbols-0872.md#sym-871991)

Комментарий исходника

```
Called when the selected component in the toolkit changed
```

<a id="sym-872043"></a>

## SDMXPixelMappingDesignerView::ResolvePendingSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 139 · prototype

```
void SDMXPixelMappingDesignerView::ResolvePendingSelectedComponents(bool bClearPreviousSelection=false)
```

[Разбор связанной реализации](symbols-0872.md#sym-871992)

Комментарий исходника

```
Adds any pending selected Components to the selection set
```

<a id="sym-872044"></a>

## SDMXPixelMappingDesignerView::PopulateWidgetGeometryCache

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 141 · prototype

```
void SDMXPixelMappingDesignerView::PopulateWidgetGeometryCache(FArrangedWidget & Root)
```

[Разбор связанной реализации](symbols-0872.md#sym-871993)

<a id="sym-872045"></a>

## SDMXPixelMappingDesignerView::PopulateWidgetGeometryCache_Loop

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 143 · prototype

```
void SDMXPixelMappingDesignerView::PopulateWidgetGeometryCache_Loop(FArrangedWidget & Parent)
```

[Разбор связанной реализации](symbols-0872.md#sym-871994)

<a id="sym-872046"></a>

## SDMXPixelMappingDesignerView::GetComponentUnderCursor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 146 · prototype

```
UDMXPixelMappingOutputComponent * SDMXPixelMappingDesignerView::GetComponentUnderCursor() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871995)

Комментарий исходника

```
Returns the component under the cursor
```

<a id="sym-872047"></a>

## SDMXPixelMappingDesignerView::GetSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 149 · prototype

```
TSet<FDMXPixelMappingComponentReference> SDMXPixelMappingDesignerView::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871997)

Комментарий исходника

```
Returns the selected components
```

<a id="sym-872048"></a>

## SDMXPixelMappingDesignerView::GetSelectedComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 152 · prototype

```
FDMXPixelMappingComponentReference SDMXPixelMappingDesignerView::GetSelectedComponent() const
```

[Разбор связанной реализации](symbols-0872.md#sym-871998)

Комментарий исходника

```
Returns the first best selected component
```

<a id="sym-872049"></a>

## SDMXPixelMappingDesignerView::GetComponentGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 155 · prototype

```
bool SDMXPixelMappingDesignerView::GetComponentGeometry(FDMXPixelMappingComponentReference InComponentReference,FGeometry & OutGeometry)
```

[Разбор связанной реализации](symbols-0872.md#sym-871999)

Комментарий исходника

```
Gets the Geometry of the component, returns true if successful
```

<a id="sym-872050"></a>

## SDMXPixelMappingDesignerView::GetComponentGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 158 · prototype

```
bool SDMXPixelMappingDesignerView::GetComponentGeometry(UDMXPixelMappingBaseComponent * InBaseComponent,FGeometry & OutGeometry)
```

[Разбор связанной реализации](symbols-0872.md#sym-872000)

Комментарий исходника

```
Gets the Geometry of the component, returns true if successful
```

<a id="sym-872051"></a>

## SDMXPixelMappingDesignerView::GetGraphSpaceCursorPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 161 · prototype

```
bool SDMXPixelMappingDesignerView::GetGraphSpaceCursorPosition(FVector2D & OutGraphSpaceCursorPosition) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872002)

Комментарий исходника

```
Returns the cursor position in graph space
```

<a id="sym-872052"></a>

## SDMXPixelMappingDesignerView::GetDesignerGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 163 · prototype

```
FGeometry SDMXPixelMappingDesignerView::GetDesignerGeometry() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872003)

<a id="sym-872053"></a>

## SDMXPixelMappingDesignerView::MakeGeometryWindowLocal

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 165 · prototype

```
FGeometry SDMXPixelMappingDesignerView::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872004)

<a id="sym-872054"></a>

## SDMXPixelMappingDesignerView::HandleDragEnterFromDetailsOrPalette

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDesignerView.h, строка 168 · prototype

```
void SDMXPixelMappingDesignerView::HandleDragEnterFromDetailsOrPalette(const TSharedPtr<FDMXPixelMappingDragDropOp> & DragDropOp)
```

[Разбор связанной реализации](symbols-0873.md#sym-872005)

Комментарий исходника

```
Updates the drag drop op to use the patches selected in the Palette
```

<a id="sym-872055"></a>

## SDMXPixelMappingDetailsView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDetailsView.cpp, строка 27 · function

```
void SDMXPixelMappingDetailsView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 27–57

```
29 Записывает в WeakToolkit значение InToolkit
32 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
34 Объявляет — FDetailsViewArgs DetailsViewArgs;
35 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
36 Записывает в DetailsViewArgs.bHideSelectionTip значение true
37 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
39 Записывает в DetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
41 Вызывает RegisterCustomizations()
43 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView.ToSharedRef() ] ]
54 Вызывает InToolkit->GetOnSelectedComponentsChangedDelegate().AddSP(this, &SDMXPixelMappingDetailsView::OnSelectedComponentsChanged)
56 Вызывает OnSelectedComponentsChanged()
```

<a id="sym-872056"></a>

## SDMXPixelMappingDetailsView::OnSelectedComponentsChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDetailsView.cpp, строка 59 · function

```
void SDMXPixelMappingDetailsView::OnSelectedComponentsChanged()
```

AST · строки 59–99

```
62 Вызывает SelectedObjects.Empty()
63 Вызывает DetailsView->SetObjects(SelectedObjects)
65 Объявляет — TSharedPtr<FDMXPixelMappingToolkit> ToolkitPtr = WeakToolkit.Pin();
66 Вызывает check(ToolkitPtr.IsValid())
69 Объявляет — TSet<FDMXPixelMappingComponentReference> SelectedComponents = ToolkitPtr->GetSelectedComponents();
70 Если (!SelectedComponents.IsEmpty())
72   Перебор — for (const FDMXPixelMappingComponentReference& ComponentRef : SelectedComponents)
74     Если (UDMXPixelMappingBaseComponent* Component = ComponentRef.GetComponent())
76       Вызывает SelectedObjects.Add(ComponentRef.GetComponent())
82 Объявляет — const bool bForceRefresh = false;
84 Объявляет — bool bHideFilterArea = false;
85 Перебор — for (const TWeakObjectPtr<UObject> Object : SelectedObjects)
87   Если (UObject* Obj = Object.Get())
89     Если (Cast<UDMXPixelMappingRootComponent>(Obj))
91       Записывает в bHideFilterArea значение true
92       Выходит из ближайшего цикла или switch — break;
97 Вызывает DetailsView->HideFilterArea(bHideFilterArea)
98 Вызывает DetailsView->SetObjects(SelectedObjects, bForceRefresh)
```

<a id="sym-872057"></a>

## SDMXPixelMappingDetailsView::RegisterCustomizations

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDetailsView.cpp, строка 101 · function

```
void SDMXPixelMappingDetailsView::RegisterCustomizations()
```

AST · строки 101–120

```
103 Объявляет — FOnGetDetailCustomizationInstance RendererCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXPixelMappingDetailCustomization_Renderer::MakeInstance, WeakToolkit);
104 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UDMXPixelMappingRendererComponent::StaticClass(), RendererCustomizationInstance)
106 Объявляет — FOnGetDetailCustomizationInstance FixtureGroupCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXPixelMappingDetailCustomization_FixtureGroup::MakeInstance, WeakToolkit);
107 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UDMXPixelMappingFixtureGroupComponent::StaticClass(), FixtureGroupCustomizationInstance)
109 Объявляет — FOnGetDetailCustomizationInstance OutputDMXCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXPixelMappingDetailCustomization_OutputDMX::MakeInstance, WeakToolkit);
110 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UDMXPixelMappingOutputDMXComponent::StaticClass(), OutputDMXCustomizationInstance)
112 Объявляет — FOnGetDetailCustomizationInstance FixtureGroupItemCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXPixelMappingDetailCustomization_FixtureGroupItem::MakeInstance, WeakToolkit);
113 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UDMXPixelMappingFixtureGroupItemComponent::StaticClass(), FixtureGroupItemCustomizationInstance)
115 Объявляет — FOnGetDetailCustomizationInstance MatrixCustomizationInstance = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXPixelMappingDetailCustomization_Matrix::MakeInstance, WeakToolkit);
116 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UDMXPixelMappingMatrixComponent::StaticClass(), MatrixCustomizationInstance)
118 Объявляет — FOnGetDetailCustomizationInstance ColorSpaceCustomizationInstance_RGBCMY = FOnGetDetailCustomizationInstance::CreateStatic(&FDMXPixelMappingColorSpaceDetails_RGBCMY::MakeInstance);
119 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UDMXPixelMappingColorSpace_RGBCMY::StaticClass(), ColorSpaceCustomizationInstance_RGBCMY)
```

<a id="sym-872058"></a>

## SDMXPixelMappingDetailsView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDetailsView.h, строка 17 · function

```
SDMXPixelMappingDetailsView::SLATE_BEGIN_ARGS(SDMXPixelMappingDetailsView)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-872059"></a>

## SDMXPixelMappingDetailsView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDetailsView.h, строка 26 · prototype

```
void SDMXPixelMappingDetailsView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0873.md#sym-872055)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
```

<a id="sym-872060"></a>

## SDMXPixelMappingDetailsView::OnSelectedComponentsChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDetailsView.h, строка 29 · prototype

```
void SDMXPixelMappingDetailsView::OnSelectedComponentsChanged()
```

[Разбор связанной реализации](symbols-0873.md#sym-872056)

<a id="sym-872061"></a>

## SDMXPixelMappingDetailsView::RegisterCustomizations

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingDetailsView.h, строка 32 · prototype

```
void SDMXPixelMappingDetailsView::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0873.md#sym-872057)

Комментарий исходника

```
Registers the designer specific customizations
```

<a id="sym-872062"></a>

## UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private::FBaseComponentTextFactory::FBaseComponentTextFactory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 46 · function

```
UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private::FBaseComponentTextFactory::FBaseComponentTextFactory()
```

AST · строки 46–48

```
47 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
48 Пустое тело функции.
```

<a id="sym-872063"></a>

## UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private::FBaseComponentTextFactory::CanCreateClass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 51 · function

```
bool UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private::FBaseComponentTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 51–54

```
53 Возвращает InObjectClass->IsChildOf<UDMXPixelMappingBaseComponent>()
```

<a id="sym-872064"></a>

## UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private::FBaseComponentTextFactory::ProcessConstructedObject

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 56 · function

```
void UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private::FBaseComponentTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 56–65

```
58 Вызывает check(NewObject)
60 Если (NewObject->IsA<UDMXPixelMappingBaseComponent>())
62   Объявляет — UDMXPixelMappingBaseComponent* DMXPixelMappingBaseComponent = Cast<UDMXPixelMappingBaseComponent>(NewObject);
63   Вызывает DMXPixelMappingBaseComponents.Add(DMXPixelMappingBaseComponent)
```

<a id="sym-872065"></a>

## UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private::AdoptItemExpansionFromTree

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 72 · function

```
void UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private::AdoptItemExpansionFromTree(const TSharedRef<STreeView<TSharedPtr<FDMXPixelMappingHierarchyItem>>> & TreeView,const TSharedPtr<FDMXPixelMappingHierarchyItem> & Parent)
```

AST · строки 72–80

```
74 Вызывает TreeView->SetItemExpansion(Parent, Parent->IsExpanded())
75 Перебор — for (const TSharedPtr<FDMXPixelMappingHierarchyItem>& Child : Parent->GetChildren())
77   Вызывает TreeView->SetItemExpansion(Child, Child->IsExpanded())
78   Вызывает AdoptItemExpansionFromTree(TreeView, Child)
```

<a id="sym-872066"></a>

## SDMXPixelMappingHierarchyView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 88 · function

```
void SDMXPixelMappingHierarchyView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 88–118

```
90 Записывает в WeakToolkit значение InToolkit
92 Записывает в CommandList значение MakeShareable(new FUICommandList)
94 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SDMXPixelMappingHierarchyView::RenameSelectedComponent), FCanExecuteAction::CreateSP(this, &SDMXPixelMappingHierarchyView::CanRenameSelectedComponent) )
100 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SDMXPixelMappingHierarchyView::DeleteSelectedComponents) )
105 Операция — using TextFilterType = TTextFilter<TSharedPtr<FDMXPixelMappingHierarchyItem>>;
106 Записывает в SearchFilter значение MakeShared<TextFilterType>(TextFilterType::FItemToStringArray::CreateSP(this, &SDMXPixelMappingHierarchyView::GetWidgetFilterStrings))
108 Записывает в FilterHandler значение MakeShared<TreeFilterHandler<TSharedPtr<FDMXPixelMappingHierarchyItem>>>()
109 Вызывает FilterHandler->SetFilter(SearchFilter.Get())
110 Вызывает FilterHandler->SetRootItems(&AllRootItems, &FilteredRootItems)
111 Вызывает FilterHandler->SetGetChildrenDelegate(TreeFilterHandler<TSharedPtr<FDMXPixelMappingHierarchyItem>>::FOnGetChildren::CreateSP(this, &SDMXPixelMappingHierarchyView::OnGetChildItems))
113 Вызывает InToolkit->GetOnSelectedComponentsChangedDelegate().AddSP(this, &SDMXPixelMappingHierarchyView::OnEditorSelectionChanged)
114 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentAdded().AddSP(this, &SDMXPixelMappingHierarchyView::OnComponentAddedOrRemoved)
115 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentRemoved().AddSP(this, &SDMXPixelMappingHierarchyView::OnComponentAddedOrRemoved)
117 Вызывает BuildChildSlotAndRefresh()
```

<a id="sym-872067"></a>

## SDMXPixelMappingHierarchyView::RequestRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 120 · function

```
void SDMXPixelMappingHierarchyView::RequestRefresh()
```

AST · строки 120–126

```
122 Если (!RequestRefreshTimerHandle.IsValid())
124   Записывает в RequestRefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXPixelMappingHierarchyView::ForceRefresh))
```

<a id="sym-872068"></a>

## SDMXPixelMappingHierarchyView::ForceRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 128 · function

```
void SDMXPixelMappingHierarchyView::ForceRefresh()
```

AST · строки 128–150

```
130 Если (!ensureMsgf(HierarchyTreeView.IsValid(), TEXT("Cannot refresh the hierarchy tree view before BuildChildSlotAndRefresh() was called.")))
132   Завершает вызов без значения
135 Вызывает RequestRefreshTimerHandle.Invalidate()
138 Вызывает AllRootItems.Reset()
139 Вызывает AllRootItems.Add(FDMXPixelMappingHierarchyItem::CreateNew(WeakToolkit.Pin()))
142 Объявляет — using namespace UE::DMX::PixelMappingEditor::SDMXPixelMappingHierarchyView::Private;
143 Перебор — for (const TSharedPtr<FDMXPixelMappingHierarchyItem>& RootItem : AllRootItems)
145   Вызывает AdoptItemExpansionFromTree(HierarchyTreeView.ToSharedRef(), RootItem)
148 Вызывает FilterHandler->RefreshAndFilterTree()
149 Вызывает AdoptSelectionFromToolkit()
```

<a id="sym-872069"></a>

## SDMXPixelMappingHierarchyView::BuildChildSlotAndRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 152 · function

```
void SDMXPixelMappingHierarchyView::BuildChildSlotAndRefresh()
```

AST · строки 152–212

```
154 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .HasDownArrow(true) .OnGetMenuContent(this, &SDMXPixelMappingHierarchyView::GenerateHeaderRowFilterMenu) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SDMXPixelMappingHierarchyView::SetFilterText) ] ] + SVerticalBox::Slot() .FillHeight(1.f) .Padding(4.f) [ SAssignNew(HierarchyTreeView, STreeView<TSharedPtr<FDMXPixelMappingHierarchyItem>>) .SelectionMode(ESelectionMode::Multi) .HeaderRow(GenerateHeaderRow()) .OnGetChildren(FilterHandler.ToSharedRef(), &TreeFilterHandler<TSharedPtr<FDMXPixelMappingHierarchyItem>>::OnGetFilteredChildren) .OnGenerateRow(this, &SDMXPixelMappingHierarchyView::OnGenerateRow) .OnSelectionChanged(this, &SDMXPixelMappingHierarchyView::OnHierarchySelectionChanged) .OnExpansionChanged(this, &SDMXPixelMappingHierarchyView::OnHierarchyExpansionChanged) .OnContextMenuOpening(this, &SDMXPixelMappingHierarchyView::OnContextMenuOpening) .TreeItemsSource(&FilteredRootItems) .OnItemToString_Debug_Lambda([this](TSharedPtr<FDMXPixelMappingHierarchyItem> Item) { return Item->GetComponentNameText().ToString(); }) ] ]
209 Вызывает FilterHandler->SetTreeView(HierarchyTreeView.Get())
211 Вызывает ForceRefresh()
```

<a id="sym-872070"></a>

## SDMXPixelMappingHierarchyView::BuildChildSlotAndRefresh::__anonfb0971fa0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 203 · function

```
SDMXPixelMappingHierarchyView::BuildChildSlotAndRefresh::__anonfb0971fa0102(TSharedPtr<FDMXPixelMappingHierarchyItem> Item)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [this]
204 Возвращает Item->GetComponentNameText().ToString()
```

<a id="sym-872071"></a>

## SDMXPixelMappingHierarchyView::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 214 · function

```
TSharedRef<SHeaderRow> SDMXPixelMappingHierarchyView::GenerateHeaderRow()
```

AST · строки 214–285

```
216 Объявляет — const TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow);
217 Объявляет — const FDMXPixelMappingHierarchySettings& HierarchySettings = GetDefault<UDMXPixelMappingEditorSettings>()->HierarchySettings;
219 Если (HierarchySettings.bShowEditorColorColumn)
221   Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FColumnIds::EditorColor) .DefaultLabel(FText()) .FixedWidth(16.f) .VAlignHeader(VAlign_Center) )
230 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FColumnIds::ComponentName) .SortMode(this, &SDMXPixelMappingHierarchyView::GetColumnSortMode, FColumnIds::ComponentName) .OnSort(this, &SDMXPixelMappingHierarchyView::SetSortAndRefresh) .FillWidth(0.68f) .HeaderContentPadding(FMargin(6.f)) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("FixturePatchNameColumnLabel", "Name")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
246 Если (HierarchySettings.bShowFixtureIDColumn)
248   Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FColumnIds::FixtureID) .SortMode(this, &SDMXPixelMappingHierarchyView::GetColumnSortMode, FColumnIds::FixtureID) .OnSort(this, &SDMXPixelMappingHierarchyView::SetSortAndRefresh) .FillWidth(0.16f) .HeaderContentPadding(FMargin(6.f)) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("FixtureIDColumnLabel", "FID")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
265 Если (HierarchySettings.bShowPatchColumn)
267   Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FColumnIds::Patch) .SortMode(this, &SDMXPixelMappingHierarchyView::GetColumnSortMode, FColumnIds::Patch) .OnSort(this, &SDMXPixelMappingHierarchyView::SetSortAndRefresh) .FillWidth(0.16f) .HeaderContentPadding(FMargin(6.f)) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("PatchColumnLabel", "Patch")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
284 Возвращает HeaderRow
```

<a id="sym-872072"></a>

## SDMXPixelMappingHierarchyView::GenerateHeaderRowFilterMenu

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 287 · function

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyView::GenerateHeaderRowFilterMenu()
```

AST · строки 287–331

```
289 Объявляет — constexpr bool bShouldCloseMenuAfterSelection = false;
290 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseMenuAfterSelection, nullptr);
292 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FilterSection", "Columns"))
294 Объявляет — auto AddMenuEntryLambda = [this, &MenuBuilder](const FText& Label, const FText& ToolTip, const FName& ColumnID) { MenuBuilder.AddMenuEntry( Label, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDMXPixelMappingHierarchyView::ToggleColumnVisility, ColumnID), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXPixelMappingHierarchyView::IsColumVisible, ColumnID) ), NAME_None, EUserInterfaceActionType::ToggleButton ); };
310 Вызывает AddMenuEntryLambda( LOCTEXT("FixturePatchNameColumn_Label", "Show Editor Color"), FText::GetEmpty(), FColumnIds::EditorColor )
316 Вызывает AddMenuEntryLambda( LOCTEXT("FixturePatchTypeColumn_Label", "Show Fixture ID"), FText::GetEmpty(), FColumnIds::FixtureID )
322 Вызывает AddMenuEntryLambda( LOCTEXT("FixturePatchModeColumn_Label", "Show Patch"), FText::GetEmpty(), FColumnIds::Patch )
328 Вызывает MenuBuilder.EndSection()
330 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-872073"></a>

## SDMXPixelMappingHierarchyView::GenerateHeaderRowFilterMenu::__anonfb0971fa0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 295 · function

```
SDMXPixelMappingHierarchyView::GenerateHeaderRowFilterMenu::__anonfb0971fa0202(const FText& Label, const FText& ToolTip, const FName& ColumnID)
```

Лямбда AST · строки 295–308

```
294 Захват лямбды — [this, &MenuBuilder]
296 Вызывает MenuBuilder.AddMenuEntry( Label, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDMXPixelMappingHierarchyView::ToggleColumnVisility, ColumnID), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXPixelMappingHierarchyView::IsColumVisible, ColumnID) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-872074"></a>

## SDMXPixelMappingHierarchyView::OnKeyDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 333 · function

```
FReply SDMXPixelMappingHierarchyView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 333–341

```
335 Если (CommandList->ProcessCommandBindings(InKeyEvent))
337   Возвращает FReply::Handled()
340 Возвращает FReply::Unhandled()
```

<a id="sym-872075"></a>

## SDMXPixelMappingHierarchyView::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 343 · function

```
void SDMXPixelMappingHierarchyView::PostUndo(bool bSuccess)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает RequestRefresh()
```

<a id="sym-872076"></a>

## SDMXPixelMappingHierarchyView::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 348 · function

```
void SDMXPixelMappingHierarchyView::PostRedo(bool bSuccess)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает RequestRefresh()
```

<a id="sym-872077"></a>

## SDMXPixelMappingHierarchyView::OnGetChildItems

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 353 · function

```
void SDMXPixelMappingHierarchyView::OnGetChildItems(TSharedPtr<FDMXPixelMappingHierarchyItem> InParent,TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> & OutChildren)
```

AST · строки 353–383

```
356 Если (InParent.IsValid() && InParent->GetComponent() && InParent->GetComponent()->GetClass() == UDMXPixelMappingFixtureGroupComponent::StaticClass())
360   Объявляет — const FDMXPixelMappingHierarchySettings& HierarchySettings = GetDefault<UDMXPixelMappingEditorSettings>()->HierarchySettings;
361   Если (HierarchySettings.SortByColumnId == FColumnIds::ComponentName)
363     Вызывает InParent->StableSortChildren([](const TSharedPtr<FDMXPixelMappingHierarchyItem>& Item) { return Item->GetComponentNameText().ToString(); })
368   Иначе
368     Если (HierarchySettings.SortByColumnId == FColumnIds::Patch)
370       Вызывает InParent->StableSortChildren([](const TSharedPtr<FDMXPixelMappingHierarchyItem>& Item) { return Item->GetAbsoluteChannel(); })
376   Если (!HierarchySettings.bSortAscending)
378     Вызывает InParent->ReverseChildren()
382 Записывает в OutChildren значение InParent->GetChildren()
```

<a id="sym-872078"></a>

## SDMXPixelMappingHierarchyView::OnGetChildItems::__anonfb0971fa0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 364 · function

```
SDMXPixelMappingHierarchyView::OnGetChildItems::__anonfb0971fa0302(const TSharedPtr<FDMXPixelMappingHierarchyItem>& Item)
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — []
365 Возвращает Item->GetComponentNameText().ToString()
```

<a id="sym-872079"></a>

## SDMXPixelMappingHierarchyView::OnGetChildItems::__anonfb0971fa0402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 371 · function

```
SDMXPixelMappingHierarchyView::OnGetChildItems::__anonfb0971fa0402(const TSharedPtr<FDMXPixelMappingHierarchyItem>& Item)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — []
372 Возвращает Item->GetAbsoluteChannel()
```

<a id="sym-872080"></a>

## SDMXPixelMappingHierarchyView::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 385 · function

```
TSharedRef<ITableRow> SDMXPixelMappingHierarchyView::OnGenerateRow(TSharedPtr<FDMXPixelMappingHierarchyItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 385–388

```
387 Возвращает SNew(SDMXPixelMappingHierarchyRow, OwnerTable, WeakToolkit, Item.ToSharedRef())
```

<a id="sym-872081"></a>

## SDMXPixelMappingHierarchyView::OnContextMenuOpening

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 390 · function

```
TSharedPtr<SWidget> SDMXPixelMappingHierarchyView::OnContextMenuOpening()
```

AST · строки 390–407

```
392 Если (!WeakToolkit.IsValid())
394   Возвращает SNullWidget::NullWidget
397 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
399 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("Edit", "Edit"))
401 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
402 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
404 Вызывает MenuBuilder.EndSection()
406 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-872082"></a>

## SDMXPixelMappingHierarchyView::OnHierarchySelectionChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 409 · function

```
void SDMXPixelMappingHierarchyView::OnHierarchySelectionChanged(TSharedPtr<FDMXPixelMappingHierarchyItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 409–429

```
411 Если (SelectInfo == ESelectInfo::Direct)
413   Завершает вызов без значения
416 Объявляет — const TGuardValue<bool> GuardIsUpdatingSelection(bIsUpdatingSelection, true);
418 Если (TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin())
420   Объявляет — TSet<FDMXPixelMappingComponentReference> ComponentsToSelect;
421   Объявляет — const TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> SelectedItems = HierarchyTreeView->GetSelectedItems();
422   Перебор — for (const TSharedPtr<FDMXPixelMappingHierarchyItem>& Item : SelectedItems)
424     Вызывает ComponentsToSelect.Add(FDMXPixelMappingComponentReference(Toolkit, Item->GetComponent()))
427   Вызывает Toolkit->SelectComponents(ComponentsToSelect)
```

<a id="sym-872083"></a>

## SDMXPixelMappingHierarchyView::OnHierarchyExpansionChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 431 · function

```
void SDMXPixelMappingHierarchyView::OnHierarchyExpansionChanged(TSharedPtr<FDMXPixelMappingHierarchyItem> Item,bool bExpanded)
```

Передаёт управление Item->SetIsExpanded с аргументами bExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает Item->SetIsExpanded(bExpanded)
```

<a id="sym-872084"></a>

## SDMXPixelMappingHierarchyView::ToggleColumnVisility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 436 · function

```
void SDMXPixelMappingHierarchyView::ToggleColumnVisility(FName ColumnId)
```

AST · строки 436–455

```
438 Объявляет — UDMXPixelMappingEditorSettings* EditorSettings = GetMutableDefault<UDMXPixelMappingEditorSettings>();
439 Если (ColumnId == FColumnIds::EditorColor)
441   Записывает в EditorSettings->HierarchySettings.bShowEditorColorColumn значение !EditorSettings->HierarchySettings.bShowEditorColorColumn
443 Иначе
443   Если (ColumnId == FColumnIds::FixtureID)
445     Записывает в EditorSettings->HierarchySettings.bShowFixtureIDColumn значение !EditorSettings->HierarchySettings.bShowFixtureIDColumn
447   Иначе
447     Если (ColumnId == FColumnIds::Patch)
449       Записывает в EditorSettings->HierarchySettings.bShowPatchColumn значение !EditorSettings->HierarchySettings.bShowPatchColumn
451 Вызывает EditorSettings->SaveConfig()
454 Вызывает BuildChildSlotAndRefresh()
```

<a id="sym-872085"></a>

## SDMXPixelMappingHierarchyView::IsColumVisible

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 457 · function

```
bool SDMXPixelMappingHierarchyView::IsColumVisible(FName ColumnId) const
```

AST · строки 457–474

```
459 Объявляет — UDMXPixelMappingEditorSettings* EditorSettings = GetMutableDefault<UDMXPixelMappingEditorSettings>();
460 Если (ColumnId == FColumnIds::EditorColor)
462   Возвращает EditorSettings->HierarchySettings.bShowEditorColorColumn
464 Иначе
464   Если (ColumnId == FColumnIds::FixtureID)
466     Возвращает EditorSettings->HierarchySettings.bShowFixtureIDColumn
468   Иначе
468     Если (ColumnId == FColumnIds::Patch)
470       Возвращает EditorSettings->HierarchySettings.bShowPatchColumn
473 Возвращает false
```

<a id="sym-872086"></a>

## SDMXPixelMappingHierarchyView::GetColumnSortMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 476 · function

```
EColumnSortMode::Type SDMXPixelMappingHierarchyView::GetColumnSortMode(FName ColumnId) const
```

AST · строки 476–485

```
478 Объявляет — const FDMXPixelMappingHierarchySettings& HierarchySettings = GetDefault<UDMXPixelMappingEditorSettings>()->HierarchySettings;
479 Если (HierarchySettings.SortByColumnId != ColumnId)
481   Возвращает EColumnSortMode::None
484 Возвращает HierarchySettings.bSortAscending ? EColumnSortMode::Ascending : EColumnSortMode::Descending
```

<a id="sym-872087"></a>

## SDMXPixelMappingHierarchyView::SetSortAndRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 487 · function

```
void SDMXPixelMappingHierarchyView::SetSortAndRefresh(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 487–496

```
489 Объявляет — UDMXPixelMappingEditorSettings* EditorSettings = GetMutableDefault<UDMXPixelMappingEditorSettings>();
491 Записывает в EditorSettings->HierarchySettings.bSortAscending значение InSortMode == EColumnSortMode::Ascending
492 Записывает в EditorSettings->HierarchySettings.SortByColumnId значение ColumnId
493 Вызывает EditorSettings->SaveConfig()
495 Вызывает RequestRefresh()
```

<a id="sym-872088"></a>

## SDMXPixelMappingHierarchyView::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 498 · function

```
void SDMXPixelMappingHierarchyView::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает RequestRefresh()
```

<a id="sym-872089"></a>

## SDMXPixelMappingHierarchyView::OnEditorSelectionChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 503 · function

```
void SDMXPixelMappingHierarchyView::OnEditorSelectionChanged()
```

AST · строки 503–509

```
505 Если (!bIsUpdatingSelection)
507   Вызывает AdoptSelectionFromToolkit()
```

<a id="sym-872090"></a>

## SDMXPixelMappingHierarchyView::AdoptSelectionFromToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 511 · function

```
void SDMXPixelMappingHierarchyView::AdoptSelectionFromToolkit()
```

AST · строки 511–534

```
513 Если (bIsUpdatingSelection || !HierarchyTreeView.IsValid())
515   Завершает вызов без значения
518 Объявляет — const TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> OldSelection = HierarchyTreeView->GetSelectedItems();
519 Перебор — for (const TSharedPtr<FDMXPixelMappingHierarchyItem>& RootItem : AllRootItems)
521   Вызывает RecursiveAdoptSelectionFromToolkit(RootItem.ToSharedRef())
524 Объявляет — const TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> NewSelection = HierarchyTreeView->GetSelectedItems();
525 Объявляет — const bool bOldSelectionContainsNewSelection = Algo::FindByPredicate(NewSelection, [&OldSelection](const TSharedPtr<FDMXPixelMappingHierarchyItem>& SelectedItem) { return OldSelection.Contains(SelectedItem); }) != nullptr;
530 Если (!bOldSelectionContainsNewSelection && !NewSelection.IsEmpty())
532   Вызывает HierarchyTreeView->RequestScrollIntoView(NewSelection[0])
```

<a id="sym-872091"></a>

## SDMXPixelMappingHierarchyView::AdoptSelectionFromToolkit::__anonfb0971fa0502

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 526 · function

```
SDMXPixelMappingHierarchyView::AdoptSelectionFromToolkit::__anonfb0971fa0502(const TSharedPtr<FDMXPixelMappingHierarchyItem>& SelectedItem)
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — [&OldSelection]
527 Возвращает OldSelection.Contains(SelectedItem)
```

<a id="sym-872092"></a>

## SDMXPixelMappingHierarchyView::RecursiveAdoptSelectionFromToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 536 · function

```
void SDMXPixelMappingHierarchyView::RecursiveAdoptSelectionFromToolkit(const TSharedRef<FDMXPixelMappingHierarchyItem> & Item)
```

AST · строки 536–555

```
538 Если (!WeakToolkit.IsValid() || !HierarchyTreeView.IsValid())
540   Завершает вызов без значения
543 Перебор — for (const TSharedPtr<FDMXPixelMappingHierarchyItem>& Child : Item->GetChildren())
545   Вызывает RecursiveAdoptSelectionFromToolkit(Child.ToSharedRef())
548 Объявляет — const bool bSelected = Algo::FindByPredicate(WeakToolkit.Pin()->GetSelectedComponents(), [Item](const FDMXPixelMappingComponentReference& ComponentReference) { return ComponentReference.GetComponent() && ComponentReference.GetComponent() == Item->GetComponent(); }) != nullptr;
554 Вызывает HierarchyTreeView->SetItemSelection(Item, bSelected)
```

<a id="sym-872093"></a>

## SDMXPixelMappingHierarchyView::RecursiveAdoptSelectionFromToolkit::__anonfb0971fa0602

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 550 · function

```
SDMXPixelMappingHierarchyView::RecursiveAdoptSelectionFromToolkit::__anonfb0971fa0602(const FDMXPixelMappingComponentReference& ComponentReference)
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [Item]
551 Возвращает ComponentReference.GetComponent() && ComponentReference.GetComponent() == Item->GetComponent()
```

<a id="sym-872094"></a>

## SDMXPixelMappingHierarchyView::CanRenameSelectedComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 557 · function

```
bool SDMXPixelMappingHierarchyView::CanRenameSelectedComponent() const
```

AST · строки 557–560

```
559 Возвращает HierarchyTreeView.IsValid() ? HierarchyTreeView->GetSelectedItems().Num() == 1 : false
```

<a id="sym-872095"></a>

## SDMXPixelMappingHierarchyView::RenameSelectedComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 562 · function

```
void SDMXPixelMappingHierarchyView::RenameSelectedComponent()
```

AST · строки 562–577

```
564 Объявляет — const TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> SelectedItems = HierarchyTreeView.IsValid() ? HierarchyTreeView->GetSelectedItems() : TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>>();
565 Если (!ensureMsgf(SelectedItems.Num() == 1, TEXT("Cannot rename selected components. Please call CanRenameSelectedComponent() before calling RenameSelectedComponent().")))
567   Завершает вызов без значения
570 Объявляет — const TSharedPtr<ITableRow> TableRow = HierarchyTreeView->WidgetFromItem(SelectedItems[0]);
571 Если (!ensureMsgf(TableRow.IsValid(), TEXT("Cannot find widget for item. Cannot rename component")))
573   Завершает вызов без значения
576 Вызывает StaticCastSharedPtr<SDMXPixelMappingHierarchyRow>(TableRow)->EnterRenameMode()
```

<a id="sym-872096"></a>

## SDMXPixelMappingHierarchyView::DeleteSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 579 · function

```
void SDMXPixelMappingHierarchyView::DeleteSelectedComponents()
```

AST · строки 579–588

```
581 Если (TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin())
583   Объявляет — const int32 NumSelectedComponents = Toolkit->GetSelectedComponents().Num();
584   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("DMXPixelMapping.RemoveComponents", "Remove {0}|plural(one=Component, other=Components)"), NumSelectedComponents));
586   Вызывает Toolkit->DeleteSelectedComponents()
```

<a id="sym-872097"></a>

## SDMXPixelMappingHierarchyView::SetFilterText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 590 · function

```
void SDMXPixelMappingHierarchyView::SetFilterText(const FText & Text)
```

AST · строки 590–595

```
592 Вызывает FilterHandler->SetIsEnabled(!Text.IsEmpty())
593 Вызывает SearchFilter->SetRawFilterText(Text)
594 Вызывает FilterHandler->RefreshAndFilterTree()
```

<a id="sym-872098"></a>

## SDMXPixelMappingHierarchyView::GetWidgetFilterStrings

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.cpp, строка 597 · function

```
void SDMXPixelMappingHierarchyView::GetWidgetFilterStrings(TSharedPtr<FDMXPixelMappingHierarchyItem> InModel,TArray<FString> & OutStrings) const
```

AST · строки 597–602

```
599 Вызывает OutStrings.Add(InModel->GetComponentNameText().ToString())
600 Вызывает OutStrings.Add(InModel->GetFixtureIDText().ToString())
601 Вызывает OutStrings.Add(InModel->GetPatchText().ToString())
```

<a id="sym-872099"></a>

## SDMXPixelMappingHierarchyView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 31 · function

```
SDMXPixelMappingHierarchyView::SLATE_BEGIN_ARGS(SDMXPixelMappingHierarchyView)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-872100"></a>

## SDMXPixelMappingHierarchyView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 48 · prototype

```
void SDMXPixelMappingHierarchyView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0873.md#sym-872066)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
```

<a id="sym-872101"></a>

## SDMXPixelMappingHierarchyView::RequestRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 51 · prototype

```
void SDMXPixelMappingHierarchyView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0873.md#sym-872067)

Комментарий исходника

```
Refreshes the widget on the next tick
```

<a id="sym-872102"></a>

## SDMXPixelMappingHierarchyView::ForceRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 55 · prototype

```
void SDMXPixelMappingHierarchyView::ForceRefresh()
```

[Разбор связанной реализации](symbols-0873.md#sym-872068)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-872103"></a>

## SDMXPixelMappingHierarchyView::BuildChildSlotAndRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 58 · prototype

```
void SDMXPixelMappingHierarchyView::BuildChildSlotAndRefresh()
```

[Разбор связанной реализации](symbols-0873.md#sym-872069)

Комментарий исходника

```
Builds the child slot anew and refreshes the widget
```

<a id="sym-872104"></a>

## SDMXPixelMappingHierarchyView::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 61 · prototype

```
TSharedRef<SHeaderRow> SDMXPixelMappingHierarchyView::GenerateHeaderRow()
```

[Разбор связанной реализации](symbols-0873.md#sym-872071)

Комментарий исходника

```
Generates the header row for the tree view
```

<a id="sym-872105"></a>

## SDMXPixelMappingHierarchyView::GenerateHeaderRowFilterMenu

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 64 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyView::GenerateHeaderRowFilterMenu()
```

[Разбор связанной реализации](symbols-0873.md#sym-872072)

Комментарий исходника

```
Generates the header row filter menu
```

<a id="sym-872106"></a>

## SDMXPixelMappingHierarchyView::OnKeyDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 67 · prototype

```
FReply SDMXPixelMappingHierarchyView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872074)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-872107"></a>

## SDMXPixelMappingHierarchyView::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 71 · prototype

```
void SDMXPixelMappingHierarchyView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0873.md#sym-872075)

Комментарий исходника

```
~ Begin FEditorUndoClient interface
```

<a id="sym-872108"></a>

## SDMXPixelMappingHierarchyView::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 72 · prototype

```
void SDMXPixelMappingHierarchyView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0873.md#sym-872076)

<a id="sym-872109"></a>

## SDMXPixelMappingHierarchyView::OnGetChildItems

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 76 · prototype

```
void SDMXPixelMappingHierarchyView::OnGetChildItems(TSharedPtr<FDMXPixelMappingHierarchyItem> InParent,TArray<TSharedPtr<FDMXPixelMappingHierarchyItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0873.md#sym-872077)

Комментарий исходника

```
Called to get child items
```

<a id="sym-872110"></a>

## SDMXPixelMappingHierarchyView::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 79 · prototype

```
TSharedRef<ITableRow> SDMXPixelMappingHierarchyView::OnGenerateRow(TSharedPtr<FDMXPixelMappingHierarchyItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0873.md#sym-872080)

Комментарий исходника

```
Called when a row is generated
```

<a id="sym-872111"></a>

## SDMXPixelMappingHierarchyView::OnContextMenuOpening

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 82 · prototype

```
TSharedPtr<SWidget> SDMXPixelMappingHierarchyView::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0873.md#sym-872081)

Комментарий исходника

```
Called when the context menu is opening
```

<a id="sym-872112"></a>

## SDMXPixelMappingHierarchyView::OnHierarchySelectionChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 85 · prototype

```
void SDMXPixelMappingHierarchyView::OnHierarchySelectionChanged(TSharedPtr<FDMXPixelMappingHierarchyItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0873.md#sym-872082)

Комментарий исходника

```
Called when selection changed in the hierarchy
```

<a id="sym-872113"></a>

## SDMXPixelMappingHierarchyView::OnHierarchyExpansionChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 88 · prototype

```
void SDMXPixelMappingHierarchyView::OnHierarchyExpansionChanged(TSharedPtr<FDMXPixelMappingHierarchyItem> Item,bool bExpanded)
```

[Разбор связанной реализации](symbols-0873.md#sym-872083)

Комментарий исходника

```
Called when selection changed in the hierarchy
```

<a id="sym-872114"></a>

## SDMXPixelMappingHierarchyView::ToggleColumnVisility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 91 · prototype

```
void SDMXPixelMappingHierarchyView::ToggleColumnVisility(FName ColumnId)
```

[Разбор связанной реализации](symbols-0873.md#sym-872084)

Комментарий исходника

```
Toggles the visibility of a column
```

<a id="sym-872115"></a>

## SDMXPixelMappingHierarchyView::IsColumVisible

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 94 · prototype

```
bool SDMXPixelMappingHierarchyView::IsColumVisible(FName ColumnId) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872085)

Комментарий исходника

```
Returns true if the specified column is currently visible
```

<a id="sym-872116"></a>

## SDMXPixelMappingHierarchyView::GetColumnSortMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 97 · prototype

```
EColumnSortMode::Type SDMXPixelMappingHierarchyView::GetColumnSortMode(FName ColumnId) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872086)

Комментарий исходника

```
Gets the sort mode for the given column ID
```

<a id="sym-872117"></a>

## SDMXPixelMappingHierarchyView::SetSortAndRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 100 · prototype

```
void SDMXPixelMappingHierarchyView::SetSortAndRefresh(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0873.md#sym-872087)

Комментарий исходника

```
Set the current sorting state of the hierarchy tree view and refreshes the tree, applying the new sorting
```

<a id="sym-872118"></a>

## SDMXPixelMappingHierarchyView::OnComponentAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 103 · prototype

```
void SDMXPixelMappingHierarchyView::OnComponentAddedOrRemoved(UDMXPixelMapping * PixelMapping,UDMXPixelMappingBaseComponent * Component)
```

[Разбор связанной реализации](symbols-0873.md#sym-872088)

Комментарий исходника

```
Called when a component was added or removed from the pixel mapping
```

<a id="sym-872119"></a>

## SDMXPixelMappingHierarchyView::OnEditorSelectionChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 106 · prototype

```
void SDMXPixelMappingHierarchyView::OnEditorSelectionChanged()
```

[Разбор связанной реализации](symbols-0873.md#sym-872089)

Комментарий исходника

```
Called when the selected widget has changed.  The treeview then needs to match the new selection.
```

<a id="sym-872120"></a>

## SDMXPixelMappingHierarchyView::AdoptSelectionFromToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 109 · prototype

```
void SDMXPixelMappingHierarchyView::AdoptSelectionFromToolkit()
```

[Разбор связанной реализации](symbols-0873.md#sym-872090)

Комментарий исходника

```
Adopts the current selection of the toolkit
```

<a id="sym-872121"></a>

## SDMXPixelMappingHierarchyView::RecursiveAdoptSelectionFromToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 112 · prototype

```
void SDMXPixelMappingHierarchyView::RecursiveAdoptSelectionFromToolkit(const TSharedRef<FDMXPixelMappingHierarchyItem> & Model)
```

[Разбор связанной реализации](symbols-0873.md#sym-872092)

Комментарий исходника

```
Adopts the selection from toolkit
```

<a id="sym-872122"></a>

## SDMXPixelMappingHierarchyView::CanRenameSelectedComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 115 · prototype

```
bool SDMXPixelMappingHierarchyView::CanRenameSelectedComponent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872094)

Комментарий исходника

```
Returns true if the current selection can to be renamed
```

<a id="sym-872123"></a>

## SDMXPixelMappingHierarchyView::RenameSelectedComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 118 · prototype

```
void SDMXPixelMappingHierarchyView::RenameSelectedComponent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872095)

Комментарий исходника

```
Renames selected components
```

<a id="sym-872124"></a>

## SDMXPixelMappingHierarchyView::CanDeleteSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 121 · prototype

```
bool SDMXPixelMappingHierarchyView::CanDeleteSelectedComponents() const
```

Комментарий исходника

```
Returns true if the current selection can to be deleted
```

<a id="sym-872125"></a>

## SDMXPixelMappingHierarchyView::DeleteSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 124 · prototype

```
void SDMXPixelMappingHierarchyView::DeleteSelectedComponents()
```

[Разбор связанной реализации](symbols-0873.md#sym-872096)

Комментарий исходника

```
Deletes selected components
```

<a id="sym-872126"></a>

## SDMXPixelMappingHierarchyView::SetFilterText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 127 · prototype

```
void SDMXPixelMappingHierarchyView::SetFilterText(const FText & Text)
```

[Разбор связанной реализации](symbols-0873.md#sym-872097)

Комментарий исходника

```
Sets the text for the filter
```

<a id="sym-872127"></a>

## SDMXPixelMappingHierarchyView::GetWidgetFilterStrings

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingHierarchyView.h, строка 130 · prototype

```
void SDMXPixelMappingHierarchyView::GetWidgetFilterStrings(TSharedPtr<FDMXPixelMappingHierarchyItem> InModel,TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872098)

Комментарий исходника

```
Gets an array of strings used for filtering/searching the specified widget.
```

<a id="sym-872128"></a>

## SDMXPixelMappingLayoutView::~SDMXPixelMappingLayoutView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 20 · function

```
SDMXPixelMappingLayoutView::~SDMXPixelMappingLayoutView()
```

AST · строки 20–26

```
22 Если (GEditor)
24   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-872129"></a>

## SDMXPixelMappingLayoutView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 28 · function

```
void SDMXPixelMappingLayoutView::Construct(const FArguments & InArgs,const TSharedRef<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 28–72

```
30 Записывает в WeakToolkit значение InToolkit
32 Записывает в Model значение NewObject<UDMXPixelMappingLayoutViewModel>()
33 Вызывает Model->SetToolkit(InToolkit)
34 Вызывает Model->OnModelChanged.AddSP(this, &SDMXPixelMappingLayoutView::Refresh)
36 Вызывает InitializeLayoutScriptsDetailsView()
38 Если (!ensureMsgf(LayoutScriptDetailsView.IsValid(), TEXT("Failed to create Details View for Pixel Mapping Layouts")))
40   Завершает вызов без значения
43 Операция — ChildSlot [ SNew(SScrollBox) // Layout Model Details (select Layout Script class etc.) + SScrollBox::Slot() [ CreateLayoutModelDetailsView() ] // Layout Script Details + SScrollBox::Slot() [ LayoutScriptDetailsView.ToSharedRef() ] // Layout Settings Details + SScrollBox::Slot() [ CreateLayoutSettingsDetailsView() ] ]
66 Вызывает Refresh()
68 Если (GEditor)
70   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-872130"></a>

## SDMXPixelMappingLayoutView::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 74 · function

```
void SDMXPixelMappingLayoutView::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Model. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Collector.AddReferencedObject(Model)
```

<a id="sym-872131"></a>

## SDMXPixelMappingLayoutView::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 79 · function

```
void SDMXPixelMappingLayoutView::PostUndo(bool bSuccess)
```

AST · строки 79–82

```
81 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXPixelMappingLayoutView::Refresh))
```

<a id="sym-872132"></a>

## SDMXPixelMappingLayoutView::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 84 · function

```
void SDMXPixelMappingLayoutView::PostRedo(bool bSuccess)
```

AST · строки 84–87

```
86 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXPixelMappingLayoutView::Refresh))
```

<a id="sym-872133"></a>

## SDMXPixelMappingLayoutView::NotifyPostChange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 89 · function

```
void SDMXPixelMappingLayoutView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 89–95

```
91 Если (Model->ShouldAutoApplyLayoutScript())
93   Вызывает Model->RequestApplyLayoutScript()
```

<a id="sym-872134"></a>

## SDMXPixelMappingLayoutView::Refresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 97 · function

```
void SDMXPixelMappingLayoutView::Refresh()
```

AST · строки 97–111

```
99 Объявляет — const TArray<UObject*> LayoutScriptObjects = Model->GetLayoutScriptsObjectsSlow();
100 Если (LayoutScriptObjects.IsEmpty())
102   Вызывает LayoutScriptDetailsView->SetVisibility(EVisibility::Collapsed)
104 Иначе
106   Вызывает LayoutScriptDetailsView->SetObjects(LayoutScriptObjects)
107   Вызывает LayoutScriptDetailsView->ForceRefresh()
109   Вызывает LayoutScriptDetailsView->SetVisibility(EVisibility::Visible)
```

<a id="sym-872135"></a>

## SDMXPixelMappingLayoutView::CreateLayoutSettingsDetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 113 · function

```
TSharedRef<SWidget> SDMXPixelMappingLayoutView::CreateLayoutSettingsDetailsView()
```

AST · строки 113–126

```
115 Объявляет — UDMXPixelMappingEditorSettings* LayoutSettings = GetMutableDefault<UDMXPixelMappingEditorSettings>();
117 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
118 Объявляет — FDetailsViewArgs DetailsViewArgs;
119 Записывает в DetailsViewArgs.bAllowSearch значение false
120 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
121 Объявляет — TSharedRef<IDetailsView> LayoutSettingsDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
123 Вызывает LayoutSettingsDetailsView->SetObject(LayoutSettings)
125 Возвращает LayoutSettingsDetailsView
```

<a id="sym-872136"></a>

## SDMXPixelMappingLayoutView::CreateLayoutModelDetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 128 · function

```
TSharedRef<SWidget> SDMXPixelMappingLayoutView::CreateLayoutModelDetailsView()
```

AST · строки 128–141

```
130 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
131 Объявляет — FDetailsViewArgs DetailsViewArgs;
132 Записывает в DetailsViewArgs.bAllowSearch значение false
133 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
134 Объявляет — TSharedRef<IDetailsView> ModelDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
136 Вызывает ModelDetailsView->RegisterInstancedCustomPropertyLayout(UDMXPixelMappingLayoutViewModel::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FDMXPixelMappingLayoutViewModelDetails::MakeInstance, WeakToolkit))
138 Вызывает ModelDetailsView->SetObject(Model)
140 Возвращает ModelDetailsView
```

<a id="sym-872137"></a>

## SDMXPixelMappingLayoutView::InitializeLayoutScriptsDetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.cpp, строка 143 · function

```
void SDMXPixelMappingLayoutView::InitializeLayoutScriptsDetailsView()
```

AST · строки 143–157

```
145 Объявляет — TArray<UObject*> LayoutScripts = Model->GetLayoutScriptsObjectsSlow();
147 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
148 Объявляет — FDetailsViewArgs DetailsViewArgs;
149 Записывает в DetailsViewArgs.bAllowSearch значение false
150 Записывает в DetailsViewArgs.NotifyHook значение this
152 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
153 Записывает в LayoutScriptDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
155 Вызывает LayoutScriptDetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("EHorizontalAlignment"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXPixelMappingHorizontalAlignmentCustomization::MakeInstance))
156 Вызывает LayoutScriptDetailsView->RegisterInstancedCustomPropertyTypeLayout(TEXT("EVerticalAlignment"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXPixelMappingVerticalAlignmentCustomization::MakeInstance))
```

<a id="sym-872138"></a>

## SDMXPixelMappingLayoutView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 23 · function

```
SDMXPixelMappingLayoutView::SLATE_BEGIN_ARGS(SDMXPixelMappingLayoutView)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-872139"></a>

## SDMXPixelMappingLayoutView::~SDMXPixelMappingLayoutView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 28 · prototype

```
SLATE_END_ARGS () SDMXPixelMappingLayoutView::~SDMXPixelMappingLayoutView()
```

Комментарий исходника

```
Destructor
```

<a id="sym-872140"></a>

## SDMXPixelMappingLayoutView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 31 · prototype

```
void SDMXPixelMappingLayoutView::Construct(const FArguments & InArgs,const TSharedRef<FDMXPixelMappingToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0873.md#sym-872129)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-872141"></a>

## SDMXPixelMappingLayoutView::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 35 · prototype

```
void SDMXPixelMappingLayoutView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0873.md#sym-872130)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-872142"></a>

## SDMXPixelMappingLayoutView::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 36 · function

```
FString SDMXPixelMappingLayoutView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXMVRFixtureActorLibrary". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("FDMXMVRFixtureActorLibrary")
```

<a id="sym-872143"></a>

## SDMXPixelMappingLayoutView::PostUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 43 · prototype

```
void SDMXPixelMappingLayoutView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0873.md#sym-872131)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-872144"></a>

## SDMXPixelMappingLayoutView::PostRedo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 44 · prototype

```
void SDMXPixelMappingLayoutView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0873.md#sym-872132)

<a id="sym-872145"></a>

## SDMXPixelMappingLayoutView::NotifyPostChange

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 48 · prototype

```
void SDMXPixelMappingLayoutView::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0873.md#sym-872133)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-872146"></a>

## SDMXPixelMappingLayoutView::Refresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 53 · prototype

```
void SDMXPixelMappingLayoutView::Refresh()
```

[Разбор связанной реализации](symbols-0873.md#sym-872134)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-872147"></a>

## SDMXPixelMappingLayoutView::CreateLayoutSettingsDetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 56 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingLayoutView::CreateLayoutSettingsDetailsView()
```

[Разбор связанной реализации](symbols-0873.md#sym-872135)

Комментарий исходника

```
Creates a Details view of the Layout Settings
```

<a id="sym-872148"></a>

## SDMXPixelMappingLayoutView::CreateLayoutModelDetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 59 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingLayoutView::CreateLayoutModelDetailsView()
```

[Разбор связанной реализации](symbols-0873.md#sym-872136)

Комментарий исходника

```
Creates a Details view of the Layout Model
```

<a id="sym-872149"></a>

## SDMXPixelMappingLayoutView::InitializeLayoutScriptsDetailsView

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingLayoutView.h, строка 62 · prototype

```
void SDMXPixelMappingLayoutView::InitializeLayoutScriptsDetailsView()
```

[Разбор связанной реализации](symbols-0873.md#sym-872137)

Комментарий исходника

```
Creates a details view of the Layout Script
```

<a id="sym-872150"></a>

## SDMXPixelMappingPreviewView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 21 · function

```
void SDMXPixelMappingPreviewView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 21–108

```
23 Записывает в WeakToolkit значение InToolkit
25 Вызывает SDMXPixelMappingSurface::Construct(SDMXPixelMappingSurface::FArguments() .AllowContinousZoomInterpolation(false) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) .Visibility(this, &SDMXPixelMappingPreviewView::GetTitleBarVisibility) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDMXPixelMappingPreviewView::GetSelectedComponentParentNameText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("BreadcrumbTrail.Delimiter")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDMXPixelMappingPreviewView::GetSelectedComponentNameText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) ] ] ] ] +SVerticalBox::Slot() [ SAssignNew(PreviewHitTestRoot, SOverlay) .Visibility(EVisibility::Visible) .Clipping(EWidgetClipping::ClipToBoundsAlways) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ZoomPan, SDMXPixelMappingZoomPan) .ZoomAmount(this, &SDMXPixelMappingPreviewView::GetZoomAmount) .ViewOffset(this, &SDMXPixelMappingPreviewView::GetViewOffset) .Visibility(this, &SDMXPixelMappingPreviewView::IsZoomPanVisible) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(PreviewViewport, SDMXPixelMappingPreviewViewport, InToolkit) ] + SOverlay::Slot() [ SAssignNew(PreviewSizeConstraint, SBox) ] ] ] // Designer overlay UI, toolbar, status messages, zoom level...etc + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateOverlayUI() ] ] ] , InToolkit)
```

<a id="sym-872151"></a>

## SDMXPixelMappingPreviewView::GetGraphTickSpaceGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 110 · function

```
const FGeometry & SDMXPixelMappingPreviewView::GetGraphTickSpaceGeometry() const
```

Возвращает результат ZoomPan->GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–113

```
112 Возвращает ZoomPan->GetTickSpaceGeometry()
```

<a id="sym-872152"></a>

## SDMXPixelMappingPreviewView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 115 · function

```
FReply SDMXPixelMappingPreviewView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 115–121

```
117 Вызывает SDMXPixelMappingSurface::OnMouseButtonDown(MyGeometry, MouseEvent)
120 Возвращает FReply::Handled().PreventThrottling().SetUserFocus(AsShared(), EFocusCause::Mouse).CaptureMouse(AsShared())
```

<a id="sym-872153"></a>

## SDMXPixelMappingPreviewView::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 123 · function

```
FReply SDMXPixelMappingPreviewView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 123–128

```
125 Вызывает SDMXPixelMappingSurface::OnMouseButtonUp(MyGeometry, MouseEvent)
127 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-872154"></a>

## SDMXPixelMappingPreviewView::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 130 · function

```
FReply SDMXPixelMappingPreviewView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 130–146

```
132 Если (MouseEvent.GetCursorDelta().IsZero())
134   Возвращает FReply::Unhandled()
137 Записывает в CachedMousePosition значение MouseEvent.GetScreenSpacePosition()
139 Объявляет — FReply SurfaceHandled = SDMXPixelMappingSurface::OnMouseMove(MyGeometry, MouseEvent);
140 Если (SurfaceHandled.IsEventHandled())
142   Возвращает SurfaceHandled
145 Возвращает FReply::Handled()
```

<a id="sym-872155"></a>

## SDMXPixelMappingPreviewView::OnMouseEnter

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 148 · function

```
void SDMXPixelMappingPreviewView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Передаёт управление SDMXPixelMappingSurface::OnMouseEnter с аргументами MyGeometry, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает SDMXPixelMappingSurface::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-872156"></a>

## SDMXPixelMappingPreviewView::OnMouseLeave

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 153 · function

```
void SDMXPixelMappingPreviewView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Передаёт управление SDMXPixelMappingSurface::OnMouseLeave с аргументами MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает SDMXPixelMappingSurface::OnMouseLeave(MouseEvent)
```

<a id="sym-872157"></a>

## SDMXPixelMappingPreviewView::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 158 · function

```
void SDMXPixelMappingPreviewView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 158–171

```
160 Вызывает CachedWidgetGeometry.Reset()
161 Объявляет — FArrangedWidget WindowWidgetGeometry(PreviewHitTestRoot.ToSharedRef(), GetDesignerGeometry());
162 Вызывает PopulateWidgetGeometryCache(WindowWidgetGeometry)
164 Вызывает SDMXPixelMappingSurface::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
167 Объявляет — FGeometry RootGeometry = CachedWidgetGeometry.FindChecked(PreviewSizeConstraint.ToSharedRef()).Geometry;
168 Объявляет — FVector2D AbsoluteOrigin = MakeGeometryWindowLocal(RootGeometry).LocalToAbsolute(FVector2D::ZeroVector);
170 Записывает в GridOrigin значение AbsoluteOrigin
```

<a id="sym-872158"></a>

## SDMXPixelMappingPreviewView::OnDragDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 173 · function

```
FReply SDMXPixelMappingPreviewView::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 173–178

```
175 Вызывает SDMXPixelMappingSurface::OnDragDetected(MyGeometry, MouseEvent)
177 Возвращает FReply::Handled()
```

<a id="sym-872159"></a>

## SDMXPixelMappingPreviewView::OnDragEnter

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 180 · function

```
void SDMXPixelMappingPreviewView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Передаёт управление SDMXPixelMappingSurface::OnDragEnter с аргументами MyGeometry, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает SDMXPixelMappingSurface::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-872160"></a>

## SDMXPixelMappingPreviewView::OnDragLeave

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 185 · function

```
void SDMXPixelMappingPreviewView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Передаёт управление SDMXPixelMappingSurface::OnDragLeave с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает SDMXPixelMappingSurface::OnDragLeave(DragDropEvent)
```

<a id="sym-872161"></a>

## SDMXPixelMappingPreviewView::OnDragOver

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 190 · function

```
FReply SDMXPixelMappingPreviewView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 190–195

```
192 Вызывает SDMXPixelMappingSurface::OnDragOver(MyGeometry, DragDropEvent)
194 Возвращает FReply::Handled()
```

<a id="sym-872162"></a>

## SDMXPixelMappingPreviewView::OnDrop

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 197 · function

```
FReply SDMXPixelMappingPreviewView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 197–202

```
199 Вызывает SDMXPixelMappingSurface::OnDrop(MyGeometry, DragDropEvent)
201 Возвращает FReply::Handled()
```

<a id="sym-872163"></a>

## SDMXPixelMappingPreviewView::OnPaintBackground

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 204 · function

```
void SDMXPixelMappingPreviewView::OnPaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

Передаёт управление SDMXPixelMappingSurface::OnPaintBackground с аргументами AllottedGeometry, MyCullingRect, OutDrawElements, LayerId. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает SDMXPixelMappingSurface::OnPaintBackground(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-872164"></a>

## SDMXPixelMappingPreviewView::GetGraphRulePeriod

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 209 · function

```
int32 SDMXPixelMappingPreviewView::GetGraphRulePeriod() const
```

AST · строки 209–212

```
211 Возвращает 10
```

<a id="sym-872165"></a>

## SDMXPixelMappingPreviewView::GetGridScaleAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 214 · function

```
float SDMXPixelMappingPreviewView::GetGridScaleAmount() const
```

AST · строки 214–217

```
216 Возвращает 1.0f
```

<a id="sym-872166"></a>

## SDMXPixelMappingPreviewView::GetGridSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 219 · function

```
int32 SDMXPixelMappingPreviewView::GetGridSize() const
```

AST · строки 219–222

```
221 Возвращает 4
```

<a id="sym-872167"></a>

## SDMXPixelMappingPreviewView::ComputeAreaBounds

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 224 · function

```
FSlateRect SDMXPixelMappingPreviewView::ComputeAreaBounds() const
```

AST · строки 224–233

```
226 Объявляет — const FVector2D Size { FMath::Max(GetWidthGraphSpace().Get(), 1.0), FMath::Max(GetHeightGraphSpace().Get(), 1.0), };
232 Возвращает FSlateRect(0, 0, Size.X, Size.Y)
```

<a id="sym-872168"></a>

## SDMXPixelMappingPreviewView::GetWidthGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 235 · function

```
FOptionalSize SDMXPixelMappingPreviewView::GetWidthGraphSpace() const
```

AST · строки 235–243

```
237 Если (PreviewViewport.IsValid())
239   Возвращает PreviewViewport->GetWidthGraphSpace()
242 Возвращает FOptionalSize()
```

<a id="sym-872169"></a>

## SDMXPixelMappingPreviewView::GetHeightGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 245 · function

```
FOptionalSize SDMXPixelMappingPreviewView::GetHeightGraphSpace() const
```

AST · строки 245–253

```
247 Если (PreviewViewport.IsValid())
249   Возвращает PreviewViewport->GetHeightGraphSpace()
252 Возвращает FOptionalSize()
```

<a id="sym-872170"></a>

## SDMXPixelMappingPreviewView::CreateOverlayUI

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 255 · function

```
TSharedRef<SWidget> SDMXPixelMappingPreviewView::CreateOverlayUI()
```

AST · строки 255–300

```
257 Возвращает SNew(SOverlay) // Outline and text for important state. + SOverlay::Slot() .Padding(0) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6, 2, 0, 0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.ZoomText") .Text(this, &SDMXPixelMappingPreviewView::GetZoomText) .ColorAndOpacity(this, &SDMXPixelMappingPreviewView::GetZoomTextColorAndOpacity) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSpacer) .Size(FVector2D(1, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonColorAndOpacity(FLinearColor::Transparent) .ToolTipText(LOCTEXT("ZoomToFit_ToolTip", "Zoom To Fit")) .OnClicked(this, &SDMXPixelMappingPreviewView::HandleZoomToFitClicked) [ SNew(SImage) .Image(FAppStyle::GetBrush("UMGEditor.ZoomToFit")) ] ] ]
```

<a id="sym-872171"></a>

## SDMXPixelMappingPreviewView::IsZoomPanVisible

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 302 · function

```
EVisibility SDMXPixelMappingPreviewView::IsZoomPanVisible() const
```

AST · строки 302–316

```
304 Если (TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin())
306   Если (UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent())
308     Если (RendererComponent->GetRenderedInputTexture())
310       Возвращает EVisibility::Visible
315 Возвращает EVisibility::Collapsed
```

<a id="sym-872172"></a>

## SDMXPixelMappingPreviewView::MakeGeometryWindowLocal

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 318 · function

```
FGeometry SDMXPixelMappingPreviewView::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

AST · строки 318–331

```
320 Объявляет — FGeometry NewGeometry = WidgetGeometry;
322 Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
323 Если (WidgetWindow.IsValid())
325   Объявляет — TSharedRef<SWindow> CurrentWindowRef = WidgetWindow.ToSharedRef();
327   Вызывает NewGeometry.AppendTransform(FSlateLayoutTransform(Inverse(CurrentWindowRef->GetPositionInScreen())))
330 Возвращает NewGeometry
```

<a id="sym-872173"></a>

## SDMXPixelMappingPreviewView::GetDesignerGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 333 · function

```
FGeometry SDMXPixelMappingPreviewView::GetDesignerGeometry() const
```

Возвращает результат PreviewHitTestRoot->GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает PreviewHitTestRoot->GetTickSpaceGeometry()
```

<a id="sym-872174"></a>

## SDMXPixelMappingPreviewView::PopulateWidgetGeometryCache

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 338 · function

```
void SDMXPixelMappingPreviewView::PopulateWidgetGeometryCache(FArrangedWidget & Root)
```

Передаёт управление PopulateWidgetGeometryCache_Loop с аргументами Root. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает PopulateWidgetGeometryCache_Loop(Root)
```

<a id="sym-872175"></a>

## SDMXPixelMappingPreviewView::PopulateWidgetGeometryCache_Loop

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 343 · function

```
void SDMXPixelMappingPreviewView::PopulateWidgetGeometryCache_Loop(FArrangedWidget & CurrentWidget)
```

AST · строки 343–355

```
345 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::All);
346 Вызывает CurrentWidget.Widget->ArrangeChildren(CurrentWidget.Geometry, ArrangedChildren)
348 Вызывает CachedWidgetGeometry.Add(CurrentWidget.Widget, CurrentWidget)
350 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
352   Объявляет — FArrangedWidget& SomeChild = ArrangedChildren[ChildIndex];
353   Вызывает PopulateWidgetGeometryCache_Loop(SomeChild)
```

<a id="sym-872176"></a>

## SDMXPixelMappingPreviewView::HandleZoomToFitClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 357 · function

```
FReply SDMXPixelMappingPreviewView::HandleZoomToFitClicked()
```

AST · строки 357–361

```
359 Вызывает ZoomToFit(/*bInstantZoom*/ false)
360 Возвращает FReply::Handled()
```

<a id="sym-872177"></a>

## SDMXPixelMappingPreviewView::GetSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 363 · function

```
const TSet<FDMXPixelMappingComponentReference> & SDMXPixelMappingPreviewView::GetSelectedComponents() const
```

Границы Ctags · строки 363–368

```
365 Вызывает check(WeakToolkit.Pin().IsValid())
367 Возвращает WeakToolkit.Pin()->GetSelectedComponents()
```

<a id="sym-872178"></a>

## SDMXPixelMappingPreviewView::GetSelectedComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 370 · function

```
FDMXPixelMappingComponentReference SDMXPixelMappingPreviewView::GetSelectedComponent() const
```

AST · строки 370–381

```
372 Объявляет — const TSet<FDMXPixelMappingComponentReference>& SelectedComponents = GetSelectedComponents();
375 Если (SelectedComponents.Num() == 1)
377   Возвращает *(SelectedComponents.FindArbitraryElement())
380 Возвращает FDMXPixelMappingComponentReference()
```

<a id="sym-872179"></a>

## SDMXPixelMappingPreviewView::GetSelectedComponentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 383 · function

```
FText SDMXPixelMappingPreviewView::GetSelectedComponentNameText() const
```

AST · строки 383–393

```
385 Объявляет — FDMXPixelMappingComponentReference SelectedComponentRef = GetSelectedComponent();
386 Объявляет — UDMXPixelMappingBaseComponent* BaseComponent = SelectedComponentRef.GetComponent();
387 Если (BaseComponent)
389   Возвращает FText::FromString(BaseComponent->GetUserName())
392 Возвращает FText()
```

<a id="sym-872180"></a>

## SDMXPixelMappingPreviewView::GetSelectedComponentParentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 395 · function

```
FText SDMXPixelMappingPreviewView::GetSelectedComponentParentNameText() const
```

AST · строки 395–405

```
397 Объявляет — FDMXPixelMappingComponentReference SelectedComponentRef = GetSelectedComponent();
398 Объявляет — UDMXPixelMappingBaseComponent* BaseComponent = SelectedComponentRef.GetComponent();
399 Если (BaseComponent && BaseComponent->GetParent())
401   Возвращает FText::FromString(BaseComponent->GetParent()->GetUserName())
404 Возвращает FText()
```

<a id="sym-872181"></a>

## SDMXPixelMappingPreviewView::GetTitleBarVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.cpp, строка 407 · function

```
EVisibility SDMXPixelMappingPreviewView::GetTitleBarVisibility() const
```

AST · строки 407–418

```
409 Объявляет — FDMXPixelMappingComponentReference SelectedComponentRef = GetSelectedComponent();
410 Объявляет — UDMXPixelMappingBaseComponent* BaseComponent = SelectedComponentRef.GetComponent();
412 Если (BaseComponent && BaseComponent->GetParent())
414   Возвращает EVisibility::Visible
417 Возвращает EVisibility::Collapsed
```

<a id="sym-872182"></a>

## SDMXPixelMappingPreviewView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 21 · function

```
SDMXPixelMappingPreviewView::SLATE_BEGIN_ARGS(SDMXPixelMappingPreviewView)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-872183"></a>

## SDMXPixelMappingPreviewView::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 30 · prototype

```
void SDMXPixelMappingPreviewView::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0873.md#sym-872150)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
```

<a id="sym-872184"></a>

## SDMXPixelMappingPreviewView::GetGraphTickSpaceGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 33 · prototype

```
const FGeometry & SDMXPixelMappingPreviewView::GetGraphTickSpaceGeometry() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872151)

Комментарий исходника

```
Returns the geometry of the graph
```

<a id="sym-872185"></a>

## SDMXPixelMappingPreviewView::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 37 · prototype

```
FReply SDMXPixelMappingPreviewView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872152)

Комментарий исходника

```
SWidget interface
```

<a id="sym-872186"></a>

## SDMXPixelMappingPreviewView::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 38 · prototype

```
FReply SDMXPixelMappingPreviewView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872153)

<a id="sym-872187"></a>

## SDMXPixelMappingPreviewView::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 39 · prototype

```
FReply SDMXPixelMappingPreviewView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872154)

<a id="sym-872188"></a>

## SDMXPixelMappingPreviewView::OnMouseEnter

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 40 · prototype

```
void SDMXPixelMappingPreviewView::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872155)

<a id="sym-872189"></a>

## SDMXPixelMappingPreviewView::OnMouseLeave

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 41 · prototype

```
void SDMXPixelMappingPreviewView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872156)

<a id="sym-872190"></a>

## SDMXPixelMappingPreviewView::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 42 · prototype

```
void SDMXPixelMappingPreviewView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0873.md#sym-872157)

<a id="sym-872191"></a>

## SDMXPixelMappingPreviewView::OnDragDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 43 · prototype

```
FReply SDMXPixelMappingPreviewView::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872158)

<a id="sym-872192"></a>

## SDMXPixelMappingPreviewView::OnDragEnter

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 44 · prototype

```
void SDMXPixelMappingPreviewView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872159)

<a id="sym-872193"></a>

## SDMXPixelMappingPreviewView::OnDragLeave

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 45 · prototype

```
void SDMXPixelMappingPreviewView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872160)

<a id="sym-872194"></a>

## SDMXPixelMappingPreviewView::OnDragOver

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 46 · prototype

```
FReply SDMXPixelMappingPreviewView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872161)

<a id="sym-872195"></a>

## SDMXPixelMappingPreviewView::OnDrop

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 47 · prototype

```
FReply SDMXPixelMappingPreviewView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872162)

<a id="sym-872196"></a>

## SDMXPixelMappingPreviewView::OnPaintBackground

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 51 · prototype

```
void SDMXPixelMappingPreviewView::OnPaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872163)

Комментарий исходника

```
~ Begin SDMXPixelMappingSurface interface
```

<a id="sym-872197"></a>

## SDMXPixelMappingPreviewView::GetGraphRulePeriod

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 52 · prototype

```
int32 SDMXPixelMappingPreviewView::GetGraphRulePeriod() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872164)

<a id="sym-872198"></a>

## SDMXPixelMappingPreviewView::GetGridScaleAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 53 · prototype

```
float SDMXPixelMappingPreviewView::GetGridScaleAmount() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872165)

<a id="sym-872199"></a>

## SDMXPixelMappingPreviewView::GetGridSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 54 · prototype

```
int32 SDMXPixelMappingPreviewView::GetGridSize() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872166)

<a id="sym-872200"></a>

## SDMXPixelMappingPreviewView::ComputeAreaBounds

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 55 · prototype

```
FSlateRect SDMXPixelMappingPreviewView::ComputeAreaBounds() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872167)

<a id="sym-872201"></a>

## SDMXPixelMappingPreviewView::GetHeightGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 60 · prototype

```
FOptionalSize SDMXPixelMappingPreviewView::GetHeightGraphSpace() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872169)

Комментарий исходника

```
Gets the height in graph space
```

<a id="sym-872202"></a>

## SDMXPixelMappingPreviewView::GetWidthGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 63 · prototype

```
FOptionalSize SDMXPixelMappingPreviewView::GetWidthGraphSpace() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872168)

Комментарий исходника

```
Gets the width in graph space
```

<a id="sym-872203"></a>

## SDMXPixelMappingPreviewView::CreateOverlayUI

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 65 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingPreviewView::CreateOverlayUI()
```

[Разбор связанной реализации](symbols-0873.md#sym-872170)

<a id="sym-872204"></a>

## SDMXPixelMappingPreviewView::IsZoomPanVisible

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 67 · prototype

```
EVisibility SDMXPixelMappingPreviewView::IsZoomPanVisible() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872171)

<a id="sym-872205"></a>

## SDMXPixelMappingPreviewView::MakeGeometryWindowLocal

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 69 · prototype

```
FGeometry SDMXPixelMappingPreviewView::MakeGeometryWindowLocal(const FGeometry & WidgetGeometry) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872172)

<a id="sym-872206"></a>

## SDMXPixelMappingPreviewView::GetDesignerGeometry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 71 · prototype

```
FGeometry SDMXPixelMappingPreviewView::GetDesignerGeometry() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872173)

<a id="sym-872207"></a>

## SDMXPixelMappingPreviewView::PopulateWidgetGeometryCache

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 72 · prototype

```
void SDMXPixelMappingPreviewView::PopulateWidgetGeometryCache(FArrangedWidget & Root)
```

[Разбор связанной реализации](symbols-0873.md#sym-872174)

<a id="sym-872208"></a>

## SDMXPixelMappingPreviewView::PopulateWidgetGeometryCache_Loop

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 73 · prototype

```
void SDMXPixelMappingPreviewView::PopulateWidgetGeometryCache_Loop(FArrangedWidget & Parent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872175)

<a id="sym-872209"></a>

## SDMXPixelMappingPreviewView::HandleZoomToFitClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 75 · prototype

```
FReply SDMXPixelMappingPreviewView::HandleZoomToFitClicked()
```

[Разбор связанной реализации](symbols-0873.md#sym-872176)

<a id="sym-872210"></a>

## SDMXPixelMappingPreviewView::GetSelectedComponents

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 77 · prototype

```
const TSet<FDMXPixelMappingComponentReference> & SDMXPixelMappingPreviewView::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872177)

<a id="sym-872211"></a>

## SDMXPixelMappingPreviewView::GetSelectedComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 79 · prototype

```
FDMXPixelMappingComponentReference SDMXPixelMappingPreviewView::GetSelectedComponent() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872178)

<a id="sym-872212"></a>

## SDMXPixelMappingPreviewView::GetSelectedComponentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 81 · prototype

```
FText SDMXPixelMappingPreviewView::GetSelectedComponentNameText() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872179)

<a id="sym-872213"></a>

## SDMXPixelMappingPreviewView::GetSelectedComponentParentNameText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 82 · prototype

```
FText SDMXPixelMappingPreviewView::GetSelectedComponentParentNameText() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872180)

<a id="sym-872214"></a>

## SDMXPixelMappingPreviewView::GetTitleBarVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Views/SDMXPixelMappingPreviewView.h, строка 83 · prototype

```
EVisibility SDMXPixelMappingPreviewView::GetTitleBarVisibility() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872181)

<a id="sym-872215"></a>

## SDMXPixelMappingDesignerCanvas::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.cpp, строка 7 · function

```
void SDMXPixelMappingDesignerCanvas::Construct(const FArguments & InArgs)
```

AST · строки 7–10

```
9 Вызывает SConstraintCanvas::Construct(SConstraintCanvas::FArguments())
```

<a id="sym-872216"></a>

## SDMXPixelMappingDesignerCanvas::ArrangeLayeredChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.cpp, строка 11 · function

```
void SDMXPixelMappingDesignerCanvas::ArrangeLayeredChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,FArrangedChildLayers & ArrangedChildLayers) const
```

AST · строки 11–111

```
13 Если (Children.Num() > 0)
18   Ветка препроцессора — #if WITH_EDITOR
19     Объявляет — const bool bExplicitChildZOrder = GetDefault<USlateSettings>()->bExplicitCanvasChildZOrder;
20     Ветка препроцессора — #else
21       Объявляет — const static bool bExplicitChildZOrder = GetDefault<USlateSettings>()->bExplicitCanvasChildZOrder;
24   Объявляет — TArray< FChildZOrder, TInlineAllocator<64> > SlotOrder;
25   Вызывает SlotOrder.Reserve(Children.Num())
26   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
28     Объявляет — const SConstraintCanvas::FSlot& CurChild = Children[ChildIndex];
29     Объявляет — FChildZOrder Order;
30     Записывает в Order.ChildIndex значение ChildIndex
31     Записывает в Order.ZOrder значение CurChild.GetZOrder()
32     Вызывает SlotOrder.Add(Order)
34   Вызывает SlotOrder.Sort(FSortSlotsByZOrder())
35   Объявляет — float LastZOrder = -FLT_MAX;
37   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
39     Объявляет — const FChildZOrder& CurSlot = SlotOrder[ChildIndex];
40     Объявляет — const SConstraintCanvas::FSlot& CurChild = Children[CurSlot.ChildIndex];
41     Объявляет — const TSharedRef<SWidget>& CurWidget = CurChild.GetWidget();
42     Объявляет — const EVisibility ChildVisibility = CurWidget->GetVisibility();
43     Если (ArrangedChildren.Accepts(ChildVisibility))
45       Объявляет — const FMargin Offset = CurChild.GetOffset();
46       Объявляет — const FVector2D Alignment = CurChild.GetAlignment();
47       Объявляет — const FAnchors Anchors = CurChild.GetAnchors();
48       Объявляет — const bool AutoSize = CurChild.GetAutoSize();
49       Объявляет — const FMargin AnchorPixels = FMargin(Anchors.Minimum.X * AllottedGeometry.GetLocalSize().X, Anchors.Minimum.Y * AllottedGeometry.GetLocalSize().Y, Anchors.Maximum.X * AllottedGeometry.GetLocalSize().X, Anchors.Maximum.Y * AllottedGeometry.GetLocalSize().Y);
54       Объявляет — const bool bIsHorizontalStretch = Anchors.Minimum.X != Anchors.Maximum.X;
55       Объявляет — const bool bIsVerticalStretch = Anchors.Minimum.Y != Anchors.Maximum.Y;
56       Объявляет — const FVector2D SlotSize = FVector2D(Offset.Right, Offset.Bottom);
57       Объявляет — const FVector2D Size = AutoSize ? CurWidget->GetDesiredSize() : SlotSize;
59       Объявляет — FVector2D AlignmentOffset = Size * Alignment;
61       Объявляет — FVector2D LocalPosition, LocalSize;
63       Если (bIsHorizontalStretch)
65         Записывает в LocalPosition.X значение AnchorPixels.Left + Offset.Left
66         Записывает в LocalSize.X значение AnchorPixels.Right - LocalPosition.X - Offset.Right
68       Иначе
70         Записывает в LocalPosition.X значение AnchorPixels.Left + Offset.Left - AlignmentOffset.X
71         Записывает в LocalSize.X значение Size.X
74       Если (bIsVerticalStretch)
76         Записывает в LocalPosition.Y значение AnchorPixels.Top + Offset.Top
77         Записывает в LocalSize.Y значение AnchorPixels.Bottom - LocalPosition.Y - Offset.Bottom
79       Иначе
81         Записывает в LocalPosition.Y значение AnchorPixels.Top + Offset.Top - AlignmentOffset.Y
82         Записывает в LocalSize.Y значение Size.Y
85       Вызывает ArrangedChildren.AddWidget(ChildVisibility, AllottedGeometry.MakeChild( // The child widget being arranged CurWidget, // Child's local position (i.e. position within parent)
					LocalPosition,
					// Child's size LocalSize ))
93       Объявляет — bool bNewLayer = true;
94       Если (bExplicitChildZOrder)
97         Записывает в bNewLayer значение false
98         Если (CurSlot.ZOrder > LastZOrder + DELTA)
100           Если (ArrangedChildLayers.Num() > 0)
102             Записывает в bNewLayer значение true
104           Записывает в LastZOrder значение CurSlot.ZOrder
107       Вызывает ArrangedChildLayers.Add(bNewLayer)
```

<a id="sym-872217"></a>

## SDMXPixelMappingDesignerCanvas::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.cpp, строка 113 · function

```
int32 SDMXPixelMappingDesignerCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 113–137

```
115 Вызывает SCOPED_NAMED_EVENT_TEXT("SConstraintCanvas", FColor::Orange)
116 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
117 Объявляет — FArrangedChildLayers ChildLayers;
118 Вызывает ArrangeLayeredChildren(AllottedGeometry, ArrangedChildren, ChildLayers)
119 Объявляет — const bool bForwardedEnabled = ShouldBeEnabled(bParentEnabled);
122 Объявляет — int32 MaxLayerId = LayerId;
123 Объявляет — int32 ChildLayerId = LayerId;
124 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
125 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
127   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
129   Если (ChildLayers[ChildIndex])
131     Записывает в ChildLayerId значение MaxLayerId + 1
133   Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint(NewArgs, CurWidget.Geometry, MyCullingRect, OutDrawElements, ChildLayerId, InWidgetStyle, bForwardedEnabled);
134   Записывает в MaxLayerId значение FMath::Max(MaxLayerId, CurWidgetsMaxLayerId)
136 Возвращает MaxLayerId
```

<a id="sym-872218"></a>

## SDMXPixelMappingDesignerCanvas::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.h, строка 16 · function

```
SDMXPixelMappingDesignerCanvas::SLATE_BEGIN_ARGS(SDMXPixelMappingDesignerCanvas)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-872219"></a>

## SDMXPixelMappingDesignerCanvas::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.h, строка 18 · prototype

```
SDMXPixelMappingDesignerCanvas::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-872220"></a>

## SDMXPixelMappingDesignerCanvas::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.h, строка 25 · prototype

```
void SDMXPixelMappingDesignerCanvas::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0873.md#sym-872215)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-872221"></a>

## SDMXPixelMappingDesignerCanvas::FSortSlotsByZOrder::operator ()

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.h, строка 35 · function

```
bool SDMXPixelMappingDesignerCanvas::FSortSlotsByZOrder::operator ()(const FChildZOrder & A,const FChildZOrder & B) const
```

AST · строки 35–38

```
37 Возвращает A.ZOrder == B.ZOrder ? A.ChildIndex < B.ChildIndex : A.ZOrder < B.ZOrder
```

<a id="sym-872222"></a>

## SDMXPixelMappingDesignerCanvas::ArrangeLayeredChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.h, строка 43 · prototype

```
void SDMXPixelMappingDesignerCanvas::ArrangeLayeredChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren,FArrangedChildLayers & ArrangedChildLayers) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872216)

Комментарий исходника

```
Like ArrangeChildren but also generates an array of layering information (see FArrangedChildLayers).
```

<a id="sym-872223"></a>

## SDMXPixelMappingDesignerCanvas::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerCanvas.h, строка 46 · prototype

```
int32 SDMXPixelMappingDesignerCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872217)

Комментарий исходника

```
SWidget interface
```

<a id="sym-872224"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 24 · function

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::Construct(const FArguments & InArgs,const TSharedRef<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 24–74

```
26 Записывает в WeakToolkit значение InToolkit
28 Объявляет — constexpr TCHAR ToolBarStyleName[] = TEXT("EditorViewportToolBar");
29 Объявляет — const FToolBarStyle& ToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(ToolBarStyleName);
31 Объявляет — const TSharedRef<FUICommandList> CommandList = InToolkit->GetToolkitCommands();
33 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 2.0f) [ GenerateTransformHandleModeSection() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 2.0f) [ GenerateGridSnappingSection() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 2.0f) [ GenerateZoomToFitSection(InArgs) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 2.0f) [ GenerateSettingsSection() ] ] ]
```

<a id="sym-872225"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateTransformHandleModeSection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 76 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateTransformHandleModeSection()
```

AST · строки 76–123

```
79 Объявляет — const FCheckBoxStyle& CheckBoxStartStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Start");
81 Объявляет — TSharedRef<SCheckBox> EnableResizeModeToggleButton = SNew(SCheckBox) .Style(&CheckBoxStartStyle) .ToolTipText(LOCTEXT("TransformHandleResizeMode", "Resize Components")) .OnCheckStateChanged(this, &SDMXPixelMappingDesignerToolbar::OnTransformHandleModeSelected, EDMXPixelMappingTransformHandleMode::Resize) .IsChecked(this, &SDMXPixelMappingDesignerToolbar::GetCheckboxStateForTransormHandleMode, EDMXPixelMappingTransformHandleMode::Resize) [ SNew(SImage) .Image(FAppStyle::GetBrush("EditorViewport.ScaleMode")) .ColorAndOpacity(FSlateColor::UseForeground()) ];
94 Объявляет — const FCheckBoxStyle& CheckBoxEndStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.End");
96 Объявляет — TSharedRef<SCheckBox> EnableRotateModeToggleButton = SNew(SCheckBox) .Style(&CheckBoxEndStyle) .ToolTipText(LOCTEXT("TransformHandleRotateMode", "Rotate Components")) .OnCheckStateChanged(this, &SDMXPixelMappingDesignerToolbar::OnTransformHandleModeSelected, EDMXPixelMappingTransformHandleMode::Rotate) .IsChecked(this, &SDMXPixelMappingDesignerToolbar::GetCheckboxStateForTransormHandleMode, EDMXPixelMappingTransformHandleMode::Rotate) [ SNew(SImage) .Image(FAppStyle::GetBrush("EditorViewport.RotateMode")) .ColorAndOpacity(FSlateColor::UseForeground()) ];
109 Объявляет — const TSharedRef<SWidget> TransformHandleModeWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f) [ EnableResizeModeToggleButton ] + SHorizontalBox::Slot() .Padding(0.f) [ EnableRotateModeToggleButton ];
122 Возвращает TransformHandleModeWidget
```

<a id="sym-872226"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateGridSnappingSection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 125 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateGridSnappingSection()
```

AST · строки 125–143

```
127 Объявляет — const FUICommandInfo* ToggleSnapGridCommand = FDMXPixelMappingEditorCommands::Get().ToggleGridSnapping.Get();
128 Вызывает check(ToggleSnapGridCommand)
130 Объявляет — const TSharedRef<SViewportToolBarComboMenu> GridSnappingComboMenu = SNew(SViewportToolBarComboMenu) .Cursor(EMouseCursor::Default) .IsChecked(this, &SDMXPixelMappingDesignerToolbar::GetSnapGridEnabledCheckState) .OnCheckStateChanged(this, &SDMXPixelMappingDesignerToolbar::OnSnapGridCheckStateChanged) .Label(this, &SDMXPixelMappingDesignerToolbar::GetSnapGridLabel) .OnGetMenuContent(this, &SDMXPixelMappingDesignerToolbar::GenerateSnapGridMenu) .ToggleButtonToolTip(ToggleSnapGridCommand->GetDescription()) .MenuButtonToolTip(LOCTEXT("SnapGridMenuTooltip", "Grid Snapping Settings")) .Icon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.LocationGridSnap")) .ParentToolBar(SharedThis(this));
142 Возвращает GridSnappingComboMenu
```

<a id="sym-872227"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateZoomToFitSection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 145 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateZoomToFitSection(const FArguments & InArgs)
```

AST · строки 145–164

```
147 Объявляет — constexpr TCHAR ToolBarStyleName[] = TEXT("EditorViewportToolBar");
148 Объявляет — const FToolBarStyle& ToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(ToolBarStyleName);
150 Объявляет — const TSharedRef<SButton> ZoomToFitButton = SNew(SButton) .ButtonStyle(&ToolBarStyle.ButtonStyle) .ToolTipText(LOCTEXT("ZoomToFitToolTip", "Zoom To Fit")) .OnClicked(InArgs._OnZoomToFitClicked) .ContentPadding(ToolBarStyle.ButtonPadding) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("UMGEditor.ZoomToFit")) .ColorAndOpacity(FSlateColor::UseForeground()) ];
163 Возвращает ZoomToFitButton
```

<a id="sym-872228"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSettingsSection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 166 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSettingsSection()
```

AST · строки 166–179

```
168 Объявляет — constexpr TCHAR ToolBarStyleName[] = TEXT("EditorViewportToolBar");
169 Объявляет — const FToolBarStyle& ToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(ToolBarStyleName);
171 Объявляет — const TSharedRef<SEditorViewportToolbarMenu> SettingsButton = SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Label(LOCTEXT("SettingsButtonLabel", "Settings")) .LabelIcon(FAppStyle::Get().GetBrush("Icons.Settings")) .OnGetMenuContent(this, &SDMXPixelMappingDesignerToolbar::GenerateSettingsMenuContent);
178 Возвращает SettingsButton
```

<a id="sym-872229"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSnapGridMenu

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 181 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSnapGridMenu()
```

AST · строки 181–194

```
183 Если (!WeakToolkit.IsValid())
185   Возвращает SNullWidget::NullWidget
188 Объявляет — const TSharedRef<SWidget> SnapGridMenu = SNew(SDMXPixelMappingSnapGridMenu, WeakToolkit.Pin().ToSharedRef()) .IsChecked(this, &SDMXPixelMappingDesignerToolbar::GetSnapGridEnabledCheckState) .OnCheckStateChanged(this, &SDMXPixelMappingDesignerToolbar::OnSnapGridCheckStateChanged);
193 Возвращает SnapGridMenu
```

<a id="sym-872230"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetSnapGridLabel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 196 · function

```
FText UE::DMX::SDMXPixelMappingDesignerToolbar::GetSnapGridLabel() const
```

AST · строки 196–213

```
198 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
199 Если (PixelMapping)
201   Если (PixelMapping->bGridSnappingEnabled)
203     Объявляет — const FString ColumnString = FString::FromInt(PixelMapping->SnapGridColumns);
204     Объявляет — const FString RowString = FString::FromInt(PixelMapping->SnapGridRows);
206     Возвращает FText::FromString(ColumnString + TEXT("x") + RowString)
209   Возвращает FText::GetEmpty()
212 Возвращает FText::GetEmpty()
```

<a id="sym-872231"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetSnapGridEnabledCheckState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 215 · function

```
ECheckBoxState UE::DMX::SDMXPixelMappingDesignerToolbar::GetSnapGridEnabledCheckState() const
```

AST · строки 215–224

```
217 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
218 Если (PixelMapping)
220   Возвращает PixelMapping->bGridSnappingEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
223 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-872232"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::OnSnapGridCheckStateChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 226 · function

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::OnSnapGridCheckStateChanged(ECheckBoxState NewCheckBoxState)
```

AST · строки 226–232

```
228 Если (const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin())
230   Вызывает Toolkit->ToggleGridSnapping()
```

<a id="sym-872233"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::OnTransformHandleModeSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 234 · function

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::OnTransformHandleModeSelected(ECheckBoxState DummyCheckBoxState,UE::DMX::EDMXPixelMappingTransformHandleMode NewTransformHandleMode)
```

AST · строки 234–243

```
236 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
237 Если (!Toolkit.IsValid())
239   Завершает вызов без значения
242 Вызывает Toolkit->SetTransformHandleMode(NewTransformHandleMode)
```

<a id="sym-872234"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetCheckboxStateForTransormHandleMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 245 · function

```
ECheckBoxState UE::DMX::SDMXPixelMappingDesignerToolbar::GetCheckboxStateForTransormHandleMode(UE::DMX::EDMXPixelMappingTransformHandleMode TransformHandleMode) const
```

AST · строки 245–254

```
247 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
248 Если (!Toolkit.IsValid())
250   Возвращает ECheckBoxState::Undetermined
253 Возвращает Toolkit->GetTransformHandleMode() == TransformHandleMode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-872235"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSettingsMenuContent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 256 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSettingsMenuContent()
```

AST · строки 256–301

```
258 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
259 Если (!Toolkit.IsValid())
261   Возвращает SNullWidget::NullWidget
264 Объявляет — constexpr bool bShouldCloseMenuAfterSelection = true;
265 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseMenuAfterSelection, Toolkit->GetToolkitCommands());
267 Вызывает MenuBuilder.BeginSection("EditorSettings", LOCTEXT("EditorSettingsSection", "Editor Settings"))
269 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleAlwaysSelectGroup)
270 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleScaleChildrenWithParent)
272 Вызывает MenuBuilder.EndSection()
274 Вызывает MenuBuilder.BeginSection("DisplaySettings", LOCTEXT("SettingsSection", "Display Settings"))
276 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowComponentNames)
277 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowPatchInfo)
278 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowMatrixCells)
279 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowCellIDs)
280 Вызывает MenuBuilder.AddMenuEntry(FDMXPixelMappingEditorCommands::Get().ToggleShowPivot)
282 Объявляет — constexpr bool bNoIndent = true;
283 Вызывает MenuBuilder.AddWidget( GenerateComponentFontSizeEditWidget(), LOCTEXT("FontSizeLabel", "Font Size"), bNoIndent )
289 Объявляет — constexpr bool bSearchable = false;
290 Вызывает MenuBuilder.AddWidget( GenerateDesignerExposureEditWidget(), LOCTEXT("ExposureLabel", "Display Exposure"), bNoIndent, bSearchable, LOCTEXT("ExposureTooltip", "Adjusts the exposure of the Designer.\nHas no effect on the Pixel Mapping rendering and the DMX output.") )
298 Вызывает MenuBuilder.EndSection()
300 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-872236"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateComponentFontSizeEditWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 303 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateComponentFontSizeEditWidget()
```

AST · строки 303–318

```
305 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Right) [ SNew(SNumericEntryBox<uint8>) .MinDesiredValueWidth(40.f) .MinSliderValue(6) .MaxSliderValue(24) .AllowSpin(true) .Value(this, &SDMXPixelMappingDesignerToolbar::GetComponentFontSize) .OnValueChanged(this, &SDMXPixelMappingDesignerToolbar::SetComponentFontSize) ]
```

<a id="sym-872237"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetComponentFontSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 320 · function

```
TOptional<uint8> UE::DMX::SDMXPixelMappingDesignerToolbar::GetComponentFontSize() const
```

AST · строки 320–329

```
322 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
323 Если (PixelMapping)
325   Возвращает PixelMapping->ComponentLabelFontSize
328 Возвращает TOptional<uint8>()
```

<a id="sym-872238"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::SetComponentFontSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 331 · function

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::SetComponentFontSize(uint8 FontSize)
```

AST · строки 331–339

```
333 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
334 Если (PixelMapping)
336   Объявляет — constexpr uint8 MinFontSize = 1;
337   Записывает в PixelMapping->ComponentLabelFontSize значение FMath::Max(FontSize, MinFontSize)
```

<a id="sym-872239"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateDesignerExposureEditWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 341 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateDesignerExposureEditWidget()
```

AST · строки 341–356

```
343 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Right) [ SNew(SNumericEntryBox<float>) .MinDesiredValueWidth(40.f) .MinSliderValue(0.f) .MaxSliderValue(1.f) .AllowSpin(true) .Value(this, &SDMXPixelMappingDesignerToolbar::GetDesignerExposure) .OnValueChanged(this, &SDMXPixelMappingDesignerToolbar::SetDesignerExposure) ]
```

<a id="sym-872240"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetDesignerExposure

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 358 · function

```
TOptional<float> UE::DMX::SDMXPixelMappingDesignerToolbar::GetDesignerExposure() const
```

AST · строки 358–367

```
360 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
361 Если (PixelMapping)
363   Возвращает PixelMapping->DesignerExposure
366 Возвращает TOptional<float>()
```

<a id="sym-872241"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::SetDesignerExposure

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.cpp, строка 369 · function

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::SetDesignerExposure(float Exposure)
```

AST · строки 369–377

```
371 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
372 Если (PixelMapping)
374   Объявляет — constexpr uint8 MinExposure = 0.f;
375   Записывает в PixelMapping->DesignerExposure значение FMath::Max(MinExposure, Exposure)
```

<a id="sym-872242"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 21 · function

```
UE::DMX::SDMXPixelMappingDesignerToolbar::SLATE_BEGIN_ARGS(SDMXPixelMappingDesignerToolbar)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-872243"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 25 · prototype

```
UE::DMX::SDMXPixelMappingDesignerToolbar::SLATE_EVENT(FOnClicked,OnZoomToFitClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Event raised when zoom to fit was clicked
```

<a id="sym-872244"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateTransformHandleModeSection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateTransformHandleModeSection()
```

[Разбор связанной реализации](symbols-0873.md#sym-872225)

<a id="sym-872245"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateGridSnappingSection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 34 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateGridSnappingSection()
```

[Разбор связанной реализации](symbols-0873.md#sym-872226)

<a id="sym-872246"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateZoomToFitSection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 35 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateZoomToFitSection(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0873.md#sym-872227)

<a id="sym-872247"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSettingsSection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSettingsSection()
```

[Разбор связанной реализации](symbols-0873.md#sym-872228)

<a id="sym-872248"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSnapGridMenu

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 39 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSnapGridMenu()
```

[Разбор связанной реализации](symbols-0873.md#sym-872229)

Комментарий исходника

```
Generates the grid snapping menu
```

<a id="sym-872249"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetSnapGridLabel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 42 · prototype

```
FText UE::DMX::SDMXPixelMappingDesignerToolbar::GetSnapGridLabel() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872230)

Комментарий исходника

```
Returns the grid snapping label
```

<a id="sym-872250"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetSnapGridEnabledCheckState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 45 · prototype

```
ECheckBoxState UE::DMX::SDMXPixelMappingDesignerToolbar::GetSnapGridEnabledCheckState() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872231)

Комментарий исходника

```
Gets the check box state according to grid snapping being enabled
```

<a id="sym-872251"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::OnSnapGridCheckStateChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 48 · prototype

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::OnSnapGridCheckStateChanged(ECheckBoxState NewCheckBoxState)
```

[Разбор связанной реализации](symbols-0873.md#sym-872232)

Комментарий исходника

```
Called when the grid snapping checkbox state changed
```

<a id="sym-872252"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::OnTransformHandleModeSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 51 · prototype

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::OnTransformHandleModeSelected(ECheckBoxState DummyCheckBoxState,UE::DMX::EDMXPixelMappingTransformHandleMode NewTransformHandleMode)
```

[Разбор связанной реализации](symbols-0873.md#sym-872233)

Комментарий исходника

```
Called when a transform handle mode was selected. The checkbox state can be ignored. Instead clicking always enables.
```

<a id="sym-872253"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetCheckboxStateForTransormHandleMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 54 · prototype

```
ECheckBoxState UE::DMX::SDMXPixelMappingDesignerToolbar::GetCheckboxStateForTransormHandleMode(UE::DMX::EDMXPixelMappingTransformHandleMode TransformHandleMode) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872234)

Комментарий исходника

```
Returns the current checkbox state of the transform mode
```

<a id="sym-872254"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSettingsMenuContent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateSettingsMenuContent()
```

[Разбор связанной реализации](symbols-0873.md#sym-872235)

Комментарий исходника

```
Generates the contents of the settings menu
```

<a id="sym-872255"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateComponentFontSizeEditWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 60 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateComponentFontSizeEditWidget()
```

[Разбор связанной реализации](symbols-0873.md#sym-872236)

Комментарий исходника

```
Generates a widget to edit the font size
```

<a id="sym-872256"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetComponentFontSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 63 · prototype

```
TOptional<uint8> UE::DMX::SDMXPixelMappingDesignerToolbar::GetComponentFontSize() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872237)

Комментарий исходника

```
Gets the font size for component labels in the designer view
```

<a id="sym-872257"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::SetComponentFontSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 66 · prototype

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::SetComponentFontSize(uint8 FontSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872238)

Комментарий исходника

```
Sets the font size for component labels in the designer view
```

<a id="sym-872258"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateDesignerExposureEditWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 69 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingDesignerToolbar::GenerateDesignerExposureEditWidget()
```

[Разбор связанной реализации](symbols-0873.md#sym-872239)

Комментарий исходника

```
Generates a widget to edit the display exposure
```

<a id="sym-872259"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::GetDesignerExposure

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 72 · prototype

```
TOptional<float> UE::DMX::SDMXPixelMappingDesignerToolbar::GetDesignerExposure() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872240)

Комментарий исходника

```
Gets the exposure of the designer view
```

<a id="sym-872260"></a>

## UE::DMX::SDMXPixelMappingDesignerToolbar::SetDesignerExposure

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingDesignerToolbar.h, строка 75 · prototype

```
void UE::DMX::SDMXPixelMappingDesignerToolbar::SetDesignerExposure(float Exposure)
```

[Разбор связанной реализации](symbols-0873.md#sym-872241)

Комментарий исходника

```
Sets the exposure of the designer view
```

<a id="sym-872261"></a>

## SDMXPixelMappingFixturePatchList::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.cpp, строка 19 · function

```
void SDMXPixelMappingFixturePatchList::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit,TWeakObjectPtr<UDMXPixelMappingDMXLibraryViewModel> InDMXLibraryModel)
```

AST · строки 19–34

```
21 Если (!InToolkit.IsValid() || !InDMXLibraryModel.IsValid())
23   Завершает вызов без значения
25 Записывает в WeakToolkit значение InToolkit
26 Записывает в WeakDMXLibraryViewModel значение InDMXLibraryModel
28 Вызывает SDMXReadOnlyFixturePatchList::Construct( SDMXReadOnlyFixturePatchList::FArguments() .ListDescriptor(InArgs._ListDescriptor) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnRowDragDetected(this, &SDMXPixelMappingFixturePatchList::OnRowDragDetected) )
```

<a id="sym-872262"></a>

## SDMXPixelMappingFixturePatchList::OnRowDragDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.cpp, строка 36 · function

```
FReply SDMXPixelMappingFixturePatchList::OnRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 36–71

```
38 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
39 Объявляет — UDMXPixelMappingFixtureGroupComponent* FixtureGroup = WeakDMXLibraryViewModel.IsValid() ? WeakDMXLibraryViewModel->GetFixtureGroupComponent() : nullptr;
40 Если (!Toolkit.IsValid() || !FixtureGroup)
42   Возвращает FReply::Unhandled()
45 Объявляет — TArray<TSharedPtr<FDMXPixelMappingComponentTemplate>> Templates;
46 Перебор — for (UDMXEntityFixturePatch* FixturePatch : GetSelectedFixturePatches())
48   Объявляет — const FDMXFixtureMode* FixtureModePtr = FixturePatch->GetActiveMode();
50   Объявляет — const FDMXEntityFixturePatchRef FixturePatchReference(FixturePatch);
51   Если (FixtureModePtr && FixtureModePtr->bFixtureMatrixEnabled)
53     Объявляет — TSharedRef<FDMXPixelMappingComponentTemplate> FixturePatchMatrixTemplate = MakeShared<FDMXPixelMappingComponentTemplate>(UDMXPixelMappingMatrixComponent::StaticClass(), FixturePatchReference);
54     Вызывает Templates.Add(FixturePatchMatrixTemplate)
56   Иначе
58     Объявляет — TSharedRef<FDMXPixelMappingComponentTemplate> FixturePatchItemTemplate = MakeShared<FDMXPixelMappingComponentTemplate>(UDMXPixelMappingFixtureGroupItemComponent::StaticClass(), FixturePatchReference);
59     Вызывает Templates.Add(FixturePatchItemTemplate)
63 Если (Templates.IsEmpty())
65   Возвращает FReply::Handled()
67 Иначе
69   Возвращает FReply::Handled().BeginDragDrop(FDMXPixelMappingDragDropOp::New(Toolkit.ToSharedRef(), FVector2D::ZeroVector, Templates, FixtureGroup))
```

<a id="sym-872263"></a>

## SDMXPixelMappingFixturePatchList::SelectAfter

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.cpp, строка 73 · function

```
void SDMXPixelMappingFixturePatchList::SelectAfter(const TArray<UDMXEntityFixturePatch * > & FixturePatches)
```

AST · строки 73–99

```
75 Объявляет — const UDMXEntityFixturePatch* const* MaxFixturePatchPtr = Algo::MaxElementBy(FixturePatches, [](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch ? FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel() : -1; });
80 Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> Items = GetListItems();
81 Если (MaxFixturePatchPtr)
83   Объявляет — const int32 IndexOfPatch = Items.IndexOfByPredicate([MaxFixturePatchPtr](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return MaxFixturePatchPtr && Item->GetFixturePatch() == *MaxFixturePatchPtr; });
88   Если (Items.IsValidIndex(IndexOfPatch + 1))
90     Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> NewSelection{ Items[IndexOfPatch + 1] };
91     Вызывает SelectItems(NewSelection)
93   Иначе
93     Если (Items.IsValidIndex(IndexOfPatch - 1))
95       Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> NewSelection{ Items[IndexOfPatch - 1] };
96       Вызывает SelectItems(NewSelection)
```

<a id="sym-872264"></a>

## SDMXPixelMappingFixturePatchList::SelectAfter::__anon75b0c3dc0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.cpp, строка 76 · function

```
SDMXPixelMappingFixturePatchList::SelectAfter::__anon75b0c3dc0102(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает FixturePatch ? FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel() : -1
```

<a id="sym-872265"></a>

## SDMXPixelMappingFixturePatchList::SelectAfter::__anon75b0c3dc0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.cpp, строка 84 · function

```
SDMXPixelMappingFixturePatchList::SelectAfter::__anon75b0c3dc0202(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [MaxFixturePatchPtr]
85 Возвращает MaxFixturePatchPtr && Item->GetFixturePatch() == *MaxFixturePatchPtr
```

<a id="sym-872266"></a>

## SDMXPixelMappingFixturePatchList::ForceRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.cpp, строка 101 · function

```
void SDMXPixelMappingFixturePatchList::ForceRefresh()
```

AST · строки 101–110

```
103 Вызывает SDMXReadOnlyFixturePatchList::ForceRefresh()
106 Если (GetSelectedFixturePatches().IsEmpty() && !GetListItems().IsEmpty())
108   Вызывает SelectItems(TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>>({ GetListItems()[0] }))
```

<a id="sym-872267"></a>

## SDMXPixelMappingFixturePatchList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.h, строка 18 · function

```
SDMXPixelMappingFixturePatchList::SLATE_BEGIN_ARGS(SDMXPixelMappingFixturePatchList)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-872268"></a>

## SDMXPixelMappingFixturePatchList::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.h, строка 21 · prototype

```
SDMXPixelMappingFixturePatchList::SLATE_ARGUMENT(FDMXReadOnlyFixturePatchListDescriptor,ListDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Describes the initial state of the list
```

<a id="sym-872269"></a>

## SDMXPixelMappingFixturePatchList::SelectAfter

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.h, строка 32 · prototype

```
void SDMXPixelMappingFixturePatchList::SelectAfter(const TArray<UDMXEntityFixturePatch * > & FixturePatches)
```

[Разбор связанной реализации](symbols-0873.md#sym-872263)

Комментарий исходника

```
Selects the first patch after the specified fixture patches
```

<a id="sym-872270"></a>

## SDMXPixelMappingFixturePatchList::ForceRefresh

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.h, строка 36 · prototype

```
void SDMXPixelMappingFixturePatchList::ForceRefresh()
```

[Разбор связанной реализации](symbols-0873.md#sym-872266)

Комментарий исходника

```
~ Begin SDMXReadOnlyFixturePatchList interface
```

<a id="sym-872271"></a>

## SDMXPixelMappingFixturePatchList::OnRowDragDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingFixturePatchList.h, строка 40 · prototype

```
FReply SDMXPixelMappingFixturePatchList::OnRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872262)

Комментарий исходника

```
Called when a row in the list was dragged
```

<a id="sym-872272"></a>

## SDMXPixelMappingHierarchyRow::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 20 · function

```
void SDMXPixelMappingHierarchyRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit,const TSharedRef<FDMXPixelMappingHierarchyItem> & InItem)
```

AST · строки 20–31

```
22 Записывает в WeakToolkit значение InWeakToolkit
23 Записывает в Item значение InItem
25 Вызывает SMultiColumnTableRow<TSharedPtr<FDMXPixelMappingHierarchyItem>>::Construct( FSuperRowType::FArguments() .Padding(0.0f) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SimpleTableView.Row")) .OnDragDetected(this, &SDMXPixelMappingHierarchyRow::OnRowDragDetected), InOwnerTableView)
```

<a id="sym-872273"></a>

## SDMXPixelMappingHierarchyRow::EnterRenameMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 33 · function

```
void SDMXPixelMappingHierarchyRow::EnterRenameMode()
```

Передаёт управление EditableNameTextBox->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает EditableNameTextBox->EnterEditingMode()
```

<a id="sym-872274"></a>

## SDMXPixelMappingHierarchyRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 38 · function

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 38–74

```
40 Если (ColumnName == SDMXPixelMappingHierarchyView::FColumnIds::EditorColor)
42   Возвращает GenerateEditorColorWidget()
44 Иначе
44   Если (ColumnName == SDMXPixelMappingHierarchyView::FColumnIds::ComponentName)
47     Возвращает SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ GenerateComponentNameWidget() ] ]
64   Иначе
64     Если (ColumnName == SDMXPixelMappingHierarchyView::FColumnIds::FixtureID)
66       Возвращает GenerateFixtureIDWidget()
68     Иначе
68       Если (ColumnName == SDMXPixelMappingHierarchyView::FColumnIds::Patch)
70         Возвращает GeneratePatchWidget()
73 Возвращает SNullWidget::NullWidget
```

<a id="sym-872275"></a>

## SDMXPixelMappingHierarchyRow::GenerateEditorColorWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 76 · function

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GenerateEditorColorWidget()
```

AST · строки 76–96

```
78 Если (Item.IsValid() && Item->HasEditorColor())
80   Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .Padding(5.f, 2.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(EditorColorImageWidget, SImage) .Image(FDMXEditorStyle::Get().GetBrush("DMXEditor.WhiteRoundedPropertyBorder")) .ColorAndOpacity_Lambda([this]() -> FSlateColor { return Item.IsValid() ? Item->GetEditorColor() : FLinearColor::Red; }) ]
95 Возвращает SNullWidget::NullWidget
```

<a id="sym-872276"></a>

## SDMXPixelMappingHierarchyRow::GenerateEditorColorWidget::__anon1c7422400102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 89 · function

```
FSlateColor SDMXPixelMappingHierarchyRow::GenerateEditorColorWidget::__anon1c7422400102()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Возвращает Item.IsValid() ? Item->GetEditorColor() : FLinearColor::Red
```

<a id="sym-872277"></a>

## SDMXPixelMappingHierarchyRow::GenerateComponentNameWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 98 · function

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GenerateComponentNameWidget()
```

AST · строки 98–114

```
100 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(EditableNameTextBox, SInlineEditableTextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Item.Get(), &FDMXPixelMappingHierarchyItem::GetComponentNameText) .OnVerifyTextChanged(this, &SDMXPixelMappingHierarchyRow::OnVerifyNameTextChanged) .OnTextCommitted(this, &SDMXPixelMappingHierarchyRow::OnNameTextCommited) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-872278"></a>

## SDMXPixelMappingHierarchyRow::GenerateFixtureIDWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 116 · function

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GenerateFixtureIDWidget()
```

AST · строки 116–130

```
118 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Item.Get(), &FDMXPixelMappingHierarchyItem::GetFixtureIDText) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-872279"></a>

## SDMXPixelMappingHierarchyRow::GeneratePatchWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 132 · function

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GeneratePatchWidget()
```

AST · строки 132–146

```
134 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Item.Get(), &FDMXPixelMappingHierarchyItem::GetPatchText) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-872280"></a>

## SDMXPixelMappingHierarchyRow::OnVerifyNameTextChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 148 · function

```
bool SDMXPixelMappingHierarchyRow::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 148–182

```
150 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
151 Объявляет — const UDMXPixelMappingBaseComponent* MyComponent = Item->GetComponent();
152 Если (PixelMapping && MyComponent)
154   Объявляет — TArray<const UDMXPixelMappingBaseComponent*> AllComponents;
155   Вызывает PixelMapping->GetAllComponentsOfClass(AllComponents)
157   Объявляет — const UClass* MyComponentClass = MyComponent->GetClass();
158   Объявляет — const FString DesiredName = InText.ToString();
161   Если (DesiredName.IsEmpty())
163     Возвращает true
166   Объявляет — const bool bUniqueName = Algo::FindByPredicate(AllComponents, [MyComponent, MyComponentClass, &DesiredName](const UDMXPixelMappingBaseComponent* OtherComponent) { return OtherComponent && OtherComponent != MyComponent && OtherComponent->GetUserName() == DesiredName; }) == nullptr;
173   Если (!bUniqueName)
175     Записывает в OutErrorMessage значение LOCTEXT("InvalidComponentNameInfo", "A component with this name already exists")
178   Возвращает bUniqueName
181 Возвращает true
```

<a id="sym-872281"></a>

## SDMXPixelMappingHierarchyRow::OnVerifyNameTextChanged::__anon1c7422400202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 167 · function

```
SDMXPixelMappingHierarchyRow::OnVerifyNameTextChanged::__anon1c7422400202(const UDMXPixelMappingBaseComponent* OtherComponent)
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [MyComponent, MyComponentClass, &DesiredName]
168 Возвращает OtherComponent && OtherComponent != MyComponent && OtherComponent->GetUserName() == DesiredName
```

<a id="sym-872282"></a>

## SDMXPixelMappingHierarchyRow::OnNameTextCommited

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 184 · function

```
void SDMXPixelMappingHierarchyRow::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 184–200

```
186 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin();
187 Объявляет — UDMXPixelMappingBaseComponent* Component = Item.IsValid() ? Item->GetComponent() : nullptr;
188 Если (Toolkit.IsValid() && Component)
190   Объявляет — const FScopedTransaction RenameComponentTransaction(LOCTEXT("RenameComponentTransaction", "Rename Pixel Mapping Component"));
192   Вызывает Component->Modify()
193   Вызывает Component->SetUserName(InText.ToString())
196   Объявляет — const FName ObjectName = MakeObjectNameFromDisplayLabel(InText.ToString(), Component->GetFName());
197   Объявляет — const FName UniqueObjectName = MakeUniqueObjectName(Component->GetOuter(), Component->GetClass(), ObjectName);
198   Вызывает Component->Rename(*UniqueObjectName.ToString())
```

<a id="sym-872283"></a>

## SDMXPixelMappingHierarchyRow::OnRowDragDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 202 · function

```
FReply SDMXPixelMappingHierarchyRow::OnRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 202–224

```
205 Если (!WeakToolkit.IsValid())
207   Возвращает FReply::Unhandled()
210 Объявляет — const TSet<FDMXPixelMappingComponentReference>& SelectedComponents = WeakToolkit.Pin()->GetSelectedComponents();
211 Объявляет — TArray<TWeakObjectPtr<UDMXPixelMappingBaseComponent>> DraggedComponents;
212 Вызывает Algo::TransformIf(SelectedComponents, DraggedComponents, [](const FDMXPixelMappingComponentReference& ComponentReference) { return ComponentReference.IsValid(); }, [](const FDMXPixelMappingComponentReference& ComponentReference) { return ComponentReference.GetComponent(); } )
223 Возвращает FReply::Handled().BeginDragDrop(FDMXPixelMappingDragDropOp::New(WeakToolkit.Pin().ToSharedRef(), FVector2D::ZeroVector, DraggedComponents))
```

<a id="sym-872284"></a>

## SDMXPixelMappingHierarchyRow::OnRowDragDetected::__anon1c7422400302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 214 · function

```
SDMXPixelMappingHierarchyRow::OnRowDragDetected::__anon1c7422400302(const FDMXPixelMappingComponentReference& ComponentReference)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — []
215 Возвращает ComponentReference.IsValid()
```

<a id="sym-872285"></a>

## SDMXPixelMappingHierarchyRow::OnRowDragDetected::__anon1c7422400402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.cpp, строка 218 · function

```
SDMXPixelMappingHierarchyRow::OnRowDragDetected::__anon1c7422400402(const FDMXPixelMappingComponentReference& ComponentReference)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — []
219 Возвращает ComponentReference.GetComponent()
```

<a id="sym-872286"></a>

## SDMXPixelMappingHierarchyRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 23 · function

```
SDMXPixelMappingHierarchyRow::SLATE_BEGIN_ARGS(SDMXPixelMappingHierarchyRow)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-872287"></a>

## SDMXPixelMappingHierarchyRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 26 · prototype

```
SDMXPixelMappingHierarchyRow::SLATE_EVENT(FOnDragDetected,OnItemDragDetected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate executed when a row was dragged
```

<a id="sym-872288"></a>

## SDMXPixelMappingHierarchyRow::EnterRenameMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 34 · prototype

```
void SDMXPixelMappingHierarchyRow::EnterRenameMode()
```

[Разбор связанной реализации](symbols-0873.md#sym-872273)

Комментарий исходника

```
Starts editing the name of the component of this row
```

<a id="sym-872289"></a>

## SDMXPixelMappingHierarchyRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 38 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0873.md#sym-872274)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-872290"></a>

## SDMXPixelMappingHierarchyRow::GenerateEditorColorWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 42 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GenerateEditorColorWidget()
```

[Разбор связанной реализации](symbols-0873.md#sym-872275)

Комментарий исходника

```
Generates a widget to display the editor color
```

<a id="sym-872291"></a>

## SDMXPixelMappingHierarchyRow::GenerateComponentNameWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 45 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GenerateComponentNameWidget()
```

[Разбор связанной реализации](symbols-0873.md#sym-872277)

Комментарий исходника

```
Generates a widget to display the name
```

<a id="sym-872292"></a>

## SDMXPixelMappingHierarchyRow::GenerateFixtureIDWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 48 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GenerateFixtureIDWidget()
```

[Разбор связанной реализации](symbols-0873.md#sym-872278)

Комментарий исходника

```
Generates a widget to display the fixture ID
```

<a id="sym-872293"></a>

## SDMXPixelMappingHierarchyRow::GeneratePatchWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 51 · prototype

```
TSharedRef<SWidget> SDMXPixelMappingHierarchyRow::GeneratePatchWidget()
```

[Разбор связанной реализации](symbols-0873.md#sym-872279)

Комментарий исходника

```
Generates a widget to display the patch
```

<a id="sym-872294"></a>

## SDMXPixelMappingHierarchyRow::OnVerifyNameTextChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 54 · prototype

```
bool SDMXPixelMappingHierarchyRow::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0873.md#sym-872280)

Комментарий исходника

```
Called to verify the changed name in the related editable text block
```

<a id="sym-872295"></a>

## SDMXPixelMappingHierarchyRow::OnNameTextCommited

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 57 · prototype

```
void SDMXPixelMappingHierarchyRow::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0873.md#sym-872282)

Комментарий исходника

```
Called when text is committed on the node
```

<a id="sym-872296"></a>

## SDMXPixelMappingHierarchyRow::OnRowDragDetected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingHierarchyRow.h, строка 60 · prototype

```
FReply SDMXPixelMappingHierarchyRow::OnRowDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872283)

Комментарий исходника

```
Called when this row was dragged
```

<a id="sym-872297"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::~IDMXPixelMappingOutputComponentWidgetInterface

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 25 · function

```
UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::~IDMXPixelMappingOutputComponentWidgetInterface()
```

Передаёт управление RemoveFromCanvas без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает RemoveFromCanvas()
```

<a id="sym-872298"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::AddToCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 30 · function

```
void UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::AddToCanvas(const TSharedRef<SConstraintCanvas> & InCanvas)
```

AST · строки 30–49

```
32 Вызывает RemoveFromCanvas()
34 Записывает в ParentCanvas значение InCanvas
36 Операция — InCanvas->AddSlot() .ZOrder(0) .AutoSize(true) .Alignment(FVector2D::ZeroVector) .Offset_Lambda([this]() { const FVector2D Position = GetPosition(); return FMargin(Position.X, Position.Y); }) .Expose(Slot) [ AsWidget() ]
```

<a id="sym-872299"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::AddToCanvas::__anonfd196e0d0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 41 · function

```
UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::AddToCanvas::__anonfd196e0d0102()
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [this]
42 Объявляет — const FVector2D Position = GetPosition();
43 Возвращает FMargin(Position.X, Position.Y)
```

<a id="sym-872300"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::RemoveFromCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 51 · function

```
void UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::RemoveFromCanvas()
```

AST · строки 51–60

```
53 Если (ParentCanvas.IsValid() && Slot)
55   Вызывает ParentCanvas.Pin()->RemoveSlot(Slot->GetWidget())
58 Записывает в Slot значение nullptr
59 Вызывает ParentCanvas.Reset()
```

<a id="sym-872301"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 62 · function

```
void UE::DMX::SDMXPixelMappingOutputComponent::Construct(const FArguments & InArgs,const TSharedRef<FDMXPixelMappingToolkit> & InToolkit,TWeakObjectPtr<UDMXPixelMappingOutputComponent> InOutputComponent)
```

AST · строки 62–90

```
64 Записывает в WeakToolkit значение InToolkit
65 Записывает в Model значение MakeShared<FDMXPixelMappingOutputComponentModel>(InToolkit, InOutputComponent)
66 Если (!InOutputComponent.IsValid())
68   Завершает вызов без значения
71 Вызывает SetRenderTransform(TAttribute<TOptional<FSlateRenderTransform>>::CreateSP(this, &SDMXPixelMappingOutputComponent::GetRenderTransform))
72 Вызывает SetRenderTransformPivot(FVector2D(0.5, 0.5))
75 Операция — ChildSlot [ SNew(SBox) .WidthOverride_Lambda([this]() { return Model->GetSize().X; }) .HeightOverride_Lambda([this]() { return Model->GetSize().Y; }) [ SNew(SDMXPixelMappingOutputComponentText, InToolkit, InOutputComponent) ] ]
```

<a id="sym-872302"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::Construct::__anonfd196e0d0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 79 · function

```
UE::DMX::SDMXPixelMappingOutputComponent::Construct::__anonfd196e0d0202()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает Model->GetSize().X
```

<a id="sym-872303"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::Construct::__anonfd196e0d0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 83 · function

```
UE::DMX::SDMXPixelMappingOutputComponent::Construct::__anonfd196e0d0302()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Возвращает Model->GetSize().Y
```

<a id="sym-872304"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::Equals

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 92 · function

```
bool UE::DMX::SDMXPixelMappingOutputComponent::Equals(UDMXPixelMappingBaseComponent * Component) const
```

Возвращает результат Model->Equals с аргументами Component. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Model->Equals(Component)
```

<a id="sym-872305"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::GetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 97 · function

```
FVector2D UE::DMX::SDMXPixelMappingOutputComponent::GetPosition() const
```

Возвращает результат Model->GetPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Model->GetPosition()
```

<a id="sym-872306"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 102 · function

```
int32 UE::DMX::SDMXPixelMappingOutputComponent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 102–184

```
111 Если (!Model->ShouldDraw())
113   Возвращает LayerId
115 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
117 Объявляет — const FSlateBrush* BorderBrush = FDMXPixelMappingEditorStyle::Get().GetBrush("DMXPixelMappingEditor.ComponentBorder");
118 Объявляет — const FLinearColor Color = Model->GetColor();
120 Объявляет — const FVector2D Size = Model->GetSize();
123 Объявляет — TArray<FVector2D> BoxPoints { FVector2D::ZeroVector, FVector2D(0.0, Size.Y), Size, FVector2D(Size.X, 0.0), FVector2D::ZeroVector };
132 Объявляет — constexpr bool bAntialias = true;
133 Объявляет — constexpr float BoxLineThickness = 2.f;
134 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), BoxPoints, ESlateDrawEffect::None, Color, bAntialias, BoxLineThickness)
145 Объявляет — const UDMXPixelMappingEditorSettings* Settings = GetDefault<UDMXPixelMappingEditorSettings>();
146 Если (Model->ShouldDrawPivot())
148   Объявляет — const float PivotLength = FMath::Min(Size.X / 16.0, Size.Y / 16.0);
149   Объявляет — TArray<FVector2D> PivotPointsX { FVector2D(Size.X / 2.0, Size.Y / 2.0), FVector2D(Size.X / 2.0 + PivotLength, Size.Y / 2.0) };
155   Объявляет — TArray<FVector2D> PivotPointsY { FVector2D(Size.X / 2.0, Size.Y / 2.0), FVector2D(Size.X / 2.0, Size.Y / 2.0 - PivotLength) };
161   Объявляет — constexpr float PivotLineThickness = 1.f;
162   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), PivotPointsX, ESlateDrawEffect::None, FLinearColor::Red, bAntialias, PivotLineThickness)
172   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), PivotPointsY, ESlateDrawEffect::None, FLinearColor::Green, bAntialias, PivotLineThickness)
183 Возвращает LayerId + 1
```

<a id="sym-872307"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::GetRenderTransform

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.cpp, строка 186 · function

```
TOptional<FSlateRenderTransform> UE::DMX::SDMXPixelMappingOutputComponent::GetRenderTransform() const
```

AST · строки 186–191

```
188 Объявляет — const FQuat2D Quaternion = Model->GetQuaternion();
190 Возвращает FSlateRenderTransform(Quaternion, FVector2D::ZeroVector)
```

<a id="sym-872308"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::~IDMXPixelMappingOutputComponentWidgetInterface

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 25 · prototype

```
UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::~IDMXPixelMappingOutputComponentWidgetInterface()
```

[Разбор связанной реализации](symbols-0873.md#sym-872297)

Комментарий исходника

```
Destructor
```

<a id="sym-872309"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::AddToCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 28 · prototype

```
void UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::AddToCanvas(const TSharedRef<SConstraintCanvas> & InCanvas)
```

[Разбор связанной реализации](symbols-0873.md#sym-872298)

Комментарий исходника

```
Adds the widgets to a canvas. If it already resides in a canvas it is removed from that first.
```

<a id="sym-872310"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::RemoveFromCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 31 · prototype

```
void UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::RemoveFromCanvas()
```

[Разбор связанной реализации](symbols-0873.md#sym-872300)

Комментарий исходника

```
Removes the widget from the canvas, if it was added to one.
```

<a id="sym-872311"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::AsWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 34 · prototype

```
TSharedRef<SWidget> UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::AsWidget()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872312"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::Equals

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 37 · prototype

```
bool UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::Equals(UDMXPixelMappingBaseComponent * Component) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872313"></a>

## UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::GetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 41 · prototype

```
FVector2D UE::DMX::IDMXPixelMappingOutputComponentWidgetInterface::GetPosition() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872314"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 58 · function

```
UE::DMX::SDMXPixelMappingOutputComponent::SLATE_BEGIN_ARGS(SDMXPixelMappingOutputComponent)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-872315"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 61 · prototype

```
UE::DMX::SDMXPixelMappingOutputComponent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-872316"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::AsWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 67 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPixelMappingOutputComponent::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает AsShared()
```

<a id="sym-872317"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::Equals

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 68 · prototype

```
bool UE::DMX::SDMXPixelMappingOutputComponent::Equals(UDMXPixelMappingBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872304)

<a id="sym-872318"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::GetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 71 · prototype

```
FVector2D UE::DMX::SDMXPixelMappingOutputComponent::GetPosition() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872305)

<a id="sym-872319"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 75 · prototype

```
int32 UE::DMX::SDMXPixelMappingOutputComponent::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872306)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-872320"></a>

## UE::DMX::SDMXPixelMappingOutputComponent::GetRenderTransform

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponent.h, строка 80 · prototype

```
TOptional<FSlateRenderTransform> UE::DMX::SDMXPixelMappingOutputComponent::GetRenderTransform() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872307)

Комментарий исходника

```
Returns the render transform for this widget
```

<a id="sym-872321"></a>

## SDMXPixelMappingOutputComponentText::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.cpp, строка 13 · function

```
void SDMXPixelMappingOutputComponentText::Construct(const FArguments & InArgs,const TSharedRef<FDMXPixelMappingToolkit> & InToolkit,TWeakObjectPtr<UDMXPixelMappingOutputComponent> OutputComponent)
```

AST · строки 13–26

```
15 Если (!OutputComponent.IsValid())
17   Завершает вызов без значения
20 Записывает в WeakToolkit значение InToolkit
21 Записывает в Model значение MakeShared<UE::DMX::FDMXPixelMappingOutputComponentModel>(InToolkit, OutputComponent)
24 Объявляет — const EWidgetClipping WidgetClipping = Model->ShouldDrawNameAbove() ? EWidgetClipping::Inherit : EWidgetClipping::ClipToBoundsAlways;
25 Вызывает SetClipping(WidgetClipping)
```

<a id="sym-872322"></a>

## SDMXPixelMappingOutputComponentText::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.cpp, строка 28 · function

```
int32 SDMXPixelMappingOutputComponentText::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 28–61

```
37 Если (!Model->ShouldDraw())
39   Возвращает LayerId
41 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
44 Объявляет — const FVector2f Scale = AllottedGeometry.GetAccumulatedRenderTransform().GetMatrix().GetScale().GetVector();
45 Если (Model->ShouldDrawName())
47   Вызывает OnPaintComponentName(Args, AllottedGeometry, OutDrawElements, LayerId, Scale)
50 Если (Model->ShouldDrawCellID())
52   Вызывает OnPaintCellID(Args, AllottedGeometry, OutDrawElements, LayerId, Scale)
55 Если (Model->ShouldDrawPatchInfo())
57   Вызывает OnPaintPatchInfo(Args, AllottedGeometry, OutDrawElements, LayerId, Scale)
60 Возвращает LayerId + 1
```

<a id="sym-872323"></a>

## SDMXPixelMappingOutputComponentText::OnPaintComponentName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.cpp, строка 63 · function

```
void SDMXPixelMappingOutputComponentText::OnPaintComponentName(const FPaintArgs & Args,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FVector2f & Scale) const
```

AST · строки 63–88

```
65 Объявляет — const float Margin = 8.f / Scale.Y;
66 Объявляет — const FVector2f LocalSize = AllottedGeometry.GetLocalSize();
69 Объявляет — const float ScaledFontSize = GetFontSize() / Scale.Y;
72 Объявляет — const float MaxFontSize = LocalSize.Y - ScaledFontSize;
73 Объявляет — const float ClampedFontSize = FMath::Clamp(ScaledFontSize, UE_DELTA, MaxFontSize);
75 Объявляет — const float OffsetX = Margin;
76 Объявляет — const float OffsetY = Model->ShouldDrawNameAbove() ? -ScaledFontSize * 1.5f : Margin;
78 Объявляет — const FSlateLayoutTransform LayoutTransform(FVector2f(OffsetX, OffsetY));
80 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(LayoutTransform), Model->GetName(), FCoreStyle::GetDefaultFontStyle("Regular", ClampedFontSize), ESlateDrawEffect::None, FLinearColor::White.CopyWithNewOpacity(.8f))
```

<a id="sym-872324"></a>

## SDMXPixelMappingOutputComponentText::OnPaintCellID

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.cpp, строка 90 · function

```
void SDMXPixelMappingOutputComponentText::OnPaintCellID(const FPaintArgs & Args,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FVector2f & Scale) const
```

AST · строки 90–118

```
92 Объявляет — const float Margin = 8.f / Scale.Y;
93 Объявляет — const FVector2f LocalSize = AllottedGeometry.GetLocalSize();
96 Объявляет — const float ScaledFontSize = GetFontSize() / Scale.Y;
99 Объявляет — const float MaxFontSize = LocalSize.Y - ScaledFontSize - Margin * 2.f;
100 Объявляет — const float ClampedFontSize = FMath::Clamp(ScaledFontSize, UE_DELTA, MaxFontSize);
102 Объявляет — const FText CellIDText = Model->GetCellIDText();
103 Объявляет — const FSlateFontInfo Font = FCoreStyle::GetDefaultFontStyle("Regular", ScaledFontSize);
105 Объявляет — const TSharedRef<FSlateFontMeasure>& FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
106 Объявляет — const FVector2D TextSize = FontMeasureService->Measure(CellIDText, Font) / Scale;
108 Объявляет — const FSlateLayoutTransform LayoutTransform(FVector2f(LocalSize.X / 2.f - TextSize.X, LocalSize.Y / 2.f - TextSize.Y));
110 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(LayoutTransform), Model->GetCellIDText(), Font, ESlateDrawEffect::None, FLinearColor::White.CopyWithNewOpacity(.6f))
```

<a id="sym-872325"></a>

## SDMXPixelMappingOutputComponentText::OnPaintPatchInfo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.cpp, строка 120 · function

```
void SDMXPixelMappingOutputComponentText::OnPaintPatchInfo(const FPaintArgs & Args,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FVector2f & Scale) const
```

AST · строки 120–157

```
122 Объявляет — const float Margin = 8.f / Scale.Y;
123 Объявляет — const float LocalSizeY = AllottedGeometry.GetLocalSize().Y;
126 Объявляет — const float ScaledFontSize = GetFontSize() / Scale.Y;
127 Объявляет — const float LineSpacing = 4.f / Scale.Y;
130 Объявляет — const float MaxFontSize = LocalSizeY - ScaledFontSize * 2.f - LineSpacing - Margin * 2.f;
131 Объявляет — const float ClampedFontSize = FMath::Clamp(ScaledFontSize, UE_DELTA, MaxFontSize);
134 Объявляет — const float FixtureIDTextOffsetY = LocalSizeY - ClampedFontSize * 2.f - Margin - LineSpacing;
135 Объявляет — const FSlateLayoutTransform FixtureIDLayoutTransform(FVector2f(Margin, FixtureIDTextOffsetY));
137 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FixtureIDLayoutTransform), Model->GetFixtureIDText(), FCoreStyle::GetDefaultFontStyle("Regular", ClampedFontSize), ESlateDrawEffect::None, FLinearColor::Green.CopyWithNewOpacity(.8f))
146 Объявляет — const float AddressesTextOffsetY = LocalSizeY - ClampedFontSize - Margin;
147 Объявляет — const FSlateLayoutTransform AddressesLayoutTransform(FVector2f(Margin, AddressesTextOffsetY));
149 Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(AddressesLayoutTransform), Model->GetAddressesText(), FCoreStyle::GetDefaultFontStyle("Regular", ClampedFontSize), ESlateDrawEffect::None, FLinearColor::Green.CopyWithNewOpacity(.8f))
```

<a id="sym-872326"></a>

## SDMXPixelMappingOutputComponentText::GetFontSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.cpp, строка 159 · function

```
uint8 SDMXPixelMappingOutputComponentText::GetFontSize() const
```

AST · строки 159–168

```
161 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
162 Если (PixelMapping)
164   Возвращает PixelMapping->ComponentLabelFontSize
167 Возвращает 8
```

<a id="sym-872327"></a>

## SDMXPixelMappingOutputComponentText::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.h, строка 19 · function

```
SDMXPixelMappingOutputComponentText::SLATE_BEGIN_ARGS(SDMXPixelMappingOutputComponentText)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-872328"></a>

## SDMXPixelMappingOutputComponentText::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.h, строка 22 · prototype

```
SDMXPixelMappingOutputComponentText::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-872329"></a>

## SDMXPixelMappingOutputComponentText::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.h, строка 35 · prototype

```
int32 SDMXPixelMappingOutputComponentText::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872322)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-872330"></a>

## SDMXPixelMappingOutputComponentText::OnPaintComponentName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.h, строка 40 · prototype

```
void SDMXPixelMappingOutputComponentText::OnPaintComponentName(const FPaintArgs & Args,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FVector2f & Scale) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872323)

Комментарий исходника

```
Helper to paint the component name
```

<a id="sym-872331"></a>

## SDMXPixelMappingOutputComponentText::OnPaintCellID

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.h, строка 43 · prototype

```
void SDMXPixelMappingOutputComponentText::OnPaintCellID(const FPaintArgs & Args,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FVector2f & Scale) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872324)

Комментарий исходника

```
Helper to paint the cell ID
```

<a id="sym-872332"></a>

## SDMXPixelMappingOutputComponentText::OnPaintPatchInfo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.h, строка 46 · prototype

```
void SDMXPixelMappingOutputComponentText::OnPaintPatchInfo(const FPaintArgs & Args,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FVector2f & Scale) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872325)

Комментарий исходника

```
Helper to paint the patch info
```

<a id="sym-872333"></a>

## SDMXPixelMappingOutputComponentText::GetFontSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingOutputComponentText.h, строка 49 · prototype

```
uint8 SDMXPixelMappingOutputComponentText::GetFontSize() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872326)

Комментарий исходника

```
Returns the current font size
```

<a id="sym-872334"></a>

## SDMXPixelMappingPreviewViewport::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.cpp, строка 15 · function

```
void SDMXPixelMappingPreviewViewport::Construct(const FArguments & InArgs,TWeakPtr<FDMXPixelMappingToolkit> InWeakToolkit)
```

AST · строки 15–36

```
17 Записывает в WeakToolkit значение InWeakToolkit
19 Операция — ChildSlot [ SNew(SBox) .Visibility(EVisibility::HitTestInvisible) .Padding(this, &SDMXPixelMappingPreviewViewport::GetPaddingGraphSpace) .WidthOverride(this, &SDMXPixelMappingPreviewViewport::GetWidthGraphSpace) .HeightOverride(this, &SDMXPixelMappingPreviewViewport::GetHeightGraphSpace) [ SAssignNew(ViewportWidget, SViewport) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .EnableGammaCorrection(false) .ShowEffectWhenDisabled(false) ] ]
34 Записывает в ViewportClient значение MakeShared<FDMXPixelMappingPreviewViewportClient>(InWeakToolkit, SharedThis(this))
35 Записывает в Viewport значение FDMXPixelMappingSceneViewport::Create(ViewportClient, ViewportWidget)
```

<a id="sym-872335"></a>

## SDMXPixelMappingPreviewViewport::GetWidthGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.cpp, строка 38 · function

```
FOptionalSize SDMXPixelMappingPreviewViewport::GetWidthGraphSpace() const
```

AST · строки 38–49

```
40 Если (ViewportClient->IsDrawingVisibleRectOnly())
42   Возвращает ViewportClient->GetVisibleTextureBoxGraphSpace().Max.X
44 Иначе
44   Если (UTexture* InputTexture = GetInputTexture())
46     Возвращает InputTexture->GetSurfaceWidth()
48 Возвращает FOptionalSize()
```

<a id="sym-872336"></a>

## SDMXPixelMappingPreviewViewport::GetHeightGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.cpp, строка 51 · function

```
FOptionalSize SDMXPixelMappingPreviewViewport::GetHeightGraphSpace() const
```

AST · строки 51–62

```
53 Если (ViewportClient->IsDrawingVisibleRectOnly())
55   Возвращает ViewportClient->GetVisibleTextureBoxGraphSpace().Max.Y
57 Иначе
57   Если (UTexture* InputTexture = GetInputTexture())
59     Возвращает InputTexture->GetSurfaceHeight()
61 Возвращает FOptionalSize()
```

<a id="sym-872337"></a>

## SDMXPixelMappingPreviewViewport::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.cpp, строка 64 · function

```
void SDMXPixelMappingPreviewViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление Viewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Viewport->Invalidate()
```

<a id="sym-872338"></a>

## SDMXPixelMappingPreviewViewport::GetPaddingGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.cpp, строка 69 · function

```
FMargin SDMXPixelMappingPreviewViewport::GetPaddingGraphSpace() const
```

AST · строки 69–77

```
71 Если (ViewportClient->IsDrawingVisibleRectOnly())
73   Возвращает FMargin(ViewportClient->GetVisibleTextureBoxGraphSpace().Min.X, ViewportClient->GetVisibleTextureBoxGraphSpace().Min.Y, 0.0, 0.0)
76 Возвращает FMargin(0.f)
```

<a id="sym-872339"></a>

## SDMXPixelMappingPreviewViewport::GetInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.cpp, строка 79 · function

```
UTexture * SDMXPixelMappingPreviewViewport::GetInputTexture() const
```

AST · строки 79–84

```
81 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetActiveRendererComponent() : nullptr;
83 Возвращает RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr
```

<a id="sym-872340"></a>

## SDMXPixelMappingPreviewViewport::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 21 · function

```
SDMXPixelMappingPreviewViewport::SLATE_BEGIN_ARGS(SDMXPixelMappingPreviewViewport)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-872341"></a>

## SDMXPixelMappingPreviewViewport::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 30 · prototype

```
void SDMXPixelMappingPreviewViewport::Construct(const FArguments & InArgs,TWeakPtr<FDMXPixelMappingToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0873.md#sym-872334)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
```

<a id="sym-872342"></a>

## SDMXPixelMappingPreviewViewport::GetViewport

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 32 · function

```
TSharedPtr<FSceneViewport> SDMXPixelMappingPreviewViewport::GetViewport() const
```

AST · строки 32–32

```
32 Возвращает Viewport
```

<a id="sym-872343"></a>

## SDMXPixelMappingPreviewViewport::GetViewportWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 34 · function

```
TSharedPtr<SViewport> SDMXPixelMappingPreviewViewport::GetViewportWidget() const
```

AST · строки 34–34

```
34 Возвращает ViewportWidget
```

<a id="sym-872344"></a>

## SDMXPixelMappingPreviewViewport::GetWidthGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 37 · prototype

```
FOptionalSize SDMXPixelMappingPreviewViewport::GetWidthGraphSpace() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872335)

Комментарий исходника

```
Returns the texture width, in graph space
```

<a id="sym-872345"></a>

## SDMXPixelMappingPreviewViewport::GetHeightGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 40 · prototype

```
FOptionalSize SDMXPixelMappingPreviewViewport::GetHeightGraphSpace() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872336)

Комментарий исходника

```
Returns the texture height, in graph space
```

<a id="sym-872346"></a>

## SDMXPixelMappingPreviewViewport::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 44 · prototype

```
void SDMXPixelMappingPreviewViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0873.md#sym-872337)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-872347"></a>

## SDMXPixelMappingPreviewViewport::GetPaddingGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 49 · prototype

```
FMargin SDMXPixelMappingPreviewViewport::GetPaddingGraphSpace() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872338)

Комментарий исходника

```
Returns the padding of content, in graph space
```

<a id="sym-872348"></a>

## SDMXPixelMappingPreviewViewport::GetInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingPreviewViewport.h, строка 52 · prototype

```
UTexture * SDMXPixelMappingPreviewViewport::GetInputTexture() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872339)

Комментарий исходника

```
Returns the input texture currently in use
```

<a id="sym-872349"></a>

## SDMXPixelMappingRuler::FScrubRangeToScreen::FScrubRangeToScreen

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 29 · function

```
SDMXPixelMappingRuler::FScrubRangeToScreen::FScrubRangeToScreen(TRange<float> InViewInput,const float InRulerLengthSlateUnits)
```

AST · строки 29–40

```
31 Записывает в RulerLengthSlateUnits значение InRulerLengthSlateUnits
33 Записывает в ViewInput значение InViewInput
34 Записывает в ViewInputRange значение ViewInput.Size<float>()
35 Записывает в PixelsPerInput значение ViewInputRange > 0 ? ( RulerLengthSlateUnits / ViewInputRange ) : 0
39 Записывает в PixelsPerInput значение FMath::RoundToFloat(PixelsPerInput * 10000.0f) / 10000.0f
```

<a id="sym-872350"></a>

## SDMXPixelMappingRuler::FScrubRangeToScreen::LocalXToInput

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 43 · function

```
float SDMXPixelMappingRuler::FScrubRangeToScreen::LocalXToInput(float ScreenX) const
```

AST · строки 43–48

```
45 Объявляет — float LocalX = ScreenX;
46 Объявляет — float PixelsPerInput_Local = FMath::IsNearlyZero(PixelsPerInput) ? KINDA_SMALL_NUMBER : PixelsPerInput;
47 Возвращает ( LocalX / PixelsPerInput_Local ) + ViewInput.GetLowerBoundValue()
```

<a id="sym-872351"></a>

## SDMXPixelMappingRuler::FScrubRangeToScreen::InputToLocalX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 51 · function

```
float SDMXPixelMappingRuler::FScrubRangeToScreen::InputToLocalX(float Input) const
```

AST · строки 51–54

```
53 Возвращает ( Input - ViewInput.GetLowerBoundValue() ) * PixelsPerInput
```

<a id="sym-872352"></a>

## GetNextSpacing

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 84 · function

```
float GetNextSpacing(uint32 CurrentStep)
```

AST · строки 84–96

```
86 Если (CurrentStep & 0x01)
89   Возвращает FMath::Pow( 10.f, 0.5f*((float)(CurrentStep-1)) + 1.f )
91 Иначе
94   Возвращает 0.5f * FMath::Pow( 10.f, 0.5f*((float)(CurrentStep)) + 1.f )
```

<a id="sym-872353"></a>

## SDMXPixelMappingRuler::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 101 · function

```
void SDMXPixelMappingRuler::Construct(const SDMXPixelMappingRuler::FArguments & InArgs)
```

AST · строки 101–108

```
103 Записывает в Orientation значение InArgs._Orientation
104 Записывает в AbsoluteOrigin значение FVector2D(0, 0)
105 Записывает в SlateToUnitScale значение 1
107 Записывает в MouseButtonDownHandler значение InArgs._OnMouseButtonDown
```

<a id="sym-872354"></a>

## SDMXPixelMappingRuler::DetermineOptimalSpacing

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 110 · function

```
float SDMXPixelMappingRuler::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

AST · строки 110–127

```
112 Если (InPixelsPerInput == 0.0f)
113   Возвращает MinTickSpacing
115 Объявляет — uint32 CurStep = 0;
118 Объявляет — float Spacing = MinTickSpacing;
120 Цикл с условием — while( Spacing * InPixelsPerInput < MinTick )
122   Записывает в Spacing значение MinTickSpacing * GetNextSpacing( CurStep )
123   Операция — CurStep++
126 Возвращает Spacing
```

<a id="sym-872355"></a>

## SDMXPixelMappingRuler::SetRuling

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 129 · function

```
void SDMXPixelMappingRuler::SetRuling(FVector2D InAbsoluteOrigin,float InSlateToUnitScale)
```

AST · строки 129–133

```
131 Записывает в AbsoluteOrigin значение InAbsoluteOrigin
132 Записывает в SlateToUnitScale значение InSlateToUnitScale
```

<a id="sym-872356"></a>

## SDMXPixelMappingRuler::SetCursor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 135 · function

```
void SDMXPixelMappingRuler::SetCursor(TOptional<FVector2D> InAbsoluteCursor)
```

Выполняет присваивание AbsoluteCursor из InAbsoluteCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в AbsoluteCursor значение InAbsoluteCursor
```

<a id="sym-872357"></a>

## SDMXPixelMappingRuler::DrawTicks

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 140 · function

```
int32 SDMXPixelMappingRuler::DrawTicks(FSlateWindowElementList & OutDrawElements,const struct FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 140–284

```
142 Объявляет — const float Spacing = DetermineOptimalSpacing( RangeToScreen.PixelsPerInput, ScrubConstants::MinPixelsPerDisplayTick, ScrubConstants::MinDisplayTickSpacing );
146 Объявляет — const int32 Divider = 10;
148 Объявляет — const int32 HalfDivider = Divider / 2;
150 Объявляет — int32 OffsetNum = FMath::FloorToInt(RangeToScreen.ViewInput.GetLowerBoundValue() / Spacing);
152 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 7);
154 Объявляет — TArray<FVector2D> LinePoints;
155 Вызывает LinePoints.AddUninitialized(2)
158 Объявляет — const bool bAntiAliasLines = false;
160 Объявляет — float Number = 0;
161 Цикл с условием — while ( ( Number = OffsetNum*Spacing ) < RangeToScreen.ViewInput.GetUpperBoundValue() )
164   Объявляет — float XPos = RangeToScreen.InputToLocalX(Number);
165   Объявляет — uint32 AbsOffsetNum = FMath::Abs(OffsetNum);
167   Если ( AbsOffsetNum % Divider == 0 )
169     Объявляет — FVector2D Offset = Orientation == Orient_Horizontal ? FVector2D(XPos, InArgs.TickOffset) : FVector2D(InArgs.TickOffset, XPos);
170     Объявляет — FVector2D TickSize = Orientation == Orient_Horizontal ? FVector2D(1.0f, InArgs.MajorTickHeight) : FVector2D(InArgs.MajorTickHeight, 1.0f);
172     Записывает в LinePoints[0] значение FVector2D(1.0f, 1.0f)
173     Записывает в LinePoints[1] значение TickSize
176     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
186     Если ( !InArgs.bOnlyDrawMajorTicks )
188       Объявляет — float TextNumber = FMath::Abs(Number);
190       Объявляет — FString FrameString = Spacing == ScrubConstants::MinDisplayTickSpacing ? FString::Printf(TEXT("%.1f"), TextNumber) : FString::Printf(TEXT("%.0f"), TextNumber);
193       Если ( Orientation == Orient_Vertical )
195         Цикл — for ( int32 CharIndex = 0; CharIndex < FrameString.Len() - 1; CharIndex += 2 )
197           Вызывает FrameString.InsertAt(CharIndex + 1, '\n')
202       Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
203       Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
204       Объявляет — FVector2D TextOffset = Orientation == Orient_Horizontal ? FVector2D(XPos - ( TextSize.X*0.5f ), FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().Y - ( InArgs.MajorTickHeight + TextSize.Y ))) : FVector2D(FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().X - ( InArgs.MajorTickHeight + TextSize.X )), XPos - ( TextSize.Y*0.5f ));
209       Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TextSize, FSlateLayoutTransform(TextOffset) ), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TextColor )
220   Иначе
220     Если ( !InArgs.bOnlyDrawMajorTicks )
223       Объявляет — const float MinorTickHeight = AbsOffsetNum % HalfDivider == 0 ? 7.0f : 4.0f;
225       Объявляет — FVector2D Offset = Orientation == Orient_Horizontal ? FVector2D(XPos, FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().Y - MinorTickHeight)) : FVector2D(FMath::Abs(InArgs.AllottedGeometry.GetLocalSize().X - MinorTickHeight), XPos);
226       Объявляет — FVector2D TickSize = Orientation == Orient_Horizontal ? FVector2D(1, MinorTickHeight) : FVector2D(MinorTickHeight, 1);
228       Записывает в LinePoints[0] значение FVector2D(1.0f,1.0f)
229       Записывает в LinePoints[1] значение TickSize
232       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
243   Операция — ++OffsetNum
248 Записывает в LinePoints[0] значение Orientation == Orient_Horizontal ? FVector2D(0, InArgs.AllottedGeometry.Size.Y) : FVector2D(InArgs.AllottedGeometry.Size.X, 0)
249 Записывает в LinePoints[1] значение FVector2D(InArgs.AllottedGeometry.Size.X, InArgs.AllottedGeometry.Size.Y)
252 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry(), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAliasLines )
264 Если ( AbsoluteCursor.IsSet() )
266   Объявляет — FVector2D LocalCursor = InArgs.AllottedGeometry.AbsoluteToLocal(AbsoluteCursor.GetValue());
268   Записывает в LinePoints[0] значение Orientation == Orient_Horizontal ? FVector2D(LocalCursor.X, 0) : FVector2D(0, LocalCursor.Y)
269   Записывает в LinePoints[1] значение Orientation == Orient_Horizontal ? FVector2D(LocalCursor.X, InArgs.AllottedGeometry.Size.Y) : FVector2D(InArgs.AllottedGeometry.Size.X, LocalCursor.Y)
272   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry(), LinePoints, InArgs.DrawEffects, FLinearColor(FColor(0x19, 0xD1, 0x19)), bAntiAliasLines )
283 Возвращает InArgs.StartLayer
```

<a id="sym-872358"></a>

## SDMXPixelMappingRuler::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 286 · function

```
int32 SDMXPixelMappingRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 286–331

```
288 Объявляет — const bool bEnabled = bParentEnabled;
289 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
291 Объявляет — static const FSlateBrush* WhiteBrush = FCoreStyle::Get().GetBrush("GenericWhiteBox");
294 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), WhiteBrush, DrawEffects, FLinearColor(FColor(48,48,48)) )
303 Объявляет — FVector2D LocalOrigin = AllottedGeometry.AbsoluteToLocal(AbsoluteOrigin);
305 Объявляет — float Scale = SlateToUnitScale < ScrubConstants::MinDisplayTickSpacing ? ScrubConstants::MinDisplayTickSpacing : SlateToUnitScale;
307 Объявляет — float Origin = Orientation == Orient_Horizontal ? LocalOrigin.X : LocalOrigin.Y;
308 Объявляет — float Min = 0 - ( Origin * SlateToUnitScale );
309 Объявляет — float Max = Orientation == Orient_Horizontal ? AllottedGeometry.Size.X : AllottedGeometry.Size.Y;
310 Записывает в Max значение (Max - Origin) * SlateToUnitScale
312 Объявляет — TRange<float> LocalViewRange(Min, Max);
313 Объявляет — FScrubRangeToScreen RangeToScreen(LocalViewRange, Orientation == Orient_Horizontal ? AllottedGeometry.GetLocalSize().X : AllottedGeometry.GetLocalSize().Y);
315 Объявляет — const float MajorTickHeight = 9.0f;
317 Объявляет — FDrawTickArgs TickArgs;
318 Записывает в TickArgs.AllottedGeometry значение AllottedGeometry
319 Записывает в TickArgs.bOnlyDrawMajorTicks значение false
320 Записывает в TickArgs.TickColor значение FLinearColor(FColor(97, 97, 97))
321 Записывает в TickArgs.TextColor значение FLinearColor(FColor(165, 165, 165))
322 Записывает в TickArgs.ClippingRect значение MyCullingRect
323 Записывает в TickArgs.DrawEffects значение DrawEffects
324 Записывает в TickArgs.StartLayer значение LayerId + 1
325 Записывает в TickArgs.TickOffset значение Orientation == Orient_Horizontal ? FMath::Abs(AllottedGeometry.GetLocalSize().Y - MajorTickHeight) : FMath::Abs(AllottedGeometry.GetLocalSize().X - MajorTickHeight)
326 Записывает в TickArgs.MajorTickHeight значение MajorTickHeight
328 Записывает в LayerId значение DrawTicks(OutDrawElements, RangeToScreen, TickArgs)
330 Возвращает LayerId
```

<a id="sym-872359"></a>

## SDMXPixelMappingRuler::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 333 · function

```
FReply SDMXPixelMappingRuler::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 333–345

```
335 Если ( MouseButtonDownHandler.IsBound() )
338   Возвращает MouseButtonDownHandler.Execute(MyGeometry, MouseEvent)
340 Иначе
343   Возвращает FReply::Unhandled()
```

<a id="sym-872360"></a>

## SDMXPixelMappingRuler::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 347 · function

```
FReply SDMXPixelMappingRuler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает FReply::Unhandled()
```

<a id="sym-872361"></a>

## SDMXPixelMappingRuler::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 352 · function

```
FReply SDMXPixelMappingRuler::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает FReply::Unhandled()
```

<a id="sym-872362"></a>

## SDMXPixelMappingRuler::ComputeDesiredSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 357 · function

```
FVector2D SDMXPixelMappingRuler::ComputeDesiredSize(float) const
```

AST · строки 357–360

```
359 Возвращает Orientation == Orient_Horizontal ? FVector2D(100, 18) : FVector2D(18, 100)
```

<a id="sym-872363"></a>

## SDMXPixelMappingRuler::OnMouseWheel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.cpp, строка 362 · function

```
FReply SDMXPixelMappingRuler::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает FReply::Unhandled()
```

<a id="sym-872364"></a>

## SDMXPixelMappingRuler::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 19 · function

```
SDMXPixelMappingRuler::SLATE_BEGIN_ARGS(SDMXPixelMappingRuler)
```

AST · строки 19–24

```
20 Инициализирует — : _Orientation(Orient_Horizontal) , _OnMouseButtonDown()
23 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-872365"></a>

## SDMXPixelMappingRuler::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 26 · prototype

```
SDMXPixelMappingRuler::SLATE_ARGUMENT(EOrientation,Orientation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-872366"></a>

## SDMXPixelMappingRuler::DetermineOptimalSpacing

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 49 · prototype

```
float SDMXPixelMappingRuler::DetermineOptimalSpacing(float InPixelsPerInput,uint32 MinTick,float MinTickSpacing) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872354)

Комментарий исходника

```
Determines the optimal spacing between tick marks in the slider for a given pixel density
Increments until a minimum amount of slate units specified by MinTick is reached

@param InPixelsPerInput	The density of pixels between each input
@param MinTick			The minimum slate units per tick allowed
@param MinTickSpacing	The minimum tick spacing in time units allowed
@return the optimal spacing in time units
```

<a id="sym-872367"></a>

## SDMXPixelMappingRuler::SetRuling

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 58 · prototype

```
void SDMXPixelMappingRuler::SetRuling(FVector2D AbsoluteOrigin,float SlateToUnitScale)
```

[Разбор связанной реализации](symbols-0873.md#sym-872355)

Комментарий исходника

```
Sets the rules to use when rendering the ruler.

@param AbsoluteOrigin The origin of the ruler in absolute window space.
@param SlateToUnitScale The scaler applied to slate units to get the same number 
of units currently being displayed by the rule marks.
```

<a id="sym-872368"></a>

## SDMXPixelMappingRuler::SetCursor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 65 · prototype

```
void SDMXPixelMappingRuler::SetCursor(TOptional<FVector2D> AbsoluteCursor)
```

[Разбор связанной реализации](symbols-0873.md#sym-872356)

Комментарий исходника

```
Sets the cursor position in window absolute space.

@param AbsoluteCursor The position of the cursor in absolute window space.
```

<a id="sym-872369"></a>

## SDMXPixelMappingRuler::ComputeDesiredSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 69 · prototype

```
FVector2D SDMXPixelMappingRuler::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872362)

Комментарий исходника

```
SWidget interface
```

<a id="sym-872370"></a>

## SDMXPixelMappingRuler::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 70 · prototype

```
int32 SDMXPixelMappingRuler::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872358)

<a id="sym-872371"></a>

## SDMXPixelMappingRuler::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 71 · prototype

```
FReply SDMXPixelMappingRuler::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872359)

<a id="sym-872372"></a>

## SDMXPixelMappingRuler::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 72 · prototype

```
FReply SDMXPixelMappingRuler::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872360)

<a id="sym-872373"></a>

## SDMXPixelMappingRuler::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 73 · prototype

```
FReply SDMXPixelMappingRuler::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872361)

<a id="sym-872374"></a>

## SDMXPixelMappingRuler::OnMouseWheel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 74 · prototype

```
FReply SDMXPixelMappingRuler::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872363)

<a id="sym-872375"></a>

## SDMXPixelMappingRuler::DrawTicks

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingRuler.h, строка 82 · prototype

```
int32 SDMXPixelMappingRuler::DrawTicks(FSlateWindowElementList & OutDrawElements,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872357)

Комментарий исходника

```
Draws the ticks on the track
```

<a id="sym-872376"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 23 · function

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::Construct(const FArguments & InArgs,const TSharedRef<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 23–145

```
25 Записывает в WeakToolkit значение InToolkit
27 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .Padding(12.f) [ SNew(SGridPanel) // Enable grid snapping + SGridPanel::Slot(0, 0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f) [ SNew(STextBlock) .Text(LOCTEXT("SnapGridEnabledLabel", "Enable Grid Snapping")) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) ] + SGridPanel::Slot(1, 0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(InArgs._IsChecked) .OnCheckStateChanged(InArgs._OnCheckStateChanged) ] // Num Rows + SGridPanel::Slot(0, 1) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f) [ SNew(STextBlock) .Text(LOCTEXT("SnapGridColumnsLabel", "Num Columns (X)")) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .IsEnabled(this, &SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled) ] + SGridPanel::Slot(1, 1) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .MinDesiredValueWidth(60.f) .AllowSpin(true) .MinValue(1) .MaxValue(32768) .MinSliderValue(1) .MaxSliderValue(512) .Value(this, &SDMXPixelMappingSnapGridMenu::GetColumns) .OnValueChanged(this, &SDMXPixelMappingSnapGridMenu::OnColumnsEdited) .IsEnabled(this, &SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled) ] // Num Columns + SGridPanel::Slot(0, 2) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f) [ SNew(STextBlock) .Text(LOCTEXT("SnapGridRowsLabel", "Num Rows (Y)")) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .IsEnabled(this, &SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled) ] + SGridPanel::Slot(1, 2) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .MinDesiredValueWidth(60.f) .AllowSpin(true) .MinValue(1) .MaxValue(32768) .MinSliderValue(1) .MaxSliderValue(512) .Value(this, &SDMXPixelMappingSnapGridMenu::GetRows) .OnValueChanged(this, &SDMXPixelMappingSnapGridMenu::OnRowsEdited) .IsEnabled(this, &SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled) ] // Color picker + SGridPanel::Slot(0, 3) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f) [ SNew(STextBlock) .Text(LOCTEXT("ColorPickerLabel", "Color")) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .IsEnabled(this, &SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled) ] + SGridPanel::Slot(1, 3) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SBox) .MinDesiredWidth(60.f) [ SNew(SColorBlock) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .Color(this, &SDMXPixelMappingSnapGridMenu::GetColor) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Separate) .OnMouseButtonDown(this, &SDMXPixelMappingSnapGridMenu::OnColorBlockClicked) .Size(FVector2D(70.0f, 20.0f)) .CornerRadius(FVector4(2.0f, 2.0f, 2.0f, 2.0f)) .IsEnabled(this, &SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled) ] ] ] ]
```

<a id="sym-872377"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::GetColumns

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 148 · function

```
TOptional<int32> UE::DMX::SDMXPixelMappingSnapGridMenu::GetColumns() const
```

AST · строки 148–157

```
150 Объявляет — const UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
151 Если (PixelMapping)
153   Возвращает PixelMapping->SnapGridColumns
156 Возвращает 1
```

<a id="sym-872378"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColumnsEdited

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 159 · function

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnColumnsEdited(int32 NewColumns)
```

AST · строки 159–170

```
161 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
162 Если (PixelMapping)
164   Объявляет — const FScopedTransaction SetSnapGridColumnsTransation(LOCTEXT("SetSnapGridColumnsTransation", "Set Pixel Mapping Grid X"));
166   Вызывает PixelMapping->PreEditChange(UDMXPixelMapping::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXPixelMapping, SnapGridColumns)))
167   Записывает в PixelMapping->SnapGridColumns значение NewColumns
168   Вызывает PixelMapping->PostEditChange()
```

<a id="sym-872379"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::GetRows

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 172 · function

```
TOptional<int32> UE::DMX::SDMXPixelMappingSnapGridMenu::GetRows() const
```

AST · строки 172–181

```
174 Объявляет — const UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
175 Если (PixelMapping)
177   Возвращает PixelMapping->SnapGridRows
180 Возвращает 1
```

<a id="sym-872380"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnRowsEdited

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 183 · function

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnRowsEdited(int32 NewRows)
```

AST · строки 183–194

```
185 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
186 Если (PixelMapping)
188   Объявляет — const FScopedTransaction SetSnapGridRowTransation(LOCTEXT("SetSnapGridRowTransation", "Set Pixel Mapping Grid X"));
190   Вызывает PixelMapping->PreEditChange(UDMXPixelMapping::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXPixelMapping, SnapGridRows)))
191   Записывает в PixelMapping->SnapGridRows значение NewRows
192   Вызывает PixelMapping->PostEditChange()
```

<a id="sym-872381"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::GetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 196 · function

```
FLinearColor UE::DMX::SDMXPixelMappingSnapGridMenu::GetColor() const
```

AST · строки 196–205

```
198 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
199 Если (PixelMapping)
201   Возвращает PixelMapping->SnapGridColor
204 Возвращает FLinearColor::Red
```

<a id="sym-872382"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorBlockClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 207 · function

```
FReply UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorBlockClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 207–235

```
209 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
210 Если (!PixelMapping)
212   Возвращает FReply::Handled()
215 Объявляет — FColorPickerArgs PickerArgs;
217 Записывает в PickerArgs.bUseAlpha значение true
218 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение false
219 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
220 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
221 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SDMXPixelMappingSnapGridMenu::OnColorSelected)
222 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SDMXPixelMappingSnapGridMenu::OnColorPickerCancelled)
223 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &SDMXPixelMappingSnapGridMenu::OnColorPickerWindowClosed)
224 Записывает в PickerArgs.InitialColor значение PixelMapping->SnapGridColor
225 Записывает в PickerArgs.ParentWidget значение AsShared()
226 Записывает в PickerArgs.bOpenAsMenu значение true
227 Записывает в PickerArgs.bIsModal значение false
230 Записывает в ColorPickerTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("ColorPickerTransaction", "Set Pixel Mapping Grid Color"))
232 Вызывает OpenColorPicker(PickerArgs)
234 Возвращает FReply::Handled()
```

<a id="sym-872383"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 237 · function

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorSelected(FLinearColor NewColor)
```

AST · строки 237–244

```
239 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
240 Если (PixelMapping)
242   Записывает в PixelMapping->SnapGridColor значение NewColor
```

<a id="sym-872384"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorPickerCancelled

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 246 · function

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorPickerCancelled(FLinearColor OriginalColor)
```

AST · строки 246–253

```
248 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
249 Если (PixelMapping)
251   Записывает в PixelMapping->SnapGridColor значение OriginalColor
```

<a id="sym-872385"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorPickerWindowClosed

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 255 · function

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

Передаёт управление ColorPickerTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–259

```
258 Вызывает ColorPickerTransaction.Reset()
```

<a id="sym-872386"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.cpp, строка 261 · function

```
bool UE::DMX::SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled() const
```

AST · строки 261–270

```
263 Объявляет — UDMXPixelMapping* PixelMapping = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetDMXPixelMapping() : nullptr;
264 Если (PixelMapping)
266   Возвращает PixelMapping->bGridSnappingEnabled
269 Возвращает false
```

<a id="sym-872387"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 23 · function

```
UE::DMX::SDMXPixelMappingSnapGridMenu::SLATE_BEGIN_ARGS(SDMXPixelMappingSnapGridMenu)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-872388"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 36 · prototype

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::Construct(const FArguments & InArgs,const TSharedRef<FDMXPixelMappingToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0873.md#sym-872376)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-872389"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::GetColumns

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 40 · prototype

```
TOptional<int32> UE::DMX::SDMXPixelMappingSnapGridMenu::GetColumns() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872377)

Комментарий исходника

```
Returns the number of columns for grid snapping as text
```

<a id="sym-872390"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColumnsEdited

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 43 · prototype

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnColumnsEdited(int32 NewColumns)
```

[Разбор связанной реализации](symbols-0873.md#sym-872378)

Комментарий исходника

```
Called when the number of grid snapping columns was edited
```

<a id="sym-872391"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::GetRows

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 46 · prototype

```
TOptional<int32> UE::DMX::SDMXPixelMappingSnapGridMenu::GetRows() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872379)

Комментарий исходника

```
Returns the number of rows for grid snapping as text
```

<a id="sym-872392"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnRowsEdited

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 49 · prototype

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnRowsEdited(int32 NewRows)
```

[Разбор связанной реализации](symbols-0873.md#sym-872380)

Комментарий исходника

```
Called when the number of grid snapping rows was edited
```

<a id="sym-872393"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::GetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 52 · prototype

```
FLinearColor UE::DMX::SDMXPixelMappingSnapGridMenu::GetColor() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872381)

Комментарий исходника

```
Returns the current grid color
```

<a id="sym-872394"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorBlockClicked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 55 · prototype

```
FReply UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorBlockClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872382)

Комментарий исходника

```
Called when the grid color block was clicked
```

<a id="sym-872395"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorSelected

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 58 · prototype

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorSelected(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0873.md#sym-872383)

Комментарий исходника

```
Called when a color was selected in the color picker
```

<a id="sym-872396"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorPickerCancelled

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 61 · prototype

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorPickerCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-0873.md#sym-872384)

Комментарий исходника

```
Called when color picking was canceled
```

<a id="sym-872397"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorPickerWindowClosed

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 64 · prototype

```
void UE::DMX::SDMXPixelMappingSnapGridMenu::OnColorPickerWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0873.md#sym-872385)

Комментарий исходника

```
Called when the color picker window was closed
```

<a id="sym-872398"></a>

## UE::DMX::SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSnapGridMenu.h, строка 67 · prototype

```
bool UE::DMX::SDMXPixelMappingSnapGridMenu::IsGridSnappingEnabled() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872386)

Комментарий исходника

```
Returns true if grid snapping is enabled
```

<a id="sym-872399"></a>

## SDMXPixelMappingSourceTextureViewport::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.cpp, строка 16 · function

```
void SDMXPixelMappingSourceTextureViewport::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 16–39

```
18 Записывает в WeakToolkit значение InToolkit
20 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
22 Операция — ChildSlot [ SNew(SBox) .Padding(this, &SDMXPixelMappingSourceTextureViewport::GetPaddingGraphSpace) .WidthOverride(this, &SDMXPixelMappingSourceTextureViewport::GetWidthGraphSpace) .HeightOverride(this, &SDMXPixelMappingSourceTextureViewport::GetHeightGraphSpace) [ SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .ShowEffectWhenDisabled(false) .EnableBlending(true) ] ]
37 Записывает в ViewportClient значение MakeShared<FDMXPixelMappingSourceTextureViewportClient>(InToolkit, SharedThis(this))
38 Записывает в Viewport значение FDMXPixelMappingSceneViewport::Create(ViewportClient, ViewportWidget)
```

<a id="sym-872400"></a>

## SDMXPixelMappingSourceTextureViewport::GetWidthGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.cpp, строка 41 · function

```
FOptionalSize SDMXPixelMappingSourceTextureViewport::GetWidthGraphSpace() const
```

AST · строки 41–52

```
43 Если (ViewportClient->IsDrawingVisibleRectOnly())
45   Возвращает ViewportClient->GetVisibleTextureBoxGraphSpace().Max.X
47 Иначе
47   Если (UTexture* InputTexture = GetInputTexture())
49     Возвращает InputTexture->GetSurfaceWidth()
51 Возвращает FOptionalSize()
```

<a id="sym-872401"></a>

## SDMXPixelMappingSourceTextureViewport::GetHeightGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.cpp, строка 54 · function

```
FOptionalSize SDMXPixelMappingSourceTextureViewport::GetHeightGraphSpace() const
```

AST · строки 54–65

```
56 Если (ViewportClient->IsDrawingVisibleRectOnly())
58   Возвращает ViewportClient->GetVisibleTextureBoxGraphSpace().Max.Y
60 Иначе
60   Если (UTexture* InputTexture = GetInputTexture())
62     Возвращает InputTexture->GetSurfaceHeight()
64 Возвращает FOptionalSize()
```

<a id="sym-872402"></a>

## SDMXPixelMappingSourceTextureViewport::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.cpp, строка 67 · function

```
void SDMXPixelMappingSourceTextureViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление Viewport->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Viewport->Invalidate()
```

<a id="sym-872403"></a>

## SDMXPixelMappingSourceTextureViewport::GetPaddingGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.cpp, строка 72 · function

```
FMargin SDMXPixelMappingSourceTextureViewport::GetPaddingGraphSpace() const
```

AST · строки 72–82

```
74 Если (ViewportClient->IsDrawingVisibleRectOnly())
76   Возвращает FMargin(ViewportClient->GetVisibleTextureBoxGraphSpace().Min.X, ViewportClient->GetVisibleTextureBoxGraphSpace().Min.Y, 0.0, 0.0)
78 Иначе
80   Возвращает 0.0
```

<a id="sym-872404"></a>

## SDMXPixelMappingSourceTextureViewport::GetInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.cpp, строка 84 · function

```
UTexture * SDMXPixelMappingSourceTextureViewport::GetInputTexture() const
```

AST · строки 84–89

```
86 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = WeakToolkit.IsValid() ? WeakToolkit.Pin()->GetActiveRendererComponent() : nullptr;
88 Возвращает RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr
```

<a id="sym-872405"></a>

## SDMXPixelMappingSourceTextureViewport::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 19 · function

```
SDMXPixelMappingSourceTextureViewport::SLATE_BEGIN_ARGS(SDMXPixelMappingSourceTextureViewport)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-872406"></a>

## SDMXPixelMappingSourceTextureViewport::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 26 · prototype

```
void SDMXPixelMappingSourceTextureViewport::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0873.md#sym-872399)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-872407"></a>

## SDMXPixelMappingSourceTextureViewport::GetViewport

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 29 · function

```
TSharedPtr<FSceneViewport> SDMXPixelMappingSourceTextureViewport::GetViewport() const
```

AST · строки 29–29

```
29 Возвращает Viewport
```

<a id="sym-872408"></a>

## SDMXPixelMappingSourceTextureViewport::GetViewportWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 32 · function

```
TSharedPtr<SViewport> SDMXPixelMappingSourceTextureViewport::GetViewportWidget() const
```

AST · строки 32–32

```
32 Возвращает ViewportWidget
```

<a id="sym-872409"></a>

## SDMXPixelMappingSourceTextureViewport::GetWidthGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 35 · prototype

```
FOptionalSize SDMXPixelMappingSourceTextureViewport::GetWidthGraphSpace() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872400)

Комментарий исходника

```
Returns the texture width, in graph space
```

<a id="sym-872410"></a>

## SDMXPixelMappingSourceTextureViewport::GetHeightGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 38 · prototype

```
FOptionalSize SDMXPixelMappingSourceTextureViewport::GetHeightGraphSpace() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872401)

Комментарий исходника

```
Returns the texture height, in graph space
```

<a id="sym-872411"></a>

## SDMXPixelMappingSourceTextureViewport::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 42 · prototype

```
void SDMXPixelMappingSourceTextureViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0873.md#sym-872402)

Комментарий исходника

```
Begin SWidget interface
```

<a id="sym-872412"></a>

## SDMXPixelMappingSourceTextureViewport::GetPaddingGraphSpace

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 47 · prototype

```
FMargin SDMXPixelMappingSourceTextureViewport::GetPaddingGraphSpace() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872403)

Комментарий исходника

```
Returns the padding of content, in graph space
```

<a id="sym-872413"></a>

## SDMXPixelMappingSourceTextureViewport::GetInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSourceTextureViewport.h, строка 50 · prototype

```
UTexture * SDMXPixelMappingSourceTextureViewport::GetInputTexture() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872404)

Комментарий исходника

```
Returns the input texture currently in use
```

<a id="sym-872414"></a>

## FZoomLevelEntry::FZoomLevelEntry

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 17 · function

```
FZoomLevelEntry::FZoomLevelEntry(float InZoomAmount,const FText & InDisplayText,EGraphRenderingLOD::Type InLOD)
```

AST · строки 17–22

```
18 Инициализирует — : DisplayText(FText::Format(LOCTEXT("Zoom", "Zoom {0}"), InDisplayText)) , ZoomAmount(InZoomAmount) , LOD(InLOD)
21 Пустое тело функции.
```

<a id="sym-872415"></a>

## FFixedZoomLevelsContainerDesignSurface::FFixedZoomLevelsContainerDesignSurface

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 32 · function

```
FFixedZoomLevelsContainerDesignSurface::FFixedZoomLevelsContainerDesignSurface()
```

AST · строки 32–85

```
34 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.025f, FText::FromString("1:40"), EGraphRenderingLOD::LowestDetail))
35 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.050f, FText::FromString("1:20"), EGraphRenderingLOD::LowestDetail))
36 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.066666666666f, FText::FromString("1:15"), EGraphRenderingLOD::LowestDetail))
37 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.100f, FText::FromString("1:10"), EGraphRenderingLOD::LowestDetail))
38 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.111111111111f, FText::FromString("1:9"), EGraphRenderingLOD::MediumDetail))
39 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.125f, FText::FromString("1:8"), EGraphRenderingLOD::MediumDetail))
40 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.142857142857f, FText::FromString("1:7"), EGraphRenderingLOD::MediumDetail))
41 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.166666666666f, FText::FromString("1:6"), EGraphRenderingLOD::MediumDetail))
42 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.2f, FText::FromString("1:5"), EGraphRenderingLOD::MediumDetail))
43 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.25f, FText::FromString("1:4"), EGraphRenderingLOD::MediumDetail))
44 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.333333333333f, FText::FromString("1:3"), EGraphRenderingLOD::MediumDetail))
45 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.5f, FText::FromString("1:2"), EGraphRenderingLOD::MediumDetail))
46 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.75f, FText::FromString("1:1.5"), EGraphRenderingLOD::MediumDetail))
47 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.000f, FText::FromString("1:1"), EGraphRenderingLOD::DefaultDetail))
48 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.250f, FText::FromString("1.25:1"), EGraphRenderingLOD::DefaultDetail))
49 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.500f, FText::FromString("1.5:1"), EGraphRenderingLOD::DefaultDetail))
50 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.750f, FText::FromString("1.75:1"), EGraphRenderingLOD::FullyZoomedIn))
51 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.000f, FText::FromString("2:1"), EGraphRenderingLOD::FullyZoomedIn))
52 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.250f, FText::FromString("2.25:1"), EGraphRenderingLOD::FullyZoomedIn))
53 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.500f, FText::FromString("2.5:1"), EGraphRenderingLOD::FullyZoomedIn))
54 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.750f, FText::FromString("2.75:1"), EGraphRenderingLOD::FullyZoomedIn))
55 Вызывает ZoomLevels.Add(FZoomLevelEntry(3.000f, FText::FromString("3:1"), EGraphRenderingLOD::FullyZoomedIn))
56 Вызывает ZoomLevels.Add(FZoomLevelEntry(3.250f, FText::FromString("3.25:1"), EGraphRenderingLOD::FullyZoomedIn))
57 Вызывает ZoomLevels.Add(FZoomLevelEntry(3.500f, FText::FromString("3.5:1"), EGraphRenderingLOD::FullyZoomedIn))
58 Вызывает ZoomLevels.Add(FZoomLevelEntry(4.000f, FText::FromString("4:1"), EGraphRenderingLOD::FullyZoomedIn))
59 Вызывает ZoomLevels.Add(FZoomLevelEntry(5.000f, FText::FromString("5:1"), EGraphRenderingLOD::FullyZoomedIn))
60 Вызывает ZoomLevels.Add(FZoomLevelEntry(6.000f, FText::FromString("6:1"), EGraphRenderingLOD::FullyZoomedIn))
61 Вызывает ZoomLevels.Add(FZoomLevelEntry(7.000f, FText::FromString("7:1"), EGraphRenderingLOD::FullyZoomedIn))
62 Вызывает ZoomLevels.Add(FZoomLevelEntry(8.000f, FText::FromString("8:1"), EGraphRenderingLOD::FullyZoomedIn))
63 Вызывает ZoomLevels.Add(FZoomLevelEntry(9.000f, FText::FromString("9:1"), EGraphRenderingLOD::FullyZoomedIn))
64 Вызывает ZoomLevels.Add(FZoomLevelEntry(10.000f, FText::FromString("10:1"), EGraphRenderingLOD::FullyZoomedIn))
65 Вызывает ZoomLevels.Add(FZoomLevelEntry(11.000f, FText::FromString("11:1"), EGraphRenderingLOD::FullyZoomedIn))
66 Вызывает ZoomLevels.Add(FZoomLevelEntry(12.000f, FText::FromString("12:1"), EGraphRenderingLOD::FullyZoomedIn))
67 Вызывает ZoomLevels.Add(FZoomLevelEntry(13.000f, FText::FromString("13:1"), EGraphRenderingLOD::FullyZoomedIn))
68 Вызывает ZoomLevels.Add(FZoomLevelEntry(14.000f, FText::FromString("14:1"), EGraphRenderingLOD::FullyZoomedIn))
69 Вызывает ZoomLevels.Add(FZoomLevelEntry(15.000f, FText::FromString("15:1"), EGraphRenderingLOD::FullyZoomedIn))
70 Вызывает ZoomLevels.Add(FZoomLevelEntry(16.000f, FText::FromString("16:1"), EGraphRenderingLOD::FullyZoomedIn))
71 Вызывает ZoomLevels.Add(FZoomLevelEntry(17.000f, FText::FromString("17:1"), EGraphRenderingLOD::FullyZoomedIn))
72 Вызывает ZoomLevels.Add(FZoomLevelEntry(18.000f, FText::FromString("18:1"), EGraphRenderingLOD::FullyZoomedIn))
73 Вызывает ZoomLevels.Add(FZoomLevelEntry(19.000f, FText::FromString("19:1"), EGraphRenderingLOD::FullyZoomedIn))
74 Вызывает ZoomLevels.Add(FZoomLevelEntry(20.000f, FText::FromString("20:1"), EGraphRenderingLOD::FullyZoomedIn))
75 Вызывает ZoomLevels.Add(FZoomLevelEntry(21.000f, FText::FromString("20:1"), EGraphRenderingLOD::FullyZoomedIn))
76 Вызывает ZoomLevels.Add(FZoomLevelEntry(22.000f, FText::FromString("22:1"), EGraphRenderingLOD::FullyZoomedIn))
77 Вызывает ZoomLevels.Add(FZoomLevelEntry(23.000f, FText::FromString("23:1"), EGraphRenderingLOD::FullyZoomedIn))
78 Вызывает ZoomLevels.Add(FZoomLevelEntry(24.000f, FText::FromString("24:1"), EGraphRenderingLOD::FullyZoomedIn))
79 Вызывает ZoomLevels.Add(FZoomLevelEntry(25.000f, FText::FromString("25:1"), EGraphRenderingLOD::FullyZoomedIn))
80 Вызывает ZoomLevels.Add(FZoomLevelEntry(30.000f, FText::FromString("30:1"), EGraphRenderingLOD::FullyZoomedIn))
81 Вызывает ZoomLevels.Add(FZoomLevelEntry(40.000f, FText::FromString("40:1"), EGraphRenderingLOD::FullyZoomedIn))
82 Вызывает ZoomLevels.Add(FZoomLevelEntry(50.000f, FText::FromString("50:1"), EGraphRenderingLOD::FullyZoomedIn))
83 Вызывает ZoomLevels.Add(FZoomLevelEntry(100.000f, FText::FromString("100:1"), EGraphRenderingLOD::FullyZoomedIn))
```

<a id="sym-872416"></a>

## FFixedZoomLevelsContainerDesignSurface::GetZoomAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 87 · function

```
float FFixedZoomLevelsContainerDesignSurface::GetZoomAmount(int32 InZoomLevel) const
```

AST · строки 87–91

```
89 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
90 Возвращает ZoomLevels[InZoomLevel].ZoomAmount
```

<a id="sym-872417"></a>

## FFixedZoomLevelsContainerDesignSurface::GetNearestZoomLevel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 93 · function

```
int32 FFixedZoomLevelsContainerDesignSurface::GetNearestZoomLevel(float InZoomAmount) const
```

AST · строки 93–104

```
95 Цикл — for (int32 ZoomLevelIndex = 0; ZoomLevelIndex < GetNumZoomLevels(); ++ZoomLevelIndex)
97   Если (InZoomAmount <= GetZoomAmount(ZoomLevelIndex))
99     Возвращает ZoomLevelIndex
103 Возвращает GetDefaultZoomLevel()
```

<a id="sym-872418"></a>

## FFixedZoomLevelsContainerDesignSurface::GetZoomText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 106 · function

```
FText FFixedZoomLevelsContainerDesignSurface::GetZoomText(int32 InZoomLevel) const
```

AST · строки 106–110

```
108 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
109 Возвращает ZoomLevels[InZoomLevel].DisplayText
```

<a id="sym-872419"></a>

## FFixedZoomLevelsContainerDesignSurface::GetNumZoomLevels

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 112 · function

```
int32 FFixedZoomLevelsContainerDesignSurface::GetNumZoomLevels() const
```

Возвращает результат ZoomLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает ZoomLevels.Num()
```

<a id="sym-872420"></a>

## FFixedZoomLevelsContainerDesignSurface::GetDefaultZoomLevel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 117 · function

```
int32 FFixedZoomLevelsContainerDesignSurface::GetDefaultZoomLevel() const
```

AST · строки 117–120

```
119 Возвращает 10
```

<a id="sym-872421"></a>

## FFixedZoomLevelsContainerDesignSurface::GetLOD

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 122 · function

```
EGraphRenderingLOD::Type FFixedZoomLevelsContainerDesignSurface::GetLOD(int32 InZoomLevel) const
```

AST · строки 122–126

```
124 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
125 Возвращает ZoomLevels[InZoomLevel].LOD
```

<a id="sym-872422"></a>

## SDMXPixelMappingSurface::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 134 · function

```
void SDMXPixelMappingSurface::Construct(const FArguments & InArgs,const TSharedPtr<FDMXPixelMappingToolkit> & InToolkit)
```

AST · строки 134–178

```
136 Записывает в WeakToolkit значение InToolkit
138 Если (!ZoomLevels)
140   Записывает в ZoomLevels значение MakeUnique<FFixedZoomLevelsContainerDesignSurface>()
142 Записывает в ZoomLevel значение ZoomLevels->GetDefaultZoomLevel()
143 Записывает в PreviousZoomLevel значение ZoomLevels->GetDefaultZoomLevel()
144 Вызывает PostChangedZoom()
145 Записывает в AllowContinousZoomInterpolation значение InArgs._AllowContinousZoomInterpolation
146 Записывает в bIsPanning значение false
147 Записывает в bIsZooming значение false
149 Записывает в ViewOffset значение FVector2D::ZeroVector
150 Записывает в bDrawGridLines значение true
152 Записывает в ZoomLevelFade значение FCurveSequence(0.0f, 1.0f)
153 Вызывает ZoomLevelFade.Play(AsShared())
155 Записывает в ZoomLevelGraphFade значение FCurveSequence(0.0f, 0.5f)
156 Вызывает ZoomLevelGraphFade.Play(AsShared())
158 Записывает в bDeferredZoomToExtents значение false
160 Записывает в bAllowContinousZoomInterpolation значение false
161 Записывает в bTeleportInsteadOfScrollingWhenZoomingToFit значение false
163 Записывает в bRequireControlToOverZoom значение false
165 Записывает в ZoomTargetTopLeft значение FVector2D::ZeroVector
166 Записывает в ZoomTargetBottomRight значение FVector2D::ZeroVector
168 Записывает в ZoomToFitPadding значение FVector2D(100, 100)
169 Записывает в TotalGestureMagnify значение 0.0f
171 Записывает в TotalMouseDelta значение 0.0f
172 Записывает в ZoomStartOffset значение FVector2D::ZeroVector
174 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-872423"></a>

## SDMXPixelMappingSurface::HandleZoomToFit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 180 · function

```
EActiveTimerReturnType SDMXPixelMappingSurface::HandleZoomToFit(double InCurrentTime,float InDeltaTime)
```

AST · строки 180–198

```
182 Объявляет — const FVector2D DesiredViewCenter = (ZoomTargetTopLeft + ZoomTargetBottomRight) * 0.5f;
183 Объявляет — const bool bDoneScrolling = ScrollToLocation(GetCachedGeometry(), DesiredViewCenter, bTeleportInsteadOfScrollingWhenZoomingToFit ? 1000.0f : InDeltaTime);
184 Объявляет — const bool bDoneZooming = ZoomToLocation(GetCachedGeometry().GetLocalSize(), ZoomTargetBottomRight - ZoomTargetTopLeft, bDoneScrolling);
186 Если (bDoneZooming && bDoneScrolling)
189   Записывает в ViewOffset значение DesiredViewCenter - (0.5f * GetCachedGeometry().GetLocalSize() / GetZoomAmount())
191   Записывает в ZoomTargetTopLeft значение FVector2D::ZeroVector
192   Записывает в ZoomTargetBottomRight значение FVector2D::ZeroVector
194   Возвращает EActiveTimerReturnType::Stop
197 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-872424"></a>

## SDMXPixelMappingSurface::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 200 · function

```
void SDMXPixelMappingSurface::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 200–227

```
202 Если (bInitialZoomToFit && WeakToolkit.IsValid())
204   Объявляет — const TSharedRef<FDMXPixelMappingToolkit> Toolkit = WeakToolkit.Pin().ToSharedRef();
205   Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Toolkit->GetActiveRendererComponent();
206   Объявляет — UTexture* Texture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
207   Если (Texture)
209     Объявляет — constexpr bool bInstantZoom = true;
210     Вызывает ZoomToFit(bInstantZoom)
211     Записывает в bInitialZoomToFit значение false
215 Если (bDeferredZoomToExtents)
217   Объявляет — const FSlateRect Bounds = ComputeAreaBounds();
218   Записывает в bDeferredZoomToExtents значение false
219   Записывает в ZoomTargetTopLeft значение FVector2D(Bounds.Left, Bounds.Top)
220   Записывает в ZoomTargetBottomRight значение FVector2D(Bounds.Right, Bounds.Bottom)
222   Если (!ActiveTimerHandle.IsValid())
224     Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SDMXPixelMappingSurface::HandleZoomToFit))
```

<a id="sym-872425"></a>

## SDMXPixelMappingSurface::OnCursorQuery

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 229 · function

```
FCursorReply SDMXPixelMappingSurface::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 229–237

```
231 Если (bIsPanning)
233   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
236 Возвращает SCompoundWidget::OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-872426"></a>

## SDMXPixelMappingSurface::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 239 · function

```
int32 SDMXPixelMappingSurface::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 239–246

```
241 Вызывает OnPaintBackground(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
243 Вызывает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
245 Возвращает LayerId
```

<a id="sym-872427"></a>

## SDMXPixelMappingSurface::OnPaintBackground

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 248 · function

```
void SDMXPixelMappingSurface::OnPaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 248–252

```
250 Объявляет — const FSlateBrush* BackgroundImage = FAppStyle::GetBrush(TEXT("Graph.Panel.SolidBackground"));
251 Вызывает PaintBackgroundAsLines(BackgroundImage, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
```

<a id="sym-872428"></a>

## SDMXPixelMappingSurface::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 254 · function

```
FReply SDMXPixelMappingSurface::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 254–273

```
256 Вызывает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
258 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton || MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
260   Записывает в bIsPanning значение false
262   Записывает в ViewOffsetStart значение ViewOffset
263   Записывает в MouseDownPositionAbsolute значение MouseEvent.GetLastScreenSpacePosition()
266 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton || FSlateApplication::Get().IsUsingTrackpad())
268   Записывает в TotalMouseDelta значение 0.0f
269   Записывает в ZoomStartOffset значение MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition())
272 Возвращает FReply::Unhandled()
```

<a id="sym-872429"></a>

## SDMXPixelMappingSurface::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 275 · function

```
FReply SDMXPixelMappingSurface::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 275–286

```
277 Вызывает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
279 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton || MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
281   Записывает в bIsPanning значение false
282   Записывает в bIsZooming значение false
285 Возвращает FReply::Unhandled()
```

<a id="sym-872430"></a>

## SDMXPixelMappingSurface::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 288 · function

```
FReply SDMXPixelMappingSurface::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 288–336

```
290 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
291 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
292 Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
293 Объявляет — const FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
295 Если (HasMouseCapture())
297   Объявляет — const FVector2D CursorDelta = MouseEvent.GetCursorDelta();
299   Объявляет — const bool bShouldZoom = bIsRightMouseButtonDown && (bIsLeftMouseButtonDown || bIsMiddleMouseButtonDown || ModifierKeysState.IsAltDown() || FSlateApplication::Get().IsUsingTrackpad());
300   Если (bShouldZoom)
302     Объявляет — const float MouseZoomScaling = 0.04f;
303     Объявляет — FReply ReplyState = FReply::Handled();
305     Обновляет TotalMouseDelta операцией += с CursorDelta.X + CursorDelta.Y
307     Объявляет — const int32 ZoomLevelDelta = FMath::RoundToInt(TotalMouseDelta * MouseZoomScaling);
310     Если (ZoomLevelDelta != 0)
312       Обновляет TotalMouseDelta операцией -= с (ZoomLevelDelta / MouseZoomScaling)
313       Записывает в bIsZooming значение true
317     Вызывает ChangeZoomLevel(ZoomLevelDelta, ZoomStartOffset, MouseEvent.IsControlDown())
319     Записывает в bIsPanning значение false
321     Возвращает ReplyState
323   Иначе
323     Если (bIsRightMouseButtonDown || bIsMiddleMouseButtonDown)
325       Объявляет — FReply ReplyState = FReply::Handled();
327       Записывает в bIsPanning значение true
328       Записывает в bIsZooming значение false
329       Записывает в ViewOffset значение ViewOffsetStart + ((MouseDownPositionAbsolute - MouseEvent.GetScreenSpacePosition()) / MyGeometry.Scale) / GetZoomAmount()
331       Возвращает ReplyState
335 Возвращает FReply::Unhandled()
```

<a id="sym-872431"></a>

## SDMXPixelMappingSurface::OnMouseWheel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 338 · function

```
FReply SDMXPixelMappingSurface::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 338–347

```
341 Объявляет — const FVector2D WidgetSpaceCursorPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
342 Объявляет — const int32 ZoomLevelDelta = FMath::FloorToInt(MouseEvent.GetWheelDelta());
343 Вызывает ChangeZoomLevel(ZoomLevelDelta, WidgetSpaceCursorPos, !bRequireControlToOverZoom || MouseEvent.IsControlDown())
344 Записывает в MouseDownPositionAbsolute значение MouseEvent.GetScreenSpacePosition()
346 Возвращает FReply::Handled()
```

<a id="sym-872432"></a>

## SDMXPixelMappingSurface::OnTouchGesture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 349 · function

```
FReply SDMXPixelMappingSurface::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

AST · строки 349–377

```
351 Объявляет — const EGestureEvent GestureType = GestureEvent.GetGestureType();
352 Объявляет — const FVector2D& GestureDelta = GestureEvent.GetGestureDelta();
353 Если (GestureType == EGestureEvent::Magnify)
355   Обновляет TotalGestureMagnify операцией += с GestureDelta.X
356   Если (FMath::Abs(TotalGestureMagnify) > 0.07f)
359     Объявляет — const FVector2D WidgetSpaceCursorPos = MyGeometry.AbsoluteToLocal(GestureEvent.GetScreenSpacePosition());
360     Объявляет — const int32 ZoomLevelDelta = TotalGestureMagnify > 0.0f ? 1 : -1;
361     Вызывает ChangeZoomLevel(ZoomLevelDelta, WidgetSpaceCursorPos, !bRequireControlToOverZoom || GestureEvent.IsControlDown())
362     Записывает в MouseDownPositionAbsolute значение GestureEvent.GetScreenSpacePosition()
363     Записывает в TotalGestureMagnify значение 0.0f
365   Возвращает FReply::Handled()
367 Иначе
367   Если (GestureType == EGestureEvent::Scroll)
369     Объявляет — const EScrollGestureDirection DirectionSetting = GetDefault<ULevelEditorViewportSettings>()->ScrollGestureDirectionForOrthoViewports;
370     Объявляет — const bool bUseDirectionInvertdFromDevice = DirectionSetting == EScrollGestureDirection::Natural || (DirectionSetting == EScrollGestureDirection::UseSystemSetting && GestureEvent.IsDirectionInvertedFromDevice());
372     Записывает в bIsPanning значение true
373     Обновляет ViewOffset операцией -= с (bUseDirectionInvertdFromDevice == GestureEvent.IsDirectionInvertedFromDevice() ? GestureDelta : -GestureDelta) / GetZoomAmount()
374     Возвращает FReply::Handled()
376 Возвращает FReply::Unhandled()
```

<a id="sym-872433"></a>

## SDMXPixelMappingSurface::OnTouchEnded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 379 · function

```
FReply SDMXPixelMappingSurface::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 379–383

```
381 Записывает в TotalGestureMagnify значение 0.f
382 Возвращает FReply::Unhandled()
```

<a id="sym-872434"></a>

## SDMXPixelMappingSurface::GetViewOffset

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 386 · function

```
FVector2D SDMXPixelMappingSurface::GetViewOffset() const
```

AST · строки 386–389

```
388 Возвращает ViewOffset
```

<a id="sym-872435"></a>

## SDMXPixelMappingSurface::GetZoomAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 391 · function

```
float SDMXPixelMappingSurface::GetZoomAmount() const
```

AST · строки 391–401

```
393 Если (AllowContinousZoomInterpolation.Get())
395   Возвращает FMath::Lerp(ZoomLevels->GetZoomAmount(PreviousZoomLevel), ZoomLevels->GetZoomAmount(ZoomLevel), ZoomLevelGraphFade.GetLerp())
397 Иначе
399   Возвращает ZoomLevels->GetZoomAmount(ZoomLevel)
```

<a id="sym-872436"></a>

## SDMXPixelMappingSurface::ChangeZoomLevel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 403 · function

```
void SDMXPixelMappingSurface::ChangeZoomLevel(int32 ZoomLevelDelta,const FVector2D & WidgetSpaceZoomOrigin,bool bOverrideZoomLimiting)
```

AST · строки 403–449

```
406 Объявляет — const FVector2D PointToMaintainGraphSpace = PanelCoordToGraphCoord(WidgetSpaceZoomOrigin);
408 Объявляет — const int32 DefaultZoomLevel = ZoomLevels->GetDefaultZoomLevel();
409 Объявляет — const int32 NumZoomLevels = ZoomLevels->GetNumZoomLevels();
411 Объявляет — const bool bAllowFullZoomRange = // To zoom in past 1:1 the user must press control (ZoomLevel == DefaultZoomLevel && ZoomLevelDelta > 0 && bOverrideZoomLimiting) || // If they are already zoomed in past 1:1, user may zoom freely (ZoomLevel > DefaultZoomLevel);
417 Объявляет — const float OldZoomLevel = ZoomLevel;
419 Если (bAllowFullZoomRange)
421   Записывает в ZoomLevel значение FMath::Clamp(ZoomLevel + ZoomLevelDelta, 0, NumZoomLevels - 1)
423 Иначе
426   Записывает в ZoomLevel значение FMath::Clamp(ZoomLevel + ZoomLevelDelta, 0, DefaultZoomLevel)
429 Если (OldZoomLevel != ZoomLevel)
431   Вызывает PostChangedZoom()
434   Вызывает ZoomLevelFade.Play(AsShared())
438   Объявляет — const FVector2D NewViewOffset = PointToMaintainGraphSpace - WidgetSpaceZoomOrigin / GetZoomAmount();
441   Обновляет ViewOffsetStart операцией += с (NewViewOffset - ViewOffset)
444   Записывает в ViewOffset значение NewViewOffset
446   Записывает в TotalMouseDelta значение 0.0f
```

<a id="sym-872437"></a>

## SDMXPixelMappingSurface::ComputeSensibleBounds

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 451 · function

```
FSlateRect SDMXPixelMappingSurface::ComputeSensibleBounds() const
```

AST · строки 451–463

```
454 Объявляет — const float Padding = 100.0f;
456 Объявляет — FSlateRect Bounds = ComputeAreaBounds();
457 Обновляет Bounds.Left операцией -= с Padding
458 Обновляет Bounds.Top операцией -= с Padding
459 Обновляет Bounds.Right операцией -= с Padding
460 Обновляет Bounds.Bottom операцией -= с Padding
462 Возвращает Bounds
```

<a id="sym-872438"></a>

## SDMXPixelMappingSurface::PostChangedZoom

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 465 · function

```
void SDMXPixelMappingSurface::PostChangedZoom()
```

AST · строки 465–467

```
466 Пустое тело функции.
```

<a id="sym-872439"></a>

## SDMXPixelMappingSurface::ScrollToLocation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 469 · function

```
bool SDMXPixelMappingSurface::ScrollToLocation(const FGeometry & MyGeometry,FVector2D DesiredCenterPosition,const float InDeltaTime)
```

AST · строки 469–479

```
471 Объявляет — const FVector2D HalfOFScreenInGraphSpace = 0.5f * MyGeometry.GetLocalSize() / GetZoomAmount();
472 Объявляет — FVector2D CurrentPosition = ViewOffset + HalfOFScreenInGraphSpace;
474 Объявляет — FVector2D NewPosition = FMath::Vector2DInterpTo(CurrentPosition, DesiredCenterPosition, InDeltaTime, 10.f);
475 Записывает в ViewOffset значение NewPosition - HalfOFScreenInGraphSpace
478 Возвращает ((NewPosition - DesiredCenterPosition).SizeSquared() < 1.f)
```

<a id="sym-872440"></a>

## SDMXPixelMappingSurface::ZoomToLocation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 481 · function

```
bool SDMXPixelMappingSurface::ZoomToLocation(const FVector2D & CurrentSizeWithoutZoom,const FVector2D & InDesiredSize,bool bDoneScrolling)
```

AST · строки 481–540

```
483 Если (bAllowContinousZoomInterpolation && ZoomLevelGraphFade.IsPlaying())
485   Возвращает false
488 Объявляет — const int32 DefaultZoomLevel = ZoomLevels->GetDefaultZoomLevel();
489 Объявляет — const int32 NumZoomLevels = ZoomLevels->GetNumZoomLevels();
490 Объявляет — int32 DesiredZoom = DefaultZoomLevel;
493 Цикл — for (int32 Zoom = 0; Zoom < NumZoomLevels; ++Zoom)
495   Объявляет — const FVector2D SizeWithZoom = (CurrentSizeWithoutZoom - ZoomToFitPadding) / ZoomLevels->GetZoomAmount(Zoom);
496   Объявляет — const FVector2D LeftOverSize = SizeWithZoom - InDesiredSize;
498   Если ((InDesiredSize.X > SizeWithZoom.X) || (InDesiredSize.Y > SizeWithZoom.Y))
501     Записывает в DesiredZoom значение FMath::Max<int32>(0, Zoom - 1)
502     Выходит из ближайшего цикла или switch — break;
506 Если (DesiredZoom != ZoomLevel)
508   Если (bAllowContinousZoomInterpolation)
511     Записывает в PreviousZoomLevel значение ZoomLevel
512     Записывает в ZoomLevel значение FMath::Clamp(DesiredZoom, 0, NumZoomLevels - 1)
513     Вызывает ZoomLevelGraphFade.Play(AsShared())
514     Возвращает false
516   Иначе
519     Если (DesiredZoom < ZoomLevel)
522       Записывает в ZoomLevel значение PreviousZoomLevel = DesiredZoom
523       Вызывает ZoomLevelFade.Play(AsShared())
525     Иначе
528       Если (bDoneScrolling)
530         Записывает в ZoomLevel значение PreviousZoomLevel = DesiredZoom
531         Вызывает ZoomLevelFade.Play(AsShared())
536   Вызывает PostChangedZoom()
539 Возвращает true
```

<a id="sym-872441"></a>

## SDMXPixelMappingSurface::ZoomToFit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 542 · function

```
void SDMXPixelMappingSurface::ZoomToFit(bool bInstantZoom)
```

AST · строки 542–546

```
544 Записывает в bTeleportInsteadOfScrollingWhenZoomingToFit значение bInstantZoom
545 Записывает в bDeferredZoomToExtents значение true
```

<a id="sym-872442"></a>

## SDMXPixelMappingSurface::GetZoomText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 548 · function

```
FText SDMXPixelMappingSurface::GetZoomText() const
```

Возвращает результат ZoomLevels->GetZoomText с аргументами ZoomLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает ZoomLevels->GetZoomText(ZoomLevel)
```

<a id="sym-872443"></a>

## SDMXPixelMappingSurface::GetZoomTextColorAndOpacity

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 553 · function

```
FSlateColor SDMXPixelMappingSurface::GetZoomTextColorAndOpacity() const
```

AST · строки 553–556

```
555 Возвращает FLinearColor(1, 1, 1, 1.25f - ZoomLevelFade.GetLerp())
```

<a id="sym-872444"></a>

## SDMXPixelMappingSurface::ComputeAreaBounds

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 558 · function

```
FSlateRect SDMXPixelMappingSurface::ComputeAreaBounds() const
```

AST · строки 558–563

```
560 Объявляет — FSlateRect Bounds = FSlateRect(0.f, 0.f, 0.f, 0.f);
562 Возвращает Bounds
```

<a id="sym-872445"></a>

## SDMXPixelMappingSurface::GraphCoordToPanelCoord

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 565 · function

```
FVector2D SDMXPixelMappingSurface::GraphCoordToPanelCoord(const FVector2D & GraphSpaceCoordinate) const
```

AST · строки 565–568

```
567 Возвращает (GraphSpaceCoordinate - GetViewOffset()) * GetZoomAmount()
```

<a id="sym-872446"></a>

## SDMXPixelMappingSurface::PanelCoordToGraphCoord

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 570 · function

```
FVector2D SDMXPixelMappingSurface::PanelCoordToGraphCoord(const FVector2D & PanelSpaceCoordinate) const
```

AST · строки 570–573

```
572 Возвращает PanelSpaceCoordinate / GetZoomAmount() + GetViewOffset()
```

<a id="sym-872447"></a>

## SDMXPixelMappingSurface::GetGraphRulePeriod

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 575 · function

```
int32 SDMXPixelMappingSurface::GetGraphRulePeriod() const
```

AST · строки 575–578

```
577 Возвращает (int32)FAppStyle::GetFloat("Graph.Panel.GridRulePeriod")
```

<a id="sym-872448"></a>

## SDMXPixelMappingSurface::GetGridScaleAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 580 · function

```
float SDMXPixelMappingSurface::GetGridScaleAmount() const
```

AST · строки 580–583

```
582 Возвращает 1
```

<a id="sym-872449"></a>

## SDMXPixelMappingSurface::PaintBackgroundAsLines

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.cpp, строка 585 · function

```
void SDMXPixelMappingSurface::PaintBackgroundAsLines(const FSlateBrush * BackgroundImage,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 585–685

```
587 Объявляет — const bool bAntialias = false;
589 Объявляет — const int32 RulePeriod = GetGraphRulePeriod();
590 Вызывает check(RulePeriod > 0)
592 Объявляет — const FLinearColor RegularColor(FAppStyle::GetColor("Graph.Panel.GridLineColor"));
593 Объявляет — const FLinearColor RuleColor(FAppStyle::GetColor("Graph.Panel.GridRuleColor"));
594 Объявляет — const FLinearColor CenterColor(FAppStyle::GetColor("Graph.Panel.GridCenterColor"));
595 Объявляет — const float GraphSmallestGridSize = 8.0f;
596 Объявляет — const float RawZoomFactor = GetZoomAmount();
597 Объявляет — const float NominalGridSize = GetGridSize() * GetGridScaleAmount();
599 Объявляет — float ZoomFactor = RawZoomFactor;
600 Объявляет — float Inflation = 1.0f;
601 Цикл с условием — while (ZoomFactor * Inflation * NominalGridSize <= GraphSmallestGridSize)
603   Обновляет Inflation операцией *= с 2.0f
606 Объявляет — const float GridCellSize = NominalGridSize * ZoomFactor * Inflation;
608 Объявляет — FVector2D LocalGridOrigin = AllottedGeometry.AbsoluteToLocal(GridOrigin);
610 Объявляет — float ImageOffsetX = LocalGridOrigin.X - ((GridCellSize * RulePeriod) * FMath::Max(FMath::CeilToInt(LocalGridOrigin.X / (GridCellSize * RulePeriod)), 0));
611 Объявляет — float ImageOffsetY = LocalGridOrigin.Y - ((GridCellSize * RulePeriod) * FMath::Max(FMath::CeilToInt(LocalGridOrigin.Y / (GridCellSize * RulePeriod)), 0));
614 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId, AllottedGeometry.ToPaintGeometry(), BackgroundImage )
621 Если (bDrawGridLines)
623   Объявляет — TArray<FVector2D> LinePoints;
624   Операция — new (LinePoints)FVector2D(0.0f, 0.0f)
625   Операция — new (LinePoints)FVector2D(0.0f, 0.0f)
628   Цикл — for (int32 GridIndex = 0; ImageOffsetY < AllottedGeometry.GetLocalSize().Y; ImageOffsetY += GridCellSize, ++GridIndex)
630     Если (ImageOffsetY >= 0.0f)
632       Объявляет — const bool bIsRuleLine = (GridIndex % RulePeriod) == 0;
633       Объявляет — const int32 Layer = bIsRuleLine ? (DrawLayerId + 1) : DrawLayerId;
635       Объявляет — const FLinearColor* Color = bIsRuleLine ? &RuleColor : &RegularColor;
636       Если (FMath::IsNearlyEqual(LocalGridOrigin.Y, ImageOffsetY, 1.0f))
638         Записывает в Color значение &CenterColor
641       Записывает в LinePoints[0] значение FVector2D(0.0f, ImageOffsetY)
642       Записывает в LinePoints[1] значение FVector2D(AllottedGeometry.GetLocalSize().X, ImageOffsetY)
644       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, Layer, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, *Color, bAntialias)
656   Цикл — for (int32 GridIndex = 0; ImageOffsetX < AllottedGeometry.GetLocalSize().X; ImageOffsetX += GridCellSize, ++GridIndex)
658     Если (ImageOffsetX >= 0.0f)
660       Объявляет — const bool bIsRuleLine = (GridIndex % RulePeriod) == 0;
661       Объявляет — const int32 Layer = bIsRuleLine ? (DrawLayerId + 1) : DrawLayerId;
663       Объявляет — const FLinearColor* Color = bIsRuleLine ? &RuleColor : &RegularColor;
664       Если (FMath::IsNearlyEqual(LocalGridOrigin.X, ImageOffsetX, 1.0f))
666         Записывает в Color значение &CenterColor
669       Записывает в LinePoints[0] значение FVector2D(ImageOffsetX, 0.0f)
670       Записывает в LinePoints[1] значение FVector2D(ImageOffsetX, AllottedGeometry.GetLocalSize().Y)
672       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, Layer, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, *Color, bAntialias)
684 Обновляет DrawLayerId операцией += с 2
```

<a id="sym-872450"></a>

## SDMXPixelMappingSurface::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 23 · function

```
SDMXPixelMappingSurface::SLATE_BEGIN_ARGS(SDMXPixelMappingSurface)
```

AST · строки 23–25

```
24 Инициализирует — : _AllowContinousZoomInterpolation(false)
25 Пустое тело функции.
```

<a id="sym-872451"></a>

## SDMXPixelMappingSurface::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 28 · prototype

```
SDMXPixelMappingSurface::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this designers content (optional)
```

<a id="sym-872452"></a>

## SDMXPixelMappingSurface::Tick

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 36 · prototype

```
void SDMXPixelMappingSurface::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0873.md#sym-872424)

Комментарий исходника

```
SWidget interface
```

<a id="sym-872453"></a>

## SDMXPixelMappingSurface::OnCursorQuery

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 37 · prototype

```
FCursorReply SDMXPixelMappingSurface::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872425)

<a id="sym-872454"></a>

## SDMXPixelMappingSurface::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 38 · prototype

```
FReply SDMXPixelMappingSurface::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872428)

<a id="sym-872455"></a>

## SDMXPixelMappingSurface::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 39 · prototype

```
FReply SDMXPixelMappingSurface::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872429)

<a id="sym-872456"></a>

## SDMXPixelMappingSurface::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 40 · prototype

```
FReply SDMXPixelMappingSurface::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872430)

<a id="sym-872457"></a>

## SDMXPixelMappingSurface::OnMouseWheel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 41 · prototype

```
FReply SDMXPixelMappingSurface::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872431)

<a id="sym-872458"></a>

## SDMXPixelMappingSurface::OnTouchGesture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 42 · prototype

```
FReply SDMXPixelMappingSurface::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872432)

<a id="sym-872459"></a>

## SDMXPixelMappingSurface::OnTouchEnded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 43 · prototype

```
FReply SDMXPixelMappingSurface::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872433)

<a id="sym-872460"></a>

## SDMXPixelMappingSurface::OnPaint

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 44 · prototype

```
int32 SDMXPixelMappingSurface::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872426)

<a id="sym-872461"></a>

## SDMXPixelMappingSurface::SupportsKeyboardFocus

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 45 · function

```
bool SDMXPixelMappingSurface::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-872462"></a>

## SDMXPixelMappingSurface::GetViewOffset

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 49 · prototype

```
FVector2D SDMXPixelMappingSurface::GetViewOffset() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872434)

Комментарий исходника

```
Returns the view offset
```

<a id="sym-872463"></a>

## SDMXPixelMappingSurface::GetZoomAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 52 · prototype

```
float SDMXPixelMappingSurface::GetZoomAmount() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872435)

Комментарий исходника

```
Gets the current zoom factor.
```

<a id="sym-872464"></a>

## SDMXPixelMappingSurface::GetToolkit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 55 · function

```
TSharedPtr<FDMXPixelMappingToolkit> SDMXPixelMappingSurface::GetToolkit()
```

Возвращает результат WeakToolkit.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает WeakToolkit.Pin()
```

<a id="sym-872465"></a>

## SDMXPixelMappingSurface::ZoomToFit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 58 · prototype

```
void SDMXPixelMappingSurface::ZoomToFit(bool bInstantZoom)
```

[Разбор связанной реализации](symbols-0873.md#sym-872441)

Комментарий исходника

```
Zooms to fit content
```

<a id="sym-872466"></a>

## SDMXPixelMappingSurface::OnPaintBackground

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 61 · prototype

```
void SDMXPixelMappingSurface::OnPaintBackground(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872427)

<a id="sym-872467"></a>

## SDMXPixelMappingSurface::PaintBackgroundAsLines

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 63 · prototype

```
void SDMXPixelMappingSurface::PaintBackgroundAsLines(const FSlateBrush * BackgroundImage,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872449)

<a id="sym-872468"></a>

## SDMXPixelMappingSurface::ChangeZoomLevel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 65 · prototype

```
void SDMXPixelMappingSurface::ChangeZoomLevel(int32 ZoomLevelDelta,const FVector2D & WidgetSpaceZoomOrigin,bool bOverrideZoomLimiting)
```

[Разбор связанной реализации](symbols-0873.md#sym-872436)

<a id="sym-872469"></a>

## SDMXPixelMappingSurface::PostChangedZoom

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 67 · prototype

```
void SDMXPixelMappingSurface::PostChangedZoom()
```

[Разбор связанной реализации](symbols-0873.md#sym-872438)

<a id="sym-872470"></a>

## SDMXPixelMappingSurface::ScrollToLocation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 69 · prototype

```
bool SDMXPixelMappingSurface::ScrollToLocation(const FGeometry & MyGeometry,FVector2D DesiredCenterPosition,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0873.md#sym-872439)

<a id="sym-872471"></a>

## SDMXPixelMappingSurface::ZoomToLocation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 71 · prototype

```
bool SDMXPixelMappingSurface::ZoomToLocation(const FVector2D & CurrentSizeWithoutZoom,const FVector2D & DesiredSize,bool bDoneScrolling)
```

[Разбор связанной реализации](symbols-0873.md#sym-872440)

<a id="sym-872472"></a>

## SDMXPixelMappingSurface::GetZoomText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 73 · prototype

```
FText SDMXPixelMappingSurface::GetZoomText() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872442)

<a id="sym-872473"></a>

## SDMXPixelMappingSurface::GetZoomTextColorAndOpacity

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 74 · prototype

```
FSlateColor SDMXPixelMappingSurface::GetZoomTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872443)

<a id="sym-872474"></a>

## SDMXPixelMappingSurface::ComputeSensibleBounds

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 76 · prototype

```
FSlateRect SDMXPixelMappingSurface::ComputeSensibleBounds() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872437)

<a id="sym-872475"></a>

## SDMXPixelMappingSurface::GraphCoordToPanelCoord

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 78 · prototype

```
FVector2D SDMXPixelMappingSurface::GraphCoordToPanelCoord(const FVector2D & GraphSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872445)

<a id="sym-872476"></a>

## SDMXPixelMappingSurface::PanelCoordToGraphCoord

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 79 · prototype

```
FVector2D SDMXPixelMappingSurface::PanelCoordToGraphCoord(const FVector2D & PanelSpaceCoordinate) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872446)

<a id="sym-872477"></a>

## SDMXPixelMappingSurface::ComputeAreaBounds

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 82 · prototype

```
FSlateRect SDMXPixelMappingSurface::ComputeAreaBounds() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872444)

<a id="sym-872478"></a>

## SDMXPixelMappingSurface::GetGridScaleAmount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 83 · prototype

```
float SDMXPixelMappingSurface::GetGridScaleAmount() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872448)

<a id="sym-872479"></a>

## SDMXPixelMappingSurface::GetGraphRulePeriod

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 84 · prototype

```
int32 SDMXPixelMappingSurface::GetGraphRulePeriod() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872447)

<a id="sym-872480"></a>

## SDMXPixelMappingSurface::GetGridSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 85 · prototype

```
int32 SDMXPixelMappingSurface::GetGridSize() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872481"></a>

## SDMXPixelMappingSurface::HandleZoomToFit

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingSurface.h, строка 155 · prototype

```
EActiveTimerReturnType SDMXPixelMappingSurface::HandleZoomToFit(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0873.md#sym-872423)

Комментарий исходника

```
Active timer that handles deferred zooming until the target zoom is reached
```

<a id="sym-872482"></a>

## SDMXPixelMappingTransformHandle::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 18 · function

```
void SDMXPixelMappingTransformHandle::Construct(const FArguments & InArgs,TSharedPtr<SDMXPixelMappingDesignerView> InDesignerView,EDMXPixelMappingTransformDirection InTransformDirection,TAttribute<FVector2D> InOffset)
```

AST · строки 18–36

```
20 Записывает в TransformDirection значение InTransformDirection
21 Записывает в DesignerViewWeakPtr значение InDesignerView
22 Записывает в Offset значение InOffset
24 Записывает в Action значение EDMXPixelMappingTransformAction::None
26 Записывает в DragDirection значение ComputeDragDirection(InTransformDirection)
27 Записывает в DragOrigin значение ComputeOrigin(InTransformDirection)
29 Вызывает SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SDMXPixelMappingTransformHandle::GetHandleVisibility))
31 Операция — ChildSlot [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("UMGEditor.TransformHandle")) ]
```

<a id="sym-872483"></a>

## SDMXPixelMappingTransformHandle::GetHandleVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 38 · function

```
EVisibility SDMXPixelMappingTransformHandle::GetHandleVisibility() const
```

AST · строки 38–52

```
40 Если (TransformDirection == EDMXPixelMappingTransformDirection::BottomRight)
42   Возвращает EVisibility::Visible
45 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = DesignerViewWeakPtr.IsValid() ? DesignerViewWeakPtr.Pin()->GetToolkit() : nullptr;
46 Если (Toolkit.IsValid() && Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Resize)
48   Возвращает EVisibility::Visible
51 Возвращает EVisibility::Hidden
```

<a id="sym-872484"></a>

## SDMXPixelMappingTransformHandle::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 54 · function

```
FReply SDMXPixelMappingTransformHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 54–99

```
56 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = DesignerViewWeakPtr.IsValid() ? DesignerViewWeakPtr.Pin()->GetToolkit() : nullptr;
57 Если (!Toolkit.IsValid() || MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
59   Возвращает FReply::Unhandled()
62 Объявляет — const FVector2D LocalSize = MyGeometry.GetLocalSize();
63 Объявляет — const FVector2D LocalCursorPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
66 Объявляет — constexpr double MouseThreshold = 10.0;
67 Если (LocalCursorPos.X < LocalSize.X - MouseThreshold || LocalCursorPos.Y < LocalSize.Y - MouseThreshold)
70   Возвращает FReply::Unhandled()
70   Операция — ;
73 Записывает в Action значение ComputeActionAtLocation(MyGeometry, MouseEvent)
75 Объявляет — const TSet<FDMXPixelMappingComponentReference> SelectedComponentReferences = Toolkit->GetSelectedComponents();
76 Если (const FDMXPixelMappingComponentReference* ComponentReference = SelectedComponentReferences.FindArbitraryElement())
78   Объявляет — UDMXPixelMappingBaseComponent* Component = ComponentReference->GetComponent();
80   Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(Component))
82     Записывает в InitialSize значение OutputComponent->GetSize()
83     Записывает в InitialRotation значение OutputComponent->GetRotation()
86   Записывает в MouseDownPosition значение MouseEvent.GetScreenSpacePosition()
88   Объявляет — const FText TransactionText = Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Resize ? LOCTEXT("ResizePixelMappingComponent", "PixelMapping: Resize Component") : LOCTEXT("RotatePixelMappingComponent", "PixelMapping: Rotate Component");
92   Записывает в ScopedTransaction значение MakeShareable<FScopedTransaction>(new FScopedTransaction(TransactionText))
93   Вызывает Component->Modify()
95   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
98 Возвращает FReply::Unhandled()
```

<a id="sym-872485"></a>

## SDMXPixelMappingTransformHandle::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 101 · function

```
FReply SDMXPixelMappingTransformHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 101–141

```
103 Вызывает RequestApplyTransformHandle.Invalidate()
105 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = DesignerViewWeakPtr.IsValid() ? DesignerViewWeakPtr.Pin()->GetToolkit() : nullptr;
106 Если (!Toolkit.IsValid() || !HasMouseCapture() || MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
108   Возвращает FReply::Unhandled()
111 Записывает в Action значение EDMXPixelMappingTransformAction::None
113 Объявляет — const TSet<FDMXPixelMappingComponentReference> SelectedComponentReferences = Toolkit->GetSelectedComponents();
114 Перебор — for (const FDMXPixelMappingComponentReference& ComponentReference : SelectedComponentReferences)
116   Если (UDMXPixelMappingOutputComponent* EditedComponent = Cast<UDMXPixelMappingOutputComponent>(ComponentReference.GetComponent()))
118     Объявляет — const FVector2D& CursorPosition = MouseEvent.GetScreenSpacePosition();
120     Вызывает EditedComponent->Modify()
121     Если (Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Resize)
123       Вызывает Resize(EditedComponent, CursorPosition, MyGeometry.Scale)
125     Иначе
125       Если (Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Rotate)
127         Вызывает Rotate(EditedComponent, CursorPosition, MyGeometry.Scale)
129       Иначе
131         Вызывает checkf(0, TEXT("Unhandled enum value"))
134     Вызывает ScopedTransaction.Reset()
136     Возвращает FReply::Handled().ReleaseMouseCapture()
140 Возвращает FReply::Unhandled()
```

<a id="sym-872486"></a>

## SDMXPixelMappingTransformHandle::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 143 · function

```
FReply SDMXPixelMappingTransformHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 143–187

```
145 Объявляет — TSharedPtr<FDMXPixelMappingToolkit> Toolkit = DesignerViewWeakPtr.IsValid() ? DesignerViewWeakPtr.Pin()->GetToolkit() : nullptr;
146 Если (!Toolkit.IsValid() || Action == EDMXPixelMappingTransformAction::None)
148   Возвращает FReply::Unhandled()
151 Если (RequestApplyTransformHandle.IsValid())
153   Возвращает FReply::Unhandled()
156 Объявляет — const TSet<FDMXPixelMappingComponentReference> SelectedComponentReferences = Toolkit->GetSelectedComponents();
157 Перебор — for (const FDMXPixelMappingComponentReference& ComponentReference : SelectedComponentReferences)
159   Объявляет — UDMXPixelMappingOutputComponent* EditedComponent = Cast<UDMXPixelMappingOutputComponent>(ComponentReference.GetComponent());
160   Если (!EditedComponent)
162     Переходит к следующей итерации — continue;
165   Объявляет — const FVector2D& CursorPosition = MouseEvent.GetScreenSpacePosition();
166   Записывает в RequestApplyTransformHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda( [this, EditedComponent, CursorPosition, MyGeometry, Toolkit]() { if (Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Resize) { Resize(EditedComponent, CursorPosition, MyGeometry.Scale); } else if (Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Rotate) { Rotate(EditedComponent, CursorPosition, MyGeometry.Scale); } else { checkf(0, TEXT("Unhandled enum value")); } RequestApplyTransformHandle.Invalidate(); }))
186 Возвращает FReply::Unhandled()
```

<a id="sym-872487"></a>

## SDMXPixelMappingTransformHandle::OnMouseMove::__anon0879d4510102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 168 · function

```
SDMXPixelMappingTransformHandle::OnMouseMove::__anon0879d4510102()
```

Лямбда AST · строки 168–183

```
167 Захват лямбды — [this, EditedComponent, CursorPosition, MyGeometry, Toolkit]
169 Если (Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Resize)
171   Вызывает Resize(EditedComponent, CursorPosition, MyGeometry.Scale)
173 Иначе
173   Если (Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Rotate)
175     Вызывает Rotate(EditedComponent, CursorPosition, MyGeometry.Scale)
177   Иначе
179     Вызывает checkf(0, TEXT("Unhandled enum value"))
182 Вызывает RequestApplyTransformHandle.Invalidate()
```

<a id="sym-872488"></a>

## SDMXPixelMappingTransformHandle::OnCursorQuery

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 189 · function

```
FCursorReply SDMXPixelMappingTransformHandle::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 189–219

```
191 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = DesignerViewWeakPtr.Pin()->GetToolkit();
192 Если (!Toolkit.IsValid())
194   Возвращает FCursorReply::Unhandled()
197 Если (Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Resize)
199   Выбор ветви — switch (TransformDirection)
201     Ветка EDMXPixelMappingTransformDirection::BottomRight
202       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeSouthEast)
203     Ветка EDMXPixelMappingTransformDirection::BottomCenter
204       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
205     Ветка EDMXPixelMappingTransformDirection::CenterRight
206       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
209 Иначе
209   Если (Toolkit->GetTransformHandleMode() == UE::DMX::EDMXPixelMappingTransformHandleMode::Rotate)
211     Возвращает FCursorReply::Cursor(EMouseCursor::CardinalCross)
213   Иначе
215     Вызывает checkf(0, TEXT("Unhandled enum value"))
218 Возвращает FCursorReply::Unhandled()
```

<a id="sym-872489"></a>

## SDMXPixelMappingTransformHandle::Rotate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 221 · function

```
void SDMXPixelMappingTransformHandle::Rotate(UDMXPixelMappingOutputComponent * OutputComponent,const FVector2D & CursorPosition,double WidgetScale)
```

AST · строки 221–241

```
223 Если (!OutputComponent)
225   Завершает вызов без значения
229 Объявляет — const FVector2D MouseDownToCurorPosition = CursorPosition - MouseDownPosition;
230 Объявляет — const FVector2D MouseDownToCursorPositionGraphSpace = MouseDownToCurorPosition / DesignerViewWeakPtr.Pin()->GetZoomAmount() / WidgetScale;
232 Объявляет — const FVector2D InitialCenterToBottomRight = OutputComponent->GetSize().GetRotated(InitialRotation) / 2.0;
233 Объявляет — const FVector2D NewCenterToBottomRight = InitialCenterToBottomRight + MouseDownToCursorPositionGraphSpace;
235 Объявляет — const double DotProdcutNormalized = FVector2D::DotProduct(InitialCenterToBottomRight.GetSafeNormal(), NewCenterToBottomRight.GetSafeNormal());
236 Объявляет — const double Sign = FVector2D::CrossProduct(InitialCenterToBottomRight, NewCenterToBottomRight) > 0.0 ? 1.0 : -1.0;
237 Объявляет — const double NewAngle = Sign * FMath::UnwindRadians(FMath::Acos(DotProdcutNormalized));
239 Вызывает OutputComponent->Modify()
240 Вызывает OutputComponent->SetRotation(InitialRotation + FMath::RadiansToDegrees(NewAngle))
```

<a id="sym-872490"></a>

## SDMXPixelMappingTransformHandle::Resize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 243 · function

```
void SDMXPixelMappingTransformHandle::Resize(UDMXPixelMappingOutputComponent * OutputComponent,const FVector2D & CursorPosition,double WidgetScale)
```

AST · строки 243–263

```
245 Если (!OutputComponent)
247   Завершает вызов без значения
251 Объявляет — const FVector2D MouseDownToCurorPosition = CursorPosition - MouseDownPosition;
252 Объявляет — const FVector2D MouseDownToCursorPositionGraphSpace = MouseDownToCurorPosition / DesignerViewWeakPtr.Pin()->GetZoomAmount() / WidgetScale;
255 Объявляет — const FVector2D ResizeTranslation = MouseDownToCursorPositionGraphSpace.GetRotated(-OutputComponent->GetRotation()) * DragDirection;
256 Объявляет — const FVector2D RequestedSize = InitialSize + ResizeTranslation;
258 Объявляет — const FVector2D NewSize = GetSnapSize(OutputComponent, RequestedSize);
259 Объявляет — const FVector2D OldSize = OutputComponent->GetSize();
261 Вызывает OutputComponent->Modify()
262 Вызывает OutputComponent->SetSize(NewSize)
```

<a id="sym-872491"></a>

## SDMXPixelMappingTransformHandle::GetSnapSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 265 · function

```
FVector2D SDMXPixelMappingTransformHandle::GetSnapSize(UDMXPixelMappingOutputComponent * OutputComponent,const FVector2D & RequestedSize) const
```

AST · строки 265–310

```
267 Объявляет — const TSharedPtr<FDMXPixelMappingToolkit> Toolkit = DesignerViewWeakPtr.Pin()->GetToolkit();
268 Если (!Toolkit.IsValid() || !OutputComponent || !OutputComponent->GetRendererComponent())
270   Возвращает FVector2D::Clamp(RequestedSize, FVector2D(1.f, 1.f), RequestedSize)
272 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = OutputComponent->GetRendererComponent();
274 Объявляет — const UDMXPixelMapping* PixelMapping = Toolkit->GetDMXPixelMapping();
275 Если (!PixelMapping || !PixelMapping->bGridSnappingEnabled)
277   Возвращает FVector2D::Clamp(RequestedSize, FVector2D(1.f, 1.f), RequestedSize)
280 Объявляет — const FVector2D CellSize = [PixelMapping, RendererComponent]() { const FVector2D TextureSize = RendererComponent->GetSize(); return TextureSize / FVector2D(PixelMapping->SnapGridColumns, PixelMapping->SnapGridRows); }();
287 Объявляет — const FVector2D RequestedBottomRight = OutputComponent->GetPositionRotated() + RequestedSize;
288 Объявляет — const int32 BottomColumn = FMath::RoundHalfToZero(RequestedBottomRight.X / CellSize.X);
289 Объявляет — const int32 RightRow = FMath::RoundHalfToZero(RequestedBottomRight.Y / CellSize.Y);
291 Объявляет — FVector2D NewBottomRight = OutputComponent->GetPositionRotated() + RequestedSize;
292 Если (DragDirection.X > 0.f)
295   Записывает в NewBottomRight.X значение BottomColumn * CellSize.X
298 Если (DragDirection.Y > 0.f)
301   Записывает в NewBottomRight.Y значение RightRow * CellSize.Y
304 Объявляет — const FVector2D SnapSize = NewBottomRight - OutputComponent->GetPositionRotated();
305 Объявляет — FVector2D SnapSizeClamped;
306 Записывает в SnapSizeClamped.X значение FMath::Max(SnapSize.X, 1.f)
307 Записывает в SnapSizeClamped.Y значение FMath::Max(SnapSize.Y, 1.f)
309 Возвращает SnapSizeClamped
```

<a id="sym-872492"></a>

## SDMXPixelMappingTransformHandle::GetSnapSize::__anon0879d4510202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 281 · function

```
SDMXPixelMappingTransformHandle::GetSnapSize::__anon0879d4510202()
```

Лямбда AST · строки 281–284

```
280 Захват лямбды — [PixelMapping, RendererComponent]
282 Объявляет — const FVector2D TextureSize = RendererComponent->GetSize();
283 Возвращает TextureSize / FVector2D(PixelMapping->SnapGridColumns, PixelMapping->SnapGridRows)
```

<a id="sym-872493"></a>

## SDMXPixelMappingTransformHandle::ComputeDragDirection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 312 · function

```
FVector2D SDMXPixelMappingTransformHandle::ComputeDragDirection(EDMXPixelMappingTransformDirection InTransformDirection) const
```

AST · строки 312–325

```
314 Выбор ветви — switch ( InTransformDirection )
316   Ветка EDMXPixelMappingTransformDirection::CenterRight
317     Возвращает FVector2D(1, 0)
318   Ветка EDMXPixelMappingTransformDirection::BottomCenter
319     Возвращает FVector2D(0, 1)
320   Ветка EDMXPixelMappingTransformDirection::BottomRight
321     Возвращает FVector2D(1, 1)
324 Возвращает FVector2D(0, 0)
```

<a id="sym-872494"></a>

## SDMXPixelMappingTransformHandle::ComputeOrigin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 327 · function

```
FVector2D SDMXPixelMappingTransformHandle::ComputeOrigin(EDMXPixelMappingTransformDirection InTransformDirection) const
```

AST · строки 327–342

```
329 Объявляет — FVector2D Size(10, 10);
331 Выбор ветви — switch ( InTransformDirection )
333   Ветка EDMXPixelMappingTransformDirection::CenterRight
334     Возвращает Size * FVector2D(0, 0.5)
335   Ветка EDMXPixelMappingTransformDirection::BottomCenter
336     Возвращает Size * FVector2D(0.5, 0)
337   Ветка EDMXPixelMappingTransformDirection::BottomRight
338     Возвращает Size * FVector2D(0, 0)
341 Возвращает FVector2D(0, 0)
```

<a id="sym-872495"></a>

## SDMXPixelMappingTransformHandle::ComputeActionAtLocation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.cpp, строка 344 · function

```
EDMXPixelMappingTransformAction SDMXPixelMappingTransformHandle::ComputeActionAtLocation(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 344–356

```
346 Объявляет — FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
347 Объявляет — FVector2D GrabOriginOffset = LocalPosition - DragOrigin;
348 Если ( GrabOriginOffset.SizeSquared() < 36.f )
350   Возвращает EDMXPixelMappingTransformAction::Primary
352 Иначе
354   Возвращает EDMXPixelMappingTransformAction::Secondary
```

<a id="sym-872496"></a>

## SDMXPixelMappingTransformHandle::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 39 · function

```
SDMXPixelMappingTransformHandle::SLATE_BEGIN_ARGS(SDMXPixelMappingTransformHandle)
```

AST · строки 39–41

```
40 Инициализирует — : _Offset(FVector2D(0, 0))
41 Пустое тело функции.
```

<a id="sym-872497"></a>

## SDMXPixelMappingTransformHandle::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 42 · prototype

```
SDMXPixelMappingTransformHandle::SLATE_ATTRIBUTE(FVector2D,Offset)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-872498"></a>

## SDMXPixelMappingTransformHandle::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 48 · prototype

```
FReply SDMXPixelMappingTransformHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872484)

Комментарий исходника

```
SWidget interface
```

<a id="sym-872499"></a>

## SDMXPixelMappingTransformHandle::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 49 · prototype

```
FReply SDMXPixelMappingTransformHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872485)

<a id="sym-872500"></a>

## SDMXPixelMappingTransformHandle::OnMouseMove

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 50 · prototype

```
FReply SDMXPixelMappingTransformHandle::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872486)

<a id="sym-872501"></a>

## SDMXPixelMappingTransformHandle::OnCursorQuery

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 51 · prototype

```
FCursorReply SDMXPixelMappingTransformHandle::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872488)

<a id="sym-872502"></a>

## SDMXPixelMappingTransformHandle::GetTransformDirection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 54 · function

```
EDMXPixelMappingTransformDirection SDMXPixelMappingTransformHandle::GetTransformDirection() const
```

AST · строки 54–54

```
54 Возвращает TransformDirection
```

<a id="sym-872503"></a>

## SDMXPixelMappingTransformHandle::GetOffset

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 55 · function

```
FVector2D SDMXPixelMappingTransformHandle::GetOffset() const
```

Возвращает результат Offset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает Offset.Get()
```

<a id="sym-872504"></a>

## SDMXPixelMappingTransformHandle::GetHandleVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 58 · prototype

```
EVisibility SDMXPixelMappingTransformHandle::GetHandleVisibility() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872483)

<a id="sym-872505"></a>

## SDMXPixelMappingTransformHandle::Rotate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 61 · prototype

```
void SDMXPixelMappingTransformHandle::Rotate(UDMXPixelMappingOutputComponent * OutputComponent,const FVector2D & CursorPosition,double WidgetScale)
```

[Разбор связанной реализации](symbols-0873.md#sym-872489)

Комментарий исходника

```
Rotate the component
```

<a id="sym-872506"></a>

## SDMXPixelMappingTransformHandle::Resize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 64 · prototype

```
void SDMXPixelMappingTransformHandle::Resize(UDMXPixelMappingOutputComponent * OutputComponent,const FVector2D & CursorPosition,double WidgetScale)
```

[Разбор связанной реализации](symbols-0873.md#sym-872490)

Комментарий исходника

```
Resizes the component
```

<a id="sym-872507"></a>

## SDMXPixelMappingTransformHandle::GetSnapSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 67 · prototype

```
FVector2D SDMXPixelMappingTransformHandle::GetSnapSize(UDMXPixelMappingOutputComponent * OutputComponent,const FVector2D & RequestedSize) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872491)

Комментарий исходника

```
Utiltity that returns the snap size of an output component. Note, this snaps to pixels if grid snapping is disabled.
```

<a id="sym-872508"></a>

## SDMXPixelMappingTransformHandle::ComputeActionAtLocation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 69 · prototype

```
EDMXPixelMappingTransformAction SDMXPixelMappingTransformHandle::ComputeActionAtLocation(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872495)

<a id="sym-872509"></a>

## SDMXPixelMappingTransformHandle::ComputeDragDirection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 71 · prototype

```
FVector2D SDMXPixelMappingTransformHandle::ComputeDragDirection(EDMXPixelMappingTransformDirection InTransformDirection) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872493)

<a id="sym-872510"></a>

## SDMXPixelMappingTransformHandle::ComputeOrigin

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingTransformHandle.h, строка 72 · prototype

```
FVector2D SDMXPixelMappingTransformHandle::ComputeOrigin(EDMXPixelMappingTransformDirection InTransformDirection) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872494)

<a id="sym-872511"></a>

## SDMXPixelMappingZoomPan::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.cpp, строка 11 · function

```
void SDMXPixelMappingZoomPan::Construct(const FArguments & InArgs)
```

AST · строки 11–22

```
13 Записывает в bHasRelativeLayoutScale значение true
15 Записывает в ViewOffset значение InArgs._ViewOffset
16 Записывает в ZoomAmount значение InArgs._ZoomAmount
18 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-872512"></a>

## SDMXPixelMappingZoomPan::SetContent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.cpp, строка 24 · function

```
void SDMXPixelMappingZoomPan::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 24–30

```
26 Операция — ChildSlot [ InContent ]
```

<a id="sym-872513"></a>

## SDMXPixelMappingZoomPan::OnArrangeChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.cpp, строка 32 · function

```
void SDMXPixelMappingZoomPan::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 32–49

```
34 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
35 Если ( ArrangedChildren.Accepts(ChildVisibility) )
37   Объявляет — const FMargin SlotPadding(ChildSlot.GetPadding());
38   Объявляет — AlignmentArrangeResult XResult = AlignChild<Orient_Horizontal>(AllottedGeometry.Size.X, ChildSlot, SlotPadding, 1);
39   Объявляет — AlignmentArrangeResult YResult = AlignChild<Orient_Vertical>(AllottedGeometry.Size.Y, ChildSlot, SlotPadding, 1);
41   Объявляет — const FVector2D Size = ChildSlot.GetWidget()->GetDesiredSize().ClampAxes(0.f, GMaxTextureDimensions);
42   Вызывает ArrangedChildren.AddWidget( ChildVisibility, AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(XResult.Offset, YResult.Offset) - ViewOffset.Get(), ChildSlot.GetWidget()->GetDesiredSize(), ZoomAmount.Get() ) )
```

<a id="sym-872514"></a>

## SDMXPixelMappingZoomPan::GetRelativeLayoutScale

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.cpp, строка 51 · function

```
float SDMXPixelMappingZoomPan::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

Возвращает результат ZoomAmount.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает ZoomAmount.Get()
```

<a id="sym-872515"></a>

## SDMXPixelMappingZoomPan::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.h, строка 17 · function

```
SDMXPixelMappingZoomPan::SLATE_BEGIN_ARGS(SDMXPixelMappingZoomPan)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-872516"></a>

## SDMXPixelMappingZoomPan::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.h, строка 19 · prototype

```
SDMXPixelMappingZoomPan::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this designers content (optional)
```

<a id="sym-872517"></a>

## SDMXPixelMappingZoomPan::SetContent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.h, строка 34 · prototype

```
void SDMXPixelMappingZoomPan::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872512)

Комментарий исходника

```
Sets the content for this border

@param	InContent	The widget to use as content for the border
```

<a id="sym-872518"></a>

## SDMXPixelMappingZoomPan::OnArrangeChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.h, строка 37 · prototype

```
void SDMXPixelMappingZoomPan::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872513)

<a id="sym-872519"></a>

## SDMXPixelMappingZoomPan::GetRelativeLayoutScale

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/Private/Widgets/SDMXPixelMappingZoomPan.h, строка 39 · prototype

```
float SDMXPixelMappingZoomPan::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872514)

<a id="sym-872520"></a>

## FDMXPixelMappingComponentWidget::FDMXPixelMappingComponentWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 10 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDMXPixelMappingComponentWidget::FDMXPixelMappingComponentWidget(TSharedPtr<SDMXPixelMappingComponentBox> InComponentBox,TSharedPtr<SDMXPixelMappingComponentLabel> InComponentLabel,bool bShowLabelAbove)
```

AST · строки 10–30

```
11 Инициализирует — : ComponentBox(InComponentBox) , ComponentLabel(InComponentLabel) , bLabelAbove(bShowLabelAbove)
16 Если (!InComponentBox.IsValid())
18   Записывает в ComponentBox значение SNew(SDMXPixelMappingComponentBox)
23 Если (!InComponentLabel.IsValid())
25   Записывает в ComponentLabel значение SNew(SDMXPixelMappingComponentLabel) .bAlignAbove(bShowLabelAbove) .bScaleToSize(true)
```

<a id="sym-872521"></a>

## FDMXPixelMappingComponentWidget::AddToCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 32 · function

```
void FDMXPixelMappingComponentWidget::AddToCanvas(const TSharedRef<SConstraintCanvas> & Canvas,float ZOrder)
```

AST · строки 32–54

```
34 Вызывает RemoveFromCanvas()
36 Записывает в OuterCanvas значение Canvas
38 Операция — OuterCanvas->AddSlot() .AutoSize(true) .Alignment(FVector2D::ZeroVector) .ZOrder(ZOrder) .Expose(ComponentSlot) [ ComponentBox.ToSharedRef() ]
47 Операция — OuterCanvas->AddSlot() .AutoSize(true) .Expose(LabelSlot) .Alignment(FVector2D::ZeroVector) [ ComponentLabel.ToSharedRef() ]
```

<a id="sym-872522"></a>

## FDMXPixelMappingComponentWidget::~FDMXPixelMappingComponentWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 56 · function

```
FDMXPixelMappingComponentWidget::~FDMXPixelMappingComponentWidget()
```

Передаёт управление RemoveFromCanvas без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает RemoveFromCanvas()
```

<a id="sym-872523"></a>

## FDMXPixelMappingComponentWidget::RemoveFromCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 61 · function

```
void FDMXPixelMappingComponentWidget::RemoveFromCanvas()
```

AST · строки 61–72

```
63 Если (OuterCanvas.IsValid() && ComponentSlot && LabelSlot)
65   Вызывает OuterCanvas->RemoveSlot(ComponentSlot->GetWidget())
66   Вызывает OuterCanvas->RemoveSlot(LabelSlot->GetWidget())
69 Записывает в ComponentSlot значение nullptr
70 Записывает в LabelSlot значение nullptr
71 Вызывает OuterCanvas.Reset()
```

<a id="sym-872524"></a>

## FDMXPixelMappingComponentWidget::SetZOrder

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 74 · function

```
void FDMXPixelMappingComponentWidget::SetZOrder(float ZOrder)
```

AST · строки 74–80

```
76 Если (OuterCanvas.IsValid())
78   Вызывает ComponentSlot->SetZOrder(ZOrder)
```

<a id="sym-872525"></a>

## FDMXPixelMappingComponentWidget::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 82 · function

```
void FDMXPixelMappingComponentWidget::SetPosition(const FVector2D & LocalPosition)
```

AST · строки 82–92

```
84 Если (OuterCanvas.IsValid() && ComponentSlot && LabelSlot)
87   Объявляет — const FVector2D UIPosition = FVector2D(LocalPosition.X + 0.5f, LocalPosition.Y + 0.5f);
89   Вызывает ComponentSlot->SetOffset(FMargin(UIPosition.X, UIPosition.Y, 0.f, 0.f))
90   Вызывает LabelSlot->SetOffset(FMargin(UIPosition.X, UIPosition.Y, 0.f, 0.f))
```

<a id="sym-872526"></a>

## FDMXPixelMappingComponentWidget::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 94 · function

```
void FDMXPixelMappingComponentWidget::SetSize(const FVector2D & LocalSize)
```

AST · строки 94–101

```
97 Объявляет — FVector2D Size = FVector2D(FMath::Max(LocalSize.X, 1.f), FMath::Max(LocalSize.Y, 1.f));
99 Вызывает ComponentBox->SetLocalSize(Size)
100 Вызывает ComponentLabel->SetWidth(Size.X)
```

<a id="sym-872527"></a>

## FDMXPixelMappingComponentWidget::GetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 103 · function

```
FVector2D FDMXPixelMappingComponentWidget::GetLocalSize() const
```

AST · строки 103–106

```
105 Возвращает ComponentBox->GetCachedGeometry().GetLocalSize()
```

<a id="sym-872528"></a>

## FDMXPixelMappingComponentWidget::SetLabelText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 108 · function

```
void FDMXPixelMappingComponentWidget::SetLabelText(const FText & Text)
```

Передаёт управление ComponentLabel->SetText с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает ComponentLabel->SetText(Text)
```

<a id="sym-872529"></a>

## FDMXPixelMappingComponentWidget::SetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 113 · function

```
void FDMXPixelMappingComponentWidget::SetColor(const FLinearColor & Color)
```

Передаёт управление ComponentBox->SetBorderColor с аргументами Color. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает ComponentBox->SetBorderColor(Color)
```

<a id="sym-872530"></a>

## FDMXPixelMappingComponentWidget::GetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 118 · function

```
FLinearColor FDMXPixelMappingComponentWidget::GetColor() const
```

Возвращает результат ComponentBox->GetBorderColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает ComponentBox->GetBorderColor()
```

<a id="sym-872531"></a>

## FDMXPixelMappingComponentWidget::SetVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingComponentWidget.cpp, строка 123 · function

```
void FDMXPixelMappingComponentWidget::SetVisibility(EVisibility Visibility)
```

AST · строки 123–127

```
125 Вызывает ComponentBox->SetVisibility(Visibility)
126 Вызывает ComponentLabel->SetVisibility(Visibility)
```

<a id="sym-872532"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/DMXPixelMappingRuntimeModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,DMXPixelMappingEditorWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-872533"></a>

## SDMXPixelMappingComponentBox::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentBox.cpp, строка 12 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SDMXPixelMappingComponentBox::Construct(const FArguments & InArgs)
```

AST · строки 12–49

```
14 Вызывает SetCanTick(false)
16 Записывает в IDText значение InArgs._IDText
17 Записывает в MaxIDTextSize значение InArgs._MaxIDTextSize
19 Записывает в BorderBrush.DrawAs значение ESlateBrushDrawType::Border
20 Записывает в BorderBrush.TintColor значение FLinearColor(1.f, 0.f, 1.f)
21 Записывает в BorderBrush.Margin значение FMargin(1.f)
23 Операция — ChildSlot [ SAssignNew(ComponentBox, SBox) [ SNew(SBorder) .BorderImage(&BorderBrush) [ SAssignNew(IDTextBox, SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(MaxIDTextSize.X) .HeightOverride(MaxIDTextSize.Y) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::DownOnly) [ SAssignNew(IDTextBlock, STextBlock) .Text(InArgs._IDText) ] ] ] ] ]
48 Вызывает SetLocalSize(LocalSize)
```

<a id="sym-872534"></a>

## SDMXPixelMappingComponentBox::SetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentBox.cpp, строка 51 · function

```
void SDMXPixelMappingComponentBox::SetLocalSize(const FVector2D & NewLocalSize)
```

AST · строки 51–70

```
53 Записывает в LocalSize значение NewLocalSize
55 Вызывает ComponentBox->SetWidthOverride(NewLocalSize.X)
56 Вызывает ComponentBox->SetHeightOverride(NewLocalSize.Y)
59 Объявляет — FVector2D LocalIDTextBoxSize = ComponentBox->GetCachedGeometry().GetLocalSize();
61 Объявляет — FVector2D NewIDTextBoxSize;
62 Записывает в NewIDTextBoxSize.X значение FMath::Min(MaxIDTextSize.X - 4.f, LocalSize.X)
63 Записывает в NewIDTextBoxSize.Y значение FMath::Min(MaxIDTextSize.Y - 4.f, LocalSize.Y)
65 Записывает в NewIDTextBoxSize.X значение FMath::Min(MaxIDTextSize.X - 4.f, LocalIDTextBoxSize.X)
66 Записывает в NewIDTextBoxSize.Y значение FMath::Min(MaxIDTextSize.Y - 4.f, LocalIDTextBoxSize.Y)
68 Вызывает IDTextBox->SetWidthOverride(NewIDTextBoxSize.X)
69 Вызывает IDTextBox->SetHeightOverride(NewIDTextBoxSize.Y)
```

<a id="sym-872535"></a>

## SDMXPixelMappingComponentBox::SetIDText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentBox.cpp, строка 72 · function

```
void SDMXPixelMappingComponentBox::SetIDText(const FText & NewIDText)
```

Передаёт управление IDTextBlock->SetText с аргументами NewIDText. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает IDTextBlock->SetText(NewIDText)
```

<a id="sym-872536"></a>

## SDMXPixelMappingComponentBox::GetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentBox.cpp, строка 77 · function

```
FVector2f SDMXPixelMappingComponentBox::GetLocalSize() const
```

AST · строки 77–80

```
79 Возвращает GetCachedGeometry().GetLocalSize()
```

<a id="sym-872537"></a>

## SDMXPixelMappingComponentBox::SetBorderColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentBox.cpp, строка 82 · function

```
void SDMXPixelMappingComponentBox::SetBorderColor(const FLinearColor & Color)
```

Выполняет присваивание BorderBrush.TintColor из Color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в BorderBrush.TintColor значение Color
```

<a id="sym-872538"></a>

## SDMXPixelMappingComponentBox::GetBorderColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentBox.cpp, строка 87 · function

```
FLinearColor SDMXPixelMappingComponentBox::GetBorderColor() const
```

Возвращает результат BorderBrush.TintColor.GetSpecifiedColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает BorderBrush.TintColor.GetSpecifiedColor()
```

<a id="sym-872539"></a>

## SDMXPixelMappingComponentLabel::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentLabel.cpp, строка 13 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SDMXPixelMappingComponentLabel::Construct(const FArguments & InArgs)
```

AST · строки 13–64

```
15 Вызывает SetCanTick(false)
17 Записывает в LabelText значение InArgs._LabelText
18 Записывает в bAlignAbove значение InArgs._bAlignAbove
20 Объявляет — TSharedPtr<SWidget> LabelWidget;
21 Если (InArgs._bScaleToSize)
23   Записывает в LabelWidget значение SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::DownOnly) [ SAssignNew(LabelTextBlock, STextBlock) .Text(InArgs._LabelText) ]
32 Иначе
34   Записывает в LabelWidget значение SNew(SBox) [ SAssignNew(LabelTextBlock, STextBlock) .Text(InArgs._LabelText) ]
40 Операция — ;
42 Операция — ChildSlot [ SAssignNew(Box, SBox) .Padding(FMargin(2.f, 1.f, 2.f, 1.f)) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding_Lambda([this]() { if (bAlignAbove) { float OffsetY = LabelTextBlock->GetCachedGeometry().GetLocalSize().Y; return FMargin(2.f, -OffsetY, 2.f, 2.f); } else { return FMargin(2.f, 1.f, 2.f, 2.f); } }) [ LabelWidget.ToSharedRef() ] ]
```

<a id="sym-872540"></a>

## SDMXPixelMappingComponentLabel::Construct::__anon0eb53c4d0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentLabel.cpp, строка 49 · function

```
SDMXPixelMappingComponentLabel::Construct::__anon0eb53c4d0102()
```

Лямбда AST · строки 49–59

```
48 Захват лямбды — [this]
50 Если (bAlignAbove)
52   Объявляет — float OffsetY = LabelTextBlock->GetCachedGeometry().GetLocalSize().Y;
53   Возвращает FMargin(2.f, -OffsetY, 2.f, 2.f)
55 Иначе
57   Возвращает FMargin(2.f, 1.f, 2.f, 2.f)
```

<a id="sym-872541"></a>

## SDMXPixelMappingComponentLabel::SetWidth

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentLabel.cpp, строка 66 · function

```
void SDMXPixelMappingComponentLabel::SetWidth(const float & Width)
```

Передаёт управление Box->SetWidthOverride с аргументами Width. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает Box->SetWidthOverride(Width)
```

<a id="sym-872542"></a>

## SDMXPixelMappingComponentLabel::SetText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentLabel.cpp, строка 71 · function

```
void SDMXPixelMappingComponentLabel::SetText(const FText & Text)
```

AST · строки 71–76

```
73 Вызывает check(LabelTextBlock.IsValid())
75 Вызывает LabelTextBlock->SetText(Text)
```

<a id="sym-872543"></a>

## SDMXPixelMappingComponentLabel::GetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingComponentLabel.cpp, строка 78 · function

```
FVector2f SDMXPixelMappingComponentLabel::GetLocalSize() const
```

AST · строки 78–81

```
80 Возвращает GetCachedGeometry().GetLocalSize()
```

<a id="sym-872544"></a>

## SDMXPixelMappingScreenLayout::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingEditorWidgets.cpp, строка 19 · function

```
void SDMXPixelMappingScreenLayout::Construct(const FArguments & InArgs)
```

AST · строки 19–140

```
21 Записывает в bShowAddresses значение InArgs._bShowAddresses
22 Записывает в bShowUniverse значение InArgs._bShowUniverse
23 Записывает в LocalUniverse значение InArgs._LocalUniverse
24 Записывает в StartAddress значение InArgs._StartAddress
25 Записывает в NumXCells значение InArgs._NumXCells
26 Записывает в NumYCells значение InArgs._NumYCells
27 Записывает в Distribution значение InArgs._Distribution
28 Записывает в PixelFormat значение InArgs._PixelFormat
29 Записывает в Brush значение InArgs._Brush
31 Объявляет — const bool bShouldAddChannels = FDMXPixelMappingUtils::CanFitCellIntoChannels(PixelFormat, StartAddress);
33 Если (bShouldAddChannels)
35   Объявляет — const uint32 DMXCellStep = FDMXPixelMappingUtils::GetNumChannelsPerCell(PixelFormat);
36   Объявляет — const uint32 UniverseMaxChannels = FDMXPixelMappingUtils::GetUniverseMaxChannels(PixelFormat, StartAddress);
39   Объявляет — uint32 UniverseChannel = StartAddress;
40   Объявляет — uint32 UniverseIndex = 0;
41   Объявляет — const int32 TotalPixels = NumXCells * NumYCells;
43   Цикл — for (int32 CellID = 0; CellID < TotalPixels; ++CellID)
45     Если (UniverseChannel + (DMXCellStep - 1) > DMX_MAX_ADDRESS)
47       Записывает в UniverseChannel значение StartAddress
48       Операция — UniverseIndex++
51     Объявляет — TPair<int32, int32> AddressUniversePair;
52     Записывает в AddressUniversePair.Key значение UniverseChannel - 1 % UniverseMaxChannels + 1
53     Записывает в AddressUniversePair.Value значение LocalUniverse + UniverseIndex
54     Вызывает UnorderedList.Add(AddressUniversePair)
56     Обновляет UniverseChannel операцией += с DMXCellStep
59   Вызывает FDMXRuntimeUtils::PixelMappingDistributionSort<TPair<int32, int32>>(Distribution, NumXCells, NumYCells, UnorderedList, SortedList)
62 Вызывает SAssignNew(GridPanel, SUniformGridPanel)
64 Объявляет — uint32 XYIndex = 0;
65 Цикл — for (int32 YIndex = 0; YIndex < NumYCells; ++YIndex)
67   Цикл — for (int32 XIndex = 0; XIndex < NumXCells; ++XIndex)
69     Операция — GridPanel->AddSlot(XIndex, YIndex) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(Brush) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SBox) .Padding(FMargin(8.f, 4.f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this, XYIndex, bShouldAddChannels]() { if (bShouldAddChannels) { FString String; const TPair<int32, int32>& AddressUniversePair = SortedList[XYIndex]; if (bShowUniverse) { String = FString::FromInt(AddressUniversePair.Value); if (bShowAddresses) { String += TEXT(" : "); } } if (bShowAddresses) { String += FString::FromInt(AddressUniversePair.Key); } return FText::FromString(String); } else { return FText::GetEmpty(); } }))) ] ] ] ] ]
132     Операция — XYIndex++
136 Операция — ChildSlot [ GridPanel.ToSharedRef() ]
```

<a id="sym-872545"></a>

## SDMXPixelMappingScreenLayout::Construct::__anon18a02a180102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingEditorWidgets.cpp, строка 98 · function

```
SDMXPixelMappingScreenLayout::Construct::__anon18a02a180102()
```

Лямбда AST · строки 98–124

```
97 Захват лямбды — [this, XYIndex, bShouldAddChannels]
99 Если (bShouldAddChannels)
101   Объявляет — FString String;
102   Объявляет — const TPair<int32, int32>& AddressUniversePair = SortedList[XYIndex];
104   Если (bShowUniverse)
106     Записывает в String значение FString::FromInt(AddressUniversePair.Value)
108     Если (bShowAddresses)
110       Обновляет String операцией += с TEXT(" : ")
113   Если (bShowAddresses)
115     Обновляет String операцией += с FString::FromInt(AddressUniversePair.Key)
118   Возвращает FText::FromString(String)
120 Иначе
122   Возвращает FText::GetEmpty()
```

<a id="sym-872546"></a>

## SDMXPixelMappingSimpleScreenLayout::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingEditorWidgets.cpp, строка 142 · function

```
void SDMXPixelMappingSimpleScreenLayout::Construct(const FArguments & InArgs)
```

AST · строки 142–201

```
144 Записывает в LocalUniverse значение InArgs._LocalUniverse
145 Записывает в StartAddress значение InArgs._StartAddress
146 Записывает в Brush значение InArgs._Brush
148 Записывает в NumXCells значение InArgs._NumXCells
149 Записывает в NumYCells значение InArgs._NumYCells
151 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(Brush) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(8.f, 4.f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FText::Format(LOCTEXT("Num_Pixels", "{0} x {1} pixels"), NumXCells, NumYCells)) ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(8.f, 4.f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FText::Format(LOCTEXT("UniverseAndAddress", "Universe: {0}, Start Address: {1}"), LocalUniverse, StartAddress)) ] ] ] ] ] ]
```

<a id="sym-872547"></a>

## SDMXPixelMappingCell::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingEditorWidgets.cpp, строка 203 · function

```
void SDMXPixelMappingCell::Construct(const FArguments & InArgs)
```

AST · строки 203–249

```
205 Записывает в Brush значение InArgs._Brush
207 Записывает в CellID значение InArgs._CellID
209 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image(Brush) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(8.f, 4.f)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FText::Format(LOCTEXT("CellID", "{0}"), CellID)) ] ] ] ] ] ]
```

<a id="sym-872548"></a>

## SDMXPixelMappingScreenComponentBox::Construct

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingScreenComponentBox.cpp, строка 13 · function

```
void SDMXPixelMappingScreenComponentBox::Construct(const FArguments & InArgs)
```

AST · строки 13–53

```
15 Записывает в BorderBrush.DrawAs значение ESlateBrushDrawType::Border
16 Записывает в BorderBrush.TintColor значение FLinearColor(1.f, 0.f, 1.f)
17 Записывает в BorderBrush.Margin значение FMargin(1.f)
19 Если ((InArgs._NumXCells * InArgs._NumYCells) > MaxGridUICells)
21   Операция — ChildSlot [ SAssignNew(ComponentBox, SBox) [ SNew(SDMXPixelMappingSimpleScreenLayout) .NumXCells(InArgs._NumXCells) .NumYCells(InArgs._NumYCells) .Brush(&BorderBrush) .LocalUniverse(InArgs._LocalUniverse) .StartAddress(InArgs._StartAddress) ] ]
34 Иначе
36   Операция — ChildSlot [ SAssignNew(ComponentBox, SBox) [ SNew(SDMXPixelMappingScreenLayout) .NumXCells(InArgs._NumXCells) .NumYCells(InArgs._NumYCells) .Distribution(InArgs._Distribution) .PixelFormat(InArgs._PixelFormat) .Brush(&BorderBrush) .LocalUniverse(InArgs._LocalUniverse) .StartAddress(InArgs._StartAddress) .bShowAddresses(InArgs._bShowAddresses) .bShowUniverse(InArgs._bShowUniverse) ] ]
```

<a id="sym-872549"></a>

## SDMXPixelMappingScreenComponentBox::SetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingScreenComponentBox.cpp, строка 55 · function

```
void SDMXPixelMappingScreenComponentBox::SetLocalSize(const FVector2D & NewLocalSize)
```

AST · строки 55–61

```
57 Записывает в LocalSize значение NewLocalSize
59 Вызывает ComponentBox->SetWidthOverride(NewLocalSize.X)
60 Вызывает ComponentBox->SetHeightOverride(NewLocalSize.Y)
```

<a id="sym-872550"></a>

## SDMXPixelMappingScreenComponentBox::GetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingScreenComponentBox.cpp, строка 63 · function

```
FVector2f SDMXPixelMappingScreenComponentBox::GetLocalSize() const
```

AST · строки 63–66

```
65 Возвращает GetCachedGeometry().GetLocalSize()
```

<a id="sym-872551"></a>

## SDMXPixelMappingScreenComponentBox::RebuildGrid

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Private/SDMXPixelMappingScreenComponentBox.cpp, строка 68 · function

```
void SDMXPixelMappingScreenComponentBox::RebuildGrid(const FDMXPixelMappingScreenComponentGridParams & GridParams)
```

AST · строки 68–96

```
70 Если ((GridParams.NumXCells * GridParams.NumYCells) > MaxGridUICells)
72   Вызывает ComponentBox->SetContent( SNew(SDMXPixelMappingSimpleScreenLayout) .NumXCells(GridParams.NumXCells) .NumYCells(GridParams.NumYCells) .Brush(&BorderBrush) .LocalUniverse(GridParams.LocalUniverse) .StartAddress(GridParams.StartAddress) )
81 Иначе
83   Вызывает ComponentBox->SetContent( SNew(SDMXPixelMappingScreenLayout) .NumXCells(GridParams.NumXCells) .NumYCells(GridParams.NumYCells) .Distribution(GridParams.Distribution) .PixelFormat(GridParams.PixelFormat) .Brush(&BorderBrush) .LocalUniverse(GridParams.LocalUniverse) .StartAddress(GridParams.StartAddress) .bShowAddresses(GridParams.bShowAddresses) .bShowUniverse(GridParams.bShowUniverse) )
```

<a id="sym-872552"></a>

## FDMXPixelMappingComponentWidget::FDMXPixelMappingComponentWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 24 · prototype

```
FDMXPixelMappingComponentWidget::FDMXPixelMappingComponentWidget(TSharedPtr<SDMXPixelMappingComponentBox> InComponentBox=nullptr,TSharedPtr<SDMXPixelMappingComponentLabel> InComponentLabel=nullptr,bool bShowLabelAbove=false)
```

[Разбор связанной реализации](symbols-0873.md#sym-872520)

Комментарий исходника

```
Constructs the class, optionally with custom widgets
```

<a id="sym-872553"></a>

## FDMXPixelMappingComponentWidget::~FDMXPixelMappingComponentWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 27 · prototype

```
FDMXPixelMappingComponentWidget::~FDMXPixelMappingComponentWidget()
```

[Разбор связанной реализации](symbols-0873.md#sym-872522)

Комментарий исходника

```
Destructor
```

<a id="sym-872554"></a>

## FDMXPixelMappingComponentWidget::AddToCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 30 · prototype

```
void FDMXPixelMappingComponentWidget::AddToCanvas(const TSharedRef<SConstraintCanvas> & Canvas,float ZOrder)
```

[Разбор связанной реализации](symbols-0873.md#sym-872521)

Комментарий исходника

```
Adds the widgets to a canvas. If it already resides in a canvas it is removed from that.
```

<a id="sym-872555"></a>

## FDMXPixelMappingComponentWidget::RemoveFromCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 33 · prototype

```
void FDMXPixelMappingComponentWidget::RemoveFromCanvas()
```

[Разбор связанной реализации](symbols-0873.md#sym-872523)

Комментарий исходника

```
Adds the widgets to a canvas. Needs to be assigned to a canvas already.
```

<a id="sym-872556"></a>

## FDMXPixelMappingComponentWidget::SetZOrder

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 36 · prototype

```
void FDMXPixelMappingComponentWidget::SetZOrder(float ZOrder)
```

[Разбор связанной реализации](symbols-0873.md#sym-872524)

Комментарий исходника

```
Sets the position in a canvas. Needs to be assigned to a canvas already.
```

<a id="sym-872557"></a>

## FDMXPixelMappingComponentWidget::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 39 · prototype

```
void FDMXPixelMappingComponentWidget::SetPosition(const FVector2D & LocalPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872525)

Комментарий исходника

```
Sets the position in the canvas it was added to.
```

<a id="sym-872558"></a>

## FDMXPixelMappingComponentWidget::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 42 · prototype

```
void FDMXPixelMappingComponentWidget::SetSize(const FVector2D & LocalSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872526)

Комментарий исходника

```
Sets the size on both widgets
```

<a id="sym-872559"></a>

## FDMXPixelMappingComponentWidget::GetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 45 · prototype

```
FVector2D FDMXPixelMappingComponentWidget::GetLocalSize() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872527)

Комментарий исходника

```
Sets the size of both widgets
```

<a id="sym-872560"></a>

## FDMXPixelMappingComponentWidget::SetLabelText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 48 · prototype

```
void FDMXPixelMappingComponentWidget::SetLabelText(const FText & Text)
```

[Разбор связанной реализации](symbols-0873.md#sym-872528)

Комментарий исходника

```
Sets the label text
```

<a id="sym-872561"></a>

## FDMXPixelMappingComponentWidget::SetIDVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 51 · prototype

```
void FDMXPixelMappingComponentWidget::SetIDVisibility(bool bVisible)
```

Комментарий исходника

```
Sets if the ID text of is visible
```

<a id="sym-872562"></a>

## FDMXPixelMappingComponentWidget::SetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 54 · prototype

```
void FDMXPixelMappingComponentWidget::SetColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0873.md#sym-872529)

Комментарий исходника

```
Sets the color of the widget
```

<a id="sym-872563"></a>

## FDMXPixelMappingComponentWidget::GetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 57 · prototype

```
FLinearColor FDMXPixelMappingComponentWidget::GetColor() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872530)

Комментарий исходника

```
Retuns the color of the widget
```

<a id="sym-872564"></a>

## FDMXPixelMappingComponentWidget::SetVisibility

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 60 · prototype

```
void FDMXPixelMappingComponentWidget::SetVisibility(EVisibility Visibility)
```

[Разбор связанной реализации](symbols-0873.md#sym-872531)

Комментарий исходника

```
Sets the visibility of the widget
```

<a id="sym-872565"></a>

## FDMXPixelMappingComponentWidget::GetComponentBox

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 62 · function

```
const TSharedPtr<SDMXPixelMappingComponentBox> & FDMXPixelMappingComponentWidget::GetComponentBox() const
```

Границы Ctags · строки 62–62

```
62 Возвращает ComponentBox
```

<a id="sym-872566"></a>

## FDMXPixelMappingComponentWidget::GetComponentLabel

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/DMXPixelMappingComponentWidget.h, строка 63 · function

```
const TSharedPtr<SDMXPixelMappingComponentLabel> & FDMXPixelMappingComponentWidget::GetComponentLabel() const
```

Границы Ctags · строки 63–63

```
63 Возвращает ComponentLabel
```

<a id="sym-872567"></a>

## SDMXPixelMappingComponentBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentBox.h, строка 21 · function

```
SDMXPixelMappingComponentBox::SLATE_BEGIN_ARGS(SDMXPixelMappingComponentBox)
```

AST · строки 21–23

```
22 Инициализирует — :_MaxIDTextSize(FVector2D(18.f, 18.f))
23 Пустое тело функции.
```

<a id="sym-872568"></a>

## SDMXPixelMappingComponentBox::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentBox.h, строка 25 · prototype

```
SDMXPixelMappingComponentBox::SLATE_ATTRIBUTE(FText,IDText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Text shown in the middle of the widget. Always scales to the widget
```

<a id="sym-872569"></a>

## SDMXPixelMappingComponentBox::SetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentBox.h, строка 35 · prototype

```
void SDMXPixelMappingComponentBox::SetLocalSize(const FVector2D & NewSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872534)

Комментарий исходника

```
Sets the size of the widget
```

<a id="sym-872570"></a>

## SDMXPixelMappingComponentBox::SetIDText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentBox.h, строка 38 · prototype

```
void SDMXPixelMappingComponentBox::SetIDText(const FText & NewIDText)
```

[Разбор связанной реализации](symbols-0873.md#sym-872535)

Комментарий исходника

```
Sets the IDText
```

<a id="sym-872571"></a>

## SDMXPixelMappingComponentBox::GetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentBox.h, строка 41 · prototype

```
FVector2f SDMXPixelMappingComponentBox::GetLocalSize() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872536)

Комментарий исходника

```
Returns the local size
```

<a id="sym-872572"></a>

## SDMXPixelMappingComponentBox::SetBorderColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentBox.h, строка 44 · prototype

```
void SDMXPixelMappingComponentBox::SetBorderColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0873.md#sym-872537)

Комментарий исходника

```
Sets the color of the border
```

<a id="sym-872573"></a>

## SDMXPixelMappingComponentBox::GetBorderColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentBox.h, строка 47 · prototype

```
FLinearColor SDMXPixelMappingComponentBox::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872538)

Комментарий исходника

```
Retuns the color of the widget
```

<a id="sym-872574"></a>

## SDMXPixelMappingComponentLabel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentLabel.h, строка 18 · function

```
SDMXPixelMappingComponentLabel::SLATE_BEGIN_ARGS(SDMXPixelMappingComponentLabel)
```

AST · строки 18–21

```
19 Инициализирует — : _bAlignAbove(false) , _bScaleToSize(true)
21 Пустое тело функции.
```

<a id="sym-872575"></a>

## SDMXPixelMappingComponentLabel::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentLabel.h, строка 24 · prototype

```
SDMXPixelMappingComponentLabel::SLATE_ATTRIBUTE(FText,LabelText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Label shown on top of the widget
```

<a id="sym-872576"></a>

## SDMXPixelMappingComponentLabel::SetWidth

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentLabel.h, строка 37 · prototype

```
void SDMXPixelMappingComponentLabel::SetWidth(const float & Width)
```

[Разбор связанной реализации](symbols-0873.md#sym-872541)

Комментарий исходника

```
Sets the width of the widget
```

<a id="sym-872577"></a>

## SDMXPixelMappingComponentLabel::SetText

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentLabel.h, строка 40 · prototype

```
void SDMXPixelMappingComponentLabel::SetText(const FText & Text)
```

[Разбор связанной реализации](symbols-0873.md#sym-872542)

Комментарий исходника

```
Sets the label text
```

<a id="sym-872578"></a>

## SDMXPixelMappingComponentLabel::GetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingComponentLabel.h, строка 43 · prototype

```
FVector2f SDMXPixelMappingComponentLabel::GetLocalSize() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872543)

Комментарий исходника

```
Returns the local size
```

<a id="sym-872579"></a>

## SDMXPixelMappingScreenLayout::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingEditorWidgets.h, строка 22 · function

```
SDMXPixelMappingScreenLayout::SLATE_BEGIN_ARGS(SDMXPixelMappingScreenLayout)
```

AST · строки 22–31

```
23 Инициализирует — : _NumXCells(1) , _NumYCells(1) , _Distribution(EDMXPixelMappingDistribution::TopLeftToRight) , _PixelFormat(EDMXCellFormat::PF_RGB) , _bShowAddresses(false) , _bShowUniverse(false) , _LocalUniverse(1) , _StartAddress(1)
31 Пустое тело функции.
```

<a id="sym-872580"></a>

## SDMXPixelMappingScreenLayout::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingEditorWidgets.h, строка 33 · prototype

```
SDMXPixelMappingScreenLayout::SLATE_ARGUMENT(int32,NumXCells)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-872581"></a>

## SDMXPixelMappingSimpleScreenLayout::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingEditorWidgets.h, строка 90 · function

```
SDMXPixelMappingSimpleScreenLayout::SLATE_BEGIN_ARGS(SDMXPixelMappingSimpleScreenLayout)
```

AST · строки 90–95

```
91 Инициализирует — : _NumXCells(1) , _NumYCells(1) , _LocalUniverse(1) , _StartAddress(1)
95 Пустое тело функции.
```

<a id="sym-872582"></a>

## SDMXPixelMappingSimpleScreenLayout::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingEditorWidgets.h, строка 97 · prototype

```
SDMXPixelMappingSimpleScreenLayout::SLATE_ARGUMENT(int32,NumXCells)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-872583"></a>

## SDMXPixelMappingCell::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingEditorWidgets.h, строка 130 · function

```
SDMXPixelMappingCell::SLATE_BEGIN_ARGS(SDMXPixelMappingCell)
```

AST · строки 130–132

```
131 Инициализирует — : _CellID(1)
132 Пустое тело функции.
```

<a id="sym-872584"></a>

## SDMXPixelMappingCell::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingEditorWidgets.h, строка 134 · prototype

```
SDMXPixelMappingCell::SLATE_ARGUMENT(int32,CellID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-872585"></a>

## SDMXPixelMappingScreenComponentBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingScreenComponentBox.h, строка 36 · function

```
SDMXPixelMappingScreenComponentBox::SLATE_BEGIN_ARGS(SDMXPixelMappingScreenComponentBox)
```

AST · строки 36–45

```
37 Инициализирует — : _NumXCells(1) , _NumYCells(1) , _Distribution(EDMXPixelMappingDistribution::TopLeftToRight) , _PixelFormat(EDMXCellFormat::PF_RGB) , _bShowAddresses(false) , _bShowUniverse(false) , _LocalUniverse(1) , _StartAddress(1)
45 Пустое тело функции.
```

<a id="sym-872586"></a>

## SDMXPixelMappingScreenComponentBox::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingScreenComponentBox.h, строка 48 · prototype

```
SDMXPixelMappingScreenComponentBox::SLATE_ATTRIBUTE(FVector2D,Size)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The size of the widget
```

<a id="sym-872587"></a>

## SDMXPixelMappingScreenComponentBox::SetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingScreenComponentBox.h, строка 74 · prototype

```
void SDMXPixelMappingScreenComponentBox::SetLocalSize(const FVector2D & NewSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872549)

Комментарий исходника

```
Sets the size of the widget
```

<a id="sym-872588"></a>

## SDMXPixelMappingScreenComponentBox::GetLocalSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingScreenComponentBox.h, строка 77 · prototype

```
FVector2f SDMXPixelMappingScreenComponentBox::GetLocalSize() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872550)

Комментарий исходника

```
Returns the local size
```

<a id="sym-872589"></a>

## SDMXPixelMappingScreenComponentBox::RebuildGrid

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/Public/SDMXPixelMappingScreenComponentBox.h, строка 80 · prototype

```
void SDMXPixelMappingScreenComponentBox::RebuildGrid(const FDMXPixelMappingScreenComponentGridParams & GridParams)
```

[Разбор связанной реализации](symbols-0873.md#sym-872551)

Комментарий исходника

```
Rebuilds the grid
```

<a id="sym-872590"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::TDMXPixelMappingTripleBufferedData

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 87 · function

```
UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::TDMXPixelMappingTripleBufferedData()
```

AST · строки 87–93

```
88 Инициализирует — : ProducerThreadBuffer(&Buffers[0]) , ConsumerThreadBuffer(&Buffers[1]) , Interchange(&Buffers[2]) , Counter(0) , LastId(0)
93 Пустое тело функции.
```

<a id="sym-872591"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::ExchangeProducerBuffer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 126 · function

```
DataType * UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::ExchangeProducerBuffer()
```

AST · строки 126–135

```
128 Записывает в ProducerThreadBuffer значение Interchange.Exchange(ProducerThreadBuffer)
129 Если (!ProducerThreadBuffer->Value)
131   Записывает в ProducerThreadBuffer->Value значение TUniquePtr<DataType>(new DataType())
133 Записывает в ProducerThreadBuffer->Id значение ++Counter
134 Возвращает ProducerThreadBuffer->Value.Get()
```

<a id="sym-872592"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::ExchangeConsumerBuffer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 164 · function

```
DataType * UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::ExchangeConsumerBuffer()
```

AST · строки 164–174

```
166 Записывает в ConsumerThreadBuffer значение Interchange.Exchange(ConsumerThreadBuffer)
167 Если (ConsumerThreadBuffer->Id <= LastId && LastId - ConsumerThreadBuffer->Id < TNumericLimits<uint32>::Max())
170   Возвращает nullptr
172 Записывает в LastId значение ConsumerThreadBuffer->Id
173 Возвращает ConsumerThreadBuffer->Value.Get()
```

<a id="sym-872593"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::TDMXPixelMappingTripleBufferedData

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 178 · prototype

```
UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::TDMXPixelMappingTripleBufferedData(TDMXPixelMappingTripleBufferedData && Other)
```

Явное объявление · строки 178–178

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-872594"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::TDMXPixelMappingTripleBufferedData

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 179 · prototype

```
UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::TDMXPixelMappingTripleBufferedData(const TDMXPixelMappingTripleBufferedData &)
```

Явное объявление · строки 179–179

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-872595"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::operator =

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 180 · prototype

```
TDMXPixelMappingTripleBufferedData & UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::operator =(TDMXPixelMappingTripleBufferedData &&)
```

Явное объявление · строки 180–180

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-872596"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::operator =

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 181 · prototype

```
TDMXPixelMappingTripleBufferedData & UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::operator =(const TDMXPixelMappingTripleBufferedData &)
```

Явное объявление · строки 181–181

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-872597"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::DataTypeWrapper::DataTypeWrapper

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 185 · function

```
UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::DataTypeWrapper::DataTypeWrapper()
```

AST · строки 185–188

```
186 Инициализирует — : Value(nullptr) , Id(0)
188 Пустое тело функции.
```

<a id="sym-872598"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::DataTypeWrapper::DataTypeWrapper

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 189 · prototype

```
UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::DataTypeWrapper::DataTypeWrapper(const DataTypeWrapper &)
```

Явное объявление · строки 189–189

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-872599"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::DataTypeWrapper::DataTypeWrapper

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 190 · function

```
UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::DataTypeWrapper::DataTypeWrapper(DataTypeWrapper && Other)
```

AST · строки 190–193

```
191 Инициализирует — : Value(MoveTemp(Other.Value)) , Id(MoveTemp(Other.Id))
193 Пустое тело функции.
```

<a id="sym-872600"></a>

## UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::DataTypeWrapper::operator =

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Internal/DMXPixelMappingTripleBufferedData.h, строка 195 · prototype

```
void UE::DMX::Internal::TDMXPixelMappingTripleBufferedData::DataTypeWrapper::operator =(const DataTypeWrapper & Other)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-872601"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::SetParameters

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMapRenderElement.cpp, строка 8 · function

```
void UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::SetParameters(FPixelMapRenderElementParameters InParameters)
```

AST · строки 8–13

```
10 Объявляет — const FScopeLock LockParameters(&AccessParametersMutex);
12 Записывает в Parameters значение InParameters
```

<a id="sym-872602"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::GetParameters

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMapRenderElement.cpp, строка 15 · function

```
FPixelMapRenderElementParameters UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::GetParameters() const
```

AST · строки 15–20

```
17 Объявляет — const FScopeLock LockParameters(&AccessParametersMutex);
19 Возвращает Parameters
```

<a id="sym-872603"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::SetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMapRenderElement.cpp, строка 22 · function

```
void UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::SetColor(const FLinearColor & InColor)
```

AST · строки 22–34

```
24 Если (!ProducerColorPtr)
26   Записывает в ProducerColorPtr значение ColorTipleBuffer.ExchangeProducerBuffer()
30 Записывает в *ProducerColorPtr значение InColor
33 Записывает в ProducerColorPtr значение ColorTipleBuffer.ExchangeProducerBuffer()
```

<a id="sym-872604"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::GetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMapRenderElement.cpp, строка 36 · function

```
FLinearColor UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::GetColor() const
```

AST · строки 36–46

```
39 Объявляет — const FLinearColor* ConsumerColorPtr = ColorTipleBuffer.ExchangeConsumerBuffer();
40 Если (ConsumerColorPtr)
42   Записывает в ColorGameThread значение *ConsumerColorPtr
45 Возвращает ColorGameThread
```

<a id="sym-872605"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::FDMXPixelMappingPreprocessMaterialCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 30 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::FDMXPixelMappingPreprocessMaterialCanvas()
```

AST · строки 30–33

```
32 Записывает в Canvas значение NewObject<UCanvas>()
```

<a id="sym-872606"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::DrawMaterialToRenderTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 35 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::DrawMaterialToRenderTarget(UTextureRenderTarget2D * TextureRenderTarget,UMaterialInterface * Material)
```

AST · строки 35–78

```
37 Если (!Material || !TextureRenderTarget || !TextureRenderTarget->GetResource())
39   Завершает вызов без значения
43 Вызывает Material->EnsureIsComplete()
44 Объявляет — FTextureRenderTargetResource* RenderTargetResource = TextureRenderTarget->GameThread_GetRenderTargetResource();
45 Если (!RenderTargetResource)
47   Завершает вызов без значения
50 Объявляет — FCanvas RenderCanvas( RenderTargetResource, nullptr, GEngine->GetWorld(), GMaxRHIFeatureLevel);
56 Вызывает Canvas->Init(TextureRenderTarget->SizeX, TextureRenderTarget->SizeY, nullptr, &RenderCanvas)
58 Вызывает ENQUEUE_RENDER_COMMAND(FlushDeferredResourceUpdateCommand)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList); })
64 Вызывает Canvas->K2_DrawMaterial(Material, FVector2D(0, 0), FVector2D(TextureRenderTarget->SizeX, TextureRenderTarget->SizeY), FVector2D(0, 0))
66 Вызывает RenderCanvas.Flush_GameThread()
67 Записывает в Canvas->Canvas значение nullptr
70 Вызывает TextureRenderTarget->UpdateResourceImmediate(false)
72 Вызывает ENQUEUE_RENDER_COMMAND(ResetSceneTextureExtentHistory)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { RenderTargetResource->ResetSceneTextureExtentsHistory(); })
```

<a id="sym-872607"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::DrawMaterialToRenderTarget::__anon2da334dd0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 60 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::DrawMaterialToRenderTarget::__anon2da334dd0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [RenderTargetResource]
61 Вызывает RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList)
```

<a id="sym-872608"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::DrawMaterialToRenderTarget::__anon2da334dd0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 74 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::DrawMaterialToRenderTarget::__anon2da334dd0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [RenderTargetResource]
75 Вызывает RenderTargetResource->ResetSceneTextureExtentsHistory()
```

<a id="sym-872609"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 80 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Collector.AddReferencedObject(Canvas)
```

<a id="sym-872610"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::FDMXPixelMappingApplyFilterMaterialProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 85 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::FDMXPixelMappingApplyFilterMaterialProxy(EPixelFormat InFormat)
```

AST · строки 85–87

```
86 Инициализирует — : Format(InFormat)
87 Пустое тело функции.
```

<a id="sym-872611"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 89 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::Render(UTexture * InInputTexture,const UDMXPixelMappingPreprocessRenderer & InPreprocessRenderer)
```

AST · строки 89–142

```
91 Вызывает SCOPE_CYCLE_COUNTER(STAT_PreprocessApplyFilterMaterial)
93 Записывает в MaterialInstanceDynamic значение InPreprocessRenderer.GetFilterMID()
95 Записывает в WeakInputTexture значение InInputTexture
96 Вызывает UpdateRenderTargets(InPreprocessRenderer.GetNumDownsamplePasses(), InPreprocessRenderer.GetDesiredOutputSize2D())
98 Если (!CanRender())
100   Завершает вызов без значения
103 Объявляет — UTexture* InputTexture = WeakInputTexture.Get();
104 Вызывает check(InputTexture)
105 Если (MaterialInstanceDynamic && DownsampleRenderTargets.IsEmpty() && ensureMsgf(OutputRenderTarget, TEXT("Cannot apply pixel mapping filter material. Missing output render target.")))
108   Вызывает MaterialInstanceDynamic->SetTextureParameterValue(InPreprocessRenderer.GetTextureParameterName(), InputTexture)
109   Вызывает MaterialInstanceDynamic->SetScalarParameterValue(InPreprocessRenderer.GetBlurDistanceParameterName(), InPreprocessRenderer.GetBlurDistance())
110   Вызывает DrawMaterialCanvas.DrawMaterialToRenderTarget(OutputRenderTarget, MaterialInstanceDynamic)
112 Иначе
114   Объявляет — const bool bApplyFilterMaterialEachDownsamplePass = InPreprocessRenderer.ShouldApplyFilterMaterialEachDownsamplePass();
119   Объявляет — const int32 NumDownsamplePasses = DownsampleRenderTargets.Num();
120   Цикл — for (int32 DownsamplePass = 0; DownsamplePass < NumDownsamplePasses; DownsamplePass++)
122     Объявляет — UTexture* SourceTexture = DownsamplePass == 0 ? InputTexture : DownsampleRenderTargets[DownsamplePass - 1];
123     Объявляет — UTextureRenderTarget2D* DownsampleRenderTarget = DownsampleRenderTargets[DownsamplePass].Get();
125     Объявляет — const bool bApplyFilterMaterial = MaterialInstanceDynamic && (bApplyFilterMaterialEachDownsamplePass || DownsampleRenderTarget == DownsampleRenderTargets.Last());
126     Если (bApplyFilterMaterial)
128       Вызывает MaterialInstanceDynamic->SetTextureParameterValue(InPreprocessRenderer.GetTextureParameterName(), SourceTexture)
129       Вызывает MaterialInstanceDynamic->SetScalarParameterValue(InPreprocessRenderer.GetBlurDistanceParameterName(), InPreprocessRenderer.GetBlurDistance())
130       Вызывает DrawMaterialCanvas.DrawMaterialToRenderTarget(DownsampleRenderTarget, MaterialInstanceDynamic)
132     Иначе
134       Вызывает RenderTextureToTarget(SourceTexture, DownsampleRenderTarget)
139   Объявляет — UTexture* LastSourceTexture = DownsampleRenderTargets.IsEmpty() ? InputTexture : DownsampleRenderTargets.Last();
140   Вызывает RenderTextureToTarget(LastSourceTexture, OutputRenderTarget)
```

<a id="sym-872612"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 144 · function

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::GetRenderedTexture() const
```

AST · строки 144–147

```
146 Возвращает CanRender() ? OutputRenderTarget : WeakInputTexture.Get()
```

<a id="sym-872613"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 149 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 149–154

```
151 Вызывает Collector.AddReferencedObject(MaterialInstanceDynamic)
152 Вызывает Collector.AddReferencedObjects(DownsampleRenderTargets)
153 Вызывает Collector.AddReferencedObject(OutputRenderTarget)
```

<a id="sym-872614"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::CanRender

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 156 · function

```
bool UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::CanRender() const
```

AST · строки 156–159

```
158 Возвращает WeakInputTexture.IsValid() && OutputRenderTarget && FApp::CanEverRender()
```

<a id="sym-872615"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::UpdateRenderTargets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 161 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::UpdateRenderTargets(int32 NumDownsamplePasses,const TOptional<FVector2D> & OptionalOutputSize)
```

AST · строки 161–246

```
163 Если (!WeakInputTexture.IsValid())
165   Записывает в OutputRenderTarget значение nullptr
166   Завершает вызов без значения
168 Объявляет — UTexture* InputTexture = WeakInputTexture.Get();
169 Вызывает check(InputTexture)
171 Объявляет — const bool bResize = OptionalOutputSize.IsSet() && InputTexture->GetSurfaceWidth() != OptionalOutputSize.GetValue().X && InputTexture->GetSurfaceHeight() != OptionalOutputSize.GetValue().Y;
176 Объявляет — const bool bNeedsAnyRenderTargets = NumDownsamplePasses > 0 || MaterialInstanceDynamic || bResize;
177 Если (!bNeedsAnyRenderTargets)
179   Записывает в OutputRenderTarget значение nullptr
180   Завершает вызов без значения
183 Объявляет — const int32 NumExpectedDownsampleRenderTargets = OptionalOutputSize.IsSet() ? NumDownsamplePasses : NumDownsamplePasses - 1;
184 Объявляет — const bool bInvalidRenderTargets = !OutputRenderTarget || NumExpectedDownsampleRenderTargets != DownsampleRenderTargets.Num() || (OptionalOutputSize.IsSet() && OutputRenderTarget->GetSurfaceWidth() != OptionalOutputSize.GetValue().X) || (OptionalOutputSize.IsSet() && OutputRenderTarget->GetSurfaceHeight() != OptionalOutputSize.GetValue().Y);
190 Если (bInvalidRenderTargets)
192   Вызывает FlushRenderingCommands()
194   Объявляет — const FVector2D InputSize = FVector2D(InputTexture->GetSurfaceWidth(), InputTexture->GetSurfaceHeight());
196   Объявляет — const float NumSteps = NumDownsamplePasses;
197   Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("UpdateRenderTargets", "Updating Render Targets..."));
198   Вызывает Task.MakeDialogDelayed(.5f)
201   Вызывает DownsampleRenderTargets.Reset()
202   Объявляет — FVector2D DownsampleSize = InputSize;
203   Цикл — for (int32 DownsamplePass = 0; DownsamplePass < NumDownsamplePasses; DownsamplePass++)
205     Вызывает Task.EnterProgressFrame()
207     Обновляет DownsampleSize операцией /= с 2.0
208     Если (DownsampleSize.X <= 1.0 || DownsampleSize.Y <= 1.0)
210       Выходит из ближайшего цикла или switch — break;
213     Объявляет — constexpr bool bForceLinearGamma = false;
215     Объявляет — UTextureRenderTarget2D* DownsampleRenderTarget = NewObject<UTextureRenderTarget2D>();
216     Записывает в DownsampleRenderTarget->ClearColor значение FLinearColor::Black
217     Вызывает DownsampleRenderTarget->InitCustomFormat(DownsampleSize.X, DownsampleSize.Y, Format, bForceLinearGamma)
218     Вызывает DownsampleRenderTarget->UpdateResourceImmediate()
219     Вызывает DownsampleRenderTargets.Add(DownsampleRenderTarget)
222   Объявляет — UTextureRenderTarget2D* ScaleRenderTarget = nullptr;
223   Если (OptionalOutputSize.IsSet())
225     Объявляет — constexpr bool bForceLinearGamma = false;
227     Записывает в ScaleRenderTarget значение NewObject<UTextureRenderTarget2D>()
228     Записывает в ScaleRenderTarget->ClearColor значение FLinearColor::Black
229     Вызывает ScaleRenderTarget->InitCustomFormat(OptionalOutputSize.GetValue().X, OptionalOutputSize.GetValue().Y, Format, bForceLinearGamma)
230     Вызывает ScaleRenderTarget->UpdateResourceImmediate()
233   Если (ScaleRenderTarget)
235     Записывает в OutputRenderTarget значение ScaleRenderTarget
237   Иначе
237     Если (!DownsampleRenderTargets.IsEmpty())
239       Записывает в OutputRenderTarget значение DownsampleRenderTargets.Pop()
241     Иначе
243       Записывает в OutputRenderTarget значение nullptr
```

<a id="sym-872616"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::RenderTextureToTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 248 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::RenderTextureToTarget(UTexture * Texture,UTextureRenderTarget2D * RenderTarget) const
```

AST · строки 248–301

```
250 Объявляет — IRendererModule* RendererModule = FModuleManager::GetModulePtr<IRendererModule>("Renderer");
251 Вызывает ENQUEUE_RENDER_COMMAND(PixelMappingPreprocessDownsamplePass)( [RendererModule, Texture, RenderTarget, this](FRHICommandListImmediate& RHICmdList) { if (!Texture || !Texture->GetResource()) { return; } const FTextureRHIRef SourceTextureRHI = Texture->GetResource()->GetTexture2DRHI(); const FTextureRHIRef TargetTextureRHI = RenderTarget->GetResource()->GetTexture2DRHI(); FRHIRenderPassInfo RPInfo(TargetTextureRHI, MakeRenderTargetActions(ERenderTargetLoadAction::ENoAction, ERenderTargetStoreAction::EStore)); RHICmdList.Transition(FRHITransitionInfo(TargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV)); RHICmdList.BeginRenderPass(RPInfo, TEXT("PixelMappingFilterProxy_RenderToTarget")); { RHICmdList.SetViewport(0, 0, 0.0f, (float)TargetTextureRHI->GetSizeX(), (float)TargetTextureRHI->GetSizeY(), 1.0f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FScreenVS> VertexShader(ShaderMap); TShaderMapRef<FScreenPS> PixelShader(ShaderMap); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Bilinear>::GetRHI(), SourceTextureRHI); RendererModule->DrawRectangle(RHICmdList, 0, 0, // Dest X, Y (float)TargetTextureRHI->GetSizeX(), // Dest Width (float)TargetTextureRHI->GetSizeY(), // Dest Height 0, 0, // Source U, V 1, 1, // Source USize, VSize TargetTextureRHI->GetSizeXY(), // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default); } RHICmdList.EndRenderPass(); })
```

<a id="sym-872617"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::RenderTextureToTarget::__anon2da334dd0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.cpp, строка 253 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::RenderTextureToTarget::__anon2da334dd0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 253–300

```
252 Захват лямбды — [RendererModule, Texture, RenderTarget, this]
254 Если (!Texture || !Texture->GetResource())
256   Завершает вызов без значения
259 Объявляет — const FTextureRHIRef SourceTextureRHI = Texture->GetResource()->GetTexture2DRHI();
260 Объявляет — const FTextureRHIRef TargetTextureRHI = RenderTarget->GetResource()->GetTexture2DRHI();
262 Объявляет — FRHIRenderPassInfo RPInfo(TargetTextureRHI, MakeRenderTargetActions(ERenderTargetLoadAction::ENoAction, ERenderTargetStoreAction::EStore));
264 Вызывает RHICmdList.Transition(FRHITransitionInfo(TargetTextureRHI, ERHIAccess::Unknown, ERHIAccess::RTV))
265 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("PixelMappingFilterProxy_RenderToTarget"))
267 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)TargetTextureRHI->GetSizeX(), (float)TargetTextureRHI->GetSizeY(), 1.0f)
269 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
270 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
271 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
272 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
273 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
275 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
276 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
277 Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
279 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
280 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
281 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
282 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
284 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
286 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Bilinear>::GetRHI(), SourceTextureRHI)
288 Вызывает RendererModule->DrawRectangle(RHICmdList, 0, 0, // Dest X, Y (float)TargetTextureRHI->GetSizeX(), // Dest Width (float)TargetTextureRHI->GetSizeY(), // Dest Height 0, 0, // Source U, V 1, 1, // Source USize, VSize TargetTextureRHI->GetSizeXY(), // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default)
299 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-872618"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::FDMXPixelMappingPreprocessMaterialCanvas

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 25 · prototype

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::FDMXPixelMappingPreprocessMaterialCanvas()
```

[Разбор связанной реализации](symbols-0873.md#sym-872605)

Комментарий исходника

```
Constructor
```

<a id="sym-872619"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::DrawMaterialToRenderTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 28 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::DrawMaterialToRenderTarget(UTextureRenderTarget2D * TextureRenderTarget,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0873.md#sym-872606)

Комментарий исходника

```
Draws a material to a render target
```

<a id="sym-872620"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 32 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0873.md#sym-872609)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-872621"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 33 · function

```
FString UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingPreprocessMaterialCanvas::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "DMXPixelMapping::Rendering::FDMXPixelMappingPreprocessMaterialCanvas". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("DMXPixelMapping::Rendering::FDMXPixelMappingPreprocessMaterialCanvas")
```

<a id="sym-872622"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::FDMXPixelMappingApplyFilterMaterialProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 50 · prototype

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::FDMXPixelMappingApplyFilterMaterialProxy(EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0873.md#sym-872610)

<a id="sym-872623"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 53 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::Render(UTexture * InInputTexture,const UDMXPixelMappingPreprocessRenderer & InPreprocessRenderer)
```

[Разбор связанной реализации](symbols-0873.md#sym-872611)

Комментарий исходника

```
~ Begin IPreprocessApplyFilterMaterialProxy interface
```

<a id="sym-872624"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 54 · prototype

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::GetRenderedTexture() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872612)

<a id="sym-872625"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 59 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0873.md#sym-872613)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-872626"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 60 · function

```
FString UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXPixelMappingApplyFilterMaterialProxy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("FDMXPixelMappingApplyFilterMaterialProxy")
```

<a id="sym-872627"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::CanRender

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 68 · prototype

```
bool UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::CanRender() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872614)

Комментарий исходника

```
Returns true if rendering is needed
```

<a id="sym-872628"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::UpdateRenderTargets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 71 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::UpdateRenderTargets(int32 NumDownsamplePasses,const TOptional<FVector2D> & OptionalOutputSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872615)

Комментарий исходника

```
Updates render targets
```

<a id="sym-872629"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::RenderTextureToTarget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingApplyFilterMaterialProxy.h, строка 74 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingApplyFilterMaterialProxy::RenderTextureToTarget(UTexture * Texture,UTextureRenderTarget2D * RenderTarget) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872616)

Комментарий исходника

```
Renders the Input Texture to the Output render target
```

<a id="sym-872630"></a>

## UDMXPixelMappingPixelMapRenderer::UDMXPixelMappingPixelMapRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPixelMapRenderer.cpp, строка 13 · function

```
UDMXPixelMappingPixelMapRenderer::UDMXPixelMappingPixelMapRenderer()
```

AST · строки 13–17

```
15 Объявляет — using namespace UE::DMXPixelMapping::Rendering::Private;
16 Записывает в RendererPixelMapProxy значение MakeShared<FDMXPixelMappingRenderPixelMapProxy>()
```

<a id="sym-872631"></a>

## UDMXPixelMappingPixelMapRenderer::SetElements

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPixelMapRenderer.cpp, строка 19 · function

```
void UDMXPixelMappingPixelMapRenderer::SetElements(const TArray<TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement>> & InElements,EPixelFormat InFormat)
```

AST · строки 19–71

```
21 Вызывает check(IsInGameThread())
23 Если (RenderElements == InElements)
25   Завершает вызов без значения
28 Если (InElements.IsEmpty())
30   Записывает в PixelMapRenderTarget значение nullptr
31   Завершает вызов без значения
34 Если (!ensureMsgf(InElements.Num() < MaxPixelMapSize.X * MaxPixelMapSize.Y, TEXT("PixelMapping contains more pixels than supported by engine.")))
36   Завершает вызов без значения
39 Объявляет — const FIntPoint DesiredSize { FMath::Min(InElements.Num(), MaxPixelMapSize.X), InElements.Num() / MaxPixelMapSize.X + 1 };
44 Объявляет — const FVector2D ValidSize { FMath::Max(1.0, DesiredSize.X), FMath::Max(1.0, DesiredSize.Y) };
51 Объявляет — constexpr bool bForceLinearGamma = false;
52 Если (!PixelMapRenderTarget)
54   Объявляет — const FName TargetName = MakeUniqueObjectName(this, UTextureRenderTarget2D::StaticClass(), TEXT("PixelMapRenderTarget"));
55   Записывает в PixelMapRenderTarget значение NewObject<UTextureRenderTarget2D>(this, TargetName)
56   Записывает в PixelMapRenderTarget->ClearColor значение FLinearColor::Black
58   Объявляет — const FVector2D InitialSize{ 1.0, 1.0 };
59   Вызывает PixelMapRenderTarget->InitCustomFormat(ValidSize.X, ValidSize.Y, InFormat, bForceLinearGamma)
61 Иначе
61   Если (PixelMapRenderTarget->GetFormat() != InFormat)
63     Вызывает PixelMapRenderTarget->InitCustomFormat(ValidSize.X, ValidSize.Y, InFormat, bForceLinearGamma)
65   Иначе
65     Если (ValidSize.X != PixelMapRenderTarget->GetSurfaceWidth() || ValidSize.Y != PixelMapRenderTarget->GetSurfaceHeight())
67       Вызывает PixelMapRenderTarget->ResizeTarget(ValidSize.X, ValidSize.Y)
70 Записывает в RenderElements значение InElements
```

<a id="sym-872632"></a>

## UDMXPixelMappingPixelMapRenderer::SetElements

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPixelMapRenderer.cpp, строка 73 · function

```
void UDMXPixelMappingPixelMapRenderer::SetElements(const TArray<TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement>> & InElements)
```

Передаёт управление SetElements с аргументами InElements, EPixelFormat::PF_B8G8R8A8. Сам вызов записан как отдельная инструкция.

AST · строки 73–77

```
76 Вызывает SetElements(InElements, EPixelFormat::PF_B8G8R8A8)
```

<a id="sym-872633"></a>

## UDMXPixelMappingPixelMapRenderer::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPixelMapRenderer.cpp, строка 79 · function

```
void UDMXPixelMappingPixelMapRenderer::Render(UTexture * InputTexture,float Brightness)
```

Передаёт управление RendererPixelMapProxy->Render с аргументами InputTexture, PixelMapRenderTarget, RenderElements, Brightness. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает RendererPixelMapProxy->Render(InputTexture, PixelMapRenderTarget, RenderElements, Brightness)
```

<a id="sym-872634"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 17 · function

```
void UDMXPixelMappingPreprocessRenderer::SetInputTexture(UTexture * InTexture,EPixelFormat InFormat)
```

AST · строки 17–24

```
19 Объявляет — using namespace UE::DMXPixelMapping::Rendering::Preprocess::Private;
20 Записывает в RenderInputProxy значение MakeShared<FDMXPixelMappingRenderInputTextureProxy>(InTexture)
21 Записывает в ApplyMaterialProxy значение MakeShared<FDMXPixelMappingApplyFilterMaterialProxy>(InFormat)
23 Записывает в bShowInputSize значение false
```

<a id="sym-872635"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputMaterial

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 26 · function

```
void UDMXPixelMappingPreprocessRenderer::SetInputMaterial(UMaterialInterface * InMaterial,EPixelFormat InFormat)
```

AST · строки 26–33

```
28 Объявляет — using namespace UE::DMXPixelMapping::Rendering::Preprocess::Private;
29 Записывает в RenderInputProxy значение MakeShared<FDMXPixelMappingRenderInputMaterialProxy>(InMaterial, InputSize, InFormat)
30 Записывает в ApplyMaterialProxy значение MakeShared<FDMXPixelMappingApplyFilterMaterialProxy>(InFormat)
32 Записывает в bShowInputSize значение true
```

<a id="sym-872636"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputUserWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 35 · function

```
void UDMXPixelMappingPreprocessRenderer::SetInputUserWidget(UUserWidget * InUserWidget,EPixelFormat InFormat)
```

AST · строки 35–42

```
37 Объявляет — using namespace UE::DMXPixelMapping::Rendering::Preprocess::Private;
38 Записывает в RenderInputProxy значение MakeShared<FDMXPixelMappingRenderInputUserWidgetProxy>(InUserWidget, InputSize, InFormat)
39 Записывает в ApplyMaterialProxy значение MakeShared<FDMXPixelMappingApplyFilterMaterialProxy>(InFormat)
41 Записывает в bShowInputSize значение true
```

<a id="sym-872637"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 44 · function

```
void UDMXPixelMappingPreprocessRenderer::SetInputTexture(UTexture * InTexture)
```

Передаёт управление SetInputTexture с аргументами InTexture, EPixelFormat::PF_B8G8R8A8. Сам вызов записан как отдельная инструкция.

AST · строки 44–48

```
47 Вызывает SetInputTexture(InTexture, EPixelFormat::PF_B8G8R8A8)
```

<a id="sym-872638"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputMaterial

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 50 · function

```
void UDMXPixelMappingPreprocessRenderer::SetInputMaterial(UMaterialInterface * InMaterial)
```

Передаёт управление SetInputMaterial с аргументами InMaterial, EPixelFormat::PF_B8G8R8A8. Сам вызов записан как отдельная инструкция.

AST · строки 50–54

```
53 Вызывает SetInputMaterial(InMaterial, EPixelFormat::PF_B8G8R8A8)
```

<a id="sym-872639"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputUserWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 56 · function

```
void UDMXPixelMappingPreprocessRenderer::SetInputUserWidget(UUserWidget * InUserWidget)
```

Передаёт управление SetInputUserWidget с аргументами InUserWidget, EPixelFormat::PF_B8G8R8A8. Сам вызов записан как отдельная инструкция.

AST · строки 56–60

```
59 Вызывает SetInputUserWidget(InUserWidget, EPixelFormat::PF_B8G8R8A8)
```

<a id="sym-872640"></a>

## UDMXPixelMappingPreprocessRenderer::ClearInput

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 62 · function

```
void UDMXPixelMappingPreprocessRenderer::ClearInput()
```

AST · строки 62–66

```
64 Вызывает RenderInputProxy.Reset()
65 Вызывает ApplyMaterialProxy.Reset()
```

<a id="sym-872641"></a>

## UDMXPixelMappingPreprocessRenderer::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 68 · function

```
void UDMXPixelMappingPreprocessRenderer::Render()
```

AST · строки 68–77

```
70 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXPixelMappingPreprocessInputTexture)
72 Если (RenderInputProxy.IsValid())
74   Вызывает RenderInputProxy->Render()
75   Вызывает ApplyMaterialProxy->Render(RenderInputProxy->GetRenderedTexture(), *this)
```

<a id="sym-872642"></a>

## UDMXPixelMappingPreprocessRenderer::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 79 · function

```
UTexture * UDMXPixelMappingPreprocessRenderer::GetRenderedTexture() const
```

Возвращает результат ApplyMaterialProxy->GetRenderedTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает ApplyMaterialProxy->GetRenderedTexture()
```

<a id="sym-872643"></a>

## UDMXPixelMappingPreprocessRenderer::GetDesiredOutputSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 84 · function

```
TOptional<FVector2D> UDMXPixelMappingPreprocessRenderer::GetDesiredOutputSize2D() const
```

AST · строки 84–100

```
86 Если (OutputSizeMode == EDMXPixelMappingRenderingPreprocessorSizeMode::SameAsInput)
88   Возвращает RenderInputProxy->GetSize2D()
90 Иначе
90   Если (OutputSizeMode == EDMXPixelMappingRenderingPreprocessorSizeMode::Downsampled)
92     Возвращает TOptional<FVector2D>()
94   Иначе
94     Если (OutputSizeMode == EDMXPixelMappingRenderingPreprocessorSizeMode::CustomSize)
96       Возвращает TOptional<FVector2D>(CustomOutputSize)
99 Возвращает TOptional<FVector2D>()
```

<a id="sym-872644"></a>

## UDMXPixelMappingPreprocessRenderer::GetResultingSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 102 · function

```
FVector2D UDMXPixelMappingPreprocessRenderer::GetResultingSize2D() const
```

AST · строки 102–120

```
104 Если (OutputSizeMode == EDMXPixelMappingRenderingPreprocessorSizeMode::SameAsInput)
106   Возвращает RenderInputProxy->GetSize2D()
108 Иначе
108   Если (OutputSizeMode == EDMXPixelMappingRenderingPreprocessorSizeMode::Downsampled)
110     Объявляет — const FVector2D DownsampledSize = RenderInputProxy->GetSize2D() / FMath::Pow(2.0, NumDownSamplePasses);
111     Возвращает FVector2D(FMath::Max(1.0, DownsampledSize.X), FMath::Max(1.0, DownsampledSize.Y))
113   Иначе
113     Если (OutputSizeMode == EDMXPixelMappingRenderingPreprocessorSizeMode::CustomSize)
115       Возвращает CustomOutputSize
118 Вызывает checkf(0, TEXT("Unhandled output size mode in DMXPixelMappingRenderInputTextureProxy"))
119 Возвращает FVector2D::ZeroVector
```

<a id="sym-872645"></a>

## UDMXPixelMappingPreprocessRenderer::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 122 · function

```
void UDMXPixelMappingPreprocessRenderer::PostLoad()
```

AST · строки 122–131

```
124 Вызывает Super::PostLoad()
126 Если (FilterMaterial)
128   Объявляет — UPackage* TransientPackage = GetTransientPackage();
129   Записывает в FilterMID значение FilterMaterial ? UMaterialInstanceDynamic::Create(FilterMaterial, TransientPackage) : nullptr
```

<a id="sym-872646"></a>

## UDMXPixelMappingPreprocessRenderer::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingPreprocessRenderer.cpp, строка 134 · function

```
void UDMXPixelMappingPreprocessRenderer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 134–151

```
136 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
138 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
139 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingPreprocessRenderer, FilterMaterial))
141   Если (FilterMaterial)
143     Объявляет — UPackage* TransientPackage = GetTransientPackage();
144     Записывает в FilterMID значение FilterMaterial ? UMaterialInstanceDynamic::Create(FilterMaterial, TransientPackage) : nullptr
146   Иначе
148     Записывает в FilterMID значение nullptr
```

<a id="sym-872647"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::FDMXPixelMappingRenderInputMaterialProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.cpp, строка 19 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::FDMXPixelMappingRenderInputMaterialProxy(UMaterialInterface * InMaterial,const FVector2D & InInputSize,EPixelFormat InFormat)
```

AST · строки 19–38

```
20 Инициализирует — : WeakMaterial(InMaterial)
22 Если (InMaterial)
24   Вызывает InMaterial->EnsureIsComplete()
27 Объявляет — constexpr bool bForceLinearGamma = false;
29 Записывает в IntermediateRenderTarget значение NewObject<UTextureRenderTarget2D>()
30 Записывает в IntermediateRenderTarget->ClearColor значение FLinearColor::Black
31 Вызывает IntermediateRenderTarget->InitCustomFormat(InInputSize.X, InInputSize.Y, InFormat, bForceLinearGamma)
32 Вызывает IntermediateRenderTarget->UpdateResourceImmediate()
34 Записывает в UIMaterialBrush значение MakeShared<FSlateMaterialBrush>(FVector2D(1.f))
36 Объявляет — const bool bUseGammaCorrection = false;
37 Записывает в MaterialRenderer значение MakeShared<FWidgetRenderer>(bUseGammaCorrection)
```

<a id="sym-872648"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.cpp, строка 40 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::Render()
```

AST · строки 40–67

```
42 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXPixelMappingPreprocessRenderInputMaterial)
44 Объявляет — UMaterial* Material = WeakMaterial.IsValid() ? WeakMaterial->GetMaterial() : nullptr;
45 Если (Material && Material->IsUIMaterial())
47   Вызывает check(IntermediateRenderTarget)
48   Объявляет — FVector2D TextureSize = FVector2D(IntermediateRenderTarget->SizeX, IntermediateRenderTarget->SizeY);
50   Записывает в UIMaterialBrush->ImageSize значение TextureSize
51   Вызывает UIMaterialBrush->SetMaterial(Material)
53   Объявляет — TSharedRef<SWidget> Widget = SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(UIMaterialBrush.Get()) ];
61   Объявляет — static const float DeltaTime = 0.f;
62   Вызывает MaterialRenderer->DrawWidget(IntermediateRenderTarget, Widget, TextureSize, DeltaTime)
65   Вызывает UIMaterialBrush->SetMaterial(nullptr)
```

<a id="sym-872649"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.cpp, строка 69 · function

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetRenderedTexture() const
```

AST · строки 69–72

```
71 Возвращает IntermediateRenderTarget
```

<a id="sym-872650"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.cpp, строка 74 · function

```
FVector2D UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetSize2D() const
```

AST · строки 74–78

```
76 Вызывает check(IntermediateRenderTarget)
77 Возвращает FVector2D(IntermediateRenderTarget->GetSurfaceWidth(), IntermediateRenderTarget->GetSurfaceHeight())
```

<a id="sym-872651"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.cpp, строка 80 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами IntermediateRenderTarget. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Collector.AddReferencedObject(IntermediateRenderTarget)
```

<a id="sym-872652"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::FDMXPixelMappingRenderInputMaterialProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.h, строка 23 · prototype

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::FDMXPixelMappingRenderInputMaterialProxy(UMaterialInterface * InMaterial,const FVector2D & InInputSize,EPixelFormat Format)
```

[Разбор связанной реализации](symbols-0873.md#sym-872647)

<a id="sym-872653"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.h, строка 26 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::Render()
```

[Разбор связанной реализации](symbols-0873.md#sym-872648)

Комментарий исходника

```
~ Begin IPreprocessRenderInputProxy interface
```

<a id="sym-872654"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.h, строка 27 · prototype

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetRenderedTexture() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872649)

<a id="sym-872655"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.h, строка 28 · prototype

```
FVector2D UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetSize2D() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872650)

<a id="sym-872656"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.h, строка 33 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0873.md#sym-872651)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-872657"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputMaterialProxy.h, строка 34 · function

```
FString UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputMaterialProxy::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderInputMaterialProxy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает TEXT("DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderInputMaterialProxy")
```

<a id="sym-872658"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::FDMXPixelMappingRenderInputTextureProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputTextureProxy.cpp, строка 10 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::FDMXPixelMappingRenderInputTextureProxy(UTexture * InTexture)
```

AST · строки 10–17

```
11 Инициализирует — : WeakInputTexture(InTexture)
13 Если (InTexture)
15   Вызывает InTexture->WaitForStreaming()
```

<a id="sym-872659"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputTextureProxy.cpp, строка 19 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::Render()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-872660"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputTextureProxy.cpp, строка 24 · function

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::GetRenderedTexture() const
```

Возвращает результат WeakInputTexture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает WeakInputTexture.Get()
```

<a id="sym-872661"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::GetSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputTextureProxy.cpp, строка 29 · function

```
FVector2D UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::GetSize2D() const
```

AST · строки 29–34

```
31 Возвращает WeakInputTexture.IsValid() ? FVector2D(WeakInputTexture->GetSurfaceWidth(), WeakInputTexture->GetSurfaceHeight()) : FVector2D{ 0.0, 0.0 }
```

<a id="sym-872662"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::FDMXPixelMappingRenderInputTextureProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputTextureProxy.h, строка 20 · prototype

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::FDMXPixelMappingRenderInputTextureProxy(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0873.md#sym-872658)

<a id="sym-872663"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputTextureProxy.h, строка 23 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::Render()
```

[Разбор связанной реализации](symbols-0873.md#sym-872659)

Комментарий исходника

```
~ Begin IPreprocessRenderInputProxy interface
```

<a id="sym-872664"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputTextureProxy.h, строка 24 · prototype

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::GetRenderedTexture() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872660)

<a id="sym-872665"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::GetSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputTextureProxy.h, строка 25 · prototype

```
FVector2D UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputTextureProxy::GetSize2D() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872661)

<a id="sym-872666"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::FDMXPixelMappingRenderInputUserWidgetProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.cpp, строка 16 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::FDMXPixelMappingRenderInputUserWidgetProxy(UUserWidget * InUserWidget,const FVector2D & InInputSize,EPixelFormat InFormat)
```

AST · строки 16–28

```
17 Инициализирует — : WeakUserWidget(InUserWidget)
19 Объявляет — constexpr bool bForceLinearGamma = false;
21 Записывает в IntermediateRenderTarget значение NewObject<UTextureRenderTarget2D>()
22 Записывает в IntermediateRenderTarget->ClearColor значение FLinearColor::Black
23 Вызывает IntermediateRenderTarget->InitCustomFormat(InInputSize.X, InInputSize.Y, InFormat, bForceLinearGamma)
24 Вызывает IntermediateRenderTarget->UpdateResourceImmediate()
26 Объявляет — const bool bUseGammaCorrection = false;
27 Записывает в UMGRenderer значение MakeShared<FWidgetRenderer>(bUseGammaCorrection)
```

<a id="sym-872667"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.cpp, строка 30 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::Render()
```

AST · строки 30–42

```
32 Вызывает SCOPE_CYCLE_COUNTER(STAT_PreprocessRenderInputUserWidget)
34 Если (UUserWidget* UserWidget = WeakUserWidget.Get())
36   Вызывает check(IntermediateRenderTarget)
37   Объявляет — FVector2D TextureSize = FVector2D(IntermediateRenderTarget->SizeX, IntermediateRenderTarget->SizeY);
39   Объявляет — static const float DeltaTime = 0.f;
40   Вызывает UMGRenderer->DrawWidget(IntermediateRenderTarget, UserWidget->TakeWidget(), TextureSize, DeltaTime)
```

<a id="sym-872668"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.cpp, строка 44 · function

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetRenderedTexture() const
```

AST · строки 44–47

```
46 Возвращает IntermediateRenderTarget
```

<a id="sym-872669"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.cpp, строка 49 · function

```
FVector2D UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetSize2D() const
```

AST · строки 49–53

```
51 Вызывает check(IntermediateRenderTarget)
52 Возвращает FVector2D(IntermediateRenderTarget->GetSurfaceWidth(), IntermediateRenderTarget->GetSurfaceHeight())
```

<a id="sym-872670"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.cpp, строка 55 · function

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами IntermediateRenderTarget. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Collector.AddReferencedObject(IntermediateRenderTarget)
```

<a id="sym-872671"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::FDMXPixelMappingRenderInputUserWidgetProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.h, строка 22 · prototype

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::FDMXPixelMappingRenderInputUserWidgetProxy(UUserWidget * InUserWidget,const FVector2D & InInputSize,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0873.md#sym-872666)

<a id="sym-872672"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.h, строка 25 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::Render()
```

[Разбор связанной реализации](symbols-0873.md#sym-872667)

Комментарий исходника

```
~ Begin IPreprocessRenderInputProxy interface
```

<a id="sym-872673"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.h, строка 26 · prototype

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetRenderedTexture() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872668)

<a id="sym-872674"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.h, строка 27 · prototype

```
FVector2D UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetSize2D() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872669)

<a id="sym-872675"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.h, строка 32 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0873.md#sym-872670)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-872676"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderInputUserWidgetProxy.h, строка 33 · function

```
FString UE::DMXPixelMapping::Rendering::Preprocess::Private::FDMXPixelMappingRenderInputUserWidgetProxy::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderInputUserWidgetProxy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderInputUserWidgetProxy")
```

<a id="sym-872677"></a>

## DECLARE_GPU_STAT_NAMED

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 21 · prototype

```
DECLARE_GPU_STAT_NAMED(DMXPixelMappingShadersStat,UE::DMXPixelMapping::Rendering::Private::RenderPassHint)
```

[Одноимённые определения макроса](macros.md#macro-319)

<a id="sym-872678"></a>

## FDMXPixelMappingRendererVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 33 · prototype

```
FDMXPixelMappingRendererVS::DECLARE_GLOBAL_SHADER(FDMXPixelMappingRendererVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-872679"></a>

## FDMXPixelMappingRendererVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 34 · prototype

```
FDMXPixelMappingRendererVS::SHADER_USE_PARAMETER_STRUCT(FDMXPixelMappingRendererVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-872680"></a>

## FDMXPixelMappingRendererVS::SHADER_PARAMETER

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 38 · function

```
FParameters, FDMXPixelMappingRendererVS::SHADER_PARAMETER(FVector4f,DrawRectanglePosScaleBias)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 38–43

```
43 Возвращает true
```

<a id="sym-872681"></a>

## FDMXPixelMappingRendererPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 53 · prototype

```
FDMXPixelMappingRendererPS::DECLARE_GLOBAL_SHADER(FDMXPixelMappingRendererPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-872682"></a>

## FDMXPixelMappingRendererPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 54 · prototype

```
FDMXPixelMappingRendererPS::SHADER_USE_PARAMETER_STRUCT(FDMXPixelMappingRendererPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-872683"></a>

## FDMXPixelMappingRendererPS::SHADER_PARAMETER_TEXTURE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 58 · function

```
FParameters, FDMXPixelMappingRendererPS::SHADER_PARAMETER_TEXTURE(Texture2D,InputTexture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 58–66

```
66 Возвращает true
```

<a id="sym-872684"></a>

## UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 76 · function

```
void UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::Render(UTexture * InInputTexture,UTextureRenderTarget2D * InRenderTarget,const TArray<TSharedRef<FPixelMapRenderElement>> & InElements,float Brightness)
```

AST · строки 76–199

```
83 Вызывает check(IsInGameThread())
86 Записывает в InputTexture значение InInputTexture
87 Записывает в RenderTarget значение InRenderTarget
90 Вызывает ENQUEUE_RENDER_COMMAND(RenderTargetResource)( [SharedThis = StaticCastSharedRef<FDMXPixelMappingRenderPixelMapProxy>(AsShared()), this, Elements = InElements, Brightness] (FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, DMXPixelMappingShadersStat, "RenderPixelMapping"); const FTextureResource* InputTextureResource = InputTexture ? InputTexture->GetResource() : nullptr; const FTextureRenderTargetResource* RenderTargetResource = SharedThis->RenderTarget ? SharedThis->RenderTarget->GetRenderTargetResource() : nullptr; if (!InputTextureResource || !RenderTargetResource) { return; } const FIntPoint PixelSize(1); const FIntPoint TextureSize(1); const FIntPoint InputTextureSize = FIntPoint(InputTextureResource->GetSizeX(), InputTextureResource->GetSizeY()); const FIntPoint OutputTextureSize = FIntPoint(RenderTargetResource->GetSizeX(), RenderTargetResource->GetSizeY()); const FTextureRHIRef InputTextureRHI = InputTextureResource->TextureRHI; RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->TextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV)); FRHIRenderPassInfo RpInfo(RenderTargetResource->TextureRHI, ERenderTargetActions::Load_Store); RHICmdList.BeginRenderPass(RpInfo, RenderPassName); { RHICmdList.SetViewport(0.f, 0.f, 0.f, OutputTextureSize.X, OutputTextureSize.Y, 1.f); for (int32 PixelIndex = 0; PixelIndex < Elements.Num(); PixelIndex++) { const TSharedRef<FPixelMapRenderElement>& Element = Elements[PixelIndex]; const FVector2D& UV = Element->GetParameters().UV; const FVector2D& UVSize = Element->GetParameters().UVSize; const FVector2D& UVTopLeftRotated = Element->GetParameters().UVTopLeftRotated; const FVector2D& UVTopRightRotated = Element->GetParameters().UVTopRightRotated; const int32 RenderTargetPoisitionX = PixelIndex % OutputTextureSize.X; const int32 RenderTargetPositionY = PixelIndex / OutputTextureSize.X; // Create shader permutations FDMXPixelMappingRendererPS::FPermutationDomain PermutationVector; PermutationVector.Set<FDMXPixelBlendingQualityDimension>(Element->GetParameters().CellBlendingQuality); PermutationVector.Set<FDMXVertexUVDimension>(Element->GetParameters().bStaticCalculateUV); // Create shaders FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FDMXPixelMappingRendererVS> VertexShader(ShaderMap, PermutationVector); TShaderMapRef<FDMXPixelMappingRendererPS> PixelShader(ShaderMap, PermutationVector); // Setup graphics pipeline FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); // Set vertex shader buffer FDMXPixelMappingRendererVS::FParameters VSParameters; VSParameters.DrawRectanglePosScaleBias = FVector4f(PixelSize.X, PixelSize.Y, RenderTargetPoisitionX, RenderTargetPositionY); VSParameters.DrawRectangleUVScaleBias = FVector4f(UVSize.X, UVSize.Y, UV.X, UV.Y); VSParameters.DrawRectangleInvTargetSizeAndTextureSize = FVector4f( 1.0 / OutputTextureSize.X, 1.0 / OutputTextureSize.Y, 1.0 / TextureSize.X, 1.0 / TextureSize.Y); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters); // Set pixel shader buffer FDMXPixelMappingRendererPS::FParameters PSParameters; PSParameters.InputTexture = InputTextureRHI; PSParameters.Brightness = Brightness; PSParameters.InputSampler = TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI(); PSParameters.UVTopLeftRotated = FVector2f(UVTopLeftRotated); PSParameters.UVTopRightRotated = FVector2f(UVTopRightRotated); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParameters); // Draw a two triangle on the entire viewport. FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1); } } RHICmdList.EndRenderPass(); // Copy texture from GPU to CPU { // Read the contents of a texture to an output CPU buffer TArray<FLinearColor> ColorArray; const FIntRect Rect(0, 0, OutputTextureSize.X, OutputTextureSize.Y); // Read surface data. // Use min/max compression mode here - Either the input was tone mapped earlier, or we want to preserve dynamic range. RHICmdList.ReadSurfaceData(RenderTargetResource->TextureRHI, Rect, ColorArray, ERangeCompressionMode::RCM_MinMax); // Write data to the game thread if (!ensureMsgf(ColorArray.Num() >= Elements.Num(), TEXT("Pixel maparray is smaller than the number of elements that should have been rendered. Failed to Pixel Map"))) { return; } for (int32 PixelIndex = 0; PixelIndex < Elements.Num(); PixelIndex++) { Elements[PixelIndex]->SetColor(ColorArray[PixelIndex]); } } })
```

<a id="sym-872685"></a>

## UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::Render::__anonaaee4aa20102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 93 · function

```
UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::Render::__anonaaee4aa20102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 93–198

```
91 Захват лямбды — [SharedThis = StaticCastSharedRef<FDMXPixelMappingRenderPixelMapProxy>(AsShared()), this, Elements = InElements, Brightness]
94 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, DMXPixelMappingShadersStat, "RenderPixelMapping")
96 Объявляет — const FTextureResource* InputTextureResource = InputTexture ? InputTexture->GetResource() : nullptr;
97 Объявляет — const FTextureRenderTargetResource* RenderTargetResource = SharedThis->RenderTarget ? SharedThis->RenderTarget->GetRenderTargetResource() : nullptr;
99 Если (!InputTextureResource || !RenderTargetResource)
101   Завершает вызов без значения
104 Объявляет — const FIntPoint PixelSize(1);
105 Объявляет — const FIntPoint TextureSize(1);
107 Объявляет — const FIntPoint InputTextureSize = FIntPoint(InputTextureResource->GetSizeX(), InputTextureResource->GetSizeY());
108 Объявляет — const FIntPoint OutputTextureSize = FIntPoint(RenderTargetResource->GetSizeX(), RenderTargetResource->GetSizeY());
110 Объявляет — const FTextureRHIRef InputTextureRHI = InputTextureResource->TextureRHI;
112 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->TextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV))
114 Объявляет — FRHIRenderPassInfo RpInfo(RenderTargetResource->TextureRHI, ERenderTargetActions::Load_Store);
115 Вызывает RHICmdList.BeginRenderPass(RpInfo, RenderPassName)
117 Вызывает RHICmdList.SetViewport(0.f, 0.f, 0.f, OutputTextureSize.X, OutputTextureSize.Y, 1.f)
119 Цикл — for (int32 PixelIndex = 0; PixelIndex < Elements.Num(); PixelIndex++)
121   Объявляет — const TSharedRef<FPixelMapRenderElement>& Element = Elements[PixelIndex];
123   Объявляет — const FVector2D& UV = Element->GetParameters().UV;
124   Объявляет — const FVector2D& UVSize = Element->GetParameters().UVSize;
125   Объявляет — const FVector2D& UVTopLeftRotated = Element->GetParameters().UVTopLeftRotated;
126   Объявляет — const FVector2D& UVTopRightRotated = Element->GetParameters().UVTopRightRotated;
128   Объявляет — const int32 RenderTargetPoisitionX = PixelIndex % OutputTextureSize.X;
129   Объявляет — const int32 RenderTargetPositionY = PixelIndex / OutputTextureSize.X;
132   Объявляет — FDMXPixelMappingRendererPS::FPermutationDomain PermutationVector;
133   Вызывает PermutationVector.Set<FDMXPixelBlendingQualityDimension>(Element->GetParameters().CellBlendingQuality)
134   Вызывает PermutationVector.Set<FDMXVertexUVDimension>(Element->GetParameters().bStaticCalculateUV)
137   Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
138   Объявляет — TShaderMapRef<FDMXPixelMappingRendererVS> VertexShader(ShaderMap, PermutationVector);
139   Объявляет — TShaderMapRef<FDMXPixelMappingRendererPS> PixelShader(ShaderMap, PermutationVector);
142   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
143   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
144   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
145   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
146   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
147   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
148   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
149   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
150   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
151   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
154   Объявляет — FDMXPixelMappingRendererVS::FParameters VSParameters;
155   Записывает в VSParameters.DrawRectanglePosScaleBias значение FVector4f(PixelSize.X, PixelSize.Y, RenderTargetPoisitionX, RenderTargetPositionY)
156   Записывает в VSParameters.DrawRectangleUVScaleBias значение FVector4f(UVSize.X, UVSize.Y, UV.X, UV.Y)
157   Записывает в VSParameters.DrawRectangleInvTargetSizeAndTextureSize значение FVector4f( 1.0 / OutputTextureSize.X, 1.0 / OutputTextureSize.Y, 1.0 / TextureSize.X, 1.0 / TextureSize.Y)
160   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters)
163   Объявляет — FDMXPixelMappingRendererPS::FParameters PSParameters;
164   Записывает в PSParameters.InputTexture значение InputTextureRHI
165   Записывает в PSParameters.Brightness значение Brightness
166   Записывает в PSParameters.InputSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
167   Записывает в PSParameters.UVTopLeftRotated значение FVector2f(UVTopLeftRotated)
168   Записывает в PSParameters.UVTopRightRotated значение FVector2f(UVTopRightRotated)
169   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParameters)
172   Вызывает FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1)
175 Вызывает RHICmdList.EndRenderPass()
180 Объявляет — TArray<FLinearColor> ColorArray;
181 Объявляет — const FIntRect Rect(0, 0, OutputTextureSize.X, OutputTextureSize.Y);
185 Вызывает RHICmdList.ReadSurfaceData(RenderTargetResource->TextureRHI, Rect, ColorArray, ERangeCompressionMode::RCM_MinMax)
188 Если (!ensureMsgf(ColorArray.Num() >= Elements.Num(), TEXT("Pixel maparray is smaller than the number of elements that should have been rendered. Failed to Pixel Map")))
190   Завершает вызов без значения
193 Цикл — for (int32 PixelIndex = 0; PixelIndex < Elements.Num(); PixelIndex++)
195   Вызывает Elements[PixelIndex]->SetColor(ColorArray[PixelIndex])
```

<a id="sym-872686"></a>

## UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.cpp, строка 201 · function

```
void UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 201–205

```
203 Вызывает Collector.AddReferencedObject(InputTexture)
204 Вызывает Collector.AddReferencedObject(RenderTarget)
```

<a id="sym-872687"></a>

## UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.h, строка 30 · prototype

```
void UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::Render(UTexture * InInputTexture,UTextureRenderTarget2D * InRenderTarget,const TArray<TSharedRef<FPixelMapRenderElement>> & InElements,float InBrightness)
```

[Разбор связанной реализации](symbols-0873.md#sym-872684)

Комментарий исходника

```
Pixelmapping specific, downsample and draw input texture to destination texture.

@param InInputTexture				The input texture to pixel map
@param InRenderTarget				The render target that is pixel mapped to
@param InElements					Elements to be rendered
@param InBrightness					Global brightness
@param InCallback					Callback for reading  the pixels from GPU to CPU
```

<a id="sym-872688"></a>

## UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.h, строка 39 · prototype

```
void UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0873.md#sym-872686)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-872689"></a>

## UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::GetReferencerName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderPixelMapProxy.h, строка 40 · function

```
FString UE::DMXPixelMapping::Rendering::Private::FDMXPixelMappingRenderPixelMapProxy::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXPixelMappingRenderPixelMapProxy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("FDMXPixelMappingRenderPixelMapProxy")
```

<a id="sym-872690"></a>

## DECLARE_GPU_STAT_NAMED

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 37 · prototype

```
DECLARE_GPU_STAT_NAMED(DMXPixelMappingPreviewStat,DMXPixelMappingRenderer::RenderPreviewPassHint)
```

[Одноимённые определения макроса](macros.md#macro-319)

<a id="sym-872691"></a>

## FDEPRECATED_DMXPixelMappingRendererVS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 58 · prototype

```
FDEPRECATED_DMXPixelMappingRendererVS::DECLARE_GLOBAL_SHADER(FDEPRECATED_DMXPixelMappingRendererVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-872692"></a>

## FDEPRECATED_DMXPixelMappingRendererVS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 59 · prototype

```
FDEPRECATED_DMXPixelMappingRendererVS::SHADER_USE_PARAMETER_STRUCT(FDEPRECATED_DMXPixelMappingRendererVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-872693"></a>

## FDEPRECATED_DMXPixelMappingRendererVS::SHADER_PARAMETER

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 63 · function

```
FParameters, FDEPRECATED_DMXPixelMappingRendererVS::SHADER_PARAMETER(FVector4f,DrawRectanglePosScaleBias)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 63–70

```
70 Возвращает true
```

<a id="sym-872694"></a>

## FDEPRECATED_DMXPixelMappingRendererPS::DECLARE_GLOBAL_SHADER

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 83 · prototype

```
FDEPRECATED_DMXPixelMappingRendererPS::DECLARE_GLOBAL_SHADER(FDEPRECATED_DMXPixelMappingRendererPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-872695"></a>

## FDEPRECATED_DMXPixelMappingRendererPS::SHADER_USE_PARAMETER_STRUCT

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 84 · prototype

```
FDEPRECATED_DMXPixelMappingRendererPS::SHADER_USE_PARAMETER_STRUCT(FDEPRECATED_DMXPixelMappingRendererPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-872696"></a>

## FDEPRECATED_DMXPixelMappingRendererPS::SHADER_PARAMETER_TEXTURE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 88 · function

```
FParameters, FDEPRECATED_DMXPixelMappingRendererPS::SHADER_PARAMETER_TEXTURE(Texture2D,InputTexture)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 88–98

```
98 Возвращает true
```

<a id="sym-872697"></a>

## FDMXPixelMappingRenderer::FDMXPixelMappingRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 108 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FDMXPixelMappingRenderer::FDMXPixelMappingRenderer()
```

AST · строки 108–112

```
110 Объявляет — static const FName RendererModuleName("Renderer");
111 Записывает в RendererModule значение FModuleManager::GetModulePtr<IRendererModule>(RendererModuleName)
```

<a id="sym-872698"></a>

## FDMXPixelMappingRenderer::DownsampleRender

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 116 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDMXPixelMappingRenderer::DownsampleRender(const FTextureResource * InputTexture,const FTextureResource * DstTexture,const FTextureRenderTargetResource * DstTextureTargetResource,const TArray<FDMXPixelMappingDownsamplePixelParamsV2> & InDownsamplePixelPass,DownsampleReadCallback InCallback) const
```

AST · строки 116–219

```
126 Вызывает check(IsInGameThread())
128 Вызывает ENQUEUE_RENDER_COMMAND(DownsampleRenderRDG)( [this, InputTexture, DstTexture, DstTextureTargetResource, InCallback, DownsamplePixelPass = InDownsamplePixelPass] (FRHICommandListImmediate& RHICmdList) { FRHITexture* RenderTargetRef = DstTextureTargetResource->TextureRHI; FRHITexture* DstTextureRef = DstTexture->TextureRHI; FRHITexture* ResolveRenderTarget = DstTextureTargetResource->GetRenderTargetTexture(); if (!RenderTargetRef || !DstTextureRef || !ResolveRenderTarget) { ensure(false); return; } const FIntPoint PixelSize(1); const FIntPoint TextureSize(1); const FIntPoint InputTextureSize = FIntPoint(InputTexture->GetSizeX(), InputTexture->GetSizeY()); const FIntPoint OutputTextureSize = FIntPoint(DstTexture->GetSizeX(), DstTexture->GetSizeY()); const FTextureRHIRef InputTextureRHI = InputTexture->TextureRHI; RHICmdList.Transition(FRHITransitionInfo(RenderTargetRef, ERHIAccess::SRVMask, ERHIAccess::RTV)); FRHIRenderPassInfo RpInfo(RenderTargetRef, ERenderTargetActions::Load_Store); RHICmdList.BeginRenderPass(RpInfo, DMXPixelMappingRenderer::RenderPassName); { RHICmdList.SetViewport(0.f, 0.f, 0.f, OutputTextureSize.X, OutputTextureSize.Y, 1.f); for (const FDMXPixelMappingDownsamplePixelParamsV2& PixelParam : DownsamplePixelPass) { // Create shader permutations FDEPRECATED_DMXPixelMappingRendererPS::FPermutationDomain PermutationVector; PermutationVector.Set<FDEPRECATED_DMXPixelBlendingQualityDimension>(static_cast<EDMXPixelShaderBlendingQuality>(PixelParam.CellBlendingQuality)); PermutationVector.Set<FDEPRECATED_DMXVertexUVDimension>(PixelParam.bStaticCalculateUV); // Create shaders FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FDEPRECATED_DMXPixelMappingRendererVS> VertexShader(ShaderMap, PermutationVector); TShaderMapRef<FDEPRECATED_DMXPixelMappingRendererPS> PixelShader(ShaderMap, PermutationVector); // Setup graphics pipeline FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Never>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); // Set vertex shader buffer FDEPRECATED_DMXPixelMappingRendererVS::FParameters VSParameters; VSParameters.DrawRectanglePosScaleBias = FVector4f(PixelSize.X, PixelSize.Y, PixelParam.Position.X, PixelParam.Position.Y); VSParameters.DrawRectangleUVScaleBias = FVector4f(PixelParam.UVSize.X, PixelParam.UVSize.Y, PixelParam.UV.X, PixelParam.UV.Y); VSParameters.DrawRectangleInvTargetSizeAndTextureSize = FVector4f( 1.f / OutputTextureSize.X, 1.f / OutputTextureSize.Y, 1.f / TextureSize.X, 1.f / TextureSize.Y); SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters); // Set pixel shader buffer FDEPRECATED_DMXPixelMappingRendererPS::FParameters PSParameters; PSParameters.InputTexture = InputTextureRHI; PSParameters.Brightness = Brightness; PSParameters.InputSampler = TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI(); SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParameters); // Draw a two triangle on the entire viewport. FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1); } } RHICmdList.EndRenderPass(); // Copy texture from GPU to CPU { TransitionAndCopyTexture(RHICmdList, ResolveRenderTarget, RenderTargetRef, {}); // Read the contents of a texture to an output CPU buffer TArray<FLinearColor> ColorArray; const FIntRect Rect(0, 0, OutputTextureSize.X, OutputTextureSize.Y); // Read surface without flush rendering thread RHICmdList.ReadSurfaceData(ResolveRenderTarget, Rect, ColorArray, FReadSurfaceDataFlags()); // Fire the callback after drawing and copying texture to CPU buffer InCallback(MoveTemp(ColorArray), Rect); } })
```

<a id="sym-872699"></a>

## FDMXPixelMappingRenderer::DownsampleRender::__anon0fd575170102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 131 · function

```
FDMXPixelMappingRenderer::DownsampleRender::__anon0fd575170102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 131–218

```
129 Захват лямбды — [this, InputTexture, DstTexture, DstTextureTargetResource, InCallback, DownsamplePixelPass = InDownsamplePixelPass]
132 Объявляет — FRHITexture* RenderTargetRef = DstTextureTargetResource->TextureRHI;
133 Объявляет — FRHITexture* DstTextureRef = DstTexture->TextureRHI;
134 Объявляет — FRHITexture* ResolveRenderTarget = DstTextureTargetResource->GetRenderTargetTexture();
136 Если (!RenderTargetRef || !DstTextureRef || !ResolveRenderTarget)
138   Вызывает ensure(false)
139   Завершает вызов без значения
142 Объявляет — const FIntPoint PixelSize(1);
143 Объявляет — const FIntPoint TextureSize(1);
145 Объявляет — const FIntPoint InputTextureSize = FIntPoint(InputTexture->GetSizeX(), InputTexture->GetSizeY());
146 Объявляет — const FIntPoint OutputTextureSize = FIntPoint(DstTexture->GetSizeX(), DstTexture->GetSizeY());
148 Объявляет — const FTextureRHIRef InputTextureRHI = InputTexture->TextureRHI;
150 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetRef, ERHIAccess::SRVMask, ERHIAccess::RTV))
152 Объявляет — FRHIRenderPassInfo RpInfo(RenderTargetRef, ERenderTargetActions::Load_Store);
153 Вызывает RHICmdList.BeginRenderPass(RpInfo, DMXPixelMappingRenderer::RenderPassName)
155 Вызывает RHICmdList.SetViewport(0.f, 0.f, 0.f, OutputTextureSize.X, OutputTextureSize.Y, 1.f)
157 Перебор — for (const FDMXPixelMappingDownsamplePixelParamsV2& PixelParam : DownsamplePixelPass)
160   Объявляет — FDEPRECATED_DMXPixelMappingRendererPS::FPermutationDomain PermutationVector;
161   Вызывает PermutationVector.Set<FDEPRECATED_DMXPixelBlendingQualityDimension>(static_cast<EDMXPixelShaderBlendingQuality>(PixelParam.CellBlendingQuality))
162   Вызывает PermutationVector.Set<FDEPRECATED_DMXVertexUVDimension>(PixelParam.bStaticCalculateUV)
165   Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
166   Объявляет — TShaderMapRef<FDEPRECATED_DMXPixelMappingRendererVS> VertexShader(ShaderMap, PermutationVector);
167   Объявляет — TShaderMapRef<FDEPRECATED_DMXPixelMappingRendererPS> PixelShader(ShaderMap, PermutationVector);
170   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
171   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
172   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
173   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
174   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Never>::GetRHI()
175   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
176   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
177   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
178   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
179   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
182   Объявляет — FDEPRECATED_DMXPixelMappingRendererVS::FParameters VSParameters;
183   Записывает в VSParameters.DrawRectanglePosScaleBias значение FVector4f(PixelSize.X, PixelSize.Y, PixelParam.Position.X, PixelParam.Position.Y)
184   Записывает в VSParameters.DrawRectangleUVScaleBias значение FVector4f(PixelParam.UVSize.X, PixelParam.UVSize.Y, PixelParam.UV.X, PixelParam.UV.Y)
185   Записывает в VSParameters.DrawRectangleInvTargetSizeAndTextureSize значение FVector4f( 1.f / OutputTextureSize.X, 1.f / OutputTextureSize.Y, 1.f / TextureSize.X, 1.f / TextureSize.Y)
188   Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParameters)
191   Объявляет — FDEPRECATED_DMXPixelMappingRendererPS::FParameters PSParameters;
192   Записывает в PSParameters.InputTexture значение InputTextureRHI
193   Записывает в PSParameters.Brightness значение Brightness
194   Записывает в PSParameters.InputSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
195   Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PSParameters)
198   Вызывает FPixelShaderUtils::DrawFullscreenQuad(RHICmdList, 1)
202 Вызывает RHICmdList.EndRenderPass()
206 Вызывает TransitionAndCopyTexture(RHICmdList, ResolveRenderTarget, RenderTargetRef, {})
209 Объявляет — TArray<FLinearColor> ColorArray;
210 Объявляет — const FIntRect Rect(0, 0, OutputTextureSize.X, OutputTextureSize.Y);
213 Вызывает RHICmdList.ReadSurfaceData(ResolveRenderTarget, Rect, ColorArray, FReadSurfaceDataFlags())
216 Вызывает InCallback(MoveTemp(ColorArray), Rect)
```

<a id="sym-872700"></a>

## FDMXPixelMappingRenderer::RenderMaterial

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 222 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDMXPixelMappingRenderer::RenderMaterial(UTextureRenderTarget2D * InRenderTarget,UMaterialInterface * InMaterialInterface) const
```

AST · строки 222–257

```
225 Если (InMaterialInterface == nullptr)
227   Завершает вызов без значения
230 Если (InRenderTarget == nullptr)
232   Завершает вызов без значения
235 Объявляет — FVector2D TextureSize = FVector2D(InRenderTarget->SizeX, InRenderTarget->SizeY);
236 Объявляет — UMaterial* Material = InMaterialInterface->GetMaterial();
238 Если (Material != nullptr && Material->IsUIMaterial())
240   Записывает в UIMaterialBrush->ImageSize значение TextureSize
241   Вызывает UIMaterialBrush->SetMaterial(InMaterialInterface)
243   Объявляет — TSharedRef<SWidget> Widget = SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(UIMaterialBrush.Get()) ];
251   Объявляет — static const float DeltaTime = 0.f;
252   Вызывает MaterialWidgetRenderer->DrawWidget(InRenderTarget, Widget, TextureSize, DeltaTime)
255   Вызывает UIMaterialBrush->SetMaterial(nullptr)
```

<a id="sym-872701"></a>

## FDMXPixelMappingRenderer::RenderWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 259 · function

```
void FDMXPixelMappingRenderer::RenderWidget(UTextureRenderTarget2D * InRenderTarget,UUserWidget * InUserWidget) const
```

AST · строки 259–276

```
262 Если (InUserWidget == nullptr)
264   Завершает вызов без значения
267 Если (InRenderTarget == nullptr)
269   Завершает вызов без значения
272 Объявляет — FVector2D TextureSize = FVector2D(InRenderTarget->SizeX, InRenderTarget->SizeY);
273 Объявляет — static const float DeltaTime = 0.f;
275 Вызывает UMGRenderer->DrawWidget(InRenderTarget, InUserWidget->TakeWidget(), TextureSize, DeltaTime)
```

<a id="sym-872702"></a>

## FDMXPixelMappingRenderer::RenderPreview

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 280 · function

```
void FDMXPixelMappingRenderer::RenderPreview(const FTextureResource * TextureResource,const FTextureResource * DownsampleResource,TArray<FDMXPixelMappingDownsamplePixelPreviewParam> && InPixelPreviewParamSet) const
```

AST · строки 280–366

```
282 Вызывает check(IsInGameThread())
284 Вызывает ENQUEUE_RENDER_COMMAND(DMXPixelMapping_CopyToPreveiewTexture)( [this, TextureResource, DownsampleResource, PixelPreviewParamSet = MoveTemp(InPixelPreviewParamSet)] (FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, DMXPixelMappingPreviewStat, "PixelMappingPreview"); const FTextureRHIRef DownsampleTextureRef = DownsampleResource->TextureRHI; const FTextureRHIRef RenderTargetRef = TextureResource->TextureRHI; if (!DownsampleTextureRef.IsValid() || !RenderTargetRef.IsValid()) { ensure(false); return; } const FIntPoint OutputTextureSize = FIntPoint(TextureResource->GetSizeX(), TextureResource->GetSizeY()); // Clear preview texture { FRHIRenderPassInfo RPInfo(RenderTargetRef, ERenderTargetActions::DontLoad_Store); RHICmdList.Transition(FRHITransitionInfo(RenderTargetRef, ERHIAccess::Unknown, ERHIAccess::RTV)); RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearCanvas")); RHICmdList.SetViewport(0.f, 0.f, 0.f, OutputTextureSize.X, OutputTextureSize.Y, 1.f); DrawClearQuad(RHICmdList, FLinearColor::Black); RHICmdList.EndRenderPass(); } // Render Preview { FRHIRenderPassInfo RPInfo(RenderTargetRef, ERenderTargetActions::Load_Store); RHICmdList.BeginRenderPass(RPInfo, DMXPixelMappingRenderer::RenderPreviewPassName); { RHICmdList.SetViewport(0.f, 0.f, 0.f, OutputTextureSize.X, OutputTextureSize.Y, 1.f); // Create shaders FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FScreenVS> VertexShader(ShaderMap); TShaderMapRef<FScreenPS> PixelShader(ShaderMap); // Setup graphics pipeline FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), DownsampleTextureRef); const float DownsampleSizeX = DownsampleResource->GetSizeX(); const float DownsampleSizeY = DownsampleResource->GetSizeY(); constexpr float PixelSizeX = 1.f; constexpr float PixelSizeY = 1.f; const float SizeU = PixelSizeX / DownsampleSizeX; const float SizeV = PixelSizeY / DownsampleSizeY; // Draw preview downsampled rectangles for (const FDMXPixelMappingDownsamplePixelPreviewParam& PixelPreviewParam : PixelPreviewParamSet) { const float U = static_cast<float>(PixelPreviewParam.DownsamplePosition.X) / DownsampleSizeX; const float V = static_cast<float>(PixelPreviewParam.DownsamplePosition.Y) / DownsampleSizeY; RendererModule->DrawRectangle( RHICmdList, PixelPreviewParam.ScreenPixelPosition.X, PixelPreviewParam.ScreenPixelPosition.Y, // Dest X, Y PixelPreviewParam.ScreenPixelSize.X, PixelPreviewParam.ScreenPixelSize.Y, // Dest Width, Height U, V, // Source U, V SizeU, SizeV, // Source USize, VSize FIntPoint(TextureResource->GetSizeX(), TextureResource->GetSizeY()), // Target buffer size FIntPoint(PixelSizeX, PixelSizeY), // Source texture size VertexShader); } } RHICmdList.EndRenderPass(); } })
```

<a id="sym-872703"></a>

## FDMXPixelMappingRenderer::RenderPreview::__anon0fd575170202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 287 · function

```
FDMXPixelMappingRenderer::RenderPreview::__anon0fd575170202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 287–365

```
285 Захват лямбды — [this, TextureResource, DownsampleResource, PixelPreviewParamSet = MoveTemp(InPixelPreviewParamSet)]
288 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, DMXPixelMappingPreviewStat, "PixelMappingPreview")
290 Объявляет — const FTextureRHIRef DownsampleTextureRef = DownsampleResource->TextureRHI;
291 Объявляет — const FTextureRHIRef RenderTargetRef = TextureResource->TextureRHI;
293 Если (!DownsampleTextureRef.IsValid() || !RenderTargetRef.IsValid())
295   Вызывает ensure(false)
296   Завершает вызов без значения
299 Объявляет — const FIntPoint OutputTextureSize = FIntPoint(TextureResource->GetSizeX(), TextureResource->GetSizeY());
303 Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetRef, ERenderTargetActions::DontLoad_Store);
304 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetRef, ERHIAccess::Unknown, ERHIAccess::RTV))
305 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearCanvas"))
306 Вызывает RHICmdList.SetViewport(0.f, 0.f, 0.f, OutputTextureSize.X, OutputTextureSize.Y, 1.f)
307 Вызывает DrawClearQuad(RHICmdList, FLinearColor::Black)
308 Вызывает RHICmdList.EndRenderPass()
313 Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetRef, ERenderTargetActions::Load_Store);
314 Вызывает RHICmdList.BeginRenderPass(RPInfo, DMXPixelMappingRenderer::RenderPreviewPassName)
316 Вызывает RHICmdList.SetViewport(0.f, 0.f, 0.f, OutputTextureSize.X, OutputTextureSize.Y, 1.f)
319 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
320 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
321 Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
324 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
325 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
326 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
327 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
328 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
329 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
330 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
331 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
332 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
333 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
335 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), DownsampleTextureRef)
337 Объявляет — const float DownsampleSizeX = DownsampleResource->GetSizeX();
338 Объявляет — const float DownsampleSizeY = DownsampleResource->GetSizeY();
340 Объявляет — constexpr float PixelSizeX = 1.f;
341 Объявляет — constexpr float PixelSizeY = 1.f;
343 Объявляет — const float SizeU = PixelSizeX / DownsampleSizeX;
344 Объявляет — const float SizeV = PixelSizeY / DownsampleSizeY;
347 Перебор — for (const FDMXPixelMappingDownsamplePixelPreviewParam& PixelPreviewParam : PixelPreviewParamSet)
349   Объявляет — const float U = static_cast<float>(PixelPreviewParam.DownsamplePosition.X) / DownsampleSizeX;
350   Объявляет — const float V = static_cast<float>(PixelPreviewParam.DownsamplePosition.Y) / DownsampleSizeY;
352   Вызывает RendererModule->DrawRectangle( RHICmdList, PixelPreviewParam.ScreenPixelPosition.X, PixelPreviewParam.ScreenPixelPosition.Y, // Dest X, Y PixelPreviewParam.ScreenPixelSize.X, PixelPreviewParam.ScreenPixelSize.Y, // Dest Width, Height U, V, // Source U, V SizeU, SizeV, // Source USize, VSize FIntPoint(TextureResource->GetSizeX(), TextureResource->GetSizeY()), // Target buffer size FIntPoint(PixelSizeX, PixelSizeY), // Source texture size VertexShader)
363 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-872704"></a>

## FDMXPixelMappingRenderer::RenderTextureToRectangle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 369 · function

```
void FDMXPixelMappingRenderer::RenderTextureToRectangle(const FTextureResource * InTextureResource,const FTextureRHIRef InRenderTargetTexture,FVector2D InSize,bool bSRGBSource) const
```

AST · строки 369–447

```
371 Вызывает check(IsInGameThread())
373 Операция — struct FRenderContext { const FTextureResource* TextureResource = nullptr; const FTextureRHIRef Texture2DRHI = nullptr; FVector2D ViewportSize; bool bSRGBSource; }
381 Если (!InTextureResource)
383   Завершает вызов без значения
386 Объявляет — FRenderContext RenderContext { InTextureResource, InRenderTargetTexture, InSize, bSRGBSource };
394 Вызывает ENQUEUE_RENDER_COMMAND(DMXPixelMapping_CopyToPreveiewTexture)([this, RenderContext] (FRHICommandListImmediate& RHICmdList) { RHICmdList.Transition(FRHITransitionInfo(RenderContext.TextureResource->TextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask)); FRHIRenderPassInfo RPInfo(RenderContext.Texture2DRHI, ERenderTargetActions::Load_Store); RHICmdList.BeginRenderPass(RPInfo, TEXT("DMXPixelMapping_CopyToPreveiewTexture")); { RHICmdList.SetViewport(0.f, 0.f, 0.f, RenderContext.ViewportSize.X, RenderContext.ViewportSize.Y, 1.f); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); TShaderMapRef<FScreenVS> VertexShader(ShaderMap); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; if (RenderContext.bSRGBSource) { TShaderMapRef<FScreenPSsRGBSource> PixelShader(ShaderMap); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), RenderContext.TextureResource->TextureRHI); } else { TShaderMapRef<FScreenPS> PixelShader(ShaderMap); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), RenderContext.TextureResource->TextureRHI); } RendererModule->DrawRectangle( RHICmdList, 0, 0,// X, Y Position in screen pixels of the top left corner of the quad RenderContext.ViewportSize.X, RenderContext.ViewportSize.Y, // SizeX, SizeY Size in screen pixels of the quad 0, 0, // U, V Position in texels of the top left corner of the quad's UV's 1, 1, // SizeU, SizeV Size in texels of the quad's UV's FIntPoint(RenderContext.ViewportSize.X, RenderContext.ViewportSize.Y), // TargetSizeX, TargetSizeY Size in screen pixels of the target surface FIntPoint(1, 1), // TextureSize Size in texels of the source texture VertexShader, // VertexShader The vertex shader used for rendering EDRF_Default); // Flags see EDrawRectangleFlags } RHICmdList.EndRenderPass(); RHICmdList.Transition(FRHITransitionInfo(RenderContext.TextureResource->TextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV)); })
```

<a id="sym-872705"></a>

## FDMXPixelMappingRenderer::RenderTextureToRectangle::__anon0fd575170302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.cpp, строка 396 · function

```
FDMXPixelMappingRenderer::RenderTextureToRectangle::__anon0fd575170302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 396–446

```
394 Захват лямбды — [this, RenderContext]
397 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderContext.TextureResource->TextureRHI, ERHIAccess::RTV, ERHIAccess::SRVMask))
399 Объявляет — FRHIRenderPassInfo RPInfo(RenderContext.Texture2DRHI, ERenderTargetActions::Load_Store);
400 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("DMXPixelMapping_CopyToPreveiewTexture"))
402 Вызывает RHICmdList.SetViewport(0.f, 0.f, 0.f, RenderContext.ViewportSize.X, RenderContext.ViewportSize.Y, 1.f)
404 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
405 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
407 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
408 Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
410 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
411 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
412 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
414 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
415 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
416 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
417 Если (RenderContext.bSRGBSource)
419   Объявляет — TShaderMapRef<FScreenPSsRGBSource> PixelShader(ShaderMap);
420   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
421   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
422   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), RenderContext.TextureResource->TextureRHI)
424 Иначе
426   Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
427   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
428   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
429   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, TStaticSamplerState<SF_Point>::GetRHI(), RenderContext.TextureResource->TextureRHI)
432 Вызывает RendererModule->DrawRectangle( RHICmdList, 0, 0,// X, Y Position in screen pixels of the top left corner of the quad RenderContext.ViewportSize.X, RenderContext.ViewportSize.Y, // SizeX, SizeY Size in screen pixels of the quad 0, 0, // U, V Position in texels of the top left corner of the quad's UV's 1, 1, // SizeU, SizeV Size in texels of the quad's UV's FIntPoint(RenderContext.ViewportSize.X, RenderContext.ViewportSize.Y), // TargetSizeX, TargetSizeY Size in screen pixels of the target surface FIntPoint(1, 1), // TextureSize Size in texels of the source texture VertexShader, // VertexShader The vertex shader used for rendering EDRF_Default)
443 Вызывает RHICmdList.EndRenderPass()
445 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderContext.TextureResource->TextureRHI, ERHIAccess::SRVMask, ERHIAccess::RTV))
```

<a id="sym-872706"></a>

## FDMXPixelMappingRenderer::FDMXPixelMappingRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.h, строка 22 · prototype

```
FDMXPixelMappingRenderer::FDMXPixelMappingRenderer()
```

[Разбор связанной реализации](symbols-0873.md#sym-872697)

Комментарий исходника

```
Default constructor
```

<a id="sym-872707"></a>

## FDMXPixelMappingRenderer::DownsampleRender

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.h, строка 25 · prototype

```
void FDMXPixelMappingRenderer::DownsampleRender(const FTextureResource * InputTexture,const FTextureResource * DstTexture,const FTextureRenderTargetResource * DstTextureTargetResource,const TArray<FDMXPixelMappingDownsamplePixelParamsV2> & InDownsamplePixelPass,DownsampleReadCallback InCallback) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872698)

Комментарий исходника

```
~ Begin IDMXPixelMappingRenderer implementation
```

<a id="sym-872708"></a>

## FDMXPixelMappingRenderer::RenderMaterial

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.h, строка 33 · prototype

```
void FDMXPixelMappingRenderer::RenderMaterial(UTextureRenderTarget2D * InRenderTarget,UMaterialInterface * InMaterialInterface) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872700)

<a id="sym-872709"></a>

## FDMXPixelMappingRenderer::RenderWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.h, строка 34 · prototype

```
void FDMXPixelMappingRenderer::RenderWidget(UTextureRenderTarget2D * InRenderTarget,UUserWidget * InUserWidget) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872701)

<a id="sym-872710"></a>

## FDMXPixelMappingRenderer::RenderTextureToRectangle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.h, строка 36 · prototype

```
void FDMXPixelMappingRenderer::RenderTextureToRectangle(const FTextureResource * InTextureResource,const FTextureRHIRef InRenderTargetTexture,FVector2D InSize,bool bSRGBSource) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872704)

<a id="sym-872711"></a>

## FDMXPixelMappingRenderer::RenderPreview

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRenderer.h, строка 39 · prototype

```
void FDMXPixelMappingRenderer::RenderPreview(const FTextureResource * TextureResource,const FTextureResource * DownsampleResource,TArray<FDMXPixelMappingDownsamplePixelPreviewParam> && InPixelPreviewParamSet) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872702)

<a id="sym-872712"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRendererCommon.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDMXPixelMappingRenderer,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-872713"></a>

## FDMXPixelMappingRendererModule::StartupModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRendererModule.cpp, строка 13 · function

```
void FDMXPixelMappingRendererModule::StartupModule()
```

AST · строки 13–20

```
15 Если (!AllShaderSourceDirectoryMappings().Contains(DMX_PIXEL_MAPPING_SHADERS_MAP))
17   Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("DMXPixelMapping"))->GetBaseDir(), TEXT("Shaders"));
18   Вызывает AddShaderSourceDirectoryMapping(DMX_PIXEL_MAPPING_SHADERS_MAP, PluginShaderDir)
```

<a id="sym-872714"></a>

## FDMXPixelMappingRendererModule::CreateRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRendererModule.cpp, строка 23 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<IDMXPixelMappingRenderer> FDMXPixelMappingRendererModule::CreateRenderer() const
```

AST · строки 23–26

```
25 Возвращает MakeShared<FDMXPixelMappingRenderer>()
```

<a id="sym-872715"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRendererModule.cpp, строка 29 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS IMPLEMENT_MODULE(FDMXPixelMappingRendererModule,DMXPixelMappingRenderer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-872716"></a>

## FDMXPixelMappingRendererModule::StartupModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRendererModule.h, строка 17 · prototype

```
void FDMXPixelMappingRendererModule::StartupModule()
```

[Разбор связанной реализации](symbols-0873.md#sym-872713)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-872717"></a>

## FDMXPixelMappingRendererModule::CreateRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Private/DMXPixelMappingRendererModule.h, строка 23 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<IDMXPixelMappingRenderer> FDMXPixelMappingRendererModule::CreateRenderer() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872714)

<a id="sym-872718"></a>

## UE::DMXPixelMapping::Rendering::Private::IRenderPixelMapProxy::~IRenderPixelMapProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPixelMapRenderer.h, строка 27 · function

```
UE::DMXPixelMapping::Rendering::Private::IRenderPixelMapProxy::~IRenderPixelMapProxy()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-872719"></a>

## UE::DMXPixelMapping::Rendering::Private::IRenderPixelMapProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPixelMapRenderer.h, строка 37 · prototype

```
void UE::DMXPixelMapping::Rendering::Private::IRenderPixelMapProxy::Render(UTexture * InInputTexture,UTextureRenderTarget2D * InRenderTarget,const TArray<TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement>> & InElements,float InBrightness)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872720"></a>

## UDMXPixelMappingPixelMapRenderer::UDMXPixelMappingPixelMapRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPixelMapRenderer.h, строка 55 · prototype

```
UDMXPixelMappingPixelMapRenderer::UDMXPixelMappingPixelMapRenderer()
```

[Разбор связанной реализации](symbols-0873.md#sym-872630)

<a id="sym-872721"></a>

## UDMXPixelMappingPixelMapRenderer::SetElements

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPixelMapRenderer.h, строка 58 · prototype

```
void UDMXPixelMappingPixelMapRenderer::SetElements(const TArray<TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement>> & InElements,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0873.md#sym-872631)

Комментарий исходника

```
Sets the elements to render
```

<a id="sym-872722"></a>

## UDMXPixelMappingPixelMapRenderer::SetElements

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPixelMapRenderer.h, строка 62 · prototype

```
void UDMXPixelMappingPixelMapRenderer::SetElements(const TArray<TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement>> & InElements)
```

[Разбор связанной реализации](symbols-0873.md#sym-872632)

Комментарий исходника

```
DEPRECATED 5.4 - Sets the elements to render
```

<a id="sym-872723"></a>

## UDMXPixelMappingPixelMapRenderer::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPixelMapRenderer.h, строка 65 · prototype

```
void UDMXPixelMappingPixelMapRenderer::Render(UTexture * InputTexture,float Brightness)
```

[Разбор связанной реализации](symbols-0873.md#sym-872633)

Комментарий исходника

```
Renders the current elements
```

<a id="sym-872724"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessRenderInputProxy::~IPreprocessRenderInputProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 32 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessRenderInputProxy::~IPreprocessRenderInputProxy()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-872725"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessRenderInputProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 35 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessRenderInputProxy::Render()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872726"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessRenderInputProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 38 · prototype

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessRenderInputProxy::GetRenderedTexture() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872727"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessRenderInputProxy::GetSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 41 · prototype

```
FVector2D UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessRenderInputProxy::GetSize2D() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872728"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessApplyFilterMaterialProxy::~IPreprocessApplyFilterMaterialProxy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 49 · function

```
UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessApplyFilterMaterialProxy::~IPreprocessApplyFilterMaterialProxy()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-872729"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessApplyFilterMaterialProxy::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 52 · prototype

```
void UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessApplyFilterMaterialProxy::Render(UTexture * InInputTexture,const class UDMXPixelMappingPreprocessRenderer & InPreprocessRenderer)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872730"></a>

## UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessApplyFilterMaterialProxy::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 55 · prototype

```
UTexture * UE::DMXPixelMapping::Rendering::Preprocess::Private::IPreprocessApplyFilterMaterialProxy::GetRenderedTexture() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872731"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 68 · prototype

```
void UDMXPixelMappingPreprocessRenderer::SetInputTexture(UTexture * InTexture,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0873.md#sym-872634)

Комментарий исходника

```
Sets the input texture that is used when rendering
```

<a id="sym-872732"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputMaterial

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 71 · prototype

```
void UDMXPixelMappingPreprocessRenderer::SetInputMaterial(UMaterialInterface * InMaterial,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0873.md#sym-872635)

Комментарий исходника

```
Sets the input texture that is used when rendering
```

<a id="sym-872733"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputUserWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 74 · prototype

```
void UDMXPixelMappingPreprocessRenderer::SetInputUserWidget(UUserWidget * InUserWidget,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-0873.md#sym-872636)

Комментарий исходника

```
Sets the input texture that is used when rendering
```

<a id="sym-872734"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 78 · prototype

```
void UDMXPixelMappingPreprocessRenderer::SetInputTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0873.md#sym-872637)

Комментарий исходника

```
DEPRECATED 5.4 - Sets the input texture that is used when rendering
```

<a id="sym-872735"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputMaterial

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 82 · prototype

```
void UDMXPixelMappingPreprocessRenderer::SetInputMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0873.md#sym-872638)

Комментарий исходника

```
DEPRECATED 5.4 - Sets the input texture that is used when rendering
```

<a id="sym-872736"></a>

## UDMXPixelMappingPreprocessRenderer::SetInputUserWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 86 · prototype

```
void UDMXPixelMappingPreprocessRenderer::SetInputUserWidget(UUserWidget * InUserWidget)
```

[Разбор связанной реализации](symbols-0873.md#sym-872639)

Комментарий исходника

```
DEPRECATED 5.4 - Sets the input texture that is used when rendering
```

<a id="sym-872737"></a>

## UDMXPixelMappingPreprocessRenderer::ClearInput

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 89 · prototype

```
void UDMXPixelMappingPreprocessRenderer::ClearInput()
```

[Разбор связанной реализации](symbols-0873.md#sym-872640)

Комментарий исходника

```
Clears input
```

<a id="sym-872738"></a>

## UDMXPixelMappingPreprocessRenderer::Render

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 92 · prototype

```
void UDMXPixelMappingPreprocessRenderer::Render()
```

[Разбор связанной реализации](symbols-0873.md#sym-872641)

Комментарий исходника

```
Renders the current input
```

<a id="sym-872739"></a>

## UDMXPixelMappingPreprocessRenderer::GetRenderedTexture

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 95 · prototype

```
UTexture * UDMXPixelMappingPreprocessRenderer::GetRenderedTexture() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872642)

Комментарий исходника

```
Returns the rendered input texture, or nullptr if no texture was rendered yet
```

<a id="sym-872740"></a>

## UDMXPixelMappingPreprocessRenderer::GetResultingSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 98 · prototype

```
FVector2D UDMXPixelMappingPreprocessRenderer::GetResultingSize2D() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872644)

Комментарий исходника

```
Returns the resulting size of preprocessing, even if rendering did not occur yet
```

<a id="sym-872741"></a>

## UDMXPixelMappingPreprocessRenderer::GetFilterMID

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 101 · function

```
const TObjectPtr<UMaterialInstanceDynamic> & UDMXPixelMappingPreprocessRenderer::GetFilterMID() const
```

Границы Ctags · строки 101–101

```
101 Возвращает FilterMID
```

<a id="sym-872742"></a>

## UDMXPixelMappingPreprocessRenderer::ShouldApplyFilterMaterialEachDownsamplePass

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 104 · function

```
bool UDMXPixelMappingPreprocessRenderer::ShouldApplyFilterMaterialEachDownsamplePass() const
```

AST · строки 104–104

```
104 Возвращает bApplyFilterMaterialEachDownsamplePass
```

<a id="sym-872743"></a>

## UDMXPixelMappingPreprocessRenderer::GetNumDownsamplePasses

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 107 · function

```
int32 UDMXPixelMappingPreprocessRenderer::GetNumDownsamplePasses() const
```

AST · строки 107–107

```
107 Возвращает NumDownSamplePasses
```

<a id="sym-872744"></a>

## UDMXPixelMappingPreprocessRenderer::GetDesiredOutputSize2D

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 110 · prototype

```
TOptional<FVector2D> UDMXPixelMappingPreprocessRenderer::GetDesiredOutputSize2D() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872643)

Комментарий исходника

```
Returns the desired output size, or an unset optional vector 2D if the resulting size should be used
```

<a id="sym-872745"></a>

## UDMXPixelMappingPreprocessRenderer::GetBlurDistance

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 113 · function

```
float UDMXPixelMappingPreprocessRenderer::GetBlurDistance() const
```

AST · строки 113–113

```
113 Возвращает BlurDistance
```

<a id="sym-872746"></a>

## UDMXPixelMappingPreprocessRenderer::GetTextureParameterName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 116 · function

```
FName UDMXPixelMappingPreprocessRenderer::GetTextureParameterName() const
```

AST · строки 116–116

```
116 Возвращает TextureParameterName
```

<a id="sym-872747"></a>

## UDMXPixelMappingPreprocessRenderer::GetBlurDistanceParameterName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 119 · function

```
FName UDMXPixelMappingPreprocessRenderer::GetBlurDistanceParameterName() const
```

AST · строки 119–119

```
119 Возвращает BlurDistanceParamterName
```

<a id="sym-872748"></a>

## UDMXPixelMappingPreprocessRenderer::GetOutputSizeModeMemberNameChecked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 122 · function

```
FName UDMXPixelMappingPreprocessRenderer::GetOutputSizeModeMemberNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingPreprocessRenderer, OutputSizeMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingPreprocessRenderer, OutputSizeMode)
```

<a id="sym-872749"></a>

## UDMXPixelMappingPreprocessRenderer::GetCustomOutputSizeMemberNameChecked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 123 · function

```
FName UDMXPixelMappingPreprocessRenderer::GetCustomOutputSizeMemberNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingPreprocessRenderer, CustomOutputSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingPreprocessRenderer, CustomOutputSize)
```

<a id="sym-872750"></a>

## UDMXPixelMappingPreprocessRenderer::GetFilterMaterialMemberNameChecked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 124 · function

```
FName UDMXPixelMappingPreprocessRenderer::GetFilterMaterialMemberNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingPreprocessRenderer, FilterMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingPreprocessRenderer, FilterMaterial)
```

<a id="sym-872751"></a>

## UDMXPixelMappingPreprocessRenderer::GetBlurDistanceMemberNameChecked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 125 · function

```
FName UDMXPixelMappingPreprocessRenderer::GetBlurDistanceMemberNameChecked()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDMXPixelMappingPreprocessRenderer, BlurDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает GET_MEMBER_NAME_CHECKED(UDMXPixelMappingPreprocessRenderer, BlurDistance)
```

<a id="sym-872752"></a>

## UDMXPixelMappingPreprocessRenderer::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 129 · prototype

```
void UDMXPixelMappingPreprocessRenderer::PostLoad()
```

[Разбор связанной реализации](symbols-0873.md#sym-872645)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-872753"></a>

## UDMXPixelMappingPreprocessRenderer::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingPreprocessRenderer.h, строка 131 · prototype

```
void UDMXPixelMappingPreprocessRenderer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872646)

<a id="sym-872754"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::FPixelMapRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingRenderElement.h, строка 64 · function

```
UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::FPixelMapRenderElement(FPixelMapRenderElementParameters InParameters)
```

AST · строки 64–66

```
65 Инициализирует — : Parameters(InParameters)
66 Пустое тело функции.
```

<a id="sym-872755"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::~FPixelMapRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingRenderElement.h, строка 68 · function

```
UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::~FPixelMapRenderElement()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-872756"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::SetParameters

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingRenderElement.h, строка 71 · prototype

```
void UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::SetParameters(FPixelMapRenderElementParameters InParameters)
```

[Разбор связанной реализации](symbols-0873.md#sym-872601)

Комментарий исходника

```
Sets the parameters, thread-safe
```

<a id="sym-872757"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::GetParameters

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingRenderElement.h, строка 74 · prototype

```
FPixelMapRenderElementParameters UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::GetParameters() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872602)

Комментарий исходника

```
Gets the parameters, thread-safe
```

<a id="sym-872758"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::SetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingRenderElement.h, строка 77 · prototype

```
void UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::SetColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0873.md#sym-872603)

Комментарий исходника

```
Sets the pixel color, thread safe. This is called from the renderer to set the rendered color.
```

<a id="sym-872759"></a>

## UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::GetColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/DMXPixelMappingRenderElement.h, строка 80 · prototype

```
FLinearColor UE::DMXPixelMapping::Rendering::FPixelMapRenderElement::GetColor() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872604)

Комментарий исходника

```
Gets the pixel color, thread safe
```

<a id="sym-872760"></a>

## IDMXPixelMappingRenderer::~IDMXPixelMappingRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRenderer.h, строка 118 · prototype

```
IDMXPixelMappingRenderer::~IDMXPixelMappingRenderer()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-872761"></a>

## IDMXPixelMappingRenderer::DownsampleRender

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRenderer.h, строка 129 · prototype

```
void IDMXPixelMappingRenderer::DownsampleRender(const FTextureResource * InputTexture,const FTextureResource * DstTexture,const FTextureRenderTargetResource * DstTextureTargetResource,const TArray<FDMXPixelMappingDownsamplePixelParamsV2> & InDownsamplePixelPass,DownsampleReadCallback InCallback) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872762"></a>

## IDMXPixelMappingRenderer::RenderMaterial

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRenderer.h, строка 144 · prototype

```
void IDMXPixelMappingRenderer::RenderMaterial(UTextureRenderTarget2D * InRenderTarget,UMaterialInterface * InMaterialInterface) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872763"></a>

## IDMXPixelMappingRenderer::RenderWidget

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRenderer.h, строка 153 · prototype

```
void IDMXPixelMappingRenderer::RenderWidget(UTextureRenderTarget2D * InRenderTarget,UUserWidget * InUserWidget) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872764"></a>

## IDMXPixelMappingRenderer::RenderTextureToRectangle

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRenderer.h, строка 164 · prototype

```
void IDMXPixelMappingRenderer::RenderTextureToRectangle(const FTextureResource * InTextureResource,const FTextureRHIRef InRenderTargetTexture,FVector2D InSize,bool bSRGBSource) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872765"></a>

## IDMXPixelMappingRenderer::RenderPreview

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRenderer.h, строка 175 · prototype

```
void IDMXPixelMappingRenderer::RenderPreview(const FTextureResource * TextureResource,const FTextureResource * DownsampleResource,TArray<FDMXPixelMappingDownsamplePixelPreviewParam> && InPixelPreviewParamSet) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872766"></a>

## IDMXPixelMappingRenderer::SetBrightness

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRenderer.h, строка 182 · function

```
void IDMXPixelMappingRenderer::SetBrightness(const float InBrightness)
```

Выполняет присваивание Brightness из InBrightness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в Brightness значение InBrightness
```

<a id="sym-872767"></a>

## IDMXPixelMappingRendererModule::~IDMXPixelMappingRendererModule

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRendererModule.h, строка 25 · function

```
IDMXPixelMappingRendererModule::~IDMXPixelMappingRendererModule()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-872768"></a>

## IDMXPixelMappingRendererModule::Get

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRendererModule.h, строка 34 · function

```
IDMXPixelMappingRendererModule & IDMXPixelMappingRendererModule::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::LoadModuleChecked<IDMXPixelMappingRendererModule>(IDMXPixelMappingRendererModule::ModuleName)
```

<a id="sym-872769"></a>

## IDMXPixelMappingRendererModule::IsAvailable

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRendererModule.h, строка 44 · function

```
bool IDMXPixelMappingRendererModule::IsAvailable()
```

AST · строки 44–47

```
46 Возвращает FModuleManager::Get().IsModuleLoaded(IDMXPixelMappingRendererModule::ModuleName)
```

<a id="sym-872770"></a>

## IDMXPixelMappingRendererModule::CreateRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/Public/IDMXPixelMappingRendererModule.h, строка 56 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<IDMXPixelMappingRenderer> IDMXPixelMappingRendererModule::CreateRenderer() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-872771"></a>

## UDMXPixelMappingColorSpace_RGBCMY::UDMXPixelMappingColorSpace_RGBCMY

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 50 · prototype

```
UDMXPixelMappingColorSpace_RGBCMY::UDMXPixelMappingColorSpace_RGBCMY()
```

[Разбор связанной реализации](symbols-0873.md#sym-872826)

Комментарий исходника

```
Constructor
```

<a id="sym-872772"></a>

## UDMXPixelMappingColorSpace_RGBCMY::SetRGBA

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 53 · prototype

```
void UDMXPixelMappingColorSpace_RGBCMY::SetRGBA(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0873.md#sym-872827)

Комментарий исходника

```
~ Begin DMXPixelMappingColorSpace interface
```

<a id="sym-872773"></a>

## UDMXPixelMappingColorSpace_RGBCMY::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 114 · prototype

```
void UDMXPixelMappingColorSpace_RGBCMY::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0873.md#sym-872828)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-872774"></a>

## UDMXPixelMappingColorSpace_RGBCMY::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 115 · prototype

```
void UDMXPixelMappingColorSpace_RGBCMY::PostLoad()
```

[Разбор связанной реализации](symbols-0873.md#sym-872829)

<a id="sym-872775"></a>

## UDMXPixelMappingColorSpace_RGBCMY::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 117 · prototype

```
void UDMXPixelMappingColorSpace_RGBCMY::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872830)

<a id="sym-872776"></a>

## UDMXPixelMappingColorSpace_RGBCMY::UpdateColorSpaceAndTransform

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 123 · prototype

```
void UDMXPixelMappingColorSpace_RGBCMY::UpdateColorSpaceAndTransform()
```

[Разбор связанной реализации](symbols-0873.md#sym-872831)

Комментарий исходника

```
Updates the ColorSpace and ColorSpaceTransform members
```

<a id="sym-872777"></a>

## UDMXPixelMappingColorSpace_RGBCMY::EncodeGammaCorrection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 126 · prototype

```
void UDMXPixelMappingColorSpace_RGBCMY::EncodeGammaCorrection(EDMXPixelMappingOutputColorSpace_RGBCMY InPixelMappingOutputColorSpaceEnum,FLinearColor & InOutColor)
```

[Разбор связанной реализации](symbols-0873.md#sym-872833)

Комментарий исходника

```
Applies gamma correction according to the color space to the Color.
```

<a id="sym-872778"></a>

## UDMXPixelMappingColorSpace_RGBCMY::EncodeGammaCorrection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 129 · prototype

```
void UDMXPixelMappingColorSpace_RGBCMY::EncodeGammaCorrection(float CustomGamma,FLinearColor & InOutColor)
```

[Разбор связанной реализации](symbols-0873.md#sym-872834)

Комментарий исходника

```
Applies a custom gamma correction to the Color. OutColor = Pow(InColor, CustomGamma)
```

<a id="sym-872779"></a>

## UDMXPixelMappingColorSpace_RGBCMY::EncodeRec2020

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 132 · prototype

```
float UDMXPixelMappingColorSpace_RGBCMY::EncodeRec2020(float InValue) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872835)

Комментарий исходника

```
Encodes Rec2020 in a linear color
```

<a id="sym-872780"></a>

## UDMXPixelMappingColorSpace_RGBCMY::ConvertToOutputColorSpaceEnum

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.h, строка 135 · prototype

```
UE::Color::EColorSpace UDMXPixelMappingColorSpace_RGBCMY::ConvertToOutputColorSpaceEnum(EDMXPixelMappingOutputColorSpace_RGBCMY InPixelMappingOutputColorSpaceEnum) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872832)

Комментарий исходника

```
Gets the EColorSpace enum given the current Output Color Space Enum
```

<a id="sym-872781"></a>

## UDMXPixelMappingColorSpace_XYZ::UDMXPixelMappingColorSpace_XYZ

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_XYZ.h, строка 22 · prototype

```
UDMXPixelMappingColorSpace_XYZ::UDMXPixelMappingColorSpace_XYZ()
```

[Разбор связанной реализации](symbols-0873.md#sym-872836)

Комментарий исходника

```
Constructor
```

<a id="sym-872782"></a>

## UDMXPixelMappingColorSpace_XYZ::SetRGBA

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_XYZ.h, строка 25 · prototype

```
void UDMXPixelMappingColorSpace_XYZ::SetRGBA(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0873.md#sym-872837)

Комментарий исходника

```
~ Begin DMXPixelMappingColorSpace interface
```

<a id="sym-872783"></a>

## UDMXPixelMappingColorSpace_XYZ::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_XYZ.h, строка 58 · prototype

```
void UDMXPixelMappingColorSpace_XYZ::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872838)

<a id="sym-872784"></a>

## UDMXPixelMappingColorSpace_xyY::UDMXPixelMappingColorSpace_xyY

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_xyY.h, строка 21 · prototype

```
UDMXPixelMappingColorSpace_xyY::UDMXPixelMappingColorSpace_xyY()
```

[Разбор связанной реализации](symbols-0873.md#sym-872839)

Комментарий исходника

```
Constructor
```

<a id="sym-872785"></a>

## UDMXPixelMappingColorSpace_xyY::SetRGBA

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_xyY.h, строка 24 · prototype

```
void UDMXPixelMappingColorSpace_xyY::SetRGBA(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0873.md#sym-872840)

Комментарий исходника

```
~ Begin DMXPixelMappingColorSpace interface
```

<a id="sym-872786"></a>

## UDMXPixelMappingColorSpace_xyY::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/ColorSpace/DMXPixelMappingColorSpace_xyY.h, строка 65 · prototype

```
void UDMXPixelMappingColorSpace_xyY::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0873.md#sym-872841)

<a id="sym-872787"></a>

## FDMXPixelMappingComponentGeometryCache::Initialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 24 · prototype

```
void FDMXPixelMappingComponentGeometryCache::Initialize(UDMXPixelMappingOutputComponent * InOwner,const FVector2D & InPosition,const FVector2D & InSize,double InRotation)
```

[Разбор связанной реализации](symbols-0873.md#sym-872868)

Комментарий исходника

```
Initializes the geometry cache
```

<a id="sym-872788"></a>

## FDMXPixelMappingComponentGeometryCache::SetPositionAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 27 · prototype

```
FVector2D FDMXPixelMappingComponentGeometryCache::SetPositionAbsolute(const FVector2D & NewPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872869)

Комментарий исходника

```
Sets the absoulte position, returns the translation between new and previous position.
```

<a id="sym-872789"></a>

## FDMXPixelMappingComponentGeometryCache::GetPositionAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 28 · function

```
const FVector2D & FDMXPixelMappingComponentGeometryCache::GetPositionAbsolute() const
```

Границы Ctags · строки 28–28

```
28 Возвращает Position
```

<a id="sym-872790"></a>

## FDMXPixelMappingComponentGeometryCache::SetPositionRotatedAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 31 · prototype

```
FVector2D FDMXPixelMappingComponentGeometryCache::SetPositionRotatedAbsolute(const FVector2D & NewPositionRotated)
```

[Разбор связанной реализации](symbols-0873.md#sym-872870)

Комментарий исходника

```
Sets the absoulte position, rotated. Returns the translation between new and previous position.
```

<a id="sym-872791"></a>

## FDMXPixelMappingComponentGeometryCache::GetPositionRotatedAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 32 · prototype

```
FVector2D FDMXPixelMappingComponentGeometryCache::GetPositionRotatedAbsolute() const
```

[Разбор связанной реализации](symbols-0873.md#sym-872871)

<a id="sym-872792"></a>

## FDMXPixelMappingComponentGeometryCache::SetSizeAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 39 · prototype

```
void FDMXPixelMappingComponentGeometryCache::SetSizeAbsolute(const FVector2D & InNewSize,FVector2D & OutDeltaSize,FVector2D & OutDeltaPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872872)

Комментарий исходника

```
Sets the absoulte size, outputs the delta size and delta position. 
Delta position occurs if the rectangle is rotated, as its pivot is in the center, not the top left edge.
To keep it in rotated position, the position needs be updated.
```

<a id="sym-872793"></a>

## FDMXPixelMappingComponentGeometryCache::SetSizeAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 42 · prototype

```
void FDMXPixelMappingComponentGeometryCache::SetSizeAbsolute(const FVector2D & InNewSize)
```

[Разбор связанной реализации](symbols-0873.md#sym-872873)

Комментарий исходника

```
Sets the absolute size without outputting deltas
```

<a id="sym-872794"></a>

## FDMXPixelMappingComponentGeometryCache::GetSizeAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 43 · function

```
const FVector2D & FDMXPixelMappingComponentGeometryCache::GetSizeAbsolute() const
```

Границы Ctags · строки 43–43

```
43 Возвращает Size
```

<a id="sym-872795"></a>

## FDMXPixelMappingComponentGeometryCache::SetRotationAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 46 · prototype

```
double FDMXPixelMappingComponentGeometryCache::SetRotationAbsolute(double NewRotation)
```

[Разбор связанной реализации](symbols-0873.md#sym-872874)

Комментарий исходника

```
Sets the absoulte rotation, returns the delta to the previous rotation.
```

<a id="sym-872796"></a>

## FDMXPixelMappingComponentGeometryCache::GetRotationAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 47 · function

```
double FDMXPixelMappingComponentGeometryCache::GetRotationAbsolute() const
```

AST · строки 47–47

```
47 Возвращает Rotation
```

<a id="sym-872797"></a>

## FDMXPixelMappingComponentGeometryCache::GetSinCos

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 50 · prototype

```
void FDMXPixelMappingComponentGeometryCache::GetSinCos(double & OutSin,double & OutCos) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872875)

Комментарий исходника

```
Returns rotation as sin cos
```

<a id="sym-872798"></a>

## FDMXPixelMappingComponentGeometryCache::GetEdgesAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 53 · prototype

```
void FDMXPixelMappingComponentGeometryCache::GetEdgesAbsolute(FVector2D & A,FVector2D & B,FVector2D & C,FVector2D & D) const
```

[Разбор связанной реализации](symbols-0873.md#sym-872876)

Комментарий исходника

```
Returns the edges of the rectangle, absolute, rotated, clockwise order
```

<a id="sym-872799"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonatePositionChangesToChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 56 · prototype

```
void FDMXPixelMappingComponentGeometryCache::PropagonatePositionChangesToChildren(const FVector2D & Translation)
```

[Разбор связанной реализации](symbols-0873.md#sym-872877)

Комментарий исходника

```
Propagonates position changes to children.
```

<a id="sym-872800"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonateSizeChangesToChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 59 · prototype

```
void FDMXPixelMappingComponentGeometryCache::PropagonateSizeChangesToChildren(const FVector2D & DeltaSize,const FVector2D & DeltaPosition)
```

[Разбор связанной реализации](symbols-0873.md#sym-872879)

Комментарий исходника

```
Propagonates size changes to children.
```

<a id="sym-872801"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonateRotationChangesToChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/Components/DMXPixelMappingComponentGeometryCache.h, строка 62 · prototype

```
void FDMXPixelMappingComponentGeometryCache::PropagonateRotationChangesToChildren(double DeltaRotation)
```

[Разбор связанной реализации](symbols-0873.md#sym-872881)

Комментарий исходника

```
Propagonates rotation changes to children.
```

<a id="sym-872802"></a>

## ADMXPixelMappingActor::ADMXPixelMappingActor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 22 · prototype

```
ADMXPixelMappingActor::ADMXPixelMappingActor()
```

[Разбор связанной реализации](symbols-0874.md#sym-873093)

Комментарий исходника

```
Constructor
```

<a id="sym-872803"></a>

## ADMXPixelMappingActor::SetPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 25 · prototype

```
void ADMXPixelMappingActor::SetPixelMapping(UDMXPixelMapping * InPixelMapping)
```

[Разбор связанной реализации](symbols-0874.md#sym-873094)

Комментарий исходника

```
Sets the Pixel Mapping used in this actor
```

<a id="sym-872804"></a>

## ADMXPixelMappingActor::StartSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 29 · prototype

```
void ADMXPixelMappingActor::StartSendingDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873095)

Комментарий исходника

```
Starts sending DMX
```

<a id="sym-872805"></a>

## ADMXPixelMappingActor::StopSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 33 · prototype

```
void ADMXPixelMappingActor::StopSendingDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873096)

Комментарий исходника

```
Stop sending DMX.
```

<a id="sym-872806"></a>

## ADMXPixelMappingActor::PauseSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 37 · prototype

```
void ADMXPixelMappingActor::PauseSendingDMX()
```

[Разбор связанной реализации](symbols-0874.md#sym-873097)

Комментарий исходника

```
Pause sending DMX
```

<a id="sym-872807"></a>

## ADMXPixelMappingActor::IsSendingDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 41 · prototype

```
bool ADMXPixelMappingActor::IsSendingDMX() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873098)

Комментарий исходника

```
Returns true if the asset is playing DMX
```

<a id="sym-872808"></a>

## ADMXPixelMappingActor::SetStopMode

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 45 · prototype

```
void ADMXPixelMappingActor::SetStopMode(EDMXPixelMappingResetDMXMode ResetMode)
```

[Разбор связанной реализации](symbols-0874.md#sym-873099)

Комментарий исходника

```
Sets how the pixel mapping asset resets the channels it sends to when Stop Sending DMX is called
```

<a id="sym-872809"></a>

## ADMXPixelMappingActor::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 49 · prototype

```
void ADMXPixelMappingActor::PostLoad()
```

[Разбор связанной реализации](symbols-0874.md#sym-873100)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-872810"></a>

## ADMXPixelMappingActor::BeginPlay

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 50 · prototype

```
void ADMXPixelMappingActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0874.md#sym-873101)

<a id="sym-872811"></a>

## ADMXPixelMappingActor::EndPlay

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 51 · prototype

```
void ADMXPixelMappingActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0874.md#sym-873102)

<a id="sym-872812"></a>

## ADMXPixelMappingActor::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 53 · prototype

```
void ADMXPixelMappingActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0874.md#sym-873103)

<a id="sym-872813"></a>

## ADMXPixelMappingActor::ApplySendDMXInEditorState

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingActor.h, строка 60 · prototype

```
void ADMXPixelMappingActor::ApplySendDMXInEditorState()
```

[Разбор связанной реализации](symbols-0874.md#sym-873104)

Комментарий исходника

```
Applies the play in editor state. Enables send when auto activate is on, send DMX in editor is enabled and not currently playing
```

<a id="sym-872814"></a>

## FDMXPixelMappingMainStreamObjectVersion::FDMXPixelMappingMainStreamObjectVersion

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Internal/DMXPixelMappingMainStreamObjectVersion.h, строка 46 · function

```
FDMXPixelMappingMainStreamObjectVersion::FDMXPixelMappingMainStreamObjectVersion()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-872815"></a>

## UDMXPixelMappingSubsystem::GetDMXPixelMappingSubsystem_Pure

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Blueprint/DMXPixelMappingSubsystem.cpp, строка 15 · function

```
UDMXPixelMappingSubsystem * UDMXPixelMappingSubsystem::GetDMXPixelMappingSubsystem_Pure()
```

AST · строки 15–18

```
17 Возвращает GEngine->GetEngineSubsystem<UDMXPixelMappingSubsystem>()
```

<a id="sym-872816"></a>

## UDMXPixelMappingSubsystem::GetDMXPixelMappingSubsystem_Callable

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Blueprint/DMXPixelMappingSubsystem.cpp, строка 20 · function

```
UDMXPixelMappingSubsystem * UDMXPixelMappingSubsystem::GetDMXPixelMappingSubsystem_Callable()
```

Возвращает результат GetDMXPixelMappingSubsystem_Pure без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetDMXPixelMappingSubsystem_Pure()
```

<a id="sym-872817"></a>

## UDMXPixelMappingSubsystem::GetDMXPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Blueprint/DMXPixelMappingSubsystem.cpp, строка 25 · function

```
UDMXPixelMapping * UDMXPixelMappingSubsystem::GetDMXPixelMapping(UDMXPixelMapping * InPixelMapping)
```

AST · строки 25–28

```
27 Возвращает InPixelMapping
```

<a id="sym-872818"></a>

## UDMXPixelMappingSubsystem::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Blueprint/DMXPixelMappingSubsystem.cpp, строка 30 · function

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingSubsystem::GetRendererComponent(UDMXPixelMapping * InDMXPixelMapping,const FName & InComponentName)
```

AST · строки 30–39

```
32 Объявляет — UDMXPixelMappingRootComponent* RootComponent = InDMXPixelMapping ? InDMXPixelMapping->GetRootComponent() : nullptr;
33 Если (RootComponent)
36   Возвращает RootComponent->FindRendererComponentByName(InComponentName)
38 Возвращает nullptr
```

<a id="sym-872819"></a>

## UDMXPixelMappingSubsystem::GetOutputDMXComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Blueprint/DMXPixelMappingSubsystem.cpp, строка 41 · function

```
UDMXPixelMappingOutputDMXComponent * UDMXPixelMappingSubsystem::GetOutputDMXComponent(UDMXPixelMapping * InDMXPixelMapping,const FName & InComponentName)
```

AST · строки 41–48

```
43 Если (InDMXPixelMapping != nullptr)
45   Возвращает InDMXPixelMapping->FindComponentOfClass<UDMXPixelMappingOutputDMXComponent>(InComponentName)
47 Возвращает nullptr
```

<a id="sym-872820"></a>

## UDMXPixelMappingSubsystem::GetFixtureGroupComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Blueprint/DMXPixelMappingSubsystem.cpp, строка 50 · function

```
UDMXPixelMappingFixtureGroupComponent * UDMXPixelMappingSubsystem::GetFixtureGroupComponent(UDMXPixelMapping * InDMXPixelMapping,const FName & InComponentName)
```

AST · строки 50–57

```
52 Если (InDMXPixelMapping != nullptr)
54   Возвращает InDMXPixelMapping->FindComponentOfClass<UDMXPixelMappingFixtureGroupComponent>(InComponentName)
56 Возвращает nullptr
```

<a id="sym-872821"></a>

## UDMXPixelMappingSubsystem::GetMatrixComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Blueprint/DMXPixelMappingSubsystem.cpp, строка 59 · function

```
UDMXPixelMappingMatrixComponent * UDMXPixelMappingSubsystem::GetMatrixComponent(UDMXPixelMapping * InDMXPixelMapping,const FName & InComponentName)
```

AST · строки 59–66

```
61 Если (InDMXPixelMapping != nullptr)
63   Возвращает InDMXPixelMapping->FindComponentOfClass<UDMXPixelMappingMatrixComponent>(InComponentName)
65 Возвращает nullptr
```

<a id="sym-872822"></a>

## UDMXPixelMappingColorSpace::ResetToBlack

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace.cpp, строка 10 · function

```
void UDMXPixelMappingColorSpace::ResetToBlack()
```

AST · строки 10–16

```
12 Перебор — for (TTuple<FDMXAttributeName, float>& AttributeNameToValuePair : AttributeNameToValueMap)
14   Записывает в AttributeNameToValuePair.Value значение 0.f
```

<a id="sym-872823"></a>

## UDMXPixelMappingColorSpace::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace.cpp, строка 19 · function

```
void UDMXPixelMappingColorSpace::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–24

```
21 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
23 Вызывает OnPostEditChangeProperty.Broadcast(PropertyChangedEvent)
```

<a id="sym-872824"></a>

## UDMXPixelMappingColorSpace::SetAttributeValue

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace.cpp, строка 27 · function

```
void UDMXPixelMappingColorSpace::SetAttributeValue(const FDMXAttributeName & AttributeName,float Value)
```

AST · строки 27–30

```
29 Записывает в AttributeNameToValueMap.FindOrAdd(AttributeName) значение Value
```

<a id="sym-872825"></a>

## UDMXPixelMappingColorSpace::ClearCachedAttributeValues

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace.cpp, строка 32 · function

```
void UDMXPixelMappingColorSpace::ClearCachedAttributeValues()
```

Передаёт управление AttributeNameToValueMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает AttributeNameToValueMap.Reset()
```

<a id="sym-872826"></a>

## UDMXPixelMappingColorSpace_RGBCMY::UDMXPixelMappingColorSpace_RGBCMY

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 8 · function

```
UDMXPixelMappingColorSpace_RGBCMY::UDMXPixelMappingColorSpace_RGBCMY()
```

AST · строки 8–13

```
9 Инициализирует — : RedAttribute("Red") , GreenAttribute("Green") , BlueAttribute("Blue") , LuminanceAttribute("Dimmer")
13 Пустое тело функции.
```

<a id="sym-872827"></a>

## UDMXPixelMappingColorSpace_RGBCMY::SetRGBA

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 15 · function

```
void UDMXPixelMappingColorSpace_RGBCMY::SetRGBA(const FLinearColor & InColor)
```

AST · строки 15–73

```
17 Объявляет — using namespace UE::Color;
19 Если (bUseWorkingColorSpaceForInput && !InputColorSpace.Equals(UE::Color::FColorSpace::GetWorking()))
22   Вызывает UpdateColorSpaceAndTransform()
25 Объявляет — FLinearColor CalibratedColor = ColorSpaceTransform->Apply(InColor);
28 Если (OutputGamma == EDMXPixelMappingGamma_RGBCMY::AsOutputColorSpace)
30   Объявляет — const EColorSpace SelectedOutputColorSpace = ConvertToOutputColorSpaceEnum(PixelMappingOutputColorSpace);
31   Вызывает EncodeGammaCorrection(PixelMappingOutputColorSpace, CalibratedColor)
33 Иначе
33   Если (OutputGamma == EDMXPixelMappingGamma_RGBCMY::Custom)
35     Вызывает EncodeGammaCorrection(CustomGamma, CalibratedColor)
39 Если (RedAttribute.IsValid())
41   Объявляет — const float Value = bSendCyan ? FMath::Abs(CalibratedColor.R - 1.f) : CalibratedColor.R;
42   Вызывает SetAttributeValue(RedAttribute, Value)
45 Если (GreenAttribute.IsValid())
47   Объявляет — const float Value = bSendMagenta ? FMath::Abs(CalibratedColor.G - 1.f) : CalibratedColor.G;
48   Вызывает SetAttributeValue(GreenAttribute, Value)
51 Если (BlueAttribute.IsValid())
53   Объявляет — const float Value = bSendYellow ? FMath::Abs(CalibratedColor.B - 1.f) : CalibratedColor.B;
54   Вызывает SetAttributeValue(BlueAttribute, Value)
57 Если (LuminanceAttribute.IsValid())
59   Если (LuminanceType == EDMXPixelMappingLuminanceType_RGBCMY::FromColor)
61     Объявляет — const float LuminanceFromColor = OutputColorSpace.GetLuminance(CalibratedColor);
62     Вызывает SetAttributeValue(LuminanceAttribute, FMath::Clamp(LuminanceFromColor, MinLuminance, MaxLuminance))
64   Иначе
64     Если (LuminanceType == EDMXPixelMappingLuminanceType_RGBCMY::Constant)
66       Вызывает SetAttributeValue(LuminanceAttribute, FMath::Clamp(Luminance, MinLuminance, MaxLuminance))
68     Иначе
68       Если (LuminanceType == EDMXPixelMappingLuminanceType_RGBCMY::FromAlpha)
70         Вызывает SetAttributeValue(LuminanceAttribute, FMath::Clamp(InColor.A, MinLuminance, MaxLuminance))
```

<a id="sym-872828"></a>

## UDMXPixelMappingColorSpace_RGBCMY::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 75 · function

```
void UDMXPixelMappingColorSpace_RGBCMY::Serialize(FArchive & Ar)
```

AST · строки 75–91

```
77 Вызывает Super::Serialize(Ar)
79 Вызывает Ar.UsingCustomVersion(FDMXPixelMappingMainStreamObjectVersion::GUID)
81 Ветка препроцессора — #if WITH_EDITOR
82   Если (Ar.IsLoading())
85     Если (Ar.CustomVer(FDMXPixelMappingMainStreamObjectVersion::GUID) < FDMXPixelMappingMainStreamObjectVersion::DMXOutputAppliesGammaCorrection)
87       Записывает в OutputGamma значение EDMXPixelMappingGamma_RGBCMY::Linear
```

<a id="sym-872829"></a>

## UDMXPixelMappingColorSpace_RGBCMY::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 93 · function

```
void UDMXPixelMappingColorSpace_RGBCMY::PostLoad()
```

AST · строки 93–98

```
95 Вызывает Super::PostLoad()
97 Вызывает UpdateColorSpaceAndTransform()
```

<a id="sym-872830"></a>

## UDMXPixelMappingColorSpace_RGBCMY::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 101 · function

```
void UDMXPixelMappingColorSpace_RGBCMY::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 101–134

```
103 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
105 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
107 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXAttributeName, Name) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, LuminanceType) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, LuminanceAttribute))
111   Вызывает ClearCachedAttributeValues()
113 Иначе
113   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, PixelMappingOutputColorSpace) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace, bUseWorkingColorSpaceForInput))
116     Вызывает UpdateColorSpaceAndTransform()
118   Иначе
118     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, MinLuminance))
120       Если (MaxLuminance < MinLuminance)
122         Вызывает Modify()
123         Записывает в MaxLuminance значение MinLuminance
126     Иначе
126       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_RGBCMY, MaxLuminance))
128         Если (MinLuminance > MaxLuminance)
130           Вызывает Modify()
131           Записывает в MinLuminance значение MaxLuminance
```

<a id="sym-872831"></a>

## UDMXPixelMappingColorSpace_RGBCMY::UpdateColorSpaceAndTransform

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 137 · function

```
void UDMXPixelMappingColorSpace_RGBCMY::UpdateColorSpaceAndTransform()
```

AST · строки 137–147

```
139 Объявляет — using namespace UE::Color;
141 Записывает в InputColorSpace значение bUseWorkingColorSpaceForInput ? FColorSpace::GetWorking() : FColorSpace(EColorSpace::sRGB)
143 Объявляет — const EColorSpace SelectedOutputColorSpace = ConvertToOutputColorSpaceEnum(PixelMappingOutputColorSpace);
144 Записывает в OutputColorSpace значение FColorSpace(SelectedOutputColorSpace)
146 Записывает в ColorSpaceTransform значение MakeUnique<FColorSpaceTransform>(InputColorSpace, OutputColorSpace)
```

<a id="sym-872832"></a>

## UDMXPixelMappingColorSpace_RGBCMY::ConvertToOutputColorSpaceEnum

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 149 · function

```
UE::Color::EColorSpace UDMXPixelMappingColorSpace_RGBCMY::ConvertToOutputColorSpaceEnum(EDMXPixelMappingOutputColorSpace_RGBCMY InPixelMappingOutputColorSpaceEnum) const
```

AST · строки 149–174

```
151 Объявляет — using namespace UE::Color;
152 Если (InPixelMappingOutputColorSpaceEnum == EDMXPixelMappingOutputColorSpace_RGBCMY::sRGB)
154   Возвращает EColorSpace::sRGB
156 Иначе
156   Если (InPixelMappingOutputColorSpaceEnum == EDMXPixelMappingOutputColorSpace_RGBCMY::Plasa)
158     Возвращает EColorSpace::PLASA_E1_54
160   Иначе
160     Если (InPixelMappingOutputColorSpaceEnum == EDMXPixelMappingOutputColorSpace_RGBCMY::Rec2020)
162       Возвращает EColorSpace::Rec2020
164     Иначе
164       Если (InPixelMappingOutputColorSpaceEnum == EDMXPixelMappingOutputColorSpace_RGBCMY::P3DCI)
166         Возвращает EColorSpace::P3DCI
168       Иначе
168         Если (InPixelMappingOutputColorSpaceEnum == EDMXPixelMappingOutputColorSpace_RGBCMY::P3D65)
170           Возвращает EColorSpace::P3D65
173 Возвращает EColorSpace::None
```

<a id="sym-872833"></a>

## UDMXPixelMappingColorSpace_RGBCMY::EncodeGammaCorrection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 176 · function

```
void UDMXPixelMappingColorSpace_RGBCMY::EncodeGammaCorrection(EDMXPixelMappingOutputColorSpace_RGBCMY InPixelMappingOutputColorSpaceEnum,FLinearColor & InOutColor)
```

AST · строки 176–210

```
178 Объявляет — using namespace UE::Color;
180 Выбор ветви — switch (InPixelMappingOutputColorSpaceEnum)
182   Ветка EDMXPixelMappingOutputColorSpace_RGBCMY::P3D65
185   Ветка EDMXPixelMappingOutputColorSpace_RGBCMY::sRGB
186     Записывает в InOutColor.R значение EncodeSRGB(InOutColor.R)
187     Записывает в InOutColor.G значение EncodeSRGB(InOutColor.G)
188     Записывает в InOutColor.B значение EncodeSRGB(InOutColor.B)
189     Выходит из ближайшего цикла или switch — break;
191   Ветка EDMXPixelMappingOutputColorSpace_RGBCMY::Rec2020
192     Записывает в InOutColor.R значение EncodeRec2020(InOutColor.R)
193     Записывает в InOutColor.G значение EncodeRec2020(InOutColor.G)
194     Записывает в InOutColor.B значение EncodeRec2020(InOutColor.B)
195     Выходит из ближайшего цикла или switch — break;
197   Ветка EDMXPixelMappingOutputColorSpace_RGBCMY::P3DCI
198     Записывает в InOutColor.R значение EncodeGamma26(InOutColor.R)
199     Записывает в InOutColor.G значение EncodeGamma26(InOutColor.G)
200     Записывает в InOutColor.B значение EncodeGamma26(InOutColor.B)
201     Выходит из ближайшего цикла или switch — break;
203   Ветка EDMXPixelMappingOutputColorSpace_RGBCMY::Plasa
205     Выходит из ближайшего цикла или switch — break;
207   Ветка default
208     Вызывает ensureMsgf(0, TEXT("Missing transfer function for color space. Cannot apply gamma correction."))
```

<a id="sym-872834"></a>

## UDMXPixelMappingColorSpace_RGBCMY::EncodeGammaCorrection

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 212 · function

```
void UDMXPixelMappingColorSpace_RGBCMY::EncodeGammaCorrection(float InCustomGamma,FLinearColor & InOutColor)
```

AST · строки 212–217

```
214 Записывает в InOutColor.R значение FMath::Pow(InOutColor.R, 1.f / InCustomGamma)
215 Записывает в InOutColor.G значение FMath::Pow(InOutColor.G, 1.f / InCustomGamma)
216 Записывает в InOutColor.B значение FMath::Pow(InOutColor.B, 1.f / InCustomGamma)
```

<a id="sym-872835"></a>

## UDMXPixelMappingColorSpace_RGBCMY::EncodeRec2020

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_RGBCMY.cpp, строка 219 · function

```
float UDMXPixelMappingColorSpace_RGBCMY::EncodeRec2020(float InValue) const
```

AST · строки 219–235

```
222 Объявляет — const float ClampedValue = FMath::Clamp(InValue, 0.f, 1.f);
224 Объявляет — constexpr float Beta = 0.018053968510807f;
225 Объявляет — constexpr float Alpha = 1 + 5.5f * Beta;
227 Если (ClampedValue < Beta)
229   Возвращает 4.5f * ClampedValue
231 Иначе
233   Возвращает Alpha * FMath::Pow(ClampedValue, 0.45f) - (Alpha - 1.f)
```

<a id="sym-872836"></a>

## UDMXPixelMappingColorSpace_XYZ::UDMXPixelMappingColorSpace_XYZ

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_XYZ.cpp, строка 6 · function

```
UDMXPixelMappingColorSpace_XYZ::UDMXPixelMappingColorSpace_XYZ()
```

AST · строки 6–10

```
7 Инициализирует — : XAttribute("X") , ZAttribute("Z") , LuminanceAttribute("Dimmer")
10 Пустое тело функции.
```

<a id="sym-872837"></a>

## UDMXPixelMappingColorSpace_XYZ::SetRGBA

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_XYZ.cpp, строка 12 · function

```
void UDMXPixelMappingColorSpace_XYZ::SetRGBA(const FLinearColor & InColor)
```

AST · строки 12–47

```
14 Объявляет — const UE::Color::FColorSpace& InputColorSpace = bUseWorkingColorSpaceForInput ? UE::Color::FColorSpace::GetWorking() : SRGBColorSpace;
19 Объявляет — const FMatrix44d Matrix = InputColorSpace.GetRgbToXYZ();
20 Объявляет — FVector4 XYZW = Matrix.TransformVector(FVector(InColor));
23 Если (!FMath::IsNearlyEqual(CustomGamma, 1.f))
25   Объявляет — FVector3d xyY = UE::Color::XYZToxyY(XYZW);
26   Записывает в xyY.Z значение FMath::Pow(xyY.Z, 1.f / CustomGamma)
28   Записывает в XYZW значение UE::Color::xyYToXYZ(xyY)
32 Если (XAttribute.IsValid())
34   Вызывает SetAttributeValue(XAttribute, XYZW.X)
37 Если (LuminanceAttribute.IsValid())
39   Объявляет — const float Luminance = FMath::Clamp(XYZW.Y, MinLuminance, MaxLuminance);
40   Вызывает SetAttributeValue(LuminanceAttribute, Luminance)
43 Если (ZAttribute.IsValid())
45   Вызывает SetAttributeValue(ZAttribute, XYZW.Z)
```

<a id="sym-872838"></a>

## UDMXPixelMappingColorSpace_XYZ::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_XYZ.cpp, строка 50 · function

```
void UDMXPixelMappingColorSpace_XYZ::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 50–78

```
52 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
54 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
56 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_XYZ, XAttribute) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_XYZ, LuminanceAttribute) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_XYZ, ZAttribute))
60   Вызывает ClearCachedAttributeValues()
62 Иначе
62   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_XYZ, MinLuminance))
64     Если (MaxLuminance < MinLuminance)
66       Вызывает Modify()
67       Записывает в MaxLuminance значение MinLuminance
70   Иначе
70     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_XYZ, MaxLuminance))
72       Если (MinLuminance > MaxLuminance)
74         Вызывает Modify()
75         Записывает в MinLuminance значение MaxLuminance
```

<a id="sym-872839"></a>

## UDMXPixelMappingColorSpace_xyY::UDMXPixelMappingColorSpace_xyY

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_xyY.cpp, строка 6 · function

```
UDMXPixelMappingColorSpace_xyY::UDMXPixelMappingColorSpace_xyY()
```

AST · строки 6–11

```
7 Инициализирует — : XAttribute("CIE_X") , YAttribute("CIE_Y") , LuminanceAttribute("Dimmer") , SRGBColorSpace(UE::Color::EColorSpace::sRGB)
11 Пустое тело функции.
```

<a id="sym-872840"></a>

## UDMXPixelMappingColorSpace_xyY::SetRGBA

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_xyY.cpp, строка 13 · function

```
void UDMXPixelMappingColorSpace_xyY::SetRGBA(const FLinearColor & InColor)
```

AST · строки 13–53

```
15 Объявляет — const UE::Color::FColorSpace& InputColorSpace = bUseWorkingColorSpaceForInput ? UE::Color::FColorSpace::GetWorking() : SRGBColorSpace;
20 Объявляет — const FMatrix44d& Matrix = InputColorSpace.GetRgbToXYZ();
21 Объявляет — const FVector4 XYZW = Matrix.TransformVector(FVector(InColor));
22 Объявляет — FVector3d xyY = UE::Color::XYZToxyY(XYZW);
25 Если (!FMath::IsNearlyEqual(CustomGamma, 1.f))
27   Записывает в xyY.Z значение FMath::Pow(xyY.Z, 1.f / CustomGamma)
31 Если (!ensureMsgf(ColorSpaceRange != 0.0, TEXT("Coversion in PixelMapping Color Space xyY failed. Color space range is 0.")))
33   Завершает вызов без значения
36 Если (XAttribute.IsValid())
38   Объявляет — const double x = xyY[0] / ColorSpaceRange;
39   Вызывает SetAttributeValue(XAttribute, x)
42 Если (YAttribute.IsValid())
44   Объявляет — const double y = xyY[1] / ColorSpaceRange;
45   Вызывает SetAttributeValue(YAttribute, y)
48 Если (LuminanceAttribute.IsValid())
50   Объявляет — const double Luminance = FMath::Clamp(xyY[2], MinLuminance, MaxLuminance);
51   Вызывает SetAttributeValue(LuminanceAttribute, Luminance)
```

<a id="sym-872841"></a>

## UDMXPixelMappingColorSpace_xyY::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/ColorSpace/DMXPixelMappingColorSpace_xyY.cpp, строка 56 · function

```
void UDMXPixelMappingColorSpace_xyY::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 56–84

```
58 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
60 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
62 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_xyY, XAttribute) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_xyY, YAttribute) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_xyY, LuminanceAttribute))
66   Вызывает ClearCachedAttributeValues()
68 Иначе
68   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_xyY, MinLuminance))
70     Если (MaxLuminance < MinLuminance)
72       Вызывает Modify()
73       Записывает в MaxLuminance значение MinLuminance
76   Иначе
76     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingColorSpace_xyY, MaxLuminance))
78       Если (MinLuminance > MaxLuminance)
80         Вызывает Modify()
81         Записывает в MinLuminance значение MaxLuminance
```

<a id="sym-872842"></a>

## UDMXPixelMappingBaseComponent::UDMXPixelMappingBaseComponent::GetOnComponentAdded

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 16 · function

```
UDMXPixelMappingBaseComponent::FDMXPixelMappingOnComponentAdded & UDMXPixelMappingBaseComponent::UDMXPixelMappingBaseComponent::GetOnComponentAdded()
```

Границы Ctags · строки 16–19

```
18 Возвращает OnComponentAdded
```

<a id="sym-872843"></a>

## UDMXPixelMappingBaseComponent::GetOnComponentRemoved

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 21 · function

```
UDMXPixelMappingBaseComponent::FDMXPixelMappingOnComponentRemoved & UDMXPixelMappingBaseComponent::GetOnComponentRemoved()
```

Границы Ctags · строки 21–24

```
23 Возвращает OnComponentRemoved
```

<a id="sym-872844"></a>

## UDMXPixelMappingBaseComponent::GetOnComponentRenamed

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 26 · function

```
UDMXPixelMappingBaseComponent::FDMXPixelMappingOnComponentRenamed & UDMXPixelMappingBaseComponent::GetOnComponentRenamed()
```

Границы Ctags · строки 26–29

```
28 Возвращает OnComponentRenamed
```

<a id="sym-872845"></a>

## UDMXPixelMappingBaseComponent::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 31 · function

```
void UDMXPixelMappingBaseComponent::Serialize(FArchive & Ar)
```

AST · строки 31–46

```
33 Вызывает Super::Serialize(Ar)
35 Вызывает Ar.UsingCustomVersion(FDMXPixelMappingMainStreamObjectVersion::GUID)
36 Если (Ar.IsLoading())
38   Если (Ar.CustomVer(FDMXPixelMappingMainStreamObjectVersion::GUID) < FDMXPixelMappingMainStreamObjectVersion::UseWeakPtrForPixelMappingComponentParent)
41     Записывает в WeakParent значение Parent_DEPRECATED
43     Записывает в Parent_DEPRECATED значение nullptr
```

<a id="sym-872846"></a>

## UDMXPixelMappingBaseComponent::PostRename

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 48 · function

```
void UDMXPixelMappingBaseComponent::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 48–53

```
50 Вызывает Super::PostRename(OldOuter, OldName)
52 Вызывает OnComponentRenamed.Broadcast(this)
```

<a id="sym-872847"></a>

## UDMXPixelMappingBaseComponent::PostEditUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 56 · function

```
void UDMXPixelMappingBaseComponent::PostEditUndo()
```

AST · строки 56–71

```
58 Вызывает Super::PostEditUndo()
60 Если (HasValidParent())
62   Если (GetParent()->Children.Contains(this))
64     Вызывает GetParent()->AddChild(this)
66   Иначе
68     Вызывает GetParent()->RemoveChild(this)
```

<a id="sym-872848"></a>

## UDMXPixelMappingBaseComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 74 · function

```
const FName & UDMXPixelMappingBaseComponent::GetNamePrefix()
```

Границы Ctags · строки 74–80

```
76 Вызывает ensureMsgf(false, TEXT("You must implement GetNamePrefix() in your child class"))
78 Объявляет — static FName NamePrefix = TEXT("");
79 Возвращает NamePrefix
```

<a id="sym-872849"></a>

## UDMXPixelMappingBaseComponent::GetChildrenCount

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 82 · function

```
int32 UDMXPixelMappingBaseComponent::GetChildrenCount() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Children.Num()
```

<a id="sym-872850"></a>

## UDMXPixelMappingBaseComponent::ForEachChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 87 · function

```
void UDMXPixelMappingBaseComponent::ForEachChild(TComponentPredicate Predicate,bool bIsRecursive)
```

AST · строки 87–101

```
89 Цикл — for (int32 ChildIdx = 0; ChildIdx < GetChildrenCount(); ChildIdx++)
91   Если (UDMXPixelMappingBaseComponent* ChildComponent = GetChildAt(ChildIdx))
93     Вызывает Predicate(ChildComponent)
95     Если (bIsRecursive)
97       Вызывает ForComponentAndChildren(ChildComponent, Predicate)
```

<a id="sym-872851"></a>

## UDMXPixelMappingBaseComponent::GetPixelMapping

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 103 · function

```
UDMXPixelMapping * UDMXPixelMappingBaseComponent::GetPixelMapping() const
```

AST · строки 103–111

```
105 Если (const UDMXPixelMappingRootComponent* RootComponent = GetRootComponent())
107   Возвращает Cast<UDMXPixelMapping>(RootComponent->GetOuter())
110 Возвращает nullptr
```

<a id="sym-872852"></a>

## UDMXPixelMappingBaseComponent::GetRootComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 113 · function

```
const UDMXPixelMappingRootComponent * UDMXPixelMappingBaseComponent::GetRootComponent() const
```

AST · строки 113–138

```
115 Если (HasAnyFlags(RF_ClassDefaultObject))
117   Возвращает nullptr
121 Если (const UDMXPixelMappingRootComponent* ThisRootComponent = Cast<UDMXPixelMappingRootComponent>(this))
123   Возвращает ThisRootComponent
126 Иначе
128   Цикл — for (UDMXPixelMappingBaseComponent* Parent = GetParent(); Parent; Parent = Parent->GetParent())
130     Если (const UDMXPixelMappingRootComponent* Root = Cast<UDMXPixelMappingRootComponent>(Parent))
132       Возвращает Root
137 Возвращает nullptr
```

<a id="sym-872853"></a>

## UDMXPixelMappingBaseComponent::GetRootComponentChecked

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 140 · function

```
const UDMXPixelMappingRootComponent * UDMXPixelMappingBaseComponent::GetRootComponentChecked() const
```

AST · строки 140–145

```
142 Объявляет — const UDMXPixelMappingRootComponent* RootComponent = GetRootComponent();
143 Вызывает check(RootComponent)
144 Возвращает RootComponent
```

<a id="sym-872854"></a>

## UDMXPixelMappingBaseComponent::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 147 · function

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingBaseComponent::GetRendererComponent()
```

AST · строки 147–156

```
149 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = Cast<UDMXPixelMappingRendererComponent>(this);
150 Если (RendererComponent == nullptr)
152   Записывает в RendererComponent значение GetFirstParentByClass<UDMXPixelMappingRendererComponent>(this)
155 Возвращает RendererComponent
```

<a id="sym-872855"></a>

## UDMXPixelMappingBaseComponent::ForComponentAndChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 158 · function

```
void UDMXPixelMappingBaseComponent::ForComponentAndChildren(UDMXPixelMappingBaseComponent * Component,TComponentPredicate Predicate)
```

AST · строки 158–172

```
160 Если (Component != nullptr)
162   Цикл — for (int32 ChildIdx = 0; ChildIdx < Component->GetChildrenCount(); ChildIdx++)
164     Если (UDMXPixelMappingBaseComponent* ChildComponent = Component->GetChildAt(ChildIdx))
166       Вызывает Predicate(ChildComponent)
168       Вызывает ForComponentAndChildren(ChildComponent, Predicate)
```

<a id="sym-872856"></a>

## UDMXPixelMappingBaseComponent::GetChildAt

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 174 · function

```
UDMXPixelMappingBaseComponent * UDMXPixelMappingBaseComponent::GetChildAt(int32 InIndex) const
```

AST · строки 174–182

```
176 Если (Children.IsValidIndex(InIndex))
178   Возвращает Children[InIndex]
181 Возвращает nullptr
```

<a id="sym-872857"></a>

## UDMXPixelMappingBaseComponent::AddChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 184 · function

```
void UDMXPixelMappingBaseComponent::AddChild(UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 184–201

```
186 Ветка препроцессора — #if WITH_EDITOR
187   Вызывает ensureMsgf(InComponent, TEXT("Trying to add nullptr to %s"), *GetUserName())
190 Если (InComponent)
192   Записывает в InComponent->WeakParent значение this
195   Вызывает Children.AddUnique(InComponent)
196   Вызывает InComponent->NotifyAddedToParent()
199   Вызывает OnComponentAdded.Broadcast(GetPixelMapping(), InComponent)
```

<a id="sym-872858"></a>

## UDMXPixelMappingBaseComponent::RemoveChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 203 · function

```
void UDMXPixelMappingBaseComponent::RemoveChild(UDMXPixelMappingBaseComponent * ChildComponent)
```

AST · строки 203–218

```
205 Если (ChildComponent)
207   Вызывает ChildComponent->ResetDMX(EDMXPixelMappingResetDMXMode::SendDefaultValues)
209   Вызывает Children.Remove(ChildComponent)
210   Вызывает ChildComponent->NotifyRemovedFromParent()
212   Вызывает ChildComponent->SetFlags(RF_Transactional)
214   Вызывает OnComponentRemoved.Broadcast(GetPixelMapping(), ChildComponent)
217 Вызывает ensure(ChildComponent && !Children.Contains(ChildComponent) && ChildComponent->Children.Num() == 0 && !ChildComponent->Parent_DEPRECATED)
```

<a id="sym-872859"></a>

## UDMXPixelMappingBaseComponent::ClearChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 220 · function

```
void UDMXPixelMappingBaseComponent::ClearChildren()
```

AST · строки 220–226

```
222 Перебор — for (UDMXPixelMappingBaseComponent* Component : TArray<UDMXPixelMappingBaseComponent*>(Children))
224   Вызывает RemoveChild(Component)
```

<a id="sym-872860"></a>

## UDMXPixelMappingBaseComponent::GetUserFriendlyName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 228 · function

```
FString UDMXPixelMappingBaseComponent::GetUserFriendlyName() const
```

Возвращает результат GetUserName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает GetUserName()
```

<a id="sym-872861"></a>

## UDMXPixelMappingBaseComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 233 · function

```
FString UDMXPixelMappingBaseComponent::GetUserName() const
```

AST · строки 233–236

```
235 Возвращает UserName.IsEmpty() ? GetName() : UserName
```

<a id="sym-872862"></a>

## UDMXPixelMappingBaseComponent::SetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 238 · function

```
void UDMXPixelMappingBaseComponent::SetUserName(const FString & NewName)
```

Выполняет присваивание UserName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в UserName значение NewName
```

<a id="sym-872863"></a>

## UDMXPixelMappingBaseComponent::GetChildComponentsRecursively

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 243 · function

```
void UDMXPixelMappingBaseComponent::GetChildComponentsRecursively(TArray<UDMXPixelMappingBaseComponent * > & Components)
```

AST · строки 243–248

```
245 Вызывает ForComponentAndChildren(this, [&Components](UDMXPixelMappingBaseComponent* InComponent) { Components.Add(InComponent); })
```

<a id="sym-872864"></a>

## UDMXPixelMappingBaseComponent::GetChildComponentsRecursively::__anon78f203100102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 245 · function

```
UDMXPixelMappingBaseComponent::GetChildComponentsRecursively::__anon78f203100102(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 245–247

```
245 Захват лямбды — [&Components]
246 Вызывает Components.Add(InComponent)
```

<a id="sym-872865"></a>

## UDMXPixelMappingBaseComponent::NotifyAddedToParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 250 · function

```
void UDMXPixelMappingBaseComponent::NotifyAddedToParent()
```

AST · строки 250–253

```
251 Пустое тело функции.
```

<a id="sym-872866"></a>

## UDMXPixelMappingBaseComponent::NotifyRemovedFromParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingBaseComponent.cpp, строка 255 · function

```
void UDMXPixelMappingBaseComponent::NotifyRemovedFromParent()
```

AST · строки 255–263

```
257 Перебор — for (UDMXPixelMappingBaseComponent* Child : TArray< UDMXPixelMappingBaseComponent*>(Children))
259   Вызывает RemoveChild(Child)
262 Вызывает Children.Reset()
```

<a id="sym-872867"></a>

## UE::DMX::PixelMapping::ComponentGeometryCache::Private::RotateVector

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 10 · function

```
FVector2D UE::DMX::PixelMapping::ComponentGeometryCache::Private::RotateVector(const FVector2D & Vector,double Sin,double Cos,const FVector2D & Pivot)
```

AST · строки 10–18

```
12 Объявляет — const FVector2d PivotToVector = Vector - Pivot;
13 Объявляет — const FVector2d PivotToVectorRotated = FVector2D( Cos * PivotToVector.X - Sin * PivotToVector.Y, Sin * PivotToVector.X + Cos * PivotToVector.Y);
17 Возвращает Pivot + PivotToVectorRotated
```

<a id="sym-872868"></a>

## FDMXPixelMappingComponentGeometryCache::Initialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 21 · function

```
void FDMXPixelMappingComponentGeometryCache::Initialize(UDMXPixelMappingOutputComponent * InOwner,const FVector2D & InPosition,const FVector2D & InSize,double InRotation)
```

AST · строки 21–27

```
23 Записывает в WeakOwner значение InOwner
24 Записывает в Position значение InPosition
25 Записывает в Size значение InSize
26 Записывает в Rotation значение InRotation
```

<a id="sym-872869"></a>

## FDMXPixelMappingComponentGeometryCache::SetPositionAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 29 · function

```
FVector2D FDMXPixelMappingComponentGeometryCache::SetPositionAbsolute(const FVector2D & NewPosition)
```

AST · строки 29–36

```
31 Объявляет — const FVector2D Delta = NewPosition - Position;
33 Записывает в Position значение NewPosition
35 Возвращает Delta
```

<a id="sym-872870"></a>

## FDMXPixelMappingComponentGeometryCache::SetPositionRotatedAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 38 · function

```
FVector2D FDMXPixelMappingComponentGeometryCache::SetPositionRotatedAbsolute(const FVector2D & NewPositionRotated)
```

AST · строки 38–47

```
40 Объявляет — const FVector2D OldPosition = Position;
41 Объявляет — const FVector2D Translation = NewPositionRotated - GetPositionRotatedAbsolute();
43 Обновляет Position операцией += с Translation
45 Объявляет — const FVector2D Delta = Position - OldPosition;
46 Возвращает Delta
```

<a id="sym-872871"></a>

## FDMXPixelMappingComponentGeometryCache::GetPositionRotatedAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 49 · function

```
FVector2D FDMXPixelMappingComponentGeometryCache::GetPositionRotatedAbsolute() const
```

AST · строки 49–55

```
51 Объявляет — const FVector2D Pivot = Position + Size / 2.0;
53 Объявляет — using namespace UE::DMX::PixelMapping::ComponentGeometryCache::Private;
54 Возвращает RotateVector(Position, Sin, Cos, Pivot)
```

<a id="sym-872872"></a>

## FDMXPixelMappingComponentGeometryCache::SetSizeAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 57 · function

```
void FDMXPixelMappingComponentGeometryCache::SetSizeAbsolute(const FVector2D & InNewSize,FVector2D & OutDeltaSize,FVector2D & OutDeltaPosition)
```

AST · строки 57–67

```
59 Объявляет — const FVector2D Pivot = Position + Size / 2.0;
61 Объявляет — using namespace UE::DMX::PixelMapping::ComponentGeometryCache::Private;
62 Записывает в OutDeltaPosition значение RotateVector(Position, Sin, Cos, Position + Size / 2.f) - RotateVector(Position, Sin, Cos, Position + InNewSize / 2.f)
63 Записывает в OutDeltaSize значение InNewSize - Size
65 Записывает в Size значение InNewSize
66 Обновляет Position операцией += с OutDeltaPosition
```

<a id="sym-872873"></a>

## FDMXPixelMappingComponentGeometryCache::SetSizeAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 69 · function

```
void FDMXPixelMappingComponentGeometryCache::SetSizeAbsolute(const FVector2D & InNewSize)
```

AST · строки 69–76

```
71 Объявляет — using namespace UE::DMX::PixelMapping::ComponentGeometryCache::Private;
72 Объявляет — const FVector2D DeltaPosition = RotateVector(Position, Sin, Cos, Position + Size / 2.f) - RotateVector(Position, Sin, Cos, Position + InNewSize / 2.f);
74 Записывает в Size значение InNewSize
75 Обновляет Position операцией += с DeltaPosition
```

<a id="sym-872874"></a>

## FDMXPixelMappingComponentGeometryCache::SetRotationAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 78 · function

```
double FDMXPixelMappingComponentGeometryCache::SetRotationAbsolute(double NewRotation)
```

AST · строки 78–88

```
80 Объявляет — const double Delta = NewRotation - Rotation;
82 Записывает в Rotation значение NewRotation
85 Вызывает FMath::SinCos(&Sin, &Cos, FMath::DegreesToRadians(Rotation))
87 Возвращает Delta
```

<a id="sym-872875"></a>

## FDMXPixelMappingComponentGeometryCache::GetSinCos

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 90 · function

```
void FDMXPixelMappingComponentGeometryCache::GetSinCos(double & OutSin,double & OutCos) const
```

AST · строки 90–94

```
92 Записывает в OutSin значение Sin
93 Записывает в OutCos значение Cos
```

<a id="sym-872876"></a>

## FDMXPixelMappingComponentGeometryCache::GetEdgesAbsolute

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 96 · function

```
void FDMXPixelMappingComponentGeometryCache::GetEdgesAbsolute(FVector2D & A,FVector2D & B,FVector2D & C,FVector2D & D) const
```

AST · строки 96–105

```
98 Объявляет — const FVector2D Pivot = Position + Size / 2.0;
100 Объявляет — using namespace UE::DMX::PixelMapping::ComponentGeometryCache::Private;
101 Записывает в A значение RotateVector(Position, Sin, Cos, Pivot)
102 Записывает в B значение RotateVector(FVector2D(Position.X + Size.X, Position.Y), Sin, Cos, Pivot)
103 Записывает в C значение RotateVector(Position + Size, Sin, Cos, Pivot)
104 Записывает в D значение RotateVector(FVector2D(Position.X, Position.Y + Size.Y), Sin, Cos, Pivot)
```

<a id="sym-872877"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonatePositionChangesToChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 107 · function

```
void FDMXPixelMappingComponentGeometryCache::PropagonatePositionChangesToChildren(const FVector2D & Translation)
```

AST · строки 107–120

```
109 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(WeakOwner.Get()))
111   Объявляет — constexpr bool bRecursive = false;
112   Вызывает OutputComponent->ForEachChildOfClass<UDMXPixelMappingOutputComponent>( [Translation](UDMXPixelMappingOutputComponent* Child) { Child->Modify(); Child->SetPosition(Child->GetPosition() + Translation); }, bRecursive)
```

<a id="sym-872878"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonatePositionChangesToChildren::__anon8d0c03750102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 114 · function

```
FDMXPixelMappingComponentGeometryCache::PropagonatePositionChangesToChildren::__anon8d0c03750102(UDMXPixelMappingOutputComponent* Child)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [Translation]
115 Вызывает Child->Modify()
116 Вызывает Child->SetPosition(Child->GetPosition() + Translation)
```

<a id="sym-872879"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonateSizeChangesToChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 122 · function

```
void FDMXPixelMappingComponentGeometryCache::PropagonateSizeChangesToChildren(const FVector2D & DeltaSize,const FVector2D & DeltaPosition)
```

AST · строки 122–150

```
124 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(WeakOwner.Get()))
126   Объявляет — const double RestoreRotation = Rotation;
127   Вызывает OutputComponent->SetRotation(0.0)
129   Объявляет — const FVector2D Scalar = Size / (Size - DeltaSize);
131   Объявляет — constexpr bool bRecursive = false;
132   Вызывает OutputComponent->ForEachChildOfClass<UDMXPixelMappingOutputComponent>( [Scalar, this](UDMXPixelMappingOutputComponent* Child) { const FVector2D OldChildPosition = Child->GetPosition(); const FVector2D OldChildSize = Child->GetSize(); Child->Modify(); Child->SetSize(Child->GetSize() * Scalar); // Reposition after setting the size, as set size and changes the center. const FVector2D OldChildCenterRelative = OldChildPosition + OldChildSize / 2.0 - Position; const FVector2D NewChildCenterRelative = OldChildCenterRelative * Scalar; Child->SetPosition(Position + NewChildCenterRelative - Child->GetSize() / 2.0); }, bRecursive)
148   Вызывает OutputComponent->SetRotation(RestoreRotation)
```

<a id="sym-872880"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonateSizeChangesToChildren::__anon8d0c03750202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 134 · function

```
FDMXPixelMappingComponentGeometryCache::PropagonateSizeChangesToChildren::__anon8d0c03750202(UDMXPixelMappingOutputComponent* Child)
```

Лямбда AST · строки 134–145

```
133 Захват лямбды — [Scalar, this]
135 Объявляет — const FVector2D OldChildPosition = Child->GetPosition();
136 Объявляет — const FVector2D OldChildSize = Child->GetSize();
138 Вызывает Child->Modify()
139 Вызывает Child->SetSize(Child->GetSize() * Scalar)
142 Объявляет — const FVector2D OldChildCenterRelative = OldChildPosition + OldChildSize / 2.0 - Position;
143 Объявляет — const FVector2D NewChildCenterRelative = OldChildCenterRelative * Scalar;
144 Вызывает Child->SetPosition(Position + NewChildCenterRelative - Child->GetSize() / 2.0)
```

<a id="sym-872881"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonateRotationChangesToChildren

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 152 · function

```
void FDMXPixelMappingComponentGeometryCache::PropagonateRotationChangesToChildren(double DeltaRotation)
```

AST · строки 152–171

```
154 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(WeakOwner.Get()))
156   Объявляет — constexpr bool bRecursive = false;
157   Вызывает OutputComponent->ForEachChildOfClass<UDMXPixelMappingOutputComponent>( [DeltaRotation, this](UDMXPixelMappingOutputComponent* Child) { Child->Modify(); Child->SetRotation(Child->GetRotation() + DeltaRotation); // Rotate center around parent pivot const FVector2D ParentPivotAbsolute = Position + Size / 2.0; const FVector2D OldCenterRelative = Child->GetPosition() - ParentPivotAbsolute + Child->GetSize() / 2.0; const FVector2D NewCenterRelative = OldCenterRelative.GetRotated(DeltaRotation); Child->SetPosition(ParentPivotAbsolute + NewCenterRelative - Child->GetSize() / 2.0); }, bRecursive)
```

<a id="sym-872882"></a>

## FDMXPixelMappingComponentGeometryCache::PropagonateRotationChangesToChildren::__anon8d0c03750302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingComponentGeometryCache.cpp, строка 159 · function

```
FDMXPixelMappingComponentGeometryCache::PropagonateRotationChangesToChildren::__anon8d0c03750302(UDMXPixelMappingOutputComponent* Child)
```

Лямбда AST · строки 159–168

```
158 Захват лямбды — [DeltaRotation, this]
160 Вызывает Child->Modify()
161 Вызывает Child->SetRotation(Child->GetRotation() + DeltaRotation)
164 Объявляет — const FVector2D ParentPivotAbsolute = Position + Size / 2.0;
165 Объявляет — const FVector2D OldCenterRelative = Child->GetPosition() - ParentPivotAbsolute + Child->GetSize() / 2.0;
166 Объявляет — const FVector2D NewCenterRelative = OldCenterRelative.GetRotated(DeltaRotation);
167 Вызывает Child->SetPosition(ParentPivotAbsolute + NewCenterRelative - Child->GetSize() / 2.0)
```

<a id="sym-872883"></a>

## UDMXPixelMappingFixtureGroupComponent::UDMXPixelMappingFixtureGroupComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 14 · function

```
UDMXPixelMappingFixtureGroupComponent::UDMXPixelMappingFixtureGroupComponent()
```

AST · строки 14–18

```
16 Записывает в SizeX значение 500.f
17 Записывает в SizeY значение 500.f
```

<a id="sym-872884"></a>

## UDMXPixelMappingFixtureGroupComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 21 · function

```
void UDMXPixelMappingFixtureGroupComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–33

```
24 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
26 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
27 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingFixtureGroupComponent, DMXLibrary))
29   Вызывает OnDMXLibraryChangedDelegate.Broadcast()
32 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872885"></a>

## UDMXPixelMappingFixtureGroupComponent::PostEditUndo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 37 · function

```
void UDMXPixelMappingFixtureGroupComponent::PostEditUndo()
```

AST · строки 37–49

```
39 Вызывает Super::PostEditUndo()
42 Перебор — for (UDMXPixelMappingBaseComponent* Child : Children)
44   Если (UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(Child))
46     Вызывает MatrixComponent->HandleMatrixChanged()
```

<a id="sym-872886"></a>

## UDMXPixelMappingFixtureGroupComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 52 · function

```
const FName & UDMXPixelMappingFixtureGroupComponent::GetNamePrefix()
```

Границы Ctags · строки 52–56

```
54 Объявляет — static FName NamePrefix = TEXT("Fixture Group");
55 Возвращает NamePrefix
```

<a id="sym-872887"></a>

## UDMXPixelMappingFixtureGroupComponent::AddChild

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 58 · function

```
void UDMXPixelMappingFixtureGroupComponent::AddChild(UDMXPixelMappingBaseComponent * InComponent)
```

AST · строки 58–82

```
60 Вызывает Super::AddChild(InComponent)
63 Если (UDMXPixelMappingOutputComponent* OutputComponent = Cast<UDMXPixelMappingOutputComponent>(InComponent))
65   Объявляет — const FVector2D MySize = GetSize();
66   Объявляет — const FVector2D ChildSize = OutputComponent->GetSize();
67   Если (MySize.X < ChildSize.X || MySize.Y < ChildSize.Y)
69     Объявляет — FVector2D DesiredChildSize = MySize / 2.f;
70     Записывает в DesiredChildSize.X значение FMath::Max(1.f, DesiredChildSize.X)
71     Записывает в DesiredChildSize.Y значение FMath::Max(1.f, DesiredChildSize.Y)
73     Вызывает OutputComponent->SetSize(DesiredChildSize)
78 Если (UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(InComponent))
80   Вызывает MatrixComponent->HandleMatrixChanged()
```

<a id="sym-872888"></a>

## UDMXPixelMappingFixtureGroupComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 84 · function

```
void UDMXPixelMappingFixtureGroupComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode)
```

AST · строки 84–93

```
86 Вызывает ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingOutputComponent * Component = Cast<UDMXPixelMappingOutputComponent>(InComponent)) { Component->ResetDMX(ResetMode); } }, false)
```

<a id="sym-872889"></a>

## UDMXPixelMappingFixtureGroupComponent::ResetDMX::__anonbadceee90102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 87 · function

```
UDMXPixelMappingFixtureGroupComponent::ResetDMX::__anonbadceee90102(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 87–92

```
86 Захват лямбды — [&]
88 Если (UDMXPixelMappingOutputComponent * Component = Cast<UDMXPixelMappingOutputComponent>(InComponent))
90   Вызывает Component->ResetDMX(ResetMode)
```

<a id="sym-872890"></a>

## UDMXPixelMappingFixtureGroupComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 95 · function

```
void UDMXPixelMappingFixtureGroupComponent::SendDMX()
```

AST · строки 95–103

```
97 Вызывает ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent)) { Component->SendDMX(); } }, false)
```

<a id="sym-872891"></a>

## UDMXPixelMappingFixtureGroupComponent::SendDMX::__anonbadceee90202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 97 · function

```
UDMXPixelMappingFixtureGroupComponent::SendDMX::__anonbadceee90202(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 97–102

```
97 Захват лямбды — [&]
98 Если (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent))
100   Вызывает Component->SendDMX()
```

<a id="sym-872892"></a>

## UDMXPixelMappingFixtureGroupComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 105 · function

```
void UDMXPixelMappingFixtureGroupComponent::QueueDownsample()
```

AST с фрагментами · строки 105–115

```
107 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent)) { Component->QueueDownsample(); } }, false);
114 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-872893"></a>

## UDMXPixelMappingFixtureGroupComponent::QueueDownsample::__anonbadceee90302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 108 · function

```
UDMXPixelMappingFixtureGroupComponent::QueueDownsample::__anonbadceee90302(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 108–113

```
108 Захват лямбды — [&]
109 Если (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent))
111   Вызывает Component->QueueDownsample()
```

<a id="sym-872894"></a>

## UDMXPixelMappingFixtureGroupComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 117 · function

```
FString UDMXPixelMappingFixtureGroupComponent::GetUserName() const
```

AST · строки 117–128

```
119 Если (UserName.IsEmpty())
121   Объявляет — const FString DMXLibraryName = DMXLibrary ? DMXLibrary->GetName() : LOCTEXT("NoDMXLibrary", "No DMX Library").ToString();
122   Возвращает FString::Printf(TEXT("Fixture Group: %s"), *DMXLibraryName)
124 Иначе
126   Возвращает UserName
```

<a id="sym-872895"></a>

## UDMXPixelMappingFixtureGroupComponent::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 130 · function

```
void UDMXPixelMappingFixtureGroupComponent::SetPosition(const FVector2D & NewPosition)
```

AST · строки 130–141

```
132 Записывает в PositionX значение NewPosition.X
133 Записывает в PositionY значение NewPosition.Y
135 Объявляет — const FVector2D Translation = CachedGeometry.SetPositionAbsolute(NewPosition);
136 Вызывает CachedGeometry.PropagonatePositionChangesToChildren(Translation)
138 Ветка препроцессора — #if WITH_EDITOR
139   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
```

<a id="sym-872896"></a>

## UDMXPixelMappingFixtureGroupComponent::SetPositionRotated

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 143 · function

```
void UDMXPixelMappingFixtureGroupComponent::SetPositionRotated(FVector2D NewRotatedPosition)
```

AST · строки 143–155

```
145 Объявляет — const FVector2D Translation = CachedGeometry.SetPositionRotatedAbsolute(NewRotatedPosition);
147 Записывает в PositionX значение CachedGeometry.GetPositionAbsolute().X
148 Записывает в PositionY значение CachedGeometry.GetPositionAbsolute().Y
150 Вызывает CachedGeometry.PropagonatePositionChangesToChildren(Translation)
152 Ветка препроцессора — #if WITH_EDITOR
153   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
```

<a id="sym-872897"></a>

## UDMXPixelMappingFixtureGroupComponent::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 157 · function

```
void UDMXPixelMappingFixtureGroupComponent::SetSize(const FVector2D & NewSize)
```

AST · строки 157–178

```
159 Записывает в SizeX значение NewSize.X
160 Записывает в SizeY значение NewSize.Y
162 Объявляет — FVector2D DeltaSize;
163 Объявляет — FVector2D DeltaPosition;
164 Вызывает CachedGeometry.SetSizeAbsolute(NewSize, DeltaSize, DeltaPosition)
168 Вызывает SetPosition(CachedGeometry.GetPositionAbsolute())
171 Ветка препроцессора — #if WITH_EDITOR
172   Объявляет — UDMXPixelMapping* PixelMapping = GetPixelMapping();
173   Если (PixelMapping && PixelMapping->bEditorScaleChildrenWithParent)
175     Вызывает CachedGeometry.PropagonateSizeChangesToChildren(DeltaSize, DeltaPosition)
```

<a id="sym-872898"></a>

## UDMXPixelMappingFixtureGroupComponent::SetRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 180 · function

```
void UDMXPixelMappingFixtureGroupComponent::SetRotation(double NewRotation)
```

AST · строки 180–190

```
182 Записывает в Rotation значение NewRotation
184 Объявляет — const double DeltaRotation = CachedGeometry.SetRotationAbsolute(NewRotation);
185 Вызывает CachedGeometry.PropagonateRotationChangesToChildren(DeltaRotation)
187 Ветка препроцессора — #if WITH_EDITOR
188   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
```

<a id="sym-872899"></a>

## UDMXPixelMappingFixtureGroupComponent::GetPaletteCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 193 · function

```
const FText UDMXPixelMappingFixtureGroupComponent::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-872900"></a>

## UDMXPixelMappingFixtureGroupComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupComponent.cpp, строка 199 · function

```
bool UDMXPixelMappingFixtureGroupComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

AST · строки 199–202

```
201 Возвращает Component && Component->IsA<UDMXPixelMappingRendererComponent>()
```

<a id="sym-872901"></a>

## UDMXPixelMappingFixtureGroupItemComponent::UDMXPixelMappingFixtureGroupItemComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 28 · function

```
UDMXPixelMappingFixtureGroupItemComponent::UDMXPixelMappingFixtureGroupItemComponent()
```

AST · строки 28–48

```
29 Инициализирует — : DownsamplePixelIndex(0)
31 Записывает в ColorSpaceClass значение UDMXPixelMappingColorSpace_RGBCMY::StaticClass()
32 Записывает в ColorSpace значение CreateDefaultSubobject<UDMXPixelMappingColorSpace_RGBCMY>("ColorSpace")
34 Записывает в SizeX значение 32.f
35 Записывает в SizeY значение 32.f
37 Ветка препроцессора — #if WITH_EDITORONLY_DATA
39   Записывает в ColorMode_DEPRECATED значение EDMXColorMode::CM_RGB
40   Вызывает AttributeR_DEPRECATED.SetFromName("Red")
41   Вызывает AttributeG_DEPRECATED.SetFromName("Green")
42   Вызывает AttributeB_DEPRECATED.SetFromName("Blue")
45 Ветка препроцессора — #if WITH_EDITOR
46   Записывает в ZOrder значение 2
```

<a id="sym-872902"></a>

## UDMXPixelMappingFixtureGroupItemComponent::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 50 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::Serialize(FArchive & Ar)
```

AST · строки 50–90

```
52 Вызывает Super::Serialize(Ar)
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает Ar.UsingCustomVersion(FDMXPixelMappingMainStreamObjectVersion::GUID)
56   Если (Ar.IsLoading())
58     Если (Ar.CustomVer(FDMXPixelMappingMainStreamObjectVersion::GUID) < FDMXPixelMappingMainStreamObjectVersion::UseDMXPixelMappingColorSpace)
61       Если (!ensureMsgf(ColorSpace, TEXT("Missing default Subobject ColorSpace")))
63         Записывает в ColorSpace значение NewObject<UDMXPixelMappingColorSpace_RGBCMY>(this, "ColorSpace")
65       Объявляет — UDMXPixelMappingColorSpace_RGBCMY* ColorSpace_RGBCMY = Cast<UDMXPixelMappingColorSpace_RGBCMY>(ColorSpace);
67       Если (ColorMode_DEPRECATED == EDMXColorMode::CM_Monochrome)
69         Записывает в ColorSpace_RGBCMY->LuminanceAttribute значение MonochromeIntensity_DEPRECATED
70         Записывает в ColorSpace_RGBCMY->RedAttribute значение FDMXAttributeName(NAME_None)
71         Записывает в ColorSpace_RGBCMY->GreenAttribute значение FDMXAttributeName(NAME_None)
72         Записывает в ColorSpace_RGBCMY->BlueAttribute значение FDMXAttributeName(NAME_None)
74       Иначе
76         Записывает в ColorSpace_RGBCMY->bSendCyan значение AttributeRInvert_DEPRECATED
77         Записывает в ColorSpace_RGBCMY->bSendMagenta значение AttributeGInvert_DEPRECATED
78         Записывает в ColorSpace_RGBCMY->bSendYellow значение AttributeBInvert_DEPRECATED
79         Записывает в ColorSpace_RGBCMY->RedAttribute значение AttributeR_DEPRECATED
80         Записывает в ColorSpace_RGBCMY->GreenAttribute значение AttributeG_DEPRECATED
81         Записывает в ColorSpace_RGBCMY->BlueAttribute значение AttributeB_DEPRECATED
82         Записывает в ColorSpace_RGBCMY->LuminanceType значение EDMXPixelMappingLuminanceType_RGBCMY::None
83         Записывает в ColorSpace_RGBCMY->LuminanceAttribute значение FDMXAttributeName(NAME_None)
89 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872903"></a>

## UDMXPixelMappingFixtureGroupItemComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 92 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::PostInitProperties()
```

AST · строки 92–101

```
94 Вызывает Super::PostInitProperties()
95 Если (IsTemplate())
97   Завершает вызов без значения
100 Вызывает UpdateRenderElement()
```

<a id="sym-872904"></a>

## UDMXPixelMappingFixtureGroupItemComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 103 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::PostLoad()
```

AST · строки 103–139

```
105 Вызывает Super::PostLoad()
106 Если (IsTemplate())
108   Завершает вызов без значения
112 Цикл — for (int32 IndexModulator = 0; Modulators.IsValidIndex(IndexModulator); )
114   Если (Modulators[IndexModulator])
116     Вызывает ModulatorClasses.Add(Modulators[IndexModulator]->GetClass())
117     Операция — IndexModulator++
119   Иначе
121     Вызывает Modulators.RemoveAt(IndexModulator)
122     Если (!Modulators.IsValidIndex(IndexModulator++))
125       Выходит из ближайшего цикла или switch — break;
131 Если (ensureMsgf(ColorSpace, TEXT("Unexpected invalid Color Space in Pixel Mapping Fixture Group Item %s."), *GetName()))
133   Записывает в ColorSpaceClass значение ColorSpace->GetClass()
135   Ветка препроцессора — #if WITH_EDITOR
136     Вызывает ColorSpace->GetOnPostEditChangedProperty().AddUObject(this, &UDMXPixelMappingFixtureGroupItemComponent::OnColorSpacePostEditChangeProperties)
```

<a id="sym-872905"></a>

## UDMXPixelMappingFixtureGroupItemComponent::BeginDestroy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 141 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::BeginDestroy()
```

AST · строки 141–158

```
143 Вызывает Super::BeginDestroy()
144 Если (IsTemplate())
146   Завершает вызов без значения
149 Ветка препроцессора — #if WITH_EDITOR
151   Если (ColorSpace)
153     Вызывает ColorSpace->GetOnPostEditChangedProperty().RemoveAll(this)
157 Вызывает PixelMapRenderElement.Reset()
```

<a id="sym-872906"></a>

## UDMXPixelMappingFixtureGroupItemComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 161 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 161–183

```
163 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
165 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
167 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingFixtureGroupItemComponent, ColorSpaceClass))
169   Если (ensureAlwaysMsgf(ColorSpaceClass, TEXT("Color Space Class was set to nullptr. This is not supported.")))
171     Если (ColorSpace)
173       Вызывает ColorSpace->GetOnPostEditChangedProperty().RemoveAll(this)
174       Вызывает ResetDMX(EDMXPixelMappingResetDMXMode::DoNotSendValues)
177     Записывает в ColorSpace значение NewObject<UDMXPixelMappingColorSpace>(this, ColorSpaceClass)
178     Вызывает ColorSpace->GetOnPostEditChangedProperty().AddUObject(this, &UDMXPixelMappingFixtureGroupItemComponent::OnColorSpacePostEditChangeProperties)
182 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872907"></a>

## UDMXPixelMappingFixtureGroupItemComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 187 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 187–193

```
189 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
192 Вызывает FDMXPixelMappingRuntimeUtils::HandleModulatorPropertyChange(this, PropertyChangedChainEvent, ModulatorClasses, MutableView(Modulators))
```

<a id="sym-872908"></a>

## UDMXPixelMappingFixtureGroupItemComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 196 · function

```
FString UDMXPixelMappingFixtureGroupItemComponent::GetUserName() const
```

AST · строки 196–207

```
198 Объявляет — const UDMXEntityFixturePatch* Patch = FixturePatchRef.GetFixturePatch();
199 Если (Patch && UserName.IsEmpty())
201   Возвращает Patch->GetDisplayName()
203 Иначе
205   Возвращает UserName
```

<a id="sym-872909"></a>

## UDMXPixelMappingFixtureGroupItemComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 209 · function

```
const FName & UDMXPixelMappingFixtureGroupItemComponent::GetNamePrefix()
```

Границы Ctags · строки 209–213

```
211 Объявляет — static FName NamePrefix = TEXT("Fixture Item");
212 Возвращает NamePrefix
```

<a id="sym-872910"></a>

## UDMXPixelMappingFixtureGroupItemComponent::IsVisible

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 216 · function

```
bool UDMXPixelMappingFixtureGroupItemComponent::IsVisible() const
```

AST · строки 216–227

```
218 Если (UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = Cast<UDMXPixelMappingFixtureGroupComponent>(GetParent()))
220   Если (!FixtureGroupComponent->IsVisible())
222     Возвращает false
226 Возвращает Super::IsVisible()
```

<a id="sym-872911"></a>

## UDMXPixelMappingFixtureGroupItemComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 230 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode)
```

AST · строки 230–245

```
232 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
234 Если (FixturePatch)
236   Если (ResetMode == EDMXPixelMappingResetDMXMode::SendZeroValues)
238     Вызывает FixturePatch->SendZeroValues()
240   Иначе
240     Если (ResetMode == EDMXPixelMappingResetDMXMode::SendDefaultValues)
242       Вызывает FixturePatch->SendDefaultValues()
```

<a id="sym-872912"></a>

## UDMXPixelMappingFixtureGroupItemComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 247 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::SendDMX()
```

AST · строки 247–296

```
249 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXPixelMaping_FixtureGroupItem)
251 Если (!PixelMapRenderElement.IsValid())
253   Завершает вызов без значения
256 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
257 Если (!FixturePatch)
259   Завершает вызов без значения
262 Объявляет — UDMXLibrary* Library = FixturePatch->GetParentLibrary();
263 Если (!Library)
265   Завершает вызов без значения
268 Если (!ColorSpace)
270   Завершает вызов без значения
273 Вызывает ColorSpace->SetRGBA(PixelMapRenderElement->GetColor())
274 Объявляет — TMap<FDMXAttributeName, float> AttributeToValueMap = ColorSpace->GetAttributeNameToValueMap();
276 Перебор — for (UDMXModulator* Modulator : Modulators)
278   Вызывает Modulator->Modulate(FixturePatch, AttributeToValueMap, AttributeToValueMap)
282 Объявляет — TMap<int32, uint8> ChannelToValueMap;
283 Перебор — for (const TTuple<FDMXAttributeName, float>& AttributeValuePair : AttributeToValueMap)
285   Вызывает FDMXPixelMappingRuntimeUtils::ConvertNormalizedAttributeValueToChannelValue(FixturePatch, AttributeValuePair.Key, AttributeValuePair.Value, ChannelToValueMap)
289 Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(GetOutermost()->GetFName())
290 Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(Library->GetFName())
291 Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(*FixturePatch->GetDisplayName())
292 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : Library->GetOutputPorts())
294   Вызывает OutputPort->SendDMX(FixturePatch->GetUniverseID(), ChannelToValueMap)
```

<a id="sym-872913"></a>

## UDMXPixelMappingFixtureGroupItemComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 298 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::QueueDownsample()
```

AST с фрагментами · строки 298–341

```
303 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXPixelMappingRendererComponent* RendererComponent = GetRendererComponent();
306 Если (!ensure(RendererComponent))
308   Завершает вызов без значения
311 Объявляет — UTexture* InputTexture = RendererComponent->GetRenderedInputTexture();
312 Если (!ensure(InputTexture))
314   Завершает вызов без значения
318 Записывает в DownsamplePixelIndex значение RendererComponent->GetDownsamplePixelNum()
320 Объявляет — const uint32 TextureSizeX = InputTexture->GetResource()->GetSizeX();
321 Объявляет — const uint32 TextureSizeY = InputTexture->GetResource()->GetSizeY();
322 Вызывает check(TextureSizeX > 0 && TextureSizeY > 0)
323 Объявляет — const FIntPoint PixelPosition = RendererComponent->GetPixelPosition(DownsamplePixelIndex);
324 Объявляет — const FVector2D UV = FVector2D(GetPosition().X / TextureSizeX, GetPosition().Y / TextureSizeY);
325 Объявляет — const FVector2D UVSize(GetSize().X / TextureSizeX, GetSize().Y / TextureSizeY);
326 Объявляет — const FVector2D UVCellSize = UVSize / 2.f;
327 Объявляет — constexpr bool bStaticCalculateUV = true;
329 Объявляет — FDMXPixelMappingDownsamplePixelParamsV2 DownsamplePixelParams { PixelPosition, UV, UVSize, UVCellSize, CellBlendingQuality, bStaticCalculateUV };
339 Вызывает RendererComponent->AddPixelToDownsampleSet(MoveTemp(DownsamplePixelParams))
340 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-872914"></a>

## UDMXPixelMappingFixtureGroupItemComponent::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 343 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::SetPosition(const FVector2D & NewPosition)
```

AST · строки 343–348

```
345 Вызывает Super::SetPosition(NewPosition)
347 Вызывает UpdateRenderElement()
```

<a id="sym-872915"></a>

## UDMXPixelMappingFixtureGroupItemComponent::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 350 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::SetSize(const FVector2D & NewSize)
```

AST · строки 350–355

```
352 Вызывает Super::SetSize(NewSize)
354 Вызывает UpdateRenderElement()
```

<a id="sym-872916"></a>

## UDMXPixelMappingFixtureGroupItemComponent::IsOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 357 · function

```
bool UDMXPixelMappingFixtureGroupItemComponent::IsOverParent() const
```

AST · строки 357–375

```
359 Если (UDMXPixelMappingFixtureGroupComponent* Parent = Cast<UDMXPixelMappingFixtureGroupComponent>(GetParent()))
361   Объявляет — FVector2D A;
362   Объявляет — FVector2D B;
363   Объявляет — FVector2D C;
364   Объявляет — FVector2D D;
365   Вызывает CachedGeometry.GetEdgesAbsolute(A, B, C, D)
367   Возвращает Parent->IsOverPosition(A) && Parent->IsOverPosition(B) && Parent->IsOverPosition(C) && Parent->IsOverPosition(D)
374 Возвращает false
```

<a id="sym-872917"></a>

## UDMXPixelMappingFixtureGroupItemComponent::GetOrCreatePixelMapRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 377 · function

```
TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement> UDMXPixelMappingFixtureGroupItemComponent::GetOrCreatePixelMapRenderElement()
```

AST · строки 377–381

```
379 Вызывает UpdateRenderElement()
380 Возвращает PixelMapRenderElement.ToSharedRef()
```

<a id="sym-872918"></a>

## UDMXPixelMappingFixtureGroupItemComponent::RenderWithInputAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 384 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDMXPixelMappingFixtureGroupItemComponent::RenderWithInputAndSendDMX()
```

Передаёт управление RenderAndSendDMX без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 384–388

```
387 Вызывает RenderAndSendDMX()
```

<a id="sym-872919"></a>

## UDMXPixelMappingFixtureGroupItemComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 391 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UDMXPixelMappingFixtureGroupItemComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

AST · строки 391–402

```
393 Если (const UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = Cast<UDMXPixelMappingFixtureGroupComponent>(Component))
395   Если (FixtureGroupComponent->DMXLibrary == FixturePatchRef.DMXLibrary)
397     Возвращает true
401 Возвращает false
```

<a id="sym-872920"></a>

## UDMXPixelMappingFixtureGroupItemComponent::UpdateRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 404 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::UpdateRenderElement()
```

AST · строки 404–434

```
406 Объявляет — using namespace UE::DMXPixelMapping::Rendering;
408 Объявляет — const UDMXPixelMappingRendererComponent* RendererComponent = GetRendererComponent();
409 Объявляет — const UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
410 Объявляет — const double InputTextureWidth = InputTexture ? InputTexture->GetSurfaceWidth() : 1.0;
411 Объявляет — const double InputTextureHeight = InputTexture ? InputTexture->GetSurfaceHeight() : 1.0;
413 Объявляет — FPixelMapRenderElementParameters Parameters;
414 Записывает в Parameters.UV значение FVector2D(GetPosition().X / InputTextureWidth, GetPosition().Y / InputTextureHeight)
415 Записывает в Parameters.UVSize значение FVector2D(GetSize().X / InputTextureWidth, GetSize().Y / InputTextureHeight)
417 Объявляет — FVector2D A;
418 Объявляет — FVector2D B;
419 Объявляет — FVector2D C;
420 Объявляет — FVector2D D;
421 Вызывает GetEdges(A, B, C, D)
422 Записывает в Parameters.UVTopLeftRotated значение FVector2D(A.X / InputTextureWidth, A.Y / InputTextureHeight)
423 Записывает в Parameters.UVTopRightRotated значение FVector2D(B.X / InputTextureWidth, B.Y / InputTextureHeight)
425 Записывает в Parameters.Rotation значение GetRotation()
426 Записывает в Parameters.CellBlendingQuality значение CellBlendingQuality
427 Записывает в Parameters.bStaticCalculateUV значение true
429 Если (!PixelMapRenderElement.IsValid())
431   Записывает в PixelMapRenderElement значение MakeShared<FPixelMapRenderElement>(Parameters)
433 Вызывает PixelMapRenderElement->SetParameters(Parameters)
```

<a id="sym-872921"></a>

## UDMXPixelMappingFixtureGroupItemComponent::OnColorSpacePostEditChangeProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 437 · function

```
void UDMXPixelMappingFixtureGroupItemComponent::OnColorSpacePostEditChangeProperties(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 437–444

```
439 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FDMXAttributeName, Name))
442   Вызывает ResetDMX(EDMXPixelMappingResetDMXMode::DoNotSendValues)
```

<a id="sym-872922"></a>

## UDMXPixelMappingFixtureGroupItemComponent::UDMXPixelMappingFixtureGroupItemComponent::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 447 · function

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingFixtureGroupItemComponent::UDMXPixelMappingFixtureGroupItemComponent::GetRendererComponent() const
```

Границы Ctags · строки 447–450

```
449 Возвращает GetParent() ? Cast<UDMXPixelMappingRendererComponent>(GetParent()->GetParent()) : nullptr
```

<a id="sym-872923"></a>

## UDMXPixelMappingFixtureGroupItemComponent::CreateAttributeValues

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingFixtureGroupItemComponent.cpp, строка 452 · function

```
TMap<FDMXAttributeName,float> UDMXPixelMappingFixtureGroupItemComponent::CreateAttributeValues() const
```

AST · строки 452–463

```
455 Объявляет — TMap<FDMXAttributeName, float> AttributeToValueMap;
457 Если (ensureMsgf(ColorSpace, TEXT("Unexpected invalid Color Space in Pixel Mapping Fixture Group Item %s."), *GetName()))
459   Записывает в AttributeToValueMap значение ColorSpace->GetAttributeNameToValueMap()
462 Возвращает AttributeToValueMap
```

<a id="sym-872924"></a>

## UDMXPixelMappingMatrixCellComponent::UDMXPixelMappingMatrixCellComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 21 · function

```
UDMXPixelMappingMatrixCellComponent::UDMXPixelMappingMatrixCellComponent()
```

AST с фрагментами · строки 21–32

```
22 Инициализирует — : DownsamplePixelIndex(0)
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в bLockInDesigner значение true
27   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // EditorColor should no longer be accessed publicly, however it is ok to access it here. EditorColor = FLinearColor::White.CopyWithNewOpacity(.25f);
30   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-872925"></a>

## UDMXPixelMappingMatrixCellComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 34 · function

```
void UDMXPixelMappingMatrixCellComponent::PostInitProperties()
```

AST · строки 34–43

```
36 Вызывает Super::PostInitProperties()
37 Если (IsTemplate())
39   Завершает вызов без значения
42 Вызывает UpdateRenderElement()
```

<a id="sym-872926"></a>

## UDMXPixelMappingMatrixCellComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 45 · function

```
void UDMXPixelMappingMatrixCellComponent::PostLoad()
```

AST · строки 45–54

```
47 Вызывает Super::PostLoad()
48 Если (IsTemplate())
50   Завершает вызов без значения
53 Вызывает UpdateRenderElement()
```

<a id="sym-872927"></a>

## UDMXPixelMappingMatrixCellComponent::BeginDestroy

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 56 · function

```
void UDMXPixelMappingMatrixCellComponent::BeginDestroy()
```

AST · строки 56–65

```
58 Вызывает Super::BeginDestroy()
59 Если (IsTemplate())
61   Завершает вызов без значения
64 Вызывает PixelMapRenderElement.Reset()
```

<a id="sym-872928"></a>

## UDMXPixelMappingMatrixCellComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 68 · function

```
void UDMXPixelMappingMatrixCellComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 68–76

```
71 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
73 Вызывает UpdateRenderElement()
75 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872929"></a>

## UDMXPixelMappingMatrixCellComponent::IsOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 79 · function

```
bool UDMXPixelMappingMatrixCellComponent::IsOverParent() const
```

AST · строки 79–97

```
81 Если (UDMXPixelMappingMatrixComponent* Parent = Cast<UDMXPixelMappingMatrixComponent>(GetParent()))
83   Объявляет — FVector2D A;
84   Объявляет — FVector2D B;
85   Объявляет — FVector2D C;
86   Объявляет — FVector2D D;
87   Вызывает CachedGeometry.GetEdgesAbsolute(A, B, C, D)
89   Возвращает Parent->IsOverPosition(A) && Parent->IsOverPosition(B) && Parent->IsOverPosition(C) && Parent->IsOverPosition(D)
96 Возвращает false
```

<a id="sym-872930"></a>

## UDMXPixelMappingMatrixCellComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 99 · function

```
const FName & UDMXPixelMappingMatrixCellComponent::GetNamePrefix()
```

Границы Ctags · строки 99–103

```
101 Объявляет — static FName NamePrefix = TEXT("MatrixCell");
102 Возвращает NamePrefix
```

<a id="sym-872931"></a>

## UDMXPixelMappingMatrixCellComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 105 · function

```
FString UDMXPixelMappingMatrixCellComponent::GetUserName() const
```

AST · строки 105–117

```
107 Объявляет — UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(GetParent());
108 Объявляет — UDMXEntityFixturePatch* FixturePatch = MatrixComponent ? MatrixComponent->FixturePatchRef.GetFixturePatch() : nullptr;
109 Если (FixturePatch && UserName.IsEmpty())
111   Возвращает FString::Printf(TEXT("%s: Cell %d"), *FixturePatch->GetDisplayName(), CellID)
113 Иначе
115   Возвращает FString::Printf(TEXT("%s: Cell %d"), *UserName, CellID)
```

<a id="sym-872932"></a>

## UDMXPixelMappingMatrixCellComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 119 · function

```
void UDMXPixelMappingMatrixCellComponent::QueueDownsample()
```

AST с фрагментами · строки 119–168

```
124 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(GetParent());
126 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = GetRendererComponent();
128 Если (!ensure(MatrixComponent))
130   Завершает вызов без значения
133 Если (!ensure(RendererComponent))
135   Завершает вызов без значения
138 Объявляет — UTexture* InputTexture = RendererComponent->GetRenderedInputTexture();
139 Если (!ensure(InputTexture))
141   Завершает вызов без значения
145 Записывает в DownsamplePixelIndex значение RendererComponent->GetDownsamplePixelNum()
147 Объявляет — const uint32 TextureSizeX = InputTexture->GetResource()->GetSizeX();
148 Объявляет — const uint32 TextureSizeY = InputTexture->GetResource()->GetSizeY();
149 Вызывает check(TextureSizeX > 0 && TextureSizeY > 0)
150 Объявляет — const FIntPoint PixelPosition = RendererComponent->GetPixelPosition(DownsamplePixelIndex);
151 Объявляет — const FVector2D UV = FVector2D(GetPosition().X / TextureSizeX, GetPosition().Y / TextureSizeY);
152 Объявляет — const FVector2D UVSize(GetSize().X / TextureSizeX, GetSize().Y / TextureSizeY);
153 Объявляет — const FVector2D UVCellSize = UVSize / 2.f;
154 Объявляет — constexpr bool bStaticCalculateUV = true;
156 Объявляет — FDMXPixelMappingDownsamplePixelParamsV2 DownsamplePixelParam { PixelPosition, UV, UVSize, UVCellSize, MatrixComponent->CellBlendingQuality, bStaticCalculateUV };
166 Вызывает RendererComponent->AddPixelToDownsampleSet(MoveTemp(DownsamplePixelParam))
167 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-872933"></a>

## UDMXPixelMappingMatrixCellComponent::SetCellCoordinate

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 170 · function

```
void UDMXPixelMappingMatrixCellComponent::SetCellCoordinate(FIntPoint InCellCoordinate)
```

Выполняет присваивание CellCoordinate из InCellCoordinate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в CellCoordinate значение InCellCoordinate
```

<a id="sym-872934"></a>

## UDMXPixelMappingMatrixCellComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 175 · function

```
bool UDMXPixelMappingMatrixCellComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * OtherComponent) const
```

AST · строки 175–178

```
177 Возвращает OtherComponent && OtherComponent == GetParent()
```

<a id="sym-872935"></a>

## UDMXPixelMappingMatrixCellComponent::GetOrCreatePixelMapRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 180 · function

```
TSharedRef<UE::DMXPixelMapping::Rendering::FPixelMapRenderElement> UDMXPixelMappingMatrixCellComponent::GetOrCreatePixelMapRenderElement()
```

AST · строки 180–184

```
182 Вызывает UpdateRenderElement()
183 Возвращает PixelMapRenderElement.ToSharedRef()
```

<a id="sym-872936"></a>

## UDMXPixelMappingMatrixCellComponent::UpdateRenderElement

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 186 · function

```
void UDMXPixelMappingMatrixCellComponent::UpdateRenderElement()
```

AST · строки 186–226

```
188 Объявляет — using namespace UE::DMXPixelMapping::Rendering;
190 Объявляет — UDMXPixelMappingMatrixComponent* MatrixComponent = Cast<UDMXPixelMappingMatrixComponent>(GetParent());
191 Если (!MatrixComponent)
193   Завершает вызов без значения
196 Объявляет — const UDMXPixelMappingRendererComponent* RendererComponent = GetRendererComponent();
197 Объявляет — const UTexture* InputTexture = RendererComponent ? RendererComponent->GetRenderedInputTexture() : nullptr;
198 Объявляет — const double InputTextureWidth = InputTexture ? InputTexture->GetSurfaceWidth() : 1.0;
199 Объявляет — const double InputTextureHeight = InputTexture ? InputTexture->GetSurfaceHeight() : 1.0;
201 Объявляет — FPixelMapRenderElementParameters Parameters;
202 Записывает в Parameters.UV значение FVector2D(GetPosition().X / InputTextureWidth, GetPosition().Y / InputTextureHeight)
203 Записывает в Parameters.UVSize значение FVector2D(GetSize().X / InputTextureWidth, GetSize().Y / InputTextureHeight)
205 Объявляет — FVector2D A;
206 Объявляет — FVector2D B;
207 Объявляет — FVector2D C;
208 Объявляет — FVector2D D;
209 Вызывает GetEdges(A, B, C, D)
211 Записывает в Parameters.UVTopLeftRotated значение FVector2D(A.X / InputTextureWidth, A.Y / InputTextureHeight)
212 Записывает в Parameters.UVTopRightRotated значение FVector2D(B.X / InputTextureWidth, B.Y / InputTextureHeight)
214 Записывает в Parameters.Rotation значение GetRotation()
215 Записывает в Parameters.CellBlendingQuality значение MatrixComponent->CellBlendingQuality
216 Записывает в Parameters.bStaticCalculateUV значение true
218 Если (!PixelMapRenderElement.IsValid())
220   Записывает в PixelMapRenderElement значение MakeShared<FPixelMapRenderElement>(Parameters)
222 Иначе
224   Вызывает PixelMapRenderElement->SetParameters(Parameters)
```

<a id="sym-872937"></a>

## UDMXPixelMappingMatrixCellComponent::GetRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 228 · function

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingMatrixCellComponent::GetRendererComponent() const
```

AST · строки 228–238

```
230 Цикл — for (UDMXPixelMappingBaseComponent* ParentComponent = GetParent(); ParentComponent; ParentComponent = ParentComponent->GetParent())
232   Если (UDMXPixelMappingRendererComponent* RendererComponent = Cast<UDMXPixelMappingRendererComponent>(ParentComponent))
234     Возвращает RendererComponent
237 Возвращает nullptr
```

<a id="sym-872938"></a>

## UDMXPixelMappingMatrixCellComponent::GetPixelMapColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixCellComponent.cpp, строка 240 · function

```
FLinearColor UDMXPixelMappingMatrixCellComponent::GetPixelMapColor() const
```

Возвращает результат PixelMapRenderElement->GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает PixelMapRenderElement->GetColor()
```

<a id="sym-872939"></a>

## UDMXPixelMappingMatrixComponent::UDMXPixelMappingMatrixComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 31 · function

```
UDMXPixelMappingMatrixComponent::UDMXPixelMappingMatrixComponent()
```

AST · строки 31–48

```
33 Записывает в ColorSpaceClass значение UDMXPixelMappingColorSpace_RGBCMY::StaticClass()
34 Записывает в ColorSpace значение CreateDefaultSubobject<UDMXPixelMappingColorSpace_RGBCMY>("ColorSpace")
36 Записывает в SizeX значение 32.f
37 Записывает в SizeY значение 32.f
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
40   Записывает в bExpanded значение false
43   Записывает в ColorMode_DEPRECATED значение EDMXColorMode::CM_RGB
44   Вызывает AttributeR_DEPRECATED.SetFromName("Red")
45   Вызывает AttributeG_DEPRECATED.SetFromName("Green")
46   Вызывает AttributeB_DEPRECATED.SetFromName("Blue")
```

<a id="sym-872940"></a>

## UDMXPixelMappingMatrixComponent::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 50 · function

```
void UDMXPixelMappingMatrixComponent::Serialize(FArchive & Ar)
```

AST · строки 50–94

```
52 Вызывает Super::Serialize(Ar)
54 Ветка препроцессора — #if WITH_EDITOR
55   Вызывает Ar.UsingCustomVersion(FDMXPixelMappingMainStreamObjectVersion::GUID)
56   Если (Ar.IsLoading())
58     Если (Ar.CustomVer(FDMXPixelMappingMainStreamObjectVersion::GUID) < FDMXPixelMappingMainStreamObjectVersion::ChangePixelMappingMatrixComponentToFixturePatchReference)
61       Вызывает FixturePatchRef.SetEntity(FixturePatchMatrixRef_DEPRECATED.GetFixturePatch())
64     Если (Ar.CustomVer(FDMXPixelMappingMainStreamObjectVersion::GUID) < FDMXPixelMappingMainStreamObjectVersion::UseDMXPixelMappingColorSpace)
67       Если (!ensureMsgf(ColorSpace, TEXT("Missing default Subobject ColorSpace")))
69         Записывает в ColorSpace значение NewObject<UDMXPixelMappingColorSpace_RGBCMY>(this, "ColorSpace")
71       Объявляет — UDMXPixelMappingColorSpace_RGBCMY* ColorSpace_RGBCMY = Cast<UDMXPixelMappingColorSpace_RGBCMY>(ColorSpace);
73       Если (ColorMode_DEPRECATED == EDMXColorMode::CM_Monochrome)
75         Записывает в ColorSpace_RGBCMY->LuminanceAttribute значение MonochromeIntensity_DEPRECATED
76         Записывает в ColorSpace_RGBCMY->RedAttribute значение FDMXAttributeName(NAME_None)
77         Записывает в ColorSpace_RGBCMY->GreenAttribute значение FDMXAttributeName(NAME_None)
78         Записывает в ColorSpace_RGBCMY->BlueAttribute значение FDMXAttributeName(NAME_None)
80       Иначе
82         Записывает в ColorSpace_RGBCMY->bSendCyan значение AttributeRInvert_DEPRECATED
83         Записывает в ColorSpace_RGBCMY->bSendMagenta значение AttributeGInvert_DEPRECATED
84         Записывает в ColorSpace_RGBCMY->bSendYellow значение AttributeBInvert_DEPRECATED
85         Записывает в ColorSpace_RGBCMY->RedAttribute значение AttributeR_DEPRECATED
86         Записывает в ColorSpace_RGBCMY->GreenAttribute значение AttributeG_DEPRECATED
87         Записывает в ColorSpace_RGBCMY->BlueAttribute значение AttributeB_DEPRECATED
88         Записывает в ColorSpace_RGBCMY->LuminanceType значение EDMXPixelMappingLuminanceType_RGBCMY::None
89         Записывает в ColorSpace_RGBCMY->LuminanceAttribute значение FDMXAttributeName(NAME_None)
```

<a id="sym-872941"></a>

## UDMXPixelMappingMatrixComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 96 · function

```
void UDMXPixelMappingMatrixComponent::PostLoad()
```

AST · строки 96–129

```
98 Вызывает Super::PostLoad()
100 Если (IsTemplate())
102   Завершает вызов без значения
106 Цикл — for (int32 IndexModulator = 0; Modulators.IsValidIndex(IndexModulator); )
108   Если (Modulators[IndexModulator])
110     Вызывает ModulatorClasses.Add(Modulators[IndexModulator]->GetClass())
111     Операция — IndexModulator++
113   Иначе
115     Вызывает Modulators.RemoveAt(IndexModulator)
116     Если (!Modulators.IsValidIndex(IndexModulator++))
119       Выходит из ближайшего цикла или switch — break;
125 Если (ensureMsgf(ColorSpace, TEXT("Unexpected invalid Color Space in Pixel Mapping Fixture Group Item %s."), *GetName()))
127   Записывает в ColorSpaceClass значение ColorSpace->GetClass()
```

<a id="sym-872942"></a>

## UDMXPixelMappingMatrixComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 131 · function

```
void UDMXPixelMappingMatrixComponent::PostInitProperties()
```

AST · строки 131–143

```
133 Вызывает Super::PostInitProperties()
135 Если (IsTemplate())
137   Завершает вызов без значения
141 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddUObject(this, &UDMXPixelMappingMatrixComponent::OnFixtureTypeChanged)
142 Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddUObject(this, &UDMXPixelMappingMatrixComponent::OnFixturePatchChanged)
```

<a id="sym-872943"></a>

## UDMXPixelMappingMatrixComponent::LogInvalidProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 145 · function

```
void UDMXPixelMappingMatrixComponent::LogInvalidProperties()
```

AST · строки 145–168

```
147 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
148 Если (IsValid(FixturePatch))
150   Объявляет — const FDMXFixtureMode* ModePtr = FixturePatch->GetActiveMode();
151   Если (!ModePtr)
153     Вызывает UE_LOGF(LogDMXPixelMappingRuntime, Warning, "%ls has no valid Active Mode set. %ls will not receive DMX.", *FixturePatch->GetDisplayName(), *GetName())
155   Иначе
155     Если (!FixturePatch->GetFixtureType())
157       Вызывает UE_LOGF(LogDMXPixelMappingRuntime, Warning, "%ls has no valid Fixture Type set. %ls will not receive DMX.", *FixturePatch->GetDisplayName(), *GetName())
159     Иначе
159       Если (Children.Num() != ModePtr->FixtureMatrixConfig.XCells * ModePtr->FixtureMatrixConfig.YCells)
161         Вызывает UE_LOGF(LogDMXPixelMappingRuntime, Warning, "Number of cells in %ls no longer matches %ls. %ls will not function properly.", *GetName(), *FixturePatch->GetFixtureType()->Name, *GetName())
164 Иначе
166   Вызывает UE_LOGF(LogDMXPixelMappingRuntime, Warning, "%ls has no valid Fixture Patch set.", *GetName())
```

<a id="sym-872944"></a>

## UDMXPixelMappingMatrixComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 171 · function

```
void UDMXPixelMappingMatrixComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 171–196

```
176 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
178 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
179 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingMatrixComponent, ColorSpaceClass))
181   Если (ensureAlwaysMsgf(ColorSpaceClass, TEXT("Color Space Class was set to nullptr. This is not supported.")))
183     Записывает в ColorSpace значение NewObject<UDMXPixelMappingColorSpace>(this, ColorSpaceClass)
186 Иначе
186   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingMatrixComponent, FixturePatchRef) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingMatrixComponent, CoordinateGrid) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingMatrixComponent, bInvertCellsX) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingMatrixComponent, bInvertCellsY) || PropertyName == GET_MEMBER_NAME_CHECKED(FDMXEntityReference, DMXLibrary))
192     Вызывает HandleMatrixChanged()
195 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872945"></a>

## UDMXPixelMappingMatrixComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 200 · function

```
void UDMXPixelMappingMatrixComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 200–206

```
202 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
205 Вызывает FDMXPixelMappingRuntimeUtils::HandleModulatorPropertyChange(this, PropertyChangedChainEvent, ModulatorClasses, MutableView(Modulators))
```

<a id="sym-872946"></a>

## UDMXPixelMappingMatrixComponent::GetPaletteCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 210 · function

```
const FText UDMXPixelMappingMatrixComponent::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-872947"></a>

## UDMXPixelMappingMatrixComponent::IsOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 216 · function

```
bool UDMXPixelMappingMatrixComponent::IsOverParent() const
```

AST · строки 216–234

```
218 Если (UDMXPixelMappingFixtureGroupComponent* Parent = Cast<UDMXPixelMappingFixtureGroupComponent>(GetParent()))
220   Объявляет — FVector2D A;
221   Объявляет — FVector2D B;
222   Объявляет — FVector2D C;
223   Объявляет — FVector2D D;
224   Вызывает CachedGeometry.GetEdgesAbsolute(A, B, C, D)
226   Возвращает Parent->IsOverPosition(A) && Parent->IsOverPosition(B) && Parent->IsOverPosition(C) && Parent->IsOverPosition(D)
233 Возвращает false
```

<a id="sym-872948"></a>

## UDMXPixelMappingMatrixComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 236 · function

```
const FName & UDMXPixelMappingMatrixComponent::GetNamePrefix()
```

Границы Ctags · строки 236–240

```
238 Объявляет — static FName NamePrefix = TEXT("Matrix");
239 Возвращает NamePrefix
```

<a id="sym-872949"></a>

## UDMXPixelMappingMatrixComponent::ResetDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 242 · function

```
void UDMXPixelMappingMatrixComponent::ResetDMX(EDMXPixelMappingResetDMXMode ResetMode)
```

AST · строки 242–257

```
244 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
246 Если (FixturePatch)
248   Если (ResetMode == EDMXPixelMappingResetDMXMode::SendZeroValues)
250     Вызывает FixturePatch->SendZeroValues()
252   Иначе
252     Если (ResetMode == EDMXPixelMappingResetDMXMode::SendDefaultValues)
254       Вызывает FixturePatch->SendDefaultValues()
```

<a id="sym-872950"></a>

## UDMXPixelMappingMatrixComponent::SendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 259 · function

```
void UDMXPixelMappingMatrixComponent::SendDMX()
```

AST · строки 259–356

```
261 Если (!ensureMsgf(ColorSpace, TEXT("Invalid color space in Pixel Mapping Matrix Component '%s'"), *GetName()))
263   Завершает вызов без значения
266 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
267 Объявляет — const FDMXFixtureMode* ActiveModePtr = FixturePatch ? FixturePatch->GetActiveMode() : nullptr;
268 Если (FixturePatch && ActiveModePtr && ActiveModePtr->bFixtureMatrixEnabled)
270   Объявляет — TArray<UDMXPixelMappingMatrixCellComponent*> CellComponents;
271   Вызывает Algo::TransformIf(Children, CellComponents, [](UDMXPixelMappingBaseComponent* BaseComponent) { return BaseComponent != nullptr; }, [](UDMXPixelMappingBaseComponent* BaseComponent) { return Cast<UDMXPixelMappingMatrixCellComponent>(BaseComponent); })
280   Вызывает Algo::SortBy(CellComponents, [ActiveModePtr](UDMXPixelMappingMatrixCellComponent* Component) { // Sort by cell ID return Component->CellID; })
287   Объявляет — TArray<FDMXNormalizedAttributeValueMap> AttributeToValueMapArray;
288   Вызывает AttributeToValueMapArray.Reserve(CellComponents.Num())
289   Вызывает Algo::Transform(CellComponents, AttributeToValueMapArray, [this](UDMXPixelMappingMatrixCellComponent* CellComponent) { // Get the color data from the rendered component ColorSpace->SetRGBA(CellComponent->GetPixelMapColor()); FDMXNormalizedAttributeValueMap MapStruct; MapStruct.Map = ColorSpace->GetAttributeNameToValueMap(); return MapStruct; })
298   Если (!ensureMsgf(AttributeToValueMapArray.Num() == CellComponents.Num(), TEXT("Mismatch num cell attributes and num attribute to value maps. Cannot send DMX for Matrix Component %s"), *GetName()))
300     Завершает вызов без значения
304   Перебор — for (UDMXModulator* Modulator : Modulators)
306     Вызывает Modulator->ModulateMatrix(FixturePatch, AttributeToValueMapArray, AttributeToValueMapArray)
310   Объявляет — const int32 MatrixStartingChannel = FixturePatch->GetStartingChannel() + ActiveModePtr->FixtureMatrixConfig.FirstCellChannel - 1;
311   Объявляет — const int32 MatrixCellSize = ActiveModePtr->FixtureMatrixConfig.GetNumChannels();
313   Объявляет — int32 ChannelOffset = 0;
314   Объявляет — TMap<int32, uint8> ChannelToValueMap;
315   Перебор — for (const FDMXNormalizedAttributeValueMap& AttributeToValueMap : AttributeToValueMapArray)
317     Перебор — for (const FDMXFixtureCellAttribute& CellAttribute : ActiveModePtr->FixtureMatrixConfig.CellAttributes)
319       Объявляет — const float* ValuePtr = AttributeToValueMap.Map.Find(CellAttribute.Attribute);
320       Если (ValuePtr)
322         Объявляет — const TArray<uint8> Values = FDMXConversions::NormalizedDMXValueToByteArray(*ValuePtr, CellAttribute.DataType, CellAttribute.bUseLSBMode);
323         Цикл — for (int32 ValueIndex = 0; ValueIndex < Values.Num(); ValueIndex++)
325           Объявляет — const int32 Channel = MatrixStartingChannel + ChannelOffset + ValueIndex;
326           Вызывает ChannelToValueMap.Add(Channel, Values[ValueIndex])
330       Обновляет ChannelOffset операцией += с CellAttribute.GetNumChannels()
335   Объявляет — TMap<FDMXAttributeName, float> ModulatorGeneratedAttributeValueMap;
336   Перебор — for (UDMXModulator* Modulator : Modulators)
338     Вызывает Modulator->Modulate(FixturePatch, ModulatorGeneratedAttributeValueMap, ModulatorGeneratedAttributeValueMap)
340   Перебор — for (const TTuple<FDMXAttributeName, float>& AttributeValuePair : ModulatorGeneratedAttributeValueMap)
342     Вызывает FDMXPixelMappingRuntimeUtils::ConvertNormalizedAttributeValueToChannelValue(FixturePatch, AttributeValuePair.Key, AttributeValuePair.Value, ChannelToValueMap)
346   Если (UDMXLibrary* Library = FixturePatch->GetParentLibrary())
348     Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(GetOutermost()->GetFName())
349     Вызывает UE_DMX_SCOPED_TRACE_SENDDMX(Library->GetFName())
350     Перебор — for (const FDMXOutputPortSharedRef& OutputPort : Library->GetOutputPorts())
352       Вызывает OutputPort->SendDMX(FixturePatch->GetUniverseID(), ChannelToValueMap)
```

<a id="sym-872951"></a>

## UDMXPixelMappingMatrixComponent::SendDMX::__anon01a7a0ea0102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 273 · function

```
UDMXPixelMappingMatrixComponent::SendDMX::__anon01a7a0ea0102(UDMXPixelMappingBaseComponent* BaseComponent)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — []
274 Возвращает BaseComponent != nullptr
```

<a id="sym-872952"></a>

## UDMXPixelMappingMatrixComponent::SendDMX::__anon01a7a0ea0202

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 277 · function

```
UDMXPixelMappingMatrixComponent::SendDMX::__anon01a7a0ea0202(UDMXPixelMappingBaseComponent* BaseComponent)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — []
278 Возвращает Cast<UDMXPixelMappingMatrixCellComponent>(BaseComponent)
```

<a id="sym-872953"></a>

## UDMXPixelMappingMatrixComponent::SendDMX::__anon01a7a0ea0302

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 281 · function

```
UDMXPixelMappingMatrixComponent::SendDMX::__anon01a7a0ea0302(UDMXPixelMappingMatrixCellComponent* Component)
```

Лямбда AST · строки 281–284

```
280 Захват лямбды — [ActiveModePtr]
283 Возвращает Component->CellID
```

<a id="sym-872954"></a>

## UDMXPixelMappingMatrixComponent::SendDMX::__anon01a7a0ea0402

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 290 · function

```
UDMXPixelMappingMatrixComponent::SendDMX::__anon01a7a0ea0402(UDMXPixelMappingMatrixCellComponent* CellComponent)
```

Лямбда AST · строки 290–297

```
289 Захват лямбды — [this]
292 Вызывает ColorSpace->SetRGBA(CellComponent->GetPixelMapColor())
294 Объявляет — FDMXNormalizedAttributeValueMap MapStruct;
295 Записывает в MapStruct.Map значение ColorSpace->GetAttributeNameToValueMap()
296 Возвращает MapStruct
```

<a id="sym-872955"></a>

## UDMXPixelMappingMatrixComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 358 · function

```
bool UDMXPixelMappingMatrixComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

AST · строки 358–369

```
360 Если (const UDMXPixelMappingFixtureGroupComponent* FixtureGroupComponent = Cast<UDMXPixelMappingFixtureGroupComponent>(Component))
362   Если (FixtureGroupComponent->DMXLibrary == FixturePatchRef.DMXLibrary)
364     Возвращает true
368 Возвращает false
```

<a id="sym-872956"></a>

## UDMXPixelMappingMatrixComponent::GetUserName

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 371 · function

```
FString UDMXPixelMappingMatrixComponent::GetUserName() const
```

AST · строки 371–382

```
373 Объявляет — const UDMXEntityFixturePatch* Patch = FixturePatchRef.GetFixturePatch();
374 Если (Patch && UserName.IsEmpty())
376   Возвращает FString::Printf(TEXT("%s"), *Patch->GetDisplayName())
378 Иначе
380   Возвращает UserName
```

<a id="sym-872957"></a>

## UDMXPixelMappingMatrixComponent::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 384 · function

```
void UDMXPixelMappingMatrixComponent::SetPosition(const FVector2D & NewPosition)
```

AST · строки 384–397

```
386 Записывает в PositionX значение NewPosition.X
387 Записывает в PositionY значение NewPosition.Y
389 Объявляет — const FVector2D Translation = CachedGeometry.SetPositionAbsolute(NewPosition);
390 Вызывает CachedGeometry.PropagonatePositionChangesToChildren(Translation)
392 Ветка препроцессора — #if WITH_EDITOR
393   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
396 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872958"></a>

## UDMXPixelMappingMatrixComponent::SetPositionRotated

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 399 · function

```
void UDMXPixelMappingMatrixComponent::SetPositionRotated(FVector2D NewRotatedPosition)
```

AST · строки 399–413

```
401 Объявляет — const FVector2D Translation = CachedGeometry.SetPositionRotatedAbsolute(NewRotatedPosition);
403 Записывает в PositionX значение CachedGeometry.GetPositionAbsolute().X
404 Записывает в PositionY значение CachedGeometry.GetPositionAbsolute().Y
406 Вызывает CachedGeometry.PropagonatePositionChangesToChildren(Translation)
408 Ветка препроцессора — #if WITH_EDITOR
409   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
412 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872959"></a>

## UDMXPixelMappingMatrixComponent::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 415 · function

```
void UDMXPixelMappingMatrixComponent::SetSize(const FVector2D & NewSize)
```

AST · строки 415–431

```
417 Записывает в SizeX значение NewSize.X
418 Записывает в SizeY значение NewSize.Y
420 Объявляет — FVector2D DeltaSize;
421 Объявляет — FVector2D DeltaPosition;
422 Вызывает CachedGeometry.SetSizeAbsolute(NewSize, DeltaSize, DeltaPosition)
426 Вызывает SetPosition(CachedGeometry.GetPositionAbsolute())
428 Вызывает CachedGeometry.PropagonateSizeChangesToChildren(DeltaSize, DeltaPosition)
430 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872960"></a>

## UDMXPixelMappingMatrixComponent::SetRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 433 · function

```
void UDMXPixelMappingMatrixComponent::SetRotation(double NewRotation)
```

AST · строки 433–445

```
435 Записывает в Rotation значение NewRotation
437 Объявляет — const double DeltaRotation = CachedGeometry.SetRotationAbsolute(NewRotation);
438 Вызывает CachedGeometry.PropagonateRotationChangesToChildren(DeltaRotation)
440 Ветка препроцессора — #if WITH_EDITOR
441   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
444 Вызывает InvalidatePixelMapRenderer()
```

<a id="sym-872961"></a>

## UDMXPixelMappingMatrixComponent::RenderWithInputAndSendDMX

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 448 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDMXPixelMappingMatrixComponent::RenderWithInputAndSendDMX()
```

Передаёт управление RenderAndSendDMX без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 448–452

```
451 Вызывает RenderAndSendDMX()
```

<a id="sym-872962"></a>

## UDMXPixelMappingMatrixComponent::HandleMatrixChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 455 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDMXPixelMappingMatrixComponent::HandleMatrixChanged()
```

AST с фрагментами · строки 455–531

```
457 Объявляет — UDMXPixelMapping* PixelMapping = GetPixelMapping();
458 Объявляет — UDMXPixelMappingRootComponent* RootComponent = PixelMapping ? PixelMapping->GetRootComponent() : nullptr;
459 Если (!RootComponent)
462   Завершает вызов без значения
465 Объявляет — const double RestoreRotation = GetRotation();
466 Вызывает SetRotation(0.0)
467 Записывает в CoordinateGrid значение 0
470 Перебор — for (UDMXPixelMappingBaseComponent* Child : TArray<UDMXPixelMappingBaseComponent*>(Children))
472   Вызывает RemoveChild(Child)
475 Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch();
476 Объявляет — UDMXEntityFixtureType* FixtureType = FixturePatch ? FixturePatch->GetFixtureType() : nullptr;
477 Объявляет — const FDMXFixtureMode* ModePtr = FixturePatch ? FixturePatch->GetActiveMode() : nullptr;
478 Если (FixturePatch && FixtureType && ModePtr && ModePtr->bFixtureMatrixEnabled)
480   Объявляет — TArray<FDMXCell> MatrixCells;
481   Если (FixturePatch->GetAllMatrixCells(MatrixCells))
483     Записывает в Distribution значение ModePtr->FixtureMatrixConfig.PixelMappingDistribution
484     Записывает в CoordinateGrid значение FIntPoint(ModePtr->FixtureMatrixConfig.XCells, ModePtr->FixtureMatrixConfig.YCells)
486     Перебор — for (const FDMXCell& Cell : MatrixCells)
488       Объявляет — TSharedPtr<FDMXPixelMappingComponentTemplate> ComponentTemplate = MakeShared<FDMXPixelMappingComponentTemplate>(UDMXPixelMappingMatrixCellComponent::StaticClass());
489       Объявляет — UDMXPixelMappingMatrixCellComponent* Component = ComponentTemplate->CreateComponent<UDMXPixelMappingMatrixCellComponent>(RootComponent);
491       Записывает в Component->CellID значение Cell.CellID
492       Вызывает Component->SetCellCoordinate(Cell.Coordinate)
494       Вызывает AddChild(Component)
500 Записывает в CellSize значение FVector2D::ZeroVector
501 Если (CoordinateGrid.X > 0 && CoordinateGrid.Y > 0)
503   Записывает в CellSize значение FVector2D(GetSize().X / CoordinateGrid.X, GetSize().Y / CoordinateGrid.Y)
506 Объявляет — auto InvertCellsIfRequiredLambda = [this](FIntPoint CellCoordinate) { CellCoordinate.X = bInvertCellsX ? FMath::Abs(CellCoordinate.X - CoordinateGrid.X) - 1 : CellCoordinate.X; CellCoordinate.Y = bInvertCellsY ? FMath::Abs(CellCoordinate.Y - CoordinateGrid.Y) - 1 : CellCoordinate.Y; return CellCoordinate; };
513 Объявляет — constexpr bool bUpdateSizeRecursive = false;
514 Вызывает ForEachChildOfClass<UDMXPixelMappingMatrixCellComponent>([this, &InvertCellsIfRequiredLambda](UDMXPixelMappingMatrixCellComponent* ChildComponent) { ChildComponent->SetRotation(GetRotation()); ChildComponent->SetSize(CellSize); const FIntPoint CellCoordinate = InvertCellsIfRequiredLambda(ChildComponent->GetCellCoordinate()); ChildComponent->SetPosition(GetPosition() + FVector2D(CellSize * CellCoordinate)); }, bUpdateSizeRecursive)
524 Вызывает SetRotation(RestoreRotation)
526 Вызывает InvalidatePixelMapRenderer()
528 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GetOnMatrixChanged().Broadcast(PixelMapping, this);
530 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-872963"></a>

## UDMXPixelMappingMatrixComponent::HandleMatrixChanged::__anon01a7a0ea0502

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 507 · function

```
UDMXPixelMappingMatrixComponent::HandleMatrixChanged::__anon01a7a0ea0502(FIntPoint CellCoordinate)
```

Лямбда AST · строки 507–511

```
506 Захват лямбды — [this]
508 Записывает в CellCoordinate.X значение bInvertCellsX ? FMath::Abs(CellCoordinate.X - CoordinateGrid.X) - 1 : CellCoordinate.X
509 Записывает в CellCoordinate.Y значение bInvertCellsY ? FMath::Abs(CellCoordinate.Y - CoordinateGrid.Y) - 1 : CellCoordinate.Y
510 Возвращает CellCoordinate
```

<a id="sym-872964"></a>

## UDMXPixelMappingMatrixComponent::HandleMatrixChanged::__anon01a7a0ea0602

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 515 · function

```
UDMXPixelMappingMatrixComponent::HandleMatrixChanged::__anon01a7a0ea0602(UDMXPixelMappingMatrixCellComponent* ChildComponent)
```

Лямбда AST · строки 515–521

```
514 Захват лямбды — [this, &InvertCellsIfRequiredLambda]
516 Вызывает ChildComponent->SetRotation(GetRotation())
517 Вызывает ChildComponent->SetSize(CellSize)
519 Объявляет — const FIntPoint CellCoordinate = InvertCellsIfRequiredLambda(ChildComponent->GetCellCoordinate());
520 Вызывает ChildComponent->SetPosition(GetPosition() + FVector2D(CellSize * CellCoordinate))
```

<a id="sym-872965"></a>

## UDMXPixelMappingMatrixComponent::QueueDownsample

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 533 · function

```
void UDMXPixelMappingMatrixComponent::QueueDownsample()
```

AST с фрагментами · строки 533–544

```
536 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ForEachChild([&](UDMXPixelMappingBaseComponent* InComponent) { if (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent)) { Component->QueueDownsample(); } }, false);
543 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-872966"></a>

## UDMXPixelMappingMatrixComponent::QueueDownsample::__anon01a7a0ea0702

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 537 · function

```
UDMXPixelMappingMatrixComponent::QueueDownsample::__anon01a7a0ea0702(UDMXPixelMappingBaseComponent* InComponent)
```

Лямбда AST · строки 537–542

```
537 Захват лямбды — [&]
538 Если (UDMXPixelMappingOutputComponent* Component = Cast<UDMXPixelMappingOutputComponent>(InComponent))
540   Вызывает Component->QueueDownsample()
```

<a id="sym-872967"></a>

## UDMXPixelMappingMatrixComponent::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 546 · function

```
void UDMXPixelMappingMatrixComponent::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

AST · строки 546–557

```
548 Если (UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch())
550   Если (FixturePatch->GetFixtureType() == FixtureType)
552     Вызывает HandleMatrixChanged()
554     Вызывает LogInvalidProperties()
```

<a id="sym-872968"></a>

## UDMXPixelMappingMatrixComponent::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingMatrixComponent.cpp, строка 559 · function

```
void UDMXPixelMappingMatrixComponent::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 559–567

```
561 Если (FixturePatch && FixturePatch == FixturePatchRef.GetEntity())
563   Вызывает HandleMatrixChanged()
565   Вызывает LogInvalidProperties()
```

<a id="sym-872969"></a>

## UDMXPixelMappingOutputComponent::UDMXPixelMappingOutputComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 13 · function

```
UDMXPixelMappingOutputComponent::UDMXPixelMappingOutputComponent()
```

AST · строки 13–23

```
15 Ветка препроцессора — #if WITH_EDITOR
16   Записывает в bLockInDesigner значение false
17   Записывает в bVisibleInDesigner значение true
18   Записывает в ZOrder значение 0
22 Вызывает CachedGeometry.Initialize(this, FVector2D(PositionX, PositionY), FVector2D(SizeX, SizeY), Rotation)
```

<a id="sym-872970"></a>

## UDMXPixelMappingOutputComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 25 · function

```
void UDMXPixelMappingOutputComponent::PostInitProperties()
```

AST · строки 25–32

```
27 Вызывает Super::PostInitProperties()
29 Ветка препроцессора — #if WITH_EDITOR
30   Записывает в EditorPositionWithRotation значение GetPosition()
```

<a id="sym-872971"></a>

## UDMXPixelMappingOutputComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 34 · function

```
void UDMXPixelMappingOutputComponent::PostLoad()
```

AST · строки 34–44

```
36 Вызывает Super::PostLoad()
39 Вызывает CachedGeometry.Initialize(this, FVector2D(PositionX, PositionY), FVector2D(SizeX, SizeY), Rotation)
41 Ветка препроцессора — #if WITH_EDITOR
42   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
```

<a id="sym-872972"></a>

## UDMXPixelMappingOutputComponent::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 47 · function

```
void UDMXPixelMappingOutputComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 47–66

```
49 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
51 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
52 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
53 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, EditorPositionWithRotation))
55   Вызывает SetPositionRotated(EditorPositionWithRotation)
57 Иначе
57   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, SizeX) || PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, SizeY))
60     Вызывает SetSize(FVector2D(SizeX, SizeY))
62   Иначе
62     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDMXPixelMappingOutputComponent, Rotation))
64       Вызывает SetRotation(Rotation)
```

<a id="sym-872973"></a>

## UDMXPixelMappingOutputComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 69 · function

```
bool UDMXPixelMappingOutputComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-872974"></a>

## UDMXPixelMappingOutputComponent::GetPaletteCategory

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 75 · function

```
const FText UDMXPixelMappingOutputComponent::GetPaletteCategory()
```

AST · строки 75–80

```
77 Вызывает ensureMsgf(false, TEXT("You must implement GetPaletteCategory() in your child class"))
79 Возвращает LOCTEXT("Uncategorized", "Uncategorized")
```

<a id="sym-872975"></a>

## UDMXPixelMappingOutputComponent::IsVisible

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 84 · function

```
bool UDMXPixelMappingOutputComponent::IsVisible() const
```

AST · строки 84–89

```
86 Объявляет — const bool bAssignedToParent = GetParent() && GetParent()->Children.Contains(this);
88 Возвращает bVisibleInDesigner && bAssignedToParent
```

<a id="sym-872976"></a>

## UDMXPixelMappingOutputComponent::SetZOrder

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 93 · function

```
void UDMXPixelMappingOutputComponent::SetZOrder(int32 NewZOrder)
```

Выполняет присваивание ZOrder из NewZOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в ZOrder значение NewZOrder
```

<a id="sym-872977"></a>

## UDMXPixelMappingOutputComponent::GetEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 100 · function

```
FLinearColor UDMXPixelMappingOutputComponent::GetEditorColor() const
```

AST с фрагментами · строки 100–106

```
102 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // EditorColor should not be publicly accessed. However it is ok to access it here. return EditorColor;
105 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-872978"></a>

## UDMXPixelMappingOutputComponent::IsOverParent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 109 · function

```
bool UDMXPixelMappingOutputComponent::IsOverParent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–114

```
113 Возвращает true
```

<a id="sym-872979"></a>

## UDMXPixelMappingOutputComponent::IsOverPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 116 · function

```
bool UDMXPixelMappingOutputComponent::IsOverPosition(const FVector2D & OtherPosition) const
```

AST · строки 116–138

```
118 Объявляет — FVector2D A;
119 Объявляет — FVector2D B;
120 Объявляет — FVector2D C;
121 Объявляет — FVector2D D;
122 Вызывает CachedGeometry.GetEdgesAbsolute(A, B, C, D)
124 Объявляет — const FVector2D AM = OtherPosition - A;
125 Объявляет — const FVector2D AB = B - A;
126 Объявляет — const FVector2D AD = D - A;
128 Объявляет — const double AMDotAB = FVector2D::DotProduct(AM, AB);
129 Объявляет — const double MagnituteSquaredAB = FVector2D::DotProduct(AB, AB);
130 Объявляет — const double AMDotAD = FVector2D::DotProduct(AM, AD);
131 Объявляет — const double MagnituteSquaredAD = FVector2D::DotProduct(AD, AD);
133 Объявляет — constexpr double Tolerance = 0.1;
134 Объявляет — const bool bPointsTowardsRectangleArea = -Tolerance <= AMDotAB && -Tolerance <= AMDotAD;
135 Объявляет — const bool bIsAMSmallerThanSides = AMDotAB <= MagnituteSquaredAB + Tolerance && AMDotAD < MagnituteSquaredAD + Tolerance;
137 Возвращает bPointsTowardsRectangleArea && bIsAMSmallerThanSides
```

<a id="sym-872980"></a>

## UDMXPixelMappingOutputComponent::OverlapsComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 140 · function

```
bool UDMXPixelMappingOutputComponent::OverlapsComponent(UDMXPixelMappingOutputComponent * Other) const
```

AST · строки 140–159

```
143 Если (Other)
145   Объявляет — FVector2D A;
146   Объявляет — FVector2D B;
147   Объявляет — FVector2D C;
148   Объявляет — FVector2D D;
149   Вызывает CachedGeometry.GetEdgesAbsolute(A, B, C, D)
151   Возвращает Other->IsOverPosition(A) || Other->IsOverPosition(B) || Other->IsOverPosition(C) || Other->IsOverPosition(D)
158 Возвращает false
```

<a id="sym-872981"></a>

## UDMXPixelMappingOutputComponent::GetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 161 · function

```
FVector2D UDMXPixelMappingOutputComponent::GetPosition() const
```

Возвращает результат CachedGeometry.GetPositionAbsolute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает CachedGeometry.GetPositionAbsolute()
```

<a id="sym-872982"></a>

## UDMXPixelMappingOutputComponent::SetPosition

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 166 · function

```
void UDMXPixelMappingOutputComponent::SetPosition(const FVector2D & NewPosition)
```

AST · строки 166–176

```
168 Записывает в PositionX значение NewPosition.X
169 Записывает в PositionY значение NewPosition.Y
171 Вызывает CachedGeometry.SetPositionAbsolute(NewPosition)
173 Ветка препроцессора — #if WITH_EDITOR
174   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
```

<a id="sym-872983"></a>

## UDMXPixelMappingOutputComponent::GetPositionRotated

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 178 · function

```
FVector2D UDMXPixelMappingOutputComponent::GetPositionRotated() const
```

Возвращает результат CachedGeometry.GetPositionRotatedAbsolute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает CachedGeometry.GetPositionRotatedAbsolute()
```

<a id="sym-872984"></a>

## UDMXPixelMappingOutputComponent::SetPositionRotated

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 183 · function

```
void UDMXPixelMappingOutputComponent::SetPositionRotated(FVector2D NewRotatedPosition)
```

AST · строки 183–193

```
185 Вызывает CachedGeometry.SetPositionRotatedAbsolute(NewRotatedPosition)
187 Записывает в PositionX значение CachedGeometry.GetPositionAbsolute().X
188 Записывает в PositionY значение CachedGeometry.GetPositionAbsolute().Y
190 Ветка препроцессора — #if WITH_EDITOR
191   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
```

<a id="sym-872985"></a>

## UDMXPixelMappingOutputComponent::GetEdges

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 195 · function

```
void UDMXPixelMappingOutputComponent::GetEdges(FVector2D & A,FVector2D & B,FVector2D & C,FVector2D & D) const
```

Возвращает результат CachedGeometry.GetEdgesAbsolute с аргументами A, B, C, D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает CachedGeometry.GetEdgesAbsolute(A, B, C, D)
```

<a id="sym-872986"></a>

## UDMXPixelMappingOutputComponent::SetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 200 · function

```
void UDMXPixelMappingOutputComponent::SetSize(const FVector2D & NewSize)
```

AST · строки 200–206

```
202 Записывает в SizeX значение NewSize.X
203 Записывает в SizeY значение NewSize.Y
205 Вызывает CachedGeometry.SetSizeAbsolute(NewSize)
```

<a id="sym-872987"></a>

## UDMXPixelMappingOutputComponent::GetSize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 208 · function

```
FVector2D UDMXPixelMappingOutputComponent::GetSize() const
```

Возвращает результат CachedGeometry.GetSizeAbsolute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает CachedGeometry.GetSizeAbsolute()
```

<a id="sym-872988"></a>

## UDMXPixelMappingOutputComponent::SetRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 213 · function

```
void UDMXPixelMappingOutputComponent::SetRotation(double NewRotation)
```

AST · строки 213–222

```
215 Записывает в Rotation значение NewRotation
217 Вызывает CachedGeometry.SetRotationAbsolute(NewRotation)
219 Ветка препроцессора — #if WITH_EDITOR
220   Записывает в EditorPositionWithRotation значение CachedGeometry.GetPositionRotatedAbsolute()
```

<a id="sym-872989"></a>

## UDMXPixelMappingOutputComponent::GetRotation

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 224 · function

```
double UDMXPixelMappingOutputComponent::GetRotation() const
```

Возвращает результат CachedGeometry.GetRotationAbsolute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает CachedGeometry.GetRotationAbsolute()
```

<a id="sym-872990"></a>

## UDMXPixelMappingOutputComponent::InvalidatePixelMapRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 229 · function

```
void UDMXPixelMappingOutputComponent::InvalidatePixelMapRenderer()
```

AST · строки 229–235

```
231 Если (UDMXPixelMappingRendererComponent* RendererComponent = GetRendererComponent())
233   Вызывает RendererComponent->InvalidatePixelMapRenderer()
```

<a id="sym-872991"></a>

## UDMXPixelMappingOutputComponent::FindRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 237 · function

```
UDMXPixelMappingRendererComponent * UDMXPixelMappingOutputComponent::FindRendererComponent() const
```

AST · строки 237–254

```
239 Объявляет — UDMXPixelMappingRendererComponent* ParentRendererComponent = nullptr;
241 Если (GetParent())
243   Цикл — for (UDMXPixelMappingBaseComponent* ParentComponent = GetParent(); ParentComponent; ParentComponent = ParentComponent->GetParent())
245     Записывает в ParentRendererComponent значение Cast<UDMXPixelMappingRendererComponent>(ParentComponent)
246     Если (ParentRendererComponent)
248       Выходит из ближайшего цикла или switch — break;
253 Возвращает ParentRendererComponent
```

<a id="sym-872992"></a>

## UDMXPixelMappingOutputComponent::ZOrderTopmost

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 257 · function

```
void UDMXPixelMappingOutputComponent::ZOrderTopmost()
```

AST · строки 257–294

```
259 Объявляет — UDMXPixelMappingRendererComponent* RendererComponent = FindRendererComponent();
260 Если (!RendererComponent)
262   Завершает вызов без значения
266 Объявляет — constexpr bool bRecursive = true;
268 Объявляет — TArray<UDMXPixelMappingOutputComponent*> AllOutputComoponents;
269 Вызывает RendererComponent->ForEachChildOfClass<UDMXPixelMappingOutputComponent>([&AllOutputComoponents](UDMXPixelMappingOutputComponent* Component) { AllOutputComoponents.Add(Component); }, bRecursive)
273 Вызывает Algo::SortBy(AllOutputComoponents, &UDMXPixelMappingOutputComponent::GetZOrder)
275 Объявляет — int32 NewZOrder = 0;
276 Перебор — for (UDMXPixelMappingOutputComponent* OutputComponent : AllOutputComoponents)
278   Вызывает OutputComponent->SetZOrder(++NewZOrder)
282 Вызывает SetZOrder(++NewZOrder)
283 Перебор — for (UDMXPixelMappingOutputComponent* OutputComponent : AllOutputComoponents)
286   Цикл — for (UDMXPixelMappingBaseComponent* Parent = OutputComponent->GetParent(); Parent; Parent = Parent->GetParent())
288     Если (Parent == this)
290       Вызывает OutputComponent->SetZOrder(++NewZOrder)
```

<a id="sym-872993"></a>

## UDMXPixelMappingOutputComponent::ZOrderTopmost::__anon9f050ac60102

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputComponent.cpp, строка 270 · function

```
UDMXPixelMappingOutputComponent::ZOrderTopmost::__anon9f050ac60102(UDMXPixelMappingOutputComponent* Component)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [&AllOutputComoponents]
271 Вызывает AllOutputComoponents.Add(Component)
```

<a id="sym-872994"></a>

## UDMXPixelMappingOutputDMXComponent::GetEditorColor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingOutputDMXComponent.cpp, строка 9 · function

```
FLinearColor UDMXPixelMappingOutputDMXComponent::GetEditorColor() const
```

AST с фрагментами · строки 9–23

```
11 Если (bUsePatchColor)
13   Если (const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.GetFixturePatch())
15     Возвращает FixturePatch->EditorColor
19 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Editor color should not be publicly accessed. However it is ok to access it here. return EditorColor;
22 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-872995"></a>

## UDMXPixelMappingRendererComponent::UDMXPixelMappingRendererComponent

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 41 · function

```
UDMXPixelMappingRendererComponent::UDMXPixelMappingRendererComponent()
```

AST · строки 41–58

```
43 Объявляет — static constexpr const TCHAR* UnrealEngineLogoPath = TEXT("Texture2D'/DMXPixelMapping/Textures/T_UnrealEngineLogo.T_UnrealEngineLogo'");
44 Объявляет — ConstructorHelpers::FObjectFinder<UTexture> DefaultTexture(UnrealEngineLogoPath, LOAD_NoWarn);
45 Если (ensureAlwaysMsgf(DefaultTexture.Succeeded(), TEXT("Failed to load Default Texture for Pixel Mapping from '%s'"), UnrealEngineLogoPath))
47   Записывает в InputTexture значение DefaultTexture.Object
48   Записывает в RendererType значение EDMXPixelMappingRendererType::Texture
51 Записывает в PreprocessRenderer значение CreateDefaultSubobject<UDMXPixelMappingPreprocessRenderer>("PreprocessRenderer")
52 Записывает в PixelMapRenderer значение CreateDefaultSubobject<UDMXPixelMappingPixelMapRenderer>("PixelMapRenderer")
54 Записывает в Brightness значение 1.0f
56 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentAdded().AddUObject(this, &UDMXPixelMappingRendererComponent::OnComponentAddedOrRemoved)
57 Вызывает UDMXPixelMappingBaseComponent::GetOnComponentRemoved().AddUObject(this, &UDMXPixelMappingRendererComponent::OnComponentAddedOrRemoved)
```

<a id="sym-872996"></a>

## UDMXPixelMappingRendererComponent::GetNamePrefix

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 60 · function

```
const FName & UDMXPixelMappingRendererComponent::GetNamePrefix()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static FName NamePrefix = TEXT("Renderer");
63 Возвращает NamePrefix
```

<a id="sym-872997"></a>

## UDMXPixelMappingRendererComponent::CanBeMovedTo

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 66 · function

```
bool UDMXPixelMappingRendererComponent::CanBeMovedTo(const UDMXPixelMappingBaseComponent * Component) const
```

AST · строки 66–69

```
68 Возвращает Component && Component->GetClass() == UDMXPixelMappingRootComponent::StaticClass()
```

<a id="sym-872998"></a>

## UDMXPixelMappingRendererComponent::PostInitProperties

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 71 · function

```
void UDMXPixelMappingRendererComponent::PostInitProperties()
```

AST · строки 71–79

```
73 Вызывает Super::PostInitProperties()
75 Если (!IsTemplate())
77   Вызывает UpdatePreprocessRenderer()
```

<a id="sym-872999"></a>

## UDMXPixelMappingRendererComponent::Serialize

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 81 · function

```
void UDMXPixelMappingRendererComponent::Serialize(FArchive & Ar)
```

AST · строки 81–94

```
83 Вызывает Super::Serialize(Ar)
85 Вызывает Ar.UsingCustomVersion(FDMXPixelMappingMainStreamObjectVersion::GUID)
86 Если (Ar.IsLoading())
88   Если (Ar.CustomVer(FDMXPixelMappingMainStreamObjectVersion::GUID) < FDMXPixelMappingMainStreamObjectVersion::RendererComponentHoldsLayoutRect)
91     Записывает в bChildrenFollowSize значение false
```

<a id="sym-873000"></a>

## UDMXPixelMappingRendererComponent::PostLoad

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/Private/Components/DMXPixelMappingRendererComponent.cpp, строка 96 · function

```
void UDMXPixelMappingRendererComponent::PostLoad()
```

AST · строки 96–104

```
98 Вызывает Super::PostLoad()
100 Если (!IsTemplate())
102   Вызывает UpdatePreprocessRenderer()
```


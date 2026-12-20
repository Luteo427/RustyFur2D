# Записи 102001–103000

[По модулям](README.md) · [Предыдущий том](symbols-0102.md) · [Следующий том](symbols-0104.md)

<a id="sym-102001"></a>

## SAudioCurveView::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 60 · prototype

```
SAudioCurveView::SLATE_ATTRIBUTE(FText,AdditionalToolTipText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Additional text displayed below the standard tooltip
```

<a id="sym-102002"></a>

## SAudioCurveView::SLATE_EVENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 63 · prototype

```
SAudioCurveView::SLATE_EVENT(FOnScrubPositionChanged,OnScrubPositionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when user clicks/drags on the widget. Only returns when there is a valid crosshair position
```

<a id="sym-102003"></a>

## SAudioCurveView::SLATE_EVENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 66 · prototype

```
SAudioCurveView::SLATE_EVENT(FOnKeyDown,OnKeyDown)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when user presses a key when the widget is in focus
```

<a id="sym-102004"></a>

## SAudioCurveView::SLATE_END_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 68 · prototype

```
SAudioCurveView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-102005"></a>

## SAudioCurveView::SetYValueFormattingOptions

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 77 · prototype

```
void SAudioCurveView::SetYValueFormattingOptions(const FNumberFormattingOptions InValueFormattingOptions)
```

[Разбор связанной реализации](symbols-0101.md#sym-100401)

<a id="sym-102006"></a>

## SAudioCurveView::SetYAxisRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 78 · prototype

```
void SAudioCurveView::SetYAxisRange(const FFloatInterval & InRange)
```

[Разбор связанной реализации](symbols-0101.md#sym-100402)

<a id="sym-102007"></a>

## SAudioCurveView::SetCurvesPointData

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 79 · prototype

```
void SAudioCurveView::SetCurvesPointData(TSharedPtr<TMap<uint64,TArray<FCurvePoint>>> InCurvesPointData)
```

[Разбор связанной реализации](symbols-0101.md#sym-100399)

<a id="sym-102008"></a>

## SAudioCurveView::SetCurvesMetadata

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 80 · prototype

```
void SAudioCurveView::SetCurvesMetadata(TSharedPtr<TMap<uint64,FCurveMetadata>> InMetadataPerCurve)
```

[Разбор связанной реализации](symbols-0101.md#sym-100400)

<a id="sym-102009"></a>

## SAudioCurveView::GetYAxisRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 82 · function

```
FFloatInterval SAudioCurveView::GetYAxisRange() const
```

AST · строки 82–82

```
82 Возвращает YDataRange
```

<a id="sym-102010"></a>

## SAudioCurveView::GetCurveToolTipXValueText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 84 · function

```
FText SAudioCurveView::GetCurveToolTipXValueText() const
```

AST · строки 84–84

```
84 Возвращает CurveToolTipXValueText
```

<a id="sym-102011"></a>

## SAudioCurveView::GetCurveToolTipYValueText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 85 · function

```
FText SAudioCurveView::GetCurveToolTipYValueText() const
```

AST · строки 85–85

```
85 Возвращает CurveToolTipYValueText
```

<a id="sym-102012"></a>

## SAudioCurveView::GetCurveToolTipDisplayNameText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 86 · function

```
FText SAudioCurveView::GetCurveToolTipDisplayNameText() const
```

AST · строки 86–86

```
86 Возвращает CurveToolTipDisplayNameText
```

<a id="sym-102013"></a>

## SAudioCurveView::ValueToLocalY

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 89 · prototype

```
float SAudioCurveView::ValueToLocalY(const FVector2f AllottedLocalSize,const float Value) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100403)

Комментарий исходника

```
Helper functions for converting between widget local Y position and a given data value (within DataRange).
```

<a id="sym-102014"></a>

## SAudioCurveView::LocalYToValue

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 90 · prototype

```
float SAudioCurveView::LocalYToValue(const FVector2f AllottedLocalSize,const float LocalY) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100404)

<a id="sym-102015"></a>

## SAudioCurveView::UpdateYDataRangeFromTimestampRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 93 · prototype

```
void SAudioCurveView::UpdateYDataRangeFromTimestampRange(const double InLowerBoundTimestamp,const double InUpperBoundTimestamp)
```

[Разбор связанной реализации](symbols-0101.md#sym-100395)

<a id="sym-102016"></a>

## SAudioCurveView::ComputeDesiredSize

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 98 · prototype

```
FVector2D SAudioCurveView::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100392)

Комментарий исходника

```
SWidget interface
```

<a id="sym-102017"></a>

## SAudioCurveView::OnPaint

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 99 · prototype

```
int32 SAudioCurveView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100381)

<a id="sym-102018"></a>

## SAudioCurveView::OnPreviewMouseButtonDown

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 100 · prototype

```
FReply SAudioCurveView::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100382)

<a id="sym-102019"></a>

## SAudioCurveView::OnMouseMove

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 101 · prototype

```
FReply SAudioCurveView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100383)

<a id="sym-102020"></a>

## SAudioCurveView::OnMouseButtonUp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 102 · prototype

```
FReply SAudioCurveView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100384)

<a id="sym-102021"></a>

## SAudioCurveView::OnMouseLeave

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 103 · prototype

```
void SAudioCurveView::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100385)

<a id="sym-102022"></a>

## SAudioCurveView::OnPreviewKeyDown

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 104 · prototype

```
FReply SAudioCurveView::OnPreviewKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100386)

<a id="sym-102023"></a>

## SAudioCurveView::SupportsKeyboardFocus

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 105 · function

```
bool SAudioCurveView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-102024"></a>

## SAudioCurveView::PaintCurves

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 107 · prototype

```
int32 SAudioCurveView::PaintCurves(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100408)

<a id="sym-102025"></a>

## SAudioCurveView::PaintGridLines

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 108 · prototype

```
int32 SAudioCurveView::PaintGridLines(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled,const SSimpleTimeSlider::FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100405)

<a id="sym-102026"></a>

## SAudioCurveView::PaintCrosshair

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 109 · prototype

```
int32 SAudioCurveView::PaintCrosshair(const FGeometry & MyGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const SSimpleTimeSlider::FScrubRangeToScreen & RangeToScreen) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100406)

<a id="sym-102027"></a>

## SAudioCurveView::PaintYAxisLabels

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 110 · prototype

```
int32 SAudioCurveView::PaintYAxisLabels(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100407)

<a id="sym-102028"></a>

## SAudioCurveView::UpdateCurveToolTip

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 111 · prototype

```
void SAudioCurveView::UpdateCurveToolTip(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100391)

<a id="sym-102029"></a>

## SAudioCurveView::UpdateYDataRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 112 · prototype

```
void SAudioCurveView::UpdateYDataRange()
```

[Разбор связанной реализации](symbols-0101.md#sym-100393)

<a id="sym-102030"></a>

## SAudioCurveView::CreateCurveTooltip

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 113 · prototype

```
TSharedRef<SToolTip> SAudioCurveView::CreateCurveTooltip()
```

[Разбор связанной реализации](symbols-0101.md#sym-100387)

<a id="sym-102031"></a>

## SAudioCurveView::BroadcastScrubPosition

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioCurveView.h, строка 115 · prototype

```
void SAudioCurveView::BroadcastScrubPosition()
```

[Разбор связанной реализации](symbols-0101.md#sym-100390)

<a id="sym-102032"></a>

## UE::Audio::Insights::SAudioFilterBar::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioFilterBar.h, строка 16 · function

```
UE::Audio::Insights::SAudioFilterBar::SLATE_BEGIN_ARGS(SAudioFilterBar)
```

AST · строки 16–18

```
17 Инициализирует — : _UseSectionsForCategories(true)
18 Пустое тело функции.
```

<a id="sym-102033"></a>

## UE::Audio::Insights::SAudioFilterBar::SLATE_ARGUMENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioFilterBar.h, строка 19 · function

```
UE::Audio::Insights::SAudioFilterBar::SLATE_ARGUMENT(TArray<TSharedRef<FFilterBase<EnumType>>>,CustomFilters)
```

Границы Ctags · строки 19–35

```
26 Объявляет — typename SBasicFilterBar<EnumType>::FArguments Args;
27 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
28 Записывает в Args._CustomFilters значение InArgs._CustomFilters
30 Вызывает SBasicFilterBar<EnumType>::Construct(Args .CanChangeOrientation(false) .FilterBarLayout(EFilterBarLayout::Horizontal) .UseSectionsForCategories(InArgs._UseSectionsForCategories) )
```

<a id="sym-102034"></a>

## UE::Audio::Insights::SAudioFilterBar::DeleteCategory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioFilterBar.h, строка 37 · function

```
void UE::Audio::Insights::SAudioFilterBar::DeleteCategory(const TSharedRef<FFilterCategory> InCategory)
```

AST · строки 37–40

```
39 Вызывает SBasicFilterBar<EnumType>::AllFilterCategories.Remove(InCategory)
```

<a id="sym-102035"></a>

## UE::Audio::Insights::SAudioFilterBar::DeleteFromFilter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioFilterBar.h, строка 42 · function

```
void UE::Audio::Insights::SAudioFilterBar::DeleteFromFilter(const TSharedRef<FFilterBase<EnumType>> InFilter)
```

AST · строки 42–46

```
44 Вызывает SBasicFilterBar<EnumType>::SetFilterCheckState(InFilter, ECheckBoxState::Unchecked)
45 Вызывает SBasicFilterBar<EnumType>::AllFrontendFilters.Remove(InFilter)
```

<a id="sym-102036"></a>

## UE::Audio::Insights::SAudioFilterBar::MakeAddFilterMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioFilterBar.h, строка 49 · function

```
TSharedRef<SWidget> UE::Audio::Insights::SAudioFilterBar::MakeAddFilterMenu()
```

AST · строки 49–85

```
51 Объявляет — TObjectPtr<UToolMenus> ToolsMenus = UToolMenus::Get();
53 Если (ToolsMenus == nullptr)
55   Возвращает SNullWidget::NullWidget
58 Объявляет — const FName FilterMenuName = "FilterBar.FilterMenu";
60 Если (!ToolsMenus->IsMenuRegistered(FilterMenuName))
62   Объявляет — const TObjectPtr<UToolMenu> ToolMenu = ToolsMenus->RegisterMenu(FilterMenuName);
64   Записывает в ToolMenu->bShouldCloseWindowAfterMenuSelection значение true
65   Записывает в ToolMenu->bCloseSelfOnly значение true
67   Вызывает ToolMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (const TObjectPtr<UFilterBarContext> FilterBarContext = InMenu->FindContext<UFilterBarContext>()) { FilterBarContext->PopulateFilterMenu.ExecuteIfBound(InMenu); FilterBarContext->OnExtendAddFilterMenu.ExecuteIfBound(InMenu); } }))
77 Объявляет — TObjectPtr<UFilterBarContext> FilterBarContext = NewObject<UFilterBarContext>();
79 Записывает в FilterBarContext->PopulateFilterMenu значение FOnPopulateAddFilterMenu::CreateSP(this, &SAudioFilterBar::PopulateAddFilterMenu)
80 Записывает в FilterBarContext->OnExtendAddFilterMenu значение SBasicFilterBar<EnumType>::OnExtendAddFilterMenu
82 Объявляет — FToolMenuContext ToolMenuContext(FilterBarContext);
84 Возвращает ToolsMenus->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-102037"></a>

## UE::Audio::Insights::SAudioFilterBar::MakeAddFilterMenu::__anon9c42f2ab0102

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioFilterBar.h, строка 68 · function

```
UE::Audio::Insights::SAudioFilterBar::MakeAddFilterMenu::__anon9c42f2ab0102(UToolMenu* InMenu)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — []
69 Если (const TObjectPtr<UFilterBarContext> FilterBarContext = InMenu->FindContext<UFilterBarContext>())
71   Вызывает FilterBarContext->PopulateFilterMenu.ExecuteIfBound(InMenu)
72   Вызывает FilterBarContext->OnExtendAddFilterMenu.ExecuteIfBound(InMenu)
```

<a id="sym-102038"></a>

## UE::Audio::Insights::SAudioFilterBar::PopulateAddFilterMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioFilterBar.h, строка 87 · function

```
void UE::Audio::Insights::SAudioFilterBar::PopulateAddFilterMenu(UToolMenu * InMenu)
```

AST · строки 87–91

```
89 Вызывает SBasicFilterBar<EnumType>::PopulateCommonFilterSections(InMenu)
90 Вызывает PopulateCustomFilters(InMenu)
```

<a id="sym-102039"></a>

## UE::Audio::Insights::SAudioFilterBar::PopulateCustomFilters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioFilterBar.h, строка 93 · function

```
void UE::Audio::Insights::SAudioFilterBar::PopulateCustomFilters(UToolMenu * InMenu)
```

AST · строки 93–130

```
95 Если (SBasicFilterBar<EnumType>::bUseSectionsForCategories)
97   Перебор — for (const TSharedPtr<FFilterCategory>& Category : SBasicFilterBar<EnumType>::AllFilterCategories)
99     Если (!Category.IsValid())
101       Переходит к следующей итерации — continue;
104     Объявляет — FToolMenuSection& Section = InMenu->AddSection(*Category->Title.ToString(), Category->Title);
106     Перебор — for (const TSharedRef<FFilterBase<EnumType>>& FrontendFilter : SBasicFilterBar<EnumType>::AllFrontendFilters)
108       Если (FrontendFilter->GetCategory() == Category)
110         Вызывает Section.AddMenuEntry( NAME_None, FrontendFilter->GetDisplayName(), FrontendFilter->GetToolTipText(), FSlateStyle::Get().CreateIcon(FrontendFilter->GetIconName()), FUIAction( FExecuteAction::CreateSP(const_cast<SAudioFilterBar*>(this), &SAudioFilterBar::FrontendFilterClicked, FrontendFilter), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SAudioFilterBar::IsFrontendFilterInUse, FrontendFilter)), EUserInterfaceActionType::ToggleButton )
125 Иначе
127   Вызывает SBasicFilterBar<EnumType>::PopulateCustomFilters(InMenu)
```

<a id="sym-102040"></a>

## UE::Audio::Insights::SAudioMeterView::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioMeterView.h, строка 17 · function

```
UE::Audio::Insights::SAudioMeterView::SLATE_BEGIN_ARGS(SAudioMeterView)
```

AST · строки 17–20

```
18 Инициализирует — : _NameText(FText::GetEmpty()) , _NameTextColor(FSlateColor(FColor::White))
20 Пустое тело функции.
```

<a id="sym-102041"></a>

## UE::Audio::Insights::SAudioMeterView::SLATE_ARGUMENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioMeterView.h, строка 21 · prototype

```
UE::Audio::Insights::SAudioMeterView::SLATE_ARGUMENT(FText,NameText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-102042"></a>

## UE::Audio::Insights::SAudioMeterView::SetAudioMeterChannelInfo

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioMeterView.h, строка 27 · prototype

```
void UE::Audio::Insights::SAudioMeterView::SetAudioMeterChannelInfo(const TSharedRef<FAudioMeterInfo> & InAudioMeterInfo)
```

[Разбор связанной реализации](symbols-0101.md#sym-100413)

<a id="sym-102043"></a>

## UE::Audio::Insights::SAudioMeterView::SetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SAudioMeterView.h, строка 28 · prototype

```
void UE::Audio::Insights::SAudioMeterView::SetName(const FText & InName)
```

[Разбор связанной реализации](symbols-0101.md#sym-100414)

<a id="sym-102044"></a>

## UE::Audio::Insights::DECLARE_DELEGATE_RetVal_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 28 · prototype

```
UE::Audio::Insights::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsEntryFilteredOutByText,const FSignalFlowDashboardEntry &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsEntryFilteredOutByText,const FSignalFlowDashboardEntry &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-102045"></a>

## UE::Audio::Insights::DECLARE_DELEGATE_RetVal_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 29 · prototype

```
UE::Audio::Insights::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsInHighlightedPath,const FSignalFlowEntryKey &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsInHighlightedPath,const FSignalFlowEntryKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-102046"></a>

## UE::Audio::Insights::SSignalFlowScrollBox::ResetAnimatingScroll

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 34 · function

```
void UE::Audio::Insights::SSignalFlowScrollBox::ResetAnimatingScroll()
```

AST · строки 34–40

```
36 Если (!bIsScrolling)
38   Записывает в bAnimateScroll значение false
```

<a id="sym-102047"></a>

## UE::Audio::Insights::SSignalFlowGraph::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 46 · function

```
UE::Audio::Insights::SSignalFlowGraph::SLATE_BEGIN_ARGS(SSignalFlowGraph)
```

AST · строки 46–57

```
47 Инициализирует — : _ListSource(nullptr) , _NodeDetailFilterSettings(nullptr) , _GraphJustification(ESignalFlowJustification::Edge) , _ShowNodeDetails(false) , _DisplayAmpPeakInDb(true) , _AnimateWires(true) , _HighlightPathActive(false) , _LargeNodePadding(128.0f) , _SmallNodePadding(8.0f)
56 Пустое тело функции.
```

<a id="sym-102048"></a>

## UE::Audio::Insights::SSignalFlowGraph::SLATE_ARGUMENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 59 · prototype

```
UE::Audio::Insights::SSignalFlowGraph::SLATE_ARGUMENT(TArray<TSharedPtr<ISignalFlowNode>> *,ListSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-102049"></a>

## UE::Audio::Insights::SSignalFlowGraph::SetHorizontalScrollBox

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 83 · function

```
void UE::Audio::Insights::SSignalFlowGraph::SetHorizontalScrollBox(const TWeakPtr<SSignalFlowScrollBox> ScrollBox)
```

Выполняет присваивание HorizontalScrollBox из ScrollBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в HorizontalScrollBox значение ScrollBox
```

<a id="sym-102050"></a>

## UE::Audio::Insights::SSignalFlowGraph::SetVerticalScrollBox

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 84 · function

```
void UE::Audio::Insights::SSignalFlowGraph::SetVerticalScrollBox(const TWeakPtr<SSignalFlowScrollBox> ScrollBox)
```

Выполняет присваивание VerticalScrollBox из ScrollBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в VerticalScrollBox значение ScrollBox
```

<a id="sym-102051"></a>

## UE::Audio::Insights::SSignalFlowGraph::RefreshGraph

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 86 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraph::RefreshGraph()
```

[Разбор связанной реализации](symbols-0101.md#sym-100417)

<a id="sym-102052"></a>

## UE::Audio::Insights::SSignalFlowGraph::ResetGraph

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 87 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraph::ResetGraph()
```

[Разбор связанной реализации](symbols-0101.md#sym-100418)

<a id="sym-102053"></a>

## UE::Audio::Insights::SSignalFlowGraph::ToggleOrientation

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 89 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraph::ToggleOrientation()
```

[Разбор связанной реализации](symbols-0101.md#sym-100419)

<a id="sym-102054"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetGraphOrientation

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 90 · function

```
EOrientation UE::Audio::Insights::SSignalFlowGraph::GetGraphOrientation() const
```

AST · строки 90–90

```
90 Возвращает Orientation
```

<a id="sym-102055"></a>

## UE::Audio::Insights::SSignalFlowGraph::SetWireAnimationSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 92 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraph::SetWireAnimationSettings(const float AmpPowerFactor,const float WireThicknessScalarMax)
```

[Разбор связанной реализации](symbols-0101.md#sym-100420)

<a id="sym-102056"></a>

## UE::Audio::Insights::SSignalFlowGraph::ResetZoom

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 94 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraph::ResetZoom()
```

[Разбор связанной реализации](symbols-0101.md#sym-100421)

<a id="sym-102057"></a>

## UE::Audio::Insights::SSignalFlowGraph::FindNodeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 96 · prototype

```
UE_API TSharedPtr<SSignalFlowGraphNode> UE::Audio::Insights::SSignalFlowGraph::FindNodeWidget(const FSignalFlowEntryKey & NodeEntryKey) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100422)

<a id="sym-102058"></a>

## UE::Audio::Insights::SSignalFlowGraph::Tick

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 98 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraph::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0101.md#sym-100423)

<a id="sym-102059"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnPaint

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 99 · prototype

```
UE_API int32 UE::Audio::Insights::SSignalFlowGraph::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100424)

<a id="sym-102060"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnMouseWheel

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 101 · prototype

```
UE_API FReply UE::Audio::Insights::SSignalFlowGraph::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100425)

<a id="sym-102061"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnMouseButtonDown

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 102 · prototype

```
UE_API FReply UE::Audio::Insights::SSignalFlowGraph::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100426)

<a id="sym-102062"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnDragDetected

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 103 · prototype

```
UE_API FReply UE::Audio::Insights::SSignalFlowGraph::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100427)

<a id="sym-102063"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnMouseMove

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 104 · prototype

```
UE_API FReply UE::Audio::Insights::SSignalFlowGraph::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100428)

<a id="sym-102064"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnMouseButtonUp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 105 · prototype

```
UE_API FReply UE::Audio::Insights::SSignalFlowGraph::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100430)

<a id="sym-102065"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnCursorQuery

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 106 · prototype

```
UE_API FCursorReply UE::Audio::Insights::SSignalFlowGraph::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100431)

<a id="sym-102066"></a>

## UE::Audio::Insights::SSignalFlowGraph::ComputeDesiredSize

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 109 · prototype

```
UE_API FVector2D UE::Audio::Insights::SSignalFlowGraph::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100436)

<a id="sym-102067"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnPaintConnections

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 112 · prototype

```
int32 UE::Audio::Insights::SSignalFlowGraph::OnPaintConnections(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100432)

<a id="sym-102068"></a>

## UE::Audio::Insights::SSignalFlowGraph::PaintConnectionToNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 114 · prototype

```
int32 UE::Audio::Insights::SSignalFlowGraph::PaintConnectionToNode(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const TSharedPtr<FSignalFlowDashboardEntry> & SenderEntry,const SSignalFlowGraphNode & SenderNode,const SSignalFlowGraphNode & ReceiverNode,const FBox2D & LocalBoundsBox,const FVector2D & ViewportPosInGraph,const FVector2D & CursorPosInViewport,const float SendLevel,const int32 SendLabelIndex,const bool bIsSourceBusConnection,const bool bHighlightPathModeActive) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100433)

<a id="sym-102069"></a>

## UE::Audio::Insights::SSignalFlowGraph::AnimateWire

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 128 · prototype

```
int32 UE::Audio::Insights::SSignalFlowGraph::AnimateWire(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const TSharedPtr<FSignalFlowDashboardEntry> & Entry,const ESignalFlowEntryType ReceiverEntryType,const FVector2D & ConnectionStartPos,const FVector2D & ConnectionEndPos,const float SendLevel,const bool bIsSourceBusConnection,const bool bIsSendLabelHovered=false) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100434)

<a id="sym-102070"></a>

## UE::Audio::Insights::SSignalFlowGraph::CollectAmplitudeConnectionPoints

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 139 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::CollectAmplitudeConnectionPoints(const float Amplitude,const FVector2D & ConnectionStartPos,const FVector2D & StartDirection,const FVector2D & ConnectionEndPos,const FVector2D & EndDirection,const float Prop,TArray<FVector2D> & OutTopPoints,TArray<FVector2D> & OutBottomPoints,FVector2D & OutLastPoint,const float HeightMultiplier=1.0f) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100435)

<a id="sym-102071"></a>

## UE::Audio::Insights::SSignalFlowGraph::FGraphLimits::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 155 · function

```
bool UE::Audio::Insights::SSignalFlowGraph::FGraphLimits::IsValid() const
```

AST · строки 155–158

```
157 Возвращает MinPos != TNumericLimits<float>::Max() && MaxPos != TNumericLimits<float>::Lowest()
```

<a id="sym-102072"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetGraphWidthLimits

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 161 · prototype

```
FGraphLimits UE::Audio::Insights::SSignalFlowGraph::GetGraphWidthLimits() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100437)

<a id="sym-102073"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetNodeGraphSlotWidth

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 162 · prototype

```
float UE::Audio::Insights::SSignalFlowGraph::GetNodeGraphSlotWidth() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100438)

<a id="sym-102074"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetNodeGraphSlotHeight

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 163 · prototype

```
float UE::Audio::Insights::SSignalFlowGraph::GetNodeGraphSlotHeight() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100439)

<a id="sym-102075"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNodes

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 165 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::CreateGraphNodes(TSet<FSignalFlowEntryKey> & OutRemainingNodeKeys,const FGraphLimits & GraphWidthLimits,TArray<struct TreeDepthPair> & OutTreeDepthStructure)
```

[Разбор связанной реализации](symbols-0101.md#sym-100440)

<a id="sym-102076"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateSendLabels

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 166 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::CreateSendLabels()
```

[Разбор связанной реализации](symbols-0101.md#sym-100441)

<a id="sym-102077"></a>

## UE::Audio::Insights::SSignalFlowGraph::CleanUpOldWidgets

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 167 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::CleanUpOldWidgets(const TSet<FSignalFlowEntryKey> & NodeKeysToRemove)
```

[Разбор связанной реализации](symbols-0101.md#sym-100442)

<a id="sym-102078"></a>

## UE::Audio::Insights::SSignalFlowGraph::MaintainOldViewportPosition

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 169 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::MaintainOldViewportPosition(const FVector2D & OriginalSize,const FGraphLimits & NewGraphWidthLimits,const TArray<struct TreeDepthPair> & NewTreeDepthOrder)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 103](symbols-0101.md#sym-100417)

<a id="sym-102079"></a>

## UE::Audio::Insights::SSignalFlowGraph::ComputeNodePositionInGraph

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 171 · prototype

```
FVector2D UE::Audio::Insights::SSignalFlowGraph::ComputeNodePositionInGraph(const SSignalFlowGraphNode & Node) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100443)

<a id="sym-102080"></a>

## UE::Audio::Insights::SSignalFlowGraph::UpdateContentPadding

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 173 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::UpdateContentPadding(const FGraphLimits & GraphWidthLimits,const TArray<struct TreeDepthPair> & TreeDepthOrder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100446)

<a id="sym-102081"></a>

## UE::Audio::Insights::SSignalFlowGraph::ApplyContentPaddingAndCompensateScroll

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 174 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::ApplyContentPaddingAndCompensateScroll(const TSharedPtr<SSignalFlowScrollBox> & InHorizontalScrollBox,const TSharedPtr<SSignalFlowScrollBox> & InVerticalScrollBox)
```

[Разбор связанной реализации](symbols-0101.md#sym-100447)

<a id="sym-102082"></a>

## UE::Audio::Insights::SSignalFlowGraph::DetectAndHandleViewportResize

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 175 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::DetectAndHandleViewportResize()
```

[Разбор связанной реализации](symbols-0101.md#sym-100448)

<a id="sym-102083"></a>

## UE::Audio::Insights::SSignalFlowGraph::GetRawContentSize

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 176 · prototype

```
FVector2D UE::Audio::Insights::SSignalFlowGraph::GetRawContentSize(const FGraphLimits & GraphWidthLimits,const TArray<struct TreeDepthPair> & TreeDepthOrder) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100445)

<a id="sym-102084"></a>

## UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 178 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::CreateGraphNode(const TSharedPtr<ISignalFlowNode> & Node,const float MinXPos,const float MaxXPos,const int32 DepthTracker,TSet<FSignalFlowEntryKey> & OutRemainingNodeKeys)
```

[Разбор связанной реализации](symbols-0101.md#sym-100449)

<a id="sym-102085"></a>

## UE::Audio::Insights::SSignalFlowGraph::FindRealNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 186 · prototype

```
TSharedPtr<SSignalFlowGraphNode> UE::Audio::Insights::SSignalFlowGraph::FindRealNode(const FSignalFlowEntryKey & EntryKey,const ENodeConnectionType ConnectionType) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100463)

<a id="sym-102086"></a>

## UE::Audio::Insights::SSignalFlowGraph::FindRealNodeKey

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 187 · prototype

```
TOptional<FSignalFlowEntryKey> UE::Audio::Insights::SSignalFlowGraph::FindRealNodeKey(const FSignalFlowEntryKey & EntryKey,const ENodeConnectionType ConnectionType) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100464)

<a id="sym-102087"></a>

## UE::Audio::Insights::SSignalFlowGraph::AnimateScrollTo

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 195 · prototype

```
EAnimationResult UE::Audio::Insights::SSignalFlowGraph::AnimateScrollTo(const TSharedRef<SScrollBox> & ScrollBox,const FVector2D & ScrollToPos,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0101.md#sym-100465)

<a id="sym-102088"></a>

## UE::Audio::Insights::SSignalFlowGraph::OnRequestedContextMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 198 · prototype

```
void UE::Audio::Insights::SSignalFlowGraph::OnRequestedContextMenu(const FPointerEvent & MouseEvent,const TSharedPtr<FSignalFlowDashboardEntry> Entry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100466)

<a id="sym-102089"></a>

## UE::Audio::Insights::SSignalFlowGraph::IsCursorNearSendLabel

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraph.h, строка 265 · prototype

```
bool UE::Audio::Insights::SSignalFlowGraph::IsCursorNearSendLabel(const FVector2D & CursorPosInViewport,const FVector2D & SendLabelPos) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100429)

<a id="sym-102090"></a>

## UE::Audio::Insights::DECLARE_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 21 · prototype

```
UE::Audio::Insights::DECLARE_DELEGATE_OneParam(FOnSignalFlowNodeSelected,TSharedPtr<FSignalFlowDashboardEntry>)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSignalFlowNodeSelected,TSharedPtr<FSignalFlowDashboardEntry>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-102091"></a>

## UE::Audio::Insights::DECLARE_DELEGATE_TwoParams

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 24 · prototype

```
UE::Audio::Insights::DECLARE_DELEGATE_TwoParams(FOnSignalFlowNodeContextMenuOpened,const FPointerEvent &,const TSharedPtr<FSignalFlowDashboardEntry>)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSignalFlowNodeContextMenuOpened,const FPointerEvent &,const TSharedPtr<FSignalFlowDashboardEntry>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-102092"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 30 · function

```
UE::Audio::Insights::SSignalFlowGraphNode::SLATE_BEGIN_ARGS(SSignalFlowGraphNode)
```

AST · строки 30–47

```
31 Инициализирует — : _Entry(nullptr), _NodeDetailFilterSettings(nullptr), _DisplayName(), _PositionInGraph(FVector2d::ZeroVector), _XPos(0.0f), _YPos(0.0f), _ZoomScaleFactor(1.0f), _IsSelected(false), _ShowNodeDetails(false), _IsFilteredOutByText(false), _DisplayAmpPeakInDb(true), #if WITH_EDITOR _GraphIsDraggingToMove(false), #endif // WITH_EDITOR _GraphOrientation(EOrientation::Orient_Vertical)
46 Пустое тело функции.
```

<a id="sym-102093"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::SLATE_ARGUMENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 49 · prototype

```
UE::Audio::Insights::SSignalFlowGraphNode::SLATE_ARGUMENT(TSharedPtr<FSignalFlowDashboardEntry>,Entry)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-102094"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::OnMouseButtonDown

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 81 · prototype

```
UE_API FReply UE::Audio::Insights::SSignalFlowGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100473)

<a id="sym-102095"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::OnMouseButtonUp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 84 · prototype

```
UE_API FReply UE::Audio::Insights::SSignalFlowGraphNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100474)

<a id="sym-102096"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::ComputeDesiredSize

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 87 · prototype

```
UE_API FVector2D UE::Audio::Insights::SSignalFlowGraphNode::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100475)

<a id="sym-102097"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetLocalInputPos

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 89 · prototype

```
UE_API FVector2D UE::Audio::Insights::SSignalFlowGraphNode::GetLocalInputPos() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100476)

<a id="sym-102098"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetLocalCenteredOutputPos

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 90 · prototype

```
UE_API FVector2D UE::Audio::Insights::SSignalFlowGraphNode::GetLocalCenteredOutputPos() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100477)

<a id="sym-102099"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetLocalSendLabelPos

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 91 · prototype

```
UE_API FVector2D UE::Audio::Insights::SSignalFlowGraphNode::GetLocalSendLabelPos(const FSignalFlowEntryKey & ReceiverEntryKey,const int32 LabelIndex) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100478)

<a id="sym-102100"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetNumSendLabels

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 92 · prototype

```
UE_API int32 UE::Audio::Insights::SSignalFlowGraphNode::GetNumSendLabels() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100479)

<a id="sym-102101"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::UpdateNodeLayout

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 94 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraphNode::UpdateNodeLayout()
```

[Разбор связанной реализации](symbols-0101.md#sym-100480)

<a id="sym-102102"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetCachedPositionInGraph

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 95 · prototype

```
UE_API FVector2D UE::Audio::Insights::SSignalFlowGraphNode::GetCachedPositionInGraph() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100481)

<a id="sym-102103"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::SetSendLabelWidgets

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 97 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraphNode::SetSendLabelWidgets(const TSet<FSignalFlowEntryKey> & ReceiverEntryKeys)
```

[Разбор связанной реализации](symbols-0101.md#sym-100482)

<a id="sym-102104"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::RemoveSendLabelWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 98 · prototype

```
UE_API void UE::Audio::Insights::SSignalFlowGraphNode::RemoveSendLabelWidget(const FSignalFlowEntryKey & ReceiverEntryKey)
```

[Разбор связанной реализации](symbols-0101.md#sym-100485)

<a id="sym-102105"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::ContainsSendLabel

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 99 · prototype

```
UE_API bool UE::Audio::Insights::SSignalFlowGraphNode::ContainsSendLabel(const FSignalFlowEntryKey & ReceiverEntryKey) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100486)

<a id="sym-102106"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetNodeEntryKey

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 101 · function

```
const FSignalFlowEntryKey & UE::Audio::Insights::SSignalFlowGraphNode::GetNodeEntryKey() const
```

Границы Ctags · строки 101–101

```
101 Возвращает NodeEntryKey
```

<a id="sym-102107"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 102 · function

```
const TSharedPtr<FSignalFlowDashboardEntry> UE::Audio::Insights::SSignalFlowGraphNode::GetEntry() const
```

AST · строки 102–102

```
102 Возвращает Entry
```

<a id="sym-102108"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetAssetFName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 105 · function

```
FName UE::Audio::Insights::SSignalFlowGraphNode::GetAssetFName() const
```

AST · строки 105–105

```
105 Возвращает AssetFName
```

<a id="sym-102109"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetXPos

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 108 · function

```
float UE::Audio::Insights::SSignalFlowGraphNode::GetXPos() const
```

Возвращает результат XPos.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает XPos.Get()
```

<a id="sym-102110"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetYPos

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 109 · function

```
float UE::Audio::Insights::SSignalFlowGraphNode::GetYPos() const
```

Возвращает результат YPos.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает YPos.Get()
```

<a id="sym-102111"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::SetXPos

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 111 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::SetXPos(const float Pos)
```

Выполняет присваивание XPos из Pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в XPos значение Pos
```

<a id="sym-102112"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::SetYPos

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 112 · function

```
void UE::Audio::Insights::SSignalFlowGraphNode::SetYPos(const float Pos)
```

Выполняет присваивание YPos из Pos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в YPos значение Pos
```

<a id="sym-102113"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendLabelWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 115 · prototype

```
void UE::Audio::Insights::SSignalFlowGraphNode::CreateSendLabelWidget(const FSignalFlowEntryKey & ReceiverEntryKey)
```

[Разбор связанной реализации](symbols-0101.md#sym-100483)

<a id="sym-102114"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 117 · prototype

```
TSharedRef<SHorizontalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeName(const SSignalFlowGraphNode::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100487)

<a id="sym-102115"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetails

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 118 · prototype

```
TSharedRef<SVerticalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetails() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100497)

<a id="sym-102116"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetailsRow

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 119 · prototype

```
TSharedRef<SHorizontalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateNodeDetailsRow(const ESignalFlowNodeDetailParam ParamType) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100499)

<a id="sym-102117"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsVerticalContainer

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 120 · prototype

```
TSharedRef<SVerticalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsVerticalContainer()
```

[Разбор связанной реализации](symbols-0101.md#sym-100502)

<a id="sym-102118"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsHorizontalContainer

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 121 · prototype

```
TSharedRef<SHorizontalBox> UE::Audio::Insights::SSignalFlowGraphNode::CreateSendOutputsHorizontalContainer()
```

[Разбор связанной реализации](symbols-0101.md#sym-100504)

<a id="sym-102119"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::NodeDetailsExpanderArrowIsEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 123 · prototype

```
bool UE::Audio::Insights::SSignalFlowGraphNode::NodeDetailsExpanderArrowIsEnabled() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100506)

<a id="sym-102120"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::SendLabelsAreVisible

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 124 · prototype

```
bool UE::Audio::Insights::SSignalFlowGraphNode::SendLabelsAreVisible() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100507)

<a id="sym-102121"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::ToggleMute

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 127 · prototype

```
void UE::Audio::Insights::SSignalFlowGraphNode::ToggleMute()
```

[Разбор связанной реализации](symbols-0101.md#sym-100508)

<a id="sym-102122"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::ToggleSolo

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 128 · prototype

```
void UE::Audio::Insights::SSignalFlowGraphNode::ToggleSolo()
```

[Разбор связанной реализации](symbols-0101.md#sym-100509)

<a id="sym-102123"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::GetMuteSoloState

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 136 · prototype

```
FMuteSoloStates UE::Audio::Insights::SSignalFlowGraphNode::GetMuteSoloState() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100510)

<a id="sym-102124"></a>

## UE::Audio::Insights::SSignalFlowGraphNode::IsMuteSoloAvailableForNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphNode.h, строка 137 · prototype

```
bool UE::Audio::Insights::SSignalFlowGraphNode::IsMuteSoloAvailableForNode() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100511)

<a id="sym-102125"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphSendLabel.h, строка 18 · function

```
UE::Audio::Insights::SSignalFlowGraphSendLabel::SLATE_BEGIN_ARGS(SSignalFlowGraphSendLabel)
```

AST · строки 18–24

```
19 Инициализирует — : _ReceiverEntryType(ESignalFlowEntryType::AudioDevice), _SendLevel(), _GraphOrientation(EOrientation::Orient_Vertical), _ZoomScaleFactor(1.0f)
23 Пустое тело функции.
```

<a id="sym-102126"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::SLATE_ARGUMENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphSendLabel.h, строка 26 · prototype

```
UE::Audio::Insights::SSignalFlowGraphSendLabel::SLATE_ARGUMENT(ESignalFlowEntryType,ReceiverEntryType)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-102127"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::ComputeDesiredSize

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphSendLabel.h, строка 36 · prototype

```
UE_API FVector2D UE::Audio::Insights::SSignalFlowGraphSendLabel::ComputeDesiredSize(float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100515)

<a id="sym-102128"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::ValueIsSet

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphSendLabel.h, строка 38 · prototype

```
UE_API bool UE::Audio::Insights::SSignalFlowGraphSendLabel::ValueIsSet() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100516)

<a id="sym-102129"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::CreateOutputLabelText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphSendLabel.h, строка 41 · prototype

```
TSharedRef<STextBlock> UE::Audio::Insights::SSignalFlowGraphSendLabel::CreateOutputLabelText(const FText & ToolTipText) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100517)

<a id="sym-102130"></a>

## UE::Audio::Insights::SSignalFlowGraphSendLabel::CreatePinIconWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SSignalFlowGraphSendLabel.h, строка 42 · prototype

```
TSharedRef<SOverlay> UE::Audio::Insights::SSignalFlowGraphSendLabel::CreatePinIconWidget(const FText & ToolTipText,const ESignalFlowEntryType ReceiverEntryType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100519)

<a id="sym-102131"></a>

## UE::Audio::Insights::SSignalFlowDashboard::OnKeyDown

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 32 · prototype

```
UE_API FReply UE::Audio::Insights::SSignalFlowDashboard::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100549)

<a id="sym-102132"></a>

## UE::Audio::Insights::SSignalFlowDashboard::SupportsKeyboardFocus

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 33 · function

```
bool UE::Audio::Insights::SSignalFlowDashboard::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-102133"></a>

## UE::Audio::Insights::SSignalFlowDashboard::SetOnKeyDownHandler

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 35 · function

```
void UE::Audio::Insights::SSignalFlowDashboard::SetOnKeyDownHandler(FOnKeyDown Handler)
```

Выполняет присваивание OnKeyDownHandler из Handler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в OnKeyDownHandler значение Handler
```

<a id="sym-102134"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::FSignalFlowDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 44 · prototype

```
UE_API UE::Audio::Insights::FSignalFlowDashboardViewFactory::FSignalFlowDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100550)

<a id="sym-102135"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::~FSignalFlowDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 45 · prototype

```
UE_API UE::Audio::Insights::FSignalFlowDashboardViewFactory::~FSignalFlowDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100551)

<a id="sym-102136"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 47 · prototype

```
UE_API FName UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100552)

<a id="sym-102137"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 48 · prototype

```
UE_API FText UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100553)

<a id="sym-102138"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 49 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100554)

<a id="sym-102139"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 50 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100555)

<a id="sym-102140"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 51 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100556)

<a id="sym-102141"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnKeyDown

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 53 · prototype

```
UE_API FReply UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0101.md#sym-100557)

<a id="sym-102142"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::Reset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 54 · prototype

```
UE_API void UE::Audio::Insights::FSignalFlowDashboardViewFactory::Reset()
```

[Разбор связанной реализации](symbols-0101.md#sym-100558)

<a id="sym-102143"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SRowWidget::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 59 · function

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::SRowWidget::SLATE_BEGIN_ARGS(SRowWidget)
```

AST · строки 59–62

```
60 Инициализирует — : _Style(nullptr)
61 Пустое тело функции.
```

<a id="sym-102144"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SRowWidget::SLATE_STYLE_ARGUMENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 63 · prototype

```
UE::Audio::Insights::FSignalFlowDashboardViewFactory::SRowWidget::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-102145"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetRowStyle

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 71 · prototype

```
const FTableRowStyle * UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetRowStyle() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100560)

<a id="sym-102146"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 73 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::BindCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100561)

<a id="sym-102147"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbar

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 75 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbar()
```

[Разбор связанной реализации](symbols-0101.md#sym-100576)

<a id="sym-102148"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarSettingsMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 76 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarSettingsMenu()
```

[Разбор связанной реализации](symbols-0101.md#sym-100577)

<a id="sym-102149"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 77 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarToggleControls()
```

[Разбор связанной реализации](symbols-0101.md#sym-100578)

<a id="sym-102150"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 78 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarButtonActions()
```

[Разбор связанной реализации](symbols-0101.md#sym-100589)

<a id="sym-102151"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarIndicators

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 79 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarIndicators()
```

[Разбор связанной реализации](symbols-0101.md#sym-100596)

<a id="sym-102152"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarClearMuteSoloButton

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 81 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateToolbarClearMuteSoloButton()
```

[Разбор связанной реализации](symbols-0101.md#sym-100594)

<a id="sym-102153"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnGetSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 84 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnGetSettingsMenuContent()
```

[Разбор связанной реализации](symbols-0101.md#sym-100599)

<a id="sym-102154"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildJustificationMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 85 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildJustificationMenuContent(FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100600)

<a id="sym-102155"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 86 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildNodeDetailFiltersMenuContent(FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100601)

<a id="sym-102156"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 87 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateAmpDisplayModeToggle(FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100607)

<a id="sym-102157"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingControls

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 88 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingControls(FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100614)

<a id="sym-102158"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingSpinBox

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 89 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateNodePaddingSpinBox(FMenuBuilder & OutMenuBuilder,const FText & Label,const FText & Tooltip,float & OutValue)
```

[Разбор связанной реализации](symbols-0101.md#sym-100611)

<a id="sym-102159"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ScrollGraphViewToSelectedNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 91 · prototype

```
FReply UE::Audio::Insights::FSignalFlowDashboardViewFactory::ScrollGraphViewToSelectedNode(const bool bResetZoom)
```

[Разбор связанной реализации](symbols-0101.md#sym-100615)

<a id="sym-102160"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleGraphOrientation

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 92 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleGraphOrientation()
```

[Разбор связанной реализации](symbols-0101.md#sym-100616)

<a id="sym-102161"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleShowNodeDetails

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 93 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleShowNodeDetails()
```

[Разбор связанной реализации](symbols-0101.md#sym-100617)

<a id="sym-102162"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::TogglePauseGraphEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 94 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::TogglePauseGraphEnabled()
```

[Разбор связанной реализации](symbols-0101.md#sym-100618)

<a id="sym-102163"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleEnableAllNodeDetailFilters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 95 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleEnableAllNodeDetailFilters()
```

[Разбор связанной реализации](symbols-0101.md#sym-100619)

<a id="sym-102164"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleAnimateWires

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 96 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ToggleAnimateWires()
```

[Разбор связанной реализации](symbols-0101.md#sym-100620)

<a id="sym-102165"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetJustification

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 97 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetJustification(const ESignalFlowJustification Justification)
```

[Разбор связанной реализации](symbols-0101.md#sym-100624)

<a id="sym-102166"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CanPauseTimestamp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 99 · prototype

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::CanPauseTimestamp() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100621)

<a id="sym-102167"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsTimestampPaused

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 100 · prototype

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsTimestampPaused() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100622)

<a id="sym-102168"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ResetPauseTimestamp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 101 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ResetPauseTimestamp()
```

[Разбор связанной реализации](symbols-0101.md#sym-100623)

<a id="sym-102169"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetFilteredAudioDeviceEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 103 · prototype

```
TSharedPtr<FSignalFlowDashboardEntry> UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetFilteredAudioDeviceEntry() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100625)

<a id="sym-102170"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectionPanel

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 105 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectionPanel()
```

[Разбор связанной реализации](symbols-0101.md#sym-100626)

<a id="sym-102171"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 106 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateGraphSection()
```

[Разбор связанной реализации](symbols-0101.md#sym-100627)

<a id="sym-102172"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnMainSplitterFinishedResizing

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 108 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnMainSplitterFinishedResizing()
```

[Разбор связанной реализации](symbols-0101.md#sym-100643)

<a id="sym-102173"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnCategorySplitterFinishedResizing

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 109 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnCategorySplitterFinishedResizing()
```

[Разбор связанной реализации](symbols-0101.md#sym-100654)

<a id="sym-102174"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 111 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateSelectableList(const FText & HeadingText,const TArray<TSharedPtr<FSignalFlowDashboardEntry>> & ListSource,const ESignalFlowEntryType EntryType,TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> & OutListView)
```

[Разбор связанной реализации](symbols-0101.md#sym-100644)

<a id="sym-102175"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetSelectableList

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 112 · prototype

```
TSharedPtr<SListView<TSharedPtr<FSignalFlowDashboardEntry>>> UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetSelectableList(const ESignalFlowEntryType EntryType)
```

[Разбор связанной реализации](symbols-0101.md#sym-100649)

<a id="sym-102176"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetSelectableListIsExpanded

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 113 · prototype

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetSelectableListIsExpanded(const ESignalFlowEntryType EntryType) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100650)

<a id="sym-102177"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSelectableListIsExpanded

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 114 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSelectableListIsExpanded(const ESignalFlowEntryType EntryType,const bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0101.md#sym-100651)

<a id="sym-102178"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSelectableListSlotSize

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 115 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSelectableListSlotSize(const ESignalFlowEntryType EntryType,const bool bIsExpanded,float & OutSlotSize)
```

[Разбор связанной реализации](symbols-0101.md#sym-100652)

<a id="sym-102179"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ApplyAllCategorySlotSizes

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 116 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ApplyAllCategorySlotSizes()
```

[Разбор связанной реализации](symbols-0101.md#sym-100653)

<a id="sym-102180"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSearchBoxFilterText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 118 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetSearchBoxFilterText(const FText & NewText)
```

[Разбор связанной реализации](symbols-0101.md#sym-100655)

<a id="sym-102181"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnListSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 120 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnListSelectionChanged(TSharedPtr<FSignalFlowDashboardEntry> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0101.md#sym-100656)

<a id="sym-102182"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 121 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnSelectionChanged(TSharedPtr<FSignalFlowDashboardEntry> InSelectedItem,ESelectInfo::Type SelectInfo,const bool bCenterViewAfterSelection=false)
```

[Разбор связанной реализации](symbols-0101.md#sym-100657)

<a id="sym-102183"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetNewSelection

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 122 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetNewSelection(const TSharedPtr<FSignalFlowDashboardEntry> & InSelectedItem,const bool bCenterViewAfterSelection=false)
```

[Разбор связанной реализации](symbols-0101.md#sym-100658)

<a id="sym-102184"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetHighlightedItem

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 124 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SetHighlightedItem(const TSharedPtr<FSignalFlowDashboardEntry> & InHighlightedItem)
```

[Разбор связанной реализации](symbols-0101.md#sym-100661)

<a id="sym-102185"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::RecomputeHighlightedPathKeys

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 125 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::RecomputeHighlightedPathKeys(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData)
```

[Разбор связанной реализации](symbols-0101.md#sym-100659)

<a id="sym-102186"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ClearListHighlights

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 126 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ClearListHighlights()
```

[Разбор связанной реализации](symbols-0101.md#sym-100660)

<a id="sym-102187"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 128 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::ProcessEntries(EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0101.md#sym-100662)

<a id="sym-102188"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildSelectionMenus

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 129 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::BuildSelectionMenus(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,const EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0101.md#sym-100663)

<a id="sym-102189"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsEntryFilteredOutByText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 130 · prototype

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsEntryFilteredOutByText(const FSignalFlowDashboardEntry & Entry) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100664)

<a id="sym-102190"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 132 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::RefreshFilteredEntriesListView()
```

[Разбор связанной реализации](symbols-0101.md#sym-100665)

<a id="sym-102191"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnRequestGraphRefresh

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 133 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnRequestGraphRefresh()
```

[Разбор связанной реализации](symbols-0101.md#sym-100666)

<a id="sym-102192"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SendSelectedNodeDestroyedNotification

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 134 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SendSelectedNodeDestroyedNotification()
```

[Разбор связанной реализации](symbols-0101.md#sym-100667)

<a id="sym-102193"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateFilteredNodeGraph

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 135 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateFilteredNodeGraph(const FSignalFlowTraceProvider & Provider,TSharedPtr<FSignalFlowDashboardEntry> FilterFromEntry,const bool bAddAllNodes)
```

[Разбор связанной реализации](symbols-0101.md#sym-100668)

<a id="sym-102194"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddAllNodesToGraph

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 137 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddAllNodesToGraph()
```

[Разбор связанной реализации](symbols-0101.md#sym-100669)

<a id="sym-102195"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredInputsRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 138 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredInputsRecursive(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,TSharedPtr<FSignalFlowDashboardEntry> ChildEntry,int32 TreeDepth,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys=nullptr)
```

[Разбор связанной реализации](symbols-0101.md#sym-100670)

<a id="sym-102196"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredOutputs

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 139 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredOutputs(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,int32 TreeDepth,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys=nullptr)
```

[Разбор связанной реализации](symbols-0101.md#sym-100671)

<a id="sym-102197"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredOutputsRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 140 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredOutputsRecursive(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,TSharedPtr<FSignalFlowDashboardEntry> ParentEntry,int32 TreeDepth,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys=nullptr)
```

[Разбор связанной реализации](symbols-0101.md#sym-100672)

<a id="sym-102198"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSourceBus

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 142 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSourceBus(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,ISignalFlowNode * const OutEntryNode,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys=nullptr)
```

[Разбор связанной реализации](symbols-0101.md#sym-100673)

<a id="sym-102199"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSources

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 143 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedSources(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,ISignalFlowNode * const OutEntryNode,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys=nullptr)
```

[Разбор связанной реализации](symbols-0101.md#sym-100674)

<a id="sym-102200"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchInputs

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 144 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchInputs(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,ISignalFlowNode * const OutEntryNode,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys=nullptr)
```

[Разбор связанной реализации](symbols-0101.md#sym-100676)

<a id="sym-102201"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchOutputs

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 145 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedBusPatchOutputs(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,ISignalFlowNode * const OutEntryNode,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys=nullptr)
```

[Разбор связанной реализации](symbols-0101.md#sym-100677)

<a id="sym-102202"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 146 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddFilteredLinkedEntries(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSharedPtr<FSignalFlowDashboardEntry> Entry,const TSet<FSignalFlowEntryKey> & LinkedEntryKeys,TArray<FSignalFlowEntryKey> * OutFilteredLinkedEntries,TFunctionRef<void (ISignalFlowNode &)> LinkBackFunction,TSet<FSignalFlowEntryKey> & OutExistingEntryKeys,TSet<FSignalFlowEntryKey> * OutPathKeys=nullptr)
```

[Разбор связанной реализации](symbols-0101.md#sym-100679)

<a id="sym-102203"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 148 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CleanUpFilteredEntries(const TSet<FSignalFlowEntryKey> & EntriesToRemove)
```

[Разбор связанной реализации](symbols-0101.md#sym-100680)

<a id="sym-102204"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodesToGraph

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 150 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodesToGraph(const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSet<FSignalFlowEntryKey> & OutEntriesMarkedToDelete)
```

[Разбор связанной реализации](symbols-0101.md#sym-100686)

<a id="sym-102205"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodeByOutputs

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 151 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodeByOutputs(const FSignalFlowDashboardEntry & Entry,const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSet<FSignalFlowEntryKey> & OutEntriesMarkedToDelete)
```

[Разбор связанной реализации](symbols-0101.md#sym-100687)

<a id="sym-102206"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodeByInputs

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 152 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AddMissingNodeByInputs(const FSignalFlowDashboardEntry & Entry,const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,TSet<FSignalFlowEntryKey> & OutEntriesMarkedToDelete)
```

[Разбор связанной реализации](symbols-0101.md#sym-100688)

<a id="sym-102207"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetNextInputsInGraphRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 153 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetNextInputsInGraphRecursive(const FSignalFlowDashboardEntry & Entry,const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,const TSet<FSignalFlowEntryKey> & EntriesMarkedToDelete,TArray<TSharedPtr<FSignalFlowDashboardEntry>> & OutNextInputs) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100689)

<a id="sym-102208"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetNextOutputsInGraphRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 154 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetNextOutputsInGraphRecursive(const FSignalFlowDashboardEntry & Entry,const TSortedMap<FSignalFlowEntryKey,TSharedPtr<FSignalFlowDashboardEntry>> & DeviceData,const TSet<FSignalFlowEntryKey> & EntriesMarkedToDelete,TArray<TSharedPtr<FSignalFlowDashboardEntry>> & OutNextOutputs) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100690)

<a id="sym-102209"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::EntryIsInGraph

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 155 · prototype

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::EntryIsInGraph(const FSignalFlowEntryKey & EntryKey,const TSet<FSignalFlowEntryKey> & EntriesMarkedToDelete) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100691)

<a id="sym-102210"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalculateFilteredGraphDepthStructure

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 157 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalculateFilteredGraphDepthStructure(TOptional<FSignalFlowEntryKey> & OutRootEntryKey,TArray<TreeDepthPair> & OutSortedTreeDepths) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100692)

<a id="sym-102211"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateDummyInputs

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 159 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateDummyInputs(const TArray<TreeDepthPair> & TreeDepthStructure)
```

[Разбор связанной реализации](symbols-0101.md#sym-100694)

<a id="sym-102212"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateDummyConnectionNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 160 · prototype

```
TSharedPtr<FDummyConnectionNode> UE::Audio::Insights::FSignalFlowDashboardViewFactory::CreateDummyConnectionNode(const TSharedPtr<FSignalFlowEntryNode> & InputNode,const TSharedPtr<ISignalFlowNode> & OutputNode,const TreeDepthPair & TreeDepthPair,const FSignalFlowEntryKey & ConnectionOutputNodeKey)
```

[Разбор связанной реализации](symbols-0101.md#sym-100695)

<a id="sym-102213"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AssignNodeOrderRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 162 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AssignNodeOrderRecursive(TSharedPtr<ISignalFlowNode> OutNode,const int32 Depth,int32 & OutNodeProcessingOrder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100696)

<a id="sym-102214"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeInputs

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 163 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeInputs(TSharedPtr<ISignalFlowNode> OutNode)
```

[Разбор связанной реализации](symbols-0101.md#sym-100697)

<a id="sym-102215"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetRealTreeDepthForNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 164 · prototype

```
TreeDepthPair UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetRealTreeDepthForNode(const TSharedPtr<ISignalFlowNode> & Node) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100699)

<a id="sym-102216"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetBranchMinTimestampAndTreeDepthRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 165 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::GetBranchMinTimestampAndTreeDepthRecursive(const TArray<FSignalFlowEntryKey> & NodeKeys,TreeDepthPair & OutMinTreeDepth,double & OutMinTimestamp) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100700)

<a id="sym-102217"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::NodeIsOwnerOrSound

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 166 · prototype

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::NodeIsOwnerOrSound(const ISignalFlowNode & Node) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100701)

<a id="sym-102218"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::FixUnassignedNodeOrders

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 168 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::FixUnassignedNodeOrders()
```

[Разбор связанной реализации](symbols-0101.md#sym-100702)

<a id="sym-102219"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeOrder

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 169 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::SortNodeOrder()
```

[Разбор связанной реализации](symbols-0101.md#sym-100703)

<a id="sym-102220"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositions

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 171 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositions(const TSharedPtr<ISignalFlowNode> & GraphRootNode)
```

[Разбор связанной реализации](symbols-0101.md#sym-100705)

<a id="sym-102221"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositionsForRows

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 172 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositionsForRows(const TArray<TArray<int32>> & NodeIndexRows,const EOrientation GraphOrientation,int32 & OutGraphWidth)
```

[Разбор связанной реализации](symbols-0101.md#sym-100706)

<a id="sym-102222"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CompactRealNodeXPositions

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 173 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CompactRealNodeXPositions()
```

[Разбор связанной реализации](symbols-0101.md#sym-100707)

<a id="sym-102223"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::MaintainFocusedNodeXPos

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 174 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::MaintainFocusedNodeXPos(const TSharedPtr<ISignalFlowNode> & FallbackNode)
```

[Разбор связанной реализации](symbols-0101.md#sym-100708)

<a id="sym-102224"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::PositionRowEquidistant

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 175 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::PositionRowEquidistant(const TArray<int32> & NodeIndexRow)
```

[Разбор связанной реализации](symbols-0101.md#sym-100709)

<a id="sym-102225"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositionForNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 177 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::CalcXPositionForNode(const TSharedPtr<ISignalFlowNode> & Node,const TArray<FSignalFlowEntryKey> & NodesToPositionRelativeTo,const int32 NodeIndexInRow,const TArray<TSharedPtr<ISignalFlowNode>> & PrevPositionedNodesInRow)
```

[Разбор связанной реализации](symbols-0101.md#sym-100710)

<a id="sym-102226"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AlignNodeTowardsEdge

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 178 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AlignNodeTowardsEdge(const TSharedPtr<ISignalFlowNode> & Node,const int32 NodeIndexInRow)
```

[Разбор связанной реализации](symbols-0101.md#sym-100711)

<a id="sym-102227"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::AlignNodeTowardsCenter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 179 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::AlignNodeTowardsCenter(const TSharedPtr<ISignalFlowNode> & Node,const TArray<FSignalFlowEntryKey> & NodesToPositionRelativeTo,const TArray<TSharedPtr<ISignalFlowNode>> & PrevPositionedNodesInRow)
```

[Разбор связанной реализации](symbols-0101.md#sym-100712)

<a id="sym-102228"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnReadEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 182 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnReadEditorSettings(const FSignalFlowSettings & InSettings)
```

[Разбор связанной реализации](symbols-0101.md#sym-100713)

<a id="sym-102229"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnWriteEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 183 · prototype

```
void UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnWriteEditorSettings(FSignalFlowSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0101.md#sym-100714)

<a id="sym-102230"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 184 · prototype

```
TSharedPtr<SWidget> UE::Audio::Insights::FSignalFlowDashboardViewFactory::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0101.md#sym-100715)

<a id="sym-102231"></a>

## UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsReadingTraceFile

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowDashboardViewFactory.h, строка 188 · prototype

```
bool UE::Audio::Insights::FSignalFlowDashboardViewFactory::IsReadingTraceFile() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100716)

<a id="sym-102232"></a>

## UE::Audio::Insights::TreeDepthPair::operator ==

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 23 · function

```
bool UE::Audio::Insights::TreeDepthPair::operator ==(const TreeDepthPair & Other) const
```

AST · строки 23–26

```
25 Возвращает LayerID == Other.LayerID && TreeDepth == Other.TreeDepth
```

<a id="sym-102233"></a>

## UE::Audio::Insights::TreeDepthPair::operator <

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 28 · function

```
bool UE::Audio::Insights::TreeDepthPair::operator <(const TreeDepthPair & Other) const
```

AST · строки 28–36

```
30 Если (LayerID != Other.LayerID)
32   Возвращает static_cast<int32>(LayerID) < static_cast<int32>(Other.LayerID)
35 Возвращает TreeDepth < Other.TreeDepth
```

<a id="sym-102234"></a>

## UE::Audio::Insights::TreeDepthPair::operator >

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 38 · function

```
bool UE::Audio::Insights::TreeDepthPair::operator >(const TreeDepthPair & Other) const
```

AST · строки 38–46

```
40 Если (LayerID != Other.LayerID)
42   Возвращает static_cast<int32>(LayerID) > static_cast<int32>(Other.LayerID)
45 Возвращает TreeDepth > Other.TreeDepth
```

<a id="sym-102235"></a>

## UE::Audio::Insights::TreeDepthPair::operator <=

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 48 · function

```
bool UE::Audio::Insights::TreeDepthPair::operator <=(const TreeDepthPair & Other) const
```

AST · строки 48–51

```
50 Возвращает operator<(Other) || operator==(Other)
```

<a id="sym-102236"></a>

## UE::Audio::Insights::TreeDepthPair::operator >=

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 53 · function

```
bool UE::Audio::Insights::TreeDepthPair::operator >=(const TreeDepthPair & Other) const
```

AST · строки 53–56

```
55 Возвращает operator>(Other) || operator==(Other)
```

<a id="sym-102237"></a>

## UE::Audio::Insights::GetTypeHash

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 58 · function

```
int32 UE::Audio::Insights::GetTypeHash(const TreeDepthPair & Key)
```

AST · строки 58–61

```
60 Возвращает HashCombine(GetTypeHash(static_cast<int32>(Key.LayerID)), GetTypeHash(Key.TreeDepth))
```

<a id="sym-102238"></a>

## UE::Audio::Insights::ISignalFlowNode::ISignalFlowNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 69 · prototype

```
UE::Audio::Insights::ISignalFlowNode::ISignalFlowNode()
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-102239"></a>

## UE::Audio::Insights::ISignalFlowNode::ISignalFlowNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 70 · function

```
UE::Audio::Insights::ISignalFlowNode::ISignalFlowNode(const int32 InTreeDepth,const ESignalFlowEntryType InTreeDepthLayerGroup,const double InTimestamp)
```

AST · строки 70–74

```
71 Инициализирует — : TreeDepthPair({ InTreeDepthLayerGroup, InTreeDepth }) , Timestamp(InTimestamp)
73 Пустое тело функции.
```

<a id="sym-102240"></a>

## UE::Audio::Insights::ISignalFlowNode::~ISignalFlowNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 76 · prototype

```
UE::Audio::Insights::ISignalFlowNode::~ISignalFlowNode()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102241"></a>

## UE::Audio::Insights::ISignalFlowNode::GetEntryKey

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 78 · prototype

```
FSignalFlowEntryKey UE::Audio::Insights::ISignalFlowNode::GetEntryKey() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102242"></a>

## UE::Audio::Insights::ISignalFlowNode::IsRealNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 79 · prototype

```
bool UE::Audio::Insights::ISignalFlowNode::IsRealNode() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102243"></a>

## UE::Audio::Insights::ISignalFlowNode::SetTreeDepth

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 81 · function

```
void UE::Audio::Insights::ISignalFlowNode::SetTreeDepth(const ESignalFlowEntryType InTreeDepthLayerGroup,const int32 InTreeDepth)
```

AST · строки 81–81

```
81 Записывает в TreeDepthPair значение { InTreeDepthLayerGroup, InTreeDepth }
```

<a id="sym-102244"></a>

## UE::Audio::Insights::ISignalFlowNode::GetTreeDepth

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 82 · function

```
const TreeDepthPair & UE::Audio::Insights::ISignalFlowNode::GetTreeDepth() const
```

Границы Ctags · строки 82–82

```
82 Возвращает TreeDepthPair
```

<a id="sym-102245"></a>

## UE::Audio::Insights::ISignalFlowNode::GetTreeDepth

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 83 · function

```
TreeDepthPair & UE::Audio::Insights::ISignalFlowNode::GetTreeDepth()
```

Границы Ctags · строки 83–83

```
83 Возвращает TreeDepthPair
```

<a id="sym-102246"></a>

## UE::Audio::Insights::ISignalFlowNode::SetNodeOrderID

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 85 · function

```
void UE::Audio::Insights::ISignalFlowNode::SetNodeOrderID(const int32 InNodeOrderID)
```

Выполняет присваивание NodeOrderID из InNodeOrderID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в NodeOrderID значение InNodeOrderID
```

<a id="sym-102247"></a>

## UE::Audio::Insights::ISignalFlowNode::ResetOrderID

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 86 · prototype

```
void UE::Audio::Insights::ISignalFlowNode::ResetOrderID()
```

[Разбор связанной реализации](symbols-0101.md#sym-100718)

<a id="sym-102248"></a>

## UE::Audio::Insights::ISignalFlowNode::GetNodeOrderID

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 87 · function

```
int32 UE::Audio::Insights::ISignalFlowNode::GetNodeOrderID() const
```

AST · строки 87–87

```
87 Возвращает NodeOrderID
```

<a id="sym-102249"></a>

## UE::Audio::Insights::ISignalFlowNode::GetPreviousNodeOrderID

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 88 · function

```
int32 UE::Audio::Insights::ISignalFlowNode::GetPreviousNodeOrderID() const
```

AST · строки 88–88

```
88 Возвращает PreviousNodeOrderID
```

<a id="sym-102250"></a>

## UE::Audio::Insights::ISignalFlowNode::NodeOrderIsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 89 · function

```
bool UE::Audio::Insights::ISignalFlowNode::NodeOrderIsValid() const
```

Результат определяет оператор != для левого операнда NodeOrderID и правого операнда INVALID_NODE_ORDER_ID.

AST · строки 89–89

```
89 Возвращает NodeOrderID != INVALID_NODE_ORDER_ID
```

<a id="sym-102251"></a>

## UE::Audio::Insights::ISignalFlowNode::GetTimestamp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 91 · function

```
double UE::Audio::Insights::ISignalFlowNode::GetTimestamp() const
```

AST · строки 91–91

```
91 Возвращает Timestamp
```

<a id="sym-102252"></a>

## UE::Audio::Insights::FSignalFlowEntryNode::FSignalFlowEntryNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 118 · prototype

```
UE::Audio::Insights::FSignalFlowEntryNode::FSignalFlowEntryNode()
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-102253"></a>

## UE::Audio::Insights::FSignalFlowEntryNode::FSignalFlowEntryNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 119 · function

```
UE::Audio::Insights::FSignalFlowEntryNode::FSignalFlowEntryNode(TSharedPtr<FSignalFlowDashboardEntry> InEntry,const int32 InTreeDepth,const ESignalFlowEntryType InTreeDepthLayerGroup,const double InTimestamp)
```

AST · строки 119–123

```
120 Инициализирует — : ISignalFlowNode(InTreeDepth, InTreeDepthLayerGroup, InTimestamp) , Entry(InEntry)
122 Пустое тело функции.
```

<a id="sym-102254"></a>

## UE::Audio::Insights::FSignalFlowEntryNode::GetEntryKey

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 125 · prototype

```
UE_API FSignalFlowEntryKey UE::Audio::Insights::FSignalFlowEntryNode::GetEntryKey() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100717)

<a id="sym-102255"></a>

## UE::Audio::Insights::FSignalFlowEntryNode::IsRealNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 127 · function

```
bool UE::Audio::Insights::FSignalFlowEntryNode::IsRealNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–127

```
127 Возвращает true
```

<a id="sym-102256"></a>

## UE::Audio::Insights::FDummyConnectionNode::FDummyConnectionNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 137 · prototype

```
UE::Audio::Insights::FDummyConnectionNode::FDummyConnectionNode()
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-102257"></a>

## UE::Audio::Insights::FDummyConnectionNode::FDummyConnectionNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 138 · function

```
UE::Audio::Insights::FDummyConnectionNode::FDummyConnectionNode(const FSignalFlowEntryKey & InEntryKey,const int32 InTreeDepth,const ESignalFlowEntryType InTreeDepthLayerGroup,const double InTimestamp)
```

AST · строки 138–142

```
139 Инициализирует — : ISignalFlowNode(InTreeDepth, InTreeDepthLayerGroup, InTimestamp) , EntryKey(InEntryKey)
141 Пустое тело функции.
```

<a id="sym-102258"></a>

## UE::Audio::Insights::FDummyConnectionNode::GetEntryKey

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 144 · function

```
FSignalFlowEntryKey UE::Audio::Insights::FDummyConnectionNode::GetEntryKey() const
```

AST · строки 144–144

```
144 Возвращает EntryKey
```

<a id="sym-102259"></a>

## UE::Audio::Insights::FDummyConnectionNode::IsRealNode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SignalFlowNodes.h, строка 145 · function

```
bool UE::Audio::Insights::FDummyConnectionNode::IsRealNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–145

```
145 Возвращает false
```

<a id="sym-102260"></a>

## UE::Audio::Insights::ENUM_CLASS_FLAGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 31 · prototype

```
UE::Audio::Insights::ENUM_CLASS_FLAGS(ESoundDashboardFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-102261"></a>

## UE::Audio::Insights::FSoundDashboardFilter::FSoundDashboardFilter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 44 · function

```
UE::Audio::Insights::FSoundDashboardFilter::FSoundDashboardFilter(ESoundDashboardFilterFlags InFlags,const FString & InName,const FText & InDisplayName,const FName & InIconName,const FText & InToolTipText,FLinearColor InColor,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 44–57

```
51 Инициализирует — : FGenericFilter<ESoundDashboardFilterFlags>(InCategory, InName, InDisplayName, FGenericFilter<ESoundDashboardFilterFlags>::FOnItemFiltered()) , Flags(InFlags)
54 Записывает в ToolTip значение InToolTipText
55 Записывает в Color значение InColor
56 Записывает в IconName значение InIconName
```

<a id="sym-102262"></a>

## UE::Audio::Insights::FSoundDashboardFilter::IsActive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 59 · function

```
bool UE::Audio::Insights::FSoundDashboardFilter::IsActive() const
```

AST · строки 59–59

```
59 Возвращает bIsActive
```

<a id="sym-102263"></a>

## UE::Audio::Insights::FSoundDashboardFilter::GetFlags

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 60 · function

```
ESoundDashboardFilterFlags UE::Audio::Insights::FSoundDashboardFilter::GetFlags() const
```

AST · строки 60–60

```
60 Возвращает Flags
```

<a id="sym-102264"></a>

## UE::Audio::Insights::FSoundDashboardFilter::ActiveStateChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 63 · function

```
void UE::Audio::Insights::FSoundDashboardFilter::ActiveStateChanged(bool bActive)
```

Выполняет присваивание bIsActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в bIsActive значение bActive
```

<a id="sym-102265"></a>

## UE::Audio::Insights::FSoundDashboardFilter::PassesFilter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 64 · function

```
bool UE::Audio::Insights::FSoundDashboardFilter::PassesFilter(ESoundDashboardFilterFlags InItem) const
```

Возвращает результат EnumHasAnyFlags с аргументами InItem, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает EnumHasAnyFlags(InItem, Flags)
```

<a id="sym-102266"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::FPinnedSoundEntryWrapper

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 78 · prototype

```
UE::Audio::Insights::FPinnedSoundEntryWrapper::FPinnedSoundEntryWrapper()
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-102267"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::FPinnedSoundEntryWrapper

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 79 · prototype

```
UE_API UE::Audio::Insights::FPinnedSoundEntryWrapper::FPinnedSoundEntryWrapper(const TSharedPtr<IDashboardDataTreeViewEntry> & OriginalEntry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100741)

<a id="sym-102268"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::GetPinnedSectionEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 81 · function

```
TSharedPtr<IDashboardDataTreeViewEntry> UE::Audio::Insights::FPinnedSoundEntryWrapper::GetPinnedSectionEntry() const
```

AST · строки 81–81

```
81 Возвращает PinnedSectionEntry
```

<a id="sym-102269"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::GetOriginalDataEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 82 · function

```
TSharedPtr<IDashboardDataTreeViewEntry> UE::Audio::Insights::FPinnedSoundEntryWrapper::GetOriginalDataEntry() const
```

AST · строки 82–82

```
82 Возвращает OriginalDataEntry.IsValid() ? OriginalDataEntry.Pin() : nullptr
```

<a id="sym-102270"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::AddChildEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 84 · prototype

```
UE_API TSharedPtr<FPinnedSoundEntryWrapper> UE::Audio::Insights::FPinnedSoundEntryWrapper::AddChildEntry(const TSharedPtr<IDashboardDataTreeViewEntry> Child)
```

[Разбор связанной реализации](symbols-0101.md#sym-100742)

<a id="sym-102271"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::UpdateParams

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 86 · prototype

```
UE_API void UE::Audio::Insights::FPinnedSoundEntryWrapper::UpdateParams()
```

[Разбор связанной реализации](symbols-0101.md#sym-100743)

<a id="sym-102272"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::CleanUp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 88 · prototype

```
UE_API void UE::Audio::Insights::FPinnedSoundEntryWrapper::CleanUp()
```

[Разбор связанной реализации](symbols-0101.md#sym-100744)

<a id="sym-102273"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::MarkToDelete

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 89 · prototype

```
UE_API void UE::Audio::Insights::FPinnedSoundEntryWrapper::MarkToDelete()
```

[Разбор связанной реализации](symbols-0101.md#sym-100745)

<a id="sym-102274"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::EntryIsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 91 · prototype

```
UE_API bool UE::Audio::Insights::FPinnedSoundEntryWrapper::EntryIsValid() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100746)

<a id="sym-102275"></a>

## UE::Audio::Insights::FPinnedSoundEntryWrapper::FindOriginalEntryInChildren

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 93 · prototype

```
UE_API TSharedPtr<IDashboardDataTreeViewEntry> UE::Audio::Insights::FPinnedSoundEntryWrapper::FindOriginalEntryInChildren(const TSharedPtr<IDashboardDataTreeViewEntry> & RootPinnedEntry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100747)

<a id="sym-102276"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::FSoundDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 105 · prototype

```
UE_API UE::Audio::Insights::FSoundDashboardViewFactory::FSoundDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100748)

<a id="sym-102277"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::~FSoundDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 106 · prototype

```
UE_API UE::Audio::Insights::FSoundDashboardViewFactory::~FSoundDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0101.md#sym-100749)

<a id="sym-102278"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 108 · prototype

```
UE_API FName UE::Audio::Insights::FSoundDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100750)

<a id="sym-102279"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 109 · prototype

```
UE_API FText UE::Audio::Insights::FSoundDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100751)

<a id="sym-102280"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 110 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FSoundDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100752)

<a id="sym-102281"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 111 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FSoundDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100753)

<a id="sym-102282"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 112 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100780)

<a id="sym-102283"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 113 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::ProcessEntries(FTraceTreeDashboardViewFactory::EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0101.md#sym-100804)

<a id="sym-102284"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 115 · prototype

```
UE_API TMap<FName,FSoundPlotsWidgetView::FPlotColumnInfo> UE::Audio::Insights::FSoundDashboardViewFactory::GetPlotColumnInfo()
```

[Разбор связанной реализации](symbols-0101.md#sym-100908)

<a id="sym-102285"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 117 · prototype

```
UE::Audio::Insights::FSoundDashboardViewFactory::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnProcessPlotData,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &,const bool)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProcessPlotData,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-102286"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 120 · prototype

```
UE::Audio::Insights::FSoundDashboardViewFactory::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdatePlotVisibility,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &)
```

Явное объявление · строки 120–120

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdatePlotVisibility,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-102287"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 123 · prototype

```
UE::Audio::Insights::FSoundDashboardViewFactory::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUpdatePlotSelection,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdatePlotSelection,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-102288"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 127 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::BindCommands()
```

[Разбор связанной реализации](symbols-0101.md#sym-100754)

<a id="sym-102289"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 129 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100775)

<a id="sym-102290"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 130 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::GetFilterBarButtonWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100778)

<a id="sym-102291"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SetSearchBoxFilterText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 132 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::SetSearchBoxFilterText(const FText & NewText)
```

[Разбор связанной реализации](symbols-0101.md#sym-100779)

<a id="sym-102292"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::IsRootItem

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 134 · prototype

```
UE_API bool UE::Audio::Insights::FSoundDashboardViewFactory::IsRootItem(const TSharedRef<IDashboardDataTreeViewEntry> & InEntry) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100787)

<a id="sym-102293"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 136 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForRootColumn(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & InColumn,const FText & InValueText)
```

[Разбор связанной реализации](symbols-0101.md#sym-100782)

<a id="sym-102294"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 137 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::GenerateWidgetForColumn(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & InColumn)
```

[Разбор связанной реализации](symbols-0101.md#sym-100788)

<a id="sym-102295"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGenerateRow

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 139 · prototype

```
UE_API TSharedRef<ITableRow> UE::Audio::Insights::FSoundDashboardViewFactory::OnGenerateRow(TSharedPtr<IDashboardDataTreeViewEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0101.md#sym-100801)

<a id="sym-102296"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 141 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0101.md#sym-100813)

<a id="sym-102297"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 142 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataTreeViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0101.md#sym-100816)

<a id="sym-102298"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 143 · prototype

```
UE_API FReply UE::Audio::Insights::FSoundDashboardViewFactory::OnDataRowKeyInput(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100817)

<a id="sym-102299"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetHeaderRowColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 145 · prototype

```
UE_API const TMap<FName,FTraceTreeDashboardViewFactory::FHeaderRowColumnData> & UE::Audio::Insights::FSoundDashboardViewFactory::GetHeaderRowColumns() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100818)

<a id="sym-102300"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnHiddenColumnsListChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 146 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::OnHiddenColumnsListChanged()
```

[Разбор связанной реализации](symbols-0101.md#sym-100819)

<a id="sym-102301"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 147 · prototype

```
UE_API const TMap<FName,FTraceTreeDashboardViewFactory::FColumnData> & UE::Audio::Insights::FSoundDashboardViewFactory::GetColumns() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100820)

<a id="sym-102302"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 149 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::SortTable()
```

[Разбор связанной реализации](symbols-0101.md#sym-100839)

<a id="sym-102303"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::IsColumnSortable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 150 · prototype

```
UE_API bool UE::Audio::Insights::FSoundDashboardViewFactory::IsColumnSortable(const FName & ColumnId) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100854)

<a id="sym-102304"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetTreeItemsSource

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 151 · function

```
TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & UE::Audio::Insights::FSoundDashboardViewFactory::GetTreeItemsSource()
```

Границы Ctags · строки 151–151

```
151 Возвращает FullTree
```

<a id="sym-102305"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ResetTreeData

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 152 · prototype

```
UE_API bool UE::Audio::Insights::FSoundDashboardViewFactory::ResetTreeData()
```

[Разбор связанной реализации](symbols-0101.md#sym-100855)

<a id="sym-102306"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetDisplayedTreeDepth

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 154 · function

```
int32 UE::Audio::Insights::FSoundDashboardViewFactory::GetDisplayedTreeDepth() const
```

AST · строки 154–154

```
154 Возвращает static_cast<int32>(TreeViewingMode)
```

<a id="sym-102307"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ShouldAutoExpand

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 155 · prototype

```
UE_API bool UE::Audio::Insights::FSoundDashboardViewFactory::ShouldAutoExpand(const TSharedPtr<IDashboardDataTreeViewEntry> & Item) const
```

[Разбор связанной реализации](symbols-0101.md#sym-100856)

<a id="sym-102308"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ChangeTreeViewingMode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 157 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::ChangeTreeViewingMode(const ESoundDashboardTreeViewingOptions SelectedMode,const bool bUpdateEditorSettings=true)
```

[Разбор связанной реализации](symbols-0101.md#sym-100806)

<a id="sym-102309"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BuildViewOptionsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 158 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::BuildViewOptionsMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100807)

<a id="sym-102310"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ChangeAutoExpandMode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 160 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::ChangeAutoExpandMode(const ESoundDashboardAutoExpandOptions SelectedMode,const bool bUpdateEditorSettings=true)
```

[Разбор связанной реализации](symbols-0101.md#sym-100808)

<a id="sym-102311"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RefreshExpansionChecks

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 161 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::RefreshExpansionChecks(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100809)

<a id="sym-102312"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BuildAutoExpandMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 162 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::BuildAutoExpandMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100810)

<a id="sym-102313"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BuildVisibleColumnsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 163 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::BuildVisibleColumnsMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0101.md#sym-100811)

<a id="sym-102314"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::FilterText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 165 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::FilterText()
```

[Разбор связанной реализации](symbols-0101.md#sym-100812)

<a id="sym-102315"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 166 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::RecursiveSort(TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & OutTree,TFunctionRef<bool (const FSoundDashboardEntry &,const FSoundDashboardEntry &)> Predicate)
```

[Разбор связанной реализации](symbols-0101.md#sym-100857)

<a id="sym-102316"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SortByPredicate

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 167 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::SortByPredicate(TFunctionRef<bool (const FSoundDashboardEntry &,const FSoundDashboardEntry &)> Predicate)
```

[Разбор связанной реализации](symbols-0101.md#sym-100861)

<a id="sym-102317"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 169 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::OnGetSettingsMenuContent()
```

[Разбор связанной реализации](symbols-0101.md#sym-100862)

<a id="sym-102318"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeSettingsButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 170 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::MakeSettingsButtonWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100871)

<a id="sym-102319"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UpdateMaxStoppedSoundTimeout

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 172 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::UpdateMaxStoppedSoundTimeout()
```

[Разбор связанной реализации](symbols-0101.md#sym-100873)

<a id="sym-102320"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnReadEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 175 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OnReadEditorSettings(const FSoundDashboardSettings & Settings)
```

[Разбор связанной реализации](symbols-0101.md#sym-100874)

<a id="sym-102321"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnWriteEditorSettings

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 176 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OnWriteEditorSettings(FSoundDashboardSettings & Settings)
```

[Разбор связанной реализации](symbols-0101.md#sym-100875)

<a id="sym-102322"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 178 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::MakeMuteSoloWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100767)

<a id="sym-102323"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 180 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::CreateMuteSoloButton(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & InColumn,TFunction<void (const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &)> MuteSoloToggleFunc,TFunctionRef<bool (const IDashboardDataTreeViewEntry &,const bool)> IsMuteSoloFunc)
```

[Разбор связанной реализации](symbols-0101.md#sym-100876)

<a id="sym-102324"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ToggleMuteSoloEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 186 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::ToggleMuteSoloEntries(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & InEntries,const EMuteSoloMode InMuteSoloMode)
```

[Разбор связанной реализации](symbols-0101.md#sym-100880)

<a id="sym-102325"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MuteSoloFilteredEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 187 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::MuteSoloFilteredEntries()
```

[Разбор связанной реализации](symbols-0101.md#sym-100881)

<a id="sym-102326"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::GetSelectedEditableAssets

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 189 · prototype

```
UE_API TArray<TObjectPtr<UObject>> UE::Audio::Insights::FSoundDashboardViewFactory::GetSelectedEditableAssets() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100882)

<a id="sym-102327"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 192 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::OnTimingViewTimeMarkerChanged(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0101.md#sym-100885)

<a id="sym-102328"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::HandleOnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 193 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::HandleOnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0101.md#sym-100886)

<a id="sym-102329"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 195 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::MakeShowPlotWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100890)

<a id="sym-102330"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 197 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundDashboardViewFactory::CreateShowPlotColumnButton(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & InColumn,TFunction<void (const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> &,const bool)> ShowPlotToggleFunc,TFunctionRef<bool (const IDashboardDataTreeViewEntry &)> IsPlotActiveFunc)
```

[Разбор связанной реализации](symbols-0101.md#sym-100896)

<a id="sym-102331"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ToggleShowPlotEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 203 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::ToggleShowPlotEntries(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & InEntries,const bool bShowPlot,const bool bIgnoreCategories=false)
```

[Разбор связанной реализации](symbols-0101.md#sym-100902)

<a id="sym-102332"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlotRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 204 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlotRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const bool bShowPlot)
```

[Разбор связанной реализации](symbols-0101.md#sym-100903)

<a id="sym-102333"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlot

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 205 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlot(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const bool bShowPlot)
```

[Разбор связанной реализации](symbols-0101.md#sym-100905)

<a id="sym-102334"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CleanUpParentPlotEnabledStates

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 206 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::CleanUpParentPlotEnabledStates(const TSet<uint32> & ActiveSoundsToggledOff)
```

[Разбор связанной реализации](symbols-0101.md#sym-100906)

<a id="sym-102335"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlotVisibleRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 208 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::SetShowPlotVisibleRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100904)

<a id="sym-102336"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::PlotFilteredEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 209 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::PlotFilteredEntries()
```

[Разбор связанной реализации](symbols-0101.md#sym-100887)

<a id="sym-102337"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ResetPlots

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 210 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ResetPlots()
```

[Разбор связанной реализации](symbols-0101.md#sym-100888)

<a id="sym-102338"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BroadcastPlotUpdate

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 211 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::BroadcastPlotUpdate()
```

[Разбор связанной реализации](symbols-0101.md#sym-100889)

<a id="sym-102339"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ProcessPlotData

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 212 · prototype

```
void UE::Audio::Insights::FSoundDashboardViewFactory::ProcessPlotData()
```

[Разбор связанной реализации](symbols-0101.md#sym-100907)

<a id="sym-102340"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SelectedItemsIncludesAnAsset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 214 · prototype

```
UE_API bool UE::Audio::Insights::FSoundDashboardViewFactory::SelectedItemsIncludesAnAsset() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100967)

<a id="sym-102341"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::SelectionIncludesUnpinnedItem

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 215 · prototype

```
UE_API bool UE::Audio::Insights::FSoundDashboardViewFactory::SelectionIncludesUnpinnedItem() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100968)

<a id="sym-102342"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::ClearSelection

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 216 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::ClearSelection()
```

[Разбор связанной реализации](symbols-0101.md#sym-100969)

<a id="sym-102343"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::PinSound

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 218 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::PinSound()
```

[Разбор связанной реализации](symbols-0101.md#sym-100970)

<a id="sym-102344"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSound

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 219 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSound()
```

[Разбор связанной реализации](symbols-0101.md#sym-100971)

<a id="sym-102345"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::PinSelectedItems

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 221 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::PinSelectedItems(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedItems)
```

[Разбор связанной реализации](symbols-0101.md#sym-100972)

<a id="sym-102346"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSelectedItems

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 222 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::UnpinSelectedItems(const TSharedPtr<FPinnedSoundEntryWrapper> & PinnedWrapperEntry,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedItems,const bool bSelectionContainsAssets)
```

[Разбор связанной реализации](symbols-0101.md#sym-100973)

<a id="sym-102347"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RecreatePinnedEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 224 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::RecreatePinnedEntries(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100975)

<a id="sym-102348"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::MarkBranchAsPinned

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 226 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::MarkBranchAsPinned(const TSharedPtr<IDashboardDataTreeViewEntry> Entry,const bool bIsPinned)
```

[Разбор связанной реализации](symbols-0101.md#sym-100976)

<a id="sym-102349"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::InitPinnedItemEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 227 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::InitPinnedItemEntries()
```

[Разбор связанной реализации](symbols-0101.md#sym-100977)

<a id="sym-102350"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::CreatePinnedEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 228 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::CreatePinnedEntry(TSharedPtr<IDashboardDataTreeViewEntry> Entry)
```

[Разбор связанной реализации](symbols-0101.md#sym-100978)

<a id="sym-102351"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::UpdatePinnedSection

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 229 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::UpdatePinnedSection()
```

[Разбор связанной реализации](symbols-0101.md#sym-100980)

<a id="sym-102352"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::RebuildPinnedSection

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 230 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::RebuildPinnedSection()
```

[Разбор связанной реализации](symbols-0101.md#sym-100981)

<a id="sym-102353"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::BrowseSoundAsset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 233 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::BrowseSoundAsset() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100982)

<a id="sym-102354"></a>

## UE::Audio::Insights::FSoundDashboardViewFactory::OpenSoundAsset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundDashboardViewFactory.h, строка 234 · prototype

```
UE_API void UE::Audio::Insights::FSoundDashboardViewFactory::OpenSoundAsset() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100983)

<a id="sym-102355"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::~FSoundPlotsDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 18 · prototype

```
UE::Audio::Insights::FSoundPlotsDashboardViewFactory::~FSoundPlotsDashboardViewFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102356"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 20 · prototype

```
UE_API FName UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100985)

<a id="sym-102357"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 21 · prototype

```
UE_API FText UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100986)

<a id="sym-102358"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 22 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100987)

<a id="sym-102359"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 23 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FSoundPlotsDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0101.md#sym-100988)

<a id="sym-102360"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 24 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundPlotsDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0101.md#sym-100989)

<a id="sym-102361"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::InitPlots

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 26 · prototype

```
UE_API void UE::Audio::Insights::FSoundPlotsDashboardViewFactory::InitPlots(const TSharedRef<FSoundDashboardViewFactory> SoundsDashboard)
```

[Разбор связанной реализации](symbols-0101.md#sym-100990)

<a id="sym-102362"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::ProcessPlotData

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 31 · prototype

```
void UE::Audio::Insights::FSoundPlotsDashboardViewFactory::ProcessPlotData(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & DataViewEntries,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries,const bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-0101.md#sym-100992)

<a id="sym-102363"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::UpdatePlotVisibility

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 33 · prototype

```
void UE::Audio::Insights::FSoundPlotsDashboardViewFactory::UpdatePlotVisibility(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & DataViewEntries)
```

[Разбор связанной реализации](symbols-0101.md#sym-100993)

<a id="sym-102364"></a>

## UE::Audio::Insights::FSoundPlotsDashboardViewFactory::UpdatePlotSelection

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsDashboardViewFactory.h, строка 34 · prototype

```
void UE::Audio::Insights::FSoundPlotsDashboardViewFactory::UpdatePlotSelection(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries)
```

[Разбор связанной реализации](symbols-0101.md#sym-100994)

<a id="sym-102365"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::FSoundPlotsWidgetView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 34 · prototype

```
UE_API UE::Audio::Insights::FSoundPlotsWidgetView::FSoundPlotsWidgetView(TMap<FName,FSoundPlotsWidgetView::FPlotColumnInfo> && InColumnInfo,const TFunction<bool (const IDashboardDataTreeViewEntry & InEntry)> InIsPlotEnabledForEntryFunc)
```

[Разбор связанной реализации](symbols-0101.md#sym-100995)

<a id="sym-102366"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::~FSoundPlotsWidgetView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 35 · prototype

```
UE_API UE::Audio::Insights::FSoundPlotsWidgetView::~FSoundPlotsWidgetView()
```

[Разбор связанной реализации](symbols-0101.md#sym-100996)

<a id="sym-102367"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 37 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSoundPlotsWidgetView::MakeWidget()
```

[Разбор связанной реализации](symbols-0101.md#sym-100997)

<a id="sym-102368"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ProcessPlotData

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 38 · prototype

```
UE_API void UE::Audio::Insights::FSoundPlotsWidgetView::ProcessPlotData(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & DataViewEntries,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries,const bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-0101.md#sym-100998)

<a id="sym-102369"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotVisibility

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 39 · prototype

```
UE_API void UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotVisibility(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & DataViewEntries)
```

[Разбор связанной реализации](symbols-0101.md#sym-101000)

<a id="sym-102370"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotSelection

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 41 · prototype

```
UE_API void UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotSelection(const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries)
```

[Разбор связанной реализации](symbols-0102.md#sym-101001)

<a id="sym-102371"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnAnalysisStarting

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 49 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnAnalysisStarting(const double Timestamp)
```

[Разбор связанной реализации](symbols-0102.md#sym-101002)

<a id="sym-102372"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEStarted

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 51 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEStarted(bool bSimulating)
```

[Разбор связанной реализации](symbols-0102.md#sym-101003)

<a id="sym-102373"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEStopped

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 52 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEStopped(bool bSimulating)
```

[Разбор связанной реализации](symbols-0102.md#sym-101004)

<a id="sym-102374"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEPaused

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 53 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEPaused(bool bSimulating)
```

[Разбор связанной реализации](symbols-0102.md#sym-101005)

<a id="sym-102375"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEResumed

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 54 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnPIEResumed(bool bSimulating)
```

[Разбор связанной реализации](symbols-0102.md#sym-101006)

<a id="sym-102376"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnTraceStopped

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 56 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnTraceStopped(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

[Разбор связанной реализации](symbols-0102.md#sym-101007)

<a id="sym-102377"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnAudioInsightsComponentTabSpawn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 58 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnAudioInsightsComponentTabSpawn()
```

[Разбор связанной реализации](symbols-0102.md#sym-101008)

<a id="sym-102378"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnSessionAnalysisCompleted

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 59 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnSessionAnalysisCompleted()
```

[Разбор связанной реализации](symbols-0102.md#sym-101009)

<a id="sym-102379"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 62 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnTimingViewTimeMarkerChanged(double InTimeMarker)
```

[Разбор связанной реализации](symbols-0102.md#sym-101010)

<a id="sym-102380"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 63 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::OnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0102.md#sym-101011)

<a id="sym-102381"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::OnHandleKeyDown

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 65 · prototype

```
FReply UE::Audio::Insights::FSoundPlotsWidgetView::OnHandleKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0102.md#sym-101012)

<a id="sym-102382"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 67 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSoundPlotsWidgetView::MakePlotsWidget()
```

[Разбор связанной реализации](symbols-0102.md#sym-101013)

<a id="sym-102383"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 68 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::ConstructPlotsWidgetContents()
```

[Разбор связанной реализации](symbols-0102.md#sym-101031)

<a id="sym-102384"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::BindCommands

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 69 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::BindCommands()
```

[Разбор связанной реализации](symbols-0102.md#sym-101040)

<a id="sym-102385"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ResetInspectTimestamp

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 70 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::ResetInspectTimestamp()
```

[Разбор связанной реализации](symbols-0102.md#sym-101042)

<a id="sym-102386"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::CollectDataRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 72 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::CollectDataRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & SelectedEntries,bool & bOutHasNewMetadata)
```

[Разбор связанной реализации](symbols-0102.md#sym-101043)

<a id="sym-102387"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::ResetPlots

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 73 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::ResetPlots()
```

[Разбор связанной реализации](symbols-0102.md#sym-101045)

<a id="sym-102388"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotVisibilityRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 75 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlotVisibilityRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & Entry)
```

[Разбор связанной реализации](symbols-0102.md#sym-101046)

<a id="sym-102389"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlot

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 77 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::UpdatePlot()
```

[Разбор связанной реализации](symbols-0102.md#sym-101044)

<a id="sym-102390"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnDataFunc

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 80 · prototype

```
const TFunction<const::Audio::TCircularAudioBuffer<FDataPoint> & (const IDashboardDataTreeViewEntry & InEntry)> UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnDataFunc(const FName & ColumnName)
```

Комментарий исходника

```
Column information used by plot widgets, keyed by column name. These keys should be a subset of the keys in GetColumns().
```

<a id="sym-102391"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnUnitConversionFunc

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 81 · prototype

```
const TFunction<float (const float)> UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnUnitConversionFunc(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0102.md#sym-101048)

<a id="sym-102392"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnNumberFormat

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 82 · prototype

```
const FNumberFormattingOptions * UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnNumberFormat(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0102.md#sym-101049)

<a id="sym-102393"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnCustomizedOrDefaultYRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 83 · prototype

```
FFloatInterval UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnCustomizedOrDefaultYRange(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0102.md#sym-101050)

<a id="sym-102394"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 84 · prototype

```
const FText UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnDisplayName(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0102.md#sym-101051)

<a id="sym-102395"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetAdditionalTooltipText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 85 · prototype

```
FText UE::Audio::Insights::FSoundPlotsWidgetView::GetAdditionalTooltipText() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101052)

<a id="sym-102396"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnYRangeFloatMetaData

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 87 · prototype

```
TOptional<float> UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnYRangeFloatMetaData(const FName & ColumnName,const FName & MetaDataKey)
```

[Разбор связанной реализации](symbols-0102.md#sym-101053)

<a id="sym-102397"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnCustomizedYRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 88 · prototype

```
TOptional<FFloatInterval> UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnCustomizedYRange(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0102.md#sym-101054)

<a id="sym-102398"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnUseCustomYRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 89 · prototype

```
bool UE::Audio::Insights::FSoundPlotsWidgetView::GetPlotColumnUseCustomYRange(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0102.md#sym-101055)

<a id="sym-102399"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnUseCustomYRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 90 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnUseCustomYRange(const FName & ColumnName,bool bUseCustomYRange)
```

[Разбор связанной реализации](symbols-0102.md#sym-101056)

<a id="sym-102400"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnCustomYRangeMin

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 91 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnCustomYRangeMin(const FName & ColumnName,float Value,TOptional<ETextCommit::Type> CommitType=NullOpt)
```

[Разбор связанной реализации](symbols-0102.md#sym-101057)

<a id="sym-102401"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnCustomYRangeMax

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 92 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::SetPlotColumnCustomYRangeMax(const FName & ColumnName,float Value,TOptional<ETextCommit::Type> CommitType=NullOpt)
```

[Разбор связанной реализации](symbols-0102.md#sym-101058)

<a id="sym-102402"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::SetTimestampFromCurveView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 93 · prototype

```
void UE::Audio::Insights::FSoundPlotsWidgetView::SetTimestampFromCurveView(const double Timestamp)
```

[Разбор связанной реализации](symbols-0102.md#sym-101059)

<a id="sym-102403"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetViewRange

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 95 · prototype

```
TRange<double> UE::Audio::Insights::FSoundPlotsWidgetView::GetViewRange()
```

[Разбор связанной реализации](symbols-0102.md#sym-101060)

<a id="sym-102404"></a>

## UE::Audio::Insights::FSoundPlotsWidgetView::GetIsPlotEnabledForEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SoundPlotsWidgetView.h, строка 97 · prototype

```
bool UE::Audio::Insights::FSoundPlotsWidgetView::GetIsPlotEnabledForEntry(const IDashboardDataTreeViewEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101061)

<a id="sym-102405"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::FSubmixDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 17 · prototype

```
UE_API UE::Audio::Insights::FSubmixDashboardViewFactory::FSubmixDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0102.md#sym-101063)

<a id="sym-102406"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::~FSubmixDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 18 · prototype

```
UE_API UE::Audio::Insights::FSubmixDashboardViewFactory::~FSubmixDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0102.md#sym-101064)

<a id="sym-102407"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 20 · prototype

```
UE_API FName UE::Audio::Insights::FSubmixDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101065)

<a id="sym-102408"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 21 · prototype

```
UE_API FText UE::Audio::Insights::FSubmixDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101066)

<a id="sym-102409"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 22 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FSubmixDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101067)

<a id="sym-102410"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 23 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FSubmixDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101068)

<a id="sym-102411"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 24 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSubmixDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0102.md#sym-101077)

<a id="sym-102412"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SendSubmixEnvelopeFollowerCVar

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 26 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::SendSubmixEnvelopeFollowerCVar(const bool bEnableEnvelopeFollower,const FSubmixDashboardEntry & SubmixDashboardEntry)
```

[Разбор связанной реализации](symbols-0102.md#sym-101078)

<a id="sym-102413"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 29 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FSubmixDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0102.md#sym-101069)

<a id="sym-102414"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 30 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::ProcessEntries(FTraceTableDashboardViewFactory::EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0102.md#sym-101075)

<a id="sym-102415"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 31 · prototype

```
UE_API const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & UE::Audio::Insights::FSubmixDashboardViewFactory::GetColumns() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101080)

<a id="sym-102416"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::RebuildAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 33 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::RebuildAudioMeters() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101089)

<a id="sym-102417"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::ShouldUpdateAudioMeter

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 34 · prototype

```
UE_API bool UE::Audio::Insights::FSubmixDashboardViewFactory::ShouldUpdateAudioMeter(const FSubmixDashboardEntry & InSubmixDashboardEntry) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101090)

<a id="sym-102418"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::UpdateAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 35 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::UpdateAudioMeters() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101091)

<a id="sym-102419"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::ReactivateAudioMeters

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 36 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::ReactivateAudioMeters()
```

[Разбор связанной реализации](symbols-0102.md#sym-101095)

<a id="sym-102420"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SetSubmixEnvelopeFollowerEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 38 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::SetSubmixEnvelopeFollowerEnabled(const FSubmixDashboardEntry & InSubmixDashboardEntry,const bool bInEnabled)
```

[Разбор связанной реализации](symbols-0102.md#sym-101079)

<a id="sym-102421"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 40 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::SortTable()
```

[Разбор связанной реализации](symbols-0102.md#sym-101084)

<a id="sym-102422"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixAdded

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 42 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixAdded(const uint32 InSubmixId)
```

[Разбор связанной реализации](symbols-0102.md#sym-101092)

<a id="sym-102423"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixRemoved

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 43 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixRemoved(const uint32 InSubmixId)
```

[Разбор связанной реализации](symbols-0102.md#sym-101093)

<a id="sym-102424"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixLoaded

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 44 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnSubmixLoaded(const uint32 InSubmixId)
```

[Разбор связанной реализации](symbols-0102.md#sym-101097)

<a id="sym-102425"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnTimeMarkerUpdated

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 45 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnTimeMarkerUpdated()
```

[Разбор связанной реализации](symbols-0102.md#sym-101098)

<a id="sym-102426"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnTimeControlMethodReset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 46 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::HandleOnTimeControlMethodReset()
```

[Разбор связанной реализации](symbols-0102.md#sym-101099)

<a id="sym-102427"></a>

## UE::Audio::Insights::FSubmixDashboardViewFactory::RequestListRefresh

Plugins/AudioInsights/Source/AudioInsights/Public/Views/SubmixDashboardViewFactory.h, строка 48 · prototype

```
UE_API void UE::Audio::Insights::FSubmixDashboardViewFactory::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0102.md#sym-101100)

<a id="sym-102428"></a>

## UE::Audio::Insights::SScrollableListView::Construct

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 22 · function

```
void UE::Audio::Insights::SScrollableListView::Construct(const typename SListView<ItemType>::FArguments & InArgs)
```

AST · строки 22–25

```
24 Вызывает SListView<ItemType>::Construct(InArgs)
```

<a id="sym-102429"></a>

## UE::Audio::Insights::SScrollableListView::OnMouseWheel

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 27 · function

```
FReply UE::Audio::Insights::SScrollableListView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 27–32

```
29 Вызывает OnMouseWheelDetected.Broadcast()
31 Возвращает SListView<ItemType>::OnMouseWheel(MyGeometry, MouseEvent)
```

<a id="sym-102430"></a>

## UE::Audio::Insights::SScrollableListView::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 34 · prototype

```
UE::Audio::Insights::SScrollableListView::DECLARE_MULTICAST_DELEGATE(FOnMouseWheel)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMouseWheel). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-102431"></a>

## UE::Audio::Insights::IObjectDashboardEntry::~IObjectDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 41 · prototype

```
UE::Audio::Insights::IObjectDashboardEntry::~IObjectDashboardEntry()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102432"></a>

## UE::Audio::Insights::IObjectDashboardEntry::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 43 · prototype

```
FText UE::Audio::Insights::IObjectDashboardEntry::GetDisplayName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102433"></a>

## UE::Audio::Insights::IObjectDashboardEntry::GetObjectPath

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 44 · function

```
FString UE::Audio::Insights::IObjectDashboardEntry::GetObjectPath() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FString()
```

<a id="sym-102434"></a>

## UE::Audio::Insights::IObjectDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 45 · prototype

```
const UObject * UE::Audio::Insights::IObjectDashboardEntry::GetObject() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102435"></a>

## UE::Audio::Insights::IObjectDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 46 · prototype

```
UObject * UE::Audio::Insights::IObjectDashboardEntry::GetObject()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102436"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::~FSoundAssetDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 51 · prototype

```
UE::Audio::Insights::FSoundAssetDashboardEntry::~FSoundAssetDashboardEntry()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102437"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 53 · prototype

```
UE_API FText UE::Audio::Insights::FSoundAssetDashboardEntry::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101131)

<a id="sym-102438"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::GetObjectPath

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 54 · function

```
FString UE::Audio::Insights::FSoundAssetDashboardEntry::GetObjectPath() const
```

AST · строки 54–54

```
54 Возвращает Name
```

<a id="sym-102439"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 55 · prototype

```
UE_API const UObject * UE::Audio::Insights::FSoundAssetDashboardEntry::GetObject() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101132)

<a id="sym-102440"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 56 · prototype

```
UE_API UObject * UE::Audio::Insights::FSoundAssetDashboardEntry::GetObject()
```

[Разбор связанной реализации](symbols-0102.md#sym-101133)

<a id="sym-102441"></a>

## UE::Audio::Insights::FSoundAssetDashboardEntry::IsValid

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 57 · prototype

```
UE_API bool UE::Audio::Insights::FSoundAssetDashboardEntry::IsValid() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101134)

<a id="sym-102442"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::FTraceTableDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 69 · prototype

```
UE_API UE::Audio::Insights::FTraceTableDashboardViewFactory::FTraceTableDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0102.md#sym-101103)

<a id="sym-102443"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::~FTraceTableDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 70 · prototype

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::~FTraceTableDashboardViewFactory()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102444"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 75 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::SLATE_BEGIN_ARGS(SRowWidget)
```

AST · строки 75–77

```
76 Инициализирует — : _Style(nullptr)
77 Пустое тело функции.
```

<a id="sym-102445"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::SLATE_STYLE_ARGUMENT

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 78 · prototype

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-102446"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 82 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::SRowWidget::GenerateWidgetForColumn(const FName & Column)
```

[Разбор связанной реализации](symbols-0102.md#sym-101102)

<a id="sym-102447"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 89 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & Column)
```

[Разбор связанной реализации](symbols-0102.md#sym-101104)

<a id="sym-102448"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 90 · prototype

```
UE_API FReply UE::Audio::Insights::FTraceTableDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101111)

<a id="sym-102449"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 91 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0102.md#sym-101123)

<a id="sym-102450"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 92 · prototype

```
UE_API void UE::Audio::Insights::FTraceTableDashboardViewFactory::RefreshFilteredEntriesListView()
```

[Разбор связанной реализации](symbols-0102.md#sym-101127)

<a id="sym-102451"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::FilterEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 96 · function

```
bool UE::Audio::Insights::FTraceTableDashboardViewFactory::FilterEntries(TFunctionRef<bool (const IDashboardDataViewEntry &)> IsFiltered)
```

AST · строки 96–139

```
98 Объявляет — const TSharedPtr<const TableProviderType> Provider = FindProvider<const TableProviderType>();
99 Если (Provider.IsValid())
101   Если (const typename TableProviderType::FDeviceData* DeviceData = Provider->FindFilteredDeviceData())
103     Вызывает DataViewEntries.Reset()
105     Объявляет — auto TransformEntry = [](const typename TableProviderType::FEntryPair& Pair) { return StaticCastSharedPtr<IDashboardDataViewEntry>(Pair.Value); };
110     Если (SearchBoxFilterText.IsEmpty() && !FilterBarButton.IsValid())
112       Вызывает Algo::Transform(*DeviceData, DataViewEntries, TransformEntry)
114     Иначе
116       Объявляет — auto FilterEntry = [this, &IsFiltered](const typename TableProviderType::FEntryPair& Pair) { return IsFiltered((const IDashboardDataViewEntry&)(*Pair.Value)); };
120       Вызывает Algo::TransformIf(*DeviceData, DataViewEntries, FilterEntry, TransformEntry)
124     Вызывает RequestSort()
126     Возвращает true
128   Иначе
130     Если (!DataViewEntries.IsEmpty())
132       Вызывает DataViewEntries.Empty()
133       Возвращает true
138 Возвращает false
```

<a id="sym-102452"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::FilterEntries::__anonba8dcc0e0102

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 106 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::FilterEntries::__anonba8dcc0e0102(const typename TableProviderType::FEntryPair& Pair)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Возвращает StaticCastSharedPtr<IDashboardDataViewEntry>(Pair.Value)
```

<a id="sym-102453"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::FilterEntries::__anonba8dcc0e0202

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 117 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::FilterEntries::__anonba8dcc0e0202(const typename TableProviderType::FEntryPair& Pair)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [this, &IsFiltered]
118 Возвращает IsFiltered((const IDashboardDataViewEntry&)(*Pair.Value))
```

<a id="sym-102454"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SortByPredicate

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 142 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::SortByPredicate(TFunctionRef<bool (const TDataViewEntry &,const TDataViewEntry &)> Predicate)
```

AST · строки 142–163

```
144 Объявляет — auto SortDashboardEntries = [this](const TSharedPtr<IDashboardDataViewEntry>& First, const TSharedPtr<IDashboardDataViewEntry>& Second, TFunctionRef<bool(const TDataViewEntry&, const TDataViewEntry&)> Predicate_Internal) { return Predicate_Internal(CastEntry<TDataViewEntry>(*First), CastEntry<TDataViewEntry>(*Second)); };
149 Если (SortMode == EColumnSortMode::Ascending)
151   Вызывает DataViewEntries.Sort([&SortDashboardEntries, &Predicate](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { return SortDashboardEntries(A, B, Predicate); })
156 Иначе
156   Если (SortMode == EColumnSortMode::Descending)
158     Вызывает DataViewEntries.Sort([&SortDashboardEntries, &Predicate](const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B) { return SortDashboardEntries(B, A, Predicate); })
```

<a id="sym-102455"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SortByPredicate::__anonba8dcc0e0302

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 145 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::SortByPredicate::__anonba8dcc0e0302(const TSharedPtr<IDashboardDataViewEntry>& First, const TSharedPtr<IDashboardDataViewEntry>& Second, TFunctionRef<bool(const TDataViewEntry&, const TDataViewEntry&)> Predicate_Internal)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
146 Возвращает Predicate_Internal(CastEntry<TDataViewEntry>(*First), CastEntry<TDataViewEntry>(*Second))
```

<a id="sym-102456"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SortByPredicate::__anonba8dcc0e0402

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 152 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::SortByPredicate::__anonba8dcc0e0402(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [&SortDashboardEntries, &Predicate]
153 Возвращает SortDashboardEntries(A, B, Predicate)
```

<a id="sym-102457"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SortByPredicate::__anonba8dcc0e0502

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 159 · function

```
UE::Audio::Insights::FTraceTableDashboardViewFactory::SortByPredicate::__anonba8dcc0e0502(const TSharedPtr<IDashboardDataViewEntry>& A, const TSharedPtr<IDashboardDataViewEntry>& B)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [&SortDashboardEntries, &Predicate]
160 Возвращает SortDashboardEntries(B, A, Predicate)
```

<a id="sym-102458"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::IsDebugDrawEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 166 · function

```
bool UE::Audio::Insights::FTraceTableDashboardViewFactory::IsDebugDrawEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-102459"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::DebugDraw

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 167 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::DebugDraw(float InElapsed,const TArray<TSharedPtr<IDashboardDataViewEntry>> & InSelectedItems,::Audio::FDeviceId InAudioDeviceId) const
```

Границы Ctags · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-102460"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 185 · prototype

```
const TMap<FName,FColumnData> & UE::Audio::Insights::FTraceTableDashboardViewFactory::GetColumns() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102461"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GetSearchFilterText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 187 · prototype

```
UE_API const FText & UE::Audio::Insights::FTraceTableDashboardViewFactory::GetSearchFilterText() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101130)

<a id="sym-102462"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 189 · prototype

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::SortTable()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102463"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::IsColumnSortable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 190 · function

```
bool UE::Audio::Insights::FTraceTableDashboardViewFactory::IsColumnSortable(const FName & ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 190–190

```
190 Возвращает true
```

<a id="sym-102464"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnHiddenColumnsListChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 192 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::OnHiddenColumnsListChanged()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-102465"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateFilterBarButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 194 · function

```
TSharedPtr<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateFilterBarButtonWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 194–194

```
194 Возвращает nullptr
```

<a id="sym-102466"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateFilterBarWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 195 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateFilterBarWidget()
```

AST · строки 195–195

```
195 Возвращает SNullWidget::NullWidget
```

<a id="sym-102467"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateSettingsButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 197 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateSettingsButtonWidget()
```

[Разбор связанной реализации](symbols-0102.md#sym-101116)

<a id="sym-102468"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnGetSettingsMenuContent

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 198 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::OnGetSettingsMenuContent()
```

AST · строки 198–198

```
198 Возвращает SNullWidget::NullWidget
```

<a id="sym-102469"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnGetSettingsMenuToolTip

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 199 · function

```
FText UE::Audio::Insights::FTraceTableDashboardViewFactory::OnGetSettingsMenuToolTip()
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает FText::GetEmpty()
```

<a id="sym-102470"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 201 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0102.md#sym-101117)

<a id="sym-102471"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 202 · prototype

```
UE_API void UE::Audio::Insights::FTraceTableDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0102.md#sym-101118)

<a id="sym-102472"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::ClearSelectionOnClick

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 203 · function

```
bool UE::Audio::Insights::FTraceTableDashboardViewFactory::ClearSelectionOnClick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 203–203

```
203 Возвращает false
```

<a id="sym-102473"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::EnableHorizontalScrollBox

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 205 · function

```
bool UE::Audio::Insights::FTraceTableDashboardViewFactory::EnableHorizontalScrollBox() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–205

```
205 Возвращает true
```

<a id="sym-102474"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnListViewScrolled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 206 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::OnListViewScrolled(double InScrollOffset)
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-102475"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnFinishedScrolling

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 207 · function

```
void UE::Audio::Insights::FTraceTableDashboardViewFactory::OnFinishedScrolling()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-102476"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GetRowStyle

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 209 · function

```
const FTableRowStyle * UE::Audio::Insights::FTraceTableDashboardViewFactory::GetRowStyle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 209–209

```
209 Возвращает nullptr
```

<a id="sym-102477"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GetRowColor

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 210 · prototype

```
UE_API FSlateColor UE::Audio::Insights::FTraceTableDashboardViewFactory::GetRowColor(const TSharedPtr<IDashboardDataViewEntry> & InRowDataPtr)
```

[Разбор связанной реализации](symbols-0102.md#sym-101119)

<a id="sym-102478"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::UpdateDebugDraw

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 227 · prototype

```
UE_API void UE::Audio::Insights::FTraceTableDashboardViewFactory::UpdateDebugDraw(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0102.md#sym-101128)

<a id="sym-102479"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeHeaderRowWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 230 · prototype

```
UE_API TSharedRef<SHeaderRow> UE::Audio::Insights::FTraceTableDashboardViewFactory::MakeHeaderRowWidget()
```

[Разбор связанной реализации](symbols-0102.md#sym-101120)

<a id="sym-102480"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::SetSearchBoxFilterText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 231 · prototype

```
UE_API void UE::Audio::Insights::FTraceTableDashboardViewFactory::SetSearchBoxFilterText(const FText & NewText)
```

[Разбор связанной реализации](symbols-0102.md#sym-101126)

<a id="sym-102481"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::GetColumnSortMode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 233 · prototype

```
UE_API EColumnSortMode::Type UE::Audio::Insights::FTraceTableDashboardViewFactory::GetColumnSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101112)

<a id="sym-102482"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::RequestSort

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 234 · prototype

```
UE_API void UE::Audio::Insights::FTraceTableDashboardViewFactory::RequestSort()
```

[Разбор связанной реализации](symbols-0102.md#sym-101113)

<a id="sym-102483"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::OnColumnSortModeChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 235 · prototype

```
UE_API void UE::Audio::Insights::FTraceTableDashboardViewFactory::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0102.md#sym-101114)

<a id="sym-102484"></a>

## UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateHorizontalScrollBox

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 237 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTableDashboardViewFactory::CreateHorizontalScrollBox()
```

[Разбор связанной реализации](symbols-0102.md#sym-101115)

<a id="sym-102485"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::~FTraceObjectTableDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 245 · prototype

```
UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::~FTraceObjectTableDashboardViewFactory()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102486"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 247 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GenerateWidgetForColumn(TSharedRef<IDashboardDataViewEntry> InRowData,const FName & Column)
```

[Разбор связанной реализации](symbols-0102.md#sym-101135)

<a id="sym-102487"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 248 · prototype

```
UE_API FReply UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101144)

<a id="sym-102488"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 249 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0102.md#sym-101145)

<a id="sym-102489"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 250 · prototype

```
UE_API void UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0102.md#sym-101154)

<a id="sym-102490"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeAssetMenuBar

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 254 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::MakeAssetMenuBar() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101146)

<a id="sym-102491"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GetSelectedEditableAssets

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 256 · prototype

```
UE_API TArray<UObject * > UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::GetSelectedEditableAssets() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101149)

<a id="sym-102492"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OpenAsset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 258 · prototype

```
UE_API bool UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::OpenAsset() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101152)

<a id="sym-102493"></a>

## UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::BrowseToAsset

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TableDashboardViewFactory.h, строка 259 · prototype

```
UE_API bool UE::Audio::Insights::FTraceObjectTableDashboardViewFactory::BrowseToAsset() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101153)

<a id="sym-102494"></a>

## UE::Audio::Insights::IObjectTreeDashboardEntry::~IObjectTreeDashboardEntry

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 25 · prototype

```
UE::Audio::Insights::IObjectTreeDashboardEntry::~IObjectTreeDashboardEntry()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102495"></a>

## UE::Audio::Insights::IObjectTreeDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 27 · prototype

```
TObjectPtr<UObject> UE::Audio::Insights::IObjectTreeDashboardEntry::GetObject()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102496"></a>

## UE::Audio::Insights::IObjectTreeDashboardEntry::GetObject

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 28 · prototype

```
const TObjectPtr<UObject> UE::Audio::Insights::IObjectTreeDashboardEntry::GetObject() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102497"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::FTraceTreeDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 39 · prototype

```
UE_API UE::Audio::Insights::FTraceTreeDashboardViewFactory::FTraceTreeDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0102.md#sym-101159)

<a id="sym-102498"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::~FTraceTreeDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 40 · prototype

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::~FTraceTreeDashboardViewFactory()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102499"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 45 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::SLATE_BEGIN_ARGS(SRowWidget)
```

AST · строки 45–47

```
46 Инициализирует — : _RenderOpacity(1.0f)
47 Пустое тело функции.
```

<a id="sym-102500"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::SLATE_ATTRIBUTE

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 48 · prototype

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::SLATE_ATTRIBUTE(float,RenderOpacity)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-102501"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 52 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::GenerateWidgetForColumn(const FName & Column)
```

[Разбор связанной реализации](symbols-0102.md#sym-101156)

<a id="sym-102502"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::Tick

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 53 · prototype

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::SRowWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0102.md#sym-101157)

<a id="sym-102503"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetFilterBarWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 79 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetFilterBarWidget()
```

[Разбор связанной реализации](symbols-0102.md#sym-101160)

<a id="sym-102504"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetFilterBarButtonWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 80 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetFilterBarButtonWidget()
```

[Разбор связанной реализации](symbols-0102.md#sym-101158)

<a id="sym-102505"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 82 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0102.md#sym-101161)

<a id="sym-102506"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GenerateWidgetForColumn

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 84 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::GenerateWidgetForColumn(const TSharedRef<FTraceTreeDashboardViewFactory::SRowWidget> & InRowWidget,const TSharedRef<IDashboardDataTreeViewEntry> & InRowData,const FName & Column)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102507"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnGenerateRow

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 86 · prototype

```
UE_API TSharedRef<ITableRow> UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnGenerateRow(TSharedPtr<IDashboardDataTreeViewEntry> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0102.md#sym-101167)

<a id="sym-102508"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 88 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0102.md#sym-101168)

<a id="sym-102509"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 90 · prototype

```
UE_API void UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataTreeViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0102.md#sym-101169)

<a id="sym-102510"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 91 · prototype

```
UE_API FReply UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101170)

<a id="sym-102511"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetSearchFilterText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 93 · prototype

```
UE_API const FText & UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetSearchFilterText() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101171)

<a id="sym-102512"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SetSearchBoxFilterText

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 94 · prototype

```
UE_API void UE::Audio::Insights::FTraceTreeDashboardViewFactory::SetSearchBoxFilterText(const FText & NewText)
```

[Разбор связанной реализации](symbols-0102.md#sym-101172)

<a id="sym-102513"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::RefreshFilteredEntriesListView

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 96 · prototype

```
UE_API void UE::Audio::Insights::FTraceTreeDashboardViewFactory::RefreshFilteredEntriesListView()
```

[Разбор связанной реализации](symbols-0102.md#sym-101173)

<a id="sym-102514"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetHeaderRowColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 98 · prototype

```
const TMap<FName,FHeaderRowColumnData> & UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetHeaderRowColumns() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102515"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnHiddenColumnsListChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 99 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnHiddenColumnsListChanged()
```

Границы Ctags · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-102516"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 100 · prototype

```
const TMap<FName,FColumnData> & UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetColumns() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102517"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 102 · prototype

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::SortTable()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102518"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::IsColumnSortable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 103 · function

```
bool UE::Audio::Insights::FTraceTreeDashboardViewFactory::IsColumnSortable(const FName & ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-102519"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetTreeItemsSource

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 105 · function

```
TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetTreeItemsSource()
```

Границы Ctags · строки 105–105

```
105 Возвращает DataViewEntries
```

<a id="sym-102520"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetDisplayedTreeDepth

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 107 · function

```
int32 UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetDisplayedTreeDepth() const
```

AST · строки 107–107

```
107 Возвращает 0
```

<a id="sym-102521"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::ShouldAutoExpand

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 109 · function

```
bool UE::Audio::Insights::FTraceTreeDashboardViewFactory::ShouldAutoExpand(const TSharedPtr<IDashboardDataTreeViewEntry> & Item) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-102522"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::ResetTreeData

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 111 · function

```
bool UE::Audio::Insights::FTraceTreeDashboardViewFactory::ResetTreeData()
```

AST · строки 111–120

```
113 Если (!DataViewEntries.IsEmpty())
115   Вызывает DataViewEntries.Empty()
116   Возвращает true
119 Возвращает false
```

<a id="sym-102523"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::IsDebugDrawEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 123 · function

```
bool UE::Audio::Insights::FTraceTreeDashboardViewFactory::IsDebugDrawEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-102524"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::DebugDraw

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 124 · function

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::DebugDraw(float InElapsed,const TArray<TSharedPtr<IDashboardDataTreeViewEntry>> & InSelectedItems,::Audio::FDeviceId InAudioDeviceId) const
```

Границы Ctags · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-102525"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::FilterEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 128 · function

```
bool UE::Audio::Insights::FTraceTreeDashboardViewFactory::FilterEntries(TFunctionRef<bool (IDashboardDataTreeViewEntry &)> InPredicate)
```

AST · строки 128–173

```
130 Объявляет — const TSharedPtr<const TableProviderType> Provider = FindProvider<const TableProviderType>();
131 Если (Provider.IsValid())
133   Если (const typename TableProviderType::FDeviceData* DeviceData = Provider->FindFilteredDeviceData())
135     Вызывает DataViewEntries.Reset()
138     Объявляет — const auto TransformEntry = [](const typename TableProviderType::FEntryPair& Pair) { return StaticCastSharedPtr<IDashboardDataTreeViewEntry>(Pair.Value); };
143     Объявляет — const auto FilterEntry = [this, &InPredicate](const typename TableProviderType::FEntryPair& Pair) { return InPredicate(*Pair.Value); };
148     Объявляет — const int32 DepthToDisplay = GetDisplayedTreeDepth();
149     Если (DepthToDisplay == 0)
151       Вызывает Algo::TransformIf(*DeviceData, DataViewEntries, FilterEntry, TransformEntry)
153     Иначе
155       Перебор — for (const typename TableProviderType::FEntryPair& Pair : *DeviceData)
157         Вызывает TransformDataRecursive(TransformEntry(Pair), InPredicate, DepthToDisplay)
162     Вызывает RequestSort()
164     Возвращает true
166   Иначе
168     Возвращает ResetTreeData()
172 Возвращает false
```

<a id="sym-102526"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::FilterEntries::__anondf7ee3560102

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 139 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::FilterEntries::__anondf7ee3560102(const typename TableProviderType::FEntryPair& Pair)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — []
140 Возвращает StaticCastSharedPtr<IDashboardDataTreeViewEntry>(Pair.Value)
```

<a id="sym-102527"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::FilterEntries::__anondf7ee3560202

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 144 · function

```
UE::Audio::Insights::FTraceTreeDashboardViewFactory::FilterEntries::__anondf7ee3560202(const typename TableProviderType::FEntryPair& Pair)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [this, &InPredicate]
145 Возвращает InPredicate(*Pair.Value)
```

<a id="sym-102528"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::UpdateDebugDraw

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 186 · prototype

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::UpdateDebugDraw(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0102.md#sym-101179)

<a id="sym-102529"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeHeaderRowWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 189 · prototype

```
UE_API TSharedRef<SHeaderRow> UE::Audio::Insights::FTraceTreeDashboardViewFactory::MakeHeaderRowWidget()
```

[Разбор связанной реализации](symbols-0102.md#sym-101164)

<a id="sym-102530"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetColumnSortMode

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 191 · prototype

```
UE_API EColumnSortMode::Type UE::Audio::Insights::FTraceTreeDashboardViewFactory::GetColumnSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101174)

<a id="sym-102531"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::RequestSort

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 192 · prototype

```
UE_API void UE::Audio::Insights::FTraceTreeDashboardViewFactory::RequestSort()
```

[Разбор связанной реализации](symbols-0102.md#sym-101175)

<a id="sym-102532"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnColumnSortModeChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 193 · prototype

```
UE_API void UE::Audio::Insights::FTraceTreeDashboardViewFactory::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0102.md#sym-101176)

<a id="sym-102533"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::HandleRecursiveExpansion

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 194 · prototype

```
UE_API void UE::Audio::Insights::FTraceTreeDashboardViewFactory::HandleRecursiveExpansion(TSharedPtr<IDashboardDataTreeViewEntry> Item,bool bIsItemExpanded)
```

[Разбор связанной реализации](symbols-0102.md#sym-101177)

<a id="sym-102534"></a>

## UE::Audio::Insights::FTraceTreeDashboardViewFactory::TransformDataRecursive

Plugins/AudioInsights/Source/AudioInsights/Public/Views/TreeDashboardViewFactory.h, строка 196 · prototype

```
void UE::Audio::Insights::FTraceTreeDashboardViewFactory::TransformDataRecursive(const TSharedPtr<IDashboardDataTreeViewEntry> & OriginalEntry,TFunctionRef<bool (IDashboardDataTreeViewEntry &)> FilterPredicate,const int32 DepthToDisplayFrom,const bool bParentPassedFilter=true)
```

[Разбор связанной реализации](symbols-0102.md#sym-101178)

<a id="sym-102535"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::FVirtualLoopDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 18 · prototype

```
UE_API UE::Audio::Insights::FVirtualLoopDashboardViewFactory::FVirtualLoopDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0102.md#sym-101182)

<a id="sym-102536"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::~FVirtualLoopDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 19 · prototype

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::~FVirtualLoopDashboardViewFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102537"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 21 · prototype

```
UE_API FName UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101183)

<a id="sym-102538"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 22 · prototype

```
UE_API FText UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101184)

<a id="sym-102539"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 23 · prototype

```
UE_API FSlateIcon UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101188)

<a id="sym-102540"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 24 · prototype

```
UE_API EDefaultDashboardTabStack UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101189)

<a id="sym-102541"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 26 · prototype

```
UE_API TSharedRef<SWidget> UE::Audio::Insights::FVirtualLoopDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> InOwnerTab,const FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-0102.md#sym-101185)

<a id="sym-102542"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 29 · prototype

```
UE::Audio::Insights::FVirtualLoopDashboardViewFactory::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnDebugDrawEntries,float,const TArray<TSharedPtr<IDashboardDataViewEntry>> &,::Audio::FDeviceId)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDebugDrawEntries,float,const TArray<TSharedPtr<IDashboardDataViewEntry>> &,::Audio::FDeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-102543"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnConstructContextMenu

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 32 · prototype

```
UE_API TSharedPtr<SWidget> UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-0102.md#sym-101209)

<a id="sym-102544"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnSelectionChanged

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 33 · prototype

```
UE_API void UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnSelectionChanged(TSharedPtr<IDashboardDataViewEntry> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0102.md#sym-101210)

<a id="sym-102545"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnDataRowKeyInput

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 34 · prototype

```
UE_API FReply UE::Audio::Insights::FVirtualLoopDashboardViewFactory::OnDataRowKeyInput(const FGeometry & Geometry,const FKeyEvent & KeyEvent) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101208)

<a id="sym-102546"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 38 · prototype

```
UE_API void UE::Audio::Insights::FVirtualLoopDashboardViewFactory::ProcessEntries(FTraceTableDashboardViewFactory::EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0102.md#sym-101186)

<a id="sym-102547"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 39 · prototype

```
UE_API const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & UE::Audio::Insights::FVirtualLoopDashboardViewFactory::GetColumns() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101190)

<a id="sym-102548"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 41 · prototype

```
UE_API void UE::Audio::Insights::FVirtualLoopDashboardViewFactory::SortTable()
```

[Разбор связанной реализации](symbols-0102.md#sym-101197)

<a id="sym-102549"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::IsDebugDrawEnabled

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 44 · prototype

```
UE_API bool UE::Audio::Insights::FVirtualLoopDashboardViewFactory::IsDebugDrawEnabled() const
```

[Разбор связанной реализации](symbols-0102.md#sym-101211)

<a id="sym-102550"></a>

## UE::Audio::Insights::FVirtualLoopDashboardViewFactory::DebugDraw

Plugins/AudioInsights/Source/AudioInsights/Public/Views/VirtualLoopDashboardViewFactory.h, строка 45 · prototype

```
UE_API void UE::Audio::Insights::FVirtualLoopDashboardViewFactory::DebugDraw(float InElapsed,const TArray<TSharedPtr<IDashboardDataViewEntry>> & InSelectedItems,::Audio::FDeviceId InAudioDeviceId) const
```

[Разбор связанной реализации](symbols-0102.md#sym-101212)

<a id="sym-102551"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRackPrivate::FAnalyzerRackStyleSet::Get

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 28 · function

```
FAnalyzerRackStyleSet & UE::Audio::Insights::FSubmixAudioAnalyzerRackPrivate::FAnalyzerRackStyleSet::Get()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static FAnalyzerRackStyleSet Instance;
31 Возвращает Instance
```

<a id="sym-102552"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRackPrivate::FAnalyzerRackStyleSet::FAnalyzerRackStyleSet

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 34 · function

```
UE::Audio::Insights::FSubmixAudioAnalyzerRackPrivate::FAnalyzerRackStyleSet::FAnalyzerRackStyleSet()
```

AST · строки 34–58

```
35 Инициализирует — : FSlateStyleSet("AudioInsightsAnalyzerRackStyleSet")
37 Вызывает SetParentStyleName(FAudioWidgetsStyle::Get().GetStyleSetName())
39 Объявляет — const FLinearColor AnalyzerForegroundColor(0.025719f, 0.208333f, 0.069907f, 1.0f);
43 Объявляет — FAudioMeterDefaultColorStyle MeterStyle;
44 Записывает в MeterStyle.MeterValueColor значение AnalyzerForegroundColor
45 Вызывает Set("AudioMeter.DefaultColorStyle", MeterStyle)
47 Вызывает Set("AudioOscilloscope.PanelStyle", FAudioOscilloscopePanelStyle() .SetWaveViewerStyle(FSampledSequenceViewerStyle() .SetSequenceColor(AnalyzerForegroundColor)))
51 Вызывает Set("AudioSpectrumPlot.Style", FAudioSpectrumPlotStyle() .SetCrosshairColor(FSlateColor(AnalyzerForegroundColor).UseSubduedForeground()) .SetSpectrumColor(AnalyzerForegroundColor))
55 Вызывает Set("AudioVectorscope.PanelStyle", FAudioVectorscopePanelStyle() .SetVectorViewerStyle(FSampledSequenceVectorViewerStyle() .SetLineColor(AnalyzerForegroundColor)))
```

<a id="sym-102553"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRackPrivate::FAnalyzerRackStyleSet::GetWidgetStyleInternal

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 61 · function

```
const FSlateWidgetStyle * UE::Audio::Insights::FSubmixAudioAnalyzerRackPrivate::FAnalyzerRackStyleSet::GetWidgetStyleInternal(const FName DesiredTypeName,const FName StyleName,const FSlateWidgetStyle * DefaultStyle,bool bWarnIfNotFound) const
```

AST · строки 61–71

```
63 Если (DesiredTypeName == FAudioMaterialMeterStyle::TypeName)
66   Вызывает ensure(!bWarnIfNotFound)
67   Возвращает nullptr
70 Возвращает FSlateStyleSet::GetWidgetStyleInternal(DesiredTypeName, StyleName, DefaultStyle, bWarnIfNotFound)
```

<a id="sym-102554"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRackPrivate::CreateAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 74 · function

```
TSharedRef<AudioWidgets::FAudioAnalyzerRack> UE::Audio::Insights::FSubmixAudioAnalyzerRackPrivate::CreateAudioAnalyzerRack()
```

AST · строки 74–88

```
76 Объявляет — using namespace AudioWidgets;
79 Объявляет — const FAudioAnalyzerRack::FRackConstructParams Params { .TabManagerLayoutName = TEXT("AudioInsights_FAudioAnalyzerRack_v0"), .StyleSet = &FAnalyzerRackStyleSet::Get(), .EditorSettingsClass = UAudioInsightsEditorSettings::StaticClass(), .ExcludedRackUnitTypes = { AudioWidgets::FAudioLoudnessMeter::RackUnitTypeInfo.TypeName, AudioWidgets::FAudioMeter::RackUnitTypeInfo.TypeName }, };
87 Возвращает MakeShared<FAudioAnalyzerRack>(Params)
```

<a id="sym-102555"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::FSubmixAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 91 · function

```
UE::Audio::Insights::FSubmixAudioAnalyzerRack::FSubmixAudioAnalyzerRack(TWeakObjectPtr<USoundSubmix> InSoundSubmix)
```

AST · строки 91–95

```
92 Инициализирует — : AudioAnalyzerRack(FSubmixAudioAnalyzerRackPrivate::CreateAudioAnalyzerRack())
94 Вызывает RebuildAudioAnalyzerRack(InSoundSubmix)
```

<a id="sym-102556"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::~FSubmixAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 97 · function

```
UE::Audio::Insights::FSubmixAudioAnalyzerRack::~FSubmixAudioAnalyzerRack()
```

Передаёт управление CleanupAudioAnalyzerRack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает CleanupAudioAnalyzerRack()
```

<a id="sym-102557"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::MakeWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 102 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FSubmixAudioAnalyzerRack::MakeWidget(TSharedRef<SDockTab> InOwnerTab,const FSpawnTabArgs & InSpawnTabArgs)
```

Возвращает результат AudioAnalyzerRack->CreateWidget с аргументами InOwnerTab, InSpawnTabArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает AudioAnalyzerRack->CreateWidget(InOwnerTab, InSpawnTabArgs)
```

<a id="sym-102558"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::RebuildAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 107 · function

```
void UE::Audio::Insights::FSubmixAudioAnalyzerRack::RebuildAudioAnalyzerRack(TWeakObjectPtr<USoundSubmix> InSoundSubmix)
```

AST · строки 107–169

```
109 Объявляет — using namespace ::Audio;
111 Если (SoundSubmix.IsValid())
113   Вызывает CleanupAudioAnalyzerRack()
116 Записывает в SoundSubmix значение InSoundSubmix
118 Объявляет — const FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
119 Если (!AudioDeviceManager)
121   Завершает вызов без значения
124 Объявляет — const FDeviceId AudioDeviceId = FAudioInsightsEditorModule::GetChecked().GetDeviceId();
126 Объявляет — const FMixerDevice* MixerDevice = static_cast<const FMixerDevice*>(AudioDeviceManager->GetAudioDeviceRaw(AudioDeviceId));
127 Если (!MixerDevice)
129   Завершает вызов без значения
132 Если (!SoundSubmix.IsValid())
134   Завершает вызов без значения
137 Объявляет — FMixerSubmixWeakPtr MixerSubmixWeakPtr = MixerDevice->GetSubmixInstance(SoundSubmix.Get());
138 Если (!MixerSubmixWeakPtr.IsValid())
140   Завершает вызов без значения
143 Вызывает AudioAnalyzerRack->Init(MixerDevice->GetNumDeviceChannels(), AudioDeviceId)
146 Вызывает AudioAnalyzerRack->StartProcessing()
149 Объявляет — const TObjectPtr<UAudioBus> AudioBus = AudioAnalyzerRack->GetAudioBus();
150 Если (!AudioBus)
152   Завершает вызов без значения
155 Объявляет — const FAudioBusKey AudioBusKey(AudioBus->GetUniqueID());
156 Объявляет — const int32 AudioBusNumChannels = AudioBus->GetNumChannels();
158 Вызывает FAudioThread::RunCommandOnAudioThread([MixerDevice, MixerSubmixWeakPtr, AudioBusKey, AudioBusNumChannels]() { TObjectPtr<UAudioBusSubsystem> AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>(); check(AudioBusSubsystem); if (FMixerSubmixPtr MixerSubmix = MixerSubmixWeakPtr.Pin(); MixerSubmix.IsValid()) { MixerSubmix->RegisterAudioBus(AudioBusKey, AudioBusSubsystem->AddPatchInputForAudioBus(AudioBusKey, MixerDevice->GetNumOutputFrames(), AudioBusNumChannels)); } })
```

<a id="sym-102559"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::RebuildAudioAnalyzerRack::__anond8ee0ae50102

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 159 · function

```
UE::Audio::Insights::FSubmixAudioAnalyzerRack::RebuildAudioAnalyzerRack::__anond8ee0ae50102()
```

Лямбда AST · строки 159–168

```
158 Захват лямбды — [MixerDevice, MixerSubmixWeakPtr, AudioBusKey, AudioBusNumChannels]
160 Объявляет — TObjectPtr<UAudioBusSubsystem> AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
161 Вызывает check(AudioBusSubsystem)
163 Если (FMixerSubmixPtr MixerSubmix = MixerSubmixWeakPtr.Pin(); MixerSubmix.IsValid())
166   Вызывает MixerSubmix->RegisterAudioBus(AudioBusKey, AudioBusSubsystem->AddPatchInputForAudioBus(AudioBusKey, MixerDevice->GetNumOutputFrames(), AudioBusNumChannels))
```

<a id="sym-102560"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::CleanupAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 171 · function

```
void UE::Audio::Insights::FSubmixAudioAnalyzerRack::CleanupAudioAnalyzerRack()
```

AST · строки 171–222

```
173 Объявляет — using namespace ::Audio;
175 Объявляет — const FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
176 Если (!AudioDeviceManager)
178   Завершает вызов без значения
181 Объявляет — const FDeviceId AudioDeviceId = FAudioInsightsEditorModule::GetChecked().GetDeviceId();
183 Объявляет — const FMixerDevice* MixerDevice = static_cast<const FMixerDevice*>(AudioDeviceManager->GetAudioDeviceRaw(AudioDeviceId));
184 Если (!MixerDevice)
186   Завершает вызов без значения
189 Если (!SoundSubmix.IsValid())
191   Завершает вызов без значения
194 Объявляет — FMixerSubmixWeakPtr MixerSubmixWeakPtr = MixerDevice->GetSubmixInstance(SoundSubmix.Get());
195 Если (!MixerSubmixWeakPtr.IsValid())
197   Завершает вызов без значения
201 Объявляет — const TObjectPtr<UAudioBus> AudioBus = AudioAnalyzerRack->GetAudioBus();
202 Если (!AudioBus)
204   Завершает вызов без значения
207 Объявляет — const FAudioBusKey AudioBusKey(AudioBus->GetUniqueID());
209 Вызывает FAudioThread::RunCommandOnAudioThread([MixerSubmixWeakPtr, AudioBusKey]() { if (FMixerSubmixPtr MixerSubmix = MixerSubmixWeakPtr.Pin(); MixerSubmix.IsValid()) { MixerSubmix->UnregisterAudioBus(AudioBusKey); } })
219 Вызывает AudioAnalyzerRack->StopProcessing()
221 Вызывает SoundSubmix.Reset()
```

<a id="sym-102561"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::CleanupAudioAnalyzerRack::__anond8ee0ae50202

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.cpp, строка 210 · function

```
UE::Audio::Insights::FSubmixAudioAnalyzerRack::CleanupAudioAnalyzerRack::__anond8ee0ae50202()
```

Лямбда AST · строки 210–216

```
209 Захват лямбды — [MixerSubmixWeakPtr, AudioBusKey]
211 Если (FMixerSubmixPtr MixerSubmix = MixerSubmixWeakPtr.Pin(); MixerSubmix.IsValid())
214   Вызывает MixerSubmix->UnregisterAudioBus(AudioBusKey)
```

<a id="sym-102562"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::FSubmixAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.h, строка 19 · prototype

```
UE::Audio::Insights::FSubmixAudioAnalyzerRack::FSubmixAudioAnalyzerRack(TWeakObjectPtr<USoundSubmix> InSoundSubmix)
```

[Разбор связанной реализации](symbols-0103.md#sym-102555)

<a id="sym-102563"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::~FSubmixAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.h, строка 20 · prototype

```
UE::Audio::Insights::FSubmixAudioAnalyzerRack::~FSubmixAudioAnalyzerRack()
```

[Разбор связанной реализации](symbols-0103.md#sym-102556)

<a id="sym-102564"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::MakeWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.h, строка 22 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FSubmixAudioAnalyzerRack::MakeWidget(TSharedRef<SDockTab> InOwnerTab,const FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-0103.md#sym-102557)

<a id="sym-102565"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::RebuildAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.h, строка 24 · prototype

```
void UE::Audio::Insights::FSubmixAudioAnalyzerRack::RebuildAudioAnalyzerRack(TWeakObjectPtr<USoundSubmix> InSoundSubmix)
```

[Разбор связанной реализации](symbols-0103.md#sym-102558)

<a id="sym-102566"></a>

## UE::Audio::Insights::FSubmixAudioAnalyzerRack::CleanupAudioAnalyzerRack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Analyzers/SubmixAudioAnalyzerRack.h, строка 27 · prototype

```
void UE::Audio::Insights::FSubmixAudioAnalyzerRack::CleanupAudioAnalyzerRack()
```

[Разбор связанной реализации](symbols-0103.md#sym-102560)

<a id="sym-102567"></a>

## UE::Audio::Insights::EditorDashboardFactoryPrivate::ShowNotification

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 94 · function

```
void UE::Audio::Insights::EditorDashboardFactoryPrivate::ShowNotification(const FText & InText,const FText & InSubText)
```

AST · строки 94–103

```
96 Объявляет — FNotificationInfo Info(InText);
97 Записывает в Info.SubText значение InSubText
98 Записывает в Info.bFireAndForget значение true
99 Записывает в Info.FadeOutDuration значение 1.0f
100 Записывает в Info.ExpireDuration значение 4.0f
102 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-102568"></a>

## UE::Audio::Insights::EditorDashboardFactoryPrivate::ShowErrorNotification

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 105 · function

```
void UE::Audio::Insights::EditorDashboardFactoryPrivate::ShowErrorNotification(const FText & InText,const FText & InSubText)
```

AST · строки 105–120

```
107 Объявляет — FNotificationInfo Info(InText);
108 Записывает в Info.SubText значение InSubText
109 Записывает в Info.bFireAndForget значение false
110 Записывает в Info.bUseSuccessFailIcons значение true
111 Записывает в Info.FadeOutDuration значение 2.0f
112 Записывает в Info.ExpireDuration значение 6.0f
114 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
115 Если (NotificationItem.IsValid())
117   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
118   Вызывает NotificationItem->ExpireAndFadeout()
```

<a id="sym-102569"></a>

## UE::Audio::Insights::EditorDashboardFactoryPrivate::ShowRecordingNotification

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 122 · function

```
void UE::Audio::Insights::EditorDashboardFactoryPrivate::ShowRecordingNotification()
```

AST · строки 122–131

```
124 Объявляет — FString TraceDestinationStr = FTraceAuxiliary::GetTraceDestinationString();
125 Если (TraceDestinationStr.IsEmpty())
127   Записывает в TraceDestinationStr значение TEXT("External Target")
130 Вызывает ShowNotification(RecordingNotificationText, FText::Format(FText::FromString(TEXT("{0}{1}")), RecordingNotificationSubText, FText::FromString(TraceDestinationStr)))
```

<a id="sym-102570"></a>

## UE::Audio::Insights::EditorDashboardFactoryPrivate::GetDebugNameFromDeviceId

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 133 · function

```
FText UE::Audio::Insights::EditorDashboardFactoryPrivate::GetDebugNameFromDeviceId(::Audio::FDeviceId InDeviceId)
```

AST · строки 133–155

```
135 Объявляет — FString WorldName;
136 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
138   Объявляет — TArray<UWorld*> DeviceWorlds = DeviceManager->GetWorldsUsingAudioDevice(InDeviceId);
139   Перебор — for (const UWorld* World : DeviceWorlds)
141     Если (!WorldName.IsEmpty())
143       Обновляет WorldName операцией += с TEXT(", ")
145     Обновляет WorldName операцией += с World->GetDebugDisplayName()
149 Если (WorldName.IsEmpty())
151   Возвращает PreviewDeviceText
154 Возвращает FText::FromString(WorldName)
```

<a id="sym-102571"></a>

## UE::Audio::Insights::EditorDashboardFactoryPrivate::SAudioInsightsTabContents::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 161 · function

```
UE::Audio::Insights::EditorDashboardFactoryPrivate::SAudioInsightsTabContents::SLATE_BEGIN_ARGS(SAudioInsightsTabContents)
```

AST · строки 161–162

```
162 Пустое тело функции.
```

<a id="sym-102572"></a>

## UE::Audio::Insights::EditorDashboardFactoryPrivate::SAudioInsightsTabContents::SLATE_EVENT

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 164 · function

```
UE::Audio::Insights::EditorDashboardFactoryPrivate::SAudioInsightsTabContents::SLATE_EVENT(FOnKeyDown,OnKeyDown)
```

Границы Ctags · строки 164–173

```
170 Записывает в OnKeyDownHandler значение InArgs._OnKeyDown
172 Вызывает SVerticalBox::Construct(SVerticalBox::FArguments())
```

<a id="sym-102573"></a>

## UE::Audio::Insights::EditorDashboardFactoryPrivate::SAudioInsightsTabContents::OnKeyDown

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 175 · function

```
FReply UE::Audio::Insights::EditorDashboardFactoryPrivate::SAudioInsightsTabContents::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 175–183

```
177 Если (OnKeyDownHandler.IsBound())
179   Возвращает OnKeyDownHandler.Execute(MyGeometry, InKeyEvent)
182 Возвращает SVerticalBox::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-102574"></a>

## UE::Audio::Insights::EditorDashboardFactoryPrivate::SAudioInsightsTabContents::SupportsKeyboardFocus

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 185 · function

```
bool UE::Audio::Insights::EditorDashboardFactoryPrivate::SAudioInsightsTabContents::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–185

```
185 Возвращает true
```

<a id="sym-102575"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnWorldRegisteredToAudioDevice

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 192 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::OnWorldRegisteredToAudioDevice(const UWorld * InWorld,::Audio::FDeviceId InDeviceId)
```

AST · строки 192–200

```
194 Если (InDeviceId != INDEX_NONE)
196   Вызывает SetActiveDeviceId(InDeviceId)
199 Вызывает RefreshDeviceSelector()
```

<a id="sym-102576"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnWorldUnregisteredFromAudioDevice

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 202 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::OnWorldUnregisteredFromAudioDevice(const UWorld * InWorld,::Audio::FDeviceId InDeviceId)
```

Передаёт управление RefreshDeviceSelector без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает RefreshDeviceSelector()
```

<a id="sym-102577"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnTraceStarted

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 207 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::OnTraceStarted(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

AST · строки 207–217

```
209 Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
212 Если (!TraceModule.IsAudioInsightsTrace())
214   Вызывает TraceModule.StartTraceAnalysis(ShouldOnlyTraceAudioChannels(), ETraceMode::Recording)
215   Записывает в BookmarkIndex значение 0
```

<a id="sym-102578"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnPIEStarted

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 219 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::OnPIEStarted(bool bSimulating)
```

AST · строки 219–224

```
221 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
222   Вызывает ::Audio::Trace::EventLog::SendEvent(ActiveDeviceId, ::Audio::Trace::EventLog::ID::PIEStarted)
```

<a id="sym-102579"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnPIEStopped

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 226 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::OnPIEStopped(bool bSimulating)
```

AST · строки 226–231

```
228 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
229   Вызывает ::Audio::Trace::EventLog::SendEvent(ActiveDeviceId, ::Audio::Trace::EventLog::ID::PIEStopped)
```

<a id="sym-102580"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnOnlyTraceAudioChannelsPropertyChanged

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 233 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::OnOnlyTraceAudioChannelsPropertyChanged(const bool bInOnlyTraceAudioChannels)
```

AST · строки 233–237

```
235 Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
236 Вызывает TraceModule.OnOnlyTraceAudioChannelsStateChanged(bInOnlyTraceAudioChannels)
```

<a id="sym-102581"></a>

## UE::Audio::Insights::FEditorDashboardFactory::CreateTraceBookmark

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 239 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::CreateTraceBookmark()
```

AST · строки 239–274

```
241 Объявляет — using namespace EditorDashboardFactoryPrivate;
243 Если (IAudioInsightsModule::IsLiveSession())
245   Объявляет — const FString BookmarkLabel = FString::Printf(TEXT("%s %d"), *BookmarkLabelText.ToString(), BookmarkIndex);
247   Вызывает TRACE_BOOKMARK(TEXT("%s"), *BookmarkLabel)
249   Объявляет — FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
251   Объявляет — const double CurrentTimestamp = CacheManager.GetCacheEndTimeStamp();
252   Вызывает CacheManager.AddMessageToCache(MakeShared<FBookmarkTraceMessage>(CurrentTimestamp, BookmarkLabel))
254   Операция — BookmarkIndex++
257   Объявляет — FNotificationInfo Info(SaveBookmarkNotificationText);
259   Объявляет — const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
261   Объявляет — const FText SubText = (TraceModule.GetTraceMode() == ETraceMode::Recording) ? SaveBookmarkNotificationLiveTraceSubText : SaveBookmarkNotificationDirectTraceSubText;
265   Объявляет — static const FTextFormat SubTextFormat = FTextFormat::FromString(TEXT("{0} {1} {2}"));
266   Записывает в Info.SubText значение FText::Format(SubTextFormat, BookmarkLabelText, BookmarkIndex, SubText)
268   Записывает в Info.bFireAndForget значение true
269   Записывает в Info.FadeOutDuration значение 1.0f
270   Записывает в Info.ExpireDuration значение 4.0f
272   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-102582"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnDeviceCreated

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 276 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::OnDeviceCreated(::Audio::FDeviceId InDeviceId)
```

Передаёт управление OnActiveAudioDeviceChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает OnActiveAudioDeviceChanged.Broadcast()
```

<a id="sym-102583"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnDeviceDestroyed

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 281 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::OnDeviceDestroyed(::Audio::FDeviceId InDeviceId)
```

AST · строки 281–302

```
283 Если (ActiveDeviceId == InDeviceId)
285   Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
287     Записывает в ActiveDeviceId значение DeviceManager->GetMainAudioDeviceID()
291 Вызывает AudioDeviceIds.RemoveAll([InDeviceId](const TSharedPtr<::Audio::FDeviceId>& DeviceIdPtr) { return *DeviceIdPtr.Get() == InDeviceId; })
296 Если (AudioDeviceComboBox.IsValid())
298   Вызывает AudioDeviceComboBox->RefreshOptions()
301 Вызывает OnActiveAudioDeviceChanged.Broadcast()
```

<a id="sym-102584"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnDeviceDestroyed::__anon19695f2e0102

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 292 · function

```
UE::Audio::Insights::FEditorDashboardFactory::OnDeviceDestroyed::__anon19695f2e0102(const TSharedPtr<::Audio::FDeviceId>& DeviceIdPtr)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [InDeviceId]
293 Возвращает *DeviceIdPtr.Get() == InDeviceId
```

<a id="sym-102585"></a>

## UE::Audio::Insights::FEditorDashboardFactory::RefreshDeviceSelector

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 304 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::RefreshDeviceSelector()
```

AST · строки 304–327

```
306 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
308   Если (!DeviceManager->IsValidAudioDevice(ActiveDeviceId))
310     Записывает в ActiveDeviceId значение DeviceManager->GetMainAudioDeviceID()
314 Вызывает AudioDeviceIds.Empty()
315 Если (const FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
317   Вызывает DeviceManager->IterateOverAllDevices([this, &DeviceManager](::Audio::FDeviceId DeviceId, const FAudioDevice* AudioDevice) { AudioDeviceIds.Add(MakeShared<::Audio::FDeviceId>(DeviceId)); })
323 Если (AudioDeviceComboBox.IsValid())
325   Вызывает AudioDeviceComboBox->RefreshOptions()
```

<a id="sym-102586"></a>

## UE::Audio::Insights::FEditorDashboardFactory::RefreshDeviceSelector::__anon19695f2e0202

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 318 · function

```
UE::Audio::Insights::FEditorDashboardFactory::RefreshDeviceSelector::__anon19695f2e0202(::Audio::FDeviceId DeviceId, const FAudioDevice* AudioDevice)
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [this, &DeviceManager]
319 Вызывает AudioDeviceIds.Add(MakeShared<::Audio::FDeviceId>(DeviceId))
```

<a id="sym-102587"></a>

## UE::Audio::Insights::FEditorDashboardFactory::ResetDelegates

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 329 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::ResetDelegates()
```

AST · строки 329–384

```
331 Если (OnWorldRegisteredToAudioDeviceHandle.IsValid())
333   Вызывает FAudioDeviceWorldDelegates::OnWorldRegisteredToAudioDevice.Remove(OnWorldRegisteredToAudioDeviceHandle)
334   Вызывает OnWorldRegisteredToAudioDeviceHandle.Reset()
337 Если (OnWorldUnregisteredFromAudioDeviceHandle.IsValid())
339   Вызывает FAudioDeviceWorldDelegates::OnWorldUnregisteredWithAudioDevice.Remove(OnWorldUnregisteredFromAudioDeviceHandle)
340   Вызывает OnWorldUnregisteredFromAudioDeviceHandle.Reset()
343 Если (OnDeviceCreatedHandle.IsValid())
345   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Remove(OnDeviceCreatedHandle)
346   Вызывает OnDeviceCreatedHandle.Reset()
349 Если (OnDeviceDestroyedHandle.IsValid())
351   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(OnDeviceDestroyedHandle)
352   Вызывает OnDeviceDestroyedHandle.Reset()
355 Если (OnTraceStartedHandle.IsValid())
357   Вызывает FTraceAuxiliary::OnTraceStarted.Remove(OnTraceStartedHandle)
358   Вызывает OnTraceStartedHandle.Reset()
361 Если (OnPIEStartedHandle.IsValid())
363   Вызывает FEditorDelegates::PostPIEStarted.Remove(OnPIEStartedHandle)
364   Вызывает OnPIEStartedHandle.Reset()
367 Если (OnPIEStoppedHandle.IsValid())
369   Вызывает FEditorDelegates::EndPIE.Remove(OnPIEStoppedHandle)
370   Вызывает OnPIEStoppedHandle.Reset()
373 Если (OnOnlyTraceAudioChannelsPropertyChangedHandle.IsValid())
375   Объявляет — TObjectPtr<UAudioInsightsEditorSettings> AudioInsightsEditorSettings = GetMutableDefault<UAudioInsightsEditorSettings>();
377   Если (AudioInsightsEditorSettings)
379     Вызывает AudioInsightsEditorSettings->OnOnlyTraceAudioChannelsPropertyChanged.Remove(OnOnlyTraceAudioChannelsPropertyChangedHandle)
380     Вызывает OnOnlyTraceAudioChannelsPropertyChangedHandle.Reset()
```

<a id="sym-102588"></a>

## UE::Audio::Insights::FEditorDashboardFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 386 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::BindCommands()
```

AST · строки 386–392

```
388 Записывает в CommandList значение MakeShared<FUICommandList>()
390 Объявляет — const FDashboardAssetCommands& Commands = FDashboardAssetCommands::Get();
391 Вызывает CommandList->MapAction(Commands.GetTraceBookmarkCommand(), FExecuteAction::CreateRaw(this, &FEditorDashboardFactory::CreateTraceBookmark))
```

<a id="sym-102589"></a>

## UE::Audio::Insights::FEditorDashboardFactory::GetDeviceId

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 394 · function

```
::Audio::FDeviceId UE::Audio::Insights::FEditorDashboardFactory::GetDeviceId() const
```

AST · строки 394–397

```
396 Возвращает ActiveDeviceId
```

<a id="sym-102590"></a>

## UE::Audio::Insights::FEditorDashboardFactory::FEditorDashboardFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 399 · function

```
UE::Audio::Insights::FEditorDashboardFactory::FEditorDashboardFactory()
```

AST · строки 399–404

```
401 Вызывает FDashboardAssetCommands::Register()
403 Вызывает BindCommands()
```

<a id="sym-102591"></a>

## UE::Audio::Insights::FEditorDashboardFactory::~FEditorDashboardFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 406 · function

```
UE::Audio::Insights::FEditorDashboardFactory::~FEditorDashboardFactory()
```

Передаёт управление FDashboardAssetCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 406–409

```
408 Вызывает FDashboardAssetCommands::Unregister()
```

<a id="sym-102592"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 411 · function

```
TSharedRef<SDockTab> UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget(const FSpawnTabArgs & Args)
```

AST · строки 411–517

```
413 Объявляет — using namespace EditorDashboardFactoryPrivate;
415 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(ToolNameText) .Clipping(EWidgetClipping::ClipToBounds) .TabRole(ETabRole::NomadTab);
420 Записывает в DashboardTabManager значение FGlobalTabmanager::Get()->NewTabManager(DockTab)
422 Вызывает DashboardTabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateStatic([](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } }))
430 Записывает в ToolbarWidgets значение MakeShared<FToolbarWidgets>()
432 Вызывает InitDelegates()
434 Вызывает RegisterTabSpawners()
435 Вызывает RefreshDeviceSelector()
437 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
439   Вызывает SetActiveDeviceId(DeviceManager->GetActiveAudioDevice()->DeviceID)
442 Если (!bIsLayoutReseting)
444   Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
447   Если (FTraceAuxiliary::IsConnected() && !TraceModule.IsAudioInsightsTrace())
449     Вызывает TraceModule.StartTraceAnalysis(ShouldOnlyTraceAudioChannels(), ETraceMode::Recording)
451   Иначе
453     Вызывает TraceModule.StartTraceAnalysis(ShouldOnlyTraceAudioChannels(), ETraceMode::Monitoring)
457 Объявляет — const TSharedRef<FTabManager::FLayout> TabLayout = LoadLayoutFromConfig();
459 Объявляет — TSharedRef<SVerticalBox> TabContent = SNew(SAudioInsightsTabContents) .OnKeyDown_Lambda([this](const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent) { return (CommandList && CommandList->ProcessCommandBindings(InKeyEvent)) ? FReply::Handled() : FReply::Unhandled(); });
465 Операция — TabContent->AddSlot().AutoHeight()[ MakeMenuBarWidget() ]
466 Операция — TabContent->AddSlot().AutoHeight()[ MakeMainToolbarWidget() ]
467 Операция — TabContent->AddSlot().AutoHeight()[ SNew(SBox).HeightOverride(4.0f) ]
468 Операция — TabContent->AddSlot()[ DashboardTabManager->RestoreFrom(TabLayout, Args.GetOwnerWindow()).ToSharedRef() ]
470 Вызывает DockTab->SetContent( SNew(SOverlay) + SOverlay::Slot() [ TabContent ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ MakeEnableTracesOverlay() ] )
486 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this](TSharedRef<SDockTab> TabClosed) { // Stop trace when closing Audio Insights (only if we have started it, we don't want to stop external traces) IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); if (TraceModule.IsTraceAnalysisActive() && TraceModule.IsAudioInsightsTrace() && !bIsLayoutReseting) { TraceModule.StopTraceAnalysis(); } ResetDelegates(); ToolbarWidgets.Reset(); UnregisterTabSpawners(); SaveLayoutToConfig(); for (const auto& KVP : DashboardViewFactories) { if (TSharedPtr<SDockTab> DashboardTab = DashboardTabManager->FindExistingLiveTab(KVP.Key)) { // Explicitly close each dashboard tab. This will give a chance for it to close any undocked sub-managed tabs of its own: DashboardTab->RequestCloseTab(); } } DashboardTabManager->CloseAllAreas(); DashboardTabManager.Reset(); DashboardWorkspace.Reset(); }))
516 Возвращает DockTab
```

<a id="sym-102593"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget::__anon19695f2e0302

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 423 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget::__anon19695f2e0302(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 423–428

```
422 Захват лямбды — []
424 Если (InLayout->GetPrimaryArea().Pin().IsValid())
426   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-102594"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget::__anon19695f2e0402

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 461 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget::__anon19695f2e0402(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [this]
462 Возвращает (CommandList && CommandList->ProcessCommandBindings(InKeyEvent)) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-102595"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget::__anon19695f2e0502

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 487 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget::__anon19695f2e0502(TSharedRef<SDockTab> TabClosed)
```

Лямбда AST · строки 487–514

```
486 Захват лямбды — [this]
489 Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
491 Если (TraceModule.IsTraceAnalysisActive() && TraceModule.IsAudioInsightsTrace() && !bIsLayoutReseting)
493   Вызывает TraceModule.StopTraceAnalysis()
496 Вызывает ResetDelegates()
497 Вызывает ToolbarWidgets.Reset()
498 Вызывает UnregisterTabSpawners()
499 Вызывает SaveLayoutToConfig()
501 Перебор — for (const auto& KVP : DashboardViewFactories)
503   Если (TSharedPtr<SDockTab> DashboardTab = DashboardTabManager->FindExistingLiveTab(KVP.Key))
506     Вызывает DashboardTab->RequestCloseTab()
510 Вызывает DashboardTabManager->CloseAllAreas()
512 Вызывает DashboardTabManager.Reset()
513 Вызывает DashboardWorkspace.Reset()
```

<a id="sym-102596"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 519 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget()
```

AST · строки 519–661

```
521 Объявляет — using namespace EditorDashboardFactoryPrivate;
523 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
525 Вызывает MenuBarBuilder.AddPullDownMenu( MainMenuFileText, FText::GetEmpty(), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { MenuBuilder.AddMenuEntry( FileCloseText, FileCloseTooltipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (DashboardTabManager.IsValid()) { if (TSharedPtr<SDockTab> OwnerTab = DashboardTabManager->GetOwnerTab()) { OwnerTab->RequestCloseTab(); } } })) ); }), "File" )
549 Вызывает MenuBarBuilder.AddPullDownMenu( MainMenuViewText, FText::GetEmpty(), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { for (const auto& KVP : DashboardViewFactories) { const FName& FactoryName = KVP.Key; const TSharedPtr<IDashboardViewFactory>& Factory = KVP.Value; MenuBuilder.AddMenuEntry( Factory->GetDisplayName(), FText::GetEmpty(), Factory->GetIcon(), FUIAction(FExecuteAction::CreateLambda([this, FactoryName]() { if (DashboardTabManager.IsValid()) { const TSharedPtr<SDockTab> ViewportTab = DashboardTabManager->FindExistingLiveTab(FactoryName); if (!ViewportTab.IsValid()) { const TSharedPtr<SDockTab> InvokedTab = DashboardTabManager->TryInvokeTab(FactoryName); if (InvokedTab.IsValid() && DashboardViewFactories[FactoryName].IsValid()) { const EDefaultDashboardTabStack DefaultTabStack = DashboardViewFactories[FactoryName]->GetDefaultTabStack(); if (DefaultTabStack == EDefaultDashboardTabStack::AudioAnalyzerRack || DefaultTabStack == EDefaultDashboardTabStack::OutputMetering) { InvokedTab->SetParentDockTabStackTabWellHidden(true); } } } else { ViewportTab->RequestCloseTab(); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([&DashboardTabManager = DashboardTabManager, FactoryName]() { return DashboardTabManager.IsValid() ? DashboardTabManager->FindExistingLiveTab(FactoryName).IsValid() : false; })), NAME_None, EUserInterfaceActionType::Check ); if (const EDefaultDashboardTabStack DefaultTabStack = DashboardViewFactories[FactoryName]->GetDefaultTabStack(); DefaultTabStack == EDefaultDashboardTabStack::Log || DefaultTabStack == EDefaultDashboardTabStack::AudioMeters || DefaultTabStack == EDefaultDashboardTabStack::Plots) { MenuBuilder.AddMenuSeparator(); } } MenuBuilder.AddMenuSeparator(); MenuBuilder.AddMenuEntry( ViewResetLayoutText, FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (DashboardTabManager) { for (const auto& KVP : DashboardViewFactories) { // Try and get the dashboard tab: TSharedPtr<SDockTab> DashboardTab = DashboardTabManager->FindExistingLiveTab(KVP.Key); if (!DashboardTab.IsValid()) { DashboardTab = DashboardTabManager->TryInvokeTab(KVP.Key); } if (DashboardTab.IsValid()) { if (TSharedPtr<FTabManager> SubTabManager = FGlobalTabmanager::Get()->GetTabManagerForMajorTab(DashboardTab)) { // There is a sub tab manager for this dashbaord tab; clear its persisted areas: SubTabManager->CloseAllAreas(); SubTabManager->SavePersistentLayout(); } } } if (TSharedPtr<SDockTab> OwnerTab = DashboardTabManager->GetOwnerTab()) { // Wipe all the persisted areas and close tab DashboardTabManager->CloseAllAreas(); bIsLayoutReseting = true; OwnerTab->RequestCloseTab(); // Can't invoke the tab immediately (it won't show up), needs to be done a bit later AsyncTask(ENamedThreads::GameThread, [AudioInsightsTabId = OwnerTab->GetLayoutIdentifier(), &bIsLayoutReseting = this->bIsLayoutReseting]() { FGlobalTabmanager::Get()->TryInvokeTab(AudioInsightsTabId); bIsLayoutReseting = false; }); } } }), FCanExecuteAction())); }), "View" )
660 Возвращает MenuBarBuilder.MakeWidget()
```

<a id="sym-102597"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0602

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 529 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0602(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 529–545

```
528 Захват лямбды — [this]
530 Вызывает MenuBuilder.AddMenuEntry( FileCloseText, FileCloseTooltipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (DashboardTabManager.IsValid()) { if (TSharedPtr<SDockTab> OwnerTab = DashboardTabManager->GetOwnerTab()) { OwnerTab->RequestCloseTab(); } } })) )
```

<a id="sym-102598"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0602::__anon19695f2e0702

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 535 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0602::__anon19695f2e0702()
```

Лямбда AST · строки 535–543

```
534 Захват лямбды — [this]
536 Если (DashboardTabManager.IsValid())
538   Если (TSharedPtr<SDockTab> OwnerTab = DashboardTabManager->GetOwnerTab())
540     Вызывает OwnerTab->RequestCloseTab()
```

<a id="sym-102599"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 553 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 553–656

```
552 Захват лямбды — [this]
554 Перебор — for (const auto& KVP : DashboardViewFactories)
556   Объявляет — const FName& FactoryName = KVP.Key;
557   Объявляет — const TSharedPtr<IDashboardViewFactory>& Factory = KVP.Value;
559   Вызывает MenuBuilder.AddMenuEntry( Factory->GetDisplayName(), FText::GetEmpty(), Factory->GetIcon(), FUIAction(FExecuteAction::CreateLambda([this, FactoryName]() { if (DashboardTabManager.IsValid()) { const TSharedPtr<SDockTab> ViewportTab = DashboardTabManager->FindExistingLiveTab(FactoryName); if (!ViewportTab.IsValid()) { const TSharedPtr<SDockTab> InvokedTab = DashboardTabManager->TryInvokeTab(FactoryName); if (InvokedTab.IsValid() && DashboardViewFactories[FactoryName].IsValid()) { const EDefaultDashboardTabStack DefaultTabStack = DashboardViewFactories[FactoryName]->GetDefaultTabStack(); if (DefaultTabStack == EDefaultDashboardTabStack::AudioAnalyzerRack || DefaultTabStack == EDefaultDashboardTabStack::OutputMetering) { InvokedTab->SetParentDockTabStackTabWellHidden(true); } } } else { ViewportTab->RequestCloseTab(); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([&DashboardTabManager = DashboardTabManager, FactoryName]() { return DashboardTabManager.IsValid() ? DashboardTabManager->FindExistingLiveTab(FactoryName).IsValid() : false; })), NAME_None, EUserInterfaceActionType::Check )
598   Если (const EDefaultDashboardTabStack DefaultTabStack = DashboardViewFactories[FactoryName]->GetDefaultTabStack(); DefaultTabStack == EDefaultDashboardTabStack::Log || DefaultTabStack == EDefaultDashboardTabStack::AudioMeters || DefaultTabStack == EDefaultDashboardTabStack::Plots)
603     Вызывает MenuBuilder.AddMenuSeparator()
607 Вызывает MenuBuilder.AddMenuSeparator()
609 Вызывает MenuBuilder.AddMenuEntry( ViewResetLayoutText, FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (DashboardTabManager) { for (const auto& KVP : DashboardViewFactories) { // Try and get the dashboard tab: TSharedPtr<SDockTab> DashboardTab = DashboardTabManager->FindExistingLiveTab(KVP.Key); if (!DashboardTab.IsValid()) { DashboardTab = DashboardTabManager->TryInvokeTab(KVP.Key); } if (DashboardTab.IsValid()) { if (TSharedPtr<FTabManager> SubTabManager = FGlobalTabmanager::Get()->GetTabManagerForMajorTab(DashboardTab)) { // There is a sub tab manager for this dashbaord tab; clear its persisted areas: SubTabManager->CloseAllAreas(); SubTabManager->SavePersistentLayout(); } } } if (TSharedPtr<SDockTab> OwnerTab = DashboardTabManager->GetOwnerTab()) { // Wipe all the persisted areas and close tab DashboardTabManager->CloseAllAreas(); bIsLayoutReseting = true; OwnerTab->RequestCloseTab(); // Can't invoke the tab immediately (it won't show up), needs to be done a bit later AsyncTask(ENamedThreads::GameThread, [AudioInsightsTabId = OwnerTab->GetLayoutIdentifier(), &bIsLayoutReseting = this->bIsLayoutReseting]() { FGlobalTabmanager::Get()->TryInvokeTab(AudioInsightsTabId); bIsLayoutReseting = false; }); } } }), FCanExecuteAction()))
```

<a id="sym-102600"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802::__anon19695f2e0902

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 564 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802::__anon19695f2e0902()
```

Лямбда AST · строки 564–588

```
563 Захват лямбды — [this, FactoryName]
565 Если (DashboardTabManager.IsValid())
567   Объявляет — const TSharedPtr<SDockTab> ViewportTab = DashboardTabManager->FindExistingLiveTab(FactoryName);
569   Если (!ViewportTab.IsValid())
571     Объявляет — const TSharedPtr<SDockTab> InvokedTab = DashboardTabManager->TryInvokeTab(FactoryName);
573     Если (InvokedTab.IsValid() && DashboardViewFactories[FactoryName].IsValid())
575       Объявляет — const EDefaultDashboardTabStack DefaultTabStack = DashboardViewFactories[FactoryName]->GetDefaultTabStack();
577       Если (DefaultTabStack == EDefaultDashboardTabStack::AudioAnalyzerRack || DefaultTabStack == EDefaultDashboardTabStack::OutputMetering)
579         Вызывает InvokedTab->SetParentDockTabStackTabWellHidden(true)
583   Иначе
585     Вызывает ViewportTab->RequestCloseTab()
```

<a id="sym-102601"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802::__anon19695f2e0a02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 591 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802::__anon19695f2e0a02()
```

Лямбда AST · строки 591–593

```
590 Захват лямбды — [&DashboardTabManager = DashboardTabManager, FactoryName]
592 Возвращает DashboardTabManager.IsValid() ? DashboardTabManager->FindExistingLiveTab(FactoryName).IsValid() : false
```

<a id="sym-102602"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802::__anon19695f2e0b02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 614 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802::__anon19695f2e0b02()
```

Лямбда AST · строки 614–654

```
613 Захват лямбды — [this]
615 Если (DashboardTabManager)
617   Перебор — for (const auto& KVP : DashboardViewFactories)
620     Объявляет — TSharedPtr<SDockTab> DashboardTab = DashboardTabManager->FindExistingLiveTab(KVP.Key);
621     Если (!DashboardTab.IsValid())
623       Записывает в DashboardTab значение DashboardTabManager->TryInvokeTab(KVP.Key)
626     Если (DashboardTab.IsValid())
628       Если (TSharedPtr<FTabManager> SubTabManager = FGlobalTabmanager::Get()->GetTabManagerForMajorTab(DashboardTab))
631         Вызывает SubTabManager->CloseAllAreas()
632         Вызывает SubTabManager->SavePersistentLayout()
637   Если (TSharedPtr<SDockTab> OwnerTab = DashboardTabManager->GetOwnerTab())
640     Вызывает DashboardTabManager->CloseAllAreas()
642     Записывает в bIsLayoutReseting значение true
644     Вызывает OwnerTab->RequestCloseTab()
647     Вызывает AsyncTask(ENamedThreads::GameThread, [AudioInsightsTabId = OwnerTab->GetLayoutIdentifier(), &bIsLayoutReseting = this->bIsLayoutReseting]() { FGlobalTabmanager::Get()->TryInvokeTab(AudioInsightsTabId); bIsLayoutReseting = false; })
```

<a id="sym-102603"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802::__anon19695f2e0b02::__anon19695f2e0c02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 648 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget::__anon19695f2e0802::__anon19695f2e0b02::__anon19695f2e0c02()
```

Лямбда AST · строки 648–651

```
647 Захват лямбды — [AudioInsightsTabId = OwnerTab->GetLayoutIdentifier(), &bIsLayoutReseting = this->bIsLayoutReseting]
649 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(AudioInsightsTabId)
650 Записывает в bIsLayoutReseting значение false
```

<a id="sym-102604"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 663 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget()
```

AST · строки 663–1072

```
665 Объявляет — using namespace EditorDashboardFactoryPrivate;
667 Объявляет — static FSlateBrush BackgroundColorBrush;
668 Записывает в BackgroundColorBrush.TintColor значение FSlateColor(FLinearColor(0.018f, 0.018f, 0.018f, 1.0f))
669 Записывает в BackgroundColorBrush.DrawAs значение ESlateBrushDrawType::Box
671 Возвращает SNew(SBorder) .BorderImage(&BackgroundColorBrush) [ SNew(SVerticalBox) // Top row: Trace controls, world filter, settings + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Monitoring button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(3.0f, 0.0f, 5.0f, 0.0f) [ MakeTraceModeButton(ETraceMode::Monitoring) ] // Separator + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .HeightOverride(38.0f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(2.0f) ] ] // Recording button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f, 0.0f, 5.0f, 0.0f) [ MakeTraceModeButton(ETraceMode::Recording) ] // Separator + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .HeightOverride(38.0f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(2.0f) ] ] // Save cache snapshot button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(12.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(SaveCacheSnapshotTooltipText) .IsEnabled_Lambda([this]() { return IAudioInsightsModule::IsLiveSession(); }) .OnClicked_Lambda([]() { IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); TraceModule.SaveCacheSnapshot(); ShowNotification(SaveCacheSnapshotNotificationText, SaveCacheSnapshotNotificationSubText); return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SHorizontalBox) // Save cache snapshot icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.Trace.CacheSnapshot")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] // Trace Bookmark Button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f, 0.0f, 10.0f, 0.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(SaveBookmarkTooltipText) .IsEnabled_Lambda([this]() { return IAudioInsightsModule::IsLiveSession(); }) .OnClicked_Lambda([this]() { CreateTraceBookmark(); return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SHorizontalBox) // Save Bookmark icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.Trace.Bookmark")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] // Separator + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .HeightOverride(38.0f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(2.0f) ] ] // Only trace audio channels toggle button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(20.0f, 0.0f, 18.0f, 0.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(OnlyTraceAudioChannelsTooltipText) .OnClicked_Lambda([this]() { TObjectPtr<UAudioInsightsEditorSettings> const AudioInsightsEditorSettings = GetMutableDefault<UAudioInsightsEditorSettings>(); if (AudioInsightsEditorSettings) { AudioInsightsEditorSettings->bOnlyTraceAudioChannels = !AudioInsightsEditorSettings->bOnlyTraceAudioChannels; AudioInsightsEditorSettings->SaveConfig(); IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); TraceModule.OnOnlyTraceAudioChannelsStateChanged(AudioInsightsEditorSettings->bOnlyTraceAudioChannels); } return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SHorizontalBox) // Only trace audio channels icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.OnlyTraceAudioChannels")) .ColorAndOpacity_Lambda([this]() { return ShouldOnlyTraceAudioChannels() ? FSlateColor(FLinearColor::Green) : FSlateColor::UseForeground(); }) ] // Only trace audio channels text + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(6.0f, 1.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(OnlyTraceAudioChannelsText) .Justification(ETextJustify::Center) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) ] ] ] ] // World filter label + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(WorldFilterText) .ToolTipText(WorldFilterTooltipText) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) ] // World filter combobox + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .MaxWidth(200.0f) .Padding(2.0f, 0.0f) [ SAssignNew(AudioDeviceComboBox, SComboBox<TSharedPtr<::Audio::FDeviceId>>) .ToolTipText(WorldFilterTooltipText) .OptionsSource(&AudioDeviceIds) .OnGenerateWidget_Lambda([](const TSharedPtr<::Audio::FDeviceId>& WidgetDeviceId) { FText NameText = GetDebugNameFromDeviceId(*WidgetDeviceId); return SNew(STextBlock) .Text(NameText) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()); }) .OnSelectionChanged_Lambda([this](TSharedPtr<::Audio::FDeviceId> NewDeviceId, ESelectInfo::Type) { if (NewDeviceId.IsValid()) { ActiveDeviceId = *NewDeviceId; RefreshDeviceSelector(); OnActiveAudioDeviceChanged.Broadcast(); } }) [ SNew(STextBlock) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) .Text_Lambda([this]() { return GetDebugNameFromDeviceId(ActiveDeviceId); }) ] ] // Editor Preferences + SHorizontalBox::Slot() .AutoWidth() .Padding(12.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) [ CreateEditorPreferencesButtonWidget() ] // Documentation + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) [ FDashboardFactory::CreateDocumentationButtonWidget() ] ] // Bottom row: Cache controls + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Cache label + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(28.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCacheLabelWidget() ] // Cache control: Pause button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(30.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCachePauseButtonWidget() ] // Stop cache button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCacheStopButtonWidget() ] // Resume cache button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(1.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCacheResumeButtonWidget() ] // Current timestamp + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCacheCurrentTimestampWidget() ] // Follow button + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCacheFollowButtonWidget() ] // Begin timestamp + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCacheBeginTimestampWidget() ] // Nudge back + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCacheNudgeBackButtonWidget() ] // Timeline ruler + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ ToolbarWidgets->MakeCacheTimelineRulerWidget() ] // Nudge forward + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ ToolbarWidgets->MakeCacheNudgeForwardButtonWidget() ] // End timestamp + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ ToolbarWidgets->MakeCacheEndTimestampWidget() ] // Separator + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) .HeightOverride(22.0f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(3.0f) ] ] // Cache size and duration + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ ToolbarWidgets->MakeCacheSizeAndDurationWidget() ] // Cache settings + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .HAlign(HAlign_Right) [ ToolbarWidgets->MakeCacheSettingsButtonWidget() ] ] ]
```

<a id="sym-102605"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e0d02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 739 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e0d02()
```

Лямбда AST · строки 739–741

```
738 Захват лямбды — [this]
740 Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-102606"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e0e02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 743 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e0e02()
```

Лямбда AST · строки 743–750

```
742 Захват лямбды — []
744 Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
745 Вызывает TraceModule.SaveCacheSnapshot()
747 Вызывает ShowNotification(SaveCacheSnapshotNotificationText, SaveCacheSnapshotNotificationSubText)
749 Возвращает FReply::Handled()
```

<a id="sym-102607"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e0f02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 779 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e0f02()
```

Лямбда AST · строки 779–781

```
778 Захват лямбды — [this]
780 Возвращает IAudioInsightsModule::IsLiveSession()
```

<a id="sym-102608"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1002

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 783 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1002()
```

Лямбда AST · строки 783–787

```
782 Захват лямбды — [this]
784 Вызывает CreateTraceBookmark()
786 Возвращает FReply::Handled()
```

<a id="sym-102609"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1102

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 831 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1102()
```

Лямбда AST · строки 831–843

```
830 Захват лямбды — [this]
832 Объявляет — TObjectPtr<UAudioInsightsEditorSettings> const AudioInsightsEditorSettings = GetMutableDefault<UAudioInsightsEditorSettings>();
833 Если (AudioInsightsEditorSettings)
835   Записывает в AudioInsightsEditorSettings->bOnlyTraceAudioChannels значение !AudioInsightsEditorSettings->bOnlyTraceAudioChannels
836   Вызывает AudioInsightsEditorSettings->SaveConfig()
838   Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
839   Вызывает TraceModule.OnOnlyTraceAudioChannelsStateChanged(AudioInsightsEditorSettings->bOnlyTraceAudioChannels)
842 Возвращает FReply::Handled()
```

<a id="sym-102610"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1202

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 857 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1202()
```

Лямбда AST · строки 857–859

```
856 Захват лямбды — [this]
858 Возвращает ShouldOnlyTraceAudioChannels() ? FSlateColor(FLinearColor::Green) : FSlateColor::UseForeground()
```

<a id="sym-102611"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1302

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 899 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1302(const TSharedPtr<::Audio::FDeviceId>& WidgetDeviceId)
```

Лямбда AST · строки 899–904

```
898 Захват лямбды — []
900 Объявляет — FText NameText = GetDebugNameFromDeviceId(*WidgetDeviceId);
901 Возвращает SNew(STextBlock) .Text(NameText) .Font(IPropertyTypeCustomizationUtils::GetRegularFont())
```

<a id="sym-102612"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1402

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 906 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1402(TSharedPtr<::Audio::FDeviceId> NewDeviceId, ESelectInfo::Type)
```

Лямбда AST · строки 906–914

```
905 Захват лямбды — [this]
907 Если (NewDeviceId.IsValid())
909   Записывает в ActiveDeviceId значение *NewDeviceId
910   Вызывает RefreshDeviceSelector()
912   Вызывает OnActiveAudioDeviceChanged.Broadcast()
```

<a id="sym-102613"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1502

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 919 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget::__anon19695f2e1502()
```

Лямбда AST · строки 919–921

```
918 Захват лямбды — [this]
920 Возвращает GetDebugNameFromDeviceId(ActiveDeviceId)
```

<a id="sym-102614"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1074 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton(const ETraceMode InTraceButtonMode)
```

AST · строки 1074–1219

```
1076 Объявляет — using namespace EditorDashboardFactoryPrivate;
1078 Возвращает SNew(SBox) .WidthOverride(130.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText_Lambda([InTraceButtonMode]() { const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); const ETraceMode CurrentTraceMode = TraceModule.GetTraceMode(); const bool bIsButtonActive = InTraceButtonMode == ETraceMode::Monitoring ? CurrentTraceMode != ETraceMode::None : CurrentTraceMode == InTraceButtonMode; if (TraceModule.IsTraceAnalysisActive() && bIsButtonActive) { return InTraceButtonMode == ETraceMode::Monitoring ? StopMonitoringTooltipText : StopRecordingTooltipText; } return InTraceButtonMode == ETraceMode::Monitoring ? StartMonitoringTooltipText : StartRecordingTooltipText; }) .OnClicked_Lambda([this, InTraceButtonMode]() { IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); if (FTraceAuxiliary::IsConnected()) { const ETraceMode TraceMode = TraceModule.GetTraceMode(); TraceModule.StopTraceAnalysis(); // Go to Recording mode when Monitoring is active and Record button is pressed if (InTraceButtonMode == ETraceMode::Recording) { // Stopping a trace doesn't occur immediately, we need to check until it actually // stops in order to call StartTraceAnalysis again (and disable the ticker) auto StartTraceAnalysisDeferred = [](const bool bInOnlyTraceAudioChannels, const ETraceMode InTraceMode) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [bInOnlyTraceAudioChannels, InTraceMode](float DeltaTime) { if (FTraceAuxiliary::IsConnected()) { return true; } IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); TraceModule.StartTraceAnalysis(bInOnlyTraceAudioChannels, InTraceMode); if (TraceModule.IsTraceAnalysisActive()) { ShowRecordingNotification(); } else { ShowErrorNotification(TraceFailedToStartText, TraceFailedToStartSubText); } return false; })); }; if (TraceMode == ETraceMode::Monitoring) { StartTraceAnalysisDeferred(ShouldOnlyTraceAudioChannels(), ETraceMode::Recording); } } } else { TraceModule.StartTraceAnalysis(ShouldOnlyTraceAudioChannels(), InTraceButtonMode); if (TraceModule.IsTraceAnalysisActive()) { if (InTraceButtonMode == ETraceMode::Recording) { ShowRecordingNotification(); } } else { ShowErrorNotification(TraceFailedToStartText, TraceFailedToStartSubText); } } return FReply::Handled(); }) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SHorizontalBox) // Trace button icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FSlateStyle::Get().GetBrush("AudioInsights.Icon.Trace")) .ColorAndOpacity_Lambda([InTraceButtonMode]() { const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); const ETraceMode CurrentTraceMode = TraceModule.GetTraceMode(); const bool bIsButtonActive = InTraceButtonMode == ETraceMode::Monitoring ? CurrentTraceMode != ETraceMode::None : CurrentTraceMode == InTraceButtonMode; if (TraceModule.IsTraceAnalysisActive() && bIsButtonActive) { return FSlateColor(InTraceButtonMode == ETraceMode::Monitoring ? FLinearColor::Green : FLinearColor::Red); } return FSlateColor::UseForeground(); }) ] // Trace button text + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(6.0f, 1.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text_Lambda([InTraceButtonMode]() { const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); const ETraceMode CurrentTraceMode = TraceModule.GetTraceMode(); const bool bIsButtonActive = InTraceButtonMode == ETraceMode::Monitoring ? CurrentTraceMode != ETraceMode::None : CurrentTraceMode == InTraceButtonMode; if (TraceModule.IsTraceAnalysisActive() && bIsButtonActive) { return InTraceButtonMode == ETraceMode::Monitoring ? StopMonitoringText : StopRecordingText; } return InTraceButtonMode == ETraceMode::Monitoring ? StartMonitoringText : StartRecordingText; }) .Font(IPropertyTypeCustomizationUtils::GetRegularFont()) ] ] ] ]
```

<a id="sym-102615"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1602

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1086 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1602()
```

Лямбда AST · строки 1086–1098

```
1085 Захват лямбды — [InTraceButtonMode]
1087 Объявляет — const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
1089 Объявляет — const ETraceMode CurrentTraceMode = TraceModule.GetTraceMode();
1090 Объявляет — const bool bIsButtonActive = InTraceButtonMode == ETraceMode::Monitoring ? CurrentTraceMode != ETraceMode::None : CurrentTraceMode == InTraceButtonMode;
1092 Если (TraceModule.IsTraceAnalysisActive() && bIsButtonActive)
1094   Возвращает InTraceButtonMode == ETraceMode::Monitoring ? StopMonitoringTooltipText : StopRecordingTooltipText
1097 Возвращает InTraceButtonMode == ETraceMode::Monitoring ? StartMonitoringTooltipText : StartRecordingTooltipText
```

<a id="sym-102616"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1702

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1100 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1702()
```

Лямбда AST · строки 1100–1164

```
1099 Захват лямбды — [this, InTraceButtonMode]
1101 Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
1103 Если (FTraceAuxiliary::IsConnected())
1105   Объявляет — const ETraceMode TraceMode = TraceModule.GetTraceMode();
1107   Вызывает TraceModule.StopTraceAnalysis()
1110   Если (InTraceButtonMode == ETraceMode::Recording)
1114     Объявляет — auto StartTraceAnalysisDeferred = [](const bool bInOnlyTraceAudioChannels, const ETraceMode InTraceMode) { FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [bInOnlyTraceAudioChannels, InTraceMode](float DeltaTime) { if (FTraceAuxiliary::IsConnected()) { return true; } IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); TraceModule.StartTraceAnalysis(bInOnlyTraceAudioChannels, InTraceMode); if (TraceModule.IsTraceAnalysisActive()) { ShowRecordingNotification(); } else { ShowErrorNotification(TraceFailedToStartText, TraceFailedToStartSubText); } return false; })); };
1140     Если (TraceMode == ETraceMode::Monitoring)
1142       Вызывает StartTraceAnalysisDeferred(ShouldOnlyTraceAudioChannels(), ETraceMode::Recording)
1146 Иначе
1148   Вызывает TraceModule.StartTraceAnalysis(ShouldOnlyTraceAudioChannels(), InTraceButtonMode)
1150   Если (TraceModule.IsTraceAnalysisActive())
1152     Если (InTraceButtonMode == ETraceMode::Recording)
1154       Вызывает ShowRecordingNotification()
1157   Иначе
1159     Вызывает ShowErrorNotification(TraceFailedToStartText, TraceFailedToStartSubText)
1163 Возвращает FReply::Handled()
```

<a id="sym-102617"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1702::__anon19695f2e1802

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1115 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1702::__anon19695f2e1802(const bool bInOnlyTraceAudioChannels, const ETraceMode InTraceMode)
```

Лямбда AST · строки 1115–1138

```
1114 Захват лямбды — []
1116 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [bInOnlyTraceAudioChannels, InTraceMode](float DeltaTime) { if (FTraceAuxiliary::IsConnected()) { return true; } IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); TraceModule.StartTraceAnalysis(bInOnlyTraceAudioChannels, InTraceMode); if (TraceModule.IsTraceAnalysisActive()) { ShowRecordingNotification(); } else { ShowErrorNotification(TraceFailedToStartText, TraceFailedToStartSubText); } return false; }))
```

<a id="sym-102618"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1702::__anon19695f2e1802::__anon19695f2e1902

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1118 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1702::__anon19695f2e1802::__anon19695f2e1902(float DeltaTime)
```

Лямбда AST · строки 1118–1137

```
1117 Захват лямбды — [bInOnlyTraceAudioChannels, InTraceMode]
1119 Если (FTraceAuxiliary::IsConnected())
1121   Возвращает true
1124 Объявляет — IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
1125 Вызывает TraceModule.StartTraceAnalysis(bInOnlyTraceAudioChannels, InTraceMode)
1127 Если (TraceModule.IsTraceAnalysisActive())
1129   Вызывает ShowRecordingNotification()
1131 Иначе
1133   Вызывает ShowErrorNotification(TraceFailedToStartText, TraceFailedToStartSubText)
1136 Возвращает false
```

<a id="sym-102619"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1a02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1178 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1a02()
```

Лямбда AST · строки 1178–1190

```
1177 Захват лямбды — [InTraceButtonMode]
1179 Объявляет — const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
1181 Объявляет — const ETraceMode CurrentTraceMode = TraceModule.GetTraceMode();
1182 Объявляет — const bool bIsButtonActive = InTraceButtonMode == ETraceMode::Monitoring ? CurrentTraceMode != ETraceMode::None : CurrentTraceMode == InTraceButtonMode;
1184 Если (TraceModule.IsTraceAnalysisActive() && bIsButtonActive)
1186   Возвращает FSlateColor(InTraceButtonMode == ETraceMode::Monitoring ? FLinearColor::Green : FLinearColor::Red)
1189 Возвращает FSlateColor::UseForeground()
```

<a id="sym-102620"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1b02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1201 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton::__anon19695f2e1b02()
```

Лямбда AST · строки 1201–1213

```
1200 Захват лямбды — [InTraceButtonMode]
1202 Объявляет — const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
1204 Объявляет — const ETraceMode CurrentTraceMode = TraceModule.GetTraceMode();
1205 Объявляет — const bool bIsButtonActive = InTraceButtonMode == ETraceMode::Monitoring ? CurrentTraceMode != ETraceMode::None : CurrentTraceMode == InTraceButtonMode;
1207 Если (TraceModule.IsTraceAnalysisActive() && bIsButtonActive)
1209   Возвращает InTraceButtonMode == ETraceMode::Monitoring ? StopMonitoringText : StopRecordingText
1212 Возвращает InTraceButtonMode == ETraceMode::Monitoring ? StartMonitoringText : StartRecordingText
```

<a id="sym-102621"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesOverlay

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1221 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesOverlay()
```

AST · строки 1221–1317

```
1223 Объявляет — using namespace EditorDashboardFactoryPrivate;
1225 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.75f)) .Visibility_Lambda([]() -> EVisibility { const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule(); const bool bIsActive = TraceModule.IsTraceAnalysisActive() && TraceModule.GetTraceMode() != ETraceMode::None; if (!bIsActive) { return EVisibility::Hidden; } struct FChannelStates { bool bAudioOn = false; bool bAudioMixerOn = false; bool bBookmarkOn = false; }; FChannelStates States; UE::Trace::EnumerateChannels([](const UE::Trace::FChannelInfo& ChannelInfo, void* User) { FChannelStates* const ChannelStates = static_cast<FChannelStates*>(User); if (!ChannelInfo.bIsEnabled) { return true; } if (FCStringAnsi::Stricmp(ChannelInfo.Name, "AudioChannel") == 0) { ChannelStates->bAudioOn = true; } else if (FCStringAnsi::Stricmp(ChannelInfo.Name, "AudioMixerChannel") == 0) { ChannelStates->bAudioMixerOn = true; } else if (FCStringAnsi::Stricmp(ChannelInfo.Name, "BookmarkChannel") == 0) { ChannelStates->bBookmarkOn = true; } return true; }, &States); const bool bChannelsOk = States.bAudioOn && States.bAudioMixerOn && States.bBookmarkOn; return bChannelsOk ? EVisibility::Hidden : EVisibility::Visible; }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NoTracesEnabledWarningText) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(EnableThemNowText) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f, 10.0f) [ MakeEnableTracesButton() ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) [ SNullWidget::NullWidget ] ]
```

<a id="sym-102622"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesOverlay::__anon19695f2e1c02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1229 · function

```
EVisibility UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesOverlay::__anon19695f2e1c02()
```

Лямбда AST · строки 1229–1274

```
1228 Захват лямбды — []
1230 Объявляет — const IAudioInsightsTraceModule& TraceModule = FAudioInsightsEditorModule::GetChecked().GetTraceModule();
1232 Объявляет — const bool bIsActive = TraceModule.IsTraceAnalysisActive() && TraceModule.GetTraceMode() != ETraceMode::None;
1233 Если (!bIsActive)
1235   Возвращает EVisibility::Hidden
1238 Операция — struct FChannelStates { bool bAudioOn = false; bool bAudioMixerOn = false; bool bBookmarkOn = false; }
1245 Объявляет — FChannelStates States;
1247 Вызывает UE::Trace::EnumerateChannels([](const UE::Trace::FChannelInfo& ChannelInfo, void* User) { FChannelStates* const ChannelStates = static_cast<FChannelStates*>(User); if (!ChannelInfo.bIsEnabled) { return true; } if (FCStringAnsi::Stricmp(ChannelInfo.Name, "AudioChannel") == 0) { ChannelStates->bAudioOn = true; } else if (FCStringAnsi::Stricmp(ChannelInfo.Name, "AudioMixerChannel") == 0) { ChannelStates->bAudioMixerOn = true; } else if (FCStringAnsi::Stricmp(ChannelInfo.Name, "BookmarkChannel") == 0) { ChannelStates->bBookmarkOn = true; } return true; }, &States)
1272 Объявляет — const bool bChannelsOk = States.bAudioOn && States.bAudioMixerOn && States.bBookmarkOn;
1273 Возвращает bChannelsOk ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-102623"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesOverlay::__anon19695f2e1c02::__anon19695f2e1d02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1248 · function

```
UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesOverlay::__anon19695f2e1c02::__anon19695f2e1d02(const UE::Trace::FChannelInfo& ChannelInfo, void* User)
```

Лямбда AST · строки 1248–1270

```
1247 Захват лямбды — []
1249 Объявляет — FChannelStates* const ChannelStates = static_cast<FChannelStates*>(User);
1251 Если (!ChannelInfo.bIsEnabled)
1253   Возвращает true
1256 Если (FCStringAnsi::Stricmp(ChannelInfo.Name, "AudioChannel") == 0)
1258   Записывает в ChannelStates->bAudioOn значение true
1260 Иначе
1260   Если (FCStringAnsi::Stricmp(ChannelInfo.Name, "AudioMixerChannel") == 0)
1262     Записывает в ChannelStates->bAudioMixerOn значение true
1264   Иначе
1264     Если (FCStringAnsi::Stricmp(ChannelInfo.Name, "BookmarkChannel") == 0)
1266       Записывает в ChannelStates->bBookmarkOn значение true
1269 Возвращает true
```

<a id="sym-102624"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesButton

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1319 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesButton()
```

AST · строки 1319–1339

```
1321 Объявляет — using namespace EditorDashboardFactoryPrivate;
1323 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .OnClicked(this, &FEditorDashboardFactory::OnEnableTracesClicked) .ToolTipText(EnableTracesDescriptionText) .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DialogButtonText")) .Justification(ETextJustify::Center) .Text(EnableTracesButtonText) ] ]
```

<a id="sym-102625"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnEnableTracesClicked

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1341 · function

```
FReply UE::Audio::Insights::FEditorDashboardFactory::OnEnableTracesClicked()
```

AST · строки 1341–1348

```
1343 Вызывает UE::Trace::ToggleChannel(TEXT("Audio"), true)
1344 Вызывает UE::Trace::ToggleChannel(TEXT("AudioMixer"), true)
1345 Вызывает UE::Trace::ToggleChannel(TEXT("Bookmark"), true)
1347 Возвращает FReply::Handled()
```

<a id="sym-102626"></a>

## UE::Audio::Insights::FEditorDashboardFactory::CreateEditorPreferencesButtonWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1350 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::CreateEditorPreferencesButtonWidget()
```

AST · строки 1350–1377

```
1352 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(EditorDashboardFactoryPrivate::EditorPreferencesTooltipText) .OnClicked_Lambda([]() { if (ISettingsModule* const SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings")) { SettingsModule->ShowViewer("Editor", "Plugins", "AudioInsightsEditorSettings"); } return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("EditorPreferences.TabIcon")) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) ] ]
```

<a id="sym-102627"></a>

## UE::Audio::Insights::FEditorDashboardFactory::CreateEditorPreferencesButtonWidget::__anon19695f2e1e02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1356 · function

```
UE::Audio::Insights::FEditorDashboardFactory::CreateEditorPreferencesButtonWidget::__anon19695f2e1e02()
```

Лямбда AST · строки 1356–1362

```
1355 Захват лямбды — []
1357 Если (ISettingsModule* const SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
1359   Вызывает SettingsModule->ShowViewer("Editor", "Plugins", "AudioInsightsEditorSettings")
1361 Возвращает FReply::Handled()
```

<a id="sym-102628"></a>

## UE::Audio::Insights::FEditorDashboardFactory::SetActiveDeviceId

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1379 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::SetActiveDeviceId(const::Audio::FDeviceId InDeviceId)
```

AST · строки 1379–1390

```
1381 Объявляет — const TObjectPtr<const UAudioInsightsEditorSettings> AudioInsightsEditorSettings = GetDefault<UAudioInsightsEditorSettings>();
1384 Если (AudioInsightsEditorSettings == nullptr || (AudioInsightsEditorSettings && !AudioInsightsEditorSettings->bWorldFilterDefaultsToFirstClient) || AudioDeviceIds.Num() < 2)
1388   Записывает в ActiveDeviceId значение InDeviceId
```

<a id="sym-102629"></a>

## UE::Audio::Insights::FEditorDashboardFactory::InitDelegates

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1392 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::InitDelegates()
```

AST · строки 1392–1439

```
1394 Если (!OnWorldRegisteredToAudioDeviceHandle.IsValid())
1396   Записывает в OnWorldRegisteredToAudioDeviceHandle значение FAudioDeviceWorldDelegates::OnWorldRegisteredToAudioDevice.AddSP(this, &FEditorDashboardFactory::OnWorldRegisteredToAudioDevice)
1399 Если (!OnWorldUnregisteredFromAudioDeviceHandle.IsValid())
1401   Записывает в OnWorldUnregisteredFromAudioDeviceHandle значение FAudioDeviceWorldDelegates::OnWorldUnregisteredWithAudioDevice.AddSP(this, &FEditorDashboardFactory::OnWorldUnregisteredFromAudioDevice)
1404 Если (!OnDeviceCreatedHandle.IsValid())
1406   Записывает в OnDeviceCreatedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddSP(this, &FEditorDashboardFactory::OnDeviceCreated)
1409 Если (!OnDeviceDestroyedHandle.IsValid())
1411   Записывает в OnDeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddSP(this, &FEditorDashboardFactory::OnDeviceDestroyed)
1414 Если (!OnTraceStartedHandle.IsValid())
1416   Записывает в OnTraceStartedHandle значение FTraceAuxiliary::OnTraceStarted.AddSP(this, &FEditorDashboardFactory::OnTraceStarted)
1419 Если (!OnPIEStartedHandle.IsValid())
1421   Записывает в OnPIEStartedHandle значение FEditorDelegates::PostPIEStarted.AddSP(this, &FEditorDashboardFactory::OnPIEStarted)
1424 Если (!OnPIEStoppedHandle.IsValid())
1426   Записывает в OnPIEStoppedHandle значение FEditorDelegates::EndPIE.AddSP(this, &FEditorDashboardFactory::OnPIEStopped)
1429 Если (!OnOnlyTraceAudioChannelsPropertyChangedHandle.IsValid())
1431   Объявляет — TObjectPtr<UAudioInsightsEditorSettings> AudioInsightsEditorSettings = GetMutableDefault<UAudioInsightsEditorSettings>();
1433   Если (AudioInsightsEditorSettings)
1435     Записывает в OnOnlyTraceAudioChannelsPropertyChangedHandle значение AudioInsightsEditorSettings->OnOnlyTraceAudioChannelsPropertyChanged.AddSP(this, &FEditorDashboardFactory::OnOnlyTraceAudioChannelsPropertyChanged)
```

<a id="sym-102630"></a>

## UE::Audio::Insights::FEditorDashboardFactory::GetDefaultTabLayout

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1441 · function

```
TSharedRef<FTabManager::FLayout> UE::Audio::Insights::FEditorDashboardFactory::GetDefaultTabLayout()
```

AST · строки 1441–1596

```
1443 Объявляет — using namespace EditorDashboardFactoryPrivate;
1445 Объявляет — TSharedRef<FTabManager::FStack> ViewportTabStack = FTabManager::NewStack();
1446 Объявляет — TSharedRef<FTabManager::FStack> LogTabStack = FTabManager::NewStack();
1447 Объявляет — TSharedRef<FTabManager::FStack> AnalysisTabStack = FTabManager::NewStack();
1448 Объявляет — TSharedRef<FTabManager::FStack> AudioMetersTabStack = FTabManager::NewStack();
1449 Объявляет — TSharedRef<FTabManager::FStack> PlotsTabStack = FTabManager::NewStack();
1450 Объявляет — TSharedRef<FTabManager::FStack> OutputMeteringTabStack = FTabManager::NewStack()->SetHideTabWell(true);
1451 Объявляет — TSharedRef<FTabManager::FStack> AudioAnalyzerRackTabStack = FTabManager::NewStack()->SetHideTabWell(true);
1453 Перебор — for (const auto& KVP : DashboardViewFactories)
1455   Объявляет — const FName& FactoryName = KVP.Key;
1456   Объявляет — const TSharedPtr<IDashboardViewFactory>& Factory = KVP.Value;
1458   Объявляет — const EDefaultDashboardTabStack DefaultTabStack = Factory->GetDefaultTabStack();
1459   Выбор ветви — switch (DefaultTabStack)
1461     Ветка EDefaultDashboardTabStack::Viewport
1463       Вызывает ViewportTabStack->AddTab(FactoryName, ETabState::OpenedTab)
1465       Выходит из ближайшего цикла или switch — break;
1467     Ветка EDefaultDashboardTabStack::Log
1469       Вызывает LogTabStack->AddTab(FactoryName, ETabState::OpenedTab)
1471       Выходит из ближайшего цикла или switch — break;
1473     Ветка EDefaultDashboardTabStack::Analysis
1475       Вызывает AnalysisTabStack->AddTab(FactoryName, ETabState::OpenedTab)
1477       Выходит из ближайшего цикла или switch — break;
1479     Ветка EDefaultDashboardTabStack::AudioMeters
1481       Вызывает AudioMetersTabStack->AddTab(FactoryName, ETabState::OpenedTab)
1483       Выходит из ближайшего цикла или switch — break;
1485     Ветка EDefaultDashboardTabStack::Plots
1487       Вызывает PlotsTabStack->AddTab(FactoryName, ETabState::OpenedTab)
1489       Выходит из ближайшего цикла или switch — break;
1491     Ветка EDefaultDashboardTabStack::OutputMetering
1493       Вызывает OutputMeteringTabStack->AddTab(FactoryName, ETabState::OpenedTab)
1495       Выходит из ближайшего цикла или switch — break;
1497     Ветка EDefaultDashboardTabStack::AudioAnalyzerRack
1499       Вызывает AudioAnalyzerRackTabStack->AddTab(FactoryName, ETabState::OpenedTab)
1501       Выходит из ближайшего цикла или switch — break;
1503     Ветка default
1504       Выходит из ближайшего цикла или switch — break;
1508 Вызывает AnalysisTabStack->SetForegroundTab(FName("Sounds"))
1510 Возвращает FTabManager::NewLayout("AudioDashboard_Editor_Layout_v3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( // Left column FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) // Column width // Top ->Split ( ViewportTabStack ->SetSizeCoefficient(0.5f) ) // Bottom ->Split ( LogTabStack ->SetSizeCoefficient(0.5f) ) ) // Middle column ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.6f) // Column width // Top ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( AnalysisTabStack ->SetSizeCoefficient(0.58f) ) ) // Bottom ->Split ( // Top FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.42f) // Row width ->Split ( PlotsTabStack ->SetSizeCoefficient(0.5f) ) // Bottom ->Split ( AudioMetersTabStack ->SetSizeCoefficient(0.5f) ) ) ) // Right column ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) // Column width ->Split ( OutputMeteringTabStack ->SetSizeCoefficient(0.8f) ) ->Split ( AudioAnalyzerRackTabStack ->SetSizeCoefficient(0.2f) ) ) ) )
```

<a id="sym-102631"></a>

## UE::Audio::Insights::FEditorDashboardFactory::RegisterTabSpawners

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1598 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::RegisterTabSpawners()
```

AST · строки 1598–1625

```
1600 Объявляет — using namespace EditorDashboardFactoryPrivate;
1602 Записывает в DashboardWorkspace значение DashboardTabManager->AddLocalWorkspaceMenuCategory(ToolNameText)
1604 Перебор — for (const auto& KVP : DashboardViewFactories)
1606   Объявляет — const FName& FactoryName = KVP.Key;
1607   Объявляет — const TSharedPtr<IDashboardViewFactory> Factory = KVP.Value;
1608   Вызывает DashboardTabManager->RegisterTabSpawner(FactoryName, FOnSpawnTab::CreateLambda([this, FactoryWeak = Factory.ToWeakPtr()](const FSpawnTabArgs& Args) { const TSharedPtr<IDashboardViewFactory> FactoryShared = FactoryWeak.Pin(); TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(FactoryShared.IsValid() ? FactoryShared->GetDisplayName() : FText::GetEmpty()); TSharedRef<SWidget> DashboardView = FactoryShared.IsValid() ? FactoryShared->MakeWidget(DockTab, Args) : SNullWidget::NullWidget; DockTab->SetContent(DashboardView); return DockTab; })) .SetDisplayName(Factory->GetDisplayName()) .SetGroup(DashboardWorkspace->AsShared()) .SetIcon(Factory->GetIcon())
```

<a id="sym-102632"></a>

## UE::Audio::Insights::FEditorDashboardFactory::RegisterTabSpawners::__anon19695f2e1f02

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1609 · function

```
UE::Audio::Insights::FEditorDashboardFactory::RegisterTabSpawners::__anon19695f2e1f02(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 1609–1620

```
1608 Захват лямбды — [this, FactoryWeak = Factory.ToWeakPtr()]
1610 Объявляет — const TSharedPtr<IDashboardViewFactory> FactoryShared = FactoryWeak.Pin();
1612 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(FactoryShared.IsValid() ? FactoryShared->GetDisplayName() : FText::GetEmpty());
1616 Объявляет — TSharedRef<SWidget> DashboardView = FactoryShared.IsValid() ? FactoryShared->MakeWidget(DockTab, Args) : SNullWidget::NullWidget;
1617 Вызывает DockTab->SetContent(DashboardView)
1619 Возвращает DockTab
```

<a id="sym-102633"></a>

## UE::Audio::Insights::FEditorDashboardFactory::UnregisterTabSpawners

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1627 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::UnregisterTabSpawners()
```

AST · строки 1627–1637

```
1629 Если (DashboardTabManager.IsValid())
1631   Перебор — for (const auto& KVP : DashboardViewFactories)
1633     Объявляет — const FName& FactoryName = KVP.Key;
1634     Вызывает DashboardTabManager->UnregisterTabSpawner(FactoryName)
```

<a id="sym-102634"></a>

## UE::Audio::Insights::FEditorDashboardFactory::RegisterViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1639 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::RegisterViewFactory(TSharedRef<IDashboardViewFactory> InFactory)
```

AST · строки 1639–1646

```
1641 Если (const FName Name = InFactory->GetName(); ensureAlwaysMsgf(!DashboardViewFactories.Contains(Name), TEXT("Failed to register Audio Insights Dashboard '%s': Dashboard with name already registered"), *Name.ToString()))
1644   Вызывает DashboardViewFactories.Add(Name, InFactory)
```

<a id="sym-102635"></a>

## UE::Audio::Insights::FEditorDashboardFactory::UnregisterViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1648 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::UnregisterViewFactory(FName InName)
```

Передаёт управление DashboardViewFactories.Remove с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 1648–1651

```
1650 Вызывает DashboardViewFactories.Remove(InName)
```

<a id="sym-102636"></a>

## UE::Audio::Insights::FEditorDashboardFactory::LoadLayoutFromConfig

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1653 · function

```
TSharedRef<FTabManager::FLayout> UE::Audio::Insights::FEditorDashboardFactory::LoadLayoutFromConfig()
```

AST · строки 1653–1656

```
1655 Возвращает FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, GetDefaultTabLayout())
```

<a id="sym-102637"></a>

## UE::Audio::Insights::FEditorDashboardFactory::SaveLayoutToConfig

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1658 · function

```
void UE::Audio::Insights::FEditorDashboardFactory::SaveLayoutToConfig()
```

AST · строки 1658–1664

```
1660 Если (DashboardTabManager.IsValid())
1662   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, DashboardTabManager->PersistLayout())
```

<a id="sym-102638"></a>

## UE::Audio::Insights::FEditorDashboardFactory::ShouldOnlyTraceAudioChannels

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.cpp, строка 1666 · function

```
bool UE::Audio::Insights::FEditorDashboardFactory::ShouldOnlyTraceAudioChannels() const
```

AST · строки 1666–1670

```
1668 Объявляет — const TObjectPtr<const UAudioInsightsEditorSettings> AudioInsightsEditorSettings = GetDefault<UAudioInsightsEditorSettings>();
1669 Возвращает AudioInsightsEditorSettings && AudioInsightsEditorSettings->bOnlyTraceAudioChannels
```

<a id="sym-102639"></a>

## UE::Audio::Insights::FEditorDashboardFactory::FEditorDashboardFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 23 · prototype

```
UE::Audio::Insights::FEditorDashboardFactory::FEditorDashboardFactory()
```

[Разбор связанной реализации](symbols-0103.md#sym-102590)

<a id="sym-102640"></a>

## UE::Audio::Insights::FEditorDashboardFactory::~FEditorDashboardFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 24 · prototype

```
UE::Audio::Insights::FEditorDashboardFactory::~FEditorDashboardFactory()
```

[Разбор связанной реализации](symbols-0103.md#sym-102591)

<a id="sym-102641"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 26 · prototype

```
TSharedRef<SDockTab> UE::Audio::Insights::FEditorDashboardFactory::MakeDockTabWidget(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0103.md#sym-102592)

<a id="sym-102642"></a>

## UE::Audio::Insights::FEditorDashboardFactory::RegisterViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 28 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::RegisterViewFactory(TSharedRef<IDashboardViewFactory> InFactory)
```

[Разбор связанной реализации](symbols-0103.md#sym-102634)

<a id="sym-102643"></a>

## UE::Audio::Insights::FEditorDashboardFactory::UnregisterViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 29 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::UnregisterViewFactory(FName InDashboardName)
```

[Разбор связанной реализации](symbols-0103.md#sym-102635)

<a id="sym-102644"></a>

## UE::Audio::Insights::FEditorDashboardFactory::GetDeviceId

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 30 · prototype

```
::Audio::FDeviceId UE::Audio::Insights::FEditorDashboardFactory::GetDeviceId() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102589)

<a id="sym-102645"></a>

## UE::Audio::Insights::FEditorDashboardFactory::DECLARE_MULTICAST_DELEGATE

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 32 · prototype

```
UE::Audio::Insights::FEditorDashboardFactory::DECLARE_MULTICAST_DELEGATE(FOnActiveAudioDeviceChanged)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActiveAudioDeviceChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-102646"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnWorldRegisteredToAudioDevice

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 36 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::OnWorldRegisteredToAudioDevice(const UWorld * InWorld,::Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0103.md#sym-102575)

<a id="sym-102647"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnWorldUnregisteredFromAudioDevice

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 37 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::OnWorldUnregisteredFromAudioDevice(const UWorld * InWorld,::Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0103.md#sym-102576)

<a id="sym-102648"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnDeviceCreated

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 39 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::OnDeviceCreated(::Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0103.md#sym-102582)

<a id="sym-102649"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnDeviceDestroyed

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 40 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::OnDeviceDestroyed(::Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0103.md#sym-102583)

<a id="sym-102650"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnTraceStarted

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 42 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::OnTraceStarted(FTraceAuxiliary::EConnectionType InTraceType,const FString & InTraceDestination)
```

[Разбор связанной реализации](symbols-0103.md#sym-102577)

<a id="sym-102651"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnOnlyTraceAudioChannelsPropertyChanged

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 44 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::OnOnlyTraceAudioChannelsPropertyChanged(const bool bInOnlyTraceAudioChannels)
```

[Разбор связанной реализации](symbols-0103.md#sym-102580)

<a id="sym-102652"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnPIEStarted

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 46 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::OnPIEStarted(bool bSimulating)
```

[Разбор связанной реализации](symbols-0103.md#sym-102578)

<a id="sym-102653"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnPIEStopped

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 47 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::OnPIEStopped(bool bSimulating)
```

[Разбор связанной реализации](symbols-0103.md#sym-102579)

<a id="sym-102654"></a>

## UE::Audio::Insights::FEditorDashboardFactory::CreateTraceBookmark

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 49 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::CreateTraceBookmark()
```

[Разбор связанной реализации](symbols-0103.md#sym-102581)

<a id="sym-102655"></a>

## UE::Audio::Insights::FEditorDashboardFactory::RefreshDeviceSelector

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 51 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::RefreshDeviceSelector()
```

[Разбор связанной реализации](symbols-0103.md#sym-102585)

<a id="sym-102656"></a>

## UE::Audio::Insights::FEditorDashboardFactory::ResetDelegates

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 52 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::ResetDelegates()
```

[Разбор связанной реализации](symbols-0103.md#sym-102587)

<a id="sym-102657"></a>

## UE::Audio::Insights::FEditorDashboardFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 54 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::BindCommands()
```

[Разбор связанной реализации](symbols-0103.md#sym-102588)

<a id="sym-102658"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeMenuBarWidget()
```

[Разбор связанной реализации](symbols-0103.md#sym-102596)

<a id="sym-102659"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeMainToolbarWidget()
```

[Разбор связанной реализации](symbols-0103.md#sym-102604)

<a id="sym-102660"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 59 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeTraceModeButton(const ETraceMode InTraceButtonMode)
```

[Разбор связанной реализации](symbols-0103.md#sym-102614)

<a id="sym-102661"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesOverlay

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 61 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesOverlay()
```

[Разбор связанной реализации](symbols-0103.md#sym-102621)

<a id="sym-102662"></a>

## UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesButton

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 62 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::MakeEnableTracesButton()
```

[Разбор связанной реализации](symbols-0103.md#sym-102624)

<a id="sym-102663"></a>

## UE::Audio::Insights::FEditorDashboardFactory::OnEnableTracesClicked

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 63 · prototype

```
FReply UE::Audio::Insights::FEditorDashboardFactory::OnEnableTracesClicked()
```

[Разбор связанной реализации](symbols-0103.md#sym-102625)

<a id="sym-102664"></a>

## UE::Audio::Insights::FEditorDashboardFactory::CreateEditorPreferencesButtonWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 65 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FEditorDashboardFactory::CreateEditorPreferencesButtonWidget()
```

[Разбор связанной реализации](symbols-0103.md#sym-102626)

<a id="sym-102665"></a>

## UE::Audio::Insights::FEditorDashboardFactory::SetActiveDeviceId

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 67 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::SetActiveDeviceId(const::Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0103.md#sym-102628)

<a id="sym-102666"></a>

## UE::Audio::Insights::FEditorDashboardFactory::InitDelegates

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 68 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::InitDelegates()
```

[Разбор связанной реализации](symbols-0103.md#sym-102629)

<a id="sym-102667"></a>

## UE::Audio::Insights::FEditorDashboardFactory::GetDefaultTabLayout

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 69 · prototype

```
TSharedRef<FTabManager::FLayout> UE::Audio::Insights::FEditorDashboardFactory::GetDefaultTabLayout()
```

[Разбор связанной реализации](symbols-0103.md#sym-102630)

<a id="sym-102668"></a>

## UE::Audio::Insights::FEditorDashboardFactory::RegisterTabSpawners

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 71 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0103.md#sym-102631)

<a id="sym-102669"></a>

## UE::Audio::Insights::FEditorDashboardFactory::UnregisterTabSpawners

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 72 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0103.md#sym-102633)

<a id="sym-102670"></a>

## UE::Audio::Insights::FEditorDashboardFactory::LoadLayoutFromConfig

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 74 · prototype

```
TSharedRef<FTabManager::FLayout> UE::Audio::Insights::FEditorDashboardFactory::LoadLayoutFromConfig()
```

[Разбор связанной реализации](symbols-0103.md#sym-102636)

<a id="sym-102671"></a>

## UE::Audio::Insights::FEditorDashboardFactory::SaveLayoutToConfig

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 75 · prototype

```
void UE::Audio::Insights::FEditorDashboardFactory::SaveLayoutToConfig()
```

[Разбор связанной реализации](symbols-0103.md#sym-102637)

<a id="sym-102672"></a>

## UE::Audio::Insights::FEditorDashboardFactory::ShouldOnlyTraceAudioChannels

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorDashboardFactory.h, строка 77 · prototype

```
bool UE::Audio::Insights::FEditorDashboardFactory::ShouldOnlyTraceAudioChannels() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102638)

<a id="sym-102673"></a>

## DEFINE_LOG_CATEGORY

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioInsightsEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-102674"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::StartupModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 38 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::StartupModule()
```

AST · строки 38–92

```
40 Вызывает RegisterMenus()
42 Записывает в DashboardFactory значение MakeShared<FEditorDashboardFactory>()
44 Объявляет — TSharedRef<FSoundDashboardViewFactory> SoundsDashboard = MakeShared<FSoundDashboardViewFactory>();
45 Объявляет — TSharedRef<FSoundPlotsDashboardViewFactory> PlotsDashboard = MakeShared<FSoundPlotsDashboardViewFactory>();
46 Объявляет — TSharedRef<FSubmixDashboardViewFactory> SubmixDashboard = MakeShared<FSubmixDashboardViewFactory>();
47 Записывает в EventLogViewFactory значение MakeShared<FAudioEventLogDashboardViewFactory>()
51 Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FLogDashboardViewFactory>())
52 Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FDetailsDashboardViewFactory>())
53 Вызывает DashboardFactory->RegisterViewFactory(EventLogViewFactory.ToSharedRef())
54 Вызывает DashboardFactory->RegisterViewFactory(SoundsDashboard)
55 Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FVirtualLoopDashboardViewFactory>())
56 Вызывает DashboardFactory->RegisterViewFactory(SubmixDashboard)
57 Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FAudioBusDashboardViewFactory>())
58 Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FAudioMetersPanelDashboardViewFactory>())
59 Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FSignalFlowDashboardViewFactory>())
60 Вызывает DashboardFactory->RegisterViewFactory(PlotsDashboard)
61 Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FOutputMeterDashboardViewFactory>(SubmixDashboard))
62 Вызывает DashboardFactory->RegisterViewFactory(MakeShared<FAudioAnalyzerRackDashboardViewFactory>())
64 Вызывает PlotsDashboard->InitPlots(SoundsDashboard)
67 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
68 Объявляет — const TSharedPtr<const IPlugin> Plugin = PluginManager.FindPlugin(UE_PLUGIN_NAME);
69 Если (Plugin.IsValid())
71   Объявляет — const FText TemplateName = LOCTEXT("TemplateLabel", "Audio Insights Template");
72   Объявляет — const FText TemplateDescription = LOCTEXT("TemplateDesc", "Create a plugin that has all the C++ boilerplate needed to create your own Audio Insights dashboard.");
73   Объявляет — const FString PluginBaseDir = Plugin->GetBaseDir();
75   Записывает в AudioInsightsPluginTemplateDescription значение MakeShared<FAudioInsightsPluginTemplateDescription>(TemplateName, TemplateDescription, PluginBaseDir / TEXT("Templates") / TEXT("Basic"))
78   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
80   Вызывает ModularFeatures.OnModularFeatureRegistered().AddRaw(this, &FAudioInsightsEditorModule::OnModularFeatureRegistered)
81   Вызывает ModularFeatures.OnModularFeatureUnregistered().AddRaw(this, &FAudioInsightsEditorModule::OnModularFeatureUnregistered)
83   Если (ModularFeatures.IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
85     Вызывает OnModularFeatureRegistered(EditorFeatures::PluginsEditor, &ModularFeatures.GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor))
88 Иначе
90   Вызывает UE_LOG(LogAudioInsightsEditor, Warning, TEXT("AudioInsights plugin not found, plugin template for new dashboards will not be registered."))
```

<a id="sym-102675"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::ShutdownModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 94 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::ShutdownModule()
```

AST · строки 94–109

```
96 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
98 Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
99 Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
101 Если (ModularFeatures.IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
103   Вызывает OnModularFeatureUnregistered(EditorFeatures::PluginsEditor, &ModularFeatures.GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor))
106 Вызывает AudioInsightsPluginTemplateDescription.Reset()
107 Вызывает EventLogViewFactory.Reset()
108 Вызывает DashboardFactory.Reset()
```

<a id="sym-102676"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::RegisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 111 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::RegisterDashboardViewFactory(TSharedRef<IDashboardViewFactory> InDashboardFactory)
```

Передаёт управление DashboardFactory->RegisterViewFactory с аргументами InDashboardFactory. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает DashboardFactory->RegisterViewFactory(InDashboardFactory)
```

<a id="sym-102677"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::UnregisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 116 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::UnregisterDashboardViewFactory(FName InName)
```

Передаёт управление DashboardFactory->UnregisterViewFactory с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает DashboardFactory->UnregisterViewFactory(InName)
```

<a id="sym-102678"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::RegisterEventLogCategories

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 121 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::RegisterEventLogCategories(const TMap<FString,TSet<FString>> & InCategoriesToEvents)
```

AST · строки 121–127

```
123 Если (EventLogViewFactory.IsValid())
125   Вызывает EventLogViewFactory->RegisterExternalEventTypes(InCategoriesToEvents)
```

<a id="sym-102679"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::RegisterEventLogDisplayNames

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 129 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::RegisterEventLogDisplayNames(const TMap<FString,FText> & InDisplayNames)
```

AST · строки 129–135

```
131 Если (EventLogViewFactory.IsValid())
133   Вызывает EventLogViewFactory->RegisterExternalDisplayNames(InDisplayNames)
```

<a id="sym-102680"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetDeviceId

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 137 · function

```
::Audio::FDeviceId UE::Audio::Insights::FAudioInsightsEditorModule::GetDeviceId() const
```

Возвращает результат DashboardFactory->GetDeviceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает DashboardFactory->GetDeviceId()
```

<a id="sym-102681"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::IsModuleLoaded

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 142 · function

```
bool UE::Audio::Insights::FAudioInsightsEditorModule::IsModuleLoaded()
```

AST · строки 142–145

```
144 Возвращает FModuleManager::Get().IsModuleLoaded(AudioInsightsEditorModuleName)
```

<a id="sym-102682"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetChecked

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 147 · function

```
FAudioInsightsEditorModule & UE::Audio::Insights::FAudioInsightsEditorModule::GetChecked()
```

Границы Ctags · строки 147–150

```
149 Возвращает static_cast<FAudioInsightsEditorModule&>(FModuleManager::LoadModuleChecked<IAudioInsightsEditorModule>(AudioInsightsEditorModuleName))
```

<a id="sym-102683"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetTraceModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 152 · function

```
IAudioInsightsTraceModule & UE::Audio::Insights::FAudioInsightsEditorModule::GetTraceModule()
```

Границы Ctags · строки 152–156

```
154 Объявляет — IAudioInsightsModule& InsightsModule = IAudioInsightsModule::GetChecked();
155 Возвращает InsightsModule.GetTraceModule()
```

<a id="sym-102684"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetCacheManager

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 158 · function

```
FAudioInsightsCacheManager & UE::Audio::Insights::FAudioInsightsEditorModule::GetCacheManager()
```

Границы Ctags · строки 158–162

```
160 Объявляет — IAudioInsightsModule& InsightsModule = IAudioInsightsModule::GetChecked();
161 Возвращает InsightsModule.GetCacheManager()
```

<a id="sym-102685"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetTimingViewExtender

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 164 · function

```
FAudioInsightsTimingViewExtender & UE::Audio::Insights::FAudioInsightsEditorModule::GetTimingViewExtender()
```

Границы Ctags · строки 164–168

```
166 Объявляет — IAudioInsightsModule& InsightsModule = IAudioInsightsModule::GetChecked();
167 Возвращает InsightsModule.GetTimingViewExtender()
```

<a id="sym-102686"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetDetailsSelectionManager

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 170 · function

```
FAudioInsightsDetailsSelectionManager & UE::Audio::Insights::FAudioInsightsEditorModule::GetDetailsSelectionManager()
```

Границы Ctags · строки 170–174

```
172 Объявляет — IAudioInsightsModule& InsightsModule = IAudioInsightsModule::GetChecked();
173 Возвращает InsightsModule.GetDetailsSelectionManager()
```

<a id="sym-102687"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetDashboardFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 176 · function

```
TSharedPtr<FEditorDashboardFactory> UE::Audio::Insights::FAudioInsightsEditorModule::GetDashboardFactory()
```

AST · строки 176–179

```
178 Возвращает DashboardFactory
```

<a id="sym-102688"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetDashboardFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 181 · function

```
const TSharedPtr<FEditorDashboardFactory> UE::Audio::Insights::FAudioInsightsEditorModule::GetDashboardFactory() const
```

AST · строки 181–184

```
183 Возвращает DashboardFactory
```

<a id="sym-102689"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::CreateDashboardTabWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 186 · function

```
TSharedRef<SDockTab> UE::Audio::Insights::FAudioInsightsEditorModule::CreateDashboardTabWidget(const FSpawnTabArgs & Args)
```

Возвращает результат DashboardFactory->MakeDockTabWidget с аргументами Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает DashboardFactory->MakeDockTabWidget(Args)
```

<a id="sym-102690"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::RegisterMenus

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 191 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::RegisterMenus()
```

AST · строки 191–199

```
193 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
194 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("AudioInsights", FOnSpawnTab::CreateRaw(this, &FAudioInsightsEditorModule::CreateDashboardTabWidget)) .SetDisplayName(LOCTEXT("OpenDashboard_TabDisplayName", "Audio Insights")) .SetTooltipText(LOCTEXT("OpenDashboard_TabTooltip", "Opens Audio Insights, an extensible suite of tools and visualizers which enable monitoring and debugging audio in the Unreal Engine.")) .SetGroup(MenuStructure.GetToolsCategory()) .SetIcon(FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Dashboard"))
```

<a id="sym-102691"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::OnModularFeatureRegistered

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 201 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::OnModularFeatureRegistered(const FName & Name,IModularFeature * ModularFeature)
```

AST · строки 201–208

```
203 Если (Name == EditorFeatures::PluginsEditor && ModularFeature != nullptr && AudioInsightsPluginTemplateDescription.IsValid())
205   Объявляет — IPluginsEditorFeature* PluginEditor = static_cast<IPluginsEditorFeature*>(ModularFeature);
206   Вызывает PluginEditor->RegisterPluginTemplate(AudioInsightsPluginTemplateDescription.ToSharedRef())
```

<a id="sym-102692"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::OnModularFeatureUnregistered

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.cpp, строка 210 · function

```
void UE::Audio::Insights::FAudioInsightsEditorModule::OnModularFeatureUnregistered(const FName & Name,IModularFeature * ModularFeature)
```

AST · строки 210–217

```
212 Если (Name == EditorFeatures::PluginsEditor && ModularFeature != nullptr && AudioInsightsPluginTemplateDescription.IsValid())
214   Объявляет — IPluginsEditorFeature* PluginEditor = static_cast<IPluginsEditorFeature*>(ModularFeature);
215   Вызывает PluginEditor->UnregisterPluginTemplate(AudioInsightsPluginTemplateDescription.ToSharedRef())
```

<a id="sym-102693"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::FAudioInsightsEditorModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 20 · prototype

```
UE::Audio::Insights::FAudioInsightsEditorModule::FAudioInsightsEditorModule()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102694"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::~FAudioInsightsEditorModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 21 · prototype

```
UE::Audio::Insights::FAudioInsightsEditorModule::~FAudioInsightsEditorModule()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102695"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::FAudioInsightsEditorModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 23 · prototype

```
UE::Audio::Insights::FAudioInsightsEditorModule::FAudioInsightsEditorModule(const FAudioInsightsEditorModule &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-102696"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::operator =

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 24 · prototype

```
FAudioInsightsEditorModule & UE::Audio::Insights::FAudioInsightsEditorModule::operator =(const FAudioInsightsEditorModule &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-102697"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::FAudioInsightsEditorModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 25 · prototype

```
UE::Audio::Insights::FAudioInsightsEditorModule::FAudioInsightsEditorModule(FAudioInsightsEditorModule &&)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-102698"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::operator =

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 26 · prototype

```
FAudioInsightsEditorModule & UE::Audio::Insights::FAudioInsightsEditorModule::operator =(FAudioInsightsEditorModule &&)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-102699"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::StartupModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 28 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0103.md#sym-102674)

<a id="sym-102700"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::ShutdownModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 29 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0103.md#sym-102675)

<a id="sym-102701"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::RegisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 30 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::RegisterDashboardViewFactory(TSharedRef<IDashboardViewFactory> InDashboardFactory)
```

[Разбор связанной реализации](symbols-0103.md#sym-102676)

<a id="sym-102702"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::UnregisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 31 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::UnregisterDashboardViewFactory(FName InName)
```

[Разбор связанной реализации](symbols-0103.md#sym-102677)

<a id="sym-102703"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::RegisterEventLogCategories

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 32 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::RegisterEventLogCategories(const TMap<FString,TSet<FString>> & InCategoriesToEvents)
```

[Разбор связанной реализации](symbols-0103.md#sym-102678)

<a id="sym-102704"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::RegisterEventLogDisplayNames

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 33 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::RegisterEventLogDisplayNames(const TMap<FString,FText> & InDisplayNames)
```

[Разбор связанной реализации](symbols-0103.md#sym-102679)

<a id="sym-102705"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetDeviceId

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 35 · prototype

```
::Audio::FDeviceId UE::Audio::Insights::FAudioInsightsEditorModule::GetDeviceId() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102680)

<a id="sym-102706"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetDashboardFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 37 · prototype

```
TSharedPtr<FEditorDashboardFactory> UE::Audio::Insights::FAudioInsightsEditorModule::GetDashboardFactory()
```

[Разбор связанной реализации](symbols-0103.md#sym-102687)

<a id="sym-102707"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetDashboardFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 38 · prototype

```
const TSharedPtr<FEditorDashboardFactory> UE::Audio::Insights::FAudioInsightsEditorModule::GetDashboardFactory() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102688)

<a id="sym-102708"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::IsModuleLoaded

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 40 · prototype

```
bool UE::Audio::Insights::FAudioInsightsEditorModule::IsModuleLoaded()
```

[Разбор связанной реализации](symbols-0103.md#sym-102681)

<a id="sym-102709"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetChecked

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 41 · prototype

```
FAudioInsightsEditorModule & UE::Audio::Insights::FAudioInsightsEditorModule::GetChecked()
```

[Разбор связанной реализации](symbols-0103.md#sym-102682)

<a id="sym-102710"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetTraceModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 42 · prototype

```
IAudioInsightsTraceModule & UE::Audio::Insights::FAudioInsightsEditorModule::GetTraceModule()
```

[Разбор связанной реализации](symbols-0103.md#sym-102683)

<a id="sym-102711"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetCacheManager

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 43 · prototype

```
class:FAudioInsightsCacheManager & UE::Audio::Insights::FAudioInsightsEditorModule::GetCacheManager()
```

[Разбор связанной реализации](symbols-0103.md#sym-102684)

<a id="sym-102712"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetTimingViewExtender

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 44 · prototype

```
class:FAudioInsightsTimingViewExtender & UE::Audio::Insights::FAudioInsightsEditorModule::GetTimingViewExtender()
```

[Разбор связанной реализации](symbols-0103.md#sym-102685)

<a id="sym-102713"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::GetDetailsSelectionManager

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 45 · prototype

```
class:FAudioInsightsDetailsSelectionManager & UE::Audio::Insights::FAudioInsightsEditorModule::GetDetailsSelectionManager()
```

[Разбор связанной реализации](symbols-0103.md#sym-102686)

<a id="sym-102714"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::RegisterMenus

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 48 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0103.md#sym-102690)

<a id="sym-102715"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::CreateDashboardTabWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 50 · prototype

```
TSharedRef<SDockTab> UE::Audio::Insights::FAudioInsightsEditorModule::CreateDashboardTabWidget(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0103.md#sym-102689)

<a id="sym-102716"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::OnModularFeatureRegistered

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 52 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::OnModularFeatureRegistered(const FName & Name,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0103.md#sym-102691)

<a id="sym-102717"></a>

## UE::Audio::Insights::FAudioInsightsEditorModule::OnModularFeatureUnregistered

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorModule.h, строка 53 · prototype

```
void UE::Audio::Insights::FAudioInsightsEditorModule::OnModularFeatureUnregistered(const FName & Name,IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0103.md#sym-102692)

<a id="sym-102718"></a>

## AudioInsightsEditorSettingsPrivate::CreateUniqueName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 16 · function

```
FString AudioInsightsEditorSettingsPrivate::CreateUniqueName(const FString & DefaultName,TFunctionRef<bool (const FString &)> IsUniqueNameCheck)
```

AST · строки 16–32

```
18 Объявляет — FString NewName = DefaultName;
20 Цикл — for (int NumTries = 1; NumTries < TNumericLimits<int32>::Max(); ++NumTries)
22   Если (IsUniqueNameCheck(NewName))
24     Возвращает NewName
27   Записывает в NewName значение DefaultName + TEXT(" ") + FString::FromInt(NumTries)
31 Возвращает FString()
```

<a id="sym-102719"></a>

## UAudioInsightsEditorSettings::UAudioInsightsEditorSettings

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 35 · function

```
UAudioInsightsEditorSettings::UAudioInsightsEditorSettings()
```

AST · строки 35–38

```
36 Инициализирует — : InBuiltAudioLogEventTypes(UE::Audio::Insights::FAudioEventLogDashboardViewFactory::GetInitEventTypeFilters())
37 Пустое тело функции.
```

<a id="sym-102720"></a>

## UAudioInsightsEditorSettings::GetCategoryName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 40 · function

```
FName UAudioInsightsEditorSettings::GetCategoryName() const
```

AST · строки 40–43

```
42 Возвращает "Plugins"
```

<a id="sym-102721"></a>

## UAudioInsightsEditorSettings::GetSectionText

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 45 · function

```
FText UAudioInsightsEditorSettings::GetSectionText() const
```

AST · строки 45–48

```
47 Возвращает LOCTEXT("AudioInsightsEditorSettings_SectionText", "Audio Insights (Editor)")
```

<a id="sym-102722"></a>

## UAudioInsightsEditorSettings::GetSectionDescription

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 50 · function

```
FText UAudioInsightsEditorSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "AudioInsightsEditorSettings_SectionDesc", "Configure Audio Insights editor settings.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("AudioInsightsEditorSettings_SectionDesc", "Configure Audio Insights editor settings.")
```

<a id="sym-102723"></a>

## UAudioInsightsEditorSettings::PostInitProperties

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 55 · function

```
void UAudioInsightsEditorSettings::PostInitProperties()
```

AST · строки 55–83

```
57 Вызывает Super::PostInitProperties()
59 Записывает в OnRequestReadEventLogSettingsHandle значение FAudioEventLogSettings::OnRequestReadSettings.AddLambda([this](){ FAudioEventLogSettings::OnReadSettings.Broadcast(EventLogSettings); })
60 Записывает в OnRequestWriteEventLogSettingsHandle значение FAudioEventLogSettings::OnRequestWriteSettings.AddLambda([this]() { FAudioEventLogSettings::OnWriteSettings.Broadcast(EventLogSettings); SaveConfig(); })
66 Записывает в OnRequestReadSoundDashboardSettingsHandle значение FSoundDashboardSettings::OnRequestReadSettings.AddLambda([this](){ FSoundDashboardSettings::OnReadSettings.Broadcast(SoundDashboardSettings); })
67 Записывает в OnRequestWriteSoundDashboardSettingsHandle значение FSoundDashboardSettings::OnRequestWriteSettings.AddLambda([this]() { FSoundDashboardSettings::OnWriteSettings.Broadcast(SoundDashboardSettings); SaveConfig(); })
73 Записывает в OnRequestReadSignalFlowSettingsHandle значение FSignalFlowSettings::OnRequestReadSettings.AddLambda([this]() { FSignalFlowSettings::OnReadSettings.Broadcast(SignalFlowSettings); })
78 Записывает в OnRequestWriteSignalFlowSettingsHandle значение FSignalFlowSettings::OnRequestWriteSettings.AddLambda([this]() { FSignalFlowSettings::OnWriteSettings.Broadcast(SignalFlowSettings); SaveConfig(); })
```

<a id="sym-102724"></a>

## UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0102

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 59 · function

```
UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0102()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Вызывает FAudioEventLogSettings::OnReadSettings.Broadcast(EventLogSettings)
```

<a id="sym-102725"></a>

## UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0202

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 61 · function

```
UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0202()
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [this]
62 Вызывает FAudioEventLogSettings::OnWriteSettings.Broadcast(EventLogSettings)
63 Вызывает SaveConfig()
```

<a id="sym-102726"></a>

## UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0302

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 66 · function

```
UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0302()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Вызывает FSoundDashboardSettings::OnReadSettings.Broadcast(SoundDashboardSettings)
```

<a id="sym-102727"></a>

## UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0402

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 68 · function

```
UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0402()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — [this]
69 Вызывает FSoundDashboardSettings::OnWriteSettings.Broadcast(SoundDashboardSettings)
70 Вызывает SaveConfig()
```

<a id="sym-102728"></a>

## UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0502

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 74 · function

```
UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0502()
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this]
75 Вызывает FSignalFlowSettings::OnReadSettings.Broadcast(SignalFlowSettings)
```

<a id="sym-102729"></a>

## UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0602

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 79 · function

```
UAudioInsightsEditorSettings::PostInitProperties::__anon3b6ea5df0602()
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — [this]
80 Вызывает FSignalFlowSettings::OnWriteSettings.Broadcast(SignalFlowSettings)
81 Вызывает SaveConfig()
```

<a id="sym-102730"></a>

## UAudioInsightsEditorSettings::BeginDestroy

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 85 · function

```
void UAudioInsightsEditorSettings::BeginDestroy()
```

AST · строки 85–97

```
87 Вызывает Super::BeginDestroy()
89 Вызывает FAudioEventLogSettings::OnRequestReadSettings.Remove(OnRequestReadEventLogSettingsHandle)
90 Вызывает FAudioEventLogSettings::OnRequestWriteSettings.Remove(OnRequestWriteEventLogSettingsHandle)
92 Вызывает FSoundDashboardSettings::OnRequestReadSettings.Remove(OnRequestReadSoundDashboardSettingsHandle)
93 Вызывает FSoundDashboardSettings::OnRequestWriteSettings.Remove(OnRequestWriteSoundDashboardSettingsHandle)
95 Вызывает FSignalFlowSettings::OnRequestReadSettings.Remove(OnRequestReadSignalFlowSettingsHandle)
96 Вызывает FSignalFlowSettings::OnRequestWriteSettings.Remove(OnRequestWriteSignalFlowSettingsHandle)
```

<a id="sym-102731"></a>

## UAudioInsightsEditorSettings::PostEditChangeChainProperty

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 99 · function

```
void UAudioInsightsEditorSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 99–137

```
101 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
103 Если (PropertyChangedEvent.Property == nullptr)
105   Завершает вызов без значения
108 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ActiveMemberNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode();
110 Если (ActiveMemberNode == nullptr || ActiveMemberNode->GetValue() == nullptr)
112   Завершает вызов без значения
115 Если (ActiveMemberNode->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UAudioInsightsEditorSettings, bOnlyTraceAudioChannels))
117   Вызывает OnOnlyTraceAudioChannelsPropertyChanged.Broadcast(bOnlyTraceAudioChannels)
120 Если (ActiveMemberNode->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UAudioInsightsEditorSettings, EventLogSettings))
122   Если (VerifyEventLogInput(*ActiveMemberNode, PropertyChangedEvent))
124     Вызывает FAudioEventLogSettings::OnReadSettings.Broadcast(EventLogSettings)
128 Если (ActiveMemberNode->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UAudioInsightsEditorSettings, SoundDashboardSettings))
130   Вызывает FSoundDashboardSettings::OnReadSettings.Broadcast(SoundDashboardSettings)
133 Если (ActiveMemberNode->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(UAudioInsightsEditorSettings, SignalFlowSettings))
135   Вызывает FSignalFlowSettings::OnReadSettings.Broadcast(SignalFlowSettings)
```

<a id="sym-102732"></a>

## UAudioInsightsEditorSettings::PostEditUndo

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 139 · function

```
void UAudioInsightsEditorSettings::PostEditUndo()
```

AST · строки 139–146

```
141 Вызывает Super::PostEditUndo()
143 Вызывает FAudioEventLogSettings::OnReadSettings.Broadcast(EventLogSettings)
144 Вызывает FSoundDashboardSettings::OnReadSettings.Broadcast(SoundDashboardSettings)
145 Вызывает FSignalFlowSettings::OnReadSettings.Broadcast(SignalFlowSettings)
```

<a id="sym-102733"></a>

## UAudioInsightsEditorSettings::VerifyEventLogInput

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 148 · function

```
bool UAudioInsightsEditorSettings::VerifyEventLogInput(const TDoubleLinkedList<FProperty * >::TDoubleLinkedListNode & ActiveMemberNode,FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 148–182

```
150 Вызывает check(ActiveMemberNode.GetValue() != nullptr)
152 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* CustomCategoryNode = ActiveMemberNode.GetNextNode();
154 Если (CustomCategoryNode == nullptr || CustomCategoryNode->GetValue() == nullptr || CustomCategoryNode->GetValue()->GetFName() != GET_MEMBER_NAME_CHECKED(FAudioEventLogSettings, CustomCategoriesToEvents))
159   Возвращает true
162 Если ((PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayRemove) || (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayClear))
167   Вызывает RefreshEventFilter()
168   Возвращает true
171 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* CustomEventsNode = CustomCategoryNode->GetNextNode();
172 Если (CustomEventsNode && CustomEventsNode->GetValue() && CustomEventsNode->GetValue()->GetFName() == GET_MEMBER_NAME_CHECKED(FAudioEventLogCustomEvents, EventNames))
176   Возвращает VerifyCustomEventNameEdit(PropertyChangedEvent, CastField<FMapProperty>(CustomCategoryNode->GetValue()), CastField<FSetProperty>(CustomEventsNode->GetValue()))
178 Иначе
180   Возвращает VerifyCategoryEdit()
```

<a id="sym-102734"></a>

## UAudioInsightsEditorSettings::RefreshEventFilter

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 184 · function

```
void UAudioInsightsEditorSettings::RefreshEventFilter()
```

AST · строки 184–227

```
187 Объявляет — TArray<FString> FiltersToRemove;
189 Цикл — for (TSet<FString>::TConstIterator It = EventLogSettings.EventFilters.CreateConstIterator(); It; ++It)
191   Объявляет — bool bFoundMatch = false;
194   Перебор — for (const auto& [FilterCategory, CustomEvents] : EventLogSettings.CustomCategoriesToEvents)
196     Если (CustomEvents.EventNames.Contains(*It))
198       Записывает в bFoundMatch значение true
199       Выходит из ближайшего цикла или switch — break;
203   Если (!bFoundMatch)
206     Перебор — for (const auto& [FilterCategory, InBuiltEvents] : InBuiltAudioLogEventTypes)
208       Если (InBuiltEvents.Contains(*It))
210         Записывает в bFoundMatch значение true
211         Выходит из ближайшего цикла или switch — break;
216   Если (!bFoundMatch)
219     Вызывает FiltersToRemove.Add(*It)
223 Перебор — for (const FString& FilterToRemove : FiltersToRemove)
225   Вызывает EventLogSettings.EventFilters.Remove(FilterToRemove)
```

<a id="sym-102735"></a>

## UAudioInsightsEditorSettings::VerifyCategoryEdit

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 229 · function

```
bool UAudioInsightsEditorSettings::VerifyCategoryEdit()
```

AST · строки 229–257

```
231 Объявляет — using namespace AudioInsightsEditorSettingsPrivate;
235 Объявляет — const FString EmptyCategoryName = FString();
236 Если (FAudioEventLogCustomEvents* Events = EventLogSettings.CustomCategoriesToEvents.Find(EmptyCategoryName))
239   Объявляет — const FString NewCategoryName = CreateUniqueName(TEXT("New Category"), [this](const FString& NameToCheck) { return !EventLogSettings.CustomCategoriesToEvents.Contains(NameToCheck); });
245   Вызывает ensureMsgf(!NewCategoryName.IsEmpty(), TEXT("Failed to create a unique name for edited custom Audio Event Log category"))
246   Если (NewCategoryName.IsEmpty())
248     Возвращает false
252   Вызывает EventLogSettings.CustomCategoriesToEvents.Add(NewCategoryName, MoveTemp(*Events))
253   Вызывает EventLogSettings.CustomCategoriesToEvents.Remove(EmptyCategoryName)
256 Возвращает true
```

<a id="sym-102736"></a>

## UAudioInsightsEditorSettings::VerifyCategoryEdit::__anon3b6ea5df0702

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 240 · function

```
UAudioInsightsEditorSettings::VerifyCategoryEdit::__anon3b6ea5df0702(const FString& NameToCheck)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this]
241 Возвращает !EventLogSettings.CustomCategoriesToEvents.Contains(NameToCheck)
```

<a id="sym-102737"></a>

## UAudioInsightsEditorSettings::VerifyCustomEventNameEdit

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 259 · function

```
bool UAudioInsightsEditorSettings::VerifyCustomEventNameEdit(const FPropertyChangedChainEvent & PropertyChangedEvent,const FMapProperty * CategoryToEventMapProperty,const FSetProperty * EventNamesSetProperty)
```

AST · строки 259–317

```
261 Объявляет — using namespace AudioInsightsEditorSettingsPrivate;
267 Объявляет — FString* EditedCategoryName = GetEditedCategoryKey(PropertyChangedEvent, CategoryToEventMapProperty);
268 Если (EditedCategoryName == nullptr)
270   Возвращает false
273 Объявляет — FAudioEventLogCustomEvents* Events = EventLogSettings.CustomCategoriesToEvents.Find(*EditedCategoryName);
274 Если (Events == nullptr)
276   Вызывает UE_LOGF(LogAudioInsights, Warning, "Could not find category with name %ls in EventLogSettings.CustomCategoriesToEvents", **EditedCategoryName)
277   Возвращает false
280 Объявляет — const EditedEvent EditedEvent = GetEditedEvent(PropertyChangedEvent, EventNamesSetProperty, *Events);
281 Если (EditedEvent.EventName == nullptr)
283   Возвращает false
287 Если (EditedEvent.EventName->IsEmpty() || !IsEventNameUnique(*EditedEvent.EventName, *EditedCategoryName, EditedEvent.LogicalIndex))
289   Объявляет — const FString NewEventName = CreateUniqueName(EditedEvent.EventName->IsEmpty() ? TEXT("New Event") : *EditedEvent.EventName, [this, &EditedCategoryName, &EditedEvent](const FString& NameToCheck) { return IsEventNameUnique(NameToCheck, *EditedCategoryName, EditedEvent.LogicalIndex); });
296   Вызывает ensureMsgf(!NewEventName.IsEmpty(), TEXT("Failed to create a unique name for edited custom Audio Event Log event"))
297   Если (NewEventName.IsEmpty())
299     Возвращает false
302   Если (!EditedEvent.EventName->IsEmpty())
304     Объявляет — static const FTextFormat SubTextFormat = FTextFormat::FromString(TEXT("{0} {1}"));
305     Объявляет — const FText SubText = FText::Format(SubTextFormat, LOCTEXT("AudioInsightsEditorSettings_DuplicateCustomNameSubtext", "Duplicate names are not allowed. The event name has been changed to : "), FText::FromString(NewEventName));
308     Вызывает ShowNotification(LOCTEXT("AudioInsightsEditorSettings_DuplicateCustomName", "Event name already exists in the Event Log."), SubText)
312   Вызывает Events->EventNames.Remove(*EditedEvent.EventName)
313   Вызывает Events->EventNames.Add(NewEventName)
316 Возвращает true
```

<a id="sym-102738"></a>

## UAudioInsightsEditorSettings::VerifyCustomEventNameEdit::__anon3b6ea5df0802

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 291 · function

```
UAudioInsightsEditorSettings::VerifyCustomEventNameEdit::__anon3b6ea5df0802(const FString& NameToCheck)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [this, &EditedCategoryName, &EditedEvent]
292 Возвращает IsEventNameUnique(NameToCheck, *EditedCategoryName, EditedEvent.LogicalIndex)
```

<a id="sym-102739"></a>

## UAudioInsightsEditorSettings::GetEditedCategoryKey

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 319 · function

```
FString * UAudioInsightsEditorSettings::GetEditedCategoryKey(const FPropertyChangedChainEvent & PropertyChangedEvent,const FMapProperty * CategoryToEventMapProperty) const
```

AST · строки 319–341

```
321 Вызывает ensureMsgf(CategoryToEventMapProperty, TEXT("Invalid FMapProperty* CategoryToEventMapProperty passed in"))
322 Если (CategoryToEventMapProperty == nullptr)
324   Возвращает nullptr
328 Объявляет — FScriptMapHelper MapHelper(CategoryToEventMapProperty, CategoryToEventMapProperty->ContainerPtrToValuePtr<void>(&EventLogSettings));
329 Объявляет — const int32 ContainerIndex = PropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_CHECKED(FAudioEventLogSettings, CustomCategoriesToEvents).ToString());
330 Объявляет — const int32 MapIndex = MapHelper.FindInternalIndex(ContainerIndex);
332 Если (!MapHelper.IsValidIndex(MapIndex))
334   Вызывает UE_LOGF(LogAudioInsights, Warning, "Detected invalid index in CustomCategoriesToEvents TMap when trying to validate custom event log edit")
335   Возвращает nullptr
338 Объявляет — FString* EditedCategoryName = reinterpret_cast<FString*>(MapHelper.GetKeyPtr(MapIndex));
339 Вызывает ensure(EditedCategoryName)
340 Возвращает EditedCategoryName
```

<a id="sym-102740"></a>

## UAudioInsightsEditorSettings::GetEditedEvent

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 343 · function

```
UAudioInsightsEditorSettings::EditedEvent UAudioInsightsEditorSettings::GetEditedEvent(const FPropertyChangedChainEvent & PropertyChangedEvent,const FSetProperty * EditedEventsSetProperty,const FAudioEventLogCustomEvents & Events) const
```

AST · строки 343–391

```
345 Вызывает ensureMsgf(EditedEventsSetProperty, TEXT("Invalid FSetProperty* EditedEventsSetProperty passed in"))
346 Если (EditedEventsSetProperty == nullptr)
348   Возвращает { nullptr }
351 Объявляет — FScriptSetHelper SetHelper(EditedEventsSetProperty, EditedEventsSetProperty->ContainerPtrToValuePtr<void>(&Events));
353 Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayAdd)
357   Цикл — for (FScriptSetHelper::FIterator Iterator = SetHelper.CreateIterator(); Iterator; ++Iterator)
359     Объявляет — FString* EventName = reinterpret_cast<FString*>(SetHelper.GetElementPtr(Iterator));
360     Вызывает ensure(EventName)
362     Если (EventName && EventName->IsEmpty())
364       Возвращает { EventName, Iterator.GetLogicalIndex() }
368   Вызывает UE_LOGF(LogAudioInsights, Warning, "Could not locate newly added event name element in EventNames set")
369   Возвращает { nullptr }
371 Иначе
373   Объявляет — const int32 EditedEventIndex = PropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_CHECKED(FAudioEventLogCustomEvents, EventNames).ToString());
374   Объявляет — const int32 SetIndex = SetHelper.FindInternalIndex(EditedEventIndex);
375   Если (!SetHelper.IsValidIndex(SetIndex))
377     Вызывает UE_LOGF(LogAudioInsights, Warning, "Detected invalid index in EventNames TSet when trying to validate custom event log edit")
378     Возвращает { nullptr }
381   Объявляет — FString* EventName = reinterpret_cast<FString*>(SetHelper.GetElementPtr(SetIndex));
382   Вызывает ensure(EventName)
384   Если (EventName)
386     Возвращает { EventName, EditedEventIndex }
390 Возвращает { nullptr }
```

<a id="sym-102741"></a>

## UAudioInsightsEditorSettings::IsEventNameUnique

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 393 · function

```
bool UAudioInsightsEditorSettings::IsEventNameUnique(const FString & EditedEventName,const FString & EditedFilterCategory,const int32 EditedLogicalIndex) const
```

AST · строки 393–432

```
395 Если (EditedEventName.IsEmpty() || EditedFilterCategory.IsEmpty() || EditedLogicalIndex == INDEX_NONE)
397   Возвращает false
401 Перебор — for (const auto& [FilterCategory, CustomEvents] : EventLogSettings.CustomCategoriesToEvents)
403   Если (CustomEvents.EventNames.Contains(EditedEventName))
405     Если (EditedFilterCategory == FilterCategory)
407       Объявляет — const int32 FoundEventIndex = CustomEvents.EventNames.Array().IndexOfByKey(EditedEventName);
408       Если (FoundEventIndex != INDEX_NONE && FoundEventIndex == EditedLogicalIndex)
411         Переходит к следующей итерации — continue;
416     Возвращает false
421 Перебор — for (const auto& [FilterCategory, InBuiltEvents] : InBuiltAudioLogEventTypes)
423   Если (InBuiltEvents.Contains(EditedEventName))
427     Возвращает false
431 Возвращает true
```

<a id="sym-102742"></a>

## UAudioInsightsEditorSettings::ShowNotification

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsEditorSettings.cpp, строка 434 · function

```
void UAudioInsightsEditorSettings::ShowNotification(const FText & TitleText,const FText & SubText) const
```

AST · строки 434–445

```
437 Объявляет — FNotificationInfo Info(TitleText);
439 Записывает в Info.SubText значение SubText
440 Записывает в Info.bFireAndForget значение true
441 Записывает в Info.FadeOutDuration значение 1.0f
442 Записывает в Info.ExpireDuration значение 4.0f
444 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-102743"></a>

## FAudioInsightsPluginTemplateDescription::FAudioInsightsPluginTemplateDescription

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsPluginTemplate.cpp, строка 7 · function

```
FAudioInsightsPluginTemplateDescription::FAudioInsightsPluginTemplateDescription(FText InName,FText InDescription,FString InOnDiskPath)
```

AST · строки 7–10

```
8 Инициализирует — : FPluginTemplateDescription(InName, InDescription, InOnDiskPath, /*bCanContainContent=*/ true, EHostType::EditorAndProgram)
9 Пустое тело функции.
```

<a id="sym-102744"></a>

## FAudioInsightsPluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsPluginTemplate.cpp, строка 12 · function

```
void FAudioInsightsPluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected(FText & OutPluginNameText)
```

AST · строки 12–15

```
14 Записывает в OutPluginNameText значение FText::FromString("AudioInsightsTemplate")
```

<a id="sym-102745"></a>

## FAudioInsightsPluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsPluginTemplate.cpp, строка 17 · function

```
void FAudioInsightsPluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected(FText & OutPluginNameText)
```

AST · строки 17–20

```
19 Записывает в OutPluginNameText значение FText::GetEmpty()
```

<a id="sym-102746"></a>

## FAudioInsightsPluginTemplateDescription::CustomizeDescriptorBeforeCreation

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsPluginTemplate.cpp, строка 22 · function

```
void FAudioInsightsPluginTemplateDescription::CustomizeDescriptorBeforeCreation(FPluginDescriptor & Descriptor)
```

AST · строки 22–29

```
24 Объявляет — FPluginReferenceDescriptor& NewPluginRefDesc = Descriptor.Plugins.AddDefaulted_GetRef();
26 Записывает в NewPluginRefDesc.Name значение "AudioInsights"
27 Записывает в NewPluginRefDesc.bEnabled значение true
28 Записывает в NewPluginRefDesc.bOptional значение false
```

<a id="sym-102747"></a>

## FAudioInsightsPluginTemplateDescription::FAudioInsightsPluginTemplateDescription

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsPluginTemplate.h, строка 14 · prototype

```
UE_API FAudioInsightsPluginTemplateDescription::FAudioInsightsPluginTemplateDescription(FText InName,FText InDescription,FString InOnDiskPath)
```

[Разбор связанной реализации](symbols-0103.md#sym-102743)

<a id="sym-102748"></a>

## FAudioInsightsPluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsPluginTemplate.h, строка 17 · prototype

```
UE_API void FAudioInsightsPluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected(FText & OutPluginNameText)
```

[Разбор связанной реализации](symbols-0103.md#sym-102744)

Комментарий исходника

```
FPluginTemplateDescription overrides
```

<a id="sym-102749"></a>

## FAudioInsightsPluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsPluginTemplate.h, строка 18 · prototype

```
UE_API void FAudioInsightsPluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected(FText & OutPluginNameText)
```

[Разбор связанной реализации](symbols-0103.md#sym-102745)

<a id="sym-102750"></a>

## FAudioInsightsPluginTemplateDescription::CustomizeDescriptorBeforeCreation

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/AudioInsightsPluginTemplate.h, строка 19 · prototype

```
UE_API void FAudioInsightsPluginTemplateDescription::CustomizeDescriptorBeforeCreation(FPluginDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-0103.md#sym-102746)

<a id="sym-102751"></a>

## IAudioInsightsEditorModule::GetTraceModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/IAudioInsightsEditorModule.cpp, строка 7 · function

```
IAudioInsightsTraceModule & IAudioInsightsEditorModule::GetTraceModule()
```

Границы Ctags · строки 7–11

```
9 Объявляет — IAudioInsightsEditorModule& AudioInsightsModule = static_cast<IAudioInsightsEditorModule&>(UE::Audio::Insights::FAudioInsightsEditorModule::GetChecked());
10 Возвращает AudioInsightsModule.GetTraceModule()
```

<a id="sym-102752"></a>

## IAudioInsightsEditorModule::IsModuleLoaded

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/IAudioInsightsEditorModule.cpp, строка 13 · function

```
bool IAudioInsightsEditorModule::IsModuleLoaded()
```

Возвращает результат UE::Audio::Insights::FAudioInsightsEditorModule::IsModuleLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает UE::Audio::Insights::FAudioInsightsEditorModule::IsModuleLoaded()
```

<a id="sym-102753"></a>

## IAudioInsightsEditorModule::GetChecked

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/IAudioInsightsEditorModule.cpp, строка 18 · function

```
IAudioInsightsEditorModule & IAudioInsightsEditorModule::GetChecked()
```

Границы Ctags · строки 18–21

```
20 Возвращает static_cast<IAudioInsightsEditorModule&>(UE::Audio::Insights::FAudioInsightsEditorModule::GetChecked())
```

<a id="sym-102754"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.cpp, строка 18 · function

```
FName UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetName() const
```

AST · строки 18–21

```
20 Возвращает "AudioAnalyzerRack"
```

<a id="sym-102755"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.cpp, строка 23 · function

```
FText UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_DashboardsAnalyzerRackTab_DisplayName", "Analyzers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AudioDashboard_DashboardsAnalyzerRackTab_DisplayName", "Analyzers")
```

<a id="sym-102756"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.cpp, строка 28 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 28–31

```
30 Возвращает EDefaultDashboardTabStack::AudioAnalyzerRack
```

<a id="sym-102757"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.cpp, строка 33 · function

```
FSlateIcon UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetIcon() const
```

AST · строки 33–36

```
35 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon")
```

<a id="sym-102758"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 38–66

```
41 Если (TWeakObjectPtr<UAudioSettings> AudioSettings = GetMutableDefault<UAudioSettings>(); AudioSettings.IsValid())
44   Записывает в MainSubmix значение Cast<USoundSubmix>(AudioSettings->MasterSubmix.ResolveObject())
46   Если (MainSubmix)
48     Записывает в SubmixAudioAnalyzerRack значение MakeShared<FSubmixAudioAnalyzerRack>(MainSubmix)
50     Объявляет — TSharedPtr<FEditorDashboardFactory> DashboardFactory = FAudioInsightsEditorModule::GetChecked().GetDashboardFactory();
51     Если (DashboardFactory.IsValid())
53       Вызывает DashboardFactory->OnActiveAudioDeviceChanged.RemoveAll(this)
54       Вызывает DashboardFactory->OnActiveAudioDeviceChanged.AddSP(this, &FAudioAnalyzerRackDashboardViewFactory::HandleOnActiveAudioDeviceChanged)
59 Если (!SubmixAudioAnalyzerRack.IsValid())
61   Возвращает SNew(SColorBlock) .Color(FSlateStyle::Get().GetColor("AudioInsights.Analyzers.BackgroundColor"))
65 Возвращает SubmixAudioAnalyzerRack->MakeWidget(OwnerTab, SpawnTabArgs)
```

<a id="sym-102759"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::HandleOnActiveAudioDeviceChanged

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.cpp, строка 68 · function

```
void UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::HandleOnActiveAudioDeviceChanged()
```

AST · строки 68–74

```
70 Если (SubmixAudioAnalyzerRack.IsValid())
72   Вызывает SubmixAudioAnalyzerRack->RebuildAudioAnalyzerRack(MainSubmix)
```

<a id="sym-102760"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.h, строка 16 · prototype

```
FName UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102754)

<a id="sym-102761"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.h, строка 17 · prototype

```
FText UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102755)

<a id="sym-102762"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.h, строка 18 · prototype

```
EDefaultDashboardTabStack UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102756)

<a id="sym-102763"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.h, строка 19 · prototype

```
FSlateIcon UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102757)

<a id="sym-102764"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0103.md#sym-102758)

<a id="sym-102765"></a>

## UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::HandleOnActiveAudioDeviceChanged

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/AudioAnalyzerRackDashboardViewFactory.h, строка 23 · prototype

```
void UE::Audio::Insights::FAudioAnalyzerRackDashboardViewFactory::HandleOnActiveAudioDeviceChanged()
```

[Разбор связанной реализации](symbols-0103.md#sym-102759)

<a id="sym-102766"></a>

## UE::Audio::Insights::SDetailsDashboardWindow::Construct

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 24 · function

```
void UE::Audio::Insights::SDetailsDashboardWindow::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 24–28

```
26 Записывает в CommandList значение InCommandList
27 Вызывает SOverlay::Construct(SOverlay::FArguments())
```

<a id="sym-102767"></a>

## UE::Audio::Insights::SDetailsDashboardWindow::OnKeyDown

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 30 · function

```
FReply UE::Audio::Insights::SDetailsDashboardWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 30–38

```
32 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
34   Возвращает FReply::Handled()
37 Возвращает SOverlay::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-102768"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 40 · function

```
FName UE::Audio::Insights::FDetailsDashboardViewFactory::GetName() const
```

AST · строки 40–43

```
42 Возвращает "Details"
```

<a id="sym-102769"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 45 · function

```
FText UE::Audio::Insights::FDetailsDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_DetailsTab_DisplayName", "Details". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("AudioDashboard_DetailsTab_DisplayName", "Details")
```

<a id="sym-102770"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 50 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FDetailsDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 50–53

```
52 Возвращает EDefaultDashboardTabStack::Log
```

<a id="sym-102771"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 55 · function

```
FSlateIcon UE::Audio::Insights::FDetailsDashboardViewFactory::GetIcon() const
```

AST · строки 55–58

```
57 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Details")
```

<a id="sym-102772"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 60 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FDetailsDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 60–78

```
62 Если (!CommandList.IsValid())
64   Вызывает BindCommands()
67 Если (!DashboardWidget.IsValid())
69   Записывает в DashboardWidget значение CreateDetailsViewWidget()
72 Если (!AssetSelectionChangedHandle.IsValid())
74   Вызывает BindOnAssetChangedDelegate()
77 Возвращает DashboardWidget.ToSharedRef()
```

<a id="sym-102773"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::CreateAssetHeaderWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 80 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FDetailsDashboardViewFactory::CreateAssetHeaderWidget()
```

AST · строки 80–112

```
82 Возвращает SNew(SBox) .Padding(8.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SAssignNew(AssetIconImage, SImage) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(AssetNameText, STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DetailsView.ConstantTextBlockStyle")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ MakeAssetMenuBar() ] ]
```

<a id="sym-102774"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::CreateDetailsViewWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 114 · function

```
TSharedRef<SDetailsDashboardWindow> UE::Audio::Insights::FDetailsDashboardViewFactory::CreateDetailsViewWidget()
```

AST · строки 114–161

```
116 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
118 Объявляет — FDetailsViewArgs DetailsViewArgs;
119 Записывает в DetailsViewArgs.bAllowSearch значение true
120 Записывает в DetailsViewArgs.bHideSelectionTip значение true
121 Записывает в DetailsViewArgs.bShowObjectLabel значение false
123 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
125 Записывает в DetailsViewWidget значение SNew(SVerticalBox) .Visibility(EVisibility::Collapsed) + SVerticalBox::Slot() .AutoHeight() [ CreateAssetHeaderWidget() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView->AsShared() ]
140 Записывает в NoSelectionMessageWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AudioDashboard_Details_NoSelection", "Select an audio asset to view its properties.")) ]
148 Объявляет — TSharedRef<SDetailsDashboardWindow> Window = SNew(SDetailsDashboardWindow, CommandList.ToSharedRef());
150 Операция — Window->AddSlot() [ NoSelectionMessageWidget.ToSharedRef() ]
155 Операция — Window->AddSlot() [ DetailsViewWidget.ToSharedRef() ]
160 Возвращает Window
```

<a id="sym-102775"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::BindOnAssetChangedDelegate

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 163 · function

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::BindOnAssetChangedDelegate()
```

AST · строки 163–173

```
165 Объявляет — FAudioInsightsDetailsSelectionManager& SelectionManager = IAudioInsightsModule::GetChecked().GetDetailsSelectionManager();
166 Записывает в AssetSelectionChangedHandle значение SelectionManager.OnAssetSelectionChanged.AddSP(this, &FDetailsDashboardViewFactory::OnAssetSelectionChanged)
168 Объявляет — const TWeakObjectPtr<UObject> CurrentAsset = SelectionManager.GetSelectedAsset();
169 Если (CurrentAsset.IsValid())
171   Вызывает OnAssetSelectionChanged(CurrentAsset.Get())
```

<a id="sym-102776"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::OnAssetSelectionChanged

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 175 · function

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::OnAssetSelectionChanged(const TObjectPtr<UObject> InAsset)
```

AST · строки 175–204

```
177 Если (!DetailsView.IsValid() || !DetailsViewWidget.IsValid() || !NoSelectionMessageWidget.IsValid() || !DashboardWidget.IsValid() || !AssetIconImage.IsValid() || !AssetNameText.IsValid())
179   Завершает вызов без значения
182 Если (InAsset)
184   Вызывает DetailsView->SetObject(InAsset)
186   Вызывает AssetIconImage->SetImage(FSlateIconFinder::FindIconForClass(InAsset->GetClass()).GetIcon())
187   Вызывает AssetNameText->SetText(FText::FromName(InAsset->GetFName()))
188   Вызывает AssetNameText->SetToolTipText(FText::FromName(InAsset->GetFName()))
190   Вызывает DetailsViewWidget->SetVisibility(EVisibility::Visible)
191   Вызывает NoSelectionMessageWidget->SetVisibility(EVisibility::Collapsed)
193 Иначе
195   Вызывает DetailsView->SetObject(nullptr)
197   Вызывает AssetIconImage->SetImage(nullptr)
198   Вызывает AssetNameText->SetText(FText::GetEmpty())
199   Вызывает AssetNameText->SetToolTipText(FText::GetEmpty())
201   Вызывает DetailsViewWidget->SetVisibility(EVisibility::Collapsed)
202   Вызывает NoSelectionMessageWidget->SetVisibility(EVisibility::Visible)
```

<a id="sym-102777"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 206 · function

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::BindCommands()
```

AST · строки 206–215

```
208 Записывает в CommandList значение MakeShared<FUICommandList>()
209 Объявляет — const FDashboardAssetCommands& Commands = FDashboardAssetCommands::Get();
211 Вызывает CommandList->MapAction(Commands.GetOpenCommand(), FExecuteAction::CreateSP(this, &FDetailsDashboardViewFactory::OpenAsset))
212 Вызывает CommandList->MapAction(Commands.GetBrowserSyncCommand(), FExecuteAction::CreateSP(this, &FDetailsDashboardViewFactory::BrowseToAsset))
213 Вызывает CommandList->MapAction(Commands.GetSaveCommand(), FExecuteAction::CreateSP(this, &FDetailsDashboardViewFactory::SaveAsset), FCanExecuteAction::CreateSP(this, &FDetailsDashboardViewFactory::CanSaveAsset))
214 Вызывает CommandList->MapAction(Commands.GetSaveAllCommand(), FExecuteAction::CreateSP(this, &FDetailsDashboardViewFactory::SaveAllAssets))
```

<a id="sym-102778"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::MakeAssetMenuBar

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 217 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FDetailsDashboardViewFactory::MakeAssetMenuBar() const
```

AST · строки 217–243

```
219 Объявляет — const FDashboardAssetCommands& Commands = FDashboardAssetCommands::Get();
221 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
222 Вызывает Commands.AddAssetCommands(ToolbarBuilder)
224 Вызывает ToolbarBuilder.AddToolBarButton( Commands.GetSaveCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::Create([]() { return FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset"); }), "Save" )
233 Вызывает ToolbarBuilder.AddToolBarButton( Commands.GetSaveAllCommand(), NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::Create([]() { return FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.SaveAll"); }), "SaveAll" )
242 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-102779"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::MakeAssetMenuBar::__anondffe178a0102

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 229 · function

```
UE::Audio::Insights::FDetailsDashboardViewFactory::MakeAssetMenuBar::__anondffe178a0102()
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — []
229 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset")
```

<a id="sym-102780"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::MakeAssetMenuBar::__anondffe178a0202

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 238 · function

```
UE::Audio::Insights::FDetailsDashboardViewFactory::MakeAssetMenuBar::__anondffe178a0202()
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — []
238 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.SaveAll")
```

<a id="sym-102781"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetSelectedEditableAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 245 · function

```
TObjectPtr<UObject> UE::Audio::Insights::FDetailsDashboardViewFactory::GetSelectedEditableAsset() const
```

AST · строки 245–256

```
247 Объявляет — const FAudioInsightsDetailsSelectionManager& SelectionManager = IAudioInsightsModule::GetChecked().GetDetailsSelectionManager();
248 Объявляет — const TWeakObjectPtr<UObject> Asset = SelectionManager.GetSelectedAsset();
250 Если (Asset.IsValid() && Asset->IsAsset())
252   Возвращает Asset.Get()
255 Возвращает nullptr
```

<a id="sym-102782"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::OpenAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 258 · function

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::OpenAsset() const
```

AST · строки 258–276

```
260 Если (GEditor == nullptr)
262   Завершает вызов без значения
265 Объявляет — const TObjectPtr<UObject> Asset = GetSelectedEditableAsset();
266 Если (Asset == nullptr)
268   Завершает вызов без значения
271 Объявляет — const TObjectPtr<UAssetEditorSubsystem> AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
272 Если (AssetSubsystem)
274   Вызывает AssetSubsystem->OpenEditorForAsset(Asset)
```

<a id="sym-102783"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::BrowseToAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 278 · function

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::BrowseToAsset() const
```

AST · строки 278–292

```
280 Если (GEditor == nullptr)
282   Завершает вызов без значения
285 Объявляет — const TObjectPtr<UObject> Asset = GetSelectedEditableAsset();
286 Если (Asset == nullptr)
288   Завершает вызов без значения
291 Вызывает GEditor->SyncBrowserToObject(Asset)
```

<a id="sym-102784"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::SaveAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 294 · function

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::SaveAsset() const
```

AST · строки 294–308

```
296 Объявляет — UPackage* const Package = GetAssetPackage();
297 Если (Package == nullptr || !Package->IsDirty())
299   Завершает вызов без значения
302 Объявляет — TArray<UPackage*> PackagesToSave;
303 Вызывает PackagesToSave.Add(Package)
305 Объявляет — constexpr bool bCheckDirty = true;
306 Объявляет — constexpr bool bPromptToSave = false;
307 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave)
```

<a id="sym-102785"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::SaveAllAssets

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 310 · function

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::SaveAllAssets() const
```

AST · строки 310–318

```
312 Объявляет — constexpr bool bPromptUserToSave = true;
313 Объявляет — constexpr bool bSaveMapPackages = false;
314 Объявляет — constexpr bool bSaveContentPackages = true;
315 Объявляет — constexpr bool bFastSave = false;
317 Вызывает FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave)
```

<a id="sym-102786"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::CanSaveAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 320 · function

```
bool UE::Audio::Insights::FDetailsDashboardViewFactory::CanSaveAsset() const
```

AST · строки 320–324

```
322 Объявляет — const UPackage* const Package = GetAssetPackage();
323 Возвращает Package != nullptr && Package->IsDirty()
```

<a id="sym-102787"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetAssetPackage

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.cpp, строка 326 · function

```
UPackage * UE::Audio::Insights::FDetailsDashboardViewFactory::GetAssetPackage() const
```

AST · строки 326–335

```
328 Объявляет — const TObjectPtr<UObject> Asset = GetSelectedEditableAsset();
329 Если (Asset == nullptr)
331   Возвращает nullptr
334 Возвращает Asset->GetOutermost()
```

<a id="sym-102788"></a>

## UE::Audio::Insights::SDetailsDashboardWindow::SLATE_BEGIN_ARGS

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 22 · function

```
UE::Audio::Insights::SDetailsDashboardWindow::SLATE_BEGIN_ARGS(SDetailsDashboardWindow)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-102789"></a>

## UE::Audio::Insights::SDetailsDashboardWindow::SLATE_END_ARGS

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 23 · prototype

```
UE::Audio::Insights::SDetailsDashboardWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-102790"></a>

## UE::Audio::Insights::SDetailsDashboardWindow::OnKeyDown

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 27 · prototype

```
FReply UE::Audio::Insights::SDetailsDashboardWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0103.md#sym-102767)

<a id="sym-102791"></a>

## UE::Audio::Insights::SDetailsDashboardWindow::SupportsKeyboardFocus

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 28 · function

```
bool UE::Audio::Insights::SDetailsDashboardWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-102792"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::FDetailsDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 37 · prototype

```
UE::Audio::Insights::FDetailsDashboardViewFactory::FDetailsDashboardViewFactory()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102793"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::~FDetailsDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 38 · prototype

```
UE::Audio::Insights::FDetailsDashboardViewFactory::~FDetailsDashboardViewFactory()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102794"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 40 · prototype

```
FName UE::Audio::Insights::FDetailsDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102768)

<a id="sym-102795"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 41 · prototype

```
FText UE::Audio::Insights::FDetailsDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102769)

<a id="sym-102796"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 42 · prototype

```
EDefaultDashboardTabStack UE::Audio::Insights::FDetailsDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102770)

<a id="sym-102797"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 43 · prototype

```
FSlateIcon UE::Audio::Insights::FDetailsDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102771)

<a id="sym-102798"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDetailsDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0103.md#sym-102772)

<a id="sym-102799"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::CreateAssetHeaderWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 47 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDetailsDashboardViewFactory::CreateAssetHeaderWidget()
```

[Разбор связанной реализации](symbols-0103.md#sym-102773)

<a id="sym-102800"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::CreateDetailsViewWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 48 · prototype

```
TSharedRef<SDetailsDashboardWindow> UE::Audio::Insights::FDetailsDashboardViewFactory::CreateDetailsViewWidget()
```

[Разбор связанной реализации](symbols-0103.md#sym-102774)

<a id="sym-102801"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::BindCommands

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 49 · prototype

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::BindCommands()
```

[Разбор связанной реализации](symbols-0103.md#sym-102777)

<a id="sym-102802"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::BindOnAssetChangedDelegate

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 50 · prototype

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::BindOnAssetChangedDelegate()
```

[Разбор связанной реализации](symbols-0103.md#sym-102775)

<a id="sym-102803"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::OnAssetSelectionChanged

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 52 · prototype

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::OnAssetSelectionChanged(const TObjectPtr<UObject> InAsset)
```

[Разбор связанной реализации](symbols-0103.md#sym-102776)

<a id="sym-102804"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::MakeAssetMenuBar

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::Audio::Insights::FDetailsDashboardViewFactory::MakeAssetMenuBar() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102778)

<a id="sym-102805"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetSelectedEditableAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 55 · prototype

```
TObjectPtr<UObject> UE::Audio::Insights::FDetailsDashboardViewFactory::GetSelectedEditableAsset() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102781)

<a id="sym-102806"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::OpenAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 57 · prototype

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::OpenAsset() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102782)

<a id="sym-102807"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::BrowseToAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 58 · prototype

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::BrowseToAsset() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102783)

<a id="sym-102808"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::SaveAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 59 · prototype

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::SaveAsset() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102784)

<a id="sym-102809"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::SaveAllAssets

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 60 · prototype

```
void UE::Audio::Insights::FDetailsDashboardViewFactory::SaveAllAssets() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102785)

<a id="sym-102810"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::CanSaveAsset

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 61 · prototype

```
bool UE::Audio::Insights::FDetailsDashboardViewFactory::CanSaveAsset() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102786)

<a id="sym-102811"></a>

## UE::Audio::Insights::FDetailsDashboardViewFactory::GetAssetPackage

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/DetailsDashboardViewFactory.h, строка 62 · prototype

```
UPackage * UE::Audio::Insights::FDetailsDashboardViewFactory::GetAssetPackage() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102787)

<a id="sym-102812"></a>

## UE::Audio::Insights::FSoundAttenuationVisualizer::FSoundAttenuationVisualizer

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/SoundAttenuationVisualizer.cpp, строка 11 · function

```
UE::Audio::Insights::FSoundAttenuationVisualizer::FSoundAttenuationVisualizer(const FColor & InColor)
```

AST · строки 11–15

```
12 Инициализирует — : Color(InColor)
13 Пустое тело функции.
```

<a id="sym-102813"></a>

## UE::Audio::Insights::FSoundAttenuationVisualizer::Draw

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/SoundAttenuationVisualizer.cpp, строка 17 · function

```
void UE::Audio::Insights::FSoundAttenuationVisualizer::Draw(float InDeltaTime,const FTransform & InTransform,const UObject & InObject,const UWorld & InWorld) const
```

AST · строки 17–140

```
19 Если (LastObjectId != InObject.GetUniqueID())
21   Вызывает ShapeDetailsMap.Reset()
23   Если (const USoundCue* SoundCue = Cast<const USoundCue>(&InObject))
25     Объявляет — TArray<const USoundNodeAttenuation*> AttenuationNodes;
26     Вызывает SoundCue->RecursiveFindAttenuation(SoundCue->FirstNode, AttenuationNodes)
28     Перебор — for (const USoundNodeAttenuation* Node : AttenuationNodes)
30       Если (Node)
32         Если (const FSoundAttenuationSettings* AttenuationSettingsToApply = Node->GetAttenuationSettingsToApply())
34           Вызывает AttenuationSettingsToApply->CollectAttenuationShapesForVisualization(ShapeDetailsMap)
39   Иначе
39     Если (const USoundBase* SoundBase = Cast<USoundBase>(&InObject))
41       Если (const FSoundAttenuationSettings* Settings = SoundBase->GetAttenuationSettingsToApply())
43         Вызывает Settings->CollectAttenuationShapesForVisualization(ShapeDetailsMap)
46     Иначе
48       Завершает вызов без значения
52 Записывает в LastObjectId значение InObject.GetUniqueID()
54 Перебор — for (const auto& [AttenuationShape, ShapeDetails] : ShapeDetailsMap)
56   Выбор ветви — switch (AttenuationShape)
58     Ветка EAttenuationShape::Sphere
60       Если (ShapeDetails.Falloff > 0.f)
62         Вызывает DrawDebugSphere(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents.X + ShapeDetails.Falloff, 10, Color)
63         Вызывает DrawDebugSphere(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents.X, 10, Color)
65       Иначе
67         Вызывает DrawDebugSphere(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents.X, 10, Color)
69       Выходит из ближайшего цикла или switch — break;
72     Ветка EAttenuationShape::Box
74       Если (ShapeDetails.Falloff > 0.f)
76         Вызывает DrawDebugBox(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents + FVector(ShapeDetails.Falloff), InTransform.GetRotation(), Color)
77         Вызывает DrawDebugBox(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents, InTransform.GetRotation(), Color)
79       Иначе
81         Вызывает DrawDebugBox(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents, InTransform.GetRotation(), Color)
83       Выходит из ближайшего цикла или switch — break;
86     Ветка EAttenuationShape::Capsule
88       Если (ShapeDetails.Falloff > 0.f)
90         Вызывает DrawDebugCapsule(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents.X + ShapeDetails.Falloff, ShapeDetails.Extents.Y + ShapeDetails.Falloff, InTransform.GetRotation(), Color)
91         Вызывает DrawDebugCapsule(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents.X, ShapeDetails.Extents.Y, InTransform.GetRotation(), Color)
93       Иначе
95         Вызывает DrawDebugCapsule(&InWorld, InTransform.GetTranslation(), ShapeDetails.Extents.X, ShapeDetails.Extents.Y, InTransform.GetRotation(), Color)
97       Выходит из ближайшего цикла или switch — break;
100     Ветка EAttenuationShape::Cone
102       Объявляет — const FVector Origin = InTransform.GetTranslation() - (InTransform.GetUnitAxis(EAxis::X) * ShapeDetails.ConeOffset);
104       Если (ShapeDetails.Falloff > 0.f || ShapeDetails.Extents.Z > 0.f)
106         Объявляет — const float OuterAngle = FMath::DegreesToRadians(ShapeDetails.Extents.Y + ShapeDetails.Extents.Z);
107         Объявляет — const float InnerAngle = FMath::DegreesToRadians(ShapeDetails.Extents.Y);
108         Вызывает DrawDebugCone(&InWorld, Origin, InTransform.GetUnitAxis(EAxis::X), ShapeDetails.Extents.X + ShapeDetails.Falloff + ShapeDetails.ConeOffset, OuterAngle, OuterAngle, 10, Color)
109         Вызывает DrawDebugCone(&InWorld, Origin, InTransform.GetUnitAxis(EAxis::X), ShapeDetails.Extents.X + ShapeDetails.ConeOffset, InnerAngle, InnerAngle, 10, Color)
111       Иначе
113         Объявляет — const float Angle = FMath::DegreesToRadians(ShapeDetails.Extents.Y);
114         Вызывает DrawDebugCone(&InWorld, Origin, InTransform.GetUnitAxis(EAxis::X), ShapeDetails.Extents.X + ShapeDetails.ConeOffset, Angle, Angle, 10, Color)
117       Если (!FMath::IsNearlyZero(ShapeDetails.ConeSphereRadius, UE_KINDA_SMALL_NUMBER))
119         Если (ShapeDetails.ConeSphereFalloff > 0.f)
122           Вызывает DrawDebugSphere(&InWorld, Origin, ShapeDetails.ConeSphereRadius + ShapeDetails.ConeSphereFalloff, 10, Color)
123           Вызывает DrawDebugSphere(&InWorld, Origin, ShapeDetails.ConeSphereRadius, 10, Color)
125         Иначе
127           Вызывает DrawDebugSphere(&InWorld, Origin, ShapeDetails.ConeSphereRadius, 10, Color)
131       Выходит из ближайшего цикла или switch — break;
134     Ветка default
136       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-102814"></a>

## UE::Audio::Insights::FSoundAttenuationVisualizer::FSoundAttenuationVisualizer

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/SoundAttenuationVisualizer.h, строка 14 · prototype

```
UE::Audio::Insights::FSoundAttenuationVisualizer::FSoundAttenuationVisualizer(const FColor & InColor)
```

[Разбор связанной реализации](symbols-0103.md#sym-102812)

<a id="sym-102815"></a>

## UE::Audio::Insights::FSoundAttenuationVisualizer::Draw

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/SoundAttenuationVisualizer.h, строка 15 · prototype

```
void UE::Audio::Insights::FSoundAttenuationVisualizer::Draw(float InDeltaTime,const FTransform & InTransform,const UObject & InObject,const UWorld & InWorld) const
```

[Разбор связанной реализации](symbols-0103.md#sym-102813)

<a id="sym-102816"></a>

## UE::Audio::Insights::FSoundAttenuationVisualizer::GetColor

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/SoundAttenuationVisualizer.h, строка 17 · function

```
const FColor & UE::Audio::Insights::FSoundAttenuationVisualizer::GetColor() const
```

Границы Ctags · строки 17–17

```
17 Возвращает Color
```

<a id="sym-102817"></a>

## UE::Audio::Insights::FViewportDashboardViewFactory::GetName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/ViewportDashboardViewFactory.h, строка 18 · function

```
FName UE::Audio::Insights::FViewportDashboardViewFactory::GetName() const
```

AST · строки 18–21

```
20 Возвращает "Viewport"
```

<a id="sym-102818"></a>

## UE::Audio::Insights::FViewportDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/ViewportDashboardViewFactory.h, строка 23 · function

```
FText UE::Audio::Insights::FViewportDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AudioDashboard_ViewportTab_DisplayName", "Viewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AudioDashboard_ViewportTab_DisplayName", "Viewport")
```

<a id="sym-102819"></a>

## UE::Audio::Insights::FViewportDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/ViewportDashboardViewFactory.h, строка 28 · function

```
EDefaultDashboardTabStack UE::Audio::Insights::FViewportDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 28–31

```
30 Возвращает EDefaultDashboardTabStack::Viewport
```

<a id="sym-102820"></a>

## UE::Audio::Insights::FViewportDashboardViewFactory::GetIcon

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/ViewportDashboardViewFactory.h, строка 33 · function

```
FSlateIcon UE::Audio::Insights::FViewportDashboardViewFactory::GetIcon() const
```

AST · строки 33–36

```
35 Возвращает FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Viewport")
```

<a id="sym-102821"></a>

## UE::Audio::Insights::FViewportDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/ViewportDashboardViewFactory.h, строка 38 · function

```
TSharedRef<SWidget> UE::Audio::Insights::FViewportDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 38–47

```
46 Возвращает SNullWidget::NullWidget
```

<a id="sym-102822"></a>

## UE::Audio::Insights::VirtualLoopsDebugDrawPrivate::CastEntry

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.cpp, строка 15 · function

```
const FVirtualLoopDashboardEntry & UE::Audio::Insights::VirtualLoopsDebugDrawPrivate::CastEntry(const IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<const FVirtualLoopDashboardEntry&>(InData)
```

<a id="sym-102823"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::FVirtualLoopsDebugDraw

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.cpp, строка 21 · function

```
UE::Audio::Insights::FVirtualLoopsDebugDraw::FVirtualLoopsDebugDraw()
```

AST · строки 21–25

```
22 Инициализирует — : AttenuationVisualizer(FColor::Blue)
24 Вызывает FVirtualLoopDashboardViewFactory::OnDebugDrawEntries.AddRaw(this, &FVirtualLoopsDebugDraw::DebugDraw)
```

<a id="sym-102824"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::~FVirtualLoopsDebugDraw

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.cpp, строка 27 · function

```
UE::Audio::Insights::FVirtualLoopsDebugDraw::~FVirtualLoopsDebugDraw()
```

Передаёт управление FVirtualLoopDashboardViewFactory::OnDebugDrawEntries.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FVirtualLoopDashboardViewFactory::OnDebugDrawEntries.RemoveAll(this)
```

<a id="sym-102825"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDrawEntries

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.cpp, строка 32 · function

```
void UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDrawEntries(float InElapsed,const TArray<TSharedPtr<IDashboardDataViewEntry>> & InSelectedItems,::Audio::FDeviceId InAudioDeviceId) const
```

AST · строки 32–64

```
34 Перебор — for (const TSharedPtr<IDashboardDataViewEntry>& SelectedEntry : InSelectedItems)
36   Если (!SelectedEntry.IsValid())
38     Переходит к следующей итерации — continue;
41   Объявляет — const FVirtualLoopDashboardEntry& LoopData = VirtualLoopsDebugDrawPrivate::CastEntry(*SelectedEntry);
43   Объявляет — const FRotator& Rotator = LoopData.Rotator;
44   Объявляет — const FVector& Location = LoopData.Location;
45   Объявляет — const FString Description = FString::Printf(TEXT("%s [Virt: %.2fs]"), *LoopData.Name, LoopData.TimeVirtualized);
47   Объявляет — const TArray<UWorld*> Worlds = FAudioDeviceManager::Get()->GetWorldsUsingAudioDevice(InAudioDeviceId);
49   Перебор — for (UWorld* World : Worlds)
51     Вызывает DrawDebugSphere(World, Location, 30.0f, 8, AttenuationVisualizer.GetColor(), false, InElapsed, SDPG_Foreground)
52     Вызывает DrawDebugString(World, Location + FVector(0, 0, 32), *Description, nullptr, AttenuationVisualizer.GetColor(), InElapsed, false, 1.0f)
54     Если (const TObjectPtr<const UObject> Object = LoopData.GetObject())
56       Объявляет — FTransform Transform;
57       Вызывает Transform.SetLocation(Location)
58       Вызывает Transform.SetRotation(FQuat(Rotator))
60       Вызывает AttenuationVisualizer.Draw(InElapsed, Transform, *Object, *World)
```

<a id="sym-102826"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDraw

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.cpp, строка 66 · function

```
void UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDraw(float InElapsed,const TArray<TSharedPtr<IDashboardDataViewEntry>> & InSelectedItems,::Audio::FDeviceId InAudioDeviceId)
```

AST · строки 66–76

```
68 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
69 Если (AudioDeviceManager)
71   Вызывает AudioDeviceManager->IterateOverAllDevices([this, &InSelectedItems, InElapsed](::Audio::FDeviceId DeviceId, FAudioDevice* Device) { DebugDrawEntries(InElapsed, InSelectedItems, DeviceId); })
```

<a id="sym-102827"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDraw::__anon4cdcc5b20102

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.cpp, строка 72 · function

```
UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDraw::__anon4cdcc5b20102(::Audio::FDeviceId DeviceId, FAudioDevice* Device)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this, &InSelectedItems, InElapsed]
73 Вызывает DebugDrawEntries(InElapsed, InSelectedItems, DeviceId)
```

<a id="sym-102828"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::FVirtualLoopsDebugDraw

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.h, строка 14 · prototype

```
UE::Audio::Insights::FVirtualLoopsDebugDraw::FVirtualLoopsDebugDraw()
```

[Разбор связанной реализации](symbols-0103.md#sym-102823)

<a id="sym-102829"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::~FVirtualLoopsDebugDraw

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.h, строка 15 · prototype

```
UE::Audio::Insights::FVirtualLoopsDebugDraw::~FVirtualLoopsDebugDraw()
```

[Разбор связанной реализации](symbols-0103.md#sym-102824)

<a id="sym-102830"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDraw

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.h, строка 17 · prototype

```
void UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDraw(float InElapsed,const TArray<TSharedPtr<IDashboardDataViewEntry>> & InSelectedItems,::Audio::FDeviceId InAudioDeviceId)
```

[Разбор связанной реализации](symbols-0103.md#sym-102826)

<a id="sym-102831"></a>

## UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDrawEntries

Plugins/AudioInsights/Source/AudioInsightsEditor/Private/Views/VirtualLoopsDebugDraw.h, строка 20 · prototype

```
void UE::Audio::Insights::FVirtualLoopsDebugDraw::DebugDrawEntries(float InElapsed,const TArray<TSharedPtr<IDashboardDataViewEntry>> & InSelectedItems,::Audio::FDeviceId InAudioDeviceId) const
```

[Разбор связанной реализации](symbols-0103.md#sym-102825)

<a id="sym-102832"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioInsightsEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-102833"></a>

## UAudioInsightsEditorSettings::UAudioInsightsEditorSettings

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 23 · prototype

```
UE_API UAudioInsightsEditorSettings::UAudioInsightsEditorSettings()
```

[Разбор связанной реализации](symbols-0103.md#sym-102719)

<a id="sym-102834"></a>

## UAudioInsightsEditorSettings::GetCategoryName

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 25 · prototype

```
UE_API FName UAudioInsightsEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102720)

<a id="sym-102835"></a>

## UAudioInsightsEditorSettings::GetSectionText

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 26 · prototype

```
UE_API FText UAudioInsightsEditorSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102721)

<a id="sym-102836"></a>

## UAudioInsightsEditorSettings::GetSectionDescription

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 27 · prototype

```
UE_API FText UAudioInsightsEditorSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102722)

<a id="sym-102837"></a>

## UAudioInsightsEditorSettings::PostInitProperties

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 29 · prototype

```
UE_API void UAudioInsightsEditorSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0103.md#sym-102723)

<a id="sym-102838"></a>

## UAudioInsightsEditorSettings::BeginDestroy

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 30 · prototype

```
UE_API void UAudioInsightsEditorSettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-0103.md#sym-102730)

<a id="sym-102839"></a>

## UAudioInsightsEditorSettings::PostEditChangeChainProperty

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 31 · prototype

```
UE_API void UAudioInsightsEditorSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0103.md#sym-102731)

<a id="sym-102840"></a>

## UAudioInsightsEditorSettings::PostEditUndo

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 32 · prototype

```
UE_API void UAudioInsightsEditorSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0103.md#sym-102732)

<a id="sym-102841"></a>

## UAudioInsightsEditorSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 62 · prototype

```
UAudioInsightsEditorSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOnlyTraceAudioChannelsPropertyChanged,const bool)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOnlyTraceAudioChannelsPropertyChanged,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-102842"></a>

## UAudioInsightsEditorSettings::VerifyEventLogInput

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 72 · prototype

```
bool UAudioInsightsEditorSettings::VerifyEventLogInput(const TDoubleLinkedList<FProperty * >::TDoubleLinkedListNode & ActiveMemberNode,FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0103.md#sym-102733)

<a id="sym-102843"></a>

## UAudioInsightsEditorSettings::RefreshEventFilter

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 74 · prototype

```
void UAudioInsightsEditorSettings::RefreshEventFilter()
```

[Разбор связанной реализации](symbols-0103.md#sym-102734)

<a id="sym-102844"></a>

## UAudioInsightsEditorSettings::VerifyCategoryEdit

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 75 · prototype

```
bool UAudioInsightsEditorSettings::VerifyCategoryEdit()
```

[Разбор связанной реализации](symbols-0103.md#sym-102735)

<a id="sym-102845"></a>

## UAudioInsightsEditorSettings::VerifyCustomEventNameEdit

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 76 · prototype

```
bool UAudioInsightsEditorSettings::VerifyCustomEventNameEdit(const FPropertyChangedChainEvent & PropertyChangedEvent,const FMapProperty * CategoryToEventMapProperty,const FSetProperty * EventNamesSetProperty)
```

[Разбор связанной реализации](symbols-0103.md#sym-102737)

<a id="sym-102846"></a>

## UAudioInsightsEditorSettings::GetEditedCategoryKey

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 78 · prototype

```
FString * UAudioInsightsEditorSettings::GetEditedCategoryKey(const FPropertyChangedChainEvent & PropertyChangedEvent,const FMapProperty * CategoryToEventMapProperty) const
```

[Разбор связанной реализации](symbols-0103.md#sym-102739)

<a id="sym-102847"></a>

## UAudioInsightsEditorSettings::GetEditedEvent

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 79 · prototype

```
EditedEvent UAudioInsightsEditorSettings::GetEditedEvent(const FPropertyChangedChainEvent & PropertyChangedEvent,const FSetProperty * EditedEventsSetProperty,const FAudioEventLogCustomEvents & Events) const
```

[Разбор связанной реализации](symbols-0103.md#sym-102740)

<a id="sym-102848"></a>

## UAudioInsightsEditorSettings::IsEventNameUnique

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 80 · prototype

```
bool UAudioInsightsEditorSettings::IsEventNameUnique(const FString & EditedEventName,const FString & EditedFilterCategory,const int32 EditedLogicalIndex) const
```

[Разбор связанной реализации](symbols-0103.md#sym-102741)

<a id="sym-102849"></a>

## UAudioInsightsEditorSettings::ShowNotification

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/AudioInsightsEditorSettings.h, строка 82 · prototype

```
void UAudioInsightsEditorSettings::ShowNotification(const FText & TitleText,const FText & SubText) const
```

[Разбор связанной реализации](symbols-0103.md#sym-102742)

<a id="sym-102850"></a>

## IAudioInsightsEditorModule::RegisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/IAudioInsightsEditorModule.h, строка 24 · prototype

```
void IAudioInsightsEditorModule::RegisterDashboardViewFactory(TSharedRef<UE::Audio::Insights::IDashboardViewFactory> InDashboardFactory)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102851"></a>

## IAudioInsightsEditorModule::UnregisterDashboardViewFactory

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/IAudioInsightsEditorModule.h, строка 25 · prototype

```
void IAudioInsightsEditorModule::UnregisterDashboardViewFactory(FName InName)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102852"></a>

## IAudioInsightsEditorModule::GetDeviceId

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/IAudioInsightsEditorModule.h, строка 27 · prototype

```
::Audio::FDeviceId IAudioInsightsEditorModule::GetDeviceId() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102853"></a>

## IAudioInsightsEditorModule::GetTraceModule

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/IAudioInsightsEditorModule.h, строка 29 · prototype

```
IAudioInsightsTraceModule & IAudioInsightsEditorModule::GetTraceModule()
```

[Разбор связанной реализации](symbols-0103.md#sym-102751)

<a id="sym-102854"></a>

## IAudioInsightsEditorModule::CreateDashboardTabWidget

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/IAudioInsightsEditorModule.h, строка 31 · prototype

```
TSharedRef<SDockTab> IAudioInsightsEditorModule::CreateDashboardTabWidget(const FSpawnTabArgs & Args)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-102855"></a>

## IAudioInsightsEditorModule::IsModuleLoaded

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/IAudioInsightsEditorModule.h, строка 33 · prototype

```
bool IAudioInsightsEditorModule::IsModuleLoaded()
```

[Разбор связанной реализации](symbols-0103.md#sym-102752)

<a id="sym-102856"></a>

## IAudioInsightsEditorModule::GetChecked

Plugins/AudioInsights/Source/AudioInsightsEditor/Public/IAudioInsightsEditorModule.h, строка 35 · prototype

```
IAudioInsightsEditorModule & IAudioInsightsEditorModule::GetChecked()
```

[Разбор связанной реализации](symbols-0103.md#sym-102753)

<a id="sym-102857"></a>

## PLUGIN_NAME::FObjectMessageBase::FObjectMessageBase

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 22 · function

```
PLUGIN_NAME::FObjectMessageBase::FObjectMessageBase(const IAnalyzer::FOnEventContext & InContext)
```

AST · строки 22–29

```
24 Объявляет — const IAnalyzer::FEventData& EventData = InContext.EventData;
26 Записывает в DeviceId значение EventData.GetValue<uint32>("DeviceId")
27 Записывает в ID значение EventData.GetValue<uint32>("ID")
28 Записывает в Timestamp значение InContext.EventTime.AsSeconds(EventData.GetValue<uint64>(UE::Audio::Insights::TimestampFieldName))
```

<a id="sym-102858"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::FObjectMessageCreatedMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 32 · function

```
PLUGIN_NAME::FObjectMessageCreatedMessage::FObjectMessageCreatedMessage(const IAnalyzer::FOnEventContext & InContext)
```

AST · строки 32–38

```
33 Инициализирует — : FObjectMessageBase(InContext)
35 Объявляет — const IAnalyzer::FEventData& EventData = InContext.EventData;
37 Вызывает EventData.GetString("Name", Name)
```

<a id="sym-102859"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::GetSizeOf

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 40 · function

```
uint32 PLUGIN_NAME::FObjectMessageCreatedMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FObjectMessageCreatedMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает sizeof(FObjectMessageCreatedMessage)
```

<a id="sym-102860"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 45 · function

```
FCacheWriteHandler PLUGIN_NAME::FObjectMessageCreatedMessage::GetCacheWriteHandler() const
```

AST · строки 45–69

```
47 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Object"), ANSITEXTVIEW("ObjectCreated")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FObjectMessageCreatedMessage& Msg = static_cast<const FObjectMessageCreatedMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("ID", Msg.ID) .Field("Timestamp", TimestampCycles) .Field("Name", FStringView(Msg.Name)) .End(); } }
```

<a id="sym-102861"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::GetCacheWriteHandler::__anoned90d2cd0102

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 49 · function

```
uint32 PLUGIN_NAME::FObjectMessageCreatedMessage::GetCacheWriteHandler::__anoned90d2cd0102()
```

Лямбда AST · строки 49–56

```
48 Захват лямбды — []
50 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Object"), ANSITEXTVIEW("ObjectCreated")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-102862"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::GetCacheWriteHandler::__anoned90d2cd0202

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 58 · function

```
PLUGIN_NAME::FObjectMessageCreatedMessage::GetCacheWriteHandler::__anoned90d2cd0202()
```

Лямбда AST · строки 58–67

```
57 Захват лямбды — []
59 Объявляет — const FObjectMessageCreatedMessage& Msg = static_cast<const FObjectMessageCreatedMessage&>(BaseMsg);
61 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("ID", Msg.ID) .Field("Timestamp", TimestampCycles) .Field("Name", FStringView(Msg.Name)) .End()
```

<a id="sym-102863"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::FObjectMessageValueMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 72 · function

```
PLUGIN_NAME::FObjectMessageValueMessage::FObjectMessageValueMessage(const IAnalyzer::FOnEventContext & InContext)
```

AST · строки 72–78

```
73 Инициализирует — : FObjectMessageBase(InContext)
75 Объявляет — const IAnalyzer::FEventData& EventData = InContext.EventData;
77 Записывает в Value значение EventData.GetValue<float>("Value")
```

<a id="sym-102864"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::GetSizeOf

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 80 · function

```
uint32 PLUGIN_NAME::FObjectMessageValueMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FObjectMessageValueMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает sizeof(FObjectMessageValueMessage)
```

<a id="sym-102865"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::GetCacheWriteHandler

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 85 · function

```
FCacheWriteHandler PLUGIN_NAME::FObjectMessageValueMessage::GetCacheWriteHandler() const
```

AST · строки 85–109

```
87 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Object"), ANSITEXTVIEW("ObjectValue")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Value"), UE::Trace::ETraceWriterFieldType::Float32) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FObjectMessageValueMessage& Msg = static_cast<const FObjectMessageValueMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("ID", Msg.ID) .Field("Timestamp", TimestampCycles) .Field("Value", Msg.Value) .End(); } }
```

<a id="sym-102866"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::GetCacheWriteHandler::__anoned90d2cd0302

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 89 · function

```
uint32 PLUGIN_NAME::FObjectMessageValueMessage::GetCacheWriteHandler::__anoned90d2cd0302()
```

Лямбда AST · строки 89–96

```
88 Захват лямбды — []
90 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Object"), ANSITEXTVIEW("ObjectValue")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("Value"), UE::Trace::ETraceWriterFieldType::Float32) .End()
```

<a id="sym-102867"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::GetCacheWriteHandler::__anoned90d2cd0402

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 98 · function

```
PLUGIN_NAME::FObjectMessageValueMessage::GetCacheWriteHandler::__anoned90d2cd0402()
```

Лямбда AST · строки 98–107

```
97 Захват лямбды — []
99 Объявляет — const FObjectMessageValueMessage& Msg = static_cast<const FObjectMessageValueMessage&>(BaseMsg);
101 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("ID", Msg.ID) .Field("Timestamp", TimestampCycles) .Field("Value", Msg.Value) .End()
```

<a id="sym-102868"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::FObjectMessageDestroyedMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 112 · function

```
PLUGIN_NAME::FObjectMessageDestroyedMessage::FObjectMessageDestroyedMessage(const IAnalyzer::FOnEventContext & InContext)
```

AST · строки 112–115

```
113 Инициализирует — : FObjectMessageBase(InContext)
114 Пустое тело функции.
```

<a id="sym-102869"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::GetSizeOf

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 117 · function

```
uint32 PLUGIN_NAME::FObjectMessageDestroyedMessage::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FObjectMessageDestroyedMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает sizeof(FObjectMessageDestroyedMessage)
```

<a id="sym-102870"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 122 · function

```
FCacheWriteHandler PLUGIN_NAME::FObjectMessageDestroyedMessage::GetCacheWriteHandler() const
```

AST · строки 122–144

```
124 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Object"), ANSITEXTVIEW("ObjectDestroyed")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FObjectMessageDestroyedMessage& Msg = static_cast<const FObjectMessageDestroyedMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("ID", Msg.ID) .Field("Timestamp", TimestampCycles) .End(); } }
```

<a id="sym-102871"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::GetCacheWriteHandler::__anoned90d2cd0502

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 126 · function

```
uint32 PLUGIN_NAME::FObjectMessageDestroyedMessage::GetCacheWriteHandler::__anoned90d2cd0502()
```

Лямбда AST · строки 126–132

```
125 Захват лямбды — []
127 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Object"), ANSITEXTVIEW("ObjectDestroyed")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ID"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .End()
```

<a id="sym-102872"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::GetCacheWriteHandler::__anoned90d2cd0602

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 134 · function

```
PLUGIN_NAME::FObjectMessageDestroyedMessage::GetCacheWriteHandler::__anoned90d2cd0602()
```

Лямбда AST · строки 134–142

```
133 Захват лямбды — []
135 Объявляет — const FObjectMessageDestroyedMessage& Msg = static_cast<const FObjectMessageDestroyedMessage&>(BaseMsg);
137 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("ID", Msg.ID) .Field("Timestamp", TimestampCycles) .End()
```

<a id="sym-102873"></a>

## PLUGIN_NAME::FObjectDashboardEntry::GetDisplayName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 147 · function

```
FText PLUGIN_NAME::FObjectDashboardEntry::GetDisplayName() const
```

AST · строки 147–151

```
149 Объявляет — const FString DisplayName = FSoftObjectPath(Name).GetAssetName();
150 Возвращает DisplayName.IsEmpty() ? FText::FromString(Name) : FText::FromString(DisplayName)
```

<a id="sym-102874"></a>

## PLUGIN_NAME::FObjectDashboardEntry::GetObject

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 153 · function

```
const UObject * PLUGIN_NAME::FObjectDashboardEntry::GetObject() const
```

AST · строки 153–156

```
155 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-102875"></a>

## PLUGIN_NAME::FObjectDashboardEntry::GetObject

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 158 · function

```
UObject * PLUGIN_NAME::FObjectDashboardEntry::GetObject()
```

AST · строки 158–161

```
160 Возвращает FSoftObjectPath(Name).ResolveObject()
```

<a id="sym-102876"></a>

## PLUGIN_NAME::FObjectDashboardEntry::IsValid

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.cpp, строка 163 · function

```
bool PLUGIN_NAME::FObjectDashboardEntry::IsValid() const
```

AST · строки 163–166

```
165 Возвращает ID != static_cast<uint32>(INDEX_NONE)
```

<a id="sym-102877"></a>

## PLUGIN_NAME::FObjectMessageBase::FObjectMessageBase

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 57 · prototype

```
PLUGIN_NAME::FObjectMessageBase::FObjectMessageBase()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102878"></a>

## PLUGIN_NAME::FObjectMessageBase::FObjectMessageBase

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 58 · prototype

```
PLUGIN_NAME::FObjectMessageBase::FObjectMessageBase(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-102879"></a>

## PLUGIN_NAME::FObjectMessageBase::GetID

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 60 · function

```
uint64 PLUGIN_NAME::FObjectMessageBase::GetID() const
```

AST · строки 60–60

```
60 Возвращает ID
```

<a id="sym-102880"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::FObjectMessageCreatedMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 69 · prototype

```
PLUGIN_NAME::FObjectMessageCreatedMessage::FObjectMessageCreatedMessage()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102881"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::FObjectMessageCreatedMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 70 · prototype

```
PLUGIN_NAME::FObjectMessageCreatedMessage::FObjectMessageCreatedMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-102882"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::GetMessageName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 72 · function

```
const FName PLUGIN_NAME::FObjectMessageCreatedMessage::GetMessageName() const
```

AST · строки 72–72

```
72 Возвращает ObjectMessageNames::CreatedName
```

<a id="sym-102883"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::GetSizeOf

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 73 · prototype

```
uint32 PLUGIN_NAME::FObjectMessageCreatedMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102859)

<a id="sym-102884"></a>

## PLUGIN_NAME::FObjectMessageCreatedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 74 · prototype

```
UE::Audio::Insights::FCacheWriteHandler PLUGIN_NAME::FObjectMessageCreatedMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102860)

<a id="sym-102885"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::FObjectMessageValueMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 82 · prototype

```
PLUGIN_NAME::FObjectMessageValueMessage::FObjectMessageValueMessage()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102886"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::FObjectMessageValueMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 83 · prototype

```
PLUGIN_NAME::FObjectMessageValueMessage::FObjectMessageValueMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-102887"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::GetMessageName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 85 · function

```
const FName PLUGIN_NAME::FObjectMessageValueMessage::GetMessageName() const
```

AST · строки 85–85

```
85 Возвращает ObjectMessageNames::ValueName
```

<a id="sym-102888"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::GetSizeOf

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 86 · prototype

```
uint32 PLUGIN_NAME::FObjectMessageValueMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102864)

<a id="sym-102889"></a>

## PLUGIN_NAME::FObjectMessageValueMessage::GetCacheWriteHandler

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 95 · prototype

```
UE::Audio::Insights::FCacheWriteHandler PLUGIN_NAME::FObjectMessageValueMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102865)

Комментарий исходника

```
Opt-in to have this message included in Audio Insights cache snapshots (.utrace export).
Implementing this override enables the message to be serialized when saving an Audio Insights
session to disk via the save cache snapshot button. The handler declares the event schema (field names and types) and writes
each message's data to the trace stream. If not overridden, the base class returns an empty
handler and the message type is excluded from cache snapshots.
```

<a id="sym-102890"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::FObjectMessageDestroyedMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 103 · prototype

```
PLUGIN_NAME::FObjectMessageDestroyedMessage::FObjectMessageDestroyedMessage()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102891"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::FObjectMessageDestroyedMessage

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 104 · prototype

```
PLUGIN_NAME::FObjectMessageDestroyedMessage::FObjectMessageDestroyedMessage(const UE::Trace::IAnalyzer::FOnEventContext & InContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-102892"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::GetMessageName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 106 · function

```
const FName PLUGIN_NAME::FObjectMessageDestroyedMessage::GetMessageName() const
```

AST · строки 106–106

```
106 Возвращает ObjectMessageNames::DestroyedName
```

<a id="sym-102893"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::GetSizeOf

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 107 · prototype

```
uint32 PLUGIN_NAME::FObjectMessageDestroyedMessage::GetSizeOf() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102869)

<a id="sym-102894"></a>

## PLUGIN_NAME::FObjectMessageDestroyedMessage::GetCacheWriteHandler

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 108 · prototype

```
UE::Audio::Insights::FCacheWriteHandler PLUGIN_NAME::FObjectMessageDestroyedMessage::GetCacheWriteHandler() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102870)

<a id="sym-102895"></a>

## PLUGIN_NAME::FObjectDashboardEntry::FObjectDashboardEntry

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 126 · prototype

```
PLUGIN_NAME::FObjectDashboardEntry::FObjectDashboardEntry()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102896"></a>

## PLUGIN_NAME::FObjectDashboardEntry::~FObjectDashboardEntry

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 127 · prototype

```
PLUGIN_NAME::FObjectDashboardEntry::~FObjectDashboardEntry()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102897"></a>

## PLUGIN_NAME::FObjectDashboardEntry::IsValid

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 129 · prototype

```
bool PLUGIN_NAME::FObjectDashboardEntry::IsValid() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102876)

<a id="sym-102898"></a>

## PLUGIN_NAME::FObjectDashboardEntry::GetDisplayName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 131 · prototype

```
FText PLUGIN_NAME::FObjectDashboardEntry::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102873)

<a id="sym-102899"></a>

## PLUGIN_NAME::FObjectDashboardEntry::GetObject

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 132 · prototype

```
const UObject * PLUGIN_NAME::FObjectDashboardEntry::GetObject() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102874)

<a id="sym-102900"></a>

## PLUGIN_NAME::FObjectDashboardEntry::GetObject

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Messages/ObjectTraceMessages.h, строка 133 · prototype

```
UObject * PLUGIN_NAME::FObjectDashboardEntry::GetObject()
```

[Разбор связанной реализации](symbols-0103.md#sym-102875)

<a id="sym-102901"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEModule.cpp, строка 11 · function

```
void FPLUGIN_NAMEModule::StartupModule()
```

AST · строки 11–23

```
13 Если (!IsRunningCommandlet())
15   Ветка препроцессора — #if WITH_EDITOR
16     Объявляет — IAudioInsightsEditorModule& AudioInsightsModule = IAudioInsightsEditorModule::GetChecked();
17     Ветка препроцессора — #else
18       Объявляет — IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetChecked();
21   Вызывает AudioInsightsModule.RegisterDashboardViewFactory(MakeShared<PLUGIN_NAME::FObjectDashboardViewFactory>())
```

<a id="sym-102902"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEModule.cpp, строка 25 · function

```
void FPLUGIN_NAMEModule::ShutdownModule()
```

AST · строки 25–47

```
27 Если (!IsRunningCommandlet())
29   Ветка препроцессора — #if WITH_EDITOR
30     Если (!IAudioInsightsEditorModule::IsModuleLoaded())
32       Завершает вызов без значения
35     Объявляет — IAudioInsightsEditorModule& AudioInsightsModule = IAudioInsightsEditorModule::GetChecked();
36     Ветка препроцессора — #else
37       Если (!IAudioInsightsModule::IsModuleLoaded())
39         Завершает вызов без значения
42       Объявляет — IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetChecked();
45   Вызывает AudioInsightsModule.UnregisterDashboardViewFactory(PLUGIN_NAME::ObjectDashboardViewFactoryName)
```

<a id="sym-102903"></a>

## IMPLEMENT_MODULE

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FPLUGIN_NAMEModule,PLUGIN_NAME)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-102904"></a>

## FPLUGIN_NAMEModule::StartupModule

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEModule.h, строка 18 · prototype

```
UE_API void FPLUGIN_NAMEModule::StartupModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102901) · [вариант 2](symbols-0178.md#sym-177693) · [вариант 3](symbols-0178.md#sym-177718) · [вариант 4](symbols-0178.md#sym-177741) · [вариант 5](symbols-0178.md#sym-177745) · [вариант 6](symbols-0178.md#sym-177766) · [вариант 7](symbols-0178.md#sym-177826)

<a id="sym-102905"></a>

## FPLUGIN_NAMEModule::ShutdownModule

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEModule.h, строка 19 · prototype

```
UE_API void FPLUGIN_NAMEModule::ShutdownModule()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0103.md#sym-102902) · [вариант 2](symbols-0178.md#sym-177694) · [вариант 3](symbols-0178.md#sym-177719) · [вариант 4](symbols-0178.md#sym-177742) · [вариант 5](symbols-0178.md#sym-177746) · [вариант 6](symbols-0178.md#sym-177767) · [вариант 7](symbols-0178.md#sym-177827)

<a id="sym-102906"></a>

## PLUGIN_NAME::FStyle::FStyle

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 15 · function

```
PLUGIN_NAME::FStyle::FStyle()
```

AST · строки 15–36

```
16 Инициализирует — : FSlateStyleSet(GetStyleName())
18 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
21 Объявляет — const TSharedPtr<const IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("PLUGIN_NAME"));
22 Если (Plugin.IsValid())
24   Вызывает SetContentRoot(Plugin->GetBaseDir() / "Resources")
26 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / "Slate")
29 Объявляет — const FVector2D Icon16(16.0f, 16.0f);
35 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-102907"></a>

## PLUGIN_NAME::FStyle::~FStyle

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 38 · function

```
PLUGIN_NAME::FStyle::~FStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-102908"></a>

## PLUGIN_NAME::FStyle::Get

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 43 · function

```
const FStyle & PLUGIN_NAME::FStyle::Get()
```

Границы Ctags · строки 43–47

```
45 Объявляет — static FStyle Style;
46 Возвращает Style
```

<a id="sym-102909"></a>

## PLUGIN_NAME::FStyle::GetStyleName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 49 · function

```
const FName & PLUGIN_NAME::FStyle::GetStyleName()
```

Границы Ctags · строки 49–53

```
51 Объявляет — static const FName StyleName = "PLUGIN_NAMEStyle";
52 Возвращает StyleName
```

<a id="sym-102910"></a>

## PLUGIN_NAME::FStyle::CreateIcon

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.cpp, строка 55 · function

```
FSlateIcon PLUGIN_NAME::FStyle::CreateIcon(const FName & InName) const
```

AST · строки 55–58

```
57 Возвращает { GetStyleName(), InName }
```

<a id="sym-102911"></a>

## PLUGIN_NAME::FStyle::FStyle

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.h, строка 19 · prototype

```
PLUGIN_NAME::FStyle::FStyle()
```

[Разбор связанной реализации](symbols-0103.md#sym-102906)

<a id="sym-102912"></a>

## PLUGIN_NAME::FStyle::~FStyle

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.h, строка 20 · prototype

```
PLUGIN_NAME::FStyle::~FStyle()
```

[Разбор связанной реализации](symbols-0103.md#sym-102907)

<a id="sym-102913"></a>

## PLUGIN_NAME::FStyle::Get

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.h, строка 22 · prototype

```
const FStyle & PLUGIN_NAME::FStyle::Get()
```

[Разбор связанной реализации](symbols-0103.md#sym-102908)

<a id="sym-102914"></a>

## PLUGIN_NAME::FStyle::GetStyleName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.h, строка 23 · prototype

```
const FName & PLUGIN_NAME::FStyle::GetStyleName()
```

[Разбор связанной реализации](symbols-0103.md#sym-102909)

<a id="sym-102915"></a>

## PLUGIN_NAME::FStyle::CreateIcon

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/PLUGIN_NAMEStyle.h, строка 25 · prototype

```
FSlateIcon PLUGIN_NAME::FStyle::CreateIcon(const FName & InName) const
```

[Разбор связанной реализации](symbols-0103.md#sym-102910)

<a id="sym-102916"></a>

## PLUGIN_NAME::FObjectTraceProvider::FObjectTraceProvider

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 13 · function

```
PLUGIN_NAME::FObjectTraceProvider::FObjectTraceProvider()
```

AST · строки 13–16

```
14 Инициализирует — : UE::Audio::Insights::TDeviceDataMapTraceProvider<uint32, TSharedPtr<FObjectDashboardEntry>>(GetName_Static())
15 Пустое тело функции.
```

<a id="sym-102917"></a>

## PLUGIN_NAME::FObjectTraceProvider::GetName_Static

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 18 · function

```
FName PLUGIN_NAME::FObjectTraceProvider::GetName_Static()
```

AST · строки 18–22

```
20 Объявляет — static const FLazyName TraceProviderName = "ObjectProvider";
21 Возвращает TraceProviderName
```

<a id="sym-102918"></a>

## PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 24 · function

```
IAnalyzer * PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

AST с фрагментами · строки 24–102

```
26 Операция — class FTraceAnalyzer : public FTraceAnalyzerBase { public: FTraceAnalyzer(TSharedRef<FObjectTraceProvider> InProvider, TraceServices::IAnalysisSession& InSession) : FTraceAnalyzerBase(InProvider) , Session(InSession) { } /** Registers trace event routes that map channel/event name pairs to RouteIds. */ virtual void OnAnalysisBegin(const FOnAnalysisContext& Context) override { FTraceAnalyzerBase::OnAnalysisBegin(Context); UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder; Builder.RouteEvent(RouteId_Created, "Object", "ObjectCreated"); Builder.RouteEvent(RouteId_Value, "Object", "ObjectValue"); Builder.RouteEvent(RouteId_Destroyed, "Object", "ObjectDestroyed"); } /** Dispatches incoming trace events to the appropriate message queue based on RouteId. */ virtual bool OnHandleEvent(uint16 RouteId, EStyle Style, const FOnEventContext& Context) override { LLM_SCOPE_BYNAME(TEXT("Insights/FTraceAnalyzer")); FObjectMessages& Messages = GetProvider<FObjectTraceProvider>().TraceMessages; switch (RouteId) { case RouteId_Created: { CacheMessage<FObjectMessageCreatedMessage>(Context, Messages.CreatedMessages); break; } case RouteId_Value: { CacheMessage<FObjectMessageValueMessage>(Context, Messages.ValueMessages); break; } case RouteId_Destroyed: { CacheMessage<FObjectMessageDestroyedMessage>(Context, Messages.DestroyedMessages); break; } default: { return OnEventFailure(RouteId, Style, Context); } } const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>(UE::Audio::Insights::TimestampFieldName)); { TraceServices::FAnalysisSessionEditScope SessionEditScope(Session); Session.UpdateDurationSeconds(Timestamp); } return OnEventSuccess(RouteId, Style, Context); } private: enum : uint16 { RouteId_Created, RouteId_Value, RouteId_Destroyed }; TraceServices::IAnalysisSession& Session; }
101 Возвращает new FTraceAnalyzer(AsShared(), InSession)
```

<a id="sym-102919"></a>

## PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer::FTraceAnalyzer::FTraceAnalyzer

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 29 · function

```
PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer::FTraceAnalyzer::FTraceAnalyzer(TSharedRef<FObjectTraceProvider> InProvider,TraceServices::IAnalysisSession & InSession)
```

AST · строки 29–33

```
30 Инициализирует — : FTraceAnalyzerBase(InProvider) , Session(InSession)
32 Пустое тело функции.
```

<a id="sym-102920"></a>

## PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer::FTraceAnalyzer::OnAnalysisBegin

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 36 · function

```
void PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer::FTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 36–45

```
38 Вызывает FTraceAnalyzerBase::OnAnalysisBegin(Context)
40 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
42 Вызывает Builder.RouteEvent(RouteId_Created, "Object", "ObjectCreated")
43 Вызывает Builder.RouteEvent(RouteId_Value, "Object", "ObjectValue")
44 Вызывает Builder.RouteEvent(RouteId_Destroyed, "Object", "ObjectDestroyed")
```

<a id="sym-102921"></a>

## PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer::FTraceAnalyzer::OnHandleEvent

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 48 · function

```
bool PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer::FTraceAnalyzer::OnHandleEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 48–85

```
50 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FTraceAnalyzer"))
52 Объявляет — FObjectMessages& Messages = GetProvider<FObjectTraceProvider>().TraceMessages;
54 Выбор ветви — switch (RouteId)
56   Ветка RouteId_Created
58     Вызывает CacheMessage<FObjectMessageCreatedMessage>(Context, Messages.CreatedMessages)
59     Выходит из ближайшего цикла или switch — break;
61   Ветка RouteId_Value
63     Вызывает CacheMessage<FObjectMessageValueMessage>(Context, Messages.ValueMessages)
64     Выходит из ближайшего цикла или switch — break;
66   Ветка RouteId_Destroyed
68     Вызывает CacheMessage<FObjectMessageDestroyedMessage>(Context, Messages.DestroyedMessages)
69     Выходит из ближайшего цикла или switch — break;
71   Ветка default
73     Возвращает OnEventFailure(RouteId, Style, Context)
77 Объявляет — const double Timestamp = Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>(UE::Audio::Insights::TimestampFieldName));
80 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
81 Вызывает Session.UpdateDurationSeconds(Timestamp)
84 Возвращает OnEventSuccess(RouteId, Style, Context)
```

<a id="sym-102922"></a>

## PLUGIN_NAME::FObjectTraceProvider::ProcessMessages

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 104 · function

```
bool PLUGIN_NAME::FObjectTraceProvider::ProcessMessages()
```

AST · строки 104–167

```
107 Объявляет — auto CreateEntryFunc = [this](const FObjectMessageBase& Msg) { TSharedPtr<FObjectDashboardEntry>* ToReturn = nullptr; UpdateDeviceEntry(Msg.DeviceId, Msg.ID, [&ToReturn, &Msg](TSharedPtr<FObjectDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FObjectDashboardEntry>(); Entry->DeviceId = Msg.DeviceId; Entry->ID = Msg.ID; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; }); return ToReturn; };
129 Объявляет — auto GetEntryFunc = [this](const FObjectMessageBase& Msg) { return FindDeviceEntry(Msg.DeviceId, Msg.ID); };
135 Вызывает ProcessMessageQueue<FObjectMessageCreatedMessage>(TraceMessages.CreatedMessages, CreateEntryFunc, [this](const FObjectMessageCreatedMessage& Msg, TSharedPtr<FObjectDashboardEntry>* OutEntry) { if (OutEntry != nullptr) { FObjectDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.Name = Msg.Name; } })
146 Вызывает ProcessMessageQueue<FObjectMessageValueMessage>(TraceMessages.ValueMessages, GetEntryFunc, [this](const FObjectMessageValueMessage& Msg, TSharedPtr<FObjectDashboardEntry>* OutEntry) { if (OutEntry != nullptr) { FObjectDashboardEntry& EntryRef = *OutEntry->Get(); EntryRef.Value = Msg.Value; } })
157 Вызывает ProcessMessageQueue<FObjectMessageDestroyedMessage>(TraceMessages.DestroyedMessages, GetEntryFunc, [this](const FObjectMessageDestroyedMessage& Msg, TSharedPtr<FObjectDashboardEntry>* OutEntry) { if (OutEntry != nullptr) { RemoveDeviceEntry(Msg.DeviceId, Msg.ID); } })
166 Возвращает true
```

<a id="sym-102923"></a>

## PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660202

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 108 · function

```
PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660202(const FObjectMessageBase& Msg)
```

Лямбда AST · строки 108–127

```
107 Захват лямбды — [this]
109 Объявляет — TSharedPtr<FObjectDashboardEntry>* ToReturn = nullptr;
111 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.ID, [&ToReturn, &Msg](TSharedPtr<FObjectDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FObjectDashboardEntry>(); Entry->DeviceId = Msg.DeviceId; Entry->ID = Msg.ID; } Entry->Timestamp = Msg.Timestamp; ToReturn = &Entry; })
126 Возвращает ToReturn
```

<a id="sym-102924"></a>

## PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660202::__anond8a39a660302

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 112 · function

```
PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660202::__anond8a39a660302(TSharedPtr<FObjectDashboardEntry>& Entry)
```

Лямбда AST · строки 112–124

```
111 Захват лямбды — [&ToReturn, &Msg]
113 Если (!Entry.IsValid())
115   Записывает в Entry значение MakeShared<FObjectDashboardEntry>()
117   Записывает в Entry->DeviceId значение Msg.DeviceId
118   Записывает в Entry->ID значение Msg.ID
121 Записывает в Entry->Timestamp значение Msg.Timestamp
123 Записывает в ToReturn значение &Entry
```

<a id="sym-102925"></a>

## PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660402

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 130 · function

```
PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660402(const FObjectMessageBase& Msg)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this]
131 Возвращает FindDeviceEntry(Msg.DeviceId, Msg.ID)
```

<a id="sym-102926"></a>

## PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660502

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 137 · function

```
PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660502(const FObjectMessageCreatedMessage& Msg, TSharedPtr<FObjectDashboardEntry>* OutEntry)
```

Лямбда AST · строки 137–143

```
136 Захват лямбды — [this]
138 Если (OutEntry != nullptr)
140   Объявляет — FObjectDashboardEntry& EntryRef = *OutEntry->Get();
141   Записывает в EntryRef.Name значение Msg.Name
```

<a id="sym-102927"></a>

## PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660602

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 148 · function

```
PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660602(const FObjectMessageValueMessage& Msg, TSharedPtr<FObjectDashboardEntry>* OutEntry)
```

Лямбда AST · строки 148–154

```
147 Захват лямбды — [this]
149 Если (OutEntry != nullptr)
151   Объявляет — FObjectDashboardEntry& EntryRef = *OutEntry->Get();
152   Записывает в EntryRef.Value значение Msg.Value
```

<a id="sym-102928"></a>

## PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660702

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 159 · function

```
PLUGIN_NAME::FObjectTraceProvider::ProcessMessages::__anond8a39a660702(const FObjectMessageDestroyedMessage& Msg, TSharedPtr<FObjectDashboardEntry>* OutEntry)
```

Лямбда AST · строки 159–164

```
158 Захват лямбды — [this]
160 Если (OutEntry != nullptr)
162   Вызывает RemoveDeviceEntry(Msg.DeviceId, Msg.ID)
```

<a id="sym-102929"></a>

## PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 169 · function

```
void PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

AST · строки 169–228

```
171 Объявляет — using namespace ::UE::Audio::Insights;
173 Вызывает DeviceDataMap.Empty()
175 Объявляет — const FAudioInsightsCacheManager& CacheManager = IAudioInsightsModule::GetChecked().GetCacheManager();
178 Вызывает CacheManager.IterateTo<FObjectMessageCreatedMessage>(ObjectMessageNames::CreatedName, TimeMarker, [this](const FObjectMessageCreatedMessage& Msg) { UpdateDeviceEntry(Msg.DeviceId, Msg.ID, [&Msg](TSharedPtr<FObjectDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FObjectDashboardEntry>(); Entry->DeviceId = Msg.DeviceId; Entry->ID = Msg.ID; } Entry->Timestamp = Msg.Timestamp; Entry->Name = Msg.Name; }); })
196 Вызывает CacheManager.IterateTo<FObjectMessageDestroyedMessage>(ObjectMessageNames::DestroyedName, TimeMarker, [this](const FObjectMessageDestroyedMessage& Msg) { auto* OutEntry = FindDeviceEntry(Msg.DeviceId, Msg.ID); if (OutEntry != nullptr && (*OutEntry)->Timestamp < Msg.Timestamp) { RemoveDeviceEntry(Msg.DeviceId, Msg.ID); } })
209 Объявляет — const FDeviceData* DeviceData = FindFilteredDeviceData();
211 Если (DeviceData != nullptr)
213   Перебор — for (auto& [ID, Entry] : *DeviceData)
215     Объявляет — const FObjectMessageValueMessage* FoundMessage = CacheManager.FindClosestMessage<FObjectMessageValueMessage>( ObjectMessageNames::ValueName, TimeMarker, ID);
218     Если (FoundMessage != nullptr)
220       Записывает в Entry->Timestamp значение FoundMessage->Timestamp
221       Записывает в Entry->Value значение FoundMessage->Value
227 Вызывает FTraceProviderBase::OnTimingViewTimeMarkerChanged(TimeMarker)
```

<a id="sym-102930"></a>

## PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged::__anond8a39a660802

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 180 · function

```
PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged::__anond8a39a660802(const FObjectMessageCreatedMessage& Msg)
```

Лямбда AST · строки 180–193

```
179 Захват лямбды — [this]
181 Вызывает UpdateDeviceEntry(Msg.DeviceId, Msg.ID, [&Msg](TSharedPtr<FObjectDashboardEntry>& Entry) { if (!Entry.IsValid()) { Entry = MakeShared<FObjectDashboardEntry>(); Entry->DeviceId = Msg.DeviceId; Entry->ID = Msg.ID; } Entry->Timestamp = Msg.Timestamp; Entry->Name = Msg.Name; })
```

<a id="sym-102931"></a>

## PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged::__anond8a39a660802::__anond8a39a660902

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 182 · function

```
PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged::__anond8a39a660802::__anond8a39a660902(TSharedPtr<FObjectDashboardEntry>& Entry)
```

Лямбда AST · строки 182–192

```
181 Захват лямбды — [&Msg]
183 Если (!Entry.IsValid())
185   Записывает в Entry значение MakeShared<FObjectDashboardEntry>()
186   Записывает в Entry->DeviceId значение Msg.DeviceId
187   Записывает в Entry->ID значение Msg.ID
190 Записывает в Entry->Timestamp значение Msg.Timestamp
191 Записывает в Entry->Name значение Msg.Name
```

<a id="sym-102932"></a>

## PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged::__anond8a39a660a02

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.cpp, строка 198 · function

```
PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged::__anond8a39a660a02(const FObjectMessageDestroyedMessage& Msg)
```

Лямбда AST · строки 198–205

```
197 Захват лямбды — [this]
199 Объявляет — auto* OutEntry = FindDeviceEntry(Msg.DeviceId, Msg.ID);
201 Если (OutEntry != nullptr && (*OutEntry)->Timestamp < Msg.Timestamp)
203   Вызывает RemoveDeviceEntry(Msg.DeviceId, Msg.ID)
```

<a id="sym-102933"></a>

## PLUGIN_NAME::FObjectTraceProvider::FObjectTraceProvider

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.h, строка 24 · prototype

```
PLUGIN_NAME::FObjectTraceProvider::FObjectTraceProvider()
```

[Разбор связанной реализации](symbols-0103.md#sym-102916)

<a id="sym-102934"></a>

## PLUGIN_NAME::FObjectTraceProvider::~FObjectTraceProvider

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.h, строка 25 · prototype

```
PLUGIN_NAME::FObjectTraceProvider::~FObjectTraceProvider()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102935"></a>

## PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.h, строка 34 · prototype

```
UE::Trace::IAnalyzer * PLUGIN_NAME::FObjectTraceProvider::ConstructAnalyzer(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0103.md#sym-102918)

Комментарий исходника

```
Constructs a trace analyzer that runs on the trace analysis thread.
The analyzer is defined as an inner class because each provider needs
its own set of route IDs and message-type handling logic.
OnAnalysisBegin registers trace event routes; OnHandleEvent dispatches
incoming events to the appropriate message queue via CacheMessage.
```

<a id="sym-102936"></a>

## PLUGIN_NAME::FObjectTraceProvider::GetName_Static

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.h, строка 39 · prototype

```
FName PLUGIN_NAME::FObjectTraceProvider::GetName_Static()
```

[Разбор связанной реализации](symbols-0103.md#sym-102917)

Комментарий исходника

```
All providers should have a GetName_Static call so that FTraceDashboardViewFactoryBase::FindProvider can use it.
```

<a id="sym-102937"></a>

## PLUGIN_NAME::FObjectTraceProvider::ProcessMessages

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.h, строка 50 · prototype

```
bool PLUGIN_NAME::FObjectTraceProvider::ProcessMessages()
```

[Разбор связанной реализации](symbols-0103.md#sym-102922)

Комментарий исходника

```
Called on the game thread via FTSTicker to drain message queues and update dashboard entries.
Uses a two-step pattern per message type:
1. A "get or create entry" lambda that finds or creates the dashboard entry for a message's ID
2. A processing lambda that applies message-specific data to that entry
ProcessMessageQueue (from TDeviceDataMapTraceProvider) handles thread-safe dequeue
and invokes both lambdas for each message.
```

<a id="sym-102938"></a>

## PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Providers/ObjectTraceProvider.h, строка 57 · prototype

```
void PLUGIN_NAME::FObjectTraceProvider::OnTimingViewTimeMarkerChanged(double TimeMarker)
```

[Разбор связанной реализации](symbols-0103.md#sym-102929)

Комментарий исходника

```
Called when the user scrubs the timeline in the Timing Insights view.
Reconstructs dashboard state at the given TimeMarker by replaying cached
Created/Destroyed messages, then finding the closest Value per survivor.
```

<a id="sym-102939"></a>

## PLUGIN_NAME::FObjectDashboardViewFactoryPrivate::CastEntry

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 22 · function

```
const FObjectDashboardEntry & PLUGIN_NAME::FObjectDashboardViewFactoryPrivate::CastEntry(const IDashboardDataViewEntry & InData)
```

Границы Ctags · строки 22–25

```
24 Возвращает static_cast<const FObjectDashboardEntry&>(InData)
```

<a id="sym-102940"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::FObjectDashboardViewFactory

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 30 · function

```
PLUGIN_NAME::FObjectDashboardViewFactory::FObjectDashboardViewFactory()
```

AST · строки 30–44

```
32 Объявляет — IAudioInsightsTraceModule& InsightsTraceModule = IAudioInsightsModule::GetChecked().GetTraceModule();
34 Объявляет — TSharedPtr<FObjectTraceProvider> Provider = MakeShared<FObjectTraceProvider>();
35 Вызывает InsightsTraceModule.AddTraceProvider(Provider)
37 Записывает в Providers значение { StaticCastSharedPtr<FTraceProviderBase>(Provider) }
42 Записывает в SortByColumn значение FObjectDashboardViewFactoryPrivate::NameColumnName
43 Записывает в SortMode значение EColumnSortMode::Ascending
```

<a id="sym-102941"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 46 · function

```
FName PLUGIN_NAME::FObjectDashboardViewFactory::GetName() const
```

AST · строки 46–49

```
48 Возвращает PLUGIN_NAME::ObjectDashboardViewFactoryName
```

<a id="sym-102942"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 51 · function

```
FText PLUGIN_NAME::FObjectDashboardViewFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "Object_Name", "Object". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LOCTEXT("Object_Name", "Object")
```

<a id="sym-102943"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetIcon

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 56 · function

```
FSlateIcon PLUGIN_NAME::FObjectDashboardViewFactory::GetIcon() const
```

AST · строки 56–61

```
60 Возвращает UE::Audio::Insights::FSlateStyle::Get().CreateIcon("AudioInsights.Icon.Dashboard")
```

<a id="sym-102944"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 63 · function

```
EDefaultDashboardTabStack PLUGIN_NAME::FObjectDashboardViewFactory::GetDefaultTabStack() const
```

AST · строки 63–66

```
65 Возвращает EDefaultDashboardTabStack::Log
```

<a id="sym-102945"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 68 · function

```
TSharedRef<SWidget> PLUGIN_NAME::FObjectDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

Возвращает результат FTraceTableDashboardViewFactory::MakeWidget с аргументами OwnerTab, SpawnTabArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FTraceTableDashboardViewFactory::MakeWidget(OwnerTab, SpawnTabArgs)
```

<a id="sym-102946"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 73 · function

```
const TMap<FName,FTraceTableDashboardViewFactory::FColumnData> & PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns() const
```

Границы Ctags · строки 73–114

```
75 Объявляет — using namespace FObjectDashboardViewFactoryPrivate;
77 Объявляет — auto CreateColumnData = []() { return TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { NameColumnName, { LOCTEXT("ObjectDashboard_NameColumnDisplayName", "Name"), [](const IDashboardDataViewEntry& InData) { return CastEntry(InData).GetDisplayName(); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.85f /* FillWidth */ } }, { ValueColumnName, { LOCTEXT("ObjectDashboard_ValueColumnDisplayName", "Value"), [](const IDashboardDataViewEntry& InData) { const FObjectDashboardEntry& ObjectDashboardEntry = CastEntry(InData); return FText::AsNumber(ObjectDashboardEntry.Value); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.15f /* FillWidth */ } } }; };
111 Объявляет — static const TMap<FName, FTraceTableDashboardViewFactory::FColumnData> ColumnData = CreateColumnData();
113 Возвращает ColumnData
```

<a id="sym-102947"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns::__anonff6d70370102

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 78 · function

```
PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns::__anonff6d70370102()
```

Лямбда AST · строки 78–109

```
77 Захват лямбды — []
79 Возвращает TMap<FName, FTraceTableDashboardViewFactory::FColumnData> { { NameColumnName, { LOCTEXT("ObjectDashboard_NameColumnDisplayName", "Name"), [](const IDashboardDataViewEntry& InData) { return CastEntry(InData).GetDisplayName(); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.85f /* FillWidth */ } }, { ValueColumnName, { LOCTEXT("ObjectDashboard_ValueColumnDisplayName", "Value"), [](const IDashboardDataViewEntry& InData) { const FObjectDashboardEntry& ObjectDashboardEntry = CastEntry(InData); return FText::AsNumber(ObjectDashboardEntry.Value); }, nullptr /*GetIconName*/, false /* bDefaultHidden */, 0.15f /* FillWidth */ } } }
```

<a id="sym-102948"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns::__anonff6d70370102::__anonff6d70370202

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 86 · function

```
PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns::__anonff6d70370102::__anonff6d70370202(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — []
87 Возвращает CastEntry(InData).GetDisplayName()
```

<a id="sym-102949"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns::__anonff6d70370102::__anonff6d70370302

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 99 · function

```
PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns::__anonff6d70370102::__anonff6d70370302(const IDashboardDataViewEntry& InData)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — []
100 Объявляет — const FObjectDashboardEntry& ObjectDashboardEntry = CastEntry(InData);
101 Возвращает FText::AsNumber(ObjectDashboardEntry.Value)
```

<a id="sym-102950"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 116 · function

```
void PLUGIN_NAME::FObjectDashboardViewFactory::ProcessEntries(EProcessReason Reason)
```

AST · строки 116–125

```
118 Объявляет — const FString FilterString = GetSearchFilterText().ToString();
120 Вызывает FilterEntries<FObjectTraceProvider>([&FilterString](const IDashboardDataViewEntry& Entry) { const FObjectDashboardEntry& DashboardEntry = static_cast<const FObjectDashboardEntry&>(Entry); return DashboardEntry.GetDisplayName().ToString().Contains(FilterString); })
```

<a id="sym-102951"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::ProcessEntries::__anonff6d70370402

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 121 · function

```
PLUGIN_NAME::FObjectDashboardViewFactory::ProcessEntries::__anonff6d70370402(const IDashboardDataViewEntry& Entry)
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [&FilterString]
122 Объявляет — const FObjectDashboardEntry& DashboardEntry = static_cast<const FObjectDashboardEntry&>(Entry);
123 Возвращает DashboardEntry.GetDisplayName().ToString().Contains(FilterString)
```

<a id="sym-102952"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::SortTable

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 127 · function

```
void PLUGIN_NAME::FObjectDashboardViewFactory::SortTable()
```

AST · строки 127–157

```
129 Объявляет — using namespace FObjectDashboardViewFactoryPrivate;
131 Если (SortByColumn == NameColumnName)
133   Вызывает SortByPredicate<FObjectDashboardEntry>([](const FObjectDashboardEntry& First, const FObjectDashboardEntry& Second) { const int32 NameComparison = First.GetDisplayName().CompareToCaseIgnored(Second.GetDisplayName()); if (NameComparison != 0) { return NameComparison < 0; } return First.ID < Second.ID; })
145 Иначе
145   Если (SortByColumn == ValueColumnName)
147     Вызывает SortByPredicate<FObjectDashboardEntry>([](const FObjectDashboardEntry& First, const FObjectDashboardEntry& Second) { if (!FMath::IsNearlyEqual(First.Value, Second.Value, UE_KINDA_SMALL_NUMBER)) { return First.Value < Second.Value; } return First.ID < Second.ID; })
```

<a id="sym-102953"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::SortTable::__anonff6d70370502

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 134 · function

```
PLUGIN_NAME::FObjectDashboardViewFactory::SortTable::__anonff6d70370502(const FObjectDashboardEntry& First, const FObjectDashboardEntry& Second)
```

Лямбда AST · строки 134–143

```
133 Захват лямбды — []
135 Объявляет — const int32 NameComparison = First.GetDisplayName().CompareToCaseIgnored(Second.GetDisplayName());
137 Если (NameComparison != 0)
139   Возвращает NameComparison < 0
142 Возвращает First.ID < Second.ID
```

<a id="sym-102954"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::SortTable::__anonff6d70370602

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.cpp, строка 148 · function

```
PLUGIN_NAME::FObjectDashboardViewFactory::SortTable::__anonff6d70370602(const FObjectDashboardEntry& First, const FObjectDashboardEntry& Second)
```

Лямбда AST · строки 148–155

```
147 Захват лямбды — []
149 Если (!FMath::IsNearlyEqual(First.Value, Second.Value, UE_KINDA_SMALL_NUMBER))
151   Возвращает First.Value < Second.Value
154 Возвращает First.ID < Second.ID
```

<a id="sym-102955"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::FObjectDashboardViewFactory

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 28 · prototype

```
PLUGIN_NAME::FObjectDashboardViewFactory::FObjectDashboardViewFactory()
```

[Разбор связанной реализации](symbols-0103.md#sym-102940)

<a id="sym-102956"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::~FObjectDashboardViewFactory

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 29 · prototype

```
PLUGIN_NAME::FObjectDashboardViewFactory::~FObjectDashboardViewFactory()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102957"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 31 · prototype

```
FName PLUGIN_NAME::FObjectDashboardViewFactory::GetName() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102941)

<a id="sym-102958"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetDisplayName

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 32 · prototype

```
FText PLUGIN_NAME::FObjectDashboardViewFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102942)

<a id="sym-102959"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetIcon

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 33 · prototype

```
FSlateIcon PLUGIN_NAME::FObjectDashboardViewFactory::GetIcon() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102943)

<a id="sym-102960"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetDefaultTabStack

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 34 · prototype

```
UE::Audio::Insights::EDefaultDashboardTabStack PLUGIN_NAME::FObjectDashboardViewFactory::GetDefaultTabStack() const
```

[Разбор связанной реализации](symbols-0103.md#sym-102944)

<a id="sym-102961"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::MakeWidget

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 37 · prototype

```
TSharedRef<SWidget> PLUGIN_NAME::FObjectDashboardViewFactory::MakeWidget(TSharedRef<SDockTab> OwnerTab,const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0103.md#sym-102945)

<a id="sym-102962"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 39 · prototype

```
const TMap<FName,FColumnData> & PLUGIN_NAME::FObjectDashboardViewFactory::GetColumns() const
```

Реализация для этой записи пока не установлена.

<a id="sym-102963"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::ProcessEntries

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 40 · prototype

```
void PLUGIN_NAME::FObjectDashboardViewFactory::ProcessEntries(EProcessReason Reason)
```

[Разбор связанной реализации](symbols-0103.md#sym-102950)

<a id="sym-102964"></a>

## PLUGIN_NAME::FObjectDashboardViewFactory::SortTable

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/Private/Views/ObjectDashboardViewFactory.h, строка 41 · prototype

```
void PLUGIN_NAME::FObjectDashboardViewFactory::SortTable()
```

[Разбор связанной реализации](symbols-0103.md#sym-102952)

<a id="sym-102965"></a>

## UAudioInsightsBlueprintLibrary::LogAudioInsightsEvent

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsBlueprintLibrary.cpp, строка 14 · function

```
void UAudioInsightsBlueprintLibrary::LogAudioInsightsEvent(const UObject * WorldContextObject,const FString & EventName,const USoundBase * SoundAsset,const AActor * Actor)
```

AST · строки 14–53

```
16 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
17   Если (GEngine == nullptr || !GEngine->UseSound())
19     Завершает вызов без значения
22   Объявляет — const TObjectPtr<UWorld> ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
23   Если (ThisWorld == nullptr || !ThisWorld->bAllowAudioPlayback)
25     Завершает вызов без значения
28   Если (const FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
30     Объявляет — const TObjectPtr<UObject> SoundObjectPtr = SoundAsset != nullptr ? FSoftObjectPath(SoundAsset->GetPathName()).ResolveObject() : nullptr;
31     Объявляет — const FString AssetPathName = SoundObjectPtr != nullptr ? SoundObjectPtr->GetPathName() : FString();
32     Объявляет — const FString SoundBaseClassName = SoundObjectPtr != nullptr ? Audio::Trace::Util::GetSoundBaseAssetName(SoundObjectPtr->GetClass()) : FString();
34     Объявляет — const FString ActorLabel = Actor != nullptr ? Actor->GetActorNameOrLabel() : FString();
35     Объявляет — FString ActorIconName;
36     Ветка препроцессора — #if WITH_EDITOR
37       Если (Actor != nullptr)
39         Объявляет — FName IconName = Actor->GetCustomIconName();
40         Если (IconName == NAME_None)
43           Записывает в IconName значение FSlateIconFinder::FindIconForClass(Actor->GetClass()).GetStyleName()
46         Записывает в ActorIconName значение IconName.ToString()
50     Вызывает Audio::Trace::EventLog::SendEvent(AudioDevice->DeviceID, EventName, INDEX_NONE, AssetPathName, ActorLabel, ActorIconName, SoundBaseClassName)
```

<a id="sym-102966"></a>

## UAudioInsightsBlueprintLibrary::LogAudioInsightsEventForAudioComponent

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsBlueprintLibrary.cpp, строка 55 · function

```
void UAudioInsightsBlueprintLibrary::LogAudioInsightsEventForAudioComponent(const UObject * WorldContextObject,const FString & EventName,const UAudioComponent * AudioComponent)
```

AST · строки 55–87

```
57 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
58   Если (GEngine == nullptr || !GEngine->UseSound() || AudioComponent == nullptr)
60     Завершает вызов без значения
63   Объявляет — const TObjectPtr<UWorld> ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
64   Если (ThisWorld == nullptr || !ThisWorld->bAllowAudioPlayback)
66     Завершает вызов без значения
69   Если (FAudioDeviceHandle AudioDevice = ThisWorld->GetAudioDevice())
71     Объявляет — const Audio::FDeviceId AudioDeviceID = AudioDevice->DeviceID;
72     Вызывает AudioDevice->SendCommandToActiveSounds(AudioComponent->GetAudioComponentID(), [AudioDeviceID, EventName](FActiveSound& ActiveSound) { FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager(); if (AudioDeviceManager) { FAudioDeviceHandle AudioDevice = AudioDeviceManager->GetAudioDevice(AudioDeviceID); if (AudioDevice.IsValid()) { Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound, EventName); } } })
```

<a id="sym-102967"></a>

## UAudioInsightsBlueprintLibrary::LogAudioInsightsEventForAudioComponent::__anon55b811120102

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsBlueprintLibrary.cpp, строка 73 · function

```
UAudioInsightsBlueprintLibrary::LogAudioInsightsEventForAudioComponent::__anon55b811120102(FActiveSound& ActiveSound)
```

Лямбда AST · строки 73–84

```
72 Захват лямбды — [AudioDeviceID, EventName]
74 Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
76 Если (AudioDeviceManager)
78   Объявляет — FAudioDeviceHandle AudioDevice = AudioDeviceManager->GetAudioDevice(AudioDeviceID);
79   Если (AudioDevice.IsValid())
81     Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound, EventName)
```

<a id="sym-102968"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::StartupModule

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.cpp, строка 8 · function

```
void UE::Audio::Insights::FAudioInsightsRuntimeModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-102969"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::ShutdownModule

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.cpp, строка 12 · function

```
void UE::Audio::Insights::FAudioInsightsRuntimeModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-102970"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::FAudioInsightsRuntimeModule

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.h, строка 11 · prototype

```
UE::Audio::Insights::FAudioInsightsRuntimeModule::FAudioInsightsRuntimeModule()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102971"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::~FAudioInsightsRuntimeModule

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.h, строка 12 · prototype

```
UE::Audio::Insights::FAudioInsightsRuntimeModule::~FAudioInsightsRuntimeModule()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-102972"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::FAudioInsightsRuntimeModule

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.h, строка 14 · prototype

```
UE::Audio::Insights::FAudioInsightsRuntimeModule::FAudioInsightsRuntimeModule(const FAudioInsightsRuntimeModule &)
```

Явное объявление · строки 14–14

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-102973"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::operator =

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.h, строка 15 · prototype

```
FAudioInsightsRuntimeModule & UE::Audio::Insights::FAudioInsightsRuntimeModule::operator =(const FAudioInsightsRuntimeModule &)
```

Явное объявление · строки 15–15

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-102974"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::FAudioInsightsRuntimeModule

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.h, строка 16 · prototype

```
UE::Audio::Insights::FAudioInsightsRuntimeModule::FAudioInsightsRuntimeModule(FAudioInsightsRuntimeModule &&)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-102975"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::operator =

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.h, строка 17 · prototype

```
FAudioInsightsRuntimeModule & UE::Audio::Insights::FAudioInsightsRuntimeModule::operator =(FAudioInsightsRuntimeModule &&)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-102976"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::StartupModule

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.h, строка 19 · prototype

```
void UE::Audio::Insights::FAudioInsightsRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0103.md#sym-102968)

<a id="sym-102977"></a>

## UE::Audio::Insights::FAudioInsightsRuntimeModule::ShutdownModule

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Private/AudioInsightsRuntimeModule.h, строка 20 · prototype

```
void UE::Audio::Insights::FAudioInsightsRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0103.md#sym-102969)

<a id="sym-102978"></a>

## UAudioInsightsBlueprintLibrary::LogAudioInsightsEvent

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Public/AudioInsightsBlueprintLibrary.h, строка 31 · prototype

```
UE_API void UAudioInsightsBlueprintLibrary::LogAudioInsightsEvent(const UObject * WorldContextObject,const FString & EventName,const USoundBase * SoundAsset=nullptr,const AActor * Actor=nullptr)
```

[Разбор связанной реализации](symbols-0103.md#sym-102965)

Комментарий исходника

```
Send an event message to the Audio Insights event log.
The filter category for the event can be added in the Audio Insights editor preferences
Requires the Audio Insights plug-in to be enabled.
@param EventName - the name that will appear in the event log for this event.
@param SoundAsset (optional) - the sound asset associated with this event.
@param Actor (optional) - the actor associated with this event.
```

<a id="sym-102979"></a>

## UAudioInsightsBlueprintLibrary::LogAudioInsightsEventForAudioComponent

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/Public/AudioInsightsBlueprintLibrary.h, строка 41 · prototype

```
UE_API void UAudioInsightsBlueprintLibrary::LogAudioInsightsEventForAudioComponent(const UObject * WorldContextObject,const FString & EventName,const class UAudioComponent * AudioComponent)
```

[Разбор связанной реализации](symbols-0103.md#sym-102966)

Комментарий исходника

```
Send an event message to the Audio Insights event log for a given AudioComponent.
The filter category for the event can be added in the Audio Insights editor preferences
Requires the Audio Insights plug-in to be enabled.
@param EventName - the name that will appear in the event log for this event
@param AudioComponent - the AudioComponent associated with this event
```

<a id="sym-102980"></a>

## AudioModulationInsights::GetModulatorTraceTypeName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationDataTypes.h, строка 35 · function

```
FText AudioModulationInsights::GetModulatorTraceTypeName(const EModulatorTraceType InModulatorTraceType)
```

AST · строки 35–47

```
37 Выбор ветви — switch (InModulatorTraceType)
39   Ветка EModulatorTraceType::ControlBus
39     Возвращает LOCTEXT("AudioModulation_ModulatorTypeControlBus", "Control Bus")
40   Ветка EModulatorTraceType::ControlBusMix
40     Возвращает LOCTEXT("AudioModulation_ModulatorTypeBusMix", "Bus Mix")
41   Ветка EModulatorTraceType::Generator
41     Возвращает LOCTEXT("AudioModulation_ModulatorTypeGenerator", "Generator")
42   Ветка EModulatorTraceType::ParameterPatch
42     Возвращает LOCTEXT("AudioModulation_ModulatorTypePatch", "Parameter Patch")
43   Ветка EModulatorTraceType::COUNT
43     Выходит из ближайшего цикла или switch — break;
46 Возвращает FText::GetEmpty()
```

<a id="sym-102981"></a>

## FAudioModulationInsightsModule::StartupModule

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsModule.cpp, строка 12 · function

```
void FAudioModulationInsightsModule::StartupModule()
```

AST · строки 12–44

```
15 Если (!IsRunningCommandlet())
17   Ветка препроцессора — #if WITH_EDITOR
18     Объявляет — IAudioInsightsEditorModule& AudioInsightsModule = IAudioInsightsEditorModule::GetChecked();
19     Ветка препроцессора — #else
20       Объявляет — IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetChecked();
23   Записывает в AudioModulationDashboardViewFactory значение MakeShared<AudioModulationInsights::FAudioModulationDashboardViewFactory>()
24   Вызывает AudioInsightsModule.RegisterDashboardViewFactory(AudioModulationDashboardViewFactory.ToSharedRef())
26   Вызывает AudioInsightsModule.RegisterEventLogCategories( { { "Modulation", { "Modulator Activated", "Modulator Deactivated" } } })
37   Вызывает AudioInsightsModule.RegisterEventLogDisplayNames( { { TEXT("Modulation"), LOCTEXT("EventLogCategory_Modulation", "Modulation") }, { TEXT("Modulator Activated"), LOCTEXT("EventLogTraceMessage_ModulatorActivated", "Modulator Activated") }, { TEXT("Modulator Deactivated"), LOCTEXT("EventLogTraceMessage_ModulatorDeactivated", "Modulator Deactivated") }, })
```

<a id="sym-102982"></a>

## FAudioModulationInsightsModule::ShutdownModule

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsModule.cpp, строка 46 · function

```
void FAudioModulationInsightsModule::ShutdownModule()
```

AST · строки 46–71

```
48 Если (!IsRunningCommandlet())
50   Ветка препроцессора — #if WITH_EDITOR
51     Если (!IAudioInsightsEditorModule::IsModuleLoaded())
53       Завершает вызов без значения
56     Объявляет — IAudioInsightsEditorModule& AudioInsightsModule = IAudioInsightsEditorModule::GetChecked();
57     Ветка препроцессора — #else
58       Если (!IAudioInsightsModule::IsModuleLoaded())
60         Завершает вызов без значения
63       Объявляет — IAudioInsightsModule& AudioInsightsModule = IAudioInsightsModule::GetChecked();
66   Если (AudioModulationDashboardViewFactory.IsValid())
68     Вызывает AudioInsightsModule.UnregisterDashboardViewFactory(AudioModulationDashboardViewFactory->GetName())
```

<a id="sym-102983"></a>

## IMPLEMENT_MODULE

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsModule.cpp, строка 73 · prototype

```
IMPLEMENT_MODULE(FAudioModulationInsightsModule,AudioModulationInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-102984"></a>

## FAudioModulationInsightsStyle::FAudioModulationInsightsStyle

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.cpp, строка 15 · function

```
FAudioModulationInsightsStyle::FAudioModulationInsightsStyle()
```

AST · строки 15–37

```
16 Инициализирует — : FSlateStyleSet(GetStyleName())
18 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
21 Объявляет — const TSharedPtr<const IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
22 Если (Plugin.IsValid())
24   Вызывает SetContentRoot(Plugin->GetBaseDir() / "Resources")
27 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / "Slate")
30 Объявляет — const FVector2D Icon16(16.0f, 16.0f);
32 Вызывает Set("ControlBus", new IMAGE_BRUSH(TEXT("control_bus"), Icon16))
33 Вызывает Set("ControlBusMix", new IMAGE_BRUSH(TEXT("control_bus_mix"), Icon16))
36 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-102985"></a>

## FAudioModulationInsightsStyle::~FAudioModulationInsightsStyle

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.cpp, строка 39 · function

```
FAudioModulationInsightsStyle::~FAudioModulationInsightsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-102986"></a>

## FAudioModulationInsightsStyle::Get

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.cpp, строка 44 · function

```
const FAudioModulationInsightsStyle & FAudioModulationInsightsStyle::Get()
```

Границы Ctags · строки 44–48

```
46 Объявляет — static FAudioModulationInsightsStyle AudioModulationInsightsStyle;
47 Возвращает AudioModulationInsightsStyle
```

<a id="sym-102987"></a>

## FAudioModulationInsightsStyle::GetStyleName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.cpp, строка 50 · function

```
const FName & FAudioModulationInsightsStyle::GetStyleName()
```

Границы Ctags · строки 50–54

```
52 Объявляет — static const FName StyleName = "AudioModulationInsightsStyle";
53 Возвращает StyleName
```

<a id="sym-102988"></a>

## FAudioModulationInsightsStyle::CreateIcon

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.cpp, строка 56 · function

```
FSlateIcon FAudioModulationInsightsStyle::CreateIcon(const FName & InName) const
```

AST · строки 56–59

```
58 Возвращает { GetStyleName(), InName }
```

<a id="sym-102989"></a>

## FAudioModulationInsightsStyle::FAudioModulationInsightsStyle

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.h, строка 12 · prototype

```
FAudioModulationInsightsStyle::FAudioModulationInsightsStyle()
```

[Разбор связанной реализации](symbols-0103.md#sym-102984)

<a id="sym-102990"></a>

## FAudioModulationInsightsStyle::~FAudioModulationInsightsStyle

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.h, строка 13 · prototype

```
FAudioModulationInsightsStyle::~FAudioModulationInsightsStyle()
```

[Разбор связанной реализации](symbols-0103.md#sym-102985)

<a id="sym-102991"></a>

## FAudioModulationInsightsStyle::Get

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.h, строка 15 · prototype

```
const FAudioModulationInsightsStyle & FAudioModulationInsightsStyle::Get()
```

[Разбор связанной реализации](symbols-0103.md#sym-102986)

<a id="sym-102992"></a>

## FAudioModulationInsightsStyle::GetStyleName

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.h, строка 16 · prototype

```
const FName & FAudioModulationInsightsStyle::GetStyleName()
```

[Разбор связанной реализации](symbols-0103.md#sym-102987)

<a id="sym-102993"></a>

## FAudioModulationInsightsStyle::CreateIcon

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/AudioModulationInsightsStyle.h, строка 18 · prototype

```
FSlateIcon FAudioModulationInsightsStyle::CreateIcon(const FName & InName) const
```

[Разбор связанной реализации](symbols-0103.md#sym-102988)

<a id="sym-102994"></a>

## AudioModulationInsights::FActivateModulatorTraceMessage::GetCacheWriteHandler

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 11 · function

```
UE::Audio::Insights::FCacheWriteHandler AudioModulationInsights::FActivateModulatorTraceMessage::GetCacheWriteHandler() const
```

AST · строки 11–37

```
13 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("ActivateModulatorTraceMessage")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("ModulatorId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ModulatorType"), UE::Trace::ETraceWriterFieldType::Uint8) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FActivateModulatorTraceMessage& Msg = static_cast<const FActivateModulatorTraceMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("ModulatorId", static_cast<uint32>(Msg.ModulatorId)) .Field("ModulatorType", static_cast<uint8>(Msg.ModulatorType)) .Field("Name", FStringView(Msg.ModulatorName)) .End(); } }
```

<a id="sym-102995"></a>

## AudioModulationInsights::FActivateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390102

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 15 · function

```
uint32 AudioModulationInsights::FActivateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390102()
```

Лямбда AST · строки 15–23

```
14 Захват лямбды — []
16 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("ActivateModulatorTraceMessage")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("ModulatorId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ModulatorType"), UE::Trace::ETraceWriterFieldType::Uint8) .Field(ANSITEXTVIEW("Name"), UE::Trace::ETraceWriterFieldType::WideString) .End()
```

<a id="sym-102996"></a>

## AudioModulationInsights::FActivateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390202

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 25 · function

```
AudioModulationInsights::FActivateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390202()
```

Лямбда AST · строки 25–35

```
24 Захват лямбды — []
26 Объявляет — const FActivateModulatorTraceMessage& Msg = static_cast<const FActivateModulatorTraceMessage&>(BaseMsg);
28 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("ModulatorId", static_cast<uint32>(Msg.ModulatorId)) .Field("ModulatorType", static_cast<uint8>(Msg.ModulatorType)) .Field("Name", FStringView(Msg.ModulatorName)) .End()
```

<a id="sym-102997"></a>

## AudioModulationInsights::FUpdateModulatorTraceMessage::GetCacheWriteHandler

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 39 · function

```
UE::Audio::Insights::FCacheWriteHandler AudioModulationInsights::FUpdateModulatorTraceMessage::GetCacheWriteHandler() const
```

AST · строки 39–69

```
41 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("UpdateModulatorTraceMessage")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("ModulatorId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ModulatorValue"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("IsBypassed"), UE::Trace::ETraceWriterFieldType::Bool) .Field(ANSITEXTVIEW("ContributingModulatorIds"), UE::Trace::ETraceWriterFieldType::Uint32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .Field(ANSITEXTVIEW("ContributingModulatorValues"), UE::Trace::ETraceWriterFieldType::Float32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FUpdateModulatorTraceMessage& Msg = static_cast<const FUpdateModulatorTraceMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("ModulatorId", static_cast<uint32>(Msg.ModulatorId)) .Field("ModulatorValue", Msg.ModulatorValue) .Field("IsBypassed", Msg.bIsBypassed) .Field("ContributingModulatorIds", TConstArrayView<uint32>(Msg.ContributingModulatorIds.GetData(), Msg.ContributingModulatorIds.Num())) .Field("ContributingModulatorValues", TConstArrayView<float>(Msg.ContributingModulatorValues.GetData(), Msg.ContributingModulatorValues.Num())) .End(); } }
```

<a id="sym-102998"></a>

## AudioModulationInsights::FUpdateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390302

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 43 · function

```
uint32 AudioModulationInsights::FUpdateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390302()
```

Лямбда AST · строки 43–53

```
42 Захват лямбды — []
44 Возвращает Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("UpdateModulatorTraceMessage")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("ModulatorId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("ModulatorValue"), UE::Trace::ETraceWriterFieldType::Float32) .Field(ANSITEXTVIEW("IsBypassed"), UE::Trace::ETraceWriterFieldType::Bool) .Field(ANSITEXTVIEW("ContributingModulatorIds"), UE::Trace::ETraceWriterFieldType::Uint32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .Field(ANSITEXTVIEW("ContributingModulatorValues"), UE::Trace::ETraceWriterFieldType::Float32 | UE::Trace::ETraceWriterFieldType::ArrayFlag) .End()
```

<a id="sym-102999"></a>

## AudioModulationInsights::FUpdateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390402

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 55 · function

```
AudioModulationInsights::FUpdateModulatorTraceMessage::GetCacheWriteHandler::__anonca3cf6390402()
```

Лямбда AST · строки 55–67

```
54 Захват лямбды — []
56 Объявляет — const FUpdateModulatorTraceMessage& Msg = static_cast<const FUpdateModulatorTraceMessage&>(BaseMsg);
58 Вызывает Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("ModulatorId", static_cast<uint32>(Msg.ModulatorId)) .Field("ModulatorValue", Msg.ModulatorValue) .Field("IsBypassed", Msg.bIsBypassed) .Field("ContributingModulatorIds", TConstArrayView<uint32>(Msg.ContributingModulatorIds.GetData(), Msg.ContributingModulatorIds.Num())) .Field("ContributingModulatorValues", TConstArrayView<float>(Msg.ContributingModulatorValues.GetData(), Msg.ContributingModulatorValues.Num())) .End()
```

<a id="sym-103000"></a>

## AudioModulationInsights::FDeactivateModulatorTraceMessage::GetCacheWriteHandler

Plugins/AudioModulationInsights/Source/AudioModulationInsights/Private/Messages/AudioModulationTraceMessages.cpp, строка 71 · function

```
UE::Audio::Insights::FCacheWriteHandler AudioModulationInsights::FDeactivateModulatorTraceMessage::GetCacheWriteHandler() const
```

AST · строки 71–93

```
73 Возвращает { [](UE::Trace::FTraceWriter& Writer) -> uint32 { return Writer.DeclareEvent(ANSITEXTVIEW("Audio"), ANSITEXTVIEW("DeactivateModulatorTraceMessage")) .Field(ANSITEXTVIEW("DeviceId"), UE::Trace::ETraceWriterFieldType::Uint32) .Field(ANSITEXTVIEW("Timestamp"), UE::Trace::ETraceWriterFieldType::Uint64) .Field(ANSITEXTVIEW("ModulatorId"), UE::Trace::ETraceWriterFieldType::Uint32) .End(); }, [](UE::Trace::FTraceWriter& Writer, uint32 EventId, const IAudioCachedMessage& BaseMsg, uint64 TimestampCycles) { const FDeactivateModulatorTraceMessage& Msg = static_cast<const FDeactivateModulatorTraceMessage&>(BaseMsg); Writer.WriteEvent(EventId) .Field("DeviceId", Msg.DeviceId) .Field("Timestamp", TimestampCycles) .Field("ModulatorId", static_cast<uint32>(Msg.ModulatorId)) .End(); } }
```


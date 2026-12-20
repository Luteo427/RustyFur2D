# Записи 1089001–1090000

[По модулям](README.md) · [Предыдущий том](symbols-1089.md) · [Следующий том](symbols-1091.md)

<a id="sym-1089001"></a>

## UE::Sequencer::EvaluateSingle

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.cpp, строка 90 · function

```
EItemFilterState UE::Sequencer::EvaluateSingle(const TViewModelPtr<IOutlinerExtension> & InItem,const FSequencerTrackFilter & InFilter,FRecursiveFilterOverrides & InOutOverrides)
```

AST · строки 90–107

```
96 Объявляет — const TOptional<EItemFilterState> Override = InOutOverrides.FindOverride(InFilter);
97 Объявляет — const FFilterResult FilterResult = Override ? FFilterResult(*Override, EFilterResultFlags::ApplyResultToChildren) : InFilter.Evaluate(InItem);
101 Если (EnumHasAnyFlags(FilterResult.Flags, EFilterResultFlags::ApplyResultToChildren))
103   Вызывает InOutOverrides.AddOverride(InFilter, FilterResult.ItemState)
106 Возвращает FilterResult.ItemState
```

<a id="sym-1089002"></a>

## UE::Sequencer::FFilterOverride::FFilterOverride

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.h, строка 25 · function

```
UE::Sequencer::FFilterOverride::FFilterOverride(const FSequencerTrackFilter & Filter UE_LIFETIMEBOUND,EItemFilterState ResultToApply)
```

AST · строки 25–28

```
26 Инициализирует — : Filter(Filter) , ResultToApply(ResultToApply)
28 Пустое тело функции.
```

<a id="sym-1089003"></a>

## UE::Sequencer::FRecursiveFilterOverrides::FindOverride

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.h, строка 37 · prototype

```
TOptional<EItemFilterState> UE::Sequencer::FRecursiveFilterOverrides::FindOverride(const FSequencerTrackFilter & InFilter) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088994)

<a id="sym-1089004"></a>

## UE::Sequencer::FRecursiveFilterOverrides::AddOverride

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.h, строка 38 · prototype

```
void UE::Sequencer::FRecursiveFilterOverrides::AddOverride(const FSequencerTrackFilter & InFilter,EItemFilterState InOverride)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088995)

<a id="sym-1089005"></a>

## UE::Sequencer::EvaluateDisjunctive

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.h, строка 42 · prototype

```
EItemFilterState UE::Sequencer::EvaluateDisjunctive(const TViewModelPtr<IOutlinerExtension> & InItem,TConstArrayView<TNotNull<FSequencerTrackFilter * >> InFilters,FRecursiveFilterOverrides & InOutOverrides)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088997)

Комментарий исходника

```
Runs all filters and returns Include if any filter passes.
```

<a id="sym-1089006"></a>

## UE::Sequencer::EvaluateConjunctive

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.h, строка 49 · prototype

```
EItemFilterState UE::Sequencer::EvaluateConjunctive(const TViewModelPtr<IOutlinerExtension> & InItem,TConstArrayView<TNotNull<FSequencerTrackFilter * >> InFilters,FRecursiveFilterOverrides & InOutOverrides)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088999)

Комментарий исходника

```
Runs all filters and returns Include if all filters pass.
```

<a id="sym-1089007"></a>

## UE::Sequencer::EvaluateSingle

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.h, строка 56 · prototype

```
EItemFilterState UE::Sequencer::EvaluateSingle(const TViewModelPtr<IOutlinerExtension> & InItem,const FSequencerTrackFilter & InFilter,FRecursiveFilterOverrides & InOutOverrides)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089001)

Комментарий исходника

```
Runs the filter and appends its result to FRecursiveFilterOverrides if the filter reports that the result applies to child items.
```

<a id="sym-1089008"></a>

## UE::Sequencer::OpenDialog_SaveCurrentFilterSetAsCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.cpp, строка 16 · function

```
void UE::Sequencer::OpenDialog_SaveCurrentFilterSetAsCustomTextFilter(const TSharedRef<ISequencerTrackFilters> & InFilterBar)
```

AST · строки 16–26

```
18 Объявляет — FCustomTextFilterData CustomTextFilterData;
19 Записывает в CustomTextFilterData.FilterString значение FText::FromString(InFilterBar->GenerateTextFilterStringFromEnabledFilters())
20 Если (CustomTextFilterData.FilterLabel.IsEmpty())
22   Записывает в CustomTextFilterData.FilterLabel значение LOCTEXT("NewFilterName", "New Filter Name")
25 Вызывает SSequencerCustomTextFilterDialog::CreateWindow_AddCustomTextFilter(InFilterBar, MoveTemp(CustomTextFilterData))
```

<a id="sym-1089009"></a>

## UE::Sequencer::OpenDialog_TextExpressionHelp

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.cpp, строка 28 · function

```
void UE::Sequencer::OpenDialog_TextExpressionHelp(const TSharedRef<ISequencerTrackFilters> & InFilterBar)
```

AST · строки 28–36

```
30 Объявляет — FFilterExpressionHelpDialogConfig Config;
31 Записывает в Config.IdentifierName значение TEXT("SequencerCustomTextFilterHelp")
32 Записывает в Config.DialogTitle значение LOCTEXT("SequencerCustomTextFilterHelp", "Sequencer Custom Text Filter Help")
33 Вызывает Config.AddCommonFilterHelpEntries<FSequencerTrackFilter>(InFilterBar)
35 Вызывает SFilterExpressionHelpDialog::Open(MoveTemp(Config))
```

<a id="sym-1089010"></a>

## UE::Sequencer::MakeAddFilterButton

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.cpp, строка 38 · function

```
TSharedRef<SComboButton> UE::Sequencer::MakeAddFilterButton(const TSharedRef<ISequencerTrackFilters> & InTrackFilters,FOnGetContent InGetMenuContent)
```

AST · строки 38–121

```
43 Объявляет — const TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Filter"))) .ColorAndOpacity_Lambda([WeakFilters = InTrackFilters.ToWeakPtr()] { const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin(); return Filters && Filters->AreFiltersMuted() ? FLinearColor(1.f, 1.f, 1.f, 0.2f) : FSlateColor::UseForeground(); });
52 Вызывает FilterImage->AddLayer( TAttribute<const FSlateBrush*>::CreateLambda([WeakFilters = InTrackFilters.ToWeakPtr()]() -> const FSlateBrush* { const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin(); if (!Filters || Filters->AreFiltersMuted() || !Filters->HasAnyFilterEnabled()) { return nullptr; } if (Filters->HasAnyFilterActive(false, false)) { return FAppStyle::Get().GetBrush(TEXT("Icons.BadgeModified")); } return FAppStyle::Get().GetBrush(TEXT("Icons.Badge")); }))
69 Объявляет — const TSharedRef<SComboButton> ComboButton = SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>(TEXT("SimpleComboButtonWithIcon"))) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText_Lambda([WeakFilters = InTrackFilters.ToWeakPtr()] { const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin(); if (!Filters) { return FText::GetEmpty(); } return FText::Format( LOCTEXT("AddFilterToolTip", "Open the Add Filter Menu to add or manage filters\n\n" "Shift + Click to temporarily mute all active filters\n\n{0}"), MakeHiddenAndIsolatedCountText_WithTotal(Filters->GetFilterData(), *Filters->GetHideIsolateFilter()) ); }) .OnComboBoxOpened_Lambda([WeakFilters = InTrackFilters.ToWeakPtr()] { const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin(); // Don't allow opening the menu if filters are muted or we are toggling the filter mute state if (!Filters || Filters->AreFiltersMuted() || FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { FSlateApplication::Get().DismissAllMenus(); } }) .OnGetMenuContent_Lambda([WeakFilters = InTrackFilters.ToWeakPtr(), InGetMenuContent = MoveTemp(InGetMenuContent)]() -> TSharedRef<SWidget> { const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin(); if (!Filters) { return SNullWidget::NullWidget; } if (FSlateApplication::Get().GetModifierKeys().IsShiftDown()) { Filters->MuteFilters(!Filters->AreFiltersMuted()); FSlateApplication::Get().DismissAllMenus(); return SNullWidget::NullWidget; } return InGetMenuContent.IsBound() ? InGetMenuContent.Execute() : SNullWidget::NullWidget; }) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ FilterImage.ToSharedRef() ];
118 Вызывает ComboButton->AddMetadata(MakeShared<FTagMetaData>(TEXT("SequencerTrackFiltersCombo")))
120 Возвращает ComboButton
```

<a id="sym-1089011"></a>

## UE::Sequencer::MakeAddFilterButton::__anon17824caa0102

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.cpp, строка 46 · function

```
UE::Sequencer::MakeAddFilterButton::__anon17824caa0102
```

Лямбда AST · строки 46–49

```
45 Захват лямбды — [WeakFilters = InTrackFilters.ToWeakPtr()]
47 Объявляет — const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin();
48 Возвращает Filters && Filters->AreFiltersMuted() ? FLinearColor(1.f, 1.f, 1.f, 0.2f) : FSlateColor::UseForeground()
```

<a id="sym-1089012"></a>

## UE::Sequencer::MakeAddFilterButton::__anon17824caa0202

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.cpp, строка 54 · function

```
const FSlateBrush * UE::Sequencer::MakeAddFilterButton::__anon17824caa0202()
```

Лямбда AST · строки 54–67

```
53 Захват лямбды — [WeakFilters = InTrackFilters.ToWeakPtr()]
55 Объявляет — const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin();
56 Если (!Filters || Filters->AreFiltersMuted() || !Filters->HasAnyFilterEnabled())
58   Возвращает nullptr
61 Если (Filters->HasAnyFilterActive(false, false))
63   Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.BadgeModified"))
66 Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.Badge"))
```

<a id="sym-1089013"></a>

## UE::Sequencer::MakeAddFilterButton::__anon17824caa0302

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.cpp, строка 73 · function

```
UE::Sequencer::MakeAddFilterButton::__anon17824caa0302
```

Лямбда AST · строки 73–85

```
72 Захват лямбды — [WeakFilters = InTrackFilters.ToWeakPtr()]
74 Объявляет — const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin();
75 Если (!Filters)
77   Возвращает FText::GetEmpty()
80 Возвращает FText::Format( LOCTEXT("AddFilterToolTip", "Open the Add Filter Menu to add or manage filters\n\n" "Shift + Click to temporarily mute all active filters\n\n{0}"), MakeHiddenAndIsolatedCountText_WithTotal(Filters->GetFilterData(), *Filters->GetHideIsolateFilter()) )
```

<a id="sym-1089014"></a>

## UE::Sequencer::MakeAddFilterButton::__anon17824caa0402

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.cpp, строка 87 · function

```
UE::Sequencer::MakeAddFilterButton::__anon17824caa0402
```

Лямбда AST · строки 87–95

```
86 Захват лямбды — [WeakFilters = InTrackFilters.ToWeakPtr()]
88 Объявляет — const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin();
91 Если (!Filters || Filters->AreFiltersMuted() || FSlateApplication::Get().GetModifierKeys().IsShiftDown())
93   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1089015"></a>

## UE::Sequencer::MakeAddFilterButton::__anon17824caa0502

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.cpp, строка 97 · function

```
TSharedRef<SWidget> UE::Sequencer::MakeAddFilterButton::__anon17824caa0502()
```

Лямбда AST · строки 97–112

```
96 Захват лямбды — [WeakFilters = InTrackFilters.ToWeakPtr(), InGetMenuContent = MoveTemp(InGetMenuContent)]
98 Объявляет — const TSharedPtr<ISequencerTrackFilters> Filters = WeakFilters.Pin();
99 Если (!Filters)
101   Возвращает SNullWidget::NullWidget
104 Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
106   Вызывает Filters->MuteFilters(!Filters->AreFiltersMuted())
107   Вызывает FSlateApplication::Get().DismissAllMenus()
108   Возвращает SNullWidget::NullWidget
111 Возвращает InGetMenuContent.IsBound() ? InGetMenuContent.Execute() : SNullWidget::NullWidget
```

<a id="sym-1089016"></a>

## UE::Sequencer::OpenDialog_SaveCurrentFilterSetAsCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.h, строка 14 · prototype

```
void UE::Sequencer::OpenDialog_SaveCurrentFilterSetAsCustomTextFilter(const TSharedRef<ISequencerTrackFilters> & InFilterBar)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089008)

Комментарий исходника

```
Opens a dialog for saving the current filter set as a custom text filter.
```

<a id="sym-1089017"></a>

## UE::Sequencer::OpenDialog_TextExpressionHelp

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.h, строка 17 · prototype

```
void UE::Sequencer::OpenDialog_TextExpressionHelp(const TSharedRef<ISequencerTrackFilters> & InFilterBar)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089009)

Комментарий исходника

```
Opens a dialog that helps the user for creating custom text expressions.
```

<a id="sym-1089018"></a>

## UE::Sequencer::MakeAddFilterButton

Source/Editor/Sequencer/Private/Filters/Utils/FilterViewUtils.h, строка 20 · prototype

```
TSharedRef<SComboButton> UE::Sequencer::MakeAddFilterButton(const TSharedRef<ISequencerTrackFilters> & InTrackFilters,FOnGetContent InGetMenuContent)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089010)

Комментарий исходника

```
@return Combo button for adding filters to ISequencerTrackFilters.
```

<a id="sym-1089019"></a>

## UE::Sequencer::GetSelectedTracksOrAll

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 15 · function

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::GetSelectedTracksOrAll(const FSequencerEditorViewModel & InViewModel)
```

AST · строки 15–25

```
17 Объявляет — const TSharedPtr<FSequencerSelection> Selection = InViewModel.GetSelection();
18 Если (!Selection.IsValid())
20   Возвращает {}
23 Объявляет — const TSet<TWeakViewModelPtr<IOutlinerExtension>> SelectedSet = Selection->Outliner.GetSelected();
24 Возвращает SelectedSet.IsEmpty() ? GetAllTracks(InViewModel) : SelectedSet
```

<a id="sym-1089020"></a>

## UE::Sequencer::GetSelectedTracks

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 27 · function

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::GetSelectedTracks(const FSequencerEditorViewModel & InViewModel)
```

AST · строки 27–37

```
29 Объявляет — const TSharedPtr<FSequencerSelection> Selection = InViewModel.GetSelection();
30 Если (!Selection.IsValid())
32   Возвращает {}
35 Объявляет — const TSet<TWeakViewModelPtr<IOutlinerExtension>> SelectedSet = Selection->Outliner.GetSelected();
36 Возвращает SelectedSet
```

<a id="sym-1089021"></a>

## UE::Sequencer::GetAllTracks

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 39 · function

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::GetAllTracks(const FSequencerEditorViewModel & InViewModel)
```

AST · строки 39–47

```
41 Объявляет — TSet<TWeakViewModelPtr<IOutlinerExtension>> OutTracks;
42 Перебор — for (const TViewModelPtr<IOutlinerExtension>& TrackModel : InViewModel.GetRootModel()->GetDescendantsOfType<IOutlinerExtension>())
44   Вызывает OutTracks.Add(TrackModel)
46 Возвращает OutTracks
```

<a id="sym-1089022"></a>

## UE::Sequencer::MakeHiddenTracksCountText

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 49 · function

```
FText UE::Sequencer::MakeHiddenTracksCountText(const FSequencerTrackFilter_HideIsolate & InFilter)
```

AST · строки 49–55

```
51 Возвращает FText::Format( LOCTEXT("HiddenTracksSummary", "{0} hidden tracks"), InFilter.GetHiddenTrackPaths().Num() )
```

<a id="sym-1089023"></a>

## UE::Sequencer::MakeHiddenTracksCountText_WithTotal

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 57 · function

```
FText UE::Sequencer::MakeHiddenTracksCountText_WithTotal(const FSequencerFilterData & InFilterData,const FSequencerTrackFilter_HideIsolate & InFilter)
```

AST · строки 57–66

```
61 Возвращает FText::Format( LOCTEXT("HiddenTracksSummaryWithTotal", "{0} of {1} total tracks"), MakeHiddenTracksCountText(InFilter), InFilterData.GetTotalNodeCount() )
```

<a id="sym-1089024"></a>

## UE::Sequencer::MakeIsolatedTracksCountText

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 68 · function

```
FText UE::Sequencer::MakeIsolatedTracksCountText(const FSequencerTrackFilter_HideIsolate & InFilter)
```

AST · строки 68–74

```
70 Возвращает FText::Format( LOCTEXT("IsolatedTracksSummary", "{0} isolated tracks"), InFilter.GetIsolatedTrackPaths().Num() )
```

<a id="sym-1089025"></a>

## UE::Sequencer::MakeIsolatedTracksCountText_WithTotal

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 76 · function

```
FText UE::Sequencer::MakeIsolatedTracksCountText_WithTotal(const FSequencerFilterData & InFilterData,const FSequencerTrackFilter_HideIsolate & InFilterBar)
```

AST · строки 76–85

```
80 Возвращает FText::Format( LOCTEXT("IsolatedTracksSummaryWithTotal", "{0} of {1} total tracks"), MakeIsolatedTracksCountText(InFilterBar), InFilterData.GetTotalNodeCount() )
```

<a id="sym-1089026"></a>

## UE::Sequencer::MakeHiddenAndIsolatedCountText

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 87 · function

```
FText UE::Sequencer::MakeHiddenAndIsolatedCountText(const FSequencerTrackFilter_HideIsolate & InFilterBar)
```

AST · строки 87–96

```
89 Объявляет — const FText HiddenTracksSummary = MakeHiddenTracksCountText(InFilterBar);
90 Объявляет — const FText IsolatedTracksSummary = MakeIsolatedTracksCountText(InFilterBar);
91 Возвращает FText::Format( LOCTEXT("HideIsolateSummary", "{0}, {1}"), HiddenTracksSummary, IsolatedTracksSummary )
```

<a id="sym-1089027"></a>

## UE::Sequencer::MakeHiddenAndIsolatedCountText_WithTotal

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.cpp, строка 98 · function

```
FText UE::Sequencer::MakeHiddenAndIsolatedCountText_WithTotal(const FSequencerFilterData & InFilterData,const FSequencerTrackFilter_HideIsolate & InFilterBar)
```

AST · строки 98–109

```
102 Объявляет — const int32 FilteredCount = InFilterData.GetDisplayNodeCount();
103 Объявляет — const int32 TotalCount = InFilterData.GetTotalNodeCount();
104 Объявляет — const FText HideIsolateSummary = MakeHiddenAndIsolatedCountText(InFilterBar);
105 Возвращает FText::Format( LOCTEXT("LongDisplaySummary", "Showing {0} of {1} total tracks\n{2}"), FilteredCount, TotalCount, HideIsolateSummary )
```

<a id="sym-1089028"></a>

## UE::Sequencer::GetSelectedTracksOrAll

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 19 · prototype

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::GetSelectedTracksOrAll(const FSequencerEditorViewModel & InViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089019)

Комментарий исходника

```
@return Gets the selected IOutlinerExtensions, or all of them if nothing is selected.
```

<a id="sym-1089029"></a>

## UE::Sequencer::GetSelectedTracks

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 21 · prototype

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::GetSelectedTracks(const FSequencerEditorViewModel & InViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089020)

Комментарий исходника

```
@return Gets the selected IOutlinerExtensions.
```

<a id="sym-1089030"></a>

## UE::Sequencer::GetAllTracks

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 23 · prototype

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::GetAllTracks(const FSequencerEditorViewModel & InViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089021)

Комментарий исходника

```
@return Gets all tracks
```

<a id="sym-1089031"></a>

## UE::Sequencer::MakeHiddenTracksCountText

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 26 · prototype

```
FText UE::Sequencer::MakeHiddenTracksCountText(const FSequencerTrackFilter_HideIsolate & InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089022)

Комментарий исходника

```
@return "{0} hidden tracks"
```

<a id="sym-1089032"></a>

## UE::Sequencer::MakeHiddenTracksCountText_WithTotal

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 28 · prototype

```
FText UE::Sequencer::MakeHiddenTracksCountText_WithTotal(const FSequencerFilterData & InFilterData,const FSequencerTrackFilter_HideIsolate & InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089023)

Комментарий исходника

```
@return "{0} hidden tracks of {1} total tracks"
```

<a id="sym-1089033"></a>

## UE::Sequencer::MakeIsolatedTracksCountText

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 31 · prototype

```
FText UE::Sequencer::MakeIsolatedTracksCountText(const FSequencerTrackFilter_HideIsolate & InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089024)

Комментарий исходника

```
@return "{0} isolated tracks"
```

<a id="sym-1089034"></a>

## UE::Sequencer::MakeIsolatedTracksCountText_WithTotal

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 33 · prototype

```
FText UE::Sequencer::MakeIsolatedTracksCountText_WithTotal(const FSequencerFilterData & InFilterData,const FSequencerTrackFilter_HideIsolate & InFilterBar)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089025)

Комментарий исходника

```
@return "{0} isolated tracks of {1} total tracks"
```

<a id="sym-1089035"></a>

## UE::Sequencer::MakeHiddenAndIsolatedCountText

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 36 · prototype

```
FText UE::Sequencer::MakeHiddenAndIsolatedCountText(const FSequencerTrackFilter_HideIsolate & InFilterBar)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089026)

Комментарий исходника

```
@return "{0} hidden tracks, {1} isolated tracks"
```

<a id="sym-1089036"></a>

## UE::Sequencer::MakeHiddenAndIsolatedCountText_WithTotal

Source/Editor/Sequencer/Private/Filters/Utils/HideIsolateViewModelUtils.h, строка 38 · prototype

```
FText UE::Sequencer::MakeHiddenAndIsolatedCountText_WithTotal(const FSequencerFilterData & InFilterData,const FSequencerTrackFilter_HideIsolate & InFilterBar)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089027)

Комментарий исходника

```
@return "Showing {0} of {1} total tracks\n{0} hidden tracks, {1} isolated tracks"
```

<a id="sym-1089037"></a>

## UE::Sequencer::IncludeTree

Source/Editor/Sequencer/Private/Filters/Utils/HierarchyFilterCache.cpp, строка 12 · function

```
void UE::Sequencer::IncludeTree(FHierarchyFilterCache & InCache,const FViewModelPtr & InItem)
```

AST · строки 12–34

```
15 Если (!InCache.Contains(InItem))
18   Вызывает InCache.Add(InItem, EFilterResultFlags::ApplyResultToChildren)
20   Перебор — for (const FViewModelPtr& Parent : FParentModelIterator(InItem))
24     Вызывает InCache.FindOrAdd(Parent)
29 Перебор — for (const FViewModelPtr& Child : FParentFirstChildIterator(InItem))
32   Вызывает InCache.Add(Child, EFilterResultFlags::ApplyResultToChildren)
```

<a id="sym-1089038"></a>

## UE::Sequencer::EvaluateFilterCache

Source/Editor/Sequencer/Private/Filters/Utils/HierarchyFilterCache.cpp, строка 36 · function

```
FFilterResult UE::Sequencer::EvaluateFilterCache(const FHierarchyFilterCache & InCache,const FViewModelPtr & InItem,EItemFilterState InNotIncludedResult)
```

AST · строки 36–44

```
38 Объявляет — const EFilterResultFlags* Flags = InCache.Find(InItem);
39 Объявляет — const bool bPassesFilter = Flags != nullptr;
41 Объявляет — const EItemFilterState ResultState = bPassesFilter ? EItemFilterState::Include : InNotIncludedResult;
42 Объявляет — const EFilterResultFlags ResultFlags = bPassesFilter ? *Flags : EFilterResultFlags::ApplyResultToChildren;
43 Возвращает FFilterResult(ResultState, ResultFlags)
```

<a id="sym-1089039"></a>

## UE::Sequencer::IncludeSelection

Source/Editor/Sequencer/Private/Filters/Utils/HierarchyFilterCache.cpp, строка 46 · function

```
void UE::Sequencer::IncludeSelection(FHierarchyFilterCache & InCache,const FOutlinerSelection & InOutlinerSelection,const ISequencer & InSequencer,TConstArrayView<TWeakObjectPtr<USequencerTrackFilterSelectedExtension>> InExtensions)
```

AST · строки 46–81

```
51 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IncludeSelection)
53 Объявляет — const auto ProcessSelected = [&InCache](const FViewModelPtr& ViewModel) { if (!InCache.Contains(ViewModel)) { IncludeTree(InCache, ViewModel); } };
61 Перебор — for (const FViewModelPtr& ViewModel : InOutlinerSelection)
63   Вызывает ProcessSelected(ViewModel)
66 Перебор — for (const TWeakObjectPtr<USequencerTrackFilterSelectedExtension>& Extension : InExtensions)
68   Если (!Extension.IsValid())
70     Переходит к следующей итерации — continue;
73   Вызывает Extension->EnumerateViewModelsConsideredAsSelected(InSequencer, [&ProcessSelected](const FViewModelPtr& ViewModel) { ProcessSelected(ViewModel); return USequencerTrackFilterSelectedExtension::EBreakBehavior::Continue; })
80 Вызывает InCache.Shrink()
```

<a id="sym-1089040"></a>

## UE::Sequencer::IncludeSelection::__anon260553b10102

Source/Editor/Sequencer/Private/Filters/Utils/HierarchyFilterCache.cpp, строка 54 · function

```
UE::Sequencer::IncludeSelection::__anon260553b10102(const FViewModelPtr& ViewModel)
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [&InCache]
55 Если (!InCache.Contains(ViewModel))
57   Вызывает IncludeTree(InCache, ViewModel)
```

<a id="sym-1089041"></a>

## UE::Sequencer::IncludeSelection::__anon260553b10202

Source/Editor/Sequencer/Private/Filters/Utils/HierarchyFilterCache.cpp, строка 74 · function

```
UE::Sequencer::IncludeSelection::__anon260553b10202(const FViewModelPtr& ViewModel)
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [&ProcessSelected]
75 Вызывает ProcessSelected(ViewModel)
76 Возвращает USequencerTrackFilterSelectedExtension::EBreakBehavior::Continue
```

<a id="sym-1089042"></a>

## UE::Sequencer::IncludeTree

Source/Editor/Sequencer/Private/Filters/Utils/HierarchyFilterCache.h, строка 24 · prototype

```
void UE::Sequencer::IncludeTree(FHierarchyFilterCache & InCache,const FViewModelPtr & InItem)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089037)

Комментарий исходника

```
Causes InItem, its parents, and all of InItem's children to pass the filter. 
- Adds all InItem and InItem's children with the ApplyResultToChildren flag. 
- Adds InItem's parent without the flag.
```

<a id="sym-1089043"></a>

## UE::Sequencer::EvaluateFilterCache

Source/Editor/Sequencer/Private/Filters/Utils/HierarchyFilterCache.h, строка 31 · prototype

```
FFilterResult UE::Sequencer::EvaluateFilterCache(const FHierarchyFilterCache & InCache,const FViewModelPtr & InItem,EItemFilterState InNotIncludedResult=EItemFilterState::Exclude)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089038)

Комментарий исходника

```
@param InItem The item to evaluate
@param InNotIncludedResult What to return when InItem is not in the hiearchy.
@return Whether InItem passes the filter result.
```

<a id="sym-1089044"></a>

## UE::Sequencer::IncludeSelection

Source/Editor/Sequencer/Private/Filters/Utils/HierarchyFilterCache.h, строка 38 · prototype

```
void UE::Sequencer::IncludeSelection(FHierarchyFilterCache & InCache,const FOutlinerSelection & InOutlinerSelection,const ISequencer & InSequencer,TConstArrayView<TWeakObjectPtr<USequencerTrackFilterSelectedExtension>> InExtensions)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089039)

Комментарий исходника

```
Adds the items that are supposed to be considered selected to the cache: 
1. the items explicitly selected, and 
2. the items that USequencerTrackFilterSelectedExtension reports should be considered selected.
```

<a id="sym-1089045"></a>

## UE::Sequencer::ToggleLinkedFiltering

Source/Editor/Sequencer/Private/Filters/Utils/LinkedFilteringViewUtils.cpp, строка 11 · function

```
void UE::Sequencer::ToggleLinkedFiltering(TWeakPtr<ILinkedFilterViewModel> InWeakViewModel)
```

AST · строки 11–26

```
13 Объявляет — const TSharedPtr<ILinkedFilterViewModel> ViewModelPin = InWeakViewModel.Pin();
14 Если (!ViewModelPin)
16   Завершает вызов без значения
19 Операция — static_assert(static_cast<int32>(ELinkedFilterMode::Count) == 2, "Update this switch");
20 Выбор ветви — switch (ViewModelPin->GetFilterMode())
22   Ветка ELinkedFilterMode::Linked
22     Вызывает ViewModelPin->SetFilterMode(ELinkedFilterMode::Instanced)
22     Выходит из ближайшего цикла или switch — break;
23   Ветка ELinkedFilterMode::Instanced
23     Вызывает ViewModelPin->SetFilterMode(ELinkedFilterMode::Linked)
23     Выходит из ближайшего цикла или switch — break;
24   Ветка default
24     Вызывает checkNoEntry()
24     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1089046"></a>

## UE::Sequencer::IsLinkedFilteringActionChecked

Source/Editor/Sequencer/Private/Filters/Utils/LinkedFilteringViewUtils.cpp, строка 28 · function

```
bool UE::Sequencer::IsLinkedFilteringActionChecked(TWeakPtr<ILinkedFilterViewModel> InWeakViewModel)
```

AST · строки 28–32

```
30 Объявляет — const TSharedPtr<ILinkedFilterViewModel> ViewModelPin = InWeakViewModel.Pin();
31 Возвращает ViewModelPin && ViewModelPin->GetFilterMode() == ELinkedFilterMode::Linked
```

<a id="sym-1089047"></a>

## UE::Sequencer::ToggleLinkedFiltering

Source/Editor/Sequencer/Private/Filters/Utils/LinkedFilteringViewUtils.h, строка 12 · prototype

```
void UE::Sequencer::ToggleLinkedFiltering(TWeakPtr<ILinkedFilterViewModel> InWeakViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089045)

Комментарий исходника

```
Utility for binding ToggleLinkedFiltering to FExecuteAction.
```

<a id="sym-1089048"></a>

## UE::Sequencer::IsLinkedFilteringActionChecked

Source/Editor/Sequencer/Private/Filters/Utils/LinkedFilteringViewUtils.h, строка 14 · prototype

```
bool UE::Sequencer::IsLinkedFilteringActionChecked(TWeakPtr<ILinkedFilterViewModel> InWeakViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089046)

Комментарий исходника

```
Utility for binding ToggleLinkedFiltering to FIsActionChecked.
```

<a id="sym-1089049"></a>

## UE::Sequencer::FHideIsolateShowViewModel::FHideIsolateShowViewModel

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 16 · function

```
UE::Sequencer::FHideIsolateShowViewModel::FHideIsolateShowViewModel(const TSharedRef<ISequencerTrackFilters> & InFilterBar,const TSharedRef<FSequencerTrackFilter_HideIsolate> & InIsolateFilter,TAttribute<TSet<TWeakViewModelPtr<IOutlinerExtension>>> InSelectedTracksAttr,TAttribute<TSet<TWeakViewModelPtr<IOutlinerExtension>>> InAllTracksAttr)
```

AST · строки 16–26

```
22 Инициализирует — : FilterBar(InFilterBar) , IsolateFilter(InIsolateFilter) , SelectedTracksAttr(MoveTemp(InSelectedTracksAttr)) , AllTracksAttr(MoveTemp(InAllTracksAttr))
26 Пустое тело функции.
```

<a id="sym-1089050"></a>

## UE::Sequencer::FHideIsolateShowViewModel::EmptyIsolatedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 28 · function

```
void UE::Sequencer::FHideIsolateShowViewModel::EmptyIsolatedTracks()
```

AST · строки 28–32

```
30 Вызывает IsolateFilter->EmptyIsolatedTracks()
31 Вызывает FilterBar->RequestFilterUpdate()
```

<a id="sym-1089051"></a>

## UE::Sequencer::FHideIsolateShowViewModel::IsolateSelectedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 34 · function

```
void UE::Sequencer::FHideIsolateShowViewModel::IsolateSelectedTracks(bool bAddToExisting)
```

AST · строки 34–37

```
36 Вызывает IsolateFilter->IsolateTracks(GetSelectedTracks(), bAddToExisting)
```

<a id="sym-1089052"></a>

## UE::Sequencer::FHideIsolateShowViewModel::EmptyHiddenTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 39 · function

```
void UE::Sequencer::FHideIsolateShowViewModel::EmptyHiddenTracks()
```

AST · строки 39–43

```
41 Вызывает IsolateFilter->EmptyHiddenTracks()
42 Вызывает FilterBar->RequestFilterUpdate()
```

<a id="sym-1089053"></a>

## UE::Sequencer::FHideIsolateShowViewModel::HideSelectedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 45 · function

```
void UE::Sequencer::FHideIsolateShowViewModel::HideSelectedTracks(const bool bAddToExisting)
```

AST · строки 45–48

```
47 Вызывает IsolateFilter->HideTracks(GetSelectedTracks(), bAddToExisting)
```

<a id="sym-1089054"></a>

## UE::Sequencer::FHideIsolateShowViewModel::ShowAllTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 50 · function

```
void UE::Sequencer::FHideIsolateShowViewModel::ShowAllTracks()
```

AST · строки 50–62

```
52 Вызывает IsolateFilter->ShowAllTracks()
54 Объявляет — const TSet<TWeakViewModelPtr<IOutlinerExtension>> SelectedTracks = SelectedTracksAttr.Get();
55 Если (SelectedTracks.Num() > 0)
57   Объявляет — const TWeakViewModelPtr<IOutlinerExtension> FirstItem = *SelectedTracks.CreateConstIterator();
58   Вызывает RequestScrollToViewDelegate.Broadcast(FirstItem)
61 Вызывает FilterBar->RequestFilterUpdate()
```

<a id="sym-1089055"></a>

## UE::Sequencer::FHideIsolateShowViewModel::AreFiltersMuted

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 64 · function

```
bool UE::Sequencer::FHideIsolateShowViewModel::AreFiltersMuted() const
```

Возвращает результат FilterBar->AreFiltersMuted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FilterBar->AreFiltersMuted()
```

<a id="sym-1089056"></a>

## UE::Sequencer::FHideIsolateShowViewModel::HasIsolatedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 69 · function

```
bool UE::Sequencer::FHideIsolateShowViewModel::HasIsolatedTracks() const
```

AST · строки 69–72

```
71 Возвращает IsolateFilter->GetIsolatedTrackPaths().Num() > 0
```

<a id="sym-1089057"></a>

## UE::Sequencer::FHideIsolateShowViewModel::HasHiddenTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 74 · function

```
bool UE::Sequencer::FHideIsolateShowViewModel::HasHiddenTracks() const
```

AST · строки 74–77

```
76 Возвращает IsolateFilter->GetHiddenTrackPaths().Num() > 0
```

<a id="sym-1089058"></a>

## UE::Sequencer::FHideIsolateShowViewModel::GetHideTracksButtonTooltipText

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 79 · function

```
FText UE::Sequencer::FHideIsolateShowViewModel::GetHideTracksButtonTooltipText() const
```

AST · строки 79–101

```
81 Объявляет — FText TooltipText = LOCTEXT("HideTracksButtonToolTip", "Hide selected tracks");
83 Объявляет — const TSharedRef<const FInputChord> Chord = FSequencerTrackFilterCommands::Get().HideSelectedTracks->GetFirstValidChord();
84 Если (Chord->IsValidChord())
86   Записывает в TooltipText значение FText::Format( LOCTEXT("HideTracksButtonToolTipExtended", "{0} ({1})"), TooltipText, Chord->GetInputText() )
93 Объявляет — const FText SummaryWithTotal = MakeHiddenTracksCountText_WithTotal(FilterBar->GetFilterData(), *IsolateFilter);
94 Записывает в TooltipText значение FText::Format( LOCTEXT("HideTracksButtonToolTipExtendedWithTotal", "{0}\n\nUse the Control modifier to reset the hidden track list.\n\n{1}"), TooltipText, SummaryWithTotal )
100 Возвращает TooltipText
```

<a id="sym-1089059"></a>

## UE::Sequencer::FHideIsolateShowViewModel::GetIsolateTracksButtonTooltipText

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 103 · function

```
FText UE::Sequencer::FHideIsolateShowViewModel::GetIsolateTracksButtonTooltipText() const
```

AST · строки 103–128

```
105 Объявляет — FText TooltipText = LOCTEXT("IsolateTracksButtonToolTip", "Isolate selected tracks");
107 Объявляет — const TSharedRef<const FInputChord> Chord = FSequencerTrackFilterCommands::Get().IsolateSelectedTracks->GetFirstValidChord();
108 Если (Chord->IsValidChord())
110   Записывает в TooltipText значение FText::Format( LOCTEXT("IsolateTracksButtonToolTipExtended", "{0} ({1})"), TooltipText, Chord->GetInputText() )
117 Объявляет — const FText SummaryWithTotal = MakeIsolatedTracksCountText_WithTotal(FilterBar->GetFilterData(), *IsolateFilter);
118 Записывает в TooltipText значение FText::Format( LOCTEXT("IsolateTracksButtonToolTipExtendedWithTotal", "{0}\n\n" "Use the Shift modifier to additively isolate.\n" "Use the Control modifier to reset the isolated track list.\n\n{1}" ), TooltipText, SummaryWithTotal )
127 Возвращает TooltipText
```

<a id="sym-1089060"></a>

## UE::Sequencer::FHideIsolateShowViewModel::GetShowAllTracksButtonTooltipText

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 130 · function

```
FText UE::Sequencer::FHideIsolateShowViewModel::GetShowAllTracksButtonTooltipText() const
```

AST · строки 130–152

```
132 Объявляет — FText TooltipText = LOCTEXT("ShowAllTracksButtonToolTip", "Show all tracks");
134 Объявляет — const TSharedRef<const FInputChord> Chord = FSequencerTrackFilterCommands::Get().ShowAllTracks->GetFirstValidChord();
135 Если (Chord->IsValidChord())
137   Записывает в TooltipText значение FText::Format( LOCTEXT("ShowAllTracksButtonToolTipExtended", "{0} ({1})"), TooltipText, Chord->GetInputText() )
144 Объявляет — const FText SummaryText = MakeHiddenAndIsolatedCountText_WithTotal(FilterBar->GetFilterData(), *IsolateFilter);
145 Записывает в TooltipText значение FText::Format( LOCTEXT("ShowAllTracksButtonToolTipExtendedWithSummary", "{0}\n\n{1}"), TooltipText, SummaryText )
151 Возвращает TooltipText
```

<a id="sym-1089061"></a>

## UE::Sequencer::FHideIsolateShowViewModel::GetSelectedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.cpp, строка 154 · function

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FHideIsolateShowViewModel::GetSelectedTracks() const
```

AST · строки 154–158

```
156 Объявляет — const TSet<TWeakViewModelPtr<IOutlinerExtension>> Selection = SelectedTracksAttr.Get();
157 Возвращает Selection
```

<a id="sym-1089062"></a>

## UE::Sequencer::FHideIsolateShowViewModel::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 30 · prototype

```
UE::Sequencer::FHideIsolateShowViewModel::DECLARE_MULTICAST_DELEGATE_OneParam(FRequestScrollToViewEvent,const TWeakViewModelPtr<IOutlinerExtension> &)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FRequestScrollToViewEvent,const TWeakViewModelPtr<IOutlinerExtension> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1089063"></a>

## UE::Sequencer::FHideIsolateShowViewModel::FHideIsolateShowViewModel

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 32 · prototype

```
UE::Sequencer::FHideIsolateShowViewModel::FHideIsolateShowViewModel(const TSharedRef<ISequencerTrackFilters> & InFilterBar,const TSharedRef<FSequencerTrackFilter_HideIsolate> & InIsolateFilter,TAttribute<TSet<TWeakViewModelPtr<IOutlinerExtension>>> InSelectedTracksAttr,TAttribute<TSet<TWeakViewModelPtr<IOutlinerExtension>>> InAllTracksAttr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089049)

<a id="sym-1089064"></a>

## UE::Sequencer::FHideIsolateShowViewModel::EmptyIsolatedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 40 · prototype

```
void UE::Sequencer::FHideIsolateShowViewModel::EmptyIsolatedTracks()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089050)

Комментарий исходника

```
Clears all the isolated tracks.
```

<a id="sym-1089065"></a>

## UE::Sequencer::FHideIsolateShowViewModel::IsolateSelectedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 42 · prototype

```
void UE::Sequencer::FHideIsolateShowViewModel::IsolateSelectedTracks(bool bAddToExisting)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089051)

Комментарий исходника

```
Isolates the selected tracks, or all tracks if none are selected.
```

<a id="sym-1089066"></a>

## UE::Sequencer::FHideIsolateShowViewModel::EmptyHiddenTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 45 · prototype

```
void UE::Sequencer::FHideIsolateShowViewModel::EmptyHiddenTracks()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089052)

Комментарий исходника

```
Clears all the hidden tracks.
```

<a id="sym-1089067"></a>

## UE::Sequencer::FHideIsolateShowViewModel::HideSelectedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 47 · prototype

```
void UE::Sequencer::FHideIsolateShowViewModel::HideSelectedTracks(const bool bAddToExisting)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089053)

Комментарий исходника

```
Hides the selected tracks, or all tracks if none are selected.
```

<a id="sym-1089068"></a>

## UE::Sequencer::FHideIsolateShowViewModel::ShowAllTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 50 · prototype

```
void UE::Sequencer::FHideIsolateShowViewModel::ShowAllTracks()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089054)

Комментарий исходника

```
Shows all tracks effectively clearing the hidden and isolate states.
```

<a id="sym-1089069"></a>

## UE::Sequencer::FHideIsolateShowViewModel::AreFiltersMuted

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 53 · prototype

```
bool UE::Sequencer::FHideIsolateShowViewModel::AreFiltersMuted() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089055)

Комментарий исходника

```
@return Whether the filters are muted.
```

<a id="sym-1089070"></a>

## UE::Sequencer::FHideIsolateShowViewModel::HasIsolatedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 55 · prototype

```
bool UE::Sequencer::FHideIsolateShowViewModel::HasIsolatedTracks() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089056)

Комментарий исходника

```
@return Whether any tracks are isolated
```

<a id="sym-1089071"></a>

## UE::Sequencer::FHideIsolateShowViewModel::HasHiddenTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 57 · prototype

```
bool UE::Sequencer::FHideIsolateShowViewModel::HasHiddenTracks() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089057)

Комментарий исходника

```
@return Whether any tracks are hidden
```

<a id="sym-1089072"></a>

## UE::Sequencer::FHideIsolateShowViewModel::GetHideTracksButtonTooltipText

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 59 · prototype

```
FText UE::Sequencer::FHideIsolateShowViewModel::GetHideTracksButtonTooltipText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089058)

<a id="sym-1089073"></a>

## UE::Sequencer::FHideIsolateShowViewModel::GetIsolateTracksButtonTooltipText

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 60 · prototype

```
FText UE::Sequencer::FHideIsolateShowViewModel::GetIsolateTracksButtonTooltipText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089059)

<a id="sym-1089074"></a>

## UE::Sequencer::FHideIsolateShowViewModel::GetShowAllTracksButtonTooltipText

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 61 · prototype

```
FText UE::Sequencer::FHideIsolateShowViewModel::GetShowAllTracksButtonTooltipText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089060)

<a id="sym-1089075"></a>

## UE::Sequencer::FHideIsolateShowViewModel::OnRequestScrollToView

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 64 · function

```
FRequestScrollToViewEvent & UE::Sequencer::FHideIsolateShowViewModel::OnRequestScrollToView()
```

Границы Ctags · строки 64–64

```
64 Возвращает RequestScrollToViewDelegate
```

<a id="sym-1089076"></a>

## UE::Sequencer::FHideIsolateShowViewModel::GetSelectedTracks

Source/Editor/Sequencer/Private/Filters/ViewModels/HideIsolateShowViewModel.h, строка 82 · prototype

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> UE::Sequencer::FHideIsolateShowViewModel::GetSelectedTracks() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089061)

Комментарий исходника

```
@return Selected tracks.
```

<a id="sym-1089077"></a>

## UE::Sequencer::SFilterBarSwitcher::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterBarSwitcher.cpp, строка 12 · function

```
void UE::Sequencer::SFilterBarSwitcher::Construct(const FArguments & InArgs)
```

AST · строки 12–37

```
14 Записывает в WeakSequencer значение InArgs._Sequencer
15 Записывает в FilterAreaConfigId значение InArgs._FilterAreaConfigId
16 Вызывает check(WeakSequencer.IsValid())
18 Объявляет — const TSharedPtr<FLinkedFilterViewModel> LinkedFilterViewModel = InArgs._LinkedFilterViewModel;
19 Вызывает check(LinkedFilterViewModel)
21 Операция — ChildSlot [ SAssignNew(WidgetSwitcher, SFilterLinkStateSwitcher) .LinkedFilterViewModel(LinkedFilterViewModel) .Visibility(this, &SFilterBarSwitcher::GetFilterBarVisibility) .LinkedContent() [ SNew(SSequencerFilterBar, LinkedFilterViewModel->GetLinkedFilterBarImpl()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SequencerTrackFilters"))) ] .InstancedContent() [ SNew(SSequencerFilterBar, LinkedFilterViewModel->GetInstancedFilterBarImpl()) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SequencerTrackFilters"))) ] ]
```

<a id="sym-1089078"></a>

## UE::Sequencer::SFilterBarSwitcher::OnMouseButtonUp

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterBarSwitcher.cpp, строка 39 · function

```
FReply UE::Sequencer::SFilterBarSwitcher::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 39–42

```
41 Возвращает WidgetSwitcher->GetActiveWidget()->OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1089079"></a>

## UE::Sequencer::SFilterBarSwitcher::GetFilterBarVisibility

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterBarSwitcher.cpp, строка 44 · function

```
EVisibility UE::Sequencer::SFilterBarSwitcher::GetFilterBarVisibility() const
```

AST · строки 44–50

```
46 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
47 Объявляет — USequencerSettings* Settings = Sequencer ? Sequencer->GetSequencerSettings() : nullptr;
48 Объявляет — const FSequencerFilterAreaConfig* Config = Settings ? Settings->FindTrackFilterArea(FilterAreaConfigId) : nullptr;
49 Возвращает Config && Config->IsFilterBarVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1089080"></a>

## UE::Sequencer::SFilterBarSwitcher::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterBarSwitcher.h, строка 19 · function

```
UE::Sequencer::SFilterBarSwitcher::SLATE_BEGIN_ARGS(SFilterBarSwitcher)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1089081"></a>

## UE::Sequencer::SFilterBarSwitcher::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterBarSwitcher.h, строка 24 · prototype

```
UE::Sequencer::SFilterBarSwitcher::SLATE_ARGUMENT(FName,FilterAreaConfigId)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Used to determine whether the filter bar is visible. 
@see USequencerSettings::FindOrAddTrackFilterArea
```

<a id="sym-1089082"></a>

## UE::Sequencer::SFilterBarSwitcher::OnMouseButtonUp

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterBarSwitcher.h, строка 35 · prototype

```
FReply UE::Sequencer::SFilterBarSwitcher::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089078)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1089083"></a>

## UE::Sequencer::SFilterBarSwitcher::GetFilterBarVisibility

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterBarSwitcher.h, строка 49 · prototype

```
EVisibility UE::Sequencer::SFilterBarSwitcher::GetFilterBarVisibility() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089079)

Комментарий исходника

```
@return Checks the settings whether the filter bar should be visible.
```

<a id="sym-1089084"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.cpp, строка 10 · function

```
void UE::Sequencer::SFilterLinkStateSwitcher::Construct(const FArguments & InArgs)
```

AST · строки 10–23

```
12 Записывает в LinkedFilterViewModel значение InArgs._LinkedFilterViewModel
13 Вызывает LinkedFilterViewModel->OnFilterModeChanged().AddSP(this, &SFilterLinkStateSwitcher::RefreshContent)
15 Операция — ChildSlot [ SAssignNew(WidgetSwitcher, SWidgetSwitcher) +SWidgetSwitcher::Slot() [ InArgs._LinkedContent.Widget ] +SWidgetSwitcher::Slot() [ InArgs._InstancedContent.Widget ] ]
22 Вызывает RefreshContent()
```

<a id="sym-1089085"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::GetActiveWidget

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.cpp, строка 25 · function

```
TSharedPtr<SWidget> UE::Sequencer::SFilterLinkStateSwitcher::GetActiveWidget() const
```

Возвращает результат WidgetSwitcher->GetActiveWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает WidgetSwitcher->GetActiveWidget()
```

<a id="sym-1089086"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::GetActiveIndex

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.cpp, строка 30 · function

```
int32 UE::Sequencer::SFilterLinkStateSwitcher::GetActiveIndex() const
```

AST · строки 30–39

```
32 Операция — static_assert(static_cast<int32>(ELinkedFilterMode::Count) == 2, "Update this switch");
33 Выбор ветви — switch (LinkedFilterViewModel->GetFilterMode())
35   Ветка ELinkedFilterMode::Linked
35     Возвращает 0
36   Ветка ELinkedFilterMode::Instanced
36     Возвращает 1
37   Ветка default
37     Вызывает checkNoEntry()
37     Возвращает 0
```

<a id="sym-1089087"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::RefreshContent

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.cpp, строка 41 · function

```
void UE::Sequencer::SFilterLinkStateSwitcher::RefreshContent() const
```

AST · строки 41–44

```
43 Вызывает WidgetSwitcher->SetActiveWidgetIndex(GetActiveIndex())
```

<a id="sym-1089088"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.h, строка 19 · function

```
UE::Sequencer::SFilterLinkStateSwitcher::SLATE_BEGIN_ARGS(SFilterLinkStateSwitcher)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1089089"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.h, строка 21 · prototype

```
UE::Sequencer::SFilterLinkStateSwitcher::SLATE_ARGUMENT(TSharedPtr<ILinkedFilterViewModel>,LinkedFilterViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
View-model determines the ELinkedFilterMode driving the displayed content.
```

<a id="sym-1089090"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::GetActiveWidget

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.h, строка 33 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::SFilterLinkStateSwitcher::GetActiveWidget() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089085)

Комментарий исходника

```
@return The active content widget.
```

<a id="sym-1089091"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::GetActiveIndex

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.h, строка 44 · prototype

```
int32 UE::Sequencer::SFilterLinkStateSwitcher::GetActiveIndex() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089086)

Комментарий исходника

```
@return The widget index that should be active
```

<a id="sym-1089092"></a>

## UE::Sequencer::SFilterLinkStateSwitcher::RefreshContent

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SFilterLinkStateSwitcher.h, строка 46 · prototype

```
void UE::Sequencer::SFilterLinkStateSwitcher::RefreshContent() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089087)

Комментарий исходника

```
Updates the widget content
```

<a id="sym-1089093"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.cpp, строка 13 · function

```
void UE::Sequencer::SLinkedFilteringToggleButton::Construct(const FArguments & InArgs,const TSharedRef<ILinkedFilterViewModel> & InLinkedFilterViewModel)
```

AST · строки 13–31

```
17 Записывает в LinkedFilterViewModel значение InLinkedFilterViewModel
19 Операция — ChildSlot [ SNew(SCheckBox) .ToolTipText(this, &SLinkedFilteringToggleButton::GetToolTipText) .Style(FAppStyle::Get(), TEXT("Sequencer.LinkedFilterToggleButton")) .IsChecked(this, &SLinkedFilteringToggleButton::IsChecked) .OnCheckStateChanged(this, &SLinkedFilteringToggleButton::OnButtonClicked) [ SNew(SImage) .Image(this, &SLinkedFilteringToggleButton::GetIcon) ] ]
```

<a id="sym-1089094"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::IsChecked

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.cpp, строка 33 · function

```
ECheckBoxState UE::Sequencer::SLinkedFilteringToggleButton::IsChecked() const
```

AST · строки 33–38

```
35 Возвращает LinkedFilterViewModel->GetFilterMode() == ELinkedFilterMode::Linked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1089095"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::GetToolTipText

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.cpp, строка 40 · function

```
FText UE::Sequencer::SLinkedFilteringToggleButton::GetToolTipText() const
```

AST · строки 40–49

```
42 Операция — static_assert(static_cast<int32>(ELinkedFilterMode::Count) == 2, "Update this switch");
43 Выбор ветви — switch (LinkedFilterViewModel->GetFilterMode())
45   Ветка ELinkedFilterMode::Linked
45     Возвращает LOCTEXT("Tooltip.Linked", "Linked filtering.\nChanges made to filters affect all synced UI.")
46   Ветка ELinkedFilterMode::Instanced
46     Возвращает LOCTEXT("Tooltip.Instanced", "Instanced filtering.\nChanges made to filters only affect this UI.")
47   Ветка default
47     Вызывает checkNoEntry()
47     Возвращает FText::GetEmpty()
```

<a id="sym-1089096"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::OnButtonClicked

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.cpp, строка 51 · function

```
void UE::Sequencer::SLinkedFilteringToggleButton::OnButtonClicked(ECheckBoxState CheckBoxState)
```

AST · строки 51–57

```
53 Объявляет — const ELinkedFilterMode NewMode = CheckBoxState == ECheckBoxState::Checked ? ELinkedFilterMode::Linked : ELinkedFilterMode::Instanced;
56 Вызывает LinkedFilterViewModel->SetFilterMode(NewMode)
```

<a id="sym-1089097"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::GetIcon

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.cpp, строка 59 · function

```
const FSlateBrush * UE::Sequencer::SLinkedFilteringToggleButton::GetIcon() const
```

AST · строки 59–68

```
61 Операция — static_assert(static_cast<int32>(ELinkedFilterMode::Count) == 2, "Update this switch");
62 Выбор ветви — switch (LinkedFilterViewModel->GetFilterMode())
64   Ветка ELinkedFilterMode::Linked
64     Возвращает FAppStyle::Get().GetBrush("Sequencer.LinkedFiltering.LinkedIcon")
65   Ветка ELinkedFilterMode::Instanced
65     Возвращает FAppStyle::Get().GetBrush("Sequencer.LinkedFiltering.InstancedIcon")
65     Операция — ;
66   Ветка default
66     Вызывает checkNoEntry()
66     Возвращает nullptr
```

<a id="sym-1089098"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.h, строка 17 · function

```
UE::Sequencer::SLinkedFilteringToggleButton::SLATE_BEGIN_ARGS(SLinkedFilteringToggleButton)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1089099"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.h, строка 18 · prototype

```
UE::Sequencer::SLinkedFilteringToggleButton::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1089100"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::IsChecked

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.h, строка 27 · prototype

```
ECheckBoxState UE::Sequencer::SLinkedFilteringToggleButton::IsChecked() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089094)

<a id="sym-1089101"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::GetToolTipText

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.h, строка 28 · prototype

```
FText UE::Sequencer::SLinkedFilteringToggleButton::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089095)

<a id="sym-1089102"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::OnButtonClicked

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.h, строка 29 · prototype

```
void UE::Sequencer::SLinkedFilteringToggleButton::OnButtonClicked(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089096)

<a id="sym-1089103"></a>

## UE::Sequencer::SLinkedFilteringToggleButton::GetIcon

Source/Editor/Sequencer/Private/Filters/Widgets/Linking/SLinkedFilteringToggleButton.h, строка 30 · prototype

```
const FSlateBrush * UE::Sequencer::SLinkedFilteringToggleButton::GetIcon() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089097)

<a id="sym-1089104"></a>

## SFilterBarClippingHorizontalBox::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarClippingHorizontalBox.cpp, строка 17 · function

```
void SFilterBarClippingHorizontalBox::Construct(const FArguments & InArgs)
```

AST · строки 17–21

```
19 Записывает в OnWrapButtonClicked значение InArgs._OnWrapButtonClicked
20 Записывает в bIsFocusable значение InArgs._IsFocusable
```

<a id="sym-1089105"></a>

## SFilterBarClippingHorizontalBox::OnArrangeChildren

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarClippingHorizontalBox.cpp, строка 23 · function

```
void SFilterBarClippingHorizontalBox::OnArrangeChildren(const FGeometry & InAllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 23–93

```
27 Если (!ensure(WeakWrapButton.IsValid()))
29   Вызывает SHorizontalBox::OnArrangeChildren(InAllottedGeometry, ArrangedChildren)
30   Завершает вызов без значения
33 Объявляет — const TSharedPtr<SComboButton> WrapButton = WeakWrapButton.Pin();
34 Объявляет — constexpr int32 ParentReductionSize = 10;
36 Записывает в LastClippedIndex значение ClippedIndex
38 Записывает в NumClippedChildren значение 0
39 Вызывает SHorizontalBox::OnArrangeChildren(InAllottedGeometry, ArrangedChildren)
42 Объявляет — const int32 NumChildren = ArrangedChildren.Num();
43 Объявляет — int32 IndexClippedAt = NumChildren;
44 Цикл — for (int32 ChildIndex = NumChildren - 1; ChildIndex >= 0; --ChildIndex)
46   Объявляет — const FArrangedWidget& ChildWidget = ArrangedChildren[ChildIndex];
48   Объявляет — auto CeilToInt = [](const float InPosition) { return FMath::CeilToInt(InPosition - KINDA_SMALL_NUMBER); };
54   Объявляет — const FVector2D AbsChildPos = ChildWidget.Geometry.LocalToAbsolute(ChildWidget.Geometry.GetLocalSize());
55   Объявляет — const FVector2D AbsParentPos = FVector2D(InAllottedGeometry.AbsolutePosition) + InAllottedGeometry.GetLocalSize() * InAllottedGeometry.Scale;
56   Объявляет — const FVector2D ChildPosRounded = FVector2D(CeilToInt(AbsChildPos.X), CeilToInt(AbsChildPos.Y));
57   Объявляет — const FVector2D ParentPosRounded = FVector2D(CeilToInt(AbsParentPos.X), CeilToInt(AbsParentPos.Y));
59   Если (ChildPosRounded.X > ParentPosRounded.X + ParentReductionSize)
61     Операция — ++NumClippedChildren
62     Вызывает ArrangedChildren.Remove(ChildIndex)
63     Записывает в IndexClippedAt значение ChildIndex
67 Если (IndexClippedAt == NumChildren)
69   Вызывает WrapButton->SetVisibility(EVisibility::Collapsed)
71 Иначе
71   Если (ArrangedChildren.Num() > 0)
73     Вызывает WrapButton->SetVisibility(EVisibility::Visible)
76     Цикл — for (int32 ChildIndex = IndexClippedAt - 1; ChildIndex >= 0; --ChildIndex)
78       Объявляет — const FArrangedWidget& ChildWidget = ArrangedChildren[ChildIndex];
80       Объявляет — const int32 ChildRightX = FMath::TruncToInt(ChildWidget.Geometry.AbsolutePosition.X + ChildWidget.Geometry.GetLocalSize().X * ChildWidget.Geometry.Scale);
81       Объявляет — const int32 ParentSizeX = FMath::TruncToInt(InAllottedGeometry.GetAbsolutePosition().X + InAllottedGeometry.GetLocalSize().X * InAllottedGeometry.Scale);
83       Если (ChildRightX > ParentSizeX - ParentReductionSize)
85         Операция — ++NumClippedChildren
86         Вызывает ArrangedChildren.Remove(ChildIndex)
91 Объявляет — const int32 NewChildNum = ArrangedChildren.Num();
92 Записывает в ClippedIndex значение NewChildNum < 0 ? 0 : NewChildNum
```

<a id="sym-1089106"></a>

## SFilterBarClippingHorizontalBox::OnArrangeChildren::__anonb2861cb50102

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarClippingHorizontalBox.cpp, строка 49 · function

```
SFilterBarClippingHorizontalBox::OnArrangeChildren::__anonb2861cb50102(const float InPosition)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает FMath::CeilToInt(InPosition - KINDA_SMALL_NUMBER)
```

<a id="sym-1089107"></a>

## SFilterBarClippingHorizontalBox::CreateWrapButton

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarClippingHorizontalBox.cpp, строка 95 · function

```
TSharedRef<SComboButton> SFilterBarClippingHorizontalBox::CreateWrapButton()
```

AST · строки 95–120

```
97 Объявляет — const FToolBarStyle& ToolBarStyle = FCoreStyle::Get().GetWidgetStyle<FToolBarStyle>(TEXT("SlimToolBar"));
100 Объявляет — const TSharedRef<SComboButton> WrapButton = SNew(SComboButton) .Visibility(EVisibility::Collapsed) .HasDownArrow(false) .ButtonStyle(&ToolBarStyle.ButtonStyle) .ContentPadding(FMargin(-2.f, 0.f)) .ToolTipText(LOCTEXT("ExpandFilterBar", "Click to expand the filter bar")) .OnGetMenuContent(OnWrapButtonClicked) .Cursor(EMouseCursor::Default) .IsFocusable(true) .ButtonContent() [ SNew(SImage) .DesiredSizeOverride(FVector2D(10.f)) .Image(&ToolBarStyle.WrapButtonStyle.ExpandBrush) ];
117 Записывает в WeakWrapButton значение WrapButton
119 Возвращает WrapButton
```

<a id="sym-1089108"></a>

## SFilterBarClippingHorizontalBox::WrapVerticalListWithHeading

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarClippingHorizontalBox.cpp, строка 122 · function

```
TSharedRef<SWidget> SFilterBarClippingHorizontalBox::WrapVerticalListWithHeading(const TSharedRef<SWidget> & InWidget,const FPointerEventHandler InMouseButtonUpEvent)
```

AST · строки 122–155

```
124 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // Vertical Filters List Header SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush(TEXT("Brushes.Header"))) .Padding(FMargin(8.f, 6.f)) .OnMouseButtonUp(InMouseButtonUpEvent) .Content() [ SNew(STextBlock) .Text(LOCTEXT("FilterListVerticalHeader", "Filters")) .TextStyle(FAppStyle::Get(), TEXT("ButtonText")) .Font(FAppStyle::Get().GetFontStyle(TEXT("NormalFontBold"))) ] ] + SVerticalBox::Slot() .FillHeight(1.f) .VAlign(VAlign_Fill) [ SNew(SBox) .MaxDesiredHeight(480.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ InWidget ] ] ]
```

<a id="sym-1089109"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.cpp, строка 20 · function

```
void UE::Sequencer::SFilterBarIsolateHideShow::Construct(const FArguments & InArgs,const TSharedRef<FHideIsolateShowViewModel> & InViewModel)
```

AST · строки 20–93

```
22 Записывает в ViewModel значение InViewModel
24 Объявляет — constexpr float ButtonContentPadding = 2.f;
25 Объявляет — constexpr float ButtonSpacing = 1.f;
27 Операция — ChildSlot [ SNew(SHorizontalBox) // Isolate Selected Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, ButtonSpacing, 0.f) [ SNew(SButton) .ContentPadding(ButtonContentPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ToolTipText(InViewModel, &FHideIsolateShowViewModel::GetIsolateTracksButtonTooltipText) .IsEnabled(this, &SFilterBarIsolateHideShow::AreFiltersUnmuted) .OnClicked(this, &SFilterBarIsolateHideShow::HandleIsolateTracksClick) [ ConstructLayeredImage(TEXT("Sequencer.TrackIsolate") , TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(InViewModel, &FHideIsolateShowViewModel::HasIsolatedTracks))) ] ] // Hide Selected Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, ButtonSpacing, 0.f) [ SNew(SButton) .ContentPadding(ButtonContentPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ToolTipText(InViewModel, &FHideIsolateShowViewModel::GetHideTracksButtonTooltipText) .IsEnabled(this, &SFilterBarIsolateHideShow::AreFiltersUnmuted) .OnClicked(this, &SFilterBarIsolateHideShow::HandleHideTracksClick) [ ConstructLayeredImage(TEXT("Sequencer.TrackHide") , TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(InViewModel, &FHideIsolateShowViewModel::HasHiddenTracks))) ] ] // Show All Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ContentPadding(ButtonContentPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ToolTipText(InViewModel, &FHideIsolateShowViewModel::GetShowAllTracksButtonTooltipText) .IsEnabled(this, &SFilterBarIsolateHideShow::AreFiltersUnmuted) .OnClicked(this, &SFilterBarIsolateHideShow::HandleShowAllTracksClick) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f)) .ColorAndOpacity(this, &SFilterBarIsolateHideShow::GetShowAllTracksButtonTextColor) .Image(FAppStyle::Get().GetBrush(TEXT("Sequencer.TrackShow"))) ] ] ]
```

<a id="sym-1089110"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::ConstructLayeredImage

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.cpp, строка 95 · function

```
TSharedRef<SWidget> UE::Sequencer::SFilterBarIsolateHideShow::ConstructLayeredImage(const FName InBaseImageName,const TAttribute<bool> & InShowBadge)
```

AST · строки 95–110

```
97 Объявляет — const TSharedRef<SLayeredImage> LayeredImage = SNew(SLayeredImage) .DesiredSizeOverride(FVector2D(16.f)) .ColorAndOpacity(FStyleColors::Foreground) .Image(FAppStyle::Get().GetBrush(InBaseImageName));
102 Вызывает LayeredImage->AddLayer(TAttribute<const FSlateBrush*>::CreateLambda([InShowBadge]() -> const FSlateBrush* { return InShowBadge.Get(false) ? FAppStyle::Get().GetBrush(TEXT("Icons.BadgeModified")) : nullptr; }))
109 Возвращает LayeredImage
```

<a id="sym-1089111"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::ConstructLayeredImage::__anon5a7721b80102

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.cpp, строка 103 · function

```
const FSlateBrush * UE::Sequencer::SFilterBarIsolateHideShow::ConstructLayeredImage::__anon5a7721b80102()
```

Лямбда AST · строки 103–107

```
102 Захват лямбды — [InShowBadge]
104 Возвращает InShowBadge.Get(false) ? FAppStyle::Get().GetBrush(TEXT("Icons.BadgeModified")) : nullptr
```

<a id="sym-1089112"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::AreFiltersUnmuted

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.cpp, строка 112 · function

```
bool UE::Sequencer::SFilterBarIsolateHideShow::AreFiltersUnmuted() const
```

AST · строки 112–115

```
114 Возвращает !ViewModel->AreFiltersMuted()
```

<a id="sym-1089113"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::HandleHideTracksClick

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.cpp, строка 117 · function

```
FReply UE::Sequencer::SFilterBarIsolateHideShow::HandleHideTracksClick()
```

AST · строки 117–132

```
119 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
120 Объявляет — const bool bControlDown = ModifierKeys.AreModifersDown(EModifierKey::Control);
121 Если (bControlDown)
123   Вызывает ViewModel->EmptyHiddenTracks()
125 Иначе
127   Объявляет — const bool bAddToExisting = !FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift);
128   Вызывает ViewModel->HideSelectedTracks(bAddToExisting)
131 Возвращает FReply::Handled()
```

<a id="sym-1089114"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::HandleIsolateTracksClick

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.cpp, строка 134 · function

```
FReply UE::Sequencer::SFilterBarIsolateHideShow::HandleIsolateTracksClick()
```

AST · строки 134–149

```
136 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
137 Объявляет — const bool bControlDown = ModifierKeys.AreModifersDown(EModifierKey::Control);
138 Если (bControlDown)
140   Вызывает ViewModel->EmptyIsolatedTracks()
142 Иначе
144   Объявляет — const bool bAddToExisting = FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift);
145   Вызывает ViewModel->IsolateSelectedTracks(bAddToExisting)
148 Возвращает FReply::Handled()
```

<a id="sym-1089115"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::HandleShowAllTracksClick

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.cpp, строка 151 · function

```
FReply UE::Sequencer::SFilterBarIsolateHideShow::HandleShowAllTracksClick()
```

AST · строки 151–155

```
153 Вызывает ViewModel->ShowAllTracks()
154 Возвращает FReply::Handled()
```

<a id="sym-1089116"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::GetShowAllTracksButtonTextColor

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.cpp, строка 157 · function

```
FSlateColor UE::Sequencer::SFilterBarIsolateHideShow::GetShowAllTracksButtonTextColor() const
```

AST · строки 157–161

```
159 Объявляет — const bool bHasActiveFilters = ViewModel->HasHiddenTracks() || ViewModel->HasIsolatedTracks();
160 Возвращает bHasActiveFilters ? FStyleColors::Warning : FStyleColors::Foreground
```

<a id="sym-1089117"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.h, строка 18 · function

```
UE::Sequencer::SFilterBarIsolateHideShow::SLATE_BEGIN_ARGS(SFilterBarIsolateHideShow)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1089118"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::SLATE_END_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.h, строка 19 · prototype

```
UE::Sequencer::SFilterBarIsolateHideShow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1089119"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::ConstructLayeredImage

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::Sequencer::SFilterBarIsolateHideShow::ConstructLayeredImage(const FName InBaseImageName,const TAttribute<bool> & InShowBadge)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089110)

<a id="sym-1089120"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::AreFiltersUnmuted

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.h, строка 31 · prototype

```
bool UE::Sequencer::SFilterBarIsolateHideShow::AreFiltersUnmuted() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089112)

Комментарий исходника

```
@return Whether filters are not muted, i.e. whether filtering UI should be enabled.
```

<a id="sym-1089121"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::HandleHideTracksClick

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.h, строка 33 · prototype

```
FReply UE::Sequencer::SFilterBarIsolateHideShow::HandleHideTracksClick()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089113)

<a id="sym-1089122"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::HandleIsolateTracksClick

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.h, строка 34 · prototype

```
FReply UE::Sequencer::SFilterBarIsolateHideShow::HandleIsolateTracksClick()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089114)

<a id="sym-1089123"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::HandleShowAllTracksClick

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.h, строка 35 · prototype

```
FReply UE::Sequencer::SFilterBarIsolateHideShow::HandleShowAllTracksClick()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089115)

<a id="sym-1089124"></a>

## UE::Sequencer::SFilterBarIsolateHideShow::GetShowAllTracksButtonTextColor

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterBarIsolateHideShow.h, строка 37 · prototype

```
FSlateColor UE::Sequencer::SFilterBarIsolateHideShow::GetShowAllTracksButtonTextColor() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089116)

<a id="sym-1089125"></a>

## FFilterExpressionHelpDialogConfig::FFilterExpressionHelpDialogConfig

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 16 · function

```
FFilterExpressionHelpDialogConfig::FFilterExpressionHelpDialogConfig()
```

AST · строки 16–20

```
18 Записывает в DialogTitle значение LOCTEXT("DialogTitle", "Text Filter Expression Help")
19 Записывает в DocumentationLink значение TEXT("https://dev.epicgames.com/documentation/en-us/unreal-engine/advanced-search-syntax-in-unreal-engine")
```

<a id="sym-1089126"></a>

## SFilterExpressionHelpDialog::Open

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 27 · function

```
void SFilterExpressionHelpDialog::Open(FFilterExpressionHelpDialogConfig && InConfig)
```

AST · строки 27–61

```
29 Объявляет — const FName IdentifierName = InConfig.IdentifierName;
31 Если (DialogInstance.Contains(IdentifierName) && DialogInstance[IdentifierName].IsValid() && DialogInstance[IdentifierName]->IsVisible())
35   Вызывает DialogInstance[IdentifierName]->BringToFront()
36   Завершает вызов без значения
39 Вызывает DialogInstance.Add(IdentifierName, SNew(SFilterExpressionHelpDialog, MoveTemp(InConfig)))
41 Вызывает DialogInstance[IdentifierName]->GetOnWindowClosedEvent().AddLambda([IdentifierName](const TSharedRef<SWindow>& InWindow) { DialogInstance[IdentifierName].Reset(); })
46 Объявляет — TSharedPtr<SWindow> ParentWindow;
47 Если (FModuleManager::Get().IsModuleLoaded(TEXT("MainFrame")))
49   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
50   Записывает в ParentWindow значение MainFrame.GetParentWindow()
53 Если (ParentWindow.IsValid())
55   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(DialogInstance[IdentifierName].ToSharedRef(), ParentWindow.ToSharedRef())
57 Иначе
59   Вызывает FSlateApplication::Get().AddWindow(DialogInstance[IdentifierName].ToSharedRef())
```

<a id="sym-1089127"></a>

## SFilterExpressionHelpDialog::Open::__anon219965e00102

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 42 · function

```
SFilterExpressionHelpDialog::Open::__anon219965e00102(const TSharedRef<SWindow>& InWindow)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [IdentifierName]
43 Вызывает DialogInstance[IdentifierName].Reset()
```

<a id="sym-1089128"></a>

## SFilterExpressionHelpDialog::IsOpen

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 63 · function

```
bool SFilterExpressionHelpDialog::IsOpen(const FName InName)
```

AST · строки 63–66

```
65 Возвращает DialogInstance.Contains(InName) && DialogInstance[InName].IsValid()
```

<a id="sym-1089129"></a>

## SFilterExpressionHelpDialog::CloseWindow

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 68 · function

```
void SFilterExpressionHelpDialog::CloseWindow(const FName InName)
```

AST · строки 68–77

```
70 Если (DialogInstance.Contains(InName) && DialogInstance[InName].IsValid())
72   Вызывает DialogInstance[InName]->RequestDestroyWindow()
73   Вызывает DialogInstance[InName].Reset()
75   Вызывает DialogInstance.Remove(InName)
```

<a id="sym-1089130"></a>

## SFilterExpressionHelpDialog::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 79 · function

```
void SFilterExpressionHelpDialog::Construct(const FArguments & InArgs,FFilterExpressionHelpDialogConfig && InConfig)
```

AST · строки 79–117

```
81 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Config = MoveTemp(InConfig);
83 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SWindow::Construct(SWindow::FArguments() .Title(Config.DialogTitle) .AutoCenter(EAutoCenter::PrimaryWorkArea) .SizingRule(ESizingRule::Autosized) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false));
93 Объявляет — const TSharedRef<SVerticalBox> ContentWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10.f) [ ConstructDialogHeader() ] + SVerticalBox::Slot() .Padding(5.f) [ SNew(SBox) .MaxDesiredWidth(Config.MaxDesiredWidth) .MaxDesiredHeight(Config.MaxDesiredHeight) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush(TEXT("Brushes.Recessed"))) [ ConstructExpressionWidgetList() ] ] ];
116 Вызывает SetContent(ContentWidget)
```

<a id="sym-1089131"></a>

## SFilterExpressionHelpDialog::ConstructDialogHeader

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 119 · function

```
TSharedRef<SWidget> SFilterExpressionHelpDialog::ConstructDialogHeader()
```

AST · строки 119–160

```
121 Объявляет — const TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0.f, 0.f, 20.f, 0.f) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle(TEXT("Bold"), 11)) .Text(LOCTEXT("HeaderText", "Text Filter Expressions")) ];
131 Если (!Config.DocumentationLink.IsEmpty())
133   Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(12.f)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush(TEXT("Icons.Documentation"))) ]
144   Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SHyperlink) .Text(LOCTEXT("DocumentationLink", "Documentation")) .ToolTipText(FText::Format(LOCTEXT("NavigateToDocumentation", "Open the online documentation ({0})"), FText::FromString(Config.DocumentationLink))) .Style(FAppStyle::Get(), TEXT("HoverOnlyHyperlink")) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .OnNavigate(this, &SFilterExpressionHelpDialog::OpenDocumentationLink) ]
159 Возвращает HorizontalBox
```

<a id="sym-1089132"></a>

## SFilterExpressionHelpDialog::ConstructExpressionWidgetList

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 162 · function

```
TSharedRef<SWidget> SFilterExpressionHelpDialog::ConstructExpressionWidgetList()
```

AST · строки 162–209

```
164 Вызывает Config.ExpressionHelpEntries.Sort([](const FFilterExpressionHelpEntry& InA, const FFilterExpressionHelpEntry& InB) { const int32 CountA = InA.Keys.Num(); if (CountA == 0) { return false; } const int32 CountB = InB.Keys.Num(); if (CountB == 0) { return true; } return InA.Keys.Array()[0].LexicalLess(InB.Keys.Array()[0]); })
181 Объявляет — const TSharedRef<SScrollBox> Container = SNew(SScrollBox);
183 Объявляет — bool bIsFirst = true;
185 Перебор — for (const FFilterExpressionHelpEntry& HelpEntry : Config.ExpressionHelpEntries)
187   Если (bIsFirst)
189     Записывает в bIsFirst значение false
191   Иначе
193     Операция — Container->AddSlot() .AutoSize() [ SNew(SSeparator) ]
200   Операция — Container->AddSlot() .AutoSize() .Padding(0.f, 0.f, 5.f, 0.f) [ ConstructExpressionWidget(HelpEntry) ]
208 Возвращает Container
```

<a id="sym-1089133"></a>

## SFilterExpressionHelpDialog::ConstructExpressionWidgetList::__anon219965e00202

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 165 · function

```
SFilterExpressionHelpDialog::ConstructExpressionWidgetList::__anon219965e00202(const FFilterExpressionHelpEntry& InA, const FFilterExpressionHelpEntry& InB)
```

Лямбда AST · строки 165–179

```
164 Захват лямбды — []
166 Объявляет — const int32 CountA = InA.Keys.Num();
167 Если (CountA == 0)
169   Возвращает false
172 Объявляет — const int32 CountB = InB.Keys.Num();
173 Если (CountB == 0)
175   Возвращает true
178 Возвращает InA.Keys.Array()[0].LexicalLess(InB.Keys.Array()[0])
```

<a id="sym-1089134"></a>

## SFilterExpressionHelpDialog::ConstructExpressionWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 211 · function

```
TSharedRef<SWidget> SFilterExpressionHelpDialog::ConstructExpressionWidget(const FFilterExpressionHelpEntry & InHelpEntry)
```

AST · строки 211–240

```
213 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ConstructKeysWidget(InHelpEntry.Keys) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.f, 0.f, 1.f, 0.f) [ ConstructValueWidget(InHelpEntry.ValueType) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(15.f, 0.f, 5.f, 5.f) [ SNew(STextBlock) .AutoWrapText(true) .TextStyle(FAppStyle::Get(), TEXT("NormalText")) .Text(InHelpEntry.Description) ]
```

<a id="sym-1089135"></a>

## SFilterExpressionHelpDialog::ConstructKeysWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 242 · function

```
TSharedRef<SWidget> SFilterExpressionHelpDialog::ConstructKeysWidget(const TSet<FName> & InKeys)
```

AST · строки 242–270

```
244 Объявляет — const TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
246 Перебор — for (const FName KeyName : InKeys)
248   Объявляет — const FString KeyNameString = KeyName.ToString();
250   Если (HorizontalBox->GetChildren()->Num() > 0)
252     Операция — HorizontalBox->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("KeySeparator", " | ")) ]
260   Операция — HorizontalBox->AddSlot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(KeyColor) .Text(FText::FromName(KeyName)) ]
269 Возвращает HorizontalBox
```

<a id="sym-1089136"></a>

## SFilterExpressionHelpDialog::ConstructValueWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 272 · function

```
TSharedRef<SWidget> SFilterExpressionHelpDialog::ConstructValueWidget(const ESequencerTextFilterValueType InValueType)
```

AST · строки 272–318

```
274 Объявляет — static const FText LessThanText = LOCTEXT("CommaLT", "<");
275 Объявляет — static const FText GreaterThanText = LOCTEXT("CommaGT", ">");
277 Объявляет — const TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
279 Объявляет — auto AddValueTypeSlot = [&HorizontalBox](const FText& InText, const TOptional<FSlateColor> InColor = TOptional<FSlateColor>()) { const TSharedRef<STextBlock> TextWidget = SNew(STextBlock) .Text(InText); if (InColor.IsSet()) { TextWidget->SetColorAndOpacity(InColor.GetValue()); } HorizontalBox->AddSlot() .AutoWidth() [ TextWidget ]; };
296 Выбор ветви — switch (InValueType)
298   Ветка ESequencerTextFilterValueType::String
299     Вызывает AddValueTypeSlot(LessThanText)
300     Вызывает AddValueTypeSlot(LOCTEXT("StringValue", "String"), ValueColor)
301     Вызывает AddValueTypeSlot(GreaterThanText)
302     Выходит из ближайшего цикла или switch — break;
303   Ветка ESequencerTextFilterValueType::Boolean
304     Вызывает AddValueTypeSlot(LessThanText)
305     Вызывает AddValueTypeSlot(LOCTEXT("TrueValue", "True"), ValueColor)
306     Вызывает AddValueTypeSlot(LOCTEXT("Slash", "/"))
307     Вызывает AddValueTypeSlot(LOCTEXT("FalseValue", "False"), ValueColor)
308     Вызывает AddValueTypeSlot(GreaterThanText)
309     Выходит из ближайшего цикла или switch — break;
310   Ветка ESequencerTextFilterValueType::Integer
311     Вызывает AddValueTypeSlot(LessThanText)
312     Вызывает AddValueTypeSlot(LOCTEXT("IntegerValue", "###"), ValueColor)
313     Вызывает AddValueTypeSlot(GreaterThanText)
314     Выходит из ближайшего цикла или switch — break;
317 Возвращает HorizontalBox
```

<a id="sym-1089137"></a>

## SFilterExpressionHelpDialog::ConstructValueWidget::__anon219965e00302

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 280 · function

```
SFilterExpressionHelpDialog::ConstructValueWidget::__anon219965e00302(const FText& InText, const TOptional<FSlateColor> InColor = TOptional<FSlateColor>())
```

Лямбда AST · строки 280–294

```
279 Захват лямбды — [&HorizontalBox]
281 Объявляет — const TSharedRef<STextBlock> TextWidget = SNew(STextBlock) .Text(InText);
284 Если (InColor.IsSet())
286   Вызывает TextWidget->SetColorAndOpacity(InColor.GetValue())
289 Операция — HorizontalBox->AddSlot() .AutoWidth() [ TextWidget ]
```

<a id="sym-1089138"></a>

## SFilterExpressionHelpDialog::OpenDocumentationLink

Source/Editor/Sequencer/Private/Filters/Widgets/SFilterExpressionHelpDialog.cpp, строка 320 · function

```
void SFilterExpressionHelpDialog::OpenDocumentationLink() const
```

AST · строки 320–326

```
322 Если (!Config.DocumentationLink.IsEmpty())
324   Вызывает FPlatformProcess::LaunchURL(*Config.DocumentationLink, nullptr, nullptr)
```

<a id="sym-1089139"></a>

## UE::Sequencer::SSearchAndFilterWidget::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.cpp, строка 20 · function

```
void UE::Sequencer::SSearchAndFilterWidget::Construct(const FArguments & InArgs,const TSharedRef<ISequencerTrackFilters> & InFilterBar,const TSharedRef<FHideIsolateShowViewModel> & InIsolateHideViewModel)
```

AST · строки 20–74

```
26 Записывает в FilterBar значение InFilterBar
27 Записывает в OnSearchTextChanged значение InArgs._OnSearchTextChanged
29 Операция — ChildSlot [ SNew(SHorizontalBox) // Advanced Search Filter Combo Button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ MakeAddFilterButton(InFilterBar, InArgs._OnMakeAddFilterMenuContent) ] // Injected content, e.g. linked filter state toggle button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ InArgs._BeforeSearchBox.Widget ] // Advanced Search Box + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SAssignNew(SearchBox, SSequencerSearchBox, InFilterBar) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SequencerFilterSearch"))) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search")) .OnTextChanged(this, &SSearchAndFilterWidget::OnOutlinerSearchChanged) .OnTextCommitted(this, &SSearchAndFilterWidget::OnOutlinerSearchCommitted) .OnSaveSearchClicked(this, &SSearchAndFilterWidget::OnOutlinerSearchSaved) ] // Isolate / Hide / Show + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SFilterBarIsolateHideShow, InIsolateHideViewModel) ] ]
```

<a id="sym-1089140"></a>

## UE::Sequencer::SSearchAndFilterWidget::SetSearchText

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.cpp, строка 76 · function

```
void UE::Sequencer::SSearchAndFilterWidget::SetSearchText(const FText & InSearchText)
```

Передаёт управление OnSearchTextChanged.ExecuteIfBound с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает OnSearchTextChanged.ExecuteIfBound(InSearchText)
```

<a id="sym-1089141"></a>

## UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.cpp, строка 81 · function

```
void UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchChanged(const FText & InSearchText)
```

Передаёт управление SetSearchText с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает SetSearchText(InSearchText)
```

<a id="sym-1089142"></a>

## UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchCommitted

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.cpp, строка 86 · function

```
void UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchCommitted(const FText & InSearchText,ETextCommit::Type Arg)
```

Передаёт управление SetSearchText с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает SetSearchText(InSearchText)
```

<a id="sym-1089143"></a>

## UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchSaved

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.cpp, строка 91 · function

```
void UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchSaved(const FText & InSearchText)
```

AST · строки 91–97

```
93 Объявляет — FCustomTextFilterData CustomTextFilterData;
94 Записывает в CustomTextFilterData.FilterLabel значение LOCTEXT("NewFilterName", "New Filter Name")
95 Записывает в CustomTextFilterData.FilterString значение InSearchText
96 Вызывает SSequencerCustomTextFilterDialog::CreateWindow_AddCustomTextFilter(FilterBar.ToSharedRef(), CustomTextFilterData)
```

<a id="sym-1089144"></a>

## UE::Sequencer::SSearchAndFilterWidget::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.h, строка 26 · function

```
UE::Sequencer::SSearchAndFilterWidget::SLATE_BEGIN_ARGS(SSearchAndFilterWidget)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1089145"></a>

## UE::Sequencer::SSearchAndFilterWidget::SLATE_EVENT

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.h, строка 28 · prototype

```
UE::Sequencer::SSearchAndFilterWidget::SLATE_EVENT(FOnTextChanged,OnSearchTextChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked when the search text changes.
```

<a id="sym-1089146"></a>

## UE::Sequencer::SSearchAndFilterWidget::GetSearchBox

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.h, строка 44 · function

```
TSharedPtr<SSequencerSearchBox> UE::Sequencer::SSearchAndFilterWidget::GetSearchBox() const
```

AST · строки 44–44

```
44 Возвращает SearchBox
```

<a id="sym-1089147"></a>

## UE::Sequencer::SSearchAndFilterWidget::SetSearchText

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.h, строка 57 · prototype

```
void UE::Sequencer::SSearchAndFilterWidget::SetSearchText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089140)

<a id="sym-1089148"></a>

## UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.h, строка 59 · prototype

```
void UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089141)

<a id="sym-1089149"></a>

## UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchCommitted

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.h, строка 60 · prototype

```
void UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchCommitted(const FText & InSearchText,ETextCommit::Type Arg)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089142)

<a id="sym-1089150"></a>

## UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchSaved

Source/Editor/Sequencer/Private/Filters/Widgets/SSearchAndFilterWidget.h, строка 61 · prototype

```
void UE::Sequencer::SSearchAndFilterWidget::OnOutlinerSearchSaved(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089143)

<a id="sym-1089151"></a>

## SSequencerCustomTextFilterDialog::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 17 · function

```
void SSequencerCustomTextFilterDialog::Construct(const FArguments & InArgs,const TSharedRef<ISequencerTrackFilters> & InFilterBar)
```

AST · строки 17–79

```
19 Записывает в WeakFilterBar значение InFilterBar
21 Записывает в CustomTextFilter значение InArgs._CustomTextFilter
22 Записывает в CustomTextFilterData значение InArgs._CustomTextFilterData
24 Если (CustomTextFilter.IsValid())
26   Записывает в CustomTextFilterData значение CustomTextFilter->CreateCustomTextFilterData()
29 Записывает в InitialFilterSet значение FilterSet
30 Записывает в InitialCustomTextFilterData значение CustomTextFilterData
32 Объявляет — const FText WindowTitle = CustomTextFilter.IsValid() ? LOCTEXT("ModifyCustomTextFilterWindow", "Modify Custom Filter") : LOCTEXT("CreateCustomTextFilterWindow", "Create Custom Filter");
36 Вызывает SWindow::Construct(SWindow::FArguments() .Title(WindowTitle) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::Autosized) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Brushes.Panel"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(20.f, 40.f, 20.f, 0) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ConstructFilterLabelRow() ] + SHorizontalBox::Slot() .AutoWidth() [ ConstructFilterColorRow() ] ] + SVerticalBox::Slot() .Padding(20.f, 20.f, 20.f, 0) .AutoHeight() [ ConstructFilterStringRow() ] + SVerticalBox::Slot() .Padding(20.f, 40.f, 20.f, 20.f) .AutoHeight() [ ConstructButtonRow() ] ] ])
78 Вызывает OnWindowClosed.BindSP(this, &SSequencerCustomTextFilterDialog::HandleWindowClosed)
```

<a id="sym-1089152"></a>

## SSequencerCustomTextFilterDialog::CreateWindow_AddCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 81 · function

```
void SSequencerCustomTextFilterDialog::CreateWindow_AddCustomTextFilter(const TSharedRef<ISequencerTrackFilters> & InFilterBar,const FCustomTextFilterData & InCustomTextFilterData,const TSharedPtr<SWindow> InParentWindow)
```

AST · строки 81–96

```
85 Если (DialogInstance.IsValid() && DialogInstance->IsVisible())
87   Вызывает DialogInstance->BringToFront()
88   Завершает вызов без значения
91 Записывает в DialogInstance значение SNew(SSequencerCustomTextFilterDialog, InFilterBar) .CustomTextFilter(nullptr) .CustomTextFilterData(InCustomTextFilterData)
95 Вызывает ShowWindow(DialogInstance.ToSharedRef(), true, InParentWindow)
```

<a id="sym-1089153"></a>

## SSequencerCustomTextFilterDialog::CreateWindow_EditCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 98 · function

```
void SSequencerCustomTextFilterDialog::CreateWindow_EditCustomTextFilter(const TSharedRef<ISequencerTrackFilters> & InFilterBar,TSharedPtr<FSequencerTrackFilter_CustomText> InCustomTextFilter,const TSharedPtr<SWindow> InParentWindow)
```

AST · строки 98–112

```
102 Если (DialogInstance.IsValid() && DialogInstance->IsVisible())
104   Вызывает DialogInstance->BringToFront()
105   Завершает вызов без значения
108 Записывает в DialogInstance значение SNew(SSequencerCustomTextFilterDialog, InFilterBar) .CustomTextFilter(InCustomTextFilter)
111 Вызывает ShowWindow(DialogInstance.ToSharedRef(), true, InParentWindow)
```

<a id="sym-1089154"></a>

## SSequencerCustomTextFilterDialog::IsOpen

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 114 · function

```
bool SSequencerCustomTextFilterDialog::IsOpen()
```

Возвращает результат DialogInstance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает DialogInstance.IsValid()
```

<a id="sym-1089155"></a>

## SSequencerCustomTextFilterDialog::CloseWindow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 119 · function

```
void SSequencerCustomTextFilterDialog::CloseWindow()
```

AST · строки 119–126

```
121 Если (DialogInstance.IsValid())
123   Вызывает DialogInstance->RequestDestroyWindow()
124   Вызывает DialogInstance.Reset()
```

<a id="sym-1089156"></a>

## SSequencerCustomTextFilterDialog::ShowWindow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 128 · function

```
void SSequencerCustomTextFilterDialog::ShowWindow(const TSharedRef<SWindow> & InWindowToShow,const bool bInModal,const TSharedPtr<SWindow> & InParentWindow)
```

AST · строки 128–153

```
130 Если (bInModal)
132   Объявляет — TSharedPtr<SWidget> ParentWidget = InParentWindow;
134   Если (!ParentWidget.IsValid() && FModuleManager::Get().IsModuleLoaded(TEXT("MainFrame")))
136     Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
137     Записывает в ParentWidget значение MainFrameModule.GetParentWindow()
140   Вызывает FSlateApplication::Get().AddModalWindow(InWindowToShow, ParentWidget)
142 Иначе
144   Если (InParentWindow.IsValid())
146     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(InWindowToShow, InParentWindow.ToSharedRef())
148   Иначе
150     Вызывает FSlateApplication::Get().AddWindow(InWindowToShow)
```

<a id="sym-1089157"></a>

## SSequencerCustomTextFilterDialog::ConstructContentRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 155 · function

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructContentRow(const FText & InLabel,const TSharedRef<SWidget> & InContentWidget)
```

AST · строки 155–180

```
157 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(120.f) [ SNew(STextBlock) .Text(InLabel) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(560.f) [ InContentWidget ] ]
```

<a id="sym-1089158"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterLabelRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 182 · function

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructFilterLabelRow()
```

AST · строки 182–214

```
184 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(120) [ SNew(STextBlock) .Text(LOCTEXT("FilterLabelText", "Filter Label")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(254) [ SAssignNew(FilterLabelTextBox, SEditableTextBox) .Text_Lambda([this]() { return CustomTextFilterData.FilterLabel; }) .OnTextChanged_Lambda([this](const FText& InText) { CustomTextFilterData.FilterLabel = InText; }) ] ]
```

<a id="sym-1089159"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterLabelRow::__anon01d02d320102

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 205 · function

```
SSequencerCustomTextFilterDialog::ConstructFilterLabelRow::__anon01d02d320102()
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — [this]
206 Возвращает CustomTextFilterData.FilterLabel
```

<a id="sym-1089160"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterLabelRow::__anon01d02d320202

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 209 · function

```
SSequencerCustomTextFilterDialog::ConstructFilterLabelRow::__anon01d02d320202(const FText& InText)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this]
210 Записывает в CustomTextFilterData.FilterLabel значение InText
```

<a id="sym-1089161"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterColorRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 216 · function

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructFilterColorRow()
```

AST · строки 216–242

```
218 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(40, 0, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("FilterColorText", "Color")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(20, 0, 0, 0) [ SNew(SColorBlock) .Color_Lambda([this]() { return CustomTextFilterData.FilterColor; }) .CornerRadius(FVector4(4.f, 4.f, 4.f, 4.f)) .Size(FVector2D(70.f, 22.f)) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .OnMouseButtonDown(this, &SSequencerCustomTextFilterDialog::OnColorBlockMouseButtonDown) ]
```

<a id="sym-1089162"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterColorRow::__anon01d02d320302

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 234 · function

```
SSequencerCustomTextFilterDialog::ConstructFilterColorRow::__anon01d02d320302()
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [this]
235 Возвращает CustomTextFilterData.FilterColor
```

<a id="sym-1089163"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterStringRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 244 · function

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructFilterStringRow()
```

AST · строки 244–257

```
246 Объявляет — const TSharedRef<SEditableTextBox> TextStringTextBox = SNew(SEditableTextBox) .Text_Lambda([this]() { return CustomTextFilterData.FilterString; }) .OnTextChanged_Lambda([this](const FText& InText) { CustomTextFilterData.FilterString = InText; });
256 Возвращает ConstructContentRow(LOCTEXT("TextFilterString", "Text Filter String"), TextStringTextBox)
```

<a id="sym-1089164"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterStringRow::__anon01d02d320402

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 248 · function

```
SSequencerCustomTextFilterDialog::ConstructFilterStringRow::__anon01d02d320402()
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [this]
249 Возвращает CustomTextFilterData.FilterString
```

<a id="sym-1089165"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterStringRow::__anon01d02d320502

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 252 · function

```
SSequencerCustomTextFilterDialog::ConstructFilterStringRow::__anon01d02d320502(const FText& InText)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [this]
253 Записывает в CustomTextFilterData.FilterString значение InText
```

<a id="sym-1089166"></a>

## SSequencerCustomTextFilterDialog::ConstructButtonRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 259 · function

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructButtonRow()
```

AST · строки 259–319

```
261 Объявляет — const TSharedRef<SHorizontalBox> ButtonBox = SNew(SHorizontalBox);
263 Если (CustomTextFilter.IsValid())
265   Операция — ButtonBox->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Right) .Padding(0.f, 0.f, 16.f, 0.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("ModifyFilterButton", "Save")) .OnClicked(this, &SSequencerCustomTextFilterDialog::OnSaveButtonClick) ]
275   Операция — ButtonBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .Padding(0.f, 0.f, 16.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("DeleteButton", "Delete")) .OnClicked(this, &SSequencerCustomTextFilterDialog::OnDeleteButtonClick) ]
285 Иначе
287   Операция — ButtonBox->AddSlot() .FillWidth(1.f) .HAlign(HAlign_Right) .Padding(0.f, 0.f, 16.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("CreateAndApplyButton", "Create and Apply")) .OnClicked(this, &SSequencerCustomTextFilterDialog::OnCreateButtonClick, true) ]
297   Операция — ButtonBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .Padding(0.f, 0.f, 16.f, 0.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("CreateButton", "Create")) .OnClicked(this, &SSequencerCustomTextFilterDialog::OnCreateButtonClick, false) ]
309 Операция — ButtonBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SSequencerCustomTextFilterDialog::OnCancelButtonClick) ]
318 Возвращает ButtonBox
```

<a id="sym-1089167"></a>

## SSequencerCustomTextFilterDialog::CheckFilterNameValidity

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 321 · function

```
bool SSequencerCustomTextFilterDialog::CheckFilterNameValidity() const
```

AST · строки 321–359

```
323 Объявляет — const TSharedPtr<ISequencerTrackFilters> FilterBar = WeakFilterBar.Pin();
324 Если (!FilterBar.IsValid())
326   Возвращает false
329 Объявляет — USequencerSettings* const SequencerSettings = FilterBar->GetSequencer().GetSequencerSettings();
330 Если (!IsValid(SequencerSettings))
332   Возвращает false
335 Если (CustomTextFilterData.FilterLabel.IsEmpty())
337   Вызывает FilterLabelTextBox->SetError(LOCTEXT("EmptyFilterLabelError", "Filter Label cannot be empty"))
338   Возвращает false
341 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(FilterBar->GetIdentifier(), true);
343 Объявляет — const TArray<FCustomTextFilterData> CustomTextFilterDatas = Config.GetCustomTextFilters();
346 Перебор — for (const FCustomTextFilterData& Data : CustomTextFilterDatas)
350   Если (Data.FilterLabel.EqualTo(CustomTextFilterData.FilterLabel) && !(CustomTextFilter.IsValid() && Data.FilterLabel.EqualTo(InitialCustomTextFilterData.FilterLabel)))
353     Вызывает FilterLabelTextBox->SetError(LOCTEXT("DuplicateFilterLabelError", "A filter with this label already exists!"))
354     Возвращает false
358 Возвращает true
```

<a id="sym-1089168"></a>

## SSequencerCustomTextFilterDialog::OnColorBlockMouseButtonDown

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 361 · function

```
FReply SSequencerCustomTextFilterDialog::OnColorBlockMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 361–380

```
363 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
365   Объявляет — const FOnLinearColorValueChanged ColorValueChangedDelegate = FOnLinearColorValueChanged::CreateLambda([this](const FLinearColor& InNewColor) { CustomTextFilterData.FilterColor = InNewColor; });
370   Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(CustomTextFilterData.FilterColor, ColorValueChangedDelegate);
371   Записывает в PickerArgs.bIsModal значение true
372   Записывает в PickerArgs.ParentWidget значение SharedThis(this)
374   Вызывает OpenColorPicker(PickerArgs)
376   Возвращает FReply::Handled()
379 Возвращает FReply::Unhandled()
```

<a id="sym-1089169"></a>

## SSequencerCustomTextFilterDialog::OnColorBlockMouseButtonDown::__anon01d02d320602

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 366 · function

```
SSequencerCustomTextFilterDialog::OnColorBlockMouseButtonDown::__anon01d02d320602(const FLinearColor& InNewColor)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [this]
367 Записывает в CustomTextFilterData.FilterColor значение InNewColor
```

<a id="sym-1089170"></a>

## SSequencerCustomTextFilterDialog::OnCreateCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 382 · function

```
void SSequencerCustomTextFilterDialog::OnCreateCustomTextFilter(const bool bInApplyFilter)
```

AST · строки 382–422

```
384 Объявляет — const TSharedPtr<ISequencerTrackFilters> FilterBar = WeakFilterBar.Pin();
385 Если (!FilterBar.IsValid())
387   Завершает вызов без значения
390 Объявляет — USequencerSettings* const SequencerSettings = FilterBar->GetSequencer().GetSequencerSettings();
391 Если (!IsValid(SequencerSettings))
393   Завершает вызов без значения
396 Объявляет — const TSharedRef<FSequencerTrackFilter_CustomText> NewCustomTextFilter = MakeShared<FSequencerTrackFilter_CustomText>(*FilterBar.Get());
397 Вызывает NewCustomTextFilter->SetFromCustomTextFilterData(CustomTextFilterData)
399 Объявляет — const TSharedPtr<FSequencerTrackFilter> NewFilter = StaticCastSharedPtr<FSequencerTrackFilter>(NewCustomTextFilter->GetFilter());
400 Если (!NewFilter.IsValid())
402   Завершает вызов без значения
405 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(FilterBar->GetIdentifier(), false);
406 Вызывает Config.AddCustomTextFilter(CustomTextFilterData)
407 Вызывает SequencerSettings->SaveConfig()
409 Вызывает FilterBar->AddCustomTextFilter(NewCustomTextFilter, false)
411 Если (bInApplyFilter)
413   Вызывает FilterBar->SetTextFilterString(TEXT(""))
414   Вызывает FilterBar->SetFilterActive(NewFilter.ToSharedRef(), true, true)
416 Иначе
418   Вызывает FilterBar->SetFilterEnabled(NewFilter.ToSharedRef(), true, true)
421 Вызывает RequestDestroyWindow()
```

<a id="sym-1089171"></a>

## SSequencerCustomTextFilterDialog::OnModifyCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 424 · function

```
void SSequencerCustomTextFilterDialog::OnModifyCustomTextFilter()
```

AST · строки 424–469

```
426 Объявляет — const TSharedPtr<ISequencerTrackFilters> FilterBar = WeakFilterBar.Pin();
427 Если (!FilterBar.IsValid())
429   Завершает вызов без значения
432 Объявляет — USequencerSettings* const SequencerSettings = FilterBar->GetSequencer().GetSequencerSettings();
433 Если (!IsValid(SequencerSettings))
435   Завершает вызов без значения
438 Объявляет — const TSharedRef<FSequencerTrackFilter_CustomText> CustomTextFilterRef = CustomTextFilter.ToSharedRef();
439 Объявляет — const bool bWasFilterEnabled = FilterBar->IsFilterEnabled(CustomTextFilterRef);
440 Объявляет — const bool bWasFilterActive = FilterBar->IsFilterActive(CustomTextFilterRef);
441 Объявляет — const FString OldFilterName = CustomTextFilterRef->GetDisplayName().ToString();
443 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(FilterBar->GetIdentifier(), false);
444 Вызывает Config.RemoveCustomTextFilter(OldFilterName)
446 Если (CustomTextFilter.IsValid())
448   Вызывает CustomTextFilter->SetFromCustomTextFilterData(CustomTextFilterData)
451 Вызывает Config.AddCustomTextFilter(CustomTextFilterData)
452 Вызывает SequencerSettings->SaveConfig()
454 Вызывает FilterBar->RemoveCustomTextFilter(CustomTextFilterRef, false)
455 Вызывает FilterBar->AddCustomTextFilter(CustomTextFilterRef, false)
457 Объявляет — const FString NewFilterName = CustomTextFilterData.FilterLabel.ToString();
459 Если (bWasFilterActive)
461   Вызывает FilterBar->SetFilterActiveByDisplayName(NewFilterName, true, true)
463 Иначе
463   Если (bWasFilterEnabled)
465     Вызывает FilterBar->SetFilterEnabledByDisplayName(NewFilterName, true, true)
468 Вызывает RequestDestroyWindow()
```

<a id="sym-1089172"></a>

## SSequencerCustomTextFilterDialog::OnCreateButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 471 · function

```
FReply SSequencerCustomTextFilterDialog::OnCreateButtonClick(const bool bInApply)
```

AST · строки 471–479

```
473 Если (CheckFilterNameValidity())
475   Вызывает OnCreateCustomTextFilter(bInApply)
478 Возвращает FReply::Handled()
```

<a id="sym-1089173"></a>

## SSequencerCustomTextFilterDialog::OnSaveButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 481 · function

```
FReply SSequencerCustomTextFilterDialog::OnSaveButtonClick()
```

AST · строки 481–489

```
483 Если (CheckFilterNameValidity())
485   Вызывает OnModifyCustomTextFilter()
488 Возвращает FReply::Handled()
```

<a id="sym-1089174"></a>

## SSequencerCustomTextFilterDialog::OnDeleteButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 491 · function

```
FReply SSequencerCustomTextFilterDialog::OnDeleteButtonClick()
```

AST · строки 491–519

```
493 Если (!CustomTextFilter.IsValid())
495   Возвращает FReply::Handled()
498 Объявляет — const TSharedPtr<ISequencerTrackFilters> FilterBar = WeakFilterBar.Pin();
499 Если (!FilterBar.IsValid())
501   Возвращает FReply::Handled()
504 Объявляет — USequencerSettings* const SequencerSettings = FilterBar->GetSequencer().GetSequencerSettings();
505 Если (!IsValid(SequencerSettings))
507   Возвращает FReply::Handled()
510 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(FilterBar->GetIdentifier(), false);
511 Вызывает Config.RemoveCustomTextFilter(CustomTextFilterData.FilterLabel.ToString())
512 Вызывает SequencerSettings->SaveConfig()
514 Вызывает FilterBar->RemoveCustomTextFilter(CustomTextFilter.ToSharedRef(), false)
516 Вызывает RequestDestroyWindow()
518 Возвращает FReply::Handled()
```

<a id="sym-1089175"></a>

## SSequencerCustomTextFilterDialog::OnCancelButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 521 · function

```
FReply SSequencerCustomTextFilterDialog::OnCancelButtonClick()
```

AST · строки 521–526

```
523 Вызывает RequestDestroyWindow()
525 Возвращает FReply::Handled()
```

<a id="sym-1089176"></a>

## SSequencerCustomTextFilterDialog::HandleWindowClosed

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.cpp, строка 528 · function

```
void SSequencerCustomTextFilterDialog::HandleWindowClosed(const TSharedRef<SWindow> & InWindow)
```

Передаёт управление DialogInstance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 528–531

```
530 Вызывает DialogInstance.Reset()
```

<a id="sym-1089177"></a>

## SSequencerCustomTextFilterDialog::CreateWindow_AddCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 15 · prototype

```
void SSequencerCustomTextFilterDialog::CreateWindow_AddCustomTextFilter(const TSharedRef<ISequencerTrackFilters> & InFilterBar,const FCustomTextFilterData & InCustomTextFilterData=FCustomTextFilterData (),const TSharedPtr<SWindow> InParentWindow=nullptr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089152)

<a id="sym-1089178"></a>

## SSequencerCustomTextFilterDialog::CreateWindow_EditCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 19 · prototype

```
void SSequencerCustomTextFilterDialog::CreateWindow_EditCustomTextFilter(const TSharedRef<ISequencerTrackFilters> & InFilterBar,TSharedPtr<FSequencerTrackFilter_CustomText> InCustomTextFilter,const TSharedPtr<SWindow> InParentWindow=nullptr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089153)

<a id="sym-1089179"></a>

## SSequencerCustomTextFilterDialog::IsOpen

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 23 · prototype

```
bool SSequencerCustomTextFilterDialog::IsOpen()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089154)

<a id="sym-1089180"></a>

## SSequencerCustomTextFilterDialog::CloseWindow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 25 · prototype

```
void SSequencerCustomTextFilterDialog::CloseWindow()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089155)

<a id="sym-1089181"></a>

## SSequencerCustomTextFilterDialog::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 27 · function

```
SSequencerCustomTextFilterDialog::SLATE_BEGIN_ARGS(SSequencerCustomTextFilterDialog)
```

AST · строки 27–29

```
28 Инициализирует — : _CustomTextFilter(nullptr)
29 Пустое тело функции.
```

<a id="sym-1089182"></a>

## SSequencerCustomTextFilterDialog::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 30 · prototype

```
SSequencerCustomTextFilterDialog::SLATE_ARGUMENT(TSharedPtr<FSequencerTrackFilter_CustomText>,CustomTextFilter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1089183"></a>

## SSequencerCustomTextFilterDialog::ShowWindow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 37 · prototype

```
void SSequencerCustomTextFilterDialog::ShowWindow(const TSharedRef<SWindow> & InWindowToShow,const bool bInModal,const TSharedPtr<SWindow> & InParentWindow=nullptr)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089156)

<a id="sym-1089184"></a>

## SSequencerCustomTextFilterDialog::ConstructContentRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 41 · prototype

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructContentRow(const FText & InLabel,const TSharedRef<SWidget> & InContentWidget)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089157)

<a id="sym-1089185"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterLabelRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 42 · prototype

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructFilterLabelRow()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089158)

<a id="sym-1089186"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterColorRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 43 · prototype

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructFilterColorRow()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089161)

<a id="sym-1089187"></a>

## SSequencerCustomTextFilterDialog::ConstructFilterStringRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 44 · prototype

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructFilterStringRow()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089163)

<a id="sym-1089188"></a>

## SSequencerCustomTextFilterDialog::ConstructButtonRow

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 45 · prototype

```
TSharedRef<SWidget> SSequencerCustomTextFilterDialog::ConstructButtonRow()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089166)

<a id="sym-1089189"></a>

## SSequencerCustomTextFilterDialog::CheckFilterNameValidity

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 47 · prototype

```
bool SSequencerCustomTextFilterDialog::CheckFilterNameValidity() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089167)

<a id="sym-1089190"></a>

## SSequencerCustomTextFilterDialog::OnColorBlockMouseButtonDown

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 49 · prototype

```
FReply SSequencerCustomTextFilterDialog::OnColorBlockMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089168)

<a id="sym-1089191"></a>

## SSequencerCustomTextFilterDialog::OnCreateCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 51 · prototype

```
void SSequencerCustomTextFilterDialog::OnCreateCustomTextFilter(const bool bInApplyFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089170)

<a id="sym-1089192"></a>

## SSequencerCustomTextFilterDialog::OnModifyCustomTextFilter

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 52 · prototype

```
void SSequencerCustomTextFilterDialog::OnModifyCustomTextFilter()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089171)

<a id="sym-1089193"></a>

## SSequencerCustomTextFilterDialog::OnCreateButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 54 · prototype

```
FReply SSequencerCustomTextFilterDialog::OnCreateButtonClick(const bool bInApply)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089172)

<a id="sym-1089194"></a>

## SSequencerCustomTextFilterDialog::OnSaveButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 55 · prototype

```
FReply SSequencerCustomTextFilterDialog::OnSaveButtonClick()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089173)

<a id="sym-1089195"></a>

## SSequencerCustomTextFilterDialog::OnDeleteButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 56 · prototype

```
FReply SSequencerCustomTextFilterDialog::OnDeleteButtonClick()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089174)

<a id="sym-1089196"></a>

## SSequencerCustomTextFilterDialog::OnCancelButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 57 · prototype

```
FReply SSequencerCustomTextFilterDialog::OnCancelButtonClick()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089175)

<a id="sym-1089197"></a>

## SSequencerCustomTextFilterDialog::HandleWindowClosed

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerCustomTextFilterDialog.h, строка 59 · prototype

```
void SSequencerCustomTextFilterDialog::HandleWindowClosed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089176)

<a id="sym-1089198"></a>

## SSequencerFilter::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 8 · function

```
void SSequencerFilter::Construct(const FArguments & InArgs)
```

AST · строки 8–62

```
10 Записывает в IsFilterActiveDelegate значение InArgs._OnIsFilterActive
12 Записывает в FilterToggleDelegate значение InArgs._OnFilterToggle
13 Записывает в CtrlClickDelegate значение InArgs._OnCtrlClick
14 Записывает в AltClickDelegate значение InArgs._OnAltClick
15 Записывает в MiddleClickDelegate значение InArgs._OnMiddleClick
16 Записывает в DoubleClickDelegate значение InArgs._OnDoubleClick
18 Записывает в DisplayName значение InArgs._DisplayName
19 Записывает в ToolTipText значение InArgs._ToolTipText
20 Записывает в BlockColor значение InArgs._BlockColor
22 Записывает в GetMenuContentDelegate значение InArgs._OnGetMenuContent
24 Объявляет — TSharedPtr<SWidget> ContentWidget;
25 Объявляет — FName BrushName;
27 Выбор ветви — switch(InArgs._FilterPillStyle)
29   Ветка EFilterPillStyle::Basic
31     Записывает в ContentWidget значение ConstructBasicFilterWidget()
32     Записывает в BrushName значение TEXT("FilterBar.BasicFilterButton")
33     Выходит из ближайшего цикла или switch — break;
35   Ветка EFilterPillStyle::Default
36   Ветка default
38     Записывает в ContentWidget значение ConstructDefaultFilterWidget()
39     Записывает в BrushName значение TEXT("FilterBar.FilterButton")
40     Выходит из ближайшего цикла или switch — break;
44 Операция — ChildSlot [ SAssignNew(ToggleButtonPtr, SSequencerFilterCheckBox) .Style(FAppStyle::Get(), BrushName) .ToolTipText(ToolTipText) .IsChecked(this, &SSequencerFilter::IsChecked) .OnCheckStateChanged(this, &SSequencerFilter::OnFilterToggled) .CheckBoxContentUsesAutoWidth(false) .OnGetMenuContent(this, &SSequencerFilter::GetRightClickMenuContent) [ ContentWidget.ToSharedRef() ] ]
58 Вызывает ToggleButtonPtr->SetOnCtrlClick(FOnClicked::CreateSP(this, &SSequencerFilter::OnFilterCtrlClick))
59 Вызывает ToggleButtonPtr->SetOnAltClick(FOnClicked::CreateSP(this, &SSequencerFilter::OnFilterAltClick))
60 Вызывает ToggleButtonPtr->SetOnMiddleButtonClick(FOnClicked::CreateSP(this, &SSequencerFilter::OnFilterMiddleButtonClick))
61 Вызывает ToggleButtonPtr->SetOnDoubleClick(FOnClicked::CreateSP(this, &SSequencerFilter::OnFilterDoubleClick))
```

<a id="sym-1089199"></a>

## SSequencerFilter::ConstructBasicFilterWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 64 · function

```
TSharedRef<SWidget> SSequencerFilter::ConstructBasicFilterWidget()
```

AST · строки 64–70

```
66 Возвращает SNew(STextBlock) .Margin(0.f) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .Text(DisplayName)
```

<a id="sym-1089200"></a>

## SSequencerFilter::ConstructDefaultFilterWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 72 · function

```
TSharedRef<SWidget> SSequencerFilter::ConstructDefaultFilterWidget()
```

AST · строки 72–98

```
74 Возвращает SNew(SBorder) .Padding(1.f) .BorderImage(FAppStyle::Get().GetBrush(TEXT("FilterBar.FilterBackground"))) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(8, 16)) // was 22 .Image(FAppStyle::Get().GetBrush(TEXT("FilterBar.FilterImage"))) .ColorAndOpacity(this, &SSequencerFilter::GetFilterImageColorAndOpacity) ] + SHorizontalBox::Slot() .Padding(TAttribute<FMargin>(this, &SSequencerFilter::GetFilterNamePadding)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle(TEXT("Regular"), 8)) .Text(DisplayName) .IsEnabled(this, &SSequencerFilter::IsButtonEnabled) ] ]
```

<a id="sym-1089201"></a>

## SSequencerFilter::IsActive

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 100 · function

```
bool SSequencerFilter::IsActive() const
```

AST · строки 100–107

```
102 Если (IsFilterActiveDelegate.IsBound())
104   Возвращает IsFilterActiveDelegate.Execute()
106 Возвращает false
```

<a id="sym-1089202"></a>

## SSequencerFilter::OnFilterToggled

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 109 · function

```
void SSequencerFilter::OnFilterToggled(const ECheckBoxState NewState)
```

AST · строки 109–115

```
111 Если (FilterToggleDelegate.IsBound())
113   Вызывает FilterToggleDelegate.Execute(NewState)
```

<a id="sym-1089203"></a>

## SSequencerFilter::OnFilterCtrlClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 117 · function

```
FReply SSequencerFilter::OnFilterCtrlClick()
```

AST · строки 117–127

```
119 Если (CtrlClickDelegate.IsBound())
121   Вызывает CtrlClickDelegate.Execute()
123   Возвращает FReply::Handled()
126 Возвращает FReply::Unhandled()
```

<a id="sym-1089204"></a>

## SSequencerFilter::OnFilterAltClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 129 · function

```
FReply SSequencerFilter::OnFilterAltClick()
```

AST · строки 129–139

```
131 Если (AltClickDelegate.IsBound())
133   Вызывает AltClickDelegate.Execute()
135   Возвращает FReply::Handled()
138 Возвращает FReply::Unhandled()
```

<a id="sym-1089205"></a>

## SSequencerFilter::OnFilterMiddleButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 141 · function

```
FReply SSequencerFilter::OnFilterMiddleButtonClick()
```

AST · строки 141–151

```
143 Если (MiddleClickDelegate.IsBound())
145   Вызывает MiddleClickDelegate.Execute()
147   Возвращает FReply::Handled()
150 Возвращает FReply::Unhandled()
```

<a id="sym-1089206"></a>

## SSequencerFilter::OnFilterDoubleClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 153 · function

```
FReply SSequencerFilter::OnFilterDoubleClick()
```

AST · строки 153–163

```
155 Если (DoubleClickDelegate.IsBound())
157   Вызывает DoubleClickDelegate.Execute()
159   Возвращает FReply::Handled()
162 Возвращает FReply::Unhandled()
```

<a id="sym-1089207"></a>

## SSequencerFilter::GetRightClickMenuContent

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 165 · function

```
TSharedRef<SWidget> SSequencerFilter::GetRightClickMenuContent()
```

AST · строки 165–172

```
167 Если (GetMenuContentDelegate.IsBound())
169   Возвращает GetMenuContentDelegate.Execute()
171 Возвращает SNullWidget::NullWidget
```

<a id="sym-1089208"></a>

## SSequencerFilter::IsChecked

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 174 · function

```
ECheckBoxState SSequencerFilter::IsChecked() const
```

AST · строки 174–177

```
176 Возвращает IsActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1089209"></a>

## SSequencerFilter::GetFilterImageColorAndOpacity

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 179 · function

```
FSlateColor SSequencerFilter::GetFilterImageColorAndOpacity() const
```

AST · строки 179–182

```
181 Возвращает BlockColor.Get(FSlateColor())
```

<a id="sym-1089210"></a>

## SSequencerFilter::GetFilterOverlayVisibility

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 184 · function

```
EVisibility SSequencerFilter::GetFilterOverlayVisibility() const
```

AST · строки 184–187

```
186 Возвращает IsActive() ? EVisibility::Collapsed : EVisibility::HitTestInvisible
```

<a id="sym-1089211"></a>

## SSequencerFilter::GetFilterNamePadding

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 189 · function

```
FMargin SSequencerFilter::GetFilterNamePadding() const
```

AST · строки 189–192

```
191 Возвращает ToggleButtonPtr->IsPressed() ? FMargin(3, 1, 3, 0) : FMargin(3, 0, 3, 0)
```

<a id="sym-1089212"></a>

## SSequencerFilter::IsButtonEnabled

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilter.cpp, строка 194 · function

```
bool SSequencerFilter::IsButtonEnabled() const
```

AST · строки 194–201

```
196 Если (IsFilterActiveDelegate.IsBound())
198   Возвращает IsFilterActiveDelegate.Execute()
200 Возвращает true
```

<a id="sym-1089213"></a>

## SSequencerFilterBar::~SSequencerFilterBar

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 19 · function

```
SSequencerFilterBar::~SSequencerFilterBar()
```

AST · строки 19–36

```
21 Если (const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin())
23   Вызывает FilterBar->OnFiltersChanged().RemoveAll(this)
26 Если (SSequencerCustomTextFilterDialog::IsOpen())
28   Вызывает SSequencerCustomTextFilterDialog::CloseWindow()
31 Если (TextExpressionHelpDialog.IsValid())
33   Вызывает TextExpressionHelpDialog->RequestDestroyWindow()
34   Вызывает TextExpressionHelpDialog.Reset()
```

<a id="sym-1089214"></a>

## SSequencerFilterBar::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 38 · function

```
void SSequencerFilterBar::Construct(const FArguments & InArgs,const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

AST · строки 38–70

```
40 Записывает в WeakFilterBar значение InFilterBar
42 Записывает в FilterPillStyle значение InArgs._FilterPillStyle
44 Записывает в ContextMenu значение MakeShared<FSequencerFilterBarContextMenu>()
46 Записывает в HorizontalContainerWidget значение SNew(SFilterBarClippingHorizontalBox) .OnWrapButtonClicked(FOnGetContent::CreateSP(this, &SSequencerFilterBar::OnWrapButtonClicked)) .IsFocusable(false)
50 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ HorizontalContainerWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ HorizontalContainerWidget->CreateWrapButton() ] ]
64 Вызывает CreateFilterWidgetsFromConfig()
66 Вызывает InFilterBar->OnFiltersChanged().AddSP(this, &SSequencerFilterBar::OnFiltersChanged)
67 Вызывает InFilterBar->OnMuteFiltersChanged().AddSP(this, &SSequencerFilterBar::OnMuteStateChanged)
69 Вызывает OnMuteStateChanged(InFilterBar->AreFiltersMuted())
```

<a id="sym-1089215"></a>

## SSequencerFilterBar::OnMouseButtonUp

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 72 · function

```
FReply SSequencerFilterBar::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 72–94

```
74 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
75 Если (!FilterBar.IsValid())
77   Возвращает FReply::Unhandled()
80 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
82   Объявляет — const FWidgetPath* EventPath = MouseEvent.GetEventPath();
84   Вызывает FSlateApplication::Get().PushMenu(AsShared() , EventPath ? *EventPath : FWidgetPath() , ContextMenu->CreateMenu(FilterBar.ToSharedRef()) , MouseEvent.GetScreenSpacePosition() , FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
90   Возвращает FReply::Handled().ReleaseMouseCapture()
93 Возвращает FReply::Unhandled()
```

<a id="sym-1089216"></a>

## SSequencerFilterBar::GetFilterBar

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 96 · function

```
TSharedPtr<FSequencerFilterBar> SSequencerFilterBar::GetFilterBar() const
```

Возвращает результат WeakFilterBar.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает WeakFilterBar.Pin()
```

<a id="sym-1089217"></a>

## SSequencerFilterBar::HasAnyFilterWidgets

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 101 · function

```
bool SSequencerFilterBar::HasAnyFilterWidgets() const
```

AST · строки 101–104

```
103 Возвращает FilterWidgets.Num() > 0
```

<a id="sym-1089218"></a>

## SSequencerFilterBar::AddWidgetToLayout

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 106 · function

```
void SSequencerFilterBar::AddWidgetToLayout(const TSharedRef<SWidget> & InWidget)
```

AST · строки 106–114

```
108 Операция — HorizontalContainerWidget->AddSlot() .AutoWidth() .Padding(1) [ InWidget ]
```

<a id="sym-1089219"></a>

## SSequencerFilterBar::RemoveWidgetFromLayout

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 116 · function

```
void SSequencerFilterBar::RemoveWidgetFromLayout(const TSharedRef<SWidget> & InWidget)
```

Передаёт управление HorizontalContainerWidget->RemoveSlot с аргументами InWidget. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает HorizontalContainerWidget->RemoveSlot(InWidget)
```

<a id="sym-1089220"></a>

## SSequencerFilterBar::CreateAndAddFilterWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 121 · function

```
void SSequencerFilterBar::CreateAndAddFilterWidget(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 121–144

```
123 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
124 Если (!FilterBar.IsValid())
126   Завершает вызов без значения
129 Объявляет — const TSharedRef<FSequencerFilterBar> FilterBarRef = FilterBar.ToSharedRef();
131 Объявляет — const TSharedRef<SSequencerFilter> NewFilterWidget = SNew(SSequencerFilter) .FilterPillStyle(FilterPillStyle) .DisplayName(this, &SSequencerFilterBar::GetFilterDisplayName, InFilter) .ToolTipText(InFilter, &FSequencerTrackFilter::GetToolTipText) .BlockColor(this, &SSequencerFilterBar::GetFilterBlockColor, InFilter) .OnIsFilterActive(FilterBarRef, &FSequencerFilterBar::IsFilterActive, InFilter) .OnFilterToggle(this, &SSequencerFilterBar::OnFilterToggle, InFilter) .OnAltClick(this, &SSequencerFilterBar::OnFilterAltClick, InFilter) .OnMiddleClick(this, &SSequencerFilterBar::OnFilterMiddleClick, InFilter) .OnDoubleClick(this, &SSequencerFilterBar::OnFilterDoubleClick, InFilter) .OnGetMenuContent(this, &SSequencerFilterBar::OnGetMenuContent, InFilter);
143 Вызывает AddFilterWidget(InFilter, NewFilterWidget)
```

<a id="sym-1089221"></a>

## SSequencerFilterBar::GetFilterDisplayName

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 146 · function

```
FText SSequencerFilterBar::GetFilterDisplayName(const TSharedRef<FSequencerTrackFilter> InFilter) const
```

Возвращает результат InFilter->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает InFilter->GetDisplayName()
```

<a id="sym-1089222"></a>

## SSequencerFilterBar::GetFilterBlockColor

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 151 · function

```
FSlateColor SSequencerFilterBar::GetFilterBlockColor(const TSharedRef<FSequencerTrackFilter> InFilter) const
```

AST · строки 151–165

```
153 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
154 Если (!FilterBar.IsValid())
156   Возвращает FSlateColor()
159 Если (!FilterBar->IsFilterActive(InFilter))
161   Возвращает FAppStyle::Get().GetSlateColor(TEXT("Colors.Recessed"))
161   Операция — ;
164 Возвращает InFilter->GetColor()
```

<a id="sym-1089223"></a>

## SSequencerFilterBar::OnFilterToggle

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 167 · function

```
void SSequencerFilterBar::OnFilterToggle(const ECheckBoxState InNewState,const TSharedRef<FSequencerTrackFilter> InFilter)
```

AST · строки 167–177

```
169 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
170 Если (!FilterBar.IsValid())
172   Завершает вызов без значения
175 Объявляет — const bool bNewActive = InNewState == ECheckBoxState::Checked;
176 Вызывает FilterBar->SetFilterActive(InFilter, bNewActive, true)
```

<a id="sym-1089224"></a>

## SSequencerFilterBar::OnFilterCtrlClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 179 · function

```
void SSequencerFilterBar::OnFilterCtrlClick(const TSharedRef<FSequencerTrackFilter> InFilter)
```

Передаёт управление ActivateAllButThis с аргументами false, InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает ActivateAllButThis(false, InFilter)
```

<a id="sym-1089225"></a>

## SSequencerFilterBar::OnFilterAltClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 184 · function

```
void SSequencerFilterBar::OnFilterAltClick(const TSharedRef<FSequencerTrackFilter> InFilter)
```

Передаёт управление ActivateAllButThis с аргументами true, InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает ActivateAllButThis(true, InFilter)
```

<a id="sym-1089226"></a>

## SSequencerFilterBar::OnFilterMiddleClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 189 · function

```
void SSequencerFilterBar::OnFilterMiddleClick(const TSharedRef<FSequencerTrackFilter> InFilter)
```

AST · строки 189–198

```
191 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
192 Если (!FilterBar.IsValid())
194   Завершает вызов без значения
197 Вызывает FilterBar->SetFilterEnabled(InFilter, false, true)
```

<a id="sym-1089227"></a>

## SSequencerFilterBar::OnFilterDoubleClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 200 · function

```
void SSequencerFilterBar::OnFilterDoubleClick(const TSharedRef<FSequencerTrackFilter> InFilter)
```

Передаёт управление ActivateAllButThis с аргументами false, InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает ActivateAllButThis(false, InFilter)
```

<a id="sym-1089228"></a>

## SSequencerFilterBar::OnGetMenuContent

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 205 · function

```
TSharedRef<SWidget> SSequencerFilterBar::OnGetMenuContent(const TSharedRef<FSequencerTrackFilter> InFilter)
```

AST · строки 205–209

```
207 Записывает в FilterContextMenu значение MakeShared<FSequencerTrackFilterContextMenu>()
208 Возвращает FilterContextMenu->CreateMenuWidget(InFilter)
```

<a id="sym-1089229"></a>

## SSequencerFilterBar::ActivateAllButThis

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 211 · function

```
void SSequencerFilterBar::ActivateAllButThis(const bool bInActive,const TSharedRef<FSequencerTrackFilter> InFilter)
```

AST · строки 211–221

```
213 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
214 Если (!FilterBar.IsValid())
216   Завершает вызов без значения
219 Вызывает FilterBar->ActivateAllEnabledFilters(bInActive, {})
220 Вызывает FilterBar->SetFilterActive(InFilter, !bInActive, true)
```

<a id="sym-1089230"></a>

## SSequencerFilterBar::AddFilterWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 223 · function

```
void SSequencerFilterBar::AddFilterWidget(const TSharedRef<FSequencerTrackFilter> & InFilter,const TSharedRef<SSequencerFilter> & InFilterWidget)
```

AST · строки 223–238

```
225 Вызывает FilterWidgets.Add(InFilter, InFilterWidget)
226 Вызывает FilterWidgets.KeySort([](const TSharedRef<FSequencerTrackFilter>& InFilterA , const TSharedRef<FSequencerTrackFilter>& InFilterB) { return InFilterA->GetDisplayName().CompareTo(InFilterB->GetDisplayName()) < 0; })
233 Вызывает HorizontalContainerWidget->ClearChildren()
234 Перебор — for (const TPair<TSharedRef<FSequencerTrackFilter>, TSharedRef<SSequencerFilter>>& Pair : FilterWidgets)
236   Вызывает AddWidgetToLayout(Pair.Value)
```

<a id="sym-1089231"></a>

## SSequencerFilterBar::AddFilterWidget::__anon441e8af70102

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 228 · function

```
SSequencerFilterBar::AddFilterWidget::__anon441e8af70102(const TSharedRef<FSequencerTrackFilter>& InFilterA , const TSharedRef<FSequencerTrackFilter>& InFilterB)
```

Лямбда AST · строки 228–230

```
226 Захват лямбды — []
229 Возвращает InFilterA->GetDisplayName().CompareTo(InFilterB->GetDisplayName()) < 0
```

<a id="sym-1089232"></a>

## SSequencerFilterBar::RemoveFilterWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 240 · function

```
void SSequencerFilterBar::RemoveFilterWidget(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 240–250

```
242 Если (!FilterWidgets.Contains(InFilter))
244   Завершает вызов без значения
247 Вызывает RemoveWidgetFromLayout(FilterWidgets[InFilter])
249 Вызывает FilterWidgets.Remove(InFilter)
```

<a id="sym-1089233"></a>

## SSequencerFilterBar::RemoveAllFilterWidgets

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 252 · function

```
void SSequencerFilterBar::RemoveAllFilterWidgets()
```

AST · строки 252–260

```
254 Перебор — for (const TPair<TSharedRef<FSequencerTrackFilter>, TSharedRef<SSequencerFilter>>& FilterPair : FilterWidgets)
256   Вызывает RemoveWidgetFromLayout(FilterPair.Value)
259 Вызывает FilterWidgets.Empty()
```

<a id="sym-1089234"></a>

## SSequencerFilterBar::RemoveAllFilterWidgetsButThis

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 262 · function

```
void SSequencerFilterBar::RemoveAllFilterWidgetsButThis(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 262–284

```
264 Если (!FilterWidgets.Contains(InFilter))
266   Завершает вызов без значения
269 Перебор — for (const TPair<TSharedRef<FSequencerTrackFilter>, TSharedRef<SSequencerFilter>>& FilterPair : FilterWidgets)
271   Если (FilterPair.Key == InFilter)
273     Переходит к следующей итерации — continue;
276   Вызывает RemoveWidgetFromLayout(FilterPair.Value)
279 Объявляет — const TSharedRef<SSequencerFilter> PreviousWidget = FilterWidgets[InFilter];
281 Вызывает FilterWidgets.Empty()
283 Вызывает AddFilterWidget(InFilter, PreviousWidget)
```

<a id="sym-1089235"></a>

## SSequencerFilterBar::OnEnableAllGroupFilters

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 286 · function

```
void SSequencerFilterBar::OnEnableAllGroupFilters(bool bEnableAll)
```

AST · строки 286–310

```
288 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
289 Если (!FilterBar.IsValid())
291   Завершает вызов без значения
294 Объявляет — UMovieSceneSequence* const FocusedMovieSequence = FilterBar->GetSequencer().GetFocusedMovieSceneSequence();
295 Если (!IsValid(FocusedMovieSequence))
297   Завершает вызов без значения
300 Объявляет — UMovieScene* const FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
301 Если (!IsValid(FocusedMovieScene))
303   Завершает вызов без значения
306 Перебор — for (UMovieSceneNodeGroup* const NodeGroup : FocusedMovieScene->GetNodeGroups())
308   Вызывает NodeGroup->SetEnableFilter(bEnableAll)
```

<a id="sym-1089236"></a>

## SSequencerFilterBar::OnNodeGroupFilterClicked

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 312 · function

```
void SSequencerFilterBar::OnNodeGroupFilterClicked(UMovieSceneNodeGroup * NodeGroup)
```

AST · строки 312–318

```
314 Если (NodeGroup)
316   Вызывает NodeGroup->SetEnableFilter(!NodeGroup->GetEnableFilter())
```

<a id="sym-1089237"></a>

## SSequencerFilterBar::GetWorld

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 320 · function

```
UWorld * SSequencerFilterBar::GetWorld() const
```

AST · строки 320–335

```
322 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
323 Если (!FilterBar.IsValid())
325   Возвращает nullptr
328 Объявляет — UObject* const PlaybackContext = FilterBar->GetSequencer().GetPlaybackContext();
329 Если (!IsValid(PlaybackContext))
331   Возвращает nullptr
334 Возвращает PlaybackContext->GetWorld()
```

<a id="sym-1089238"></a>

## SSequencerFilterBar::OnFiltersChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 337 · function

```
void SSequencerFilterBar::OnFiltersChanged(const ESequencerFilterChange InChangeType,const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 337–360

```
339 Выбор ветви — switch (InChangeType)
341   Ветка ESequencerFilterChange::Enable
342   Ветка ESequencerFilterChange::Activate
344     Если (!FilterWidgets.Contains(InFilter))
346       Вызывает CreateAndAddFilterWidget(InFilter)
348     Выходит из ближайшего цикла или switch — break;
350   Ветка ESequencerFilterChange::Disable
352     Вызывает RemoveFilterWidget(InFilter)
353     Выходит из ближайшего цикла или switch — break;
355   Ветка ESequencerFilterChange::Deactivate
357     Выходит из ближайшего цикла или switch — break;
359 Операция — ;
```

<a id="sym-1089239"></a>

## SSequencerFilterBar::OnMuteStateChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 362 · function

```
void SSequencerFilterBar::OnMuteStateChanged(bool bNewIsMuted)
```

AST · строки 362–366

```
364 Объявляет — const bool bIsEnabled = !bNewIsMuted;
365 Вызывает HorizontalContainerWidget->SetEnabled(bIsEnabled)
```

<a id="sym-1089240"></a>

## SSequencerFilterBar::CreateFilterWidgetsFromConfig

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 368 · function

```
void SSequencerFilterBar::CreateFilterWidgetsFromConfig()
```

AST · строки 368–415

```
370 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
371 Если (!FilterBar.IsValid())
373   Завершает вызов без значения
376 Объявляет — USequencerSettings* const SequencerSettings = FilterBar->GetSequencer().GetSequencerSettings();
377 Вызывает check(IsValid(SequencerSettings))
379 Объявляет — constexpr bool bSaveConfig = false;
380 Объявляет — const FName InstanceIdentifier = FilterBar->GetIdentifier();
381 Объявляет — const FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(InstanceIdentifier, bSaveConfig);
383 Вызывает RemoveAllFilterWidgets()
385 Объявляет — const TSet<TSharedRef<FFilterCategory>> DisplayableCategories = FilterBar->GetConfigCategories();
386 Объявляет — const auto LoadFilterFromConfig = [this, &Config, &DisplayableCategories](const TSharedRef<FSequencerTrackFilter>& InFilter) { const TSharedPtr<FFilterCategory> FilterCategory = InFilter->GetCategory(); if (FilterCategory.IsValid() && !DisplayableCategories.Contains(FilterCategory.ToSharedRef())) { return; } const FString FilterName = InFilter->GetDisplayName().ToString(); if (!Config.IsFilterEnabled(FilterName)) { return; } if (!FilterWidgets.Contains(InFilter)) { CreateAndAddFilterWidget(InFilter); } };
406 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : FilterBar->GetCommonFilters())
408   Вызывает LoadFilterFromConfig(Filter)
411 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& Filter : FilterBar->GetAllCustomTextFilters())
413   Вызывает LoadFilterFromConfig(Filter)
```

<a id="sym-1089241"></a>

## SSequencerFilterBar::CreateFilterWidgetsFromConfig::__anon441e8af70202

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 387 · function

```
SSequencerFilterBar::CreateFilterWidgetsFromConfig::__anon441e8af70202(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 387–404

```
386 Захват лямбды — [this, &Config, &DisplayableCategories]
388 Объявляет — const TSharedPtr<FFilterCategory> FilterCategory = InFilter->GetCategory();
389 Если (FilterCategory.IsValid() && !DisplayableCategories.Contains(FilterCategory.ToSharedRef()))
391   Завершает вызов без значения
394 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
395 Если (!Config.IsFilterEnabled(FilterName))
397   Завершает вызов без значения
400 Если (!FilterWidgets.Contains(InFilter))
402   Вызывает CreateAndAddFilterWidget(InFilter)
```

<a id="sym-1089242"></a>

## SSequencerFilterBar::OnWrapButtonClicked

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.cpp, строка 417 · function

```
TSharedRef<SWidget> SSequencerFilterBar::OnWrapButtonClicked()
```

AST · строки 417–448

```
419 Объявляет — const TSharedRef<SVerticalBox> VerticalContainer = SNew(SVerticalBox);
421 Объявляет — const int32 NumSlots = HorizontalContainerWidget->NumSlots();
422 Объявляет — int32 SlotIndex = HorizontalContainerWidget->GetClippedIndex();
423 Цикл — for (; SlotIndex < NumSlots; ++SlotIndex)
425   Объявляет — SHorizontalBox::FSlot& Slot = HorizontalContainerWidget->GetSlot(SlotIndex);
427   Операция — VerticalContainer->AddSlot() .AutoHeight() .Padding(1.f) [ Slot.GetWidget() ]
435 Объявляет — const TSharedRef<SBorder> ContainerBorder = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Brushes.Panel"))) .Padding(0.f, 2.f, 2.f, 2.f) [ VerticalContainer ];
442 Возвращает SNew(SBox) .Padding(8.f) [ HorizontalContainerWidget->WrapVerticalListWithHeading(ContainerBorder , FPointerEventHandler::CreateSP(this, &SSequencerFilterBar::OnMouseButtonUp)) ]
```

<a id="sym-1089243"></a>

## SSequencerFilterBar::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 22 · function

```
SSequencerFilterBar::SLATE_BEGIN_ARGS(SSequencerFilterBar)
```

AST · строки 22–25

```
23 Инициализирует — : _FilterPillStyle(EFilterPillStyle::Default) , _UseSectionsForCategories(true)
25 Пустое тело функции.
```

<a id="sym-1089244"></a>

## SSequencerFilterBar::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 27 · prototype

```
SSequencerFilterBar::SLATE_ARGUMENT(EFilterPillStyle,FilterPillStyle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Determines how each individual filter pill looks like
```

<a id="sym-1089245"></a>

## SSequencerFilterBar::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 37 · prototype

```
void SSequencerFilterBar::Construct(const FArguments & InArgs,const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089214)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1089246"></a>

## SSequencerFilterBar::OnMouseButtonUp

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 40 · prototype

```
FReply SSequencerFilterBar::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089215)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1089247"></a>

## SSequencerFilterBar::GetFilterBar

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 43 · prototype

```
TSharedPtr<FSequencerFilterBar> SSequencerFilterBar::GetFilterBar() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089216)

<a id="sym-1089248"></a>

## SSequencerFilterBar::HasAnyFilterWidgets

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 45 · prototype

```
bool SSequencerFilterBar::HasAnyFilterWidgets() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089217)

<a id="sym-1089249"></a>

## SSequencerFilterBar::AddWidgetToLayout

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 48 · prototype

```
void SSequencerFilterBar::AddWidgetToLayout(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089218)

<a id="sym-1089250"></a>

## SSequencerFilterBar::RemoveWidgetFromLayout

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 49 · prototype

```
void SSequencerFilterBar::RemoveWidgetFromLayout(const TSharedRef<SWidget> & InWidget)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089219)

<a id="sym-1089251"></a>

## SSequencerFilterBar::CreateAndAddFilterWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 51 · prototype

```
void SSequencerFilterBar::CreateAndAddFilterWidget(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089220)

<a id="sym-1089252"></a>

## SSequencerFilterBar::AddFilterWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 52 · prototype

```
void SSequencerFilterBar::AddFilterWidget(const TSharedRef<FSequencerTrackFilter> & InFilter,const TSharedRef<SSequencerFilter> & InFilterWidget)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089230)

<a id="sym-1089253"></a>

## SSequencerFilterBar::RemoveFilterWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 53 · prototype

```
void SSequencerFilterBar::RemoveFilterWidget(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089232)

<a id="sym-1089254"></a>

## SSequencerFilterBar::RemoveAllFilterWidgets

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 54 · prototype

```
void SSequencerFilterBar::RemoveAllFilterWidgets()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089233)

<a id="sym-1089255"></a>

## SSequencerFilterBar::RemoveAllFilterWidgetsButThis

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 55 · prototype

```
void SSequencerFilterBar::RemoveAllFilterWidgetsButThis(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089234)

<a id="sym-1089256"></a>

## SSequencerFilterBar::GetWorld

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 57 · prototype

```
UWorld * SSequencerFilterBar::GetWorld() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089237)

<a id="sym-1089257"></a>

## SSequencerFilterBar::OnEnableAllGroupFilters

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 59 · prototype

```
void SSequencerFilterBar::OnEnableAllGroupFilters(bool bEnableAll)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089235)

<a id="sym-1089258"></a>

## SSequencerFilterBar::OnNodeGroupFilterClicked

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 60 · prototype

```
void SSequencerFilterBar::OnNodeGroupFilterClicked(UMovieSceneNodeGroup * NodeGroup)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089236)

<a id="sym-1089259"></a>

## SSequencerFilterBar::OnFiltersChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 63 · prototype

```
void SSequencerFilterBar::OnFiltersChanged(const ESequencerFilterChange InChangeType,const TSharedRef<FSequencerTrackFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089238)

Комментарий исходника

```
Refreshes the displayed filters based on the filter change.
```

<a id="sym-1089260"></a>

## SSequencerFilterBar::OnMuteStateChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 65 · prototype

```
void SSequencerFilterBar::OnMuteStateChanged(bool bNewIsMuted)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089239)

Комментарий исходника

```
Updates the mute state in response to the owning FSequencerTrackFilter changing mute state.
```

<a id="sym-1089261"></a>

## SSequencerFilterBar::CreateFilterWidgetsFromConfig

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 67 · prototype

```
void SSequencerFilterBar::CreateFilterWidgetsFromConfig()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089240)

<a id="sym-1089262"></a>

## SSequencerFilterBar::OnWrapButtonClicked

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 69 · prototype

```
TSharedRef<SWidget> SSequencerFilterBar::OnWrapButtonClicked()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089242)

<a id="sym-1089263"></a>

## SSequencerFilterBar::GetFilterDisplayName

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 71 · prototype

```
FText SSequencerFilterBar::GetFilterDisplayName(const TSharedRef<FSequencerTrackFilter> InFilter) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089221)

<a id="sym-1089264"></a>

## SSequencerFilterBar::GetFilterBlockColor

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 72 · prototype

```
FSlateColor SSequencerFilterBar::GetFilterBlockColor(const TSharedRef<FSequencerTrackFilter> InFilter) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089222)

<a id="sym-1089265"></a>

## SSequencerFilterBar::OnFilterToggle

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 74 · prototype

```
void SSequencerFilterBar::OnFilterToggle(const ECheckBoxState InNewState,const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089223)

<a id="sym-1089266"></a>

## SSequencerFilterBar::OnFilterCtrlClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 75 · prototype

```
void SSequencerFilterBar::OnFilterCtrlClick(const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089224)

<a id="sym-1089267"></a>

## SSequencerFilterBar::OnFilterAltClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 76 · prototype

```
void SSequencerFilterBar::OnFilterAltClick(const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089225)

<a id="sym-1089268"></a>

## SSequencerFilterBar::OnFilterMiddleClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 77 · prototype

```
void SSequencerFilterBar::OnFilterMiddleClick(const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089226)

<a id="sym-1089269"></a>

## SSequencerFilterBar::OnFilterDoubleClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 78 · prototype

```
void SSequencerFilterBar::OnFilterDoubleClick(const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089227)

<a id="sym-1089270"></a>

## SSequencerFilterBar::OnGetMenuContent

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 80 · prototype

```
TSharedRef<SWidget> SSequencerFilterBar::OnGetMenuContent(const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089228)

<a id="sym-1089271"></a>

## SSequencerFilterBar::ActivateAllButThis

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterBar.h, строка 82 · prototype

```
void SSequencerFilterBar::ActivateAllButThis(const bool bInActive,const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089229)

<a id="sym-1089272"></a>

## SSequencerFilterCheckBox::SetOnCtrlClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterCheckBox.h, строка 11 · function

```
void SSequencerFilterCheckBox::SetOnCtrlClick(const FOnClicked & InNewCtrlClick)
```

Выполняет присваивание OnCtrlClick из InNewCtrlClick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в OnCtrlClick значение InNewCtrlClick
```

<a id="sym-1089273"></a>

## SSequencerFilterCheckBox::SetOnAltClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterCheckBox.h, строка 16 · function

```
void SSequencerFilterCheckBox::SetOnAltClick(const FOnClicked & InNewAltClick)
```

Выполняет присваивание OnAltClick из InNewAltClick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в OnAltClick значение InNewAltClick
```

<a id="sym-1089274"></a>

## SSequencerFilterCheckBox::SetOnMiddleButtonClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterCheckBox.h, строка 21 · function

```
void SSequencerFilterCheckBox::SetOnMiddleButtonClick(const FOnClicked & InNewMiddleButtonClick)
```

Выполняет присваивание OnMiddleButtonClick из InNewMiddleButtonClick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в OnMiddleButtonClick значение InNewMiddleButtonClick
```

<a id="sym-1089275"></a>

## SSequencerFilterCheckBox::SetOnDoubleClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterCheckBox.h, строка 26 · function

```
void SSequencerFilterCheckBox::SetOnDoubleClick(const FOnClicked & InNewDoubleClick)
```

Выполняет присваивание OnDoubleClick из InNewDoubleClick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в OnDoubleClick значение InNewDoubleClick
```

<a id="sym-1089276"></a>

## SSequencerFilterCheckBox::OnMouseButtonUp

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterCheckBox.h, строка 34 · function

```
FReply SSequencerFilterCheckBox::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 34–54

```
36 Если (InPointerEvent.IsControlDown() && OnCtrlClick.IsBound())
38   Возвращает OnCtrlClick.Execute()
41 Если (InPointerEvent.IsAltDown() && OnAltClick.IsBound())
43   Возвращает OnAltClick.Execute()
46 Если (InPointerEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OnMiddleButtonClick.IsBound() )
48   Возвращает OnMiddleButtonClick.Execute()
51 Вызывает SCheckBox::OnMouseButtonUp(InGeometry, InPointerEvent)
53 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-1089277"></a>

## SSequencerFilterCheckBox::OnMouseButtonDoubleClick

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterCheckBox.h, строка 56 · function

```
FReply SSequencerFilterCheckBox::OnMouseButtonDoubleClick(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 56–64

```
58 Если (InPointerEvent.GetEffectingButton() == EKeys::LeftMouseButton && OnDoubleClick.IsBound())
60   Возвращает OnDoubleClick.Execute()
63 Возвращает SCheckBox::OnMouseButtonDoubleClick(InGeometry, InPointerEvent)
```

<a id="sym-1089278"></a>

## SSequencerFilterSuggestionListRow::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.cpp, строка 10 · function

```
void SSequencerFilterSuggestionListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 10–19

```
12 Записывает в OwnerTable значение InOwnerTable
14 Вызывает check(InArgs._ListItem.IsValid())
15 Записывает в ListEntry значение InArgs._ListItem
16 Записывает в HighlightText значение InArgs._HighlightText
18 Вызывает SMultiColumnTableRow<TSharedPtr<FSequencerFilterSuggestionListEntryBase>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-1089279"></a>

## SSequencerFilterSuggestionListRow::GenerateWidgetForColumn

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.cpp, строка 21 · function

```
TSharedRef<SWidget> SSequencerFilterSuggestionListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 21–40

```
23 Выбор ветви — switch (ListEntry->GetItemType())
25   Ветка ESequencerFilterSuggestionListEntryType::Header
27     Объявляет — const TSharedPtr<FSequencerFilterSuggestionListHeaderEntry> HeaderListItem = StaticCastSharedPtr<FSequencerFilterSuggestionListHeaderEntry>(ListEntry);
28     Вызывает check(HeaderListItem.IsValid())
29     Возвращает CreateHeaderItem(HeaderListItem, InColumnName)
31   Ветка ESequencerFilterSuggestionListEntryType::Suggestion
33     Объявляет — const TSharedPtr<FSequencerFilterSuggestionListEntry> SuggestionListItem = StaticCastSharedPtr<FSequencerFilterSuggestionListEntry>(ListEntry);
34     Вызывает check(SuggestionListItem.IsValid())
35     Возвращает CreateSuggestionItem(SuggestionListItem, InColumnName)
39 Возвращает SNullWidget::NullWidget
```

<a id="sym-1089280"></a>

## SSequencerFilterSuggestionListRow::CreateHeaderItem

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.cpp, строка 42 · function

```
TSharedRef<SWidget> SSequencerFilterSuggestionListRow::CreateHeaderItem(const TSharedPtr<FSequencerFilterSuggestionListHeaderEntry> & InHeaderListItem,const FName & InColumnName)
```

AST · строки 42–69

```
44 Объявляет — const TSharedRef<SVerticalBox> HeaderBox = SNew(SVerticalBox);
46 Объявляет — const bool bIsFirstItem = OwnerTable->GetNumGeneratedChildren() == 0;
47 Если (!bIsFirstItem)
49   Операция — HeaderBox->AddSlot() .AutoHeight() .Padding(0.f, 4.f, 0.f, 2.f) // Add some empty space before the line, and a tiny bit after it [ SNew(SBorder) .Padding(FAppStyle::GetMargin(TEXT("Menu.Separator.Padding"))) // We'll use the border's padding to actually create the horizontal line .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Separator"))) ]
59 Операция — HeaderBox->AddSlot() .AutoHeight() .Padding(3.f, 0.f) [ SNew(STextBlock) .Text(InHeaderListItem->Title) .TextStyle(FAppStyle::Get(), TEXT("Menu.Heading")) ]
68 Возвращает HeaderBox
```

<a id="sym-1089281"></a>

## SSequencerFilterSuggestionListRow::CreateSuggestionItem

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.cpp, строка 71 · function

```
TSharedRef<SWidget> SSequencerFilterSuggestionListRow::CreateSuggestionItem(const TSharedPtr<FSequencerFilterSuggestionListEntry> & InSuggestionListItem,const FName & InColumnName)
```

AST · строки 71–99

```
73 Если (InColumnName == TEXT("Suggestion"))
75   Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(12.f, 1.f, 9.f, 1.f) [ SNew(STextBlock) .Text(InSuggestionListItem->Suggestion.DisplayName) .ToolTipText(InSuggestionListItem->Suggestion.Description) .HighlightText(HighlightText) ]
86 Если (InColumnName == TEXT("Description"))
88   Возвращает SNew(SBox) .VAlign(VAlign_Bottom) .Padding(3.f, 1.f) [ SNew(STextBlock) .Text(InSuggestionListItem->Suggestion.Description) .TextStyle(FAppStyle::Get(), TEXT("HintText")) ]
98 Возвращает SNullWidget::NullWidget
```

<a id="sym-1089282"></a>

## SSequencerFilterSuggestionListRow::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.h, строка 12 · function

```
SSequencerFilterSuggestionListRow::SLATE_BEGIN_ARGS(SSequencerFilterSuggestionListRow)
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-1089283"></a>

## SSequencerFilterSuggestionListRow::SLATE_ARGUMENT

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.h, строка 14 · prototype

```
SSequencerFilterSuggestionListRow::SLATE_ARGUMENT(TSharedPtr<FSequencerFilterSuggestionListEntryBase>,ListItem)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1089284"></a>

## SSequencerFilterSuggestionListRow::GenerateWidgetForColumn

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.h, строка 22 · prototype

```
TSharedRef<SWidget> SSequencerFilterSuggestionListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089279)

Комментарий исходника

```
~ Begin SMultiColumnTableRow
```

<a id="sym-1089285"></a>

## SSequencerFilterSuggestionListRow::CreateHeaderItem

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.h, строка 25 · prototype

```
TSharedRef<SWidget> SSequencerFilterSuggestionListRow::CreateHeaderItem(const TSharedPtr<FSequencerFilterSuggestionListHeaderEntry> & InHeaderListItem,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089280)

<a id="sym-1089286"></a>

## SSequencerFilterSuggestionListRow::CreateSuggestionItem

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerFilterSuggestionListRow.h, строка 26 · prototype

```
TSharedRef<SWidget> SSequencerFilterSuggestionListRow::CreateSuggestionItem(const TSharedPtr<FSequencerFilterSuggestionListEntry> & InSuggestionListItem,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089281)

<a id="sym-1089287"></a>

## FSequencerSearchCategoryKeyMapFuncs::GetSourceString

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 27 · function

```
const FString & FSequencerSearchCategoryKeyMapFuncs::GetSourceString(const FText & InText)
```

Границы Ctags · строки 27–32

```
29 Объявляет — const FString* SourceString = FTextInspector::GetSourceString(InText);
30 Вызывает check(SourceString)
31 Возвращает *SourceString
```

<a id="sym-1089288"></a>

## FSequencerSearchCategoryKeyMapFuncs::GetSetKey

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 33 · function

```
const FText & FSequencerSearchCategoryKeyMapFuncs::GetSetKey(const TPair<FText,ValueType> & Element)
```

Границы Ctags · строки 33–36

```
35 Возвращает Element.Key
```

<a id="sym-1089289"></a>

## FSequencerSearchCategoryKeyMapFuncs::Matches

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 37 · function

```
bool FSequencerSearchCategoryKeyMapFuncs::Matches(const FText & A,const FText & B)
```

AST · строки 37–40

```
39 Возвращает GetSourceString(A).Equals(GetSourceString(B), ESearchCase::CaseSensitive)
```

<a id="sym-1089290"></a>

## FSequencerSearchCategoryKeyMapFuncs::GetKeyHash

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 41 · function

```
uint32 FSequencerSearchCategoryKeyMapFuncs::GetKeyHash(const FText & Key)
```

AST · строки 41–44

```
43 Возвращает FLocKey::ProduceHash(GetSourceString(Key))
```

<a id="sym-1089291"></a>

## SSequencerSearchBox::Construct

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 47 · function

```
void SSequencerSearchBox::Construct(const FArguments & InArgs,const TWeakPtr<ISequencerFilterBar> & InWeakFilterBar)
```

AST · строки 47–96

```
49 Записывает в WeakFilterBar значение InWeakFilterBar
51 Записывает в OnTextChanged значение InArgs._OnTextChanged
52 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
53 Записывает в OnKeyDownHandler значение InArgs._OnKeyDownHandler
54 Записывает в PossibleSuggestions значение InArgs._PossibleSuggestions
55 Записывает в OnSuggestionFilter значение InArgs._OnSuggestionFilter
56 Записывает в OnSuggestionChosen значение InArgs._OnSuggestionChosen
57 Записывает в PreCommittedText значение InArgs._InitialText.Get()
58 Записывает в bMustMatchPossibleSuggestions значение InArgs._MustMatchPossibleSuggestions.Get()
60 Если (!OnSuggestionFilter.IsBound())
62   Вызывает OnSuggestionFilter.BindSP(this, &SSequencerSearchBox::DefaultSuggestionFilterImpl)
65 Если (!OnSuggestionChosen.IsBound())
67   Вызывает OnSuggestionChosen.BindSP(this, &SSequencerSearchBox::DefaultSuggestionChosenImpl)
70 Операция — ChildSlot [ SAssignNew(SuggestionMenuAnchor, SMenuAnchor) .Placement(InArgs._SuggestionListPlacement) [ /** Use SFilterSearchBox internally to add the ability to show search history and save searches as filters */ SAssignNew(SearchBox, SFilterSearchBox) .InitialText(InArgs._InitialText) .HintText(InArgs._HintText) .ShowSearchHistory(InArgs._ShowSearchHistory) .DelayChangeNotificationsWhileTyping(InArgs._DelayChangeNotificationsWhileTyping) .OnTextChanged(this, &SSequencerSearchBox::HandleTextChanged) .OnTextCommitted(this, &SSequencerSearchBox::HandleTextCommitted) .OnKeyDownHandler(this, &SSequencerSearchBox::HandleKeyDown) .OnSaveSearchClicked(InArgs._OnSaveSearchClicked) ] .MenuContent(GetSuggestionListMenuContent()) ]
89 Объявляет — const TSharedPtr<ISequencerFilterBar> FilterBarPin = WeakFilterBar.Pin();
90 Вызывает check(FilterBarPin)
91 Вызывает FilterBarPin->OnTextFilterTextChanged().AddSP(this, &SSequencerSearchBox::OnFilterTextChanged)
92 Вызывает FilterBarPin->OnMuteFiltersChanged().AddSP(this, &SSequencerSearchBox::OnMuteStateChanged)
94 Вызывает OnFilterTextChanged()
95 Вызывает OnMuteStateChanged(FilterBarPin->AreFiltersMuted())
```

<a id="sym-1089292"></a>

## SSequencerSearchBox::GetSuggestionListMenuContent

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 98 · function

```
TSharedRef<SWidget> SSequencerSearchBox::GetSuggestionListMenuContent()
```

AST · строки 98–135

```
100 Объявляет — const USequencerSettings* const SequencerSettings = GetDefault<USequencerSettings>();
101 Вызывает check(SequencerSettings)
103 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Background"))) .Padding(FMargin(2)) [ SNew(SBox) .MinDesiredWidth(180) .MinDesiredHeight(16) .MaxDesiredHeight(260) [ SAssignNew(SuggestionListView, SListView<TSharedPtr<FSequencerFilterSuggestionListEntryBase>>) .ListItemsSource(&SuggestionItems) .SelectionMode(ESelectionMode::Single) // Ideally the mouse over would not highlight while keyboard controls the UI .OnGenerateRow(this, &SSequencerSearchBox::MakeSuggestionListItemWidget) .OnSelectionChanged(this, &SSequencerSearchBox::OnSelectionChanged) .ScrollbarDragFocusCause(EFocusCause::SetDirectly) // Use SetDirect so that clicking the scrollbar doesn't close the suggestions list .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column("Suggestion") .DefaultLabel(LOCTEXT("SuggestionColumnHeader", "Suggestion")) .FixedWidth(180.f) .VAlignCell(VAlign_Center) .HAlignCell(HAlign_Left) + SHeaderRow::Column("Description") .DefaultLabel(LOCTEXT("DescriptionColumnHeader", "Description")) .FillWidth(1.f) .VAlignCell(VAlign_Center) .HAlignCell(HAlign_Left) ) ] ]
```

<a id="sym-1089293"></a>

## SSequencerSearchBox::GetText

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 137 · function

```
FText SSequencerSearchBox::GetText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает SearchBox->GetText()
```

<a id="sym-1089294"></a>

## SSequencerSearchBox::SetText

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 142 · function

```
void SSequencerSearchBox::SetText(const TAttribute<FText> & InNewText)
```

AST · строки 142–155

```
144 Вызывает SearchBox->SetText(InNewText)
145 Записывает в PreCommittedText значение InNewText.Get()
148 Если (LastChosenCursorOffset != INDEX_NONE)
150   Объявляет — const FTextLocation CursorLocation = FTextLocation(0, LastChosenCursorOffset);
151   Вызывает SearchBox->SelectText(CursorLocation, CursorLocation)
153   Записывает в LastChosenCursorOffset значение INDEX_NONE
```

<a id="sym-1089295"></a>

## SSequencerSearchBox::SetError

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 157 · function

```
void SSequencerSearchBox::SetError(const FText & InError)
```

Передаёт управление SearchBox->SetError с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает SearchBox->SetError(InError)
```

<a id="sym-1089296"></a>

## SSequencerSearchBox::SetError

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 162 · function

```
void SSequencerSearchBox::SetError(const FString & InError)
```

Передаёт управление SearchBox->SetError с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает SearchBox->SetError(InError)
```

<a id="sym-1089297"></a>

## SSequencerSearchBox::OnPreviewKeyDown

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 167 · function

```
FReply SSequencerSearchBox::OnPreviewKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 167–179

```
169 Если (SuggestionMenuAnchor->IsOpen() && InKeyEvent.GetKey() == EKeys::Escape)
172   Вызывает SuggestionListView->ClearSelection()
173   Вызывает SuggestionMenuAnchor->SetIsOpen(false, false)
175   Возвращает FReply::Handled()
178 Возвращает FReply::Unhandled()
```

<a id="sym-1089298"></a>

## SSequencerSearchBox::HandleKeyDown

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 181 · function

```
FReply SSequencerSearchBox::HandleKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 181–235

```
183 Если (!SearchBox->GetText().IsEmpty() && (InKeyEvent.GetKey() == EKeys::Up || InKeyEvent.GetKey() == EKeys::Down))
186   Если (!SuggestionMenuAnchor->IsOpen())
188     Вызывает SuggestionMenuAnchor->SetIsOpen(true, false)
191   Объявляет — const bool bSelectingUp = InKeyEvent.GetKey() == EKeys::Up;
192   Объявляет — const TSharedPtr<FSequencerFilterSuggestionListEntryBase> SelectedSuggestion = GetSelectedSuggestion();
194   Объявляет — int32 TargetIdx = INDEX_NONE;
195   Если (SelectedSuggestion.IsValid())
197     Объявляет — const int32 SelectionDirection = bSelectingUp ? -1 : 1;
200     Записывает в TargetIdx значение SuggestionItems.IndexOfByKey(SelectedSuggestion)
201     Если (SuggestionItems.IsValidIndex(TargetIdx))
203       Тело цикла — do
205         Обновляет TargetIdx операцией += с SelectionDirection
203       Условие продолжения — (SuggestionItems.IsValidIndex(TargetIdx) && SuggestionItems[TargetIdx]->IsHeader())
210   Иначе
210     Если (!bSelectingUp && SuggestionItems.Num() > 0)
213       Записывает в TargetIdx значение 0
214       Цикл с условием — while (SuggestionItems.IsValidIndex(TargetIdx) && SuggestionItems[TargetIdx]->IsHeader())
216         Обновляет TargetIdx операцией += с 1
220   Если (SuggestionItems.IsValidIndex(TargetIdx))
222     Вызывает SuggestionListView->SetSelection(SuggestionItems[TargetIdx])
223     Вызывает SuggestionListView->RequestScrollIntoView(SuggestionItems[TargetIdx])
226   Возвращает FReply::Handled()
229 Если (OnKeyDownHandler.IsBound())
231   Возвращает OnKeyDownHandler.Execute(InGeometry, InKeyEvent)
234 Возвращает FReply::Unhandled()
```

<a id="sym-1089299"></a>

## SSequencerSearchBox::SupportsKeyboardFocus

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 237 · function

```
bool SSequencerSearchBox::SupportsKeyboardFocus() const
```

Возвращает результат SearchBox->SupportsKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает SearchBox->SupportsKeyboardFocus()
```

<a id="sym-1089300"></a>

## SSequencerSearchBox::HasKeyboardFocus

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 242 · function

```
bool SSequencerSearchBox::HasKeyboardFocus() const
```

Возвращает результат SearchBox->HasKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–246

```
245 Возвращает SearchBox->HasKeyboardFocus()
```

<a id="sym-1089301"></a>

## SSequencerSearchBox::OnFocusReceived

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 248 · function

```
FReply SSequencerSearchBox::OnFocusReceived(const FGeometry & InGeometry,const FFocusEvent & InFocusEvent)
```

Возвращает результат SearchBox->OnFocusReceived с аргументами InGeometry, InFocusEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–252

```
251 Возвращает SearchBox->OnFocusReceived(InGeometry, InFocusEvent)
```

<a id="sym-1089302"></a>

## SSequencerSearchBox::HandleTextChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 254 · function

```
void SSequencerSearchBox::HandleTextChanged(const FText & InNewText)
```

AST · строки 254–261

```
256 Записывает в LastCursorLocation значение SearchBox->GetSelection().GetEnd()
258 Вызывает OnTextChanged.ExecuteIfBound(InNewText)
260 Вызывает UpdateSuggestionList()
```

<a id="sym-1089303"></a>

## SSequencerSearchBox::HandleTextCommitted

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 263 · function

```
void SSequencerSearchBox::HandleTextCommitted(const FText & InNewText,const ETextCommit::Type InCommitType)
```

AST · строки 263–314

```
265 Объявляет — TSharedPtr<FSequencerFilterSuggestionListEntryBase> SelectedSuggestion = GetSelectedSuggestion();
267 Объявляет — FText CommittedText;
268 Если (SelectedSuggestion.IsValid() && !SelectedSuggestion->IsHeader() && InCommitType != ETextCommit::OnCleared)
270   Записывает в CommittedText значение OnSuggestionChosen.Execute(InNewText, SelectedSuggestion->AsSuggestionEntry()->Suggestion.Suggestion)
272 Иначе
274   Если (InCommitType == ETextCommit::OnCleared)
277     Записывает в CommittedText значение FText::GetEmpty()
279   Иначе
279     Если (bMustMatchPossibleSuggestions)
281       Объявляет — const FString NewTextStr = InNewText.ToString();
282       Объявляет — const bool bIsSuggestion = PossibleSuggestions.Get().ContainsByPredicate( [NewTextStr](const FSequencerFilterSuggestion& InSuggestion) { return InSuggestion.Suggestion == NewTextStr; });
287       Если (bIsSuggestion)
289         Записывает в CommittedText значение InNewText
291       Иначе
294         Записывает в CommittedText значение PreCommittedText
297     Иначе
300       Записывает в CommittedText значение InNewText
305 Записывает в bDisableOpeningSuggestions значение true
306 Вызывает SetText(CommittedText)
307 Вызывает OnTextCommitted.ExecuteIfBound(CommittedText, InCommitType)
309 Если (InCommitType != ETextCommit::Default)
312   Вызывает SuggestionMenuAnchor->SetIsOpen(false, false)
```

<a id="sym-1089304"></a>

## SSequencerSearchBox::HandleTextCommitted::__anonc29d3dfb0102

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 284 · function

```
SSequencerSearchBox::HandleTextCommitted::__anonc29d3dfb0102(const FSequencerFilterSuggestion& InSuggestion)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [NewTextStr]
285 Возвращает InSuggestion.Suggestion == NewTextStr
```

<a id="sym-1089305"></a>

## SSequencerSearchBox::OnSelectionChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 316 · function

```
void SSequencerSearchBox::OnSelectionChanged(TSharedPtr<FSequencerFilterSuggestionListEntryBase> InNewValue,const ESelectInfo::Type InSelectInfo)
```

AST · строки 316–327

```
319 Если (InSelectInfo == ESelectInfo::OnMouseClick && !InNewValue->IsHeader())
321   Объявляет — const FText NewText = OnSuggestionChosen.Execute(SearchBox->GetText(), InNewValue->AsSuggestionEntry()->Suggestion.Suggestion);
322   Вызывает SetText(NewText)
324   Вызывает SuggestionMenuAnchor->SetIsOpen(false, false)
325   Вызывает FocusEditBox()
```

<a id="sym-1089306"></a>

## SSequencerSearchBox::MakeSuggestionListItemWidget

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 329 · function

```
TSharedRef<ITableRow> SSequencerSearchBox::MakeSuggestionListItemWidget(const TSharedPtr<FSequencerFilterSuggestionListEntryBase> InSuggestion,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 329–334

```
331 Возвращает SNew(SSequencerFilterSuggestionListRow, InOwnerTable) .ListItem(InSuggestion) .HighlightText(this, &SSequencerSearchBox::GetHighlightText)
```

<a id="sym-1089307"></a>

## SSequencerSearchBox::GetHighlightText

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 336 · function

```
FText SSequencerSearchBox::GetHighlightText() const
```

AST · строки 336–339

```
338 Возвращает SuggestionHighlightText
```

<a id="sym-1089308"></a>

## SSequencerSearchBox::UpdateSuggestionList

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 341 · function

```
void SSequencerSearchBox::UpdateSuggestionList()
```

AST · строки 341–427

```
343 Объявляет — FText SearchText = SearchBox->GetText();
345 Вызывает SuggestionItems.Reset()
346 Записывает в SuggestionHighlightText значение FText::GetEmpty()
348 Если (!SearchText.IsEmpty())
350   Операция — typedef TMap<FText , TArray<TSharedPtr<FSequencerFilterSuggestionListEntryBase>> , FDefaultSetAllocator , FSequencerSearchCategoryKeyMapFuncs<TArray<TSharedPtr<FSequencerFilterSuggestionListEntryBase>>>> FCategorizedSuggestionsMap;
355   Объявляет — FParsedExpression ParsedExpression;
356   Вызывает ExtractSearchFilterTerms(SearchText, ParsedExpression)
359   Объявляет — TArray<FSequencerFilterSuggestion> FilteredSuggestions;
360   Если (PossibleSuggestions.IsBound())
362     Записывает в FilteredSuggestions значение PossibleSuggestions.Get()
364   Иначе
366     Если (!ParsedExpression.Key.IsSet() && ParsedExpression.Value.IsSet())
368       Вызывает DefaultKeySuggestions(SearchText.ToString(), FilteredSuggestions)
370     Иначе
370       Если (ParsedExpression.Key.IsSet())
372         Вызывает DefaultValueSuggestions(ParsedExpression.Key.GetValue(), FilteredSuggestions)
375     Если (ParsedExpression.Value.IsSet())
377       Записывает в SearchText значение FText::FromString(ParsedExpression.Value.GetValue())
382   Вызывает OnSuggestionFilter.Execute(SearchText, FilteredSuggestions, SuggestionHighlightText)
385   Объявляет — FCategorizedSuggestionsMap CategorizedSuggestions;
386   Перебор — for (const FSequencerFilterSuggestion& Suggestion : FilteredSuggestions)
388     Объявляет — TArray<TSharedPtr<FSequencerFilterSuggestionListEntryBase>>& CategorySuggestions = CategorizedSuggestions.FindOrAdd(Suggestion.CategoryName);
390     Объявляет — const TSharedRef<FSequencerFilterSuggestionListEntry> NewSuggestionEntry = MakeShared<FSequencerFilterSuggestionListEntry>();
391     Записывает в NewSuggestionEntry->Suggestion значение Suggestion
393     Вызывает CategorySuggestions.Add(NewSuggestionEntry)
398   Объявляет — const bool bSkipCategoryHeaders = CategorizedSuggestions.Num() == 1 && CategorizedSuggestions.Contains(FText::GetEmpty());
399   Перебор — for (const TPair<FText, TArray<TSharedPtr<FSequencerFilterSuggestionListEntryBase>>>& CategorySuggestionsPair : CategorizedSuggestions)
401     Если (!bSkipCategoryHeaders)
403       Объявляет — const FText CategoryDisplayName = CategorySuggestionsPair.Key.IsEmpty() ? LOCTEXT("UndefinedCategory", "Undefined") : CategorySuggestionsPair.Key;
407       Объявляет — const TSharedRef<FSequencerFilterSuggestionListHeaderEntry> NewHeaderEntry = MakeShared<FSequencerFilterSuggestionListHeaderEntry>(CategoryDisplayName);
409       Вызывает SuggestionItems.Add(NewHeaderEntry)
411     Вызывает SuggestionItems.Append(CategorySuggestionsPair.Value)
415 Если (!bDisableOpeningSuggestions && SuggestionItems.Num() > 0 && HasKeyboardFocus())
417   Вызывает SuggestionMenuAnchor->SetIsOpen(true, false)
419 Иначе
421   Вызывает SuggestionMenuAnchor->SetIsOpen(false, false)
424 Записывает в bDisableOpeningSuggestions значение false
426 Вызывает SuggestionListView->RequestListRefresh()
```

<a id="sym-1089309"></a>

## SSequencerSearchBox::FocusEditBox

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 429 · function

```
void SSequencerSearchBox::FocusEditBox()
```

AST · строки 429–434

```
431 Объявляет — FWidgetPath WidgetToFocusPath;
432 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchBox.ToSharedRef(), WidgetToFocusPath)
433 Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly)
```

<a id="sym-1089310"></a>

## SSequencerSearchBox::GetSelectedSuggestion

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 436 · function

```
TSharedPtr<FSequencerFilterSuggestionListEntryBase> SSequencerSearchBox::GetSelectedSuggestion() const
```

AST · строки 436–451

```
438 Объявляет — TSharedPtr<FSequencerFilterSuggestionListEntryBase> SelectedSuggestion;
440 Если (SuggestionMenuAnchor->IsOpen())
442   Объявляет — const TArray<TSharedPtr<FSequencerFilterSuggestionListEntryBase>>& SelectedSuggestionList = SuggestionListView->GetSelectedItems();
443   Если (SelectedSuggestionList.Num() > 0)
446     Записывает в SelectedSuggestion значение SelectedSuggestionList[0]
450 Возвращает SelectedSuggestion
```

<a id="sym-1089311"></a>

## SSequencerSearchBox::SetOnSaveSearchHandler

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 453 · function

```
void SSequencerSearchBox::SetOnSaveSearchHandler(SFilterSearchBox::FOnSaveSearchClicked InOnSaveSearchHandler)
```

Передаёт управление SearchBox->SetOnSaveSearchHandler с аргументами InOnSaveSearchHandler. Сам вызов записан как отдельная инструкция.

AST · строки 453–456

```
455 Вызывает SearchBox->SetOnSaveSearchHandler(InOnSaveSearchHandler)
```

<a id="sym-1089312"></a>

## SSequencerSearchBox::ExtractSearchFilterTerms

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 458 · function

```
void SSequencerSearchBox::ExtractSearchFilterTerms(const FText & InSearchText,FParsedExpression & OutParsedPair) const
```

AST · строки 458–537

```
460 Объявляет — const TSharedPtr<ISequencerFilterBar> FilterBar = WeakFilterBar.Pin();
461 Если (!FilterBar.IsValid())
463   Завершает вызов без значения
466 Объявляет — const FTextFilterExpressionEvaluator& TextFilterExpressionEvaluator = FilterBar->GetTextFilterExpressionEvaluator();
467 Объявляет — const TArray<FExpressionToken>& ExpressionTokens = TextFilterExpressionEvaluator.GetFilterExpressionTokens();
468 Если (ExpressionTokens.Num() == 0)
470   Завершает вызов без значения
473 Объявляет — const FString SearchString = InSearchText.ToString();
475 Записывает в OutParsedPair.SuggestionIndex значение SearchString.Len()
477 Объявляет — const int32 CaretLocationIndex = LastCursorLocation.GetOffset();
478 Объявляет — const int32 CaretTokenIndex = FindTokenIndex(ExpressionTokens, CaretLocationIndex);
480 Если (CaretTokenIndex == INDEX_NONE)
482   Завершает вызов без значения
488 Объявляет — const FExpressionToken& LastToken = ExpressionTokens[CaretTokenIndex];
490 Объявляет — const int32 SecondToLastIndex = CaretTokenIndex - 1;
491 Объявляет — const int32 ThirdToLastIndex = CaretTokenIndex - 2;
494 Если (LastToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
496   Записывает в OutParsedPair.Value значение LastToken.Context.GetString()
497   Записывает в OutParsedPair.SuggestionIndex значение LastToken.Context.GetCharacterIndex()
499   Если (ExpressionTokens.IsValidIndex(ThirdToLastIndex))
502     Объявляет — const FExpressionToken& ComparisonToken = ExpressionTokens[SecondToLastIndex];
503     Если (IsOperatorToken(ComparisonToken))
505       Объявляет — const FExpressionToken& KeyToken = ExpressionTokens[ThirdToLastIndex];
506       Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
508         Записывает в OutParsedPair.Key значение KeyToken.Context.GetString()
509         Записывает в OutParsedPair.SuggestionIndex значение KeyToken.Context.GetCharacterIndex()
512     Иначе
512       Если (IsLogicalOperatorToken(ComparisonToken))
514         Объявляет — const FExpressionToken& KeyToken = ExpressionTokens[SecondToLastIndex];
515         Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
517           Записывает в OutParsedPair.Key значение KeyToken.Context.GetString()
518           Записывает в OutParsedPair.SuggestionIndex значение LastToken.Context.GetCharacterIndex()
524 Иначе
524   Если (IsOperatorToken(LastToken))
526     Если (ExpressionTokens.IsValidIndex(SecondToLastIndex))
528       Объявляет — const FExpressionToken& KeyToken = ExpressionTokens[SecondToLastIndex];
529       Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
531         Записывает в OutParsedPair.Key значение KeyToken.Context.GetString()
532         Записывает в OutParsedPair.Value значение TEXT("")
533         Записывает в OutParsedPair.SuggestionIndex значение LastToken.Context.GetCharacterIndex()
```

<a id="sym-1089313"></a>

## SSequencerSearchBox::DefaultSuggestionFilterImpl

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 539 · function

```
void SSequencerSearchBox::DefaultSuggestionFilterImpl(const FText & InSearchText,TArray<FSequencerFilterSuggestion> & OutPossibleSuggestions,FText & OutSuggestionHighlightText)
```

AST · строки 539–547

```
541 Вызывает OutPossibleSuggestions.RemoveAll([SearchStr = InSearchText.ToString()](const FSequencerFilterSuggestion& InSuggestion) { return !InSuggestion.Suggestion.Contains(SearchStr); })
546 Записывает в OutSuggestionHighlightText значение InSearchText
```

<a id="sym-1089314"></a>

## SSequencerSearchBox::DefaultSuggestionFilterImpl::__anonc29d3dfb0202

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 542 · function

```
SSequencerSearchBox::DefaultSuggestionFilterImpl::__anonc29d3dfb0202(const FSequencerFilterSuggestion& InSuggestion)
```

Лямбда AST · строки 542–544

```
541 Захват лямбды — [SearchStr = InSearchText.ToString()]
543 Возвращает !InSuggestion.Suggestion.Contains(SearchStr)
```

<a id="sym-1089315"></a>

## SSequencerSearchBox::DefaultSuggestionChosenImpl

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 549 · function

```
FText SSequencerSearchBox::DefaultSuggestionChosenImpl(const FText & InSearchText,const FString & InSuggestion)
```

AST · строки 549–573

```
551 Объявляет — const FTextFilterExpressionEvaluator* const TextFilterExpressionEvaluator = GetTextFilterExpressionEvaluator();
552 Если (!TextFilterExpressionEvaluator)
554   Возвращает InSearchText
557 Объявляет — const TArray<FExpressionToken>& ExpressionTokens = TextFilterExpressionEvaluator->GetFilterExpressionTokens();
558 Объявляет — const int32 CaretLocationIndex = LastCursorLocation.GetOffset();
559 Объявляет — const int32 CaretTokenIndex = FindTokenIndex(ExpressionTokens, CaretLocationIndex);
560 Объявляет — const FExpressionToken& CaretToken = ExpressionTokens[CaretTokenIndex];
561 Объявляет — const int32 SuggestionInsertionIndex = CaretToken.Context.GetCharacterIndex();
562 Объявляет — const FString CaretTokenString = CaretToken.Context.GetString();
565 Объявляет — FString SearchString = InSearchText.ToString();
566 Вызывает SearchString.RemoveAt(SuggestionInsertionIndex, CaretTokenString.Len(), EAllowShrinking::No)
567 Вызывает SearchString.InsertAt(SuggestionInsertionIndex, InSuggestion)
570 Записывает в LastChosenCursorOffset значение SuggestionInsertionIndex + InSuggestion.Len()
572 Возвращает FText::FromString(SearchString)
```

<a id="sym-1089316"></a>

## SSequencerSearchBox::DefaultKeySuggestions

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 575 · function

```
void SSequencerSearchBox::DefaultKeySuggestions(const FString & InKeyValue,TArray<FSequencerFilterSuggestion> & OutPossibleSuggestions)
```

AST · строки 575–606

```
577 Объявляет — const TSharedPtr<ISequencerFilterBar> FilterBar = WeakFilterBar.Pin();
578 Если (!FilterBar.IsValid())
580   Завершает вызов без значения
583 Объявляет — const TArray<TSharedRef<ISequencerTextFilterExpressionContext>>& FilterExpressions = FilterBar->GetTextFilterExpressionContexts();
585 Перебор — for (const TSharedRef<ISequencerTextFilterExpressionContext>& Expression : FilterExpressions)
587   Объявляет — const TArray<FName> Keys = Expression->GetKeys().Array();
588   Перебор — for (const FName Key : Keys)
590     Объявляет — FSequencerFilterSuggestion NewSuggestion;
591     Записывает в NewSuggestion.Suggestion значение Key.ToString()
592     Записывает в NewSuggestion.DisplayName значение FText::FromName(Key)
593     Записывает в NewSuggestion.Description значение Expression->GetDescription()
595     Вызывает OutPossibleSuggestions.Add(NewSuggestion)
600 Вызывает FilterBar->GetCommonFilterKeySuggestions(OutPossibleSuggestions)
602 Вызывает OutPossibleSuggestions.Sort([](const FSequencerFilterSuggestion& InA, const FSequencerFilterSuggestion& InB) { return InA.DisplayName.CompareTo(InB.DisplayName) < 0; })
```

<a id="sym-1089317"></a>

## SSequencerSearchBox::DefaultKeySuggestions::__anonc29d3dfb0302

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 603 · function

```
SSequencerSearchBox::DefaultKeySuggestions::__anonc29d3dfb0302(const FSequencerFilterSuggestion& InA, const FSequencerFilterSuggestion& InB)
```

Лямбда AST · строки 603–605

```
602 Захват лямбды — []
604 Возвращает InA.DisplayName.CompareTo(InB.DisplayName) < 0
```

<a id="sym-1089318"></a>

## SSequencerSearchBox::DefaultValueSuggestions

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 608 · function

```
void SSequencerSearchBox::DefaultValueSuggestions(const FString & InKeyValue,TArray<FSequencerFilterSuggestion> & OutPossibleSuggestions)
```

AST · строки 608–664

```
610 Объявляет — const TSharedPtr<ISequencerFilterBar> FilterBar = WeakFilterBar.Pin();
611 Если (!FilterBar.IsValid())
613   Завершает вызов без значения
616 Объявляет — const TArray<TSharedRef<ISequencerTextFilterExpressionContext>> FilterExpressions = FilterBar->GetTextFilterExpressionContexts();
618 Объявляет — FSequencerTextFilterKeyword FoundKeyword;
619 Объявляет — TSharedPtr<ISequencerTextFilterExpressionContext> FoundExpression;
621 Перебор — for (const TSharedRef<ISequencerTextFilterExpressionContext>& Expression : FilterExpressions)
623   Перебор — for (const FName Key : Expression->GetKeys())
625     Если (InKeyValue.Equals(Key.ToString(), ESearchCase::IgnoreCase))
627       Записывает в FoundExpression значение Expression
628       Переходит к метке — goto end;
633 Операция — end: if (FoundExpression.IsValid()) { if (FoundExpression->GetValueType() == ESequencerTextFilterValueType::Boolean) { FSequencerFilterSuggestion::MakeBooleanSuggestions(OutPossibleSuggestions); } else { const TArray<FSequencerTextFilterKeyword> ValueKeywords = FoundExpression->GetValueKeywords(); for (const FSequencerTextFilterKeyword& ValueKeyword : ValueKeywords) { FSequencerFilterSuggestion NewSuggestion; NewSuggestion.Suggestion = ValueKeyword.Keyword; NewSuggestion.DisplayName = FText::FromString(ValueKeyword.Keyword); NewSuggestion.Description = ValueKeyword.Description; OutPossibleSuggestions.Add(NewSuggestion); } } } else { // Add keys for all common filters to support suggestions for these text expressions FilterBar->GetCommonFilterValueSuggestions(InKeyValue, OutPossibleSuggestions); }
660 Вызывает OutPossibleSuggestions.Sort([](const FSequencerFilterSuggestion& InA, const FSequencerFilterSuggestion& InB) { return InA.DisplayName.CompareTo(InB.DisplayName) < 0; })
```

<a id="sym-1089319"></a>

## SSequencerSearchBox::DefaultValueSuggestions::__anonc29d3dfb0402

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 661 · function

```
SSequencerSearchBox::DefaultValueSuggestions::__anonc29d3dfb0402(const FSequencerFilterSuggestion& InA, const FSequencerFilterSuggestion& InB)
```

Лямбда AST · строки 661–663

```
660 Захват лямбды — []
662 Возвращает InA.DisplayName.CompareTo(InB.DisplayName) < 0
```

<a id="sym-1089320"></a>

## SSequencerSearchBox::OnFilterTextChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 666 · function

```
void SSequencerSearchBox::OnFilterTextChanged()
```

AST · строки 666–683

```
668 Объявляет — const TSharedPtr<ISequencerFilterBar> FilterBar = WeakFilterBar.Pin();
669 Если (!FilterBar)
671   Завершает вызов без значения
676 Объявляет — const FString FilterString = FilterBar->GetTextFilterString();
677 Объявляет — const bool bHasChanged = GetText().ToString() != FilterString;
678 Если (bHasChanged)
680   Объявляет — const FText NewText = FText::FromString(FilterString);
681   Вызывает SetText(NewText)
```

<a id="sym-1089321"></a>

## SSequencerSearchBox::OnMuteStateChanged

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 685 · function

```
void SSequencerSearchBox::OnMuteStateChanged(bool bIsMuted)
```

Передаёт управление SetEnabled с аргументами !bIsMuted. Сам вызов записан как отдельная инструкция.

AST · строки 685–688

```
687 Вызывает SetEnabled(!bIsMuted)
```

<a id="sym-1089322"></a>

## SSequencerSearchBox::IsOperatorToken

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 690 · function

```
bool SSequencerSearchBox::IsOperatorToken(const FExpressionToken & InToken)
```

AST · строки 690–698

```
692 Возвращает InToken.Node.Cast<TextFilterExpressionParser::FEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FNotEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FLess>() || InToken.Node.Cast<TextFilterExpressionParser::FLessOrEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FGreater>() || InToken.Node.Cast<TextFilterExpressionParser::FGreaterOrEqual>()
```

<a id="sym-1089323"></a>

## SSequencerSearchBox::IsLogicalOperatorToken

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 700 · function

```
bool SSequencerSearchBox::IsLogicalOperatorToken(const FExpressionToken & InToken)
```

AST · строки 700–704

```
702 Возвращает InToken.Node.Cast<TextFilterExpressionParser::FAnd>() || InToken.Node.Cast<TextFilterExpressionParser::FOr>()
```

<a id="sym-1089324"></a>

## SSequencerSearchBox::FindTokenIndex

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 706 · function

```
int32 SSequencerSearchBox::FindTokenIndex(const TArray<FExpressionToken> & ExpressionTokens,const int32 InIndexToFind)
```

AST · строки 706–718

```
708 Цикл — for (int32 Index = ExpressionTokens.Num() - 1; Index > 0; --Index)
710   Объявляет — const int32 CharacterIndex = ExpressionTokens[Index].Context.GetCharacterIndex();
711   Объявляет — const int32 TokenLength = ExpressionTokens[Index].Context.GetString().Len();
712   Если (InIndexToFind > CharacterIndex)
714     Возвращает Index
717 Возвращает ExpressionTokens.IsEmpty() ? INDEX_NONE : 0
```

<a id="sym-1089325"></a>

## SSequencerSearchBox::GetTextFilterExpressionEvaluator

Source/Editor/Sequencer/Private/Filters/Widgets/SSequencerSearchBox.cpp, строка 720 · function

```
const FTextFilterExpressionEvaluator * SSequencerSearchBox::GetTextFilterExpressionEvaluator() const
```

AST · строки 720–727

```
722 Если (const TSharedPtr<ISequencerFilterBar> FilterBar = WeakFilterBar.Pin())
724   Возвращает &FilterBar->GetTextFilterExpressionEvaluator()
726 Возвращает nullptr
```

<a id="sym-1089326"></a>

## FSequencerFilterSuggestionListEntryBase::FSequencerFilterSuggestionListEntryBase

Source/Editor/Sequencer/Private/Filters/Widgets/SequencerFilterSuggestionListEntry.h, строка 18 · function

```
FSequencerFilterSuggestionListEntryBase::FSequencerFilterSuggestionListEntryBase(const ESequencerFilterSuggestionListEntryType InItemType)
```

AST · строки 18–20

```
19 Инициализирует — : ItemType(InItemType)
20 Пустое тело функции.
```

<a id="sym-1089327"></a>

## FSequencerFilterSuggestionListEntryBase::GetItemType

Source/Editor/Sequencer/Private/Filters/Widgets/SequencerFilterSuggestionListEntry.h, строка 22 · function

```
ESequencerFilterSuggestionListEntryType FSequencerFilterSuggestionListEntryBase::GetItemType() const
```

AST · строки 22–25

```
24 Возвращает ItemType
```

<a id="sym-1089328"></a>

## FSequencerFilterSuggestionListEntryBase::IsHeader

Source/Editor/Sequencer/Private/Filters/Widgets/SequencerFilterSuggestionListEntry.h, строка 27 · function

```
bool FSequencerFilterSuggestionListEntryBase::IsHeader() const
```

Результат определяет оператор == для левого операнда ItemType и правого операнда ESequencerFilterSuggestionListEntryType::Header.

AST · строки 27–30

```
29 Возвращает ItemType == ESequencerFilterSuggestionListEntryType::Header
```

<a id="sym-1089329"></a>

## FSequencerFilterSuggestionListEntryBase::AsHeaderEntry

Source/Editor/Sequencer/Private/Filters/Widgets/SequencerFilterSuggestionListEntry.h, строка 32 · function

```
TSharedPtr<class FSequencerFilterSuggestionListHeaderEntry> FSequencerFilterSuggestionListEntryBase::AsHeaderEntry()
```

AST · строки 32–35

```
34 Возвращает StaticCastSharedRef<FSequencerFilterSuggestionListHeaderEntry>(SharedThis(this))
```

<a id="sym-1089330"></a>

## FSequencerFilterSuggestionListEntryBase::AsSuggestionEntry

Source/Editor/Sequencer/Private/Filters/Widgets/SequencerFilterSuggestionListEntry.h, строка 37 · function

```
TSharedPtr<class FSequencerFilterSuggestionListEntry> FSequencerFilterSuggestionListEntryBase::AsSuggestionEntry()
```

AST · строки 37–40

```
39 Возвращает StaticCastSharedRef<FSequencerFilterSuggestionListEntry>(SharedThis(this))
```

<a id="sym-1089331"></a>

## FSequencerFilterSuggestionListHeaderEntry::FSequencerFilterSuggestionListHeaderEntry

Source/Editor/Sequencer/Private/Filters/Widgets/SequencerFilterSuggestionListEntry.h, строка 50 · function

```
FSequencerFilterSuggestionListHeaderEntry::FSequencerFilterSuggestionListHeaderEntry(const FText & InTitle)
```

AST · строки 50–53

```
51 Инициализирует — : FSequencerFilterSuggestionListEntryBase(ESequencerFilterSuggestionListEntryType::Header) , Title(InTitle)
53 Пустое тело функции.
```

<a id="sym-1089332"></a>

## FSequencerFilterSuggestionListEntry::FSequencerFilterSuggestionListEntry

Source/Editor/Sequencer/Private/Filters/Widgets/SequencerFilterSuggestionListEntry.h, строка 62 · function

```
FSequencerFilterSuggestionListEntry::FSequencerFilterSuggestionListEntry()
```

AST · строки 62–64

```
63 Инициализирует — : FSequencerFilterSuggestionListEntryBase(ESequencerFilterSuggestionListEntryType::Suggestion)
64 Пустое тело функции.
```

<a id="sym-1089333"></a>

## IKeyArea::IKeyArea

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 21 · function

```
IKeyArea::IKeyArea(TWeakPtr<ISequencerSection> InSection,FMovieSceneChannelHandle InChannel)
```

AST · строки 21–26

```
22 Инициализирует — : TreeSerialNumber(0) , ChannelHandle(InChannel)
25 Вызывает Reinitialize(InSection, InChannel)
```

<a id="sym-1089334"></a>

## IKeyArea::Reinitialize

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 28 · function

```
void IKeyArea::Reinitialize(TWeakPtr<ISequencerSection> InSection,FMovieSceneChannelHandle InChannel)
```

AST · строки 28–47

```
30 Записывает в WeakSection значение InSection
31 Записывает в ChannelHandle значение InChannel
32 Записывает в Color значение FLinearColor::White
34 Если (const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData())
36   Записывает в Color значение MetaData->Color
37   Записывает в ChannelName значение MetaData->Name
38   Записывает в DisplayText значение MetaData->DisplayText
41 Объявляет — UMovieSceneSection* SectionObject = InSection.Pin()->GetSectionObject();
42 Объявляет — UMovieScenePropertyTrack* PropertyTrack = SectionObject->GetTypedOuter<UMovieScenePropertyTrack>();
43 Если (PropertyTrack && PropertyTrack->GetPropertyPath() != NAME_None)
45   Записывает в PropertyBindings значение FTrackInstancePropertyBindings(PropertyTrack->GetPropertyName(), PropertyTrack->GetPropertyPath().ToString())
```

<a id="sym-1089335"></a>

## IKeyArea::ResolveChannel

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 49 · function

```
FMovieSceneChannel * IKeyArea::ResolveChannel() const
```

Возвращает результат ChannelHandle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ChannelHandle.Get()
```

<a id="sym-1089336"></a>

## IKeyArea::GetOwningSection

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 54 · function

```
UMovieSceneSection * IKeyArea::GetOwningSection() const
```

AST · строки 54–58

```
56 Объявляет — TSharedPtr<ISequencerSection> SectionInterface = WeakSection.Pin();
57 Возвращает SectionInterface ? SectionInterface->GetSectionObject() : nullptr
57 Операция — ;
```

<a id="sym-1089337"></a>

## IKeyArea::GetOwningObject

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 60 · function

```
UObject * IKeyArea::GetOwningObject() const
```

AST · строки 60–70

```
62 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
63 Объявляет — UObject* OwningObject = MetaData ? MetaData->WeakOwningObject.Get() : nullptr;
64 Если (OwningObject)
66   Возвращает OwningObject
69 Возвращает GetOwningSection()
```

<a id="sym-1089338"></a>

## IKeyArea::GetSectionInterface

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 72 · function

```
TSharedPtr<ISequencerSection> IKeyArea::GetSectionInterface() const
```

Возвращает результат WeakSection.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает WeakSection.Pin()
```

<a id="sym-1089339"></a>

## IKeyArea::GetName

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 77 · function

```
FName IKeyArea::GetName() const
```

AST · строки 77–80

```
79 Возвращает ChannelName
```

<a id="sym-1089340"></a>

## IKeyArea::SetName

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 82 · function

```
void IKeyArea::SetName(FName InName)
```

Выполняет присваивание ChannelName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в ChannelName значение InName
```

<a id="sym-1089341"></a>

## IKeyArea::FindChannelEditorInterface

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 87 · function

```
ISequencerChannelInterface * IKeyArea::FindChannelEditorInterface() const
```

AST · строки 87–93

```
89 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
90 Объявляет — ISequencerChannelInterface* EditorInterface = SequencerModule.FindChannelEditorInterface(ChannelHandle.GetChannelTypeName());
91 Вызывает ensureMsgf(EditorInterface, TEXT("No channel interface found for type '%s'. Did you forget to call ISequencerModule::RegisterChannelInterface<ChannelType>()?"), *ChannelHandle.GetChannelTypeName().ToString())
92 Возвращает EditorInterface
```

<a id="sym-1089342"></a>

## IKeyArea::AddOrUpdateKey

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 95 · function

```
FKeyHandle IKeyArea::AddOrUpdateKey(FFrameNumber Time,const FGuid & ObjectBindingID,ISequencer & InSequencer)
```

AST · строки 95–136

```
97 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
98 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
99 Объявляет — UMovieSceneSection* Section = GetOwningSection();
100 Вызывает check(Section != nullptr)
103 Объявляет — auto [DecorationEditor, Decoration] = InSequencer.FindDecorationOwner(ChannelHandle, Section);
104 Если (DecorationEditor)
106   Возвращает DecorationEditor->AddOrUpdateKey(*Decoration, *Section, ChannelHandle, Time, ObjectBindingID, InSequencer)
109 Объявляет — UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>();
110 Если (!Track)
112   Возвращает FKeyHandle()
116 Если (!Track->bAutoExpandToKeyframes && (Time < Section->GetInclusiveStartFrame() || Time > Section->GetExclusiveEndFrame()))
118   Возвращает FKeyHandle()
121 Если (const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData())
123   Обновляет Time операцией -= с MetaData->GetOffsetTime(Section)
127 Объявляет — const void* RawExtendedData = ChannelHandle.GetExtendedEditorData();
129 Если (EditorInterface && Channel)
131   Объявляет — FTrackInstancePropertyBindings* BindingsPtr = PropertyBindings.IsSet() ? &PropertyBindings.GetValue() : nullptr;
132   Возвращает EditorInterface->AddOrUpdateKey_Raw(Channel, Section, RawExtendedData, Time, InSequencer, ObjectBindingID, BindingsPtr)
135 Возвращает FKeyHandle()
```

<a id="sym-1089343"></a>

## IKeyArea::DeleteKeys

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 138 · function

```
void IKeyArea::DeleteKeys(TArrayView<const FKeyHandle> InHandles,FFrameNumber InTime)
```

AST · строки 138–147

```
140 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
141 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
143 Если (Channel)
145   Вызывает EditorInterface->DeleteKeys_Raw(Channel, InHandles, InTime)
```

<a id="sym-1089344"></a>

## IKeyArea::DuplicateKey

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 149 · function

```
FKeyHandle IKeyArea::DuplicateKey(FKeyHandle InKeyHandle) const
```

AST · строки 149–159

```
151 Объявляет — FKeyHandle NewHandle = FKeyHandle::Invalid();
153 Если (FMovieSceneChannel* Channel = ChannelHandle.Get())
155   Вызывает Channel->DuplicateKeys(TArrayView<const FKeyHandle>(&InKeyHandle, 1), TArrayView<FKeyHandle>(&NewHandle, 1))
158 Возвращает NewHandle
```

<a id="sym-1089345"></a>

## IKeyArea::SetKeyTimes

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 161 · function

```
void IKeyArea::SetKeyTimes(TArrayView<const FKeyHandle> InKeyHandles,TArrayView<const FFrameNumber> InKeyTimes) const
```

AST · строки 161–191

```
163 Вызывает check(InKeyHandles.Num() == InKeyTimes.Num())
165 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
166 Объявляет — UMovieSceneSection* Section = GetOwningSection();
167 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
169 Если (!Channel || !MetaData || !Section)
171   Завершает вызов без значения
174 Объявляет — FFrameNumber KeyOffset = MetaData->GetOffsetTime(Section);
175 Если (KeyOffset != 0)
178   Объявляет — TArray<FFrameNumber> OffsetKeyTimes;
179   Вызывает OffsetKeyTimes.SetNumUninitialized(InKeyTimes.Num())
180   Цикл — for (int32 i = 0; i < InKeyTimes.Num(); ++i)
182     Записывает в OffsetKeyTimes[i] значение InKeyTimes[i] - KeyOffset
185   Вызывает Channel->SetKeyTimes(InKeyHandles, OffsetKeyTimes)
187 Иначе
189   Вызывает Channel->SetKeyTimes(InKeyHandles, InKeyTimes)
```

<a id="sym-1089346"></a>

## IKeyArea::GetKeyTimes

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 193 · function

```
void IKeyArea::GetKeyTimes(TArrayView<const FKeyHandle> InKeyHandles,TArrayView<FFrameNumber> OutTimes) const
```

AST · строки 193–214

```
195 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
196 Объявляет — UMovieSceneSection* Section = GetOwningSection();
197 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
199 Если (!Channel || !MetaData || !Section)
201   Завершает вызов без значения
204 Вызывает Channel->GetKeyTimes(InKeyHandles, OutTimes)
206 Объявляет — FFrameNumber KeyOffset = MetaData->GetOffsetTime(Section);
207 Если (KeyOffset != 0)
209   Цикл — for (int32 i = 0; i < OutTimes.Num(); ++i)
211     Обновляет OutTimes[i] операцией += с KeyOffset
```

<a id="sym-1089347"></a>

## IKeyArea::GetKeyInfo

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 216 · function

```
void IKeyArea::GetKeyInfo(TArray<FKeyHandle> * OutHandles,TArray<FFrameNumber> * OutTimes,const TRange<FFrameNumber> & WithinRange) const
```

AST · строки 216–252

```
218 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
219 Объявляет — UMovieSceneSection* Section = GetOwningSection();
220 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
222 Если (!Channel || !MetaData || !Section)
224   Завершает вызов без значения
227 Объявляет — FFrameNumber KeyOffset = MetaData->GetOffsetTime(Section);
229 Объявляет — TRange<FFrameNumber> OffsetRange = WithinRange;
230 Если (KeyOffset != 0)
232   Если (OffsetRange.HasLowerBound())
234     Вызывает OffsetRange.SetLowerBoundValue(OffsetRange.GetLowerBoundValue() - KeyOffset)
236   Если (OffsetRange.HasUpperBound())
238     Вызывает OffsetRange.SetUpperBoundValue(OffsetRange.GetUpperBoundValue() - KeyOffset)
242 Вызывает Channel->GetKeys(OffsetRange, OutTimes, OutHandles)
244 Если (OutTimes && KeyOffset != 0)
246   Объявляет — const int32 Num = OutTimes->Num();
247   Цикл — for (int32 i = 0; i < Num; ++i)
249     Обновляет (*OutTimes)[i] операцией += с KeyOffset
```

<a id="sym-1089348"></a>

## IKeyArea::GetKeyStruct

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 254 · function

```
TSharedPtr<FStructOnScope> IKeyArea::GetKeyStruct(FKeyHandle KeyHandle) const
```

AST · строки 254–262

```
256 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
257 Если (EditorInterface)
259   Возвращает EditorInterface->GetKeyStruct_Raw(ChannelHandle, KeyHandle)
261 Возвращает nullptr
```

<a id="sym-1089349"></a>

## IKeyArea::DrawExtra

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 264 · function

```
int32 IKeyArea::DrawExtra(const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId) const
```

AST · строки 264–274

```
266 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
267 Если (EditorInterface)
269   Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
270   Объявляет — const UMovieSceneSection* OwningSection = GetOwningSection();
271   Возвращает EditorInterface->DrawExtra_Raw(Channel, OwningSection, PaintArgs, LayerId)
273 Возвращает LayerId
```

<a id="sym-1089350"></a>

## IKeyArea::DrawKeys

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 276 · function

```
void IKeyArea::DrawKeys(TArrayView<const FKeyHandle> InKeyHandles,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

AST · строки 276–288

```
278 Вызывает check(InKeyHandles.Num() == OutKeyDrawParams.Num())
280 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
281 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
282 Объявляет — UMovieSceneSection* OwningSection = GetOwningSection();
284 Если (EditorInterface && Channel && OwningSection)
286   Возвращает EditorInterface->DrawKeys_Raw(Channel, InKeyHandles, OwningSection, OutKeyDrawParams)
```

<a id="sym-1089351"></a>

## IKeyArea::CanCreateKeyEditor

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 290 · function

```
bool IKeyArea::CanCreateKeyEditor() const
```

AST · строки 290–296

```
292 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
293 Объявляет — const FMovieSceneChannel* Channel = ChannelHandle.Get();
295 Возвращает EditorInterface && Channel && EditorInterface->CanCreateKeyEditor_Raw(Channel)
```

<a id="sym-1089352"></a>

## IKeyArea::CreateKeyEditor

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 298 · function

```
TSharedRef<SWidget> IKeyArea::CreateKeyEditor(TWeakPtr<ISequencer> Sequencer,const FGuid & ObjectBindingID)
```

AST · строки 298–340

```
300 Объявляет — using namespace UE::Sequencer;
302 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
303 Объявляет — UMovieSceneSection* OwningSection = GetOwningSection();
305 Объявляет — TWeakPtr<FTrackInstancePropertyBindings> PropertyBindingsPtr;
306 Если (PropertyBindings.IsSet())
308   Записывает в PropertyBindingsPtr значение TSharedPtr<FTrackInstancePropertyBindings>(AsShared(), &PropertyBindings.GetValue())
311 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
312 Если (EditorInterface && OwningSection && MetaData)
315   Объявляет — UObject* OwningObject = MetaData->WeakOwningObject.Get();
316   Если (OwningObject && OwningObject != OwningSection)
318     Если (TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin())
320       Если (ISequencerDecorationEditor* DecorationEditor = SequencerPtr->FindDecorationEditor(OwningObject->GetClass()))
322         Если (TSharedPtr<SWidget> CustomEditor = DecorationEditor->CreateKeyEditor(*OwningObject, *OwningSection, ChannelHandle, Sequencer, ObjectBindingID))
324           Возвращает CustomEditor.ToSharedRef()
330   Объявляет — FCreateKeyEditorParams Params{ OwningSection, OwningObject, Sequencer.Pin().ToSharedRef(), ObjectBindingID, PropertyBindingsPtr };
337   Возвращает EditorInterface->CreateKeyEditor_Raw(ChannelHandle, Params)
339 Возвращает SNullWidget::NullWidget
```

<a id="sym-1089353"></a>

## IKeyArea::CopyKeys

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 342 · function

```
void IKeyArea::CopyKeys(FMovieSceneClipboardBuilder & ClipboardBuilder,TArrayView<const FKeyHandle> KeyMask) const
```

AST · строки 342–355

```
344 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
345 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
346 Объявляет — UMovieSceneSection* OwningSection = GetOwningSection();
347 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
349 Если (EditorInterface && Channel && OwningSection && MetaData)
351   Объявляет — TGuardValue<FFrameNumber> GuardKeyOffset(ClipboardBuilder.KeyOffset, ClipboardBuilder.KeyOffset + MetaData->GetOffsetTime(OwningSection));
353   Вызывает EditorInterface->CopyKeys_Raw(Channel, OwningSection, ChannelName, ClipboardBuilder, KeyMask)
```

<a id="sym-1089354"></a>

## IKeyArea::PasteKeys

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 357 · function

```
TArray<FKeyHandle> IKeyArea::PasteKeys(const FMovieSceneClipboardKeyTrack & KeyTrack,const FMovieSceneClipboardEnvironment & SrcEnvironment,const FSequencerPasteEnvironment & DstEnvironment)
```

AST · строки 357–394

```
359 Объявляет — TArray<FKeyHandle> PastedKeys;
361 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
362 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
363 Объявляет — UMovieSceneSection* OwningSection = GetOwningSection();
364 Объявляет — UObject* OwningObject = GetOwningObject();
365 Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
367 Если (EditorInterface && Channel && OwningSection && OwningObject && MetaData)
369   Если (OwningSection->IsReadOnly())
371     Возвращает PastedKeys
374   Вызывает OwningObject->Modify()
376   Вызывает EditorInterface->PasteKeys_Raw(Channel, OwningSection, KeyTrack, SrcEnvironment, DstEnvironment, PastedKeys)
378   Объявляет — FFrameNumber KeyOffset = MetaData->GetOffsetTime(OwningSection);
379   Если (KeyOffset != 0)
381     Объявляет — TArray<FFrameNumber> KeyTimes;
382     Вызывает KeyTimes.SetNumUninitialized(PastedKeys.Num())
384     Вызывает Channel->GetKeyTimes(PastedKeys, KeyTimes)
385     Цикл — for (int32 i = 0; i < KeyTimes.Num(); ++i)
387       Обновляет KeyTimes[i] операцией += с KeyOffset
389     Вызывает Channel->SetKeyTimes(PastedKeys, KeyTimes)
393 Возвращает PastedKeys
```

<a id="sym-1089355"></a>

## GetOwningObjectBindingName

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 396 · function

```
FText GetOwningObjectBindingName(UMovieSceneTrack * InTrack,ISequencer & InSequencer)
```

AST · строки 396–411

```
398 Вызывает check(InTrack)
400 Объявляет — UMovieSceneSequence* FocusedSequence = InSequencer.GetFocusedMovieSceneSequence();
401 Объявляет — UMovieScene* MovieScene = FocusedSequence->GetMovieScene();
403 Объявляет — FGuid PossessableGuid;
404 Если (MovieScene->FindTrackBinding(*InTrack, PossessableGuid))
406   Возвращает MovieScene->GetObjectDisplayName(PossessableGuid)
410 Возвращает FText()
```

<a id="sym-1089356"></a>

## UE::MovieScene::CleanUpCurveEditorFormatStringInline

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 417 · function

```
void UE::MovieScene::CleanUpCurveEditorFormatStringInline(FString & InStr)
```

AST · строки 417–436

```
419 Цикл — for (int32 Index = 0; Index < InStr.GetCharArray().Num() - 1; Index++)
421   Объявляет — TCHAR CurrentChar = InStr.GetCharArray()[Index];
422   Объявляет — TCHAR NextChar = InStr.GetCharArray()[Index + 1];
423   Если (CurrentChar == '.' && NextChar == '.')
425     Объявляет — const int32 NumToRemove = 1;
426     Вызывает InStr.RemoveAt(Index, NumToRemove, EAllowShrinking::No)
427     Операция — Index--
432 Если (InStr.GetCharArray()[InStr.GetCharArray().Num() - 1] == '.')
434   Вызывает InStr.RemoveAt(InStr.GetCharArray().Num() - 1)
```

<a id="sym-1089357"></a>

## IKeyArea::CreateCurveEditorModel

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 439 · function

```
TUniquePtr<FCurveModel> IKeyArea::CreateCurveEditorModel(TSharedRef<ISequencer> InSequencer) const
```

AST · строки 439–533

```
441 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
442 Объявляет — UMovieSceneSection* OwningSection = GetOwningSection();
443 Если (EditorInterface && OwningSection && ChannelHandle.Get() != nullptr)
445   Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
447   Объявляет — UE::Sequencer::FCreateCurveEditorModelParams Params = { OwningSection, MetaData->WeakOwningObject.Get(), InSequencer };
453   Объявляет — TUniquePtr<FCurveModel> CurveModel = EditorInterface->CreateCurveEditorModel_Raw(ChannelHandle, Params);
454   Если (CurveModel.IsValid())
457     Объявляет — UMovieSceneTrack* OwningTrack = OwningSection->GetTypedOuter<UMovieSceneTrack>();
458     Объявляет — FText OwningTrackName;
459     Объявляет — FText ObjectBindingName;
461     Если (OwningTrack)
463       Записывает в OwningTrackName значение OwningTrack->GetDisplayName()
466       Записывает в ObjectBindingName значение GetOwningObjectBindingName(OwningTrack, *InSequencer)
471     Объявляет — FFormatNamedArguments FormatArgs;
474     Вызывает FormatArgs.Add(TEXT("ObjectBindingName"), ObjectBindingName)
475     Вызывает FormatArgs.Add(TEXT("OwningTrackName"), OwningTrackName)
476     Вызывает FormatArgs.Add(TEXT("GroupName"), MetaData->Group)
477     Вызывает FormatArgs.Add(TEXT("DisplayName"), DisplayText)
479     Объявляет — FText FormatText = NSLOCTEXT("SequencerIKeyArea", "CurveLongDisplayNameFormat", "{ObjectBindingName}.{OwningTrackName}.{GroupName}.{DisplayName}");
480     Объявляет — FString FormattedText = FText::Format(FormatText, FormatArgs).ToString();
482     Вызывает UE::MovieScene::CleanUpCurveEditorFormatStringInline(FormattedText)
484     Объявляет — FText LongDisplayName = FText::FromString(FormattedText);
485     Объявляет — const FText ShortDisplayName = DisplayText;
486     Объявляет — FString IntentName = MetaData->IntentName.ToString();
487     Если (IntentName.IsEmpty())
489       Записывает в IntentName значение MetaData->Group.IsEmptyOrWhitespace() ? DisplayText.ToString() : FString::Format(TEXT("{0}.{1}"), { MetaData->Group.ToString(), DisplayText.ToString() })
492     Объявляет — FText LongIntentNameFormat = MetaData->LongIntentNameFormat;
493     Если (LongIntentNameFormat.IsEmpty())
495       Записывает в LongIntentNameFormat значение NSLOCTEXT("SequencerIKeyArea", "LongIntentNameFormat", "{ObjectBindingName}.{GroupName}.{DisplayName}")
498     Вызывает FormatArgs.Add(TEXT("IntentName"), FText::FromString(IntentName))
501     Объявляет — FString LongIntentName = FText::Format(LongIntentNameFormat, FormatArgs).ToString();
502     Вызывает UE::MovieScene::CleanUpCurveEditorFormatStringInline(LongIntentName)
505     Вызывает CurveModel->SetShortDisplayName(DisplayText)
506     Вызывает CurveModel->SetLongDisplayName(LongDisplayName)
507     Вызывает CurveModel->SetIntentionName(IntentName)
508     Вызывает CurveModel->SetLongIntentionName(LongIntentName)
509     Вызывает CurveModel->SetChannelName(MetaData->Name)
510     Если (Color.IsSet())
512       Вызывает CurveModel->SetColor(Color.GetValue())
516     Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
517     Объявляет — UObject* Object = nullptr;
518     Объявляет — FString Name;
519     Вызывает CurveModel->GetCurveColorObjectAndName(&Object, Name)
520     Если (Object)
522       Объявляет — TOptional<FLinearColor> SettingColor = Settings->GetCustomColor(Object->GetClass(), Name);
523       Если (SettingColor.IsSet())
525         Вызывает CurveModel->SetColor(SettingColor.GetValue())
529   Возвращает CurveModel
532 Возвращает nullptr
```

<a id="sym-1089358"></a>

## IKeyArea::ShouldShowCurve

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 535 · function

```
bool IKeyArea::ShouldShowCurve() const
```

AST · строки 535–546

```
537 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
538 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
539 Объявляет — UMovieSceneSection* OwningSection = GetOwningSection();
540 Если (EditorInterface && Channel && OwningSection)
542   Возвращает EditorInterface->ShouldShowCurve_Raw(Channel, OwningSection)
545 Возвращает false
```

<a id="sym-1089359"></a>

## IKeyArea::GetInterpolationMode

Source/Editor/Sequencer/Private/IKeyArea.cpp, строка 548 · function

```
EMovieSceneKeyInterpolation IKeyArea::GetInterpolationMode(FFrameNumber InTime,EMovieSceneKeyInterpolation DefaultMode) const
```

AST · строки 548–558

```
550 Объявляет — ISequencerChannelInterface* EditorInterface = FindChannelEditorInterface();
551 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
552 Если (EditorInterface && Channel)
554   Возвращает EditorInterface->GetInterpolationMode_Raw(Channel, InTime, DefaultMode)
557 Возвращает DefaultMode
```

<a id="sym-1089360"></a>

## ISequencer::GetLastEvaluatedCameraCut

Source/Editor/Sequencer/Private/ISequencer.cpp, строка 16 · function

```
TWeakObjectPtr<UCameraComponent> ISequencer::GetLastEvaluatedCameraCut() const
```

AST · строки 16–22

```
18 Объявляет — const TSharedPtr<const UE::MovieScene::FSharedPlaybackState> PlaybackState = FindSharedPlaybackState();
19 Объявляет — const UE::MovieScene::FCameraCutViewTargetCacheCapability* Capability = PlaybackState ? PlaybackState->FindCapability<UE::MovieScene::FCameraCutViewTargetCacheCapability>() : nullptr;
21 Возвращает Capability ? Capability->LastViewTargetCamera.Get() : nullptr
```

<a id="sym-1089361"></a>

## ISequencer::GetViewRange

Source/Editor/Sequencer/Private/ISequencer.cpp, строка 24 · function

```
FAnimatedRange ISequencer::GetViewRange() const
```

Возвращает результат FAnimatedRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FAnimatedRange()
```

<a id="sym-1089362"></a>

## ISequencer::GetRootTickResolution

Source/Editor/Sequencer/Private/ISequencer.cpp, строка 29 · function

```
FFrameRate ISequencer::GetRootTickResolution() const
```

AST · строки 29–39

```
31 Объявляет — UMovieSceneSequence* RootSequence = GetRootMovieSceneSequence();
32 Если (RootSequence)
34   Возвращает RootSequence->GetMovieScene()->GetTickResolution()
37 Вызывает ensureMsgf(false, TEXT("No valid sequence found."))
38 Возвращает FFrameRate()
```

<a id="sym-1089363"></a>

## ISequencer::GetRootDisplayRate

Source/Editor/Sequencer/Private/ISequencer.cpp, строка 41 · function

```
FFrameRate ISequencer::GetRootDisplayRate() const
```

AST · строки 41–51

```
43 Объявляет — UMovieSceneSequence* RootSequence = GetRootMovieSceneSequence();
44 Если (RootSequence)
46   Возвращает RootSequence->GetMovieScene()->GetDisplayRate()
49 Вызывает ensureMsgf(false, TEXT("No valid sequence found."))
50 Возвращает FFrameRate()
```

<a id="sym-1089364"></a>

## ISequencer::GetFocusedTickResolution

Source/Editor/Sequencer/Private/ISequencer.cpp, строка 53 · function

```
FFrameRate ISequencer::GetFocusedTickResolution() const
```

AST · строки 53–63

```
55 Объявляет — UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
56 Если (FocusedSequence)
58   Возвращает FocusedSequence->GetMovieScene()->GetTickResolution()
61 Вызывает ensureMsgf(false, TEXT("No valid sequence found."))
62 Возвращает FFrameRate()
```

<a id="sym-1089365"></a>

## ISequencer::GetFocusedDisplayRate

Source/Editor/Sequencer/Private/ISequencer.cpp, строка 65 · function

```
FFrameRate ISequencer::GetFocusedDisplayRate() const
```

AST · строки 65–75

```
67 Объявляет — UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
68 Если (FocusedSequence)
70   Возвращает FocusedSequence->GetMovieScene()->GetDisplayRate()
73 Вызывает ensureMsgf(false, TEXT("No valid sequence found."))
74 Возвращает FFrameRate()
```

<a id="sym-1089366"></a>

## ISequencer::CreateBinding

Source/Editor/Sequencer/Private/ISequencer.cpp, строка 77 · function

```
FGuid ISequencer::CreateBinding(UObject & InObject,const FString & InName)
```

AST · строки 77–82

```
79 Объявляет — UE::Sequencer::FCreateBindingParams BindingParams;
80 Записывает в BindingParams.BindingNameOverride значение InName
81 Возвращает CreateBinding(InObject, BindingParams)
```

<a id="sym-1089367"></a>

## ISequencer::CreateBinding

Source/Editor/Sequencer/Private/ISequencer.cpp, строка 84 · function

```
FGuid ISequencer::CreateBinding(UMovieSceneSequence * InSequence,UObject * InObject)
```

AST · строки 84–93

```
86 Если (GetFocusedMovieSceneSequence() == InSequence && InObject)
88   Объявляет — UE::Sequencer::FCreateBindingParams BindingParams;
89   Записывает в BindingParams.bAllowCustomBinding значение true
90   Возвращает CreateBinding(*InObject, BindingParams)
92 Возвращает IMovieScenePlayer::CreateBinding(InSequence, InObject)
```

<a id="sym-1089368"></a>

## ISequencerDecorationEditor::AddOrUpdateKey

Source/Editor/Sequencer/Private/ISequencerDecorationEditor.cpp, строка 12 · function

```
FKeyHandle ISequencerDecorationEditor::AddOrUpdateKey(UObject & Decoration,UMovieSceneSection & Section,FMovieSceneChannelHandle ChannelHandle,FFrameNumber Time,const FGuid & ObjectBindingID,ISequencer & InSequencer)
```

AST · строки 12–47

```
20 Объявляет — FMovieSceneChannel* Channel = ChannelHandle.Get();
21 Если (!Channel)
23   Возвращает FKeyHandle()
27 Если (const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData())
29   Обновляет Time операцией -= с MetaData->GetOffsetTime(&Section)
33 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
34 Объявляет — ISequencerChannelInterface* EditorInterface = SequencerModule.FindChannelEditorInterface(ChannelHandle.GetChannelTypeName());
36 Если (EditorInterface)
38   Если (UMovieSceneSignedObject* SignedDecoration = Cast<UMovieSceneSignedObject>(&Decoration))
40     Вызывает SignedDecoration->Modify()
42   Объявляет — const void* RawExtendedData = ChannelHandle.GetExtendedEditorData();
43   Возвращает EditorInterface->AddOrUpdateKey_Raw(Channel, &Section, RawExtendedData, Time, InSequencer, ObjectBindingID, nullptr)
46 Возвращает FKeyHandle()
```

<a id="sym-1089369"></a>

## UE::Sequencer::FSequencerNumericTypeInterface::GetRelevancyScore

Source/Editor/Sequencer/Private/ISequencerNumericTypeInterface.cpp, строка 9 · function

```
int32 UE::Sequencer::FSequencerNumericTypeInterface::GetRelevancyScore(const ISequencer & Sequencer,TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 9–26

```
11 Если (Property)
13   Объявляет — const FString& MetaUIDisplayAsString = Property->GetMetaData(TEXT("UIFrameDisplayAs"));
15   Объявляет — const bool bIsDurationProperty = MetaUIDisplayAsString.Contains(TEXT("Duration"), ESearchCase::IgnoreCase);
18   Если ((Intent == ENumericIntent::Duration) == bIsDurationProperty)
20     Возвращает 100
25 Возвращает Intent == ENumericIntent::Position ? 10 : 0
```

<a id="sym-1089370"></a>

## UE::Sequencer::operator >

Source/Editor/Sequencer/Private/ISequencerObjectSchema.cpp, строка 13 · function

```
bool UE::Sequencer::operator >(const FObjectSchemaRelevancy & A,const FObjectSchemaRelevancy & B)
```

AST · строки 13–32

```
15 Если (A.Class != nullptr)
17   Если (B.Class == nullptr)
19     Возвращает true
21   Если (A.Class == B.Class)
23     Возвращает A.Priority > B.Priority
25   Возвращает A.Class->IsChildOf(B.Class)
27 Иначе
27   Если (B.Class != nullptr)
29     Возвращает false
31 Возвращает A.Priority > B.Priority
```

<a id="sym-1089371"></a>

## UE::Sequencer::IObjectSchema::ComputeRelevancy

Source/Editor/Sequencer/Private/ISequencerObjectSchema.cpp, строка 34 · function

```
TMap<const IObjectSchema *,TArray<UObject * >> UE::Sequencer::IObjectSchema::ComputeRelevancy(TArrayView<UObject * const> InObjects)
```

AST · строки 34–69

```
36 Операция — struct FRelevancyData { const IObjectSchema* MostRelevantSchema = nullptr; FObjectSchemaRelevancy Relevancy; }
42 Объявляет — TMap<const IObjectSchema*, TArray<UObject*>> Result;
44 Объявляет — ISequencerModule& SequencerModule = FModuleManager::GetModuleChecked<ISequencerModule>("Sequencer");
45 Объявляет — TArrayView<const TSharedPtr<UE::Sequencer::IObjectSchema>> Schemas = SequencerModule.GetObjectSchemas();
47 Перебор — for (UObject* Object : InObjects)
49   Объявляет — const IObjectSchema* MostRelevantSchema = nullptr;
51   Объявляет — FObjectSchemaRelevancy BestRelevancy;
52   Перебор — for (const TSharedPtr<UE::Sequencer::IObjectSchema>& Schema : Schemas)
54     Объявляет — FObjectSchemaRelevancy Relevancy = Schema->GetRelevancy(Object);
55     Если (Relevancy > BestRelevancy)
57       Записывает в MostRelevantSchema значение Schema.Get()
58       Записывает в BestRelevancy значение Relevancy
62   Если (MostRelevantSchema)
64     Вызывает Result.FindOrAdd(MostRelevantSchema).Add(Object)
68 Возвращает Result
```

<a id="sym-1089372"></a>

## UE::Sequencer::IObjectSchema::GetPrettyName

Source/Editor/Sequencer/Private/ISequencerObjectSchema.cpp, строка 71 · function

```
FText UE::Sequencer::IObjectSchema::GetPrettyName(const UObject * Object) const
```

AST · строки 71–74

```
73 Возвращает FText::FromString(Object->GetName())
```

<a id="sym-1089373"></a>

## UE::Sequencer::IObjectSchema::GetRedirectedBoundObject

Source/Editor/Sequencer/Private/ISequencerObjectSchema.cpp, строка 76 · function

```
UObject * UE::Sequencer::IObjectSchema::GetRedirectedBoundObject(UObject * Object) const
```

AST · строки 76–79

```
78 Возвращает Object
```

<a id="sym-1089374"></a>

## FGroupData::FGroupData

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 37 · function

```
FGroupData::FGroupData(FText InGroupText,FGetMovieSceneTooltipText InGetGroupTooltipTextDelegate)
```

AST · строки 37–42

```
38 Инициализирует — : GroupText(InGroupText) , GetGroupTooltipTextDelegate(InGetGroupTooltipTextDelegate) , SortOrder(-1) , bSortEmptyGroupsLast(true)
42 Пустое тело функции.
```

<a id="sym-1089375"></a>

## FGroupData::AddChannel

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 44 · function

```
void FGroupData::AddChannel(ISequencerSection::FChannelData && InChannel)
```

AST · строки 44–53

```
46 Если (InChannel.MetaData.SortOrder < SortOrder)
48   Записывает в SortOrder значение InChannel.MetaData.SortOrder
50 Записывает в bSortEmptyGroupsLast значение InChannel.MetaData.bSortEmptyGroupsLast
52 Вызывает Channels.Add(MoveTemp(InChannel))
```

<a id="sym-1089376"></a>

## ISequencerSection::GenerateSectionLayout

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 71 · function

```
void ISequencerSection::GenerateSectionLayout(ISectionLayoutBuilder & LayoutBuilder)
```

AST · строки 71–229

```
73 Объявляет — using namespace UE::Sequencer;
75 Объявляет — UMovieSceneSection* Section = GetSectionObject();
76 Если (!Section)
78   Завершает вызов без значения
82 Объявляет — TMap<FName, FGroupData> GroupToChannelsMap;
84 Объявляет — FMovieSceneChannelProxy& ChannelProxy = Section->GetChannelProxy();
85 Перебор — for (const FMovieSceneChannelEntry& Entry : Section->GetChannelProxy().GetAllEntries())
87   Объявляет — const FName ChannelTypeName = Entry.GetChannelTypeName();
90   Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry.GetChannels();
91   Объявляет — TArrayView<const FMovieSceneChannelMetaData> AllMetaData = Entry.GetMetaData();
93   Цикл — for (int32 Index = 0; Index < Channels.Num(); ++Index)
95     Объявляет — FMovieSceneChannelHandle Channel = ChannelProxy.MakeHandle(ChannelTypeName, Index);
97     Объявляет — const FMovieSceneChannelMetaData& MetaData = AllMetaData[Index];
98     Если (MetaData.bEnabled)
101       Если (UObject* OwningObject = MetaData.WeakOwningObject.Get())
103         Если (OwningObject->Implements<UMovieSceneChannelDecoration>())
105           Переходит к следующей итерации — continue;
109       Объявляет — FName GroupName = *MetaData.Group.ToString();
111       Объявляет — FGroupData* ExistingGroup = GroupToChannelsMap.Find(GroupName);
112       Если (!ExistingGroup)
114         Объявляет — FText GroupDisplayName = FText::FromString(MetaData.GetPropertyMetaData(FCommonChannelData::GroupDisplayName));
115         Если (GroupDisplayName.IsEmpty())
117           Записывает в GroupDisplayName значение FText::FromName(GroupName)
119         Записывает в ExistingGroup значение &GroupToChannelsMap.Add(GroupName, FGroupData(GroupDisplayName, MetaData.GetGroupTooltipTextDelegate))
122       Вызывает ExistingGroup->AddChannel(FChannelData{ Channel, MetaData })
127 Если (GroupToChannelsMap.Num() == 0)
129   Завершает вызов без значения
133 Объявляет — ISequencerModule* SequencerModule = &FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
135 Объявляет — auto ChannelFactory = [this, SequencerModule](FName InChannelName, const FSectionModel& InSection, const FMovieSceneChannelHandle& InChannel) { TSharedPtr<FChannelModel> ChannelModel = this->ConstructChannelModel(InChannelName, InChannel); if (!ChannelModel) { ISequencerChannelInterface* EditorInterface = SequencerModule->FindChannelEditorInterface(InChannel.GetChannelTypeName()); if (EditorInterface) { ChannelModel = EditorInterface->CreateChannelModel_Raw(InChannel, InSection, InChannelName); } } return ChannelModel; };
151 Если (GroupToChannelsMap.Num() == 1)
153   Объявляет — const TTuple<FName, FGroupData>& Pair = *GroupToChannelsMap.CreateIterator();
154   Если (Pair.Value.Channels.Num() == 1 && Pair.Value.Channels[0].MetaData.bCanCollapseToTrack)
156     Вызывает LayoutBuilder.SetTopLevelChannel(Pair.Value.Channels[0].Channel, ChannelFactory)
157     Завершает вызов без значения
162 Объявляет — TArray<FName, TInlineAllocator<6>> SortedGroupNames;
163 Перебор — for (TPair<FName, FGroupData>& Pair : GroupToChannelsMap)
165   Вызывает SortedGroupNames.Add(Pair.Key)
168   Вызывает Pair.Value.Channels.Sort([](const FChannelData& A, const FChannelData& B){ if (A.MetaData.SortOrder == B.MetaData.SortOrder) { return A.MetaData.Name.LexicalLess(B.MetaData.Name); } return A.MetaData.SortOrder < B.MetaData.SortOrder; })
178 Объявляет — auto SortPredicate = [&GroupToChannelsMap](FName A, FName B) { if (A.IsNone()) { const bool bSortEmptyGroupsLast = GroupToChannelsMap.FindChecked(A).bSortEmptyGroupsLast; if(bSortEmptyGroupsLast) { return false; } } else if (B.IsNone()) { const bool bSortEmptyGroupsLast = GroupToChannelsMap.FindChecked(B).bSortEmptyGroupsLast; if (bSortEmptyGroupsLast) { return true; } } const int32 SortOrderA = GroupToChannelsMap.FindChecked(A).SortOrder; const int32 SortOrderB = GroupToChannelsMap.FindChecked(B).SortOrder; return SortOrderA < SortOrderB; };
202 Вызывает SortedGroupNames.Sort(SortPredicate)
205 Перебор — for (FName GroupName : SortedGroupNames)
207   Объявляет — FGroupData& ChannelData = GroupToChannelsMap.FindChecked(GroupName);
209   Если (!GroupName.IsNone())
211     Объявляет — auto Factory = [this, &ChannelData](FName InCategoryName, const FText& InDisplayText) { return this->ConstructCategoryModel(InCategoryName, InDisplayText, ChannelData.Channels); };
216     Вызывает LayoutBuilder.PushCategory(GroupName, ChannelData.GroupText, ChannelData.GetGroupTooltipTextDelegate, Factory)
219   Перебор — for (const FChannelData& ChannelAndData : ChannelData.Channels)
221     Вызывает LayoutBuilder.AddChannel(ChannelAndData.Channel, ChannelFactory)
224   Если (!GroupName.IsNone())
226     Вызывает LayoutBuilder.PopCategory()
```

<a id="sym-1089377"></a>

## ISequencerSection::GenerateSectionLayout::__anonfe512f990102

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 136 · function

```
ISequencerSection::GenerateSectionLayout::__anonfe512f990102(FName InChannelName, const FSectionModel& InSection, const FMovieSceneChannelHandle& InChannel)
```

Лямбда AST · строки 136–148

```
135 Захват лямбды — [this, SequencerModule]
137 Объявляет — TSharedPtr<FChannelModel> ChannelModel = this->ConstructChannelModel(InChannelName, InChannel);
138 Если (!ChannelModel)
140   Объявляет — ISequencerChannelInterface* EditorInterface = SequencerModule->FindChannelEditorInterface(InChannel.GetChannelTypeName());
141   Если (EditorInterface)
143     Записывает в ChannelModel значение EditorInterface->CreateChannelModel_Raw(InChannel, InSection, InChannelName)
147 Возвращает ChannelModel
```

<a id="sym-1089378"></a>

## ISequencerSection::GenerateSectionLayout::__anonfe512f990202

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 168 · function

```
ISequencerSection::GenerateSectionLayout::__anonfe512f990202(const FChannelData& A, const FChannelData& B)
```

Лямбда AST · строки 168–174

```
168 Захват лямбды — []
169 Если (A.MetaData.SortOrder == B.MetaData.SortOrder)
171   Возвращает A.MetaData.Name.LexicalLess(B.MetaData.Name)
173 Возвращает A.MetaData.SortOrder < B.MetaData.SortOrder
```

<a id="sym-1089379"></a>

## ISequencerSection::GenerateSectionLayout::__anonfe512f990302

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 179 · function

```
ISequencerSection::GenerateSectionLayout::__anonfe512f990302(FName A, FName B)
```

Лямбда AST · строки 179–201

```
178 Захват лямбды — [&GroupToChannelsMap]
180 Если (A.IsNone())
182   Объявляет — const bool bSortEmptyGroupsLast = GroupToChannelsMap.FindChecked(A).bSortEmptyGroupsLast;
183   Если (bSortEmptyGroupsLast)
185     Возвращает false
188 Иначе
188   Если (B.IsNone())
190     Объявляет — const bool bSortEmptyGroupsLast = GroupToChannelsMap.FindChecked(B).bSortEmptyGroupsLast;
191     Если (bSortEmptyGroupsLast)
193       Возвращает true
198 Объявляет — const int32 SortOrderA = GroupToChannelsMap.FindChecked(A).SortOrder;
199 Объявляет — const int32 SortOrderB = GroupToChannelsMap.FindChecked(B).SortOrder;
200 Возвращает SortOrderA < SortOrderB
```

<a id="sym-1089380"></a>

## ISequencerSection::GenerateSectionLayout::__anonfe512f990402

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 212 · function

```
ISequencerSection::GenerateSectionLayout::__anonfe512f990402(FName InCategoryName, const FText& InDisplayText)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [this, &ChannelData]
213 Возвращает this->ConstructCategoryModel(InCategoryName, InDisplayText, ChannelData.Channels)
```

<a id="sym-1089381"></a>

## ISequencerSection::CreateViewWidgets

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 231 · function

```
void ISequencerSection::CreateViewWidgets(const UE::Sequencer::FCreateSectionViewWidgetParams & Params)
```

AST · строки 231–241

```
233 Объявляет — TSharedRef<SWidget> LegacyGeneratedWidget = GenerateSectionWidget();
234 Если (LegacyGeneratedWidget != SNullWidget::NullWidget)
236   Операция — Params.Overlay->AddSlot(UE::Sequencer::FCreateSectionViewWidgetParams::DefaultWidgetOrder) [ LegacyGeneratedWidget ]
```

<a id="sym-1089382"></a>

## ISequencerSection::GetSectionHeight

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 243 · function

```
float ISequencerSection::GetSectionHeight() const
```

AST · строки 243–246

```
245 Возвращает SequencerSectionConstants::DefaultSectionHeight
```

<a id="sym-1089383"></a>

## ISequencerSection::GetSectionHeight

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 249 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS float ISequencerSection::GetSectionHeight(const UE::Sequencer::FViewDensityInfo & ViewDensity) const
```

AST · строки 249–259

```
252 Объявляет — float Height = GetSectionHeight();
253 Если (Height != SequencerSectionConstants::DefaultSectionHeight)
256   Возвращает Height
258 Возвращает ViewDensity.UniformHeight.Get(Height)
```

<a id="sym-1089384"></a>

## ISequencerSection::ResizeSection

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 262 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void ISequencerSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeFrameNumber)
```

AST · строки 262–279

```
264 Объявляет — UMovieSceneSection* SectionObject = GetSectionObject();
265 Если (ResizeMode == ESequencerSectionResizeMode::SSRM_LeadingEdge)
267   Объявляет — FFrameNumber MaxFrame = SectionObject->HasEndFrame() ? SectionObject->GetExclusiveEndFrame()-1 : TNumericLimits<int32>::Max();
268   Записывает в ResizeFrameNumber значение FMath::Min( ResizeFrameNumber, MaxFrame )
270   Вызывает SectionObject->SetRange(TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Inclusive(ResizeFrameNumber), SectionObject->GetRange().GetUpperBound()))
272 Иначе
274   Объявляет — FFrameNumber MinFrame = SectionObject->HasStartFrame() ? SectionObject->GetInclusiveStartFrame() : TNumericLimits<int32>::Lowest();
275   Записывает в ResizeFrameNumber значение FMath::Max( ResizeFrameNumber, MinFrame )
277   Вызывает SectionObject->SetRange(TRange<FFrameNumber>(SectionObject->GetRange().GetLowerBound(), TRangeBound<FFrameNumber>::Exclusive(ResizeFrameNumber)))
```

<a id="sym-1089385"></a>

## FSequencerSection::OnPaintSection

Source/Editor/Sequencer/Private/ISequencerSection.cpp, строка 281 · function

```
int32 FSequencerSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

Возвращает результат Painter.PaintSectionBackground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает Painter.PaintSectionBackground()
```

<a id="sym-1089386"></a>

## FCanKeyPropertyParams::FCanKeyPropertyParams

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 14 · function

```
FCanKeyPropertyParams::FCanKeyPropertyParams(const UClass * InObjectClass,const FPropertyPath & InPropertyPath)
```

AST · строки 14–18

```
15 Инициализирует — : ObjectClass(InObjectClass) , PropertyPath(InPropertyPath)
17 Пустое тело функции.
```

<a id="sym-1089387"></a>

## FCanKeyPropertyParams::FCanKeyPropertyParams

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 20 · function

```
FCanKeyPropertyParams::FCanKeyPropertyParams(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle)
```

AST · строки 20–24

```
21 Инициализирует — : ObjectClass(InObjectClass) , PropertyPath(SequencerHelpers::PropertyHandleToPropertyPath(InPropertyHandle))
23 Пустое тело функции.
```

<a id="sym-1089388"></a>

## FCanKeyPropertyParams::FindPropertyOwner

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 26 · function

```
const UStruct * FCanKeyPropertyParams::FindPropertyOwner(const FProperty * ForProperty) const
```

AST · строки 26–48

```
28 Вызывает check(ForProperty)
30 Объявляет — bool bFoundProperty = false;
31 Цикл — for (int32 Index = PropertyPath.GetNumProperties() - 1; Index >= 0; --Index)
33   Объявляет — const FProperty* Property = PropertyPath.GetPropertyInfo(Index).Property.Get();
34   Если (!bFoundProperty)
36     Записывает в bFoundProperty значение Property == ForProperty
37     Если (bFoundProperty)
39       Возвращает Property->GetOwnerStruct()
42   Иначе
42     Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
44       Возвращает StructProperty->Struct
47 Возвращает ObjectClass
```

<a id="sym-1089389"></a>

## FCanKeyPropertyParams::FindPropertyContainer

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 50 · function

```
const UStruct * FCanKeyPropertyParams::FindPropertyContainer(const FProperty * ForProperty) const
```

AST · строки 50–72

```
52 Вызывает check(ForProperty)
54 Объявляет — bool bFoundProperty = false;
55 Цикл — for (int32 Index = PropertyPath.GetNumProperties() - 1; Index >= 0; --Index)
57   Объявляет — const FProperty* Property = PropertyPath.GetPropertyInfo(Index).Property.Get();
58   Если (!bFoundProperty)
60     Записывает в bFoundProperty значение Property == ForProperty
61     Если (bFoundProperty)
63       Возвращает ObjectClass
66   Иначе
66     Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
68       Возвращает StructProperty->Struct
71 Возвращает ObjectClass
```

<a id="sym-1089390"></a>

## FKeyPropertyParams::FKeyPropertyParams

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 74 · function

```
FKeyPropertyParams::FKeyPropertyParams(TArray<UObject * > InObjectsToKey,const FPropertyPath & InPropertyPath,ESequencerKeyMode InKeyMode)
```

AST · строки 74–80

```
75 Инициализирует — : ObjectsToKey(InObjectsToKey) , PropertyPath(InPropertyPath) , KeyMode(InKeyMode)
79 Пустое тело функции.
```

<a id="sym-1089391"></a>

## FKeyPropertyParams::FKeyPropertyParams

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 82 · function

```
FKeyPropertyParams::FKeyPropertyParams(TArray<UObject * > InObjectsToKey,const IPropertyHandle & InPropertyHandle,ESequencerKeyMode InKeyMode)
```

AST · строки 82–87

```
83 Инициализирует — : ObjectsToKey(InObjectsToKey) , PropertyPath(InObjectsToKey.Num() > 0 ? SequencerHelpers::PropertyHandleToPropertyPath(InPropertyHandle) : FPropertyPath()) , KeyMode(InKeyMode)
86 Пустое тело функции.
```

<a id="sym-1089392"></a>

## FPropertyChangedParams::FPropertyChangedParams

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 89 · function

```
FPropertyChangedParams::FPropertyChangedParams(TArray<UObject * > InObjectsThatChanged,const FPropertyPath & InPropertyPath,const FPropertyPath & InStructPathToKey,ESequencerKeyMode InKeyMode)
```

AST · строки 89–95

```
90 Инициализирует — : ObjectsThatChanged(InObjectsThatChanged) , PropertyPath(InPropertyPath) , StructPathToKey(InStructPathToKey) , KeyMode(InKeyMode)
94 Пустое тело функции.
```

<a id="sym-1089393"></a>

## FPropertyChangedParams::GetPropertyAndValue

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 97 · function

```
TPair<const FProperty *,UE::MovieScene::FSourcePropertyValue> FPropertyChangedParams::GetPropertyAndValue() const
```

AST · строки 97–170

```
99 Объявляет — using namespace UE::MovieScene;
101 Вызывает check(ObjectsThatChanged[0])
103 Объявляет — void* ContainerPtr = ObjectsThatChanged[0];
104 Объявляет — const FProperty* Property = nullptr;
105 Цикл — for (int32 i = 0; i < PropertyPath.GetNumProperties(); i++)
107   Объявляет — const FPropertyInfo& PropertyInfo = PropertyPath.GetPropertyInfo(i);
108   Записывает в Property значение PropertyInfo.Property.Get()
109   Если (!Property)
111     Возвращает TPair<const FProperty*, FSourcePropertyValue>()
114   Если (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property))
118     Объявляет — int32 ArrayIndex = FMath::Max(0, PropertyInfo.ArrayIndex);
119     Если (PropertyInfo.ArrayIndex == INDEX_NONE && i < PropertyPath.GetNumProperties()-1)
121       Объявляет — const FPropertyInfo& InnerPropertyInfo = PropertyPath.GetPropertyInfo(i+1);
122       Объявляет — const FProperty* InnerProperty = InnerPropertyInfo.Property.Get();
123       Если (InnerProperty && InnerProperty->GetOwner<FProperty>() == ArrayProp)
125         Записывает в ArrayIndex значение InnerPropertyInfo.ArrayIndex
126         Операция — ++i
130     Объявляет — FScriptArrayHelper ParentArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(ContainerPtr));
131     Если (!ParentArrayHelper.IsValidIndex(ArrayIndex))
133       Возвращает TPair<const FProperty*, FSourcePropertyValue>(nullptr, FSourcePropertyValue())
135     Записывает в ContainerPtr значение ParentArrayHelper.GetRawPtr(ArrayIndex)
137   Иначе
137     Если (const FStructProperty* StructProp = CastField<FStructProperty>(Property))
139       Если (StructProp->Struct == FInstancedStruct::StaticStruct())
141         Объявляет — FInstancedStruct* InstancedStruct = Property->ContainerPtrToValuePtr<FInstancedStruct>(ContainerPtr);
142         Записывает в ContainerPtr значение InstancedStruct->GetMutableMemory()
144       Иначе
146         Записывает в ContainerPtr значение Property->ContainerPtrToValuePtr<void>(ContainerPtr)
149     Иначе
151       Записывает в ContainerPtr значение Property->ContainerPtrToValuePtr<void>(ContainerPtr)
158 Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property))
160   Возвращает MakeTuple(BoolProperty, FSourcePropertyValue::FromValue(BoolProperty->GetPropertyValue(ContainerPtr)))
163 Иначе
163   Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
165     Возвращает MakeTuple(ObjectProperty, FSourcePropertyValue::FromValue(ObjectProperty->GetObjectPropertyValue(ContainerPtr)))
168 Вызывает check(Property)
169 Возвращает MakeTuple(Property, FSourcePropertyValue::FromAddress(ContainerPtr, *Property))
```

<a id="sym-1089394"></a>

## FPropertyChangedParams::GetPropertyValue

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 172 · function

```
UE::MovieScene::FSourcePropertyValue FPropertyChangedParams::GetPropertyValue() const
```

AST · строки 172–175

```
174 Возвращает GetPropertyAndValue().Value
```

<a id="sym-1089395"></a>

## FPropertyChangedParams::GetPropertyPathString

Source/Editor/Sequencer/Private/KeyPropertyParams.cpp, строка 177 · function

```
FString FPropertyChangedParams::GetPropertyPathString() const
```

AST · строки 177–180

```
179 Возвращает PropertyPath.ToString(TEXT("."))
```

<a id="sym-1089396"></a>

## FDetailKeyframeHandlerWrapper::Add

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 76 · function

```
void FDetailKeyframeHandlerWrapper::Add(TWeakPtr<ISequencer> InSequencer)
```

Передаёт управление Sequencers.Add с аргументами InSequencer. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Sequencers.Add(InSequencer)
```

<a id="sym-1089397"></a>

## FDetailKeyframeHandlerWrapper::Remove

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 81 · function

```
void FDetailKeyframeHandlerWrapper::Remove(TWeakPtr<ISequencer> InSequencer)
```

Передаёт управление Sequencers.Remove с аргументами InSequencer. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Sequencers.Remove(InSequencer)
```

<a id="sym-1089398"></a>

## FDetailKeyframeHandlerWrapper::IsPropertyKeyable

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 86 · function

```
bool FDetailKeyframeHandlerWrapper::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 86–99

```
88 Объявляет — FCanKeyPropertyParams CanKeyPropertyParams(InObjectClass, InPropertyHandle);
90 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : Sequencers)
92   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
93   Если (Sequencer.IsValid() && Sequencer->CanKeyProperty(CanKeyPropertyParams) && !Sequencer->IsReadOnly())
95     Возвращает true
98 Возвращает false
```

<a id="sym-1089399"></a>

## FDetailKeyframeHandlerWrapper::IsPropertyKeyingEnabled

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 101 · function

```
bool FDetailKeyframeHandlerWrapper::IsPropertyKeyingEnabled() const
```

AST · строки 101–112

```
103 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : Sequencers)
105   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
106   Если (Sequencer.IsValid() && Sequencer->GetFocusedMovieSceneSequence() && Sequencer->GetAllowEditsMode() != EAllowEditsMode::AllowLevelEditsOnly)
108     Возвращает true
111 Возвращает false
```

<a id="sym-1089400"></a>

## FDetailKeyframeHandlerWrapper::IsPropertyAnimated

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 114 · function

```
bool FDetailKeyframeHandlerWrapper::IsPropertyAnimated(const IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

AST · строки 114–139

```
117 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : Sequencers)
119   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
120   Если (Sequencer.IsValid() && Sequencer->GetFocusedMovieSceneSequence())
122     Объявляет — constexpr bool bCreateHandleIfMissing = false;
123     Объявляет — FGuid ObjectHandle = Sequencer->GetHandleToObject(ParentObject, bCreateHandleIfMissing);
124     Если (ObjectHandle.IsValid())
126       Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
127       Объявляет — FProperty* Property = PropertyHandle.GetProperty();
128       Объявляет — TSharedRef<FPropertyPath> PropertyPath = FPropertyPath::CreateEmpty();
129       Вызывает PropertyPath->AddProperty(FPropertyInfo(Property))
130       Объявляет — FName PropertyName(*PropertyPath->ToString(TEXT(".")));
131       Объявляет — TSubclassOf<UMovieSceneTrack> TrackClass;
132       Возвращает MovieScene->FindTrack(TrackClass, ObjectHandle, PropertyName) != nullptr
135     Возвращает false
138 Возвращает false
```

<a id="sym-1089401"></a>

## FDetailKeyframeHandlerWrapper::OnKeyPropertyClicked

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 140 · function

```
void FDetailKeyframeHandlerWrapper::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

AST · строки 140–160

```
142 Объявляет — TArray<UObject*> Objects;
143 Вызывает KeyedPropertyHandle.GetOuterObjects( Objects )
145 Объявляет — TArray<UObject*> EachObject;
146 Вызывает EachObject.SetNum(1)
147 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : Sequencers)
149   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
150   Если (Sequencer.IsValid())
152     Перебор — for (UObject* Object : Objects)
154       Записывает в EachObject[0] значение Object
155       Объявляет — FKeyPropertyParams KeyPropertyParams(EachObject, KeyedPropertyHandle, ESequencerKeyMode::ManualKeyForced);
156       Вызывает Sequencer->KeyProperty(KeyPropertyParams)
```

<a id="sym-1089402"></a>

## FDetailKeyframeHandlerWrapper::GetPropertyKeyedStatus

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 162 · function

```
EPropertyKeyedStatus FDetailKeyframeHandlerWrapper::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 162–174

```
164 Объявляет — EPropertyKeyedStatus KeyedStatus = EPropertyKeyedStatus::NotKeyed;
165 Перебор — for (const TWeakPtr<ISequencer>& WeakSequencer : Sequencers)
167   Если (TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
169     Объявляет — EPropertyKeyedStatus NewKeyedStatus = Sequencer->GetPropertyKeyedStatus(PropertyHandle);
170     Записывает в KeyedStatus значение FMath::Max(KeyedStatus, NewKeyedStatus)
173 Возвращает KeyedStatus
```

<a id="sym-1089403"></a>

## FLevelEditorSequencerUpdateGizmoTickFunction::ExecuteTick

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 180 · function

```
void FLevelEditorSequencerUpdateGizmoTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 180–187

```
182 Если (bSequencerEvaluated)
184   Вызывает GUnrealEd->UpdatePivotLocationForSelection()
185   Записывает в bSequencerEvaluated значение false
```

<a id="sym-1089404"></a>

## FLevelEditorSequencerUpdateGizmoTickFunction::DiagnosticMessage

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 189 · function

```
FString FLevelEditorSequencerUpdateGizmoTickFunction::DiagnosticMessage()
```

Возвращает результат TEXT с аргументами "[SequencerUpdateGizmoPosition]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает TEXT("[SequencerUpdateGizmoPosition]")
```

<a id="sym-1089405"></a>

## FLevelEditorSequencerUpdateGizmoTickFunction::DiagnosticContext

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 194 · function

```
FName FLevelEditorSequencerUpdateGizmoTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 194–197

```
196 Возвращает FName(TEXT("SequencerUpdateGizmoPosition"))
```

<a id="sym-1089406"></a>

## FLevelEditorSequencerIntegration::FLevelEditorSequencerIntegration

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 201 · function

```
FLevelEditorSequencerIntegration::FLevelEditorSequencerIntegration()
```

AST · строки 201–205

```
202 Инициализирует — : bDeferUpdates(false)
204 Записывает в KeyFrameHandler значение MakeShared<FDetailKeyframeHandlerWrapper>()
```

<a id="sym-1089407"></a>

## FLevelEditorSequencerIntegration::~FLevelEditorSequencerIntegration

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 207 · prototype

```
FLevelEditorSequencerIntegration::~FLevelEditorSequencerIntegration()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1089408"></a>

## FLevelEditorSequencerIntegration::Get

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 209 · function

```
FLevelEditorSequencerIntegration & FLevelEditorSequencerIntegration::Get()
```

Границы Ctags · строки 209–213

```
211 Объявляет — static FLevelEditorSequencerIntegration Singleton;
212 Возвращает Singleton
```

<a id="sym-1089409"></a>

## FLevelEditorSequencerIntegration::IterateAllSequencers

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 215 · function

```
void FLevelEditorSequencerIntegration::IterateAllSequencers(TFunctionRef<void (FSequencer &,const FLevelEditorSequencerIntegrationOptions & Options)> It) const
```

AST · строки 215–225

```
217 Перебор — for (const FSequencerAndOptions& SequencerAndOptions : BoundSequencers)
219   Объявляет — TSharedPtr<FSequencer> Pinned = SequencerAndOptions.Sequencer.Pin();
220   Если (Pinned.IsValid())
222     Вызывает It(*Pinned, SequencerAndOptions.Options)
```

<a id="sym-1089410"></a>

## FLevelEditorSequencerIntegration::Initialize

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 227 · function

```
void FLevelEditorSequencerIntegration::Initialize(const FLevelEditorSequencerIntegrationOptions & Options)
```

AST · строки 227–329

```
229 Вызывает AcquiredResources.Release()
233 Объявляет — FDelegateHandle Handle = FEditorDelegates::PreSaveWorldWithContext.AddRaw(this, &FLevelEditorSequencerIntegration::OnPreSaveWorld);
234 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::PreSaveWorldWithContext.Remove(Handle); })
237 Объявляет — FDelegateHandle Handle = FEditorDelegates::PostSaveWorldWithContext.AddRaw(this, &FLevelEditorSequencerIntegration::OnPostSaveWorld);
238 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::PostSaveWorldWithContext.Remove(Handle); })
241 Объявляет — FDelegateHandle Handle = FEditorDelegates::PreSaveExternalActors.AddRaw(this, &FLevelEditorSequencerIntegration::OnPreSaveExternalActors);
242 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::PreSaveExternalActors.Remove(Handle); })
245 Объявляет — FDelegateHandle Handle = FEditorDelegates::PostSaveExternalActors.AddRaw(this, &FLevelEditorSequencerIntegration::OnPostSaveExternalActors);
246 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::PostSaveExternalActors.Remove(Handle); })
249 Объявляет — FDelegateHandle Handle = FEditorDelegates::OnPreAssetValidation.AddRaw(this, &FLevelEditorSequencerIntegration::OnPreAssetValidation);
250 Вызывает AcquiredResources.Add([=] { FEditorDelegates::OnPreAssetValidation.Remove(Handle); })
253 Объявляет — FDelegateHandle Handle = FEditorDelegates::OnPostAssetValidation.AddRaw(this, &FLevelEditorSequencerIntegration::OnPostAssetValidation);
254 Вызывает AcquiredResources.Add([=] { FEditorDelegates::OnPostAssetValidation.Remove(Handle); })
257 Объявляет — FDelegateHandle Handle = FEditorDelegates::PreBeginPIE.AddRaw(this, &FLevelEditorSequencerIntegration::OnPreBeginPIE);
258 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::PreBeginPIE.Remove(Handle); })
261 Объявляет — FDelegateHandle Handle = FEditorDelegates::EndPIE.AddRaw(this, &FLevelEditorSequencerIntegration::OnEndPIE);
262 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::EndPIE.Remove(Handle); })
265 Объявляет — FDelegateHandle Handle = FGameDelegates::Get().GetEndPlayMapDelegate().AddRaw(this, &FLevelEditorSequencerIntegration::OnEndPlayMap);
266 Вызывает AcquiredResources.Add([=]{ FGameDelegates::Get().GetEndPlayMapDelegate().Remove(Handle); })
269 Объявляет — FDelegateHandle Handle = FWorldDelegates::LevelAddedToWorld.AddRaw(this, &FLevelEditorSequencerIntegration::OnLevelAdded);
270 Вызывает AcquiredResources.Add([=]{ FWorldDelegates::LevelAddedToWorld.Remove(Handle); })
273 Объявляет — FDelegateHandle Handle = FWorldDelegates::LevelRemovedFromWorld.AddRaw(this, &FLevelEditorSequencerIntegration::OnLevelRemoved);
274 Вызывает AcquiredResources.Add([=]{ FWorldDelegates::LevelRemovedFromWorld.Remove(Handle); })
277 Объявляет — FDelegateHandle Handle = FEditorDelegates::NewCurrentLevel.AddRaw(this, &FLevelEditorSequencerIntegration::OnNewCurrentLevel);
278 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::NewCurrentLevel.Remove(Handle); })
281 Объявляет — FDelegateHandle Handle = FEditorDelegates::OnMapOpened.AddRaw(this, &FLevelEditorSequencerIntegration::OnMapOpened);
282 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::OnMapOpened.Remove(Handle); })
285 Объявляет — FDelegateHandle Handle = FEditorDelegates::OnNewActorsDropped.AddRaw(this, &FLevelEditorSequencerIntegration::OnNewActorsDropped);
286 Вызывает AcquiredResources.Add([=]{ FEditorDelegates::OnNewActorsDropped.Remove(Handle); })
289 Объявляет — FDelegateHandle Handle = USelection::SelectionChangedEvent.AddRaw( this, &FLevelEditorSequencerIntegration::OnActorSelectionChanged );
290 Вызывает AcquiredResources.Add([=]{ USelection::SelectionChangedEvent.Remove(Handle); })
294 Объявляет — FDelegateHandle Handle = FCoreDelegates::OnActorLabelChanged.AddRaw(this, &FLevelEditorSequencerIntegration::OnActorLabelChanged);
295 Вызывает AcquiredResources.Add([=]{ FCoreDelegates::OnActorLabelChanged.Remove(Handle); })
300 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FLevelEditorSequencerIntegration::RegisterMenus))
302 Вызывает AcquiredResources.Add([this]{ // Clean up menu things UToolMenus::UnRegisterStartupCallback(this); UToolMenus::UnregisterOwner(this); })
308 Вызывает BindDetailHandler(Options)
311 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor");
313 Объявляет — FDelegateHandle TabContentChanged = LevelEditorModule.OnTabContentChanged().AddRaw(this, &FLevelEditorSequencerIntegration::OnTabContentChanged);
314 Объявляет — FDelegateHandle MapChanged = LevelEditorModule.OnMapChanged().AddRaw(this, &FLevelEditorSequencerIntegration::OnMapChanged);
315 Вызывает AcquiredResources.Add( [=]{ FLevelEditorModule* LevelEditorModulePtr = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor"); if (LevelEditorModulePtr) { LevelEditorModulePtr->OnTabContentChanged().Remove(TabContentChanged); LevelEditorModulePtr->OnMapChanged().Remove(MapChanged); } } )
327 Объявляет — bool bForceRefresh = Options.bForceRefreshDetails;
328 Вызывает UpdateDetails(bForceRefresh)
```

<a id="sym-1089411"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0102

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 234 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0102
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [=]
234 Вызывает FEditorDelegates::PreSaveWorldWithContext.Remove(Handle)
```

<a id="sym-1089412"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0202

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 238 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0202
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [=]
238 Вызывает FEditorDelegates::PostSaveWorldWithContext.Remove(Handle)
```

<a id="sym-1089413"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0302

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 242 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0302
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [=]
242 Вызывает FEditorDelegates::PreSaveExternalActors.Remove(Handle)
```

<a id="sym-1089414"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0402

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 246 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0402
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — [=]
246 Вызывает FEditorDelegates::PostSaveExternalActors.Remove(Handle)
```

<a id="sym-1089415"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0502

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 250 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0502
```

Лямбда AST · строки 250–250

```
250 Захват лямбды — [=]
250 Вызывает FEditorDelegates::OnPreAssetValidation.Remove(Handle)
```

<a id="sym-1089416"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0602

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 254 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0602
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — [=]
254 Вызывает FEditorDelegates::OnPostAssetValidation.Remove(Handle)
```

<a id="sym-1089417"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0702

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 258 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0702
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [=]
258 Вызывает FEditorDelegates::PreBeginPIE.Remove(Handle)
```

<a id="sym-1089418"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0802

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 262 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0802
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [=]
262 Вызывает FEditorDelegates::EndPIE.Remove(Handle)
```

<a id="sym-1089419"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0902

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 266 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0902
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [=]
266 Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().Remove(Handle)
```

<a id="sym-1089420"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0a02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 270 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0a02
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — [=]
270 Вызывает FWorldDelegates::LevelAddedToWorld.Remove(Handle)
```

<a id="sym-1089421"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0b02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 274 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0b02
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [=]
274 Вызывает FWorldDelegates::LevelRemovedFromWorld.Remove(Handle)
```

<a id="sym-1089422"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0c02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 278 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0c02
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [=]
278 Вызывает FEditorDelegates::NewCurrentLevel.Remove(Handle)
```

<a id="sym-1089423"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0d02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 282 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0d02
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [=]
282 Вызывает FEditorDelegates::OnMapOpened.Remove(Handle)
```

<a id="sym-1089424"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0e02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 286 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0e02
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [=]
286 Вызывает FEditorDelegates::OnNewActorsDropped.Remove(Handle)
```

<a id="sym-1089425"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0f02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 290 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe0f02
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [=]
290 Вызывает USelection::SelectionChangedEvent.Remove(Handle)
```

<a id="sym-1089426"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe1002

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 295 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe1002
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — [=]
295 Вызывает FCoreDelegates::OnActorLabelChanged.Remove(Handle)
```

<a id="sym-1089427"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe1102

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 302 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe1102
```

Лямбда AST · строки 302–305

```
302 Захват лямбды — [this]
303 Вызывает UToolMenus::UnRegisterStartupCallback(this)
304 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-1089428"></a>

## FLevelEditorSequencerIntegration::Initialize::__anondf523bfe1202

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 316 · function

```
FLevelEditorSequencerIntegration::Initialize::__anondf523bfe1202
```

Лямбда AST · строки 316–323

```
316 Захват лямбды — [=]
317 Объявляет — FLevelEditorModule* LevelEditorModulePtr = FModuleManager::Get().GetModulePtr<FLevelEditorModule>("LevelEditor");
318 Если (LevelEditorModulePtr)
320   Вызывает LevelEditorModulePtr->OnTabContentChanged().Remove(TabContentChanged)
321   Вызывает LevelEditorModulePtr->OnMapChanged().Remove(MapChanged)
```

<a id="sym-1089429"></a>

## RenameBindingRecursive

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 331 · function

```
void RenameBindingRecursive(FSequencer * Sequencer,UMovieScene * MovieScene,FMovieSceneSequenceIDRef SequenceID,const FMovieSceneSequenceHierarchy * Hierarchy,AActor * ChangedActor)
```

AST · строки 331–388

```
333 Вызывает check(MovieScene)
336 Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
338   Объявляет — FGuid ThisGuid = MovieScene->GetSpawnable(Index).GetGuid();
340   Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(ThisGuid, SequenceID))
342     Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
343     Если (Actor && Actor == ChangedActor)
345       Вызывает MovieScene->Modify()
346       Вызывает MovieScene->GetSpawnable(Index).SetName(ChangedActor->GetActorLabel())
350 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
352   Объявляет — FGuid ThisGuid = MovieScene->GetPossessable(Index).GetGuid();
355   Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer->FindBoundObjects(ThisGuid, SequenceID);
356   Если (BoundObjects.Num() == 1)
358     Объявляет — AActor* Actor = Cast<AActor>(BoundObjects[0].Get());
359     Если (Actor && Actor == ChangedActor)
361       Вызывает MovieScene->Modify()
362       Вызывает MovieScene->GetPossessable(Index).SetName(ChangedActor->GetActorLabel())
367 Если (Hierarchy)
370   Если (const FMovieSceneSequenceHierarchyNode* Node = Hierarchy->FindNode(SequenceID))
372     Перебор — for (FMovieSceneSequenceIDRef ChildID : Node->Children)
374       Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(ChildID);
375       Если (SubData)
377         Объявляет — UMovieSceneSequence* SubSequence = SubData->GetSequence();
378         Объявляет — UMovieScene* SubMovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
380         Если (SubMovieScene)
382           Вызывает RenameBindingRecursive(Sequencer, SubMovieScene, ChildID, Hierarchy, ChangedActor)
```

<a id="sym-1089430"></a>

## FLevelEditorSequencerIntegration::OnActorLabelChanged

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 390 · function

```
void FLevelEditorSequencerIntegration::OnActorLabelChanged(AActor * ChangedActor)
```

AST · строки 390–426

```
393 Если (ChangedActor == nullptr || ChangedActor->bIsEditorPreviewActor)
395   Завершает вызов без значения
398 Объявляет — const bool bPIEWorld = ChangedActor->GetWorld() != nullptr && ChangedActor->GetWorld()->IsPlayInEditor();
399 Если (bPIEWorld)
401   Завершает вызов без значения
404 Перебор — for (const FSequencerAndOptions& SequencerAndOptions : BoundSequencers)
406   Если (!SequencerAndOptions.Options.bSyncBindingsToActorLabels)
408     Переходит к следующей итерации — continue;
411   Объявляет — TSharedPtr<FSequencer> Pinned = SequencerAndOptions.Sequencer.Pin();
412   Если (Pinned.IsValid())
414     Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Pinned->GetEvaluationTemplate();
415     Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootInstance.GetCompiledDataManager()->FindHierarchy(RootInstance.GetCompiledDataID());
417     Объявляет — UMovieSceneSequence* RootSequence = Pinned->GetRootMovieSceneSequence();
418     Объявляет — UMovieScene* MovieScene = RootSequence ? RootSequence->GetMovieScene() : nullptr;
420     Если (MovieScene)
422       Вызывает RenameBindingRecursive(Pinned.Get(), MovieScene, MovieSceneSequenceID::Root, Hierarchy, ChangedActor)
```

<a id="sym-1089431"></a>

## FLevelEditorSequencerIntegration::OnPreSaveWorld

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 428 · function

```
void FLevelEditorSequencerIntegration::OnPreSaveWorld(class UWorld * World,FObjectPreSaveContext ObjectSaveContext)
```

Передаёт управление RestoreToSavedState с аргументами World. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает RestoreToSavedState(World)
```

<a id="sym-1089432"></a>

## FLevelEditorSequencerIntegration::OnPostSaveWorld

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 433 · function

```
void FLevelEditorSequencerIntegration::OnPostSaveWorld(class UWorld * World,FObjectPostSaveContext ObjectSaveContext)
```

Передаёт управление ResetToAnimatedState с аргументами World. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает ResetToAnimatedState(World)
```

<a id="sym-1089433"></a>

## FLevelEditorSequencerIntegration::OnPreSaveExternalActors

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 438 · function

```
void FLevelEditorSequencerIntegration::OnPreSaveExternalActors(UWorld * World)
```

Передаёт управление RestoreToSavedState с аргументами World. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает RestoreToSavedState(World)
```

<a id="sym-1089434"></a>

## FLevelEditorSequencerIntegration::OnPostSaveExternalActors

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 443 · function

```
void FLevelEditorSequencerIntegration::OnPostSaveExternalActors(UWorld * World)
```

Передаёт управление ResetToAnimatedState с аргументами World. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает ResetToAnimatedState(World)
```

<a id="sym-1089435"></a>

## FLevelEditorSequencerIntegration::OnPreAssetValidation

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 448 · function

```
void FLevelEditorSequencerIntegration::OnPreAssetValidation()
```

AST · строки 448–456

```
451 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
452 Если (UnrealEditorSubsystem && UnrealEditorSubsystem->GetEditorWorld())
454   Вызывает RestoreToSavedState(UnrealEditorSubsystem->GetEditorWorld())
```

<a id="sym-1089436"></a>

## FLevelEditorSequencerIntegration::OnPostAssetValidation

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 458 · function

```
void FLevelEditorSequencerIntegration::OnPostAssetValidation()
```

AST · строки 458–465

```
460 Объявляет — UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>();
461 Если (UnrealEditorSubsystem && UnrealEditorSubsystem->GetEditorWorld())
463   Вызывает ResetToAnimatedState(UnrealEditorSubsystem->GetEditorWorld())
```

<a id="sym-1089437"></a>

## FLevelEditorSequencerIntegration::OnNewCurrentLevel

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 467 · function

```
void FLevelEditorSequencerIntegration::OnNewCurrentLevel()
```

AST · строки 467–474

```
469 Объявляет — auto IsSequenceEditor = [](const FSequencerAndOptions& In) { return In.Sequencer.IsValid() && In.Options.bActivateSequencerEdMode; };
470 Если (BoundSequencers.FindByPredicate(IsSequenceEditor))
472   Вызывает ActivateSequencerEditorMode()
```

<a id="sym-1089438"></a>

## FLevelEditorSequencerIntegration::OnNewCurrentLevel::__anondf523bfe1302

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 469 · function

```
FLevelEditorSequencerIntegration::OnNewCurrentLevel::__anondf523bfe1302(const FSequencerAndOptions& In)
```

Лямбда AST · строки 469–469

```
469 Захват лямбды — []
469 Возвращает In.Sequencer.IsValid() && In.Options.bActivateSequencerEdMode
```

<a id="sym-1089439"></a>

## FLevelEditorSequencerIntegration::OnMapOpened

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 476 · function

```
void FLevelEditorSequencerIntegration::OnMapOpened(const FString & Filename,bool bLoadAsTemplate)
```

AST · строки 476–483

```
478 Объявляет — auto IsSequenceEditor = [](const FSequencerAndOptions& In) { return In.Sequencer.IsValid() && In.Options.bActivateSequencerEdMode; };
479 Если (BoundSequencers.FindByPredicate(IsSequenceEditor))
481   Вызывает ActivateSequencerEditorMode()
```

<a id="sym-1089440"></a>

## FLevelEditorSequencerIntegration::OnMapOpened::__anondf523bfe1402

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 478 · function

```
FLevelEditorSequencerIntegration::OnMapOpened::__anondf523bfe1402(const FSequencerAndOptions& In)
```

Лямбда AST · строки 478–478

```
478 Захват лямбды — []
478 Возвращает In.Sequencer.IsValid() && In.Options.bActivateSequencerEdMode
```

<a id="sym-1089441"></a>

## FLevelEditorSequencerIntegration::OnLevelAdded

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 485 · function

```
void FLevelEditorSequencerIntegration::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 485–496

```
487 Вызывает IterateAllSequencers( [](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresLevelEvents) { In.GetEvaluationState()->ClearObjectCaches(In); } } )
```

<a id="sym-1089442"></a>

## FLevelEditorSequencerIntegration::OnLevelAdded::__anondf523bfe1502

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 489 · function

```
FLevelEditorSequencerIntegration::OnLevelAdded::__anondf523bfe1502(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 489–494

```
488 Захват лямбды — []
490 Если (Options.bRequiresLevelEvents)
492   Вызывает In.GetEvaluationState()->ClearObjectCaches(In)
```

<a id="sym-1089443"></a>

## FLevelEditorSequencerIntegration::OnLevelRemoved

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 498 · function

```
void FLevelEditorSequencerIntegration::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 498–514

```
500 Вызывает IterateAllSequencers( [](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresLevelEvents) { In.GetEvaluationState()->ClearObjectCaches(In); if (TSharedPtr<UE::MovieScene::FSharedPlaybackState> PlaybackState = In.FindSharedPlaybackState()) { PlaybackState->InvalidateCachedData(); } } } )
```

<a id="sym-1089444"></a>

## FLevelEditorSequencerIntegration::OnLevelRemoved::__anondf523bfe1602

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 502 · function

```
FLevelEditorSequencerIntegration::OnLevelRemoved::__anondf523bfe1602(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 502–512

```
501 Захват лямбды — []
503 Если (Options.bRequiresLevelEvents)
505   Вызывает In.GetEvaluationState()->ClearObjectCaches(In)
507   Если (TSharedPtr<UE::MovieScene::FSharedPlaybackState> PlaybackState = In.FindSharedPlaybackState())
509     Вызывает PlaybackState->InvalidateCachedData()
```

<a id="sym-1089445"></a>

## FLevelEditorSequencerIntegration::OnActorSelectionChanged

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 516 · function

```
void FLevelEditorSequencerIntegration::OnActorSelectionChanged(UObject *)
```

AST · строки 516–532

```
518 Вызывает IterateAllSequencers( [](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresActorEvents) { if (In.GetSequencerSettings()->GetShowSelectedNodesOnly()) { In.RefreshTree(); } In.ExternalSelectionHasChanged(); } } )
```

<a id="sym-1089446"></a>

## FLevelEditorSequencerIntegration::OnActorSelectionChanged::__anondf523bfe1702

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 520 · function

```
FLevelEditorSequencerIntegration::OnActorSelectionChanged::__anondf523bfe1702(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 520–530

```
519 Захват лямбды — []
521 Если (Options.bRequiresActorEvents)
523   Если (In.GetSequencerSettings()->GetShowSelectedNodesOnly())
525     Вызывает In.RefreshTree()
528   Вызывает In.ExternalSelectionHasChanged()
```

<a id="sym-1089447"></a>

## FLevelEditorSequencerIntegration::OnNewActorsDropped

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 534 · function

```
void FLevelEditorSequencerIntegration::OnNewActorsDropped(const TArray<UObject * > & DroppedObjects,const TArray<AActor * > & DroppedActors)
```

AST · строки 534–545

```
536 Вызывает IterateAllSequencers( [&](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresActorEvents) { In.OnNewActorsDropped(DroppedObjects, DroppedActors); } } )
```

<a id="sym-1089448"></a>

## FLevelEditorSequencerIntegration::OnNewActorsDropped::__anondf523bfe1802

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 538 · function

```
FLevelEditorSequencerIntegration::OnNewActorsDropped::__anondf523bfe1802(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 538–543

```
537 Захват лямбды — [&]
539 Если (Options.bRequiresActorEvents)
541   Вызывает In.OnNewActorsDropped(DroppedObjects, DroppedActors)
```

<a id="sym-1089449"></a>

## UE::Sequencer::ReRenderLevelViewports

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 555 · function

```
void UE::Sequencer::ReRenderLevelViewports()
```

AST · строки 555–567

```
560 Перебор — for (FEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
562   Если (LevelVC && !LevelVC->IsRealtime())
564     Вызывает LevelVC->RequestRealTimeFrames(1)
```

<a id="sym-1089450"></a>

## UE::Sequencer::InvalidateLevelViewports

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 569 · function

```
void UE::Sequencer::InvalidateLevelViewports(bool bInvalidateHitProxies)
```

AST · строки 569–578

```
571 Перебор — for (FEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
573   Если (LevelVC)
575     Вызывает LevelVC->Invalidate(true, bInvalidateHitProxies)
```

<a id="sym-1089451"></a>

## FLevelEditorSequencerIntegration::OnSequencerEvaluated

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 581 · function

```
void FLevelEditorSequencerIntegration::OnSequencerEvaluated()
```

AST · строки 581–605

```
583 Вызывает RestoreSpawnablePilotData()
586 Объявляет — const bool bIsInPIEOrSimulate = GEditor->PlayWorld != NULL || GEditor->bIsSimulatingInEditor;
587 Если (bIsInPIEOrSimulate)
589   Завершает вызов без значения
592 Вызывает UE::Sequencer::ReRenderLevelViewports()
595 Объявляет — const bool bInvalidateHitProxies = !bDeferUpdates;
596 Вызывает UE::Sequencer::InvalidateLevelViewports(bInvalidateHitProxies)
598 Если (!bDeferUpdates)
600   Вызывает UpdateDetails()
604 Записывает в UpdateGizmoTickFunction.bSequencerEvaluated значение true
```

<a id="sym-1089452"></a>

## FLevelEditorSequencerIntegration::OnBeginDeferUpdates

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 607 · function

```
void FLevelEditorSequencerIntegration::OnBeginDeferUpdates()
```

Выполняет присваивание bDeferUpdates из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 607–610

```
609 Записывает в bDeferUpdates значение true
```

<a id="sym-1089453"></a>

## FLevelEditorSequencerIntegration::OnEndDeferUpdates

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 612 · function

```
void FLevelEditorSequencerIntegration::OnEndDeferUpdates()
```

AST · строки 612–619

```
614 Записывает в bDeferUpdates значение false
615 Вызывает UpdateDetails()
617 Объявляет — constexpr bool bInvalidateHitProxies = true;
618 Вызывает UE::Sequencer::InvalidateLevelViewports(bInvalidateHitProxies)
```

<a id="sym-1089454"></a>

## FLevelEditorSequencerIntegration::IsBindingVisible

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 621 · function

```
bool FLevelEditorSequencerIntegration::IsBindingVisible(const FMovieSceneBinding & InBinding)
```

AST · строки 621–660

```
624 Если (GEditor->GetSelectedActorCount() == 0)
626   Возвращает true
630 Перебор — for (FSequencerAndOptions& SequencerAndOptions : BoundSequencers)
632   Объявляет — TSharedPtr<FSequencer> Pinned = SequencerAndOptions.Sequencer.Pin();
633   Если (Pinned.IsValid())
635     Если (UMovieSceneSequence* RootSequence = Pinned->GetRootMovieSceneSequence())
637       Если (RootSequence->GetClass()->GetName() != TEXT("LevelSequence"))
639         Возвращает true
641       Иначе
643         Объявляет — TArrayView<TWeakObjectPtr<>> Objects = Pinned->FindObjectsInCurrentSequence(InBinding.GetObjectGuid());
644         Перебор — for (TWeakObjectPtr<> Object : Objects)
646           Если (AActor* Actor = Cast<AActor>(Object.Get()))
648             Если (GEditor->GetSelectedActors()->IsSelected(Actor))
650               Возвращает true
659 Возвращает false
```

<a id="sym-1089455"></a>

## FLevelEditorSequencerIntegration::OnMovieSceneBindingsChanged

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 662 · function

```
void FLevelEditorSequencerIntegration::OnMovieSceneBindingsChanged()
```

AST · строки 662–668

```
664 Перебор — for (FSequencerAndOptions& SequencerAndOptions : BoundSequencers)
666   Записывает в SequencerAndOptions.BindingData.Get().bActorBindingsDirty значение true
```

<a id="sym-1089456"></a>

## FLevelEditorSequencerIntegration::OnMovieSceneDataChanged

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 670 · function

```
void FLevelEditorSequencerIntegration::OnMovieSceneDataChanged(EMovieSceneDataChangeType DataChangeType)
```

AST · строки 670–680

```
672 Если (DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemAdded || DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemRemoved || DataChangeType == EMovieSceneDataChangeType::MovieSceneStructureItemsChanged || DataChangeType == EMovieSceneDataChangeType::RefreshAllImmediately || DataChangeType == EMovieSceneDataChangeType::ActiveMovieSceneChanged)
678   Вызывает UpdateDetails()
```

<a id="sym-1089457"></a>

## FLevelEditorSequencerIntegration::OnAllowEditsModeChanged

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 682 · function

```
void FLevelEditorSequencerIntegration::OnAllowEditsModeChanged(EAllowEditsMode AllowEditsMode)
```

Передаёт управление UpdateDetails с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает UpdateDetails(true)
```

<a id="sym-1089458"></a>

## FLevelEditorSequencerIntegration::UpdateDetails

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 687 · function

```
void FLevelEditorSequencerIntegration::UpdateDetails(bool bForceRefresh)
```

AST · строки 687–718

```
689 Объявляет — bool bNeedsRefresh = bForceRefresh;
691 Перебор — for (FSequencerAndOptions& SequencerAndOptions : BoundSequencers)
693   Объявляет — TSharedPtr<FSequencer> Pinned = SequencerAndOptions.Sequencer.Pin();
694   Если (Pinned.IsValid())
696     Записывает в SequencerAndOptions.BindingData.Get().bPropertyBindingsDirty значение true
698     Если (Pinned.Get()->GetAllowEditsMode() == EAllowEditsMode::AllowLevelEditsOnly)
700       Записывает в bNeedsRefresh значение true
705 Если (bNeedsRefresh)
707   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
709   Перебор — for (const FName& DetailsTabIdentifier : DetailsTabIdentifiers)
711     Объявляет — TSharedPtr<IDetailsView> DetailsView = EditModule.FindDetailView(DetailsTabIdentifier);
712     Если (DetailsView.IsValid())
714       Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1089459"></a>

## FLevelEditorSequencerIntegration::ActivateSequencerEditorMode

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 721 · function

```
void FLevelEditorSequencerIntegration::ActivateSequencerEditorMode()
```

AST · строки 721–744

```
724 Вызывает DeactivateSequencerEditorMode()
728 Вызывает GLevelEditorModeTools().ActivateDefaultMode()
730 Объявляет — FEditorModeID ModeID = TEXT("SequencerToolsEditMode");
731 Вызывает GLevelEditorModeTools().ActivateMode(ModeID)
733 Вызывает GLevelEditorModeTools().ActivateMode( FSequencerEdMode::EM_SequencerMode )
734 Объявляет — FSequencerEdMode* SequencerEdMode = (FSequencerEdMode*)GLevelEditorModeTools().GetActiveMode(FSequencerEdMode::EM_SequencerMode);
736 Перебор — for (const FSequencerAndOptions& SequencerAndOptions : BoundSequencers)
738   Объявляет — TSharedPtr<FSequencer> Pinned = SequencerAndOptions.Sequencer.Pin();
739   Если (Pinned.IsValid())
741     Вызывает SequencerEdMode->AddSequencer(Pinned)
```

<a id="sym-1089460"></a>

## FLevelEditorSequencerIntegration::DeactivateSequencerEditorMode

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 747 · function

```
void FLevelEditorSequencerIntegration::DeactivateSequencerEditorMode()
```

AST · строки 747–759

```
749 Объявляет — const FEditorModeID ModeID = TEXT("SequencerToolsEditMode");
751 Если (GLevelEditorModeTools().IsModeActive(ModeID))
753   Вызывает GLevelEditorModeTools().DeactivateMode(ModeID)
755 Если (GLevelEditorModeTools().IsModeActive(FSequencerEdMode::EM_SequencerMode))
757   Вызывает GLevelEditorModeTools().DeactivateMode(FSequencerEdMode::EM_SequencerMode)
```

<a id="sym-1089461"></a>

## FLevelEditorSequencerIntegration::OnPreBeginPIE

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 763 · function

```
void FLevelEditorSequencerIntegration::OnPreBeginPIE(bool bIsSimulating)
```

AST · строки 763–777

```
765 Вызывает IterateAllSequencers( [](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresLevelEvents) { In.OnPlaybackContextChanged(); In.RestorePreAnimatedState(); In.GetEvaluationState()->ClearObjectCaches(In); In.RequestEvaluate(); } } )
```

<a id="sym-1089462"></a>

## FLevelEditorSequencerIntegration::OnPreBeginPIE::__anondf523bfe1902

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 767 · function

```
FLevelEditorSequencerIntegration::OnPreBeginPIE::__anondf523bfe1902(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 767–775

```
766 Захват лямбды — []
768 Если (Options.bRequiresLevelEvents)
770   Вызывает In.OnPlaybackContextChanged()
771   Вызывает In.RestorePreAnimatedState()
772   Вызывает In.GetEvaluationState()->ClearObjectCaches(In)
773   Вызывает In.RequestEvaluate()
```

<a id="sym-1089463"></a>

## FLevelEditorSequencerIntegration::OnEndPlayMap

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 779 · function

```
void FLevelEditorSequencerIntegration::OnEndPlayMap()
```

AST · строки 779–814

```
781 Объявляет — bool bAddRestoreCallback = false;
782 Объявляет — const FText SystemDisplayName = LOCTEXT("RealtimeOverrideMessage_Sequencer", "Sequencer");
783 Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
785   Если (LevelVC)
789     Если (LevelVC->IsPerspective() && LevelVC->AllowsCinematicControl() && !LevelVC->HasRealtimeOverride(SystemDisplayName))
791       Объявляет — const bool bShouldBeRealtime = true;
792       Вызывает LevelVC->AddRealtimeOverride(bShouldBeRealtime, SystemDisplayName)
793       Записывает в bAddRestoreCallback значение true
797 Если (bAddRestoreCallback)
799   Вызывает AcquiredResources.Add([this] { this->RestoreRealtimeViewports(); })
802 Вызывает IterateAllSequencers( [](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresLevelEvents) { // Update and clear any stale bindings In.OnPlaybackContextChanged(); In.GetEvaluationState()->ClearObjectCaches(In); In.ForceEvaluate(); } } )
```

<a id="sym-1089464"></a>

## FLevelEditorSequencerIntegration::OnEndPlayMap::__anondf523bfe1a02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 799 · function

```
FLevelEditorSequencerIntegration::OnEndPlayMap::__anondf523bfe1a02
```

Лямбда AST · строки 799–799

```
799 Захват лямбды — [this]
799 Вызывает this->RestoreRealtimeViewports()
```

<a id="sym-1089465"></a>

## FLevelEditorSequencerIntegration::OnEndPlayMap::__anondf523bfe1b02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 804 · function

```
FLevelEditorSequencerIntegration::OnEndPlayMap::__anondf523bfe1b02(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 804–812

```
803 Захват лямбды — []
805 Если (Options.bRequiresLevelEvents)
808   Вызывает In.OnPlaybackContextChanged()
809   Вызывает In.GetEvaluationState()->ClearObjectCaches(In)
810   Вызывает In.ForceEvaluate()
```

<a id="sym-1089466"></a>

## FLevelEditorSequencerIntegration::OnEndPIE

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 816 · function

```
void FLevelEditorSequencerIntegration::OnEndPIE(bool bIsSimulating)
```

Передаёт управление OnEndPlayMap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 816–819

```
818 Вызывает OnEndPlayMap()
```

<a id="sym-1089467"></a>

## FindActorInSequencesRecursive

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 821 · function

```
void FindActorInSequencesRecursive(AActor * InActor,FSequencer & Sequencer,FMovieSceneSequenceIDRef SequenceID,TArray<TPair<FMovieSceneSequenceID,FSequencer * >> & FoundInSequences)
```

AST · строки 821–878

```
823 Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Sequencer.GetEvaluationTemplate();
826 Объявляет — UMovieSceneSequence* Sequence = RootInstance.GetSequence(SequenceID);
827 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
830 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootInstance.GetCompiledDataManager()->FindHierarchy(RootInstance.GetCompiledDataID());
833 Объявляет — const FMovieSceneSequenceHierarchyNode* Node = Hierarchy ? Hierarchy->FindNode(SequenceID) : nullptr;
834 Если (Node)
836   Перебор — for (FMovieSceneSequenceIDRef ChildID : Node->Children)
838     Вызывает FindActorInSequencesRecursive(InActor, Sequencer, ChildID, FoundInSequences)
842 Если (MovieScene)
844   Объявляет — FString SequenceName = Sequence->GetDisplayName().ToString();
847   Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
849     Объявляет — FGuid ThisGuid = MovieScene->GetPossessable(Index).GetGuid();
851     Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.FindBoundObjects(ThisGuid, SequenceID))
853       Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
854       Если (Actor == InActor)
856         Вызывает FoundInSequences.Add(TPair<FMovieSceneSequenceID, FSequencer*>(SequenceID, &Sequencer))
857         Завершает вызов без значения
863   Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
865     Объявляет — FGuid ThisGuid = MovieScene->GetSpawnable(Index).GetGuid();
867     Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.FindBoundObjects(ThisGuid, SequenceID))
869       Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
870       Если (Actor == InActor)
872         Вызывает FoundInSequences.Add(TPair<FMovieSceneSequenceID, FSequencer*>(SequenceID, &Sequencer))
873         Завершает вызов без значения
```

<a id="sym-1089468"></a>

## FLevelEditorSequencerIntegration::RegisterMenus

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 880 · function

```
void FLevelEditorSequencerIntegration::RegisterMenus()
```

AST · строки 880–910

```
883 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
886 Объявляет — UToolMenu* LevelEditorMenu = UToolMenus::Get()->ExtendMenu("LevelEditor");
887 Объявляет — FToolMenuSection& UEToolsSection = LevelEditorMenu->FindOrAddSection("ActorUETools");
888 Вызывает UEToolsSection.AddSubMenu( "BrowseToActorSubMenu", LOCTEXT("BrowseToActorInSequencer", "Browse to Actor in Sequencer"), FText(), FNewToolMenuDelegate::CreateRaw(this, &FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu), false, FSlateIcon("LevelSequenceEditorStyle", "LevelSequenceEditor.Tabs.Sequencer") )
899 Объявляет — UToolMenu* ActorContextMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.ActorContextMenu");
900 Объявляет — FToolMenuSection& ActorTypeToolsSection = ActorContextMenu->FindOrAddSection("ActorTypeTools");
901 Вызывает ActorTypeToolsSection.AddSubMenu( "BrowseToActorSubMenu", LOCTEXT("BrowseToActorInSequencer", "Browse to Actor in Sequencer"), FText(), FNewToolMenuDelegate::CreateRaw(this, &FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu), false, FSlateIcon("LevelSequenceEditorStyle", "LevelSequenceEditor.Tabs.Sequencer") )
```

<a id="sym-1089469"></a>

## FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 912 · function

```
void FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu(UToolMenu * Menu)
```

AST · строки 912–962

```
914 Объявляет — AActor* Actor = nullptr;
915 Объявляет — TArray<TPair<FMovieSceneSequenceID, FSequencer*> > FoundInSequences;
917 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
921   Записывает в Actor значение static_cast<AActor*>(*It)
923   Вызывает IterateAllSequencers( [&](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { FindActorInSequencesRecursive(Actor, In, MovieSceneSequenceID::Root, FoundInSequences); })
929   Если (Actor)
931     Выходит из ближайшего цикла или switch — break;
933 Операция — ;
935 Если (!Actor || !FoundInSequences.Num())
937   Завершает вызов без значения
940 Объявляет — FToolMenuSection& Section = Menu->AddSection("BrowseToActorSection");
941 Перебор — for (const TPair<FMovieSceneSequenceID, FSequencer*>& Sequence : FoundInSequences)
943   Объявляет — UMovieSceneSequence* MovieSceneSequence = nullptr;
944   Если (Sequence.Key == MovieSceneSequenceID::Root)
946     Записывает в MovieSceneSequence значение Sequence.Value->GetRootMovieSceneSequence()
948   Иначе
950     Объявляет — UMovieSceneSubSection* SubSection = Sequence.Value->FindSubSection(Sequence.Key);
951     Записывает в MovieSceneSequence значение SubSection ? SubSection->GetSequence() : nullptr
954   Если (MovieSceneSequence)
956     Объявляет — FText ActorName = FText::Format(LOCTEXT("ActorNameSingular", "\"{0}\""), FText::FromString(Actor->GetActorLabel()));
957     Объявляет — FUIAction AddMenuAction(FExecuteAction::CreateLambda([this, Actor, Sequence]() {this->BrowseToSelectedActor(Actor, Sequence.Value, Sequence.Key); }));
958     Объявляет — FText MenuName = FText::Format(LOCTEXT("BrowseToSelectedActorText", "Browse to {0} in {1}"), ActorName, MovieSceneSequence->GetDisplayName());
959     Вызывает Section.AddMenuEntry(FName(*MenuName.ToString()), MenuName, FText(), FSlateIcon(), AddMenuAction)
```

<a id="sym-1089470"></a>

## FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu::__anondf523bfe1c02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 925 · function

```
FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu::__anondf523bfe1c02(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 925–927

```
924 Захват лямбды — [&]
926 Вызывает FindActorInSequencesRecursive(Actor, In, MovieSceneSequenceID::Root, FoundInSequences)
```

<a id="sym-1089471"></a>

## FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu::__anondf523bfe1d02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 957 · function

```
FLevelEditorSequencerIntegration::MakeBrowseToSelectedActorSubMenu::__anondf523bfe1d02()
```

Лямбда AST · строки 957–957

```
957 Захват лямбды — [this, Actor, Sequence]
957 Вызывает this->BrowseToSelectedActor(Actor, Sequence.Value, Sequence.Key)
```

<a id="sym-1089472"></a>

## FLevelEditorSequencerIntegration::ActivateDetailHandler

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 964 · function

```
void FLevelEditorSequencerIntegration::ActivateDetailHandler()
```

AST · строки 964–978

```
967 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
969 Перебор — for (const FName& DetailsTabIdentifier : DetailsTabIdentifiers)
971   Объявляет — TSharedPtr<IDetailsView> DetailsView = EditModule.FindDetailView(DetailsTabIdentifier);
972   Если (DetailsView.IsValid())
974     Вызывает DetailsView->SetKeyframeHandler(KeyFrameHandler)
975     Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateRaw(this, &FLevelEditorSequencerIntegration::IsPropertyReadOnly))
```

<a id="sym-1089473"></a>

## FLevelEditorSequencerIntegration::BindDetailHandler

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 980 · function

```
void FLevelEditorSequencerIntegration::BindDetailHandler(const FLevelEditorSequencerIntegrationOptions & Options)
```

AST · строки 980–1042

```
982 Объявляет — static const FName DetailHandlerName("DetailHandler");
984 Вызывает AcquiredResources.Release(DetailHandlerName)
987 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
988 Объявляет — FDelegateHandle OnPropertyEditorOpenedHandle = EditModule.OnPropertyEditorOpened().AddLambda([this]() { ActivateDetailHandler(); });
994 Вызывает ActivateDetailHandler()
997 Объявляет — auto DeactivateDetailKeyframeHandler = [this, OnPropertyEditorOpenedHandle]() { if (FPropertyEditorModule* EditModulePtr = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor")) { EditModulePtr->OnPropertyEditorOpened().Remove(OnPropertyEditorOpenedHandle); for (const FName& DetailsTabIdentifier : DetailsTabIdentifiers) { TSharedPtr<IDetailsView> DetailsView = EditModulePtr->FindDetailView(DetailsTabIdentifier); if (DetailsView.IsValid()) { if (DetailsView->GetKeyframeHandler() == KeyFrameHandler) { DetailsView->SetKeyframeHandler(nullptr); } DetailsView->GetIsPropertyReadOnlyDelegate().Unbind(); } } } };
1018 Вызывает AcquiredResources.Add(DetailHandlerName, DeactivateDetailKeyframeHandler)
1020 Объявляет — static const FName DetailHandlerRefreshName("DetailHandlerRefresh");
1022 Вызывает AcquiredResources.Release(DetailHandlerRefreshName)
1024 Если (Options.bForceRefreshDetails)
1026   Объявляет — auto RefreshDetailHandler = []() { if (FPropertyEditorModule* EditModulePtr = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor")) { for (const FName& DetailsTabIdentifier : DetailsTabIdentifiers) { TSharedPtr<IDetailsView> DetailsView = EditModulePtr->FindDetailView(DetailsTabIdentifier); if (DetailsView.IsValid()) { DetailsView->ForceRefresh(); } } } };
1040   Вызывает AcquiredResources.Add(DetailHandlerRefreshName, RefreshDetailHandler)
```

<a id="sym-1089474"></a>

## FLevelEditorSequencerIntegration::BindDetailHandler::__anondf523bfe1e02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 989 · function

```
FLevelEditorSequencerIntegration::BindDetailHandler::__anondf523bfe1e02()
```

Лямбда AST · строки 989–991

```
988 Захват лямбды — [this]
990 Вызывает ActivateDetailHandler()
```

<a id="sym-1089475"></a>

## FLevelEditorSequencerIntegration::BindDetailHandler::__anondf523bfe1f02

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 998 · function

```
FLevelEditorSequencerIntegration::BindDetailHandler::__anondf523bfe1f02()
```

Лямбда AST · строки 998–1017

```
997 Захват лямбды — [this, OnPropertyEditorOpenedHandle]
999 Если (FPropertyEditorModule* EditModulePtr = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
1001   Вызывает EditModulePtr->OnPropertyEditorOpened().Remove(OnPropertyEditorOpenedHandle)
1003   Перебор — for (const FName& DetailsTabIdentifier : DetailsTabIdentifiers)
1005     Объявляет — TSharedPtr<IDetailsView> DetailsView = EditModulePtr->FindDetailView(DetailsTabIdentifier);
1006     Если (DetailsView.IsValid())
1008       Если (DetailsView->GetKeyframeHandler() == KeyFrameHandler)
1010         Вызывает DetailsView->SetKeyframeHandler(nullptr)
1013       Вызывает DetailsView->GetIsPropertyReadOnlyDelegate().Unbind()
```

<a id="sym-1089476"></a>

## FLevelEditorSequencerIntegration::BindDetailHandler::__anondf523bfe2002

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1027 · function

```
FLevelEditorSequencerIntegration::BindDetailHandler::__anondf523bfe2002()
```

Лямбда AST · строки 1027–1039

```
1026 Захват лямбды — []
1028 Если (FPropertyEditorModule* EditModulePtr = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
1030   Перебор — for (const FName& DetailsTabIdentifier : DetailsTabIdentifiers)
1032     Объявляет — TSharedPtr<IDetailsView> DetailsView = EditModulePtr->FindDetailView(DetailsTabIdentifier);
1033     Если (DetailsView.IsValid())
1035       Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1089477"></a>

## FLevelEditorSequencerIntegration::BrowseToSelectedActor

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1044 · function

```
void FLevelEditorSequencerIntegration::BrowseToSelectedActor(AActor * Actor,FSequencer * Sequencer,FMovieSceneSequenceID SequenceID)
```

AST · строки 1044–1054

```
1046 Вызывает Sequencer->PopToSequenceInstance(MovieSceneSequenceID::Root)
1048 Если (SequenceID != MovieSceneSequenceID::Root)
1050   Вызывает Sequencer->FocusSequenceInstance(*Sequencer->FindSubSection(SequenceID))
1053 Вызывает Sequencer->SelectObject(Sequencer->FindObjectId(*Actor, SequenceID))
```

<a id="sym-1089478"></a>

## SFader::SLATE_BEGIN_ARGS

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1070 · function

```
SFader::SLATE_BEGIN_ARGS(SFader)
```

AST · строки 1070–1072

```
1071 Инициализирует — : _Content()
1072 Пустое тело функции.
```

<a id="sym-1089479"></a>

## SFader::SLATE_DEFAULT_SLOT

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1074 · function

```
SFader::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 1074–1095

```
1080 Записывает в FadeInSequence значение FCurveSequence(0.0f, FaderConstants::FadeTime)
1081 Записывает в FadeOutSequence значение FCurveSequence(0.0f, FaderConstants::FadeTime)
1082 Вызывает FadeOutSequence.JumpToEnd()
1084 Вызывает SetHover(false)
1086 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FCoreStyle::Get().GetBrush("NoBorder")) .Padding(0.0f) .VAlign(VAlign_Center) .ColorAndOpacity(this, &SFader::GetColorAndOpacity) .Content() [ InArgs._Content.Widget ])
```

<a id="sym-1089480"></a>

## SFader::GetColorAndOpacity

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1097 · function

```
FLinearColor SFader::GetColorAndOpacity() const
```

AST · строки 1097–1111

```
1099 Объявляет — FLinearColor Color = FLinearColor::White;
1101 Если (FadeOutSequence.IsPlaying() || !IsHovered())
1103   Записывает в Color.A значение FMath::Lerp(FaderConstants::HoveredOpacity, FaderConstants::NonHoveredOpacity, FadeOutSequence.GetLerp())
1105 Иначе
1107   Записывает в Color.A значение FMath::Lerp(FaderConstants::NonHoveredOpacity, FaderConstants::HoveredOpacity, FadeInSequence.GetLerp())
1110 Возвращает Color
```

<a id="sym-1089481"></a>

## SFader::OnMouseEnter

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1113 · function

```
void SFader::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1113–1129

```
1115 Если (!FSlateApplication::Get().IsUsingHighPrecisionMouseMovment())
1117   Вызывает SetHover(true)
1118   Если (FadeOutSequence.IsPlaying())
1122     Вызывает FadeInSequence.JumpToEnd()
1124   Иначе
1126     Вызывает FadeInSequence.Play(AsShared())
```

<a id="sym-1089482"></a>

## SFader::OnMouseLeave

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1131 · function

```
void SFader::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1131–1138

```
1133 Если (!FSlateApplication::Get().IsUsingHighPrecisionMouseMovment())
1135   Вызывает SetHover(false)
1136   Вызывает FadeOutSequence.Play(AsShared())
```

<a id="sym-1089483"></a>

## FLevelEditorSequencerIntegration::CreateSequencerInfoColumn

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1147 · function

```
TSharedRef<ISceneOutlinerColumn> FLevelEditorSequencerIntegration::CreateSequencerInfoColumn(ISceneOutliner & SceneOutliner) const
```

AST · строки 1147–1154

```
1150 Вызывает check(BoundSequencers.Num() > 0)
1151 Вызывает check(BoundSequencers[0].Sequencer.IsValid())
1153 Возвращает MakeShareable( new Sequencer::FSequencerInfoColumn( SceneOutliner, *BoundSequencers[0].Sequencer.Pin(), BoundSequencers[0].BindingData.Get() ) )
```

<a id="sym-1089484"></a>

## FLevelEditorSequencerIntegration::CreateSequencerSpawnableColumn

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1156 · function

```
TSharedRef<ISceneOutlinerColumn> FLevelEditorSequencerIntegration::CreateSequencerSpawnableColumn(ISceneOutliner & SceneOutliner) const
```

AST · строки 1156–1163

```
1159 Вызывает check(BoundSequencers.Num() > 0)
1160 Вызывает check(BoundSequencers[0].Sequencer.IsValid())
1162 Возвращает MakeShareable( new Sequencer::FSequencerSpawnableColumn() )
```

<a id="sym-1089485"></a>

## FLevelEditorSequencerIntegration::AttachOutlinerColumn

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1165 · function

```
void FLevelEditorSequencerIntegration::AttachOutlinerColumn()
```

AST · строки 1165–1197

```
1167 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
1169 Объявляет — FSceneOutlinerColumnInfo SpawnColumnInfo(ESceneOutlinerColumnVisibility::Visible, 11, FCreateSceneOutlinerColumn::CreateRaw( this, &FLevelEditorSequencerIntegration::CreateSequencerSpawnableColumn), true, TOptional<float>(), LOCTEXT("SpawnableColumnName", "Spawnable"));
1173 Объявляет — FSceneOutlinerColumnInfo SequencerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 15, FCreateSceneOutlinerColumn::CreateRaw( this, &FLevelEditorSequencerIntegration::CreateSequencerInfoColumn), true, TOptional<float>(), LOCTEXT("SequencerColumnName", "Sequencer"));
1177 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
1180 Вызывает SceneOutlinerModule.RegisterDefaultColumnType< Sequencer::FSequencerSpawnableColumn >(SpawnColumnInfo)
1181 Вызывает SceneOutlinerModule.RegisterDefaultColumnType< Sequencer::FSequencerInfoColumn >(SequencerColumnInfo)
1184 Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor())
1186   Объявляет — TArray<TWeakPtr<ISceneOutliner>> Outliners = LevelEditor->GetAllSceneOutliners();
1188   Перебор — for(TWeakPtr<ISceneOutliner> Outliner : Outliners)
1190     Если (TSharedPtr<ISceneOutliner> OutlinerPinned = Outliner.Pin())
1192       Вызывает OutlinerPinned->AddColumn(Sequencer::FSequencerSpawnableColumn::GetID(), SpawnColumnInfo)
1193       Вызывает OutlinerPinned->AddColumn(Sequencer::FSequencerInfoColumn::GetID(), SequencerColumnInfo)
```

<a id="sym-1089486"></a>

## FLevelEditorSequencerIntegration::DetachOutlinerColumn

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1199 · function

```
void FLevelEditorSequencerIntegration::DetachOutlinerColumn()
```

AST · строки 1199–1223

```
1201 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
1204 Если (TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor())
1206   Объявляет — TArray<TWeakPtr<ISceneOutliner>> Outliners = LevelEditor->GetAllSceneOutliners();
1208   Перебор — for(TWeakPtr<ISceneOutliner> Outliner : Outliners)
1210     Если (TSharedPtr<ISceneOutliner> OutlinerPinned = Outliner.Pin())
1212       Вызывает OutlinerPinned->RemoveColumn(Sequencer::FSequencerSpawnableColumn::GetID())
1213       Вызывает OutlinerPinned->RemoveColumn(Sequencer::FSequencerInfoColumn::GetID())
1218 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
1221 Вызывает SceneOutlinerModule.UnRegisterColumnType< Sequencer::FSequencerSpawnableColumn >()
1222 Вызывает SceneOutlinerModule.UnRegisterColumnType< Sequencer::FSequencerInfoColumn >()
```

<a id="sym-1089487"></a>

## FLevelEditorSequencerIntegration::ActivateRealtimeViewports

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1225 · function

```
void FLevelEditorSequencerIntegration::ActivateRealtimeViewports()
```

AST · строки 1225–1260

```
1229 Если (GEditor->IsPlaySessionInProgress())
1231   Завершает вызов без значения
1234 Перебор — for (const FSequencerAndOptions& SequencerAndOptions : BoundSequencers)
1236   Объявляет — TSharedPtr<FSequencer> Pinned = SequencerAndOptions.Sequencer.Pin();
1237   Если (Pinned.IsValid())
1239     Если (!Pinned.Get()->GetSequencerSettings()->ShouldActivateRealtimeViewports())
1241       Завершает вызов без значения
1246 Перебор — for(FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
1248   Если (LevelVC)
1251     Если (LevelVC->IsPerspective() && LevelVC->AllowsCinematicControl())
1253       Объявляет — const bool bShouldBeRealtime = true;
1254       Вызывает LevelVC->AddRealtimeOverride(bShouldBeRealtime, LOCTEXT("RealtimeOverrideMessage_Sequencer", "Sequencer"))
1259 Вызывает AcquiredResources.Add([this]{ this->RestoreRealtimeViewports(); })
```

<a id="sym-1089488"></a>

## FLevelEditorSequencerIntegration::ActivateRealtimeViewports::__anondf523bfe2102

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1259 · function

```
FLevelEditorSequencerIntegration::ActivateRealtimeViewports::__anondf523bfe2102
```

Лямбда AST · строки 1259–1259

```
1259 Захват лямбды — [this]
1259 Вызывает this->RestoreRealtimeViewports()
```

<a id="sym-1089489"></a>

## FLevelEditorSequencerIntegration::RestoreRealtimeViewports

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1262 · function

```
void FLevelEditorSequencerIntegration::RestoreRealtimeViewports()
```

AST · строки 1262–1284

```
1268 Объявляет — const bool bCheckMissingOverride = false;
1270 Если (GEditor)
1272   Перебор — for(FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
1274     Если (LevelVC)
1277       Если ( LevelVC->IsPerspective() && LevelVC->AllowsCinematicControl() )
1279         Вызывает LevelVC->RemoveRealtimeOverride(LOCTEXT("RealtimeOverrideMessage_Sequencer", "Sequencer"), bCheckMissingOverride)
```

<a id="sym-1089490"></a>

## FLevelEditorSequencerIntegration::RestoreToSavedState

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1286 · function

```
void FLevelEditorSequencerIntegration::RestoreToSavedState(UWorld * World)
```

AST · строки 1286–1304

```
1288 Вызывает BackupSpawnablePilotData()
1291 Вызывает IterateAllSequencers( [World](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresLevelEvents) { for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : In.GetTrackEditors()) { TrackEditor->OnPreSaveWorld(World); } In.RestorePreAnimatedState(); } } )
```

<a id="sym-1089491"></a>

## FLevelEditorSequencerIntegration::RestoreToSavedState::__anondf523bfe2202

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1293 · function

```
FLevelEditorSequencerIntegration::RestoreToSavedState::__anondf523bfe2202(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 1293–1302

```
1292 Захват лямбды — [World]
1294 Если (Options.bRequiresLevelEvents)
1296   Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : In.GetTrackEditors())
1298     Вызывает TrackEditor->OnPreSaveWorld(World)
1300   Вызывает In.RestorePreAnimatedState()
```

<a id="sym-1089492"></a>

## FLevelEditorSequencerIntegration::ResetToAnimatedState

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1306 · function

```
void FLevelEditorSequencerIntegration::ResetToAnimatedState(UWorld * World)
```

AST · строки 1306–1323

```
1309 Вызывает IterateAllSequencers( [World](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresLevelEvents) { In.ForceEvaluate(); for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : In.GetTrackEditors()) { TrackEditor->OnPostSaveWorld(World); } } } )
```

<a id="sym-1089493"></a>

## FLevelEditorSequencerIntegration::ResetToAnimatedState::__anondf523bfe2302

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1311 · function

```
FLevelEditorSequencerIntegration::ResetToAnimatedState::__anondf523bfe2302(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 1311–1321

```
1310 Захват лямбды — [World]
1312 Если (Options.bRequiresLevelEvents)
1314   Вызывает In.ForceEvaluate()
1316   Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : In.GetTrackEditors())
1318     Вызывает TrackEditor->OnPostSaveWorld(World)
```

<a id="sym-1089494"></a>

## FLevelEditorSequencerIntegration::OnTabContentChanged

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1325 · function

```
void FLevelEditorSequencerIntegration::OnTabContentChanged()
```

AST · строки 1325–1328

```
1326 Пустое тело функции.
```

<a id="sym-1089495"></a>

## FLevelEditorSequencerIntegration::OnMapChanged

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1330 · function

```
void FLevelEditorSequencerIntegration::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

AST · строки 1330–1349

```
1332 Если (MapChangeType == EMapChangeType::TearDownWorld)
1334   Вызывает IterateAllSequencers( [=](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { if (Options.bRequiresLevelEvents) { In.OnPlaybackContextChanged(); In.RestorePreAnimatedState(); In.GetEvaluationState()->ClearObjectCaches(In); // Notify data changed to enqueue an evaluate In.NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::Unknown); } } )
```

<a id="sym-1089496"></a>

## FLevelEditorSequencerIntegration::OnMapChanged::__anondf523bfe2402

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1336 · function

```
FLevelEditorSequencerIntegration::OnMapChanged::__anondf523bfe2402(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 1336–1346

```
1335 Захват лямбды — [=]
1337 Если (Options.bRequiresLevelEvents)
1339   Вызывает In.OnPlaybackContextChanged()
1340   Вызывает In.RestorePreAnimatedState()
1341   Вызывает In.GetEvaluationState()->ClearObjectCaches(In)
1344   Вызывает In.NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::Unknown)
```

<a id="sym-1089497"></a>

## FLevelEditorSequencerIntegration::BackupSpawnablePilotData

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1351 · function

```
void FLevelEditorSequencerIntegration::BackupSpawnablePilotData()
```

AST · строки 1351–1379

```
1353 Если (PilotedSpawnables.Num() != 0)
1355   Завершает вызов без значения
1358 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor");
1359 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
1360 Если (LevelEditor.IsValid())
1362   Перебор — for (TSharedPtr<SLevelViewport> LevelViewport : LevelEditor->GetViewports())
1364     Объявляет — const FLevelViewportActorLock& ActorLock = static_cast<FLevelEditorViewportClient&>(LevelViewport->GetAssetViewportClient()).GetActorLock();
1365     Если (AActor* LockedActor = ActorLock.GetLockedActor())
1367       Объявляет — TOptional<FMovieSceneSpawnableAnnotation> SpawnableAnnotation = FMovieSceneSpawnableAnnotation::Find(ActorLock.GetLockedActor());
1368       Если (SpawnableAnnotation)
1370         Объявляет — FPilotedSpawnable Pilot;
1371         Записывает в Pilot.WeakLevelViewport значение LevelViewport
1372         Записывает в Pilot.PreviousActorLock значение ActorLock
1373         Записывает в Pilot.Annotation значение SpawnableAnnotation.GetValue()
1374         Вызывает PilotedSpawnables.Add(Pilot)
```

<a id="sym-1089498"></a>

## FLevelEditorSequencerIntegration::RestoreSpawnablePilotData

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1381 · function

```
void FLevelEditorSequencerIntegration::RestoreSpawnablePilotData()
```

AST · строки 1381–1414

```
1383 Если (PilotedSpawnables.Num() == 0)
1385   Завершает вызов без значения
1388 Перебор — for (const FPilotedSpawnable& PilotData : PilotedSpawnables)
1390   Объявляет — TSharedPtr<SLevelViewport> LevelViewport = PilotData.WeakLevelViewport.Pin();
1391   Если (LevelViewport && static_cast<FLevelEditorViewportClient&>(LevelViewport->GetAssetViewportClient()).GetActorLock().GetLockedActor() == nullptr)
1394     Вызывает IterateAllSequencers( [&PilotData, LevelViewport](FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options) { for (TWeakObjectPtr<> WeakObject : In.FindBoundObjects(PilotData.Annotation.ObjectBindingID, PilotData.Annotation.SequenceID)) { if (AActor* Actor = Cast<AActor>(WeakObject.Get())) { // Update the actor lock using the previous settings, but with the new actor FLevelViewportActorLock ActorLock = PilotData.PreviousActorLock; ActorLock.LockedActor = Actor; static_cast<FLevelEditorViewportClient&>(LevelViewport->GetAssetViewportClient()).SetActorLock(ActorLock); break; } } } )
1413 Вызывает PilotedSpawnables.Empty()
```

<a id="sym-1089499"></a>

## FLevelEditorSequencerIntegration::RestoreSpawnablePilotData::__anondf523bfe2502

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1396 · function

```
FLevelEditorSequencerIntegration::RestoreSpawnablePilotData::__anondf523bfe2502(FSequencer& In, const FLevelEditorSequencerIntegrationOptions& Options)
```

Лямбда AST · строки 1396–1408

```
1395 Захват лямбды — [&PilotData, LevelViewport]
1397 Перебор — for (TWeakObjectPtr<> WeakObject : In.FindBoundObjects(PilotData.Annotation.ObjectBindingID, PilotData.Annotation.SequenceID))
1399   Если (AActor* Actor = Cast<AActor>(WeakObject.Get()))
1402     Объявляет — FLevelViewportActorLock ActorLock = PilotData.PreviousActorLock;
1403     Записывает в ActorLock.LockedActor значение Actor
1404     Вызывает static_cast<FLevelEditorViewportClient&>(LevelViewport->GetAssetViewportClient()).SetActorLock(ActorLock)
1405     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1089500"></a>

## FLevelEditorSequencerIntegration::AddSequencer

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1417 · function

```
void FLevelEditorSequencerIntegration::AddSequencer(TSharedRef<ISequencer> InSequencer,const FLevelEditorSequencerIntegrationOptions & Options)
```

AST · строки 1417–1498

```
1419 Если (!BoundSequencers.Num())
1421   Вызывает Initialize(Options)
1423 Если (UObject* PlaybackContext = InSequencer->GetSharedPlaybackState()->GetPlaybackContext())
1425   Если (UWorld* World = PlaybackContext->GetWorld())
1427     Если (World->PersistentLevel)
1429       Если (!UpdateGizmoTickFunction.IsTickFunctionRegistered())
1431         Записывает в UpdateGizmoTickFunction.TickGroup значение TG_PostUpdateWork
1432         Записывает в UpdateGizmoTickFunction.bCanEverTick значение true
1433         Записывает в UpdateGizmoTickFunction.bStartWithTickEnabled значение true
1434         Вызывает UpdateGizmoTickFunction.RegisterTickFunction(World->PersistentLevel)
1440 Вызывает KeyFrameHandler->Add(InSequencer)
1442 Объявляет — auto DerivedSequencerPtr = StaticCastSharedRef<FSequencer>(InSequencer);
1443 Вызывает BoundSequencers.Add(FSequencerAndOptions{ DerivedSequencerPtr, Options, FAcquiredResources(), MakeShareable(new FLevelEditorSequencerBindingData) })
1446 Объявляет — TWeakPtr<ISequencer> WeakSequencer = InSequencer;
1449 Объявляет — FDelegateHandle EvalHandle = InSequencer->OnGlobalTimeChanged().AddRaw(this, &FLevelEditorSequencerIntegration::OnSequencerEvaluated);
1452 Объявляет — FDelegateHandle BindingsHandle = InSequencer->OnMovieSceneBindingsChanged().AddRaw(this, &FLevelEditorSequencerIntegration::OnMovieSceneBindingsChanged);
1453 Объявляет — FDelegateHandle DataHandle = InSequencer->OnMovieSceneDataChanged().AddRaw(this, &FLevelEditorSequencerIntegration::OnMovieSceneDataChanged);
1454 Объявляет — FDelegateHandle AllowEditsModeHandle = InSequencer->GetSequencerSettings()->GetOnAllowEditsModeChanged().AddRaw(this, &FLevelEditorSequencerIntegration::OnAllowEditsModeChanged);
1456 Объявляет — FDelegateHandle PlayHandle = InSequencer->OnPlayEvent().AddRaw(this, &FLevelEditorSequencerIntegration::OnBeginDeferUpdates);
1457 Объявляет — FDelegateHandle StopHandle = InSequencer->OnStopEvent().AddRaw(this, &FLevelEditorSequencerIntegration::OnEndDeferUpdates);
1458 Объявляет — FDelegateHandle BeginScrubbingHandle = InSequencer->OnBeginScrubbingEvent().AddRaw(this, &FLevelEditorSequencerIntegration::OnBeginDeferUpdates);
1459 Объявляет — FDelegateHandle EndScrubbingHandle = InSequencer->OnEndScrubbingEvent().AddRaw(this, &FLevelEditorSequencerIntegration::OnEndDeferUpdates);
1461 Вызывает InSequencer->OnGetIsBindingVisible().BindRaw(this, &FLevelEditorSequencerIntegration::IsBindingVisible)
1463 Вызывает BoundSequencers.Last().AcquiredResources.Add( [=] { TSharedPtr<ISequencer> Pinned = WeakSequencer.Pin(); if (Pinned.IsValid()) { Pinned->OnGlobalTimeChanged().Remove(EvalHandle); Pinned->OnMovieSceneBindingsChanged().Remove(BindingsHandle); Pinned->OnMovieSceneDataChanged().Remove(DataHandle); Pinned->GetSequencerSettings()->GetOnAllowEditsModeChanged().Remove(AllowEditsModeHandle); Pinned->OnPlayEvent().Remove(PlayHandle); Pinned->OnStopEvent().Remove(StopHandle); Pinned->OnBeginScrubbingEvent().Remove(BeginScrubbingHandle); Pinned->OnEndScrubbingEvent().Remove(EndScrubbingHandle); } } )
1482 Объявляет — FSequencerEdMode* SequencerEdMode = (FSequencerEdMode*)(GLevelEditorModeTools().GetActiveMode(FSequencerEdMode::EM_SequencerMode));
1483 Если (SequencerEdMode)
1485   Вызывает SequencerEdMode->AddSequencer(DerivedSequencerPtr)
1487 Иначе
1487   Если (Options.bActivateSequencerEdMode)
1489     Вызывает ActivateSequencerEditorMode()
1492 Вызывает ActivateRealtimeViewports()
1493 Если (Options.bAttachOutlinerColumns)
1495   Вызывает AttachOutlinerColumn()
1497 Вызывает OnSequencersChanged.Broadcast()
```

<a id="sym-1089501"></a>

## FLevelEditorSequencerIntegration::AddSequencer::__anondf523bfe2602

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1465 · function

```
FLevelEditorSequencerIntegration::AddSequencer::__anondf523bfe2602
```

Лямбда AST · строки 1465–1478

```
1464 Захват лямбды — [=]
1466 Объявляет — TSharedPtr<ISequencer> Pinned = WeakSequencer.Pin();
1467 Если (Pinned.IsValid())
1469   Вызывает Pinned->OnGlobalTimeChanged().Remove(EvalHandle)
1470   Вызывает Pinned->OnMovieSceneBindingsChanged().Remove(BindingsHandle)
1471   Вызывает Pinned->OnMovieSceneDataChanged().Remove(DataHandle)
1472   Вызывает Pinned->GetSequencerSettings()->GetOnAllowEditsModeChanged().Remove(AllowEditsModeHandle)
1473   Вызывает Pinned->OnPlayEvent().Remove(PlayHandle)
1474   Вызывает Pinned->OnStopEvent().Remove(StopHandle)
1475   Вызывает Pinned->OnBeginScrubbingEvent().Remove(BeginScrubbingHandle)
1476   Вызывает Pinned->OnEndScrubbingEvent().Remove(EndScrubbingHandle)
```

<a id="sym-1089502"></a>

## FLevelEditorSequencerIntegration::OnSequencerReceivedFocus

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1500 · function

```
void FLevelEditorSequencerIntegration::OnSequencerReceivedFocus(TSharedRef<ISequencer> InSequencer)
```

AST · строки 1500–1507

```
1502 Объявляет — FSequencerEdMode* SequencerEdMode = (FSequencerEdMode*)(GLevelEditorModeTools().GetActiveMode(FSequencerEdMode::EM_SequencerMode));
1503 Если (SequencerEdMode)
1505   Вызывает SequencerEdMode->OnSequencerReceivedFocus(StaticCastSharedRef<FSequencer>(InSequencer))
```

<a id="sym-1089503"></a>

## FLevelEditorSequencerIntegration::RemoveSequencer

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1509 · function

```
void FLevelEditorSequencerIntegration::RemoveSequencer(TSharedRef<ISequencer> InSequencer)
```

AST · строки 1509–1553

```
1512 Вызывает BoundSequencers.RemoveAll( [=](const FSequencerAndOptions& In) { return In.Sequencer == InSequencer; } )
1519 Объявляет — FSequencerEdMode* SequencerEdMode = (FSequencerEdMode*)(GLevelEditorModeTools().GetActiveMode(FSequencerEdMode::EM_SequencerMode));
1520 Если (SequencerEdMode)
1522   Вызывает SequencerEdMode->RemoveSequencer(StaticCastSharedRef<FSequencer>(InSequencer))
1525 Вызывает KeyFrameHandler->Remove(InSequencer)
1527 Объявляет — bool bHasValidSequencer = false;
1528 Объявляет — bool bHasSequencerEditor = false;
1529 Объявляет — bool bHasOutlinerColumns = false;
1530 Перебор — for (const FSequencerAndOptions& In : BoundSequencers)
1532   Если (In.Sequencer.IsValid())
1534     Записывает в bHasValidSequencer значение true
1535     Записывает в bHasSequencerEditor значение bHasSequencerEditor || In.Options.bActivateSequencerEdMode
1536     Записывает в bHasOutlinerColumns значение bHasOutlinerColumns || In.Options.bAttachOutlinerColumns
1539 Если (!bHasValidSequencer)
1541   Вызывает AcquiredResources.Release()
1543 Если (!bHasSequencerEditor)
1545   Вызывает DeactivateSequencerEditorMode()
1547 Если (!bHasOutlinerColumns)
1549   Вызывает DetachOutlinerColumn()
1552 Вызывает OnSequencersChanged.Broadcast()
```

<a id="sym-1089504"></a>

## FLevelEditorSequencerIntegration::RemoveSequencer::__anondf523bfe2702

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1514 · function

```
FLevelEditorSequencerIntegration::RemoveSequencer::__anondf523bfe2702(const FSequencerAndOptions& In)
```

Лямбда AST · строки 1514–1516

```
1513 Захват лямбды — [=]
1515 Возвращает In.Sequencer == InSequencer
```

<a id="sym-1089505"></a>

## FLevelEditorSequencerIntegration::GetSequencers

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1555 · function

```
TArray<TWeakPtr<ISequencer>> FLevelEditorSequencerIntegration::GetSequencers()
```

AST · строки 1555–1565

```
1557 Объявляет — TArray<TWeakPtr<ISequencer>> SequencerPtrs;
1558 Вызывает SequencerPtrs.Reserve(BoundSequencers.Num())
1559 Перебор — for (FSequencerAndOptions& SequencerAndOption : BoundSequencers)
1561   Вызывает SequencerPtrs.Add(SequencerAndOption.Sequencer)
1564 Возвращает SequencerPtrs
```

<a id="sym-1089506"></a>

## AddActorsToBindingsMapRecursive

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1567 · function

```
void AddActorsToBindingsMapRecursive(FSequencer & Sequencer,UMovieSceneSequence * Sequence,FMovieSceneSequenceIDRef SequenceID,const FMovieSceneSequenceHierarchy * Hierarchy,TMap<FObjectKey,FString> & ActorBindingsMap)
```

AST · строки 1567–1639

```
1569 Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
1571   Объявляет — FString SequenceName = Sequence->GetDisplayName().ToString();
1574   Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
1576     Объявляет — FGuid ThisGuid = MovieScene->GetPossessable(Index).GetGuid();
1578     Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.FindBoundObjects(ThisGuid, SequenceID))
1580       Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
1581       Если (Actor != nullptr)
1583         Объявляет — FObjectKey ActorKey(Actor);
1585         Если (ActorBindingsMap.Contains(ActorKey))
1587           Записывает в ActorBindingsMap[ActorKey] значение ActorBindingsMap[ActorKey] + TEXT(", ") + SequenceName
1589         Иначе
1591           Вызывает ActorBindingsMap.Add(ActorKey, SequenceName)
1598   Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
1600     Объявляет — FGuid ThisGuid = MovieScene->GetSpawnable(Index).GetGuid();
1602     Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.FindBoundObjects(ThisGuid, SequenceID))
1604       Объявляет — AActor* Actor = Cast<AActor>(WeakObject.Get());
1605       Если (Actor != nullptr)
1607         Объявляет — FObjectKey ActorKey(Actor);
1609         Если (ActorBindingsMap.Contains(ActorKey))
1611           Записывает в ActorBindingsMap[ActorKey] значение ActorBindingsMap[ActorKey] + TEXT(", ") + SequenceName
1613         Иначе
1615           Вызывает ActorBindingsMap.Add(ActorKey, SequenceName)
1622 Если (Hierarchy)
1625   Если (const FMovieSceneSequenceHierarchyNode* Node = Hierarchy->FindNode(SequenceID))
1627     Перебор — for (FMovieSceneSequenceIDRef ChildID : Node->Children)
1629       Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(ChildID);
1630       Объявляет — UMovieSceneSequence* SubSequence = SubData ? SubData->GetSequence() : nullptr;
1632       Если (SubSequence)
1634         Вызывает AddActorsToBindingsMapRecursive(Sequencer, SubSequence, ChildID, Hierarchy, ActorBindingsMap)
```

<a id="sym-1089507"></a>

## AddPropertiesToBindingsMap

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1641 · function

```
void AddPropertiesToBindingsMap(TWeakPtr<FSequencer> Sequencer,UMovieSceneSequence * Sequence,FMovieSceneSequenceIDRef SequenceID,TMap<FObjectKey,TArray<FString>> & PropertyBindingsMap)
```

AST · строки 1641–1673

```
1643 Объявляет — const UMovieScene* MovieScene = Sequence->GetMovieScene();
1645 Перебор — for (FMovieSceneBinding Binding : MovieScene->GetBindings())
1647   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
1649     Если (Track->IsA(UMovieScenePropertyTrack::StaticClass()))
1651       Объявляет — UMovieScenePropertyTrack* PropertyTrack = Cast<UMovieScenePropertyTrack>(Track);
1652       Объявляет — FName PropertyName = PropertyTrack->GetPropertyName();
1653       Объявляет — FString PropertyPath = PropertyTrack->GetPropertyPath().ToString();
1656       Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer.Pin()->FindBoundObjects(Binding.GetObjectGuid(), SequenceID))
1658         Если (WeakObject.IsValid())
1660           Объявляет — FObjectKey ObjectKey(WeakObject.Get());
1662           Если (!PropertyBindingsMap.Contains(ObjectKey))
1664             Вызывает PropertyBindingsMap.Add(ObjectKey)
1667           Вызывает PropertyBindingsMap[ObjectKey].Add(PropertyPath)
```

<a id="sym-1089508"></a>

## FLevelEditorSequencerBindingData::GetLevelSequencesForActor

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1675 · function

```
FString FLevelEditorSequencerBindingData::GetLevelSequencesForActor(TWeakPtr<FSequencer> Sequencer,const AActor * InActor)
```

AST · строки 1675–1689

```
1677 Если (bActorBindingsDirty)
1679   Вызывает UpdateActorBindingsData(Sequencer)
1682 Объявляет — FObjectKey ActorKey(InActor);
1684 Если (ActorBindingsMap.Contains(ActorKey))
1686   Возвращает ActorBindingsMap[ActorKey]
1688 Возвращает FString()
```

<a id="sym-1089509"></a>

## FLevelEditorSequencerBindingData::GetIsPropertyBound

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1691 · function

```
bool FLevelEditorSequencerBindingData::GetIsPropertyBound(TWeakPtr<FSequencer> Sequencer,const struct FPropertyAndParent & InPropertyAndParent)
```

AST · строки 1691–1709

```
1693 Если (bPropertyBindingsDirty)
1695   Вызывает UpdatePropertyBindingsData(Sequencer)
1698 Перебор — for (auto Object : InPropertyAndParent.Objects)
1700   Объявляет — FObjectKey ObjectKey(Object.Get());
1702   Если (PropertyBindingsMap.Contains(ObjectKey))
1704     Возвращает PropertyBindingsMap[ObjectKey].Contains(InPropertyAndParent.Property.GetName())
1708 Возвращает false
```

<a id="sym-1089510"></a>

## FLevelEditorSequencerBindingData::UpdateActorBindingsData

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1711 · function

```
void FLevelEditorSequencerBindingData::UpdateActorBindingsData(TWeakPtr<FSequencer> InSequencer)
```

AST · строки 1711–1737

```
1713 Объявляет — static bool bIsReentrant = false;
1715 Объявляет — TSharedPtr<FSequencer> Pinned = InSequencer.Pin();
1716 Если ( !bIsReentrant && Pinned.IsValid() )
1718   Вызывает ActorBindingsMap.Empty()
1721   Объявляет — TGuardValue<bool> ReentrantGuard(bIsReentrant, true);
1723   Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = Pinned->GetEvaluationTemplate();
1724   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootInstance.GetCompiledDataManager()->FindHierarchy(RootInstance.GetCompiledDataID());
1726   Объявляет — UMovieSceneSequence* RootSequence = Pinned->GetRootMovieSceneSequence();
1728   Если (RootSequence)
1730     Вызывает AddActorsToBindingsMapRecursive(*Pinned, RootSequence, MovieSceneSequenceID::Root, Hierarchy, ActorBindingsMap)
1733   Записывает в bActorBindingsDirty значение false
1735   Вызывает ActorBindingsDataChanged.Broadcast()
```

<a id="sym-1089511"></a>

## FLevelEditorSequencerBindingData::UpdatePropertyBindingsData

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1740 · function

```
void FLevelEditorSequencerBindingData::UpdatePropertyBindingsData(TWeakPtr<FSequencer> InSequencer)
```

AST · строки 1740–1771

```
1742 Объявляет — static bool bIsReentrant = false;
1744 Если ( !bIsReentrant )
1746   Вызывает PropertyBindingsMap.Empty()
1749   Объявляет — TGuardValue<bool> ReentrantGuard(bIsReentrant, true);
1751   Вызывает AddPropertiesToBindingsMap(InSequencer, InSequencer.Pin()->GetRootMovieSceneSequence(), MovieSceneSequenceID::Root, PropertyBindingsMap)
1753   Объявляет — FMovieSceneRootEvaluationTemplateInstance& RootInstance = InSequencer.Pin()->GetEvaluationTemplate();
1754   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = RootInstance.GetCompiledDataManager()->FindHierarchy(RootInstance.GetCompiledDataID());
1755   Если (Hierarchy)
1757     Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
1759       Объявляет — UMovieSceneSequence* Sequence = Pair.Value.GetSequence();
1760       Если (Sequence)
1762         Вызывает AddPropertiesToBindingsMap(InSequencer, Sequence, Pair.Key, PropertyBindingsMap)
1767   Записывает в bPropertyBindingsDirty значение false
1769   Вызывает PropertyBindingsDataChanged.Broadcast()
```

<a id="sym-1089512"></a>

## FLevelEditorSequencerIntegration::IsPropertyReadOnly

Source/Editor/Sequencer/Private/LevelEditorSequencerIntegration.cpp, строка 1773 · function

```
bool FLevelEditorSequencerIntegration::IsPropertyReadOnly(const FPropertyAndParent & InPropertyAndParent)
```

AST · строки 1773–1791

```
1775 Перебор — for (const FSequencerAndOptions& SequencerAndOptions : BoundSequencers)
1777   Объявляет — TSharedPtr<FSequencer> Pinned = SequencerAndOptions.Sequencer.Pin();
1778   Если (Pinned.IsValid())
1780     Если (Pinned.Get()->GetAllowEditsMode() == EAllowEditsMode::AllowLevelEditsOnly)
1782       Если (SequencerAndOptions.BindingData.Get().GetIsPropertyBound(SequencerAndOptions.Sequencer, InPropertyAndParent))
1784         Возвращает true
1790 Возвращает false
```

<a id="sym-1089513"></a>

## UE::Sequencer::FCurveEditorExtension::FCurveEditorExtension

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 29 · function

```
UE::Sequencer::FCurveEditorExtension::FCurveEditorExtension()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1089514"></a>

## UE::Sequencer::FCurveEditorExtension::~FCurveEditorExtension

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 32 · function

```
UE::Sequencer::FCurveEditorExtension::~FCurveEditorExtension()
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1089515"></a>

## UE::Sequencer::FCurveEditorExtension::GetSequencer

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 35 · function

```
TSharedPtr<ISequencer> UE::Sequencer::FCurveEditorExtension::GetSequencer() const
```

AST · строки 35–39

```
37 Объявляет — const TSharedPtr<FSequencerEditorViewModel> OwnerModel = WeakOwnerModel.Pin();
38 Возвращает OwnerModel.IsValid() ? OwnerModel->GetSequencerImpl() : nullptr
```

<a id="sym-1089516"></a>

## UE::Sequencer::FCurveEditorExtension::GetSequencerSettings

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 41 · function

```
USequencerSettings * UE::Sequencer::FCurveEditorExtension::GetSequencerSettings() const
```

AST · строки 41–45

```
43 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
44 Возвращает Sequencer.IsValid() ? Sequencer->GetSequencerSettings() : nullptr
```

<a id="sym-1089517"></a>

## UE::Sequencer::FCurveEditorExtension::GetTabManager

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 47 · function

```
TSharedPtr<FTabManager> UE::Sequencer::FCurveEditorExtension::GetTabManager() const
```

AST · строки 47–52

```
49 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
50 Объявляет — const TSharedPtr<IToolkitHost> ToolkitHost = Sequencer.IsValid() ? Sequencer->GetToolkitHost() : nullptr;
51 Возвращает ToolkitHost.IsValid() ? ToolkitHost->GetTabManager() : nullptr
```

<a id="sym-1089518"></a>

## UE::Sequencer::FCurveEditorExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 54 · function

```
void UE::Sequencer::FCurveEditorExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

AST · строки 54–58

```
56 Вызывает ensureMsgf(!WeakOwnerModel.Pin().IsValid(), TEXT("This extension was already created!"))
57 Записывает в WeakOwnerModel значение InWeakOwner->CastThisShared<FSequencerEditorViewModel>()
```

<a id="sym-1089519"></a>

## UE::Sequencer::FCurveEditorExtension::CreateCurveEditor

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 60 · function

```
void UE::Sequencer::FCurveEditorExtension::CreateCurveEditor(const FTimeSliderArgs & TimeSliderArgs)
```

AST · строки 60–95

```
62 Объявляет — const TSharedPtr<FSequencerEditorViewModel> OwnerModel = WeakOwnerModel.Pin();
63 Если (!ensure(OwnerModel))
65   Завершает вызов без значения
68 Объявляет — const TSharedPtr<FSequencer> Sequencer = OwnerModel->GetSequencerImpl();
69 Если (!ensure(Sequencer))
71   Завершает вызов без значения
74 Объявляет — USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
75 Если (!ensure(SequencerSettings))
77   Завершает вызов без значения
82 Объявляет — const TSharedPtr<IToolkitHost> ToolkitHost = Sequencer->GetToolkitHost();
83 Если (!ensure(ToolkitHost.IsValid()))
85   Завершает вызов без значения
88 Объявляет — const TSharedPtr<FTabManager> TabManager = GetTabManager();
89 Если (!ensure(TabManager.IsValid()))
91   Завершает вызов без значения
94 Записывает в CurveEditorApp значение MakePimpl<FSequencerCurveEditorApp>(Sequencer.ToSharedRef(), TimeSliderArgs)
```

<a id="sym-1089520"></a>

## UE::Sequencer::FCurveEditorExtension::GetCurveEditor

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 97 · function

```
TSharedPtr<FCurveEditor> UE::Sequencer::FCurveEditorExtension::GetCurveEditor() const
```

AST · строки 97–100

```
99 Возвращает CurveEditorApp ? CurveEditorApp->GetCurveEditor() : nullptr
```

<a id="sym-1089521"></a>

## UE::Sequencer::FCurveEditorExtension::OpenCurveEditor

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 102 · function

```
void UE::Sequencer::FCurveEditorExtension::OpenCurveEditor()
```

AST · строки 102–108

```
104 Если (CurveEditorApp)
106   Вызывает CurveEditorApp->OpenCurveEditor()
```

<a id="sym-1089522"></a>

## UE::Sequencer::FCurveEditorExtension::IsCurveEditorOpen

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 110 · function

```
bool UE::Sequencer::FCurveEditorExtension::IsCurveEditorOpen() const
```

AST · строки 110–113

```
112 Возвращает CurveEditorApp && CurveEditorApp->IsCurveEditorOpen()
```

<a id="sym-1089523"></a>

## UE::Sequencer::FCurveEditorExtension::CloseCurveEditor

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 115 · function

```
void UE::Sequencer::FCurveEditorExtension::CloseCurveEditor()
```

AST · строки 115–121

```
117 Если (CurveEditorApp)
119   Вызывает CurveEditorApp->CloseCurveEditor()
```

<a id="sym-1089524"></a>

## UE::Sequencer::FCurveEditorExtension::GetCurveEditorTreeView

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 123 · function

```
TSharedPtr<SCurveEditorTree> UE::Sequencer::FCurveEditorExtension::GetCurveEditorTreeView() const
```

AST · строки 123–126

```
125 Возвращает CurveEditorApp ? CurveEditorApp->GetCurveEditorTreeView() : nullptr
```

<a id="sym-1089525"></a>

## UE::Sequencer::FCurveEditorExtension::RequestSyncSelection

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 128 · function

```
void UE::Sequencer::FCurveEditorExtension::RequestSyncSelection()
```

AST · строки 128–134

```
130 Если (CurveEditorApp)
132   Вызывает CurveEditorApp->RequestSyncSelection()
```

<a id="sym-1089526"></a>

## UE::Sequencer::FCurveEditorExtension::GetPopoutTransportControlsVisibility

Source/Editor/Sequencer/Private/MVVM/CurveEditorExtension.cpp, строка 137 · function

```
EVisibility UE::Sequencer::FCurveEditorExtension::GetPopoutTransportControlsVisibility() const
```

AST · строки 137–149

```
139 Объявляет — const TSharedPtr<ISequencer> Sequencer = GetSequencer();
140 Если (!Sequencer.IsValid())
142   Возвращает EVisibility::Collapsed
145 Объявляет — const bool bShowTransportControls = GetDefault<UCurveEditorSettings>()->GetShowTransportControls();
147 Возвращает IsPopoutTransportControlsVisible(Sequencer.ToSharedRef(), bShowTransportControls) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1089527"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::FCurveEditorIntegrationExtension

Source/Editor/Sequencer/Private/MVVM/CurveEditorIntegrationExtension.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Sequencer::FCurveEditorIntegrationExtension::FCurveEditorIntegrationExtension()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1089528"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/CurveEditorIntegrationExtension.cpp, строка 24 · function

```
void UE::Sequencer::FCurveEditorIntegrationExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

AST · строки 24–28

```
26 Вызывает ensureMsgf(!WeakOwnerModel.Pin().IsValid(), TEXT("This extension was already created!"))
27 Записывает в WeakOwnerModel значение InWeakOwner->CastThisShared<FSequenceModel>()
```

<a id="sym-1089529"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::OnHierarchyChanged

Source/Editor/Sequencer/Private/MVVM/CurveEditorIntegrationExtension.cpp, строка 30 · function

```
void UE::Sequencer::FCurveEditorIntegrationExtension::OnHierarchyChanged()
```

Передаёт управление UpdateCurveEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает UpdateCurveEditor()
```

<a id="sym-1089530"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::GetCurveEditorExtension

Source/Editor/Sequencer/Private/MVVM/CurveEditorIntegrationExtension.cpp, строка 35 · function

```
FCurveEditorExtension * UE::Sequencer::FCurveEditorIntegrationExtension::GetCurveEditorExtension()
```

AST · строки 35–45

```
37 Если (TSharedPtr<FSequenceModel> OwnerModel = WeakOwnerModel.Pin())
39   Если (TSharedPtr<FSequencerEditorViewModel> EditorViewModel = OwnerModel->GetEditor())
41     Возвращает EditorViewModel->CastDynamic<FCurveEditorExtension>()
44 Возвращает nullptr
```

<a id="sym-1089531"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::GetCurveEditorIntegration

Source/Editor/Sequencer/Private/MVVM/CurveEditorIntegrationExtension.cpp, строка 47 · function

```
FSequencerCurveEditorApp * UE::Sequencer::FCurveEditorIntegrationExtension::GetCurveEditorIntegration() const
```

AST · строки 47–52

```
49 Объявляет — TSharedPtr<FSequenceModel> OwnerModel = WeakOwnerModel.Pin();
50 Объявляет — const TSharedPtr<ISequencer> Sequencer = OwnerModel ? OwnerModel->GetSequencer() : nullptr;
51 Возвращает Sequencer ? FSequencerCurveEditorApp::Get(*Sequencer) : nullptr
```

<a id="sym-1089532"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::UpdateCurveEditor

Source/Editor/Sequencer/Private/MVVM/CurveEditorIntegrationExtension.cpp, строка 54 · function

```
void UE::Sequencer::FCurveEditorIntegrationExtension::UpdateCurveEditor()
```

AST · строки 54–60

```
56 Если (FSequencerCurveEditorApp* CurveEditorApp = GetCurveEditorIntegration())
58   Вызывает CurveEditorApp->UpdateCurveEditor()
```

<a id="sym-1089533"></a>

## UE::Sequencer::FCurveEditorIntegrationExtension::ResetCurveEditor

Source/Editor/Sequencer/Private/MVVM/CurveEditorIntegrationExtension.cpp, строка 62 · function

```
void UE::Sequencer::FCurveEditorIntegrationExtension::ResetCurveEditor()
```

AST · строки 62–68

```
64 Если (FSequencerCurveEditorApp* CurveEditorApp = GetCurveEditorIntegration())
66   Вызывает CurveEditorApp->ResetCurveEditor()
```

<a id="sym-1089534"></a>

## UE::Sequencer::FDecorationModelStorageExtension::FDecorationModelStorageExtension

Source/Editor/Sequencer/Private/MVVM/DecorationModelStorageExtension.cpp, строка 17 · function

```
UE::Sequencer::FDecorationModelStorageExtension::FDecorationModelStorageExtension()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1089535"></a>

## UE::Sequencer::FDecorationModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Private/MVVM/DecorationModelStorageExtension.cpp, строка 21 · function

```
void UE::Sequencer::FDecorationModelStorageExtension::OnReinitialize()
```

AST · строки 21–31

```
23 Цикл — for (auto It = DecorationToModel.CreateIterator(); It; ++It)
25   Если (It.Key().ResolveObjectPtr() == nullptr || It.Value().Pin().Get() == nullptr)
27     Вызывает It.RemoveCurrent()
30 Вызывает DecorationToModel.Compact()
```

<a id="sym-1089536"></a>

## UE::Sequencer::FDecorationModelStorageExtension::FindOrCreateModel

Source/Editor/Sequencer/Private/MVVM/DecorationModelStorageExtension.cpp, строка 33 · function

```
TSharedPtr<FDecorationOutlinerModel> UE::Sequencer::FDecorationModelStorageExtension::FindOrCreateModel(UObject * Decoration,UMovieSceneDecorationContainerObject * Container,UMovieSceneTrack * ParentTrack,bool & bOutNewlyCreated)
```

AST · строки 33–56

```
39 Записывает в bOutNewlyCreated значение false
41 Если (!Decoration || !Container || !ParentTrack)
43   Возвращает nullptr
46 Объявляет — FObjectKey DecorationKey(Decoration);
47 Если (TSharedPtr<FDecorationOutlinerModel> Existing = DecorationToModel.FindRef(DecorationKey).Pin())
49   Возвращает Existing
52 Объявляет — TSharedPtr<FDecorationOutlinerModel> NewModel = MakeShared<FDecorationOutlinerModel>(ParentTrack, Container, Decoration);
53 Вызывает DecorationToModel.Add(DecorationKey, NewModel)
54 Записывает в bOutNewlyCreated значение true
55 Возвращает NewModel
```

<a id="sym-1089537"></a>

## UE::Sequencer::FDecorationModelStorageExtension::FindModel

Source/Editor/Sequencer/Private/MVVM/DecorationModelStorageExtension.cpp, строка 58 · function

```
TSharedPtr<FDecorationOutlinerModel> UE::Sequencer::FDecorationModelStorageExtension::FindModel(const UObject * Decoration) const
```

AST · строки 58–63

```
61 Объявляет — FObjectKey DecorationKey(Decoration);
62 Возвращает DecorationToModel.FindRef(DecorationKey).Pin()
```

<a id="sym-1089538"></a>

## UE::Sequencer::FDecorationModelStorageExtension::SyncDecorationModels

Source/Editor/Sequencer/Private/MVVM/DecorationModelStorageExtension.cpp, строка 65 · function

```
void UE::Sequencer::FDecorationModelStorageExtension::SyncDecorationModels(UMovieSceneDecorationContainerObject * Container,UMovieSceneTrack * ParentTrack,FViewModelChildren & OutlinerChildren,ISequencer * InSequencer)
```

AST · строки 65–196

```
71 Если (!Container || !ParentTrack)
73   Завершает вызов без значения
77 Объявляет — TSet<UObject*> VisibleDecorations;
78 Перебор — for (const TObjectPtr<UObject>& Decoration : Container->GetDecorations())
80   Если (!Decoration)
82     Переходит к следующей итерации — continue;
85   Объявляет — const bool bHasDecorationEditor = InSequencer && InSequencer->FindDecorationEditor(Decoration->GetClass()) != nullptr;
88   Если (Cast<IMovieSceneChannelDecoration>(Decoration.Get()) || Cast<IMovieSceneSectionProviderDecoration>(Decoration.Get()) || bHasDecorationEditor)
92     Вызывает VisibleDecorations.Add(Decoration.Get())
97 Перебор — for (UObject* Decoration : VisibleDecorations)
99   Объявляет — bool bNewlyCreated = false;
100   Объявляет — TSharedPtr<FDecorationOutlinerModel> Model = FindOrCreateModel(Decoration, Container, ParentTrack, bNewlyCreated);
101   Если (Model)
103     Вызывает OutlinerChildren.AddChild(Model)
106     Если (!bNewlyCreated && Model->NeedsReconstruct())
108       Вызывает Model->OnConstruct()
114 Объявляет — TArray<TSharedPtr<FDecorationOutlinerModel>> StaleModels;
115 Перебор — for (TSharedPtr<FDecorationOutlinerModel> DecorationModel : OutlinerChildren.IterateSubList<FDecorationOutlinerModel>())
117   Если (!DecorationModel)
119     Переходит к следующей итерации — continue;
123   Если (DecorationModel->GetDecorationContainer().Get() != Container)
125     Переходит к следующей итерации — continue;
128   Объявляет — UObject* Decoration = DecorationModel->GetDecoration();
129   Если (!Decoration || !VisibleDecorations.Contains(Decoration))
131     Вызывает StaleModels.Add(DecorationModel)
135 Перебор — for (const TSharedPtr<FDecorationOutlinerModel>& StaleModel : StaleModels)
137   Вызывает StaleModel->RemoveFromParent()
144 Перебор — for (TSharedPtr<FSectionOutlinerModel> SectionOutliner : OutlinerChildren.IterateSubList<FSectionOutlinerModel>())
146   Если (!SectionOutliner)
148     Переходит к следующей итерации — continue;
151   Объявляет — UMovieSceneSection* Section = SectionOutliner->GetSection();
152   Если (!Section)
154     Переходит к следующей итерации — continue;
158   Вызывает StaleModels.Reset()
159   Объявляет — FViewModelChildren SectionOutlinerChildren = SectionOutliner->GetChildList(EViewModelListType::Outliner);
160   Перебор — for (TSharedPtr<FDecorationOutlinerModel> DecorationModel : SectionOutlinerChildren.IterateSubList<FDecorationOutlinerModel>())
162     Если (!DecorationModel)
164       Переходит к следующей итерации — continue;
167     Объявляет — UObject* Decoration = DecorationModel->GetDecoration();
168     Если (!Decoration)
170       Вызывает StaleModels.Add(DecorationModel)
171       Переходит к следующей итерации — continue;
175     Объявляет — bool bStillExists = false;
176     Перебор — for (const TObjectPtr<UObject>& SectionDecoration : Section->GetDecorations())
178       Если (SectionDecoration.Get() == Decoration)
180         Записывает в bStillExists значение true
181         Выходит из ближайшего цикла или switch — break;
185     Если (!bStillExists)
187       Вызывает StaleModels.Add(DecorationModel)
191   Перебор — for (const TSharedPtr<FDecorationOutlinerModel>& StaleModel : StaleModels)
193     Вызывает StaleModel->RemoveFromParent()
```

<a id="sym-1089539"></a>

## UE::Sequencer::FConditionStateCacheExtension::ComputeFlagsForModel

Source/Editor/Sequencer/Private/MVVM/Extensions/IConditionableExtension.cpp, строка 11 · function

```
ECachedConditionState UE::Sequencer::FConditionStateCacheExtension::ComputeFlagsForModel(const FViewModelPtr & ViewModel)
```

AST · строки 11–67

```
13 Объявляет — ECachedConditionState& ParentFlags = IndividualItemFlags.Last();
14 Объявляет — ECachedConditionState ThisModelFlags = ECachedConditionState::None;
16 Если (EnumHasAnyFlags(ParentFlags, ECachedConditionState::HasCondition | ECachedConditionState::ParentHasCondition))
18   Обновляет ThisModelFlags операцией |= с ECachedConditionState::ParentHasCondition
20   Если (EnumHasAnyFlags(ParentFlags, ECachedConditionState::ConditionEvaluatingTrue | ECachedConditionState::ParentHasConditionEvaluatingTrue))
22     Обновляет ThisModelFlags операцией |= с ECachedConditionState::ParentHasConditionEvaluatingTrue
26 Если (TViewModelPtr<IConditionableExtension> Conditionable = ViewModel.ImplicitCast())
28   Объявляет — EConditionableConditionState ConditionState = Conditionable->GetConditionState();
29   Если (ConditionState != EConditionableConditionState::None)
31     Обновляет ThisModelFlags операцией |= с ECachedConditionState::HasCondition
37   Объявляет — int32 RowIndex = INDEX_NONE;
38   Если (TViewModelPtr<ITrackRowExtension> TrackRowExtension = ViewModel.ImplicitCast())
40     Записывает в RowIndex значение TrackRowExtension->GetRowIndex()
43   Если (TViewModelPtr<ISectionOwnerExtension> SectionOwner = ViewModel.ImplicitCast())
45     Перебор — for (UMovieSceneSection* Section : SectionOwner->GetSections())
47       Если (Section && (RowIndex == INDEX_NONE || Section->GetRowIndex() == RowIndex) && Section->ConditionContainer.Condition)
51         Обновляет ThisModelFlags операцией |= с ECachedConditionState::SectionHasCondition
56   Если (ConditionState == EConditionableConditionState::HasConditionEvaluatingTrue || ConditionState == EConditionableConditionState::HasConditionEditorForceTrue)
58     Обновляет ThisModelFlags операцией |= с ECachedConditionState::ConditionEvaluatingTrue
59     Если (ConditionState == EConditionableConditionState::HasConditionEditorForceTrue)
61       Обновляет ThisModelFlags операцией |= с ECachedConditionState::EditorForceTrue
66 Возвращает ThisModelFlags
```

<a id="sym-1089540"></a>

## UE::Sequencer::FConditionStateCacheExtension::PostComputeChildrenFlags

Source/Editor/Sequencer/Private/MVVM/Extensions/IConditionableExtension.cpp, строка 69 · function

```
void UE::Sequencer::FConditionStateCacheExtension::PostComputeChildrenFlags(const FViewModelPtr & ViewModel,ECachedConditionState & OutThisModelFlags,ECachedConditionState & OutPropagateToParentFlags)
```

AST · строки 69–81

```
73 Объявляет — const bool bHasCondition = EnumHasAnyFlags(OutThisModelFlags, ECachedConditionState::HasCondition);
74 Объявляет — const bool bSectionHasCondition = EnumHasAnyFlags(OutThisModelFlags, ECachedConditionState::SectionHasCondition);
75 Объявляет — const bool bChildrenHaveCondition = EnumHasAnyFlags(OutThisModelFlags, ECachedConditionState::ChildHasCondition);
77 Если (bHasCondition || bSectionHasCondition || bChildrenHaveCondition)
79   Обновляет OutPropagateToParentFlags операцией |= с ECachedConditionState::ChildHasCondition
```

<a id="sym-1089541"></a>

## UE::Sequencer::FFolderModelStorageExtension::FFolderModelStorageExtension

Source/Editor/Sequencer/Private/MVVM/FolderModelStorageExtension.cpp, строка 19 · function

```
UE::Sequencer::FFolderModelStorageExtension::FFolderModelStorageExtension()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1089542"></a>

## UE::Sequencer::FFolderModelStorageExtension::FindModelForFolder

Source/Editor/Sequencer/Private/MVVM/FolderModelStorageExtension.cpp, строка 23 · function

```
TSharedPtr<FFolderModel> UE::Sequencer::FFolderModelStorageExtension::FindModelForFolder(UMovieSceneFolder * Folder) const
```

AST · строки 23–26

```
25 Возвращает FolderToModel.FindRef(Folder).Pin()
```

<a id="sym-1089543"></a>

## UE::Sequencer::FFolderModelStorageExtension::CreateModelForFolder

Source/Editor/Sequencer/Private/MVVM/FolderModelStorageExtension.cpp, строка 28 · function

```
TSharedPtr<FFolderModel> UE::Sequencer::FFolderModelStorageExtension::CreateModelForFolder(UMovieSceneFolder * Folder,TSharedPtr<FViewModel> DesiredParent)
```

AST · строки 28–60

```
30 Если (!DesiredParent)
32   Записывает в DesiredParent значение OwnerModel->AsShared()
35 Объявляет — TOptional<FViewModelChildren> Children = DesiredParent->GetChildList(EViewModelListType::Outliner);
36 Вызывает ensureMsgf(Children.IsSet(), TEXT("Attempting to create a folder within something that is not able to contain outliner items"))
38 Объявляет — FObjectKey FolderAsKey(Folder);
39 Если (TSharedPtr<FFolderModel> FolderModel = FolderToModel.FindRef(FolderAsKey).Pin())
41   Если (Children.IsSet())
43     Вызывает Children->AddChild(FolderModel)
45   Возвращает FolderModel
48 Объявляет — TSharedPtr<FFolderModel> NewModel = MakeShared<FFolderModel>(Folder);
52 Вызывает FolderToModel.Add(FolderAsKey, NewModel)
54 Если (Children.IsSet())
56   Вызывает Children->AddChild(NewModel)
59 Возвращает NewModel
```

<a id="sym-1089544"></a>

## UE::Sequencer::FFolderModelStorageExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/FolderModelStorageExtension.cpp, строка 62 · function

```
void UE::Sequencer::FFolderModelStorageExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

AST · строки 62–65

```
64 Записывает в OwnerModel значение InWeakOwner->CastThis<FSequenceModel>()
```

<a id="sym-1089545"></a>

## UE::Sequencer::FFolderModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Private/MVVM/FolderModelStorageExtension.cpp, строка 67 · function

```
void UE::Sequencer::FFolderModelStorageExtension::OnReinitialize()
```

AST · строки 67–91

```
69 Вызывает Unlink()
71 Объявляет — UMovieSceneSequence* MovieSceneSequence = OwnerModel->GetSequence();
72 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
73 Если (MovieScene)
75   Вызывает MovieScene->EventHandlers.Link(this)
77   Перебор — for (UMovieSceneFolder* RootFolder : MovieScene->GetRootFolders())
79     Вызывает OnRootFolderAdded(RootFolder)
83 Цикл — for (auto It = FolderToModel.CreateIterator(); It; ++It)
85   Если (It.Key().ResolveObjectPtr() == nullptr || It.Value().Pin().Get() == nullptr)
87     Вызывает It.RemoveCurrent()
90 Вызывает FolderToModel.Compact()
```

<a id="sym-1089546"></a>

## UE::Sequencer::FFolderModelStorageExtension::OnRootFolderAdded

Source/Editor/Sequencer/Private/MVVM/FolderModelStorageExtension.cpp, строка 93 · function

```
void UE::Sequencer::FFolderModelStorageExtension::OnRootFolderAdded(UMovieSceneFolder * InFolder)
```

Передаёт управление CreateModelForFolder с аргументами InFolder. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает CreateModelForFolder(InFolder)
```

<a id="sym-1089547"></a>

## UE::Sequencer::FFolderModelStorageExtension::OnRootFolderRemoved

Source/Editor/Sequencer/Private/MVVM/FolderModelStorageExtension.cpp, строка 98 · function

```
void UE::Sequencer::FFolderModelStorageExtension::OnRootFolderRemoved(UMovieSceneFolder * InFolder)
```

AST · строки 98–107

```
100 Объявляет — FObjectKey FolderAsKey(InFolder);
102 Объявляет — TSharedPtr<FFolderModel> Model = FolderToModel.FindRef(FolderAsKey).Pin();
103 Если (Model)
105   Вызывает Model->RemoveFromParent()
```

<a id="sym-1089548"></a>

## UE::Sequencer::FPlaceholderObjectBindingModel::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 34 · prototype

```
UE::Sequencer::FPlaceholderObjectBindingModel::UE_SEQUENCER_DECLARE_CASTABLE(FPlaceholderObjectBindingModel,FViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1089549"></a>

## UE::Sequencer::FPlaceholderObjectBindingModel::FPlaceholderObjectBindingModel

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 36 · function

```
UE::Sequencer::FPlaceholderObjectBindingModel::FPlaceholderObjectBindingModel()
```

AST · строки 36–40

```
37 Инициализирует — : OutlinerChildList(EViewModelListType::Outliner)
39 Вызывает RegisterChildList(&OutlinerChildList)
```

<a id="sym-1089550"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 46 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FPlaceholderObjectBindingModel)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089551"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::FObjectBindingModelStorageExtension

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 48 · function

```
UE::Sequencer::FObjectBindingModelStorageExtension::FObjectBindingModelStorageExtension()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1089552"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::CreateModelForObjectBinding

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 52 · function

```
TSharedPtr<FObjectBindingModel> UE::Sequencer::FObjectBindingModelStorageExtension::CreateModelForObjectBinding(const FMovieSceneBinding & Binding)
```

AST · строки 52–88

```
54 Если (TSharedPtr<FObjectBindingModel> ExistingModel = FindModelForObjectBinding(Binding.GetObjectGuid()))
56   Возвращает ExistingModel
59 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
60 Вызывает check(MovieScene)
62 Объявляет — const FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Binding.GetObjectGuid());
63 Объявляет — const FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(Binding.GetObjectGuid());
65 Объявляет — TSharedPtr<FObjectBindingModel> NewModel;
66 Объявляет — TSharedPtr<FSpawnableModel> SpawnableModel;
67 Объявляет — TSharedPtr<FPossessableModel> PossessableModel;
68 Если (Possessable)
70   Записывает в PossessableModel значение MakeShared<FPossessableModel>(OwnerModel, Binding, *Possessable)
71   Записывает в NewModel значение PossessableModel
73 Иначе
73   Если (Spawnable)
75     Записывает в SpawnableModel значение MakeShared<FSpawnableModel>(OwnerModel, Binding, *Spawnable)
76     Записывает в NewModel значение SpawnableModel
78   Иначе
80     Записывает в NewModel значение MakeShared<FObjectBindingModel>(OwnerModel, Binding)
85 Вызывает ObjectBindingToModel.Add(Binding.GetObjectGuid(), NewModel)
87 Возвращает NewModel
```

<a id="sym-1089553"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::FindModelForObjectBinding

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 90 · function

```
TSharedPtr<FObjectBindingModel> UE::Sequencer::FObjectBindingModelStorageExtension::FindModelForObjectBinding(const FGuid & InObjectBindingID) const
```

AST · строки 90–93

```
92 Возвращает ObjectBindingToModel.FindRef(InObjectBindingID).Pin()
```

<a id="sym-1089554"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::CreatePlaceholderForObjectBinding

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 95 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FObjectBindingModelStorageExtension::CreatePlaceholderForObjectBinding(const FGuid & ObjectID)
```

AST · строки 95–110

```
97 Объявляет — TSharedPtr<FViewModel> Placeholder = FindPlaceholderForObjectBinding(ObjectID);
98 Если (Placeholder)
100   Возвращает Placeholder
103 Объявляет — TSharedPtr<FPlaceholderObjectBindingModel> NewPlaceholder = MakeShared<FPlaceholderObjectBindingModel>();
104 Вызывает ObjectBindingToPlaceholder.Add(ObjectID, NewPlaceholder)
106 Объявляет — FViewModelChildren RootChildren = OwnerModel->GetChildList(EViewModelListType::Outliner);
107 Вызывает RootChildren.AddChild(NewPlaceholder)
109 Возвращает NewPlaceholder
```

<a id="sym-1089555"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::FindPlaceholderForObjectBinding

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 112 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FObjectBindingModelStorageExtension::FindPlaceholderForObjectBinding(const FGuid & InObjectBindingID) const
```

AST · строки 112–115

```
114 Возвращает ObjectBindingToPlaceholder.FindRef(InObjectBindingID).Pin()
```

<a id="sym-1089556"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 117 · function

```
void UE::Sequencer::FObjectBindingModelStorageExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

AST · строки 117–120

```
119 Записывает в OwnerModel значение InWeakOwner->CastThis<FSequenceModel>()
```

<a id="sym-1089557"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 122 · function

```
void UE::Sequencer::FObjectBindingModelStorageExtension::OnReinitialize()
```

AST · строки 122–146

```
124 Вызывает Unlink()
126 Объявляет — UMovieSceneSequence* MovieSceneSequence = OwnerModel->GetSequence();
127 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
128 Если (MovieScene)
130   Вызывает MovieScene->EventHandlers.Link(this)
132   Объявляет — FViewModelChildren RootChildren = OwnerModel->GetChildList(EViewModelListType::Outliner);
134   Перебор — for (const FMovieSceneBinding& Binding : ((const UMovieScene*)MovieScene)->GetBindings())
137     Объявляет — TSharedPtr<FViewModel> Model = GetOrCreateModelForBinding(Binding.GetObjectGuid());
138     Если (!Model->IsConstructed())
140       Вызывает RootChildren.AddChild(Model->GetRoot())
145 Вызывает Compact()
```

<a id="sym-1089558"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::Compact

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 148 · function

```
void UE::Sequencer::FObjectBindingModelStorageExtension::Compact()
```

AST · строки 148–167

```
150 Цикл — for (auto It = ObjectBindingToPlaceholder.CreateIterator(); It; ++It)
152   Если (It.Value().Pin().Get() == nullptr)
154     Вызывает It.RemoveCurrent()
157 Цикл — for (auto It = ObjectBindingToModel.CreateIterator(); It; ++It)
159   Если (It.Value().Pin().Get() == nullptr)
161     Вызывает It.RemoveCurrent()
165 Вызывает ObjectBindingToModel.Compact()
166 Вызывает ObjectBindingToPlaceholder.Compact()
```

<a id="sym-1089559"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::GetOrCreateModelForBinding

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 169 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FObjectBindingModelStorageExtension::GetOrCreateModelForBinding(const FGuid & Binding)
```

AST · строки 169–183

```
171 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
172 Вызывает check(MovieScene)
176 Если (const FMovieSceneBinding* ObjectBinding = MovieScene->FindBinding(Binding))
178   Возвращает GetOrCreateModelForBinding(*ObjectBinding)
182 Возвращает CreatePlaceholderForObjectBinding(Binding)
```

<a id="sym-1089560"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::GetOrCreateModelForBinding

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 185 · function

```
TSharedPtr<FViewModel> UE::Sequencer::FObjectBindingModelStorageExtension::GetOrCreateModelForBinding(const FMovieSceneBinding & Binding)
```

AST · строки 185–222

```
187 Объявляет — TSharedPtr<FObjectBindingModel> ObjectModel = CreateModelForObjectBinding(Binding);
190 Объявляет — FGuid DesiredParent = ObjectModel->GetDesiredParentBinding();
191 Если (DesiredParent.IsValid())
193   Объявляет — TSharedPtr<FViewModel> Parent = GetOrCreateModelForBinding(DesiredParent);
197   Если (Parent->GetParent() == nullptr)
199     Вызывает OwnerModel->GetChildList(EViewModelListType::Outliner).AddChild(Parent)
202   Вызывает Parent->GetChildList(EViewModelListType::Outliner).AddChild(ObjectModel)
205 Объявляет — TSharedPtr<FViewModel> Placeholder = FindPlaceholderForObjectBinding(Binding.GetObjectGuid());
206 Если (Placeholder)
210   Вызывает ObjectBindingToPlaceholder.Remove(Binding.GetObjectGuid())
212   Объявляет — FViewModelChildren PlaceholderChildren = Placeholder->GetChildList(EViewModelListType::Outliner);
213   Объявляет — FViewModelChildren RealChildren = ObjectModel->GetChildList(EViewModelListType::Outliner);
215   Вызывает PlaceholderChildren.MoveChildrenTo(RealChildren)
218   Вызывает Placeholder->RemoveFromParent()
221 Возвращает ObjectModel
```

<a id="sym-1089561"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingAdded

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 224 · function

```
void UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingAdded(const FMovieSceneBinding & Binding)
```

AST · строки 224–233

```
226 Объявляет — TSharedPtr<FViewModel> Model = GetOrCreateModelForBinding(Binding);
228 Если (!Model->IsConstructed())
230   Вызывает OwnerModel->GetChildList(EViewModelListType::Outliner) .AddChild(Model)
```

<a id="sym-1089562"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingRemoved

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 235 · function

```
void UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingRemoved(const FGuid & ObjectBindingID)
```

AST · строки 235–245

```
237 Объявляет — TSharedPtr<FObjectBindingModel> Model = ObjectBindingToModel.FindRef(ObjectBindingID).Pin();
239 Вызывает ObjectBindingToModel.Remove(ObjectBindingID)
241 Если (Model)
243   Вызывает Model->RemoveFromParent()
```

<a id="sym-1089563"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnTrackAddedToBinding

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 247 · function

```
void UE::Sequencer::FObjectBindingModelStorageExtension::OnTrackAddedToBinding(UMovieSceneTrack * Track,const FGuid & ObjectBindingID)
```

AST · строки 247–254

```
249 Объявляет — TSharedPtr<FObjectBindingModel> Model = ObjectBindingToModel.FindRef(ObjectBindingID).Pin();
250 Если (Model && Track && Track->ParentTrack == nullptr)
252   Вызывает Model->AddTrack(Track)
```

<a id="sym-1089564"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnTrackRemovedFromBinding

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 256 · function

```
void UE::Sequencer::FObjectBindingModelStorageExtension::OnTrackRemovedFromBinding(UMovieSceneTrack * Track,const FGuid & ObjectBindingID)
```

AST · строки 256–263

```
258 Объявляет — TSharedPtr<FObjectBindingModel> Model = ObjectBindingToModel.FindRef(ObjectBindingID).Pin();
259 Если (Model)
261   Вызывает Model->RemoveTrack(Track)
```

<a id="sym-1089565"></a>

## UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingParentChanged

Source/Editor/Sequencer/Private/MVVM/ObjectBindingModelStorageExtension.cpp, строка 265 · function

```
void UE::Sequencer::FObjectBindingModelStorageExtension::OnBindingParentChanged(const FGuid & ObjectBindingID,const FGuid & NewParent)
```

AST · строки 265–279

```
267 Объявляет — TSharedPtr<FObjectBindingModel> Model = ObjectBindingToModel.FindRef(ObjectBindingID).Pin();
268 Если (Model)
270   Вызывает Model->SetParentBindingID(NewParent)
272   Объявляет — TSharedPtr<FViewModel> ParentModel = GetOrCreateModelForBinding(NewParent);
273   Если (ParentModel)
275     Вызывает ParentModel->GetChildList(EViewModelListType::Outliner) .AddChild(Model)
```

<a id="sym-1089566"></a>

## UE::Sequencer::FPinEditorExtension::FPinEditorExtension

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.cpp, строка 17 · function

```
UE::Sequencer::FPinEditorExtension::FPinEditorExtension()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-1089567"></a>

## UE::Sequencer::FPinEditorExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.cpp, строка 22 · function

```
void UE::Sequencer::FPinEditorExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

AST · строки 22–26

```
24 Вызывает ensureMsgf(!WeakOwnerModel.Pin().IsValid(), TEXT("This extension was already created!"))
25 Записывает в WeakOwnerModel значение InWeakOwner->CastThisShared<FSequencerEditorViewModel>()
```

<a id="sym-1089568"></a>

## UE::Sequencer::FPinEditorExtension::IsNodePinned

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.cpp, строка 28 · function

```
bool UE::Sequencer::FPinEditorExtension::IsNodePinned(TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension) const
```

AST · строки 28–39

```
30 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerExtension = InWeakOutlinerExtension.Pin();
31 Если (OutlinerExtension.IsValid())
33   Если (TViewModelPtr<IPinnableExtension> PinnableExtension = OutlinerExtension.ImplicitCast())
35     Возвращает PinnableExtension->IsPinned()
38 Возвращает false
```

<a id="sym-1089569"></a>

## UE::Sequencer::FPinEditorExtension::IsNodePinnable

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.cpp, строка 41 · function

```
bool UE::Sequencer::FPinEditorExtension::IsNodePinnable(TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension) const
```

AST · строки 41–49

```
43 Объявляет — TSharedPtr<FViewModel> Item = InWeakOutlinerExtension.Pin();
44 Если (Item)
46   Возвращает Item->GetHierarchicalDepth() == 1
48 Возвращает false
```

<a id="sym-1089570"></a>

## UE::Sequencer::FPinEditorExtension::SetNodePinned

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.cpp, строка 51 · function

```
void UE::Sequencer::FPinEditorExtension::SetNodePinned(TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension,const bool bInIsPinned)
```

AST · строки 51–90

```
53 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "SetNodePinned", "Set Node Pinned"));
55 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = InWeakOutlinerExtension.Pin();
56 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = WeakOwnerModel.Pin();
57 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel ? EditorViewModel->GetSequencerImpl() : nullptr;
59 Если (OutlinerItem && Sequencer)
61   Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = EditorViewModel->GetOutliner();
62   Вызывает Outliner->UnpinAllNodes()
64   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
66   Если (MovieScene->IsReadOnly())
68     Завершает вызов без значения
71   Вызывает MovieScene->Modify()
73   Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
75   Если (OutlinerItem->GetSelectionState() == EOutlinerSelectionState::SelectedDirectly)
78     Перебор — for (FViewModelPtr Node : Sequencer->GetViewModel()->GetSelection()->Outliner)
80       Вызывает PinItem(EditorData, Node, bInIsPinned)
83   Иначе
86     Объявляет — TSharedPtr<FViewModel> Item = OutlinerItem;
87     Вызывает PinItem(EditorData, Item, bInIsPinned)
```

<a id="sym-1089571"></a>

## UE::Sequencer::FPinEditorExtension::PinItem

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.cpp, строка 92 · function

```
void UE::Sequencer::FPinEditorExtension::PinItem(FMovieSceneEditorData & InEditorData,TSharedPtr<FViewModel> InItem,const bool bInIsPinned)
```

AST · строки 92–109

```
94 Объявляет — TSharedPtr<IPinnableExtension> PinnableParent = InItem->FindAncestorOfType<IPinnableExtension>(true);
96 Если (PinnableParent)
98   Вызывает PinnableParent->SetPinned(bInIsPinned)
100   Если (bInIsPinned)
102     Вызывает InEditorData.PinnedNodes.AddUnique(IOutlinerExtension::GetPathName(InItem))
104   Иначе
106     Вызывает InEditorData.PinnedNodes.RemoveSingle(IOutlinerExtension::GetPathName(InItem))
```

<a id="sym-1089572"></a>

## UE::Sequencer::FPinEditorExtension::FPinEditorExtension

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.h, строка 27 · prototype

```
FPinEditorExtension UE::Sequencer::FPinEditorExtension::FPinEditorExtension()
```

Реализация для этой записи пока не установлена.

<a id="sym-1089573"></a>

## UE::Sequencer::FPinEditorExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.h, строка 30 · prototype

```
void UE::Sequencer::FPinEditorExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089567)

Комментарий исходника

```
Called when the extension is created on a data model.
```

<a id="sym-1089574"></a>

## UE::Sequencer::FPinEditorExtension::IsNodePinned

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.h, строка 33 · prototype

```
bool UE::Sequencer::FPinEditorExtension::IsNodePinned(TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089568)

Комментарий исходника

```
Returns whether a given item is pinned.
```

<a id="sym-1089575"></a>

## UE::Sequencer::FPinEditorExtension::IsNodePinnable

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.h, строка 36 · prototype

```
bool UE::Sequencer::FPinEditorExtension::IsNodePinnable(TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089569)

Комментарий исходника

```
Returns whether or not this item is at the top of the hierarchy.
```

<a id="sym-1089576"></a>

## UE::Sequencer::FPinEditorExtension::SetNodePinned

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.h, строка 44 · prototype

```
void UE::Sequencer::FPinEditorExtension::SetNodePinned(TWeakViewModelPtr<IOutlinerExtension> InWeakOutlinerExtension,const bool bInIsPinned)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089570)

Комментарий исходника

```
Modifies an item and it's child items to be pinned.
This operation applies to all selected items if the modified item is selected.
@param bInIsPinned - Pin state to set the item to
@param InWeakOutlinerExtension - Item to pin
```

<a id="sym-1089577"></a>

## UE::Sequencer::FPinEditorExtension::PinItem

Source/Editor/Sequencer/Private/MVVM/PinEditorExtension.h, строка 49 · prototype

```
void UE::Sequencer::FPinEditorExtension::PinItem(FMovieSceneEditorData & InEditorData,TSharedPtr<FViewModel> InItem,const bool bInIsPinned)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089571)

Комментарий исходника

```
Helper function for modifying the pin state of individual items
```

<a id="sym-1089578"></a>

## UE::Sequencer::SectionModelStorage::GetSequencerCoreModule

Source/Editor/Sequencer/Private/MVVM/SectionModelStorageExtension.cpp, строка 19 · function

```
ISequencerCoreModule & UE::Sequencer::SectionModelStorage::GetSequencerCoreModule()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static ISequencerCoreModule* Module = &FModuleManager::Get().LoadModuleChecked<ISequencerCoreModule>("SequencerCore");
22 Возвращает *Module
```

<a id="sym-1089579"></a>

## UE::Sequencer::FSectionModelStorageExtension::FSectionModelStorageExtension

Source/Editor/Sequencer/Private/MVVM/SectionModelStorageExtension.cpp, строка 27 · function

```
UE::Sequencer::FSectionModelStorageExtension::FSectionModelStorageExtension()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1089580"></a>

## UE::Sequencer::FSectionModelStorageExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/SectionModelStorageExtension.cpp, строка 31 · function

```
void UE::Sequencer::FSectionModelStorageExtension::OnCreated(TSharedRef<FViewModel> InOwner)
```

Выполняет присваивание WeakOwner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в WeakOwner значение InOwner
```

<a id="sym-1089581"></a>

## UE::Sequencer::FSectionModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Private/MVVM/SectionModelStorageExtension.cpp, строка 36 · function

```
void UE::Sequencer::FSectionModelStorageExtension::OnReinitialize()
```

AST · строки 36–46

```
38 Цикл — for (auto It = SectionToModel.CreateIterator(); It; ++It)
40   Если (It.Key().ResolveObjectPtr() == nullptr || It.Value().Pin().Get() == nullptr)
42     Вызывает It.RemoveCurrent()
45 Вызывает SectionToModel.Compact()
```

<a id="sym-1089582"></a>

## UE::Sequencer::FSectionModelStorageExtension::CreateModelForSection

Source/Editor/Sequencer/Private/MVVM/SectionModelStorageExtension.cpp, строка 48 · function

```
TSharedPtr<FSectionModel> UE::Sequencer::FSectionModelStorageExtension::CreateModelForSection(UMovieSceneSection * InSection,TSharedRef<ISequencerSection> SectionInterface)
```

AST · строки 48–77

```
50 Объявляет — FObjectKey SectionAsKey(InSection);
51 Если (TSharedPtr<FSectionModel> Existing = SectionToModel.FindRef(SectionAsKey).Pin())
53   Возвращает Existing
56 Объявляет — TSharedPtr<FSectionModel> SectionModel;
58 Если (TSharedPtr<FViewModel> ViewModel = SectionModelStorage::GetSequencerCoreModule().FactoryNewModel(InSection))
60   Записывает в SectionModel значение ViewModel->CastThisShared<FSectionModel>()
61   Вызывает ensureMsgf(SectionModel, TEXT("Section model type for Section Object was not an FSectionModel! %s (type: %s)"), *InSection->GetPathName(), *InSection->GetClass()->GetName())
64 Если (!SectionModel)
66   Записывает в SectionModel значение MakeShared<FSectionModel>()
67   Вызывает SectionModel->InitializeObject(InSection)
70 Вызывает SectionModel->InitializeSection(SectionInterface)
72 Вызывает SectionToModel.Add(SectionAsKey, SectionModel)
74 Вызывает NotifyDecorationEditors(InSection)
76 Возвращает SectionModel
```

<a id="sym-1089583"></a>

## UE::Sequencer::FSectionModelStorageExtension::FindModelForSection

Source/Editor/Sequencer/Private/MVVM/SectionModelStorageExtension.cpp, строка 79 · function

```
TSharedPtr<FSectionModel> UE::Sequencer::FSectionModelStorageExtension::FindModelForSection(const UMovieSceneSection * InSection) const
```

AST · строки 79–83

```
81 Объявляет — FObjectKey SectionAsKey(InSection);
82 Возвращает SectionToModel.FindRef(SectionAsKey).Pin()
```

<a id="sym-1089584"></a>

## UE::Sequencer::FSectionModelStorageExtension::NotifyDecorationEditors

Source/Editor/Sequencer/Private/MVVM/SectionModelStorageExtension.cpp, строка 85 · function

```
void UE::Sequencer::FSectionModelStorageExtension::NotifyDecorationEditors(UMovieSceneSection * InSection)
```

AST · строки 85–121

```
87 Если (!InSection)
89   Завершает вызов без значения
92 Объявляет — TSharedPtr<FViewModel> Owner = WeakOwner.Pin();
93 Если (!Owner)
95   Завершает вызов без значения
98 Объявляет — FSequenceModel* SequenceModel = Owner->CastThis<FSequenceModel>();
99 Если (!SequenceModel)
101   Завершает вызов без значения
104 Объявляет — TWeakPtr<ISequencer> WeakSequencer = SequenceModel->GetSequencer();
105 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
106 Если (!SequencerPtr)
108   Завершает вызов без значения
111 Перебор — for (TObjectPtr<UObject> Decoration : InSection->GetDecorations())
113   Если (Decoration)
115     Если (ISequencerDecorationEditor* Editor = SequencerPtr->FindDecorationEditor(Decoration->GetClass()))
117       Вызывает Editor->OnSectionInterfaceCreated(*InSection, *Decoration, WeakSequencer)
```

<a id="sym-1089585"></a>

## UE::Sequencer::FKeySelection::Deselect

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 20 · function

```
void UE::Sequencer::FKeySelection::Deselect(FKeyHandle InKey)
```

AST · строки 20–25

```
22 Вызывает SequencerHelpers::RemoveDuplicateKeys(*this, MakeArrayView(&InKey, 1))
24 Вызывает TUniqueFragmentSelectionSet<FKeyHandle, FChannelModel>::Deselect(InKey)
```

<a id="sym-1089586"></a>

## UE::Sequencer::FKeySelection::Empty

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 27 · function

```
void UE::Sequencer::FKeySelection::Empty()
```

AST · строки 27–32

```
29 Вызывает SequencerHelpers::RemoveDuplicateKeys(*this, MakeArrayView(GetSelected().Array()))
31 Вызывает TUniqueFragmentSelectionSet<FKeyHandle, FChannelModel>::Empty()
```

<a id="sym-1089587"></a>

## UE::Sequencer::FTrackAreaSelection::OnSelectItem

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 34 · function

```
bool UE::Sequencer::FTrackAreaSelection::OnSelectItem(const FWeakViewModelPtr & WeakViewModel)
```

AST · строки 34–48

```
36 Если (TSharedPtr<FViewModel> ViewModel = WeakViewModel.Pin())
38   Объявляет — ISelectableExtension* Selectable = ViewModel->CastThis<ISelectableExtension>();
39   Если (Selectable && Selectable->IsSelectable() == ESelectionIntent::Never)
41     Возвращает false
44   Возвращает true
47 Возвращает false
```

<a id="sym-1089588"></a>

## UE::Sequencer::FSequencerSelection::FSequencerSelection

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 50 · function

```
UE::Sequencer::FSequencerSelection::FSequencerSelection()
```

AST · строки 50–56

```
52 Вызывает AddSelectionSet(&Outliner)
53 Вызывает AddSelectionSet(&TrackArea)
54 Вызывает AddSelectionSet(&KeySelection)
55 Вызывает AddSelectionSet(&MarkedFrames)
```

<a id="sym-1089589"></a>

## UE::Sequencer::FSequencerSelection::Initialize

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 58 · function

```
void UE::Sequencer::FSequencerSelection::Initialize(TViewModelPtr<FEditorViewModel> InViewModel)
```

AST · строки 58–66

```
60 Объявляет — FViewModelPtr RootModel = InViewModel->GetRootModel();
61 Если (RootModel)
63   Объявляет — FSimpleMulticastDelegate& HierarchyChanged = RootModel->GetSharedData()->SubscribeToHierarchyChanged(RootModel);
64   Вызывает HierarchyChanged.AddSP(this, &FSequencerSelection::OnHierarchyChanged)
```

<a id="sym-1089590"></a>

## UE::Sequencer::FSequencerSelection::Empty

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 68 · function

```
void UE::Sequencer::FSequencerSelection::Empty()
```

AST · строки 68–76

```
70 Объявляет — FSelectionEventSuppressor EventSuppressor = SuppressEvents();
72 Вызывает Outliner.Empty()
73 Вызывает TrackArea.Empty()
74 Вызывает KeySelection.Empty()
75 Вызывает MarkedFrames.Empty()
```

<a id="sym-1089591"></a>

## UE::Sequencer::FSequencerSelection::PreSelectionSetChangeEvent

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 78 · function

```
void UE::Sequencer::FSequencerSelection::PreSelectionSetChangeEvent(FSelectionBase * InSelectionSet)
```

AST · строки 78–89

```
80 Если (InSelectionSet == &Outliner)
83   Если (!TrackArea.HasPendingChanges() && !KeySelection.HasPendingChanges())
85     Вызывает TrackArea.Empty()
86     Вызывает KeySelection.Empty()
```

<a id="sym-1089592"></a>

## UE::Sequencer::FSequencerSelection::PreBroadcastChangeEvent

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 91 · function

```
void UE::Sequencer::FSequencerSelection::PreBroadcastChangeEvent()
```

AST · строки 91–214

```
96 Перебор — for (TWeakViewModelPtr<IOutlinerExtension> WeakOldNode : NodesWithKeysOrSections)
98   Объявляет — TViewModelPtr<IOutlinerExtension> OldNode = WeakOldNode.Pin();
99   Если (OldNode)
101     Вызывает OldNode->ToggleSelectionState(EOutlinerSelectionState::HasSelectedKeys | EOutlinerSelectionState::HasSelectedTrackAreaItems, false)
103     Записывает в OldNode значение OldNode.AsModel()->FindAncestorOfType<IOutlinerExtension>()
104     Цикл с условием — while (OldNode)
106       Вызывает OldNode->ToggleSelectionState(EOutlinerSelectionState::DescendentHasSelectedTrackAreaItems | EOutlinerSelectionState::DescendentHasSelectedKeys, false)
107       Записывает в OldNode значение OldNode.AsModel()->FindAncestorOfType<IOutlinerExtension>()
113 Вызывает NodesWithKeysOrSections.Reset()
116 Перебор — for (FViewModelPtr TrackAreaModel : TrackArea)
118   Объявляет — TViewModelPtr<IOutlinerExtension> ParentOutlinerNode = TrackAreaModel->FindAncestorOfType<IOutlinerExtension>();
119   Если (ParentOutlinerNode)
121     Вызывает ParentOutlinerNode->ToggleSelectionState(EOutlinerSelectionState::HasSelectedTrackAreaItems, true)
122     Вызывает NodesWithKeysOrSections.Add(ParentOutlinerNode)
124     Записывает в ParentOutlinerNode значение ParentOutlinerNode.AsModel()->FindAncestorOfType<IOutlinerExtension>()
125     Цикл с условием — while (ParentOutlinerNode)
127       Вызывает ParentOutlinerNode->ToggleSelectionState(EOutlinerSelectionState::DescendentHasSelectedTrackAreaItems, true)
128       Записывает в ParentOutlinerNode значение ParentOutlinerNode.AsModel()->FindAncestorOfType<IOutlinerExtension>()
136 Объявляет — TSet<TViewModelPtr<FChannelModel>> Channels;
137 Перебор — for (const FKeyHandle& Key : KeySelection)
139   Если (TViewModelPtr<FChannelModel> Channel = KeySelection.GetModelForKey(Key))
141     Вызывает Channels.Add(Channel)
145 Объявляет — TSet<TViewModelPtr<IOutlinerExtension>> ParentOutlinerNodes;
146 Вызывает ParentOutlinerNodes.Reserve(Channels.Num())
147 Перебор — for (const TViewModelPtr<FChannelModel>& Channel : Channels)
149   Если (TViewModelPtr<IOutlinerExtension> ParentOutlinerNode = Channel ? Channel->GetLinkedOutlinerItem() : nullptr)
151     Вызывает ParentOutlinerNodes.Add(ParentOutlinerNode)
155 Вызывает NodesWithKeysOrSections.Reserve(NodesWithKeysOrSections.Num() + ParentOutlinerNodes.Num())
156 Перебор — for (TViewModelPtr<IOutlinerExtension> ParentOutlinerNode: ParentOutlinerNodes)
158   Вызывает ParentOutlinerNode->ToggleSelectionState(EOutlinerSelectionState::HasSelectedKeys, true)
159   Вызывает NodesWithKeysOrSections.Add(ParentOutlinerNode)
161   Записывает в ParentOutlinerNode значение ParentOutlinerNode.AsModel()->FindAncestorOfType<IOutlinerExtension>()
162   Цикл с условием — while (ParentOutlinerNode)
164     Вызывает ParentOutlinerNode->ToggleSelectionState(EOutlinerSelectionState::DescendentHasSelectedKeys, true)
165     Записывает в ParentOutlinerNode значение ParentOutlinerNode.AsModel()->FindAncestorOfType<IOutlinerExtension>()
170 Объявляет — FSelectionEventSuppressor EventSuppressor = SuppressEvents();
171 Объявляет — FOutlinerSelection OutlinerCopy = Outliner;
174 Перебор — for (TViewModelPtr<IOutlinerExtension> OutlinerItem : Outliner)
176   Объявляет — bool bFound = false;
177   Объявляет — bool bAnyIndirectSelection = false;
179   Объявляет — const TSet<TViewModelPtr<IObjectBindingExtension>> ObjectBindingAncestors = OutlinerItem.AsModel()->GetAncestorsOfType<IObjectBindingExtension>(true).Populate<TSet>();
182   Перебор — for (TViewModelPtr<IOutlinerExtension> IndirectItem : IterateIndirectOutlinerSelection())
184     Записывает в bAnyIndirectSelection значение true
186     Если (IndirectItem == OutlinerItem)
188       Записывает в bFound значение true
189       Выходит из ближайшего цикла или switch — break;
192     Перебор — for (TViewModelPtr<IObjectBindingExtension> IndirectObjectBindingItem : IndirectItem.AsModel()->GetAncestorsOfType<IObjectBindingExtension>(true))
194       Если (ObjectBindingAncestors.Contains(IndirectObjectBindingItem))
196         Записывает в bFound значение true
197         Выходит из ближайшего цикла или switch — break;
201     Если (bFound)
203       Выходит из ближайшего цикла или switch — break;
207   Если (bAnyIndirectSelection && !bFound)
209     Вызывает OutlinerCopy.Deselect(OutlinerItem)
213 Записывает в Outliner значение OutlinerCopy
```

<a id="sym-1089593"></a>

## UE::Sequencer::FSequencerSelection::IterateIndirectOutlinerSelection

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 216 · function

```
FIndirectOutlinerSelectionIterator UE::Sequencer::FSequencerSelection::IterateIndirectOutlinerSelection() const
```

AST · строки 216–219

```
218 Возвращает FIndirectOutlinerSelectionIterator{ &NodesWithKeysOrSections }
```

<a id="sym-1089594"></a>

## UE::Sequencer::FSequencerSelection::GetBoundObjectsGuids

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 221 · function

```
TSet<FGuid> UE::Sequencer::FSequencerSelection::GetBoundObjectsGuids()
```

AST · строки 221–251

```
223 Объявляет — TSet<FGuid> OutGuids;
225 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakModel : NodesWithKeysOrSections)
227   Объявляет — FViewModelPtr Model = WeakModel.Pin();
228   Если (Model)
230     Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBinding = Model->FindAncestorOfType<IObjectBindingExtension>(true);
231     Если (ObjectBinding)
233       Вызывает OutGuids.Add(ObjectBinding->GetObjectGuid())
238 Если (OutGuids.IsEmpty())
240   Перебор — for (FViewModelPtr Model : Outliner)
242     Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBinding = Model->FindAncestorOfType<IObjectBindingExtension>(true);
243     Если (ObjectBinding)
245       Вызывает OutGuids.Add(ObjectBinding->GetObjectGuid())
250 Возвращает OutGuids
```

<a id="sym-1089595"></a>

## UE::Sequencer::FSequencerSelection::GetSelectedSections

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 253 · function

```
TSet<UMovieSceneSection * > UE::Sequencer::FSequencerSelection::GetSelectedSections() const
```

AST · строки 253–267

```
255 Объявляет — TSet<UMovieSceneSection*> SelectedSections;
256 Вызывает SelectedSections.Reserve(TrackArea.Num())
258 Перебор — for (TViewModelPtr<FSectionModel> Model : TrackArea.Filter<FSectionModel>())
260   Если (UMovieSceneSection* Section = Model->GetSection())
262     Вызывает SelectedSections.Add(Section)
266 Возвращает SelectedSections
```

<a id="sym-1089596"></a>

## UE::Sequencer::FSequencerSelection::GetSelectedTracks

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 269 · function

```
TSet<UMovieSceneTrack * > UE::Sequencer::FSequencerSelection::GetSelectedTracks() const
```

AST · строки 269–291

```
271 Объявляет — TSet<UMovieSceneTrack*> SelectedTracks;
272 Вызывает SelectedTracks.Reserve(TrackArea.Num())
274 Перебор — for (TViewModelPtr<ITrackExtension> TrackExtension : Outliner.Filter<ITrackExtension>())
276   Если (UMovieSceneTrack* Track = TrackExtension->GetTrack())
278     Вызывает SelectedTracks.Add(Track)
282 Перебор — for (TViewModelPtr<ITrackRowExtension> TrackRowExtension : Outliner.Filter<ITrackRowExtension>())
284   Если (UMovieSceneTrack* Track = TrackRowExtension->GetParentTrack())
286     Вызывает SelectedTracks.Add(Track)
290 Возвращает SelectedTracks
```

<a id="sym-1089597"></a>

## UE::Sequencer::FSequencerSelection::GetSelectedTrackRows

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 293 · function

```
TSet<TPair<UMovieSceneTrack *,int32>> UE::Sequencer::FSequencerSelection::GetSelectedTrackRows() const
```

AST · строки 293–332

```
295 Объявляет — TSet<TPair<UMovieSceneTrack*, int32>> SelectedTrackRows;
296 Вызывает SelectedTrackRows.Reserve(TrackArea.Num())
300 Перебор — for (TViewModelPtr<ITrackRowExtension> TrackRowExtension : Outliner.Filter<ITrackRowExtension>())
302   Если (UMovieSceneTrack* Track = TrackRowExtension->GetParentTrack())
304     Вызывает SelectedTrackRows.Add(TPair<UMovieSceneTrack*, int32>(Track, TrackRowExtension->GetRowIndex()))
308 Перебор — for (TViewModelPtr<ITrackExtension> TrackExtension : Outliner.Filter<ITrackExtension>())
310   Если (UMovieSceneTrack* Track = TrackExtension->GetTrack())
312     Если (Track->SupportsMultipleRows() && Track->GetMaxRowIndex() == 0)
314       Вызывает SelectedTrackRows.Add(TPair<UMovieSceneTrack*, int32>(Track, 0))
319 Объявляет — TSet<UMovieSceneSection*> SelectedSections = GetSelectedSections();
320 Перебор — for (UMovieSceneSection* Section : SelectedSections)
322   Если (UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>())
324     Если (Track->SupportsMultipleRows())
326       Вызывает SelectedTrackRows.Add(TPair<UMovieSceneTrack*, int32>(Track, Section->GetRowIndex()))
331 Возвращает SelectedTrackRows
```

<a id="sym-1089598"></a>

## UE::Sequencer::FSequencerSelection::OnHierarchyChanged

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 335 · function

```
void UE::Sequencer::FSequencerSelection::OnHierarchyChanged()
```

Передаёт управление RevalidateSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 335–345

```
344 Вызывает RevalidateSelection()
```

<a id="sym-1089599"></a>

## UE::Sequencer::FSequencerSelection::RevalidateSelection

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 347 · function

```
void UE::Sequencer::FSequencerSelection::RevalidateSelection()
```

AST · строки 347–372

```
349 Объявляет — FSelectionEventSuppressor EventSuppressor = SuppressEvents();
351 Вызывает KeySelection.RemoveByPredicate( [this](FKeyHandle Key) { TViewModelPtr<FChannelModel> Channel = this->KeySelection.GetModelForKey(Key); return !Channel || Channel->GetSection() == nullptr; } )
359 Вызывает TrackArea.RemoveByPredicate( [this](const FWeakViewModelPtr& Key) { return Key.Pin() == nullptr; } )
366 Вызывает Outliner.RemoveByPredicate( [this](const TWeakViewModelPtr<IOutlinerExtension>& Key) { return Key.Pin() == nullptr; } )
```

<a id="sym-1089600"></a>

## UE::Sequencer::FSequencerSelection::RevalidateSelection::__anonce87f0eb0102

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 353 · function

```
UE::Sequencer::FSequencerSelection::RevalidateSelection::__anonce87f0eb0102(FKeyHandle Key)
```

Лямбда AST · строки 353–356

```
352 Захват лямбды — [this]
354 Объявляет — TViewModelPtr<FChannelModel> Channel = this->KeySelection.GetModelForKey(Key);
355 Возвращает !Channel || Channel->GetSection() == nullptr
```

<a id="sym-1089601"></a>

## UE::Sequencer::FSequencerSelection::RevalidateSelection::__anonce87f0eb0202

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 361 · function

```
UE::Sequencer::FSequencerSelection::RevalidateSelection::__anonce87f0eb0202(const FWeakViewModelPtr& Key)
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [this]
362 Возвращает Key.Pin() == nullptr
```

<a id="sym-1089602"></a>

## UE::Sequencer::FSequencerSelection::RevalidateSelection::__anonce87f0eb0302

Source/Editor/Sequencer/Private/MVVM/Selection.cpp, строка 368 · function

```
UE::Sequencer::FSequencerSelection::RevalidateSelection::__anonce87f0eb0302(const TWeakViewModelPtr<IOutlinerExtension>& Key)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [this]
369 Возвращает Key.Pin() == nullptr
```

<a id="sym-1089603"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 50 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FBindingLifetimeOverlayModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

Комментарий исходника

```
Model types
```

<a id="sym-1089604"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 51 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FCategoryGroupModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089605"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 52 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FCategoryModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089606"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 53 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FChannelGroupModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089607"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 54 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FChannelGroupOutlinerModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089608"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 55 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FChannelModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089609"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 56 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FFolderModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089610"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 57 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FLayerBarModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089611"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 58 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FOutlinerItemModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089612"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 59 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FEvaluableOutlinerItemModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089613"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 60 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FObjectBindingModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089614"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 61 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FPossessableModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089615"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 62 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSectionModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089616"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 63 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSequenceModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089617"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 64 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSpawnableModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089618"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 65 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FTrackModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089619"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 66 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FTrackRowModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089620"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 69 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITrackExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

Комментарий исходника

```
Interface types
```

<a id="sym-1089621"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 70 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITrackRowExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089622"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 71 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ISectionOwnerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089623"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 72 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITopLevelChannelHolderExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089624"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 73 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IConditionableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089625"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 74 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IClockExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089626"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 75 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ISectionDragOwnerExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089627"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 78 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSequencerEditorViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

Комментарий исходника

```
View model types
```

<a id="sym-1089628"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 79 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSequencerOutlinerViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089629"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 80 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FSequencerTrackAreaViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089630"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 83 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FCurveEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

Комментарий исходника

```
Extension types
```

<a id="sym-1089631"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 85 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FCurveEditorIntegrationExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089632"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 87 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FFolderModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089633"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 88 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FObjectBindingModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089634"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 89 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FPinEditorExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089635"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 90 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FDecorationModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089636"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 91 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FSectionModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089637"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 92 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FTrackModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089638"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 93 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FTrackRowModelStorageExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089639"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 94 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ICurveEditorTreeItemExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089640"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 95 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IObjectBindingExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089641"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 96 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ISnappableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089642"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 97 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(ITimeDomainExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089643"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 98 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(IBindingLifetimeExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089644"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 99 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FOutlinerCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089645"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/SequencerViewModelTypeIDs.cpp, строка 100 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FConditionStateCacheExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089646"></a>

## UE::Sequencer::FTrackModelStorageExtension::FTrackModelStorageExtension

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 16 · function

```
UE::Sequencer::FTrackModelStorageExtension::FTrackModelStorageExtension(const TArray<FOnCreateTrackModel> & InTrackModelCreators)
```

AST · строки 16–19

```
17 Инициализирует — : TrackModelCreators(InTrackModelCreators)
18 Пустое тело функции.
```

<a id="sym-1089647"></a>

## UE::Sequencer::FTrackModelStorageExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 21 · function

```
void UE::Sequencer::FTrackModelStorageExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

AST · строки 21–25

```
23 Записывает в OwnerModel значение InWeakOwner->CastThis<FSequenceModel>()
24 Вызывает ensure(OwnerModel)
```

<a id="sym-1089648"></a>

## UE::Sequencer::FTrackModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 27 · function

```
void UE::Sequencer::FTrackModelStorageExtension::OnReinitialize()
```

AST · строки 27–73

```
29 Вызывает Unlink()
31 Объявляет — UMovieSceneSequence* MovieSceneSequence = OwnerModel->GetSequence();
32 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
33 Если (MovieScene)
35   Вызывает MovieScene->EventHandlers.Link(this)
37   Объявляет — TSet<UMovieSceneTrack*> TracksInFolders;
39   Объявляет — TArray<UMovieSceneFolder*> AllFolders;
40   Вызывает GetMovieSceneFoldersRecursive(MovieScene->GetRootFolders(), AllFolders)
41   Перебор — for (UMovieSceneFolder* Folder : AllFolders)
43     Перебор — for (UMovieSceneTrack* Track : Folder->GetChildTracks())
45       Вызывает TracksInFolders.Add(Track)
49   Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
51     Если (!TracksInFolders.Contains(Track))
53       Вызывает OnTrackAdded(Track)
56   Если (UMovieSceneTrack* Track = MovieScene->GetCameraCutTrack())
58     Если (!TracksInFolders.Contains(Track))
60       Вызывает OnTrackAdded(Track)
65 Цикл — for (auto It = TrackToModel.CreateIterator(); It; ++It)
67   Если (It.Key().ResolveObjectPtr() == nullptr || It.Value().Pin().Get() == nullptr)
69     Вызывает It.RemoveCurrent()
72 Вызывает TrackToModel.Compact()
```

<a id="sym-1089649"></a>

## UE::Sequencer::FTrackModelStorageExtension::CreateModelForTrack

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 75 · function

```
TSharedPtr<FTrackModel> UE::Sequencer::FTrackModelStorageExtension::CreateModelForTrack(UMovieSceneTrack * InTrack,TSharedPtr<FViewModel> DesiredParent)
```

AST · строки 75–124

```
77 Если (!DesiredParent)
79   Записывает в DesiredParent значение OwnerModel->AsShared()
82 Объявляет — TOptional<FViewModelChildren> Children = DesiredParent->GetChildList(EViewModelListType::Outliner);
83 Вызывает ensureMsgf(Children.IsSet(), TEXT("Attempting to create a folder within something that is not able to contain outliner items"))
85 Объявляет — FObjectKey TrackAsKey(InTrack);
87 Объявляет — TSharedPtr<FTrackModel> TrackModel = TrackToModel.FindRef(TrackAsKey).Pin().ImplicitCast();
88 Если (TrackModel)
91   Если (Children.IsSet())
93     Вызывает Children->AddChild(TrackModel)
96   Возвращает TrackModel
100 Перебор — for (const FOnCreateTrackModel& Delegate : TrackModelCreators)
102   Записывает в TrackModel значение Delegate.Execute(InTrack)
103   Если (TrackModel.IsValid())
105     Выходит из ближайшего цикла или switch — break;
109 Если (!TrackModel.IsValid())
111   Записывает в TrackModel значение MakeShared<FTrackModel>(InTrack)
116 Вызывает TrackToModel.Add(TrackAsKey, TrackModel)
118 Если (Children.IsSet())
120   Вызывает Children->AddChild(TrackModel)
123 Возвращает TrackModel
```

<a id="sym-1089650"></a>

## UE::Sequencer::FTrackModelStorageExtension::FindModelForTrack

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 126 · function

```
TSharedPtr<FTrackModel> UE::Sequencer::FTrackModelStorageExtension::FindModelForTrack(UMovieSceneTrack * InTrack) const
```

AST · строки 126–132

```
128 Объявляет — FObjectKey TrackAsKey(InTrack);
129 Объявляет — TWeakViewModelPtr<ITrackExtension> WeakModel = TrackToModel.FindRef(TrackAsKey);
130 Объявляет — TViewModelPtr<ITrackExtension> Model = WeakModel.Pin();
131 Возвращает Model.ImplicitCast()
```

<a id="sym-1089651"></a>

## UE::Sequencer::FTrackModelStorageExtension::FindTrackExtensionForTrack

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 134 · function

```
TViewModelPtr<ITrackExtension> UE::Sequencer::FTrackModelStorageExtension::FindTrackExtensionForTrack(UMovieSceneTrack * InTrack) const
```

AST · строки 134–138

```
136 Объявляет — FObjectKey TrackAsKey(InTrack);
137 Возвращает TrackToModel.FindRef(TrackAsKey).Pin()
```

<a id="sym-1089652"></a>

## UE::Sequencer::FTrackModelStorageExtension::RegisterTrackExtensionForTrack

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 140 · function

```
void UE::Sequencer::FTrackModelStorageExtension::RegisterTrackExtensionForTrack(UMovieSceneTrack * InTrack,TViewModelPtr<ITrackExtension> InModel)
```

AST · строки 140–144

```
142 Объявляет — FObjectKey TrackAsKey(InTrack);
143 Вызывает TrackToModel.Add(TrackAsKey, InModel)
```

<a id="sym-1089653"></a>

## UE::Sequencer::FTrackModelStorageExtension::OnTrackAdded

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 146 · function

```
void UE::Sequencer::FTrackModelStorageExtension::OnTrackAdded(UMovieSceneTrack * InTrack)
```

Передаёт управление CreateModelForTrack с аргументами InTrack. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает CreateModelForTrack(InTrack)
```

<a id="sym-1089654"></a>

## UE::Sequencer::FTrackModelStorageExtension::OnTrackRemoved

Source/Editor/Sequencer/Private/MVVM/TrackModelStorageExtension.cpp, строка 151 · function

```
void UE::Sequencer::FTrackModelStorageExtension::OnTrackRemoved(UMovieSceneTrack * InTrack)
```

AST · строки 151–164

```
153 Объявляет — FObjectKey TrackAsKey(InTrack);
155 Если (TViewModelPtr<ITrackExtension> Model = TrackToModel.FindRef(TrackAsKey).Pin())
157   Если (TSharedPtr<FViewModel> ViewModel = Model.AsModel())
159     Вызывает ViewModel->RemoveFromParent()
163 Вызывает TrackToModel.Remove(TrackAsKey)
```

<a id="sym-1089655"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::FTrackRowModelStorageExtension

Source/Editor/Sequencer/Private/MVVM/TrackRowModelStorageExtension.cpp, строка 20 · function

```
UE::Sequencer::FTrackRowModelStorageExtension::FTrackRowModelStorageExtension()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1089656"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::OnCreated

Source/Editor/Sequencer/Private/MVVM/TrackRowModelStorageExtension.cpp, строка 24 · function

```
void UE::Sequencer::FTrackRowModelStorageExtension::OnCreated(TSharedRef<FViewModel> InWeakOwner)
```

AST · строки 24–27

```
26 Записывает в OwnerModel значение InWeakOwner->CastThis<FSequenceModel>()
```

<a id="sym-1089657"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::OnReinitialize

Source/Editor/Sequencer/Private/MVVM/TrackRowModelStorageExtension.cpp, строка 29 · function

```
void UE::Sequencer::FTrackRowModelStorageExtension::OnReinitialize()
```

AST · строки 29–39

```
31 Цикл — for (auto It = TrackToModel.CreateIterator(); It; ++It)
33   Если (It.Key().Key.ResolveObjectPtr() == nullptr || It.Value().Pin().Get() == nullptr)
35     Вызывает It.RemoveCurrent()
38 Вызывает TrackToModel.Compact()
```

<a id="sym-1089658"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::CreateModelForTrackRow

Source/Editor/Sequencer/Private/MVVM/TrackRowModelStorageExtension.cpp, строка 41 · function

```
TSharedPtr<FTrackRowModel> UE::Sequencer::FTrackRowModelStorageExtension::CreateModelForTrackRow(UMovieSceneTrack * InTrack,int32 InRowIndex,TSharedPtr<FViewModel> DesiredParent)
```

AST · строки 41–69

```
43 Объявляет — KeyType Key{ FObjectKey(InTrack), InRowIndex };
44 Если (TSharedPtr<FTrackRowModel> Existing = TrackToModel.FindRef(Key).Pin())
46   Возвращает Existing
49 Объявляет — TSharedPtr<FTrackRowModel> NewModel = MakeShared<FTrackRowModel>(InTrack, InRowIndex);
53 Вызывает TrackToModel.Add(Key, NewModel)
55 Если (!DesiredParent)
57   Записывает в DesiredParent значение OwnerModel->AsShared()
60 Объявляет — TOptional<FViewModelChildren> Children = DesiredParent->GetChildList(EViewModelListType::Outliner);
61 Если (ensureMsgf(Children.IsSet(), TEXT("Attempting to create a folder within something that is not able to contain outliner items")))
63   Вызывает Children->AddChild(NewModel)
66 Вызывает NewModel->Initialize()
68 Возвращает NewModel
```

<a id="sym-1089659"></a>

## UE::Sequencer::FTrackRowModelStorageExtension::FindModelForTrackRow

Source/Editor/Sequencer/Private/MVVM/TrackRowModelStorageExtension.cpp, строка 71 · function

```
TSharedPtr<FTrackRowModel> UE::Sequencer::FTrackRowModelStorageExtension::FindModelForTrackRow(UMovieSceneTrack * InTrack,int32 InRowIndex) const
```

AST · строки 71–75

```
73 Объявляет — KeyType Key{ FObjectKey(InTrack), InRowIndex };
74 Возвращает TrackToModel.FindRef(Key).Pin()
```

<a id="sym-1089660"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::FBindingLifetimeOverlayModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/BindingLifetimeOverlayModel.cpp, строка 27 · function

```
UE::Sequencer::FBindingLifetimeOverlayModel::FBindingLifetimeOverlayModel(TWeakPtr<FViewModel> LayerRoot,TWeakPtr<FSequencerEditorViewModel> InEditorViewModel,TViewModelPtr<IBindingLifetimeExtension> InBindingLifetimeTrack)
```

AST · строки 27–33

```
30 Инициализирует — : WeakEditorViewModel(InEditorViewModel) , BindingLifetimeTrack(InBindingLifetimeTrack)
32 Пустое тело функции.
```

<a id="sym-1089661"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::~FBindingLifetimeOverlayModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/BindingLifetimeOverlayModel.cpp, строка 35 · function

```
UE::Sequencer::FBindingLifetimeOverlayModel::~FBindingLifetimeOverlayModel()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1089662"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::CreateTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/BindingLifetimeOverlayModel.cpp, строка 39 · function

```
TSharedPtr<ITrackLaneWidget> UE::Sequencer::FBindingLifetimeOverlayModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

AST · строки 39–43

```
41 Возвращает SNew(SSequencerBindingLifetimeOverlay, InParams.OwningTrackLane->GetTrackAreaView(), InParams.Editor->CastThisSharedChecked<FSequencerEditorViewModel>(), SharedThis(this)) .Visibility(EVisibility::HitTestInvisible)
```

<a id="sym-1089663"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/BindingLifetimeOverlayModel.cpp, строка 45 · function

```
FTrackLaneVirtualAlignment UE::Sequencer::FBindingLifetimeOverlayModel::ArrangeVirtualTrackLaneView() const
```

AST · строки 45–56

```
47 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = WeakEditorViewModel.Pin();
48 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
50 Объявляет — FFrameRate TickResolution = Sequencer->GetFocusedTickResolution();
52 Объявляет — TRange<FFrameNumber> ViewRange(TickResolution.AsFrameNumber(Sequencer->GetViewRange().GetLowerBoundValue()), TickResolution.AsFrameNumber(Sequencer->GetViewRange().GetUpperBoundValue()));
55 Возвращает FTrackLaneVirtualAlignment::Proportional(ViewRange, 1.f)
```

<a id="sym-1089664"></a>

## UE::Sequencer::FBindingLifetimeOverlayModel::GetInverseLifetimeRange

Source/Editor/Sequencer/Private/MVVM/ViewModels/BindingLifetimeOverlayModel.cpp, строка 58 · function

```
const TArray<FFrameNumberRange> & UE::Sequencer::FBindingLifetimeOverlayModel::GetInverseLifetimeRange() const
```

Границы Ctags · строки 58–66

```
60 Объявляет — const static TArray<FFrameNumberRange> EmptyLifetimeRange;
61 Если (BindingLifetimeTrack)
63   Возвращает BindingLifetimeTrack->GetInverseLifetimeRange()
65 Возвращает EmptyLifetimeRange
```

<a id="sym-1089665"></a>

## UE::Sequencer::FCategoryModel::FCategoryModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 43 · function

```
UE::Sequencer::FCategoryModel::FCategoryModel(FName InCategoryName)
```

AST · строки 43–48

```
44 Инициализирует — : Children(EViewModelListType::Generic) , CategoryName(InCategoryName)
47 Вызывает RegisterChildList(&Children)
```

<a id="sym-1089666"></a>

## UE::Sequencer::FCategoryModel::IsAnimated

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 50 · function

```
bool UE::Sequencer::FCategoryModel::IsAnimated() const
```

AST · строки 50–60

```
52 Перебор — for (TSharedPtr<FChannelModel> ChannelModel : GetDescendantsOfType<FChannelModel>())
54   Если (ChannelModel.IsValid() && ChannelModel->IsAnimated())
56     Возвращает true
59 Возвращает false
```

<a id="sym-1089667"></a>

## UE::Sequencer::FCategoryModel::GetDesiredSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 62 · function

```
FOutlinerSizing UE::Sequencer::FCategoryModel::GetDesiredSizing() const
```

Возвращает результат FOutlinerSizing с аргументами 15.f + 2.f*2.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FOutlinerSizing(15.f + 2.f*2.f)
```

<a id="sym-1089668"></a>

## UE::Sequencer::FCategoryModel::CreateTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 67 · function

```
TSharedPtr<ITrackLaneWidget> UE::Sequencer::FCategoryModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

AST · строки 67–71

```
69 Возвращает SNew(SChannelView, SharedThis(this), InParams.OwningTrackLane->GetTrackAreaView()) .KeyBarColor(this, &FCategoryModel::GetKeyBarColor)
```

<a id="sym-1089669"></a>

## UE::Sequencer::FCategoryModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 73 · function

```
FTrackLaneVirtualAlignment UE::Sequencer::FCategoryModel::ArrangeVirtualTrackLaneView() const
```

AST · строки 73–77

```
75 Объявляет — TSharedPtr<ITrackLaneExtension> Parent = FindAncestorOfType<ITrackLaneExtension>();
76 Возвращает Parent ? Parent->ArrangeVirtualTrackLaneView() : FTrackLaneVirtualAlignment()
```

<a id="sym-1089670"></a>

## UE::Sequencer::FCategoryModel::GetKeyBarColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 79 · function

```
FLinearColor UE::Sequencer::FCategoryModel::GetKeyBarColor() const
```

AST · строки 79–89

```
81 Объявляет — TViewModelPtr<ITrackExtension> Track = FindAncestorOfType<ITrackExtension>();
82 Объявляет — UMovieSceneTrack* TrackObject = Track ? Track->GetTrack() : nullptr;
83 Если (TrackObject)
85   Объявляет — FLinearColor Tint = FSequencerSectionPainter::BlendColor(TrackObject->GetColorTint());
86   Возвращает Tint.CopyWithNewOpacity(1.f)
88 Возвращает FColor(160, 160, 160)
```

<a id="sym-1089671"></a>

## UE::Sequencer::FCategoryGroupModel::FCategoryGroupModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 91 · function

```
UE::Sequencer::FCategoryGroupModel::FCategoryGroupModel(FName InCategoryName,const FText & InDisplayText,FGetMovieSceneTooltipText InGetGroupTooltipTextDelegate)
```

AST · строки 91–97

```
92 Инициализирует — : CategoryName(InCategoryName) , DisplayText(InDisplayText) , GetGroupTooltipTextDelegate(InGetGroupTooltipTextDelegate)
96 Вызывает SetIdentifier(InCategoryName)
```

<a id="sym-1089672"></a>

## UE::Sequencer::FCategoryGroupModel::~FCategoryGroupModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 99 · function

```
UE::Sequencer::FCategoryGroupModel::~FCategoryGroupModel()
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-1089673"></a>

## UE::Sequencer::FCategoryGroupModel::IsAnimated

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 103 · function

```
bool UE::Sequencer::FCategoryGroupModel::IsAnimated() const
```

AST · строки 103–114

```
105 Перебор — for (const TWeakViewModelPtr<FCategoryModel>& WeakCategory : Categories)
107   Объявляет — TSharedPtr<FCategoryModel> Category = WeakCategory.Pin();
108   Если (Category && Category->IsAnimated())
110     Возвращает true
113 Возвращает false
```

<a id="sym-1089674"></a>

## UE::Sequencer::FCategoryGroupModel::AddCategory

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 116 · function

```
void UE::Sequencer::FCategoryGroupModel::AddCategory(TWeakViewModelPtr<FCategoryModel> InCategory)
```

AST · строки 116–122

```
118 Если (!Categories.Contains(InCategory))
120   Вызывает Categories.Add(InCategory)
```

<a id="sym-1089675"></a>

## UE::Sequencer::FCategoryGroupModel::GetCategories

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 124 · function

```
TArrayView<const TWeakViewModelPtr<FCategoryModel>> UE::Sequencer::FCategoryGroupModel::GetCategories() const
```

AST · строки 124–127

```
126 Возвращает Categories
```

<a id="sym-1089676"></a>

## UE::Sequencer::FCategoryGroupModel::CreateTrackAreaCategory

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 129 · function

```
TSharedPtr<FCategoryModel> UE::Sequencer::FCategoryGroupModel::CreateTrackAreaCategory()
```

AST · строки 129–135

```
131 Объявляет — TSharedPtr<FCategoryModel> Category = MakeShared<FCategoryModel>(CategoryName);
132 Вызывает AddCategory(Category)
133 Вызывает Category->SetLinkedOutlinerItem(SharedThis(this))
134 Возвращает Category
```

<a id="sym-1089677"></a>

## UE::Sequencer::FCategoryGroupModel::RecomputeSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 137 · function

```
FOutlinerSizing UE::Sequencer::FCategoryGroupModel::RecomputeSizing()
```

AST · строки 137–164

```
139 Объявляет — FOutlinerSizing MaxSizing;
141 Перебор — for (TWeakViewModelPtr<FCategoryModel> WeakCategory : Categories)
143   Если (TSharedPtr<FCategoryModel> Category = WeakCategory.Pin())
145     Объявляет — FOutlinerSizing Desired = Category->GetDesiredSizing();
146     Вызывает MaxSizing.Accumulate(Desired)
150 Если (ComputedSizing != MaxSizing)
152   Записывает в ComputedSizing значение MaxSizing
154   Перебор — for (const TWeakViewModelPtr<FCategoryModel>& WeakCategory : Categories)
156     Если (TSharedPtr<FCategoryModel> Category = WeakCategory.Pin())
158       Вызывает Category->SetComputedSizing(MaxSizing)
163 Возвращает MaxSizing
```

<a id="sym-1089678"></a>

## UE::Sequencer::FCategoryGroupModel::GetOutlinerSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 166 · function

```
FOutlinerSizing UE::Sequencer::FCategoryGroupModel::GetOutlinerSizing() const
```

AST · строки 166–183

```
168 Если (EnumHasAnyFlags(ComputedSizing.Flags, EOutlinerSizingFlags::DynamicSizing))
170   Вызывает const_cast<FCategoryGroupModel*>(this)->RecomputeSizing()
173 Объявляет — FOutlinerSizing FinalSizing = ComputedSizing;
174 Если (!EnumHasAnyFlags(ComputedSizing.Flags, EOutlinerSizingFlags::CustomHeight))
176   Если (TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor())
178     Объявляет — FViewDensityInfo Density = Editor->GetViewDensity();
179     Записывает в FinalSizing.Height значение Density.UniformHeight.Get(FinalSizing.Height)
182 Возвращает FinalSizing
```

<a id="sym-1089679"></a>

## UE::Sequencer::FCategoryGroupModel::GetLabel

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 185 · function

```
FText UE::Sequencer::FCategoryGroupModel::GetLabel() const
```

Возвращает результат GetDisplayText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает GetDisplayText()
```

<a id="sym-1089680"></a>

## UE::Sequencer::FCategoryGroupModel::GetLabelToolTipText

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 190 · function

```
FText UE::Sequencer::FCategoryGroupModel::GetLabelToolTipText() const
```

AST · строки 190–213

```
192 Если (GetGroupTooltipTextDelegate.IsBound())
194   Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
196     Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
198       Объявляет — FMovieSceneSequenceID SequenceID = SequenceModel->GetSequenceID();
199       Объявляет — IMovieScenePlayer* Player = SequencerModel->GetSequencer().Get();
200       Если (Player)
202         Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
204           Объявляет — FGuid ObjectBindingID = ObjectBindingModel->GetObjectGuid();
206           Возвращает GetGroupTooltipTextDelegate.Execute(Player, ObjectBindingID, SequenceID)
212 Возвращает FText()
```

<a id="sym-1089681"></a>

## UE::Sequencer::FCategoryGroupModel::GetLabelFont

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 215 · function

```
FSlateFontInfo UE::Sequencer::FCategoryGroupModel::GetLabelFont() const
```

AST · строки 215–220

```
217 Возвращает IsAnimated() ? FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.ItalicFont") : FOutlinerItemModel::GetLabelFont()
```

<a id="sym-1089682"></a>

## UE::Sequencer::FCategoryGroupModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 222 · function

```
TSharedPtr<SWidget> UE::Sequencer::FCategoryGroupModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 222–269

```
224 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = InParams.Editor->CastThisShared<FSequencerEditorViewModel>();
225 Если (!Editor)
227   Возвращает SNullWidget::NullWidget
230 Если (InColumnName == FCommonOutlinerNames::Label)
232   Возвращает SNew(SOutlinerItemViewBase, SharedThis(this), InParams.Editor, InParams.TreeViewRow)
235 Если (InColumnName == FCommonOutlinerNames::Edit)
237   Возвращает SNew(SOutlinerTrackPreserveRatio, SharedThis(this), InParams.Editor)
240 Если (InColumnName == FCommonOutlinerNames::KeyFrame)
242   Объявляет — EKeyNavigationButtons Buttons = EKeyNavigationButtons::AddKey;
244   Возвращает SNew(SSequencerKeyNavigationButtons, SharedThis(this), Editor->GetSequencer()) .Buttons(Buttons)
248 Если (InColumnName == FCommonOutlinerNames::Nav)
250   Объявляет — EKeyNavigationButtons Buttons = InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::KeyFrame) ? EKeyNavigationButtons::NavOnly : EKeyNavigationButtons::All;
254   Возвращает SNew(SSequencerKeyNavigationButtons, SharedThis(this), Editor->GetSequencer()) .Buttons(Buttons)
258 Если (InColumnName == FCommonOutlinerNames::Nav)
260   Возвращает SNew(SSequencerKeyNavigationButtons, SharedThis(this), Editor->GetSequencer())
263 Если (InColumnName == FCommonOutlinerNames::ColorPicker)
265   Возвращает SNew(SOutlinerTrackColorPicker, SharedThis(this), InParams.Editor)
268 Возвращает nullptr
```

<a id="sym-1089683"></a>

## UE::Sequencer::FCategoryGroupModel::GetTrackAreaParameters

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 271 · function

```
FTrackAreaParameters UE::Sequencer::FCategoryGroupModel::GetTrackAreaParameters() const
```

AST · строки 271–276

```
273 Объявляет — FTrackAreaParameters Parameters;
274 Записывает в Parameters.LaneType значение ETrackAreaLaneType::Inline
275 Возвращает Parameters
```

<a id="sym-1089684"></a>

## UE::Sequencer::FCategoryGroupModel::GetTrackAreaModelList

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 278 · function

```
FViewModelVariantIterator UE::Sequencer::FCategoryGroupModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к Categories и возвращает результат.

AST · строки 278–281

```
280 Возвращает &Categories
```

<a id="sym-1089685"></a>

## UE::Sequencer::FCategoryGroupModel::CanDelete

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 283 · function

```
bool UE::Sequencer::FCategoryGroupModel::CanDelete(FText * OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 283–286

```
285 Возвращает true
```

<a id="sym-1089686"></a>

## UE::Sequencer::FCategoryGroupModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 288 · function

```
void UE::Sequencer::FCategoryGroupModel::Delete()
```

AST · строки 288–303

```
290 Объявляет — TArray<FName> PathFromTrack;
291 Объявляет — TViewModelPtr<ITrackExtension> Track = GetParentTrackNodeAndNamePath(CastThisShared<IOutlinerExtension>(), PathFromTrack);
292 Вызывает check(Track)
294 Вызывает Track->GetTrack()->Modify()
296 Перебор — for (const FViewModelPtr& Category : GetTrackAreaModelList())
298   Если (TViewModelPtr<FSectionModel> Section = Category->FindAncestorOfType<FSectionModel>())
300     Вызывает Section->GetSectionInterface()->RequestDeleteCategory(PathFromTrack)
```

<a id="sym-1089687"></a>

## UE::Sequencer::FCategoryGroupModel::OnRecycle

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 305 · function

```
void UE::Sequencer::FCategoryGroupModel::OnRecycle()
```

Передаёт управление Categories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает Categories.Empty()
```

<a id="sym-1089688"></a>

## UE::Sequencer::FCategoryGroupModel::BuildSidebarMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 310 · function

```
void UE::Sequencer::FCategoryGroupModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 310–335

```
312 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
313 Если (!EditorViewModel.IsValid())
315   Завершает вызов без значения
318 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
319 Если (!Sequencer.IsValid())
321   Завершает вызов без значения
324 Если (const TViewModelPtr<ISectionOwnerExtension> SectionOwner = FindAncestorOfType<ISectionOwnerExtension>())
326   Объявляет — TArray<TWeakObjectPtr<>> WeakSectionObjects;
327   Вызывает Algo::Transform(SectionOwner->GetSections(), WeakSectionObjects, [](UMovieSceneSection* const InSection) { return InSection; })
331   Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, WeakSectionObjects, MenuBuilder, false)
334 Вызывает FOutlinerItemModel::BuildSidebarMenu(MenuBuilder)
```

<a id="sym-1089689"></a>

## UE::Sequencer::FCategoryGroupModel::BuildSidebarMenu::__anon1be72c620102

Source/Editor/Sequencer/Private/MVVM/ViewModels/CategoryModel.cpp, строка 328 · function

```
UE::Sequencer::FCategoryGroupModel::BuildSidebarMenu::__anon1be72c620102(UMovieSceneSection* const InSection)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — []
329 Возвращает InSection
```

<a id="sym-1089690"></a>

## UE::Sequencer::FDynamicChannelMuteExtension::FDynamicChannelMuteExtension

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 70 · function

```
FDynamicChannelMuteExtension UE::Sequencer::FDynamicChannelMuteExtension::FDynamicChannelMuteExtension(TWeakObjectPtr<> InWeakOwner,FName InChannelName)
```

AST · строки 70–73

```
71 Инициализирует — : WeakOwner(InWeakOwner) , ChannelName(InChannelName)
73 Пустое тело функции.
```

<a id="sym-1089691"></a>

## UE::Sequencer::FDynamicChannelMuteExtension::IsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 75 · function

```
bool UE::Sequencer::FDynamicChannelMuteExtension::IsMuted() const
```

AST · строки 75–79

```
77 Объявляет — IMovieSceneChannelOwner* ChannelOwner = Cast<IMovieSceneChannelOwner>(WeakOwner.Get());
78 Возвращает ChannelOwner && ChannelOwner->IsMuted(ChannelName)
```

<a id="sym-1089692"></a>

## UE::Sequencer::FDynamicChannelMuteExtension::SetIsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 80 · function

```
void UE::Sequencer::FDynamicChannelMuteExtension::SetIsMuted(bool bIsMuted)
```

AST · строки 80–87

```
82 Объявляет — IMovieSceneChannelOwner* ChannelOwner = Cast<IMovieSceneChannelOwner>(WeakOwner.Get());
83 Если (ChannelOwner)
85   Вызывает ChannelOwner->SetIsMuted(ChannelName, bIsMuted)
```

<a id="sym-1089693"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 89 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FDynamicChannelMuteExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089694"></a>

## UE::Sequencer::FDynamicChannelGroupMuteExtension::FDynamicChannelGroupMuteExtension

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 99 · function

```
FDynamicChannelGroupMuteExtension UE::Sequencer::FDynamicChannelGroupMuteExtension::FDynamicChannelGroupMuteExtension(TWeakViewModelPtr<FChannelGroupModel> InWeakChannelGroup)
```

AST · строки 99–101

```
100 Инициализирует — : WeakChannelGroup(InWeakChannelGroup)
101 Пустое тело функции.
```

<a id="sym-1089695"></a>

## UE::Sequencer::FDynamicChannelGroupMuteExtension::IsInheritable

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 103 · function

```
bool UE::Sequencer::FDynamicChannelGroupMuteExtension::IsInheritable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–106

```
105 Возвращает false
```

<a id="sym-1089696"></a>

## UE::Sequencer::FDynamicChannelGroupMuteExtension::IsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 108 · function

```
bool UE::Sequencer::FDynamicChannelGroupMuteExtension::IsMuted() const
```

AST · строки 108–125

```
110 Объявляет — TViewModelPtr<FChannelGroupModel> ChannelGroup = WeakChannelGroup.Pin();
111 Если (!ChannelGroup)
113   Возвращает false
116 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : ChannelGroup->GetChannels())
118   Объявляет — TViewModelPtr<IMutableExtension> Mutable = WeakChannel.ImplicitPin();
119   Если (Mutable && Mutable->IsMuted())
121     Возвращает true
124 Возвращает false
```

<a id="sym-1089697"></a>

## UE::Sequencer::FDynamicChannelGroupMuteExtension::SetIsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 127 · function

```
void UE::Sequencer::FDynamicChannelGroupMuteExtension::SetIsMuted(bool bIsMuted)
```

AST · строки 127–141

```
129 Объявляет — TViewModelPtr<FChannelGroupModel> ChannelGroup = WeakChannelGroup.Pin();
130 Если (ChannelGroup)
132   Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : ChannelGroup->GetChannels())
134     Объявляет — TViewModelPtr<IMutableExtension> Mutable = WeakChannel.ImplicitPin();
135     Если (Mutable)
137       Вызывает Mutable->SetIsMuted(bIsMuted)
```

<a id="sym-1089698"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 143 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_VIEW_MODEL_TYPE_ID(FDynamicChannelGroupMuteExtension)
```

[Одноимённые определения макроса](macros.md#macro-1981)

<a id="sym-1089699"></a>

## UE::Sequencer::FChannelModel::FChannelModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 146 · function

```
UE::Sequencer::FChannelModel::FChannelModel(FName InChannelName,TWeakPtr<ISequencerSection> InSection,FMovieSceneChannelHandle InChannel)
```

AST · строки 146–150

```
147 Инициализирует — : KeyArea(MakeShared<IKeyArea>(InSection, InChannel)) , ChannelName(InChannelName)
149 Пустое тело функции.
```

<a id="sym-1089700"></a>

## UE::Sequencer::FChannelModel::~FChannelModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 152 · function

```
UE::Sequencer::FChannelModel::~FChannelModel()
```

AST · строки 152–154

```
153 Пустое тело функции.
```

<a id="sym-1089701"></a>

## UE::Sequencer::FChannelModel::IsAnimated

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 156 · function

```
bool UE::Sequencer::FChannelModel::IsAnimated() const
```

AST · строки 156–164

```
158 Если (KeyArea)
160   Объявляет — FMovieSceneChannel* Channel = KeyArea->ResolveChannel();
161   Возвращает Channel && Channel->GetNumKeys() > 0
163 Возвращает false
```

<a id="sym-1089702"></a>

## UE::Sequencer::FChannelModel::Initialize

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 166 · function

```
void UE::Sequencer::FChannelModel::Initialize(TWeakPtr<ISequencerSection> InSection,FMovieSceneChannelHandle InChannel)
```

AST · строки 166–187

```
168 Если (!KeyArea)
170   Записывает в KeyArea значение MakeShared<IKeyArea>(InSection, InChannel)
172 Иначе
174   Вызывает KeyArea->Reinitialize(InSection, InChannel)
177 Объявляет — const FMovieSceneChannelMetaData* ChannelMetaData = InChannel.GetMetaData();
178 Объявляет — IMovieSceneChannelOwner* ChannelOwner = Cast<IMovieSceneChannelOwner>(KeyArea->GetOwningObject());
179 Если (ChannelMetaData && ChannelOwner && ChannelOwner->GetCapabilities(KeyArea->GetName()).bSupportsMute)
181   Вызывает AddDynamicExtension<FDynamicChannelMuteExtension>(KeyArea->GetOwningObject(), ChannelMetaData->Name)
183 Иначе
185   Вызывает RemoveDynamicExtension<FDynamicChannelMuteExtension>()
```

<a id="sym-1089703"></a>

## UE::Sequencer::FChannelModel::GetChannel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 189 · function

```
FMovieSceneChannel * UE::Sequencer::FChannelModel::GetChannel() const
```

AST · строки 189–193

```
191 Вызывает check(KeyArea)
192 Возвращает KeyArea->ResolveChannel()
```

<a id="sym-1089704"></a>

## UE::Sequencer::FChannelModel::GetSection

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 195 · function

```
UMovieSceneSection * UE::Sequencer::FChannelModel::GetSection() const
```

Возвращает результат KeyArea->GetOwningSection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает KeyArea->GetOwningSection()
```

<a id="sym-1089705"></a>

## UE::Sequencer::FChannelModel::GetOwningObject

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 200 · function

```
UObject * UE::Sequencer::FChannelModel::GetOwningObject() const
```

Возвращает результат KeyArea->GetOwningObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает KeyArea->GetOwningObject()
```

<a id="sym-1089706"></a>

## UE::Sequencer::FChannelModel::GetDesiredSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 205 · function

```
FOutlinerSizing UE::Sequencer::FChannelModel::GetDesiredSizing() const
```

AST · строки 205–220

```
207 Объявляет — FOutlinerSizing Sizing(15.f);
209 Если (KeyArea->ShouldShowCurve())
211   Объявляет — TViewModelPtr<FSequenceModel> Sequence = FindAncestorOfType<FSequenceModel>();
212   Если (Sequence)
214     Записывает в Sizing.Height значение Sequence->GetSequencer()->GetSequencerSettings()->GetKeyAreaHeightWithCurves()
215     Обновляет Sizing.Flags операцией |= с EOutlinerSizingFlags::CustomHeight
219 Возвращает Sizing
```

<a id="sym-1089707"></a>

## UE::Sequencer::FChannelModel::CreateTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 222 · function

```
TSharedPtr<ITrackLaneWidget> UE::Sequencer::FChannelModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

AST · строки 222–236

```
224 Объявляет — ISequencerChannelInterface* EditorInterface = KeyArea->FindChannelEditorInterface();
225 Если (EditorInterface)
227   Объявляет — TSharedPtr<STrackAreaLaneView> CustomWidget = EditorInterface->CreateChannelView_Raw(KeyArea->GetChannel(), SharedThis(this), InParams);
228   Если (CustomWidget)
230     Возвращает CustomWidget
234 Возвращает SNew(SChannelView, SharedThis(this), InParams.OwningTrackLane->GetTrackAreaView()) .KeyBarColor(this, &FChannelModel::GetKeyBarColor)
```

<a id="sym-1089708"></a>

## UE::Sequencer::FChannelModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 238 · function

```
FTrackLaneVirtualAlignment UE::Sequencer::FChannelModel::ArrangeVirtualTrackLaneView() const
```

AST · строки 238–246

```
240 Объявляет — TSharedPtr<FSectionModel> Section = FindAncestorOfType<FSectionModel>();
241 Если (Section)
243   Возвращает FTrackLaneVirtualAlignment::Proportional(Section->GetRange(), 1.f)
245 Возвращает FTrackLaneVirtualAlignment::Proportional(TRange<FFrameNumber>(), 1.f)
```

<a id="sym-1089709"></a>

## UE::Sequencer::FChannelModel::OnRecycle

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 248 · function

```
void UE::Sequencer::FChannelModel::OnRecycle()
```

Выполняет присваивание KeyArea из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–251

```
250 Записывает в KeyArea значение nullptr
```

<a id="sym-1089710"></a>

## UE::Sequencer::FChannelModel::UpdateCachedKeys

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 253 · function

```
bool UE::Sequencer::FChannelModel::UpdateCachedKeys(TSharedPtr<FCachedKeys> & OutCachedKeys) const
```

AST · строки 253–323

```
255 Операция — struct FSequencerCachedKeys : FCachedKeys { FSequencerCachedKeys(const FChannelModel* InChannel) { Update(InChannel); } bool Update(const FChannelModel* InChannel) { UMovieSceneSection* Section = InChannel->GetSection(); // Check both the section signature and the owning object signature. // For decoration channels, the owning object (decoration) changes when // keys are modified, but the host section's signature may not update
			// since it's not in the decoration's outer chain. FGuid OwnerSignature; if (const TSharedPtr<IKeyArea>& ChannelKeyArea = InChannel->GetKeyArea()) { if (const FMovieSceneChannelMetaData* MetaData = ChannelKeyArea->GetChannel().GetMetaData()) { if (UMovieSceneSignedObject* SignedOwner = Cast<UMovieSceneSignedObject>(MetaData->WeakOwningObject.Get())) { if (SignedOwner != Section) { OwnerSignature = SignedOwner->GetSignature(); } } } } const bool bSectionChanged = !Section || !CachedSignature.IsValid() || Section->GetSignature() != CachedSignature; const bool bOwnerChanged = OwnerSignature.IsValid() && OwnerSignature != CachedOwnerSignature; if (bSectionChanged || bOwnerChanged) { CachedSignature = Section && InChannel->GetKeyArea() && InChannel->GetKeyArea()->ResolveChannel() ? Section->GetSignature() : FGuid(); CachedOwnerSignature = OwnerSignature; KeyTimes.Reset(); KeyHandles.Reset(); TArray<FFrameNumber> KeyFrames; InChannel->GetKeyArea()->GetKeyInfo(&KeyHandles, &KeyFrames); KeyTimes.SetNumUninitialized(KeyFrames.Num()); for (int32 Index = 0; Index < KeyFrames.Num(); ++Index) { KeyTimes[Index] = KeyFrames[Index]; } return true; } return false; } FGuid CachedSignature; FGuid CachedOwnerSignature; }
314 Если (OutCachedKeys)
316   Возвращает StaticCastSharedPtr<FSequencerCachedKeys>(OutCachedKeys)->Update(this)
318 Иначе
320   Записывает в OutCachedKeys значение MakeShared<FSequencerCachedKeys>(this)
321   Возвращает true
```

<a id="sym-1089711"></a>

## UE::Sequencer::FChannelModel::UpdateCachedKeys::FSequencerCachedKeys::FSequencerCachedKeys

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 257 · function

```
UE::Sequencer::FChannelModel::UpdateCachedKeys::FSequencerCachedKeys::FSequencerCachedKeys(const FChannelModel * InChannel)
```

Передаёт управление Update с аргументами InChannel. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает Update(InChannel)
```

<a id="sym-1089712"></a>

## UE::Sequencer::FChannelModel::UpdateCachedKeys::FSequencerCachedKeys::Update

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 262 · function

```
bool UE::Sequencer::FChannelModel::UpdateCachedKeys::FSequencerCachedKeys::Update(const FChannelModel * InChannel)
```

AST · строки 262–308

```
264 Объявляет — UMovieSceneSection* Section = InChannel->GetSection();
270 Объявляет — FGuid OwnerSignature;
271 Если (const TSharedPtr<IKeyArea>& ChannelKeyArea = InChannel->GetKeyArea())
273   Если (const FMovieSceneChannelMetaData* MetaData = ChannelKeyArea->GetChannel().GetMetaData())
275     Если (UMovieSceneSignedObject* SignedOwner = Cast<UMovieSceneSignedObject>(MetaData->WeakOwningObject.Get()))
277       Если (SignedOwner != Section)
279         Записывает в OwnerSignature значение SignedOwner->GetSignature()
285 Объявляет — const bool bSectionChanged = !Section || !CachedSignature.IsValid() || Section->GetSignature() != CachedSignature;
286 Объявляет — const bool bOwnerChanged = OwnerSignature.IsValid() && OwnerSignature != CachedOwnerSignature;
288 Если (bSectionChanged || bOwnerChanged)
290   Записывает в CachedSignature значение Section && InChannel->GetKeyArea() && InChannel->GetKeyArea()->ResolveChannel() ? Section->GetSignature() : FGuid()
291   Записывает в CachedOwnerSignature значение OwnerSignature
293   Вызывает KeyTimes.Reset()
294   Вызывает KeyHandles.Reset()
296   Объявляет — TArray<FFrameNumber> KeyFrames;
297   Вызывает InChannel->GetKeyArea()->GetKeyInfo(&KeyHandles, &KeyFrames)
299   Вызывает KeyTimes.SetNumUninitialized(KeyFrames.Num())
300   Цикл — for (int32 Index = 0; Index < KeyFrames.Num(); ++Index)
302     Записывает в KeyTimes[Index] значение KeyFrames[Index]
304   Возвращает true
307 Возвращает false
```

<a id="sym-1089713"></a>

## UE::Sequencer::FChannelModel::GetFixedExtents

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 325 · function

```
bool UE::Sequencer::FChannelModel::GetFixedExtents(double & OutFixedMin,double & OutFixedMax) const
```

AST · строки 325–341

```
327 Объявляет — TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
328 Если (!SequenceModel)
330   Возвращает false
333 Объявляет — FString KeyAreaName = KeyArea->GetName().ToString();
334 Если (SequenceModel->GetSequencer()->GetSequencerSettings()->HasKeyAreaCurveExtents(KeyAreaName))
336   Вызывает SequenceModel->GetSequencer()->GetSequencerSettings()->GetKeyAreaCurveExtents(KeyAreaName, OutFixedMin, OutFixedMax)
337   Возвращает true
340 Возвращает false
```

<a id="sym-1089714"></a>

## UE::Sequencer::FChannelModel::CustomPaint

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 343 · function

```
int32 UE::Sequencer::FChannelModel::CustomPaint(const FSequencerChannelPaintArgs & PaintArgs,int32 LayerId) const
```

Возвращает результат KeyArea->DrawExtra с аргументами PaintArgs, LayerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает KeyArea->DrawExtra(PaintArgs, LayerId)
```

<a id="sym-1089715"></a>

## UE::Sequencer::FChannelModel::DrawKeys

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 348 · function

```
void UE::Sequencer::FChannelModel::DrawKeys(TArrayView<const FKeyHandle> InKeyHandles,TArrayView<FKeyDrawParams> OutKeyDrawParams)
```

Передаёт управление KeyArea->DrawKeys с аргументами InKeyHandles, OutKeyDrawParams. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает KeyArea->DrawKeys(InKeyHandles, OutKeyDrawParams)
```

<a id="sym-1089716"></a>

## UE::Sequencer::FChannelModel::CreateCurveModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 353 · function

```
TUniquePtr<FCurveModel> UE::Sequencer::FChannelModel::CreateCurveModel()
```

AST · строки 353–361

```
355 Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
357   Возвращает KeyArea->CreateCurveEditorModel(SequenceModel->GetSequencer().ToSharedRef())
360 Возвращает nullptr
```

<a id="sym-1089717"></a>

## UE::Sequencer::FChannelModel::GetKeyBarColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 363 · function

```
FLinearColor UE::Sequencer::FChannelModel::GetKeyBarColor() const
```

AST · строки 363–394

```
365 Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
367   Если (SequenceModel->GetSequencer()->GetSequencerSettings()->GetShowChannelColors())
369     Объявляет — TOptional<FLinearColor> ChannelColor = KeyArea->GetColor();
370     Если (ChannelColor)
372       Возвращает ChannelColor.GetValue()
377 Объявляет — TViewModelPtr<ITrackExtension> Track = FindAncestorOfType<ITrackExtension>();
378 Объявляет — UMovieSceneTrack* TrackObject = Track ? Track->GetTrack() : nullptr;
379 Если (TrackObject)
381   Объявляет — FLinearColor Tint = FSequencerSectionPainter::BlendColor(TrackObject->GetColorTint()).LinearRGBToHSV();
384   Объявляет — FViewModelPtr OutlinerItem = GetLinkedOutlinerItem();
385   Если (OutlinerItem && !OutlinerItem->IsA<FChannelGroupModel>())
387     Обновляет Tint.G операцией *= с .5f
388     Записывает в Tint.B значение FMath::Max(.03f, Tint.B*.1f)
391   Возвращает Tint.HSVToLinearRGB().CopyWithNewOpacity(1.f)
393 Возвращает FColor(160, 160, 160)
```

<a id="sym-1089718"></a>

## UE::Sequencer::FChannelGroupModel::FChannelGroupModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 396 · function

```
UE::Sequencer::FChannelGroupModel::FChannelGroupModel(FName InChannelName,const FText & InDisplayText)
```

AST · строки 396–401

```
397 Инициализирует — : ChannelsSerialNumber(0) , ChannelName(InChannelName) , DisplayText(InDisplayText)
400 Пустое тело функции.
```

<a id="sym-1089719"></a>

## UE::Sequencer::__anonf4758c1d0102

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 406 · function

```
UE::Sequencer::__anonf4758c1d0102(...)
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — [InTooltipText]
406 Возвращает InTooltipText
```

<a id="sym-1089720"></a>

## UE::Sequencer::FChannelGroupModel::FChannelGroupModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 402 · function

```
UE::Sequencer::FChannelGroupModel::FChannelGroupModel(FName InChannelName,const FText & InDisplayText,const FText & InTooltipText)
```

AST · строки 402–408

```
403 Инициализирует — : ChannelsSerialNumber(0) , ChannelName(InChannelName) , DisplayText(InDisplayText) , GetTooltipTextDelegate(FGetMovieSceneTooltipText::CreateLambda([InTooltipText](...) {return InTooltipText; }))
407 Пустое тело функции.
```

<a id="sym-1089721"></a>

## UE::Sequencer::FChannelGroupModel::FChannelGroupModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 410 · function

```
UE::Sequencer::FChannelGroupModel::FChannelGroupModel(FName InChannelName,const FText & InDisplayText,FGetMovieSceneTooltipText InGetTooltipTextDelegate)
```

AST · строки 410–416

```
411 Инициализирует — : ChannelsSerialNumber(0) , ChannelName(InChannelName) , DisplayText(InDisplayText) , GetTooltipTextDelegate(InGetTooltipTextDelegate)
415 Пустое тело функции.
```

<a id="sym-1089722"></a>

## UE::Sequencer::FChannelGroupModel::~FChannelGroupModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 418 · function

```
UE::Sequencer::FChannelGroupModel::~FChannelGroupModel()
```

AST · строки 418–420

```
419 Пустое тело функции.
```

<a id="sym-1089723"></a>

## UE::Sequencer::FChannelGroupModel::IsAnimated

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 422 · function

```
bool UE::Sequencer::FChannelGroupModel::IsAnimated() const
```

AST · строки 422–435

```
424 Перебор — for (TWeakViewModelPtr<FChannelModel> WeakChannel : Channels)
426   Если (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin())
428     Если (Channel->IsAnimated())
430       Возвращает true
434 Возвращает false
```

<a id="sym-1089724"></a>

## UE::Sequencer::FChannelGroupModel::AddChannel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 437 · function

```
void UE::Sequencer::FChannelGroupModel::AddChannel(TWeakViewModelPtr<FChannelModel> InChannel)
```

AST · строки 437–444

```
439 Если (!Channels.Contains(InChannel))
441   Вызывает Channels.Add(InChannel)
442   Операция — ++ChannelsSerialNumber
```

<a id="sym-1089725"></a>

## UE::Sequencer::FChannelGroupModel::GetChannelsSerialNumber

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 446 · function

```
uint32 UE::Sequencer::FChannelGroupModel::GetChannelsSerialNumber() const
```

AST · строки 446–450

```
448 Вызывает const_cast<FChannelGroupModel*>(this)->CleanupChannels()
449 Возвращает ChannelsSerialNumber
```

<a id="sym-1089726"></a>

## UE::Sequencer::FChannelGroupModel::OnChannelOverridesChanged

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 452 · function

```
void UE::Sequencer::FChannelGroupModel::OnChannelOverridesChanged()
```

AST · строки 452–455

```
454 Операция — ++ChannelsSerialNumber
```

<a id="sym-1089727"></a>

## UE::Sequencer::FChannelGroupModel::CleanupChannels

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 457 · function

```
void UE::Sequencer::FChannelGroupModel::CleanupChannels()
```

AST · строки 457–477

```
459 Объявляет — const int32 NumRemoved = Channels.RemoveAll([](TWeakViewModelPtr<FChannelModel> Item) { return !Item.Pin().IsValid(); });
460 Если (NumRemoved > 0)
462   Операция — ++ChannelsSerialNumber
464   Объявляет — const bool bShouldBeMutable = Algo::AnyOf(Channels, [](TWeakViewModelPtr<FChannelModel> In) { TViewModelPtr<IMutableExtension> Mutable = In.ImplicitPin(); return Mutable.IsValid(); } );
471   Объявляет — const bool bIsMutable = CastDynamic<IMutableExtension>() != nullptr;
472   Если (!bShouldBeMutable && bIsMutable)
474     Вызывает RemoveDynamicExtension<FDynamicChannelGroupMuteExtension>()
```

<a id="sym-1089728"></a>

## UE::Sequencer::FChannelGroupModel::CleanupChannels::__anonf4758c1d0202

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 459 · function

```
UE::Sequencer::FChannelGroupModel::CleanupChannels::__anonf4758c1d0202(TWeakViewModelPtr<FChannelModel> Item)
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — []
459 Возвращает !Item.Pin().IsValid()
```

<a id="sym-1089729"></a>

## UE::Sequencer::FChannelGroupModel::CleanupChannels::__anonf4758c1d0302

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 465 · function

```
UE::Sequencer::FChannelGroupModel::CleanupChannels::__anonf4758c1d0302(TWeakViewModelPtr<FChannelModel> In)
```

Лямбда AST · строки 465–468

```
464 Захват лямбды — []
466 Объявляет — TViewModelPtr<IMutableExtension> Mutable = In.ImplicitPin();
467 Возвращает Mutable.IsValid()
```

<a id="sym-1089730"></a>

## UE::Sequencer::FChannelGroupModel::GetTooltipText

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 479 · function

```
FText UE::Sequencer::FChannelGroupModel::GetTooltipText() const
```

AST · строки 479–502

```
481 Если (GetTooltipTextDelegate.IsBound())
483   Если (TViewModelPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>())
485     Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
487       Объявляет — FMovieSceneSequenceID SequenceID = SequenceModel->GetSequenceID();
488       Объявляет — IMovieScenePlayer* Player = SequencerModel->GetSequencer().Get();
489       Если (Player)
491         Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = FindAncestorOfType<FObjectBindingModel>())
493           Объявляет — FGuid ObjectBindingID = ObjectBindingModel->GetObjectGuid();
495           Возвращает GetTooltipTextDelegate.Execute(Player, ObjectBindingID, SequenceID)
501 Возвращает FText()
```

<a id="sym-1089731"></a>

## UE::Sequencer::FChannelGroupModel::GetChannels

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 504 · function

```
TArrayView<const TWeakViewModelPtr<FChannelModel>> UE::Sequencer::FChannelGroupModel::GetChannels() const
```

AST · строки 504–507

```
506 Возвращает Channels
```

<a id="sym-1089732"></a>

## UE::Sequencer::FChannelGroupModel::GetKeyArea

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 509 · function

```
TSharedPtr<IKeyArea> UE::Sequencer::FChannelGroupModel::GetKeyArea(TSharedPtr<FSectionModel> InOwnerSection) const
```

AST · строки 509–512

```
511 Возвращает GetKeyArea(InOwnerSection->GetSection())
```

<a id="sym-1089733"></a>

## UE::Sequencer::FChannelGroupModel::GetKeyArea

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 514 · function

```
TSharedPtr<IKeyArea> UE::Sequencer::FChannelGroupModel::GetKeyArea(const UMovieSceneSection * InOwnerSection) const
```

AST · строки 514–518

```
516 Объявляет — TSharedPtr<FChannelModel> Channel = GetChannel(InOwnerSection);
517 Возвращает Channel ? Channel->GetKeyArea() : nullptr
```

<a id="sym-1089734"></a>

## UE::Sequencer::FChannelGroupModel::GetChannel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 520 · function

```
TSharedPtr<FChannelModel> UE::Sequencer::FChannelGroupModel::GetChannel(int32 Index) const
```

AST · строки 520–523

```
522 Возвращает Channels[Index].Pin()
```

<a id="sym-1089735"></a>

## UE::Sequencer::FChannelGroupModel::GetChannel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 525 · function

```
TSharedPtr<FChannelModel> UE::Sequencer::FChannelGroupModel::GetChannel(TSharedPtr<FSectionModel> InOwnerSection) const
```

AST · строки 525–528

```
527 Возвращает GetChannel(InOwnerSection->GetSection())
```

<a id="sym-1089736"></a>

## UE::Sequencer::FChannelGroupModel::GetChannel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 530 · function

```
TSharedPtr<FChannelModel> UE::Sequencer::FChannelGroupModel::GetChannel(const UMovieSceneSection * InOwnerSection) const
```

AST · строки 530–543

```
532 Перебор — for (TWeakViewModelPtr<FChannelModel> WeakChannel : Channels)
534   Если (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin())
536     Если (Channel->GetSection() == InOwnerSection)
538       Возвращает Channel
542 Возвращает nullptr
```

<a id="sym-1089737"></a>

## UE::Sequencer::FChannelGroupModel::GetAllKeyAreas

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 545 · function

```
TArray<TSharedRef<IKeyArea>> UE::Sequencer::FChannelGroupModel::GetAllKeyAreas() const
```

AST · строки 545–560

```
547 Объявляет — TArray<TSharedRef<IKeyArea>> KeyAreas;
548 Вызывает KeyAreas.Reserve(Channels.Num())
549 Перебор — for (TWeakViewModelPtr<FChannelModel> WeakChannel : Channels)
551   Если (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin())
553     Если (Channel->GetKeyArea())
555       Вызывает KeyAreas.Add(Channel->GetKeyArea().ToSharedRef())
559 Возвращает KeyAreas
```

<a id="sym-1089738"></a>

## UE::Sequencer::FChannelGroupModel::GetTrackAreaParameters

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 562 · function

```
FTrackAreaParameters UE::Sequencer::FChannelGroupModel::GetTrackAreaParameters() const
```

AST · строки 562–567

```
564 Объявляет — FTrackAreaParameters Parameters;
565 Записывает в Parameters.LaneType значение ETrackAreaLaneType::Inline
566 Возвращает Parameters
```

<a id="sym-1089739"></a>

## UE::Sequencer::FChannelGroupModel::GetTrackAreaModelList

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 569 · function

```
FViewModelVariantIterator UE::Sequencer::FChannelGroupModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к Channels и возвращает результат.

AST · строки 569–572

```
571 Возвращает &Channels
```

<a id="sym-1089740"></a>

## UE::Sequencer::FChannelGroupModel::OnRecycle

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 574 · function

```
void UE::Sequencer::FChannelGroupModel::OnRecycle()
```

Передаёт управление Channels.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает Channels.Empty()
```

<a id="sym-1089741"></a>

## UE::Sequencer::FChannelGroupModel::CreateCurveModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 579 · function

```
void UE::Sequencer::FChannelGroupModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 579–604

```
581 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
582 Если (!SequenceModel)
584   Завершает вызов без значения
587 Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel->GetSequencer();
588 Если (!Sequencer)
590   Завершает вызов без значения
593 Перебор — for (TWeakViewModelPtr<FChannelModel> WeakChannel : GetChannels())
595   Если (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin())
597     Объявляет — TUniquePtr<FCurveModel> NewCurve = Channel->GetKeyArea()->CreateCurveEditorModel(Sequencer.ToSharedRef());
598     Если (NewCurve.IsValid())
600       Вызывает OutCurveModels.Add(MoveTemp(NewCurve))
```

<a id="sym-1089742"></a>

## UE::Sequencer::FChannelGroupModel::GetUniquePathName

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 606 · function

```
TOptional<FString> UE::Sequencer::FChannelGroupModel::GetUniquePathName() const
```

AST · строки 606–613

```
608 Объявляет — TStringBuilder<256> StringBuilder;
609 Вызывает IOutlinerExtension::GetPathName(*this, StringBuilder)
610 Объявляет — FString PathName(StringBuilder.ToString());
611 Объявляет — TOptional<FString> FullPathName = PathName;
612 Возвращает FullPathName
```

<a id="sym-1089743"></a>

## UE::Sequencer::FChannelGroupModel::HasCurves

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 615 · function

```
bool UE::Sequencer::FChannelGroupModel::HasCurves() const
```

AST · строки 615–626

```
617 Перебор — for (const TSharedRef<IKeyArea>& KeyArea : GetAllKeyAreas())
619   Объявляет — const ISequencerChannelInterface* EditorInterface = KeyArea->FindChannelEditorInterface();
620   Если (EditorInterface && EditorInterface->SupportsCurveEditorModels_Raw(KeyArea->GetChannel()))
622     Возвращает true
625 Возвращает false
```

<a id="sym-1089744"></a>

## UE::Sequencer::FChannelGroupModel::BuildChannelOverrideMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 628 · function

```
void UE::Sequencer::FChannelGroupModel::BuildChannelOverrideMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 628–632

```
630 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
631 Вызывает FChannelGroupOverrideHelper::BuildChannelOverrideMenu(MenuBuilder, SequenceModel)
```

<a id="sym-1089745"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::GetChannelsFromOutlinerSelection

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 634 · function

```
bool UE::Sequencer::FChannelGroupOverrideHelper::GetChannelsFromOutlinerSelection(TSharedPtr<FSequenceModel> SequenceModel,TArray<TViewModelPtr<FChannelModel>> & OutChannelModels)
```

AST · строки 634–685

```
637 Если (!SequenceModel)
639   Возвращает false
642 Объявляет — TSharedPtr<ISequencer> Sequencer = SequenceModel->GetSequencer();
643 Если (!Sequencer)
645   Возвращает false
651 Перебор — for (FViewModelPtr ViewModel : Sequencer->GetViewModel()->GetSelection()->Outliner)
653   Если (TViewModelPtr<FChannelGroupModel> ChannelGroup = ViewModel.ImplicitCast())
655     Объявляет — const int32 NumChannels = ChannelGroup->GetChannels().Num();
656     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
658       Если (TSharedPtr<FChannelModel> Channel = ChannelGroup->GetChannel(ChannelIndex))
660         Вызывает OutChannelModels.Add(Channel)
664   Иначе
666     Объявляет — const EViewModelListType ListType = FTrackModel::GetTopLevelChannelGroupType();
667     Объявляет — TOptional<FViewModelChildren> TopLevelChannels = ViewModel->FindChildList(ListType);
668     Если (TopLevelChannels.IsSet())
670       Цикл — for (auto It(TopLevelChannels->IterateSubList<FChannelGroupModel>()); It; ++It)
672         Перебор — for (TWeakViewModelPtr<FChannelModel> WeakChannel : It->GetChannels())
674           Если (TViewModelPtr<FChannelModel> Channel = WeakChannel.Pin())
676             Вызывает OutChannelModels.Add(Channel)
684 Возвращает true
```

<a id="sym-1089746"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::BuildChannelOverrideMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 687 · function

```
void UE::Sequencer::FChannelGroupOverrideHelper::BuildChannelOverrideMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FSequenceModel> SequenceModel)
```

AST · строки 687–785

```
689 Объявляет — TArray<TViewModelPtr<FChannelModel>> Channels;
690 Если (!GetChannelsFromOutlinerSelection(SequenceModel, Channels))
692   Завершает вызов без значения
698 Объявляет — int32 NumOverridableChannels = 0;
699 Объявляет — TMap<UClass*, TArray<UMovieSceneChannelOverrideContainer*>> ExistingOverrides;
700 Объявляет — TArray<UMovieSceneChannelOverrideContainer::FOverrideCandidates> AllCandidateOverrides;
701 Перебор — for (TViewModelPtr Channel : Channels)
703   Объявляет — UMovieSceneSection* Section = Channel->GetSection();
704   Если (!Section)
706     Переходит к следующей итерации — continue;
709   Объявляет — IMovieSceneChannelOverrideProvider* OverrideProvider = Cast<IMovieSceneChannelOverrideProvider>(Section);
710   Если (!OverrideProvider)
712     Переходит к следующей итерации — continue;
715   Операция — ++NumOverridableChannels
717   Объявляет — UMovieSceneSectionChannelOverrideRegistry* OverrideRegistry = OverrideProvider->GetChannelOverrideRegistry(false);
718   Объявляет — UE::MovieScene::FChannelOverrideProviderTraitsHandle OverrideTraits = OverrideProvider->GetChannelOverrideProviderTraits();
720   Объявляет — UMovieSceneChannelOverrideContainer* OverrideContainer = OverrideRegistry ? OverrideRegistry->GetChannel(Channel->GetChannelName()) : nullptr;
722   Если (OverrideContainer)
724     Вызывает ExistingOverrides.FindOrAdd(OverrideContainer->GetClass()).Add(OverrideContainer)
727   Объявляет — const FName DefaultChannelTypeName = OverrideTraits->GetDefaultChannelTypeName(Channel->GetChannelName());
728   Если (!DefaultChannelTypeName.IsNone())
730     Объявляет — UMovieSceneChannelOverrideContainer::FOverrideCandidates OverrideCandidates;
731     Вызывает UMovieSceneChannelOverrideContainer::GetOverrideCandidates(DefaultChannelTypeName, OverrideCandidates)
733     Вызывает AllCandidateOverrides.Add(MoveTemp(OverrideCandidates))
738 Объявляет — TMap<TSubclassOf<UMovieSceneChannelOverrideContainer>, int32> CandidateCounts;
739 Перебор — for (const UMovieSceneChannelOverrideContainer::FOverrideCandidates& CandidateOverrides : AllCandidateOverrides)
741   Перебор — for (TSubclassOf<UMovieSceneChannelOverrideContainer> CandidateOverride : CandidateOverrides)
743     Операция — ++CandidateCounts.FindOrAdd(CandidateOverride)
747 Объявляет — UMovieSceneChannelOverrideContainer::FOverrideCandidates CommonCandidateOverrides;
748 Перебор — for (const TTuple<TSubclassOf<UMovieSceneChannelOverrideContainer>, int32>& CandidateCount : CandidateCounts)
750   Если (CandidateCount.Value == NumOverridableChannels)
752     Вызывает CommonCandidateOverrides.Add(CandidateCount.Key)
756 Если (CommonCandidateOverrides.Num() > 0 || ExistingOverrides.Num() > 0)
758   Вызывает MenuBuilder.BeginSection("ChannelOverrides", LOCTEXT("ChannelGroupOverrideMenuSectionName", "Channel Overrides"))
760   Если (CommonCandidateOverrides.Num() == 1)
762     Вызывает BuildChannelOverrideMenu(MenuBuilder, SequenceModel, CommonCandidateOverrides)
764   Иначе
764     Если (CommonCandidateOverrides.Num() > 1)
766       Вызывает MenuBuilder.AddSubMenu( LOCTEXT("OverrideChannelChoiceLabel", "Override with..."), LOCTEXT("OverrideChannelChoiceTooltip", "Overrides all channels with the specified channel"), FNewMenuDelegate::CreateStatic(&FChannelGroupOverrideHelper::BuildChannelOverrideMenu, SequenceModel, CommonCandidateOverrides))
772   Если (ExistingOverrides.Num() > 0)
774     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveOverrideChannelLabel", "Remove Override"), LOCTEXT("RemoveOverrideChannelTooltip", "Removes the channel override and revert back to the default channel type"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FChannelGroupOverrideHelper::RemoveChannelOverrides, SequenceModel), FCanExecuteAction()))
783   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1089747"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::BuildChannelOverrideMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 787 · function

```
void UE::Sequencer::FChannelGroupOverrideHelper::BuildChannelOverrideMenu(FMenuBuilder & MenuBuilder,TSharedPtr<FSequenceModel> SequenceModel,UMovieSceneChannelOverrideContainer::FOverrideCandidates OverrideCandidates)
```

AST · строки 787–801

```
789 Перебор — for (TSubclassOf<UMovieSceneChannelOverrideContainer> OverrideCandidate : OverrideCandidates)
791   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OverrideChannelLabel", "Override with {0}"), OverrideCandidate->GetDisplayNameText()), FText::Format(LOCTEXT("OverrideChannelTooltip", "Overrides all channels with {0}"), OverrideCandidate->GetDisplayNameText()), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FChannelGroupOverrideHelper::OverrideChannels, SequenceModel, OverrideCandidate), FCanExecuteAction()))
```

<a id="sym-1089748"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::OverrideChannels

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 803 · function

```
void UE::Sequencer::FChannelGroupOverrideHelper::OverrideChannels(TSharedPtr<FSequenceModel> SequenceModel,TSubclassOf<UMovieSceneChannelOverrideContainer> OverrideClass)
```

AST · строки 803–857

```
805 Объявляет — TArray<TViewModelPtr<FChannelModel>> Channels;
806 Если (!GetChannelsFromOutlinerSelection(SequenceModel, Channels))
808   Завершает вызов без значения
811 Объявляет — bool bAnyChannelsChanged = false;
812 Объявляет — TSet<TSharedPtr<FChannelGroupModel>> ChangedChannelGroups;
813 Объявляет — FScopedTransaction Transaction(LOCTEXT("OverrideChannels", "Override Channels"));
815 Перебор — for (TViewModelPtr<FChannelModel> Channel : Channels)
817   Объявляет — UMovieSceneSection* Section = Channel->GetSection();
818   Объявляет — IMovieSceneChannelOverrideProvider* OverrideProvider = Cast<IMovieSceneChannelOverrideProvider>(Section);
819   Если (!OverrideProvider)
821     Переходит к следующей итерации — continue;
824   Если (!Section->TryModify())
826     Переходит к следующей итерации — continue;
829   Объявляет — UMovieSceneSectionChannelOverrideRegistry* OverrideRegistry = OverrideProvider->GetChannelOverrideRegistry(true);
830   Вызывает check(OverrideRegistry)
832   Объявляет — UMovieSceneChannelOverrideContainer* OverrideChannelContainer = NewObject<UMovieSceneChannelOverrideContainer>( OverrideRegistry, OverrideClass, NAME_None, RF_Transactional);
834   Вызывает OverrideChannelContainer->InitializeOverride(Channel->GetChannel())
835   Вызывает OverrideRegistry->AddChannel(Channel->GetChannelName(), OverrideChannelContainer)
837   Вызывает OverrideProvider->OnChannelOverridesChanged()
839   Записывает в bAnyChannelsChanged значение true
840   Если (TSharedPtr<FChannelGroupModel> ParentGroupModel = Channel->CastParent<FChannelGroupModel>())
842     Вызывает ChangedChannelGroups.Add(ParentGroupModel)
846 Перебор — for (TSharedPtr<FChannelGroupModel> ChangedChannelGroup : ChangedChannelGroups)
848   Вызывает ChangedChannelGroup->OnChannelOverridesChanged()
851 Если (!bAnyChannelsChanged)
853   Вызывает Transaction.Cancel()
856 Вызывает SequenceModel->GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1089749"></a>

## UE::Sequencer::FChannelGroupOverrideHelper::RemoveChannelOverrides

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 859 · function

```
void UE::Sequencer::FChannelGroupOverrideHelper::RemoveChannelOverrides(TSharedPtr<FSequenceModel> SequenceModel)
```

AST · строки 859–913

```
861 Объявляет — TArray<TViewModelPtr<FChannelModel>> Channels;
862 Если (!GetChannelsFromOutlinerSelection(SequenceModel, Channels))
864   Завершает вызов без значения
867 Объявляет — bool bAnyChannelsChanged = false;
868 Объявляет — TSet<TSharedPtr<FChannelGroupModel>> ChangedChannelGroups;
869 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveChannelOverrides", "Remove Override Channels"));
871 Перебор — for (TViewModelPtr<FChannelModel> Channel : Channels)
873   Объявляет — UMovieSceneSection* Section = Channel->GetSection();
874   Объявляет — IMovieSceneChannelOverrideProvider* OverrideProvider = Cast<IMovieSceneChannelOverrideProvider>(Section);
875   Если (!OverrideProvider)
877     Переходит к следующей итерации — continue;
880   Объявляет — UMovieSceneSectionChannelOverrideRegistry* OverrideRegistry = OverrideProvider->GetChannelOverrideRegistry(false);
881   Если (!OverrideRegistry)
883     Переходит к следующей итерации — continue;
886   Если (!Section->TryModify())
888     Переходит к следующей итерации — continue;
891   Вызывает OverrideRegistry->RemoveChannel(Channel->GetChannelName())
893   Вызывает OverrideProvider->OnChannelOverridesChanged()
895   Записывает в bAnyChannelsChanged значение true
896   Если (TSharedPtr<FChannelGroupModel> ParentGroupModel = Channel->CastParent<FChannelGroupModel>())
898     Вызывает ChangedChannelGroups.Add(ParentGroupModel)
902 Перебор — for (TSharedPtr<FChannelGroupModel> ChangedChannelGroup : ChangedChannelGroups)
904   Вызывает ChangedChannelGroup->OnChannelOverridesChanged()
907 Если (!bAnyChannelsChanged)
909   Вызывает Transaction.Cancel()
912 Вызывает SequenceModel->GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1089750"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::FChannelGroupOutlinerModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 915 · function

```
UE::Sequencer::FChannelGroupOutlinerModel::FChannelGroupOutlinerModel(FName InChannelName,const FText & InDisplayText,FGetMovieSceneTooltipText InGetTooltipTextDelegate)
```

AST · строки 915–919

```
916 Инициализирует — : TOutlinerModelMixin<FChannelGroupModel>(InChannelName, InDisplayText, InGetTooltipTextDelegate)
918 Вызывает SetIdentifier(InChannelName)
```

<a id="sym-1089751"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::~FChannelGroupOutlinerModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 921 · function

```
UE::Sequencer::FChannelGroupOutlinerModel::~FChannelGroupOutlinerModel()
```

AST · строки 921–922

```
922 Пустое тело функции.
```

<a id="sym-1089752"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::OnUpdated

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 924 · function

```
void UE::Sequencer::FChannelGroupOutlinerModel::OnUpdated()
```

AST · строки 924–969

```
926 Записывает в WeakCommonChannelModel значение nullptr
931 Объявляет — TViewModelPtr<FChannelModel> CommonChannel;
932 Перебор — for (TWeakViewModelPtr<FChannelModel> WeakChannel : Channels)
934   Если (TViewModelPtr<FChannelModel> Channel = WeakChannel.Pin())
936     Если (!CommonChannel)
938       Записывает в CommonChannel значение Channel
940     Иначе
940       Если (CommonChannel->GetTypeTable().GetTypeID() != Channel->GetTypeTable().GetTypeID())
942         Записывает в CommonChannel значение nullptr
943         Выходит из ближайшего цикла или switch — break;
947 Записывает в WeakCommonChannelModel значение CommonChannel
951 Объявляет — const bool bShouldBeMutable = Algo::AnyOf(Channels, [](TWeakViewModelPtr<FChannelModel> In) { TViewModelPtr<IMutableExtension> Mutable = In.ImplicitPin(); return Mutable.IsValid(); } );
959 Объявляет — const bool bIsMutable = CastDynamic<IMutableExtension>() != nullptr;
961 Если (bShouldBeMutable && !bIsMutable)
963   Вызывает AddDynamicExtension<FDynamicChannelGroupMuteExtension>(SharedThis(this))
965 Иначе
965   Если (!bShouldBeMutable && bIsMutable)
967     Вызывает RemoveDynamicExtension<FDynamicChannelGroupMuteExtension>()
```

<a id="sym-1089753"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::OnUpdated::__anonf4758c1d0402

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 953 · function

```
UE::Sequencer::FChannelGroupOutlinerModel::OnUpdated::__anonf4758c1d0402(TWeakViewModelPtr<FChannelModel> In)
```

Лямбда AST · строки 953–956

```
952 Захват лямбды — []
954 Объявляет — TViewModelPtr<IMutableExtension> Mutable = In.ImplicitPin();
955 Возвращает Mutable.IsValid()
```

<a id="sym-1089754"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::RecomputeSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 971 · function

```
FOutlinerSizing UE::Sequencer::FChannelGroupOutlinerModel::RecomputeSizing()
```

AST · строки 971–998

```
973 Объявляет — FOutlinerSizing MaxSizing;
975 Перебор — for (TWeakViewModelPtr<FChannelModel> WeakChannel : Channels)
977   Если (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin())
979     Объявляет — FOutlinerSizing Desired = Channel->GetDesiredSizing();
980     Вызывает MaxSizing.Accumulate(Desired)
984 Если (ComputedSizing != MaxSizing)
986   Записывает в ComputedSizing значение MaxSizing
988   Перебор — for (TWeakViewModelPtr<FChannelModel> WeakChannel : Channels)
990     Если (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin())
992       Вызывает Channel->SetComputedSizing(MaxSizing)
997 Возвращает MaxSizing
```

<a id="sym-1089755"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetOutlinerSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1000 · function

```
FOutlinerSizing UE::Sequencer::FChannelGroupOutlinerModel::GetOutlinerSizing() const
```

AST · строки 1000–1017

```
1002 Если (EnumHasAnyFlags(ComputedSizing.Flags, EOutlinerSizingFlags::DynamicSizing))
1004   Вызывает const_cast<FChannelGroupOutlinerModel*>(this)->RecomputeSizing()
1007 Объявляет — FOutlinerSizing FinalSizing = ComputedSizing;
1008 Если (!EnumHasAnyFlags(ComputedSizing.Flags, EOutlinerSizingFlags::CustomHeight))
1010   Если (TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor())
1012     Объявляет — FViewDensityInfo Density = Editor->GetViewDensity();
1013     Записывает в FinalSizing.Height значение Density.UniformHeight.Get(FinalSizing.Height)
1016 Возвращает FinalSizing
```

<a id="sym-1089756"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1019 · function

```
TSharedPtr<SWidget> UE::Sequencer::FChannelGroupOutlinerModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 1019–1155

```
1021 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = InParams.Editor->CastThisShared<FSequencerEditorViewModel>();
1022 Если (!Editor)
1024   Возвращает SNullWidget::NullWidget
1028 Если (TViewModelPtr<FChannelModel> CommonChannel = WeakCommonChannelModel.Pin())
1030   Объявляет — TSharedPtr<SWidget> Widget = CommonChannel->CreateOutlinerViewForColumn(InParams, InColumnName);
1031   Если (Widget)
1033     Возвращает Widget
1037 Если (InColumnName == FCommonOutlinerNames::Label)
1039   Возвращает SNew(SOutlinerItemViewBase, SharedThis(this), InParams.Editor, InParams.TreeViewRow)
1042 Если (InColumnName == FCommonOutlinerNames::Edit)
1044   Возвращает SNew(SKeyAreaEditorSwitcher, SharedThis(this), Editor) .Visibility(this, &FChannelGroupOutlinerModel::GetKeyEditorVisibility)
1049 Объявляет — auto CanAnyChannelBeKeyed = [this]() { for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : GetChannels()) { if (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin()) { if (TSharedPtr<IKeyArea> KeyArea = Channel->GetKeyArea()) { const FMovieSceneChannelMetaData* MetaData = KeyArea->GetChannel().GetMetaData(); if (MetaData && MetaData->bCanBeKeyed) { return true; } } } } return false; };
1071 Объявляет — auto TryCreateDecorationKeyFrameWidget = [this, &Editor]() -> TSharedPtr<SWidget> { for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : GetChannels()) { if (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin()) { if (TSharedPtr<IKeyArea> KeyArea = Channel->GetKeyArea()) { const FMovieSceneChannelMetaData* MetaData = KeyArea->GetChannel().GetMetaData(); UObject* OwningObject = MetaData ? MetaData->WeakOwningObject.Get() : nullptr; UMovieSceneSection* Section = KeyArea->GetOwningSection(); if (OwningObject && Section && OwningObject != Section) { if (TSharedPtr<ISequencer> SequencerPtr = Editor->GetSequencer()) { if (ISequencerDecorationEditor* DecorationEditor = SequencerPtr->FindDecorationEditor(OwningObject->GetClass())) { FGuid ObjectBindingID; if (TViewModelPtr<IObjectBindingExtension> ObjectBinding = FindAncestorOfType<IObjectBindingExtension>()) { ObjectBindingID = ObjectBinding->GetObjectGuid(); } if (TSharedPtr<SWidget> CustomWidget = DecorationEditor->CreateKeyFrameWidget( *OwningObject, *Section, KeyArea->GetChannel(), Editor->GetSequencer(), ObjectBindingID, SharedThis(this))) { return CustomWidget; } } } // Fall through to standard key navigation. } } } } return nullptr; };
1112 Если (InColumnName == FCommonOutlinerNames::KeyFrame)
1114   Если (TSharedPtr<SWidget> CustomWidget = TryCreateDecorationKeyFrameWidget())
1116     Возвращает CustomWidget
1119   Если (!CanAnyChannelBeKeyed())
1121     Возвращает nullptr
1124   Объявляет — EKeyNavigationButtons Buttons = EKeyNavigationButtons::AddKey;
1125   Возвращает SNew(SSequencerKeyNavigationButtons, SharedThis(this), Editor->GetSequencer()) .Buttons(Buttons)
1129 Если (InColumnName == FCommonOutlinerNames::Nav)
1131   Если (TSharedPtr<SWidget> CustomWidget = TryCreateDecorationKeyFrameWidget())
1133     Возвращает CustomWidget
1136   Если (!CanAnyChannelBeKeyed())
1138     Возвращает nullptr
1141   Объявляет — EKeyNavigationButtons Buttons = InParams.TreeViewRow->IsColumnVisible(FCommonOutlinerNames::KeyFrame) ? EKeyNavigationButtons::NavOnly : EKeyNavigationButtons::All;
1145   Возвращает SNew(SSequencerKeyNavigationButtons, SharedThis(this), Editor->GetSequencer()) .Buttons(Buttons)
1149 Если (InColumnName == FCommonOutlinerNames::ColorPicker)
1151   Возвращает SNew(SOutlinerTrackColorPicker, SharedThis(this), InParams.Editor)
1154 Возвращает nullptr
```

<a id="sym-1089757"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::CreateOutlinerViewForColumn::__anonf4758c1d0502

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1050 · function

```
UE::Sequencer::FChannelGroupOutlinerModel::CreateOutlinerViewForColumn::__anonf4758c1d0502()
```

Лямбда AST · строки 1050–1066

```
1049 Захват лямбды — [this]
1051 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : GetChannels())
1053   Если (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin())
1055     Если (TSharedPtr<IKeyArea> KeyArea = Channel->GetKeyArea())
1057       Объявляет — const FMovieSceneChannelMetaData* MetaData = KeyArea->GetChannel().GetMetaData();
1058       Если (MetaData && MetaData->bCanBeKeyed)
1060         Возвращает true
1065 Возвращает false
```

<a id="sym-1089758"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::CreateOutlinerViewForColumn::__anonf4758c1d0602

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1072 · function

```
TSharedPtr<SWidget> UE::Sequencer::FChannelGroupOutlinerModel::CreateOutlinerViewForColumn::__anonf4758c1d0602()
```

Лямбда AST · строки 1072–1110

```
1071 Захват лямбды — [this, &Editor]
1073 Перебор — for (const TWeakViewModelPtr<FChannelModel>& WeakChannel : GetChannels())
1075   Если (TSharedPtr<FChannelModel> Channel = WeakChannel.Pin())
1077     Если (TSharedPtr<IKeyArea> KeyArea = Channel->GetKeyArea())
1079       Объявляет — const FMovieSceneChannelMetaData* MetaData = KeyArea->GetChannel().GetMetaData();
1080       Объявляет — UObject* OwningObject = MetaData ? MetaData->WeakOwningObject.Get() : nullptr;
1081       Объявляет — UMovieSceneSection* Section = KeyArea->GetOwningSection();
1083       Если (OwningObject && Section && OwningObject != Section)
1085         Если (TSharedPtr<ISequencer> SequencerPtr = Editor->GetSequencer())
1087           Если (ISequencerDecorationEditor* DecorationEditor = SequencerPtr->FindDecorationEditor(OwningObject->GetClass()))
1089             Объявляет — FGuid ObjectBindingID;
1090             Если (TViewModelPtr<IObjectBindingExtension> ObjectBinding = FindAncestorOfType<IObjectBindingExtension>())
1092               Записывает в ObjectBindingID значение ObjectBinding->GetObjectGuid()
1095             Если (TSharedPtr<SWidget> CustomWidget = DecorationEditor->CreateKeyFrameWidget( *OwningObject, *Section, KeyArea->GetChannel(), Editor->GetSequencer(), ObjectBindingID, SharedThis(this)))
1099               Возвращает CustomWidget
1109 Возвращает nullptr
```

<a id="sym-1089759"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetKeyEditorVisibility

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1157 · function

```
EVisibility UE::Sequencer::FChannelGroupOutlinerModel::GetKeyEditorVisibility() const
```

AST · строки 1157–1160

```
1159 Возвращает GetChannels().Num() == 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1089760"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetLabel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1162 · function

```
FText UE::Sequencer::FChannelGroupOutlinerModel::GetLabel() const
```

Возвращает результат GetDisplayText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1162–1165

```
1164 Возвращает GetDisplayText()
```

<a id="sym-1089761"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetLabelFont

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1167 · function

```
FSlateFontInfo UE::Sequencer::FChannelGroupOutlinerModel::GetLabelFont() const
```

AST · строки 1167–1172

```
1169 Возвращает IsAnimated() ? FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.ItalicFont") : FOutlinerItemModelMixin::GetLabelFont()
```

<a id="sym-1089762"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetLabelToolTipText

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1174 · function

```
FText UE::Sequencer::FChannelGroupOutlinerModel::GetLabelToolTipText() const
```

Возвращает результат GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1174–1177

```
1176 Возвращает GetTooltipText()
```

<a id="sym-1089763"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::HasCurves

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1179 · function

```
bool UE::Sequencer::FChannelGroupOutlinerModel::HasCurves() const
```

Возвращает результат FChannelGroupModel::HasCurves без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1179–1182

```
1181 Возвращает FChannelGroupModel::HasCurves()
```

<a id="sym-1089764"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::GetUniquePathName

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1184 · function

```
TOptional<FString> UE::Sequencer::FChannelGroupOutlinerModel::GetUniquePathName() const
```

Возвращает результат FChannelGroupModel::GetUniquePathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1184–1187

```
1186 Возвращает FChannelGroupModel::GetUniquePathName()
```

<a id="sym-1089765"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::CanDelete

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1189 · function

```
bool UE::Sequencer::FChannelGroupOutlinerModel::CanDelete(FText * OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1189–1192

```
1191 Возвращает true
```

<a id="sym-1089766"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1194 · function

```
void UE::Sequencer::FChannelGroupOutlinerModel::Delete()
```

AST · строки 1194–1208

```
1196 Объявляет — TArray<FName> PathFromTrack;
1197 Объявляет — TViewModelPtr<ITrackExtension> Track = GetParentTrackNodeAndNamePath(SharedThis(this), PathFromTrack);
1199 Вызывает Track->GetTrack()->Modify()
1201 Перебор — for (const FViewModelPtr& Channel : GetTrackAreaModelList())
1203   Если (TViewModelPtr<FSectionModel> Section = Channel->FindAncestorOfType<FSectionModel>())
1205     Вызывает Section->GetSectionInterface()->RequestDeleteKeyArea(PathFromTrack)
```

<a id="sym-1089767"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::CreateCurveModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1210 · function

```
void UE::Sequencer::FChannelGroupOutlinerModel::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

Передаёт управление FChannelGroupModel::CreateCurveModels с аргументами OutCurveModels. Сам вызов записан как отдельная инструкция.

AST · строки 1210–1213

```
1212 Вызывает FChannelGroupModel::CreateCurveModels(OutCurveModels)
```

<a id="sym-1089768"></a>

## UE::Sequencer::FChannelGroupOutlinerModel::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/ChannelModel.cpp, строка 1215 · function

```
void UE::Sequencer::FChannelGroupOutlinerModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1215–1225

```
1217 Если (TViewModelPtr<FChannelModel> CommonChannel = WeakCommonChannelModel.Pin())
1219   Вызывает CommonChannel->BuildContextMenu(MenuBuilder, TViewModelPtr<FChannelGroupOutlinerModel>(this))
1222 Вызывает FOutlinerItemModelMixin::BuildContextMenu(MenuBuilder)
1224 Вызывает BuildChannelOverrideMenu(MenuBuilder)
```

<a id="sym-1089769"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 33 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FDecorationOutlinerModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1089770"></a>

## UE::Sequencer::FDecorationOutlinerModel::FDecorationOutlinerModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 35 · function

```
UE::Sequencer::FDecorationOutlinerModel::FDecorationOutlinerModel(UMovieSceneTrack * InParentTrack,UMovieSceneDecorationContainerObject * InDecorationContainer,UObject * InDecoration)
```

AST · строки 35–42

```
36 Инициализирует — : WeakParentTrack(InParentTrack) , WeakDecorationContainer(InDecorationContainer) , WeakDecoration(InDecoration)
40 Вызывает RegisterChildList(&DecoratorList)
41 Вызывает RegisterChildList(&SectionModelList)
```

<a id="sym-1089771"></a>

## UE::Sequencer::FDecorationOutlinerModel::~FDecorationOutlinerModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 44 · function

```
UE::Sequencer::FDecorationOutlinerModel::~FDecorationOutlinerModel()
```

AST · строки 44–50

```
46 Если (UMovieSceneSignedObject* SignedObject = Cast<UMovieSceneSignedObject>(WeakDecoration.Get()))
48   Вызывает SignedObject->OnSignatureChanged().Remove(SignatureChangedHandle)
```

<a id="sym-1089772"></a>

## UE::Sequencer::FDecorationOutlinerModel::OnDecorationSignatureChanged

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 52 · function

```
void UE::Sequencer::FDecorationOutlinerModel::OnDecorationSignatureChanged()
```

Выполняет присваивание bDecorationSignatureChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в bDecorationSignatureChanged значение true
```

<a id="sym-1089773"></a>

## UE::Sequencer::FDecorationOutlinerModel::NeedsReconstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 57 · function

```
bool UE::Sequencer::FDecorationOutlinerModel::NeedsReconstruct() const
```

AST · строки 57–80

```
59 Объявляет — UObject* Decoration = WeakDecoration.Get();
60 Если (!Decoration)
62   Возвращает false
67 Объявляет — bool bNeedsReconstruct = false;
69 Если (IMovieSceneChannelDecoration* ChannelDecoration = Cast<IMovieSceneChannelDecoration>(Decoration))
71   Обновляет bNeedsReconstruct операцией |= с ChannelDecoration->ConsumeDecorationChannelProxyDirty()
74 Если (IMovieSceneSectionProviderDecoration* SectionProviderDecoration = Cast<IMovieSceneSectionProviderDecoration>(Decoration))
76   Обновляет bNeedsReconstruct операцией |= с SectionProviderDecoration->ConsumeStructureChanged()
79 Возвращает bNeedsReconstruct
```

<a id="sym-1089774"></a>

## UE::Sequencer::FDecorationOutlinerModel::OnConstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 82 · function

```
void UE::Sequencer::FDecorationOutlinerModel::OnConstruct()
```

AST · строки 82–372

```
84 Объявляет — UObject* Decoration = WeakDecoration.Get();
85 Если (!WeakParentTrack.IsValid() || !WeakDecorationContainer.IsValid() || !Decoration)
87   Завершает вызов без значения
93 Если (!GetSharedData())
95   Завершает вызов без значения
98 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
99 Если (!SequenceModel)
101   Завершает вызов без значения
104 Объявляет — FSectionModelStorageExtension* SectionModelStorage = SequenceModel->CastDynamic<FSectionModelStorageExtension>();
105 Если (!SectionModelStorage)
107   Завершает вызов без значения
110 Объявляет — const TSharedPtr<ISequencer> Sequencer = SequenceModel->GetSequencer();
111 Если (!Sequencer)
113   Завершает вызов без значения
116 Записывает в TrackEditor значение Sequencer->GetTrackEditor(WeakParentTrack.Get())
117 Объявляет — FViewModelChildren OutlinerChildren = GetTopLevelChannels();
119 Объявляет — FScopedViewModelListHead RecycledModels(AsShared(), EViewModelListType::Recycled);
120 Вызывает OutlinerChildren.MoveChildrenTo<IRecyclableExtension>(RecycledModels.GetChildren(), IRecyclableExtension::CallOnRecycle)
121 Объявляет — FViewModelChildren RecycledChildren = RecycledModels.GetChildren();
124 Перебор — for (const TWeakPtr<FViewModel>& WeakModel : TrackedSectionChildModels)
126   Если (TSharedPtr<FViewModel> OldModel = WeakModel.Pin())
128     Вызывает OldModel->RemoveFromParent()
131 Вызывает TrackedSectionChildModels.Empty()
134 Вызывает ChannelDecorationProxy.Reset()
137 Объявляет — FViewModelChildren SectionChildren = GetChildrenForList(&SectionModelList);
138 Вызывает SectionChildren.Empty()
144 Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Decoration); SectionProvider && !Cast<IMovieSceneChannelDecoration>(Decoration))
147   Объявляет — ISequencerDecorationEditor* DecorationEditor = Sequencer->FindDecorationEditor(Decoration->GetClass());
148   Если (!DecorationEditor)
150     Вызывает UE_LOGF(LogSequencer, Warning, "No decoration editor registered for decoration class %ls. Sections will not be displayed.", *Decoration->GetClass()->GetName())
151     Завершает вызов без значения
156   Объявляет — FTrackModelLayoutBuilder LayoutBuilder(AsShared());
158   Перебор — for (UMovieSceneSection* Section : SectionProvider->GetSections())
160     Если (!Section)
162       Переходит к следующей итерации — continue;
164     Объявляет — const TSharedPtr<ISequencerSection> SectionInterface = DecorationEditor->MakeSectionInterface(*Section, *WeakParentTrack.Get(), WeakParentTrack.Get()->FindObjectBindingGuid());
165     Если (!SectionInterface)
167       Переходит к следующей итерации — continue;
169     Объявляет — const TSharedPtr<FSectionModel> SectionModel = SectionModelStorage->CreateModelForSection(Section, SectionInterface.ToSharedRef());
172     Вызывает SectionChildren.AddChild(SectionModel)
173     Вызывает SectionModel->SetLinkedOutlinerItem(CastViewModel<IOutlinerExtension>(AsShared()))
175     Вызывает LayoutBuilder.RefreshLayout(SectionModel)
179 Иначе
179   Если (IMovieSceneChannelDecoration* ChannelDecoration = Cast<IMovieSceneChannelDecoration>(Decoration))
181     Если (!TrackEditor)
183       Завершает вызов без значения
186     Объявляет — UMovieSceneSection* ParentSection = Cast<UMovieSceneSection>(WeakDecorationContainer.Get());
187     Объявляет — TSharedPtr<FSectionModel> SectionModel;
188     Объявляет — FMovieSceneChannelProxy* ChannelProxyPtr = nullptr;
190     Если (ParentSection)
194       Объявляет — TSharedRef<ISequencerSection> NewSectionInterface = TrackEditor->MakeSectionInterface( *ParentSection, *WeakParentTrack.Get(), WeakParentTrack.Get()->FindObjectBindingGuid());
196       Записывает в SectionModel значение SectionModelStorage->CreateModelForSection(ParentSection, NewSectionInterface)
198       Объявляет — FMovieSceneChannelProxyData ChannelProxyData;
199       Вызывает ChannelDecoration->PopulateChannelProxy(ChannelProxyData)
200       Записывает в ChannelDecorationProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(ChannelProxyData))
201       Записывает в ChannelProxyPtr значение ChannelDecorationProxy.Get()
203     Иначе
207       Если (IMovieSceneSectionProviderDecoration* HostSectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Decoration))
209         Объявляет — TArrayView<TObjectPtr<UMovieSceneSection>> Sections = HostSectionProvider->GetSections();
210         Если (Sections.Num() > 0)
212           Записывает в ParentSection значение Sections[0]
215       Если (!ParentSection)
217         Завершает вызов без значения
220       Объявляет — TSharedRef<ISequencerSection> NewSectionInterface = MakeShared<FSequencerSection>(*ParentSection);
221       Записывает в SectionModel значение SectionModelStorage->CreateModelForSection(ParentSection, NewSectionInterface)
222       Вызывает SectionChildren.AddChild(SectionModel)
223       Вызывает SectionModel->SetLinkedOutlinerItem(CastViewModel<IOutlinerExtension>(AsShared()))
225       Вызывает ParentSection->InvalidateChannelProxy()
226       Записывает в ChannelProxyPtr значение &ParentSection->GetChannelProxy()
229     Объявляет — FMovieSceneChannelProxy& ChannelProxy = *ChannelProxyPtr;
230     Объявляет — TSharedPtr<ISequencerSection> SectionInterface = SectionModel->GetSectionInterface();
233     Операция — struct FChannelSortData { FMovieSceneChannelHandle Handle; const FMovieSceneChannelMetaData* MetaData; }
238     Объявляет — TArray<FChannelSortData> SortedChannels;
240     Перебор — for (const FMovieSceneChannelEntry& Entry : ChannelProxy.GetAllEntries())
242       Объявляет — TArrayView<const FMovieSceneChannelMetaData> AllMetaData = Entry.GetMetaData();
244       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < AllMetaData.Num(); ++ChannelIndex)
246         Объявляет — FChannelSortData SortData;
247         Записывает в SortData.Handle значение ChannelProxy.MakeHandle(Entry.GetChannelTypeName(), ChannelIndex)
248         Записывает в SortData.MetaData значение &AllMetaData[ChannelIndex]
249         Вызывает SortedChannels.Add(SortData)
254     Вызывает SortedChannels.Sort([](const FChannelSortData& A, const FChannelSortData& B) { return A.MetaData->SortOrder < B.MetaData->SortOrder; })
262     Объявляет — TMap<FName, TSharedPtr<FCategoryGroupModel>> CategoryGroupModels;
263     Объявляет — TMap<FName, TSharedPtr<FCategoryModel>> CategoryModels;
264     Объявляет — TMap<FName, TSharedPtr<FViewModel>> CategoryGroupTails;
266     Объявляет — TSharedPtr<FViewModel> ChannelTail;
267     Перебор — for (const FChannelSortData& ChannelData : SortedChannels)
269       Объявляет — const FMovieSceneChannelMetaData& MetaData = *ChannelData.MetaData;
270       Объявляет — FMovieSceneChannelHandle ChannelHandle = ChannelData.Handle;
272       Объявляет — FName ChannelName = MetaData.Name;
274       Объявляет — const bool bIsSubGroup = !MetaData.Group.IsEmpty();
275       Объявляет — const FName GroupName = bIsSubGroup ? FName(*MetaData.Group.ToString()) : NAME_None;
278       Объявляет — TSharedPtr<FCategoryGroupModel> CategoryGroup;
279       Если (bIsSubGroup)
281         Объявляет — TSharedPtr<FCategoryGroupModel>& ExistingCategoryGroup = CategoryGroupModels.FindOrAdd(GroupName);
283         Если (!ExistingCategoryGroup)
285           Записывает в ExistingCategoryGroup значение MakeShared<FCategoryGroupModel>(GroupName, MetaData.Group, MetaData.GetGroupTooltipTextDelegate)
286           Вызывает OutlinerChildren.InsertChild(ExistingCategoryGroup, ChannelTail)
287           Записывает в ChannelTail значение ExistingCategoryGroup
291           Объявляет — TSharedPtr<FCategoryModel> CategoryModel = ExistingCategoryGroup->CreateTrackAreaCategory();
292           Вызывает SectionModel->GetChildList(FTrackModel::GetTopLevelChannelType()).AddChild(CategoryModel)
293           Вызывает CategoryModels.Add(GroupName, CategoryModel)
294           Вызывает TrackedSectionChildModels.Add(CategoryModel)
296         Записывает в CategoryGroup значение ExistingCategoryGroup
300       Объявляет — TSharedPtr<FChannelGroupOutlinerModel> ChannelGroupModel;
301       Если (bIsSubGroup)
303         Объявляет — FViewModelChildren CategoryChildren = CategoryGroup->GetChildList(EViewModelListType::Outliner);
304         Перебор — for (TSharedPtr<FChannelGroupOutlinerModel> ExistingGroup : CategoryChildren.IterateSubList<FChannelGroupOutlinerModel>())
306           Если (ExistingGroup && ExistingGroup->GetChannelName() == ChannelName)
308             Записывает в ChannelGroupModel значение ExistingGroup
309             Выходит из ближайшего цикла или switch — break;
313       Иначе
315         Перебор — for (TSharedPtr<FChannelGroupOutlinerModel> ExistingGroup : OutlinerChildren.IterateSubList<FChannelGroupOutlinerModel>())
317           Если (ExistingGroup && ExistingGroup->GetChannelName() == ChannelName)
319             Записывает в ChannelGroupModel значение ExistingGroup
320             Выходит из ближайшего цикла или switch — break;
325       Если (!ChannelGroupModel)
327         Записывает в ChannelGroupModel значение MakeShared<FChannelGroupOutlinerModel>(ChannelName, MetaData.DisplayText, MetaData.GetTooltipTextDelegate)
329       Иначе
332         Вызывает ChannelGroupModel->OnRecycle()
335       Если (bIsSubGroup)
337         Объявляет — TSharedPtr<FViewModel>& GroupTail = CategoryGroupTails.FindOrAdd(GroupName);
338         Вызывает CategoryGroup->GetChildList(EViewModelListType::Outliner).InsertChild(ChannelGroupModel, GroupTail)
339         Записывает в GroupTail значение ChannelGroupModel
341       Иначе
343         Вызывает OutlinerChildren.InsertChild(ChannelGroupModel, ChannelTail)
344         Записывает в ChannelTail значение ChannelGroupModel
347       Объявляет — TSharedPtr<FChannelModel> ChannelModel = MakeShared<FChannelModel>(ChannelName, SectionInterface, ChannelHandle);
348       Вызывает ChannelGroupModel->AddChannel(ChannelModel)
349       Вызывает ChannelModel->SetLinkedOutlinerItem(ChannelGroupModel.ToSharedRef())
350       Вызывает ChannelModel->Initialize(SectionInterface, ChannelHandle)
354       Если (bIsSubGroup)
356         Вызывает CategoryModels[GroupName]->GetChildList(EViewModelListType::Generic).AddChild(ChannelModel)
358       Иначе
360         Вызывает SectionModel->GetChildList(FTrackModel::GetTopLevelChannelType()).AddChild(ChannelModel)
363       Вызывает TrackedSectionChildModels.Add(ChannelModel)
367     Перебор — for (const auto& Pair : CategoryGroupModels)
369       Вызывает Pair.Value->RecomputeSizing()
```

<a id="sym-1089775"></a>

## UE::Sequencer::FDecorationOutlinerModel::OnConstruct::__anond69cb11e0102

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 255 · function

```
UE::Sequencer::FDecorationOutlinerModel::OnConstruct::__anond69cb11e0102(const FChannelSortData& A, const FChannelSortData& B)
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — []
256 Возвращает A.MetaData->SortOrder < B.MetaData->SortOrder
```

<a id="sym-1089776"></a>

## UE::Sequencer::FDecorationOutlinerModel::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 377 · function

```
void UE::Sequencer::FDecorationOutlinerModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 377–399

```
379 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
380 Если (!EditorViewModel.IsValid())
382   Завершает вызов без значения
385 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
386 Если (!Sequencer.IsValid())
388   Завершает вызов без значения
391 Объявляет — UObject* Decoration = WeakDecoration.Get();
392 Если (Decoration && Decoration->Implements<UMovieSceneSectionProviderDecoration>())
394   Объявляет — const TArray<TWeakObjectPtr<>> TrackAreaModels = SequencerHelpers::GetSectionObjectsFromTrackAreaModels(GetTrackAreaModelList());
395   Вызывает SequencerHelpers::BuildEditSectionMenu(Sequencer, TrackAreaModels, MenuBuilder, true)
398 Вызывает FOutlinerItemModel::BuildContextMenu(MenuBuilder)
```

<a id="sym-1089777"></a>

## UE::Sequencer::FDecorationOutlinerModel::BuildSidebarMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 401 · function

```
void UE::Sequencer::FDecorationOutlinerModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

Передаёт управление BuildContextMenu с аргументами MenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает BuildContextMenu(MenuBuilder)
```

<a id="sym-1089778"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetOutlinerSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 409 · function

```
FOutlinerSizing UE::Sequencer::FDecorationOutlinerModel::GetOutlinerSizing() const
```

AST · строки 409–419

```
411 Объявляет — const TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor();
412 Объявляет — const FViewDensityInfo Density = Editor ? Editor->GetViewDensity() : FViewDensityInfo();
413 Объявляет — float Height = Density.UniformHeight.Get(SequencerLayoutConstants::SectionAreaDefaultHeight);
414 Если (auto It = SectionModelList.Iterate<FSectionModel>().begin(); It != SectionModelList.Iterate<FSectionModel>().end())
416   Записывает в Height значение (*It)->GetSectionInterface()->GetSectionHeight(Density)
418 Возвращает FOutlinerSizing(Height)
```

<a id="sym-1089779"></a>

## UE::Sequencer::FDecorationOutlinerModel::BuildAddDecorationSubMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 421 · function

```
TSharedRef<SWidget> UE::Sequencer::FDecorationOutlinerModel::BuildAddDecorationSubMenu(TSharedPtr<FEditorViewModel> Editor) const
```

AST · строки 421–441

```
423 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
424 Объявляет — const TObjectPtr<UObject> Decoration = WeakDecoration.Get();
426 Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerEditor = Editor->CastThisShared<FSequencerEditorViewModel>();
427 Если (!SequencerEditor)
429   Возвращает MenuBuilder.MakeWidget()
432 Объявляет — FGuid ObjectBindingID = WeakParentTrack.IsValid() ? WeakParentTrack->FindObjectBindingGuid() : FGuid();
434 Если (Decoration)
436   Объявляет — UMovieSceneDecorationContainerObject* DecorationContainer = Decoration->GetTypedOuter<UMovieSceneDecorationContainerObject>();
437   Вызывает SequencerHelpers::BuildDecorationMenu(MenuBuilder, DecorationContainer, ObjectBindingID, SequencerEditor->GetSequencer())
440 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1089780"></a>

## UE::Sequencer::FDecorationOutlinerModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 443 · function

```
TSharedPtr<SWidget> UE::Sequencer::FDecorationOutlinerModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 443–482

```
445 Если (InColumnName == FCommonOutlinerNames::Add)
447   Возвращает MakeAddButton( LOCTEXT("AddModifier", "Modifier"), FOnGetContent::CreateSP( this, &FDecorationOutlinerModel::BuildAddDecorationSubMenu, InParams.Editor ), InParams.Editor )
457 Если (InColumnName == FCommonOutlinerNames::Edit)
459   Если (UObject* Decoration = WeakDecoration.Get())
461     Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
462     Объявляет — TWeakPtr<ISequencer> WeakSequencer = SequenceModel ? SequenceModel->GetSequencer() : nullptr;
463     Если (TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin())
465       Если (ISequencerDecorationEditor* DecorationEditor = SequencerPtr->FindDecorationEditor(Decoration->GetClass()))
467         Объявляет — TSharedPtr<SWidget> Widget = DecorationEditor->CreateOutlinerWidget(*Decoration, WeakSequencer);
468         Если (Widget)
470           Возвращает Widget
476 Если (TrackEditor)
478   Объявляет — const FBuildColumnWidgetParams Params(SharedThis(this), InParams);
479   Возвращает TrackEditor->BuildOutlinerColumnWidget(Params, InColumnName)
481 Возвращает nullptr
```

<a id="sym-1089781"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetLabel

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 484 · function

```
FText UE::Sequencer::FDecorationOutlinerModel::GetLabel() const
```

AST · строки 484–491

```
486 Если (UObject* Decoration = WeakDecoration.Get())
488   Возвращает Decoration->GetClass()->GetDisplayNameText()
490 Возвращает FText::GetEmpty()
```

<a id="sym-1089782"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetIconBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 493 · function

```
const FSlateBrush * UE::Sequencer::FDecorationOutlinerModel::GetIconBrush() const
```

AST · строки 493–510

```
495 Если (UObject* Decoration = WeakDecoration.Get())
497   Объявляет — TSharedPtr<FSequenceModel> SequenceModel = FindAncestorOfType<FSequenceModel>();
498   Если (SequenceModel)
500     Если (TSharedPtr<ISequencer> SequencerPtr = SequenceModel->GetSequencer())
502       Если (ISequencerDecorationEditor* DecorationEditor = SequencerPtr->FindDecorationEditor(Decoration->GetClass()))
504         Возвращает DecorationEditor->GetIconBrush()
509 Возвращает nullptr
```

<a id="sym-1089783"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetSectionModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 512 · function

```
FViewModelChildren UE::Sequencer::FDecorationOutlinerModel::GetSectionModels()
```

Возвращает результат GetChildrenForList с аргументами &SectionModelList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает GetChildrenForList(&SectionModelList)
```

<a id="sym-1089784"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetTopLevelChannels

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 517 · function

```
FViewModelChildren UE::Sequencer::FDecorationOutlinerModel::GetTopLevelChannels()
```

Возвращает результат GetChildrenForList с аргументами &DecoratorList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает GetChildrenForList(&DecoratorList)
```

<a id="sym-1089785"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetTrackAreaParameters

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 526 · function

```
FTrackAreaParameters UE::Sequencer::FDecorationOutlinerModel::GetTrackAreaParameters() const
```

AST · строки 526–534

```
528 Объявляет — FTrackAreaParameters Parameters;
531 Объявляет — const bool bHasOwnSection = SectionModelList.Iterate<FSectionModel>().begin() != SectionModelList.Iterate<FSectionModel>().end();
532 Записывает в Parameters.LaneType значение bHasOwnSection ? ETrackAreaLaneType::Nested : ETrackAreaLaneType::Inline
533 Возвращает Parameters
```

<a id="sym-1089786"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetTrackAreaModelList

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 536 · function

```
FViewModelVariantIterator UE::Sequencer::FDecorationOutlinerModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к SectionModelList и возвращает результат.

AST · строки 536–539

```
538 Возвращает &SectionModelList
```

<a id="sym-1089787"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 541 · function

```
FViewModelVariantIterator UE::Sequencer::FDecorationOutlinerModel::GetTopLevelChildTrackAreaModels() const
```

Применяет унарный оператор & к DecoratorList и возвращает результат.

AST · строки 541–544

```
543 Возвращает &DecoratorList
```

<a id="sym-1089788"></a>

## UE::Sequencer::FDecorationOutlinerModel::CanDelete

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 550 · function

```
bool UE::Sequencer::FDecorationOutlinerModel::CanDelete(FText * OutErrorMessage) const
```

AST · строки 550–553

```
552 Возвращает WeakDecoration.IsValid() && WeakDecorationContainer.IsValid()
```

<a id="sym-1089789"></a>

## UE::Sequencer::FDecorationOutlinerModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 555 · function

```
void UE::Sequencer::FDecorationOutlinerModel::Delete()
```

AST · строки 555–570

```
557 Объявляет — UMovieSceneDecorationContainerObject* DecorationContainer = WeakDecorationContainer.Get();
558 Объявляет — UMovieSceneTrack* ParentTrack = WeakParentTrack.Get();
559 Объявляет — UObject* Decoration = WeakDecoration.Get();
561 Если (!DecorationContainer || !ParentTrack || !Decoration)
563   Завершает вызов без значения
566 Вызывает ParentTrack->Modify()
567 Вызывает DecorationContainer->Modify()
569 Вызывает DecorationContainer->RemoveDecoration(Decoration->GetClass())
```

<a id="sym-1089790"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetLockState

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 576 · function

```
ELockableLockState UE::Sequencer::FDecorationOutlinerModel::GetLockState() const
```

AST · строки 576–598

```
578 Объявляет — int32 NumSections = 0;
579 Объявляет — int32 NumLockedSections = 0;
581 Перебор — for (const TViewModelPtr<FSectionModel>& Section : SectionModelList.Iterate<FSectionModel>())
583   Операция — ++NumSections
585   Объявляет — const UMovieSceneSection* SectionObject = Section->GetSection();
586   Если (SectionObject && SectionObject->IsLocked())
588     Операция — ++NumLockedSections
592 Если (NumSections == 0 || NumLockedSections == 0)
594   Возвращает ELockableLockState::None
597 Возвращает NumLockedSections == NumSections ? ELockableLockState::Locked : ELockableLockState::PartiallyLocked
```

<a id="sym-1089791"></a>

## UE::Sequencer::FDecorationOutlinerModel::SetIsLocked

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 600 · function

```
void UE::Sequencer::FDecorationOutlinerModel::SetIsLocked(bool bIsLocked)
```

AST · строки 600–611

```
602 Перебор — for (const TViewModelPtr<FSectionModel>& Section : SectionModelList.Iterate<FSectionModel>())
604   Объявляет — UMovieSceneSection* SectionObject = Section->GetSection();
605   Если (SectionObject && SectionObject->IsLocked() != bIsLocked)
607     Вызывает SectionObject->Modify()
608     Вызывает SectionObject->SetIsLocked(bIsLocked)
```

<a id="sym-1089792"></a>

## UE::Sequencer::FDecorationOutlinerModel::GetDecoration

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 614 · function

```
UObject * UE::Sequencer::FDecorationOutlinerModel::GetDecoration() const
```

Возвращает результат WeakDecoration.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает WeakDecoration.Get()
```

<a id="sym-1089793"></a>

## UE::Sequencer::FDecorationOutlinerModel::IsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 619 · function

```
bool UE::Sequencer::FDecorationOutlinerModel::IsMuted() const
```

AST · строки 619–628

```
621 Объявляет — UMovieSceneDecorationContainerObject* Container = WeakDecorationContainer.Get();
622 Объявляет — UObject* Decoration = WeakDecoration.Get();
623 Если (Container && Decoration)
625   Возвращает Container->IsDecorationMuted(Decoration)
627 Возвращает false
```

<a id="sym-1089794"></a>

## UE::Sequencer::FDecorationOutlinerModel::SetIsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 630 · function

```
void UE::Sequencer::FDecorationOutlinerModel::SetIsMuted(bool bIsMuted)
```

AST · строки 630–667

```
632 Объявляет — UMovieSceneDecorationContainerObject* Container = WeakDecorationContainer.Get();
633 Объявляет — UObject* Decoration = WeakDecoration.Get();
634 Если (!Container || !Decoration)
636   Завершает вызов без значения
639 Вызывает Container->SetDecorationMuted(Decoration, bIsMuted)
641 Если (IMovieSceneChannelDecoration* ChannelDecoration = Cast<IMovieSceneChannelDecoration>(Decoration))
643   Вызывает ChannelDecoration->InvalidateDecorationChannelProxy()
646 Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Decoration))
648   Вызывает SectionProvider->MarkStructureChanged()
652 Если (TSharedPtr<FSharedViewModelData> CachedSharedData = GetSharedData())
654   Если (FOutlinerCacheExtension* OutlinerCache = CachedSharedData->CastThis<FOutlinerCacheExtension>())
656     Вызывает OutlinerCache->UpdateCachedFlags()
660 Если (TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor())
662   Если (TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer())
664     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1089795"></a>

## UE::Sequencer::FDecorationOutlinerModel::IsDeactivated

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 669 · function

```
bool UE::Sequencer::FDecorationOutlinerModel::IsDeactivated() const
```

AST · строки 669–678

```
671 Объявляет — UMovieSceneDecorationContainerObject* Container = WeakDecorationContainer.Get();
672 Объявляет — UObject* Decoration = WeakDecoration.Get();
673 Если (Container && Decoration)
675   Возвращает Container->IsDecorationDisabled(Decoration)
677 Возвращает false
```

<a id="sym-1089796"></a>

## UE::Sequencer::FDecorationOutlinerModel::SetIsDeactivated

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 680 · function

```
void UE::Sequencer::FDecorationOutlinerModel::SetIsDeactivated(bool bInIsDeactivated)
```

AST · строки 680–717

```
682 Объявляет — UMovieSceneDecorationContainerObject* Container = WeakDecorationContainer.Get();
683 Объявляет — UObject* Decoration = WeakDecoration.Get();
684 Если (!Container || !Decoration)
686   Завершает вызов без значения
689 Вызывает Container->SetDecorationDisabled(Decoration, bInIsDeactivated)
691 Если (IMovieSceneChannelDecoration* ChannelDecoration = Cast<IMovieSceneChannelDecoration>(Decoration))
693   Вызывает ChannelDecoration->InvalidateDecorationChannelProxy()
696 Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Decoration))
698   Вызывает SectionProvider->MarkStructureChanged()
702 Если (TSharedPtr<FSharedViewModelData> CachedSharedData = GetSharedData())
704   Если (FOutlinerCacheExtension* OutlinerCache = CachedSharedData->CastThis<FOutlinerCacheExtension>())
706     Вызывает OutlinerCache->UpdateCachedFlags()
710 Если (TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor())
712   Если (TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer())
714     Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1089797"></a>

## UE::Sequencer::FDecorationOutlinerModel::IsDimmed

Source/Editor/Sequencer/Private/MVVM/ViewModels/DecorationOutlinerModel.cpp, строка 719 · function

```
bool UE::Sequencer::FDecorationOutlinerModel::IsDimmed() const
```

AST · строки 719–728

```
721 Объявляет — UMovieSceneDecorationContainerObject* Container = WeakDecorationContainer.Get();
722 Объявляет — UObject* Decoration = WeakDecoration.Get();
723 Если (Container && Decoration)
725   Возвращает !Container->IsDecorationActive(Decoration)
727 Возвращает false
```

<a id="sym-1089798"></a>

## UE::Sequencer::FFolderModel::FFolderModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 45 · function

```
UE::Sequencer::FFolderModel::FFolderModel(UMovieSceneFolder * Folder)
```

AST · строки 45–51

```
46 Инициализирует — : TrackAreaList(EViewModelListType::TrackArea) , WeakFolder(Folder) , OwnerModel(nullptr)
50 Вызывает RegisterChildList(&TrackAreaList)
```

<a id="sym-1089799"></a>

## UE::Sequencer::FFolderModel::~FFolderModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 53 · function

```
UE::Sequencer::FFolderModel::~FFolderModel()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1089800"></a>

## UE::Sequencer::FFolderModel::GetFolder

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 57 · function

```
UMovieSceneFolder * UE::Sequencer::FFolderModel::GetFolder() const
```

Возвращает результат WeakFolder.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает WeakFolder.Get()
```

<a id="sym-1089801"></a>

## UE::Sequencer::FFolderModel::OnConstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 62 · function

```
void UE::Sequencer::FFolderModel::OnConstruct()
```

AST · строки 62–78

```
64 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
66 Записывает в OwnerModel значение FindAncestorOfType<FSequenceModel>().Get()
68 Вызывает check(Folder && OwnerModel)
70 Вызывает SetIdentifier(Folder->GetFolderName())
72 Если (!IsLinked())
74   Вызывает Folder->EventHandlers.Link(this)
77 Вызывает RepopulateChildren()
```

<a id="sym-1089802"></a>

## UE::Sequencer::FFolderModel::RepopulateChildren

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 80 · function

```
void UE::Sequencer::FFolderModel::RepopulateChildren()
```

AST · строки 80–148

```
82 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
83 Если (!Folder)
85   Вызывает DiscardAllChildren()
86   Завершает вызов без значения
89 Объявляет — FTrackModelStorageExtension* TrackStorage = OwnerModel->CastDynamic<FTrackModelStorageExtension>();
90 Объявляет — FObjectBindingModelStorageExtension* ObjectBindingStorage = OwnerModel->CastDynamic<FObjectBindingModelStorageExtension>();
91 Объявляет — FFolderModelStorageExtension* FolderStorage = OwnerModel->CastDynamic<FFolderModelStorageExtension>();
93 Объявляет — TSharedPtr<FFolderModel> This = SharedThis(this);
95 Объявляет — FViewModelChildren TrackAreaChildren = GetChildrenForList(&TrackAreaList);
96 Объявляет — FViewModelChildren OutlinerChildren = GetChildrenForList(&OutlinerChildList);
99 Если (!LayerBar)
101   Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
102   Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
104   Если (Sequencer->GetSequencerSettings()->GetShowLayerBars())
106     Записывает в LayerBar значение MakeShared<FLayerBarModel>(This)
107     Вызывает LayerBar->SetLinkedOutlinerItem(SharedThis(this))
109     Вызывает TrackAreaChildren.AddChild(LayerBar)
114 Объявляет — FScopedViewModelListHead RecycledOutliner(This, EViewModelListType::Recycled);
115 Вызывает OutlinerChildren.MoveChildrenTo<IRecyclableExtension>(RecycledOutliner.GetChildren(), IRecyclableExtension::CallOnRecycle)
118 Перебор — for (UMovieSceneFolder* ChildFolder : Folder->GetChildFolders())
120   Объявляет — TSharedPtr<FFolderModel> ChildModel = FolderStorage->CreateModelForFolder(ChildFolder, This);
121   Вызывает OutlinerChildren.AddChild(ChildModel)
125 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
126 Если (MovieScene)
128   Перебор — for (const FGuid& ObjectBinding : Folder->GetChildObjectBindings())
130     Объявляет — const FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBinding);
131     Если (ensureMsgf(Binding, TEXT("Folder '%s' contains an invalid binding reference ID: %s"), *Folder->GetFolderName().ToString(), *LexToString(ObjectBinding)))
133       Объявляет — TSharedPtr<FViewModel> ObjectModel = ObjectBindingStorage->GetOrCreateModelForBinding(*Binding);
134       Вызывает OutlinerChildren.AddChild(ObjectModel)
140 Перебор — for (UMovieSceneTrack* Track : Folder->GetChildTracks())
142   Если (Track)
144     Объявляет — TSharedPtr<FTrackModel> TrackModel = TrackStorage->CreateModelForTrack(Track, This);
145     Вызывает OutlinerChildren.AddChild(TrackModel)
```

<a id="sym-1089803"></a>

## UE::Sequencer::FFolderModel::OnPostUndo

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 150 · function

```
void UE::Sequencer::FFolderModel::OnPostUndo()
```

Передаёт управление RepopulateChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает RepopulateChildren()
```

<a id="sym-1089804"></a>

## UE::Sequencer::FFolderModel::OnTrackAdded

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 155 · function

```
void UE::Sequencer::FFolderModel::OnTrackAdded(UMovieSceneTrack * Track)
```

AST · строки 155–161

```
157 Объявляет — FTrackModelStorageExtension* TrackStorage = OwnerModel->CastDynamic<FTrackModelStorageExtension>();
158 Объявляет — TSharedPtr<FTrackModel> TrackModel = TrackStorage->CreateModelForTrack(Track, AsShared());
160 Вызывает GetChildrenForList(&OutlinerChildList).AddChild(TrackModel)
```

<a id="sym-1089805"></a>

## UE::Sequencer::FFolderModel::OnTrackRemoved

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 163 · function

```
void UE::Sequencer::FFolderModel::OnTrackRemoved(UMovieSceneTrack * Track)
```

AST · строки 163–174

```
165 Объявляет — TSharedPtr<FTrackModel> TrackModel = GetChildrenOfType<FTrackModel>().FindBy(Track, &FTrackModel::GetTrack);
166 Если (TrackModel)
171   Вызывает OwnerModel->GetChildList(EViewModelListType::Outliner) .AddChild(TrackModel)
```

<a id="sym-1089806"></a>

## UE::Sequencer::FFolderModel::OnObjectBindingAdded

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 176 · function

```
void UE::Sequencer::FFolderModel::OnObjectBindingAdded(const FGuid & ObjectBinding)
```

AST · строки 176–191

```
178 Объявляет — TSharedPtr<FFolderModel> This = SharedThis(this);
180 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
181 Объявляет — const FMovieSceneBinding* Binding = MovieScene ? MovieScene->FindBinding(ObjectBinding) : nullptr;
182 Если (ensure(Binding))
184   Объявляет — FObjectBindingModelStorageExtension* ObjectBindingStorage = OwnerModel->CastDynamic<FObjectBindingModelStorageExtension>();
186   Объявляет — TSharedPtr<FViewModel> ObjectModel = ObjectBindingStorage->GetOrCreateModelForBinding(*Binding);
188   Вызывает GetChildList(EViewModelListType::Outliner) .AddChild(ObjectModel)
```

<a id="sym-1089807"></a>

## UE::Sequencer::FFolderModel::OnObjectBindingRemoved

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 193 · function

```
void UE::Sequencer::FFolderModel::OnObjectBindingRemoved(const FGuid & ObjectBinding)
```

AST · строки 193–204

```
195 Объявляет — TSharedPtr<FObjectBindingModel> ObjectModel = GetChildrenOfType<FObjectBindingModel>().FindBy(ObjectBinding, &FObjectBindingModel::GetObjectGuid);
196 Если (ObjectModel)
201   Вызывает OwnerModel->GetChildList(EViewModelListType::Outliner) .AddChild(ObjectModel)
```

<a id="sym-1089808"></a>

## UE::Sequencer::FFolderModel::OnChildFolderAdded

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 206 · function

```
void UE::Sequencer::FFolderModel::OnChildFolderAdded(UMovieSceneFolder * Folder)
```

AST · строки 206–215

```
208 Объявляет — TSharedPtr<FFolderModel> This = SharedThis(this);
210 Объявляет — FFolderModelStorageExtension* FolderStorage = OwnerModel->CastDynamic<FFolderModelStorageExtension>();
211 Объявляет — TSharedPtr<FFolderModel> ChildModel = FolderStorage->CreateModelForFolder(Folder, This);
213 Вызывает GetChildList(EViewModelListType::Outliner) .AddChild(ChildModel)
```

<a id="sym-1089809"></a>

## UE::Sequencer::FFolderModel::OnChildFolderRemoved

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 217 · function

```
void UE::Sequencer::FFolderModel::OnChildFolderRemoved(UMovieSceneFolder * Folder)
```

AST · строки 217–226

```
219 Объявляет — TSharedPtr<FFolderModel> FolderModel = GetChildrenOfType<FFolderModel>().FindBy(Folder, &FFolderModel::GetFolder);
220 Если (FolderModel)
224   Вызывает FolderModel->RemoveFromParent()
```

<a id="sym-1089810"></a>

## UE::Sequencer::FFolderModel::GetOutlinerSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 228 · function

```
FOutlinerSizing UE::Sequencer::FFolderModel::GetOutlinerSizing() const
```

AST · строки 228–234

```
230 Объявляет — const float CompactHeight = 28.f;
231 Объявляет — const TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor();
232 Объявляет — FViewDensityInfo Density = Editor ? Editor->GetViewDensity() : FViewDensityInfo();
233 Возвращает FOutlinerSizing(Density.UniformHeight.Get(CompactHeight))
```

<a id="sym-1089811"></a>

## UE::Sequencer::FFolderModel::GetIdentifierForGrouping

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 236 · function

```
void UE::Sequencer::FFolderModel::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

AST · строки 236–239

```
238 Вызывает FOutlinerItemModel::GetIdentifier().ToString(OutString)
```

<a id="sym-1089812"></a>

## UE::Sequencer::FFolderModel::GetTrackAreaParameters

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 241 · function

```
FTrackAreaParameters UE::Sequencer::FFolderModel::GetTrackAreaParameters() const
```

AST · строки 241–246

```
243 Объявляет — FTrackAreaParameters Params;
244 Записывает в Params.LaneType значение ETrackAreaLaneType::Inline
245 Возвращает Params
```

<a id="sym-1089813"></a>

## UE::Sequencer::FFolderModel::GetTrackAreaModelList

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 248 · function

```
FViewModelVariantIterator UE::Sequencer::FFolderModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к TrackAreaList и возвращает результат.

AST · строки 248–251

```
250 Возвращает &TrackAreaList
```

<a id="sym-1089814"></a>

## UE::Sequencer::FFolderModel::CanRename

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 253 · function

```
bool UE::Sequencer::FFolderModel::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–256

```
255 Возвращает true
```

<a id="sym-1089815"></a>

## UE::Sequencer::FFolderModel::Rename

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 258 · function

```
void UE::Sequencer::FFolderModel::Rename(const FText & NewName)
```

AST · строки 258–291

```
260 Объявляет — UMovieSceneFolder* FolderObject = WeakFolder.Get();
261 Если (!FolderObject)
263   Завершает вызов без значения
266 Объявляет — FName DesiredName(*NewName.ToString());
267 Если (FolderObject->GetFolderName() != FName(*NewName.ToString()))
269   Объявляет — TArray<FName> SiblingNames;
271   Объявляет — TSharedPtr<FViewModel> Parent = GetParent();
272   Если (ensure(Parent))
274     Перебор — for (TSharedPtr<FFolderModel> Sibling : Parent->GetChildrenOfType<FFolderModel>())
276       Объявляет — UMovieSceneFolder* SiblingFolder = Sibling->GetFolder();
277       Если (SiblingFolder != FolderObject)
279         Вызывает SiblingNames.Add(SiblingFolder->GetFolderName())
284   Объявляет — FName UniqueName = FSequencerUtilities::GetUniqueName(DesiredName, SiblingNames);
286   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT( "SequencerFolderNode", "RenameFolder", "Rename folder." ) );
287   Вызывает FolderObject->SetFolderName( UniqueName )
289   Вызывает SetIdentifier(UniqueName)
```

<a id="sym-1089816"></a>

## UE::Sequencer::FFolderModel::CanDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 293 · function

```
bool UE::Sequencer::FFolderModel::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 293–296

```
295 Возвращает true
```

<a id="sym-1089817"></a>

## UE::Sequencer::FFolderModel::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 298 · function

```
void UE::Sequencer::FFolderModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 298–330

```
300 Объявляет — const TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(GetEditor()->GetSequencer());
301 Объявляет — const bool bIsReadOnly = Sequencer->GetRootMovieSceneSequence()->GetMovieScene()->IsReadOnly();
303 Вызывает MenuBuilder.BeginSection("ObjectBindings")
304 Если (!bIsReadOnly)
306   Вызывает Sequencer->BuildAddObjectBindingsMenu(MenuBuilder)
308 Вызывает MenuBuilder.EndSection()
310 Вызывает MenuBuilder.BeginSection("AddTracks")
311 Если (!bIsReadOnly)
313   Вызывает Sequencer->BuildAddTrackMenu(MenuBuilder)
315 Вызывает MenuBuilder.EndSection()
317 Вызывает FOutlinerItemModel::BuildContextMenu(MenuBuilder)
319 Вызывает MenuBuilder.BeginSection("Folder", LOCTEXT("FolderContextMenuSectionName", "Folder"))
321 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetColor", "Set Color"), LOCTEXT("SetColorTooltip", "Set the color for the selected folders"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FFolderModel::SetFolderColor)) )
329 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1089818"></a>

## UE::Sequencer::FFolderModel::BuildSidebarMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 332 · function

```
void UE::Sequencer::FFolderModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 332–346

```
334 Вызывает FOutlinerItemModel::BuildSidebarMenu(MenuBuilder)
336 Вызывает MenuBuilder.BeginSection(TEXT("Folder"), LOCTEXT("FolderContextMenuSectionName", "Folder"))
338 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SetColor", "Set Color"), LOCTEXT("SetColorTooltip", "Set the color for the selected folders"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FFolderModel::SetFolderColor)) )
345 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1089819"></a>

## UE::Sequencer::FFolderModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 348 · function

```
TSharedPtr<SWidget> UE::Sequencer::FFolderModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 348–377

```
350 Операция — class SOutlinerFolderView : public SOutlinerItemViewBase { public: void Construct(const FArguments& InArgs, TWeakPtr<FFolderModel> InWeakModel, TWeakPtr<FEditorViewModel> InWeakEditor, const TSharedRef<ISequencerTreeViewRow>& InTableRow) { IsExpandedAttribute = MakeAttributeSP(&InTableRow.Get(), &ISequencerTreeViewRow::IsItemExpanded); SOutlinerItemViewBase::Construct(InArgs, TWeakViewModelPtr<IOutlinerExtension>(InWeakModel), InWeakEditor, InTableRow); } const FSlateBrush* GetIconBrush() const { return IsExpandedAttribute.Get() ? FAppStyle::GetBrush( "ContentBrowser.AssetTreeFolderOpen" ) : FAppStyle::GetBrush( "ContentBrowser.AssetTreeFolderClosed" ); } TAttribute<bool> IsExpandedAttribute; }
371 Если (InColumnName == FCommonOutlinerNames::Label)
373   Возвращает SNew(SOutlinerFolderView, SharedThis(this), InParams.Editor, InParams.TreeViewRow)
376 Возвращает nullptr
```

<a id="sym-1089820"></a>

## UE::Sequencer::FFolderModel::CreateOutlinerViewForColumn::SOutlinerFolderView::Construct

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 354 · function

```
void UE::Sequencer::FFolderModel::CreateOutlinerViewForColumn::SOutlinerFolderView::Construct(const FArguments & InArgs,TWeakPtr<FFolderModel> InWeakModel,TWeakPtr<FEditorViewModel> InWeakEditor,const TSharedRef<ISequencerTreeViewRow> & InTableRow)
```

AST · строки 354–359

```
356 Записывает в IsExpandedAttribute значение MakeAttributeSP(&InTableRow.Get(), &ISequencerTreeViewRow::IsItemExpanded)
358 Вызывает SOutlinerItemViewBase::Construct(InArgs, TWeakViewModelPtr<IOutlinerExtension>(InWeakModel), InWeakEditor, InTableRow)
```

<a id="sym-1089821"></a>

## UE::Sequencer::FFolderModel::CreateOutlinerViewForColumn::SOutlinerFolderView::GetIconBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 361 · function

```
const FSlateBrush * UE::Sequencer::FFolderModel::CreateOutlinerViewForColumn::SOutlinerFolderView::GetIconBrush() const
```

AST · строки 361–366

```
363 Возвращает IsExpandedAttribute.Get() ? FAppStyle::GetBrush( "ContentBrowser.AssetTreeFolderOpen" ) : FAppStyle::GetBrush( "ContentBrowser.AssetTreeFolderClosed" )
```

<a id="sym-1089822"></a>

## UE::Sequencer::FFolderModel::SetFolderColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 379 · function

```
void UE::Sequencer::FFolderModel::SetFolderColor()
```

AST · строки 379–409

```
381 Записывает в bFolderPickerWasCancelled значение false
382 Вызывает InitialFolderColors.Empty()
384 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
385 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
387 Объявляет — TArray<UMovieSceneFolder*> MovieSceneFolders;
388 Вызывает Sequencer->GetSelectedFolders(MovieSceneFolders)
390 Если (MovieSceneFolders.Num() == 0)
392   Завершает вызов без значения
395 Перебор — for (UMovieSceneFolder* MovieSceneFolder : MovieSceneFolders)
397   Вызывает InitialFolderColors.Add(MovieSceneFolder, MovieSceneFolder->GetFolderColor())
400 Объявляет — FColorPickerArgs PickerArgs;
401 Записывает в PickerArgs.bUseAlpha значение false
402 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma) )
403 Записывает в PickerArgs.InitialColor значение (*InitialFolderColors.CreateIterator()).Value.ReinterpretAsLinear()
404 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FFolderModel::OnColorPickerPicked)
405 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &FFolderModel::OnColorPickerClosed)
406 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &FFolderModel::OnColorPickerCancelled )
408 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-1089823"></a>

## UE::Sequencer::FFolderModel::OnColorPickerPicked

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 411 · function

```
void UE::Sequencer::FFolderModel::OnColorPickerPicked(FLinearColor NewFolderColor)
```

AST · строки 411–423

```
413 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
414 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
416 Объявляет — TArray<UMovieSceneFolder*> MovieSceneFolders;
417 Вызывает Sequencer->GetSelectedFolders(MovieSceneFolders)
419 Перебор — for (UMovieSceneFolder* MovieSceneFolder : MovieSceneFolders)
421   Вызывает MovieSceneFolder->SetFolderColor(NewFolderColor.ToFColor(false))
```

<a id="sym-1089824"></a>

## UE::Sequencer::FFolderModel::OnColorPickerClosed

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 425 · function

```
void UE::Sequencer::FFolderModel::OnColorPickerClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 425–447

```
427 Если (!bFolderPickerWasCancelled)
429   Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
430   Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
432   Объявляет — TArray<UMovieSceneFolder*> MovieSceneFolders;
433   Вызывает Sequencer->GetSelectedFolders(MovieSceneFolders)
435   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("SequencerFolderNode", "SetFolderColor", "Set Folder Color"));
437   Перебор — for (UMovieSceneFolder* MovieSceneFolder : MovieSceneFolders)
439     Объявляет — FColor CurrentColor = MovieSceneFolder->GetFolderColor();
440     Объявляет — FColor InitialFolderColor = InitialFolderColors.Contains(MovieSceneFolder) ? InitialFolderColors[MovieSceneFolder] : FColor();
441     Вызывает MovieSceneFolder->SetFolderColor(InitialFolderColor)
442     Вызывает MovieSceneFolder->Modify()
443     Вызывает MovieSceneFolder->SetFolderColor(CurrentColor)
446 Вызывает InitialFolderColors.Empty()
```

<a id="sym-1089825"></a>

## UE::Sequencer::FFolderModel::OnColorPickerCancelled

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 449 · function

```
void UE::Sequencer::FFolderModel::OnColorPickerCancelled(FLinearColor NewFolderColor)
```

AST · строки 449–468

```
451 Записывает в bFolderPickerWasCancelled значение true
453 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
454 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
456 Объявляет — TArray<UMovieSceneFolder*> MovieSceneFolders;
457 Вызывает Sequencer->GetSelectedFolders(MovieSceneFolders)
459 Перебор — for (UMovieSceneFolder* MovieSceneFolder : MovieSceneFolders)
461   Если (InitialFolderColors.Contains(MovieSceneFolder))
463     Вызывает MovieSceneFolder->SetFolderColor(InitialFolderColors[MovieSceneFolder])
467 Вызывает InitialFolderColors.Empty()
```

<a id="sym-1089826"></a>

## UE::Sequencer::FFolderModel::GetLabel

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 470 · function

```
FText UE::Sequencer::FFolderModel::GetLabel() const
```

AST · строки 470–474

```
472 Объявляет — UMovieSceneFolder* Folder = GetFolder();
473 Возвращает Folder ? FText::FromName(Folder->GetFolderName()) : LOCTEXT("ExpiredText", "<<EXPIRED>>")
```

<a id="sym-1089827"></a>

## UE::Sequencer::FFolderModel::GetIconBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 476 · function

```
const FSlateBrush * UE::Sequencer::FFolderModel::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами  "ContentBrowser.AssetTreeFolderClosed" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает FAppStyle::GetBrush( "ContentBrowser.AssetTreeFolderClosed" )
```

<a id="sym-1089828"></a>

## UE::Sequencer::FFolderModel::GetIconTint

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 481 · function

```
FSlateColor UE::Sequencer::FFolderModel::GetIconTint() const
```

AST · строки 481–496

```
483 Объявляет — UMovieSceneFolder* Folder = GetFolder();
485 Если (!Folder)
487   Возвращает FLinearColor::White
490 Если (IsDimmed())
492   Возвращает Folder->GetFolderColor().ReinterpretAsLinear().Desaturate(0.6f)
495 Возвращает Folder->GetFolderColor()
```

<a id="sym-1089829"></a>

## UE::Sequencer::FFolderModel::GetLabelColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 498 · function

```
FSlateColor UE::Sequencer::FFolderModel::GetLabelColor() const
```

AST · строки 498–506

```
500 Если (IsDimmed())
502   Возвращает FSlateColor::UseSubduedForeground()
505 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1089830"></a>

## UE::Sequencer::FFolderModel::SortChildren

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 508 · function

```
void UE::Sequencer::FFolderModel::SortChildren()
```

AST · строки 508–511

```
510 Вызывает ISortableExtension::SortChildren(SharedThis(this), ESortingMode::Default)
```

<a id="sym-1089831"></a>

## UE::Sequencer::FFolderModel::GetSortingKey

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 513 · function

```
FSortingKey UE::Sequencer::FFolderModel::GetSortingKey() const
```

AST · строки 513–522

```
515 Объявляет — FSortingKey SortingKey;
516 Если (UMovieSceneFolder* Folder = GetFolder())
518   Записывает в SortingKey.DisplayName значение FText::FromName(Folder->GetFolderName())
519   Записывает в SortingKey.CustomOrder значение Folder->GetSortingOrder()
521 Возвращает SortingKey.PrioritizeBy(3)
```

<a id="sym-1089832"></a>

## UE::Sequencer::FFolderModel::SetCustomOrder

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 524 · function

```
void UE::Sequencer::FFolderModel::SetCustomOrder(int32 InCustomOrder)
```

AST · строки 524–530

```
526 Если (UMovieSceneFolder* Folder = GetFolder())
528   Вызывает Folder->SetSortingOrder(InCustomOrder)
```

<a id="sym-1089833"></a>

## UE::Sequencer::FFolderModel::CanAcceptDrop

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 532 · function

```
TOptional<EItemDropZone> UE::Sequencer::FFolderModel::CanAcceptDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone ItemDropZone)
```

AST · строки 532–601

```
534 Объявляет — TSharedPtr<FActorDragDropOp> ActorDragDropOp = DragDropEvent.GetOperationAs<FActorDragDropOp>();
535 Если (ActorDragDropOp)
537   Возвращает ItemDropZone
540 Объявляет — TSharedPtr<FSequencerOutlinerDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FSequencerOutlinerDragDropOp>();
541 Если (!DragDropOp)
543   Возвращает TOptional<EItemDropZone>()
546 Вызывает DragDropOp->ResetToDefaultToolTip()
552 Если (!DragDropOp->ValidateParentChildDrop(*this))
554   Возвращает TOptional<EItemDropZone>()
557 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakModel : DragDropOp->GetDraggedViewModels())
559   Объявляет — FViewModelPtr Model = WeakModel.Pin();
560   Если (!Model)
563     Переходит к следующей итерации — continue;
565   Если (Model.Get() == this || Model == TargetModel)
568     Возвращает TOptional<EItemDropZone>()
571   Если (Model->IsA<FFolderModel>())
575   Иначе
575     Если (TViewModelPtr<IObjectBindingExtension> Object = Model.ImplicitCast())
577       Если (TViewModelPtr<IObjectBindingExtension> ParentObject = Model->CastParent<IObjectBindingExtension>())
580         Возвращает TOptional<EItemDropZone>()
583     Иначе
583       Если (TViewModelPtr<FTrackModel> Track = Model.ImplicitCast())
585         Если (TViewModelPtr<IObjectBindingExtension> ParentObject = Model->CastParent<IObjectBindingExtension>())
588           Возвращает TOptional<EItemDropZone>()
591       Иначе
595         Возвращает TOptional<EItemDropZone>()
600 Возвращает ItemDropZone
```

<a id="sym-1089834"></a>

## UE::Sequencer::FFolderModel::PerformDropActors

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 603 · function

```
void UE::Sequencer::FFolderModel::PerformDropActors(const FViewModelPtr & TargetModel,TSharedPtr<FActorDragDropOp> ActorDragDropEvent,TSharedPtr<FViewModel> AttachAfter)
```

AST · строки 603–623

```
605 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
606 Если (!Folder)
608   Завершает вызов без значения
611 Объявляет — TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(GetEditor()->GetSequencer());
612 Если (!Sequencer)
614   Завершает вызов без значения
617 Объявляет — TArray<FGuid> PossessableGuids = FSequencerUtilities::AddActors(Sequencer.ToSharedRef(), ActorDragDropEvent->Actors);
619 Перебор — for (FGuid PossessableGuid : PossessableGuids)
621   Вызывает Folder->AddChildObjectBinding(PossessableGuid)
```

<a id="sym-1089835"></a>

## UE::Sequencer::FFolderModel::PerformDropOutliner

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 625 · function

```
void UE::Sequencer::FFolderModel::PerformDropOutliner(const FViewModelPtr & TargetModel,TSharedPtr<FSequencerOutlinerDragDropOp> OutlinerDragDropEvent,TSharedPtr<FViewModel> AttachAfter)
```

AST · строки 625–730

```
627 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
628 Если (!Folder)
630   Завершает вызов без значения
635 Объявляет — FViewModelChildren OutlinerChildren = GetChildList(EViewModelListType::Outliner);
637 Объявляет — UMovieScene* MovieScene = Folder->GetTypedOuter<UMovieScene>();
638 Если (MovieScene)
640   Вызывает MovieScene->SetFlags(RF_Transactional)
641   Вызывает MovieScene->Modify()
644 Перебор — for (const TWeakViewModelPtr<IOutlinerExtension>& WeakModel : OutlinerDragDropEvent->GetDraggedViewModels())
646   Объявляет — FViewModelPtr DraggedModel = WeakModel.Pin();
647   Если (!DraggedModel || DraggedModel == AttachAfter)
649     Переходит к следующей итерации — continue;
652   Объявляет — TViewModelPtr<FFolderModel> ExistingParentFolder = DraggedModel->CastParent<FFolderModel>();
653   Объявляет — UMovieSceneFolder* OldFolder = ExistingParentFolder ? ExistingParentFolder->GetFolder() : nullptr;
655   Объявляет — bool bSuccess = false;
659   Если (TSharedPtr<FFolderModel> DraggedFolderModel = DraggedModel.ImplicitCast())
661     Если (UMovieSceneFolder* DraggedFolder = DraggedFolderModel->GetFolder())
663       Если (OldFolder)
665         Вызывает OldFolder->SetFlags(RF_Transactional)
666         Вызывает OldFolder->Modify()
667         Вызывает OldFolder->RemoveChildFolder(DraggedFolder)
669       Иначе
669         Если (MovieScene)
671           Вызывает MovieScene->RemoveRootFolder(DraggedFolder)
675       Объявляет — FName FolderName = Folder->MakeUniqueChildFolderName(DraggedFolder->GetFolderName());
677       Если (FolderName != DraggedFolder->GetFolderName())
679         Вызывает DraggedFolder->SetFlags(RF_Transactional)
680         Вызывает DraggedFolder->Modify()
681         Вызывает DraggedFolder->SetFolderName(FolderName)
684       Вызывает Folder->AddChildFolder(DraggedFolder)
685       Записывает в bSuccess значение true
688   Иначе
688     Если (TSharedPtr<IObjectBindingExtension> ObjectBinding = DraggedModel.ImplicitCast())
690       Объявляет — TViewModelPtr<IObjectBindingExtension> ParentObject = DraggedModel->CastParent<IObjectBindingExtension>();
692       Если (ParentObject == nullptr)
694         Если (OldFolder)
696           Вызывает OldFolder->SetFlags(RF_Transactional)
697           Вызывает OldFolder->Modify()
698           Вызывает OldFolder->RemoveChildObjectBinding(ObjectBinding->GetObjectGuid())
701         Вызывает Folder->AddChildObjectBinding(ObjectBinding->GetObjectGuid())
702         Записывает в bSuccess значение true
705     Иначе
705       Если (TSharedPtr<FTrackModel> TrackModel = DraggedModel.ImplicitCast())
707         Объявляет — UMovieSceneTrack* Track = TrackModel->GetTrack();
708         Объявляет — TViewModelPtr<IObjectBindingExtension> ParentObject = DraggedModel->CastParent<IObjectBindingExtension>();
710         Если (ParentObject == nullptr && Track != nullptr)
712           Если (OldFolder)
714             Вызывает OldFolder->SetFlags(RF_Transactional)
715             Вызывает OldFolder->Modify()
716             Вызывает OldFolder->RemoveChildTrack(Track)
719           Вызывает Folder->AddChildTrack(Track)
720           Записывает в bSuccess значение true
724   Если (bSuccess)
727     Вызывает OutlinerChildren.InsertChild(DraggedModel, AttachAfter)
```

<a id="sym-1089836"></a>

## UE::Sequencer::FFolderModel::PerformDrop

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 732 · function

```
void UE::Sequencer::FFolderModel::PerformDrop(const FViewModelPtr & TargetModel,const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone)
```

AST · строки 732–785

```
734 Объявляет — FViewModelHierarchyOperation ScopedOperation(GetSharedData());
736 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
737 Если (!Folder)
739   Завершает вызов без значения
742 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("MoveItems", "Move into {0}"), FText::FromName(Folder->GetFolderName())));
744 Вызывает Folder->SetFlags(RF_Transactional)
745 Вызывает Folder->Modify()
747 Объявляет — TSharedPtr<FViewModel> AttachAfter;
748 Если (TargetModel)
750   Если (InItemDropZone == EItemDropZone::AboveItem)
752     Записывает в AttachAfter значение TargetModel->GetPreviousSibling()
754   Иначе
754     Если (InItemDropZone == EItemDropZone::BelowItem)
756       Записывает в AttachAfter значение TargetModel
761 Если (InItemDropZone == EItemDropZone::OntoItem && !TargetModel)
763   Вызывает SetExpansion(true)
766 Объявляет — TSharedPtr<FActorDragDropOp> ActorDragDropOp = DragDropEvent.GetOperationAs<FActorDragDropOp>();
767 Если (ActorDragDropOp)
769   Вызывает PerformDropActors(TargetModel, ActorDragDropOp, AttachAfter)
772 Объявляет — TSharedPtr<FSequencerOutlinerDragDropOp> OutlinerDragDropOp = DragDropEvent.GetOperationAs<FSequencerOutlinerDragDropOp>();
773 Если (OutlinerDragDropOp)
775   Вызывает PerformDropOutliner(TargetModel, OutlinerDragDropOp, AttachAfter)
779 Объявляет — int32 CustomSort = 0;
780 Перебор — for (const TViewModelPtr<ISortableExtension>& Sortable : GetChildrenOfType<ISortableExtension>())
782   Вызывает Sortable->SetCustomOrder(CustomSort)
783   Операция — ++CustomSort
```

<a id="sym-1089837"></a>

## UE::Sequencer::FFolderModel::CanDelete

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 787 · function

```
bool UE::Sequencer::FFolderModel::CanDelete(FText * OutErrorMessage) const
```

AST · строки 787–797

```
789 Перебор — for (const TViewModelPtr<IDeletableExtension>& Child : GetChildrenOfType<IDeletableExtension>(EViewModelListType::Outliner))
791   Если (!Child->CanDelete(OutErrorMessage))
793     Возвращает false
796 Возвращает true
```

<a id="sym-1089838"></a>

## UE::Sequencer::FFolderModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 799 · function

```
void UE::Sequencer::FFolderModel::Delete()
```

AST · строки 799–829

```
801 Вызывает check(OwnerModel)
809 Объявляет — TArray<TViewModelPtr<IDeletableExtension>> DeletableChildren( GetChildrenOfType<IDeletableExtension>(EViewModelListType::Outliner).ToArray());
811 Перебор — for (const TViewModelPtr<IDeletableExtension>& Child : DeletableChildren)
813   Вызывает Child->Delete()
816 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
819 Если (TViewModelPtr<FFolderModel> ParentFolder = CastParent<FFolderModel>())
821   Вызывает ParentFolder->GetFolder()->Modify()
822   Вызывает ParentFolder->GetFolder()->RemoveChildFolder(GetFolder())
824 Иначе
826   Вызывает MovieScene->Modify()
827   Вызывает MovieScene->RemoveRootFolder(GetFolder())
```

<a id="sym-1089839"></a>

## UE::Sequencer::FFolderModel::IsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 831 · function

```
bool UE::Sequencer::FFolderModel::IsMuted() const
```

AST · строки 831–845

```
833 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
834 Если (!Folder)
836   Возвращает false
839 Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Folder->FindDecoration<UMovieSceneMuteSoloDecoration>())
841   Возвращает MuteSoloDecoration->IsMuted()
844 Возвращает false
```

<a id="sym-1089840"></a>

## UE::Sequencer::FFolderModel::SetIsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 847 · function

```
void UE::Sequencer::FFolderModel::SetIsMuted(bool bIsMuted)
```

AST · строки 847–862

```
849 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
850 Если (!Folder)
852   Завершает вызов без значения
855 Объявляет — const bool bAlwaysMarkDirty = false;
856 Вызывает Folder->Modify(bAlwaysMarkDirty)
858 Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Folder->GetOrCreateDecoration<UMovieSceneMuteSoloDecoration>())
860   Вызывает MuteSoloDecoration->SetMuted(bIsMuted)
```

<a id="sym-1089841"></a>

## UE::Sequencer::FFolderModel::IsSolo

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 864 · function

```
bool UE::Sequencer::FFolderModel::IsSolo() const
```

AST · строки 864–878

```
866 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
867 Если (!Folder)
869   Возвращает false
872 Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Folder->FindDecoration<UMovieSceneMuteSoloDecoration>())
874   Возвращает MuteSoloDecoration->IsSoloed()
877 Возвращает false
```

<a id="sym-1089842"></a>

## UE::Sequencer::FFolderModel::SetIsSoloed

Source/Editor/Sequencer/Private/MVVM/ViewModels/FolderModel.cpp, строка 880 · function

```
void UE::Sequencer::FFolderModel::SetIsSoloed(bool bIsSoloed)
```

AST · строки 880–895

```
882 Объявляет — UMovieSceneFolder* Folder = WeakFolder.Get();
883 Если (!Folder)
885   Завершает вызов без значения
888 Объявляет — const bool bAlwaysMarkDirty = false;
889 Вызывает Folder->Modify(bAlwaysMarkDirty)
891 Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Folder->GetOrCreateDecoration<UMovieSceneMuteSoloDecoration>())
893   Вызывает MuteSoloDecoration->SetSoloed(bIsSoloed)
```

<a id="sym-1089843"></a>

## UE::Sequencer::FLayerBarModel::FLayerBarModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 26 · function

```
UE::Sequencer::FLayerBarModel::FLayerBarModel(TWeakPtr<FViewModel> LayerRoot)
```

AST · строки 26–29

```
27 Инициализирует — : TViewModelExtensionCollection<ILayerBarExtension>(LayerRoot)
28 Пустое тело функции.
```

<a id="sym-1089844"></a>

## UE::Sequencer::FLayerBarModel::~FLayerBarModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 31 · function

```
UE::Sequencer::FLayerBarModel::~FLayerBarModel()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1089845"></a>

## UE::Sequencer::FLayerBarModel::OnConstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 35 · function

```
void UE::Sequencer::FLayerBarModel::OnConstruct()
```

AST · строки 35–38

```
37 Вызывает TViewModelExtensionCollection<ILayerBarExtension>::Initialize()
```

<a id="sym-1089846"></a>

## UE::Sequencer::FLayerBarModel::OnDestruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 40 · function

```
void UE::Sequencer::FLayerBarModel::OnDestruct()
```

AST · строки 40–43

```
42 Вызывает TViewModelExtensionCollection<ILayerBarExtension>::Destroy()
```

<a id="sym-1089847"></a>

## UE::Sequencer::FLayerBarModel::ComputeRange

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 45 · function

```
TRange<FFrameNumber> UE::Sequencer::FLayerBarModel::ComputeRange() const
```

AST · строки 45–73

```
47 Объявляет — using namespace UE::MovieScene;
49 Объявляет — TRange<FFrameNumber> Range = TRange<FFrameNumber>::Empty();
51 Перебор — for (ILayerBarExtension* Extension : GetExtensions())
53   Объявляет — TRange<FFrameNumber> ThisRange = Extension->GetLayerBarRange();
54   Записывает в Range значение TRange<FFrameNumber>::Hull(ThisRange, Range)
57 Если (!ensure(Range.GetLowerBound().IsClosed() && Range.GetUpperBound().IsClosed()))
59   Записывает в Range значение TRange<FFrameNumber>::Empty()
61 Иначе
61   Если (DiscreteSize(Range) <= 1)
63     Записывает в Range значение TRange<FFrameNumber>::Empty()
67 Если (!Range.IsEmpty() && !Range.GetUpperBound().IsOpen())
69   Вызывает Range.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(Range.GetUpperBoundValue()))
72 Возвращает Range
```

<a id="sym-1089848"></a>

## UE::Sequencer::FLayerBarModel::OnExtensionsDirtied

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 75 · function

```
void UE::Sequencer::FLayerBarModel::OnExtensionsDirtied()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1089849"></a>

## UE::Sequencer::FLayerBarModel::SetOverlayText

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 79 · function

```
void UE::Sequencer::FLayerBarModel::SetOverlayText(TAttribute<FText> InText)
```

AST · строки 79–82

```
81 Записывает в OverlayText значение MoveTemp(InText)
```

<a id="sym-1089850"></a>

## UE::Sequencer::FLayerBarModel::GetOverlayText

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 84 · function

```
const TAttribute<FText> & UE::Sequencer::FLayerBarModel::GetOverlayText() const
```

Границы Ctags · строки 84–87

```
86 Возвращает OverlayText
```

<a id="sym-1089851"></a>

## UE::Sequencer::FLayerBarModel::CreateTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 89 · function

```
TSharedPtr<ITrackLaneWidget> UE::Sequencer::FLayerBarModel::CreateTrackLaneView(const FCreateTrackLaneViewParams & InParams)
```

AST · строки 89–93

```
91 Возвращает SNew(SSequencerLayerBar, InParams.OwningTrackLane->GetTrackAreaView(), InParams.Editor->CastThisSharedChecked<FSequencerEditorViewModel>(), SharedThis(this)) .OverlayText(OverlayText)
```

<a id="sym-1089852"></a>

## UE::Sequencer::FLayerBarModel::ArrangeVirtualTrackLaneView

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 95 · function

```
FTrackLaneVirtualAlignment UE::Sequencer::FLayerBarModel::ArrangeVirtualTrackLaneView() const
```

AST · строки 95–113

```
97 Объявляет — TRange<FFrameNumber> Range = ComputeRange();
99 Объявляет — FTrackLaneVirtualAlignment Result = FTrackLaneVirtualAlignment::Fixed(Range, 10.f, VAlign_Top);
101 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = GetLinkedOutlinerItem();
102 Объявляет — TViewModelPtr<ITrackAreaExtension> TrackArea = OutlinerItem.ImplicitCast();
104 Если (TrackArea && OutlinerItem)
106   Объявляет — FTrackAreaParameters Parameters = TrackArea->GetTrackAreaParameters();
108   Записывает в Result.VerticalAlignment.VSizeParam значение OutlinerItem->GetOutlinerSizing().GetTotalHeight()
109   Записывает в Result.VerticalAlignment.VPadding значение Parameters.TrackLanePadding.Top + Parameters.TrackLanePadding.Bottom
112 Возвращает Result
```

<a id="sym-1089853"></a>

## UE::Sequencer::FLayerBarModel::IsSelectable

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 115 · function

```
ESelectionIntent UE::Sequencer::FLayerBarModel::IsSelectable() const
```

AST · строки 115–119

```
118 Возвращает ESelectionIntent::PersistentSelection
```

<a id="sym-1089854"></a>

## UE::Sequencer::FLayerBarModel::Offset

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 121 · function

```
void UE::Sequencer::FLayerBarModel::Offset(FFrameNumber Offset)
```

AST · строки 121–127

```
123 Перебор — for (ILayerBarExtension* Extension : GetExtensions())
125   Вызывает Extension->OffsetLayerBar(Offset)
```

<a id="sym-1089855"></a>

## UE::Sequencer::FLayerBarModel::AddToSnapField

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 129 · function

```
void UE::Sequencer::FLayerBarModel::AddToSnapField(const ISnapCandidate & Candidate,ISnapField & SnapField) const
```

AST · строки 129–136

```
131 Объявляет — using namespace UE::MovieScene;
133 Объявляет — TRange<FFrameNumber> Range = ComputeRange();
134 Вызывает SnapField.AddSnapPoint(FSnapPoint{ FSnapPoint::CustomSection, DiscreteInclusiveLower(Range), 1.f })
135 Вызывает SnapField.AddSnapPoint(FSnapPoint{ FSnapPoint::CustomSection, DiscreteExclusiveUpper(Range), 1.f })
```

<a id="sym-1089856"></a>

## UE::Sequencer::FLayerBarModel::CanDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 138 · function

```
bool UE::Sequencer::FLayerBarModel::CanDrag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–141

```
140 Возвращает true
```

<a id="sym-1089857"></a>

## UE::Sequencer::FLayerBarModel::OnBeginDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 143 · function

```
void UE::Sequencer::FLayerBarModel::OnBeginDrag(IDragOperation & DragOperation)
```

AST · строки 143–162

```
145 Объявляет — using namespace UE::MovieScene;
147 Если (TSharedPtr<FViewModel> ObservedModel = GetObservedModel())
149   Объявляет — TParentFirstChildIterator<IDraggableTrackAreaExtension> It(ObservedModel);
150   Перебор — for (TSharedPtr<IDraggableTrackAreaExtension> Draggable : It)
152     Если (Draggable.Get() != this)
154       Вызывает Draggable->OnBeginDrag(DragOperation)
158   Объявляет — TRange<FFrameNumber> Range = ComputeRange();
159   Вызывает DragOperation.AddSnapTime(DiscreteInclusiveLower(Range))
160   Вызывает DragOperation.AddSnapTime(DiscreteExclusiveUpper(Range))
```

<a id="sym-1089858"></a>

## UE::Sequencer::FLayerBarModel::OnEndDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 164 · function

```
void UE::Sequencer::FLayerBarModel::OnEndDrag(IDragOperation & DragOperation)
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-1089859"></a>

## UE::Sequencer::FLayerBarModel::OnInitiateStretch

Source/Editor/Sequencer/Private/MVVM/ViewModels/LayerBarModel.cpp, строка 168 · function

```
void UE::Sequencer::FLayerBarModel::OnInitiateStretch(IStretchOperation & StretchOperation,EStretchConstraint Constraint,FStretchParameters * InOutGlobalParameters)
```

AST · строки 168–213

```
170 Объявляет — TSharedPtr<FViewModel> ObservedModel = GetObservedModel();
171 Объявляет — TRange<FFrameNumber> Range = ComputeRange();
172 Если (ObservedModel && !Range.IsEmpty())
174   Объявляет — FStretchParameters StrechParams;
176   Если (Constraint == EStretchConstraint::AnchorToStart)
178     Записывает в StrechParams.Anchor значение Range.GetLowerBoundValue().Value
179     Записывает в StrechParams.Handle значение Range.GetUpperBoundValue().Value
181     Если (InOutGlobalParameters->Anchor > StrechParams.Anchor)
183       Записывает в InOutGlobalParameters->Anchor значение StrechParams.Anchor
186   Иначе
188     Записывает в StrechParams.Anchor значение Range.GetUpperBoundValue().Value
189     Записывает в StrechParams.Handle значение Range.GetLowerBoundValue().Value
191     Если (InOutGlobalParameters->Anchor < StrechParams.Anchor)
193       Записывает в InOutGlobalParameters->Anchor значение StrechParams.Anchor
197   Объявляет — TSharedPtr<FLayerBarModel> This = SharedThis(this);
202   Объявляет — const int32 Priority = GetHierarchicalDepth();
204   Объявляет — TParentFirstChildIterator<IStretchableExtension> It(ObservedModel);
205   Перебор — for (TSharedPtr<IStretchableExtension> Target : It)
207     Если (Target != This)
209       Вызывает StretchOperation.InitiateStretch(This, Target, Priority, StrechParams)
```

<a id="sym-1089860"></a>

## UE::Sequencer::FObjectBindingModel::FObjectBindingModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 70 · function

```
UE::Sequencer::FObjectBindingModel::FObjectBindingModel(FSequenceModel * InOwnerModel,const FMovieSceneBinding & InBinding)
```

AST · строки 70–80

```
71 Инициализирует — : ObjectBindingID(InBinding.GetObjectGuid()) , TrackAreaList(EViewModelListType::TrackArea) , TopLevelChildTrackAreaList(GetTopLevelChildTrackAreaGroupType()) , OwnerModel(InOwnerModel)
76 Вызывает RegisterChildList(&TrackAreaList)
77 Вызывает RegisterChildList(&TopLevelChildTrackAreaList)
79 Вызывает SetIdentifier(*ObjectBindingID.ToString())
```

<a id="sym-1089861"></a>

## UE::Sequencer::FObjectBindingModel::~FObjectBindingModel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 82 · function

```
UE::Sequencer::FObjectBindingModel::~FObjectBindingModel()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1089862"></a>

## UE::Sequencer::FObjectBindingModel::GetTopLevelChildTrackAreaGroupType

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 86 · function

```
EViewModelListType UE::Sequencer::FObjectBindingModel::GetTopLevelChildTrackAreaGroupType()
```

AST · строки 86–90

```
88 Объявляет — static EViewModelListType TopLevelChildTrackAreaGroup = RegisterCustomModelListType();
89 Возвращает TopLevelChildTrackAreaGroup
```

<a id="sym-1089863"></a>

## UE::Sequencer::FObjectBindingModel::OnConstruct

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 92 · function

```
void UE::Sequencer::FObjectBindingModel::OnConstruct()
```

AST · строки 92–126

```
94 Если (!LayerBar)
96   Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
97   Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
99   Если (Sequencer->GetSequencerSettings()->GetShowLayerBars())
101     Записывает в LayerBar значение MakeShared<FLayerBarModel>(AsShared())
102     Вызывает LayerBar->SetLinkedOutlinerItem(SharedThis(this))
104     Вызывает GetChildrenForList(&TopLevelChildTrackAreaList).AddChild(LayerBar)
108 Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
109 Вызывает check(MovieScene)
111 Объявляет — FMovieSceneBinding* Binding = MovieScene->FindBinding(ObjectBindingID);
112 Вызывает check(Binding)
114 Объявляет — FScopedViewModelListHead RecycledHead(AsShared(), EViewModelListType::Recycled);
115 Вызывает GetChildrenForList(&OutlinerChildList).MoveChildrenTo<IRecyclableExtension>(RecycledHead.GetChildren(), IRecyclableExtension::CallOnRecycle)
117 Перебор — for (UMovieSceneTrack* Track : Binding->GetTracks())
120   Если (Track && Track->ParentTrack != nullptr)
122     Переходит к следующей итерации — continue;
124   Вызывает AddTrack(Track)
```

<a id="sym-1089864"></a>

## UE::Sequencer::FObjectBindingModel::SetParentBindingID

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 128 · function

```
void UE::Sequencer::FObjectBindingModel::SetParentBindingID(const FGuid & InObjectBindingID)
```

Выполняет присваивание ParentObjectBindingID из InObjectBindingID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в ParentObjectBindingID значение InObjectBindingID
```

<a id="sym-1089865"></a>

## UE::Sequencer::FObjectBindingModel::GetDesiredParentBinding

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 133 · function

```
FGuid UE::Sequencer::FObjectBindingModel::GetDesiredParentBinding() const
```

AST · строки 133–136

```
135 Возвращает ParentObjectBindingID
```

<a id="sym-1089866"></a>

## UE::Sequencer::FObjectBindingModel::GetType

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 138 · function

```
EObjectBindingType UE::Sequencer::FObjectBindingModel::GetType() const
```

AST · строки 138–141

```
140 Возвращает EObjectBindingType::Unknown
```

<a id="sym-1089867"></a>

## UE::Sequencer::FObjectBindingModel::FindObjectClass

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 143 · function

```
const UClass * UE::Sequencer::FObjectBindingModel::FindObjectClass() const
```

Возвращает результат UObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает UObject::StaticClass()
```

<a id="sym-1089868"></a>

## UE::Sequencer::FObjectBindingModel::SupportsRebinding

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 148 · function

```
bool UE::Sequencer::FObjectBindingModel::SupportsRebinding() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–151

```
150 Возвращает true
```

<a id="sym-1089869"></a>

## UE::Sequencer::FObjectBindingModel::GetTrackAreaParameters

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 153 · function

```
FTrackAreaParameters UE::Sequencer::FObjectBindingModel::GetTrackAreaParameters() const
```

AST · строки 153–158

```
155 Объявляет — FTrackAreaParameters Params;
156 Записывает в Params.LaneType значение ETrackAreaLaneType::Nested
157 Возвращает Params
```

<a id="sym-1089870"></a>

## UE::Sequencer::FObjectBindingModel::GetTrackAreaModelList

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 160 · function

```
FViewModelVariantIterator UE::Sequencer::FObjectBindingModel::GetTrackAreaModelList() const
```

Применяет унарный оператор & к TrackAreaList и возвращает результат.

AST · строки 160–163

```
162 Возвращает &TrackAreaList
```

<a id="sym-1089871"></a>

## UE::Sequencer::FObjectBindingModel::GetTopLevelChildTrackAreaModels

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 165 · function

```
FViewModelVariantIterator UE::Sequencer::FObjectBindingModel::GetTopLevelChildTrackAreaModels() const
```

Применяет унарный оператор & к TopLevelChildTrackAreaList и возвращает результат.

AST · строки 165–168

```
167 Возвращает &TopLevelChildTrackAreaList
```

<a id="sym-1089872"></a>

## UE::Sequencer::FObjectBindingModel::AddTrack

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 170 · function

```
void UE::Sequencer::FObjectBindingModel::AddTrack(UMovieSceneTrack * Track)
```

AST · строки 170–187

```
172 Объявляет — FTrackModelStorageExtension* TrackStorage = OwnerModel->CastDynamic<FTrackModelStorageExtension>();
174 Объявляет — TViewModelPtr<FTrackModel> TrackModel = TrackStorage->CreateModelForTrack(Track, AsShared());
176 Вызывает GetChildrenForList(&OutlinerChildList).AddChild(TrackModel)
178 Если (TrackModel->IsA<IBindingLifetimeExtension>())
180   Если (!BindingLifetimeOverlayModel)
182     Записывает в BindingLifetimeOverlayModel значение MakeShared<FBindingLifetimeOverlayModel>(AsShared(), GetEditor(), TrackModel.ImplicitCast())
183     Вызывает BindingLifetimeOverlayModel->SetLinkedOutlinerItem(SharedThis(this))
184     Вызывает GetChildrenForList(&TrackAreaList).AddChild(BindingLifetimeOverlayModel)
```

<a id="sym-1089873"></a>

## UE::Sequencer::FObjectBindingModel::RemoveTrack

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 189 · function

```
void UE::Sequencer::FObjectBindingModel::RemoveTrack(UMovieSceneTrack * Track)
```

AST · строки 189–206

```
191 Объявляет — FTrackModelStorageExtension* TrackStorage = OwnerModel->CastDynamic<FTrackModelStorageExtension>();
193 Объявляет — TSharedPtr<FTrackModel> TrackModel = GetChildrenOfType<FTrackModel>().FindBy(Track, &FTrackModel::GetTrack);
194 Если (TrackModel)
196   Вызывает TrackModel->RemoveFromParent()
197   Если (TrackModel->IsA<IBindingLifetimeExtension>())
199     Если (BindingLifetimeOverlayModel)
201       Вызывает BindingLifetimeOverlayModel->RemoveFromParent()
202       Вызывает BindingLifetimeOverlayModel.Reset()
```

<a id="sym-1089874"></a>

## UE::Sequencer::FObjectBindingModel::GetObjectGuid

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 208 · function

```
FGuid UE::Sequencer::FObjectBindingModel::GetObjectGuid() const
```

AST · строки 208–211

```
210 Возвращает ObjectBindingID
```

<a id="sym-1089875"></a>

## UE::Sequencer::FObjectBindingModel::GetOutlinerSizing

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 213 · function

```
FOutlinerSizing UE::Sequencer::FObjectBindingModel::GetOutlinerSizing() const
```

AST · строки 213–219

```
215 Объявляет — const float CompactHeight = 28.f;
216 Объявляет — const TSharedPtr<FSequencerEditorViewModel> Editor = GetEditor();
217 Объявляет — FViewDensityInfo Density = Editor ? Editor->GetViewDensity() : FViewDensityInfo();
218 Возвращает FOutlinerSizing(Density.UniformHeight.Get(CompactHeight))
```

<a id="sym-1089876"></a>

## UE::Sequencer::FObjectBindingModel::GetIdentifierForGrouping

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 221 · function

```
void UE::Sequencer::FObjectBindingModel::GetIdentifierForGrouping(TStringBuilder<128> & OutString) const
```

AST · строки 221–224

```
223 Вызывает FOutlinerItemModel::GetIdentifier().ToString(OutString)
```

<a id="sym-1089877"></a>

## UE::Sequencer::FObjectBindingModel::CreateOutlinerViewForColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 226 · function

```
TSharedPtr<SWidget> UE::Sequencer::FObjectBindingModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 226–295

```
228 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
229 Объявляет — TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
231 Если (InColumnName == FCommonOutlinerNames::Label)
233   Объявляет — const FMovieSceneSequenceID SequenceID = OwnerModel->GetSequenceID();
234   Объявляет — const MovieScene::FFixedObjectBindingID FixedObjectBindingID(ObjectBindingID, SequenceID);
236   Возвращает SNew(SOutlinerItemViewBase, SharedThis(this), EditorViewModel, InParams.TreeViewRow) .AdditionalLabelContent() [ SNew(SObjectBindingTags, FixedObjectBindingID, Sequencer->GetObjectBindingTagCache()) ]
243 Если (InColumnName == FCommonOutlinerNames::Add)
245   Возвращает UE::Sequencer::MakeAddButton( LOCTEXT("TrackText", "Track"), FOnGetContent::CreateSP(this, &FObjectBindingModel::GetAddTrackMenuContent), SharedThis(this))
254 Объявляет — const bool bIsEditColumn = InColumnName == FCommonOutlinerNames::Edit;
255 Объявляет — TSharedPtr<SHorizontalBox> Box;
257 Объявляет — auto GetEditBox = [&Box] { if (!Box) { Box = SNew(SHorizontalBox); auto CollapsedIfAllSlotsCollapsed = [Box]() -> EVisibility { for (int32 Index = 0; Index < Box->NumSlots(); ++Index) { EVisibility SlotVisibility = Box->GetSlot(Index).GetWidget()->GetVisibility(); if (SlotVisibility != EVisibility::Collapsed) { return EVisibility::SelfHitTestInvisible; } } return EVisibility::Collapsed; }; // Make the edit box collapsed if all of its slots are collapsed (or it has none) Box->SetVisibility(MakeAttributeLambda(CollapsedIfAllSlotsCollapsed)); } return Box.ToSharedRef(); };
282 Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : Sequencer->GetTrackEditors())
284   Вызывает TrackEditor->BuildObjectBindingColumnWidgets(GetEditBox, SharedThis(this), InParams, InColumnName)
286   Если (bIsEditColumn)
289     Вызывает GetEditBox()
290     Вызывает TrackEditor->BuildObjectBindingEditButtons(Box, ObjectBindingID, FindObjectClass())
294 Возвращает Box && Box->NumSlots() != 0 ? Box : nullptr
```

<a id="sym-1089878"></a>

## UE::Sequencer::FObjectBindingModel::CreateOutlinerViewForColumn::__anond67186760102

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 258 · function

```
UE::Sequencer::FObjectBindingModel::CreateOutlinerViewForColumn::__anond67186760102
```

Лямбда AST · строки 258–280

```
257 Захват лямбды — [&Box]
259 Если (!Box)
261   Записывает в Box значение SNew(SHorizontalBox)
263   Объявляет — auto CollapsedIfAllSlotsCollapsed = [Box]() -> EVisibility { for (int32 Index = 0; Index < Box->NumSlots(); ++Index) { EVisibility SlotVisibility = Box->GetSlot(Index).GetWidget()->GetVisibility(); if (SlotVisibility != EVisibility::Collapsed) { return EVisibility::SelfHitTestInvisible; } } return EVisibility::Collapsed; };
277   Вызывает Box->SetVisibility(MakeAttributeLambda(CollapsedIfAllSlotsCollapsed))
279 Возвращает Box.ToSharedRef()
```

<a id="sym-1089879"></a>

## UE::Sequencer::FObjectBindingModel::CreateOutlinerViewForColumn::__anond67186760102::__anond67186760202

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 264 · function

```
EVisibility UE::Sequencer::FObjectBindingModel::CreateOutlinerViewForColumn::__anond67186760102::__anond67186760202()
```

Лямбда AST · строки 264–274

```
263 Захват лямбды — [Box]
265 Цикл — for (int32 Index = 0; Index < Box->NumSlots(); ++Index)
267   Объявляет — EVisibility SlotVisibility = Box->GetSlot(Index).GetWidget()->GetVisibility();
268   Если (SlotVisibility != EVisibility::Collapsed)
270     Возвращает EVisibility::SelfHitTestInvisible
273 Возвращает EVisibility::Collapsed
```

<a id="sym-1089880"></a>

## UE::Sequencer::FObjectBindingModel::GetDefaultExpansionState

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 297 · function

```
bool UE::Sequencer::FObjectBindingModel::GetDefaultExpansionState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 297–301

```
300 Возвращает true
```

<a id="sym-1089881"></a>

## UE::Sequencer::FObjectBindingModel::CanRename

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 303 · function

```
bool UE::Sequencer::FObjectBindingModel::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 303–306

```
305 Возвращает true
```

<a id="sym-1089882"></a>

## UE::Sequencer::FObjectBindingModel::Rename

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 308 · function

```
void UE::Sequencer::FObjectBindingModel::Rename(const FText & NewName)
```

AST · строки 308–349

```
310 Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
311 Объявляет — UMovieSceneSequence* MovieSceneSequence = OwnerModel->GetSequence();
313 Если (MovieSceneSequence && Sequencer)
315   Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
317   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetTrackName", "Set Track Name"));
320   Вызывает MovieScene->Modify()
322   Объявляет — FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectBindingID);
323   Объявляет — FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingID);
326   Объявляет — TArrayView<TWeakObjectPtr<>> Objects = Sequencer->FindObjectsInCurrentSequence(ObjectBindingID);
327   Если (Objects.Num() == 1)
329     Если (AActor* Actor = Cast<AActor>(Objects[0].Get()))
331       Вызывает Actor->SetActorLabel(NewName.ToString())
335   Если (Spawnable)
338     Вызывает Spawnable->SetName(NewName.ToString())
340   Иначе
340     Если (Possessable)
342       Вызывает Possessable->SetName(NewName.ToString())
344     Иначе
346       Вызывает MovieScene->SetObjectDisplayName(ObjectBindingID, NewName)
```

<a id="sym-1089883"></a>

## UE::Sequencer::FObjectBindingModel::GetLabel

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 351 · function

```
FText UE::Sequencer::FObjectBindingModel::GetLabel() const
```

AST · строки 351–360

```
353 Объявляет — UMovieSceneSequence* MovieSceneSequence = OwnerModel->GetSequence();
354 Если (MovieSceneSequence != nullptr)
356   Возвращает MovieSceneSequence->GetMovieScene()->GetObjectDisplayName(ObjectBindingID)
359 Возвращает FText()
```

<a id="sym-1089884"></a>

## UE::Sequencer::FObjectBindingModel::GetLabelColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 362 · function

```
FSlateColor UE::Sequencer::FObjectBindingModel::GetLabelColor() const
```

AST · строки 362–413

```
364 Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
366 Если (!Sequencer)
368   Возвращает FLinearColor::Red
371 Объявляет — TArrayView<TWeakObjectPtr<> > BoundObjects = Sequencer->FindBoundObjects(ObjectBindingID, OwnerModel->GetSequenceID());
373 Если (BoundObjects.Num() > 0)
375   Объявляет — int32 NumValidObjects = 0;
376   Перебор — for (const TWeakObjectPtr<>& BoundObject : BoundObjects)
378     Если (BoundObject.IsValid())
380       Операция — ++NumValidObjects
384   Если (NumValidObjects == BoundObjects.Num())
386     Возвращает FOutlinerItemModel::GetLabelColor()
389   Если (NumValidObjects > 0)
391     Возвращает FLinearColor::Yellow
398 Объявляет — FMovieSceneEvaluationState* EvaluationState = Sequencer->GetEvaluationState();
399 Объявляет — TFunction<FSlateColor(const FObjectBindingModel&)> GetObjectBindingAncestorInvalidLabelColor = [&](const FObjectBindingModel& InObjectBindingModel) -> FSlateColor { if (!EvaluationState->GetBindingActivation(InObjectBindingModel.GetObjectGuid(), OwnerModel->GetSequenceID())) { return FSlateColor::UseSubduedForeground(); } if (TSharedPtr<FObjectBindingModel> ParentBindingModel = InObjectBindingModel.FindAncestorOfType<FObjectBindingModel>()) { return GetObjectBindingAncestorInvalidLabelColor(*ParentBindingModel.Get()); } return InObjectBindingModel.GetInvalidBindingLabelColor(); };
412 Возвращает GetObjectBindingAncestorInvalidLabelColor(*this)
```

<a id="sym-1089885"></a>

## UE::Sequencer::FObjectBindingModel::GetLabelColor::__anond67186760302

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 399 · function

```
FSlateColor UE::Sequencer::FObjectBindingModel::GetLabelColor::__anond67186760302(const FObjectBindingModel& InObjectBindingModel)
```

Лямбда AST · строки 399–410

```
399 Захват лямбды — [&]
400 Если (!EvaluationState->GetBindingActivation(InObjectBindingModel.GetObjectGuid(), OwnerModel->GetSequenceID()))
402   Возвращает FSlateColor::UseSubduedForeground()
405 Если (TSharedPtr<FObjectBindingModel> ParentBindingModel = InObjectBindingModel.FindAncestorOfType<FObjectBindingModel>())
407   Возвращает GetObjectBindingAncestorInvalidLabelColor(*ParentBindingModel.Get())
409 Возвращает InObjectBindingModel.GetInvalidBindingLabelColor()
```

<a id="sym-1089886"></a>

## UE::Sequencer::FObjectBindingModel::GetTooltipForSingleObjectBinding

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 415 · function

```
FText UE::Sequencer::FObjectBindingModel::GetTooltipForSingleObjectBinding() const
```

AST · строки 415–418

```
417 Возвращает FText::Format(LOCTEXT("PossessableBoundObjectToolTip", "(BindingID: {0}"), FText::FromString(LexToString(ObjectBindingID)))
```

<a id="sym-1089887"></a>

## UE::Sequencer::FObjectBindingModel::GetLabelToolTipText

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 420 · function

```
FText UE::Sequencer::FObjectBindingModel::GetLabelToolTipText() const
```

AST · строки 420–494

```
422 Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
423 Если (!Sequencer)
425   Возвращает FText()
428 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer->FindBoundObjects(ObjectBindingID, OwnerModel->GetSequenceID());
430 Если ( BoundObjects.Num() == 0 )
432   Возвращает FText::Format(LOCTEXT("InvalidBoundObjectToolTip", "The object bound to this track is missing (BindingID: {0})."), FText::FromString(LexToString(ObjectBindingID)))
434 Иначе
436   Объявляет — TArray<FString> ValidBoundObjectLabels;
437   Объявляет — FName BoundObjectClass;
438   Объявляет — bool bAddEllipsis = false;
439   Объявляет — int32 NumMissing = 0;
440   Перебор — for (const TWeakObjectPtr<>& Ptr : BoundObjects)
442     Объявляет — UObject* Obj = Ptr.Get();
444     Если (Obj == nullptr)
446       Операция — ++NumMissing
447       Переходит к следующей итерации — continue;
450     Если (Obj->GetClass())
452       Записывает в BoundObjectClass значение Obj->GetClass()->GetFName()
455     Если (AActor* Actor = Cast<AActor>(Obj))
457       Вызывает ValidBoundObjectLabels.Add(Actor->GetActorLabel())
459     Иначе
461       Вызывает ValidBoundObjectLabels.Add(Obj->GetName())
464     Если (ValidBoundObjectLabels.Num() > 3)
466       Записывает в bAddEllipsis значение true
467       Выходит из ближайшего цикла или switch — break;
472   Если (ValidBoundObjectLabels.Num() == 1 && NumMissing == 0)
474     Возвращает GetTooltipForSingleObjectBinding()
476   Иначе
476     Если (ValidBoundObjectLabels.Num() == 0 && NumMissing == 1)
478       Возвращает FText::Format(LOCTEXT("InvalidBoundObjectToolTip", "The object bound to this track is missing (BindingID: {0})."), FText::FromString(LexToString(ObjectBindingID)))
481   Объявляет — FString MultipleBoundObjectLabel = FString::Join(ValidBoundObjectLabels, TEXT(", "));
482   Если (bAddEllipsis)
484     Обновляет MultipleBoundObjectLabel операцией += с FString::Printf(TEXT("... %d more"), BoundObjects.Num()-3)
487   Если (NumMissing != 0)
489     Обновляет MultipleBoundObjectLabel операцией += с FString::Printf(TEXT(" (%d missing)"), NumMissing)
492   Возвращает FText::FromString(MultipleBoundObjectLabel + FString::Printf(TEXT(" Class: %s (BindingID: %s)"), *LexToString(BoundObjectClass), *LexToString(ObjectBindingID)))
```

<a id="sym-1089888"></a>

## UE::Sequencer::FObjectBindingModel::GetIconBrush

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 496 · function

```
const FSlateBrush * UE::Sequencer::FObjectBindingModel::GetIconBrush() const
```

AST · строки 496–505

```
498 Объявляет — const UClass* ClassForObjectBinding = FindObjectClass();
499 Если (ClassForObjectBinding)
501   Возвращает FSlateIconFinder::FindIconBrushForClass(ClassForObjectBinding)
504 Возвращает FAppStyle::GetBrush("Sequencer.InvalidSpawnableIcon")
```

<a id="sym-1089889"></a>

## UE::Sequencer::FObjectBindingModel::GetAddTrackMenuContent

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 507 · function

```
TSharedRef<SWidget> UE::Sequencer::FObjectBindingModel::GetAddTrackMenuContent()
```

AST · строки 507–596

```
509 Объявляет — TSharedPtr<FSequencer> Sequencer = OwnerModel->GetSequencerImpl();
510 Вызывает check(Sequencer)
512 Объявляет — UObject* BoundObject = GetFirstBoundObject(ObjectBindingID);
513 Объявляет — const UClass* MainSelectionObjectClass = FindObjectClass();
515 Объявляет — TArray<FGuid> ObjectBindings;
516 Вызывает ObjectBindings.Add(ObjectBindingID)
518 Объявляет — TArray<UClass*> ObjectClasses;
519 Вызывает ObjectClasses.Add(const_cast<UClass*>(MainSelectionObjectClass))
523 Если (OwnerModel->GetEditor()->GetSelection()->Outliner.IsSelected(SharedThis(this)))
525   Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : OwnerModel->GetEditor()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
527     Объявляет — const FGuid Guid = ObjectBindingNode->GetObjectGuid();
528     Перебор — for (auto RuntimeObject : Sequencer->FindBoundObjects(Guid, OwnerModel->GetSequenceID()))
530       Если (RuntimeObject.Get() != nullptr)
532         Вызывает ObjectBindings.AddUnique(Guid)
533         Вызывает ObjectClasses.Add(RuntimeObject->GetClass())
534         Переходит к следующей итерации — continue;
540 Объявляет — ISequencerModule& SequencerModule = FModuleManager::GetModuleChecked<ISequencerModule>( "Sequencer" );
541 Объявляет — TSharedRef<FUICommandList> CommandList = MakeShared<FUICommandList>();
543 Объявляет — TSharedRef<FExtender> Extender = SequencerModule.GetAddTrackMenuExtensibilityManager()->GetAllExtenders(CommandList, TArrayBuilder<UObject*>().Add(BoundObject)).ToSharedRef();
545 Объявляет — TArray<TSharedPtr<FExtender>> AllExtenders;
546 Вызывает AllExtenders.Add(Extender)
548 Объявляет — TArrayView<UObject* const> ContextObjects = BoundObject ? MakeArrayView(&BoundObject, 1) : TArrayView<UObject* const>();
549 Объявляет — TMap<const IObjectSchema*, TArray<UObject*>> Map = IObjectSchema::ComputeRelevancy(ContextObjects);
551 Перебор — for (const TPair<const IObjectSchema*, TArray<UObject*>>& Pair : Map)
553   Объявляет — TSharedPtr<FExtender> NewExtension = Pair.Key->ExtendObjectBindingMenu(CommandList, Sequencer, Pair.Value);
554   Если (NewExtension)
556     Вызывает AllExtenders.Add(NewExtension)
559 Если (AllExtenders.Num())
561   Записывает в Extender значение FExtender::Combine(AllExtenders)
564 Объявляет — const UClass* ObjectClass = UClass::FindCommonBase(ObjectClasses);
566 Перебор — for (const TSharedPtr<ISequencerTrackEditor>& CurTrackEditor : Sequencer->GetTrackEditors())
568   Вызывает CurTrackEditor->ExtendObjectBindingTrackMenu(Extender, ObjectBindings, ObjectClass)
575 Объявляет — const bool bInRecursivelySearchable = false;
577 Объявляет — FMenuBuilder AddTrackMenuBuilder(true, nullptr, Extender, false, &FCoreStyle::Get(), true, NAME_None, bInRecursivelySearchable);
579 Объявляет — const int32 NumStartingBlocks = AddTrackMenuBuilder.GetMultiBox()->GetBlocks().Num();
581 Вызывает AddTrackMenuBuilder.BeginSection("Tracks", LOCTEXT("TracksMenuHeader" , "Tracks"))
582 Вызывает Sequencer->BuildObjectBindingTrackMenu(AddTrackMenuBuilder, ObjectBindings, ObjectClass)
583 Вызывает AddTrackMenuBuilder.EndSection()
585 Объявляет — TArray<FPropertyPath> KeyablePropertyPaths;
587 Если (BoundObject != nullptr)
589   Объявляет — TSharedRef<ISequencer> SequencerInterface = Sequencer.ToSharedRef();
590   Вызывает FSequencerObjectBindingHelper::GetKeyablePropertyPaths(BoundObject, SequencerInterface, KeyablePropertyPaths)
593 Вызывает AddPropertyMenuItems(AddTrackMenuBuilder, NumStartingBlocks, KeyablePropertyPaths, 0)
595 Возвращает AddTrackMenuBuilder.MakeWidget()
```

<a id="sym-1089890"></a>

## UE::Sequencer::FObjectBindingModel::AddPropertyMenuItems

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 598 · function

```
void UE::Sequencer::FObjectBindingModel::AddPropertyMenuItems(FMenuBuilder & AddTrackMenuBuilder,int32 NumStartingBlocks,TArray<FPropertyPath> KeyablePropertyPaths,int32 PropertyNameIndexStart)
```

AST с фрагментами · строки 598–784

```
618 Объявляет — static const FString DefaultPropertyCategory = TEXT("Default");
621 Операция — struct FCategorySortPredicate { bool operator()(const FString& A, const FString& B) const { if (A == DefaultPropertyCategory) { return true; } else if (B == DefaultPropertyCategory) { return false; } else { return A.Compare(B) < 0; } } }
640 Объявляет — bool bDefaultCategoryFound = false;
641 Объявляет — const bool bIsRootMenu = (PropertyNameIndexStart == 0);
644 Объявляет — TMap<FString, TArray<FPropertyMenuData>> KeyablePropertyMenuData;
645 Перебор — for (const FPropertyPath& KeyablePropertyPath : KeyablePropertyPaths)
647   Если (!ensure(KeyablePropertyPath.GetNumProperties() > PropertyNameIndexStart))
649     Переходит к следующей итерации — continue;
652   Объявляет — const FPropertyInfo& PropertyInfo = KeyablePropertyPath.GetPropertyInfo(PropertyNameIndexStart);
653   Если (const FProperty* Property = PropertyInfo.Property.Get())
655     Объявляет — FPropertyMenuData KeyableMenuData;
656     Записывает в KeyableMenuData.PropertyPath значение KeyablePropertyPath
657     Если (PropertyInfo.ArrayIndex != INDEX_NONE)
659       Записывает в KeyableMenuData.MenuName значение FText::Format(LOCTEXT("PropertyMenuTextFormat", "{0} [{1}]"), Property->GetDisplayNameText(), FText::AsNumber(PropertyInfo.ArrayIndex)).ToString()
661     Иначе
663       Записывает в KeyableMenuData.MenuName значение Property->GetDisplayNameText().ToString()
666     Объявляет — FString CategoryText = FObjectEditorUtils::GetCategory(Property);
668     Если (CategoryText == DefaultPropertyCategory)
670       Записывает в bDefaultCategoryFound значение true
673     Вызывает KeyablePropertyMenuData.FindOrAdd(CategoryText).Add(KeyableMenuData)
677 Вызывает KeyablePropertyMenuData.KeySort(FCategorySortPredicate())
680 Если (!bDefaultCategoryFound && bIsRootMenu)
682   Вызывает AddTrackMenuBuilder.BeginSection(SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, LOCTEXT("PropertiesMenuHeader", "Properties"))
683   Вызывает AddTrackMenuBuilder.EndSection()
687 Объявляет — TSharedPtr<FSequencer> Sequencer = OwnerModel->GetSequencerImpl();
688 Вызывает check(Sequencer)
689 Объявляет — const bool bUseSubMenus = GSequencerObjectBindingShowNestedProperties || Sequencer->IsLevelEditorSequencer();
691 Перебор — for (TPair<FString, TArray<FPropertyMenuData>>& Pair : KeyablePropertyMenuData)
693   Объявляет — const FString CategoryText = Pair.Key;
694   Объявляет — TArray<FPropertyMenuData>& KeyablePropertySubMenuData = Pair.Value;
697   Вызывает KeyablePropertySubMenuData.Sort()
699   Если (CategoryText == DefaultPropertyCategory)
701     Вызывает AddTrackMenuBuilder.BeginSection(SequencerMenuExtensionPoints::AddTrackMenu_PropertiesSection, LOCTEXT("PropertiesMenuHeader", "Properties"))
703   Иначе
705     Вызывает AddTrackMenuBuilder.BeginSection(NAME_None, FText::FromString(CategoryText))
708   Цикл — for (int32 MenuDataIndex = 0; MenuDataIndex < KeyablePropertySubMenuData.Num(); )
711     Если (KeyablePropertySubMenuData[MenuDataIndex].PropertyPath.GetNumProperties() == PropertyNameIndexStart + 1)
713       Вызывает AddPropertyMenuItem(AddTrackMenuBuilder, KeyablePropertySubMenuData[MenuDataIndex])
714       Операция — ++MenuDataIndex
717     Иначе
717       Если (!bUseSubMenus)
719         Объявляет — TArray<FString> PropertyNames;
720         Объявляет — const FPropertyPath& CurPropertyPath(KeyablePropertySubMenuData[MenuDataIndex].PropertyPath);
721         Цикл — for (int32 PropertyNameIndex = PropertyNameIndexStart; PropertyNameIndex < CurPropertyPath.GetNumProperties(); ++PropertyNameIndex)
723           Объявляет — const FPropertyInfo& CurPropertyInfo(CurPropertyPath.GetPropertyInfo(PropertyNameIndex));
724           Если (CurPropertyInfo.ArrayIndex != INDEX_NONE)
726             Вызывает PropertyNames.Add(FText::Format( LOCTEXT("PropertyMenuTextFormat", "{0} [{1}]"), CurPropertyInfo.Property.Get()->GetDisplayNameText(), FText::AsNumber(CurPropertyInfo.ArrayIndex)).ToString())
731           Иначе
733             Вызывает PropertyNames.Add(CurPropertyInfo.Property.Get()->GetDisplayNameText().ToString())
736         Записывает в KeyablePropertySubMenuData[MenuDataIndex].MenuName значение FString::Join(PropertyNames, TEXT("."))
738         Вызывает AddPropertyMenuItem(AddTrackMenuBuilder, KeyablePropertySubMenuData[MenuDataIndex])
739         Операция — ++MenuDataIndex
742       Иначе
744         Объявляет — TArray<FPropertyPath> KeyableSubMenuPropertyPaths;
745         Вызывает KeyableSubMenuPropertyPaths.Add(KeyablePropertySubMenuData[MenuDataIndex].PropertyPath)
747         Цикл — for (; MenuDataIndex < KeyablePropertySubMenuData.Num() - 1; )
749           Если (KeyablePropertySubMenuData[MenuDataIndex].MenuName == KeyablePropertySubMenuData[MenuDataIndex + 1].MenuName)
751             Операция — ++MenuDataIndex
752             Вызывает KeyableSubMenuPropertyPaths.Add(KeyablePropertySubMenuData[MenuDataIndex].PropertyPath)
754           Иначе
756             Выходит из ближайшего цикла или switch — break;
760         Вызывает AddTrackMenuBuilder.AddSubMenu( FText::FromString(KeyablePropertySubMenuData[MenuDataIndex].MenuName), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &FObjectBindingModel::HandleAddTrackSubMenuNew, KeyableSubMenuPropertyPaths, PropertyNameIndexStart + 1))
765         Операция — ++MenuDataIndex
769   Вызывает AddTrackMenuBuilder.EndSection()
772 Если (AddTrackMenuBuilder.GetMultiBox()->GetBlocks().Num() == NumStartingBlocks)
774   Объявляет — TSharedRef<SWidget> EmptyTip = SNew(SBox) .Padding(FMargin(15.f, 7.5f)) [ SNew(STextBlock) .Text(LOCTEXT("NoKeyablePropertiesFound", "No keyable properties or tracks")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ];
782   Вызывает AddTrackMenuBuilder.AddWidget(EmptyTip, FText(), true, false)
```

<a id="sym-1089891"></a>

## UE::Sequencer::FObjectBindingModel::AddPropertyMenuItems::FCategorySortPredicate::operator ()

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 623 · function

```
bool UE::Sequencer::FObjectBindingModel::AddPropertyMenuItems::FCategorySortPredicate::operator ()(const FString & A,const FString & B) const
```

AST · строки 623–637

```
625 Если (A == DefaultPropertyCategory)
627   Возвращает true
629 Иначе
629   Если (B == DefaultPropertyCategory)
631     Возвращает false
633   Иначе
635     Возвращает A.Compare(B) < 0
```

<a id="sym-1089892"></a>

## UE::Sequencer::FObjectBindingModel::HandleAddTrackSubMenuNew

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 786 · function

```
void UE::Sequencer::FObjectBindingModel::HandleAddTrackSubMenuNew(FMenuBuilder & AddTrackMenuBuilder,TArray<FPropertyPath> KeyablePropertyPaths,int32 PropertyNameIndexStart)
```

Передаёт управление AddPropertyMenuItems с аргументами AddTrackMenuBuilder, 0, KeyablePropertyPaths, PropertyNameIndexStart. Сам вызов записан как отдельная инструкция.

AST · строки 786–789

```
788 Вызывает AddPropertyMenuItems(AddTrackMenuBuilder, 0, KeyablePropertyPaths, PropertyNameIndexStart)
```

<a id="sym-1089893"></a>

## UE::Sequencer::FObjectBindingModel::HandlePropertyMenuItemExecute

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 791 · function

```
void UE::Sequencer::FObjectBindingModel::HandlePropertyMenuItemExecute(FPropertyPath PropertyPath)
```

AST · строки 791–826

```
793 Объявляет — TSharedPtr<FSequencer> Sequencer = OwnerModel->GetSequencerImpl();
794 Объявляет — UObject *BoundObject = GetFirstBoundObject(ObjectBindingID);
795 Объявляет — TArray<UObject*> KeyableBoundObjects;
796 Если (BoundObject != nullptr)
798   Если (Sequencer->CanKeyProperty(FCanKeyPropertyParams(BoundObject->GetClass(), PropertyPath)))
800     Вызывает KeyableBoundObjects.Add(BoundObject)
806 Если (OwnerModel->GetEditor()->GetSelection()->Outliner.IsSelected(SharedThis(this)))
808   Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : OwnerModel->GetEditor()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
810     Объявляет — FGuid Guid = ObjectBindingNode->GetObjectGuid();
811     Перебор — for (auto RuntimeObject : Sequencer->FindBoundObjects(Guid, OwnerModel->GetSequenceID()))
813       Если (Sequencer->CanKeyProperty(FCanKeyPropertyParams(RuntimeObject->GetClass(), PropertyPath)))
815         Вызывает KeyableBoundObjects.AddUnique(RuntimeObject.Get())
823 Объявляет — FKeyPropertyParams KeyPropertyParams(KeyableBoundObjects, PropertyPath, Sequencer->GetAutoSetTrackDefaults() == false ? ESequencerKeyMode::ManualKeyForced : ESequencerKeyMode::ManualKey);
825 Вызывает Sequencer->KeyProperty(KeyPropertyParams)
```

<a id="sym-1089894"></a>

## UE::Sequencer::FObjectBindingModel::AddPropertyMenuItem

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 828 · function

```
void UE::Sequencer::FObjectBindingModel::AddPropertyMenuItem(FMenuBuilder & AddTrackMenuBuilder,const FPropertyMenuData & KeyablePropertyMenuData)
```

AST · строки 828–832

```
830 Объявляет — FUIAction AddTrackMenuAction(FExecuteAction::CreateSP(this, &FObjectBindingModel::HandlePropertyMenuItemExecute, KeyablePropertyMenuData.PropertyPath));
831 Вызывает AddTrackMenuBuilder.AddMenuEntry(FText::FromString(KeyablePropertyMenuData.MenuName), FText(), FSlateIcon(), AddTrackMenuAction)
```

<a id="sym-1089895"></a>

## UE::Sequencer::FObjectBindingModel::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 834 · function

```
void UE::Sequencer::FObjectBindingModel::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 834–885

```
836 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
837 Объявляет — FSequencer* Sequencer = EditorViewModel->GetSequencerImpl().Get();
838 Объявляет — ISequencerModule& SequencerModule = FModuleManager::GetModuleChecked<ISequencerModule>("Sequencer");
839 Объявляет — UObject* BoundObject = GetFirstBoundObject(ObjectBindingID);
840 Объявляет — const UClass* ObjectClass = FindObjectClass();
842 Объявляет — TSharedPtr<FExtender> Extender = EditorViewModel->GetSequencerMenuExtender( SequencerModule.GetObjectBindingContextMenuExtensibilityManager(), TArrayBuilder<UObject*>().Add(BoundObject), &FSequencerCustomizationInfo::OnBuildObjectBindingContextMenu, SharedThis(this));
845 Если (Extender.IsValid())
847   Вызывает MenuBuilder.PushExtender(Extender.ToSharedRef())
851 Вызывает MenuBuilder.BeginSection("ObjectBindingActions")
852 Вызывает MenuBuilder.EndSection()
855 Вызывает Sequencer->BuildCustomContextMenuForGuid(MenuBuilder, ObjectBindingID)
858 Объявляет — TArray<FGuid> ObjectBindings;
859 Вызывает ObjectBindings.Add(ObjectBindingID)
862 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : OwnerModel->GetEditor()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
864   Объявляет — FGuid Guid = ObjectBindingNode->GetObjectGuid();
865   Если (Guid != ObjectBindingID)
867     Если (UObject* OtherBoundObject = GetFirstBoundObject(Guid))
869       Если (ObjectClass == ObjectBindingNode->FindObjectClass())
871         Вызывает ObjectBindings.Add(Guid)
878 Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : Sequencer->GetTrackEditors())
880   Вызывает TrackEditor->BuildObjectBindingContextMenu(MenuBuilder, ObjectBindings, ObjectClass)
884 Вызывает FOutlinerItemModel::BuildContextMenu(MenuBuilder)
```

<a id="sym-1089896"></a>

## UE::Sequencer::FObjectBindingModel::BuildOrganizeContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 887 · function

```
void UE::Sequencer::FObjectBindingModel::BuildOrganizeContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 887–896

```
889 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("TagsLabel", "Tags"), LOCTEXT("TagsTooltip", "Show this object binding's tags"), FNewMenuDelegate::CreateSP(this, &FObjectBindingModel::AddTagMenu) )
895 Вызывает FOutlinerItemModel::BuildOrganizeContextMenu(MenuBuilder)
```

<a id="sym-1089897"></a>

## UE::Sequencer::FObjectBindingModel::BuildSidebarMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 898 · function

```
void UE::Sequencer::FObjectBindingModel::BuildSidebarMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 898–939

```
900 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
901 Если (!EditorViewModel.IsValid())
903   Завершает вызов без значения
906 Объявляет — FSequencer* const Sequencer = EditorViewModel->GetSequencerImpl().Get();
907 Если (!Sequencer)
909   Завершает вызов без значения
912 Объявляет — ISequencerModule& SequencerModule = FModuleManager::GetModuleChecked<ISequencerModule>(TEXT("Sequencer"));
913 Объявляет — UObject* BoundObject = GetFirstBoundObject(ObjectBindingID);
915 Объявляет — const TSharedPtr<FExtender> Extender = EditorViewModel->GetSequencerMenuExtender(SequencerModule.GetSidebarExtensibilityManager() , TArrayBuilder<UObject*>().Add(BoundObject), &FSequencerCustomizationInfo::OnBuildSidebarMenu, SharedThis(this));
917 Если (Extender.IsValid())
919   Вызывает MenuBuilder.PushExtender(Extender.ToSharedRef())
922 Вызывает MenuBuilder.BeginSection(TEXT("ObjectBindingActions"), LOCTEXT("ObjectBindingsMenuSection", "Object Bindings"))
923 Вызывает MenuBuilder.EndSection()
926 Вызывает Sequencer->BuildCustomContextMenuForGuid(MenuBuilder, ObjectBindingID)
929 Объявляет — TArray<FGuid> ObjectBindings;
930 Вызывает ObjectBindings.Add(ObjectBindingID)
932 Объявляет — const UClass* const ObjectClass = FindObjectClass();
933 Перебор — for (const TSharedPtr<ISequencerTrackEditor>& TrackEditor : Sequencer->GetTrackEditors())
935   Вызывает TrackEditor->BuildObjectBindingContextMenu(MenuBuilder, ObjectBindings, ObjectClass)
938 Вызывает FOutlinerItemModel::BuildSidebarMenu(MenuBuilder)
```

<a id="sym-1089898"></a>

## UE::Sequencer::FObjectBindingModel::AddTagMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 941 · function

```
void UE::Sequencer::FObjectBindingModel::AddTagMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 941–998

```
943 Вызывает MenuBuilder.AddMenuEntry(FSequencerCommands::Get().OpenTaggedBindingManager)
945 Объявляет — TSharedPtr<FSequencer> Sequencer = OwnerModel->GetSequencerImpl();
947 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetRootMovieSceneSequence();
948 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
950 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ObjectTagsHeader", "Object Tags"))
952 Объявляет — TSet<FName> AllTags;
955 Объявляет — FMovieSceneSequenceID SequenceID = OwnerModel->GetSequenceID();
956 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : OwnerModel->GetEditor()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
958   Объявляет — const FGuid& ObjectID = ObjectBindingNode->GetObjectGuid();
960   Объявляет — UE::MovieScene::FFixedObjectBindingID BindingID(ObjectID, SequenceID);
961   Цикл — for (auto It = Sequencer->GetObjectBindingTagCache()->IterateTags(BindingID); It; ++It)
963     Вызывает AllTags.Add(It.Value())
967 Объявляет — bool bIsReadOnly = MovieScene->IsReadOnly();
968 Перебор — for (const FName& TagName : AllTags)
970   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(TagName), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FObjectBindingModel::ToggleTag, TagName), FCanExecuteAction::CreateLambda([bIsReadOnly] { return bIsReadOnly == false; }), FGetActionCheckState::CreateSP(this, &FObjectBindingModel::GetTagCheckState, TagName) ), NAME_None, EUserInterfaceActionType::ToggleButton )
984 Вызывает MenuBuilder.EndSection()
986 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AddNewHeader", "Add Tag"))
988 Если (!MovieScene->IsReadOnly())
990   Объявляет — TSharedRef<SWidget> Widget = SNew(SObjectBindingTag) .OnCreateNew(this, &FObjectBindingModel::HandleAddTag);
994   Вызывает MenuBuilder.AddWidget(Widget, FText())
997 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1089899"></a>

## UE::Sequencer::FObjectBindingModel::AddTagMenu::__anond67186760402

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 976 · function

```
UE::Sequencer::FObjectBindingModel::AddTagMenu::__anond67186760402
```

Лямбда AST · строки 976–976

```
976 Захват лямбды — [bIsReadOnly]
976 Возвращает bIsReadOnly == false
```

<a id="sym-1089900"></a>

## UE::Sequencer::FObjectBindingModel::GetTagCheckState

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1000 · function

```
ECheckBoxState UE::Sequencer::FObjectBindingModel::GetTagCheckState(FName TagName)
```

AST · строки 1000–1027

```
1002 Объявляет — ECheckBoxState CheckBoxState = ECheckBoxState::Undetermined;
1004 Объявляет — TSharedPtr<FSequencer> Sequencer = OwnerModel->GetSequencerImpl();
1005 Объявляет — FMovieSceneSequenceID SequenceID = OwnerModel->GetSequenceID();
1007 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : OwnerModel->GetEditor()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
1009   Объявляет — const FGuid& ObjectID = ObjectBindingNode->GetObjectGuid();
1011   Объявляет — UE::MovieScene::FFixedObjectBindingID BindingID(ObjectID, SequenceID);
1012   Объявляет — ECheckBoxState ThisCheckState = Sequencer->GetObjectBindingTagCache()->HasTag(BindingID, TagName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
1016   Если (CheckBoxState == ECheckBoxState::Undetermined)
1018     Записывает в CheckBoxState значение ThisCheckState
1020   Иначе
1020     Если (CheckBoxState != ThisCheckState)
1022       Возвращает ECheckBoxState::Undetermined
1026 Возвращает CheckBoxState
```

<a id="sym-1089901"></a>

## UE::Sequencer::FObjectBindingModel::ToggleTag

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1029 · function

```
void UE::Sequencer::FObjectBindingModel::ToggleTag(FName TagName)
```

AST · строки 1029–1047

```
1031 Объявляет — TSharedPtr<FSequencer> Sequencer = OwnerModel->GetSequencerImpl();
1032 Объявляет — FMovieSceneSequenceID SequenceID = OwnerModel->GetSequenceID();
1034 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : OwnerModel->GetEditor()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
1036   Объявляет — const FGuid& ObjectID = ObjectBindingNode->GetObjectGuid();
1038   Объявляет — UE::MovieScene::FFixedObjectBindingID BindingID(ObjectID, SequenceID);
1039   Если (!Sequencer->GetObjectBindingTagCache()->HasTag(BindingID, TagName))
1041     Вызывает HandleAddTag(TagName)
1042     Завершает вызов без значения
1046 Вызывает HandleDeleteTag(TagName)
```

<a id="sym-1089902"></a>

## UE::Sequencer::FObjectBindingModel::HandleDeleteTag

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1049 · function

```
void UE::Sequencer::FObjectBindingModel::HandleDeleteTag(FName TagName)
```

AST · строки 1049–1063

```
1051 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("RemoveBindingTag", "Remove tag '{0}' from binding(s)"), FText::FromName(TagName)));
1053 Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
1054 Объявляет — UMovieScene* MovieScene = Sequencer->GetRootMovieSceneSequence()->GetMovieScene();
1055 Вызывает MovieScene->Modify()
1057 Объявляет — FMovieSceneSequenceID SequenceID = OwnerModel->GetSequenceID();
1058 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : OwnerModel->GetEditor()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
1060   Объявляет — const FGuid& ObjectID = ObjectBindingNode->GetObjectGuid();
1061   Вызывает MovieScene->UntagBinding(TagName, UE::MovieScene::FFixedObjectBindingID(ObjectID, SequenceID))
```

<a id="sym-1089903"></a>

## UE::Sequencer::FObjectBindingModel::HandleAddTag

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1065 · function

```
void UE::Sequencer::FObjectBindingModel::HandleAddTag(FName TagName)
```

AST · строки 1065–1079

```
1067 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("CreateBindingTag", "Add new tag {0} to binding(s)"), FText::FromName(TagName)));
1069 Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
1070 Объявляет — UMovieScene* MovieScene = Sequencer->GetRootMovieSceneSequence()->GetMovieScene();
1071 Вызывает MovieScene->Modify()
1073 Объявляет — FMovieSceneSequenceID SequenceID = OwnerModel->GetSequenceID();
1074 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : OwnerModel->GetEditor()->GetSelection()->Outliner.Filter<FObjectBindingModel>())
1076   Объявляет — const FGuid& ObjectID = ObjectBindingNode->GetObjectGuid();
1077   Вызывает MovieScene->TagBinding(TagName, UE::MovieScene::FFixedObjectBindingID(ObjectID, SequenceID))
```

<a id="sym-1089904"></a>

## UE::Sequencer::FObjectBindingModel::SortChildren

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1081 · function

```
void UE::Sequencer::FObjectBindingModel::SortChildren()
```

AST · строки 1081–1084

```
1083 Вызывает ISortableExtension::SortChildren(SharedThis(this), ESortingMode::PriorityFirst)
```

<a id="sym-1089905"></a>

## UE::Sequencer::FObjectBindingModel::GetSortingKey

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1086 · function

```
FSortingKey UE::Sequencer::FObjectBindingModel::GetSortingKey() const
```

AST · строки 1086–1108

```
1088 Объявляет — FSortingKey SortingKey;
1090 Если (OwnerModel)
1092   Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
1093   Объявляет — const FMovieSceneBinding* MovieSceneBinding = MovieScene->FindBinding(ObjectBindingID);
1095   Если (MovieSceneBinding)
1097     Записывает в SortingKey.CustomOrder значение MovieSceneBinding->GetSortingOrder()
1100   Записывает в SortingKey.DisplayName значение MovieScene->GetObjectDisplayName(ObjectBindingID)
1104 Объявляет — const bool bHasParentObjectBinding = (CastParent<IObjectBindingExtension>() != nullptr);
1105 Вызывает SortingKey.PrioritizeBy(bHasParentObjectBinding ? 2 : 1)
1107 Возвращает SortingKey
```

<a id="sym-1089906"></a>

## UE::Sequencer::FObjectBindingModel::SetCustomOrder

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1110 · function

```
void UE::Sequencer::FObjectBindingModel::SetCustomOrder(int32 InCustomOrder)
```

AST · строки 1110–1121

```
1112 Если (OwnerModel)
1114   Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
1115   Объявляет — FMovieSceneBinding* MovieSceneBinding = MovieScene->FindBinding(ObjectBindingID);
1116   Если (MovieSceneBinding)
1118     Вызывает MovieSceneBinding->SetSortingOrder(InCustomOrder)
```

<a id="sym-1089907"></a>

## UE::Sequencer::FObjectBindingModel::CanDrag

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1123 · function

```
bool UE::Sequencer::FObjectBindingModel::CanDrag() const
```

AST · строки 1123–1128

```
1126 Объявляет — TSharedPtr<IObjectBindingExtension> ObjectBindingExtension = FindAncestorOfType<IObjectBindingExtension>();
1127 Возвращает ObjectBindingExtension == nullptr
```

<a id="sym-1089908"></a>

## UE::Sequencer::FObjectBindingModel::CanDelete

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1130 · function

```
bool UE::Sequencer::FObjectBindingModel::CanDelete(FText * OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1130–1133

```
1132 Возвращает true
```

<a id="sym-1089909"></a>

## UE::Sequencer::FObjectBindingModel::Delete

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1135 · function

```
void UE::Sequencer::FObjectBindingModel::Delete()
```

AST · строки 1135–1166

```
1137 Если (OwnerModel)
1139   Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
1140   Объявляет — UMovieScene* MovieScene = Sequencer->GetRootMovieSceneSequence()->GetMovieScene();
1142   Вызывает MovieScene->Modify()
1145   Объявляет — UE::MovieScene::FFixedObjectBindingID BindingID(ObjectBindingID, OwnerModel->GetSequenceID());
1146   Цикл — for (auto It = OwnerModel->GetSequencerImpl()->GetObjectBindingTagCache()->IterateTags(BindingID); It; ++It)
1148     Вызывает MovieScene->UntagBinding(It.Value(), BindingID)
1153   Перебор — for (const TViewModelPtr<FObjectBindingModel>& ChildObject : GetChildrenOfType<FObjectBindingModel>(EViewModelListType::Outliner).ToArray())
1155     Вызывает ChildObject->Delete()
1159   Если (TViewModelPtr<FFolderModel> ParentFolder = CastParent<FFolderModel>())
1161     Вызывает ParentFolder->GetFolder()->RemoveChildObjectBinding(ObjectBindingID)
1164   Вызывает BindingLifetimeOverlayModel.Reset()
```

<a id="sym-1089910"></a>

## UE::Sequencer::FObjectBindingModel::IsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1168 · function

```
bool UE::Sequencer::FObjectBindingModel::IsMuted() const
```

AST · строки 1168–1184

```
1170 Если (OwnerModel)
1172   Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
1173   Объявляет — FMovieSceneBinding* MovieSceneBinding = MovieScene->FindBinding(ObjectBindingID);
1174   Если (MovieSceneBinding)
1176     Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = MovieSceneBinding->FindDecoration<UMovieSceneMuteSoloDecoration>())
1178       Возвращает MuteSoloDecoration->IsMuted()
1183 Возвращает false
```

<a id="sym-1089911"></a>

## UE::Sequencer::FObjectBindingModel::SetIsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1186 · function

```
void UE::Sequencer::FObjectBindingModel::SetIsMuted(bool bIsMuted)
```

AST · строки 1186–1203

```
1188 Если (OwnerModel)
1190   Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
1191   Объявляет — FMovieSceneBinding* MovieSceneBinding = MovieScene->FindBinding(ObjectBindingID);
1192   Если (MovieSceneBinding)
1194     Объявляет — const bool bAlwaysMarkDirty = false;
1195     Вызывает MovieScene->Modify(bAlwaysMarkDirty)
1197     Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Cast<UMovieSceneMuteSoloDecoration>(MovieSceneBinding->GetOrCreateDecoration(UMovieSceneMuteSoloDecoration::StaticClass(), MovieScene, [this](UObject* Decoration) {})))
1199       Вызывает MuteSoloDecoration->SetMuted(bIsMuted)
```

<a id="sym-1089912"></a>

## UE::Sequencer::FObjectBindingModel::SetIsMuted::__anond67186760502

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1197 · function

```
UE::Sequencer::FObjectBindingModel::SetIsMuted::__anond67186760502(UObject* Decoration)
```

Лямбда AST · строки 1197–1197

```
1197 Захват лямбды — [this]
1197 Пустое тело функции.
```

<a id="sym-1089913"></a>

## UE::Sequencer::FObjectBindingModel::IsSolo

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1205 · function

```
bool UE::Sequencer::FObjectBindingModel::IsSolo() const
```

AST · строки 1205–1221

```
1207 Если (OwnerModel)
1209   Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
1210   Объявляет — FMovieSceneBinding* MovieSceneBinding = MovieScene->FindBinding(ObjectBindingID);
1211   Если (MovieSceneBinding)
1213     Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = MovieSceneBinding->FindDecoration<UMovieSceneMuteSoloDecoration>())
1215       Возвращает MuteSoloDecoration->IsSoloed()
1220 Возвращает false
```

<a id="sym-1089914"></a>

## UE::Sequencer::FObjectBindingModel::SetIsSoloed

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1223 · function

```
void UE::Sequencer::FObjectBindingModel::SetIsSoloed(bool bIsSoloed)
```

AST · строки 1223–1240

```
1225 Если (OwnerModel)
1227   Объявляет — UMovieScene* MovieScene = OwnerModel->GetMovieScene();
1228   Объявляет — FMovieSceneBinding* MovieSceneBinding = MovieScene->FindBinding(ObjectBindingID);
1229   Если (MovieSceneBinding)
1231     Объявляет — const bool bAlwaysMarkDirty = false;
1232     Вызывает MovieScene->Modify(bAlwaysMarkDirty)
1234     Если (UMovieSceneMuteSoloDecoration* MuteSoloDecoration = Cast<UMovieSceneMuteSoloDecoration>(MovieSceneBinding->GetOrCreateDecoration(UMovieSceneMuteSoloDecoration::StaticClass(), MovieScene, [this](UObject* Decoration) {})))
1236       Вызывает MuteSoloDecoration->SetSoloed(bIsSoloed)
```

<a id="sym-1089915"></a>

## UE::Sequencer::FObjectBindingModel::SetIsSoloed::__anond67186760602

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1234 · function

```
UE::Sequencer::FObjectBindingModel::SetIsSoloed::__anond67186760602(UObject* Decoration)
```

Лямбда AST · строки 1234–1234

```
1234 Захват лямбды — [this]
1234 Пустое тело функции.
```

<a id="sym-1089916"></a>

## UE::Sequencer::FObjectBindingModel::GetFirstBoundObject

Source/Editor/Sequencer/Private/MVVM/ViewModels/ObjectBindingModel.cpp, строка 1242 · function

```
UObject * UE::Sequencer::FObjectBindingModel::GetFirstBoundObject(FGuid InGuid)
```

AST · строки 1242–1260

```
1244 Объявляет — TSharedPtr<ISequencer> Sequencer = OwnerModel->GetSequencer();
1245 Если (!Sequencer)
1247   Возвращает nullptr
1250 Перебор — for (TWeakObjectPtr<UObject> RuntimeObject : Sequencer->FindObjectsInCurrentSequence(InGuid))
1252   Объявляет — UObject* BoundObject = RuntimeObject.Get();
1253   Если (BoundObject)
1255     Возвращает BoundObject
1259 Возвращает nullptr
```

<a id="sym-1089917"></a>

## UE::Sequencer::FOutlinerIndicatorColumn::FOutlinerIndicatorColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/OutlinerIndicatorColumn.cpp, строка 19 · function

```
UE::Sequencer::FOutlinerIndicatorColumn::FOutlinerIndicatorColumn()
```

AST · строки 19–25

```
21 Записывает в Name значение FCommonOutlinerNames::Indicator
22 Записывает в Label значение LOCTEXT("IndicatorColumnLabel", "Indicators")
23 Записывает в Position значение FOutlinerColumnPosition{ 0, EOutlinerColumnGroup::LeftGutter }
24 Записывает в Layout значение FOutlinerColumnLayout{ 14, FMargin(0.f, 0.f), HAlign_Fill, VAlign_Fill, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::None }
```

<a id="sym-1089918"></a>

## UE::Sequencer::FOutlinerIndicatorColumn::IsItemCompatibleWithColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/OutlinerIndicatorColumn.cpp, строка 27 · function

```
bool UE::Sequencer::FOutlinerIndicatorColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

AST · строки 27–50

```
29 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = InParams.Editor->CastThisShared<FSequencerEditorViewModel>();
30 Если (!Editor)
32   Возвращает false
35 Объявляет — TSharedPtr<FSequencer> Sequencer = Editor->GetSequencerImpl();
36 Если (!Sequencer)
38   Возвращает false
41 Перебор — for (const TTuple< FName, TSharedPtr<IOutlinerIndicatorBuilder> >& OutlinerIndicator : Sequencer->GetOutlinerIndicators())
43   Если (OutlinerIndicator.Value.Get()->IsItemCompatibleWithIndicator(InParams))
45     Возвращает true
49 Возвращает false
```

<a id="sym-1089919"></a>

## UE::Sequencer::FOutlinerIndicatorColumn::CreateColumnWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/OutlinerIndicatorColumn.cpp, строка 52 · function

```
TSharedPtr<SWidget> UE::Sequencer::FOutlinerIndicatorColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

AST · строки 52–91

```
54 Объявляет — TViewModelPtr<FSequencerEditorViewModel> Editor = InParams.Editor->CastThisShared<FSequencerEditorViewModel>();
55 Если (!Editor)
57   Возвращает nullptr
60 Объявляет — TSharedPtr<FSequencer> Sequencer = Editor->GetSequencerImpl();
61 Если (!Sequencer)
63   Возвращает nullptr
66 Записывает в ColumnWidget значение SNew(SHorizontalBox)
68 Объявляет — TArray<TSharedPtr<IOutlinerIndicatorBuilder> > CompatibleIndicators;
70 Перебор — for (const TTuple< FName, TSharedPtr<IOutlinerIndicatorBuilder> >& OutlinerIndicator : Sequencer->GetOutlinerIndicators())
72   Объявляет — TSharedPtr<IOutlinerIndicatorBuilder> Indicator = OutlinerIndicator.Value;
74   Если (Indicator->IsItemCompatibleWithIndicator(InParams))
76     Вызывает CompatibleIndicators.Add(Indicator)
80 Объявляет — const int32 NumCompatibleIndicators = CompatibleIndicators.Num();
82 Перебор — for (TSharedPtr<IOutlinerIndicatorBuilder>& Indicator : CompatibleIndicators)
84   Операция — ColumnWidget->AddSlot() [ Indicator->CreateIndicatorWidget(InParams, TreeViewRow, SharedThis(this), NumCompatibleIndicators).ToSharedRef() ]
90 Возвращает ColumnWidget
```

<a id="sym-1089920"></a>

## UE::Sequencer::FOutlinerIndicatorColumn::FOutlinerIndicatorColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/OutlinerIndicatorColumn.h, строка 20 · prototype

```
UE::Sequencer::FOutlinerIndicatorColumn::FOutlinerIndicatorColumn()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089917)

<a id="sym-1089921"></a>

## UE::Sequencer::FOutlinerIndicatorColumn::IsItemCompatibleWithColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/OutlinerIndicatorColumn.h, строка 22 · prototype

```
bool UE::Sequencer::FOutlinerIndicatorColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089918)

<a id="sym-1089922"></a>

## UE::Sequencer::FOutlinerIndicatorColumn::CreateColumnWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/OutlinerIndicatorColumn.h, строка 23 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FOutlinerIndicatorColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089919)

<a id="sym-1089923"></a>

## UE::Sequencer::FPinOutlinerColumn::FPinOutlinerColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/PinOutlinerColumn.cpp, строка 18 · function

```
UE::Sequencer::FPinOutlinerColumn::FPinOutlinerColumn()
```

AST · строки 18–24

```
20 Записывает в Name значение FCommonOutlinerNames::Pin
21 Записывает в Label значение LOCTEXT("PinColumnLabel", "Pin")
22 Записывает в Position значение FOutlinerColumnPosition{ 0, EOutlinerColumnGroup::AssetToggles }
23 Записывает в Layout значение FOutlinerColumnLayout{ 14, FMargin(4.f, 0.f), HAlign_Center, VAlign_Center, EOutlinerColumnSizeMode::Fixed, EOutlinerColumnFlags::None }
```

<a id="sym-1089924"></a>

## UE::Sequencer::FPinOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/PinOutlinerColumn.cpp, строка 26 · function

```
bool UE::Sequencer::FPinOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

AST · строки 26–38

```
28 Если (InParams.Editor)
30   Объявляет — FPinEditorExtension* PinEditorExtension = InParams.Editor->CastDynamic<FPinEditorExtension>();
31   Если (PinEditorExtension)
33     Возвращает PinEditorExtension->IsNodePinnable(InParams.OutlinerExtension)
37 Возвращает false
```

<a id="sym-1089925"></a>

## UE::Sequencer::FPinOutlinerColumn::CreateColumnWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/PinOutlinerColumn.cpp, строка 40 · function

```
TSharedPtr<SWidget> UE::Sequencer::FPinOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

AST · строки 40–43

```
42 Возвращает SNew(SPinColumnWidget, SharedThis(this), InParams)
```

<a id="sym-1089926"></a>

## UE::Sequencer::FPinOutlinerColumn::FPinOutlinerColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/PinOutlinerColumn.h, строка 18 · prototype

```
UE::Sequencer::FPinOutlinerColumn::FPinOutlinerColumn()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089923)

<a id="sym-1089927"></a>

## UE::Sequencer::FPinOutlinerColumn::IsItemCompatibleWithColumn

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/PinOutlinerColumn.h, строка 20 · prototype

```
bool UE::Sequencer::FPinOutlinerColumn::IsItemCompatibleWithColumn(const FCreateOutlinerColumnParams & InParams) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089924)

<a id="sym-1089928"></a>

## UE::Sequencer::FPinOutlinerColumn::CreateColumnWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerColumns/PinOutlinerColumn.h, строка 21 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FPinOutlinerColumn::CreateColumnWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089925)

<a id="sym-1089929"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::FOutlinerFilterAreaManager

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.cpp, строка 15 · function

```
UE::Sequencer::FOutlinerFilterAreaManager::FOutlinerFilterAreaManager(TWeakPtr<FSequencer> InSequencer,const TSharedRef<FLinkedFilterViewModel> & InSequencerFilterViewModel)
```

AST · строки 15–27

```
18 Инициализирует — : FFilterAreaManager(ConfigIds::FilterArea_Outliner, MoveTemp(InSequencer), InSequencerFilterViewModel)
20 Вызывает GetFilterModel()->OnFilterModeChanged().AddRaw(this, &FOutlinerFilterAreaManager::OnFilterModeChanged)
22 Объявляет — const TSharedRef<FSequencerFilterBar> SharedFilterBar = GetFilterModel()->GetLinkedFilterBarImpl();
23 Вызывает SharedFilterBar->OnChangeOutlinerExtensionFilterState().AddRaw(this, &FOutlinerFilterAreaManager::OnFilterStateChanged_LinkedFilterBar)
25 Объявляет — const TSharedRef<FSequencerFilterBar> InstancedFilterBar = GetFilterModel()->GetInstancedFilterBarImpl();
26 Вызывает InstancedFilterBar->OnChangeOutlinerExtensionFilterState().AddRaw(this, &FOutlinerFilterAreaManager::OnFilterStateChanged_InstancedFilterBar)
```

<a id="sym-1089930"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::~FOutlinerFilterAreaManager

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.cpp, строка 29 · function

```
UE::Sequencer::FOutlinerFilterAreaManager::~FOutlinerFilterAreaManager()
```

AST · строки 29–38

```
31 Вызывает GetFilterModel()->OnFilterModeChanged().RemoveAll(this)
33 Объявляет — const TSharedRef<FSequencerFilterBar> SharedFilterBar = GetFilterModel()->GetLinkedFilterBarImpl();
34 Вызывает SharedFilterBar->OnChangeOutlinerExtensionFilterState().RemoveAll(this)
36 Объявляет — const TSharedRef<FSequencerFilterBar> InstancedFilterBar = GetFilterModel()->GetInstancedFilterBarImpl();
37 Вызывает InstancedFilterBar->OnChangeOutlinerExtensionFilterState().RemoveAll(this)
```

<a id="sym-1089931"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::BindCommands

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.cpp, строка 40 · function

```
void UE::Sequencer::FOutlinerFilterAreaManager::BindCommands(const TSharedRef<FUICommandList> & InSequencerCommandList) const
```

AST · строки 40–43

```
42 Вызывает InSequencerCommandList->Append(GetFilterAreaCommandList())
```

<a id="sym-1089932"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::GetFilterMode

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.cpp, строка 45 · function

```
ELinkedFilterMode UE::Sequencer::FOutlinerFilterAreaManager::GetFilterMode() const
```

AST · строки 45–48

```
47 Возвращает GetFilterModel()->GetFilterMode()
```

<a id="sym-1089933"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::OnFilterModeChanged

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.cpp, строка 50 · function

```
void UE::Sequencer::FOutlinerFilterAreaManager::OnFilterModeChanged()
```

AST · строки 50–55

```
54 Вызывает GetFilterModel()->GetActiveFilterBar()->RequestFilterUpdate()
```

<a id="sym-1089934"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::OnFilterStateChanged_LinkedFilterBar

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.cpp, строка 57 · function

```
void UE::Sequencer::FOutlinerFilterAreaManager::OnFilterStateChanged_LinkedFilterBar(const TViewModelPtr<IOutlinerExtension> & InItem,bool bInIsFilteredOut) const
```

AST · строки 57–65

```
61 Если (GetFilterMode() == ELinkedFilterMode::Linked)
63   Вызывает InItem->SetFilteredOut(bInIsFilteredOut)
```

<a id="sym-1089935"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::OnFilterStateChanged_InstancedFilterBar

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.cpp, строка 67 · function

```
void UE::Sequencer::FOutlinerFilterAreaManager::OnFilterStateChanged_InstancedFilterBar(const TViewModelPtr<IOutlinerExtension> & InItem,bool bInIsFilteredOut) const
```

AST · строки 67–75

```
71 Если (GetFilterMode() == ELinkedFilterMode::Instanced)
73   Вызывает InItem->SetFilteredOut(bInIsFilteredOut)
```

<a id="sym-1089936"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::FOutlinerFilterAreaManager

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.h, строка 28 · prototype

```
UE::Sequencer::FOutlinerFilterAreaManager::FOutlinerFilterAreaManager(TWeakPtr<FSequencer> InSequencer,const TSharedRef<FLinkedFilterViewModel> & InSequencerFilterViewModel)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089929)

<a id="sym-1089937"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::~FOutlinerFilterAreaManager

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.h, строка 29 · prototype

```
UE::Sequencer::FOutlinerFilterAreaManager::~FOutlinerFilterAreaManager()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089930)

<a id="sym-1089938"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::BindCommands

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.h, строка 32 · prototype

```
void UE::Sequencer::FOutlinerFilterAreaManager::BindCommands(const TSharedRef<FUICommandList> & InSequencerCommandList) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089931)

Комментарий исходника

```
Binds the filter bar commands.
```

<a id="sym-1089939"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::GetFilterMode

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.h, строка 37 · prototype

```
ELinkedFilterMode UE::Sequencer::FOutlinerFilterAreaManager::GetFilterMode() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089932)

Комментарий исходника

```
@return The filter mode that Sequencer is currently using.
```

<a id="sym-1089940"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::OnFilterModeChanged

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.h, строка 40 · prototype

```
void UE::Sequencer::FOutlinerFilterAreaManager::OnFilterModeChanged()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089933)

Комментарий исходника

```
Schedules the IOutlinerExtensions to be updated with SetFilteredOut calls to reflect the state of the new filter bar.
```

<a id="sym-1089941"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::OnFilterStateChanged_LinkedFilterBar

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.h, строка 43 · prototype

```
void UE::Sequencer::FOutlinerFilterAreaManager::OnFilterStateChanged_LinkedFilterBar(const TViewModelPtr<IOutlinerExtension> & InItem,bool bInIsFilteredOut) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089934)

Комментарий исходника

```
Handles propagating the IOutlinerExtension's filter out state if the active filter bar is the linked one.
```

<a id="sym-1089942"></a>

## UE::Sequencer::FOutlinerFilterAreaManager::OnFilterStateChanged_InstancedFilterBar

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerFilterAreaManager.h, строка 46 · prototype

```
void UE::Sequencer::FOutlinerFilterAreaManager::OnFilterStateChanged_InstancedFilterBar(const TViewModelPtr<IOutlinerExtension> & InItem,bool bInIsFilteredOut) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089935)

Комментарий исходника

```
Handles propagating the IOutlinerExtension's filter out state if the active filter bar is the instanced one.
```

<a id="sym-1089943"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::FConditionOutlinerIndicatorBuilder

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.cpp, строка 17 · function

```
UE::Sequencer::FConditionOutlinerIndicatorBuilder::FConditionOutlinerIndicatorBuilder()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1089944"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::GetIndicatorName

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.cpp, строка 21 · function

```
FName UE::Sequencer::FConditionOutlinerIndicatorBuilder::GetIndicatorName() const
```

AST · строки 21–24

```
23 Возвращает FCommonOutlinerNames::Condition
```

<a id="sym-1089945"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.cpp, строка 26 · function

```
bool UE::Sequencer::FConditionOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator(const FCreateOutlinerColumnParams & InParams) const
```

AST · строки 26–34

```
28 Если (FConditionStateCacheExtension* ConditionStateCache = InParams.OutlinerExtension.AsModel()->GetSharedData()->CastThis<FConditionStateCacheExtension>())
30   Возвращает EnumHasAnyFlags(ConditionStateCache->GetCachedFlags(InParams.OutlinerExtension), ECachedConditionState::HasCondition | ECachedConditionState::ParentHasCondition | ECachedConditionState::ChildHasCondition | ECachedConditionState::SectionHasCondition)
33 Возвращает false
```

<a id="sym-1089946"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::CreateIndicatorWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.cpp, строка 36 · function

```
TSharedPtr<SWidget> UE::Sequencer::FConditionOutlinerIndicatorBuilder::CreateIndicatorWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow,const TSharedRef<IOutlinerColumn> & OutlinerColumn,const int32 NumCompatibleIndicators)
```

AST · строки 36–80

```
38 Объявляет — static const FLinearColor ConditionColor = FLinearColor::FromSRGBColor(FColor(92, 220, 205));
40 Объявляет — TSharedRef<SConditionIndicatorWidget> ConditionIndicatorWidget = SNew(SConditionIndicatorWidget, OutlinerColumn, InParams);
41 Если (NumCompatibleIndicators > 1)
43   Возвращает SNew(SBorder) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(ConditionColor)
51 Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor_Lambda([WeakWidget = ConditionIndicatorWidget.ToWeakPtr()]() -> FLinearColor { if (WeakWidget.IsValid()) { return WeakWidget.Pin()->GetIndicatorBackgroundColorAndOpacity().GetSpecifiedColor(); } return FLinearColor(0, 0, 0, 0); }) ] + SOverlay::Slot() [ SNew(SBox) .WidthOverride(12.f) .HeightOverride(12.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ ConditionIndicatorWidget ] ]
```

<a id="sym-1089947"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::CreateIndicatorWidget::__anonb26f9e410102

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.cpp, строка 60 · function

```
FLinearColor UE::Sequencer::FConditionOutlinerIndicatorBuilder::CreateIndicatorWidget::__anonb26f9e410102()
```

Лямбда AST · строки 60–66

```
59 Захват лямбды — [WeakWidget = ConditionIndicatorWidget.ToWeakPtr()]
61 Если (WeakWidget.IsValid())
63   Возвращает WeakWidget.Pin()->GetIndicatorBackgroundColorAndOpacity().GetSpecifiedColor()
65 Возвращает FLinearColor(0, 0, 0, 0)
```

<a id="sym-1089948"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::FConditionOutlinerIndicatorBuilder

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.h, строка 18 · prototype

```
UE::Sequencer::FConditionOutlinerIndicatorBuilder::FConditionOutlinerIndicatorBuilder()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089943)

<a id="sym-1089949"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::GetIndicatorName

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.h, строка 20 · prototype

```
FName UE::Sequencer::FConditionOutlinerIndicatorBuilder::GetIndicatorName() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089944)

<a id="sym-1089950"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.h, строка 21 · prototype

```
bool UE::Sequencer::FConditionOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator(const FCreateOutlinerColumnParams & InParams) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089945)

<a id="sym-1089951"></a>

## UE::Sequencer::FConditionOutlinerIndicatorBuilder::CreateIndicatorWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/ConditionOutlinerIndicatorBuilder.h, строка 22 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FConditionOutlinerIndicatorBuilder::CreateIndicatorWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow,const TSharedRef<IOutlinerColumn> & OutlinerColumn,const int32 NumCompatibleIndicators)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089946)

<a id="sym-1089952"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::FTimeWarpOutlinerIndicatorBuilder

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.cpp, строка 21 · function

```
UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::FTimeWarpOutlinerIndicatorBuilder()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1089953"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::GetIndicatorName

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.cpp, строка 25 · function

```
FName UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::GetIndicatorName() const
```

AST · строки 25–28

```
27 Возвращает FCommonOutlinerNames::TimeWarp
```

<a id="sym-1089954"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.cpp, строка 30 · function

```
bool UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator(const FCreateOutlinerColumnParams & InParams) const
```

AST · строки 30–52

```
32 Если (TViewModelPtr<ISectionOwnerExtension> SectionOwner = InParams.OutlinerExtension.ImplicitCast())
34   Перебор — for (UMovieSceneSection* Section : SectionOwner->GetSections())
36     Если (!Section)
38       Переходит к следующей итерации — continue;
41     Если (FMovieSceneTimeWarpVariant* Variant = Section->GetTimeWarp())
43       Если (Variant->GetType() == EMovieSceneTimeWarpType::Custom && Variant->AsCustom() != nullptr)
45         Возвращает true
51 Возвращает false
```

<a id="sym-1089955"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::CreateIndicatorWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.cpp, строка 54 · function

```
TSharedPtr<SWidget> UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::CreateIndicatorWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow,const TSharedRef<IOutlinerColumn> & OutlinerColumn,const int32 NumCompatibleIndicators)
```

AST · строки 54–90

```
56 Объявляет — static const FLinearColor ConditionColor = FLinearColor::FromSRGBColor(FColor(212, 147, 20));
58 Если (NumCompatibleIndicators > 1)
60   Возвращает SNew(SBorder) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor_Lambda([this]() -> FLinearColor { return ConditionColor; })
68 Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor_Lambda([this]() -> FLinearColor { return ConditionColor; }) ] + SOverlay::Slot() [ SNew(SBox) .WidthOverride(12.f) .HeightOverride(12.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STimeWarpIndicatorWidget, OutlinerColumn, InParams) ] ]
```

<a id="sym-1089956"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::CreateIndicatorWidget::__anon8d281b230102

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.cpp, строка 65 · function

```
FLinearColor UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::CreateIndicatorWidget::__anon8d281b230102()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Возвращает ConditionColor
```

<a id="sym-1089957"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::CreateIndicatorWidget::__anon8d281b230202

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.cpp, строка 76 · function

```
FLinearColor UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::CreateIndicatorWidget::__anon8d281b230202()
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this]
76 Возвращает ConditionColor
```

<a id="sym-1089958"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::FTimeWarpOutlinerIndicatorBuilder

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.h, строка 18 · prototype

```
UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::FTimeWarpOutlinerIndicatorBuilder()
```

[Разбор связанной реализации](symbols-1090.md#sym-1089952)

<a id="sym-1089959"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::GetIndicatorName

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.h, строка 20 · prototype

```
FName UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::GetIndicatorName() const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089953)

<a id="sym-1089960"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.h, строка 21 · prototype

```
bool UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::IsItemCompatibleWithIndicator(const FCreateOutlinerColumnParams & InParams) const
```

[Разбор связанной реализации](symbols-1090.md#sym-1089954)

<a id="sym-1089961"></a>

## UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::CreateIndicatorWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerIndicators/TimeWarpOutlinerIndicatorBuilder.h, строка 22 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FTimeWarpOutlinerIndicatorBuilder::CreateIndicatorWidget(const FCreateOutlinerColumnParams & InParams,const TSharedRef<ISequencerTreeViewRow> & TreeViewRow,const TSharedRef<IOutlinerColumn> & OutlinerColumn,const int32 NumCompatibleIndicators)
```

[Разбор связанной реализации](symbols-1090.md#sym-1089955)

<a id="sym-1089962"></a>

## UE::Sequencer::NodeMatchesTextFilterTerm

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 47 · function

```
bool UE::Sequencer::NodeMatchesTextFilterTerm(TViewModelPtr<const UE::Sequencer::IOutlinerExtension> Node,const FCurveEditorTreeTextFilterTerm & Term)
```

AST · строки 47–65

```
49 Объявляет — using namespace UE::Sequencer;
51 Объявляет — FCurveEditorTreeTextFilterTerm::FMatchResult Match(Term.ChildToParentTokens);
53 Цикл с условием — while (Node && Match.IsPartialMatch())
55   Объявляет — FCurveEditorTreeTextFilterTerm::FMatchResult NewMatch = Match.Match(Node->GetLabel().ToString());
56   Если (NewMatch.IsAnyMatch())
59     Записывает в Match значение NewMatch
61   Записывает в Node значение Node.AsModel()->FindAncestorOfType<const IOutlinerExtension>()
64 Возвращает Match.IsTotalMatch()
```

<a id="sym-1089963"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 67 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem(FMenuBuilder & InMenuBuilder,const FBoolProperty * InProperty,TFunction<bool (UMovieSceneTrack *)> InValidator)
```

AST · строки 67–121

```
69 Объявляет — auto IsChecked = [InProperty, InValidator](const TArray<UMovieSceneTrack*>& InTracks) -> bool { return InTracks.ContainsByPredicate( [InValidator, InProperty](UMovieSceneTrack* InTrack) { return (!InValidator || InValidator(InTrack)) && InProperty->GetPropertyValue(InProperty->ContainerPtrToValuePtr<void>(&InTrack->EvalOptions)); }); };
78 Вызывает InMenuBuilder.AddMenuEntry( InProperty->GetDisplayNameText(), InProperty->GetToolTipText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, InProperty, InValidator, IsChecked] { FScopedTransaction Transaction(FText::Format(NSLOCTEXT("Sequencer", "TrackNodeSetRoundEvaluation", "Set '{0}'"), InProperty->GetDisplayNameText())); const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks(); for (UMovieSceneTrack* Track : AllTracks) { if (InValidator && !InValidator(Track)) { continue; } void* PropertyContainer = InProperty->ContainerPtrToValuePtr<void>(&Track->EvalOptions); Track->Modify(); InProperty->SetPropertyValue(PropertyContainer, !IsChecked(AllTracks)); } }), FCanExecuteAction::CreateLambda([this] { TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor(); if (!EditorViewModel) { return false; } const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl(); if (Sequencer) { return !Sequencer->IsReadOnly(); } return false; }), FIsActionChecked::CreateLambda([this, IsChecked] { const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks(); return IsChecked(AllTracks); }) ), NAME_None, EUserInterfaceActionType::Check )
```

<a id="sym-1089964"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450102

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 70 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450102(const TArray<UMovieSceneTrack*>& InTracks)
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [InProperty, InValidator]
71 Возвращает InTracks.ContainsByPredicate( [InValidator, InProperty](UMovieSceneTrack* InTrack) { return (!InValidator || InValidator(InTrack)) && InProperty->GetPropertyValue(InProperty->ContainerPtrToValuePtr<void>(&InTrack->EvalOptions)); })
```

<a id="sym-1089965"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450102::__anonbeaca4450202

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 73 · function

```
UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450102::__anonbeaca4450202(UMovieSceneTrack* InTrack)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [InValidator, InProperty]
74 Возвращает (!InValidator || InValidator(InTrack)) && InProperty->GetPropertyValue(InProperty->ContainerPtrToValuePtr<void>(&InTrack->EvalOptions))
```

<a id="sym-1089966"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450302

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 84 · function

```
UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450302
```

Лямбда AST · строки 84–97

```
83 Захват лямбды — [this, InProperty, InValidator, IsChecked]
85 Объявляет — FScopedTransaction Transaction(FText::Format(NSLOCTEXT("Sequencer", "TrackNodeSetRoundEvaluation", "Set '{0}'"), InProperty->GetDisplayNameText()));
86 Объявляет — const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks();
87 Перебор — for (UMovieSceneTrack* Track : AllTracks)
89   Если (InValidator && !InValidator(Track))
91     Переходит к следующей итерации — continue;
93   Объявляет — void* PropertyContainer = InProperty->ContainerPtrToValuePtr<void>(&Track->EvalOptions);
94   Вызывает Track->Modify()
95   Вызывает InProperty->SetPropertyValue(PropertyContainer, !IsChecked(AllTracks))
```

<a id="sym-1089967"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450402

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 99 · function

```
UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450402
```

Лямбда AST · строки 99–111

```
98 Захват лямбды — [this]
100 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
101 Если (!EditorViewModel)
103   Возвращает false
105 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
106 Если (Sequencer)
108   Возвращает !Sequencer->IsReadOnly()
110 Возвращает false
```

<a id="sym-1089968"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450502

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 113 · function

```
UE::Sequencer::FOutlinerItemModelMixin::AddEvalOptionsPropertyMenuItem::__anonbeaca4450502
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [this, IsChecked]
114 Объявляет — const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks();
115 Возвращает IsChecked(AllTracks)
```

<a id="sym-1089969"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 123 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem(FMenuBuilder & InMenuBuilder,const FBoolProperty * InProperty,TFunction<bool (UMovieSceneTrack *)> InValidator)
```

AST · строки 123–176

```
125 Объявляет — auto IsChecked = [InProperty, InValidator](const TArray<UMovieSceneTrack*>& InTracks) -> bool { return InTracks.ContainsByPredicate( [InValidator, InProperty](UMovieSceneTrack* InTrack) { return (!InValidator || InValidator(InTrack)) && InProperty->GetPropertyValue(InProperty->ContainerPtrToValuePtr<void>(&InTrack->DisplayOptions)); }); };
134 Вызывает InMenuBuilder.AddMenuEntry( InProperty->GetDisplayNameText(), InProperty->GetToolTipText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, InProperty, InValidator, IsChecked] { FScopedTransaction Transaction(FText::Format(NSLOCTEXT("Sequencer", "TrackNodeSetDisplayOption", "Set '{0}'"), InProperty->GetDisplayNameText())); const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks(); for (UMovieSceneTrack* Track : AllTracks) { if (InValidator && !InValidator(Track)) { continue; } void* PropertyContainer = InProperty->ContainerPtrToValuePtr<void>(&Track->DisplayOptions); Track->Modify(); InProperty->SetPropertyValue(PropertyContainer, !IsChecked(AllTracks)); } }), FCanExecuteAction::CreateLambda([this] { TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor(); if (!EditorViewModel) { return false; } const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl(); if (Sequencer) { return !Sequencer->IsReadOnly(); } return false; }), FIsActionChecked::CreateLambda([this, IsChecked] { const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks(); return IsChecked(AllTracks); }) ), NAME_None, EUserInterfaceActionType::Check )
```

<a id="sym-1089970"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450602

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 126 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450602(const TArray<UMovieSceneTrack*>& InTracks)
```

Лямбда AST · строки 126–132

```
125 Захват лямбды — [InProperty, InValidator]
127 Возвращает InTracks.ContainsByPredicate( [InValidator, InProperty](UMovieSceneTrack* InTrack) { return (!InValidator || InValidator(InTrack)) && InProperty->GetPropertyValue(InProperty->ContainerPtrToValuePtr<void>(&InTrack->DisplayOptions)); })
```

<a id="sym-1089971"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450602::__anonbeaca4450702

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 129 · function

```
UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450602::__anonbeaca4450702(UMovieSceneTrack* InTrack)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [InValidator, InProperty]
130 Возвращает (!InValidator || InValidator(InTrack)) && InProperty->GetPropertyValue(InProperty->ContainerPtrToValuePtr<void>(&InTrack->DisplayOptions))
```

<a id="sym-1089972"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450802

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 139 · function

```
UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450802
```

Лямбда AST · строки 139–152

```
139 Захват лямбды — [this, InProperty, InValidator, IsChecked]
140 Объявляет — FScopedTransaction Transaction(FText::Format(NSLOCTEXT("Sequencer", "TrackNodeSetDisplayOption", "Set '{0}'"), InProperty->GetDisplayNameText()));
141 Объявляет — const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks();
142 Перебор — for (UMovieSceneTrack* Track : AllTracks)
144   Если (InValidator && !InValidator(Track))
146     Переходит к следующей итерации — continue;
148   Объявляет — void* PropertyContainer = InProperty->ContainerPtrToValuePtr<void>(&Track->DisplayOptions);
149   Вызывает Track->Modify()
150   Вызывает InProperty->SetPropertyValue(PropertyContainer, !IsChecked(AllTracks))
```

<a id="sym-1089973"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450902

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 154 · function

```
UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450902
```

Лямбда AST · строки 154–166

```
153 Захват лямбды — [this]
155 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
156 Если (!EditorViewModel)
158   Возвращает false
160 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
161 Если (Sequencer)
163   Возвращает !Sequencer->IsReadOnly()
165 Возвращает false
```

<a id="sym-1089974"></a>

## UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450a02

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 168 · function

```
UE::Sequencer::FOutlinerItemModelMixin::AddDisplayOptionsPropertyMenuItem::__anonbeaca4450a02
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [this, IsChecked]
169 Объявляет — const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks();
170 Возвращает IsChecked(AllTracks)
```

<a id="sym-1089975"></a>

## UE::Sequencer::FOutlinerItemModelMixin::FOutlinerItemModelMixin

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 180 · function

```
UE::Sequencer::FOutlinerItemModelMixin::FOutlinerItemModelMixin()
```

AST · строки 180–185

```
181 Инициализирует — : OutlinerChildList(EViewModelListType::Outliner) , bInitializedExpansion(false) , bInitializedPinnedState(false)
184 Пустое тело функции.
```

<a id="sym-1089976"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetEditor

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 187 · function

```
TSharedPtr<FSequencerEditorViewModel> UE::Sequencer::FOutlinerItemModelMixin::GetEditor() const
```

AST · строки 187–191

```
189 Объявляет — TSharedPtr<FSequenceModel> SequenceModel = AsViewModel()->FindAncestorOfType<FSequenceModel>();
190 Возвращает SequenceModel ? SequenceModel->GetEditor() : nullptr
```

<a id="sym-1089977"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetIdentifier

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 193 · function

```
FName UE::Sequencer::FOutlinerItemModelMixin::GetIdentifier() const
```

AST · строки 193–196

```
195 Возвращает TreeItemIdentifier
```

<a id="sym-1089978"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SetIdentifier

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 198 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::SetIdentifier(FName InNewIdentifier)
```

AST · строки 198–211

```
200 Записывает в TreeItemIdentifier значение InNewIdentifier
202 Объявляет — const FViewModel* ViewModel = AsViewModel();
203 Если (ViewModel && ViewModel->IsConstructed())
205   Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
206   Если (EditorViewModel)
208     Вызывает EditorViewModel->HandleDataHierarchyChanged()
```

<a id="sym-1089979"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsExpanded

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 213 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::IsExpanded() const
```

AST · строки 213–254

```
215 Объявляет — const FViewModel* ViewModel = AsViewModel();
217 Если (!bInitializedExpansion)
219   Записывает в bInitializedExpansion значение true
221   Объявляет — TStringBuilder<256> StringBuilder;
222   Вызывает IOutlinerExtension::GetPathName(*ViewModel, StringBuilder)
224   Объявляет — TSharedPtr<FSequenceModel> SequenceModel = ViewModel->FindAncestorOfType<FSequenceModel>();
225   Объявляет — UMovieSceneSequence* Sequence = SequenceModel ? SequenceModel->GetSequence() : nullptr;
226   Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
228   Если (MovieScene)
230     Объявляет — FStringView StringView = StringBuilder.ToView();
231     Объявляет — FMovieSceneEditorData& EditorData = MovieScene->GetEditorData();
232     Если (const FMovieSceneExpansionState* Expansion = EditorData.ExpansionStates.FindByHash(GetTypeHash(StringView), StringView))
234       Записывает в const_cast<FOutlinerItemModelMixin*>(this)->bIsExpanded значение Expansion->bExpanded
236     Иначе
238       Записывает в const_cast<FOutlinerItemModelMixin*>(this)->bIsExpanded значение GetDefaultExpansionState()
243 Если (bIsExpanded)
246   Объявляет — FViewModelListIterator OutlinerChildren = ViewModel->GetChildren(EViewModelListType::Outliner);
247   Если (OutlinerChildren)
249     Возвращает true
253 Возвращает false
```

<a id="sym-1089980"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetDefaultExpansionState

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 256 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::GetDefaultExpansionState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–259

```
258 Возвращает false
```

<a id="sym-1089981"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SetExpansion

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 261 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::SetExpansion(bool bInIsExpanded)
```

AST · строки 261–287

```
263 Объявляет — FViewModel* ViewModel = AsViewModel();
266 Объявляет — FViewModelListIterator OutlinerChildren = ViewModel->GetChildren(EViewModelListType::Outliner);
267 Если (!OutlinerChildren)
269   Завершает вызов без значения
272 Вызывает SetExpansionWithoutSaving(bInIsExpanded)
274 Если (ViewModel->GetParent())
277   Объявляет — TSharedPtr<FSequenceModel> SequenceModel = ViewModel->FindAncestorOfType<FSequenceModel>();
278   Если (SequenceModel)
280     Объявляет — TSharedPtr<FSequencer> Sequencer = SequenceModel->GetSequencerImpl();
281     Если (Sequencer)
283       Вызывает Sequencer->GetNodeTree()->SaveExpansionState(*ViewModel, bInIsExpanded)
```

<a id="sym-1089982"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SetExpansionWithoutSaving

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 289 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::SetExpansionWithoutSaving(bool bInIsExpanded)
```

AST · строки 289–296

```
291 Вызывает FOutlinerExtensionShim::SetExpansion(bInIsExpanded)
295 Записывает в bInitializedExpansion значение true
```

<a id="sym-1089983"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsFilteredOut

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 298 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::IsFilteredOut() const
```

AST · строки 298–301

```
300 Возвращает bIsFilteredOut
```

<a id="sym-1089984"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsPinned

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 303 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::IsPinned() const
```

AST · строки 303–327

```
305 Если (bInitializedPinnedState)
307   Возвращает FPinnableExtensionShim::IsPinned()
310 Записывает в bInitializedPinnedState значение true
314 Объявляет — const bool bIsRootModel = (AsViewModel()->GetHierarchicalDepth() == 1);
315 Если (bIsRootModel)
317   Объявляет — TSharedPtr<FSequenceModel> SequenceModel = AsViewModel()->FindAncestorOfType<FSequenceModel>();
318   Объявляет — TSharedPtr<FSequencer> Sequencer = SequenceModel->GetSequencerImpl();
319   Если (Sequencer)
321     Объявляет — const bool bWasPinned = Sequencer->GetNodeTree()->GetSavedPinnedState(*AsViewModel());
322     Вызывает const_cast<FOutlinerItemModelMixin*>(this)->FPinnableExtensionShim::SetPinned(bWasPinned)
326 Возвращает FPinnableExtensionShim::IsPinned()
```

<a id="sym-1089985"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SetPinned

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 329 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::SetPinned(const bool bInIsPinned)
```

AST · строки 329–334

```
331 Вызывает FPinnableExtensionShim::SetPinned(bInIsPinned)
333 Вызывает PinStateChangedDelegate.Broadcast(AsViewModel()->CastThisShared<IPinnableExtension>(), bInIsPinned)
```

<a id="sym-1089986"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsDimmed

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 336 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::IsDimmed() const
```

AST · строки 336–364

```
338 Объявляет — const FViewModel* const ViewModel = AsViewModel();
339 Объявляет — const TSharedPtr<FSharedViewModelData> SharedData = ViewModel->GetSharedData();
340 Если (!SharedData.IsValid())
342   Возвращает false
345 Объявляет — const FDeactiveStateCacheExtension* const DeactiveState = SharedData->CastThis<FDeactiveStateCacheExtension>();
346 Объявляет — const FMuteStateCacheExtension* const MuteState = SharedData->CastThis<FMuteStateCacheExtension>();
347 Объявляет — const FSoloStateCacheExtension* const SoloState = SharedData->CastThis<FSoloStateCacheExtension>();
349 Вызывает check(DeactiveState && MuteState && SoloState)
351 Объявляет — const uint32 ModelID = ViewModel->GetModelID();
353 Объявляет — const ECachedDeactiveState DeactiveFlags = DeactiveState->GetCachedFlags(ModelID);
354 Объявляет — const ECachedMuteState MuteFlags = MuteState->GetCachedFlags(ModelID);
355 Объявляет — const ECachedSoloState SoloFlags = SoloState->GetCachedFlags(ModelID);
357 Объявляет — const bool bIsDeactive = EnumHasAnyFlags(DeactiveFlags, ECachedDeactiveState::Deactivated | ECachedDeactiveState::ImplicitlyDeactivatedByParent);
358 Объявляет — const bool bAnySoloNodes = EnumHasAnyFlags(SoloState->GetRootFlags(), ECachedSoloState::Soloed | ECachedSoloState::PartiallySoloedChildren);
359 Объявляет — const bool bIsMuted = EnumHasAnyFlags(MuteFlags, ECachedMuteState::Muted | ECachedMuteState::ImplicitlyMutedByParent);
360 Объявляет — const bool bIsSoloed = EnumHasAnyFlags(SoloFlags, ECachedSoloState::Soloed | ECachedSoloState::ImplicitlySoloedByParent);
362 Объявляет — const bool bDisableEval = bIsDeactive || bIsMuted || (bAnySoloNodes && !bIsSoloed);
363 Возвращает bDisableEval
```

<a id="sym-1089987"></a>

## UE::Sequencer::FOutlinerItemModelMixin::IsRootModelPinned

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 366 · function

```
bool UE::Sequencer::FOutlinerItemModelMixin::IsRootModelPinned() const
```

AST · строки 366–370

```
368 Объявляет — TSharedPtr<IPinnableExtension> PinnableParent = AsViewModel()->FindAncestorOfType<IPinnableExtension>(true);
369 Возвращает PinnableParent && PinnableParent->IsPinned()
```

<a id="sym-1089988"></a>

## UE::Sequencer::FOutlinerItemModelMixin::ToggleRootModelPinned

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 372 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::ToggleRootModelPinned()
```

AST · строки 372–391

```
374 Объявляет — FSequenceModel* RootModel = AsViewModel()->GetRoot()->CastThis<FSequenceModel>();
375 Объявляет — TSharedPtr<IPinnableExtension> PinnableParent = AsViewModel()->FindAncestorOfType<IPinnableExtension>(true);
376 Если (RootModel && PinnableParent)
378   Объявляет — TSharedPtr<FOutlinerViewModel> Outliner = RootModel->GetEditor()->GetOutliner();
379   Вызывает Outliner->UnpinAllNodes()
381   Объявляет — const bool bShouldPin = !PinnableParent->IsPinned();
382   Вызывает PinnableParent->SetPinned(bShouldPin)
384   Объявляет — TSharedPtr<FSequencer> Sequencer = RootModel->GetSequencerImpl();
385   Если (Sequencer)
387     Вызывает Sequencer->GetNodeTree()->SavePinnedState(*AsViewModel(), bShouldPin)
388     Вызывает Sequencer->RefreshTree()
```

<a id="sym-1089989"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SelectedModelsSoloState

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 393 · function

```
ECheckBoxState UE::Sequencer::FOutlinerItemModelMixin::SelectedModelsSoloState() const
```

AST · строки 393–426

```
395 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
396 Если (!EditorViewModel)
398   Возвращает ECheckBoxState::Unchecked
401 Объявляет — const TSharedPtr<FSequencerSelection> Selection = EditorViewModel->GetSelection();
402 Если (!Selection.IsValid())
404   Возвращает ECheckBoxState::Unchecked
407 Объявляет — FSoloStateCacheExtension* SoloStateCache = AsViewModel()->GetSharedData()->CastThis<FSoloStateCacheExtension>();
408 Вызывает check(SoloStateCache)
410 Объявляет — int32 NumSoloables = 0;
411 Объявляет — int32 NumSoloed = 0;
412 Перебор — for (FViewModelPtr Soloable : Selection->Outliner.Filter<ISoloableExtension>())
414   Операция — ++NumSoloables
415   Если (EnumHasAnyFlags(SoloStateCache->GetCachedFlags(Soloable), ECachedSoloState::Soloed))
417     Операция — ++NumSoloed
421 Если (NumSoloed == 0)
423   Возвращает ECheckBoxState::Unchecked
425 Возвращает NumSoloables == NumSoloed ? ECheckBoxState::Checked : ECheckBoxState::Undetermined
```

<a id="sym-1089990"></a>

## UE::Sequencer::FOutlinerItemModelMixin::ToggleSelectedModelsSolo

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 428 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::ToggleSelectedModelsSolo()
```

AST · строки 428–446

```
430 Объявляет — ECheckBoxState CurrentState = SelectedModelsSoloState();
431 Объявляет — const bool bNewSoloState = CurrentState != ECheckBoxState::Checked;
433 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "ToggleSolo", "Toggle Solo"));
435 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
436 Перебор — for (TViewModelPtr<ISoloableExtension> Soloable : EditorViewModel->GetSelection()->Outliner.Filter<ISoloableExtension>())
438   Вызывает Soloable->SetIsSoloed(bNewSoloState)
441 Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
442 Если (Sequencer)
444   Вызывает Sequencer->RefreshTree()
```

<a id="sym-1089991"></a>

## UE::Sequencer::FOutlinerItemModelMixin::SelectedModelsMuteState

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 448 · function

```
ECheckBoxState UE::Sequencer::FOutlinerItemModelMixin::SelectedModelsMuteState() const
```

AST · строки 448–481

```
450 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
451 Если (!EditorViewModel)
453   Возвращает ECheckBoxState::Unchecked
456 Объявляет — const TSharedPtr<FSequencerSelection> Selection = EditorViewModel->GetSelection();
457 Если (!Selection.IsValid())
459   Возвращает ECheckBoxState::Unchecked
462 Объявляет — FMuteStateCacheExtension* MuteStateCache = AsViewModel()->GetSharedData()->CastThis<FMuteStateCacheExtension>();
463 Вызывает check(MuteStateCache)
465 Объявляет — int32 NumMutables = 0;
466 Объявляет — int32 NumMuted = 0;
467 Перебор — for (FViewModelPtr Mutable : Selection->Outliner.Filter<IMutableExtension>())
469   Операция — ++NumMutables
470   Если (EnumHasAnyFlags(MuteStateCache->GetCachedFlags(Mutable), ECachedMuteState::Muted))
472     Операция — ++NumMuted
476 Если (NumMuted == 0)
478   Возвращает ECheckBoxState::Unchecked
480 Возвращает NumMutables == NumMuted ? ECheckBoxState::Checked : ECheckBoxState::Undetermined
```

<a id="sym-1089992"></a>

## UE::Sequencer::FOutlinerItemModelMixin::ToggleSelectedModelsMuted

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 483 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::ToggleSelectedModelsMuted()
```

AST · строки 483–501

```
485 Объявляет — ECheckBoxState CurrentState = SelectedModelsMuteState();
486 Объявляет — const bool bNewMuteState = CurrentState != ECheckBoxState::Checked;
488 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "ToggleMute", "Toggle Mute"));
490 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
491 Перебор — for (TViewModelPtr<IMutableExtension> Muteable : EditorViewModel->GetSelection()->Outliner.Filter<IMutableExtension>())
493   Вызывает Muteable->SetIsMuted(bNewMuteState)
496 Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
497 Если (Sequencer)
499   Вызывает Sequencer->RefreshTree()
```

<a id="sym-1089993"></a>

## UE::Sequencer::FOutlinerItemModelMixin::CreateContextMenuWidget

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 503 · function

```
TSharedPtr<SWidget> UE::Sequencer::FOutlinerItemModelMixin::CreateContextMenuWidget(const FCreateOutlinerContextMenuWidgetParams & InParams)
```

AST · строки 503–523

```
505 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
506 Если (!EditorViewModel)
508   Возвращает nullptr
511 Объявляет — TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
512 Если (!Sequencer)
514   Возвращает nullptr
517 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
518 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Sequencer->GetCommandBindings());
520 Вызывает BuildContextMenu(MenuBuilder)
522 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1089994"></a>

## UE::Sequencer::FOutlinerItemModelMixin::GetLabelColor

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 525 · function

```
FSlateColor UE::Sequencer::FOutlinerItemModelMixin::GetLabelColor() const
```

AST · строки 525–548

```
527 Если (TViewModelPtr<FSequenceModel> SequenceModel = AsViewModel()->FindAncestorOfType<FSequenceModel>())
529   Если (TSharedPtr<FSequencerEditorViewModel> SequencerModel = SequenceModel->GetEditor())
531     Если (IMovieScenePlayer* Player = SequencerModel->GetSequencer().Get())
533       Если (TViewModelPtr<FObjectBindingModel> ObjectBindingModel = AsViewModel()->FindAncestorOfType<FObjectBindingModel>())
538         Объявляет — TArrayView<TWeakObjectPtr<> > BoundObjects = Player->FindBoundObjects(ObjectBindingModel->GetObjectGuid(), SequenceModel->GetSequenceID());
539         Если (BoundObjects.Num() == 0)
541           Возвращает ObjectBindingModel->GetLabelColor()
547 Возвращает IOutlinerExtension::GetLabelColor()
```

<a id="sym-1089995"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 550 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 550–672

```
552 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
553 Если (!EditorViewModel)
555   Завершает вызов без значения
558 Объявляет — TSharedPtr<FSequencer> Sequencer = StaticCastSharedPtr<FSequencer>(EditorViewModel->GetSequencer());
559 Если (!Sequencer)
561   Завершает вызов без значения
564 Объявляет — TSharedRef<FOutlinerItemModelMixin> SharedThis(AsViewModel()->AsShared(), this);
566 Объявляет — const bool bIsReadOnly = Sequencer->IsReadOnly();
567 Объявляет — FCanExecuteAction CanExecute = FCanExecuteAction::CreateLambda([bIsReadOnly]{ return !bIsReadOnly; });
569 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditContextMenuSectionName", "Edit"))
571 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleNodeLock", "Locked"), LOCTEXT("ToggleNodeLockTooltip", "Lock or unlock this node or selected tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(Sequencer.Get(), &FSequencer::ToggleNodeLocked), CanExecute, FIsActionChecked::CreateSP(Sequencer.Get(), &FSequencer::IsNodeLocked) ), NAME_None, EUserInterfaceActionType::ToggleButton )
585 Объявляет — const bool bIsRootModel = (AsViewModel()->GetHierarchicalDepth() == 1);
586 Если (bIsRootModel)
588   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleNodePin", "Pinned"), LOCTEXT("ToggleNodePinTooltip", "Pin or unpin this node or selected tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SharedThis, &FOutlinerItemModelMixin::ToggleRootModelPinned), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedThis, &FOutlinerItemModelMixin::IsRootModelPinned) ), NAME_None, EUserInterfaceActionType::ToggleButton )
603 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleNodeSolo", "Solo"), LOCTEXT("ToggleNodeSoloTooltip", "Solo or unsolo this node or selected tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SharedThis, &FOutlinerItemModelMixin::ToggleSelectedModelsSolo), CanExecute, FGetActionCheckState::CreateSP(SharedThis, &FOutlinerItemModelMixin::SelectedModelsSoloState) ), NAME_None, EUserInterfaceActionType::ToggleButton )
616 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleNodeMute", "Mute"), LOCTEXT("ToggleNodeMuteTooltip", "Mute or unmute this node or selected tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SharedThis, &FOutlinerItemModelMixin::ToggleSelectedModelsMuted), CanExecute, FGetActionCheckState::CreateSP(SharedThis, &FOutlinerItemModelMixin::SelectedModelsMuteState) ), NAME_None, EUserInterfaceActionType::ToggleButton )
630 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
632 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
634 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
636 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
638 Объявляет — TSharedRef<FViewModel> ThisNode = AsViewModel()->AsShared();
640 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteNode", "Delete"), LOCTEXT("DeleteNodeTooltip", "Delete this or selected tracks"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.Delete"), FUIAction(FExecuteAction::CreateSP(Sequencer.Get(), &FSequencer::DeleteNode, ThisNode, false), CanExecute) )
647 Если (ThisNode->IsA<IObjectBindingExtension>())
649   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteNodeAndKeepState", "Delete and Keep State"), LOCTEXT("DeleteNodeAndKeepStateTooltip", "Delete this object's tracks and keep its current animated state"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.Delete"), FUIAction(FExecuteAction::CreateSP(Sequencer.Get(), &FSequencer::DeleteNode, ThisNode, true), CanExecute) )
657 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
659 Вызывает MenuBuilder.EndSection()
661 Вызывает MenuBuilder.BeginSection("Organize", LOCTEXT("OrganizeContextMenuSectionName", "Organize"))
662 Вызывает BuildOrganizeContextMenu(MenuBuilder)
663 Вызывает MenuBuilder.EndSection()
665 Объявляет — const TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks();
666 Если (AllTracks.Num())
668   Вызывает BuildTrackOptionsMenu(MenuBuilder, AllTracks)
669   Вызывает BuildTrackRowOptionsMenu(MenuBuilder)
670   Вызывает BuildDisplayOptionsMenu(MenuBuilder)
```

<a id="sym-1089996"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildContextMenu::__anonbeaca4450b02

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 567 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildContextMenu::__anonbeaca4450b02
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — [bIsReadOnly]
567 Возвращает !bIsReadOnly
```

<a id="sym-1089997"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildOrganizeContextMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 674 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::BuildOrganizeContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 674–756

```
676 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
677 Если (!EditorViewModel.IsValid())
679   Завершает вызов без значения
682 Объявляет — const TSharedPtr<FSequencer> Sequencer = EditorViewModel->GetSequencerImpl();
683 Если (!Sequencer.IsValid())
685   Завершает вызов без значения
688 Объявляет — FSequencer* const SequencerRaw = Sequencer.Get();
689 Объявляет — TSharedRef<FViewModel> ThisNode = AsViewModel()->AsShared();
691 Объявляет — const bool bFilterableNode = (ThisNode->IsA<ITrackExtension>() || ThisNode->IsA<ITrackRowExtension>() || ThisNode->IsA<IObjectBindingExtension>() || ThisNode->IsA<FFolderModel>());
692 Объявляет — const bool bIsReadOnly = Sequencer->IsReadOnly();
694 Объявляет — TArray<UMovieSceneTrack*> AllTracks;
695 Объявляет — TArray<TSharedPtr<FViewModel> > DraggableNodes;
696 Перебор — for (const FViewModelPtr Node : EditorViewModel->GetSelection()->Outliner)
698   Если (ITrackExtension* TrackExtension = Node->CastThis<ITrackExtension>())
700     Объявляет — UMovieSceneTrack* Track = TrackExtension->GetTrack();
701     Если (Track)
703       Вызывает AllTracks.AddUnique(Track)
707   Если (ITrackRowExtension* TrackRowExtension = Node->CastThis<ITrackRowExtension>())
709     Объявляет — UMovieSceneTrack* Track = TrackRowExtension->GetParentTrack();
710     Если (Track)
712       Вызывает AllTracks.AddUnique(Track)
716   Если (IDraggableOutlinerExtension* DraggableExtension = Node->CastThis<IDraggableOutlinerExtension>())
718     Если (DraggableExtension->CanDrag())
720       Вызывает DraggableNodes.Add(Node)
725 Если (bFilterableNode && !bIsReadOnly)
727   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddNodesToNodeGroup", "Add to Group"), LOCTEXT("AddNodesToNodeGroupTooltip", "Add selected nodes to a group"), FNewMenuDelegate::CreateSP(SequencerRaw, &FSequencer::BuildAddSelectedToNodeGroupMenu))
733 Если (DraggableNodes.Num() && !bIsReadOnly)
735   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("MoveToFolder", "Move to Folder"), LOCTEXT("MoveToFolderTooltip", "Move the selected nodes to a folder"), FNewMenuDelegate::CreateSP(SequencerRaw, &FSequencer::BuildAddSelectedToFolderMenu))
740   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveFromFolder", "Remove from Folder"), LOCTEXT("RemoveFromFolderTooltip", "Remove selected nodes from their folders"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SequencerRaw, &FSequencer::RemoveSelectedNodesFromFolders), FCanExecuteAction::CreateLambda([SequencerRaw] { return SequencerRaw->GetSelectedNodesInFolders().Num() > 0; } )))
749 Если (!bIsReadOnly)
751   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SortBy", "Sort by"), LOCTEXT("SortByTooltip", "Sort the selected tracks by start time of the first layer bar"), FNewMenuDelegate::CreateSP(SequencerRaw, &FSequencer::BuildSortMenu))
```

<a id="sym-1089998"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildOrganizeContextMenu::__anonbeaca4450c02

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 746 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildOrganizeContextMenu::__anonbeaca4450c02
```

Лямбда AST · строки 746–746

```
746 Захват лямбды — [SequencerRaw]
746 Возвращает SequencerRaw->GetSelectedNodesInFolders().Num() > 0
```

<a id="sym-1089999"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildDisplayOptionsMenu

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 758 · function

```
void UE::Sequencer::FOutlinerItemModelMixin::BuildDisplayOptionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 758–799

```
760 Объявляет — const TSharedPtr<FSequencerEditorViewModel> EditorViewModel = GetEditor();
761 Если (!EditorViewModel.IsValid())
763   Завершает вызов без значения
766 Объявляет — const TSharedPtr<ISequencer> Sequencer = EditorViewModel->GetSequencer();
767 Если (!Sequencer.IsValid())
769   Завершает вызов без значения
772 Объявляет — const TSharedRef<FOutlinerItemModelMixin> SharedThis(AsViewModel()->AsShared(), this);
774 Объявляет — const bool bIsReadOnly = Sequencer->IsReadOnly();
775 Объявляет — const FCanExecuteAction CanExecute = FCanExecuteAction::CreateLambda([bIsReadOnly]{ return !bIsReadOnly; });
777 Объявляет — TArray<UMovieSceneTrack*> AllTracks = GetSelectedTracks();
778 Если (AllTracks.IsEmpty())
780   Завершает вызов без значения
783 Вызывает MenuBuilder.BeginSection(TEXT("TrackDisplayOptions"), LOCTEXT("TrackNodeDisplayOptions", "Display Options"))
785 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SetColorTint", "Set Color Tint"), LOCTEXT("SetColorTintTooltip", "Set color tint from the preferences for the selected sections or the track's sections"), FNewMenuDelegate::CreateSP(SharedThis, &FOutlinerItemModelMixin::BuildSectionColorTintsMenu))
790 Объявляет — UStruct* const DisplayOptionsStruct = FMovieSceneTrackDisplayOptions::StaticStruct();
792 Объявляет — const FBoolProperty* const ShowVerticalFramesProperty = CastField<FBoolProperty>(DisplayOptionsStruct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FMovieSceneTrackDisplayOptions, bShowVerticalFrames)));
793 Если (ShowVerticalFramesProperty)
795   Вызывает AddDisplayOptionsPropertyMenuItem(MenuBuilder, ShowVerticalFramesProperty)
798 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1090000"></a>

## UE::Sequencer::FOutlinerItemModelMixin::BuildDisplayOptionsMenu::__anonbeaca4450d02

Source/Editor/Sequencer/Private/MVVM/ViewModels/OutlinerItemModel.cpp, строка 775 · function

```
UE::Sequencer::FOutlinerItemModelMixin::BuildDisplayOptionsMenu::__anonbeaca4450d02
```

Лямбда AST · строки 775–775

```
775 Захват лямбды — [bIsReadOnly]
775 Возвращает !bIsReadOnly
```


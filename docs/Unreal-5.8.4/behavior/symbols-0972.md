# Записи 971001–972000

[По модулям](README.md) · [Предыдущий том](symbols-0971.md) · [Следующий том](symbols-0973.md)

<a id="sym-971001"></a>

## SBasicFilterBar::SFilter::FilterMiddleButtonClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 595 · function

```
FReply SBasicFilterBar::SFilter::FilterMiddleButtonClicked()
```

AST · строки 595–599

```
597 Вызывает RemoveFilter()
598 Возвращает FReply::Handled()
```

<a id="sym-971002"></a>

## SBasicFilterBar::SFilter::GetRightClickMenuContent

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 602 · function

```
TSharedRef<SWidget> SBasicFilterBar::SFilter::GetRightClickMenuContent()
```

AST · строки 602–666

```
604 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
606 Объявляет — constexpr bool bCloseSelfOnly = true;
607 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, {}, bCloseSelfOnly);
609 Вызывает MenuBuilder.BeginSection("FilterOptions", LOCTEXT("FilterContextHeading", "Filter Options"))
611 Вызывает MenuBuilder.AddMenuEntry( FText::Format( LOCTEXT("RemoveFilter", "Remove: {0}"), GetFilterDisplayName() ), LOCTEXT("RemoveFilterTooltip", "Remove this filter from the list. It can be added again in the filters menu."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFilter::RemoveFilter) ) )
618 Вызывает MenuBuilder.AddMenuEntry( FText::Format( LOCTEXT("EnableOnlyThisFilter", "Enable Only This: {0}"), GetFilterDisplayName() ), LOCTEXT("EnableOnlyThisFilterTooltip", "Enable only this filter from the list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFilter::EnableOnly) ) )
626 Вызывает MenuBuilder.EndSection()
628 Вызывает MenuBuilder.BeginSection("FilterBulkOptions", LOCTEXT("BulkFilterContextHeading", "Bulk Filter Options"))
630 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableAllFilters", "Enable All Filters"), LOCTEXT("EnableAllFiltersTooltip", "Enables all filters."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SFilter::EnableAllFilters)) )
637 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisableAllFilters", "Disable All Filters"), LOCTEXT("DisableAllFiltersTooltip", "Disables all active filters."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFilter::DisableAllFilters) ) )
644 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveAllFilters", "Remove All Filters"), LOCTEXT("RemoveAllFiltersTooltip", "Removes all filters from the list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFilter::RemoveAllFilters) ) )
651 Вызывает MenuBuilder.AddMenuEntry( FText::Format( LOCTEXT("RemoveAllButThisFilter", "Remove All But This: {0}"), GetFilterDisplayName() ), LOCTEXT("RemoveAllButThisFilterTooltip", "Remove all other filters except this one from the list."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SFilter::RemoveAllButThis) ) )
658 Вызывает MenuBuilder.EndSection()
660 Если (FrontendFilter.IsValid())
662   Вызывает FrontendFilter->ModifyContextMenu(MenuBuilder)
665 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-971003"></a>

## SBasicFilterBar::SFilter::RemoveFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 669 · function

```
void SBasicFilterBar::SFilter::RemoveFilter()
```

AST · строки 669–673

```
671 Объявляет — TSharedRef<SFilter> Self = SharedThis(this);
672 Вызывает OnRequestRemove.ExecuteIfBound( Self )
```

<a id="sym-971004"></a>

## SBasicFilterBar::SFilter::RemoveAllButThis

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 676 · function

```
void SBasicFilterBar::SFilter::RemoveAllButThis()
```

AST · строки 676–680

```
678 Объявляет — TSharedRef<SFilter> Self = SharedThis(this);
679 Вызывает OnRequestRemoveAllButThis.ExecuteIfBound(Self)
```

<a id="sym-971005"></a>

## SBasicFilterBar::SFilter::EnableOnly

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 683 · function

```
void SBasicFilterBar::SFilter::EnableOnly()
```

AST · строки 683–687

```
685 Объявляет — TSharedRef<SFilter> Self = SharedThis(this);
686 Вызывает OnRequestEnableOnly.ExecuteIfBound( Self )
```

<a id="sym-971006"></a>

## SBasicFilterBar::SFilter::EnableAllFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 690 · function

```
void SBasicFilterBar::SFilter::EnableAllFilters()
```

Передаёт управление OnRequestEnableAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 690–693

```
692 Вызывает OnRequestEnableAll.ExecuteIfBound()
```

<a id="sym-971007"></a>

## SBasicFilterBar::SFilter::DisableAllFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 696 · function

```
void SBasicFilterBar::SFilter::DisableAllFilters()
```

Передаёт управление OnRequestDisableAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает OnRequestDisableAll.ExecuteIfBound()
```

<a id="sym-971008"></a>

## SBasicFilterBar::SFilter::RemoveAllFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 702 · function

```
void SBasicFilterBar::SFilter::RemoveAllFilters()
```

Передаёт управление OnRequestRemoveAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 702–705

```
704 Вызывает OnRequestRemoveAll.ExecuteIfBound()
```

<a id="sym-971009"></a>

## SBasicFilterBar::SFilter::IsChecked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 708 · function

```
ECheckBoxState SBasicFilterBar::SFilter::IsChecked() const
```

Выбирает возвращаемое выражение по условию bEnabled. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 708–711

```
710 Возвращает bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-971010"></a>

## SBasicFilterBar::SFilter::GetFilterImageColorAndOpacity

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 714 · function

```
FSlateColor SBasicFilterBar::SFilter::GetFilterImageColorAndOpacity() const
```

AST · строки 714–717

```
716 Возвращает bEnabled ? FilterColor : FAppStyle::Get().GetSlateColor("Colors.Recessed")
```

<a id="sym-971011"></a>

## SBasicFilterBar::SFilter::GetFilterOverlayVisibility

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 719 · function

```
EVisibility SBasicFilterBar::SFilter::GetFilterOverlayVisibility() const
```

Выбирает возвращаемое выражение по условию bEnabled. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::HitTestInvisible.

AST · строки 719–722

```
721 Возвращает bEnabled ? EVisibility::Collapsed : EVisibility::HitTestInvisible
```

<a id="sym-971012"></a>

## SBasicFilterBar::SFilter::GetFilterNamePadding

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 725 · function

```
FMargin SBasicFilterBar::SFilter::GetFilterNamePadding() const
```

AST · строки 725–728

```
727 Возвращает ToggleButtonPtr->IsPressed() ? FMargin(4,2,4,0) : FMargin(4,1,4,1)
```

<a id="sym-971013"></a>

## SBasicFilterBar::HasAnyFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 771 · function

```
bool SBasicFilterBar::HasAnyFilters() const
```

AST · строки 771–774

```
773 Возвращает Filters.Num() > 0
```

<a id="sym-971014"></a>

## SBasicFilterBar::GetFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 777 · function

```
TSharedPtr<FFilterBase<FilterType>> SBasicFilterBar::GetFilter(const FString & InName) const
```

AST · строки 777–787

```
779 Перебор — for (const TSharedRef<FFilterBase<FilterType>>& Filter : AllFrontendFilters)
781   Если (Filter->GetName() == InName)
783     Возвращает Filter
786 Возвращает TSharedPtr<FFilterBase<FilterType>>()
```

<a id="sym-971015"></a>

## SBasicFilterBar::GetAllActiveFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 792 · function

```
TSharedPtr<TFilterCollection<FilterType>> SBasicFilterBar::GetAllActiveFilters()
```

AST · строки 792–795

```
794 Возвращает ActiveFilters
```

<a id="sym-971016"></a>

## SBasicFilterBar::EnableAllFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 798 · function

```
void SBasicFilterBar::EnableAllFilters()
```

AST · строки 798–810

```
800 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
802   Вызывает Filter->SetEnabled(true, false)
803   Если (const TSharedPtr<FFilterBase<FilterType>>& FrontendFilter = Filter->GetFrontendFilter())
805     Вызывает SetFrontendFilterActive(FrontendFilter.ToSharedRef(), true)
809 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-971017"></a>

## SBasicFilterBar::DisableAllFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 813 · function

```
void SBasicFilterBar::DisableAllFilters()
```

AST · строки 813–825

```
815 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
817   Вызывает Filter->SetEnabled(false, false)
818   Если (const TSharedPtr<FFilterBase<FilterType>>& FrontendFilter = Filter->GetFrontendFilter())
820     Вызывает SetFrontendFilterActive(FrontendFilter.ToSharedRef(), false)
824 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-971018"></a>

## SBasicFilterBar::RemoveAllFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 828 · function

```
void SBasicFilterBar::RemoveAllFilters()
```

AST · строки 828–848

```
830 Если (HasAnyFilters())
833   Перебор — for (const TSharedRef<SFilter>& FilterToRemove : Filters)
835     Если (const TSharedPtr<FFilterBase<FilterType>>& FrontendFilter = FilterToRemove->GetFrontendFilter())
837       Вызывает SetFrontendFilterActive(FrontendFilter.ToSharedRef(), false)
840     Вызывает RemoveWidgetFromLayout(FilterToRemove)
843   Вызывает Filters.Empty()
846   Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-971019"></a>

## SBasicFilterBar::SetFilterCheckState

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 851 · function

```
void SBasicFilterBar::SetFilterCheckState(const TSharedPtr<FFilterBase<FilterType>> & InFilter,ECheckBoxState InCheckState)
```

AST · строки 851–871

```
853 Если (!InFilter || InCheckState == ECheckBoxState::Undetermined)
855   Завершает вызов без значения
859 Объявляет — TSharedRef<FFilterBase<FilterType>> Filter = InFilter.ToSharedRef();
860 Объявляет — bool FrontendFilterChecked = IsFrontendFilterInUse(Filter);
862 Если (InCheckState == ECheckBoxState::Checked && !FrontendFilterChecked)
864   Вызывает AddFilterToBar(Filter)->SetEnabled(true)
866 Иначе
866   Если (InCheckState == ECheckBoxState::Unchecked && FrontendFilterChecked)
868     Вызывает RemoveFilter(Filter)
```

<a id="sym-971020"></a>

## SBasicFilterBar::GetFilterCheckState

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 874 · function

```
ECheckBoxState SBasicFilterBar::GetFilterCheckState(const TSharedPtr<FFilterBase<FilterType>> & InFilter) const
```

AST · строки 874–877

```
876 Возвращает InFilter && IsFrontendFilterInUse(InFilter.ToSharedRef()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-971021"></a>

## SBasicFilterBar::IsFilterActive

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 880 · function

```
bool SBasicFilterBar::IsFilterActive(const TSharedPtr<FFilterBase<FilterType>> & InFilter) const
```

AST · строки 880–893

```
882 Если (InFilter.IsValid())
884   Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
886     Если (InFilter == Filter->GetFrontendFilter())
888       Возвращает Filter->IsEnabled()
892 Возвращает false
```

<a id="sym-971022"></a>

## SBasicFilterBar::GetSortFiltersAlphabetically

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 896 · function

```
bool SBasicFilterBar::GetSortFiltersAlphabetically() const
```

AST · строки 896–899

```
898 Возвращает bSortFiltersAlphabetically
```

<a id="sym-971023"></a>

## SBasicFilterBar::SetSortFiltersAlphabetically

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 902 · function

```
void SBasicFilterBar::SetSortFiltersAlphabetically(bool bInSort)
```

AST · строки 902–909

```
904 Если (bSortFiltersAlphabetically != bInSort)
906   Записывает в bSortFiltersAlphabetically значение bInSort
907   Вызывает RequestFiltersUpdate()
```

<a id="sym-971024"></a>

## SBasicFilterBar::GetFilterBadgeIcon

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 914 · function

```
const FSlateBrush * SBasicFilterBar::GetFilterBadgeIcon() const
```

AST · строки 914–925

```
916 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
918   Если (Filter->IsEnabled())
920     Возвращает FAppStyle::Get().GetBrush("Icons.BadgeModified")
924 Возвращает nullptr
```

<a id="sym-971025"></a>

## SBasicFilterBar::RemoveAllButThis

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 928 · function

```
void SBasicFilterBar::RemoveAllButThis(const TSharedRef<SFilter> & FilterToKeep)
```

AST · строки 928–950

```
930 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
932   Вызывает RemoveWidgetFromLayout(Filter)
934   Если (Filter == FilterToKeep)
936     Переходит к следующей итерации — continue;
939   Если (const TSharedPtr<FFilterBase<FilterType>>& FrontendFilter = Filter->GetFrontendFilter())
941     Вызывает SetFrontendFilterActive(FrontendFilter.ToSharedRef(), false)
945 Вызывает Filters.Empty()
947 Вызывает AddFilterToBar(FilterToKeep)
949 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-971026"></a>

## SBasicFilterBar::AddWidgetToLayout

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 953 · function

```
void SBasicFilterBar::AddWidgetToLayout(const TSharedRef<SWidget> WidgetToAdd)
```

AST · строки 953–984

```
955 Объявляет — FMargin HorizontalFilterPadding;
957 Выбор ветви — switch(FilterPillStyle)
959   Ветка EFilterPillStyle::Basic
960     Записывает в HorizontalFilterPadding значение FMargin(2)
961     Выходит из ближайшего цикла или switch — break;
962   Ветка EFilterPillStyle::Default
963   Ветка default
964     Записывает в HorizontalFilterPadding значение FMargin(3)
968 Если (FilterBarLayout == EFilterBarLayout::Horizontal)
970   Операция — HorizontalFilterBox->AddSlot() .Padding(HorizontalFilterPadding) [ WidgetToAdd ]
976 Иначе
978   Операция — VerticalFilterBox->AddSlot() .Padding(4, 2) [ WidgetToAdd ]
```

<a id="sym-971027"></a>

## SBasicFilterBar::RemoveWidgetFromLayout

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 987 · function

```
void SBasicFilterBar::RemoveWidgetFromLayout(const TSharedRef<SWidget> WidgetToRemove)
```

AST · строки 987–997

```
989 Если (FilterBarLayout == EFilterBarLayout::Horizontal)
991   Вызывает HorizontalFilterBox->RemoveSlot(WidgetToRemove)
993 Иначе
995   Вызывает VerticalFilterBox->RemoveSlot(WidgetToRemove)
```

<a id="sym-971028"></a>

## SBasicFilterBar::SetFrontendFilterActive

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1000 · function

```
void SBasicFilterBar::SetFrontendFilterActive(const TSharedRef<FFilterBase<FilterType>> & Filter,bool bActive)
```

Передаёт управление Filter->SetActiveInCollection с аргументами Filter, bActive, *ActiveFilters. Сам вызов записан как отдельная инструкция.

AST · строки 1000–1003

```
1002 Вызывает Filter->SetActiveInCollection(Filter, bActive, *ActiveFilters)
```

<a id="sym-971029"></a>

## SBasicFilterBar::AddFilterToBar

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1006 · function

```
TSharedRef<SFilter> SBasicFilterBar::AddFilterToBar(const TSharedRef<FFilterBase<FilterType>> & Filter)
```

AST · строки 1006–1023

```
1008 Объявляет — TSharedRef<SFilter> NewFilter = SNew(SFilter) .FrontendFilter(Filter) .FilterPillStyle(FilterPillStyle) .OnFilterChanged( this, &SBasicFilterBar<FilterType>::FrontendFilterChanged, Filter ) .OnRequestRemove(this, &SBasicFilterBar<FilterType>::RemoveFilterAndUpdate) .OnRequestEnableOnly(this, &SBasicFilterBar<FilterType>::EnableOnlyThisFilter) .OnRequestEnableAll(this, &SBasicFilterBar<FilterType>::EnableAllFilters) .OnRequestDisableAll(this, &SBasicFilterBar<FilterType>::DisableAllFilters) .OnRequestRemoveAll(this, &SBasicFilterBar<FilterType>::RemoveAllFilters) .OnRequestRemoveAllButThis(this, &SBasicFilterBar<FilterType>::RemoveAllButThis);
1020 Вызывает AddFilterToBar( NewFilter )
1022 Возвращает NewFilter
```

<a id="sym-971030"></a>

## SBasicFilterBar::AddFilterToBar

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1026 · function

```
void SBasicFilterBar::AddFilterToBar(const TSharedRef<SFilter> & FilterToAdd)
```

AST · строки 1026–1040

```
1028 Вызывает Filters.Add(FilterToAdd)
1030 Если (bSortFiltersAlphabetically)
1033   Вызывает RequestFiltersUpdate()
1035 Иначе
1038   Вызывает AddWidgetToLayout(FilterToAdd)
```

<a id="sym-971031"></a>

## SBasicFilterBar::Tick

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1043 · function

```
void SBasicFilterBar::Tick(const FGeometry & InGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1043–1080

```
1045 Если (bRequestFiltersUpdate)
1047   Записывает в bRequestFiltersUpdate значение false
1049   Вызывает HorizontalFilterBox->ClearChildren()
1050   Вызывает VerticalFilterBox->ClearChildren()
1052   Объявляет — auto AddFiltersToLayout = [this](const TArray<TSharedRef<SFilter>>& InFilters) { for (const TSharedRef<SFilter>& Filter : InFilters) { AddWidgetToLayout(Filter); } };
1060   Если (bSortFiltersAlphabetically)
1062     Объявляет — TArray<TSharedRef<SFilter>> FiltersSorted = Filters;
1064     Вызывает FiltersSorted.Sort( [](const TSharedRef<SFilter>& A, const TSharedRef<SFilter>& B) { return A->GetFilterDisplayName().CompareTo(B->GetFilterDisplayName()) < 0; } )
1071     Вызывает AddFiltersToLayout(FiltersSorted)
1073   Иначе
1075     Вызывает AddFiltersToLayout(Filters)
1079 Вызывает SCompoundWidget::Tick(InGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-971032"></a>

## SBasicFilterBar::Tick::__anona91df81a0302

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1053 · function

```
SBasicFilterBar::Tick::__anona91df81a0302(const TArray<TSharedRef<SFilter>>& InFilters)
```

Лямбда AST · строки 1053–1058

```
1052 Захват лямбды — [this]
1054 Перебор — for (const TSharedRef<SFilter>& Filter : InFilters)
1056   Вызывает AddWidgetToLayout(Filter)
```

<a id="sym-971033"></a>

## SBasicFilterBar::Tick::__anona91df81a0402

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1066 · function

```
SBasicFilterBar::Tick::__anona91df81a0402(const TSharedRef<SFilter>& A, const TSharedRef<SFilter>& B)
```

Лямбда AST · строки 1066–1068

```
1065 Захват лямбды — []
1067 Возвращает A->GetFilterDisplayName().CompareTo(B->GetFilterDisplayName()) < 0
```

<a id="sym-971034"></a>

## SBasicFilterBar::EnableOnlyThisFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1083 · function

```
void SBasicFilterBar::EnableOnlyThisFilter(const TSharedRef<SFilter> & FilterToEnable)
```

AST · строки 1083–1096

```
1085 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
1087   Объявляет — bool bEnable = Filter == FilterToEnable;
1088   Вызывает Filter->SetEnabled(bEnable, /*ExecuteOnFilterChange*/false)
1089   Если (const TSharedPtr<FFilterBase<FilterType>>& FrontendFilter = Filter->GetFrontendFilter())
1091     Вызывает SetFrontendFilterActive(FrontendFilter.ToSharedRef(), bEnable)
1095 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-971035"></a>

## SBasicFilterBar::RemoveFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1099 · function

```
void SBasicFilterBar::RemoveFilter(const TSharedRef<FFilterBase<FilterType>> & InFilterToRemove,bool ExecuteOnFilterChanged=true)
```

AST · строки 1099–1122

```
1101 Объявляет — TSharedPtr<SFilter> FilterToRemove;
1102 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
1104   Если (Filter->GetFrontendFilter() == InFilterToRemove)
1106     Записывает в FilterToRemove значение Filter
1107     Выходит из ближайшего цикла или switch — break;
1111 Если (FilterToRemove.IsValid())
1113   Если (ExecuteOnFilterChanged)
1115     Вызывает RemoveFilterAndUpdate(FilterToRemove.ToSharedRef())
1117   Иначе
1119     Вызывает RemoveFilter(FilterToRemove.ToSharedRef())
```

<a id="sym-971036"></a>

## SBasicFilterBar::RemoveFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1125 · function

```
void SBasicFilterBar::RemoveFilter(const TSharedRef<SFilter> & FilterToRemove)
```

AST · строки 1125–1136

```
1127 Вызывает Filters.Remove(FilterToRemove)
1129 Если (const TSharedPtr<FFilterBase<FilterType>>& FrontendFilter = FilterToRemove->GetFrontendFilter())
1132   Вызывает SetFrontendFilterActive(FrontendFilter.ToSharedRef(), false)
1135 Вызывает RemoveWidgetFromLayout(FilterToRemove)
```

<a id="sym-971037"></a>

## SBasicFilterBar::RemoveFilterAndUpdate

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1139 · function

```
void SBasicFilterBar::RemoveFilterAndUpdate(const TSharedRef<SFilter> & FilterToRemove)
```

AST · строки 1139–1145

```
1141 Вызывает RemoveFilter(FilterToRemove)
1144 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-971038"></a>

## SBasicFilterBar::FrontendFilterChanged

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1148 · function

```
void SBasicFilterBar::FrontendFilterChanged(TSharedRef<FFilterBase<FilterType>> FrontendFilter)
```

AST · строки 1148–1165

```
1150 Объявляет — TSharedPtr<SFilter> FilterToUpdate;
1151 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
1153   Если (Filter->GetFrontendFilter() == FrontendFilter)
1155     Записывает в FilterToUpdate значение Filter
1156     Выходит из ближайшего цикла или switch — break;
1160 Если (FilterToUpdate.IsValid())
1162   Вызывает SetFrontendFilterActive(FrontendFilter, FilterToUpdate->IsEnabled())
1163   Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-971039"></a>

## SBasicFilterBar::CreateOtherFiltersMenuCategory

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1168 · function

```
void SBasicFilterBar::CreateOtherFiltersMenuCategory(FToolMenuSection & Section,TSharedPtr<FFilterCategory> MenuCategory) const
```

AST · строки 1168–1187

```
1170 Перебор — for (const TSharedRef<FFilterBase<FilterType>>& FrontendFilter : AllFrontendFilters)
1172   Если (FrontendFilter->GetCategory() == MenuCategory)
1174     Вызывает Section.AddMenuEntry( NAME_None, FrontendFilter->GetDisplayName(), FrontendFilter->GetToolTipText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), FrontendFilter->GetIconName()), FUIAction( FExecuteAction::CreateSP(const_cast< SBasicFilterBar<FilterType>* >(this), &SBasicFilterBar<FilterType>::FrontendFilterClicked, FrontendFilter), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SBasicFilterBar<FilterType>::IsFrontendFilterInUse, FrontendFilter)), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-971040"></a>

## SBasicFilterBar::CreateOtherFiltersMenuCategory

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1190 · function

```
void SBasicFilterBar::CreateOtherFiltersMenuCategory(UToolMenu * InMenu,TSharedPtr<FFilterCategory> MenuCategory) const
```

AST · строки 1190–1193

```
1192 Вызывает CreateOtherFiltersMenuCategory(InMenu->AddSection("Section"), MenuCategory)
```

<a id="sym-971041"></a>

## SBasicFilterBar::FrontendFilterClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1196 · function

```
void SBasicFilterBar::FrontendFilterClicked(TSharedRef<FFilterBase<FilterType>> FrontendFilter)
```

AST · строки 1196–1207

```
1198 Если (IsFrontendFilterInUse(FrontendFilter))
1200   Вызывает RemoveFilter(FrontendFilter)
1202 Иначе
1204   Объявляет — TSharedRef<SFilter> NewFilter = AddFilterToBar(FrontendFilter);
1205   Вызывает NewFilter->SetEnabled(true)
```

<a id="sym-971042"></a>

## SBasicFilterBar::IsFrontendFilterInUse

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1210 · function

```
bool SBasicFilterBar::IsFrontendFilterInUse(TSharedRef<FFilterBase<FilterType>> FrontendFilter) const
```

AST · строки 1210–1221

```
1212 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
1214   Если (Filter->GetFrontendFilter() == FrontendFilter)
1216     Возвращает true
1220 Возвращает false
```

<a id="sym-971043"></a>

## SBasicFilterBar::FrontendFilterCategoryClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1224 · function

```
void SBasicFilterBar::FrontendFilterCategoryClicked(TSharedPtr<FFilterCategory> MenuCategory)
```

AST · строки 1224–1252

```
1226 Объявляет — bool bFullCategoryInUse = IsFrontendFilterCategoryInUse(MenuCategory);
1227 Объявляет — bool ExecuteOnFilterChanged = false;
1229 Перебор — for (const TSharedRef<FFilterBase<FilterType>>& FrontendFilter : AllFrontendFilters)
1231   Если (FrontendFilter->GetCategory() == MenuCategory)
1233     Если (bFullCategoryInUse)
1235       Вызывает RemoveFilter(FrontendFilter, false)
1236       Записывает в ExecuteOnFilterChanged значение true
1238     Иначе
1238       Если (!IsFrontendFilterInUse(FrontendFilter))
1240         Объявляет — TSharedRef<SFilter> NewFilter = AddFilterToBar(FrontendFilter);
1241         Вызывает NewFilter->SetEnabled(true, false)
1242         Вызывает SetFrontendFilterActive(FrontendFilter, NewFilter->IsEnabled())
1243         Записывает в ExecuteOnFilterChanged значение true
1248 Если (ExecuteOnFilterChanged)
1250   Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-971044"></a>

## SBasicFilterBar::IsFrontendFilterCategoryInUse

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1255 · function

```
bool SBasicFilterBar::IsFrontendFilterCategoryInUse(TSharedPtr<FFilterCategory> MenuCategory) const
```

AST · строки 1255–1266

```
1257 Перебор — for (const TSharedRef<FFilterBase<FilterType>>& FrontendFilter : AllFrontendFilters)
1259   Если (FrontendFilter->GetCategory() == MenuCategory && !IsFrontendFilterInUse(FrontendFilter))
1261     Возвращает false
1265 Возвращает true
```

<a id="sym-971045"></a>

## SBasicFilterBar::IsFrontendFilterCategoryChecked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1269 · function

```
ECheckBoxState SBasicFilterBar::IsFrontendFilterCategoryChecked(TSharedPtr<FFilterCategory> MenuCategory) const
```

AST · строки 1269–1302

```
1271 Объявляет — bool bIsAnyActionInUse = false;
1272 Объявляет — bool bIsAnyActionNotInUse = false;
1274 Перебор — for (const TSharedRef<FFilterBase<FilterType>>& FrontendFilter : AllFrontendFilters)
1276   Если (FrontendFilter->GetCategory() == MenuCategory)
1278     Если (IsFrontendFilterInUse(FrontendFilter))
1280       Записывает в bIsAnyActionInUse значение true
1282     Иначе
1284       Записывает в bIsAnyActionNotInUse значение true
1287     Если (bIsAnyActionInUse && bIsAnyActionNotInUse)
1289       Возвращает ECheckBoxState::Undetermined
1294 Если (bIsAnyActionInUse)
1296   Возвращает ECheckBoxState::Checked
1298 Иначе
1300   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-971046"></a>

## SBasicFilterBar::OnResetFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1305 · function

```
void SBasicFilterBar::OnResetFilters()
```

Передаёт управление RemoveAllFilters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1305–1308

```
1307 Вызывает RemoveAllFilters()
```

<a id="sym-971047"></a>

## SBasicFilterBar::OnSetFilterActive

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1311 · function

```
void SBasicFilterBar::OnSetFilterActive(bool bActive,TWeakPtr<FFilterBase<FilterType>> InWeakFilter)
```

AST · строки 1311–1333

```
1313 Объявляет — TSharedPtr<FFilterBase<FilterType>> Filter = InWeakFilter.Pin();
1314 Если (Filter.IsValid())
1316   Если (!IsFrontendFilterInUse(Filter.ToSharedRef()))
1318     Объявляет — TSharedRef<SFilter> NewFilter = AddFilterToBar(Filter.ToSharedRef());
1319     Вызывает NewFilter->SetEnabled(bActive)
1321   Иначе
1323     Перебор — for (const TSharedRef<SFilter>& PinnedFilter : Filters)
1325       Если (PinnedFilter->GetFrontendFilter() == Filter)
1327         Вызывает PinnedFilter->SetEnabled(bActive)
1328         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-971048"></a>

## SBasicFilterBar::OnIsFilterActive

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1336 · function

```
bool SBasicFilterBar::OnIsFilterActive(TWeakPtr<FFilterBase<FilterType>> InWeakFilter)
```

AST · строки 1336–1352

```
1338 Объявляет — TSharedPtr<FFilterBase<FilterType>> Filter = InWeakFilter.Pin();
1339 Если (Filter.IsValid())
1341   Если (!IsFrontendFilterInUse(Filter.ToSharedRef()))
1343     Возвращает false
1345   Иначе
1347     Возвращает IsFilterActive(Filter)
1351 Возвращает false
```

<a id="sym-971049"></a>

## SBasicFilterBar::CustomTextFilterClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1355 · function

```
void SBasicFilterBar::CustomTextFilterClicked(ECheckBoxState CheckBoxState,TSharedRef<ICustomTextFilter<FilterType>> Filter)
```

AST · строки 1355–1367

```
1357 Объявляет — TSharedRef<FFilterBase<FilterType>> FrontendFilter = Filter->GetFilter().ToSharedRef();
1358 Если (CheckBoxState == ECheckBoxState::Unchecked)
1360   Вызывает RemoveFilter(FrontendFilter)
1362 Иначе
1364   Объявляет — TSharedRef<SFilter> NewFilter = AddFilterToBar(FrontendFilter);
1365   Вызывает NewFilter->SetEnabled(true)
```

<a id="sym-971050"></a>

## SBasicFilterBar::OnCreateCustomTextFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1370 · function

```
void SBasicFilterBar::OnCreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool bApplyFilter)
```

AST · строки 1370–1396

```
1373 Объявляет — TSharedRef<ICustomTextFilter<FilterType>> NewTextFilter = CreateTextFilter.Execute().ToSharedRef();
1376 Вызывает NewTextFilter->SetFromCustomTextFilterData(InFilterData)
1378 Объявляет — TSharedPtr<FFilterBase<FilterType>> NewFilter = NewTextFilter->GetFilter();
1380 Если (!NewFilter)
1383   Вызывает OnCancelCustomTextFilterDialog()
1384   Завершает вызов без значения
1387 Вызывает CustomTextFilters.Add(NewTextFilter)
1389 Объявляет — TSharedRef<SFilter> AddedFilter = AddFilterToBar(NewFilter.ToSharedRef());
1391 Вызывает AddedFilter->SetEnabled(bApplyFilter)
1392 Вызывает SetFrontendFilterActive(NewFilter.ToSharedRef(), bApplyFilter)
1395 Вызывает OnCancelCustomTextFilterDialog()
```

<a id="sym-971051"></a>

## SBasicFilterBar::OnModifyCustomTextFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1399 · function

```
void SBasicFilterBar::OnModifyCustomTextFilter(const FCustomTextFilterData & InFilterData,TSharedPtr<ICustomTextFilter<FilterType>> InFilter)
```

AST · строки 1399–1426

```
1402 Если (InFilter)
1404   Вызывает InFilter->SetFromCustomTextFilterData(InFilterData)
1407 Объявляет — TSharedPtr<FFilterBase<FilterType>> NewFilter = InFilter->GetFilter();
1410 Перебор — for (const TSharedRef<SFilter>& Filter : Filters)
1412   Если (Filter->GetFrontendFilter() == NewFilter)
1414     Объявляет — bool bWasEnabled = Filter->IsEnabled();
1416     Вызывает RemoveFilter(NewFilter.ToSharedRef())
1418     Объявляет — TSharedRef<SFilter> AddedFilter = AddFilterToBar(NewFilter.ToSharedRef());
1420     Вызывает AddedFilter->SetEnabled(bWasEnabled)
1421     Вызывает SetFrontendFilterActive(NewFilter.ToSharedRef(), bWasEnabled)
1425 Вызывает OnCancelCustomTextFilterDialog()
```

<a id="sym-971052"></a>

## SBasicFilterBar::OnDeleteCustomTextFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1429 · function

```
void SBasicFilterBar::OnDeleteCustomTextFilter(const TSharedPtr<ICustomTextFilter<FilterType>> InFilter)
```

AST · строки 1429–1444

```
1431 Если (InFilter)
1433   Вызывает CustomTextFilters.RemoveSingle(InFilter.ToSharedRef())
1435   Объявляет — TSharedPtr<FFilterBase<FilterType>> NewFilter = InFilter->GetFilter();
1437   Вызывает RemoveFilter(NewFilter.ToSharedRef())
1440   Вызывает OnFilterChanged.ExecuteIfBound()
1443 Вызывает OnCancelCustomTextFilterDialog()
```

<a id="sym-971053"></a>

## SBasicFilterBar::OnCancelCustomTextFilterDialog

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1447 · function

```
void SBasicFilterBar::OnCancelCustomTextFilterDialog()
```

AST · строки 1447–1453

```
1449 Если (CustomTextFilterWindow.IsValid())
1451   Вызывает CustomTextFilterWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-971054"></a>

## SBasicFilterBar::GetAllCustomTextFilterLabels

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1455 · function

```
void SBasicFilterBar::GetAllCustomTextFilterLabels(TArray<FText> & OutFilterLabels)
```

AST · строки 1455–1462

```
1457 Перебор — for (const TSharedRef<ICustomTextFilter<FilterType>>& Filter : CustomTextFilters)
1459   Объявляет — FCustomTextFilterData FilterData = Filter->CreateCustomTextFilterData();
1460   Вызывает OutFilterLabels.Add(FilterData.FilterLabel)
```

<a id="sym-971055"></a>

## SBasicFilterBar::CreateCustomTextFilterWindow

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1465 · function

```
void SBasicFilterBar::CreateCustomTextFilterWindow(const FCustomTextFilterData & CustomTextFilterData,TSharedPtr<ICustomTextFilter<FilterType>> InFilter)
```

AST · строки 1465–1498

```
1468 Вызывает OnCancelCustomTextFilterDialog()
1471 Объявляет — bool bInEditMode = InFilter.IsValid();
1473 Объявляет — FText WindowTitle = bInEditMode ? LOCTEXT("ModifyCustomTextFilterWindow", "Modify Custom Filter") : LOCTEXT("CreateCustomTextFilterWindow", "Create Custom Filter");
1475 Объявляет — TSharedPtr<SWindow> NewTextFilterWindow = SNew(SWindow) .Title(WindowTitle) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) .ClientSize(FVector2D(724, 183));
1483 Объявляет — TSharedPtr<SCustomTextFilterDialog> CustomTextFilterDialog = SNew(SCustomTextFilterDialog) .FilterData(CustomTextFilterData) .InEditMode(bInEditMode) .InEnableColorEditing(FilterPillStyle != EFilterPillStyle::Basic) .OnCreateFilter(this, &SBasicFilterBar<FilterType>::OnCreateCustomTextFilter) .OnDeleteFilter(this, &SBasicFilterBar<FilterType>::OnDeleteCustomTextFilter, InFilter) .OnModifyFilter(this, &SBasicFilterBar<FilterType>::OnModifyCustomTextFilter, InFilter) .OnCancelClicked(this, &SBasicFilterBar<FilterType>::OnCancelCustomTextFilterDialog) .OnGetFilterLabels(this, &SBasicFilterBar<FilterType>::GetAllCustomTextFilterLabels);
1494 Вызывает NewTextFilterWindow->SetContent(CustomTextFilterDialog.ToSharedRef())
1495 Вызывает FSlateApplication::Get().AddWindow(NewTextFilterWindow.ToSharedRef())
1497 Записывает в CustomTextFilterWindow значение NewTextFilterWindow
```

<a id="sym-971056"></a>

## SBasicFilterBar::CreateAddCustomTextFilterWindow

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1501 · function

```
void SBasicFilterBar::CreateAddCustomTextFilterWindow()
```

AST · строки 1501–1504

```
1503 Вызывает CreateCustomTextFilterWindow(FCustomTextFilterData(), nullptr)
```

<a id="sym-971057"></a>

## SBasicFilterBar::CreateEditCustomTextFilterWindow

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1507 · function

```
void SBasicFilterBar::CreateEditCustomTextFilterWindow(TSharedPtr<ICustomTextFilter<FilterType>> InFilter)
```

AST · строки 1507–1517

```
1509 Если (!InFilter)
1511   Завершает вызов без значения
1514 Объявляет — FCustomTextFilterData CustomTextFilterData = InFilter->CreateCustomTextFilterData();
1516 Вызывает CreateCustomTextFilterWindow(CustomTextFilterData, InFilter)
```

<a id="sym-971058"></a>

## SBasicFilterBar::CreateCustomTextFilterFromSearch

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1520 · function

```
void SBasicFilterBar::CreateCustomTextFilterFromSearch(const FText & InSearchText)
```

AST · строки 1520–1527

```
1522 Объявляет — FCustomTextFilterData CustomTextFilterData;
1523 Записывает в CustomTextFilterData.FilterLabel значение InSearchText
1524 Записывает в CustomTextFilterData.FilterString значение InSearchText
1526 Вызывает CreateCustomTextFilterWindow(CustomTextFilterData, nullptr)
```

<a id="sym-971059"></a>

## SBasicFilterBar::CreateTextFiltersMenu

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1530 · function

```
void SBasicFilterBar::CreateTextFiltersMenu(UToolMenu * InMenu)
```

AST · строки 1530–1610

```
1532 Объявляет — FToolMenuSection& Section = InMenu->AddSection("FilterBarTextFiltersSubmenu");
1534 Вызывает Section.AddMenuEntry( "CreateNewTextFilter", LOCTEXT("CreateNewTextFilter", "Create New Filter"), LOCTEXT("CreateNewTextFilterTooltip", "Create a new text filter"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.PlusCircle"), FUIAction( FExecuteAction::CreateSP(this, &SBasicFilterBar<FilterType>::CreateAddCustomTextFilterWindow) ) )
1544 Объявляет — FToolMenuSection& CustomFiltersSection = InMenu->AddSection("FilterBarCustomTextFiltersSection");
1546 Перебор — for (const TSharedRef<ICustomTextFilter<FilterType>>& Filter : CustomTextFilters)
1548   Объявляет — const TSharedRef<FFilterBase<FilterType>>& FrontendFilter = Filter->GetFilter().ToSharedRef();
1550   Объявляет — bool bIsFilterChecked = IsFrontendFilterInUse(FrontendFilter);
1552   Объявляет — TSharedPtr<SButton> CustomTextFilterWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Menu.Button") .ContentPadding(0.0f) .OnClicked_Lambda([this, &Filter]() { this->FrontendFilterClicked(Filter->GetFilter().ToSharedRef()); FSlateApplication::Get().DismissAllMenus(); return FReply::Handled(); }) [ SNew(SHorizontalBox) // Checkbox for the filter + SHorizontalBox::Slot() .AutoWidth() .Padding(16, 0, 0, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "Menu.CheckBox") .OnCheckStateChanged(FOnCheckStateChanged::CreateSP(this, &SBasicFilterBar<FilterType>::CustomTextFilterClicked, Filter)) .IsChecked(bIsFilterChecked) ] // A text block showing the filter name + SHorizontalBox::Slot() .FillWidth(1.0) .Padding(4, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FrontendFilter->GetDisplayName()) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(0, 0, 16, 0) [ SNew(SSimpleButton) .Icon(FAppStyle::GetBrush("Icons.Edit")) .OnClicked_Lambda([this, &Filter]() { this->CreateEditCustomTextFilterWindow(Filter); return FReply::Handled(); }) ] ];
1601   Вызывает CustomFiltersSection.AddEntry( FToolMenuEntry::InitWidget( NAME_None, CustomTextFilterWidget.ToSharedRef(), FText::GetEmpty(), true, true ))
```

<a id="sym-971060"></a>

## SBasicFilterBar::CreateTextFiltersMenu::__anona91df81a0502

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1557 · function

```
SBasicFilterBar::CreateTextFiltersMenu::__anona91df81a0502()
```

Лямбда AST · строки 1557–1561

```
1556 Захват лямбды — [this, &Filter]
1558 Вызывает this->FrontendFilterClicked(Filter->GetFilter().ToSharedRef())
1559 Вызывает FSlateApplication::Get().DismissAllMenus()
1560 Возвращает FReply::Handled()
```

<a id="sym-971061"></a>

## SBasicFilterBar::CreateTextFiltersMenu::__anona91df81a0602

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1594 · function

```
SBasicFilterBar::CreateTextFiltersMenu::__anona91df81a0602()
```

Лямбда AST · строки 1594–1597

```
1593 Захват лямбды — [this, &Filter]
1595 Вызывает this->CreateEditCustomTextFilterWindow(Filter)
1596 Возвращает FReply::Handled()
```

<a id="sym-971062"></a>

## SBasicFilterBar::PopulateCommonFilterSections

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1613 · function

```
void SBasicFilterBar::PopulateCommonFilterSections(UToolMenu * Menu)
```

AST · строки 1613–1638

```
1615 Объявляет — FToolMenuSection& Section = Menu->AddSection("FilterBarResetFilters");
1616 Вызывает Section.AddMenuEntry( "ResetFilters", LOCTEXT("FilterListResetFilters", "Reset Filters"), LOCTEXT("FilterListResetToolTip", "Resets current filter selection"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault"), FUIAction( FExecuteAction::CreateSP(this, &SBasicFilterBar<FilterType>::OnResetFilters), FCanExecuteAction::CreateLambda([this]() { return HasAnyFilters(); })) )
1627 Если (CreateTextFilter.IsBound())
1629   Объявляет — FToolMenuSection& CustomFiltersSection = Menu->AddSection("FilterBarTextFilters");
1631   Вызывает CustomFiltersSection.AddSubMenu( "CustomFiltersSubMenu", LOCTEXT("FilterBarTextFilters", "Custom Filters"), LOCTEXT("FilterBarTextFiltersTooltip", "Custom Filters"), FNewToolMenuDelegate::CreateSP(this, &SBasicFilterBar<FilterType>::CreateTextFiltersMenu) )
```

<a id="sym-971063"></a>

## SBasicFilterBar::PopulateCommonFilterSections::__anona91df81a0702

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1623 · function

```
SBasicFilterBar::PopulateCommonFilterSections::__anona91df81a0702()
```

Лямбда AST · строки 1623–1623

```
1623 Захват лямбды — [this]
1623 Возвращает HasAnyFilters()
```

<a id="sym-971064"></a>

## SBasicFilterBar::PopulateCustomFilters

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1641 · function

```
void SBasicFilterBar::PopulateCustomFilters(UToolMenu * Menu)
```

AST · строки 1641–1672

```
1643 Если (bUseSectionsForCategories)
1646   Перебор — for (const TSharedPtr<FFilterCategory>& Category : AllFilterCategories)
1648     Объявляет — FToolMenuSection& Section = Menu->AddSection(*Category->Title.ToString(), Category->Title);
1649     Вызывает CreateOtherFiltersMenuCategory(Section, Category)
1652 Иначе
1654   Объявляет — FToolMenuSection& Section = Menu->AddSection("BasicFilterBarFiltersMenu", LOCTEXT("FilterBarOtherFiltersSection", "Other Filters"));
1657   Перебор — for (const TSharedPtr<FFilterCategory>& Category : AllFilterCategories)
1659     Вызывает Section.AddSubMenu( NAME_None, Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SBasicFilterBar<FilterType>::CreateOtherFiltersMenuCategory, Category), FUIAction( FExecuteAction::CreateSP( this, &SBasicFilterBar<FilterType>::FrontendFilterCategoryClicked, Category ), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SBasicFilterBar<FilterType>::IsFrontendFilterCategoryChecked, Category ) ), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-971065"></a>

## SBasicFilterBar::RequestFiltersUpdate

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1675 · function

```
void SBasicFilterBar::RequestFiltersUpdate()
```

Выполняет присваивание bRequestFiltersUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1675–1678

```
1677 Записывает в bRequestFiltersUpdate значение true
```

<a id="sym-971066"></a>

## SBasicFilterBar::MakeAddFilterMenu

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1683 · function

```
TSharedRef<SWidget> SBasicFilterBar::MakeAddFilterMenu()
```

AST · строки 1683–1708

```
1685 Объявляет — const FName FilterMenuName = "FilterBar.FilterMenu";
1686 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
1688   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
1689   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
1690   Записывает в Menu->bCloseSelfOnly значение true
1692   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>()) { Context->PopulateFilterMenu.ExecuteIfBound(InMenu); Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu); } }))
1702 Объявляет — UFilterBarContext* FilterBarContext = NewObject<UFilterBarContext>();
1703 Записывает в FilterBarContext->PopulateFilterMenu значение FOnPopulateAddFilterMenu::CreateSP(this, &SBasicFilterBar<FilterType>::PopulateAddFilterMenu)
1704 Записывает в FilterBarContext->OnExtendAddFilterMenu значение OnExtendAddFilterMenu
1705 Объявляет — FToolMenuContext ToolMenuContext(FilterBarContext);
1707 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-971067"></a>

## SBasicFilterBar::MakeAddFilterMenu::__anona91df81a0802

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1693 · function

```
SBasicFilterBar::MakeAddFilterMenu::__anona91df81a0802(UToolMenu* InMenu)
```

Лямбда AST · строки 1693–1699

```
1692 Захват лямбды — []
1694 Если (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>())
1696   Вызывает Context->PopulateFilterMenu.ExecuteIfBound(InMenu)
1697   Вызывает Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu)
```

<a id="sym-971068"></a>

## SBasicFilterBar::PopulateAddFilterMenu

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1711 · function

```
void SBasicFilterBar::PopulateAddFilterMenu(UToolMenu * Menu)
```

AST · строки 1711–1716

```
1713 Вызывает PopulateCommonFilterSections(Menu)
1715 Вызывает PopulateCustomFilters(Menu)
```

<a id="sym-971069"></a>

## FFrontendFilterExternalActivationHelper::BindToFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 1787 · function

```
void FFrontendFilterExternalActivationHelper::BindToFilter(TSharedRef<SBasicFilterBar<FilterType>> InFilterList,TSharedRef<FFilterBase<FilterType>> InFrontendFilter)
```

AST · строки 1787–1792

```
1789 Объявляет — TWeakPtr<FFilterBase<FilterType>> WeakFilter = InFrontendFilter;
1790 Вызывает InFrontendFilter->SetActiveEvent.AddSP(&InFilterList.Get(), &SBasicFilterBar<FilterType>::OnSetFilterActive, WeakFilter)
1791 Вызывает InFrontendFilter->IsActiveEvent.BindSP(&InFilterList.Get(), &SBasicFilterBar<FilterType>::OnIsFilterActive, WeakFilter)
```

<a id="sym-971070"></a>

## SCustomTextFilterDialog::DECLARE_DELEGATE_TwoParams

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 17 · prototype

```
SCustomTextFilterDialog::DECLARE_DELEGATE_TwoParams(FOnCreateFilter,const FCustomTextFilterData &,bool)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateFilter,const FCustomTextFilterData &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-971071"></a>

## SCustomTextFilterDialog::DECLARE_DELEGATE

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 18 · prototype

```
SCustomTextFilterDialog::DECLARE_DELEGATE(FOnDeleteFilter)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeleteFilter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-971072"></a>

## SCustomTextFilterDialog::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 19 · prototype

```
SCustomTextFilterDialog::DECLARE_DELEGATE_OneParam(FOnModifyFilter,const FCustomTextFilterData &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModifyFilter,const FCustomTextFilterData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-971073"></a>

## SCustomTextFilterDialog::DECLARE_DELEGATE

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 20 · prototype

```
SCustomTextFilterDialog::DECLARE_DELEGATE(FOnCancelClicked)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCancelClicked). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-971074"></a>

## SCustomTextFilterDialog::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 21 · prototype

```
SCustomTextFilterDialog::DECLARE_DELEGATE_OneParam(FOnGetFilterLabels,TArray<FText> &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetFilterLabels,TArray<FText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-971075"></a>

## SCustomTextFilterDialog::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 23 · function

```
SCustomTextFilterDialog::SLATE_BEGIN_ARGS(SCustomTextFilterDialog)
```

AST · строки 23–25

```
24 Инициализирует — : _InEnableColorEditing(true)
25 Пустое тело функции.
```

<a id="sym-971076"></a>

## SCustomTextFilterDialog::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 28 · prototype

```
SCustomTextFilterDialog::SLATE_ARGUMENT(FCustomTextFilterData,FilterData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The filter that this dialog is creating/editing
```

<a id="sym-971077"></a>

## SCustomTextFilterDialog::ColorBlock_OnMouseButtonDown

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 59 · prototype

```
UE_API FReply SCustomTextFilterDialog::ColorBlock_OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970352)

Комментарий исходника

```
Handler for when the color block is clicked to open the color picker
```

<a id="sym-971078"></a>

## SCustomTextFilterDialog::HandleColorValueChanged

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 61 · prototype

```
UE_API void SCustomTextFilterDialog::HandleColorValueChanged(FLinearColor NewValue)
```

[Разбор связанной реализации](symbols-0971.md#sym-970353)

<a id="sym-971079"></a>

## SCustomTextFilterDialog::OnDeleteButtonClicked

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 63 · prototype

```
UE_API FReply SCustomTextFilterDialog::OnDeleteButtonClicked() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970356)

<a id="sym-971080"></a>

## SCustomTextFilterDialog::OnCreateFilterButtonClicked

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 65 · prototype

```
UE_API FReply SCustomTextFilterDialog::OnCreateFilterButtonClicked(bool bApplyFilter) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970355)

<a id="sym-971081"></a>

## SCustomTextFilterDialog::OnCancelButtonClicked

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 67 · prototype

```
UE_API FReply SCustomTextFilterDialog::OnCancelButtonClicked() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970357)

<a id="sym-971082"></a>

## SCustomTextFilterDialog::OnModifyButtonClicked

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 69 · prototype

```
UE_API FReply SCustomTextFilterDialog::OnModifyButtonClicked() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970358)

<a id="sym-971083"></a>

## SCustomTextFilterDialog::CheckFilterValidity

Source/Developer/ToolWidgets/Public/Filters/SCustomTextFilterDialog.h, строка 71 · prototype

```
UE_API bool SCustomTextFilterDialog::CheckFilterValidity() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970354)

<a id="sym-971084"></a>

## SFilterSearchBox::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 26 · function

```
SFilterSearchBox::DECLARE_DELEGATE_OneParam(FOnSaveSearchClicked,const FText &)
```

Границы Ctags · строки 26–37

```
37 Пустое тело функции.
```

<a id="sym-971085"></a>

## SFilterSearchBox::SLATE_EVENT

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 40 · prototype

```
SFilterSearchBox::SLATE_EVENT(FOnTextChanged,OnTextChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked whenever the text changes
```

<a id="sym-971086"></a>

## SFilterSearchBox::SetText

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 86 · prototype

```
UE_API void SFilterSearchBox::SetText(const TAttribute<FText> & InNewText)
```

[Разбор связанной реализации](symbols-0971.md#sym-970373)

Комментарий исходника

```
Sets the text string currently being edited
```

<a id="sym-971087"></a>

## SFilterSearchBox::GetText

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 89 · prototype

```
UE_API FText SFilterSearchBox::GetText() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970374)

Комментарий исходника

```
Get the text string currently being edited
```

<a id="sym-971088"></a>

## SFilterSearchBox::GetSearchHistory

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 92 · prototype

```
UE_API TArray<FText> SFilterSearchBox::GetSearchHistory() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970375)

Комментарий исходника

```
Get the current Search History excluding the placeholder empty search text
```

<a id="sym-971089"></a>

## SFilterSearchBox::SetError

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 95 · prototype

```
UE_API void SFilterSearchBox::SetError(const FText & InError)
```

[Разбор связанной реализации](symbols-0971.md#sym-970376)

Комментарий исходника

```
Set or clear the current error reporting information for this search box
```

<a id="sym-971090"></a>

## SFilterSearchBox::SetError

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 96 · prototype

```
UE_API void SFilterSearchBox::SetError(const FString & InError)
```

[Разбор связанной реализации](symbols-0971.md#sym-970377)

<a id="sym-971091"></a>

## SFilterSearchBox::OnFocusLost

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 99 · prototype

```
UE_API void SFilterSearchBox::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970378)

Комментарий исходника

```
SWidget interface
```

<a id="sym-971092"></a>

## SFilterSearchBox::HasKeyboardFocus

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 100 · prototype

```
UE_API bool SFilterSearchBox::HasKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970369)

<a id="sym-971093"></a>

## SFilterSearchBox::SupportsKeyboardFocus

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 101 · prototype

```
UE_API bool SFilterSearchBox::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970368)

<a id="sym-971094"></a>

## SFilterSearchBox::OnFocusReceived

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 102 · prototype

```
UE_API FReply SFilterSearchBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970370)

<a id="sym-971095"></a>

## SFilterSearchBox::SetOnSaveSearchHandler

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 105 · prototype

```
UE_API void SFilterSearchBox::SetOnSaveSearchHandler(FOnSaveSearchClicked InOnSaveSearchHandler)
```

[Разбор связанной реализации](symbols-0971.md#sym-970384)

Комментарий исходника

```
Show a + button next to the current search, and set the handler for when that is clicked
```

<a id="sym-971096"></a>

## SFilterSearchBox::GetSelection

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 108 · prototype

```
UE_API FTextSelection SFilterSearchBox::GetSelection() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970386)

Комментарий исходника

```
Get the current selection
```

<a id="sym-971097"></a>

## SFilterSearchBox::SelectText

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 111 · prototype

```
UE_API void SFilterSearchBox::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

[Разбор связанной реализации](symbols-0971.md#sym-970387)

Комментарий исходника

```
Select a block of text
```

<a id="sym-971098"></a>

## SFilterSearchBox::HandleTextChanged

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 116 · prototype

```
void SFilterSearchBox::HandleTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0971.md#sym-970371)

Комментарий исходника

```
Handler for when text in the editable text box changed
```

<a id="sym-971099"></a>

## SFilterSearchBox::HandleTextCommitted

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 119 · prototype

```
void SFilterSearchBox::HandleTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0971.md#sym-970372)

Комментарий исходника

```
Handler for when text in the editable text box changed
```

<a id="sym-971100"></a>

## SFilterSearchBox::UpdateSearchHistory

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 122 · prototype

```
void SFilterSearchBox::UpdateSearchHistory(const FText & NewText)
```

[Разбор связанной реализации](symbols-0971.md#sym-970381)

Комментарий исходника

```
Add the given search text to the search history
```

<a id="sym-971101"></a>

## SFilterSearchBox::OnSelectionChanged

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 125 · prototype

```
void SFilterSearchBox::OnSelectionChanged(TSharedPtr<FText> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0971.md#sym-970379)

Комментарий исходника

```
Called by SListView when the selection changes in the search history list
```

<a id="sym-971102"></a>

## SFilterSearchBox::MakeSearchHistoryRowWidget

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 128 · prototype

```
TSharedRef<ITableRow> SFilterSearchBox::MakeSearchHistoryRowWidget(TSharedPtr<FText> SearchText,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0971.md#sym-970380)

Комментарий исходника

```
Makes the widget for a single search history row in the list view
```

<a id="sym-971103"></a>

## SFilterSearchBox::OnClickedSearchHistory

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 131 · prototype

```
FReply SFilterSearchBox::OnClickedSearchHistory()
```

[Разбор связанной реализации](symbols-0971.md#sym-970383)

Комментарий исходника

```
Handler for when the chevron to open the search history is clicked
```

<a id="sym-971104"></a>

## SFilterSearchBox::GetSearchHistoryVisibility

Source/Developer/ToolWidgets/Public/Filters/SFilterSearchBox.h, строка 134 · prototype

```
EVisibility SFilterSearchBox::GetSearchHistoryVisibility() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970385)

Комментарий исходника

```
Whether the search history dropdown chevron is visible
```

<a id="sym-971105"></a>

## FToolWidget_DragBoxPosition::FToolWidget_DragBoxPosition

Source/Developer/ToolWidgets/Public/Overlay/DragBoxPosition.h, строка 23 · prototype

```
FToolWidget_DragBoxPosition::FToolWidget_DragBoxPosition()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971106"></a>

## FToolWidget_DragBoxPosition::FToolWidget_DragBoxPosition

Source/Developer/ToolWidgets/Public/Overlay/DragBoxPosition.h, строка 24 · function

```
FToolWidget_DragBoxPosition::FToolWidget_DragBoxPosition(const FVector2f & RelativeOffset,const TEnumAsByte<EHorizontalAlignment> & HAlign,const TEnumAsByte<EVerticalAlignment> & VAlign)
```

AST · строки 24–30

```
27 Инициализирует — : RelativeOffset(RelativeOffset) , HAlign(HAlign) , VAlign(VAlign)
30 Пустое тело функции.
```

<a id="sym-971107"></a>

## FToolWidget_DragBoxPosition::operator ==

Source/Developer/ToolWidgets/Public/Overlay/DragBoxPosition.h, строка 32 · function

```
bool FToolWidget_DragBoxPosition::operator ==(const FToolWidget_DragBoxPosition & Other) const
```

AST · строки 32–35

```
34 Возвращает Other.RelativeOffset == RelativeOffset && HAlign == Other.HAlign && VAlign == Other.VAlign
```

<a id="sym-971108"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 43 · function

```
UE::ToolWidgets::SDraggableBoxOverlay::SLATE_BEGIN_ARGS(SDraggableBoxOverlay)
```

AST · строки 43–52

```
44 Инициализирует — : _HAlign(HAlign_Left) , _VAlign(VAlign_Bottom) , _InitialAlignmentOffset(FVector2f::ZeroVector) , _Draggable(true) , _Resizable(EResizeEdges::None) , _ResizeHandleThickness(5.f) , _MinimumBoxWidth(TOptional<float>(20.f)) , _MinimumBoxHeight(TOptional<float>(20.f))
52 Пустое тело функции.
```

<a id="sym-971109"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 54 · prototype

```
UE::ToolWidgets::SDraggableBoxOverlay::SLATE_ARGUMENT(EHorizontalAlignment,HAlign)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Use this to specify whether to align to the left or right. Center and Fill prevent repositioning horizontally.
```

<a id="sym-971110"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetBoxAlignmentOffset

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 99 · prototype

```
UE_API FVector2f UE::ToolWidgets::SDraggableBoxOverlay::GetBoxAlignmentOffset() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970420)

Комментарий исходника

```
@return The current position of the box on the viewport relative to HAlign and VAlign.
```

<a id="sym-971111"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetBoxAlignmentOffset

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 108 · prototype

```
UE_API void UE::ToolWidgets::SDraggableBoxOverlay::SetBoxAlignmentOffset(const FVector2f & InOffset,bool bInRecomputeAnchorPoints=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970421)

Комментарий исходника

```
Sets the content's position relative to the current anchor points.

@param InOffset Offset relative to the current HAlign and VAlign, e.g. X = 100 means an offset of 100 from the left or right widget side.
@param bInRecomputeAnchorPoints Whether you want HAlign and VAlign recomputed,
e.g. if HAlign is currently left, parent is 200 wide, and InOffset.X == 150, this would recompute HAlign to be right.
```

<a id="sym-971112"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetBoxHorizontalAlignment

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 110 · prototype

```
UE_API EHorizontalAlignment UE::ToolWidgets::SDraggableBoxOverlay::GetBoxHorizontalAlignment() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970422)

<a id="sym-971113"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetBoxHorizontalAlignment

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 111 · prototype

```
UE_API void UE::ToolWidgets::SDraggableBoxOverlay::SetBoxHorizontalAlignment(EHorizontalAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0971.md#sym-970423)

<a id="sym-971114"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetBoxVerticalAlignment

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 113 · prototype

```
UE_API EVerticalAlignment UE::ToolWidgets::SDraggableBoxOverlay::GetBoxVerticalAlignment() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970424)

<a id="sym-971115"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetBoxVerticalAlignment

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 114 · prototype

```
UE_API void UE::ToolWidgets::SDraggableBoxOverlay::SetBoxVerticalAlignment(EVerticalAlignment InAlignment)
```

[Разбор связанной реализации](symbols-0971.md#sym-970425)

<a id="sym-971116"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetDragBoxPosition

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 117 · prototype

```
UE_API FToolWidget_DragBoxPosition UE::ToolWidgets::SDraggableBoxOverlay::GetDragBoxPosition() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970428)

Комментарий исходника

```
Gets information to restore this content's position. This is useful for saving in config files.
```

<a id="sym-971117"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetDragBoxPosition

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 119 · prototype

```
UE_API void UE::ToolWidgets::SDraggableBoxOverlay::SetDragBoxPosition(const FToolWidget_DragBoxPosition & InPosition)
```

[Разбор связанной реализации](symbols-0971.md#sym-970429)

Комментарий исходника

```
Sets the content's position. This is useful for loading a widget position saved in a config file.
```

<a id="sym-971118"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::RestoreFromDragBoxPosition

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 122 · prototype

```
UE_API void UE::ToolWidgets::SDraggableBoxOverlay::RestoreFromDragBoxPosition(const FToolWidget_DragBoxPosition & InWidgetPosition)
```

[Разбор связанной реализации](symbols-0971.md#sym-970430)

Комментарий исходника

```
Restores the content position. This is useful for loading a widget position saved in a config file.
```

<a id="sym-971119"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetWidthOverride

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 125 · prototype

```
UE_API TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetWidthOverride() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970431)

Комментарий исходника

```
Returns the explicit width override set by a user resize, or unset if the box is content-sized on this axis.
```

<a id="sym-971120"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetWidthOverride

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 127 · prototype

```
UE_API void UE::ToolWidgets::SDraggableBoxOverlay::SetWidthOverride(const TOptional<float> & NewWidth)
```

[Разбор связанной реализации](symbols-0971.md#sym-970432)

Комментарий исходника

```
Sets an explicit width override. Pass an unset optional to revert to content sizing on this axis.
```

<a id="sym-971121"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetHeightOverride

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 130 · prototype

```
UE_API TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetHeightOverride() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970433)

Комментарий исходника

```
Returns the explicit height override set by a user resize, or unset if the box is content-sized on this axis.
```

<a id="sym-971122"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetHeightOverride

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 132 · prototype

```
UE_API void UE::ToolWidgets::SDraggableBoxOverlay::SetHeightOverride(const TOptional<float> & NewHeight)
```

[Разбор связанной реализации](symbols-0971.md#sym-970434)

Комментарий исходника

```
Sets an explicit height override. Pass an unset optional to revert to content sizing on this axis.
```

<a id="sym-971123"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetMinimumBoxWidth

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 134 · prototype

```
UE_API TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetMinimumBoxWidth() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970435)

<a id="sym-971124"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetMaximumBoxWidth

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 135 · prototype

```
UE_API TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetMaximumBoxWidth() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970436)

<a id="sym-971125"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetMinimumBoxHeight

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 136 · prototype

```
UE_API TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetMinimumBoxHeight() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970437)

<a id="sym-971126"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetMaximumBoxHeight

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 137 · prototype

```
UE_API TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetMaximumBoxHeight() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970438)

<a id="sym-971127"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetPadding

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 166 · prototype

```
UE_API FMargin UE::ToolWidgets::SDraggableBoxOverlay::GetPadding() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970426)

<a id="sym-971128"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::RecomputeAnchorPoints

Source/Developer/ToolWidgets/Public/Overlay/SDraggableBoxOverlay.h, строка 173 · prototype

```
UE_API FVector2f UE::ToolWidgets::SDraggableBoxOverlay::RecomputeAnchorPoints(const FVector2f & InOffset)
```

[Разбор связанной реализации](symbols-0971.md#sym-970427)

Комментарий исходника

```
Recomputes HorizontalAlignment and VerticalAlignment if InOffset is too far away from the current corner.
@param InOffset Offset relative to current HorizontalAlignment and VerticalAlignment
@return New offset relative to recomputed HorizontalAlignment and VerticalAlignment
```

<a id="sym-971129"></a>

## IActionButton::~IActionButton

Source/Developer/ToolWidgets/Public/SActionButton.h, строка 16 · prototype

```
IActionButton::~IActionButton()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971130"></a>

## IActionButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Public/SActionButton.h, строка 18 · prototype

```
void IActionButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-971131"></a>

## IActionButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Public/SActionButton.h, строка 19 · prototype

```
void IActionButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-971132"></a>

## SActionButton::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SActionButton.h, строка 28 · function

```
SActionButton::SLATE_BEGIN_ARGS(SActionButton)
```

AST · строки 28–34

```
29 Инициализирует — : _ActionButtonStyle(nullptr) , _ButtonStyle(nullptr) , _IconButtonStyle(nullptr) , _ComboButtonStyle(nullptr) , _TextBlockStyle(nullptr)
34 Пустое тело функции.
```

<a id="sym-971133"></a>

## SActionButton::SLATE_STYLE_ARGUMENT

Source/Developer/ToolWidgets/Public/SActionButton.h, строка 36 · prototype

```
SActionButton::SLATE_STYLE_ARGUMENT(FActionButtonStyle,ActionButtonStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-971134"></a>

## SActionButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Public/SActionButton.h, строка 91 · prototype

```
UE_API void SActionButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970441)

Комментарий исходника

```
~ Begin IActionButton
```

<a id="sym-971135"></a>

## SActionButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Public/SActionButton.h, строка 92 · prototype

```
UE_API void SActionButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

[Разбор связанной реализации](symbols-0971.md#sym-970442)

<a id="sym-971136"></a>

## SActionButton::GetIconColorAndOpacity

Source/Developer/ToolWidgets/Public/SActionButton.h, строка 96 · prototype

```
UE_API FSlateColor SActionButton::GetIconColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970443)

<a id="sym-971137"></a>

## SAvatar::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SAvatar.h, строка 17 · function

```
SAvatar::SLATE_BEGIN_ARGS(SAvatar)
```

AST · строки 17–21

```
17 Инициализирует — : _HeightOverride(17.f), _WidthOverride(17.f), _ShowInitial(true)
21 Пустое тело функции.
```

<a id="sym-971138"></a>

## SAvatar::Construct

Source/Developer/ToolWidgets/Public/SAvatar.h, строка 31 · prototype

```
UE_API void SAvatar::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970444)

Комментарий исходника

```
Construct this widget
```

<a id="sym-971139"></a>

## SAvatar::OnPaint

Source/Developer/ToolWidgets/Public/SAvatar.h, строка 34 · prototype

```
UE_API int32 SAvatar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970445)

Комментарий исходника

```
The custom OnPaint handler necessary because we want to draw a circle
```

<a id="sym-971140"></a>

## SAvatar::Hash

Source/Developer/ToolWidgets/Public/SAvatar.h, строка 40 · prototype

```
uint32 SAvatar::Hash() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970446)

Комментарий исходника

```
Computes a hash value using the djb2 algorithm.
@return the hash value of the Identifier
```

<a id="sym-971141"></a>

## SAvatar::ComputeBackgroundColor

Source/Developer/ToolWidgets/Public/SAvatar.h, строка 48 · prototype

```
FColor SAvatar::ComputeBackgroundColor() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970447)

Комментарий исходника

```
Computes the avatar's background color based on the Identifier
Calls the Hash() function above to calculate an HSV color which is
transformed into an FColor that ultimately represents the user's avatar color.

@return the RGB representation of the Identifier
```

<a id="sym-971142"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 27 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCheckListItemStateChanged,int)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCheckListItemStateChanged,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-971143"></a>

## SCheckBoxList::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 32 · function

```
SCheckBoxList::SLATE_BEGIN_ARGS(SCheckBoxList)
```

AST · строки 32–35

```
33 Инициализирует — : _CheckBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FCheckBoxStyle>("Checkbox")) , _IncludeGlobalCheckBoxInHeaderRow(true)
35 Пустое тело функции.
```

<a id="sym-971144"></a>

## SCheckBoxList::Construct

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 47 · prototype

```
UE_API void SCheckBoxList::Construct(const FArguments & Arguments)
```

[Разбор связанной реализации](symbols-0971.md#sym-970454)

<a id="sym-971145"></a>

## SCheckBoxList::Construct

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 48 · prototype

```
UE_API void SCheckBoxList::Construct(const FArguments & Arguments,const TArray<FText> & Items,bool bIsChecked)
```

[Разбор связанной реализации](symbols-0971.md#sym-970455)

<a id="sym-971146"></a>

## SCheckBoxList::Construct

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 49 · prototype

```
UE_API void SCheckBoxList::Construct(const FArguments & Arguments,const TArray<TSharedRef<SWidget>> & Items,bool bIsChecked)
```

[Разбор связанной реализации](symbols-0971.md#sym-970456)

<a id="sym-971147"></a>

## SCheckBoxList::AddItem

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 51 · prototype

```
UE_API int32 SCheckBoxList::AddItem(const FText & Text,bool bIsChecked)
```

[Разбор связанной реализации](symbols-0971.md#sym-970458)

<a id="sym-971148"></a>

## SCheckBoxList::AddItem

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 52 · prototype

```
UE_API int32 SCheckBoxList::AddItem(TSharedRef<SWidget> Widget,bool bIsChecked)
```

[Разбор связанной реализации](symbols-0971.md#sym-970459)

<a id="sym-971149"></a>

## SCheckBoxList::RemoveAll

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 53 · prototype

```
UE_API void SCheckBoxList::RemoveAll()
```

[Разбор связанной реализации](symbols-0971.md#sym-970460)

<a id="sym-971150"></a>

## SCheckBoxList::RemoveItem

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 54 · prototype

```
UE_API void SCheckBoxList::RemoveItem(int32 Index)
```

[Разбор связанной реализации](symbols-0971.md#sym-970461)

<a id="sym-971151"></a>

## SCheckBoxList::IsItemChecked

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 55 · prototype

```
UE_API bool SCheckBoxList::IsItemChecked(int32 Index) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970462)

<a id="sym-971152"></a>

## SCheckBoxList::GetValues

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 57 · prototype

```
UE_API TArray<bool> SCheckBoxList::GetValues() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970463)

<a id="sym-971153"></a>

## SCheckBoxList::GetNumCheckboxes

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 58 · prototype

```
UE_API int32 SCheckBoxList::GetNumCheckboxes() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970464)

<a id="sym-971154"></a>

## SCheckBoxList::UpdateAllChecked

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 61 · prototype

```
void SCheckBoxList::UpdateAllChecked()
```

[Разбор связанной реализации](symbols-0971.md#sym-970465)

<a id="sym-971155"></a>

## SCheckBoxList::GetToggleSelectedState

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 62 · prototype

```
ECheckBoxState SCheckBoxList::GetToggleSelectedState() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970468)

<a id="sym-971156"></a>

## SCheckBoxList::OnToggleSelectedCheckBox

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 63 · prototype

```
void SCheckBoxList::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970469)

<a id="sym-971157"></a>

## SCheckBoxList::OnItemCheckBox

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 64 · prototype

```
void SCheckBoxList::OnItemCheckBox(TSharedRef<CheckBoxList::FItemPair> InItem)
```

[Разбор связанной реализации](symbols-0971.md#sym-970470)

<a id="sym-971158"></a>

## SCheckBoxList::HandleGenerateRow

Source/Developer/ToolWidgets/Public/SCheckBoxList.h, строка 66 · prototype

```
TSharedRef<ITableRow> SCheckBoxList::HandleGenerateRow(TSharedRef<CheckBoxList::FItemPair> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0971.md#sym-970471)

<a id="sym-971159"></a>

## SNegativeActionButton::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SNegativeActionButton.h, строка 27 · function

```
SNegativeActionButton::SLATE_BEGIN_ARGS(SNegativeActionButton)
```

AST · строки 27–29

```
28 Инициализирует — : _ActionButtonStyle(EActionButtonStyle::Error)
29 Пустое тело функции.
```

<a id="sym-971160"></a>

## SNegativeActionButton::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SNegativeActionButton.h, строка 32 · prototype

```
SNegativeActionButton::SLATE_ATTRIBUTE(EActionButtonStyle,ActionButtonStyle)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Determines whether this is a Warning or Error.
```

<a id="sym-971161"></a>

## SNegativeActionButton::Construct

Source/Developer/ToolWidgets/Public/SNegativeActionButton.h, строка 55 · prototype

```
UE_API void SNegativeActionButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970474)

<a id="sym-971162"></a>

## SNegativeActionButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Public/SNegativeActionButton.h, строка 58 · prototype

```
UE_API void SNegativeActionButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970475)

Комментарий исходника

```
~ Begin IActionButton
```

<a id="sym-971163"></a>

## SNegativeActionButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Public/SNegativeActionButton.h, строка 59 · prototype

```
UE_API void SNegativeActionButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

[Разбор связанной реализации](symbols-0971.md#sym-970476)

<a id="sym-971164"></a>

## SPositiveActionButton::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SPositiveActionButton.h, строка 20 · function

```
SPositiveActionButton::SLATE_BEGIN_ARGS(SPositiveActionButton)
```

AST · строки 20–22

```
21 Инициализирует — : _Icon(FAppStyle::Get().GetBrush("Icons.Plus"))
22 Пустое тело функции.
```

<a id="sym-971165"></a>

## SPositiveActionButton::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SPositiveActionButton.h, строка 25 · prototype

```
SPositiveActionButton::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text to display in the button.
```

<a id="sym-971166"></a>

## SPositiveActionButton::Construct

Source/Developer/ToolWidgets/Public/SPositiveActionButton.h, строка 44 · prototype

```
UE_API void SPositiveActionButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970477)

<a id="sym-971167"></a>

## SPositiveActionButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Public/SPositiveActionButton.h, строка 47 · prototype

```
UE_API void SPositiveActionButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970478)

Комментарий исходника

```
~ Begin IActionButton
```

<a id="sym-971168"></a>

## SPositiveActionButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Public/SPositiveActionButton.h, строка 48 · prototype

```
UE_API void SPositiveActionButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

[Разбор связанной реализации](symbols-0971.md#sym-970479)

<a id="sym-971169"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Developer/ToolWidgets/Public/SPrimaryButton.h, строка 14 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-971170"></a>

## SPrimaryButton::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SPrimaryButton.h, строка 21 · function

```
SPrimaryButton::SLATE_BEGIN_ARGS(SPrimaryButton)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-971171"></a>

## SPrimaryButton::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SPrimaryButton.h, строка 24 · prototype

```
SPrimaryButton::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text to display in the button.
```

<a id="sym-971172"></a>

## SVerticalResizeBox::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 13 · prototype

```
SVerticalResizeBox::DECLARE_DELEGATE_OneParam(FOnContentHeightChanged,float)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentHeightChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-971173"></a>

## SVerticalResizeBox::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 16 · function

```
SVerticalResizeBox::SLATE_BEGIN_ARGS(SVerticalResizeBox)
```

AST · строки 16–21

```
17 Инициализирует — : _HandleHeight(5) , _ContentHeight(50) , _HandleColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)) , _HandleHighlightColor(FLinearColor(1.0f, 1.0f, 1.0f, 0.5f))
21 Пустое тело функции.
```

<a id="sym-971174"></a>

## SVerticalResizeBox::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 22 · prototype

```
SVerticalResizeBox::SLATE_ARGUMENT(float,HandleHeight)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-971175"></a>

## SVerticalResizeBox::SLATE_END_ARGS

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 28 · prototype

```
SVerticalResizeBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-971176"></a>

## SVerticalResizeBox::Construct

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 30 · prototype

```
void SVerticalResizeBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970481)

<a id="sym-971177"></a>

## SVerticalResizeBox::OnMouseButtonDown

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 32 · prototype

```
FReply SVerticalResizeBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970482)

<a id="sym-971178"></a>

## SVerticalResizeBox::OnMouseButtonUp

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 33 · prototype

```
FReply SVerticalResizeBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970483)

<a id="sym-971179"></a>

## SVerticalResizeBox::OnMouseMove

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 34 · prototype

```
FReply SVerticalResizeBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970484)

<a id="sym-971180"></a>

## SVerticalResizeBox::OnCursorQuery

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 35 · prototype

```
FCursorReply SVerticalResizeBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970485)

<a id="sym-971181"></a>

## SVerticalResizeBox::OnPaint

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 36 · prototype

```
int32 SVerticalResizeBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970486)

<a id="sym-971182"></a>

## SVerticalResizeBox::GetHeightOverride

Source/Developer/ToolWidgets/Public/SResizeBox.h, строка 39 · prototype

```
FOptionalSize SVerticalResizeBox::GetHeightOverride() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970487)

<a id="sym-971183"></a>

## SRichTextWarningOrErrorBox::Construct

Source/Developer/ToolWidgets/Public/SRichTextWarningOrErrorBox.h, строка 15 · prototype

```
UE_API void SRichTextWarningOrErrorBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970488)

<a id="sym-971184"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Developer/ToolWidgets/Public/SSearchToggleButton.h, строка 24 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-971185"></a>

## SSearchToggleButton::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SSearchToggleButton.h, строка 30 · function

```
SSearchToggleButton::SLATE_BEGIN_ARGS(SSearchToggleButton)
```

AST · строки 30–32

```
31 Инициализирует — : _Style(&FAppStyle::Get().GetWidgetStyle<FSearchBoxStyle>("SearchBox"))
32 Пустое тело функции.
```

<a id="sym-971186"></a>

## SSearchToggleButton::SLATE_STYLE_ARGUMENT

Source/Developer/ToolWidgets/Public/SSearchToggleButton.h, строка 34 · prototype

```
SSearchToggleButton::SLATE_STYLE_ARGUMENT(FSearchBoxStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
Search box style (used to match the glass icon)
```

<a id="sym-971187"></a>

## SSearchToggleButton::IsExpanded

Source/Developer/ToolWidgets/Public/SSearchToggleButton.h, строка 44 · function

```
bool SSearchToggleButton::IsExpanded() const
```

AST · строки 44–44

```
44 Возвращает bIsExpanded
```

<a id="sym-971188"></a>

## SSearchToggleButton::SetExpanded

Source/Developer/ToolWidgets/Public/SSearchToggleButton.h, строка 47 · prototype

```
UE_API void SSearchToggleButton::SetExpanded(bool bInExpanded)
```

[Разбор связанной реализации](symbols-0971.md#sym-970492)

Комментарий исходника

```
Sets whether or not the search area is expanded to expose the search box
```

<a id="sym-971189"></a>

## SSearchToggleButton::GetToggleButtonState

Source/Developer/ToolWidgets/Public/SSearchToggleButton.h, строка 50 · prototype

```
UE_API ECheckBoxState SSearchToggleButton::GetToggleButtonState() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970494)

<a id="sym-971190"></a>

## SSearchToggleButton::OnToggleButtonStateChanged

Source/Developer/ToolWidgets/Public/SSearchToggleButton.h, строка 51 · prototype

```
UE_API void SSearchToggleButton::OnToggleButtonStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970493)

<a id="sym-971191"></a>

## SSearchToggleButton::GetSearchBoxVisibility

Source/Developer/ToolWidgets/Public/SSearchToggleButton.h, строка 52 · prototype

```
UE_API EVisibility SSearchToggleButton::GetSearchBoxVisibility() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970495)

<a id="sym-971192"></a>

## FSegmentedProgressBarStyle::SetBusyColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 30 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetBusyColor(FSlateColor InColor)
```

Границы Ctags · строки 30–30

```
30 Записывает в BusyColor значение InColor
30 Возвращает *this
```

<a id="sym-971193"></a>

## FSegmentedProgressBarStyle::SetPendingColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 31 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetPendingColor(FSlateColor InColor)
```

Границы Ctags · строки 31–31

```
31 Записывает в PendingColor значение InColor
31 Возвращает *this
```

<a id="sym-971194"></a>

## FSegmentedProgressBarStyle::SetErrorColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 32 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetErrorColor(FSlateColor InColor)
```

Границы Ctags · строки 32–32

```
32 Записывает в ErrorColor значение InColor
32 Возвращает *this
```

<a id="sym-971195"></a>

## FSegmentedProgressBarStyle::SetCompleteColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 33 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetCompleteColor(FSlateColor InColor)
```

Границы Ctags · строки 33–33

```
33 Записывает в CompleteColor значение InColor
33 Возвращает *this
```

<a id="sym-971196"></a>

## FSegmentedProgressBarStyle::SetCanceledColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 34 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetCanceledColor(FSlateColor InColor)
```

Границы Ctags · строки 34–34

```
34 Записывает в CanceledColor значение InColor
34 Возвращает *this
```

<a id="sym-971197"></a>

## FSegmentedProgressBarStyle::SetSkippedColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 35 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetSkippedColor(FSlateColor InColor)
```

Границы Ctags · строки 35–35

```
35 Записывает в SkippedColor значение InColor
35 Возвращает *this
```

<a id="sym-971198"></a>

## FSegmentedProgressBarStyle::SetAllCompleteColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 36 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetAllCompleteColor(FSlateColor InColor)
```

Границы Ctags · строки 36–36

```
36 Записывает в AllCompleteColor значение InColor
36 Возвращает *this
```

<a id="sym-971199"></a>

## FSegmentedProgressBarStyle::SetFullCircleBrush

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 38 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetFullCircleBrush(const FSlateBrush * InBrush)
```

Границы Ctags · строки 38–38

```
38 Записывает в FullCircleBrush значение InBrush
38 Возвращает *this
```

<a id="sym-971200"></a>

## FSegmentedProgressBarStyle::SetOuterCircleBrush

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 39 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetOuterCircleBrush(const FSlateBrush * InBrush)
```

Границы Ctags · строки 39–39

```
39 Записывает в OuterCircleBrush значение InBrush
39 Возвращает *this
```

<a id="sym-971201"></a>

## FSegmentedProgressBarStyle::SetOuterCircleBusyBrush

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 40 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetOuterCircleBusyBrush(const FSlateBrush * InBrush)
```

Границы Ctags · строки 40–40

```
40 Записывает в OuterCircleBusyBrush значение InBrush
40 Возвращает *this
```

<a id="sym-971202"></a>

## FSegmentedProgressBarStyle::SetBadgeSuccessBrush

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 41 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetBadgeSuccessBrush(const FSlateBrush * InBrush)
```

Границы Ctags · строки 41–41

```
41 Записывает в BadgeSuccessBrush значение InBrush
41 Возвращает *this
```

<a id="sym-971203"></a>

## FSegmentedProgressBarStyle::SetBadgeErrorBrush

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 42 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetBadgeErrorBrush(const FSlateBrush * InBrush)
```

Границы Ctags · строки 42–42

```
42 Записывает в BadgeErrorBrush значение InBrush
42 Возвращает *this
```

<a id="sym-971204"></a>

## FSegmentedProgressBarStyle::SetBadgeAllCompleteBrush

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 43 · function

```
FSegmentedProgressBarStyle & FSegmentedProgressBarStyle::SetBadgeAllCompleteBrush(const FSlateBrush * InBrush)
```

Границы Ctags · строки 43–43

```
43 Записывает в BadgeAllCompleteBrush значение InBrush
43 Возвращает *this
```

<a id="sym-971205"></a>

## SSegmentedProgressBar::FSlot::FSlot

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 64 · function

```
SSegmentedProgressBar::FSlot::FSlot()
```

AST · строки 64–67

```
65 Инициализирует — : TSlotBase<FSlot>() , Image(nullptr)
67 Пустое тело функции.
```

<a id="sym-971206"></a>

## SSegmentedProgressBar::FSlot::SLATE_SLOT_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 69 · function

```
SSegmentedProgressBar::FSlot::SLATE_SLOT_BEGIN_ARGS(FSlot,TSlotBase<FSlot>)
```

Границы Ctags · строки 69–95

```
78 Вызывает TSlotBase<FSlot>::Construct(SlotOwner, MoveTemp(InArgs))
79 Если (InArgs._Image.IsSet())
81   Записывает в Image значение MoveTemp(InArgs._Image)
83 Если (InArgs._State.IsSet())
85   Записывает в State значение MoveTemp(InArgs._State)
87 Если (InArgs._ToolTipText.IsSet())
89   Записывает в ToolTipText значение MoveTemp(InArgs._ToolTipText)
91 Если (InArgs._LabelContent)
93   Записывает в LabelContent значение InArgs._LabelContent
```

<a id="sym-971207"></a>

## SSegmentedProgressBar::Slot

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 106 · function

```
FSlot::FSlotArguments SSegmentedProgressBar::Slot()
```

AST · строки 106–109

```
108 Возвращает FSlot::FSlotArguments(MakeUnique<FSlot>())
```

<a id="sym-971208"></a>

## SSegmentedProgressBar::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 111 · function

```
SSegmentedProgressBar::SLATE_BEGIN_ARGS(SSegmentedProgressBar)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-971209"></a>

## SSegmentedProgressBar::SLATE_SLOT_ARGUMENT

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 112 · prototype

```
SSegmentedProgressBar::SLATE_SLOT_ARGUMENT(FSlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-971210"></a>

## SSegmentedProgressBar::AddSlot

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 118 · function

```
FScopedWidgetSlotArguments SSegmentedProgressBar::AddSlot(bool bRebuildChildren=true)
```

Возвращает результат InsertSlot с аргументами INDEX_NONE, bRebuildChildren. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает InsertSlot(INDEX_NONE, bRebuildChildren)
```

<a id="sym-971211"></a>

## SSegmentedProgressBar::InsertSlot

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 123 · prototype

```
UE_API FScopedWidgetSlotArguments SSegmentedProgressBar::InsertSlot(int32 Index=INDEX_NONE,bool bRebuildChildren=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970496)

<a id="sym-971212"></a>

## SSegmentedProgressBar::GetSlot

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 125 · function

```
FSlot & SSegmentedProgressBar::GetSlot(int32 SlotIndex)
```

Возвращает результат индексирования Children значением SlotIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

Границы Ctags · строки 125–128

```
127 Возвращает Children[SlotIndex]
```

<a id="sym-971213"></a>

## SSegmentedProgressBar::GetSlot

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 130 · function

```
const FSlot & SSegmentedProgressBar::GetSlot(int32 SlotIndex) const
```

Возвращает результат индексирования Children значением SlotIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

Границы Ctags · строки 130–133

```
132 Возвращает Children[SlotIndex]
```

<a id="sym-971214"></a>

## SSegmentedProgressBar::NumSlots

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 135 · function

```
int32 SSegmentedProgressBar::NumSlots() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает Children.Num()
```

<a id="sym-971215"></a>

## SSegmentedProgressBar::ClearChildren

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 140 · function

```
void SSegmentedProgressBar::ClearChildren()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает Children.Empty()
```

<a id="sym-971216"></a>

## SSegmentedProgressBar::SSegmentedProgressBar

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 145 · function

```
SSegmentedProgressBar::SSegmentedProgressBar()
```

AST · строки 145–149

```
146 Инициализирует — : Children(this)
148 Записывает в bCanSupportFocus значение false
```

<a id="sym-971217"></a>

## SSegmentedProgressBar::Construct

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 153 · prototype

```
UE_API void SSegmentedProgressBar::Construct(const FArguments & Arguments)
```

[Разбор связанной реализации](symbols-0971.md#sym-970498)

<a id="sym-971218"></a>

## SSegmentedProgressBar::Tick

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 154 · prototype

```
UE_API void SSegmentedProgressBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0971.md#sym-970499)

<a id="sym-971219"></a>

## SSegmentedProgressBar::RebuildChildren

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 157 · prototype

```
void SSegmentedProgressBar::RebuildChildren()
```

[Разбор связанной реализации](symbols-0971.md#sym-970502)

<a id="sym-971220"></a>

## SSegmentedProgressBar::AddChildSeparatorBar

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 158 · prototype

```
void SSegmentedProgressBar::AddChildSeparatorBar(TSharedPtr<class SHorizontalBox> SlotBox,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970503)

<a id="sym-971221"></a>

## SSegmentedProgressBar::ConstructChild

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 159 · prototype

```
TSharedRef<SWidget> SSegmentedProgressBar::ConstructChild(const FSlot & Slot,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970504)

<a id="sym-971222"></a>

## SSegmentedProgressBar::CacheChildStates

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 161 · prototype

```
void SSegmentedProgressBar::CacheChildStates()
```

[Разбор связанной реализации](symbols-0971.md#sym-970500)

<a id="sym-971223"></a>

## SSegmentedProgressBar::GetChildState

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 162 · prototype

```
EState SSegmentedProgressBar::GetChildState(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970501)

<a id="sym-971224"></a>

## SSegmentedProgressBar::GetSeparatorBarColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 164 · prototype

```
FLinearColor SSegmentedProgressBar::GetSeparatorBarColor(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970505)

<a id="sym-971225"></a>

## SSegmentedProgressBar::GetCircleColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 165 · prototype

```
FSlateColor SSegmentedProgressBar::GetCircleColor(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970506)

<a id="sym-971226"></a>

## SSegmentedProgressBar::GetIconColor

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 166 · prototype

```
FSlateColor SSegmentedProgressBar::GetIconColor(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970507)

<a id="sym-971227"></a>

## SSegmentedProgressBar::GetFullCircleVisibility

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 167 · prototype

```
EVisibility SSegmentedProgressBar::GetFullCircleVisibility(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970508)

<a id="sym-971228"></a>

## SSegmentedProgressBar::GetOuterCircleVisibility

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 168 · prototype

```
EVisibility SSegmentedProgressBar::GetOuterCircleVisibility(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970510)

<a id="sym-971229"></a>

## SSegmentedProgressBar::GetProgressCircleVisibility

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 169 · prototype

```
EVisibility SSegmentedProgressBar::GetProgressCircleVisibility(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970511)

<a id="sym-971230"></a>

## SSegmentedProgressBar::GetOverlayVisibility

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 170 · prototype

```
EVisibility SSegmentedProgressBar::GetOverlayVisibility(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970512)

<a id="sym-971231"></a>

## SSegmentedProgressBar::GetOverlayIcon

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 171 · prototype

```
const FSlateBrush * SSegmentedProgressBar::GetOverlayIcon(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970513)

<a id="sym-971232"></a>

## SSegmentedProgressBar::GetProgressCircleTransform

Source/Developer/ToolWidgets/Public/SSegmentedProgressBar.h, строка 172 · prototype

```
TOptional<FSlateRenderTransform> SSegmentedProgressBar::GetProgressCircleTransform(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970509)

<a id="sym-971233"></a>

## SSegmentedTimelineView::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 29 · function

```
SSegmentedTimelineView::SLATE_BEGIN_ARGS(SSegmentedTimelineView)
```

AST · строки 29–32

```
30 Инициализирует — : _ViewRange(TRange<double>(0.0,10.0)) , _DesiredSize(FVector2f(100.f,20.f))
32 Пустое тело функции.
```

<a id="sym-971234"></a>

## SSegmentedTimelineView::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 34 · prototype

```
SSegmentedTimelineView::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View time range
```

<a id="sym-971235"></a>

## SSegmentedTimelineView::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 37 · prototype

```
SSegmentedTimelineView::SLATE_ATTRIBUTE(TSharedPtr<FSegmentData>,SegmentData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Existence Time Range
```

<a id="sym-971236"></a>

## SSegmentedTimelineView::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 40 · prototype

```
SSegmentedTimelineView::SLATE_ATTRIBUTE(FVector2f,DesiredSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Desired widget size
```

<a id="sym-971237"></a>

## SSegmentedTimelineView::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 43 · prototype

```
SSegmentedTimelineView::SLATE_ATTRIBUTE(FLinearColor,FillColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Fill Color
```

<a id="sym-971238"></a>

## SSegmentedTimelineView::SLATE_END_ARGS

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 45 · prototype

```
SSegmentedTimelineView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-971239"></a>

## SSegmentedTimelineView::ComputeDesiredSize

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 57 · prototype

```
UE_API FVector2D SSegmentedTimelineView::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970516)

Комментарий исходника

```
SWidget interface
```

<a id="sym-971240"></a>

## SSegmentedTimelineView::OnPaint

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 58 · prototype

```
UE_API int32 SSegmentedTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970515)

<a id="sym-971241"></a>

## SSegmentedTimelineView::PaintBlock

Source/Developer/ToolWidgets/Public/SSegmentedTimelineView.h, строка 60 · prototype

```
UE_API int32 SSegmentedTimelineView::PaintBlock(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970517)

<a id="sym-971242"></a>

## SSimpleButton::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SSimpleButton.h, строка 16 · function

```
SSimpleButton::SLATE_BEGIN_ARGS(SSimpleButton)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-971243"></a>

## SSimpleButton::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleButton.h, строка 19 · prototype

```
SSimpleButton::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text to display in the button.
```

<a id="sym-971244"></a>

## SSimpleButton::Construct

Source/Developer/ToolWidgets/Public/SSimpleButton.h, строка 29 · prototype

```
UE_API void SSimpleButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970518)

<a id="sym-971245"></a>

## SSimpleComboButton::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SSimpleComboButton.h, строка 18 · function

```
SSimpleComboButton::SLATE_BEGIN_ARGS(SSimpleComboButton)
```

AST · строки 18–21

```
19 Инициализирует — : _HasDownArrow(false) , _UsesSmallText(false)
21 Пустое тело функции.
```

<a id="sym-971246"></a>

## SSimpleComboButton::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleComboButton.h, строка 23 · prototype

```
SSimpleComboButton::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text to display in the button.
```

<a id="sym-971247"></a>

## SSimpleComboButton::Construct

Source/Developer/ToolWidgets/Public/SSimpleComboButton.h, строка 39 · prototype

```
UE_API void SSimpleComboButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970519)

<a id="sym-971248"></a>

## SSimpleComboButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Public/SSimpleComboButton.h, строка 42 · prototype

```
UE_API void SSimpleComboButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970520)

Комментарий исходника

```
~ Begin IActionButton
```

<a id="sym-971249"></a>

## SSimpleComboButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Public/SSimpleComboButton.h, строка 43 · prototype

```
UE_API void SSimpleComboButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

[Разбор связанной реализации](symbols-0971.md#sym-970521)

<a id="sym-971250"></a>

## SSimpleTimeSlider::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 20 · function

```
SSimpleTimeSlider::DECLARE_DELEGATE_OneParam(FOnRangeChanged,TRange<double>)
```

Границы Ctags · строки 20–35

```
35 Пустое тело функции.
```

<a id="sym-971251"></a>

## SSimpleTimeSlider::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 37 · prototype

```
SSimpleTimeSlider::SLATE_ATTRIBUTE(bool,MirrorLabels)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
If we should mirror the labels on the timeline
```

<a id="sym-971252"></a>

## SSimpleTimeSlider::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 43 · prototype

```
SSimpleTimeSlider::SLATE_ATTRIBUTE(TRange<double>,ViewRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
View time range
```

<a id="sym-971253"></a>

## SSimpleTimeSlider::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 46 · prototype

```
SSimpleTimeSlider::SLATE_ATTRIBUTE(TRange<double>,ClampRange)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Clamp time range
```

<a id="sym-971254"></a>

## SSimpleTimeSlider::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 49 · prototype

```
SSimpleTimeSlider::SLATE_ATTRIBUTE(bool,AllowZoom)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
If we are allowed to zoom
```

<a id="sym-971255"></a>

## SSimpleTimeSlider::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 52 · prototype

```
SSimpleTimeSlider::SLATE_ATTRIBUTE(bool,AllowPan)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
If we are allowed to pan
```

<a id="sym-971256"></a>

## SSimpleTimeSlider::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 55 · prototype

```
SSimpleTimeSlider::SLATE_ATTRIBUTE(float,CursorSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Cursor range for data like histogram graphs, etc.
```

<a id="sym-971257"></a>

## SSimpleTimeSlider::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 58 · prototype

```
SSimpleTimeSlider::SLATE_ATTRIBUTE(FLinearColor,ClampRangeHighlightColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Color overlay for active range
```

<a id="sym-971258"></a>

## SSimpleTimeSlider::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 61 · prototype

```
SSimpleTimeSlider::SLATE_ATTRIBUTE(float,ClampRangeHighlightSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Size of clamp range overlay 0.0 for none 1.0 for the height of the slider
```

<a id="sym-971259"></a>

## SSimpleTimeSlider::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 64 · prototype

```
SSimpleTimeSlider::SLATE_ARGUMENT(FVector2f,DesiredSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Widget desired size
```

<a id="sym-971260"></a>

## SSimpleTimeSlider::SLATE_EVENT

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 68 · prototype

```
SSimpleTimeSlider::SLATE_EVENT(FOnScrubPositionChanged,OnScrubPositionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the scrub position changes
```

<a id="sym-971261"></a>

## SSimpleTimeSlider::SLATE_EVENT

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 71 · prototype

```
SSimpleTimeSlider::SLATE_EVENT(FSimpleDelegate,OnBeginScrubberMovement)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called right before the scrubber begins to move
```

<a id="sym-971262"></a>

## SSimpleTimeSlider::SLATE_EVENT

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 74 · prototype

```
SSimpleTimeSlider::SLATE_EVENT(FSimpleDelegate,OnEndScrubberMovement)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called right after the scrubber handle is released by the user
```

<a id="sym-971263"></a>

## SSimpleTimeSlider::SLATE_EVENT

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 77 · prototype

```
SSimpleTimeSlider::SLATE_EVENT(FOnRangeChanged,OnViewRangeChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the view range changes
```

<a id="sym-971264"></a>

## SSimpleTimeSlider::SLATE_EVENT

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 80 · prototype

```
SSimpleTimeSlider::SLATE_EVENT(FOnFormatTickLabel,OnFormatTickLabel)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Optional callback to format tick labels. If unbound, default "%.2f" / "%.3f" formatting is used.
```

<a id="sym-971265"></a>

## SSimpleTimeSlider::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 83 · prototype

```
SSimpleTimeSlider::SLATE_ARGUMENT(TOptional<uint32>,MinPixelsPerDisplayTick)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Minimum pixels between each minor tick mark. Larger values produce sparser ticks and labels. If unset, falls back to the default in ScrubConstants.
```

<a id="sym-971266"></a>

## SSimpleTimeSlider::SLATE_END_ARGS

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 85 · prototype

```
SSimpleTimeSlider::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-971267"></a>

## SSimpleTimeSlider::GetTimeRange

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 95 · function

```
TRange<double> SSimpleTimeSlider::GetTimeRange()
```

Возвращает результат ViewRange.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает ViewRange.Get()
```

<a id="sym-971268"></a>

## SSimpleTimeSlider::SetTimeRange

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 96 · prototype

```
UE_API void SSimpleTimeSlider::SetTimeRange(double MinValue,double MaxValue)
```

[Разбор связанной реализации](symbols-0971.md#sym-970534)

<a id="sym-971269"></a>

## SSimpleTimeSlider::SetClampRange

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 97 · prototype

```
UE_API void SSimpleTimeSlider::SetClampRange(double MinValue,double MaxValue)
```

[Разбор связанной реализации](symbols-0971.md#sym-970535)

<a id="sym-971270"></a>

## SSimpleTimeSlider::IsPanning

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 98 · function

```
bool SSimpleTimeSlider::IsPanning()
```

AST · строки 98–98

```
98 Возвращает bPanning
```

<a id="sym-971271"></a>

## SSimpleTimeSlider::FScrubRangeToScreen::FScrubRangeToScreen

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 109 · function

```
SSimpleTimeSlider::FScrubRangeToScreen::FScrubRangeToScreen(TRange<double> InViewInput,const UE::Slate::FDeprecateVector2DParameter & InWidgetSize)
```

AST · строки 109–116

```
111 Записывает в WidgetSize значение InWidgetSize
113 Записывает в ViewInput значение InViewInput
114 Записывает в ViewInputRange значение ViewInput.Size<double>()
115 Записывает в PixelsPerInput значение ViewInputRange > 0.0 ? static_cast<float>(static_cast<double>(WidgetSize.X) / ViewInputRange) : 0.f
```

<a id="sym-971272"></a>

## SSimpleTimeSlider::FScrubRangeToScreen::LocalXToInput

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 119 · function

```
double SSimpleTimeSlider::FScrubRangeToScreen::LocalXToInput(const float ScreenX) const
```

AST · строки 119–123

```
121 Объявляет — const float LocalX = ScreenX;
122 Возвращает static_cast<double>(LocalX/PixelsPerInput) + ViewInput.GetLowerBoundValue()
```

<a id="sym-971273"></a>

## SSimpleTimeSlider::FScrubRangeToScreen::InputToLocalX

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 126 · function

```
float SSimpleTimeSlider::FScrubRangeToScreen::InputToLocalX(const double Input) const
```

AST · строки 126–129

```
128 Возвращает static_cast<float>(Input - ViewInput.GetLowerBoundValue()) * PixelsPerInput
```

<a id="sym-971274"></a>

## SSimpleTimeSlider::ComputeDesiredSize

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 157 · prototype

```
UE_API FVector2D SSimpleTimeSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970524)

Комментарий исходника

```
SWidget interface
```

<a id="sym-971275"></a>

## SSimpleTimeSlider::OnPaint

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 158 · prototype

```
UE_API int32 SSimpleTimeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970523)

<a id="sym-971276"></a>

## SSimpleTimeSlider::OnPreviewMouseButtonDown

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 159 · prototype

```
UE_API FReply SSimpleTimeSlider::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970529)

<a id="sym-971277"></a>

## SSimpleTimeSlider::OnMouseButtonUp

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 160 · prototype

```
UE_API FReply SSimpleTimeSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970530)

<a id="sym-971278"></a>

## SSimpleTimeSlider::OnMouseMove

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 161 · prototype

```
UE_API FReply SSimpleTimeSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970532)

<a id="sym-971279"></a>

## SSimpleTimeSlider::OnMouseWheel

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 162 · prototype

```
UE_API FReply SSimpleTimeSlider::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970536)

<a id="sym-971280"></a>

## SSimpleTimeSlider::OnPaintTimeSlider

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 164 · prototype

```
UE_API int32 SSimpleTimeSlider::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970528)

<a id="sym-971281"></a>

## SSimpleTimeSlider::DrawTicks

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 173 · prototype

```
UE_API void SSimpleTimeSlider::DrawTicks(FSlateWindowElementList & OutDrawElements,const FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970527)

Комментарий исходника

```
Draws time tick marks

@param OutDrawElements	List to add draw elements to
@param RangeToScreen		Time range to screen space converter
@param InArgs			Parameters for drawing the tick lines
```

<a id="sym-971282"></a>

## SSimpleTimeSlider::GetTimeAtCursorPosition

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 175 · prototype

```
UE_API double SSimpleTimeSlider::GetTimeAtCursorPosition(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970531)

<a id="sym-971283"></a>

## SSimpleTimeSlider::CommitScrubPosition

Source/Developer/ToolWidgets/Public/SSimpleTimeSlider.h, строка 183 · prototype

```
UE_API void SSimpleTimeSlider::CommitScrubPosition(double NewValue,bool bIsScrubbing)
```

[Разбор связанной реализации](symbols-0971.md#sym-970533)

Комментарий исходника

```
Call this method when the user's interaction has changed the scrub position

@param NewValue				Value resulting from the user's interaction
@param bIsScrubbing			True if done via scrubbing, false if just releasing scrubbing
```

<a id="sym-971284"></a>

## SWarningOrErrorBox::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SWarningOrErrorBox.h, строка 19 · function

```
SWarningOrErrorBox::SLATE_BEGIN_ARGS(SWarningOrErrorBox)
```

AST · строки 19–27

```
20 Инициализирует — : _MessageStyle(EMessageStyle::Warning) , _Padding(16.0f) , _IconSize(24,24) , _AutoWrapText(true) , _ContentHAlign(EHorizontalAlignment::HAlign_Right) , _ContentVAlign(EVerticalAlignment::VAlign_Center) , _Content()
27 Пустое тело функции.
```

<a id="sym-971285"></a>

## SWarningOrErrorBox::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Public/SWarningOrErrorBox.h, строка 28 · prototype

```
SWarningOrErrorBox::SLATE_ATTRIBUTE(FText,Message)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-971286"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStatusBarDrawerTargetHeightChanged,float)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStatusBarDrawerTargetHeightChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-971287"></a>

## FOpenDrawerData::IsValid

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 26 · function

```
bool FOpenDrawerData::IsValid() const
```

AST · строки 26–29

```
28 Возвращает !DrawerId.IsNone()
```

<a id="sym-971288"></a>

## FOpenDrawerData::operator ==

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 31 · function

```
bool FOpenDrawerData::operator ==(const FName InDrawerId) const
```

Результат определяет оператор == для левого операнда DrawerId и правого операнда InDrawerId.

AST · строки 31–34

```
33 Возвращает DrawerId == InDrawerId
```

<a id="sym-971289"></a>

## SWidgetDrawer::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 39 · function

```
SWidgetDrawer::SLATE_BEGIN_ARGS(SWidgetDrawer)
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-971290"></a>

## SWidgetDrawer::~SWidgetDrawer

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 44 · prototype

```
UE_API SWidgetDrawer::~SWidgetDrawer()
```

[Разбор связанной реализации](symbols-0971.md#sym-970559)

<a id="sym-971291"></a>

## SWidgetDrawer::Construct

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 50 · prototype

```
UE_API void SWidgetDrawer::Construct(const FArguments & InArgs,FName InStatusBarName)
```

[Разбор связанной реализации](symbols-0971.md#sym-970560)

Комментарий исходника

```
@param InArgs
@param InStatusBarName Unique ID used to for writing to config file. Config file saves target drawer height.
```

<a id="sym-971292"></a>

## SWidgetDrawer::SupportsKeyboardFocus

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 52 · function

```
bool SWidgetDrawer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-971293"></a>

## SWidgetDrawer::RegisterDrawer

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 58 · prototype

```
UE_API void SWidgetDrawer::RegisterDrawer(FWidgetDrawerConfig && Drawer,int32 SlotIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0971.md#sym-970571)

Комментарий исходника

```
Registers a new drawer with this status bar. Registering will add a button to open and close the drawer
```

<a id="sym-971294"></a>

## SWidgetDrawer::UnregisterDrawer

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 66 · prototype

```
UE_API void SWidgetDrawer::UnregisterDrawer(FName DrawerId)
```

[Разбор связанной реализации](symbols-0971.md#sym-970573)

Комментарий исходника

```
Unregisters drawer with the given DrawerId.
This will dismiss the drawer immediately if its opened, and destroy the status bar widget that opens/closes the drawer

@param DrawerId name of the registered drawer to unregister
```

<a id="sym-971295"></a>

## SWidgetDrawer::OpenDrawer

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 73 · prototype

```
UE_API void SWidgetDrawer::OpenDrawer(const FName DrawerId)
```

[Разбор связанной реализации](symbols-0971.md#sym-970574)

Комментарий исходника

```
Opens a drawer

@param DrawerId Name of the registered drawer to open
```

<a id="sym-971296"></a>

## SWidgetDrawer::DismissDrawer

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 81 · prototype

```
UE_API bool SWidgetDrawer::DismissDrawer(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970576)

Комментарий исходника

```
Dismisses an open drawer with an animation.  The drawer contents are removed once the animation is complete

@param NewlyFocusedWidget Optional widget to focus 
@return true if any open drawer was dismissed
```

<a id="sym-971297"></a>

## SWidgetDrawer::CloseDrawerImmediately

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 87 · prototype

```
UE_API void SWidgetDrawer::CloseDrawerImmediately(FName DrawerId=NAME_None)
```

[Разбор связанной реализации](symbols-0971.md#sym-970577)

Комментарий исходника

```
Closes a drawer immediately with no closing animation. Needed for when UI is shutting down or to prevent conflicts where a drawer is open in two places at once. 
@param DrawerId The name of the drawer to close. If no name is specified all drawers are closed immediately
```

<a id="sym-971298"></a>

## SWidgetDrawer::IsDrawerOpened

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 90 · prototype

```
UE_API bool SWidgetDrawer::IsDrawerOpened(const FName DrawerId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970565)

Комментарий исходника

```
Is a specific registered drawer currently open
```

<a id="sym-971299"></a>

## SWidgetDrawer::IsAnyOtherDrawerOpened

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 93 · prototype

```
UE_API bool SWidgetDrawer::IsAnyOtherDrawerOpened(const FName DrawerId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970566)

Комментарий исходника

```
Is any drawer other than the one specified by DrawerId opened
```

<a id="sym-971300"></a>

## SWidgetDrawer::GetDrawerName

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 95 · function

```
FName SWidgetDrawer::GetDrawerName() const
```

AST · строки 95–95

```
95 Возвращает DrawerName
```

<a id="sym-971301"></a>

## SWidgetDrawer::GetSerializableName

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 96 · prototype

```
UE_API FString SWidgetDrawer::GetSerializableName() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970567)

<a id="sym-971302"></a>

## SWidgetDrawer::OnGlobalFocusChanging

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 101 · prototype

```
UE_API void SWidgetDrawer::OnGlobalFocusChanging(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970561)

Комментарий исходника

```
Called when global focus changes which is used to determine if we should close an opened content browser drawer
```

<a id="sym-971303"></a>

## SWidgetDrawer::OnActiveTabChanged

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 103 · prototype

```
UE_API void SWidgetDrawer::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-0971.md#sym-970562)

Комментарий исходника

```
Called when active tab changes which is used to determine if we should close an opened content browser drawer
```

<a id="sym-971304"></a>

## SWidgetDrawer::OnDrawerHeightChanged

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 104 · prototype

```
UE_API void SWidgetDrawer::OnDrawerHeightChanged(float TargetHeight)
```

[Разбор связанной реализации](symbols-0971.md#sym-970569)

<a id="sym-971305"></a>

## SWidgetDrawer::MakeStatusBarDrawerButton

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 106 · prototype

```
UE_API TSharedRef<SWidget> SWidgetDrawer::MakeStatusBarDrawerButton(const FWidgetDrawerConfig & Drawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970563)

<a id="sym-971306"></a>

## SWidgetDrawer::OnDrawerButtonClicked

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 108 · prototype

```
UE_API FReply SWidgetDrawer::OnDrawerButtonClicked(const FName DrawerId)
```

[Разбор связанной реализации](symbols-0971.md#sym-970568)

<a id="sym-971307"></a>

## SWidgetDrawer::CloseDrawerImmediatelyInternal

Source/Developer/ToolWidgets/Public/SWidgetDrawer.h, строка 110 · prototype

```
UE_API void SWidgetDrawer::CloseDrawerImmediatelyInternal(const FOpenDrawerData & Data)
```

[Разбор связанной реализации](symbols-0971.md#sym-970570)

<a id="sym-971308"></a>

## ISidebarDrawerContent::~ISidebarDrawerContent

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 15 · prototype

```
ISidebarDrawerContent::~ISidebarDrawerContent()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971309"></a>

## ISidebarDrawerContent::GetUniqueId

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 18 · prototype

```
FName ISidebarDrawerContent::GetUniqueId() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-971310"></a>

## ISidebarDrawerContent::GetSectionId

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 21 · prototype

```
FName ISidebarDrawerContent::GetSectionId() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-971311"></a>

## ISidebarDrawerContent::GetSectionDisplayText

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 24 · prototype

```
FText ISidebarDrawerContent::GetSectionDisplayText() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-971312"></a>

## ISidebarDrawerContent::ShouldShowSection

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 27 · function

```
bool ISidebarDrawerContent::ShouldShowSection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-971313"></a>

## ISidebarDrawerContent::GetSectionFillHeight

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 30 · function

```
TOptional<float> ISidebarDrawerContent::GetSectionFillHeight() const
```

AST · строки 30–30

```
30 Возвращает 1.f
```

<a id="sym-971314"></a>

## ISidebarDrawerContent::GetSortOrder

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 33 · function

```
int32 ISidebarDrawerContent::GetSortOrder() const
```

AST · строки 33–33

```
33 Возвращает 0
```

<a id="sym-971315"></a>

## ISidebarDrawerContent::CreateContentWidget

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 36 · prototype

```
TSharedRef<SWidget> ISidebarDrawerContent::CreateContentWidget()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-971316"></a>

## ISidebarDrawerContent::OnDrawerOpenClose

Source/Developer/ToolWidgets/Public/Sidebar/ISidebarDrawerContent.h, строка 39 · function

```
void ISidebarDrawerContent::OnDrawerOpenClose(const bool bOpen)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-971317"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 45 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSidebarStateChanged,const FSidebarState &)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSidebarStateChanged,const FSidebarState &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-971318"></a>

## SSidebar::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 61 · function

```
SSidebar::SLATE_BEGIN_ARGS(SSidebar)
```

AST · строки 61–66

```
62 Инициализирует — : _HideWhenAllDocked(false) , _AlwaysUseMaxButtonSize(false) , _DisablePin(false) , _DisableDock(false)
66 Пустое тело функции.
```

<a id="sym-971319"></a>

## SSidebar::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 68 · prototype

```
SSidebar::SLATE_ARGUMENT(ESidebarTabLocation,TabLocation)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The direction that a tab drawer opens relative to the location of the sidebar.
```

<a id="sym-971320"></a>

## SSidebar::Construct

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 94 · prototype

```
UE_API void SSidebar::Construct(const FArguments & InArgs,const TSharedRef<SSidebarContainer> & InContainerWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970579)

Комментарий исходника

```
Constructs the sidebar widget.

@param InArgs Widget construction arguments
@param InContainerWidget Container widget used to manage the drawer sidebar widgets
@param InDockLocation Parent widget that will contain the drawer content widget when docked
```

<a id="sym-971321"></a>

## SSidebar::RegisterDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 103 · prototype

```
UE_API bool SSidebar::RegisterDrawer(FSidebarDrawerConfig && InDrawerConfig)
```

[Разбор связанной реализации](symbols-0971.md#sym-970580)

Комментарий исходника

```
Registers and displays a new drawer in the sidebar.

@param InDrawerConfig Configuration info for the new drawer

@return True if the new drawer registration was successful.
```

<a id="sym-971322"></a>

## SSidebar::UnregisterDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 112 · prototype

```
UE_API bool SSidebar::UnregisterDrawer(const FName InDrawerId)
```

[Разбор связанной реализации](symbols-0971.md#sym-970582)

Комментарий исходника

```
Unregisters and removes a drawer from the sidebar.

@param InDrawerId Unique drawer Id to unregister

@return True if the drawer removal was successful.
```

<a id="sym-971323"></a>

## SSidebar::ContainsDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 121 · prototype

```
UE_API bool SSidebar::ContainsDrawer(const FName InDrawerId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970584)

Комментарий исходника

```
Checks if a drawer exists in the sidebar.

@param InDrawerId Unique drawer Id to check exists

@return True if the sidebar contains a drawer with the specified Id.
```

<a id="sym-971324"></a>

## SSidebar::GetDrawerCount

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 124 · prototype

```
UE_API int32 SSidebar::GetDrawerCount() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970585)

Комментарий исходника

```
@return The number of drawers that exist in the sidebar.
```

<a id="sym-971325"></a>

## SSidebar::RegisterDrawerSection

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 134 · prototype

```
UE_API bool SSidebar::RegisterDrawerSection(const FName InDrawerId,const TSharedPtr<ISidebarDrawerContent> & InSection)
```

[Разбор связанной реализации](symbols-0971.md#sym-970589)

Комментарий исходника

```
Registers and displays a new drawer section in the sidebar.

@param InDrawerId Unique drawer Id to register
@param InSection Drawer content interface for the section

@return True if the new drawer section registration was successful.
```

<a id="sym-971326"></a>

## SSidebar::UnregisterDrawerSection

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 144 · prototype

```
UE_API bool SSidebar::UnregisterDrawerSection(const FName InDrawerId,const FName InSectionId)
```

[Разбор связанной реализации](symbols-0971.md#sym-970590)

Комментарий исходника

```
Unregisters and removes a drawer section from the sidebar.

@param InDrawerId Unique drawer Id that contains the section to unregister
@param InSectionId Unique drawer section Id to unregister

@return True if the drawer removal was successful.
```

<a id="sym-971327"></a>

## SSidebar::ContainsDrawerSection

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 154 · prototype

```
UE_API bool SSidebar::ContainsDrawerSection(const FName InDrawerId,const FName InSectionId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970616)

Комментарий исходника

```
Checks if a drawer section exists within a sidebar drawer.

@param InDrawerId Unique Id of the drawer to look for the section in
@param InSectionId Unique drawer section Id to check exists

@return True if the sidebar contains a drawer with the specified Id.
```

<a id="sym-971328"></a>

## SSidebar::TryOpenDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 163 · prototype

```
UE_API bool SSidebar::TryOpenDrawer(const FName InDrawerId)
```

[Разбор связанной реализации](symbols-0971.md#sym-970591)

Комментарий исходника

```
Attempt to open a specific drawer in the sidebar.

@param InDrawerId Unique Id of the drawer to attempt to open

@return True if the drawer exists in this sidebar and was opened.
```

<a id="sym-971329"></a>

## SSidebar::CloseAllDrawers

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 166 · prototype

```
UE_API void SSidebar::CloseAllDrawers(const bool bInAnimate=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970592)

Комментарий исходника

```
Closes any drawers that are open.
```

<a id="sym-971330"></a>

## SSidebar::HasDrawerOpened

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 169 · prototype

```
UE_API bool SSidebar::HasDrawerOpened() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970603)

Комментарий исходника

```
@return True if the sidebar has any drawer that is opened.
```

<a id="sym-971331"></a>

## SSidebar::IsDrawerOpened

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 178 · prototype

```
UE_API bool SSidebar::IsDrawerOpened(const FName InDrawerId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970604)

Комментарий исходника

```
Checks if a drawer is opened.

@param InDrawerId Unique Id of the drawer to check

@return True if the specified drawer is currently opened.
```

<a id="sym-971332"></a>

## SSidebar::GetOpenedDrawerId

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 181 · prototype

```
UE_API FName SSidebar::GetOpenedDrawerId() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970605)

Комментарий исходника

```
@return The unique drawer Id that is currently open.
```

<a id="sym-971333"></a>

## SSidebar::HasDrawerPinned

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 184 · prototype

```
UE_API bool SSidebar::HasDrawerPinned() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970606)

Комментарий исходника

```
@return True if the sidebar has any drawer that is pinned.
```

<a id="sym-971334"></a>

## SSidebar::IsDrawerPinned

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 193 · prototype

```
UE_API bool SSidebar::IsDrawerPinned(const FName InDrawerId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970607)

Комментарий исходника

```
Checks if a drawer is pinned.

@param InDrawerId Unique Id of the drawer to check

@return True if the specified drawer is currently pinned.
```

<a id="sym-971335"></a>

## SSidebar::GetPinnedDrawerIds

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 196 · prototype

```
UE_API TSet<FName> SSidebar::GetPinnedDrawerIds() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970608)

Комментарий исходника

```
@return List of drawer Ids that are pinned.
```

<a id="sym-971336"></a>

## SSidebar::SetDrawerPinned

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 204 · prototype

```
UE_API void SSidebar::SetDrawerPinned(const FName InDrawerId,const bool bInIsPinned)
```

[Разбор связанной реализации](symbols-0971.md#sym-970609)

Комментарий исходника

```
Pins a drawer so it stays open even when focus is lost.

@param InDrawerId Unique Id of the drawer to pin
@param bInIsPinned New pin state to set
```

<a id="sym-971337"></a>

## SSidebar::HasDrawerDocked

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 207 · prototype

```
UE_API bool SSidebar::HasDrawerDocked() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970610)

Комментарий исходника

```
@return True if the sidebar has any drawer that is docked.
```

<a id="sym-971338"></a>

## SSidebar::IsDrawerDocked

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 210 · prototype

```
UE_API bool SSidebar::IsDrawerDocked(const FName InDrawerId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970611)

Комментарий исходника

```
@return True if the specified drawer Id is docked.
```

<a id="sym-971339"></a>

## SSidebar::GetDockedDrawerIds

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 213 · prototype

```
UE_API TSet<FName> SSidebar::GetDockedDrawerIds() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970612)

Комментарий исходника

```
@return List of drawer Ids that are docked.
```

<a id="sym-971340"></a>

## SSidebar::SetDrawerDocked

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 221 · prototype

```
UE_API void SSidebar::SetDrawerDocked(const FName InDrawerId,const bool bInIsDocked)
```

[Разбор связанной реализации](symbols-0971.md#sym-970613)

Комментарий исходника

```
Docks a drawer so it embeds itself into the content.

@param InDrawerId Unique Id of the drawer to dock
@param bInIsDocked New dock state to set
```

<a id="sym-971341"></a>

## SSidebar::UndockAllDrawers

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 224 · prototype

```
UE_API void SSidebar::UndockAllDrawers()
```

[Разбор связанной реализации](symbols-0971.md#sym-970614)

Комментарий исходника

```
Undocks any drawers that are docked.
```

<a id="sym-971342"></a>

## SSidebar::UnpinAllDrawers

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 227 · prototype

```
UE_API void SSidebar::UnpinAllDrawers()
```

[Разбор связанной реализации](symbols-0971.md#sym-970615)

Комментарий исходника

```
Unpins any drawers that are pinned.
```

<a id="sym-971343"></a>

## SSidebar::IsHorizontal

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 230 · prototype

```
UE_API bool SSidebar::IsHorizontal() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970617)

Комментарий исходника

```
@return True if the sidebar is set to animate horizontally.
```

<a id="sym-971344"></a>

## SSidebar::IsVertical

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 233 · prototype

```
UE_API bool SSidebar::IsVertical() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970618)

Комментарий исходника

```
@return True if the sidebar is set to animate vertically.
```

<a id="sym-971345"></a>

## SSidebar::GetState

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 236 · prototype

```
UE_API FSidebarState SSidebar::GetState() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970619)

Комментарий исходника

```
@return The current state of the sidebar to save/restore.
```

<a id="sym-971346"></a>

## SSidebar::GetTabLocation

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 239 · prototype

```
UE_API ESidebarTabLocation SSidebar::GetTabLocation() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970620)

Комментарий исходника

```
@return The location of the sidebar (left, right, top, bottom).
```

<a id="sym-971347"></a>

## SSidebar::GetMainContent

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 241 · prototype

```
UE_API TSharedRef<SWidget> SSidebar::GetMainContent() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970621)

<a id="sym-971348"></a>

## SSidebar::RebuildDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 244 · prototype

```
UE_API void SSidebar::RebuildDrawer(const FName InDrawerId,const bool bInOnlyIfOpen=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970622)

Комментарий исходника

```
Rebuilds a drawer's content (unless it has been overriden).
```

<a id="sym-971349"></a>

## SSidebar::GetSidebarVisibility

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 247 · prototype

```
EVisibility SSidebar::GetSidebarVisibility() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970586)

<a id="sym-971350"></a>

## SSidebar::RecreateDrawerWidgets

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 249 · prototype

```
void SSidebar::RecreateDrawerWidgets()
```

[Разбор связанной реализации](symbols-0971.md#sym-970587)

<a id="sym-971351"></a>

## SSidebar::OnTabDrawerButtonPressed

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 251 · prototype

```
UE_API void SSidebar::OnTabDrawerButtonPressed(const TSharedRef<FSidebarDrawer> & InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970593)

<a id="sym-971352"></a>

## SSidebar::OnDrawerTabPinToggled

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 252 · prototype

```
UE_API void SSidebar::OnDrawerTabPinToggled(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bIsPinned)
```

[Разбор связанной реализации](symbols-0971.md#sym-970594)

<a id="sym-971353"></a>

## SSidebar::OnDrawerTabDockToggled

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 253 · prototype

```
UE_API void SSidebar::OnDrawerTabDockToggled(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bIsDocked)
```

[Разбор связанной реализации](symbols-0971.md#sym-970595)

<a id="sym-971354"></a>

## SSidebar::OnGetTabDrawerContextMenuWidget

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 255 · prototype

```
UE_API TSharedRef<SWidget> SSidebar::OnGetTabDrawerContextMenuWidget(TSharedRef<FSidebarDrawer> InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970596)

<a id="sym-971355"></a>

## SSidebar::BuildOptionsMenu

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 256 · prototype

```
UE_API void SSidebar::BuildOptionsMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-0971.md#sym-970597)

<a id="sym-971356"></a>

## SSidebar::RemoveDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 259 · prototype

```
UE_API void SSidebar::RemoveDrawer(const TSharedRef<FSidebarDrawer> & InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970598)

Комментарий исходника

```
Removes a single drawer for a specified tab from this sidebar. Removal is done instantly not waiting for any close animation.
```

<a id="sym-971357"></a>

## SSidebar::RemoveAllDrawers

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 262 · prototype

```
UE_API void SSidebar::RemoveAllDrawers()
```

[Разбор связанной реализации](symbols-0971.md#sym-970600)

Комментарий исходника

```
Removes all drawers instantly (including drawers for pinned tabs).
```

<a id="sym-971358"></a>

## SSidebar::FindDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 264 · prototype

```
UE_API TSharedPtr<FSidebarDrawer> SSidebar::FindDrawer(const FName InDrawerId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970601)

<a id="sym-971359"></a>

## SSidebar::SetWidgetDrawerSize

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 266 · prototype

```
UE_API void SSidebar::SetWidgetDrawerSize(const TSharedRef<FSidebarDrawer> & InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970624)

<a id="sym-971360"></a>

## SSidebar::AreAllDrawersDocked

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 268 · prototype

```
UE_API bool SSidebar::AreAllDrawersDocked() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970625)

<a id="sym-971361"></a>

## SSidebar::GetAllDrawers

Source/Developer/ToolWidgets/Public/Sidebar/SSidebar.h, строка 270 · prototype

```
UE_API const TArray<TSharedRef<FSidebarDrawer>> & SSidebar::GetAllDrawers() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970623)

<a id="sym-971362"></a>

## SSidebarContainer::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 24 · function

```
SSidebarContainer::SLATE_BEGIN_ARGS(SSidebarContainer)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-971363"></a>

## SSidebarContainer::SLATE_END_ARGS

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 26 · prototype

```
SSidebarContainer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-971364"></a>

## SSidebarContainer::RebuildSidebar

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 30 · prototype

```
UE_API void SSidebarContainer::RebuildSidebar(const TSharedRef<SSidebar> & InSidebarWidget,const FSidebarState & InState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970679)

<a id="sym-971365"></a>

## SSidebarContainer::GetContentSlotSize

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 32 · prototype

```
UE_API float SSidebarContainer::GetContentSlotSize() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970694)

<a id="sym-971366"></a>

## SSidebarContainer::GetSidebarSlotSize

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 33 · prototype

```
UE_API float SSidebarContainer::GetSidebarSlotSize() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970695)

<a id="sym-971367"></a>

## SSidebarContainer::GetSplitterOrientation

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 35 · prototype

```
UE_API EOrientation SSidebarContainer::GetSplitterOrientation() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970698)

<a id="sym-971368"></a>

## SSidebarContainer::GetTabLocation

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 36 · prototype

```
UE_API ESidebarTabLocation SSidebarContainer::GetTabLocation() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970699)

<a id="sym-971369"></a>

## SSidebarContainer::GetCurrentDrawerSize

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 37 · prototype

```
UE_API float SSidebarContainer::GetCurrentDrawerSize() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970700)

<a id="sym-971370"></a>

## SSidebarContainer::GetOverlaySize

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 38 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult SSidebarContainer::GetOverlaySize() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970701)

<a id="sym-971371"></a>

## SSidebarContainer::CloseAllDrawerWidgets

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 40 · prototype

```
UE_API void SSidebarContainer::CloseAllDrawerWidgets(const bool bInAnimate)
```

[Разбор связанной реализации](symbols-0971.md#sym-970704)

<a id="sym-971372"></a>

## SSidebarContainer::SummonPinnedTabIfNothingOpened

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 43 · prototype

```
UE_API void SSidebarContainer::SummonPinnedTabIfNothingOpened()
```

[Разбор связанной реализации](symbols-0971.md#sym-970711)

Комментарий исходника

```
Reopens the pinned tab only if there are no other open drawers. This should be used to bring pinned tabs back after other tabs lose focus/are closed.
```

<a id="sym-971373"></a>

## SSidebarContainer::UpdateDrawerTabAppearance

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 46 · prototype

```
UE_API void SSidebarContainer::UpdateDrawerTabAppearance()
```

[Разбор связанной реализации](symbols-0971.md#sym-970712)

Комментарий исходника

```
Updates the appearance of drawer tabs.
```

<a id="sym-971374"></a>

## SSidebarContainer::GetOpenedDrawerId

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 48 · prototype

```
UE_API FName SSidebarContainer::GetOpenedDrawerId() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970717)

<a id="sym-971375"></a>

## SSidebarContainer::Reconstruct

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 51 · prototype

```
UE_API void SSidebarContainer::Reconstruct(const FSidebarState & InState=FSidebarState ())
```

[Разбор связанной реализации](symbols-0971.md#sym-970680)

<a id="sym-971376"></a>

## SSidebarContainer::ConstructBoxPanel

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 53 · prototype

```
UE_API TSharedRef<SWidget> SSidebarContainer::ConstructBoxPanel(const FSidebarState & InState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970681)

<a id="sym-971377"></a>

## SSidebarContainer::ConstructSplitterPanel

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 54 · prototype

```
UE_API void SSidebarContainer::ConstructSplitterPanel(const FSidebarState & InState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970686)

<a id="sym-971378"></a>

## SSidebarContainer::CalculateSlotMargin

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 56 · prototype

```
UE_API FMargin SSidebarContainer::CalculateSlotMargin() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970707)

<a id="sym-971379"></a>

## SSidebarContainer::CreateDrawerWidget

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 58 · prototype

```
UE_API void SSidebarContainer::CreateDrawerWidget(const TSharedRef<FSidebarDrawer> & InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970708)

<a id="sym-971380"></a>

## SSidebarContainer::GetSidebarDrawerContent

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 60 · prototype

```
UE_API TSharedRef<SWidget> SSidebarContainer::GetSidebarDrawerContent(const TSharedRef<FSidebarDrawer> & InDrawer) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970690)

<a id="sym-971381"></a>

## SSidebarContainer::AddDrawerOverlaySlot

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 62 · prototype

```
UE_API bool SSidebarContainer::AddDrawerOverlaySlot(const TSharedRef<FSidebarDrawer> & InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970702)

<a id="sym-971382"></a>

## SSidebarContainer::RemoveDrawerOverlaySlot

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 63 · prototype

```
UE_API bool SSidebarContainer::RemoveDrawerOverlaySlot(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bInAnimate)
```

[Разбор связанной реализации](symbols-0971.md#sym-970703)

<a id="sym-971383"></a>

## SSidebarContainer::AddContentDockSlot

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 65 · prototype

```
UE_API void SSidebarContainer::AddContentDockSlot()
```

[Разбор связанной реализации](symbols-0971.md#sym-970687)

<a id="sym-971384"></a>

## SSidebarContainer::RemoveContentDockSlot

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 66 · prototype

```
UE_API void SSidebarContainer::RemoveContentDockSlot()
```

[Разбор связанной реализации](symbols-0971.md#sym-970689)

<a id="sym-971385"></a>

## SSidebarContainer::AddSidebarDockSlot

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 68 · prototype

```
UE_API void SSidebarContainer::AddSidebarDockSlot(const FName InDockDrawerId)
```

[Разбор связанной реализации](symbols-0971.md#sym-970691)

<a id="sym-971386"></a>

## SSidebarContainer::RemoveSidebarDockSlot

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 69 · prototype

```
UE_API void SSidebarContainer::RemoveSidebarDockSlot()
```

[Разбор связанной реализации](symbols-0971.md#sym-970693)

<a id="sym-971387"></a>

## SSidebarContainer::OnTabDrawerFocusLost

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 71 · prototype

```
UE_API void SSidebarContainer::OnTabDrawerFocusLost(const TSharedRef<SSidebarDrawer> & InDrawerWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970720)

<a id="sym-971388"></a>

## SSidebarContainer::OnOpenAnimationFinish

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 72 · prototype

```
UE_API void SSidebarContainer::OnOpenAnimationFinish(const TSharedRef<SSidebarDrawer> & InDrawerWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970721)

<a id="sym-971389"></a>

## SSidebarContainer::OnCloseAnimationFinish

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 73 · prototype

```
UE_API void SSidebarContainer::OnCloseAnimationFinish(const TSharedRef<SSidebarDrawer> & InDrawerWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970722)

<a id="sym-971390"></a>

## SSidebarContainer::OnDrawerSizeChanged

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 74 · prototype

```
UE_API void SSidebarContainer::OnDrawerSizeChanged(const TSharedRef<SSidebarDrawer> & InDrawerWidget,const float InNewPixelSize)
```

[Разбор связанной реализации](symbols-0971.md#sym-970723)

<a id="sym-971391"></a>

## SSidebarContainer::OnOpenPendingDrawerTimer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 76 · prototype

```
UE_API EActiveTimerReturnType SSidebarContainer::OnOpenPendingDrawerTimer(const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0971.md#sym-970705)

<a id="sym-971392"></a>

## SSidebarContainer::OpenDrawerNextFrame

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 78 · prototype

```
UE_API void SSidebarContainer::OpenDrawerNextFrame(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bInAnimate=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970706)

<a id="sym-971393"></a>

## SSidebarContainer::OpenDrawer_Internal

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 79 · prototype

```
UE_API void SSidebarContainer::OpenDrawer_Internal(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bInAnimate=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970709)

<a id="sym-971394"></a>

## SSidebarContainer::CloseDrawer_Internal

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 80 · prototype

```
UE_API void SSidebarContainer::CloseDrawer_Internal(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bInAnimate=true,const bool bInSummonPinnedTabIfNothingOpened=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970710)

<a id="sym-971395"></a>

## SSidebarContainer::DockDrawer_Internal

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 83 · prototype

```
UE_API void SSidebarContainer::DockDrawer_Internal(const TSharedRef<FSidebarDrawer> & InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970713)

<a id="sym-971396"></a>

## SSidebarContainer::UndockDrawer_Internal

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 84 · prototype

```
UE_API void SSidebarContainer::UndockDrawer_Internal(const TSharedRef<FSidebarDrawer> & InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970714)

<a id="sym-971397"></a>

## SSidebarContainer::FindDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 86 · prototype

```
UE_API TSharedPtr<FSidebarDrawer> SSidebarContainer::FindDrawer(const FName InDrawerId) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970724)

<a id="sym-971398"></a>

## SSidebarContainer::FindFirstPinnedTab

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 87 · prototype

```
UE_API TSharedPtr<FSidebarDrawer> SSidebarContainer::FindFirstPinnedTab() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970726)

<a id="sym-971399"></a>

## SSidebarContainer::FindOpenDrawerWidget

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 89 · prototype

```
UE_API TSharedPtr<SSidebarDrawer> SSidebarContainer::FindOpenDrawerWidget(const TSharedRef<FSidebarDrawer> & InDrawer) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970715)

<a id="sym-971400"></a>

## SSidebarContainer::GetForegroundDrawer

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 91 · prototype

```
UE_API TSharedPtr<FSidebarDrawer> SSidebarContainer::GetForegroundDrawer() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970718)

<a id="sym-971401"></a>

## SSidebarContainer::OnContentSlotResizing

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 94 · prototype

```
UE_API void SSidebarContainer::OnContentSlotResizing(const float InFillPercent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970727)

Комментарий исходника

```
Event that occurs when the docked main content slot is being resized by the user (while mouse down).
```

<a id="sym-971402"></a>

## SSidebarContainer::OnSidebarSlotResizing

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 96 · prototype

```
UE_API void SSidebarContainer::OnSidebarSlotResizing(const float InFillPercent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970728)

Комментарий исходника

```
Event that occurs when the docked sidebar slot is being resized by the user (while mouse down).
```

<a id="sym-971403"></a>

## SSidebarContainer::OnSplitterResized

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 99 · prototype

```
UE_API void SSidebarContainer::OnSplitterResized()
```

[Разбор связанной реализации](symbols-0971.md#sym-970729)

Комментарий исходника

```
Event that occurs when the main splitter widget has finished being resized by the user (mouse up).
```

<a id="sym-971404"></a>

## SSidebarContainer::GetContentSlotIndex

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 101 · prototype

```
UE_API int32 SSidebarContainer::GetContentSlotIndex() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970696)

<a id="sym-971405"></a>

## SSidebarContainer::GetSidebarSlotIndex

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 102 · prototype

```
UE_API int32 SSidebarContainer::GetSidebarSlotIndex() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970697)

<a id="sym-971406"></a>

## SSidebarContainer::BroadcastDrawerOpenClose

Source/Developer/ToolWidgets/Public/Sidebar/SSidebarContainer.h, строка 104 · prototype

```
void SSidebarContainer::BroadcastDrawerOpenClose(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bOpen)
```

[Разбор связанной реализации](symbols-0971.md#sym-970730)

<a id="sym-971407"></a>

## FSidebarDrawerConfig::operator ==

Source/Developer/ToolWidgets/Public/Sidebar/SidebarDrawerConfig.h, строка 18 · function

```
bool FSidebarDrawerConfig::operator ==(const FName InOtherId) const
```

Результат определяет оператор == для левого операнда UniqueId и правого операнда InOtherId.

AST · строки 18–21

```
20 Возвращает UniqueId == InOtherId
```

<a id="sym-971408"></a>

## FSidebarDrawerConfig::operator !=

Source/Developer/ToolWidgets/Public/Sidebar/SidebarDrawerConfig.h, строка 23 · function

```
bool FSidebarDrawerConfig::operator !=(const FName InOtherId) const
```

Результат определяет оператор != для левого операнда UniqueId и правого операнда InOtherId.

AST · строки 23–26

```
25 Возвращает UniqueId != InOtherId
```

<a id="sym-971409"></a>

## FSidebarDrawerConfig::operator ==

Source/Developer/ToolWidgets/Public/Sidebar/SidebarDrawerConfig.h, строка 28 · function

```
bool FSidebarDrawerConfig::operator ==(const FSidebarDrawerConfig & InOther) const
```

Результат определяет оператор == для левого операнда UniqueId и правого операнда InOther.UniqueId.

AST · строки 28–31

```
30 Возвращает UniqueId == InOther.UniqueId
```

<a id="sym-971410"></a>

## FSidebarDrawerConfig::operator !=

Source/Developer/ToolWidgets/Public/Sidebar/SidebarDrawerConfig.h, строка 33 · function

```
bool FSidebarDrawerConfig::operator !=(const FSidebarDrawerConfig & InOther) const
```

Результат определяет оператор != для левого операнда UniqueId и правого операнда InOther.UniqueId.

AST · строки 33–36

```
35 Возвращает UniqueId != InOther.UniqueId
```

<a id="sym-971411"></a>

## FSidebarDrawerState::FSidebarDrawerState

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 15 · function

```
FSidebarDrawerState::FSidebarDrawerState()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-971412"></a>

## FSidebarDrawerState::FSidebarDrawerState

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 16 · function

```
FSidebarDrawerState::FSidebarDrawerState(const FName InDrawerId)
```

Выполняет присваивание DrawerId из InDrawerId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в DrawerId значение InDrawerId
```

<a id="sym-971413"></a>

## FSidebarState::IsValid

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 48 · prototype

```
UE_API bool FSidebarState::IsValid() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970810)

Комментарий исходника

```
@return True if any property has been changed from default
```

<a id="sym-971414"></a>

## FSidebarState::IsHidden

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 50 · prototype

```
UE_API bool FSidebarState::IsHidden() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970811)

<a id="sym-971415"></a>

## FSidebarState::IsVisible

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 51 · prototype

```
UE_API bool FSidebarState::IsVisible() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970812)

<a id="sym-971416"></a>

## FSidebarState::SetHidden

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 53 · prototype

```
UE_API void FSidebarState::SetHidden(const bool bInHidden)
```

[Разбор связанной реализации](symbols-0971.md#sym-970813)

<a id="sym-971417"></a>

## FSidebarState::SetVisible

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 54 · prototype

```
UE_API void FSidebarState::SetVisible(const bool bInVisible)
```

[Разбор связанной реализации](symbols-0971.md#sym-970814)

<a id="sym-971418"></a>

## FSidebarState::GetDrawerSize

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 56 · prototype

```
UE_API float FSidebarState::GetDrawerSize() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970815)

<a id="sym-971419"></a>

## FSidebarState::SetDrawerSize

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 57 · prototype

```
UE_API void FSidebarState::SetDrawerSize(const float InSize)
```

[Разбор связанной реализации](symbols-0971.md#sym-970816)

<a id="sym-971420"></a>

## FSidebarState::GetDrawerSizes

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 59 · prototype

```
UE_API void FSidebarState::GetDrawerSizes(float & OutDrawerSize,float & OutContentSize) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970817)

<a id="sym-971421"></a>

## FSidebarState::SetDrawerSizes

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 60 · prototype

```
UE_API void FSidebarState::SetDrawerSizes(const float InDrawerSize,const float InContentSize)
```

[Разбор связанной реализации](symbols-0971.md#sym-970818)

<a id="sym-971422"></a>

## FSidebarState::GetDrawerStates

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 62 · prototype

```
UE_API const TArray<FSidebarDrawerState> & FSidebarState::GetDrawerStates() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970819)

<a id="sym-971423"></a>

## FSidebarState::FindOrAddDrawerState

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 64 · prototype

```
UE_API FSidebarDrawerState & FSidebarState::FindOrAddDrawerState(const FSidebarDrawerState & InDrawerState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970820)

<a id="sym-971424"></a>

## FSidebarState::FindDrawerState

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 65 · prototype

```
UE_API const FSidebarDrawerState * FSidebarState::FindDrawerState(const FSidebarDrawerState & InDrawerState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970821)

<a id="sym-971425"></a>

## FSidebarState::SaveDrawerState

Source/Developer/ToolWidgets/Public/Sidebar/SidebarState.h, строка 68 · prototype

```
UE_API void FSidebarState::SaveDrawerState(const FSidebarDrawerState & InState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970822)

Комментарий исходника

```
Saves the state of a drawer. If the drawers state already exists in config, it will be replaced.
```

<a id="sym-971426"></a>

## FActionButtonStyle::FActionButtonStyle

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 31 · prototype

```
FActionButtonStyle::FActionButtonStyle()
```

[Разбор связанной реализации](symbols-0971.md#sym-970828)

<a id="sym-971427"></a>

## FActionButtonStyle::GetResources

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 33 · prototype

```
void FActionButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970829)

<a id="sym-971428"></a>

## FActionButtonStyle::GetTypeName

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 36 · prototype

```
const FName FActionButtonStyle::GetTypeName() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970831)

<a id="sym-971429"></a>

## FActionButtonStyle::GetDefault

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 38 · prototype

```
const FActionButtonStyle & FActionButtonStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0971.md#sym-970830)

<a id="sym-971430"></a>

## FActionButtonStyle::GetActionButtonType

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 43 · prototype

```
EActionButtonType FActionButtonStyle::GetActionButtonType() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970832)

Комментарий исходника

```
The type to use for our SActionButton.
```

<a id="sym-971431"></a>

## FActionButtonStyle::SetActionButtonType

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 44 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetActionButtonType(const EActionButtonType InActionButtonType)
```

[Разбор связанной реализации](symbols-0971.md#sym-970833)

<a id="sym-971432"></a>

## FActionButtonStyle::SetButtonStyle

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 51 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetButtonStyle(const FButtonStyle & InButtonStyle)
```

[Разбор связанной реализации](symbols-0971.md#sym-970834)

<a id="sym-971433"></a>

## FActionButtonStyle::GetIconButtonStyle

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 56 · prototype

```
const FButtonStyle & FActionButtonStyle::GetIconButtonStyle() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970835)

Комментарий исходника

```
The style to use for our SButton when an icon is present. ButtonStyle used if not specified.
```

<a id="sym-971434"></a>

## FActionButtonStyle::SetIconButtonStyle

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 57 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetIconButtonStyle(const FButtonStyle & InButtonStyle)
```

[Разбор связанной реализации](symbols-0971.md#sym-970836)

<a id="sym-971435"></a>

## FActionButtonStyle::GetButtonContentPadding

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 65 · prototype

```
FMargin FActionButtonStyle::GetButtonContentPadding() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970837)

<a id="sym-971436"></a>

## FActionButtonStyle::SetButtonContentPadding

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 66 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetButtonContentPadding(const FMargin & InContentPadding)
```

[Разбор связанной реализации](symbols-0971.md#sym-970839)

<a id="sym-971437"></a>

## FActionButtonStyle::SetComboButtonStyle

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 73 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetComboButtonStyle(const FComboButtonStyle & InComboButtonStyle)
```

[Разбор связанной реализации](symbols-0971.md#sym-970840)

<a id="sym-971438"></a>

## FActionButtonStyle::SetHasDownArrow

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 80 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetHasDownArrow(const bool & bInHasDownArrow)
```

[Разбор связанной реализации](symbols-0971.md#sym-970841)

<a id="sym-971439"></a>

## FActionButtonStyle::GetComboButtonContentPadding

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 88 · prototype

```
FMargin FActionButtonStyle::GetComboButtonContentPadding() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970838)

<a id="sym-971440"></a>

## FActionButtonStyle::SetComboButtonContentPadding

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 89 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetComboButtonContentPadding(const FMargin & InContentPadding)
```

[Разбор связанной реализации](symbols-0971.md#sym-970842)

<a id="sym-971441"></a>

## FActionButtonStyle::SetHorizontalContentAlignment

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 96 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetHorizontalContentAlignment(const EHorizontalAlignment & InAlignment)
```

[Разбор связанной реализации](symbols-0971.md#sym-970843)

<a id="sym-971442"></a>

## FActionButtonStyle::SetTextBlockStyle

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 103 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetTextBlockStyle(const FTextBlockStyle & InTextBlockStyle)
```

[Разбор связанной реализации](symbols-0971.md#sym-970844)

<a id="sym-971443"></a>

## FActionButtonStyle::SetIconBrush

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 110 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetIconBrush(const FSlateBrush & InIconBrush)
```

[Разбор связанной реализации](symbols-0971.md#sym-970845)

<a id="sym-971444"></a>

## FActionButtonStyle::SetIconColorAndOpacity

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 117 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetIconColorAndOpacity(const FSlateColor & InIconColorAndOpacity)
```

[Разбор связанной реализации](symbols-0971.md#sym-970846)

<a id="sym-971445"></a>

## FActionButtonStyle::SetIconNormalPadding

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 124 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetIconNormalPadding(const FMargin & InIconNormalPadding)
```

[Разбор связанной реализации](symbols-0971.md#sym-970847)

<a id="sym-971446"></a>

## FActionButtonStyle::SetIconPressedPadding

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 131 · prototype

```
FActionButtonStyle & FActionButtonStyle::SetIconPressedPadding(const FMargin & InIconPressedPadding)
```

[Разбор связанной реализации](symbols-0971.md#sym-970848)

<a id="sym-971447"></a>

## FActionButtonStyle::UnlinkColors

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 137 · prototype

```
void FActionButtonStyle::UnlinkColors()
```

[Разбор связанной реализации](symbols-0971.md#sym-970849)

Комментарий исходника

```
Unlinks all colors in this style.
@see FSlateColor::Unlink
```

<a id="sym-971448"></a>

## UToolSlateWidgetTypesFunctionLibrary::GetActionButtonTypeNames

Source/Developer/ToolWidgets/Public/ToolWidgetsSlateTypes.h, строка 162 · prototype

```
const TArray<FName> & UToolSlateWidgetTypesFunctionLibrary::GetActionButtonTypeNames()
```

[Разбор связанной реализации](symbols-0971.md#sym-970850)

<a id="sym-971449"></a>

## UE::ToolWidgets::FToolWidgetsStyle::Get

Source/Developer/ToolWidgets/Public/ToolWidgetsStyle.h, строка 15 · prototype

```
FToolWidgetsStyle & UE::ToolWidgets::FToolWidgetsStyle::Get()
```

[Разбор связанной реализации](symbols-0971.md#sym-970853)

<a id="sym-971450"></a>

## UE::ToolWidgets::FToolWidgetsStyle::FToolWidgetsStyle

Source/Developer/ToolWidgets/Public/ToolWidgetsStyle.h, строка 18 · prototype

```
UE::ToolWidgets::FToolWidgetsStyle::FToolWidgetsStyle()
```

[Разбор связанной реализации](symbols-0971.md#sym-970854)

<a id="sym-971451"></a>

## FWidgetDrawerConfig::FWidgetDrawerConfig

Source/Developer/ToolWidgets/Public/WidgetDrawerConfig.h, строка 17 · function

```
FWidgetDrawerConfig::FWidgetDrawerConfig(FName InUniqueId)
```

AST · строки 17–19

```
18 Инициализирует — : UniqueId(InUniqueId)
19 Пустое тело функции.
```

<a id="sym-971452"></a>

## FWidgetDrawerConfig::operator ==

Source/Developer/ToolWidgets/Public/WidgetDrawerConfig.h, строка 33 · function

```
bool FWidgetDrawerConfig::operator ==(const FName & OtherId) const
```

Результат определяет оператор == для левого операнда UniqueId и правого операнда OtherId.

AST · строки 33–36

```
35 Возвращает UniqueId == OtherId
```

<a id="sym-971453"></a>

## FWidgetDrawerConfig::operator ==

Source/Developer/ToolWidgets/Public/WidgetDrawerConfig.h, строка 38 · function

```
bool FWidgetDrawerConfig::operator ==(const FWidgetDrawerConfig & Other) const
```

Результат определяет оператор == для левого операнда UniqueId и правого операнда Other.UniqueId.

AST · строки 38–41

```
40 Возвращает UniqueId == Other.UniqueId
```

<a id="sym-971454"></a>

## UE::Trace::FAnalysisContext::AddAnalyzer

Source/Developer/TraceAnalysis/Private/Analysis/Context.cpp, строка 10 · function

```
void UE::Trace::FAnalysisContext::AddAnalyzer(IAnalyzer & Analyzer)
```

Передаёт управление Analyzers.Add с аргументами &Analyzer. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает Analyzers.Add(&Analyzer)
```

<a id="sym-971455"></a>

## UE::Trace::FAnalysisContext::SetMessageDelegate

Source/Developer/TraceAnalysis/Private/Analysis/Context.cpp, строка 16 · function

```
void UE::Trace::FAnalysisContext::SetMessageDelegate(FMessageDelegate Delegate)
```

Выполняет присваивание OnMessage из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в OnMessage значение Delegate
```

<a id="sym-971456"></a>

## UE::Trace::FAnalysisContext::SetOnCompletedDelegate

Source/Developer/TraceAnalysis/Private/Analysis/Context.cpp, строка 22 · function

```
void UE::Trace::FAnalysisContext::SetOnCompletedDelegate(FOnCompletedDelegate Delegate)
```

Выполняет присваивание OnCompleted из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в OnCompleted значение Delegate
```

<a id="sym-971457"></a>

## UE::Trace::FAnalysisContext::Process

Source/Developer/TraceAnalysis/Private/Analysis/Context.cpp, строка 28 · function

```
FAnalysisProcessor UE::Trace::FAnalysisContext::Process(IInDataStream & DataStream)
```

AST · строки 28–36

```
30 Объявляет — FAnalysisProcessor Processor;
31 Если (Analyzers.Num() > 0)
33   Записывает в Processor.Impl значение new FAnalysisProcessor::FImpl(DataStream, MoveTemp(Analyzers), MoveTemp(OnMessage), MoveTemp(OnCompleted))
35 Возвращает MoveTemp(Processor)
```

<a id="sym-971458"></a>

## UE::Trace::SerializeToCborImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 35 · prototype

```
void UE::Trace::SerializeToCborImpl(TArray<uint8> &,const IAnalyzer::FEventData &,uint32)
```

[Разбор связанной реализации](symbols-0972.md#sym-971832)

<a id="sym-971459"></a>

## UE::Trace::FFnv1aHash::FFnv1aHash

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 41 · prototype

```
UE::Trace::FFnv1aHash::FFnv1aHash()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971460"></a>

## UE::Trace::FFnv1aHash::FFnv1aHash

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 42 · function

```
UE::Trace::FFnv1aHash::FFnv1aHash(uint32 PrevResult)
```

Выполняет присваивание Result из PrevResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в Result значение PrevResult
```

<a id="sym-971461"></a>

## UE::Trace::FFnv1aHash::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 43 · function

```
void UE::Trace::FFnv1aHash::Add(const ANSICHAR * String)
```

AST · строки 43–43

```
43 Цикл — for (; *String; ++String)
43   Вызывает Add(*String)
```

<a id="sym-971462"></a>

## UE::Trace::FFnv1aHash::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 44 · function

```
void UE::Trace::FFnv1aHash::Add(const uint8 * Data,uint32 Size)
```

AST · строки 44–44

```
44 Цикл — for (uint32 i = 0; i < Size; ++Data, ++i)
44   Вызывает Add(*Data)
```

<a id="sym-971463"></a>

## UE::Trace::FFnv1aHash::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 45 · function

```
void UE::Trace::FFnv1aHash::Add(uint8 Value)
```

AST · строки 45–45

```
45 Обновляет Result операцией ^= с Value
45 Обновляет Result операцией *= с 0x01000193
```

<a id="sym-971464"></a>

## UE::Trace::FFnv1aHash::Get

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 46 · function

```
uint32 UE::Trace::FFnv1aHash::Get() const
```

AST · строки 46–46

```
46 Возвращает Result
```

<a id="sym-971465"></a>

## UE::Trace::FAuxDataCollector::~FAuxDataCollector

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 77 · function

```
UE::Trace::FAuxDataCollector::~FAuxDataCollector()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает Reset()
```

<a id="sym-971466"></a>

## UE::Trace::FAuxDataCollector::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 78 · prototype

```
void UE::Trace::FAuxDataCollector::Add(const FAuxData & Data)
```

[Разбор связанной реализации](symbols-0972.md#sym-971469)

<a id="sym-971467"></a>

## UE::Trace::FAuxDataCollector::Defragment

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 79 · prototype

```
void UE::Trace::FAuxDataCollector::Defragment(FAuxData & Head)
```

[Разбор связанной реализации](symbols-0972.md#sym-971470)

<a id="sym-971468"></a>

## UE::Trace::FAuxDataCollector::Reset

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 80 · prototype

```
void UE::Trace::FAuxDataCollector::Reset()
```

[Разбор связанной реализации](symbols-0972.md#sym-971471)

<a id="sym-971469"></a>

## UE::Trace::FAuxDataCollector::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 84 · function

```
void UE::Trace::FAuxDataCollector::Add(const FAuxData & Data)
```

AST · строки 84–111

```
86 Если (Num() == 0)
88   Вызывает Super::Add(Data)
89   Завершает вызов без значения
92 Объявляет — FAuxData* Prev = &Last();
93 Если (Prev->FieldIndex != Data.FieldIndex)
95   Вызывает Super::Add(Data)
96   Завершает вызов без значения
99 Цикл с условием — while (Prev > GetData())
101   Если (Prev[-1].FieldIndex != Data.FieldIndex)
103     Выходит из ближайшего цикла или switch — break;
106   Операция — --Prev
109 Записывает в Prev->bFragmented значение 1
110 Вызывает Super::Add(Data)
```

<a id="sym-971470"></a>

## UE::Trace::FAuxDataCollector::Defragment

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 114 · function

```
void UE::Trace::FAuxDataCollector::Defragment(FAuxData & Data)
```

AST · строки 114–148

```
116 Вызывает check(Data.bFragmented)
118 Объявляет — uint32 Size = Data.DataSize;
119 Цикл — for (FAuxData* Read = &Data + 1;;)
121   Обновляет Size операцией += с Read->DataSize
123   Операция — ++Read
124   Если (Read > &Last() || Read->FieldIndex != Data.FieldIndex)
126     Выходит из ближайшего цикла или switch — break;
130 Объявляет — uint8* Buffer = (uint8*)(FMemory::Malloc(Size));
132 Объявляет — uint8* Write = Buffer;
133 Объявляет — uint8* End = Buffer + Size;
134 Цикл — for (FAuxData* Read = &Data;; ++Read)
136   Вызывает FMemory::Memcpy(Write, Read->Data, Read->DataSize)
137   Обновляет Write операцией += с Read->DataSize
138   Если (Write >= End)
140     Выходит из ближайшего цикла или switch — break;
144 Записывает в Data.Data значение Buffer
145 Записывает в Data.DataSize значение Size
146 Записывает в Data.bOwnsData значение 1
147 Записывает в Data.bFragmented значение 0
```

<a id="sym-971471"></a>

## UE::Trace::FAuxDataCollector::Reset

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 151 · function

```
void UE::Trace::FAuxDataCollector::Reset()
```

AST · строки 151–164

```
153 Перебор — for (const FAuxData& AuxData : *this)
155   Если (!AuxData.bOwnsData)
157     Переходит к следующей итерации — continue;
160   Вызывает FMemory::Free((void*)(AuxData.Data))
163 Вызывает Super::Reset()
```

<a id="sym-971472"></a>

## UE::Trace::FThreads::FThreads

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 185 · prototype

```
UE::Trace::FThreads::FThreads()
```

[Разбор связанной реализации](symbols-0972.md#sym-971478)

<a id="sym-971473"></a>

## UE::Trace::FThreads::~FThreads

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 186 · prototype

```
UE::Trace::FThreads::~FThreads()
```

[Разбор связанной реализации](symbols-0972.md#sym-971479)

<a id="sym-971474"></a>

## UE::Trace::FThreads::GetInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 187 · prototype

```
FInfo * UE::Trace::FThreads::GetInfo()
```

[Разбор связанной реализации](symbols-0972.md#sym-971480)

<a id="sym-971475"></a>

## UE::Trace::FThreads::GetInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 188 · prototype

```
FInfo * UE::Trace::FThreads::GetInfo(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0972.md#sym-971481)

<a id="sym-971476"></a>

## UE::Trace::FThreads::SetGroupName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 189 · prototype

```
void UE::Trace::FThreads::SetGroupName(const ANSICHAR * InGroupName,uint32 Length)
```

[Разбор связанной реализации](symbols-0972.md#sym-971482)

<a id="sym-971477"></a>

## UE::Trace::FThreads::GetGroupName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 190 · prototype

```
const TArray<uint8> * UE::Trace::FThreads::GetGroupName() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971483)

<a id="sym-971478"></a>

## UE::Trace::FThreads::FThreads

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 199 · function

```
UE::Trace::FThreads::FThreads()
```

Передаёт управление Infos.Reserve с аргументами 64. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает Infos.Reserve(64)
```

<a id="sym-971479"></a>

## UE::Trace::FThreads::~FThreads

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 205 · function

```
UE::Trace::FThreads::~FThreads()
```

AST · строки 205–211

```
207 Перебор — for (FInfo* Info : Infos)
209   Операция — delete Info
```

<a id="sym-971480"></a>

## UE::Trace::FThreads::GetInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 214 · function

```
FThreads::FInfo * UE::Trace::FThreads::GetInfo()
```

Возвращает результат GetInfo с аргументами LastGetInfoId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает GetInfo(LastGetInfoId)
```

<a id="sym-971481"></a>

## UE::Trace::FThreads::GetInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 220 · function

```
FThreads::FInfo * UE::Trace::FThreads::GetInfo(uint32 ThreadId)
```

AST · строки 220–237

```
222 Записывает в LastGetInfoId значение ThreadId
224 Если (ThreadId >= uint32(Infos.Num()))
226   Вызывает Infos.SetNumZeroed(ThreadId + 1)
229 Объявляет — FInfo* Info = Infos[ThreadId];
230 Если (Info == nullptr)
232   Записывает в Info значение new FInfo()
233   Записывает в Info->ThreadId значение ThreadId
234   Записывает в Infos[ThreadId] значение Info
236 Возвращает Info
```

<a id="sym-971482"></a>

## UE::Trace::FThreads::SetGroupName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 240 · function

```
void UE::Trace::FThreads::SetGroupName(const ANSICHAR * InGroupName,uint32 Length)
```

AST · строки 240–251

```
242 Если (InGroupName == nullptr || *InGroupName == '\0')
244   Вызывает GroupName.SetNum(0)
245   Завершает вызов без значения
248 Вызывает GroupName.SetNumUninitialized(Length + 1)
249 Записывает в GroupName[Length] значение '\0'
250 Вызывает FMemory::Memcpy(GroupName.GetData(), InGroupName, Length)
```

<a id="sym-971483"></a>

## UE::Trace::FThreads::GetGroupName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 254 · function

```
const TArray<uint8> * UE::Trace::FThreads::GetGroupName() const
```

AST · строки 254–257

```
256 Возвращает (GroupName.Num() > 0) ? &GroupName : nullptr
```

<a id="sym-971484"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetId

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 264 · function

```
uint32 UE::Trace::IAnalyzer::FThreadInfo::GetId() const
```

Границы Ctags · строки 264–268

```
266 Объявляет — const auto* Info = (const FThreads::FInfo*)this;
267 Возвращает Info->ThreadId
```

<a id="sym-971485"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetSystemId

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 271 · function

```
uint32 UE::Trace::IAnalyzer::FThreadInfo::GetSystemId() const
```

Границы Ctags · строки 271–275

```
273 Объявляет — const auto* Info = (const FThreads::FInfo*)this;
274 Возвращает Info->SystemId
```

<a id="sym-971486"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetSortHint

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 278 · function

```
int32 UE::Trace::IAnalyzer::FThreadInfo::GetSortHint() const
```

Границы Ctags · строки 278–282

```
280 Объявляет — const auto* Info = (const FThreads::FInfo*)this;
281 Возвращает Info->SortHint
```

<a id="sym-971487"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 285 · function

```
const ANSICHAR * UE::Trace::IAnalyzer::FThreadInfo::GetName() const
```

Границы Ctags · строки 285–294

```
287 Объявляет — const auto* Info = (const FThreads::FInfo*)this;
288 Если (Info->Name.Num() <= 0)
290   Возвращает nullptr
293 Возвращает (const ANSICHAR*)(Info->Name.GetData())
```

<a id="sym-971488"></a>

## UE::Trace::IAnalyzer::FThreadInfo::GetGroupName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 297 · function

```
const ANSICHAR * UE::Trace::IAnalyzer::FThreadInfo::GetGroupName() const
```

Границы Ctags · строки 297–306

```
299 Объявляет — const auto* Info = (const FThreads::FInfo*)this;
300 Если (Info->GroupName.Num() <= 0)
302   Возвращает ""
305 Возвращает (const ANSICHAR*)(Info->GroupName.GetData())
```

<a id="sym-971489"></a>

## UE::Trace::IAnalyzer::FEventTime::GetTimestamp

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 325 · function

```
uint64 UE::Trace::IAnalyzer::FEventTime::GetTimestamp() const
```

Границы Ctags · строки 325–329

```
327 Объявляет — const auto* Timing = (const FTiming*)this;
328 Возвращает Timing->EventTimestamp
```

<a id="sym-971490"></a>

## UE::Trace::IAnalyzer::FEventTime::AsSeconds

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 332 · function

```
double UE::Trace::IAnalyzer::FEventTime::AsSeconds() const
```

Границы Ctags · строки 332–336

```
334 Объявляет — const auto* Timing = (const FTiming*)this;
335 Возвращает double(Timing->EventTimestamp) * Timing->InvTimestampHz
```

<a id="sym-971491"></a>

## UE::Trace::IAnalyzer::FEventTime::AsCycle64

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 339 · function

```
uint64 UE::Trace::IAnalyzer::FEventTime::AsCycle64() const
```

Границы Ctags · строки 339–343

```
341 Объявляет — const auto* Timing = (const FTiming*)this;
342 Возвращает Timing->BaseTimestamp + Timing->EventTimestamp
```

<a id="sym-971492"></a>

## UE::Trace::IAnalyzer::FEventTime::AsSeconds

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 346 · function

```
double UE::Trace::IAnalyzer::FEventTime::AsSeconds(uint64 Cycles64) const
```

Границы Ctags · строки 346–350

```
348 Объявляет — const auto* Timing = (const FTiming*)this;
349 Возвращает double(int64(Cycles64) - int64(Timing->BaseTimestamp)) * Timing->InvTimestampHz
```

<a id="sym-971493"></a>

## UE::Trace::IAnalyzer::FEventTime::AsSecondsAbsolute

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 353 · function

```
double UE::Trace::IAnalyzer::FEventTime::AsSecondsAbsolute(int64 DurationCycles64) const
```

Границы Ctags · строки 353–357

```
355 Объявляет — const auto* Timing = (const FTiming*)this;
356 Возвращает double(DurationCycles64) * Timing->InvTimestampHz
```

<a id="sym-971494"></a>

## UE::Trace::IAnalyzer::FEventTime::GetBaseDateTimestamp

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 360 · function

```
double UE::Trace::IAnalyzer::FEventTime::GetBaseDateTimestamp() const
```

Границы Ctags · строки 360–364

```
362 Объявляет — const auto* Timing = (const FTiming*)this;
363 Возвращает Timing->BaseDateTimestamp
```

<a id="sym-971495"></a>

## UE::Trace::FDispatch::GetFieldIndex

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 384 · prototype

```
int32 UE::Trace::FDispatch::GetFieldIndex(const ANSICHAR * Name) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971501)

<a id="sym-971496"></a>

## UE::Trace::FDispatch::IsImportant

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 394 · function

```
bool UE::Trace::FDispatch::IsImportant() const
```

AST · строки 394–394

```
394 Возвращает (Flags & (uint8)IAnalyzer::EEventFlags::Important) != 0
```

<a id="sym-971497"></a>

## UE::Trace::FDispatch::IsNoSync

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 395 · function

```
bool UE::Trace::FDispatch::IsNoSync() const
```

AST · строки 395–395

```
395 Возвращает (Flags & (uint8)IAnalyzer::EEventFlags::NoSync) != 0
```

<a id="sym-971498"></a>

## UE::Trace::FDispatch::IsSync

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 396 · function

```
bool UE::Trace::FDispatch::IsSync() const
```

AST · строки 396–396

```
396 Возвращает (Flags & (uint8)IAnalyzer::EEventFlags::NoSync) == 0
```

<a id="sym-971499"></a>

## UE::Trace::FDispatch::IsDefinition

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 397 · function

```
bool UE::Trace::FDispatch::IsDefinition() const
```

AST · строки 397–397

```
397 Возвращает (Flags & (uint8)IAnalyzer::EEventFlags::Definition) != 0
```

<a id="sym-971500"></a>

## UE::Trace::FDispatch::MaybeHasAux

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 398 · function

```
bool UE::Trace::FDispatch::MaybeHasAux() const
```

AST · строки 398–398

```
398 Возвращает (Flags & (uint8)IAnalyzer::EEventFlags::MaybeHasAux) != 0
```

<a id="sym-971501"></a>

## UE::Trace::FDispatch::GetFieldIndex

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 402 · function

```
int32 UE::Trace::FDispatch::GetFieldIndex(const ANSICHAR * Name) const
```

AST · строки 402–416

```
404 Объявляет — FFnv1aHash NameHash;
405 Вызывает NameHash.Add(Name)
407 Цикл — for (int32 i = 0, n = FieldCount; i < n; ++i)
409   Если (Fields[i].Hash == NameHash.Get())
411     Возвращает i
415 Возвращает -1
```

<a id="sym-971502"></a>

## UE::Trace::FDispatchBuilder::FDispatchBuilder

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 426 · prototype

```
UE::Trace::FDispatchBuilder::FDispatchBuilder()
```

[Разбор связанной реализации](symbols-0972.md#sym-971510)

<a id="sym-971503"></a>

## UE::Trace::FDispatchBuilder::SetUid

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 427 · prototype

```
void UE::Trace::FDispatchBuilder::SetUid(uint16 Uid)
```

[Разбор связанной реализации](symbols-0972.md#sym-971512)

<a id="sym-971504"></a>

## UE::Trace::FDispatchBuilder::SetLoggerName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 428 · prototype

```
void UE::Trace::FDispatchBuilder::SetLoggerName(const ANSICHAR * Name,int32 NameSize=-1)
```

[Разбор связанной реализации](symbols-0972.md#sym-971513)

<a id="sym-971505"></a>

## UE::Trace::FDispatchBuilder::SetEventName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 429 · prototype

```
void UE::Trace::FDispatchBuilder::SetEventName(const ANSICHAR * Name,int32 NameSize=-1)
```

[Разбор связанной реализации](symbols-0972.md#sym-971514)

<a id="sym-971506"></a>

## UE::Trace::FDispatchBuilder::SetFlags

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 430 · prototype

```
void UE::Trace::FDispatchBuilder::SetFlags(IAnalyzer::EEventFlags Flags)
```

[Разбор связанной реализации](symbols-0972.md#sym-971515)

<a id="sym-971507"></a>

## UE::Trace::FDispatchBuilder::AddField

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 431 · prototype

```
FDispatch::FField & UE::Trace::FDispatchBuilder::AddField(const ANSICHAR * Name,int32 NameSize,uint16 Size)
```

[Разбор связанной реализации](symbols-0972.md#sym-971516)

<a id="sym-971508"></a>

## UE::Trace::FDispatchBuilder::Finalize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 432 · prototype

```
FDispatch * UE::Trace::FDispatchBuilder::Finalize()
```

[Разбор связанной реализации](symbols-0972.md#sym-971511)

<a id="sym-971509"></a>

## UE::Trace::FDispatchBuilder::AppendName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 435 · prototype

```
uint32 UE::Trace::FDispatchBuilder::AppendName(const ANSICHAR * Name,int32 NameSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971517)

<a id="sym-971510"></a>

## UE::Trace::FDispatchBuilder::FDispatchBuilder

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 441 · function

```
UE::Trace::FDispatchBuilder::FDispatchBuilder()
```

AST · строки 441–447

```
443 Вызывает Buffer.SetNum(sizeof(FDispatch))
445 Объявляет — auto* Dispatch = (FDispatch*)(Buffer.GetData());
446 Операция — new (Dispatch) FDispatch()
```

<a id="sym-971511"></a>

## UE::Trace::FDispatchBuilder::Finalize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 450 · function

```
FDispatch * UE::Trace::FDispatchBuilder::Finalize()
```

AST · строки 450–477

```
452 Объявляет — int32 Size = Buffer.Num() + NameBuffer.Num();
453 Объявляет — auto* Dispatch = (FDispatch*)FMemory::Malloc(Size);
454 Вызывает memcpy(Dispatch, Buffer.GetData(), Buffer.Num())
455 Вызывает memcpy(Dispatch->Fields + Dispatch->FieldCount, NameBuffer.GetData(), NameBuffer.Num())
458 Цикл — for (int i = 0, n = Dispatch->FieldCount; i < n; ++i)
460   Объявляет — auto* Field = Dispatch->Fields + i;
461   Обновляет Field->NameOffset операцией += с (uint16)(Buffer.Num() - uint32(UPTRINT(Field) - UPTRINT(Dispatch)))
465 Если (Dispatch->LoggerNameOffset || Dispatch->EventNameOffset)
467   Обновляет Dispatch->LoggerNameOffset операцией += с (uint16)Buffer.Num()
468   Обновляет Dispatch->EventNameOffset операцией += с (uint16)Buffer.Num()
470   Объявляет — FFnv1aHash Hash;
471   Вызывает Hash.Add((const ANSICHAR*)Dispatch + Dispatch->LoggerNameOffset)
472   Вызывает Hash.Add((const ANSICHAR*)Dispatch + Dispatch->EventNameOffset)
473   Записывает в Dispatch->Hash значение Hash.Get()
476 Возвращает Dispatch
```

<a id="sym-971512"></a>

## UE::Trace::FDispatchBuilder::SetUid

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 480 · function

```
void UE::Trace::FDispatchBuilder::SetUid(uint16 Uid)
```

AST · строки 480–484

```
482 Объявляет — auto* Dispatch = (FDispatch*)(Buffer.GetData());
483 Записывает в Dispatch->Uid значение Uid
```

<a id="sym-971513"></a>

## UE::Trace::FDispatchBuilder::SetLoggerName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 487 · function

```
void UE::Trace::FDispatchBuilder::SetLoggerName(const ANSICHAR * Name,int32 NameSize)
```

AST · строки 487–491

```
489 Объявляет — auto* Dispatch = (FDispatch*)(Buffer.GetData());
490 Обновляет Dispatch->LoggerNameOffset операцией += с (uint16)AppendName(Name, NameSize)
```

<a id="sym-971514"></a>

## UE::Trace::FDispatchBuilder::SetEventName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 494 · function

```
void UE::Trace::FDispatchBuilder::SetEventName(const ANSICHAR * Name,int32 NameSize)
```

AST · строки 494–498

```
496 Объявляет — auto* Dispatch = (FDispatch*)(Buffer.GetData());
497 Записывает в Dispatch->EventNameOffset значение (uint16)AppendName(Name, NameSize)
```

<a id="sym-971515"></a>

## UE::Trace::FDispatchBuilder::SetFlags

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 501 · function

```
void UE::Trace::FDispatchBuilder::SetFlags(IAnalyzer::EEventFlags Flags)
```

AST · строки 501–505

```
503 Объявляет — auto* Dispatch = (FDispatch*)(Buffer.GetData());
504 Записывает в Dispatch->Flags значение (uint8)Flags
```

<a id="sym-971516"></a>

## UE::Trace::FDispatchBuilder::AddField

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 508 · function

```
FDispatch::FField & UE::Trace::FDispatchBuilder::AddField(const ANSICHAR * Name,int32 NameSize,uint16 Size)
```

Границы Ctags · строки 508–525

```
510 Объявляет — int32 Bufoff = Buffer.AddUninitialized(sizeof(FDispatch::FField));
511 Объявляет — auto* Field = (FDispatch::FField*)(Buffer.GetData() + Bufoff);
512 Записывает в Field->NameOffset значение (uint16)AppendName(Name, NameSize)
513 Записывает в Field->Size значение Size
514 Записывает в Field->RefUid значение 0
516 Объявляет — FFnv1aHash Hash;
517 Вызывает Hash.Add((const uint8*)Name, NameSize)
518 Записывает в Field->Hash значение Hash.Get()
520 Объявляет — auto* Dispatch = (FDispatch*)(Buffer.GetData());
521 Операция — Dispatch->FieldCount++
522 Обновляет Dispatch->EventSize операцией += с Field->Size
524 Возвращает *Field
```

<a id="sym-971517"></a>

## UE::Trace::FDispatchBuilder::AppendName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 528 · function

```
uint32 UE::Trace::FDispatchBuilder::AppendName(const ANSICHAR * Name,int32 NameSize)
```

AST · строки 528–540

```
530 Если (NameSize < 0)
532   Записывает в NameSize значение int32(FCStringAnsi::Strlen(Name))
535 Объявляет — int32 Ret = NameBuffer.AddUninitialized(NameSize + 1);
536 Объявляет — uint8* Out = NameBuffer.GetData() + Ret;
537 Вызывает memcpy(Out, Name, NameSize)
538 Записывает в Out[NameSize] значение '\0'
539 Возвращает Ret
```

<a id="sym-971518"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetId

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 547 · function

```
uint32 UE::Trace::IAnalyzer::FEventTypeInfo::GetId() const
```

Границы Ctags · строки 547–551

```
549 Объявляет — const auto* Inner = (const FDispatch*)this;
550 Возвращает Inner->Uid
```

<a id="sym-971519"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFlags

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 554 · function

```
IAnalyzer::EEventFlags UE::Trace::IAnalyzer::FEventTypeInfo::GetFlags() const
```

Границы Ctags · строки 554–558

```
556 Объявляет — const auto* Inner = (const FDispatch*)this;
557 Возвращает static_cast<IAnalyzer::EEventFlags>(Inner->Flags)
```

<a id="sym-971520"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 561 · function

```
const ANSICHAR * UE::Trace::IAnalyzer::FEventTypeInfo::GetName() const
```

Границы Ctags · строки 561–565

```
563 Объявляет — const auto* Inner = (const FDispatch*)this;
564 Возвращает (const ANSICHAR*)Inner + Inner->EventNameOffset
```

<a id="sym-971521"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetLoggerName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 568 · function

```
const ANSICHAR * UE::Trace::IAnalyzer::FEventTypeInfo::GetLoggerName() const
```

Границы Ctags · строки 568–572

```
570 Объявляет — const auto* Inner = (const FDispatch*)this;
571 Возвращает (const ANSICHAR*)Inner + Inner->LoggerNameOffset
```

<a id="sym-971522"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 575 · function

```
uint32 UE::Trace::IAnalyzer::FEventTypeInfo::GetSize() const
```

Границы Ctags · строки 575–579

```
577 Объявляет — const auto* Inner = (const FDispatch*)this;
578 Возвращает Inner->EventSize
```

<a id="sym-971523"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldCount

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 582 · function

```
uint32 UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldCount() const
```

Границы Ctags · строки 582–586

```
584 Объявляет — const auto* Inner = (const FDispatch*)this;
585 Возвращает Inner->FieldCount
```

<a id="sym-971524"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 589 · function

```
const IAnalyzer::FEventFieldInfo * UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldInfo(uint32 Index) const
```

Границы Ctags · строки 589–598

```
591 Если (Index >= GetFieldCount())
593   Возвращает nullptr
596 Объявляет — const auto* Inner = (const FDispatch*)this;
597 Возвращает (const IAnalyzer::FEventFieldInfo*)(Inner->Fields + Index)
```

<a id="sym-971525"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldIndex

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 601 · function

```
int32 UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldIndex(const ANSICHAR * FieldName) const
```

Границы Ctags · строки 601–605

```
603 Объявляет — const auto* Inner = (const FDispatch*)this;
604 Возвращает Inner->GetFieldIndex(FieldName)
```

<a id="sym-971526"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandleUnchecked

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 608 · function

```
IAnalyzer::FEventFieldHandle UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandleUnchecked(uint32 Index) const
```

Границы Ctags · строки 608–616

```
610 Объявляет — const auto* Inner = (const FDispatch*)this;
611 Если (Index >= Inner->FieldCount)
613   Возвращает FEventFieldHandle { -1 }
615 Возвращает FEventFieldHandle { Inner->Fields[Index].Offset }
```

<a id="sym-971527"></a>

## UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandleImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 619 · function

```
IAnalyzer::FEventFieldHandle UE::Trace::IAnalyzer::FEventTypeInfo::GetFieldHandleImpl(const ANSICHAR * FieldName,int16 & SizeAndType) const
```

Границы Ctags · строки 619–633

```
623 Объявляет — const auto* Inner = (const FDispatch*)this;
624 Объявляет — int32 Index = Inner->GetFieldIndex(FieldName);
625 Если (Index < 0)
627   Возвращает { -1 }
630 Объявляет — const FDispatch::FField& Field = Inner->Fields[Index];
631 Записывает в SizeAndType значение Field.SizeAndType
632 Возвращает { Field.Offset }
```

<a id="sym-971528"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetName

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 640 · function

```
const ANSICHAR * UE::Trace::IAnalyzer::FEventFieldInfo::GetName() const
```

Границы Ctags · строки 640–644

```
642 Объявляет — const auto* Inner = (const FDispatch::FField*)this;
643 Возвращает (const ANSICHAR*)(UPTRINT(Inner) + Inner->NameOffset)
```

<a id="sym-971529"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetType

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 647 · function

```
IAnalyzer::FEventFieldInfo::EType UE::Trace::IAnalyzer::FEventFieldInfo::GetType() const
```

Границы Ctags · строки 647–679

```
649 Объявляет — const auto* Inner = (const FDispatch::FField*)this;
651 Если (Inner->RefUid != 0)
653   Выбор ветви — switch (Inner->Size)
655     Ветка sizeof(uint8)
655       Возвращает EType::Reference8
656     Ветка sizeof(uint16)
656       Возвращает EType::Reference16
657     Ветка sizeof(uint32)
657       Возвращает EType::Reference32
658     Ветка sizeof(uint64)
658       Возвращает EType::Reference64
659     Ветка default
659       Вызывает check(false)
663 Если (Inner->Class == UE::Trace::Protocol0::Field_String)
665   Возвращает (Inner->SizeAndType == 1) ? EType::AnsiString : EType::WideString
668 Если (Inner->SizeAndType > 0)
670   Возвращает EType::Integer
673 Если (Inner->SizeAndType < 0)
675   Возвращает EType::Float
678 Возвращает EType::None
```

<a id="sym-971530"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetTypeSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 682 · function

```
uint8 UE::Trace::IAnalyzer::FEventFieldInfo::GetTypeSize() const
```

Границы Ctags · строки 682–707

```
684 Объявляет — const auto* Inner = (const FDispatch::FField*)this;
686 Если (Inner->RefUid != 0)
688   Возвращает uint8(Inner->Size)
691 Если (Inner->Class == UE::Trace::Protocol0::Field_String)
693   Возвращает 0
696 Если (Inner->SizeAndType > 0)
698   Возвращает uint8(Inner->SizeAndType)
701 Если (Inner->SizeAndType < 0)
703   Возвращает uint8(-Inner->SizeAndType)
706 Возвращает 0
```

<a id="sym-971531"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::IsArray

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 710 · function

```
bool UE::Trace::IAnalyzer::FEventFieldInfo::IsArray() const
```

Границы Ctags · строки 710–714

```
712 Объявляет — const auto* Inner = (const FDispatch::FField*)this;
713 Возвращает Inner->bArray
```

<a id="sym-971532"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::IsSigned

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 717 · function

```
bool UE::Trace::IAnalyzer::FEventFieldInfo::IsSigned() const
```

Границы Ctags · строки 717–721

```
719 Объявляет — const auto* Inner = (const FDispatch::FField*)this;
720 Возвращает (Inner->Class & UE::Trace::Protocol0::Field_Signed) != 0
```

<a id="sym-971533"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetOffset

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 725 · function

```
uint32 UE::Trace::IAnalyzer::FEventFieldInfo::GetOffset() const
```

Границы Ctags · строки 725–729

```
727 Объявляет — const auto* Inner = (const FDispatch::FField*)this;
728 Возвращает Inner->Offset
```

<a id="sym-971534"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 733 · function

```
uint8 UE::Trace::IAnalyzer::FEventFieldInfo::GetSize() const
```

Границы Ctags · строки 733–737

```
735 Объявляет — const auto* Inner = (const FDispatch::FField*)this;
736 Возвращает uint8(Inner->Size)
```

<a id="sym-971535"></a>

## UE::Trace::IAnalyzer::FEventFieldInfo::GetRefUid

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 740 · function

```
uint32 UE::Trace::IAnalyzer::FEventFieldInfo::GetRefUid() const
```

Границы Ctags · строки 740–744

```
742 Объявляет — const auto* Inner = (const FDispatch::FField*)this;
743 Возвращает Inner->RefUid
```

<a id="sym-971536"></a>

## UE::Trace::IAnalyzer::FArrayReader::Num

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 751 · function

```
uint32 UE::Trace::IAnalyzer::FArrayReader::Num() const
```

Границы Ctags · строки 751–757

```
753 Объявляет — const auto* Inner = (const FAuxData*)this;
754 Объявляет — int32 SizeAndType = Inner->FieldSizeAndType;
755 Записывает в SizeAndType значение (SizeAndType < 0) ? -SizeAndType : SizeAndType
756 Возвращает (SizeAndType == 0) ? SizeAndType : (Inner->DataSize / SizeAndType)
```

<a id="sym-971537"></a>

## UE::Trace::IAnalyzer::FArrayReader::GetRawData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 761 · function

```
const uint8 * UE::Trace::IAnalyzer::FArrayReader::GetRawData() const
```

Границы Ctags · строки 761–765

```
763 Объявляет — const auto* Inner = (const FAuxData*)this;
764 Возвращает Inner->Data
```

<a id="sym-971538"></a>

## UE::Trace::IAnalyzer::FArrayReader::GetRawDataSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 770 · function

```
uint32 UE::Trace::IAnalyzer::FArrayReader::GetRawDataSize() const
```

Границы Ctags · строки 770–774

```
772 Объявляет — const auto* Inner = (const FAuxData*)this;
773 Возвращает Inner->DataSize
```

<a id="sym-971539"></a>

## UE::Trace::IAnalyzer::FArrayReader::GetSizeAndType

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 779 · function

```
int8 UE::Trace::IAnalyzer::FArrayReader::GetSizeAndType() const
```

Границы Ctags · строки 779–783

```
781 Объявляет — const auto* Inner = (const FAuxData*)this;
782 Возвращает Inner->FieldSizeAndType
```

<a id="sym-971540"></a>

## UE::Trace::IAnalyzer::FArrayReader::GetImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 787 · function

```
const void * UE::Trace::IAnalyzer::FArrayReader::GetImpl(uint32 Index,int8 & SizeAndType) const
```

Границы Ctags · строки 787–799

```
789 Объявляет — const auto* Inner = (const FAuxData*)this;
790 Записывает в SizeAndType значение Inner->FieldSizeAndType
791 Объявляет — uint32 Count = Num();
792 Если (Index >= Count)
794   Возвращает nullptr
796 Возвращает (SizeAndType < 0) ? Inner->Data + (Index * (-SizeAndType)) : Inner->Data + (Index * SizeAndType)
```

<a id="sym-971541"></a>

## UE::Trace::FEventDataInfo::GetAuxData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 808 · prototype

```
const FAuxData * UE::Trace::FEventDataInfo::GetAuxData(uint32 FieldIndex) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971542)

<a id="sym-971542"></a>

## UE::Trace::FEventDataInfo::GetAuxData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 816 · function

```
const FAuxData * UE::Trace::FEventDataInfo::GetAuxData(uint32 FieldIndex) const
```

AST · строки 816–841

```
818 Объявляет — const auto* Info = (const FEventDataInfo*)this;
819 Если (Info->AuxCollector == nullptr)
821   Возвращает nullptr
824 Перебор — for (FAuxData& Data : *(Info->AuxCollector))
826   Если (Data.FieldIndex == FieldIndex)
828     Если (Data.bFragmented)
830       Вызывает Info->AuxCollector->Defragment(Data)
833     Объявляет — const FDispatch::FField& Field = Info->Dispatch.Fields[FieldIndex];
834     Записывает в Data.FieldSizeAndType значение Field.SizeAndType
835     Записывает в Data.bSigned значение (Field.Class & UE::Trace::Protocol0::Field_Signed) != 0
836     Возвращает &Data
840 Возвращает nullptr
```

<a id="sym-971543"></a>

## UE::Trace::IAnalyzer::FEventData::GetTypeInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 844 · function

```
const IAnalyzer::FEventTypeInfo & UE::Trace::IAnalyzer::FEventData::GetTypeInfo() const
```

Границы Ctags · строки 844–848

```
846 Объявляет — const auto* Info = (const FEventDataInfo*)this;
847 Возвращает (const FEventTypeInfo&)(Info->Dispatch)
```

<a id="sym-971544"></a>

## UE::Trace::IAnalyzer::FEventData::GetArrayImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 851 · function

```
const IAnalyzer::FArrayReader * UE::Trace::IAnalyzer::FEventData::GetArrayImpl(const ANSICHAR * FieldName) const
```

Границы Ctags · строки 851–866

```
853 Объявляет — const auto* Info = (const FEventDataInfo*)this;
855 Объявляет — int32 Index = Info->Dispatch.GetFieldIndex(FieldName);
856 Если (Index >= 0)
858   Если (const FAuxData* Data = Info->GetAuxData(Index))
860     Возвращает (IAnalyzer::FArrayReader*)Data
864 Объявляет — static const FAuxData EmptyAuxData = {};
865 Возвращает (const IAnalyzer::FArrayReader*)&EmptyAuxData
```

<a id="sym-971545"></a>

## UE::Trace::IAnalyzer::FEventData::GetValueImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 869 · function

```
const void * UE::Trace::IAnalyzer::FEventData::GetValueImpl(const ANSICHAR * FieldName,int8 & SizeAndType) const
```

Границы Ctags · строки 869–883

```
871 Объявляет — const auto* Info = (const FEventDataInfo*)this;
872 Объявляет — const auto& Dispatch = Info->Dispatch;
874 Объявляет — int32 Index = Dispatch.GetFieldIndex(FieldName);
875 Если (Index < 0)
877   Возвращает nullptr
880 Объявляет — const auto& Field = Dispatch.Fields[Index];
881 Записывает в SizeAndType значение Field.SizeAndType
882 Возвращает (Info->Ptr + Field.Offset)
```

<a id="sym-971546"></a>

## UE::Trace::IAnalyzer::FEventData::GetString

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 886 · function

```
bool UE::Trace::IAnalyzer::FEventData::GetString(const ANSICHAR * FieldName,FAnsiStringView & Out) const
```

Границы Ctags · строки 886–911

```
888 Объявляет — const auto* Info = (const FEventDataInfo*)this;
889 Объявляет — const auto& Dispatch = Info->Dispatch;
891 Объявляет — int32 Index = Dispatch.GetFieldIndex(FieldName);
892 Если (Index < 0)
894   Возвращает false
897 Объявляет — const auto& Field = Dispatch.Fields[Index];
898 Если (Field.Class != UE::Trace::Protocol0::Field_String || Field.SizeAndType != sizeof(ANSICHAR))
900   Возвращает false
903 Если (const FAuxData* Data = Info->GetAuxData(Index))
905   Записывает в Out значение FAnsiStringView((const ANSICHAR*)(Data->Data), Data->DataSize)
906   Возвращает true
909 Записывает в Out значение FAnsiStringView()
910 Возвращает true
```

<a id="sym-971547"></a>

## UE::Trace::IAnalyzer::FEventData::GetString

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 914 · function

```
bool UE::Trace::IAnalyzer::FEventData::GetString(const ANSICHAR * FieldName,FWideStringView & Out) const
```

Границы Ctags · строки 914–939

```
916 Объявляет — const auto* Info = (const FEventDataInfo*)this;
917 Объявляет — const auto& Dispatch = Info->Dispatch;
919 Объявляет — int32 Index = Dispatch.GetFieldIndex(FieldName);
920 Если (Index < 0)
922   Возвращает false
925 Объявляет — const auto& Field = Dispatch.Fields[Index];
926 Если (Field.Class != UE::Trace::Protocol0::Field_String || Field.SizeAndType != sizeof(WIDECHAR))
928   Возвращает false
931 Если (const FAuxData* Data = Info->GetAuxData(Index))
933   Записывает в Out значение FWideStringView((const WIDECHAR*)(Data->Data), Data->DataSize / sizeof(WIDECHAR))
934   Возвращает true
937 Записывает в Out значение FWideStringView()
938 Возвращает true
```

<a id="sym-971548"></a>

## UE::Trace::IAnalyzer::FEventData::GetString

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 942 · function

```
bool UE::Trace::IAnalyzer::FEventData::GetString(const ANSICHAR * FieldName,FString & Out) const
```

Границы Ctags · строки 942–977

```
944 Объявляет — const auto* Info = (const FEventDataInfo*)this;
945 Объявляет — const auto& Dispatch = Info->Dispatch;
947 Объявляет — int32 Index = Dispatch.GetFieldIndex(FieldName);
948 Если (Index < 0)
950   Возвращает false
953 Объявляет — const auto& Field = Dispatch.Fields[Index];
954 Если (Field.Class == UE::Trace::Protocol0::Field_String)
956   Объявляет — const FAuxData* Data = Info->GetAuxData(Index);
957   Если (Data == nullptr)
959     Записывает в Out значение FString()
960     Возвращает true
963   Если (Field.SizeAndType == sizeof(ANSICHAR))
965     Записывает в Out значение FString::ConstructFromPtrSize((const ANSICHAR*)(Data->Data), Data->DataSize)
966     Возвращает true
969   Если (Field.SizeAndType == sizeof(WIDECHAR))
971     Записывает в Out значение FWideStringView((const WIDECHAR*)(Data->Data), Data->DataSize / sizeof(WIDECHAR))
972     Возвращает true
976 Возвращает false
```

<a id="sym-971549"></a>

## UE::Trace::IAnalyzer::FEventData::GetSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 980 · function

```
uint32 UE::Trace::IAnalyzer::FEventData::GetSize() const
```

Границы Ctags · строки 980–992

```
982 Объявляет — const auto* Info = (const FEventDataInfo*)this;
983 Объявляет — uint32 Size = Info->Size;
984 Если (Info->AuxCollector)
986   Перебор — for (const FAuxData& Data : *(Info->AuxCollector))
988     Обновляет Size операцией += с Data.DataSize
991 Возвращает Size
```

<a id="sym-971550"></a>

## UE::Trace::IAnalyzer::FEventData::SerializeToCbor

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 995 · function

```
void UE::Trace::IAnalyzer::FEventData::SerializeToCbor(TArray<uint8> & Out) const
```

Границы Ctags · строки 995–1007

```
997 Объявляет — const auto* Info = (const FEventDataInfo*)this;
998 Объявляет — uint32 Size = Info->Size;
999 Если (Info->AuxCollector != nullptr)
1001   Перебор — for (FAuxData& Data : *(Info->AuxCollector))
1003     Обновляет Size операцией += с Data.DataSize
1006 Вызывает SerializeToCborImpl(Out, *this, Size)
```

<a id="sym-971551"></a>

## UE::Trace::IAnalyzer::FEventData::GetValueRaw

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1010 · function

```
const void * UE::Trace::IAnalyzer::FEventData::GetValueRaw(FEventFieldHandle Handle) const
```

Границы Ctags · строки 1010–1018

```
1012 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1013 Если (!Handle.IsValid())
1015   Возвращает nullptr
1017 Возвращает Info->Ptr + Handle.Detail
```

<a id="sym-971552"></a>

## UE::Trace::IAnalyzer::FEventData::GetAttachment

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1021 · function

```
const uint8 * UE::Trace::IAnalyzer::FEventData::GetAttachment() const
```

Границы Ctags · строки 1021–1025

```
1023 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1024 Возвращает Info->Ptr + Info->Dispatch.EventSize
```

<a id="sym-971553"></a>

## UE::Trace::IAnalyzer::FEventData::GetAttachmentSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1028 · function

```
uint32 UE::Trace::IAnalyzer::FEventData::GetAttachmentSize() const
```

Границы Ctags · строки 1028–1032

```
1030 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1031 Возвращает Info->Size - Info->Dispatch.EventSize
```

<a id="sym-971554"></a>

## UE::Trace::IAnalyzer::FEventData::GetRawPointer

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1036 · function

```
const uint8 * UE::Trace::IAnalyzer::FEventData::GetRawPointer() const
```

Границы Ctags · строки 1036–1040

```
1038 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1039 Возвращает Info->Ptr
```

<a id="sym-971555"></a>

## UE::Trace::IAnalyzer::FEventData::GetRawSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1045 · function

```
uint32 UE::Trace::IAnalyzer::FEventData::GetRawSize() const
```

Границы Ctags · строки 1045–1049

```
1047 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1048 Возвращает Info->Size
```

<a id="sym-971556"></a>

## UE::Trace::IAnalyzer::FEventData::GetAuxSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1054 · function

```
uint32 UE::Trace::IAnalyzer::FEventData::GetAuxSize() const
```

Границы Ctags · строки 1054–1076

```
1056 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1058 Если (Info->Dispatch.MaybeHasAux())
1060   Объявляет — uint32 Size = 0;
1061   Если (Info->AuxCollector)
1063     Перебор — for (FAuxData& Data : *(Info->AuxCollector))
1065       Обновляет Size операцией += с 4
1066       Обновляет Size операцией += с Data.DataSize
1069   Операция — ++Size
1070   Возвращает Size
1072 Иначе
1074   Возвращает 0
```

<a id="sym-971557"></a>

## UE::Trace::IAnalyzer::FEventData::GetTotalSize

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1081 · function

```
uint32 UE::Trace::IAnalyzer::FEventData::GetTotalSize(IAnalyzer::EStyle Style,const IAnalyzer::FOnEventContext & Context,uint32 ProtocolVersion) const
```

Границы Ctags · строки 1081–1156

```
1083 Объявляет — uint32 Size = 0;
1085 Если (Style == EStyle::EnterScope)
1088   Если (Context.EventTime.GetTimestamp() == 0)
1090     Записывает в Size значение 1
1092   Иначе
1094     Записывает в Size значение 8
1097 Иначе
1097   Если (Style == EStyle::LeaveScope)
1100     Если (Context.EventTime.GetTimestamp() == 0)
1102       Возвращает 1
1104     Иначе
1106       Возвращает 8
1110 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1112 Объявляет — const uint16 KnownEventUids = (ProtocolVersion >= 5) ? Protocol5::EKnownEventUids::User : (ProtocolVersion == 4) ? Protocol4::EKnownEventUids::User : 0;
1114 Операция — static_assert(Protocol6::EKnownEventUids::User == Protocol5::EKnownEventUids::User, "Protocol6::EKnownEventUids::User");
1115 Операция — static_assert(Protocol7::EKnownEventUids::User == Protocol5::EKnownEventUids::User, "Protocol7::EKnownEventUids::User");
1118 Если (Info->Dispatch.Uid < KnownEventUids)
1120   Обновляет Size операцией += с 1
1122 Иначе
1122   Если (Info->Dispatch.IsImportant())
1124     Обновляет Size операцией += с 4
1126   Иначе
1126     Если (Info->Dispatch.IsNoSync())
1128       Если (ProtocolVersion < 5)
1130         Обновляет Size операцией += с 4
1132       Иначе
1134         Обновляет Size операцией += с 2
1137     Иначе
1139       Если (ProtocolVersion < 5)
1141         Обновляет Size операцией += с 7
1143       Иначе
1145         Обновляет Size операцией += с 2 + 3
1150 Обновляет Size операцией += с Info->Size
1153 Обновляет Size операцией += с GetAuxSize()
1155 Возвращает Size
```

<a id="sym-971558"></a>

## UE::Trace::IAnalyzer::FEventData::IsDefinitionImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1160 · function

```
bool UE::Trace::IAnalyzer::FEventData::IsDefinitionImpl(uint32 & OutTypeId) const
```

Границы Ctags · строки 1160–1165

```
1162 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1163 Записывает в OutTypeId значение Info->Dispatch.Uid
1164 Возвращает Info->Dispatch.IsDefinition()
```

<a id="sym-971559"></a>

## UE::Trace::IAnalyzer::FEventData::GetReferenceValueImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1168 · function

```
const void * UE::Trace::IAnalyzer::FEventData::GetReferenceValueImpl(const char * FieldName,uint16 & OutSizeType,uint32 & OutTypeUid) const
```

Границы Ctags · строки 1168–1187

```
1170 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1171 Объявляет — const auto& Dispatch = Info->Dispatch;
1173 Объявляет — const int32 Index = Dispatch.GetFieldIndex(FieldName);
1174 Если (Index < 0)
1176   Возвращает nullptr
1179 Объявляет — const auto& Field = Dispatch.Fields[Index];
1180 Если (Field.RefUid)
1182   Записывает в OutSizeType значение Field.SizeAndType
1183   Записывает в OutTypeUid значение Field.RefUid
1184   Возвращает (Info->Ptr + Field.Offset)
1186 Возвращает nullptr
```

<a id="sym-971560"></a>

## UE::Trace::IAnalyzer::FEventData::GetReferenceValueImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1190 · function

```
const void * UE::Trace::IAnalyzer::FEventData::GetReferenceValueImpl(uint32 FieldIndex,uint32 & OutTypeUid) const
```

Границы Ctags · строки 1190–1201

```
1192 Объявляет — const auto* Info = (const FEventDataInfo*)this;
1193 Объявляет — const auto& Dispatch = Info->Dispatch;
1194 Объявляет — const auto& Field = Dispatch.Fields[FieldIndex];
1195 Если (Field.RefUid)
1197   Записывает в OutTypeUid значение Field.RefUid
1198   Возвращает (Info->Ptr + Field.Offset)
1200 Возвращает nullptr
```

<a id="sym-971561"></a>

## UE::Trace::FTypeRegistry::~FTypeRegistry

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1213 · prototype

```
UE::Trace::FTypeRegistry::~FTypeRegistry()
```

[Разбор связанной реализации](symbols-0972.md#sym-971568)

<a id="sym-971562"></a>

## UE::Trace::FTypeRegistry::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1214 · prototype

```
const FTypeInfo * UE::Trace::FTypeRegistry::Add(const void * TraceData,uint32 Version)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1305](symbols-0972.md#sym-971571) · [строка 1392](symbols-0972.md#sym-971572)

<a id="sym-971563"></a>

## UE::Trace::FTypeRegistry::AddVersion4

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1215 · prototype

```
const FTypeInfo * UE::Trace::FTypeRegistry::AddVersion4(const void * TraceData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1239](symbols-0972.md#sym-971569)

<a id="sym-971564"></a>

## UE::Trace::FTypeRegistry::AddVersion6

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1216 · prototype

```
const FTypeInfo * UE::Trace::FTypeRegistry::AddVersion6(const void * TraceData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1241](symbols-0972.md#sym-971569)

<a id="sym-971565"></a>

## UE::Trace::FTypeRegistry::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1217 · prototype

```
void UE::Trace::FTypeRegistry::Add(FTypeInfo * TypeInfo)
```

[Разбор связанной реализации](symbols-0972.md#sym-971573)

<a id="sym-971566"></a>

## UE::Trace::FTypeRegistry::Get

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1218 · prototype

```
const FTypeInfo * UE::Trace::FTypeRegistry::Get(uint32 Uid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-971567"></a>

## UE::Trace::FTypeRegistry::IsUidValid

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1219 · prototype

```
bool UE::Trace::FTypeRegistry::IsUidValid(uint32 Uid) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971574)

<a id="sym-971568"></a>

## UE::Trace::FTypeRegistry::~FTypeRegistry

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1226 · function

```
UE::Trace::FTypeRegistry::~FTypeRegistry()
```

AST · строки 1226–1232

```
1228 Перебор — for (FTypeInfo* TypeInfo : TypeInfos)
1230   Вызывает FMemory::Free(TypeInfo)
```

<a id="sym-971569"></a>

## UE::Trace::FTypeRegistry::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1235 · function

```
const FTypeRegistry::FTypeInfo * UE::Trace::FTypeRegistry::Add(const void * TraceData,uint32 Version)
```

AST · строки 1235–1247

```
1237 Выбор ветви — switch(Version)
1239   Ветка 0
1239     Возвращает AddVersion4(TraceData)
1240   Ветка 4
1240     Возвращает AddVersion4(TraceData)
1241   Ветка 6
1241     Возвращает AddVersion6(TraceData)
1242   Ветка 7
1242     Возвращает AddVersion6(TraceData)
1243   Ветка default
1244     Вызывает check(false)
1246 Возвращает nullptr
```

<a id="sym-971570"></a>

## UE::Trace::FTypeRegistry::Get

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1250 · function

```
const FTypeRegistry::FTypeInfo * UE::Trace::FTypeRegistry::Get(uint32 Uid) const
```

AST · строки 1250–1258

```
1252 Если (Uid >= uint32(TypeInfos.Num()))
1254   Возвращает nullptr
1257 Возвращает TypeInfos[Uid]
```

<a id="sym-971571"></a>

## UE::Trace::FTypeRegistry::AddVersion4

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1261 · function

```
const FTypeRegistry::FTypeInfo * UE::Trace::FTypeRegistry::AddVersion4(const void * TraceData)
```

AST · строки 1261–1308

```
1263 Объявляет — FDispatchBuilder Builder;
1265 Объявляет — const auto& NewEvent = *(Protocol4::FNewEventEvent*)(TraceData);
1267 Объявляет — const auto* NameCursor = (const ANSICHAR*)(NewEvent.Fields + NewEvent.FieldCount);
1269 Вызывает Builder.SetLoggerName(NameCursor, NewEvent.LoggerNameSize)
1270 Обновляет NameCursor операцией += с NewEvent.LoggerNameSize
1272 Вызывает Builder.SetEventName(NameCursor, NewEvent.EventNameSize)
1273 Обновляет NameCursor операцией += с NewEvent.EventNameSize
1274 Вызывает Builder.SetUid(NewEvent.EventUid)
1277 Цикл — for (int32 i = 0, n = NewEvent.FieldCount; i < n; ++i)
1279   Объявляет — const auto& Field = NewEvent.Fields[i];
1281   Объявляет — int8 TypeSize = (int8)(1 << (Field.TypeInfo & Protocol0::Field_Pow2SizeMask));
1282   Если (Field.TypeInfo & Protocol0::Field_Float)
1284     Записывает в TypeSize значение static_cast<int8>(-TypeSize)
1287   Объявляет — auto& OutField = Builder.AddField(NameCursor, Field.NameSize, Field.Size);
1288   Записывает в OutField.Offset значение Field.Offset
1289   Записывает в OutField.SizeAndType значение TypeSize
1291   Записывает в OutField.Class значение Field.TypeInfo & Protocol0::Field_SpecialMask
1292   Записывает в OutField.bArray значение !!(Field.TypeInfo & Protocol0::Field_Array)
1294   Обновляет NameCursor операцией += с Field.NameSize
1299 Операция — static_assert((uint8)UE::Trace::Protocol1::EEventFlags::Important == (uint8)IAnalyzer::EEventFlags::Important, "");
1300 Операция — static_assert((uint8)UE::Trace::Protocol1::EEventFlags::MaybeHasAux == (uint8)IAnalyzer::EEventFlags::MaybeHasAux, "");
1301 Операция — static_assert((uint8)UE::Trace::Protocol1::EEventFlags::NoSync == (uint8)IAnalyzer::EEventFlags::NoSync, "");
1302 Вызывает Builder.SetFlags(static_cast<IAnalyzer::EEventFlags>(NewEvent.Flags))
1304 Объявляет — FTypeInfo* TypeInfo = Builder.Finalize();
1305 Вызывает Add(TypeInfo)
1307 Возвращает TypeInfo
```

<a id="sym-971572"></a>

## UE::Trace::FTypeRegistry::AddVersion6

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1311 · function

```
const FTypeRegistry::FTypeInfo * UE::Trace::FTypeRegistry::AddVersion6(const void * TraceData)
```

AST · строки 1311–1395

```
1313 Объявляет — using namespace Protocol6;
1314 Объявляет — FDispatchBuilder Builder;
1316 Объявляет — const auto& NewEvent = *(FNewEventEvent*)(TraceData);
1318 Объявляет — const auto* NameCursor = (const ANSICHAR*)(NewEvent.Fields + NewEvent.FieldCount);
1320 Вызывает Builder.SetLoggerName(NameCursor, NewEvent.LoggerNameSize)
1321 Обновляет NameCursor операцией += с NewEvent.LoggerNameSize
1323 Вызывает Builder.SetEventName(NameCursor, NewEvent.EventNameSize)
1324 Обновляет NameCursor операцией += с NewEvent.EventNameSize
1325 Вызывает Builder.SetUid(NewEvent.EventUid)
1328 Цикл — for (int32 i = 0, n = NewEvent.FieldCount; i < n; ++i)
1330   Объявляет — const auto& Field = NewEvent.Fields[i];
1331   Если (Field.FieldType == EFieldFamily::Regular)
1333     Объявляет — int8 TypeSize = (int8)(1 << (Field.Regular.TypeInfo & Protocol0::Field_Pow2SizeMask));
1334     Если (Field.Regular.TypeInfo & Protocol0::Field_Float)
1336       Записывает в TypeSize значение static_cast<int8>(-TypeSize)
1339     Объявляет — auto& OutField = Builder.AddField(NameCursor, Field.Regular.NameSize, Field.Regular.Size);
1340     Записывает в OutField.Offset значение Field.Regular.Offset
1341     Записывает в OutField.SizeAndType значение TypeSize
1343     Записывает в OutField.Class значение Field.Regular.TypeInfo & Protocol0::Field_SpecialMask
1344     Записывает в OutField.bArray значение !!(Field.Regular.TypeInfo & Protocol0::Field_Array)
1346     Обновляет NameCursor операцией += с Field.Regular.NameSize
1348   Иначе
1348     Если (Field.FieldType == EFieldFamily::Reference)
1350       Вызывает check((Field.Reference.TypeInfo & Protocol0::Field_CategoryMask) == Protocol0::Field_Integer)
1351       Объявляет — const int8 TypeSize = (int8)(1 << (Field.Reference.TypeInfo & Protocol0::Field_Pow2SizeMask));
1353       Объявляет — auto& OutField = Builder.AddField(NameCursor, Field.Reference.NameSize, TypeSize);
1354       Записывает в OutField.Offset значение Field.Reference.Offset
1355       Записывает в OutField.SizeAndType значение TypeSize
1356       Записывает в OutField.RefUid значение uint32(Field.Reference.RefUid)
1357       Записывает в OutField.Class значение 0
1358       Записывает в OutField.bArray значение false
1360       Обновляет NameCursor операцией += с Field.Reference.NameSize
1362     Иначе
1362       Если (Field.FieldType == EFieldFamily::DefinitionId)
1364         Вызывает check((Field.DefinitionId.TypeInfo & Protocol0::Field_CategoryMask) == Protocol0::Field_Integer)
1365         Объявляет — const int8 TypeSize = (int8)(1 << (Field.DefinitionId.TypeInfo & Protocol0::Field_Pow2SizeMask));
1367         Объявляет — auto DefinitionIdFieldName = ANSITEXTVIEW("DefinitionId");
1368         Объявляет — auto& OutField = Builder.AddField(DefinitionIdFieldName.GetData(), DefinitionIdFieldName.Len(), TypeSize);
1369         Записывает в OutField.Offset значение Field.DefinitionId.Offset
1370         Записывает в OutField.SizeAndType значение TypeSize
1371         Записывает в OutField.RefUid значение NewEvent.EventUid
1372         Записывает в OutField.Class значение 0
1373         Записывает в OutField.bArray значение false
1375       Иначе
1378         Переходит к следующей итерации — continue;
1384 Операция — static_assert((uint8)UE::Trace::Protocol6::EEventFlags::None == (uint8)IAnalyzer::EEventFlags::None, "");
1385 Операция — static_assert((uint8)UE::Trace::Protocol6::EEventFlags::Important == (uint8)IAnalyzer::EEventFlags::Important, "");
1386 Операция — static_assert((uint8)UE::Trace::Protocol6::EEventFlags::MaybeHasAux == (uint8)IAnalyzer::EEventFlags::MaybeHasAux, "");
1387 Операция — static_assert((uint8)UE::Trace::Protocol6::EEventFlags::NoSync == (uint8)IAnalyzer::EEventFlags::NoSync, "");
1388 Операция — static_assert((uint8)UE::Trace::Protocol6::EEventFlags::Definition == (uint8)IAnalyzer::EEventFlags::Definition, "");
1389 Вызывает Builder.SetFlags(static_cast<IAnalyzer::EEventFlags>(NewEvent.Flags))
1391 Объявляет — FTypeInfo* TypeInfo = Builder.Finalize();
1392 Вызывает Add(TypeInfo)
1394 Возвращает TypeInfo
```

<a id="sym-971573"></a>

## UE::Trace::FTypeRegistry::Add

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1398 · function

```
void UE::Trace::FTypeRegistry::Add(FTypeInfo * TypeInfo)
```

AST · строки 1398–1424

```
1402 Объявляет — uint16 Uid = TypeInfo->Uid;
1403 Если (Uid < uint32(TypeInfos.Num()))
1405   Если (TypeInfos[Uid] != nullptr)
1407     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Warning: Override type for Uid=%u", uint32(Uid))
1408     Вызывает FMemory::Free(TypeInfos[Uid])
1409     Записывает в TypeInfos[Uid] значение nullptr
1412 Иначе
1414   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
1415     Если (Uid > TypeInfos.Num() + 100)
1417       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Warning: Unexpected large Uid=%u", uint32(Uid))
1420   Вызывает TypeInfos.SetNum(Uid + 1)
1423 Записывает в TypeInfos[Uid] значение TypeInfo
```

<a id="sym-971574"></a>

## UE::Trace::FTypeRegistry::IsUidValid

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1427 · function

```
bool UE::Trace::FTypeRegistry::IsUidValid(uint32 Uid) const
```

AST · строки 1427–1430

```
1429 Возвращает (Uid < uint32(TypeInfos.Num())) && (TypeInfos[Uid] != nullptr)
```

<a id="sym-971575"></a>

## UE::Trace::FAnalyzerHub::End

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1436 · prototype

```
void UE::Trace::FAnalyzerHub::End()
```

[Разбор связанной реализации](symbols-0972.md#sym-971587)

<a id="sym-971576"></a>

## UE::Trace::FAnalyzerHub::SetAnalyzers

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1437 · prototype

```
void UE::Trace::FAnalyzerHub::SetAnalyzers(TArray<IAnalyzer * > && InAnalyzers)
```

[Разбор связанной реализации](symbols-0972.md#sym-971588)

<a id="sym-971577"></a>

## UE::Trace::FAnalyzerHub::GetActiveAnalyzerNum

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1438 · prototype

```
uint32 UE::Trace::FAnalyzerHub::GetActiveAnalyzerNum() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971589)

<a id="sym-971578"></a>

## UE::Trace::FAnalyzerHub::OnNewType

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1439 · prototype

```
void UE::Trace::FAnalyzerHub::OnNewType(const FTypeRegistry::FTypeInfo * TypeInfo)
```

[Разбор связанной реализации](symbols-0972.md#sym-971592)

<a id="sym-971579"></a>

## UE::Trace::FAnalyzerHub::OnEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1440 · prototype

```
void UE::Trace::FAnalyzerHub::OnEvent(const FTypeRegistry::FTypeInfo & TypeInfo,IAnalyzer::EStyle Style,const IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971596)

<a id="sym-971580"></a>

## UE::Trace::FAnalyzerHub::OnThreadInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1441 · prototype

```
void UE::Trace::FAnalyzerHub::OnThreadInfo(const FThreads::FInfo & ThreadInfo)
```

[Разбор связанной реализации](symbols-0972.md#sym-971598)

<a id="sym-971581"></a>

## UE::Trace::FAnalyzerHub::OnVersion

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1442 · prototype

```
void UE::Trace::FAnalyzerHub::OnVersion(uint32 TransportVersion,uint32 ProtocolVersion)
```

[Разбор связанной реализации](symbols-0972.md#sym-971599)

<a id="sym-971582"></a>

## UE::Trace::FAnalyzerHub::BuildRoutes

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1445 · prototype

```
void UE::Trace::FAnalyzerHub::BuildRoutes()
```

[Разбор связанной реализации](symbols-0972.md#sym-971600)

<a id="sym-971583"></a>

## UE::Trace::FAnalyzerHub::AddRoute

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1446 · prototype

```
void UE::Trace::FAnalyzerHub::AddRoute(uint16 AnalyzerIndex,uint16 Id,const ANSICHAR * Logger,const ANSICHAR * Event,bool bScoped)
```

[Разбор связанной реализации](symbols-0972.md#sym-971608)

<a id="sym-971584"></a>

## UE::Trace::FAnalyzerHub::GetRouteIndex

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1447 · prototype

```
int32 UE::Trace::FAnalyzerHub::GetRouteIndex(const FTypeRegistry::FTypeInfo & TypeInfo)
```

[Разбор связанной реализации](symbols-0972.md#sym-971590)

<a id="sym-971585"></a>

## UE::Trace::FAnalyzerHub::RetireAnalyzer

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1448 · prototype

```
void UE::Trace::FAnalyzerHub::RetireAnalyzer(IAnalyzer * Analyzer)
```

[Разбор связанной реализации](symbols-0972.md#sym-971607)

<a id="sym-971586"></a>

## UE::Trace::FAnalyzerHub::ForEachRoute

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1450 · prototype

```
void UE::Trace::FAnalyzerHub::ForEachRoute(uint32 RouteIndex,bool bScoped,ImplType && Impl) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971591)

<a id="sym-971587"></a>

## UE::Trace::FAnalyzerHub::End

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1477 · function

```
void UE::Trace::FAnalyzerHub::End()
```

AST · строки 1477–1486

```
1479 Перебор — for (IAnalyzer* Analyzer : Analyzers)
1481   Если (Analyzer != nullptr)
1483     Вызывает Analyzer->OnAnalysisEnd()
```

<a id="sym-971588"></a>

## UE::Trace::FAnalyzerHub::SetAnalyzers

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1489 · function

```
void UE::Trace::FAnalyzerHub::SetAnalyzers(TArray<IAnalyzer * > && InAnalyzers)
```

AST · строки 1489–1493

```
1491 Записывает в Analyzers значение MoveTemp(InAnalyzers)
1492 Вызывает BuildRoutes()
```

<a id="sym-971589"></a>

## UE::Trace::FAnalyzerHub::GetActiveAnalyzerNum

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1496 · function

```
uint32 UE::Trace::FAnalyzerHub::GetActiveAnalyzerNum() const
```

AST · строки 1496–1504

```
1498 Объявляет — uint32 Count = 0;
1499 Перебор — for (IAnalyzer* Analyzer : Analyzers)
1501   Обновляет Count операцией += с (Analyzer != nullptr)
1503 Возвращает Count
```

<a id="sym-971590"></a>

## UE::Trace::FAnalyzerHub::GetRouteIndex

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1507 · function

```
int32 UE::Trace::FAnalyzerHub::GetRouteIndex(const FTypeRegistry::FTypeInfo & TypeInfo)
```

AST · строки 1507–1515

```
1509 Если (TypeInfo.Uid >= uint32(TypeToRoute.Num()))
1511   Возвращает -1
1514 Возвращает int32(TypeToRoute[TypeInfo.Uid]) - 1
```

<a id="sym-971591"></a>

## UE::Trace::FAnalyzerHub::ForEachRoute

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1519 · function

```
void UE::Trace::FAnalyzerHub::ForEachRoute(uint32 RouteIndex,bool bScoped,ImplType && Impl) const
```

AST · строки 1519–1548

```
1521 Объявляет — uint32 RouteCount = Routes.Num();
1522 Если (RouteIndex >= RouteCount)
1524   Завершает вызов без значения
1527 Объявляет — const FRoute* FirstRoute = Routes.GetData();
1528 Объявляет — const FRoute* Route = FirstRoute + RouteIndex;
1529 Тело цикла — do
1531   Объявляет — const FRoute* NextRoute = FirstRoute + Route->Parent;
1532   Цикл — for (uint32 n = Route->Count; n--; ++Route)
1534     Если (Route->bScoped != (bScoped == true))
1536       Переходит к следующей итерации — continue;
1539     Объявляет — IAnalyzer* Analyzer = Analyzers[Route->AnalyzerIndex];
1540     Если (Analyzer != nullptr)
1542       Вызывает Impl(Analyzer, Route->Id)
1545   Записывает в Route значение NextRoute
1529 Условие продолжения — (Route >= FirstRoute)
```

<a id="sym-971592"></a>

## UE::Trace::FAnalyzerHub::OnNewType

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1551 · function

```
void UE::Trace::FAnalyzerHub::OnNewType(const FTypeRegistry::FTypeInfo * TypeInfo)
```

AST · строки 1551–1600

```
1554 Объявляет — auto FindRoute = [this] (uint32 Hash) { int32 Index = Algo::LowerBoundBy(Routes, Hash, [] (const FRoute& Route) { return Route.Hash; }); return (Index < Routes.Num() && Routes[Index].Hash == Hash) ? Index : -1; };
1560 Объявляет — int32 FirstRoute = FindRoute(TypeInfo->Hash);
1561 Если (FirstRoute < 0)
1563   Объявляет — FFnv1aHash LoggerHash;
1564   Вызывает LoggerHash.Add((const ANSICHAR*)TypeInfo + TypeInfo->LoggerNameOffset)
1565   Если ((FirstRoute = FindRoute(LoggerHash.Get())) < 0)
1567     Записывает в FirstRoute значение FindRoute(FFnv1aHash().Get())
1571 Объявляет — uint16 Uid = TypeInfo->Uid;
1572 Если (Uid >= uint16(TypeToRoute.Num()))
1574   Вызывает TypeToRoute.SetNumZeroed(Uid + 32)
1577 Записывает в TypeToRoute[Uid] значение uint16(FirstRoute + 1)
1579 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
1580   Объявляет — const IAnalyzer::FEventTypeInfo& EventTypeInfo = *(IAnalyzer::FEventTypeInfo*)TypeInfo;
1581   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("NewEvent: Uid=%u (%s.%s) Flags=%s%s%s%s", EventTypeInfo.GetId(), EventTypeInfo.GetLoggerName(), EventTypeInfo.GetName(), EventTypeInfo.IsDefinition() ? "Definition|" : "", EventTypeInfo.IsImportant() ? "Important|" : "", EventTypeInfo.MaybeHasAux() ? "MaybeHasAux|" : "", EventTypeInfo.IsNoSync() ? "NoSync" : "Sync")
1590 Если (FirstRoute >= 0)
1592   Вызывает ForEachRoute(FirstRoute, false, [&] (IAnalyzer* Analyzer, uint16 RouteId) { if (!Analyzer->OnNewEvent(RouteId, *(IAnalyzer::FEventTypeInfo*)TypeInfo)) { RetireAnalyzer(Analyzer); } })
```

<a id="sym-971593"></a>

## UE::Trace::FAnalyzerHub::OnNewType::__anon2e3a48200302

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1555 · function

```
UE::Trace::FAnalyzerHub::OnNewType::__anon2e3a48200302(uint32 Hash)
```

Лямбда AST · строки 1555–1558

```
1554 Захват лямбды — [this]
1556 Объявляет — int32 Index = Algo::LowerBoundBy(Routes, Hash, [] (const FRoute& Route) { return Route.Hash; });
1557 Возвращает (Index < Routes.Num() && Routes[Index].Hash == Hash) ? Index : -1
```

<a id="sym-971594"></a>

## UE::Trace::FAnalyzerHub::OnNewType::__anon2e3a48200302::__anon2e3a48200402

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1556 · function

```
UE::Trace::FAnalyzerHub::OnNewType::__anon2e3a48200302::__anon2e3a48200402(const FRoute& Route)
```

Лямбда AST · строки 1556–1556

```
1556 Захват лямбды — []
1556 Возвращает Route.Hash
```

<a id="sym-971595"></a>

## UE::Trace::FAnalyzerHub::OnNewType::__anon2e3a48200502

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1593 · function

```
UE::Trace::FAnalyzerHub::OnNewType::__anon2e3a48200502(IAnalyzer* Analyzer, uint16 RouteId)
```

Лямбда AST · строки 1593–1598

```
1592 Захват лямбды — [&]
1594 Если (!Analyzer->OnNewEvent(RouteId, *(IAnalyzer::FEventTypeInfo*)TypeInfo))
1596   Вызывает RetireAnalyzer(Analyzer)
```

<a id="sym-971596"></a>

## UE::Trace::FAnalyzerHub::OnEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1603 · function

```
void UE::Trace::FAnalyzerHub::OnEvent(const FTypeRegistry::FTypeInfo & TypeInfo,const IAnalyzer::EStyle Style,const IAnalyzer::FOnEventContext & Context)
```

AST · строки 1603–1622

```
1608 Объявляет — int32 RouteIndex = GetRouteIndex(TypeInfo);
1609 Если (RouteIndex < 0)
1611   Завершает вызов без значения
1614 Объявляет — bool bScoped = (Style != IAnalyzer::EStyle::Normal);
1615 Вызывает ForEachRoute(RouteIndex, bScoped, [&] (IAnalyzer* Analyzer, uint16 RouteId) { if (!Analyzer->OnEvent(RouteId, Style, Context)) { RetireAnalyzer(Analyzer); } })
```

<a id="sym-971597"></a>

## UE::Trace::FAnalyzerHub::OnEvent::__anon2e3a48200602

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1616 · function

```
UE::Trace::FAnalyzerHub::OnEvent::__anon2e3a48200602(IAnalyzer* Analyzer, uint16 RouteId)
```

Лямбда AST · строки 1616–1621

```
1615 Захват лямбды — [&]
1617 Если (!Analyzer->OnEvent(RouteId, Style, Context))
1619   Вызывает RetireAnalyzer(Analyzer)
```

<a id="sym-971598"></a>

## UE::Trace::FAnalyzerHub::OnThreadInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1625 · function

```
void UE::Trace::FAnalyzerHub::OnThreadInfo(const FThreads::FInfo & ThreadInfo)
```

AST · строки 1625–1635

```
1627 Объявляет — const auto& OuterThreadInfo = (IAnalyzer::FThreadInfo&)ThreadInfo;
1628 Перебор — for (IAnalyzer* Analyzer : Analyzers)
1630   Если (Analyzer != nullptr)
1632     Вызывает Analyzer->OnThreadInfo(OuterThreadInfo)
```

<a id="sym-971599"></a>

## UE::Trace::FAnalyzerHub::OnVersion

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1638 · function

```
void UE::Trace::FAnalyzerHub::OnVersion(uint32 TransportVersion,uint32 ProtocolVersion)
```

AST · строки 1638–1647

```
1640 Перебор — for (IAnalyzer* Analyzer : Analyzers)
1642   Если (Analyzer != nullptr)
1644     Вызывает Analyzer->OnVersion(TransportVersion, ProtocolVersion)
```

<a id="sym-971600"></a>

## UE::Trace::FAnalyzerHub::BuildRoutes

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1650 · function

```
void UE::Trace::FAnalyzerHub::BuildRoutes()
```

AST · строки 1650–1730

```
1653 Объявляет — struct : public IAnalyzer::FInterfaceBuilder { virtual void RouteEvent(uint16 RouteId, const ANSICHAR* Logger, const ANSICHAR* Event, bool bScoped) override { Self->AddRoute(AnalyzerIndex, RouteId, Logger, Event, bScoped); } virtual void RouteLoggerEvents(uint16 RouteId, const ANSICHAR* Logger, bool bScoped) override { Self->AddRoute(AnalyzerIndex, RouteId, Logger, "", bScoped); } virtual void RouteAllEvents(uint16 RouteId, bool bScoped) override { Self->AddRoute(AnalyzerIndex, RouteId, "", "", bScoped); } FAnalyzerHub* Self; uint16 AnalyzerIndex; } Builder;
1673 Записывает в Builder.Self значение this
1675 Объявляет — IAnalyzer::FOnAnalysisContext OnAnalysisContext = { Builder };
1676 Цикл — for (uint16 i = 0, n = uint16(Analyzers.Num()); i < n; ++i)
1678   Объявляет — uint32 RouteCount = Routes.Num();
1680   Записывает в Builder.AnalyzerIndex значение i
1681   Объявляет — IAnalyzer* Analyzer = Analyzers[i];
1682   Вызывает Analyzer->OnAnalysisBegin(OnAnalysisContext)
1685   Если (RouteCount == Routes.Num())
1687     Вызывает RetireAnalyzer(Analyzer)
1692 Объявляет — auto RouteProjection = [] (const FRoute& Route) { return Route.Hash; };
1693 Вызывает Algo::SortBy(Routes, RouteProjection)
1695 Объявляет — auto FindRoute = [this, &RouteProjection] (uint32 Hash) { int32 Index = Algo::LowerBoundBy(Routes, Hash, RouteProjection); return (Index < Routes.Num() && Routes[Index].Hash == Hash) ? Index : -1; };
1701 Объявляет — int32 AllEventsIndex = FindRoute(FFnv1aHash().Get());
1702 Объявляет — auto FixupRoute = [this, &FindRoute, AllEventsIndex] (FRoute* Route) { if (Route->ParentHash) { int32 ParentIndex = FindRoute(Route->ParentHash); Route->Parent = int16((ParentIndex < 0) ? AllEventsIndex : ParentIndex); } else { Route->Parent = -1; } Route->Count = 1; return Route; };
1717 Объявляет — FRoute* Cursor = FixupRoute(Routes.GetData());
1718 Цикл — for (uint16 i = 1, n = uint16(Routes.Num()); i < n; ++i)
1720   Объявляет — FRoute* Route = Routes.GetData() + i;
1721   Если (Route->Hash == Cursor->Hash)
1723     Операция — Cursor->Count++
1725   Иначе
1727     Записывает в Cursor значение FixupRoute(Route)
```

<a id="sym-971601"></a>

## UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200708::RouteEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1655 · function

```
void UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200708::RouteEvent(uint16 RouteId,const ANSICHAR * Logger,const ANSICHAR * Event,bool bScoped)
```

Передаёт управление Self->AddRoute с аргументами AnalyzerIndex, RouteId, Logger, Event, bScoped. Сам вызов записан как отдельная инструкция.

AST · строки 1655–1658

```
1657 Вызывает Self->AddRoute(AnalyzerIndex, RouteId, Logger, Event, bScoped)
```

<a id="sym-971602"></a>

## UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200708::RouteLoggerEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1660 · function

```
void UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200708::RouteLoggerEvents(uint16 RouteId,const ANSICHAR * Logger,bool bScoped)
```

Передаёт управление Self->AddRoute с аргументами AnalyzerIndex, RouteId, Logger, "", bScoped. Сам вызов записан как отдельная инструкция.

AST · строки 1660–1663

```
1662 Вызывает Self->AddRoute(AnalyzerIndex, RouteId, Logger, "", bScoped)
```

<a id="sym-971603"></a>

## UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200708::RouteAllEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1665 · function

```
void UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200708::RouteAllEvents(uint16 RouteId,bool bScoped)
```

Передаёт управление Self->AddRoute с аргументами AnalyzerIndex, RouteId, "", "", bScoped. Сам вызов записан как отдельная инструкция.

AST · строки 1665–1668

```
1667 Вызывает Self->AddRoute(AnalyzerIndex, RouteId, "", "", bScoped)
```

<a id="sym-971604"></a>

## UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200802

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1692 · function

```
UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200802(const FRoute& Route)
```

Лямбда AST · строки 1692–1692

```
1692 Захват лямбды — []
1692 Возвращает Route.Hash
```

<a id="sym-971605"></a>

## UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200902

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1696 · function

```
UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200902(uint32 Hash)
```

Лямбда AST · строки 1696–1699

```
1695 Захват лямбды — [this, &RouteProjection]
1697 Объявляет — int32 Index = Algo::LowerBoundBy(Routes, Hash, RouteProjection);
1698 Возвращает (Index < Routes.Num() && Routes[Index].Hash == Hash) ? Index : -1
```

<a id="sym-971606"></a>

## UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200a02

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1703 · function

```
UE::Trace::FAnalyzerHub::BuildRoutes::__anon2e3a48200a02(FRoute* Route)
```

Лямбда AST · строки 1703–1715

```
1702 Захват лямбды — [this, &FindRoute, AllEventsIndex]
1704 Если (Route->ParentHash)
1706   Объявляет — int32 ParentIndex = FindRoute(Route->ParentHash);
1707   Записывает в Route->Parent значение int16((ParentIndex < 0) ? AllEventsIndex : ParentIndex)
1709 Иначе
1711   Записывает в Route->Parent значение -1
1713 Записывает в Route->Count значение 1
1714 Возвращает Route
```

<a id="sym-971607"></a>

## UE::Trace::FAnalyzerHub::RetireAnalyzer

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1733 · function

```
void UE::Trace::FAnalyzerHub::RetireAnalyzer(IAnalyzer * Analyzer)
```

AST · строки 1733–1746

```
1735 Цикл — for (uint32 i = 0, n = Analyzers.Num(); i < n; ++i)
1737   Если (Analyzers[i] != Analyzer)
1739     Переходит к следующей итерации — continue;
1742   Вызывает Analyzer->OnAnalysisEnd()
1743   Записывает в Analyzers[i] значение nullptr
1744   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-971608"></a>

## UE::Trace::FAnalyzerHub::AddRoute

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1749 · function

```
void UE::Trace::FAnalyzerHub::AddRoute(uint16 AnalyzerIndex,uint16 Id,const ANSICHAR * Logger,const ANSICHAR * Event,bool bScoped)
```

AST · строки 1749–1776

```
1756 Вызывает check(AnalyzerIndex < Analyzers.Num())
1758 Объявляет — uint32 ParentHash = 0;
1759 Если (Logger[0] && Event[0])
1761   Объявляет — FFnv1aHash Hash;
1762   Вызывает Hash.Add(Logger)
1763   Записывает в ParentHash значение Hash.Get()
1766 Объявляет — FFnv1aHash Hash;
1767 Вызывает Hash.Add(Logger)
1768 Вызывает Hash.Add(Event)
1770 Объявляет — FRoute& Route = Routes.Emplace_GetRef();
1771 Записывает в Route.Id значение Id
1772 Записывает в Route.Hash значение Hash.Get()
1773 Записывает в Route.ParentHash значение ParentHash
1774 Записывает в Route.AnalyzerIndex значение AnalyzerIndex
1775 Записывает в Route.bScoped значение (bScoped == true)
```

<a id="sym-971609"></a>

## UE::Trace::FThreadInfoCallback::~FThreadInfoCallback

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1829 · function

```
UE::Trace::FThreadInfoCallback::~FThreadInfoCallback()
```

AST · строки 1829–1829

```
1829 Пустое тело функции.
```

<a id="sym-971610"></a>

## UE::Trace::FThreadInfoCallback::OnThreadInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1830 · prototype

```
void UE::Trace::FThreadInfoCallback::OnThreadInfo(const FThreads::FInfo & Info)
```

Явное объявление · строки 1830–1830

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-971611"></a>

## UE::Trace::FTraceAnalyzer::FTraceAnalyzer

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1854 · prototype

```
UE::Trace::FTraceAnalyzer::FTraceAnalyzer(FAnalysisState & InState,FThreadInfoCallback & InCallback)
```

[Разбор связанной реализации](symbols-0972.md#sym-971621)

<a id="sym-971612"></a>

## UE::Trace::FTraceAnalyzer::OnEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1855 · prototype

```
bool UE::Trace::FTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971623)

<a id="sym-971613"></a>

## UE::Trace::FTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1856 · prototype

```
void UE::Trace::FTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971622)

<a id="sym-971614"></a>

## UE::Trace::FTraceAnalyzer::OnNewTrace

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1857 · prototype

```
void UE::Trace::FTraceAnalyzer::OnNewTrace(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971624)

<a id="sym-971615"></a>

## UE::Trace::FTraceAnalyzer::OnSerialSync

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1858 · prototype

```
void UE::Trace::FTraceAnalyzer::OnSerialSync(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971625)

<a id="sym-971616"></a>

## UE::Trace::FTraceAnalyzer::OnThreadTiming

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1859 · prototype

```
void UE::Trace::FTraceAnalyzer::OnThreadTiming(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971627)

<a id="sym-971617"></a>

## UE::Trace::FTraceAnalyzer::OnThreadInfoInternal

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1860 · prototype

```
void UE::Trace::FTraceAnalyzer::OnThreadInfoInternal(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971628)

<a id="sym-971618"></a>

## UE::Trace::FTraceAnalyzer::OnThreadGroupBegin

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1861 · prototype

```
void UE::Trace::FTraceAnalyzer::OnThreadGroupBegin(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971629)

<a id="sym-971619"></a>

## UE::Trace::FTraceAnalyzer::OnThreadGroupEnd

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1862 · prototype

```
void UE::Trace::FTraceAnalyzer::OnThreadGroupEnd()
```

[Разбор связанной реализации](symbols-0972.md#sym-971630)

<a id="sym-971620"></a>

## UE::Trace::FTraceAnalyzer::OnTiming

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1863 · prototype

```
void UE::Trace::FTraceAnalyzer::OnTiming(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971626)

<a id="sym-971621"></a>

## UE::Trace::FTraceAnalyzer::FTraceAnalyzer

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1871 · function

```
UE::Trace::FTraceAnalyzer::FTraceAnalyzer(FAnalysisState & InState,FThreadInfoCallback & InCallback)
```

AST · строки 1871–1875

```
1872 Инициализирует — : State(InState) , ThreadInfoCallback(InCallback)
1874 Пустое тело функции.
```

<a id="sym-971622"></a>

## UE::Trace::FTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1878 · function

```
void UE::Trace::FTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 1878–1888

```
1880 Объявляет — auto& Builder = Context.InterfaceBuilder;
1881 Вызывает Builder.RouteEvent(RouteId_NewTrace, "$Trace", "NewTrace")
1882 Вызывает Builder.RouteEvent(RouteId_SerialSync, "$Trace", "SerialSync")
1883 Вызывает Builder.RouteEvent(RouteId_Timing, "$Trace", "Timing")
1884 Вызывает Builder.RouteEvent(RouteId_ThreadTiming, "$Trace", "ThreadTiming")
1885 Вызывает Builder.RouteEvent(RouteId_ThreadInfo, "$Trace", "ThreadInfo")
1886 Вызывает Builder.RouteEvent(RouteId_ThreadGroupBegin,"$Trace", "ThreadGroupBegin")
1887 Вызывает Builder.RouteEvent(RouteId_ThreadGroupEnd, "$Trace", "ThreadGroupEnd")
```

<a id="sym-971623"></a>

## UE::Trace::FTraceAnalyzer::OnEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1891 · function

```
bool UE::Trace::FTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 1891–1905

```
1893 Выбор ветви — switch (RouteId)
1895   Ветка RouteId_NewTrace
1895     Вызывает OnNewTrace(Context)
1895     Выходит из ближайшего цикла или switch — break;
1896   Ветка RouteId_SerialSync
1896     Вызывает OnSerialSync(Context)
1896     Выходит из ближайшего цикла или switch — break;
1897   Ветка RouteId_Timing
1897     Вызывает OnTiming(Context)
1897     Выходит из ближайшего цикла или switch — break;
1898   Ветка RouteId_ThreadTiming
1898     Вызывает OnThreadTiming(Context)
1898     Выходит из ближайшего цикла или switch — break;
1899   Ветка RouteId_ThreadInfo
1899     Вызывает OnThreadInfoInternal(Context)
1899     Выходит из ближайшего цикла или switch — break;
1900   Ветка RouteId_ThreadGroupBegin
1900     Вызывает OnThreadGroupBegin(Context)
1900     Выходит из ближайшего цикла или switch — break;
1901   Ветка RouteId_ThreadGroupEnd
1901     Вызывает OnThreadGroupEnd()
1901     Выходит из ближайшего цикла или switch — break;
1904 Возвращает true
```

<a id="sym-971624"></a>

## UE::Trace::FTraceAnalyzer::OnNewTrace

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1908 · function

```
void UE::Trace::FTraceAnalyzer::OnNewTrace(const FOnEventContext & Context)
```

AST · строки 1908–1938

```
1910 Объявляет — const FEventData& EventData = Context.EventData;
1915 Объявляет — auto& Serial = State.Serial;
1916 Объявляет — uint32 Hint = EventData.GetValue<uint32>("Serial");
1917 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Serial=%u (hint)", Hint)
1918 Обновляет Hint операцией -= с (Serial.Mask + 1) >> 1
1919 Обновляет Hint операцией &= с Serial.Mask
1920 Записывает в Serial.Value значение Hint
1921 Обновляет Serial.Value операцией |= с 0xc0000000
1922 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Serial.Value=%u|0xC0000000 (Next=%u)", Hint, Serial.Value & Serial.Mask)
1923 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Serial.Mask=0x%X", Serial.Mask)
1927 Объявляет — const uint8 FeatureSet = EventData.GetValue<uint8>("FeatureSet");
1928 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("FeatureSet=%d", FeatureSet)
1929 Если ((FeatureSet & 1) == 0)
1931   Вызывает OnSerialSync(Context)
1934 Записывает в State.UserUidBias значение EventData.GetValue<uint32>("UserUidBias", uint32(UE::Trace::Protocol3::EKnownEventUids::User))
1935 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("UserUidBias=%u", State.UserUidBias)
1937 Вызывает OnTiming(Context)
```

<a id="sym-971625"></a>

## UE::Trace::FTraceAnalyzer::OnSerialSync

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1941 · function

```
void UE::Trace::FTraceAnalyzer::OnSerialSync(const FOnEventContext & Context)
```

AST · строки 1941–1945

```
1943 Обновляет State.Serial.Value операцией &= с ~0x40000000
1944 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("SerialSync: Next=%u", State.Serial.Value & State.Serial.Mask)
```

<a id="sym-971626"></a>

## UE::Trace::FTraceAnalyzer::OnTiming

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1948 · function

```
void UE::Trace::FTraceAnalyzer::OnTiming(const FOnEventContext & Context)
```

AST · строки 1948–1958

```
1950 Объявляет — uint64 StartCycle = Context.EventData.GetValue<uint64>("StartCycle");
1951 Объявляет — uint64 CycleFrequency = Context.EventData.GetValue<uint64>("CycleFrequency");
1952 Объявляет — double StartDateTime = Context.EventData.GetValue<double>("StartDateTime");
1954 Записывает в State.Timing.BaseTimestamp значение StartCycle
1955 Записывает в State.Timing.TimestampHz значение CycleFrequency
1956 Записывает в State.Timing.InvTimestampHz значение 1.0 / double(CycleFrequency)
1957 Записывает в State.Timing.BaseDateTimestamp значение StartDateTime
```

<a id="sym-971627"></a>

## UE::Trace::FTraceAnalyzer::OnThreadTiming

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1961 · function

```
void UE::Trace::FTraceAnalyzer::OnThreadTiming(const FOnEventContext & Context)
```

AST · строки 1961–1973

```
1963 Объявляет — uint64 BaseTimestamp = Context.EventData.GetValue<uint64>("BaseTimestamp");
1964 Если (FThreads::FInfo* Info = State.Threads.GetInfo())
1966   Записывает в Info->PrevTimestamp значение BaseTimestamp
1971   Вызывает ThreadInfoCallback.OnThreadInfo(*Info)
```

<a id="sym-971628"></a>

## UE::Trace::FTraceAnalyzer::OnThreadInfoInternal

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 1976 · function

```
void UE::Trace::FTraceAnalyzer::OnThreadInfoInternal(const FOnEventContext & Context)
```

AST · строки 1976–2018

```
1978 Объявляет — const FEventData& EventData = Context.EventData;
1980 Объявляет — FThreads::FInfo* ThreadInfo;
1981 Объявляет — uint32 ThreadId = EventData.GetValue<uint32>("ThreadId", ~0u);
1982 Если (ThreadId != ~0u)
1986   Записывает в ThreadInfo значение State.Threads.GetInfo(ThreadId)
1988 Иначе
1990   Записывает в ThreadInfo значение State.Threads.GetInfo()
1993 Если (ThreadInfo == nullptr)
1995   Завершает вызов без значения
1998 Записывает в ThreadInfo->SystemId значение EventData.GetValue<uint32>("SystemId")
1999 Записывает в ThreadInfo->SortHint значение EventData.GetValue<int32>("SortHint")
2001 Объявляет — FAnsiStringView Name;
2002 Вызывает EventData.GetString("Name", Name)
2003 Вызывает ThreadInfo->Name.SetNumUninitialized(Name.Len() + 1)
2004 Записывает в ThreadInfo->Name[Name.Len()] значение '\0'
2005 Вызывает FMemory::Memcpy(ThreadInfo->Name.GetData(), Name.GetData(), Name.Len())
2007 Если (ThreadInfo->GroupName.Num() <= 0)
2009   Если (const TArray<uint8>* GroupName = State.Threads.GetGroupName())
2011     Записывает в ThreadInfo->GroupName значение *GroupName
2015 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Thread: Tid=%u SysId=0x%X Name=\"%s\"", ThreadInfo->ThreadId, ThreadInfo->SystemId, ThreadInfo->Name.GetData())
2017 Вызывает ThreadInfoCallback.OnThreadInfo(*ThreadInfo)
```

<a id="sym-971629"></a>

## UE::Trace::FTraceAnalyzer::OnThreadGroupBegin

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2021 · function

```
void UE::Trace::FTraceAnalyzer::OnThreadGroupBegin(const FOnEventContext & Context)
```

AST · строки 2021–2028

```
2023 Объявляет — const FEventData& EventData = Context.EventData;
2025 Объявляет — FAnsiStringView Name;
2026 Вызывает EventData.GetString("Name", Name)
2027 Вызывает State.Threads.SetGroupName(Name.GetData(), Name.Len())
```

<a id="sym-971630"></a>

## UE::Trace::FTraceAnalyzer::OnThreadGroupEnd

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2031 · function

```
void UE::Trace::FTraceAnalyzer::OnThreadGroupEnd()
```

Передаёт управление State.Threads.SetGroupName с аргументами "", 0. Сам вызов записан как отдельная инструкция.

AST · строки 2031–2034

```
2033 Вызывает State.Threads.SetGroupName("", 0)
```

<a id="sym-971631"></a>

## UE::Trace::FAnalysisBridge::FAnalysisBridge

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2047 · prototype

```
UE::Trace::FAnalysisBridge::FAnalysisBridge(TArray<IAnalyzer * > && Analyzers)
```

[Разбор связанной реализации](symbols-0972.md#sym-971663)

<a id="sym-971632"></a>

## UE::Trace::FAnalysisBridge::IsStillAnalyzing

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2048 · prototype

```
bool UE::Trace::FAnalysisBridge::IsStillAnalyzing() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971664)

<a id="sym-971633"></a>

## UE::Trace::FAnalysisBridge::Reset

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2049 · prototype

```
void UE::Trace::FAnalysisBridge::Reset()
```

[Разбор связанной реализации](symbols-0972.md#sym-971665)

<a id="sym-971634"></a>

## UE::Trace::FAnalysisBridge::GetState

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2050 · prototype

```
FAnalysisState & UE::Trace::FAnalysisBridge::GetState()
```

[Разбор связанной реализации](symbols-0972.md#sym-971666)

<a id="sym-971635"></a>

## UE::Trace::FAnalysisBridge::GetUserUidBias

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2051 · prototype

```
uint32 UE::Trace::FAnalysisBridge::GetUserUidBias() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971667)

<a id="sym-971636"></a>

## UE::Trace::FAnalysisBridge::GetSerial

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2052 · prototype

```
FSerial & UE::Trace::FAnalysisBridge::GetSerial()
```

[Разбор связанной реализации](symbols-0972.md#sym-971668)

<a id="sym-971637"></a>

## UE::Trace::FAnalysisBridge::GetActiveThreadId

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2053 · prototype

```
uint32 UE::Trace::FAnalysisBridge::GetActiveThreadId() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971669)

<a id="sym-971638"></a>

## UE::Trace::FAnalysisBridge::SetActiveThread

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2054 · prototype

```
void UE::Trace::FAnalysisBridge::SetActiveThread(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0972.md#sym-971670)

<a id="sym-971639"></a>

## UE::Trace::FAnalysisBridge::OnNewType

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2055 · prototype

```
void UE::Trace::FAnalysisBridge::OnNewType(const FTypeRegistry::FTypeInfo * TypeInfo)
```

[Разбор связанной реализации](symbols-0972.md#sym-971671)

<a id="sym-971640"></a>

## UE::Trace::FAnalysisBridge::OnEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2056 · prototype

```
void UE::Trace::FAnalysisBridge::OnEvent(const FEventDataInfo & EventDataInfo)
```

[Разбор связанной реализации](symbols-0972.md#sym-971672)

<a id="sym-971641"></a>

## UE::Trace::FAnalysisBridge::OnThreadInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2057 · prototype

```
void UE::Trace::FAnalysisBridge::OnThreadInfo(const FThreads::FInfo & InThreadInfo)
```

[Разбор связанной реализации](symbols-0972.md#sym-971673)

<a id="sym-971642"></a>

## UE::Trace::FAnalysisBridge::EnterScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2058 · prototype

```
void UE::Trace::FAnalysisBridge::EnterScope()
```

[Разбор связанной реализации](symbols-0972.md#sym-971674)

<a id="sym-971643"></a>

## UE::Trace::FAnalysisBridge::EnterScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2059 · prototype

```
void UE::Trace::FAnalysisBridge::EnterScope(uint64 RelativeTimestamp)
```

[Разбор связанной реализации](symbols-0972.md#sym-971675)

<a id="sym-971644"></a>

## UE::Trace::FAnalysisBridge::EnterScopeA

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2060 · prototype

```
void UE::Trace::FAnalysisBridge::EnterScopeA(uint64 AbsoluteTimestamp)
```

[Разбор связанной реализации](symbols-0972.md#sym-971676)

<a id="sym-971645"></a>

## UE::Trace::FAnalysisBridge::EnterScopeB

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2061 · prototype

```
void UE::Trace::FAnalysisBridge::EnterScopeB(uint64 BaseRelativeTimestamp)
```

[Разбор связанной реализации](symbols-0972.md#sym-971677)

<a id="sym-971646"></a>

## UE::Trace::FAnalysisBridge::LeaveScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2062 · prototype

```
void UE::Trace::FAnalysisBridge::LeaveScope()
```

[Разбор связанной реализации](symbols-0972.md#sym-971678)

<a id="sym-971647"></a>

## UE::Trace::FAnalysisBridge::LeaveScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2063 · prototype

```
void UE::Trace::FAnalysisBridge::LeaveScope(uint64 RelativeTimestamp)
```

[Разбор связанной реализации](symbols-0972.md#sym-971679)

<a id="sym-971648"></a>

## UE::Trace::FAnalysisBridge::LeaveScopeA

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2064 · prototype

```
void UE::Trace::FAnalysisBridge::LeaveScopeA(uint64 AbsoluteTimestamp)
```

[Разбор связанной реализации](symbols-0972.md#sym-971680)

<a id="sym-971649"></a>

## UE::Trace::FAnalysisBridge::LeaveScopeB

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2065 · prototype

```
void UE::Trace::FAnalysisBridge::LeaveScopeB(uint64 BaseRelativeTimestamp)
```

[Разбор связанной реализации](symbols-0972.md#sym-971681)

<a id="sym-971650"></a>

## UE::Trace::FAnalysisBridge::OnVersion

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2066 · function

```
void UE::Trace::FAnalysisBridge::OnVersion(uint32 TransportVersion,uint32 ProtocolVersion)
```

Передаёт управление AnalyzerHub.OnVersion с аргументами TransportVersion, ProtocolVersion. Сам вызов записан как отдельная инструкция.

AST · строки 2066–2066

```
2066 Вызывает AnalyzerHub.OnVersion(TransportVersion, ProtocolVersion)
```

<a id="sym-971651"></a>

## UE::Trace::FAnalysisBridge::ShouldWriteDebugLog

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2068 · prototype

```
bool UE::Trace::FAnalysisBridge::ShouldWriteDebugLog()
```

[Разбор связанной реализации](symbols-0972.md#sym-971683)

<a id="sym-971652"></a>

## UE::Trace::FAnalysisBridge::DebugLogEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2069 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogEvent(const FTypeRegistry::FTypeInfo * TypeInfo,uint32 FixedSize,uint32 AuxSize,uint32 Serial)
```

[Разбор связанной реализации](symbols-0972.md#sym-971684)

<a id="sym-971653"></a>

## UE::Trace::FAnalysisBridge::DebugLogNewEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2070 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogNewEvent(uint32 Uid,const FTypeRegistry::FTypeInfo * TypeInfo,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971685)

<a id="sym-971654"></a>

## UE::Trace::FAnalysisBridge::DebugLogEnterScopeEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2071 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogEnterScopeEvent(uint32 Uid,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971686)

<a id="sym-971655"></a>

## UE::Trace::FAnalysisBridge::DebugLogEnterScopeEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2072 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogEnterScopeEvent(uint32 Uid,uint64 RelativeTimestamp,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971687)

<a id="sym-971656"></a>

## UE::Trace::FAnalysisBridge::DebugLogEnterScopeAEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2073 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogEnterScopeAEvent(uint32 Uid,uint64 AbsoluteTimestamp,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971688)

<a id="sym-971657"></a>

## UE::Trace::FAnalysisBridge::DebugLogEnterScopeBEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2074 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogEnterScopeBEvent(uint32 Uid,uint64 BaseRelativeTimestamp,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971689)

<a id="sym-971658"></a>

## UE::Trace::FAnalysisBridge::DebugLogLeaveScopeEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2075 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogLeaveScopeEvent(uint32 Uid,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971690)

<a id="sym-971659"></a>

## UE::Trace::FAnalysisBridge::DebugLogLeaveScopeEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2076 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogLeaveScopeEvent(uint32 Uid,uint64 RelativeTimestamp,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971691)

<a id="sym-971660"></a>

## UE::Trace::FAnalysisBridge::DebugLogLeaveScopeAEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2077 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogLeaveScopeAEvent(uint32 Uid,uint64 AbsoluteTimestamp,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971692)

<a id="sym-971661"></a>

## UE::Trace::FAnalysisBridge::DebugLogLeaveScopeBEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2078 · prototype

```
void UE::Trace::FAnalysisBridge::DebugLogLeaveScopeBEvent(uint32 Uid,uint64 BaseRelativeTimestamp,uint32 EventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971693)

<a id="sym-971662"></a>

## UE::Trace::FAnalysisBridge::DispatchLeaveScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2082 · prototype

```
void UE::Trace::FAnalysisBridge::DispatchLeaveScope()
```

[Разбор связанной реализации](symbols-0972.md#sym-971682)

<a id="sym-971663"></a>

## UE::Trace::FAnalysisBridge::FAnalysisBridge

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2090 · function

```
UE::Trace::FAnalysisBridge::FAnalysisBridge(TArray<IAnalyzer * > && Analyzers)
```

AST · строки 2090–2095

```
2092 Объявляет — TArray<IAnalyzer*> TempAnalyzers(MoveTemp(Analyzers));
2093 Вызывает TempAnalyzers.Add(&TraceAnalyzer)
2094 Вызывает AnalyzerHub.SetAnalyzers(MoveTemp(TempAnalyzers))
```

<a id="sym-971664"></a>

## UE::Trace::FAnalysisBridge::IsStillAnalyzing

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2098 · function

```
bool UE::Trace::FAnalysisBridge::IsStillAnalyzing() const
```

AST · строки 2098–2102

```
2101 Возвращает AnalyzerHub.GetActiveAnalyzerNum() > 1
```

<a id="sym-971665"></a>

## UE::Trace::FAnalysisBridge::Reset

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2105 · function

```
void UE::Trace::FAnalysisBridge::Reset()
```

AST · строки 2105–2111

```
2107 Вызывает AnalyzerHub.End()
2109 Вызывает State.~FAnalysisState()
2110 Операция — new (&State) FAnalysisState()
```

<a id="sym-971666"></a>

## UE::Trace::FAnalysisBridge::GetState

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2114 · function

```
FAnalysisState & UE::Trace::FAnalysisBridge::GetState()
```

Границы Ctags · строки 2114–2117

```
2116 Возвращает State
```

<a id="sym-971667"></a>

## UE::Trace::FAnalysisBridge::GetUserUidBias

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2120 · function

```
uint32 UE::Trace::FAnalysisBridge::GetUserUidBias() const
```

AST · строки 2120–2123

```
2122 Возвращает State.UserUidBias
```

<a id="sym-971668"></a>

## UE::Trace::FAnalysisBridge::GetSerial

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2126 · function

```
FAnalysisBridge::FSerial & UE::Trace::FAnalysisBridge::GetSerial()
```

Границы Ctags · строки 2126–2129

```
2128 Возвращает State.Serial
```

<a id="sym-971669"></a>

## UE::Trace::FAnalysisBridge::GetActiveThreadId

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2132 · function

```
uint32 UE::Trace::FAnalysisBridge::GetActiveThreadId() const
```

AST · строки 2132–2135

```
2134 Возвращает ThreadInfo ? ThreadInfo->ThreadId : ~0u
```

<a id="sym-971670"></a>

## UE::Trace::FAnalysisBridge::SetActiveThread

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2138 · function

```
void UE::Trace::FAnalysisBridge::SetActiveThread(uint32 ThreadId)
```

AST · строки 2138–2141

```
2140 Записывает в ThreadInfo значение State.Threads.GetInfo(ThreadId)
```

<a id="sym-971671"></a>

## UE::Trace::FAnalysisBridge::OnNewType

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2144 · function

```
void UE::Trace::FAnalysisBridge::OnNewType(const FTypeRegistry::FTypeInfo * TypeInfo)
```

Передаёт управление AnalyzerHub.OnNewType с аргументами TypeInfo. Сам вызов записан как отдельная инструкция.

AST · строки 2144–2147

```
2146 Вызывает AnalyzerHub.OnNewType(TypeInfo)
```

<a id="sym-971672"></a>

## UE::Trace::FAnalysisBridge::OnEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2150 · function

```
void UE::Trace::FAnalysisBridge::OnEvent(const FEventDataInfo & EventDataInfo)
```

AST · строки 2150–2173

```
2153 Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = &(EventDataInfo.Dispatch);
2155 Объявляет — IAnalyzer::EStyle Style = IAnalyzer::EStyle::Normal;
2156 Если (ThreadInfo->ScopeRoutes.Num() > 0 && int64(ThreadInfo->ScopeRoutes.Last()) < 0)
2158   Записывает в Style значение IAnalyzer::EStyle::EnterScope
2159   Записывает в State.Timing.EventTimestamp значение ~(ThreadInfo->ScopeRoutes.Last())
2160   Записывает в ThreadInfo->ScopeRoutes.Last() значение PTRINT(TypeInfo)
2162 Иначе
2164   Записывает в State.Timing.EventTimestamp значение 0
2167 Объявляет — IAnalyzer::FOnEventContext Context = { *(const IAnalyzer::FThreadInfo*)ThreadInfo, (const IAnalyzer::FEventTime&)(State.Timing), (const IAnalyzer::FEventData&)EventDataInfo, };
2172 Вызывает AnalyzerHub.OnEvent(*TypeInfo, Style, Context)
```

<a id="sym-971673"></a>

## UE::Trace::FAnalysisBridge::OnThreadInfo

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2176 · function

```
void UE::Trace::FAnalysisBridge::OnThreadInfo(const FThreads::FInfo & InThreadInfo)
```

Передаёт управление AnalyzerHub.OnThreadInfo с аргументами InThreadInfo. Сам вызов записан как отдельная инструкция.

AST · строки 2176–2183

```
2182 Вызывает AnalyzerHub.OnThreadInfo(InThreadInfo)
```

<a id="sym-971674"></a>

## UE::Trace::FAnalysisBridge::EnterScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2186 · function

```
void UE::Trace::FAnalysisBridge::EnterScope()
```

Передаёт управление ThreadInfo->ScopeRoutes.Push с аргументами ~0. Сам вызов записан как отдельная инструкция.

AST · строки 2186–2189

```
2188 Вызывает ThreadInfo->ScopeRoutes.Push(~0)
```

<a id="sym-971675"></a>

## UE::Trace::FAnalysisBridge::EnterScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2192 · function

```
void UE::Trace::FAnalysisBridge::EnterScope(uint64 Timestamp)
```

AST · строки 2192–2196

```
2194 Записывает в Timestamp значение ThreadInfo->PrevTimestamp += Timestamp
2195 Вызывает ThreadInfo->ScopeRoutes.Push(~Timestamp)
```

<a id="sym-971676"></a>

## UE::Trace::FAnalysisBridge::EnterScopeA

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2199 · function

```
void UE::Trace::FAnalysisBridge::EnterScopeA(uint64 Timestamp)
```

AST · строки 2199–2203

```
2201 Обновляет Timestamp операцией -= с State.Timing.BaseTimestamp
2202 Вызывает ThreadInfo->ScopeRoutes.Push(~Timestamp)
```

<a id="sym-971677"></a>

## UE::Trace::FAnalysisBridge::EnterScopeB

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2206 · function

```
void UE::Trace::FAnalysisBridge::EnterScopeB(uint64 Timestamp)
```

Передаёт управление ThreadInfo->ScopeRoutes.Push с аргументами ~Timestamp. Сам вызов записан как отдельная инструкция.

AST · строки 2206–2209

```
2208 Вызывает ThreadInfo->ScopeRoutes.Push(~Timestamp)
```

<a id="sym-971678"></a>

## UE::Trace::FAnalysisBridge::LeaveScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2212 · function

```
void UE::Trace::FAnalysisBridge::LeaveScope()
```

AST · строки 2212–2216

```
2214 Записывает в State.Timing.EventTimestamp значение 0
2215 Вызывает DispatchLeaveScope()
```

<a id="sym-971679"></a>

## UE::Trace::FAnalysisBridge::LeaveScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2219 · function

```
void UE::Trace::FAnalysisBridge::LeaveScope(uint64 Timestamp)
```

AST · строки 2219–2225

```
2221 Записывает в Timestamp значение ThreadInfo->PrevTimestamp += Timestamp
2222 Записывает в State.Timing.EventTimestamp значение Timestamp
2223 Вызывает DispatchLeaveScope()
2224 Записывает в State.Timing.EventTimestamp значение 0
```

<a id="sym-971680"></a>

## UE::Trace::FAnalysisBridge::LeaveScopeA

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2228 · function

```
void UE::Trace::FAnalysisBridge::LeaveScopeA(uint64 Timestamp)
```

AST · строки 2228–2234

```
2230 Обновляет Timestamp операцией -= с State.Timing.BaseTimestamp
2231 Записывает в State.Timing.EventTimestamp значение Timestamp
2232 Вызывает DispatchLeaveScope()
2233 Записывает в State.Timing.EventTimestamp значение 0
```

<a id="sym-971681"></a>

## UE::Trace::FAnalysisBridge::LeaveScopeB

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2237 · function

```
void UE::Trace::FAnalysisBridge::LeaveScopeB(uint64 Timestamp)
```

AST · строки 2237–2242

```
2239 Записывает в State.Timing.EventTimestamp значение Timestamp
2240 Вызывает DispatchLeaveScope()
2241 Записывает в State.Timing.EventTimestamp значение 0
```

<a id="sym-971682"></a>

## UE::Trace::FAnalysisBridge::DispatchLeaveScope

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2245 · function

```
void UE::Trace::FAnalysisBridge::DispatchLeaveScope()
```

AST · строки 2245–2274

```
2247 Если (ThreadInfo->ScopeRoutes.Num() <= 0)
2250   Завершает вызов без значения
2253 Объявляет — int64 ScopeValue = int64(ThreadInfo->ScopeRoutes.Pop(EAllowShrinking::No));
2254 Если (ScopeValue < 0)
2257   Завершает вызов без значения
2260 Объявляет — const auto* TypeInfo = (FTypeRegistry::FTypeInfo*)PTRINT(ScopeValue);
2262 Объявляет — FEventDataInfo EmptyEventInfo = { nullptr, *TypeInfo };
2267 Объявляет — IAnalyzer::FOnEventContext Context = { *(const IAnalyzer::FThreadInfo*)ThreadInfo, (const IAnalyzer::FEventTime&)(State.Timing), (const IAnalyzer::FEventData&)EmptyEventInfo, };
2273 Вызывает AnalyzerHub.OnEvent(*TypeInfo, IAnalyzer::EStyle::LeaveScope, Context)
```

<a id="sym-971683"></a>

## UE::Trace::FAnalysisBridge::ShouldWriteDebugLog

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2278 · function

```
bool UE::Trace::FAnalysisBridge::ShouldWriteDebugLog()
```

Результат определяет оператор >= для левого операнда UE::Trace::Analysis::GDebugLevel и правого операнда 2.

AST · строки 2278–2283

```
2282 Возвращает UE::Trace::Analysis::GDebugLevel >= 2
```

<a id="sym-971684"></a>

## UE::Trace::FAnalysisBridge::DebugLogEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2286 · function

```
void UE::Trace::FAnalysisBridge::DebugLogEvent(const FTypeRegistry::FTypeInfo * TypeInfo,uint32 FixedSize,uint32 AuxSize,uint32 Serial)
```

AST · строки 2286–2345

```
2288 Операция — ++State.TotalEventCount
2289 Объявляет — uint32 EventSize = FixedSize + AuxSize;
2290 Обновляет State.TotalEventSize операцией += с EventSize
2292 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2293 Если (bDebugLog)
2295   Вызывает UE_TRACE_ANALYSIS_DEBUG_BeginStringBuilder()
2296   Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("[EVENT %llu]", State.TotalEventCount)
2298   Если (GetActiveThreadId() != ~0u)
2300     Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf(" Tid=%u", GetActiveThreadId())
2303   Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf(" Uid=%u", uint32(TypeInfo->Uid))
2305   Объявляет — const IAnalyzer::FEventTypeInfo& EventTypeInfo = *(IAnalyzer::FEventTypeInfo*)TypeInfo;
2306   Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf(" (%s.%s)", EventTypeInfo.GetLoggerName(), EventTypeInfo.GetName())
2308   Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf(" Size=%u", EventSize)
2309   Если (AuxSize != 0)
2311     Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf(" (%u + %u)", FixedSize, AuxSize)
2315 Если (TypeInfo->IsSync())
2317   Операция — ++State.SyncEventCount
2318   Обновляет State.SyncEventSize операцией += с EventSize
2320   Если (bDebugLog)
2322     Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf(" Sync=%u", Serial)
2325 Иначе
2325   Если (TypeInfo->IsImportant())
2327     Операция — ++State.ImportantNoSyncEventCount
2328     Обновляет State.ImportantNoSyncEventSize операцией += с EventSize
2330     Если (bDebugLog)
2332       Вызывает UE_TRACE_ANALYSIS_DEBUG_Append(" Important")
2335   Иначе
2337     Операция — ++State.OtherNoSyncEventCount
2338     Обновляет State.OtherNoSyncEventSize операцией += с EventSize
2341 Если (bDebugLog)
2343   Вызывает UE_TRACE_ANALYSIS_DEBUG_EndStringBuilder()
```

<a id="sym-971685"></a>

## UE::Trace::FAnalysisBridge::DebugLogNewEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2348 · function

```
void UE::Trace::FAnalysisBridge::DebugLogNewEvent(uint32 Uid,const FTypeRegistry::FTypeInfo * TypeInfo,uint32 EventSize)
```

AST · строки 2348–2361

```
2350 Операция — ++State.TotalEventCount
2351 Операция — ++State.NewEventCount
2352 Обновляет State.TotalEventSize операцией += с EventSize
2353 Обновляет State.NewEventSize операцией += с EventSize
2355 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2356 Если (bDebugLog)
2358   Объявляет — const uint32 Tid = ETransportTid::Importants;
2359   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (NewEvent) Size=%u", State.TotalEventCount, Tid, Uid, EventSize)
```

<a id="sym-971686"></a>

## UE::Trace::FAnalysisBridge::DebugLogEnterScopeEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2364 · function

```
void UE::Trace::FAnalysisBridge::DebugLogEnterScopeEvent(uint32 Uid,uint32 EventSize)
```

AST · строки 2364–2377

```
2366 Операция — ++State.TotalEventCount
2367 Операция — ++State.EnterScopeEventCount
2368 Обновляет State.TotalEventSize операцией += с EventSize
2369 Обновляет State.EnterScopeEventSize операцией += с EventSize
2371 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2372 Если (bDebugLog)
2374   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (EnterScope) Size=%u", State.TotalEventCount, GetActiveThreadId(), Uid, EventSize)
```

<a id="sym-971687"></a>

## UE::Trace::FAnalysisBridge::DebugLogEnterScopeEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2380 · function

```
void UE::Trace::FAnalysisBridge::DebugLogEnterScopeEvent(uint32 Uid,uint64 RelativeTimestamp,uint32 EventSize)
```

AST · строки 2380–2396

```
2382 Операция — ++State.TotalEventCount
2383 Операция — ++State.EnterScopeTEventCount
2384 Обновляет State.TotalEventSize операцией += с EventSize
2385 Обновляет State.EnterScopeTEventSize операцией += с EventSize
2387 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2388 Если (bDebugLog)
2390   Вызывает check(ThreadInfo)
2391   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (EnterScope_T) Timestamp=(+%llu)=%llu Size=%u", State.TotalEventCount, GetActiveThreadId(), Uid, RelativeTimestamp, State.Timing.BaseTimestamp + ThreadInfo->PrevTimestamp + RelativeTimestamp, EventSize)
```

<a id="sym-971688"></a>

## UE::Trace::FAnalysisBridge::DebugLogEnterScopeAEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2399 · function

```
void UE::Trace::FAnalysisBridge::DebugLogEnterScopeAEvent(uint32 Uid,uint64 AbsoluteTimestamp,uint32 EventSize)
```

AST · строки 2399–2414

```
2401 Операция — ++State.TotalEventCount
2402 Операция — ++State.EnterScopeTEventCount
2403 Обновляет State.TotalEventSize операцией += с EventSize
2404 Обновляет State.EnterScopeTEventSize операцией += с EventSize
2406 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2407 Если (bDebugLog)
2409   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (EnterScope_TA) Timestamp=%llu Size=%u", State.TotalEventCount, GetActiveThreadId(), Uid, AbsoluteTimestamp, EventSize)
```

<a id="sym-971689"></a>

## UE::Trace::FAnalysisBridge::DebugLogEnterScopeBEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2417 · function

```
void UE::Trace::FAnalysisBridge::DebugLogEnterScopeBEvent(uint32 Uid,uint64 BaseAbsoluteTimestamp,uint32 EventSize)
```

AST · строки 2417–2432

```
2419 Операция — ++State.TotalEventCount
2420 Операция — ++State.EnterScopeTEventCount
2421 Обновляет State.TotalEventSize операцией += с EventSize
2422 Обновляет State.EnterScopeTEventSize операцией += с EventSize
2424 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2425 Если (bDebugLog)
2427   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (EnterScope_TB) Timestamp=(+%llu)=%llu Size=%u", State.TotalEventCount, GetActiveThreadId(), Uid, BaseAbsoluteTimestamp, State.Timing.BaseTimestamp + BaseAbsoluteTimestamp, EventSize)
```

<a id="sym-971690"></a>

## UE::Trace::FAnalysisBridge::DebugLogLeaveScopeEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2435 · function

```
void UE::Trace::FAnalysisBridge::DebugLogLeaveScopeEvent(uint32 Uid,uint32 EventSize)
```

AST · строки 2435–2448

```
2437 Операция — ++State.TotalEventCount
2438 Операция — ++State.LeaveScopeEventCount
2439 Обновляет State.TotalEventSize операцией += с EventSize
2440 Обновляет State.LeaveScopeEventSize операцией += с EventSize
2442 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2443 Если (bDebugLog)
2445   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (LeaveScope) Size=%u", State.TotalEventCount, GetActiveThreadId(), Uid, EventSize)
```

<a id="sym-971691"></a>

## UE::Trace::FAnalysisBridge::DebugLogLeaveScopeEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2451 · function

```
void UE::Trace::FAnalysisBridge::DebugLogLeaveScopeEvent(uint32 Uid,uint64 RelativeTimestamp,uint32 EventSize)
```

AST · строки 2451–2467

```
2453 Операция — ++State.TotalEventCount
2454 Операция — ++State.LeaveScopeTEventCount
2455 Обновляет State.TotalEventSize операцией += с EventSize
2456 Обновляет State.LeaveScopeTEventSize операцией += с EventSize
2458 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2459 Если (bDebugLog)
2461   Вызывает check(ThreadInfo)
2462   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (LeaveScope_T) Timestamp=(+%llu)=%llu Size=%u", State.TotalEventCount, GetActiveThreadId(), Uid, RelativeTimestamp, State.Timing.BaseTimestamp + ThreadInfo->PrevTimestamp + RelativeTimestamp, EventSize)
```

<a id="sym-971692"></a>

## UE::Trace::FAnalysisBridge::DebugLogLeaveScopeAEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2470 · function

```
void UE::Trace::FAnalysisBridge::DebugLogLeaveScopeAEvent(uint32 Uid,uint64 AbsoluteTimestamp,uint32 EventSize)
```

AST · строки 2470–2485

```
2472 Операция — ++State.TotalEventCount
2473 Операция — ++State.LeaveScopeTEventCount
2474 Обновляет State.TotalEventSize операцией += с EventSize
2475 Обновляет State.LeaveScopeTEventSize операцией += с EventSize
2477 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2478 Если (bDebugLog)
2480   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (LeaveScope_TA) Timestamp=%llu Size=%u", State.TotalEventCount, GetActiveThreadId(), Uid, AbsoluteTimestamp, EventSize)
```

<a id="sym-971693"></a>

## UE::Trace::FAnalysisBridge::DebugLogLeaveScopeBEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2488 · function

```
void UE::Trace::FAnalysisBridge::DebugLogLeaveScopeBEvent(uint32 Uid,uint64 BaseAbsoluteTimestamp,uint32 EventSize)
```

AST · строки 2488–2503

```
2490 Операция — ++State.TotalEventCount
2491 Операция — ++State.LeaveScopeTEventCount
2492 Обновляет State.TotalEventSize операцией += с EventSize
2493 Обновляет State.LeaveScopeTEventSize операцией += с EventSize
2495 Объявляет — const bool bDebugLog = ShouldWriteDebugLog();
2496 Если (bDebugLog)
2498   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[EVENT %llu] Tid=%u Uid=%u (LeaveScope_TB) Timestamp=(+%llu)=%llu Size=%u", State.TotalEventCount, GetActiveThreadId(), Uid, BaseAbsoluteTimestamp, State.Timing.BaseTimestamp + BaseAbsoluteTimestamp, EventSize)
```

<a id="sym-971694"></a>

## UE::Trace::FAnalysisMachine::FMachineContext::EmitMessage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2530 · function

```
void UE::Trace::FAnalysisMachine::FMachineContext::EmitMessage(EAnalysisMessageSeverity Severity,FStringView Message) const
```

AST · строки 2530–2533

```
2532 Объявляет — const bool _ = OnMessage.ExecuteIfBound(Severity, Message);
```

<a id="sym-971695"></a>

## UE::Trace::FAnalysisMachine::FMachineContext::EmitMessagef

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2536 · function

```
void UE::Trace::FAnalysisMachine::FMachineContext::EmitMessagef(EAnalysisMessageSeverity Severity,const FormatType & Format,Types...Args) const
```

AST · строки 2536–2541

```
2538 Объявляет — TStringBuilder<128> FormattedMessage;
2539 Вызывает FormattedMessage.Appendf(Format, Forward<Types>(Args)...)
2540 Вызывает EmitMessage(Severity, FormattedMessage.ToView())
```

<a id="sym-971696"></a>

## UE::Trace::FAnalysisMachine::FStage::~FStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2550 · function

```
UE::Trace::FAnalysisMachine::FStage::~FStage()
```

AST · строки 2550–2550

```
2550 Пустое тело функции.
```

<a id="sym-971697"></a>

## UE::Trace::FAnalysisMachine::FStage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2551 · prototype

```
EStatus UE::Trace::FAnalysisMachine::FStage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

Явное объявление · строки 2551–2551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-971698"></a>

## UE::Trace::FAnalysisMachine::FStage::EnterStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2552 · function

```
void UE::Trace::FAnalysisMachine::FStage::EnterStage(const FMachineContext & Context)
```

Границы Ctags · строки 2552–2552

```
2552 Пустое тело функции.
```

<a id="sym-971699"></a>

## UE::Trace::FAnalysisMachine::FStage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2553 · function

```
void UE::Trace::FAnalysisMachine::FStage::ExitStage(const FMachineContext & Context)
```

Границы Ctags · строки 2553–2553

```
2553 Пустое тело функции.
```

<a id="sym-971700"></a>

## UE::Trace::FAnalysisMachine::FAnalysisMachine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2556 · prototype

```
UE::Trace::FAnalysisMachine::FAnalysisMachine(FAnalysisBridge & InBridge,FMessageDelegate && InMessage)
```

[Разбор связанной реализации](symbols-0972.md#sym-971706)

<a id="sym-971701"></a>

## UE::Trace::FAnalysisMachine::~FAnalysisMachine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2557 · prototype

```
UE::Trace::FAnalysisMachine::~FAnalysisMachine()
```

[Разбор связанной реализации](symbols-0972.md#sym-971707)

<a id="sym-971702"></a>

## UE::Trace::FAnalysisMachine::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2558 · prototype

```
EStatus UE::Trace::FAnalysisMachine::OnData(FStreamReader & Reader)
```

[Разбор связанной реализации](symbols-0972.md#sym-971711)

<a id="sym-971703"></a>

## UE::Trace::FAnalysisMachine::Transition

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2559 · prototype

```
void UE::Trace::FAnalysisMachine::Transition()
```

[Разбор связанной реализации](symbols-0972.md#sym-971710)

<a id="sym-971704"></a>

## UE::Trace::FAnalysisMachine::QueueStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2561 · prototype

```
StageType * UE::Trace::FAnalysisMachine::QueueStage(ArgsType...Args)
```

[Разбор связанной реализации](symbols-0972.md#sym-971709)

<a id="sym-971705"></a>

## UE::Trace::FAnalysisMachine::CleanUp

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2564 · prototype

```
void UE::Trace::FAnalysisMachine::CleanUp()
```

[Разбор связанной реализации](symbols-0972.md#sym-971708)

<a id="sym-971706"></a>

## UE::Trace::FAnalysisMachine::FAnalysisMachine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2573 · function

```
UE::Trace::FAnalysisMachine::FAnalysisMachine(FAnalysisBridge & InBridge,FMessageDelegate && InMessage)
```

AST · строки 2573–2577

```
2574 Инициализирует — : Bridge(InBridge) , OnMessage(InMessage)
2576 Пустое тело функции.
```

<a id="sym-971707"></a>

## UE::Trace::FAnalysisMachine::~FAnalysisMachine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2580 · function

```
UE::Trace::FAnalysisMachine::~FAnalysisMachine()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2580–2583

```
2582 Вызывает CleanUp()
```

<a id="sym-971708"></a>

## UE::Trace::FAnalysisMachine::CleanUp

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2586 · function

```
void UE::Trace::FAnalysisMachine::CleanUp()
```

AST · строки 2586–2593

```
2588 Перебор — for (FStage* Stage : DeadStages)
2590   Операция — delete Stage
2592 Вызывает DeadStages.Reset()
```

<a id="sym-971709"></a>

## UE::Trace::FAnalysisMachine::QueueStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2597 · function

```
StageType * UE::Trace::FAnalysisMachine::QueueStage(ArgsType...Args)
```

AST · строки 2597–2602

```
2599 Объявляет — StageType* Stage = new StageType(Args...);
2600 Вызывает StageQueue.Insert(Stage, 0)
2601 Возвращает Stage
```

<a id="sym-971710"></a>

## UE::Trace::FAnalysisMachine::Transition

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2605 · function

```
void UE::Trace::FAnalysisMachine::Transition()
```

AST · строки 2605–2622

```
2607 Если (ActiveStage != nullptr)
2609   Объявляет — const FMachineContext Context = { *this, Bridge, OnMessage };
2610   Вызывает ActiveStage->ExitStage(Context)
2612   Вызывает DeadStages.Add(ActiveStage)
2615 Записывает в ActiveStage значение (StageQueue.Num() > 0) ? StageQueue.Pop() : nullptr
2617 Если (ActiveStage != nullptr)
2619   Объявляет — const FMachineContext Context = { *this, Bridge, OnMessage };
2620   Вызывает ActiveStage->EnterStage(Context)
```

<a id="sym-971711"></a>

## UE::Trace::FAnalysisMachine::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2625 · function

```
FAnalysisMachine::EStatus UE::Trace::FAnalysisMachine::OnData(FStreamReader & Reader)
```

AST · строки 2625–2637

```
2627 Объявляет — const FMachineContext Context = { *this, Bridge, OnMessage };
2628 Объявляет — EStatus Ret;
2629 Тело цикла — do
2631   Вызывает CleanUp()
2632   Вызывает check(ActiveStage != nullptr)
2633   Записывает в Ret значение ActiveStage->OnData(Reader, Context)
2629 Условие продолжения — (Ret == EStatus::Continue)
2636 Возвращает Ret
```

<a id="sym-971712"></a>

## UE::Trace::FProtocol0Stage::FProtocol0Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2648 · prototype

```
UE::Trace::FProtocol0Stage::FProtocol0Stage(FTransport * InTransport)
```

[Разбор связанной реализации](symbols-0972.md#sym-971717)

<a id="sym-971713"></a>

## UE::Trace::FProtocol0Stage::~FProtocol0Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2649 · prototype

```
UE::Trace::FProtocol0Stage::~FProtocol0Stage()
```

[Разбор связанной реализации](symbols-0972.md#sym-971718)

<a id="sym-971714"></a>

## UE::Trace::FProtocol0Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2651 · prototype

```
EStatus UE::Trace::FProtocol0Stage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971721)

<a id="sym-971715"></a>

## UE::Trace::FProtocol0Stage::EnterStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2652 · prototype

```
void UE::Trace::FProtocol0Stage::EnterStage(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971719)

<a id="sym-971716"></a>

## UE::Trace::FProtocol0Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2653 · prototype

```
void UE::Trace::FProtocol0Stage::ExitStage(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971720)

<a id="sym-971717"></a>

## UE::Trace::FProtocol0Stage::FProtocol0Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2661 · function

```
UE::Trace::FProtocol0Stage::FProtocol0Stage(FTransport * InTransport)
```

AST · строки 2661–2664

```
2662 Инициализирует — : Transport(InTransport)
2663 Пустое тело функции.
```

<a id="sym-971718"></a>

## UE::Trace::FProtocol0Stage::~FProtocol0Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2667 · function

```
UE::Trace::FProtocol0Stage::~FProtocol0Stage()
```

AST · строки 2667–2670

```
2669 Операция — delete Transport
```

<a id="sym-971719"></a>

## UE::Trace::FProtocol0Stage::EnterStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2673 · function

```
void UE::Trace::FProtocol0Stage::EnterStage(const FMachineContext & Context)
```

Передаёт управление Context.Bridge.SetActiveThread с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 2673–2676

```
2675 Вызывает Context.Bridge.SetActiveThread(0)
```

<a id="sym-971720"></a>

## UE::Trace::FProtocol0Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2679 · function

```
void UE::Trace::FProtocol0Stage::ExitStage(const FMachineContext & Context)
```

AST · строки 2679–2690

```
2682 Если (!Transport->IsEmpty())
2684   Вызывает Context.EmitMessage(EAnalysisMessageSeverity::Warning, TEXT("Transport buffers are not empty at end of analysis (protocol 0)!"))
2687 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
2688   Вызывает Transport->DebugEnd()
```

<a id="sym-971721"></a>

## UE::Trace::FProtocol0Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2693 · function

```
FProtocol0Stage::EStatus UE::Trace::FProtocol0Stage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

AST · строки 2693–2753

```
2697 Вызывает Transport->SetReader(Reader)
2699 Цикл с условием — while (true)
2701   Объявляет — const auto* Header = Transport->GetPointer<Protocol0::FEventHeader>();
2702   Если (Header == nullptr)
2704     Выходит из ближайшего цикла или switch — break;
2707   Объявляет — uint32 BlockSize = Header->Size + sizeof(Protocol0::FEventHeader);
2708   Записывает в Header значение Transport->GetPointer<Protocol0::FEventHeader>(BlockSize)
2709   Если (Header == nullptr)
2711     Выходит из ближайшего цикла или switch — break;
2714   Объявляет — uint32 Uid = uint32(Header->Uid) & uint32(Protocol0::EKnownEventUids::UidMask);
2716   Если (Uid == uint32(Protocol0::EKnownEventUids::NewEvent))
2720     Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Add(Header->EventData, 0);
2721     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
2722       Вызывает Context.Bridge.DebugLogNewEvent(Uid, TypeInfo, BlockSize)
2724     Вызывает Context.Bridge.OnNewType(TypeInfo)
2725     Вызывает Transport->Advance(BlockSize)
2726     Переходит к следующей итерации — continue;
2729   Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Get(Uid);
2730   Если (TypeInfo == nullptr)
2732     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Invalid TypeInfo for Uid %u (Tid=%u)", Uid, Context.Bridge.GetActiveThreadId())
2733     Возвращает EStatus::Error
2736   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
2737     Вызывает Context.Bridge.DebugLogEvent(TypeInfo, BlockSize, 0, Context.Bridge.GetSerial().Value)
2740   Объявляет — FEventDataInfo EventDataInfo = { Header->EventData, *TypeInfo, nullptr, Header->Size };
2747   Вызывает Context.Bridge.OnEvent(EventDataInfo)
2749   Вызывает Transport->Advance(BlockSize)
2752 Возвращает Reader.IsEmpty() ? EStatus::EndOfStream : EStatus::NotEnoughData
```

<a id="sym-971722"></a>

## UE::Trace::FProtocol2Stage::FProtocol2Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2764 · prototype

```
UE::Trace::FProtocol2Stage::FProtocol2Stage(uint32 Version,FTransport * InTransport)
```

[Разбор связанной реализации](symbols-0972.md#sym-971729)

<a id="sym-971723"></a>

## UE::Trace::FProtocol2Stage::~FProtocol2Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2765 · prototype

```
UE::Trace::FProtocol2Stage::~FProtocol2Stage()
```

[Разбор связанной реализации](symbols-0972.md#sym-971730)

<a id="sym-971724"></a>

## UE::Trace::FProtocol2Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2767 · prototype

```
EStatus UE::Trace::FProtocol2Stage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971733)

<a id="sym-971725"></a>

## UE::Trace::FProtocol2Stage::EnterStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2768 · prototype

```
void UE::Trace::FProtocol2Stage::EnterStage(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971731)

<a id="sym-971726"></a>

## UE::Trace::FProtocol2Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2769 · prototype

```
void UE::Trace::FProtocol2Stage::ExitStage(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971732)

<a id="sym-971727"></a>

## UE::Trace::FProtocol2Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2772 · prototype

```
int32 UE::Trace::FProtocol2Stage::OnData(FStreamReader & Reader,FAnalysisBridge & Bridge)
```

[Разбор связанной реализации](symbols-0972.md#sym-971735)

<a id="sym-971728"></a>

## UE::Trace::FProtocol2Stage::OnDataAux

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2773 · prototype

```
int32 UE::Trace::FProtocol2Stage::OnDataAux(FStreamReader & Reader,FAuxDataCollector & Collector)
```

[Разбор связанной реализации](symbols-0972.md#sym-971736)

<a id="sym-971729"></a>

## UE::Trace::FProtocol2Stage::FProtocol2Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2781 · function

```
UE::Trace::FProtocol2Stage::FProtocol2Stage(uint32 Version,FTransport * InTransport)
```

AST · строки 2781–2810

```
2782 Инициализирует — : Transport(InTransport) , ProtocolVersion(Version)
2785 Выбор ветви — switch (ProtocolVersion)
2787   Ветка Protocol0::EProtocol::Id
2788   Ветка Protocol1::EProtocol::Id
2789   Ветка Protocol2::EProtocol::Id
2791     Объявляет — FDispatchBuilder Dispatch;
2792     Вызывает Dispatch.SetUid(uint16(Protocol2::EKnownEventUids::NewEvent))
2793     Вызывает Dispatch.SetLoggerName("$Trace")
2794     Вызывает Dispatch.SetEventName("NewEvent")
2795     Вызывает TypeRegistry.Add(Dispatch.Finalize())
2797     Выходит из ближайшего цикла или switch — break;
2799   Ветка Protocol3::EProtocol::Id
2801     Объявляет — FDispatchBuilder Dispatch;
2802     Вызывает Dispatch.SetUid(uint16(Protocol3::EKnownEventUids::NewEvent))
2803     Вызывает Dispatch.SetLoggerName("$Trace")
2804     Вызывает Dispatch.SetEventName("NewEvent")
2805     Вызывает Dispatch.SetFlags(IAnalyzer::EEventFlags::NoSync)
2806     Вызывает TypeRegistry.Add(Dispatch.Finalize())
2808     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-971730"></a>

## UE::Trace::FProtocol2Stage::~FProtocol2Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2813 · function

```
UE::Trace::FProtocol2Stage::~FProtocol2Stage()
```

AST · строки 2813–2816

```
2815 Операция — delete Transport
```

<a id="sym-971731"></a>

## UE::Trace::FProtocol2Stage::EnterStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2820 · function

```
void UE::Trace::FProtocol2Stage::EnterStage(const FMachineContext & Context)
```

AST · строки 2820–2833

```
2822 Объявляет — auto& Serial = Context.Bridge.GetSerial();
2824 Если (ProtocolVersion == Protocol1::EProtocol::Id)
2826   Записывает в Serial.Mask значение 0x0000ffff
2828 Иначе
2830   Записывает в Serial.Mask значение 0x00ffffff
2832 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Serial.Mask = 0x%X", Serial.Mask)
```

<a id="sym-971732"></a>

## UE::Trace::FProtocol2Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2836 · function

```
void UE::Trace::FProtocol2Stage::ExitStage(const FMachineContext & Context)
```

AST · строки 2836–2847

```
2839 Если (!Transport->IsEmpty())
2841   Вызывает Context.EmitMessagef(EAnalysisMessageSeverity::Warning, TEXT("Transport buffers are not empty at end of analysis (protocol %u)!"), ProtocolVersion)
2844 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
2845   Вызывает Transport->DebugEnd()
```

<a id="sym-971733"></a>

## UE::Trace::FProtocol2Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2851 · function

```
FProtocol2Stage::EStatus UE::Trace::FProtocol2Stage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

AST · строки 2851–3031

```
2855 Объявляет — auto* InnerTransport = (FTidPacketTransport*)Transport;
2856 Вызывает InnerTransport->SetReader(Reader)
2857 Объявляет — const FTidPacketTransport::ETransportResult Result = InnerTransport->Update();
2858 Если (Result == FTidPacketTransport::ETransportResult::Error)
2860   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: An error was detected in the transport layer, most likely due to a corrupt trace file.")
2861   Вызывает Context.EmitMessage( EAnalysisMessageSeverity::Error, TEXT("An error was detected in the transport layer, most likely due to a corrupt trace file. See log for details.") )
2865   Возвращает EStatus::Error
2868 Операция — struct FRotaItem { uint32 Serial; uint32 ThreadId; FStreamReader* Reader; bool operator < (const FRotaItem& Rhs) const { int32 Delta = Rhs.Serial - Serial; int32 Wrapped = uint32(Delta + 0x007f'fffe) >= uint32(0x00ff'fffd); return (Wrapped ^ (Delta > 0)) != 0; } }
2881 Объявляет — TArray<FRotaItem> Rota;
2883 Цикл — for (uint32 i = 0, n = InnerTransport->GetThreadCount(); i < n; ++i)
2885   Объявляет — FStreamReader* ThreadReader = InnerTransport->GetThreadStream(i);
2886   Объявляет — uint32 ThreadId = InnerTransport->GetThreadId(i);
2887   Вызывает Rota.Add({~0u, ThreadId, ThreadReader})
2890 Объявляет — auto& Serial = Context.Bridge.GetSerial();
2892 Цикл с условием — while (true)
2894   Объявляет — uint32 ActiveCount = uint32(Rota.Num());
2896   Цикл — for (uint32 i = 0; i < ActiveCount;)
2898     Объявляет — FRotaItem& RotaItem = Rota[i];
2900     Если (int32(RotaItem.Serial) > int32(Serial.Value & Serial.Mask))
2902       Операция — ++i
2903       Переходит к следующей итерации — continue;
2906     Вызывает Context.Bridge.SetActiveThread(RotaItem.ThreadId)
2908     Объявляет — uint32 AvailableSerial = OnData(*(RotaItem.Reader), Context.Bridge);
2909     Если (int32(AvailableSerial) >= 0)
2911       Записывает в RotaItem.Serial значение AvailableSerial
2912       Если (Rota[0].Serial > AvailableSerial)
2914         Вызывает Swap(Rota[0], RotaItem)
2916       Операция — ++i
2918     Иначе
2920       Объявляет — FRotaItem TempItem = RotaItem;
2921       Записывает в TempItem.Serial значение ~0u
2923       Цикл — for (uint32 j = i, m = ActiveCount - 1; j < m; ++j)
2925         Записывает в Rota[j] значение Rota[j + 1]
2928       Записывает в Rota[ActiveCount - 1] значение TempItem
2929       Операция — --ActiveCount
2932     Если (((Rota[0].Serial - Serial.Value) & Serial.Mask) == 0)
2934       Записывает в i значение 0
2938   Если (ActiveCount < 1)
2940     Выходит из ближайшего цикла или switch — break;
2944   Объявляет — TArrayView<FRotaItem> ActiveRota(Rota.GetData(), ActiveCount);
2945   Вызывает Algo::Sort(ActiveRota)
2948   Объявляет — int32 MinLogSerial = Rota[0].Serial;
2949   Если (ActiveCount > 1)
2951     Объявляет — int32 MaxLogSerial = Rota[ActiveCount - 1].Serial;
2953     Если ((uint32(MinLogSerial - Serial.Value) & Serial.Mask) == 0)
2955       Переходит к следующей итерации — continue;
2960     Объявляет — int32 HalfRange = int32(Serial.Mask >> 1);
2961     Если ((MaxLogSerial - MinLogSerial) >= HalfRange)
2963       Цикл — for (uint32 i = 0; i < ActiveCount; ++i)
2965         Объявляет — FRotaItem& RotaItem = Rota[i];
2966         Если (int32(RotaItem.Serial) >= HalfRange)
2968           Записывает в MinLogSerial значение RotaItem.Serial
2969           Выходит из ближайшего цикла или switch — break;
2977   Если (int32(Serial.Value) < int32(0xc0000000))
2979     Записывает в Serial.Value значение (MinLogSerial & Serial.Mask)
2980     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("New Serial.Value: %u", Serial.Value)
2981     Переходит к следующей итерации — continue;
2986   Если ((uint32(MinLogSerial - Serial.Value) & Serial.Mask) != 0)
2988     Выходит из ближайшего цикла или switch — break;
2997 Если (Rota.Num() > 0)
2999   Объявляет — int32 LowestSerial = int32(Rota[0].Serial);
3000   Если (LowestSerial >= 0)
3002     Операция — enum { InertiaLen = 0x20, InertiaStart = 0x7f - InertiaLen, InertiaBase = InertiaStart << 25, // leaves bit 24 unset so InertiaInc = 1 << 25, // ~0u can never happen }
3008     Если (SerialInertia == ~0u)
3010       Записывает в SerialInertia значение LowestSerial + InertiaBase
3012     Иначе
3014       Обновляет SerialInertia операцией += с InertiaInc
3015       Если (int32(SerialInertia) >= 0)
3017         Если (SerialInertia == LowestSerial)
3019           Записывает в SerialInertia значение ~0u
3020           Записывает в Serial.Value значение LowestSerial
3021           Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("New Serial.Value: %u (LowestSerial)", Serial.Value)
3022           Возвращает OnData(Reader, Context)
3024         Записывает в SerialInertia значение ~0u
3030 Возвращает Reader.IsEmpty() ? EStatus::EndOfStream : EStatus::NotEnoughData
```

<a id="sym-971734"></a>

## UE::Trace::FProtocol2Stage::OnData::FRotaItem::operator <

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 2874 · function

```
bool UE::Trace::FProtocol2Stage::OnData::FRotaItem::operator <(const FRotaItem & Rhs) const
```

AST · строки 2874–2879

```
2876 Объявляет — int32 Delta = Rhs.Serial - Serial;
2877 Объявляет — int32 Wrapped = uint32(Delta + 0x007f'fffe) >= uint32(0x00ff'fffd);
2878 Возвращает (Wrapped ^ (Delta > 0)) != 0
```

<a id="sym-971735"></a>

## UE::Trace::FProtocol2Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3034 · function

```
int32 UE::Trace::FProtocol2Stage::OnData(FStreamReader & Reader,FAnalysisBridge & Bridge)
```

AST · строки 3034–3161

```
3036 Объявляет — auto& Serial = Bridge.GetSerial();
3038 Цикл с условием — while (true)
3040   Объявляет — auto Mark = Reader.SaveMark();
3042   Объявляет — const auto* Header = Reader.GetPointer<Protocol2::FEventHeader>();
3043   Если (Header == nullptr)
3045     Выходит из ближайшего цикла или switch — break;
3048   Объявляет — uint32 Uid = uint32(Header->Uid) & uint32(Protocol2::EKnownEventUids::UidMask);
3050   Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Get(Uid);
3051   Если (TypeInfo == nullptr)
3054     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Invalid TypeInfo for Uid %u (Tid=%u)", Uid, Bridge.GetActiveThreadId())
3055     Выходит из ближайшего цикла или switch — break;
3058   Объявляет — uint32 BlockSize = Header->Size;
3061   Если (TypeInfo->IsSync())
3063     Выбор ветви — switch (ProtocolVersion)
3065       Ветка Protocol1::EProtocol::Id
3067         Объявляет — const auto* HeaderV1 = (Protocol1::FEventHeader*)Header;
3068         Если (HeaderV1->Serial != (Serial.Value & Serial.Mask))
3070           Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Tid=%u --> EventSerial=%u", Bridge.GetActiveThreadId(), HeaderV1->Serial)
3071           Возвращает HeaderV1->Serial
3073         Обновляет BlockSize операцией += с sizeof(*HeaderV1)
3075         Выходит из ближайшего цикла или switch — break;
3077       Ветка Protocol2::EProtocol::Id
3078       Ветка Protocol3::EProtocol::Id
3080         Объявляет — const auto* HeaderSync = (Protocol2::FEventHeaderSync*)Header;
3081         Объявляет — uint32 EventSerial = HeaderSync->SerialLow|(uint32(HeaderSync->SerialHigh) << 16);
3082         Если (EventSerial != (Serial.Value & Serial.Mask))
3084           Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Tid=%u --> EventSerial=%u", Bridge.GetActiveThreadId(), EventSerial)
3085           Возвращает EventSerial
3087         Обновляет BlockSize операцией += с sizeof(*HeaderSync)
3089         Выходит из ближайшего цикла или switch — break;
3092   Иначе
3094     Обновляет BlockSize операцией += с sizeof(*Header)
3097   Если (Reader.GetPointer(BlockSize) == nullptr)
3099     Выходит из ближайшего цикла или switch — break;
3102   Вызывает Reader.Advance(BlockSize)
3104   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3105     Объявляет — uint32 AuxSize = 0;
3107   Объявляет — FAuxDataCollector AuxCollector;
3108   Если (TypeInfo->MaybeHasAux())
3110     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3111       Объявляет — auto AuxMark = Reader.SaveMark();
3114     Объявляет — int AuxStatus = OnDataAux(Reader, AuxCollector);
3115     Если (AuxStatus == 0)
3117       Вызывает Reader.RestoreMark(Mark)
3118       Выходит из ближайшего цикла или switch — break;
3121     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3122       Записывает в AuxSize значение uint32(UPTRINT(Reader.SaveMark()) - UPTRINT(AuxMark))
3126   Если (TypeInfo->IsSync())
3128     Обновляет Serial.Value операцией += с 1
3129     Обновляет Serial.Value операцией &= с 0x3fffffff
3132   Объявляет — auto* EventData = (const uint8*)Header + BlockSize - Header->Size;
3133   Если (Uid == uint32(Protocol2::EKnownEventUids::NewEvent))
3137     Записывает в TypeInfo значение TypeRegistry.Add(EventData, 0)
3138     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3139       Вызывает Bridge.DebugLogNewEvent(Uid, TypeInfo, uint32(UPTRINT(Reader.SaveMark()) - UPTRINT(Mark)))
3141     Вызывает Bridge.OnNewType(TypeInfo)
3143   Иначе
3145     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3146       Объявляет — const uint32 EventSize = uint32(UPTRINT(Reader.SaveMark()) - UPTRINT(Mark));
3147       Вызывает Bridge.DebugLogEvent(TypeInfo, EventSize - AuxSize, AuxSize, Serial.Value - 1)
3149     Объявляет — FEventDataInfo EventDataInfo = { EventData, *TypeInfo, &AuxCollector, Header->Size, };
3156     Вызывает Bridge.OnEvent(EventDataInfo)
3160 Возвращает -1
```

<a id="sym-971736"></a>

## UE::Trace::FProtocol2Stage::OnDataAux

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3164 · function

```
int32 UE::Trace::FProtocol2Stage::OnDataAux(FStreamReader & Reader,FAuxDataCollector & Collector)
```

AST · строки 3164–3205

```
3166 Цикл с условием — while (true)
3168   Объявляет — const uint8* NextByte = Reader.GetPointer<uint8>();
3169   Если (NextByte == nullptr)
3171     Возвращает 0
3176   Если (NextByte[0] == 0)
3178     Вызывает Reader.Advance(1)
3179     Возвращает 1
3183   Объявляет — const auto* Header = Reader.GetPointer<Protocol1::FAuxHeader>();
3184   Если (Header == nullptr)
3186     Возвращает 0
3190   Объявляет — uint32 BlockSize = (Header->Size >> 8) + sizeof(*Header);
3191   Если (Reader.GetPointer(BlockSize) == nullptr)
3193     Возвращает 0
3197   Объявляет — FAuxData AuxData = {};
3198   Записывает в AuxData.Data значение Header->Data
3199   Записывает в AuxData.DataSize значение uint32(BlockSize - sizeof(*Header))
3200   Записывает в AuxData.FieldIndex значение uint16(Header->FieldIndex & Protocol1::FAuxHeader::FieldMask)
3201   Вызывает Collector.Push(AuxData)
3203   Вызывает Reader.Advance(BlockSize)
```

<a id="sym-971737"></a>

## UE::Trace::FProtocol4Stage::FProtocol4Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3216 · prototype

```
UE::Trace::FProtocol4Stage::FProtocol4Stage(uint32 Version,FTransport * InTransport)
```

[Разбор связанной реализации](symbols-0972.md#sym-971741)

<a id="sym-971738"></a>

## UE::Trace::FProtocol4Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3219 · prototype

```
int32 UE::Trace::FProtocol4Stage::OnData(FStreamReader & Reader,FAnalysisBridge & Bridge)
```

[Разбор связанной реализации](symbols-0972.md#sym-971742)

<a id="sym-971739"></a>

## UE::Trace::FProtocol4Stage::OnDataImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3220 · prototype

```
int32 UE::Trace::FProtocol4Stage::OnDataImpl(FStreamReader & Reader,FAnalysisBridge & Bridge)
```

[Разбор связанной реализации](symbols-0972.md#sym-971743)

<a id="sym-971740"></a>

## UE::Trace::FProtocol4Stage::OnDataKnown

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3221 · prototype

```
int32 UE::Trace::FProtocol4Stage::OnDataKnown(uint32 Uid,FStreamReader & Reader,FAnalysisBridge & Bridge)
```

[Разбор связанной реализации](symbols-0972.md#sym-971744)

<a id="sym-971741"></a>

## UE::Trace::FProtocol4Stage::FProtocol4Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3225 · function

```
UE::Trace::FProtocol4Stage::FProtocol4Stage(uint32 Version,FTransport * InTransport)
```

AST · строки 3225–3228

```
3226 Инициализирует — : FProtocol2Stage(Version, InTransport)
3227 Пустое тело функции.
```

<a id="sym-971742"></a>

## UE::Trace::FProtocol4Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3231 · function

```
int32 UE::Trace::FProtocol4Stage::OnData(FStreamReader & Reader,FAnalysisBridge & Bridge)
```

AST · строки 3231–3240

```
3233 Цикл с условием — while (true)
3235   Если (int32 TriResult = OnDataImpl(Reader, Bridge))
3237     Возвращает (TriResult < 0) ? ~TriResult : -1
```

<a id="sym-971743"></a>

## UE::Trace::FProtocol4Stage::OnDataImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3243 · function

```
int32 UE::Trace::FProtocol4Stage::OnDataImpl(FStreamReader & Reader,FAnalysisBridge & Bridge)
```

AST · строки 3243–3403

```
3245 Объявляет — auto& Serial = Bridge.GetSerial();
3250 Объявляет — auto Mark = Reader.SaveMark();
3252 Объявляет — const auto* UidCursor = Reader.GetPointer<uint8>();
3253 Если (UidCursor == nullptr)
3255   Возвращает 1
3258 Объявляет — uint32 UidBytes = 1 + !!(*UidCursor & Protocol4::EKnownEventUids::Flag_TwoByteUid);
3259 Если (UidBytes > 1 && Reader.GetPointer(UidBytes) == nullptr)
3261   Возвращает 1
3264 Объявляет — uint32 Uid = ~0u;
3265 Выбор ветви — switch (UidBytes)
3267   Ветка 1
3267     Записывает в Uid значение *UidCursor
3267     Выходит из ближайшего цикла или switch — break;
3268   Ветка 2
3268     Записывает в Uid значение *(uint16*)UidCursor
3268     Выходит из ближайшего цикла или switch — break;
3270 Обновляет Uid операцией >>= с Protocol4::EKnownEventUids::_UidShift
3272 Если (Uid < Bridge.GetUserUidBias())
3274   Вызывает Reader.Advance(UidBytes)
3275   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3276     Объявляет — FAnalysisState& State = Bridge.GetState();
3277     Записывает в State.TempUidBytes значение UidBytes
3279   Если (!OnDataKnown(Uid, Reader, Bridge))
3281     Вызывает Reader.RestoreMark(Mark)
3282     Возвращает 1
3284   Возвращает 0
3288 Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Get(Uid);
3289 Если (TypeInfo == nullptr)
3291   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Invalid TypeInfo for Uid %u (Tid=%u)", Uid, Bridge.GetActiveThreadId())
3292   Возвращает 1
3295 Если (!ensure(UidBytes == 2))
3297   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Invalid trace stream: Tid=%u Uid=%u encoded on 1 byte (instead of 2 bytes).", Bridge.GetActiveThreadId(), Uid)
3298   Возвращает 1
3302 Объявляет — const auto* Header = Reader.GetPointer<Protocol4::FEventHeader>();
3303 Если (Header == nullptr)
3305   Возвращает 1
3308 Объявляет — uint32 BlockSize = Header->Size;
3311 Если (TypeInfo->IsSync())
3313   Если (Reader.GetPointer<Protocol4::FEventHeaderSync>() == nullptr)
3315     Возвращает 1
3318   Объявляет — const auto* HeaderSync = (Protocol4::FEventHeaderSync*)Header;
3319   Объявляет — uint32 EventSerial = HeaderSync->SerialLow|(uint32(HeaderSync->SerialHigh) << 16);
3320   Если (EventSerial != (Serial.Value & Serial.Mask))
3322     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Tid=%u --> EventSerial=%u", Bridge.GetActiveThreadId(), EventSerial)
3323     Возвращает ~EventSerial
3325   Обновляет BlockSize операцией += с sizeof(*HeaderSync)
3327 Иначе
3329   Обновляет BlockSize операцией += с sizeof(*Header)
3333 Если (Reader.GetPointer(BlockSize) == nullptr)
3335   Возвращает 1
3338 Вызывает Reader.Advance(BlockSize)
3340 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3341   Объявляет — uint32 AuxSize = 0;
3345 Объявляет — FAuxDataCollector AuxCollector;
3346 Если (TypeInfo->MaybeHasAux())
3349   Объявляет — auto NextMark = Reader.SaveMark();
3350   Если (TypeInfo->IsImportant())
3352     Вызывает Reader.RestoreMark(Mark)
3353     Вызывает Reader.Advance(sizeof(Protocol4::FEventHeader) + TypeInfo->EventSize)
3356   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3357     Объявляет — auto AuxMark = Reader.SaveMark();
3360   Объявляет — int AuxStatus = OnDataAux(Reader, AuxCollector);
3361   Если (AuxStatus == 0)
3363     Вызывает Reader.RestoreMark(Mark)
3364     Возвращает 1
3367   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3368     Записывает в AuxSize значение uint32(UPTRINT(Reader.SaveMark()) - UPTRINT(AuxMark))
3374   Если (TypeInfo->IsImportant())
3376     Вызывает Reader.RestoreMark(NextMark)
3380 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3381   Объявляет — const uint32 EventSize = uint32(UPTRINT(Reader.SaveMark()) - UPTRINT(Mark));
3382   Вызывает Bridge.DebugLogEvent(TypeInfo, EventSize - AuxSize, AuxSize, Serial.Value)
3386 Если (TypeInfo->IsSync())
3388   Обновляет Serial.Value операцией += с 1
3389   Обновляет Serial.Value операцией &= с 0x7fffffff
3393 Объявляет — FEventDataInfo EventDataInfo = { (const uint8*)Header + BlockSize - Header->Size, *TypeInfo, &AuxCollector, Header->Size, };
3400 Вызывает Bridge.OnEvent(EventDataInfo)
3402 Возвращает 0
```

<a id="sym-971744"></a>

## UE::Trace::FProtocol4Stage::OnDataKnown

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3406 · function

```
int32 UE::Trace::FProtocol4Stage::OnDataKnown(uint32 Uid,FStreamReader & Reader,FAnalysisBridge & Bridge)
```

AST · строки 3406–3492

```
3411 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3412   Объявляет — FAnalysisState& State = Bridge.GetState();
3415 Выбор ветви — switch (Uid)
3417   Ветка Protocol4::EKnownEventUids::NewEvent
3419     Объявляет — const auto* Size = Reader.GetPointer<uint16>();
3420     Если (!Size)
3422       Возвращает 0
3424     Объявляет — const void* EventTypeAndData = Reader.GetPointer(sizeof(*Size) + *Size);
3425     Если (!EventTypeAndData)
3427       Возвращает 0
3429     Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Add(Size + 1, 4);
3430     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3431       Вызывает Bridge.DebugLogNewEvent(Uid, TypeInfo, uint32(State.TempUidBytes + sizeof(*Size) + *Size))
3433     Вызывает Bridge.OnNewType(TypeInfo)
3434     Вызывает Reader.Advance(sizeof(*Size) + *Size)
3436     Возвращает 1
3438   Ветка Protocol4::EKnownEventUids::EnterScope
3439   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3440     Вызывает Bridge.DebugLogEnterScopeEvent(Uid, State.TempUidBytes)
3442   Вызывает Bridge.EnterScope()
3443   Возвращает 1
3445   Ветка Protocol4::EKnownEventUids::LeaveScope
3446   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3447     Вызывает Bridge.DebugLogLeaveScopeEvent(Uid, State.TempUidBytes)
3449   Вызывает Bridge.LeaveScope()
3450   Возвращает 1
3452   Ветка Protocol4::EKnownEventUids::EnterScope_T
3454     Объявляет — const uint8* Stamp = Reader.GetPointer(sizeof(uint64) - 1);
3455     Если (!Stamp)
3457       Возвращает 0
3460     Объявляет — const uint64 RelativeTimestamp = *(uint64*)(Stamp - 1) >> 8;
3461     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3462       Вызывает Bridge.DebugLogEnterScopeEvent(Uid, RelativeTimestamp, uint32(State.TempUidBytes + sizeof(uint64) - 1))
3464     Вызывает Bridge.EnterScope(RelativeTimestamp)
3466     Вызывает Reader.Advance(sizeof(uint64) - 1)
3468     Возвращает 1
3470   Ветка Protocol4::EKnownEventUids::LeaveScope_T
3472     Объявляет — const uint8* Stamp = Reader.GetPointer(sizeof(uint64) - 1);
3473     Если (!Stamp)
3475       Возвращает 0
3478     Объявляет — const uint64 RelativeTimestamp = *(uint64*)(Stamp - 1) >> 8;
3479     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3480       Вызывает Bridge.DebugLogLeaveScopeEvent(Uid, RelativeTimestamp, uint32(State.TempUidBytes + sizeof(uint64) - 1))
3482     Вызывает Bridge.LeaveScope(RelativeTimestamp)
3484     Вызывает Reader.Advance(sizeof(uint64) - 1)
3486     Возвращает 1
3488   Ветка default
3489     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Cannot process known event %llu with Uid %u", State.TotalEventCount, Uid)
3490     Возвращает 0
3491 Операция — ;
```

<a id="sym-971745"></a>

## UE::Trace::FProtocol5Stage::FProtocol5Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3503 · prototype

```
UE::Trace::FProtocol5Stage::FProtocol5Stage(FTransport * InTransport)
```

[Разбор связанной реализации](symbols-0972.md#sym-971766)

<a id="sym-971746"></a>

## UE::Trace::FProtocol5Stage::~FProtocol5Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3504 · prototype

```
UE::Trace::FProtocol5Stage::~FProtocol5Stage()
```

[Разбор связанной реализации](symbols-0972.md#sym-971767)

<a id="sym-971747"></a>

## UE::Trace::FProtocol5Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3506 · prototype

```
void UE::Trace::FProtocol5Stage::ExitStage(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971768)

<a id="sym-971748"></a>

## UE::Trace::FProtocol5Stage::FSerialDistancePredicate::operator () 

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3556 · function

```
bool UE::Trace::FProtocol5Stage::FSerialDistancePredicate::operator () (const FEventDescStream & Lhs,const FEventDescStream & Rhs) const
```

AST · строки 3556–3565

```
3562 Объявляет — uint32 Ld = Lhs.EventDescs->Serial - Origin;
3563 Объявляет — uint32 Rd = Rhs.EventDescs->Serial - Origin;
3564 Возвращает Ld < Rd
```

<a id="sym-971749"></a>

## UE::Trace::FProtocol5Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3581 · prototype

```
EStatus UE::Trace::FProtocol5Stage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971769)

<a id="sym-971750"></a>

## UE::Trace::FProtocol5Stage::OnDataNewEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3582 · prototype

```
EStatus UE::Trace::FProtocol5Stage::OnDataNewEvents(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971770)

<a id="sym-971751"></a>

## UE::Trace::FProtocol5Stage::OnDataImportant

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3583 · prototype

```
EStatus UE::Trace::FProtocol5Stage::OnDataImportant(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971771)

<a id="sym-971752"></a>

## UE::Trace::FProtocol5Stage::OnDataPseudoImportant

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3584 · prototype

```
EStatus UE::Trace::FProtocol5Stage::OnDataPseudoImportant(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971772)

<a id="sym-971753"></a>

## UE::Trace::FProtocol5Stage::OnDataNormal

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3585 · prototype

```
EStatus UE::Trace::FProtocol5Stage::OnDataNormal(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971774)

<a id="sym-971754"></a>

## UE::Trace::FProtocol5Stage::ParseImportantEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3586 · prototype

```
int32 UE::Trace::FProtocol5Stage::ParseImportantEvents(FStreamReader & Reader,EventDescArray & OutEventDescs,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971773)

<a id="sym-971755"></a>

## UE::Trace::FProtocol5Stage::ParseEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3587 · prototype

```
int32 UE::Trace::FProtocol5Stage::ParseEvents(FStreamReader & Reader,EventDescArray & OutEventDescs,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971780)

<a id="sym-971756"></a>

## UE::Trace::FProtocol5Stage::ParseEventsWithAux

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3588 · prototype

```
int32 UE::Trace::FProtocol5Stage::ParseEventsWithAux(FStreamReader & Reader,EventDescArray & OutEventDescs,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971781)

<a id="sym-971757"></a>

## UE::Trace::FProtocol5Stage::ParseEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3589 · prototype

```
int32 UE::Trace::FProtocol5Stage::ParseEvent(FStreamReader & Reader,FEventDesc & OutEventDesc,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971783)

<a id="sym-971758"></a>

## UE::Trace::FProtocol5Stage::SetSizeIfKnownEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3590 · prototype

```
void UE::Trace::FProtocol5Stage::SetSizeIfKnownEvent(uint32 Uid,uint32 & InOutEventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971788)

<a id="sym-971759"></a>

## UE::Trace::FProtocol5Stage::DispatchKnownEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3591 · prototype

```
bool UE::Trace::FProtocol5Stage::DispatchKnownEvent(const FMachineContext & Context,uint32 Uid,const FEventDesc * Cursor)
```

[Разбор связанной реализации](symbols-0972.md#sym-971789)

<a id="sym-971760"></a>

## UE::Trace::FProtocol5Stage::DispatchNormalEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3592 · prototype

```
int32 UE::Trace::FProtocol5Stage::DispatchNormalEvents(const FMachineContext & Context,TArray<FEventDescStream> & EventDescHeap)
```

[Разбор связанной реализации](symbols-0972.md#sym-971775)

<a id="sym-971761"></a>

## UE::Trace::FProtocol5Stage::DispatchEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3593 · prototype

```
int32 UE::Trace::FProtocol5Stage::DispatchEvents(const FMachineContext & Context,TArray<FEventDescStream> & EventDescHeap)
```

[Разбор связанной реализации](symbols-0972.md#sym-971777)

<a id="sym-971762"></a>

## UE::Trace::FProtocol5Stage::DispatchEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3594 · prototype

```
int32 UE::Trace::FProtocol5Stage::DispatchEvents(const FMachineContext & Context,const FEventDesc * EventDesc,uint32 Count)
```

[Разбор связанной реализации](symbols-0972.md#sym-971790)

<a id="sym-971763"></a>

## UE::Trace::FProtocol5Stage::DetectSerialGaps

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3595 · prototype

```
void UE::Trace::FProtocol5Stage::DetectSerialGaps(TArray<FEventDescStream> & EventDescHeap)
```

[Разбор связанной реализации](symbols-0972.md#sym-971785)

<a id="sym-971764"></a>

## UE::Trace::FProtocol5Stage::ForEachSerialGap

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3597 · prototype

```
void UE::Trace::FProtocol5Stage::ForEachSerialGap(const TArray<FEventDescStream> & EventDescHeap,Callback && InCallback)
```

[Разбор связанной реализации](symbols-0972.md#sym-971784)

<a id="sym-971765"></a>

## UE::Trace::FProtocol5Stage::PrintParsedEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3599 · prototype

```
void UE::Trace::FProtocol5Stage::PrintParsedEvent(int EventIndex,const FEventDesc & EventDesc,int32 Size)
```

[Разбор связанной реализации](symbols-0972.md#sym-971779)

<a id="sym-971766"></a>

## UE::Trace::FProtocol5Stage::FProtocol5Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3617 · function

```
UE::Trace::FProtocol5Stage::FProtocol5Stage(FTransport * InTransport)
```

AST · строки 3617–3623

```
3618 Инициализирует — : BaseTransport(InTransport) , Transport(*(FTidPacketTransport*)InTransport) , SyncCount(Transport.GetSyncCount())
3622 Вызывает EventDescs.Reserve(8 << 10)
```

<a id="sym-971767"></a>

## UE::Trace::FProtocol5Stage::~FProtocol5Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3626 · function

```
UE::Trace::FProtocol5Stage::~FProtocol5Stage()
```

AST · строки 3626–3629

```
3628 Операция — delete BaseTransport
```

<a id="sym-971768"></a>

## UE::Trace::FProtocol5Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3632 · function

```
void UE::Trace::FProtocol5Stage::ExitStage(const FMachineContext & Context)
```

AST · строки 3632–3644

```
3635 Если (!Transport.IsEmpty())
3637   Вызывает Context.EmitMessage(EAnalysisMessageSeverity::Warning, TEXT("Transport buffers are not empty at end of analysis (protocol 5)!"))
3640 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3641   Записывает в Context.Bridge.GetSerial().Value значение NextSerial
3642   Вызывает Transport.DebugEnd()
```

<a id="sym-971769"></a>

## UE::Trace::FProtocol5Stage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3647 · function

```
FProtocol5Stage::EStatus UE::Trace::FProtocol5Stage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

AST · строки 3647–3710

```
3651 Вызывает Transport.SetReader(Reader)
3652 Объявляет — const FTidPacketTransport::ETransportResult Result = Transport.Update();
3653 Если (Result == FTidPacketTransport::ETransportResult::Error)
3655   Вызывает Context.EmitMessage( EAnalysisMessageSeverity::Error, TEXT("An error was detected in the transport layer, most likely due to a corrupt trace file. See log for details.") )
3659   Возвращает EStatus::Error
3662 Тело цикла — do
3666   Объявляет — EStatus Ret = OnDataNewEvents(Context);
3667   Если (Ret == EStatus::Error)
3669     Возвращает Ret
3673   Записывает в Ret значение OnDataImportant(Context)
3674   Если (Ret == EStatus::Error)
3676     Возвращает Ret
3678   Объявляет — bool bNotEnoughData = (Ret == EStatus::NotEnoughData);
3682   Записывает в Ret значение OnDataPseudoImportant(Context)
3683   Если (Ret == EStatus::Error)
3685     Возвращает Ret
3687   Обновляет bNotEnoughData операцией |= с (Ret == EStatus::NotEnoughData)
3690   Записывает в Ret значение OnDataNormal(Context)
3691   Если (Ret == EStatus::Error)
3693     Возвращает Ret
3695   Если (Ret == EStatus::Sync)
3698     Возвращает OnData(Reader, Context)
3700   Обновляет bNotEnoughData операцией |= с (Ret == EStatus::NotEnoughData)
3702   Если (bNotEnoughData && !bSkipSerial)
3704     Возвращает EStatus::NotEnoughData
3662 Условие продолжения — (bSkipSerial)
3709 Возвращает Reader.CanMeetDemand() ? EStatus::Continue : EStatus::EndOfStream
```

<a id="sym-971770"></a>

## UE::Trace::FProtocol5Stage::OnDataNewEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3713 · function

```
FProtocol5Stage::EStatus UE::Trace::FProtocol5Stage::OnDataNewEvents(const FMachineContext & Context)
```

AST · строки 3713–3739

```
3715 Вызывает EventDescs.Reset()
3717 Объявляет — FStreamReader* ThreadReader = Transport.GetKnownStream(FTidPacketTransport::EThreadStreamIndex::Events);
3718 Если (ThreadReader->IsEmpty())
3720   Возвращает EStatus::EndOfStream
3723 Если (ParseImportantEvents(*ThreadReader, EventDescs, Context) < 0)
3725   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to parse important events")
3726   Возвращает EStatus::Error
3729 Перебор — for (const FEventDesc& EventDesc : EventDescs)
3731   Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Add(EventDesc.Data, EventVersion);
3732   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3733     Вызывает Context.Bridge.DebugLogNewEvent(uint32(EventDesc.Uid), TypeInfo, EventDesc.EventSize + EventDesc.AuxSize)
3735   Вызывает Context.Bridge.OnNewType(TypeInfo)
3738 Возвращает EStatus::EndOfStream
```

<a id="sym-971771"></a>

## UE::Trace::FProtocol5Stage::OnDataImportant

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3742 · function

```
FProtocol5Stage::EStatus UE::Trace::FProtocol5Stage::OnDataImportant(const FMachineContext & Context)
```

AST · строки 3742–3780

```
3744 Операция — static_assert(ETransportTid::Importants == ETransportTid::Internal, "It is assumed there is only one 'important' thread stream");
3746 Вызывает EventDescs.Reset()
3748 Объявляет — FStreamReader* ThreadReader = Transport.GetKnownStream(FTidPacketTransport::EThreadStreamIndex::Importants);
3749 Если (ThreadReader->IsEmpty())
3751   Возвращает EStatus::EndOfStream
3754 Если (ParseImportantEvents(*ThreadReader, EventDescs, Context) < 0)
3756   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to parse important events")
3757   Возвращает EStatus::Error
3760 Объявляет — bool bNotEnoughData = !ThreadReader->IsEmpty();
3762 Если (EventDescs.Num() <= 0)
3764   Возвращает bNotEnoughData ? EStatus::NotEnoughData : EStatus::EndOfStream
3769 Объявляет — FEventDesc& EventDesc = EventDescs.Emplace_GetRef();
3770 Записывает в EventDesc.Serial значение ESerial::Terminal
3772 Вызывает Context.Bridge.SetActiveThread(ETransportTid::Importants)
3773 Если (DispatchEvents(Context, EventDescs.GetData(), EventDescs.Num() - 1) < 0)
3775   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to dispatch important events")
3776   Возвращает EStatus::Error
3779 Возвращает bNotEnoughData ? EStatus::NotEnoughData : EStatus::EndOfStream
```

<a id="sym-971772"></a>

## UE::Trace::FProtocol5Stage::OnDataPseudoImportant

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3783 · function

```
FProtocol5Stage::EStatus UE::Trace::FProtocol5Stage::OnDataPseudoImportant(const FMachineContext & Context)
```

AST · строки 3783–3835

```
3785 Вызывает EventDescs.Reset()
3787 Объявляет — FStreamReader* ThreadReader = Transport.GetKnownStream(FTidPacketTransport::EThreadStreamIndex::PseudoImportants);
3788 Если (ThreadReader->IsEmpty())
3790   Возвращает EStatus::EndOfStream
3793 Если (ParseEvents(*ThreadReader, EventDescs, Context) < 0)
3795   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to parse on connect events")
3796   Возвращает EStatus::Error
3799 Объявляет — bool bNotEnoughData = !ThreadReader->IsEmpty();
3801 Если (EventDescs.Num() <= 0)
3803   Возвращает bNotEnoughData ? EStatus::NotEnoughData : EStatus::EndOfStream
3808 Перебор — for (auto& Event : EventDescs)
3810   Если (Event.Serial != ESerial::Ignored)
3814     Если (Event.Serial != 0)
3816       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Warning: An event in PseudoImportant thread contained a non-zero serial.")
3818     Записывает в Event.Serial значение ESerial::Ignored
3824 Объявляет — FEventDesc& EventDesc = EventDescs.Emplace_GetRef();
3825 Записывает в EventDesc.Serial значение ESerial::Terminal
3827 Вызывает Context.Bridge.SetActiveThread(ETransportTid::PseudoImportants)
3828 Если (DispatchEvents(Context, EventDescs.GetData(), EventDescs.Num() - 1) < 0)
3830   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to dispatch pseudo important events")
3831   Возвращает EStatus::Error
3834 Возвращает bNotEnoughData ? EStatus::NotEnoughData : EStatus::EndOfStream
```

<a id="sym-971773"></a>

## UE::Trace::FProtocol5Stage::ParseImportantEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3838 · function

```
int32 UE::Trace::FProtocol5Stage::ParseImportantEvents(FStreamReader & Reader,EventDescArray & OutEventDescs,const FMachineContext & Context)
```

AST · строки 3838–3930

```
3840 Объявляет — using namespace Protocol5;
3842 Цикл с условием — while (true)
3844   Объявляет — uint32 Remaining = Reader.GetRemaining();
3845   Если (Remaining < sizeof(FImportantEventHeader))
3847     Возвращает 1
3850   Объявляет — const auto* Header = Reader.GetPointerUnchecked<FImportantEventHeader>();
3851   Если (Remaining < uint32(Header->Size) + sizeof(FImportantEventHeader))
3853     Возвращает 1
3856   Объявляет — uint32 Uid = Header->Uid;
3858   Объявляет — FEventDesc EventDesc;
3859   Записывает в EventDesc.Serial значение ESerial::Ignored
3860   Записывает в EventDesc.Uid значение (uint16)Uid
3861   Записывает в EventDesc.Data значение Header->Data
3865   Если (Uid == EKnownUids::NewEvent)
3867     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3868       Записывает в EventDesc.EventSize значение sizeof(*Header) + Header->Size
3870     Вызывает OutEventDescs.Add(EventDesc)
3871     Вызывает Reader.Advance(sizeof(*Header) + Header->Size)
3872     Переходит к следующей итерации — continue;
3875   Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Get(Uid);
3876   Если (TypeInfo == nullptr)
3878     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("UID %u (0x%X) was not declared yet.", Uid, Uid)
3879     Возвращает 1
3882   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3883     Записывает в EventDesc.EventSize значение sizeof(*Header) + TypeInfo->EventSize
3886   Если (TypeInfo->MaybeHasAux())
3888     Записывает в EventDesc.bHasAux значение 1
3891   Вызывает OutEventDescs.Add(EventDesc)
3893   Если (TypeInfo->MaybeHasAux())
3895     Объявляет — const uint8* Cursor = Header->Data + TypeInfo->EventSize;
3896     Объявляет — const uint8* End = Header->Data + Header->Size;
3897     Цикл с условием — while (Cursor <= End)
3899       Если (Cursor[0] == uint8(EKnownUids::AuxDataTerminal))
3901         Выходит из ближайшего цикла или switch — break;
3904       Вызывает check(Cursor[0] == uint8(EKnownUids::AuxData))
3905       Объявляет — const auto* AuxHeader = (FAuxHeader*)Cursor;
3907       Объявляет — FEventDesc& AuxDesc = OutEventDescs.Emplace_GetRef();
3908       Записывает в AuxDesc.Uid значение uint8(EKnownUids::AuxData)
3909       Записывает в AuxDesc.Data значение AuxHeader->Data
3910       Записывает в AuxDesc.Serial значение ESerial::Ignored
3912       Записывает в Cursor значение AuxHeader->Data + (AuxHeader->Pack >> FAuxHeader::SizeShift)
3914       Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
3915         Записывает в AuxDesc.EventSize значение sizeof(FAuxHeader)
3916         Записывает в AuxDesc.AuxSize значение (AuxHeader->Pack >> FAuxHeader::SizeShift)
3920     Если (Cursor[0] != uint8(EKnownUids::AuxDataTerminal))
3922       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Expecting AuxDataTerminal event")
3923       Вызывает Context.EmitMessage(EAnalysisMessageSeverity::Warning, TEXT("Expected an aux data terminal in the stream."))
3924       Возвращает -1
3928   Вызывает Reader.Advance(sizeof(*Header) + Header->Size)
```

<a id="sym-971774"></a>

## UE::Trace::FProtocol5Stage::OnDataNormal

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 3933 · function

```
FProtocol5Stage::EStatus UE::Trace::FProtocol5Stage::OnDataNormal(const FMachineContext & Context)
```

AST · строки 3933–4161

```
3937 Вызывает EventDescs.Reset()
3938 Объявляет — bool bNotEnoughData = false;
3940 Объявляет — TArray<FEventDescStream> EventDescHeap;
3941 Вызывает EventDescHeap.Reserve(Transport.GetThreadCount())
3943 Записывает в bSkipSerial значение false
3945 Цикл — for (uint32 i = (uint32)FTidPacketTransport::EThreadStreamIndex::RealThreadsStart, n = Transport.GetThreadCount(); i < n; ++i)
3947   Объявляет — uint32 NumEventDescs = EventDescs.Num();
3949   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(3, "Thread:%u Id:%u", i, Transport.GetThreadId(i))
3952   Объявляет — FStreamReader* ThreadReader = Transport.GetThreadStream(i);
3956   Объявляет — constexpr uint32 MaxAccumulatedBytes = 2'000'000'000u;
3957   Если (ThreadReader->GetRemaining() > MaxAccumulatedBytes)
3959     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Trace analysis accumulated too much data (%.2f MiB on thread %u) and will start to skip the missing serial sync events!", (double)ThreadReader->GetRemaining() / (1024.0 * 1024.0), Transport.GetThreadId(i))
3962     Если (!bSkipSerialError)
3964       Записывает в bSkipSerialError значение true
3965       Вызывает Context.EmitMessagef( EAnalysisMessageSeverity::Error, TEXT("Trace analysis accumulated too much data (%.2f MiB on thread %u) and will start to skip the missing serial sync events!"), (double)ThreadReader->GetRemaining() / (1024.0 * 1024.0), Transport.GetThreadId(i) )
3972     Записывает в bSkipSerial значение true
3975   Если (ParseEvents(*ThreadReader, EventDescs, Context) < 0)
3977     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to parse events")
3978     Возвращает EStatus::Error
3981   Обновляет bNotEnoughData операцией |= с !ThreadReader->IsEmpty()
3983   Если (uint32(EventDescs.Num()) != NumEventDescs)
3986     Объявляет — FEventDesc& EventDesc = EventDescs.Emplace_GetRef();
3987     Записывает в EventDesc.Serial значение ESerial::Terminal
3989     Объявляет — FEventDescStream Out;
3990     Записывает в Out.ThreadId значение Transport.GetThreadId(i)
3991     Записывает в Out.TransportIndex значение i
3992     Записывает в Out.ContainerIndex значение NumEventDescs
3993     Вызывает EventDescHeap.Add(Out)
3996   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(3, "Thread:%u bNotEnoughData:%d", i, bNotEnoughData)
4000 Перебор — for (FEventDescStream& Stream : EventDescHeap)
4002   Записывает в Stream.EventDescs значение EventDescs.GetData() + Stream.ContainerIndex
4005 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4006   Объявляет — FAnalysisState& State = Context.Bridge.GetState();
4007   Если (EventDescs.Num() > State.MaxEventDescs)
4009     Записывает в State.MaxEventDescs значение EventDescs.Num()
4013 Объявляет — const bool bSync = (SyncCount != Transport.GetSyncCount());
4015 Объявляет — int32 NumAvailableEvents = EventDescs.Num();
4019 Объявляет — int32 NumDispatchedEvents = DispatchNormalEvents(Context, EventDescHeap);
4020 Если (NumDispatchedEvents < 0)
4022   Возвращает EStatus::Error
4024 Обновляет NumAvailableEvents операцией += с SerialGaps.Num()
4025 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Dispatched %d normal events (%d --> %d)", NumDispatchedEvents, NumAvailableEvents, NumAvailableEvents - NumDispatchedEvents)
4026 Обновляет NumAvailableEvents операцией -= с NumDispatchedEvents
4027 Вызывает check(NumAvailableEvents >= 0)
4030 Если (OldNextSerial == NextSerial)
4032   Операция — ++NextSerialWaitCount
4034 Иначе
4036   Записывает в OldNextSerial значение NextSerial
4037   Записывает в NextSerialWaitCount значение 0
4044 Объявляет — constexpr int32 MaxAvailableEventsHighLimit = 90'000'000;
4045 Объявляет — constexpr int32 MaxAvailableEventsLowLimit = 50'000'000;
4046 Объявляет — constexpr uint32 MaxNextSerialWaitCount = 20;
4047 Объявляет — bool bSkipSerialNow = false;
4048 Если (SyncCount > 0 && !bSkipSerialError && NumAvailableEvents > MaxAvailableEventsHighLimit && NextSerialWaitCount > MaxNextSerialWaitCount)
4053   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Trace analysis accumulated too much data (%d parsed events) and will start to skip the missing serial sync events!", NumAvailableEvents)
4054   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("NextSerial=%u", NextSerial)
4056   Если (!bSkipSerialError)
4058     Записывает в bSkipSerialError значение true
4059     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4060       Если (UE::Trace::Analysis::GDebugLevel >= 2)
4062         Перебор — for (const auto& Stream : EventDescHeap)
4064           Объявляет — const FEventDesc* EventDesc = Stream.EventDescs;
4065           Цикл с условием — while (EventDesc->Serial != ESerial::Terminal)
4067             Если (EventDesc->Serial == NextSerial)
4069               Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Found next serial on thread %u (event %d)", Stream.ThreadId, (int32)(EventDesc - Stream.EventDescs))
4071             Операция — ++EventDesc
4076     Вызывает Context.EmitMessagef( EAnalysisMessageSeverity::Error, TEXT("Trace analysis accumulated too much data (%d parsed events) and will start to skip the missing serial sync events!"), NumAvailableEvents)
4080   Записывает в bSkipSerialNow значение true
4082 Если (bSkipSerialNow || (bSkipSerialError && NumAvailableEvents > MaxAvailableEventsLowLimit))
4085   Тело цикла — do
4088     Записывает в bSkipSerial значение true
4089     Записывает в NextSerialWaitCount значение 0
4090     Объявляет — int32 NumDispatchedEvents = DispatchNormalEvents(Context, EventDescHeap);
4091     Если (NumDispatchedEvents < 0)
4093       Возвращает EStatus::Error
4095     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Skipped serials and dispatched %d normal events (%d --> %d)", NumDispatchedEvents, NumAvailableEvents, NumAvailableEvents - NumDispatchedEvents)
4096     Обновляет NumAvailableEvents операцией -= с NumDispatchedEvents
4097     Вызывает check(NumAvailableEvents >= 0)
4085   Условие продолжения — (NumAvailableEvents > MaxAvailableEventsLowLimit)
4102 Ветка препроцессора — #if 0
4105   Если (Transport.GetReader()->IsEmpty() && NumAvailableEvents > 0)
4107     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Trace reader is empty, but there are still %d parsed events not dispatched. Starting to skip the missing serial sync events!", NumAvailableEvents)
4108     Вызывает Context.EmitMessagef( EAnalysisMessageSeverity::Error, TEXT("Trace reader is empty, but there are still %d parsed events not dispatched. Starting to skip the missing serial sync events!"), NumAvailableEvents)
4111     Цикл с условием — while (true)
4114       Записывает в bSkipSerial значение true
4115       Записывает в NextSerialWaitCount значение 0
4116       Объявляет — int32 NumDispatchedEvents = DispatchNormalEvents(Context, EventDescHeap);
4117       Если (NumDispatchedEvents < 0)
4119         Возвращает EStatus::Error
4121       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Skipped serials and dispatched %d normal events (%d --> %d)", NumDispatchedEvents, NumAvailableEvents, NumAvailableEvents - NumDispatchedEvents)
4122       Обновляет NumAvailableEvents операцией -= с NumDispatchedEvents
4123       Вызывает check(NumAvailableEvents >= 0)
4125       Если (NumAvailableEvents == 0)
4127         Выходит из ближайшего цикла или switch — break;
4129       Если (NumDispatchedEvents == 0)
4131         Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Cannot dispatch the remaining %d (incomplete) parsed events!", NumAvailableEvents)
4132         Выходит из ближайшего цикла или switch — break;
4135     Записывает в bNotEnoughData значение false
4136     Записывает в bSkipSerial значение false
4143 Перебор — for (FEventDescStream& Stream : EventDescHeap)
4145   Объявляет — const FEventDesc& EventDesc = Stream.EventDescs[0];
4146   Объявляет — uint32 HeaderSize = 1 + EventDesc.bTwoByteUid + (ESerial::Bits / 8);
4148   Объявляет — FStreamReader* Reader = Transport.GetThreadStream(Stream.TransportIndex);
4149   Вызывает Reader->Backtrack(EventDesc.Data - HeaderSize)
4152 Если (bSync && SyncCount == Transport.GetSyncCount())
4154   Возвращает EStatus::Sync
4156 Если (bNotEnoughData)
4158   Возвращает EStatus::NotEnoughData
4160 Возвращает EStatus::EndOfStream
```

<a id="sym-971775"></a>

## UE::Trace::FProtocol5Stage::DispatchNormalEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4164 · function

```
int32 UE::Trace::FProtocol5Stage::DispatchNormalEvents(const FMachineContext & Context,TArray<FEventDescStream> & EventDescHeap)
```

AST · строки 4164–4255

```
4166 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Queued event descs: %d", EventDescs.Num())
4169 Объявляет — int32 NumDispatchedUnsyncEvents = 0;
4170 Перебор — for (FEventDescStream& Stream : EventDescHeap)
4173   Объявляет — const FEventDesc* EndDesc = Stream.EventDescs;
4174   Цикл — for (; EndDesc->Serial == ESerial::Ignored; ++EndDesc)
4174     Операция — ;
4177   Объявляет — const FEventDesc* StartDesc = Stream.EventDescs;
4178   Объявляет — int32 DescNum = int32(UPTRINT(EndDesc - StartDesc));
4179   Если (DescNum > 0)
4181     Обновляет NumDispatchedUnsyncEvents операцией += с DescNum
4183     Вызывает Context.Bridge.SetActiveThread(Stream.ThreadId)
4185     Если (DispatchEvents(Context, StartDesc, DescNum) < 0)
4187       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to dispatch events")
4188       Возвращает -1
4191     Записывает в Stream.EventDescs значение EndDesc
4196 Объявляет — int32 NumTerminators = EventDescHeap.Num();
4197 Вызывает EventDescHeap.RemoveAllSwap([] (const FEventDescStream& Stream) { return (Stream.EventDescs->Serial == ESerial::Terminal); })
4201 Обновляет NumTerminators операцией -= с EventDescHeap.Num()
4204 Если (UNLIKELY(EventDescHeap.IsEmpty()))
4206   Возвращает NumDispatchedUnsyncEvents + NumTerminators
4210 Вызывает EventDescHeap.Heapify(FSerialDistancePredicate{NextSerial})
4212 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4213   Если (UE::Trace::Analysis::GDebugLevel >= 2)
4215     Объявляет — const FEventDescStream& TopStream = EventDescHeap.HeapTop();
4216     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("NextSerial=%u LowestSerial=%d (Tid=%u)", NextSerial, TopStream.EventDescs[0].Serial, TopStream.ThreadId)
4221 Если (bSkipSerial)
4223   Объявляет — uint32 LowestSerial = EventDescHeap.HeapTop().EventDescs[0].Serial;
4224   Если (LowestSerial != NextSerial)
4226     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4227       Объявляет — uint32 SerialsToSkip = ((LowestSerial & ESerial::Mask) + ESerial::Range - (NextSerial & ESerial::Mask)) & ESerial::Mask;
4228       Обновляет Context.Bridge.GetState().NumSkippedSerials операцией += с SerialsToSkip
4229       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Warning: NextSerial skips %u events (from %u to %u)", SerialsToSkip, NextSerial, LowestSerial)
4231     Записывает в NextSerial значение LowestSerial
4234 Иначе
4235   Если (NextSerial == ~0u)
4237     Объявляет — uint32 LowestSerial = EventDescHeap.HeapTop().EventDescs[0].Serial;
4238     Если (Transport.GetSyncCount() || LowestSerial == 0)
4240       Записывает в NextSerial значение LowestSerial
4241       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("NextSerial=%u", NextSerial)
4245 Вызывает DetectSerialGaps(EventDescHeap)
4247 Объявляет — int32 NumDispatchedEvents = DispatchEvents(Context, EventDescHeap);
4248 Если (NumDispatchedEvents < 0)
4250   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to dispatch events")
4251   Возвращает -1
4254 Возвращает NumDispatchedUnsyncEvents + NumTerminators + NumDispatchedEvents
```

<a id="sym-971776"></a>

## UE::Trace::FProtocol5Stage::DispatchNormalEvents::__anon2e3a48201202

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4198 · function

```
UE::Trace::FProtocol5Stage::DispatchNormalEvents::__anon2e3a48201202(const FEventDescStream& Stream)
```

Лямбда AST · строки 4198–4200

```
4197 Захват лямбды — []
4199 Возвращает (Stream.EventDescs->Serial == ESerial::Terminal)
```

<a id="sym-971777"></a>

## UE::Trace::FProtocol5Stage::DispatchEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4258 · function

```
int32 UE::Trace::FProtocol5Stage::DispatchEvents(const FMachineContext & Context,TArray<FEventDescStream> & EventDescHeap)
```

AST · строки 4258–4419

```
4260 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4261   Объявляет — FAnalysisState& State = Context.Bridge.GetState();
4264 Объявляет — auto UpdateHeap = [&] (const FEventDescStream& Stream, const FEventDesc* EventDesc) { if (EventDesc->Serial != ESerial::Terminal) { // Stream reference is for an element of EventDescHeap array, so we copy it before modifying the array. FEventDescStream Next = Stream; Next.EventDescs = EventDesc; // We can now discard the top stream from the heap and push the updated stream to the heap. EventDescHeap.HeapPopDiscard(FSerialDistancePredicate{ NextSerial }, EAllowShrinking::No); EventDescHeap.HeapPush(Next, FSerialDistancePredicate{ NextSerial }); } else { EventDescHeap.HeapPopDiscard(FSerialDistancePredicate{ NextSerial }, EAllowShrinking::No); } };
4281 Объявляет — int32 NumDispatchedEvents = 0;
4283 Тело цикла — do
4285   Объявляет — const FEventDescStream& Stream = EventDescHeap.HeapTop();
4286   Объявляет — const FEventDesc* StartDesc = Stream.EventDescs;
4287   Объявляет — const FEventDesc* EndDesc = StartDesc;
4292   Если (Stream.ThreadId == FEventDescStream::GapThreadId)
4294     Записывает в NextSerial значение EndDesc->Serial + EndDesc->GapLength
4295     Обновляет NextSerial операцией &= с ESerial::Mask
4296     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4297       Если (NextSerial != EndDesc->Serial + EndDesc->GapLength)
4299         Операция — State.SerialWrappedCount++
4301       Операция — State.NumSkippedSerialGaps++
4302       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Skip serial gap (%u +%u) --> NextSerial=%u", EndDesc->Serial, EndDesc->GapLength, NextSerial)
4304     Вызывает UpdateHeap(Stream, EndDesc + 1)
4305     Обновляет NumDispatchedEvents операцией += с ((EndDesc + 1)->Serial == ESerial::Terminal) ? 2 : 1
4306     Переходит к следующей итерации — continue;
4310   Если (EndDesc->Serial == NextSerial)
4312     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4313       Объявляет — const uint32 CurrentSerial = NextSerial;
4316     Тело цикла — do
4318       Записывает в NextSerial значение (NextSerial + 1) & ESerial::Mask
4320       Тело цикла — do
4322         Операция — ++EndDesc
4320       Условие продолжения — (EndDesc->Serial == ESerial::Ignored)
4316     Условие продолжения — (EndDesc->Serial == NextSerial)
4328     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4329       Если (NextSerial < CurrentSerial)
4331         Операция — ++State.SerialWrappedCount
4335   Иначе
4337     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4338       Если (uint32(EndDesc->Serial) < NextSerial && NextSerial != ~0u && NextSerial - uint32(EndDesc->Serial) < ESerial::Range/2)
4342         Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Lowest serial %d (Tid=%u Uid=%u) is too low (NextSerial=%u; %d event descs) !!!", EndDesc->Serial, Stream.ThreadId, uint32(EndDesc->Uid), NextSerial, EventDescs.Num())
4344       Иначе
4346         Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Lowest serial %d (Tid=%u Uid=%u) is not low enough (NextSerial=%u; %d event descs)", EndDesc->Serial, Stream.ThreadId, uint32(EndDesc->Uid), NextSerial, EventDescs.Num())
4349       Если (UE::Trace::Analysis::GDebugLevel >= 2)
4351         Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Available streams (SerialWrappedCount=%u):", State.SerialWrappedCount)
4352         Перебор — for (const FEventDescStream& EventDescStream : EventDescHeap)
4354           Объявляет — uint32 BufferSize = 0;
4355           Объявляет — uint32 DataSize = 0;
4356           Объявляет — uint32 RemainingSize = 0;
4357           Цикл — for (uint32 i = 0, n = Transport.GetThreadCount(); i < n; ++i)
4359             Объявляет — FStreamBuffer* ThreadReader = (FStreamBuffer*)Transport.GetThreadStream(i);
4360             Объявляет — uint32 ThreadId = Transport.GetThreadId(i);
4361             Если (ThreadId == EventDescStream.ThreadId)
4363               Записывает в BufferSize значение ThreadReader->GetBufferSize()
4364               Объявляет — const FEventDesc& EventDesc = EventDescStream.EventDescs[0];
4365               Объявляет — uint32 HeaderSize = 1 + EventDesc.bTwoByteUid + (ESerial::Bits / 8);
4366               Записывает в DataSize значение ThreadReader->GetBacktrackSize(EventDesc.Data - HeaderSize)
4367               Записывает в RemainingSize значение ThreadReader->GetRemaining()
4368               Выходит из ближайшего цикла или switch — break;
4371           Вызывает UE_TRACE_ANALYSIS_DEBUG_BeginStringBuilder()
4372           Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("  Tid=%u : Serial=%u BufferSize=%u DataSize=%u", EventDescStream.ThreadId, EventDescStream.EventDescs->Serial, BufferSize, DataSize)
4373           Если (RemainingSize != 0)
4375             Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf(" (%u + %u)", DataSize - RemainingSize, RemainingSize)
4377           Если (EventDescStream.EventDescs->Serial == NextSerial)
4379             Вызывает UE_TRACE_ANALYSIS_DEBUG_Append(" (next)")
4381           Вызывает UE_TRACE_ANALYSIS_DEBUG_EndStringBuilder()
4386     Ветка препроцессора — #if 0
4387       Объявляет — int32 MinSerial = EndDesc->Serial;
4388       Вызывает EventDescHeap.Heapify(FSerialDistancePredicate{NextSerial})
4389       Объявляет — const FEventDescStream& MinStream = EventDescHeap.HeapTop();
4390       Объявляет — const FEventDesc* MinDesc = MinStream.EventDescs;
4391       Если (MinDesc->Serial < MinSerial)
4393         Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Try one more time with lowest serial %d (Tid=%u Uid=%u)", MinDesc->Serial, MinStream.ThreadId, uint32(MinDesc->Uid))
4394         Переходит к следующей итерации — continue;
4399     Выходит из ближайшего цикла или switch — break;
4403   Вызывает Context.Bridge.SetActiveThread(Stream.ThreadId)
4404   Объявляет — int32 DescNum = int32(UPTRINT(EndDesc - StartDesc));
4405   Вызывает check(DescNum > 0)
4406   Обновляет NumDispatchedEvents операцией += с DescNum
4407   Если (DispatchEvents(Context, StartDesc, DescNum) < 0)
4409     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Failed to dispatch events")
4410     Возвращает -1
4413   Вызывает UpdateHeap(Stream, EndDesc)
4414   Обновляет NumDispatchedEvents операцией += с (EndDesc->Serial == ESerial::Terminal) ? 1 : 0
4283 Условие продолжения — (!EventDescHeap.IsEmpty())
4418 Возвращает NumDispatchedEvents
```

<a id="sym-971778"></a>

## UE::Trace::FProtocol5Stage::DispatchEvents::__anon2e3a48201302

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4265 · function

```
UE::Trace::FProtocol5Stage::DispatchEvents::__anon2e3a48201302(const FEventDescStream& Stream, const FEventDesc* EventDesc)
```

Лямбда AST · строки 4265–4279

```
4264 Захват лямбды — [&]
4266 Если (EventDesc->Serial != ESerial::Terminal)
4269   Объявляет — FEventDescStream Next = Stream;
4270   Записывает в Next.EventDescs значение EventDesc
4272   Вызывает EventDescHeap.HeapPopDiscard(FSerialDistancePredicate{ NextSerial }, EAllowShrinking::No)
4273   Вызывает EventDescHeap.HeapPush(Next, FSerialDistancePredicate{ NextSerial })
4275 Иначе
4277   Вызывает EventDescHeap.HeapPopDiscard(FSerialDistancePredicate{ NextSerial }, EAllowShrinking::No)
```

<a id="sym-971779"></a>

## UE::Trace::FProtocol5Stage::PrintParsedEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4423 · function

```
void UE::Trace::FProtocol5Stage::PrintParsedEvent(int EventIndex,const FEventDesc & EventDesc,int32 Size)
```

AST · строки 4423–4449

```
4425 Вызывает UE_TRACE_ANALYSIS_DEBUG_BeginStringBuilder()
4426 Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("Event=%-6d Uid=%-4u ", EventIndex, uint32(EventDesc.Uid))
4427 Если (EventDesc.Serial >= ESerial::Range)
4429   Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("Serial=0x%07X ", EventDesc.Serial)
4431 Иначе
4433   Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("Serial=%-9d ", EventDesc.Serial)
4435 Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("Size=%d", Size)
4436 Если (EventDesc.bHasAux)
4438   Вызывает UE_TRACE_ANALYSIS_DEBUG_Append(" aux")
4440 Если (EventDesc.Uid == EKnownUids::AuxData)
4442   Вызывает UE_TRACE_ANALYSIS_DEBUG_Append(" data")
4444 Иначе
4444   Если (EventDesc.Uid == EKnownUids::AuxDataTerminal)
4446     Вызывает UE_TRACE_ANALYSIS_DEBUG_Append(" end")
4448 Вызывает UE_TRACE_ANALYSIS_DEBUG_EndStringBuilder()
```

<a id="sym-971780"></a>

## UE::Trace::FProtocol5Stage::ParseEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4453 · function

```
int32 UE::Trace::FProtocol5Stage::ParseEvents(FStreamReader & Reader,EventDescArray & OutEventDescs,const FMachineContext & Context)
```

AST · строки 4453–4502

```
4455 Цикл с условием — while (!Reader.IsEmpty())
4457   Объявляет — FEventDesc EventDesc;
4459   Объявляет — int32 Size = ParseEvent(Reader, EventDesc, Context);
4460   Если (Size <= 0)
4462     Возвращает Size
4465   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4466     Если (UE::Trace::Analysis::GDebugLevel >= 3)
4468       Вызывает PrintParsedEvent(OutEventDescs.Num(), EventDesc, Size)
4472   Вызывает OutEventDescs.Add(EventDesc)
4474   Если (EventDesc.bHasAux)
4476     Объявляет — uint32 RewindDescsNum = OutEventDescs.Num() - 1;
4477     Объявляет — auto RewindMark = Reader.SaveMark();
4479     Вызывает Reader.Advance(Size)
4481     Объявляет — int Ok = ParseEventsWithAux(Reader, OutEventDescs, Context);
4482     Если (Ok < 0)
4484       Возвращает Ok
4487     Если (Ok == 0)
4489       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(2, "Warning: Incomplete aux stack (Uid=%u)! Rewind %d parsed events.", EventDesc.Uid, OutEventDescs.Num() - RewindDescsNum)
4490       Вызывает OutEventDescs.SetNum(RewindDescsNum, EAllowShrinking::No)
4491       Вызывает Reader.RestoreMark(RewindMark)
4492       Выходит из ближайшего цикла или switch — break;
4495     Переходит к следующей итерации — continue;
4498   Вызывает Reader.Advance(Size)
4501 Возвращает 0
```

<a id="sym-971781"></a>

## UE::Trace::FProtocol5Stage::ParseEventsWithAux

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4505 · function

```
int32 UE::Trace::FProtocol5Stage::ParseEventsWithAux(FStreamReader & Reader,EventDescArray & OutEventDescs,const FMachineContext & Context)
```

AST · строки 4505–4617

```
4514 Объявляет — TArray<uint16, TInlineAllocator<8>> AuxKeyStack = { 0 };
4515 Объявляет — uint32 AuxKey = 2;
4517 Объявляет — uint32 FirstDescIndex = OutEventDescs.Num();
4518 Объявляет — bool bUnsorted = false;
4520 Цикл с условием — while (!Reader.IsEmpty())
4522   Объявляет — FEventDesc EventDesc;
4523   Записывает в EventDesc.Serial значение ESerial::Ignored
4525   Объявляет — int32 Size = ParseEvent(Reader, EventDesc, Context);
4526   Если (Size <= 0)
4528     Возвращает Size
4531   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4532     Если (UE::Trace::Analysis::GDebugLevel >= 3)
4534       Вызывает PrintParsedEvent(OutEventDescs.Num(), EventDesc, Size)
4538   Вызывает Reader.Advance(Size)
4540   Если (EventDesc.Uid == EKnownUids::AuxDataTerminal)
4543     Если (AuxKeyStack.Pop() == 0)
4545       Выходит из ближайшего цикла или switch — break;
4547     Переходит к следующей итерации — continue;
4549   Иначе
4549     Если (EventDesc.Uid == EKnownUids::AuxData)
4552       Записывает в EventDesc.AuxKey значение AuxKeyStack.Last() + 1
4554     Иначе
4556       Записывает в EventDesc.AuxKey значение uint16(AuxKey)
4559       Если (EventDesc.bHasAux)
4561         Вызывает AuxKeyStack.Add(uint16(AuxKey))
4565       Записывает в bUnsorted значение true
4568   Вызывает OutEventDescs.Add(EventDesc)
4570   Операция — ++AuxKey
4572   Объявляет — constexpr uint32 MaxAuxKey = 0x7fff;
4573   Если (AuxKeyStack.Num() == 1 && AuxKey > MaxAuxKey)
4577     Вызывает check(FirstDescIndex > 0)
4578     Объявляет — uint32 NumParsedEvents = uint32(OutEventDescs.Num()) - FirstDescIndex;
4579     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Ignoring lost aux terminal for event with uid %u (desc %d), after parsing %u events", OutEventDescs[FirstDescIndex - 1].Uid, FirstDescIndex - 1, NumParsedEvents)
4583     Вызывает Context.EmitMessagef( EAnalysisMessageSeverity::Error, TEXT("Ignoring lost aux terminal for event with uid %u, after parsing %u events."), OutEventDescs[FirstDescIndex - 1].Uid, NumParsedEvents)
4588     Вызывает AuxKeyStack.Pop()
4589     Выходит из ближайшего цикла или switch — break;
4593 Если (AuxKeyStack.Num() > 0)
4596   Возвращает 0
4599 Вызывает checkf((AuxKey & 0xffff0000) == 0, TEXT("AuxKey overflow (0x%X)"), AuxKey)
4602 Если (bUnsorted)
4604   Объявляет — uint32 NumDescs = OutEventDescs.Num() - FirstDescIndex;
4605   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(3, "Sorting %u event descs", NumDescs)
4606   Объявляет — TArrayView<FEventDesc> DescsView(OutEventDescs.GetData() + FirstDescIndex, NumDescs);
4607   Вызывает Algo::StableSort( DescsView, [] (const FEventDesc& Lhs, const FEventDesc& Rhs) { return Lhs.AuxKey < Rhs.AuxKey; } )
4616 Возвращает 1
```

<a id="sym-971782"></a>

## UE::Trace::FProtocol5Stage::ParseEventsWithAux::__anon2e3a48201402

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4610 · function

```
UE::Trace::FProtocol5Stage::ParseEventsWithAux::__anon2e3a48201402(const FEventDesc& Lhs, const FEventDesc& Rhs)
```

Лямбда AST · строки 4610–4612

```
4609 Захват лямбды — []
4611 Возвращает Lhs.AuxKey < Rhs.AuxKey
```

<a id="sym-971783"></a>

## UE::Trace::FProtocol5Stage::ParseEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4620 · function

```
int32 UE::Trace::FProtocol5Stage::ParseEvent(FStreamReader & Reader,FEventDesc & EventDesc,const FMachineContext & Context)
```

AST · строки 4620–4700

```
4622 Объявляет — using namespace Protocol5;
4626 Объявляет — const uint8* Cursor = Reader.GetPointerUnchecked<uint8>();
4629 Объявляет — uint32 Uid = *Cursor;
4630 Если (Uid & EKnownUids::Flag_TwoByteUid)
4632   Записывает в EventDesc.bTwoByteUid значение 1
4633   Записывает в Uid значение *(uint16*)Cursor
4634   Операция — ++Cursor
4636 Обновляет Uid операцией >>= с EKnownUids::_UidShift
4637 Операция — ++Cursor
4640 Объявляет — uint32 Serial = uint32(ESerial::Ignored);
4641 Объявляет — uint32 EventSize = 0;
4642 Если (Uid < EKnownUids::User)
4646   Если (Uid == Protocol5::EKnownEventUids::AuxData)
4648     Операция — --Cursor
4649     Объявляет — const auto* AuxHeader = (FAuxHeader*)Cursor;
4651     Объявляет — uint32 Remaining = Reader.GetRemaining();
4652     Объявляет — uint32 Size = AuxHeader->Pack >> FAuxHeader::SizeShift;
4653     Если (Remaining < Size + sizeof(FAuxHeader))
4655       Возвращает 0
4658     Записывает в EventSize значение Size
4659     Обновляет Cursor операцией += с sizeof(FAuxHeader)
4661   Иначе
4663     Вызывает SetSizeIfKnownEvent(Uid, EventSize)
4666   Записывает в EventDesc.bHasAux значение 0
4668 Иначе
4672   Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Get(Uid);
4673   Если (TypeInfo == nullptr)
4675     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Warning: UID %u (0x%X) was not declared yet!", Uid, Uid)
4676     Возвращает 0
4679   Записывает в EventSize значение TypeInfo->EventSize
4680   Записывает в EventDesc.bHasAux значение TypeInfo->MaybeHasAux()
4682   Если (TypeInfo->IsSync())
4684     Вызывает memcpy(&Serial, Cursor, sizeof(int32))
4685     Обновляет Serial операцией &= с ESerial::Mask
4686     Обновляет Cursor операцией += с 3
4690 Записывает в EventDesc.Serial значение Serial
4691 Записывает в EventDesc.Uid значение (uint16)Uid
4692 Записывает в EventDesc.Data значение Cursor
4694 Объявляет — uint32 HeaderSize = uint32(UPTRINT(Cursor - Reader.GetPointer<uint8>()));
4695 Объявляет — uint32 TotalEventSize = HeaderSize + EventSize;
4696 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4697   Записывает в EventDesc.EventSize значение TotalEventSize
4699 Возвращает TotalEventSize
```

<a id="sym-971784"></a>

## UE::Trace::FProtocol5Stage::ForEachSerialGap

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4704 · function

```
void UE::Trace::FProtocol5Stage::ForEachSerialGap(const TArray<FEventDescStream> & EventDescHeap,Callback && InCallback)
```

AST · строки 4704–4759

```
4706 Объявляет — TArray<FEventDescStream> HeapCopy(EventDescHeap);
4707 Объявляет — int Serial = HeapCopy.HeapTop().EventDescs[0].Serial;
4711 Если (NextSerial != Serial)
4713   Если (!InCallback(NextSerial, Serial))
4715     Завершает вызов без значения
4721 Тело цикла — do
4723   Объявляет — const FEventDescStream& Stream = HeapCopy.HeapTop();
4724   Объявляет — const FEventDesc* EventDesc = Stream.EventDescs;
4728   Если (Serial != EventDesc->Serial)
4730     Если (!InCallback(Serial, EventDesc->Serial))
4732       Завершает вызов без значения
4737   Записывает в Serial значение EventDesc->Serial
4738   Тело цикла — do
4740     Тело цикла — do
4742       Операция — ++EventDesc
4740     Условие продолжения — (EventDesc->Serial == ESerial::Ignored)
4746     Записывает в Serial значение (Serial + 1) & ESerial::Mask
4738   Условие продолжения — (EventDesc->Serial == Serial)
4751   Если (EventDesc->Serial != ESerial::Terminal)
4753     Объявляет — auto& Out = HeapCopy.Add_GetRef({Stream.ThreadId, Stream.TransportIndex});
4754     Записывает в Out.EventDescs значение EventDesc
4756   Вызывает HeapCopy.HeapPopDiscard(FSerialDistancePredicate{NextSerial}, EAllowShrinking::No)
4721 Условие продолжения — (!HeapCopy.IsEmpty())
```

<a id="sym-971785"></a>

## UE::Trace::FProtocol5Stage::DetectSerialGaps

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4762 · function

```
void UE::Trace::FProtocol5Stage::DetectSerialGaps(TArray<FEventDescStream> & EventDescHeap)
```

AST · строки 4762–4870

```
4778 Если (SyncCount == Transport.GetSyncCount())
4780   Завершает вызов без значения
4783 Записывает в SyncCount значение Transport.GetSyncCount()
4784 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("SyncCount: %d (%d previous serial gaps)", SyncCount, SerialGaps.Num())
4788 Если (SyncCount == 2)
4791   Объявляет — auto GatherGap = [this] (int32 Lhs, int32 Rhs) { FEventDesc& Gap = SerialGaps.Emplace_GetRef(); Gap.Serial = Lhs; Gap.GapLength = (Rhs - Lhs) & ESerial::Mask; return true; };
4798   Вызывает ForEachSerialGap(EventDescHeap, GatherGap)
4800 Иначе
4800   Если (SyncCount == 3)
4804     Объявляет — uint32 GapCount = 0;
4805     Объявляет — auto RecordGap = [this, &GapCount] (int32 Lhs, int32 Rhs) { if (SerialGaps.IsEmpty() || GapCount >= (uint32)SerialGaps.Num()) { return false; } const FEventDesc& SerialGap = SerialGaps[GapCount]; if (SerialGap.Serial == Lhs) { /* This is the expected case */ ++GapCount; return true; } if (SerialGap.Serial > Lhs) { /* We've started receiving new gaps that are exist because not all
				* data has been received yet. They're false positives. No need to process * any further */ return false; } // If we're here something's probably gone wrong UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Serial gaps detection failed (SerialGap.Serial=%d, Lhs=%d)!", SerialGap.Serial, Lhs); return false; };
4834     Вызывает ForEachSerialGap(EventDescHeap, RecordGap)
4836     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Serial gaps: %d", GapCount)
4838     Если (GapCount == 0)
4840       Вызывает SerialGaps.Empty()
4841       Завершает вызов без значения
4844     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4845       Если (UE::Trace::Analysis::GDebugLevel >= 2)
4847         Цикл — for (uint32 GapIndex = 0; GapIndex < GapCount; ++GapIndex)
4849           Объявляет — const FEventDesc& SerialGap = SerialGaps[GapIndex];
4850           Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("  gap %u +%u", SerialGap.Serial, SerialGap.GapLength)
4858     Если (GapCount == uint32(SerialGaps.Num()))
4860       Вызывает SerialGaps.Emplace()
4862     Объявляет — FEventDesc& Terminator = SerialGaps[GapCount];
4863     Записывает в Terminator.Serial значение ESerial::Terminal
4865     Объявляет — FEventDescStream Out = EventDescHeap[0];
4866     Записывает в Out.ThreadId значение FEventDescStream::GapThreadId
4867     Записывает в Out.EventDescs значение SerialGaps.GetData()
4868     Вызывает EventDescHeap.HeapPush(Out, FSerialDistancePredicate{NextSerial})
```

<a id="sym-971786"></a>

## UE::Trace::FProtocol5Stage::DetectSerialGaps::__anon2e3a48201502

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4792 · function

```
UE::Trace::FProtocol5Stage::DetectSerialGaps::__anon2e3a48201502(int32 Lhs, int32 Rhs)
```

Лямбда AST · строки 4792–4797

```
4791 Захват лямбды — [this]
4793 Объявляет — FEventDesc& Gap = SerialGaps.Emplace_GetRef();
4794 Записывает в Gap.Serial значение Lhs
4795 Записывает в Gap.GapLength значение (Rhs - Lhs) & ESerial::Mask
4796 Возвращает true
```

<a id="sym-971787"></a>

## UE::Trace::FProtocol5Stage::DetectSerialGaps::__anon2e3a48201602

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4806 · function

```
UE::Trace::FProtocol5Stage::DetectSerialGaps::__anon2e3a48201602(int32 Lhs, int32 Rhs)
```

Лямбда AST · строки 4806–4832

```
4805 Захват лямбды — [this, &GapCount]
4807 Если (SerialGaps.IsEmpty() || GapCount >= (uint32)SerialGaps.Num())
4809   Возвращает false
4812 Объявляет — const FEventDesc& SerialGap = SerialGaps[GapCount];
4814 Если (SerialGap.Serial == Lhs)
4817   Операция — ++GapCount
4818   Возвращает true
4821 Если (SerialGap.Serial > Lhs)
4826   Возвращает false
4830 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Serial gaps detection failed (SerialGap.Serial=%d, Lhs=%d)!", SerialGap.Serial, Lhs)
4831 Возвращает false
```

<a id="sym-971788"></a>

## UE::Trace::FProtocol5Stage::SetSizeIfKnownEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4873 · function

```
void UE::Trace::FProtocol5Stage::SetSizeIfKnownEvent(uint32 Uid,uint32 & InOutEventSize)
```

AST · строки 4873–4882

```
4875 Выбор ветви — switch (Uid)
4877   Ветка EKnownUids::EnterScope_T
4878   Ветка EKnownUids::LeaveScope_T
4879     Записывает в InOutEventSize значение 7
4880     Выходит из ближайшего цикла или switch — break;
4881 Операция — ;
```

<a id="sym-971789"></a>

## UE::Trace::FProtocol5Stage::DispatchKnownEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4885 · function

```
bool UE::Trace::FProtocol5Stage::DispatchKnownEvent(const FMachineContext & Context,uint32 Uid,const FEventDesc * Cursor)
```

AST · строки 4885–4931

```
4888 Выбор ветви — switch (Uid)
4890   Ветка EKnownUids::EnterScope
4891   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4892     Вызывает Context.Bridge.DebugLogEnterScopeEvent(Uid, Cursor->EventSize + Cursor->AuxSize)
4894   Вызывает Context.Bridge.EnterScope()
4895   Возвращает true
4897   Ветка EKnownUids::LeaveScope
4898   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4899     Вызывает Context.Bridge.DebugLogLeaveScopeEvent(Uid, Cursor->EventSize + Cursor->AuxSize)
4901   Вызывает Context.Bridge.LeaveScope()
4902   Возвращает true
4904   Ветка EKnownUids::EnterScope_T
4906     Объявляет — uint64 RelativeTimestamp = *(uint64*)(Cursor->Data - 1) >> 8;
4907     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4908       Вызывает Context.Bridge.DebugLogEnterScopeEvent(Uid, RelativeTimestamp, Cursor->EventSize + Cursor->AuxSize)
4910     Вызывает Context.Bridge.EnterScope(RelativeTimestamp)
4911     Возвращает true
4914   Ветка EKnownUids::LeaveScope_T
4916     Объявляет — uint64 RelativeTimestamp = *(uint64*)(Cursor->Data - 1) >> 8;
4917     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4918       Вызывает Context.Bridge.DebugLogLeaveScopeEvent(Uid, RelativeTimestamp, Cursor->EventSize + Cursor->AuxSize)
4920     Вызывает Context.Bridge.LeaveScope(RelativeTimestamp)
4921     Возвращает true
4924   Ветка EKnownUids::AuxData
4925   Ветка EKnownUids::AuxDataTerminal
4926     Возвращает true
4928   Ветка default
4929     Возвращает false
```

<a id="sym-971790"></a>

## UE::Trace::FProtocol5Stage::DispatchEvents

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 4934 · function

```
int32 UE::Trace::FProtocol5Stage::DispatchEvents(const FMachineContext & Context,const FEventDesc * EventDesc,uint32 Count)
```

AST · строки 4934–5038

```
4936 Объявляет — using namespace Protocol5;
4938 Объявляет — FAuxDataCollector AuxCollector;
4940 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(3, "Dispatch run of %u consecutive events (Tid=%u)", Count, Context.Bridge.GetActiveThreadId())
4942 Цикл — for (const FEventDesc* Cursor = EventDesc, *End = EventDesc + Count; Cursor < End; ++Cursor)
4944   Объявляет — uint32 Uid = uint32(Cursor->Uid);
4946   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(4, "Dispatch event (Uid=%u)...", Uid)
4948   Если (DispatchKnownEvent(Context, Uid, Cursor))
4950     Переходит к следующей итерации — continue;
4953   Если (!TypeRegistry.IsUidValid(Uid))
4955     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Warning: Unexpected event with UID %u (0x%X)", Uid, Uid)
4956     Вызывает Context.EmitMessagef(EAnalysisMessageSeverity::Warning, TEXT("An unknown event UID (%u) was encountered."), Uid)
4958     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4959       Если (UE::Trace::Analysis::GDebugLevel >= 3)
4961         Вызывает UE_TRACE_ANALYSIS_DEBUG_BeginStringBuilder()
4962         Объявляет — const uint8* StartCursor = Cursor->Data;
4963         Цикл — for (uint32 i = 0; i < 32 && i < Cursor->EventSize; ++i)
4965           Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("%02X ", StartCursor[i])
4967         Вызывает UE_TRACE_ANALYSIS_DEBUG_EndStringBuilder()
4968         Вызывает UE_TRACE_ANALYSIS_DEBUG_ResetStringBuilder()
4969         Вызывает UE_TRACE_ANALYSIS_DEBUG_Append("[[[")
4970         Цикл — for (uint32 i = 0; i < 128 && i < Cursor->EventSize; ++i)
4972           Вызывает UE_TRACE_ANALYSIS_DEBUG_AppendChar((char)StartCursor[i])
4974         Вызывает UE_TRACE_ANALYSIS_DEBUG_Append("]]]")
4975         Вызывает UE_TRACE_ANALYSIS_DEBUG_EndStringBuilder()
4979     Возвращает -1
4983   Объявляет — const FTypeRegistry::FTypeInfo* TypeInfo = TypeRegistry.Get(Uid);
4984   Объявляет — FEventDataInfo EventDataInfo = { Cursor->Data, *TypeInfo, &AuxCollector, TypeInfo->EventSize, };
4991   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
4992     Объявляет — uint32 FixedSize = Cursor->EventSize;
4993     Объявляет — uint32 AuxSize = Cursor->AuxSize;
4994     Объявляет — const FEventDesc* EventCursor = Cursor;
4998   Если (Cursor->bHasAux)
5000     Цикл с условием — while (true)
5002       Операция — ++Cursor
5004       Если (Cursor->Uid != EKnownUids::AuxData)
5006         Операция — --Cursor
5007         Выходит из ближайшего цикла или switch — break;
5010       Объявляет — const auto* AuxHeader = ((FAuxHeader*)(Cursor->Data)) - 1;
5012       Объявляет — FAuxData AuxData = {};
5013       Записывает в AuxData.Data значение AuxHeader->Data
5014       Записывает в AuxData.DataSize значение (AuxHeader->Pack >> FAuxHeader::SizeShift)
5015       Записывает в AuxData.FieldIndex значение AuxHeader->FieldIndex_Size & FAuxHeader::FieldMask
5017       Вызывает AuxCollector.Add(AuxData)
5019       Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5020         Обновляет AuxSize операцией += с Cursor->EventSize + Cursor->AuxSize
5023     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5024       Обновляет AuxSize операцией += с 1
5028   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5029     Вызывает Context.Bridge.DebugLogEvent(TypeInfo, FixedSize, AuxSize, EventCursor->Serial)
5032   Вызывает Context.Bridge.OnEvent(EventDataInfo)
5034   Вызывает AuxCollector.Reset()
5037 Возвращает 0
```

<a id="sym-971791"></a>

## UE::Trace::FProtocol6Stage::FProtocol6Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5049 · prototype

```
UE::Trace::FProtocol6Stage::FProtocol6Stage(FTransport * InTransport)
```

[Разбор связанной реализации](symbols-0972.md#sym-971793)

<a id="sym-971792"></a>

## UE::Trace::FProtocol6Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5051 · prototype

```
void UE::Trace::FProtocol6Stage::ExitStage(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971794)

<a id="sym-971793"></a>

## UE::Trace::FProtocol6Stage::FProtocol6Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5055 · function

```
UE::Trace::FProtocol6Stage::FProtocol6Stage(FTransport * InTransport)
```

AST · строки 5055–5059

```
5056 Инициализирует — : FProtocol5Stage(InTransport)
5058 Записывает в EventVersion значение 6
```

<a id="sym-971794"></a>

## UE::Trace::FProtocol6Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5062 · function

```
void UE::Trace::FProtocol6Stage::ExitStage(const FMachineContext & Context)
```

AST · строки 5062–5074

```
5065 Если (!Transport.IsEmpty())
5067   Вызывает Context.EmitMessage(EAnalysisMessageSeverity::Warning, TEXT("Transport buffers are not empty at end of analysis (protocol 6)!"))
5070 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5071   Записывает в Context.Bridge.GetSerial().Value значение NextSerial
5072   Вызывает Transport.DebugEnd()
```

<a id="sym-971795"></a>

## UE::Trace::FProtocol7Stage::FProtocol7Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5085 · prototype

```
UE::Trace::FProtocol7Stage::FProtocol7Stage(FTransport * InTransport)
```

[Разбор связанной реализации](symbols-0972.md#sym-971799)

<a id="sym-971796"></a>

## UE::Trace::FProtocol7Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5087 · prototype

```
void UE::Trace::FProtocol7Stage::ExitStage(const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971800)

<a id="sym-971797"></a>

## UE::Trace::FProtocol7Stage::SetSizeIfKnownEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5088 · prototype

```
void UE::Trace::FProtocol7Stage::SetSizeIfKnownEvent(uint32 Uid,uint32 & InOutEventSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971801)

<a id="sym-971798"></a>

## UE::Trace::FProtocol7Stage::DispatchKnownEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5089 · prototype

```
bool UE::Trace::FProtocol7Stage::DispatchKnownEvent(const FMachineContext & Context,uint32 Uid,const FEventDesc * Cursor)
```

[Разбор связанной реализации](symbols-0972.md#sym-971802)

<a id="sym-971799"></a>

## UE::Trace::FProtocol7Stage::FProtocol7Stage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5096 · function

```
UE::Trace::FProtocol7Stage::FProtocol7Stage(FTransport * InTransport)
```

AST · строки 5096–5100

```
5097 Инициализирует — : FProtocol6Stage(InTransport)
5099 Записывает в EventVersion значение 7
```

<a id="sym-971800"></a>

## UE::Trace::FProtocol7Stage::ExitStage

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5103 · function

```
void UE::Trace::FProtocol7Stage::ExitStage(const FMachineContext & Context)
```

AST · строки 5103–5122

```
5106 Если (!Transport.IsEmpty())
5108   Объявляет — uint64 TotalRemainingDataSize = 0;
5109   Цикл — for (int32 ThreadIndex = 0, ThreadCount = Transport.GetThreadCount(); ThreadIndex < ThreadCount; ++ThreadIndex)
5111     Обновляет TotalRemainingDataSize операцией += с Transport.GetThreadStream(ThreadIndex)->GetRemaining()
5113   Вызывает Context.EmitMessagef( EAnalysisMessageSeverity::Warning, TEXT("Transport buffers are not empty at end of analysis (%llu bytes; protocol 7)!"), TotalRemainingDataSize)
5118 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5119   Записывает в Context.Bridge.GetSerial().Value значение NextSerial
5120   Вызывает Transport.DebugEnd()
```

<a id="sym-971801"></a>

## UE::Trace::FProtocol7Stage::SetSizeIfKnownEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5125 · function

```
void UE::Trace::FProtocol7Stage::SetSizeIfKnownEvent(uint32 Uid,uint32 & InOutEventSize)
```

AST · строки 5125–5139

```
5127 Выбор ветви — switch (Uid)
5129   Ветка EKnownUids::EnterScope_TA
5130   Ветка EKnownUids::LeaveScope_TA
5131     Записывает в InOutEventSize значение 8
5132     Выходит из ближайшего цикла или switch — break;
5134   Ветка EKnownUids::EnterScope_TB
5135   Ветка EKnownUids::LeaveScope_TB
5136     Записывает в InOutEventSize значение 7
5137     Выходит из ближайшего цикла или switch — break;
5138 Операция — ;
```

<a id="sym-971802"></a>

## UE::Trace::FProtocol7Stage::DispatchKnownEvent

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5142 · function

```
bool UE::Trace::FProtocol7Stage::DispatchKnownEvent(const FMachineContext & Context,uint32 Uid,const FEventDesc * Cursor)
```

AST · строки 5142–5208

```
5145 Выбор ветви — switch (Uid)
5147   Ветка EKnownUids::EnterScope
5148   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5149     Вызывает Context.Bridge.DebugLogEnterScopeEvent(Uid, Cursor->EventSize + Cursor->AuxSize)
5151   Вызывает Context.Bridge.EnterScope()
5152   Возвращает true
5154   Ветка EKnownUids::LeaveScope
5155   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5156     Вызывает Context.Bridge.DebugLogLeaveScopeEvent(Uid, Cursor->EventSize + Cursor->AuxSize)
5158   Вызывает Context.Bridge.LeaveScope()
5159   Возвращает true
5161   Ветка EKnownUids::EnterScope_TA
5163     Объявляет — uint64 AbsoluteTimestamp = *(uint64*)Cursor->Data;
5164     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5165       Вызывает Context.Bridge.DebugLogEnterScopeAEvent(Uid, AbsoluteTimestamp, Cursor->EventSize + Cursor->AuxSize)
5167     Вызывает Context.Bridge.EnterScopeA(AbsoluteTimestamp)
5168     Возвращает true
5171   Ветка EKnownUids::LeaveScope_TA
5173     Объявляет — uint64 AbsoluteTimestamp = *(uint64*)Cursor->Data;
5174     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5175       Вызывает Context.Bridge.DebugLogLeaveScopeAEvent(Uid, AbsoluteTimestamp, Cursor->EventSize + Cursor->AuxSize)
5177     Вызывает Context.Bridge.LeaveScopeA(AbsoluteTimestamp)
5178     Возвращает true
5181   Ветка EKnownUids::EnterScope_TB
5183     Объявляет — uint64 BaseRelativeTimestamp = *(uint64*)(Cursor->Data - 1) >> 8;
5184     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5185       Вызывает Context.Bridge.DebugLogEnterScopeBEvent(Uid, BaseRelativeTimestamp, Cursor->EventSize + Cursor->AuxSize)
5187     Вызывает Context.Bridge.EnterScopeB(BaseRelativeTimestamp)
5188     Возвращает true
5191   Ветка EKnownUids::LeaveScope_TB
5193     Объявляет — uint64 BaseRelativeTimestamp = *(uint64*)(Cursor->Data - 1) >> 8;
5194     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5195       Вызывает Context.Bridge.DebugLogLeaveScopeBEvent(Uid, BaseRelativeTimestamp, Cursor->EventSize + Cursor->AuxSize)
5197     Вызывает Context.Bridge.LeaveScopeB(BaseRelativeTimestamp)
5198     Возвращает true
5201   Ветка EKnownUids::AuxData
5202   Ветка EKnownUids::AuxDataTerminal
5203     Возвращает true
5205   Ветка default
5206     Возвращает false
```

<a id="sym-971803"></a>

## UE::Trace::FEstablishTransportStage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5217 · prototype

```
EStatus UE::Trace::FEstablishTransportStage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971804)

<a id="sym-971804"></a>

## UE::Trace::FEstablishTransportStage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5221 · function

```
FEstablishTransportStage::EStatus UE::Trace::FEstablishTransportStage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

AST с фрагментами · строки 5221–5318

```
5225 Объявляет — using namespace UE::Trace;
5227 Объявляет — const struct { uint8 TransportVersion; uint8 ProtocolVersion; }* Header = decltype(Header)(Reader.GetPointer(sizeof(*Header)));
5231 Если (Header == nullptr)
5233   Возвращает EStatus::NotEnoughData
5236 Объявляет — uint32 TransportVersion = Header->TransportVersion;
5237 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("TransportVersion: %u", TransportVersion)
5239 Объявляет — uint32 ProtocolVersion = Header->ProtocolVersion;
5240 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("ProtocolVersion: %u", ProtocolVersion)
5242 Объявляет — FTransport* Transport = nullptr;
5243 Выбор ветви — switch (TransportVersion)
5245   Ветка ETransport::Raw
5245     Записывает в Transport значение new FTransport()
5245     Выходит из ближайшего цикла или switch — break;
5246   Ветка ETransport::Packet
5246     Записывает в Transport значение new FPacketTransport()
5246     Выходит из ближайшего цикла или switch — break;
5247   Ветка ETransport::TidPacket
5247     Записывает в Transport значение new FTidPacketTransport()
5247     Выходит из ближайшего цикла или switch — break;
5248   Ветка ETransport::TidPacketSync
5248     Записывает в Transport значение new FTidPacketTransportSync()
5248     Выходит из ближайшего цикла или switch — break;
5249   Ветка default
5251     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Invalid transport version %u", TransportVersion)
5252     Вызывает Context.EmitMessagef( EAnalysisMessageSeverity::Error, TEXT("Unknown transport version: %u. You may need to recompile this application"), TransportVersion )
5257     Возвращает EStatus::Error
5261 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5262   Вызывает Transport->DebugBegin()
5265 Выбор ветви — switch (ProtocolVersion)
5267   Ветка Protocol0::EProtocol::Id
5268     Вызывает Context.Machine.QueueStage<FProtocol0Stage>(Transport)
5269     Вызывает Context.Machine.Transition()
5270     Выходит из ближайшего цикла или switch — break;
5272   Ветка Protocol1::EProtocol::Id
5273   Ветка Protocol2::EProtocol::Id
5274   Ветка Protocol3::EProtocol::Id
5275     Вызывает Context.Machine.QueueStage<FProtocol2Stage>(ProtocolVersion, Transport)
5276     Вызывает Context.Machine.Transition()
5277     Выходит из ближайшего цикла или switch — break;
5279   Ветка Protocol4::EProtocol::Id
5280     Вызывает Context.Machine.QueueStage<FProtocol4Stage>(ProtocolVersion, Transport)
5281     Вызывает Context.Machine.Transition()
5282     Выходит из ближайшего цикла или switch — break;
5284   Ветка Protocol5::EProtocol::Id
5285     Вызывает Context.Machine.QueueStage<FProtocol5Stage>(Transport)
5286     Вызывает Context.Machine.Transition()
5287     Выходит из ближайшего цикла или switch — break;
5289   Ветка Protocol6::EProtocol::Id
5290     Вызывает Context.Machine.QueueStage<FProtocol6Stage>(Transport)
5291     Вызывает Context.Machine.Transition()
5292     Выходит из ближайшего цикла или switch — break;
5294   Ветка Protocol7::EProtocol::Id
5295     Вызывает Context.Machine.QueueStage<FProtocol7Stage>(Transport)
5296     Вызывает Context.Machine.Transition()
5297     Выходит из ближайшего цикла или switch — break;
5299   Ветка default
5301     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Invalid protocol version %u", ProtocolVersion)
5302     Вызывает Context.EmitMessagef( EAnalysisMessageSeverity::Error, TEXT("Unknown protocol version: %u. You may need to recompile this application"), ProtocolVersion )
5307     Возвращает EStatus::Error
5311 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("")
5313 Вызывает Reader.Advance(sizeof(*Header))
5315 Вызывает Context.Bridge.OnVersion(TransportVersion, ProtocolVersion)
5317 Возвращает EStatus::Continue
```

<a id="sym-971805"></a>

## UE::Trace::FMetadataStage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5329 · prototype

```
EStatus UE::Trace::FMetadataStage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971806)

<a id="sym-971806"></a>

## UE::Trace::FMetadataStage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5333 · function

```
FMetadataStage::EStatus UE::Trace::FMetadataStage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

AST · строки 5333–5375

```
5337 Объявляет — const auto* MetadataSize = Reader.GetPointer<uint16>();
5338 Если (MetadataSize == nullptr)
5340   Возвращает EStatus::NotEnoughData
5343 Объявляет — const uint8* Metadata = Reader.GetPointer(sizeof(*MetadataSize) + *MetadataSize);
5344 Если (Metadata == nullptr)
5346   Возвращает EStatus::NotEnoughData
5349 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5350   Вызывает UE_TRACE_ANALYSIS_DEBUG_BeginStringBuilder()
5351   Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("Metadata: %u + %u bytes (", uint32(sizeof(*MetadataSize)), uint32(*MetadataSize))
5352   Объявляет — const uint32 PrintByteCount = FMath::Min(32u, uint32(*MetadataSize));
5353   Обновляет Metadata операцией += с sizeof(*MetadataSize)
5354   Цикл — for (uint32 Index = 0; Index < PrintByteCount; ++Index, ++Metadata)
5356     Если (Index != 0)
5358       Вызывает UE_TRACE_ANALYSIS_DEBUG_AppendChar(' ')
5360     Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("%02X", uint32(*Metadata))
5362   Если (PrintByteCount != uint32(*MetadataSize))
5364     Вызывает UE_TRACE_ANALYSIS_DEBUG_Append("...")
5366   Вызывает UE_TRACE_ANALYSIS_DEBUG_AppendChar(')')
5367   Вызывает UE_TRACE_ANALYSIS_DEBUG_EndStringBuilder()
5370 Вызывает Reader.Advance(sizeof(*MetadataSize) + *MetadataSize)
5372 Вызывает Context.Machine.QueueStage<FEstablishTransportStage>()
5373 Вызывает Context.Machine.Transition()
5374 Возвращает EStatus::Continue
```

<a id="sym-971807"></a>

## UE::Trace::FMagicStage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5386 · prototype

```
EStatus UE::Trace::FMagicStage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

[Разбор связанной реализации](symbols-0972.md#sym-971808)

<a id="sym-971808"></a>

## UE::Trace::FMagicStage::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5390 · function

```
FMagicStage::EStatus UE::Trace::FMagicStage::OnData(FStreamReader & Reader,const FMachineContext & Context)
```

AST · строки 5390–5438

```
5394 Объявляет — const auto* MagicPtr = Reader.GetPointer<uint32>();
5395 Если (MagicPtr == nullptr)
5397   Возвращает EStatus::NotEnoughData
5400 Объявляет — uint32 Magic = *MagicPtr;
5402 Если (Magic == 'ECRT' || Magic == '2CRT')
5405   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Invalid magic header (big-endian not supported)")
5406   Вызывает Context.EmitMessage(EAnalysisMessageSeverity::Error, TEXT("Big endian traces are currently not supported."))
5407   Возвращает EStatus::Error
5410 Если (Magic == 'TRCE')
5412   Вызывает Reader.Advance(sizeof(*MagicPtr))
5413   Вызывает Context.Machine.QueueStage<FEstablishTransportStage>()
5414   Вызывает Context.Machine.Transition()
5415   Возвращает EStatus::Continue
5418 Если (Magic == 'TRC2')
5420   Вызывает Reader.Advance(sizeof(*MagicPtr))
5421   Вызывает Context.Machine.QueueStage<FMetadataStage>()
5422   Вызывает Context.Machine.Transition()
5423   Возвращает EStatus::Continue
5428 Если (Magic == 0x00'00'00'01)
5430   Вызывает Context.Machine.QueueStage<FEstablishTransportStage>()
5431   Вызывает Context.Machine.Transition()
5432   Возвращает EStatus::Continue
5435 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: Invalid magic header")
5436 Вызывает Context.EmitMessage(EAnalysisMessageSeverity::Error, TEXT("The file or stream was not recognized as trace stream."))
5437 Возвращает EStatus::Error
```

<a id="sym-971809"></a>

## UE::Trace::FAnalysisEngine::FImpl::FImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5448 · prototype

```
UE::Trace::FAnalysisEngine::FImpl::FImpl(TArray<IAnalyzer * > && Analyzers,FMessageDelegate && InMessage)
```

[Разбор связанной реализации](symbols-0972.md#sym-971813)

<a id="sym-971810"></a>

## UE::Trace::FAnalysisEngine::FImpl::Begin

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5449 · prototype

```
void UE::Trace::FAnalysisEngine::FImpl::Begin()
```

[Разбор связанной реализации](symbols-0972.md#sym-971814)

<a id="sym-971811"></a>

## UE::Trace::FAnalysisEngine::FImpl::End

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5450 · prototype

```
void UE::Trace::FAnalysisEngine::FImpl::End()
```

[Разбор связанной реализации](symbols-0972.md#sym-971815)

<a id="sym-971812"></a>

## UE::Trace::FAnalysisEngine::FImpl::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5451 · prototype

```
bool UE::Trace::FAnalysisEngine::FImpl::OnData(FStreamReader & Reader)
```

[Разбор связанной реализации](symbols-0972.md#sym-971816)

<a id="sym-971813"></a>

## UE::Trace::FAnalysisEngine::FImpl::FImpl

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5457 · function

```
UE::Trace::FAnalysisEngine::FImpl::FImpl(TArray<IAnalyzer * > && Analyzers,FMessageDelegate && InMessage)
```

Границы Ctags · строки 5457–5461

```
5460 Пустое тело функции.
```

<a id="sym-971814"></a>

## UE::Trace::FAnalysisEngine::FImpl::Begin

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5464 · function

```
void UE::Trace::FAnalysisEngine::FImpl::Begin()
```

Границы Ctags · строки 5464–5470

```
5466 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("FAnalysisEngine::Begin()")
5468 Вызывает Machine.QueueStage<FMagicStage>()
5469 Вызывает Machine.Transition()
```

<a id="sym-971815"></a>

## UE::Trace::FAnalysisEngine::FImpl::End

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5473 · function

```
void UE::Trace::FAnalysisEngine::FImpl::End()
```

Границы Ctags · строки 5473–5578

```
5475 Вызывает Machine.Transition()
5477 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
5478   Объявляет — FAnalysisState& State = Bridge.GetState();
5480   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("")
5481   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("SerialWrappedCount: %d", State.SerialWrappedCount)
5482   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Serial.Value: %u (0x%X)", State.Serial.Value, State.Serial.Value)
5483   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("MaxEventDescs: %d", State.MaxEventDescs)
5484   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("SkippedSerialGaps: %d", State.NumSkippedSerialGaps)
5485   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("SkippedSerials: %llu", State.NumSkippedSerials)
5487   Объявляет — uint32 Digits = 0;
5488   Объявляет — uint64 Value = State.TotalEventSize;
5489   Тело цикла — do
5491     Обновляет Value операцией /= с 10
5492     Операция — ++Digits
5489   Условие продолжения — (Value != 0)
5495   Объявляет — uint64 ScopeEventCount = State.EnterScopeEventCount + State.LeaveScopeEventCount;
5496   Объявляет — uint64 ScopeTEventCount = State.EnterScopeTEventCount + State.LeaveScopeTEventCount;
5498   Объявляет — const int32 NC = Digits;
5499   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("")
5500   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("TotalEventCount:%*llu events", NC, State.TotalEventCount)
5501   Если (State.TotalEventCount > 0)
5503     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("       NewEvent:%*llu events (%.1f%%)", NC, State.NewEventCount, (double)State.NewEventCount / (double)State.TotalEventCount * 100.0)
5504     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("           Sync:%*llu events (%.1f%%)", NC, State.SyncEventCount, (double)State.SyncEventCount / (double)State.TotalEventCount * 100.0)
5505     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("ImportantNoSync:%*llu events (%.1f%%)", NC, State.ImportantNoSyncEventCount, (double)State.ImportantNoSyncEventCount / (double)State.TotalEventCount * 100.0)
5506     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("    OtherNoSync:%*llu events (%.1f%%)", NC, State.OtherNoSyncEventCount, (double)State.OtherNoSyncEventCount / (double)State.TotalEventCount * 100.0)
5507     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("          Scope:%*llu events (%.1f%%) = %llu enter + %llu leave", NC, ScopeEventCount, (double)ScopeEventCount / (double)State.TotalEventCount * 100.0, State.EnterScopeEventCount, State.LeaveScopeEventCount)
5512     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("        Scope_T:%*llu events (%.1f%%) = %llu enter + %llu leave", NC, ScopeTEventCount, (double)ScopeTEventCount / (double)State.TotalEventCount * 100.0, State.EnterScopeTEventCount, State.LeaveScopeTEventCount)
5517     Объявляет — const int64 CountError = State.TotalEventCount - State.NewEventCount - State.SyncEventCount - State.ImportantNoSyncEventCount - State.OtherNoSyncEventCount - ScopeEventCount - ScopeTEventCount;
5525     Если (CountError != 0)
5527       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("          error: %lld !!!", CountError)
5529     Объявляет — uint64 DispatchedEventCount = State.TotalEventCount - State.NewEventCount - State.EnterScopeEventCount - State.EnterScopeTEventCount;
5530     Объявляет — uint64 NormalEventCount = State.SyncEventCount + State.ImportantNoSyncEventCount + State.OtherNoSyncEventCount - State.EnterScopeEventCount - State.EnterScopeTEventCount;
5531     Вызывает check(DispatchedEventCount == NormalEventCount + ScopeEventCount + ScopeTEventCount)
5532     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("     Dispatched:%*llu events = %llu normal + %llu scoped", NC, DispatchedEventCount, NormalEventCount, ScopeEventCount + ScopeTEventCount)
5533     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("(normal dispatched events = sync events + no sync events - scope enter events)")
5534     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("")
5537   Объявляет — uint64 ScopeEventSize = State.EnterScopeEventSize + State.LeaveScopeEventSize;
5538   Объявляет — uint64 ScopeTEventSize = State.EnterScopeTEventSize + State.LeaveScopeTEventSize;
5540   Объявляет — const int32 NS = Digits + 1;
5541   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG(" TotalEventSize:%*llu bytes (%.1f MiB)", NS, State.TotalEventSize, (double)State.TotalEventSize / (1024.0 * 1024.0))
5542   Если (State.TotalEventSize > 0)
5544     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("       NewEvent:%*llu bytes (%.1f%%)", NS, State.NewEventSize, (double)State.NewEventSize / (double)State.TotalEventSize * 100.0)
5545     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("           Sync:%*llu bytes (%.1f%%)", NS, State.SyncEventSize, (double)State.SyncEventSize / (double)State.TotalEventSize * 100.0)
5546     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("ImportantNoSync:%*llu bytes (%.1f%%)", NS, State.ImportantNoSyncEventSize, (double)State.ImportantNoSyncEventSize / (double)State.TotalEventSize * 100.0)
5547     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("    OtherNoSync:%*llu bytes (%.1f%%)", NS, State.OtherNoSyncEventSize, (double)State.OtherNoSyncEventSize / (double)State.TotalEventSize * 100.0)
5548     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("          Scope:%*llu bytes (%.1f%%) = %llu enter + %llu leave", NS, ScopeEventSize, (double)ScopeEventSize / (double)State.TotalEventSize * 100.0, State.EnterScopeEventSize, State.LeaveScopeEventSize)
5553     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("        Scope_T:%*llu bytes (%.1f%%) = %llu enter + %llu leave", NS, ScopeTEventSize, (double)ScopeTEventSize / (double)State.TotalEventSize * 100.0, State.EnterScopeTEventSize, State.LeaveScopeTEventSize)
5558     Объявляет — const int64 SizeError = State.TotalEventSize - State.NewEventSize - State.SyncEventSize - State.ImportantNoSyncEventSize - State.OtherNoSyncEventSize - ScopeEventSize - ScopeTEventSize;
5566     Если (SizeError != 0)
5568       Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("          error: %lld !!!", SizeError)
5570     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("     Dispatched:%*llu bytes (Total - NewEvent)", NS, State.TotalEventSize - State.NewEventSize)
5574 Вызывает Bridge.Reset()
5576 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("")
5577 Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("FAnalysisEngine::End()")
```

<a id="sym-971816"></a>

## UE::Trace::FAnalysisEngine::FImpl::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5581 · function

```
bool UE::Trace::FAnalysisEngine::FImpl::OnData(FStreamReader & Reader)
```

Границы Ctags · строки 5581–5586

```
5583 Объявляет — bool bRet = (Machine.OnData(Reader) != FAnalysisMachine::EStatus::Error);
5584 Обновляет bRet операцией &= с Bridge.IsStillAnalyzing()
5585 Возвращает bRet
```

<a id="sym-971817"></a>

## UE::Trace::FAnalysisEngine::FAnalysisEngine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5591 · function

```
UE::Trace::FAnalysisEngine::FAnalysisEngine(TArray<IAnalyzer * > && Analyzers,FMessageDelegate && InMessage)
```

AST · строки 5591–5594

```
5592 Инициализирует — : Impl(new FImpl(Forward<TArray<IAnalyzer*>>(Analyzers), Forward<FMessageDelegate>(InMessage)))
5593 Пустое тело функции.
```

<a id="sym-971818"></a>

## UE::Trace::FAnalysisEngine::~FAnalysisEngine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5597 · function

```
UE::Trace::FAnalysisEngine::~FAnalysisEngine()
```

AST · строки 5597–5600

```
5599 Операция — delete Impl
```

<a id="sym-971819"></a>

## UE::Trace::FAnalysisEngine::Begin

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5603 · function

```
void UE::Trace::FAnalysisEngine::Begin()
```

Передаёт управление Impl->Begin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5603–5606

```
5605 Вызывает Impl->Begin()
```

<a id="sym-971820"></a>

## UE::Trace::FAnalysisEngine::End

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5609 · function

```
void UE::Trace::FAnalysisEngine::End()
```

Передаёт управление Impl->End без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5609–5612

```
5611 Вызывает Impl->End()
```

<a id="sym-971821"></a>

## UE::Trace::FAnalysisEngine::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.cpp, строка 5615 · function

```
bool UE::Trace::FAnalysisEngine::OnData(FStreamReader & Reader)
```

Возвращает результат Impl->OnData с аргументами Reader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5615–5618

```
5617 Возвращает Impl->OnData(Reader)
```

<a id="sym-971822"></a>

## UE::Trace::FAnalysisEngine::FAnalysisEngine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 20 · prototype

```
UE::Trace::FAnalysisEngine::FAnalysisEngine(TArray<IAnalyzer * > && Analyzers,FMessageDelegate && InMessage)
```

[Разбор связанной реализации](symbols-0972.md#sym-971817)

<a id="sym-971823"></a>

## UE::Trace::FAnalysisEngine::~FAnalysisEngine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 21 · prototype

```
UE::Trace::FAnalysisEngine::~FAnalysisEngine()
```

[Разбор связанной реализации](symbols-0972.md#sym-971818)

<a id="sym-971824"></a>

## UE::Trace::FAnalysisEngine::Begin

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 22 · prototype

```
void UE::Trace::FAnalysisEngine::Begin()
```

[Разбор связанной реализации](symbols-0972.md#sym-971819)

<a id="sym-971825"></a>

## UE::Trace::FAnalysisEngine::End

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 23 · prototype

```
void UE::Trace::FAnalysisEngine::End()
```

[Разбор связанной реализации](symbols-0972.md#sym-971820)

<a id="sym-971826"></a>

## UE::Trace::FAnalysisEngine::OnData

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 24 · prototype

```
bool UE::Trace::FAnalysisEngine::OnData(FStreamReader & Reader)
```

[Разбор связанной реализации](symbols-0972.md#sym-971821)

<a id="sym-971827"></a>

## UE::Trace::FAnalysisEngine::FAnalysisEngine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 28 · prototype

```
UE::Trace::FAnalysisEngine::FAnalysisEngine(const FAnalysisEngine &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-971828"></a>

## UE::Trace::FAnalysisEngine::FAnalysisEngine

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 29 · prototype

```
UE::Trace::FAnalysisEngine::FAnalysisEngine(const FAnalysisEngine &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-971829"></a>

## UE::Trace::FAnalysisEngine::operator =

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 30 · prototype

```
FAnalysisEngine UE::Trace::FAnalysisEngine::operator =(const FAnalysisEngine &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-971830"></a>

## UE::Trace::FAnalysisEngine::operator =

Source/Developer/TraceAnalysis/Private/Analysis/Engine.h, строка 31 · prototype

```
FAnalysisEngine UE::Trace::FAnalysisEngine::operator =(const FAnalysisEngine &&)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-971831"></a>

## UE::Trace::WriteArray

Source/Developer/TraceAnalysis/Private/Analysis/EventToCbor.cpp, строка 13 · function

```
void UE::Trace::WriteArray(FCborWriter & CborWriter,const IAnalyzer::TArrayReader<DestType> & Reader)
```

AST · строки 13–28

```
15 Если (const uint32 Num = Reader.Num())
17   Вызывает CborWriter.WriteContainerStart(ECborCode::Array, Reader.Num())
18   Цикл — for (uint32 j = 0; j < Num; ++j)
20     Объявляет — DestType Value = Reader[j];
21     Вызывает CborWriter.WriteValue(Value)
24 Иначе
26   Вызывает CborWriter.WriteNull()
```

<a id="sym-971832"></a>

## UE::Trace::SerializeToCborImpl

Source/Developer/TraceAnalysis/Private/Analysis/EventToCbor.cpp, строка 31 · function

```
void UE::Trace::SerializeToCborImpl(TArray<uint8> & Out,const IAnalyzer::FEventData & EventData,uint32 EventSize)
```

AST · строки 31–121

```
39 Объявляет — const IAnalyzer::FEventTypeInfo& TypeInfo = EventData.GetTypeInfo();
40 Объявляет — const uint32 FieldCount = TypeInfo.GetFieldCount();
41 Если (FieldCount == 0)
43   Завершает вызов без значения
46 Объявляет — uint32 SizeHint = ((EventSize * 11) / 10);
47 Обновляет SizeHint операцией += с FieldCount * 16
48 Обновляет SizeHint операцией += с Out.Num()
50 Вызывает Out.Reserve(SizeHint)
51 Объявляет — FMemoryWriter MemoryWriter(Out, false, true);
52 Объявляет — FCborWriter CborWriter(&MemoryWriter, ECborEndianness::StandardCompliant);
54 Вызывает CborWriter.WriteContainerStart(ECborCode::Map, FieldCount)
55 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
57   Объявляет — const IAnalyzer::FEventFieldInfo& FieldInfo = *(TypeInfo.GetFieldInfo(FieldIndex));
59   Объявляет — const ANSICHAR* FieldName = FieldInfo.GetName();
60   Вызывает CborWriter.WriteValue(FieldName, FCStringAnsi::Strlen(FieldName))
62   Если (FieldInfo.GetType() == IAnalyzer::FEventFieldInfo::EType::AnsiString)
64     Объявляет — FAnsiStringView View;
65     Вызывает EventData.GetString(FieldName, View)
66     Вызывает CborWriter.WriteValue((const char*)(View.GetData()), View.Len())
67     Переходит к следующей итерации — continue;
70   Если (FieldInfo.GetType() == IAnalyzer::FEventFieldInfo::EType::WideString)
72     Объявляет — FString String;
73     Вызывает EventData.GetString(FieldName, String)
74     Вызывает CborWriter.WriteValue(String)
75     Переходит к следующей итерации — continue;
78   Если (FieldInfo.IsArray())
80     Выбор ветви — switch (FieldInfo.GetType())
82       Ветка IAnalyzer::FEventFieldInfo::EType::Integer
83         Вызывает WriteArray(CborWriter, EventData.GetArray<uint64>(FieldName))
84         Выходит из ближайшего цикла или switch — break;
85       Ветка IAnalyzer::FEventFieldInfo::EType::Float
86         Вызывает WriteArray(CborWriter, EventData.GetArray<double>(FieldName))
87         Выходит из ближайшего цикла или switch — break;
88       Ветка default
90         Вызывает CborWriter.WriteNull()
91         Выходит из ближайшего цикла или switch — break;
93     Переходит к следующей итерации — continue;
96   Если (FieldInfo.GetType() == IAnalyzer::FEventFieldInfo::EType::Integer)
98     Если (FieldInfo.IsSigned())
100       Объявляет — int64 Value = EventData.GetValue<int64>(FieldName);
101       Вызывает CborWriter.WriteValue(Value)
103     Иначе
105       Объявляет — uint64 Value = EventData.GetValue<uint64>(FieldName);
106       Вызывает CborWriter.WriteValue(Value)
108     Переходит к следующей итерации — continue;
111   Если (FieldInfo.GetType() == IAnalyzer::FEventFieldInfo::EType::Float)
113     Объявляет — double Value = EventData.GetValue<double>(FieldName);
114     Вызывает CborWriter.WriteValue(Value)
115     Переходит к следующей итерации — continue;
119   Вызывает CborWriter.WriteNull()
```

<a id="sym-971833"></a>

## UE::Trace::FAnalysisProcessor::FImpl::FImpl

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 18 · function

```
UE::Trace::FAnalysisProcessor::FImpl::FImpl(IInDataStream & InDataStream,TArray<IAnalyzer * > && InAnalyzers,FMessageDelegate && InMessage,FOnCompletedDelegate && InOnCompleted)
```

Границы Ctags · строки 18–27

```
25 Записывает в Thread значение FRunnableThread::Create(this, TEXT("TraceAnalysis"))
26 Вызывает PauseAnalysis(false)
```

<a id="sym-971834"></a>

## UE::Trace::FAnalysisProcessor::FImpl::~FImpl

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 30 · function

```
UE::Trace::FAnalysisProcessor::FImpl::~FImpl()
```

Границы Ctags · строки 30–35

```
32 Вызывает StopAnalysis()
33 Вызывает FPlatformProcess::ReturnSynchEventToPool(UnpausedEvent)
34 Вызывает FPlatformProcess::ReturnSynchEventToPool(StopEvent)
```

<a id="sym-971835"></a>

## UE::Trace::FAnalysisProcessor::FImpl::Run

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 38 · function

```
uint32 UE::Trace::FAnalysisProcessor::FImpl::Run()
```

Границы Ctags · строки 38–74

```
40 Вызывает LLM_SCOPE_BYNAME(TEXT("TraceAnalysis"))
44 Цикл с условием — while (!StopEvent->Wait(0, true) && !DataStream.WaitUntilReady())
47 Вызывает AnalysisEngine.Begin()
49 Объявляет — FStreamBuffer Buffer(4 << 20);
50 Цикл с условием — while (!StopEvent->Wait(0, true))
52   Вызывает UnpausedEvent->Wait()
54   Объявляет — int32 BytesRead = Buffer.Fill([&] (uint8* Out, uint32 Size) { return DataStream.Read(Out, Size); });
59   Если (BytesRead <= 0)
61     Выходит из ближайшего цикла или switch — break;
64   Если (!AnalysisEngine.OnData(Buffer))
66     Выходит из ближайшего цикла или switch — break;
70 Вызывает AnalysisEngine.End()
71 Записывает в bComplete значение true
72 Вызывает OnCompleted.ExecuteIfBound()
73 Возвращает 0
```

<a id="sym-971836"></a>

## UE::Trace::FAnalysisProcessor::FImpl::Run::__anon51bb9c4a0102

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 55 · function

```
UE::Trace::FAnalysisProcessor::FImpl::Run::__anon51bb9c4a0102(uint8* Out, uint32 Size)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&]
56 Возвращает DataStream.Read(Out, Size)
```

<a id="sym-971837"></a>

## UE::Trace::FAnalysisProcessor::FImpl::IsActive

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 77 · function

```
bool UE::Trace::FAnalysisProcessor::FImpl::IsActive() const
```

Возвращает результат применения оператора ! к bComplete.

Границы Ctags · строки 77–80

```
79 Возвращает !bComplete
```

<a id="sym-971838"></a>

## UE::Trace::FAnalysisProcessor::FImpl::StopAnalysis

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 83 · function

```
void UE::Trace::FAnalysisProcessor::FImpl::StopAnalysis()
```

Границы Ctags · строки 83–90

```
85 Если (IsActive())
87   Вызывает StopEvent->Trigger()
88   Вызывает WaitOnAnalysis()
```

<a id="sym-971839"></a>

## UE::Trace::FAnalysisProcessor::FImpl::WaitOnAnalysis

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 93 · function

```
void UE::Trace::FAnalysisProcessor::FImpl::WaitOnAnalysis()
```

Границы Ctags · строки 93–101

```
95 Если (IsActive())
97   Вызывает Thread->Kill(true)
98   Операция — delete Thread
99   Записывает в Thread значение nullptr
```

<a id="sym-971840"></a>

## UE::Trace::FAnalysisProcessor::FImpl::PauseAnalysis

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 104 · function

```
void UE::Trace::FAnalysisProcessor::FImpl::PauseAnalysis(bool bState)
```

Границы Ctags · строки 104–110

```
106 Если (IsActive())
108   Операция — bState ? UnpausedEvent->Reset() : UnpausedEvent->Trigger()
```

<a id="sym-971841"></a>

## UE::Trace::FAnalysisProcessor::IsActive

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 114 · function

```
bool UE::Trace::FAnalysisProcessor::IsActive() const
```

AST · строки 114–114

```
114 Возвращает (Impl != nullptr) ? Impl->IsActive() : false
```

<a id="sym-971842"></a>

## UE::Trace::FAnalysisProcessor::Stop

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 115 · function

```
void UE::Trace::FAnalysisProcessor::Stop()
```

AST · строки 115–115

```
115 Если (Impl != nullptr)
115   Вызывает Impl->StopAnalysis()
```

<a id="sym-971843"></a>

## UE::Trace::FAnalysisProcessor::Wait

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 116 · function

```
void UE::Trace::FAnalysisProcessor::Wait()
```

AST · строки 116–116

```
116 Если (Impl != nullptr)
116   Вызывает Impl->WaitOnAnalysis()
```

<a id="sym-971844"></a>

## UE::Trace::FAnalysisProcessor::Pause

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 117 · function

```
void UE::Trace::FAnalysisProcessor::Pause(bool bState)
```

AST · строки 117–117

```
117 Если (Impl != nullptr)
117   Вызывает Impl->PauseAnalysis(bState)
```

<a id="sym-971845"></a>

## UE::Trace::FAnalysisProcessor::FAnalysisProcessor

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 120 · function

```
UE::Trace::FAnalysisProcessor::FAnalysisProcessor(FAnalysisProcessor && Rhs)
```

AST с фрагментами · строки 120–123

```
122 Вызывает this->operator = (MoveTemp(Rhs))
```

<a id="sym-971846"></a>

## UE::Trace::FAnalysisProcessor::operator =

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 126 · function

```
FAnalysisProcessor & UE::Trace::FAnalysisProcessor::operator =(FAnalysisProcessor && Rhs)
```

Границы Ctags · строки 126–130

```
128 Вызывает Swap(Impl, Rhs.Impl)
129 Возвращает *this
```

<a id="sym-971847"></a>

## UE::Trace::FAnalysisProcessor::~FAnalysisProcessor

Source/Developer/TraceAnalysis/Private/Analysis/Processor.cpp, строка 133 · function

```
UE::Trace::FAnalysisProcessor::~FAnalysisProcessor()
```

AST · строки 133–136

```
135 Операция — delete Impl
```

<a id="sym-971848"></a>

## UE::Trace::FAnalysisProcessor::FImpl::FImpl

Source/Developer/TraceAnalysis/Private/Analysis/Processor.h, строка 21 · prototype

```
UE::Trace::FAnalysisProcessor::FImpl::FImpl(IInDataStream & DataStream,TArray<IAnalyzer * > && InAnalyzers,FMessageDelegate && InMessage,FOnCompletedDelegate && InOnCompleted)
```

[Разбор связанной реализации](symbols-0972.md#sym-971833)

<a id="sym-971849"></a>

## UE::Trace::FAnalysisProcessor::FImpl::~FImpl

Source/Developer/TraceAnalysis/Private/Analysis/Processor.h, строка 22 · prototype

```
UE::Trace::FAnalysisProcessor::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-0972.md#sym-971834)

<a id="sym-971850"></a>

## UE::Trace::FAnalysisProcessor::FImpl::Run

Source/Developer/TraceAnalysis/Private/Analysis/Processor.h, строка 23 · prototype

```
uint32 UE::Trace::FAnalysisProcessor::FImpl::Run()
```

[Разбор связанной реализации](symbols-0972.md#sym-971835)

<a id="sym-971851"></a>

## UE::Trace::FAnalysisProcessor::FImpl::IsActive

Source/Developer/TraceAnalysis/Private/Analysis/Processor.h, строка 24 · prototype

```
bool UE::Trace::FAnalysisProcessor::FImpl::IsActive() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971837)

<a id="sym-971852"></a>

## UE::Trace::FAnalysisProcessor::FImpl::StopAnalysis

Source/Developer/TraceAnalysis/Private/Analysis/Processor.h, строка 25 · prototype

```
void UE::Trace::FAnalysisProcessor::FImpl::StopAnalysis()
```

[Разбор связанной реализации](symbols-0972.md#sym-971838)

<a id="sym-971853"></a>

## UE::Trace::FAnalysisProcessor::FImpl::WaitOnAnalysis

Source/Developer/TraceAnalysis/Private/Analysis/Processor.h, строка 26 · prototype

```
void UE::Trace::FAnalysisProcessor::FImpl::WaitOnAnalysis()
```

[Разбор связанной реализации](symbols-0972.md#sym-971839)

<a id="sym-971854"></a>

## UE::Trace::FAnalysisProcessor::FImpl::PauseAnalysis

Source/Developer/TraceAnalysis/Private/Analysis/Processor.h, строка 27 · prototype

```
void UE::Trace::FAnalysisProcessor::FImpl::PauseAnalysis(bool bState)
```

[Разбор связанной реализации](symbols-0972.md#sym-971840)

<a id="sym-971855"></a>

## UE::Trace::FAnalysisProcessor::FImpl::GetLog

Source/Developer/TraceAnalysis/Private/Analysis/Processor.h, строка 28 · prototype

```
FMessageLog * UE::Trace::FAnalysisProcessor::FImpl::GetLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-971856"></a>

## UE::Trace::FStreamReader::GetPointer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 10 · function

```
const uint8 * UE::Trace::FStreamReader::GetPointer(uint32 Size) const
```

AST · строки 10–19

```
12 Если (Cursor + Size > End)
14   Записывает в DemandHint значение FMath::Max(DemandHint, Size)
15   Возвращает nullptr
18 Возвращает Buffer + Cursor
```

<a id="sym-971857"></a>

## UE::Trace::FStreamReader::Advance

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 22 · function

```
void UE::Trace::FStreamReader::Advance(uint32 Size)
```

AST · строки 22–25

```
24 Обновляет Cursor операцией += с Size
```

<a id="sym-971858"></a>

## UE::Trace::FStreamReader::GetRemaining

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 28 · function

```
uint32 UE::Trace::FStreamReader::GetRemaining() const
```

AST · строки 28–32

```
30 Вызывает check(End >= Cursor)
31 Возвращает End - Cursor
```

<a id="sym-971859"></a>

## UE::Trace::FStreamReader::CanMeetDemand

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 35 · function

```
bool UE::Trace::FStreamReader::CanMeetDemand() const
```

AST · строки 35–38

```
37 Возвращает GetRemaining() >= DemandHint
```

<a id="sym-971860"></a>

## UE::Trace::FStreamReader::IsEmpty

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 41 · function

```
bool UE::Trace::FStreamReader::IsEmpty() const
```

Результат определяет оператор >= для левого операнда Cursor и правого операнда End.

AST · строки 41–44

```
43 Возвращает Cursor >= End
```

<a id="sym-971861"></a>

## UE::Trace::FStreamReader::Backtrack

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 47 · function

```
bool UE::Trace::FStreamReader::Backtrack(const uint8 * To)
```

AST · строки 47–57

```
49 Объявляет — uint32 BacktrackedCursor = uint32(UPTRINT(To - Buffer));
50 Если (BacktrackedCursor > End)
52   Возвращает false
55 Записывает в Cursor значение BacktrackedCursor
56 Возвращает true
```

<a id="sym-971862"></a>

## UE::Trace::FStreamReader::SaveMark

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 60 · function

```
struct:FMark * UE::Trace::FStreamReader::SaveMark() const
```

AST · строки 60–63

```
62 Возвращает (FMark*)(UPTRINT(Cursor))
```

<a id="sym-971863"></a>

## UE::Trace::FStreamReader::RestoreMark

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 66 · function

```
void UE::Trace::FStreamReader::RestoreMark(struct FMark * Mark)
```

AST · строки 66–73

```
68 Записывает в Cursor значение uint32(UPTRINT(Mark))
69 Если (Cursor > End)
71   Записывает в Cursor значение End
```

<a id="sym-971864"></a>

## UE::Trace::FStreamBuffer::FStreamBuffer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 78 · function

```
UE::Trace::FStreamBuffer::FStreamBuffer(uint32 InitialBufferSize)
```

AST · строки 78–82

```
79 Инициализирует — : BufferSize(InitialBufferSize)
81 Записывает в Buffer значение (uint8*)FMemory::Malloc(BufferSize)
```

<a id="sym-971865"></a>

## UE::Trace::FStreamBuffer::Append

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 85 · function

```
void UE::Trace::FStreamBuffer::Append(const uint8 * Data,uint32 Size)
```

AST · строки 85–89

```
87 Объявляет — uint8* Out = Append(Size);
88 Вызывает FMemory::Memcpy(Out, Data, Size)
```

<a id="sym-971866"></a>

## UE::Trace::FStreamBuffer::Append

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 92 · function

```
uint8 * UE::Trace::FStreamBuffer::Append(uint32 Size)
```

AST · строки 92–100

```
94 Записывает в DemandHint значение FMath::Max(Size, DemandHint)
95 Вызывает Consolidate()
96 Объявляет — uint8* Out = Buffer + End;
97 Обновляет End операцией += с Size
98 Вызывает check(End <= BufferSize)
99 Возвращает Out
```

<a id="sym-971867"></a>

## UE::Trace::FStreamBuffer::Consolidate

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.cpp, строка 103 · function

```
void UE::Trace::FStreamBuffer::Consolidate()
```

AST · строки 103–130

```
105 Объявляет — uint32 Remaining = GetRemaining();
106 Вызывает check((uint64)DemandHint + (uint64)Remaining < (1ull << 31))
107 Обновляет DemandHint операцией += с Remaining
109 Если (DemandHint >= BufferSize)
111   Вызывает check(DemandHint < (1u << 31))
112   Записывает в BufferSize значение FMath::Max(64u << 10, FMath::RoundUpToPowerOfTwo(DemandHint + 1))
113   Записывает в Buffer значение (uint8*)FMemory::Realloc(Buffer, BufferSize)
116 Если (!Remaining)
118   Записывает в Cursor значение 0
119   Записывает в End значение 0
121 Иначе
121   Если (Cursor)
123     Вызывает memmove(Buffer, Buffer + Cursor, Remaining)
124     Записывает в Cursor значение 0
125     Записывает в End значение Remaining
126     Вызывает check(End <= BufferSize)
129 Записывает в DemandHint значение 0
```

<a id="sym-971868"></a>

## UE::Trace::FStreamReader::GetPointer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 17 · prototype

```
Type const * UE::Trace::FStreamReader::GetPointer() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971880)

<a id="sym-971869"></a>

## UE::Trace::FStreamReader::GetPointerUnchecked

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 19 · prototype

```
Type const * UE::Trace::FStreamReader::GetPointerUnchecked() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971881)

<a id="sym-971870"></a>

## UE::Trace::FStreamReader::GetPointer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 20 · prototype

```
const uint8 * UE::Trace::FStreamReader::GetPointer(uint32 Size) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971856)

<a id="sym-971871"></a>

## UE::Trace::FStreamReader::GetPointerUnchecked

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 21 · prototype

```
const uint8 * UE::Trace::FStreamReader::GetPointerUnchecked() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971882)

<a id="sym-971872"></a>

## UE::Trace::FStreamReader::Advance

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 22 · prototype

```
void UE::Trace::FStreamReader::Advance(uint32 Size)
```

[Разбор связанной реализации](symbols-0972.md#sym-971857)

<a id="sym-971873"></a>

## UE::Trace::FStreamReader::IsEmpty

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 23 · prototype

```
bool UE::Trace::FStreamReader::IsEmpty() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971860)

<a id="sym-971874"></a>

## UE::Trace::FStreamReader::CanMeetDemand

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 24 · prototype

```
bool UE::Trace::FStreamReader::CanMeetDemand() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971859)

<a id="sym-971875"></a>

## UE::Trace::FStreamReader::GetRemaining

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 25 · prototype

```
uint32 UE::Trace::FStreamReader::GetRemaining() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971858)

<a id="sym-971876"></a>

## UE::Trace::FStreamReader::GetBacktrackSize

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 26 · prototype

```
uint32 UE::Trace::FStreamReader::GetBacktrackSize(const uint8 * To) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971883)

<a id="sym-971877"></a>

## UE::Trace::FStreamReader::Backtrack

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 27 · prototype

```
bool UE::Trace::FStreamReader::Backtrack(const uint8 * To)
```

[Разбор связанной реализации](symbols-0972.md#sym-971861)

<a id="sym-971878"></a>

## UE::Trace::FStreamReader::SaveMark

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 28 · prototype

```
struct:FMark * UE::Trace::FStreamReader::SaveMark() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971862)

<a id="sym-971879"></a>

## UE::Trace::FStreamReader::RestoreMark

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 29 · prototype

```
void UE::Trace::FStreamReader::RestoreMark(struct FMark * Mark)
```

[Разбор связанной реализации](symbols-0972.md#sym-971863)

<a id="sym-971880"></a>

## UE::Trace::FStreamReader::GetPointer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 40 · function

```
Type const * UE::Trace::FStreamReader::GetPointer() const
```

AST · строки 40–43

```
42 Возвращает (Type const*)GetPointer(sizeof(Type))
```

<a id="sym-971881"></a>

## UE::Trace::FStreamReader::GetPointerUnchecked

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 47 · function

```
Type const * UE::Trace::FStreamReader::GetPointerUnchecked() const
```

AST · строки 47–50

```
49 Возвращает (Type const*)GetPointerUnchecked()
```

<a id="sym-971882"></a>

## UE::Trace::FStreamReader::GetPointerUnchecked

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 53 · function

```
const uint8 * UE::Trace::FStreamReader::GetPointerUnchecked() const
```

AST · строки 53–56

```
55 Возвращает Buffer + Cursor
```

<a id="sym-971883"></a>

## UE::Trace::FStreamReader::GetBacktrackSize

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 58 · function

```
uint32 UE::Trace::FStreamReader::GetBacktrackSize(const uint8 * To) const
```

AST · строки 58–61

```
60 Возвращает End - uint32(UPTRINT(To - Buffer))
```

<a id="sym-971884"></a>

## UE::Trace::FStreamBuffer::FStreamBuffer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 70 · prototype

```
UE::Trace::FStreamBuffer::FStreamBuffer()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971885"></a>

## UE::Trace::FStreamBuffer::FStreamBuffer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 71 · prototype

```
UE::Trace::FStreamBuffer::FStreamBuffer(uint32_t InitalBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-971886"></a>

## UE::Trace::FStreamBuffer::~FStreamBuffer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 72 · prototype

```
UE::Trace::FStreamBuffer::~FStreamBuffer()
```

[Разбор связанной реализации](symbols-0972.md#sym-971896)

<a id="sym-971887"></a>

## UE::Trace::FStreamBuffer::FStreamBuffer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 73 · prototype

```
UE::Trace::FStreamBuffer::FStreamBuffer(FStreamBuffer && Rhs)
```

[Разбор связанной реализации](symbols-0972.md#sym-971897)

<a id="sym-971888"></a>

## UE::Trace::FStreamBuffer::FStreamBuffer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 74 · prototype

```
UE::Trace::FStreamBuffer::FStreamBuffer(const FStreamBuffer &)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971889"></a>

## UE::Trace::FStreamBuffer::operator =

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 75 · prototype

```
FStreamBuffer & UE::Trace::FStreamBuffer::operator =(FStreamBuffer && Rhs)
```

[Разбор связанной реализации](symbols-0972.md#sym-971898)

<a id="sym-971890"></a>

## UE::Trace::FStreamBuffer::operator =

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 76 · prototype

```
FStreamBuffer & UE::Trace::FStreamBuffer::operator =(const FStreamBuffer &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-971891"></a>

## UE::Trace::FStreamBuffer::Fill

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 78 · prototype

```
int32 UE::Trace::FStreamBuffer::Fill(Lambda && Source)
```

[Разбор связанной реализации](symbols-0972.md#sym-971899)

<a id="sym-971892"></a>

## UE::Trace::FStreamBuffer::Append

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 79 · prototype

```
void UE::Trace::FStreamBuffer::Append(const uint8 * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-0972.md#sym-971865)

<a id="sym-971893"></a>

## UE::Trace::FStreamBuffer::Append

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 80 · prototype

```
uint8 * UE::Trace::FStreamBuffer::Append(uint32 Size)
```

[Разбор связанной реализации](symbols-0972.md#sym-971866)

<a id="sym-971894"></a>

## UE::Trace::FStreamBuffer::GetBufferSize

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 81 · function

```
uint32 UE::Trace::FStreamBuffer::GetBufferSize() const
```

AST · строки 81–81

```
81 Возвращает BufferSize
```

<a id="sym-971895"></a>

## UE::Trace::FStreamBuffer::Consolidate

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 84 · prototype

```
void UE::Trace::FStreamBuffer::Consolidate()
```

[Разбор связанной реализации](symbols-0972.md#sym-971867)

<a id="sym-971896"></a>

## UE::Trace::FStreamBuffer::~FStreamBuffer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 89 · function

```
UE::Trace::FStreamBuffer::~FStreamBuffer()
```

Передаёт управление FMemory::Free с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает FMemory::Free(Buffer)
```

<a id="sym-971897"></a>

## UE::Trace::FStreamBuffer::FStreamBuffer

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 95 · function

```
UE::Trace::FStreamBuffer::FStreamBuffer(FStreamBuffer && Rhs)
```

AST · строки 95–102

```
97 Вызывает Swap(BufferSize, Rhs.BufferSize)
98 Вызывает Swap(Buffer, Rhs.Buffer)
99 Вызывает Swap(Cursor, Rhs.Cursor)
100 Вызывает Swap(End, Rhs.End)
101 Вызывает Swap(DemandHint, Rhs.DemandHint)
```

<a id="sym-971898"></a>

## UE::Trace::FStreamBuffer::operator =

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 105 · function

```
FStreamBuffer & UE::Trace::FStreamBuffer::operator =(FStreamBuffer && Rhs)
```

Границы Ctags · строки 105–113

```
107 Вызывает Swap(BufferSize, Rhs.BufferSize)
108 Вызывает Swap(Buffer, Rhs.Buffer)
109 Вызывает Swap(Cursor, Rhs.Cursor)
110 Вызывает Swap(End, Rhs.End)
111 Вызывает Swap(DemandHint, Rhs.DemandHint)
112 Возвращает *this
```

<a id="sym-971899"></a>

## UE::Trace::FStreamBuffer::Fill

Source/Developer/TraceAnalysis/Private/Analysis/StreamReader.h, строка 117 · function

```
int32 UE::Trace::FStreamBuffer::Fill(Lambda && Source)
```

AST · строки 117–129

```
119 Вызывает Consolidate()
121 Объявляет — uint8* Dest = Buffer + End;
122 Объявляет — int32 ReadSize = Source(Dest, BufferSize - End);
123 Если (ReadSize > 0)
125   Обновляет End операцией += с ReadSize
128 Возвращает ReadSize
```

<a id="sym-971900"></a>

## UE::Trace::Private::Decode

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 15 · prototype

```
int32 UE::Trace::Private::Decode(const void *,int32,void *,int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-971901"></a>

## UE::Trace::FPacketTransport::~FPacketTransport

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 39 · function

```
UE::Trace::FPacketTransport::~FPacketTransport()
```

AST · строки 39–50

```
41 Перебор — for (FPacketNode* Root : {ActiveList, PendingList, FreeList})
43   Цикл — for (FPacketNode* Node = Root; Node != nullptr;)
45     Объявляет — FPacketNode* Next = Node->Next;
46     Вызывает FMemory::Free(Node)
47     Записывает в Node значение Next
```

<a id="sym-971902"></a>

## UE::Trace::FPacketTransport::Advance

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 53 · function

```
void UE::Trace::FPacketTransport::Advance(uint32 BlockSize)
```

AST · строки 53–59

```
55 Если (ActiveList != nullptr)
57   Обновляет ActiveList->Cursor операцией += с BlockSize
```

<a id="sym-971903"></a>

## UE::Trace::FPacketTransport::IsEmpty

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 62 · function

```
bool UE::Trace::FPacketTransport::IsEmpty() const
```

AST · строки 62–65

```
64 Возвращает (ActiveList == nullptr) || (ActiveList->Cursor + 1 > ActiveList->Size)
```

<a id="sym-971904"></a>

## UE::Trace::FPacketTransport::GetPointerImpl

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 68 · function

```
const uint8 * UE::Trace::FPacketTransport::GetPointerImpl(uint32 BlockSize)
```

AST · строки 68–86

```
70 Если (ActiveList == nullptr && !GetNextBatch())
72   Возвращает nullptr
75 Объявляет — uint32 NextCursor = ActiveList->Cursor + BlockSize;
76 Если (NextCursor > ActiveList->Size)
78   Объявляет — FPacketNode* Node = ActiveList;
79   Записывает в ActiveList значение ActiveList->Next
80   Записывает в Node->Next значение FreeList
81   Записывает в FreeList значение Node
82   Возвращает GetPointerImpl(BlockSize)
85 Возвращает ActiveList->Data + ActiveList->Cursor
```

<a id="sym-971905"></a>

## UE::Trace::FPacketTransport::AllocateNode

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 89 · function

```
FPacketTransport::FPacketNode * UE::Trace::FPacketTransport::AllocateNode()
```

AST · строки 89–104

```
91 Объявляет — FPacketNode* Node;
92 Если (FreeList != nullptr)
94   Записывает в Node значение FreeList
95   Записывает в FreeList значение Node->Next
97 Иначе
99   Записывает в Node значение (FPacketNode*)FMemory::Malloc(sizeof(FPacketNode) + MaxPacketSize)
102 Записывает в Node->Cursor значение 0
103 Возвращает Node
```

<a id="sym-971906"></a>

## UE::Trace::FPacketTransport::GetNextBatch

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 107 · function

```
bool UE::Trace::FPacketTransport::GetNextBatch()
```

AST · строки 107–186

```
109 Объявляет — int16 LastSerial = -1;
110 Если (PendingList != nullptr)
112   Записывает в LastSerial значение PendingList->Serial
115 Цикл с условием — while (true)
117   Операция — struct FPacketBase { uint16 Serial; uint16 PacketSize; }
123   Объявляет — const auto* PacketBase = (const FPacketBase*)FTransport::GetPointerImpl(sizeof(FPacketBase));
124   Если (PacketBase == nullptr)
126     Возвращает false
131   Объявляет — int16 PacketSerial = (PacketBase->Serial & 0x7fff);
132   Если (LastSerial >= PacketSerial)
134     Записывает в ActiveList значение PendingList
135     Записывает в PendingList значение nullptr
136     Выходит из ближайшего цикла или switch — break;
139   Если (FTransport::GetPointerImpl(PacketBase->PacketSize) == nullptr)
141     Возвращает false
144   Вызывает FTransport::Advance(PacketBase->PacketSize)
146   Записывает в LastSerial значение PacketSerial
148   Объявляет — FPacketNode* Node = AllocateNode();
149   Записывает в Node->Serial значение PacketSerial
150   Записывает в Node->Next значение PendingList
151   Записывает в PendingList значение Node
153   Объявляет — bool bEncoded = (PacketBase->Serial != PacketSerial);
154   Если (bEncoded)
156     Операция — struct FPacketEncoded : public FPacketBase { uint16 DecodedSize; uint8 Data[]; }
162     Объявляет — auto* PacketEncoded = (FPacketEncoded*)PacketBase;
164     Записывает в Node->Size значение (uint16)UE::Trace::Private::Decode( PacketEncoded->Data, int32(PacketEncoded->PacketSize - sizeof(FPacketEncoded)), Node->Data, PacketEncoded->DecodedSize )
171   Иначе
173     Операция — struct FPacketRaw : public FPacketBase { uint8 Data[]; }
178     Объявляет — auto* PacketRaw = (FPacketRaw*)PacketBase;
180     Записывает в Node->Size значение uint16(PacketBase->PacketSize - sizeof(FPacketBase))
181     Вызывает FMemory::Memcpy(Node->Data, PacketRaw->Data, Node->Size)
185 Возвращает true
```

<a id="sym-971907"></a>

## UE::Trace::FPacketTransport::DebugBegin

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 189 · function

```
void UE::Trace::FPacketTransport::DebugBegin()
```

AST · строки 189–194

```
191 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
192   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("FPacketTransport::DebugBegin()")
```

<a id="sym-971908"></a>

## UE::Trace::FPacketTransport::DebugEnd

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.cpp, строка 197 · function

```
void UE::Trace::FPacketTransport::DebugEnd()
```

AST · строки 197–206

```
199 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
200   Если (!IsEmpty())
202     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: FPacketTransport is not empty!")
204   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("FPacketTransport::DebugEnd()")
```

<a id="sym-971909"></a>

## UE::Trace::FPacketTransport::FPacketTransport

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 15 · function

```
UE::Trace::FPacketTransport::FPacketTransport()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-971910"></a>

## UE::Trace::FPacketTransport::~FPacketTransport

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 16 · prototype

```
UE::Trace::FPacketTransport::~FPacketTransport()
```

[Разбор связанной реализации](symbols-0972.md#sym-971901)

<a id="sym-971911"></a>

## UE::Trace::FPacketTransport::Advance

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 17 · prototype

```
void UE::Trace::FPacketTransport::Advance(uint32 BlockSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971902)

<a id="sym-971912"></a>

## UE::Trace::FPacketTransport::IsEmpty

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 18 · prototype

```
bool UE::Trace::FPacketTransport::IsEmpty() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971903)

<a id="sym-971913"></a>

## UE::Trace::FPacketTransport::DebugBegin

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 19 · prototype

```
void UE::Trace::FPacketTransport::DebugBegin()
```

[Разбор связанной реализации](symbols-0972.md#sym-971907)

<a id="sym-971914"></a>

## UE::Trace::FPacketTransport::DebugEnd

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 20 · prototype

```
void UE::Trace::FPacketTransport::DebugEnd()
```

[Разбор связанной реализации](symbols-0972.md#sym-971908)

<a id="sym-971915"></a>

## UE::Trace::FPacketTransport::GetPointerImpl

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 23 · prototype

```
const uint8 * UE::Trace::FPacketTransport::GetPointerImpl(uint32 BlockSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971904)

<a id="sym-971916"></a>

## UE::Trace::FPacketTransport::GetNextBatch

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 27 · prototype

```
bool UE::Trace::FPacketTransport::GetNextBatch()
```

[Разбор связанной реализации](symbols-0972.md#sym-971906)

<a id="sym-971917"></a>

## UE::Trace::FPacketTransport::AllocateNode

Source/Developer/TraceAnalysis/Private/Analysis/Transport/PacketTransport.h, строка 28 · prototype

```
FPacketNode * UE::Trace::FPacketTransport::AllocateNode()
```

[Разбор связанной реализации](symbols-0972.md#sym-971905)

<a id="sym-971918"></a>

## UE::Trace::Private::Decode

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 13 · prototype

```
int32 UE::Trace::Private::Decode(const void *,int32,void *,int32)
```

Реализация для этой записи пока не установлена.

<a id="sym-971919"></a>

## UE::Trace::FTidPacketTransport::IsEmpty

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 25 · function

```
bool UE::Trace::FTidPacketTransport::IsEmpty() const
```

AST · строки 25–38

```
27 Если (Threads.Num() > 0)
29   Перебор — for (const FThreadStream& Thread : Threads)
31     Если (!Thread.Buffer.IsEmpty())
33       Возвращает false
37 Возвращает true
```

<a id="sym-971920"></a>

## UE::Trace::FTidPacketTransport::ReadPacket

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 41 · function

```
FTidPacketTransport::EReadPacketResult UE::Trace::FTidPacketTransport::ReadPacket()
```

AST · строки 41–197

```
43 Объявляет — using namespace UE::Trace::Private;
45 Объявляет — const auto* PacketBase = GetPointer<FTidPacketBase>();
46 Если (PacketBase == nullptr)
48   Возвращает EReadPacketResult::NeedMoreData
51 Если (GetPointer<uint8>(PacketBase->PacketSize) == nullptr)
53   Возвращает EReadPacketResult::NeedMoreData
56 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
57   Операция — ++NumPackets
58   Обновляет TotalPacketHeaderSize операцией += с sizeof(FTidPacketBase)
59   Обновляет TotalPacketSize операцией += с PacketBase->PacketSize
62 Вызывает FTransport::Advance(PacketBase->PacketSize)
64 Объявляет — uint32 ThreadId = PacketBase->ThreadId & FTidPacketBase::ThreadIdMask;
66 Если (ThreadId == ETransportTid::Sync)
68   Операция — ++Synced
69   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
70     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[SYNC %u]", Synced)
72   Возвращает EReadPacketResult::NeedMoreData
76 Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
77   Объявляет — const bool bHasPacketSerial = !!(PacketBase->ThreadId & FTidPacketBase::Verification);
78   Объявляет — FThreadStream* Thread = FindOrAddThread(ThreadId, true);
79   Ветка препроцессора — #else
80     Объявляет — bool bIsPartial = !!(PacketBase->ThreadId & FTidPacketBase::PartialMarker);
81     Объявляет — FThreadStream* Thread = FindOrAddThread(ThreadId, !bIsPartial);
84 Если (Thread == nullptr)
86   Возвращает EReadPacketResult::Continue
89 Объявляет — uint32 DataSize = PacketBase->PacketSize - sizeof(FTidPacketBase);
90 Если (PacketBase->ThreadId & FTidPacketBase::EncodedMarker)
92   Объявляет — const auto* Packet = (const FTidPacketEncoded*)PacketBase;
93   Объявляет — uint16 DecodedSize = Packet->DecodedSize;
95   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
96     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(3, "[PACKET %u] Tid=%u, Size: %u + %u bytes, DecodedSize: %u bytes (%.0f%%)%s", NumPackets, ThreadId, uint32(sizeof(FTidPacketEncoded)), DataSize, DecodedSize, ((double)DataSize * 100.0) / (double)DecodedSize - 100.0, ((DataSize == 0) || (DataSize > DecodedSize)) ? " !!!" : "")
104     Обновляет TotalPacketHeaderSize операцией += с sizeof(FTidPacketEncoded) - sizeof(FTidPacketBase)
105     Обновляет TotalDecodedSize операцией += с DecodedSize
106     Объявляет — uint64& TotalDataSizePerThread = DataSizePerThread.FindOrAdd(ThreadId);
107     Обновляет TotalDataSizePerThread операцией += с DecodedSize
110   Обновляет DataSize операцией -= с sizeof(DecodedSize)
115   Если (DataSize != 0)
117     Объявляет — uint8* Dest = Thread->Buffer.Append(DecodedSize);
118     Объявляет — int32 ResultSize = UE::Trace::Private::Decode(Packet->Data, DataSize, Dest, DecodedSize);
119     Если (int32(DecodedSize) != ResultSize)
121       Вызывает UE_LOGF(LogCore, Error, "Unable to decompress packet; tid=%u, expected %u bytes, but decoded %d bytes!", ThreadId, uint32(DecodedSize), ResultSize)
122       Возвращает EReadPacketResult::ReadError
125     Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
126       Если (UE::Trace::Analysis::GDebugLevel >= 4)
128         Вызывает UE_TRACE_ANALYSIS_DEBUG_BeginStringBuilder()
129         Цикл — for (uint32 i = 0; i < 32 && i < DecodedSize; ++i)
131           Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("%02X ", Dest[i])
133         Если (DecodedSize > 32)
135           Вызывает UE_TRACE_ANALYSIS_DEBUG_Append("...")
137         Вызывает UE_TRACE_ANALYSIS_DEBUG_EndStringBuilder()
141   Иначе
143     Вызывает UE_LOGF(LogCore, Warning, "Unable to decompress packet; tid=%u, expected to decompress %u bytes, but the packet is empty!", ThreadId, uint32(DecodedSize))
146 Иначе
148   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
149     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG_EX(3, "[PACKET %u] Tid=%u, Size: %u + %u bytes", NumPackets, ThreadId, uint32(sizeof(FTidPacket)), DataSize)
154     Обновляет TotalPacketHeaderSize операцией += с sizeof(FTidPacket) - sizeof(FTidPacketBase)
155     Обновляет TotalDecodedSize операцией += с DataSize
156     Объявляет — uint64& TotalDataSizePerThread = DataSizePerThread.FindOrAdd(ThreadId);
157     Обновляет TotalDataSizePerThread операцией += с DataSize
163   Вызывает Thread->Buffer.Append((uint8*)(PacketBase + 1), DataSize)
165   Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
166     Если (UE::Trace::Analysis::GDebugLevel >= 4)
168       Вызывает UE_TRACE_ANALYSIS_DEBUG_BeginStringBuilder()
169       Цикл — for (uint32 i = 0; i < 32 && i < DataSize; ++i)
171         Вызывает UE_TRACE_ANALYSIS_DEBUG_Appendf("%02X ", ((uint8*)(PacketBase + 1))[i])
173       Если (DataSize > 32)
175         Вызывает UE_TRACE_ANALYSIS_DEBUG_Append("...")
177       Вызывает UE_TRACE_ANALYSIS_DEBUG_EndStringBuilder()
182 Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
183   Если (bHasPacketSerial)
185     Объявляет — uint64 PacketSerial = *GetPointer<uint64>();
186     Если ((LastPacketSerial + 1) != PacketSerial)
188       Вызывает UE_LOGF(LogCore, Error, "Found packet with index '%llu' when '%llu' was expected.", PacketSerial, LastPacketSerial)
189       Возвращает EReadPacketResult::ReadError
191     Записывает в LastPacketSerial значение PacketSerial
192     Вызывает FTransport::Advance(sizeof(uint64))
196 Возвращает EReadPacketResult::Continue
```

<a id="sym-971921"></a>

## UE::Trace::FTidPacketTransport::FindOrAddThread

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 200 · function

```
FTidPacketTransport::FThreadStream * UE::Trace::FTidPacketTransport::FindOrAddThread(uint32 ThreadId,bool bAddIfNotFound)
```

AST · строки 200–222

```
204 Объявляет — uint32 ThreadCount = Threads.Num();
205 Цикл — for (uint32 i = 0; i < ThreadCount; ++i)
207   Если (Threads[i].ThreadId == ThreadId)
209     Возвращает &(Threads[i])
213 Если (!bAddIfNotFound)
215   Возвращает nullptr
218 Объявляет — FThreadStream Thread;
219 Записывает в Thread.ThreadId значение ThreadId
220 Вызывает Threads.Add(Thread)
221 Возвращает &(Threads[ThreadCount])
```

<a id="sym-971922"></a>

## UE::Trace::FTidPacketTransport::Update

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 225 · function

```
FTidPacketTransport::ETransportResult UE::Trace::FTidPacketTransport::Update()
```

AST · строки 225–246

```
227 Объявляет — EReadPacketResult Result;
228 Тело цикла — do
230   Записывает в Result значение ReadPacket()
228 Условие продолжения — (Result == EReadPacketResult::Continue)
233 Вызывает Threads.RemoveAll([] (const FThreadStream& Thread) { return Thread.ThreadId != ETransportTid::Events && Thread.ThreadId != ETransportTid::Importants && Thread.ThreadId != ETransportTid::PseudoImportants && Thread.Buffer.IsEmpty(); })
241 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
242   Вызывает DebugUpdate()
245 Возвращает Result == EReadPacketResult::ReadError ? ETransportResult::Error : ETransportResult::Ok
```

<a id="sym-971923"></a>

## UE::Trace::FTidPacketTransport::Update::__anond163672c0102

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 234 · function

```
UE::Trace::FTidPacketTransport::Update::__anond163672c0102(const FThreadStream& Thread)
```

Лямбда AST · строки 234–239

```
233 Захват лямбды — []
235 Возвращает Thread.ThreadId != ETransportTid::Events && Thread.ThreadId != ETransportTid::Importants && Thread.ThreadId != ETransportTid::PseudoImportants && Thread.Buffer.IsEmpty()
```

<a id="sym-971924"></a>

## UE::Trace::FTidPacketTransport::DebugUpdate

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 249 · function

```
void UE::Trace::FTidPacketTransport::DebugUpdate()
```

AST · строки 249–272

```
251 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
252   Объявляет — const int32 ThreadCount = Threads.Num();
253   Цикл — for (int32 ThreadIndex = 0; ThreadIndex < ThreadCount; ++ThreadIndex)
255     Объявляет — const FThreadStream& Thread = Threads[ThreadIndex];
256     Объявляет — const uint32 BufferSize = Thread.Buffer.GetBufferSize();
257     Объявляет — const uint32 DataSize = Thread.Buffer.GetRemaining();
259     Если (BufferSize > MaxBufferSize)
261       Записывает в MaxBufferSize значение BufferSize
262       Записывает в MaxBufferSizeThreadId значение Thread.ThreadId
265     Если (DataSize > MaxDataSizePerBuffer)
267       Записывает в MaxDataSizePerBuffer значение DataSize
268       Записывает в MaxDataSizePerBufferThreadId значение Thread.ThreadId
```

<a id="sym-971925"></a>

## UE::Trace::FTidPacketTransport::DebugBegin

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 275 · function

```
void UE::Trace::FTidPacketTransport::DebugBegin()
```

AST · строки 275–280

```
277 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
278   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("FTidPacketTransport::DebugBegin()")
```

<a id="sym-971926"></a>

## UE::Trace::FTidPacketTransport::DebugEnd

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 283 · function

```
void UE::Trace::FTidPacketTransport::DebugEnd()
```

AST · строки 283–354

```
285 Ветка препроцессора — #if UE_TRACE_ANALYSIS_DEBUG
286   Вызывает Threads.RemoveAll([] (const FThreadStream& Thread) { return Thread.Buffer.IsEmpty(); })
291   Вызывает DebugUpdate()
293   Объявляет — constexpr double MiB = 1024.0 * 1024.0;
295   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("")
296   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("TotalPacketSize: %llu bytes (%.1f MiB)", TotalPacketSize, (double)TotalPacketSize / MiB)
297   Объявляет — const uint64 AdjustedTotalDecodedSize = TotalPacketHeaderSize + TotalDecodedSize;
298   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("TotalDecodedSize: %llu bytes + %llu bytes = %llu bytes (%.1f MiB)", TotalPacketHeaderSize, TotalDecodedSize, AdjustedTotalDecodedSize, (double)AdjustedTotalDecodedSize / MiB)
299   Объявляет — const int64 Saving = (int64)AdjustedTotalDecodedSize - (int64)TotalPacketSize;
300   Объявляет — const double SavingPercent = ((double)TotalPacketSize * 100.0) / (double)AdjustedTotalDecodedSize - 100.0;
301   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Compression Savings: %lli bytes (%.1f MiB; %.2f%%)", Saving, (double)Saving / MiB, SavingPercent)
303   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("NumPackets: %u", NumPackets)
305   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("MaxBufferSize: %u bytes (%.1f MiB; for thread %u)", MaxBufferSize, (double)MaxBufferSize / MiB, MaxBufferSizeThreadId)
306   Объявляет — const double MaxDataSizePerBufferPercent = ((double)MaxDataSizePerBuffer * 100.0) / (double)TotalDecodedSize;
307   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("MaxDataSizePerBuffer: %u bytes (%.1f%%; for thread %u)", MaxDataSizePerBuffer, MaxDataSizePerBufferPercent, MaxDataSizePerBufferThreadId)
309   Объявляет — uint64 MaxDataSizePerThread = 0;
310   Объявляет — uint32 MaxDataSizePerThreadId = 0;
311   Перебор — for (auto& KV : DataSizePerThread)
313     Если (KV.Value > MaxDataSizePerThread)
315       Записывает в MaxDataSizePerThread значение KV.Value
316       Записывает в MaxDataSizePerThreadId значение KV.Key
319   Объявляет — const double MaxDataSizePerThreadPercent = ((double)MaxDataSizePerThread * 100.0) / (double)TotalDecodedSize;
320   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("MaxDataSizePerThread: %llu bytes (%.1f MiB; %.1f%%; for thread %u)", MaxDataSizePerThread, (double)MaxDataSizePerThread / MiB, MaxDataSizePerThreadPercent, MaxDataSizePerThreadId)
322   Объявляет — const int32 ThreadCount = Threads.Num();
323   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Remaining Streaming Threads: %d", ThreadCount)
324   Объявляет — uint64 TotalBufferSize = 0;
325   Объявляет — uint64 UnprocessedDataSize = 0;
326   Цикл — for (int32 ThreadIndex = 0; ThreadIndex < ThreadCount; ++ThreadIndex)
328     Объявляет — const FThreadStream& Thread = Threads[ThreadIndex];
329     Объявляет — const uint32 BufferSize = Thread.Buffer.GetBufferSize();
330     Объявляет — const uint32 DataSize = Thread.Buffer.GetRemaining();
331     Объявляет — const double DataSizePercent = ((double)DataSize * 100.0) / (double)TotalDecodedSize;
332     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("[THREAD %d] Tid=%u BufferSize: %u bytes, DataSize: %u bytes (%.1f%%)", ThreadIndex, Thread.ThreadId, BufferSize, DataSize, DataSizePercent)
333     Обновляет TotalBufferSize операцией += с BufferSize
334     Обновляет UnprocessedDataSize операцией += с DataSize
336   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("TotalBufferSize: %llu bytes (%.1f MiB)", TotalBufferSize, (double)TotalBufferSize / MiB)
338   Объявляет — const int64 ProcessedDataSize = (int64)TotalDecodedSize - (int64)UnprocessedDataSize;
339   Объявляет — const double ProcessedPercent = ((double)ProcessedDataSize * 100.0) / (double)TotalDecodedSize;
341   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("TotalDataSize (processed): %llu bytes (%.1f MiB; %.1f%%)", ProcessedDataSize, (double)ProcessedDataSize / MiB, ProcessedPercent)
342   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("TotalDataSize (unprocessed): %llu bytes (%.1f MiB; %.1f%%)", UnprocessedDataSize, (double)UnprocessedDataSize / MiB, 100.0 - ProcessedPercent)
344   Объявляет — const bool bIsEmpty = IsEmpty();
345   Вызывает check((UnprocessedDataSize == 0 && bIsEmpty) || (UnprocessedDataSize != 0 && !bIsEmpty))
347   Если (!bIsEmpty)
349     Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("Error: FTidPacketTransport is not empty!")
352   Вызывает UE_TRACE_ANALYSIS_DEBUG_LOG("FTidPacketTransport::DebugEnd()")
```

<a id="sym-971927"></a>

## UE::Trace::FTidPacketTransport::DebugEnd::__anond163672c0202

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 287 · function

```
UE::Trace::FTidPacketTransport::DebugEnd::__anond163672c0202(const FThreadStream& Thread)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — []
288 Возвращает Thread.Buffer.IsEmpty()
```

<a id="sym-971928"></a>

## UE::Trace::FTidPacketTransport::GetThreadCount

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 357 · function

```
uint32 UE::Trace::FTidPacketTransport::GetThreadCount() const
```

AST · строки 357–360

```
359 Возвращает uint32(Threads.Num())
```

<a id="sym-971929"></a>

## UE::Trace::FTidPacketTransport::GetThreadStream

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 363 · function

```
FStreamReader * UE::Trace::FTidPacketTransport::GetThreadStream(uint32 Index)
```

AST · строки 363–366

```
365 Возвращает &(Threads[Index].Buffer)
```

<a id="sym-971930"></a>

## UE::Trace::FTidPacketTransport::GetKnownStream

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 369 · function

```
FStreamReader * UE::Trace::FTidPacketTransport::GetKnownStream(EThreadStreamIndex KnownThread)
```

AST · строки 369–373

```
371 Вызывает check(KnownThread < EThreadStreamIndex::RealThreadsStart)
372 Возвращает GetThreadStream((uint32)KnownThread)
```

<a id="sym-971931"></a>

## UE::Trace::FTidPacketTransport::GetThreadId

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.cpp, строка 376 · function

```
uint32 UE::Trace::FTidPacketTransport::GetThreadId(uint32 Index) const
```

AST · строки 376–379

```
378 Возвращает Threads[Index].ThreadId
```

<a id="sym-971932"></a>

## UE::Trace::FTidPacketTransport::FTidPacketTransport

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 41 · function

```
UE::Trace::FTidPacketTransport::FTidPacketTransport()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-971933"></a>

## UE::Trace::FTidPacketTransport::~FTidPacketTransport

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 42 · prototype

```
UE::Trace::FTidPacketTransport::~FTidPacketTransport()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971934"></a>

## UE::Trace::FTidPacketTransport::IsEmpty

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 44 · prototype

```
bool UE::Trace::FTidPacketTransport::IsEmpty() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971919)

<a id="sym-971935"></a>

## UE::Trace::FTidPacketTransport::DebugBegin

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 45 · prototype

```
void UE::Trace::FTidPacketTransport::DebugBegin()
```

[Разбор связанной реализации](symbols-0972.md#sym-971925)

<a id="sym-971936"></a>

## UE::Trace::FTidPacketTransport::DebugEnd

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 46 · prototype

```
void UE::Trace::FTidPacketTransport::DebugEnd()
```

[Разбор связанной реализации](symbols-0972.md#sym-971926)

<a id="sym-971937"></a>

## UE::Trace::FTidPacketTransport::Update

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 48 · prototype

```
ETransportResult UE::Trace::FTidPacketTransport::Update()
```

[Разбор связанной реализации](symbols-0972.md#sym-971922)

<a id="sym-971938"></a>

## UE::Trace::FTidPacketTransport::GetThreadCount

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 49 · prototype

```
uint32 UE::Trace::FTidPacketTransport::GetThreadCount() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971928)

<a id="sym-971939"></a>

## UE::Trace::FTidPacketTransport::GetThreadStream

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 50 · prototype

```
FStreamReader * UE::Trace::FTidPacketTransport::GetThreadStream(uint32 Index)
```

[Разбор связанной реализации](symbols-0972.md#sym-971929)

<a id="sym-971940"></a>

## UE::Trace::FTidPacketTransport::GetKnownStream

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 51 · prototype

```
FStreamReader * UE::Trace::FTidPacketTransport::GetKnownStream(EThreadStreamIndex KnownThread)
```

[Разбор связанной реализации](symbols-0972.md#sym-971930)

<a id="sym-971941"></a>

## UE::Trace::FTidPacketTransport::GetThreadId

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 52 · prototype

```
uint32 UE::Trace::FTidPacketTransport::GetThreadId(uint32 Index) const
```

[Разбор связанной реализации](symbols-0972.md#sym-971931)

<a id="sym-971942"></a>

## UE::Trace::FTidPacketTransport::GetSyncCount

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 53 · prototype

```
uint32 UE::Trace::FTidPacketTransport::GetSyncCount() const
```

[Разбор связанной реализации](symbols-0972.md#sym-971946)

<a id="sym-971943"></a>

## UE::Trace::FTidPacketTransport::ReadPacket

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 77 · prototype

```
EReadPacketResult UE::Trace::FTidPacketTransport::ReadPacket()
```

[Разбор связанной реализации](symbols-0972.md#sym-971920)

<a id="sym-971944"></a>

## UE::Trace::FTidPacketTransport::FindOrAddThread

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 78 · prototype

```
FThreadStream * UE::Trace::FTidPacketTransport::FindOrAddThread(uint32 ThreadId,bool bAddIfNotFound)
```

[Разбор связанной реализации](symbols-0972.md#sym-971921)

<a id="sym-971945"></a>

## UE::Trace::FTidPacketTransport::DebugUpdate

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 79 · prototype

```
void UE::Trace::FTidPacketTransport::DebugUpdate()
```

[Разбор связанной реализации](symbols-0972.md#sym-971924)

<a id="sym-971946"></a>

## UE::Trace::FTidPacketTransport::GetSyncCount

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 100 · function

```
uint32 UE::Trace::FTidPacketTransport::GetSyncCount() const
```

AST · строки 100–103

```
102 Возвращает Synced
```

<a id="sym-971947"></a>

## UE::Trace::FTidPacketTransportSync::FTidPacketTransportSync

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 112 · function

```
UE::Trace::FTidPacketTransportSync::FTidPacketTransportSync()
```

Выполняет присваивание Synced из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в Synced значение 0
```

<a id="sym-971948"></a>

## UE::Trace::FTidPacketTransportSync::~FTidPacketTransportSync

Source/Developer/TraceAnalysis/Private/Analysis/Transport/TidPacketTransport.h, строка 116 · prototype

```
UE::Trace::FTidPacketTransportSync::~FTidPacketTransportSync()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971949"></a>

## UE::Trace::FTransport::FTransport

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 14 · function

```
UE::Trace::FTransport::FTransport()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-971950"></a>

## UE::Trace::FTransport::~FTransport

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 15 · prototype

```
UE::Trace::FTransport::~FTransport()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-971951"></a>

## UE::Trace::FTransport::SetReader

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 16 · prototype

```
void UE::Trace::FTransport::SetReader(FStreamReader & InReader)
```

[Разбор связанной реализации](symbols-0972.md#sym-971960)

<a id="sym-971952"></a>

## UE::Trace::FTransport::GetReader

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 17 · function

```
FStreamReader * UE::Trace::FTransport::GetReader() const
```

AST · строки 17–17

```
17 Возвращает Reader
```

<a id="sym-971953"></a>

## UE::Trace::FTransport::GetPointer

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 19 · prototype

```
RetType const * UE::Trace::FTransport::GetPointer()
```

[Разбор связанной реализации](symbols-0972.md#sym-971961)

<a id="sym-971954"></a>

## UE::Trace::FTransport::GetPointer

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 21 · prototype

```
RetType const * UE::Trace::FTransport::GetPointer(uint32 BlockSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971962)

<a id="sym-971955"></a>

## UE::Trace::FTransport::Advance

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 22 · prototype

```
void UE::Trace::FTransport::Advance(uint32 BlockSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971963)

<a id="sym-971956"></a>

## UE::Trace::FTransport::IsEmpty

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 23 · function

```
bool UE::Trace::FTransport::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-971957"></a>

## UE::Trace::FTransport::DebugBegin

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 24 · function

```
void UE::Trace::FTransport::DebugBegin()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-971958"></a>

## UE::Trace::FTransport::DebugEnd

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 25 · function

```
void UE::Trace::FTransport::DebugEnd()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-971959"></a>

## UE::Trace::FTransport::GetPointerImpl

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 28 · prototype

```
const uint8 * UE::Trace::FTransport::GetPointerImpl(uint32 BlockSize)
```

[Разбор связанной реализации](symbols-0972.md#sym-971964)

<a id="sym-971960"></a>

## UE::Trace::FTransport::SetReader

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 34 · function

```
void UE::Trace::FTransport::SetReader(FStreamReader & InReader)
```

AST · строки 34–37

```
36 Записывает в Reader значение &InReader
```

<a id="sym-971961"></a>

## UE::Trace::FTransport::GetPointer

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 41 · function

```
RetType const * UE::Trace::FTransport::GetPointer()
```

AST · строки 41–44

```
43 Возвращает GetPointer<RetType>(sizeof(RetType))
```

<a id="sym-971962"></a>

## UE::Trace::FTransport::GetPointer

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 48 · function

```
RetType const * UE::Trace::FTransport::GetPointer(uint32 BlockSize)
```

AST · строки 48–51

```
50 Возвращает (RetType const*)GetPointerImpl(BlockSize)
```

<a id="sym-971963"></a>

## UE::Trace::FTransport::Advance

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 54 · function

```
void UE::Trace::FTransport::Advance(uint32 BlockSize)
```

Передаёт управление Reader->Advance с аргументами BlockSize. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Reader->Advance(BlockSize)
```

<a id="sym-971964"></a>

## UE::Trace::FTransport::GetPointerImpl

Source/Developer/TraceAnalysis/Private/Analysis/Transport/Transport.h, строка 60 · function

```
const uint8 * UE::Trace::FTransport::GetPointerImpl(uint32 BlockSize)
```

Возвращает результат Reader->GetPointer с аргументами BlockSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Reader->GetPointer(BlockSize)
```

<a id="sym-971965"></a>

## UE::Trace::FControlClient::~FControlClient

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 14 · function

```
UE::Trace::FControlClient::~FControlClient()
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Disconnect()
```

<a id="sym-971966"></a>

## UE::Trace::FControlClient::Connect

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 20 · function

```
bool UE::Trace::FControlClient::Connect(const TCHAR * Host,uint16 Port)
```

AST · строки 20–46

```
22 Если (IsConnected())
24   Возвращает false
27 Объявляет — ISocketSubsystem* Sockets = ISocketSubsystem::Get();
28 Если (Sockets == nullptr)
30   Возвращает false
33 Объявляет — TSharedPtr<FInternetAddr> Addr = Sockets->GetAddressFromString(Host);
34 Если (!Addr.IsValid() || !Addr->IsValid())
36   Объявляет — FAddressInfoResult GAIRequest = Sockets->GetAddressInfo(Host, nullptr, EAddressInfoFlags::Default, NAME_None);
37   Если (GAIRequest.ReturnCode != SE_NO_ERROR || GAIRequest.Results.Num() == 0)
39     Возвращает false
42   Записывает в Addr значение GAIRequest.Results[0].Address
44 Вызывает Addr->SetPort(Port)
45 Возвращает Connect(*Addr)
```

<a id="sym-971967"></a>

## UE::Trace::FControlClient::Connect

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 49 · function

```
bool UE::Trace::FControlClient::Connect(const FInternetAddr & Address)
```

AST · строки 49–78

```
51 Если (IsConnected())
53   Возвращает false
56 Объявляет — ISocketSubsystem* Sockets = ISocketSubsystem::Get();
57 Если (Sockets == nullptr)
59   Возвращает false
62 Объявляет — FSocket* ClientSocket = Sockets->CreateSocket(NAME_Stream, TEXT("TraceControlClient"), Address.GetProtocolType());
63 Если (ClientSocket == nullptr)
65   Возвращает false
68 Если (!ClientSocket->Connect(Address))
70   Вызывает Sockets->DestroySocket(ClientSocket)
71   Возвращает false
74 Вызывает ClientSocket->SetLinger()
76 Записывает в Socket значение ClientSocket
77 Возвращает true
```

<a id="sym-971968"></a>

## UE::Trace::FControlClient::Disconnect

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 81 · function

```
void UE::Trace::FControlClient::Disconnect()
```

AST · строки 81–94

```
83 Если (!IsConnected())
85   Завершает вызов без значения
88 Вызывает Socket->Shutdown(ESocketShutdownMode::ReadWrite)
89 Вызывает Socket->Close()
91 Объявляет — ISocketSubsystem& Sockets = *(ISocketSubsystem::Get());
92 Вызывает Sockets.DestroySocket(Socket)
93 Записывает в Socket значение nullptr
```

<a id="sym-971969"></a>

## UE::Trace::FControlClient::IsConnected

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 97 · function

```
bool UE::Trace::FControlClient::IsConnected() const
```

AST · строки 97–100

```
99 Возвращает (Socket != nullptr)
```

<a id="sym-971970"></a>

## UE::Trace::FControlClient::SendSendTo

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 103 · function

```
void UE::Trace::FControlClient::SendSendTo(const TCHAR * Host)
```

AST · строки 103–106

```
105 Вызывает FormatAndSend(TEXT("SendTo %s"), Host)
```

<a id="sym-971971"></a>

## UE::Trace::FControlClient::SendWriteTo

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 109 · function

```
void UE::Trace::FControlClient::SendWriteTo(const TCHAR * Path)
```

AST · строки 109–112

```
111 Вызывает FormatAndSend(TEXT("WriteTo %s"), Path)
```

<a id="sym-971972"></a>

## UE::Trace::FControlClient::SendStop

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 115 · function

```
void UE::Trace::FControlClient::SendStop()
```

AST · строки 115–118

```
117 Вызывает FormatAndSend(TEXT("Stop"))
```

<a id="sym-971973"></a>

## UE::Trace::FControlClient::SendToggleChannel

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 121 · function

```
void UE::Trace::FControlClient::SendToggleChannel(const TCHAR * Channels,bool bState)
```

AST · строки 121–124

```
123 Вызывает FormatAndSend(TEXT("ToggleChannels %s %d"), Channels, bState)
```

<a id="sym-971974"></a>

## UE::Trace::FControlClient::Send

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 127 · function

```
void UE::Trace::FControlClient::Send(const TCHAR * Command)
```

AST · строки 127–131

```
129 Объявляет — int Length = FCString::Strlen(Command);
130 Вызывает Send((const uint8*)TCHAR_TO_ANSI(Command), Length)
```

<a id="sym-971975"></a>

## UE::Trace::FControlClient::FormatAndSend

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 134 · function

```
void UE::Trace::FControlClient::FormatAndSend(const TCHAR * Format,...)
```

AST · строки 134–152

```
136 Если (!IsConnected())
138   Завершает вызов без значения
141 Объявляет — TCHAR Buffer[512];
142 Объявляет — va_list Args;
143 Вызывает va_start(Args, Format)
144 Объявляет — int Length = FCString::GetVarArgs(Buffer, UE_ARRAY_COUNT(Buffer), Format, Args);
145 Если (Length > sizeof(Buffer))
147   Записывает в Length значение sizeof(Buffer)
149 Вызывает va_end(Args)
151 Вызывает Send((const uint8*)TCHAR_TO_ANSI(Buffer), Length)
```

<a id="sym-971976"></a>

## UE::Trace::FControlClient::Send

Source/Developer/TraceAnalysis/Private/ControlClient.cpp, строка 155 · function

```
void UE::Trace::FControlClient::Send(const uint8 * Data,int Length)
```

AST · строки 155–169

```
157 Объявляет — int32 SentBytes = 0;
158 Если (!Socket->Send(Data, Length, SentBytes) || SentBytes != Length)
160   Вызывает Disconnect()
161   Завершает вызов без значения
164 Если (!Socket->Send((const uint8*)"\n", 1, SentBytes) || SentBytes != 1)
166   Вызывает Disconnect()
167   Завершает вызов без значения
```

<a id="sym-971977"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogTraceData)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-971978"></a>

## UE::Trace::FFileDataStream::FFileDataStream

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 28 · function

```
UE::Trace::FFileDataStream::FFileDataStream()
```

AST · строки 28–32

```
29 Инициализирует — : Handle(nullptr) , Remaining(0)
31 Пустое тело функции.
```

<a id="sym-971979"></a>

## UE::Trace::FFileDataStream::~FFileDataStream

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 34 · function

```
UE::Trace::FFileDataStream::~FFileDataStream()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-971980"></a>

## UE::Trace::FFileDataStream::Open

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 38 · function

```
bool UE::Trace::FFileDataStream::Open(const TCHAR * Path,bool bAllowWrite)
```

AST · строки 38–47

```
40 Вызывает Handle.Reset(FPlatformFileManager::Get().GetPlatformFile().OpenRead(Path, bAllowWrite))
41 Если (Handle == nullptr)
43   Возвращает false
45 Записывает в Remaining значение Handle->Size()
46 Возвращает true
```

<a id="sym-971981"></a>

## UE::Trace::FFileDataStream::Read

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 49 · function

```
int32 UE::Trace::FFileDataStream::Read(void * Data,uint32 Size)
```

AST · строки 49–74

```
51 Если (Handle == nullptr)
53   Возвращает -1
56 Если (Remaining <= 0)
58   Возвращает 0
61 Если (Size > Remaining)
63   Записывает в Size значение static_cast<uint32>(Remaining)
65 Обновляет Remaining операцией -= с Size
67 Если (!Handle->Read((uint8*)Data, Size))
69   Вызывает Close()
70   Возвращает -1
73 Возвращает Size
```

<a id="sym-971982"></a>

## UE::Trace::FFileDataStream::Close

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 76 · function

```
void UE::Trace::FFileDataStream::Close()
```

Передаёт управление Handle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Handle.Reset()
```

<a id="sym-971983"></a>

## UE::Trace::FTraceDataStream::FTraceDataStream

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 86 · function

```
UE::Trace::FTraceDataStream::FTraceDataStream(asio::ip::tcp::socket & InSocket)
```

AST · строки 86–91

```
87 Инициализирует — : Socket(MoveTemp(InSocket))
89 Объявляет — asio::socket_base::receive_buffer_size RecvBufferSize(4 << 20);
90 Вызывает Socket.set_option(RecvBufferSize)
```

<a id="sym-971984"></a>

## UE::Trace::FTraceDataStream::~FTraceDataStream

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 93 · function

```
UE::Trace::FTraceDataStream::~FTraceDataStream()
```

Передаёт управление FTraceDataStream::Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FTraceDataStream::Close()
```

<a id="sym-971985"></a>

## UE::Trace::FTraceDataStream::IsOpen

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 98 · function

```
bool UE::Trace::FTraceDataStream::IsOpen() const
```

Возвращает результат Socket.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает Socket.is_open()
```

<a id="sym-971986"></a>

## UE::Trace::FTraceDataStream::Close

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 103 · function

```
void UE::Trace::FTraceDataStream::Close()
```

AST · строки 103–107

```
105 Вызывает Socket.shutdown(asio::ip::tcp::socket::shutdown_receive)
106 Вызывает Socket.close()
```

<a id="sym-971987"></a>

## UE::Trace::FTraceDataStream::Read

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 109 · function

```
int32 UE::Trace::FTraceDataStream::Read(void * Dest,uint32 DestSize)
```

AST · строки 109–147

```
111 Объявляет — auto Handle = Socket.native_handle();
113 Объявляет — fd_set Fds;
114 Вызывает FD_ZERO(&Fds)
115 Вызывает FD_SET(Handle, &Fds)
117 Объявляет — timeval Timeout;
118 Записывает в Timeout.tv_sec значение 1
119 Записывает в Timeout.tv_usec значение 0
121 Цикл с условием — while (true)
123   Объявляет — fd_set ReadFds = Fds;
124   Объявляет — int Ret = select((int)Handle + 1, &ReadFds, 0, 0, &Timeout);
126   Если (Ret < 0)
128     Вызывает Close()
129     Возвращает -1
132   Если (Ret == 0)
134     Переходит к следующей итерации — continue;
137   Объявляет — asio::error_code ErrorCode;
138   Объявляет — size_t BytesRead = Socket.read_some(asio::buffer(Dest, DestSize), ErrorCode);
139   Если (ErrorCode)
141     Вызывает Close()
142     Возвращает -1
145   Возвращает int32(BytesRead)
```

<a id="sym-971988"></a>

## UE::Trace::FDirectSocketContext::FDirectSocketContext

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 159 · function

```
UE::Trace::FDirectSocketContext::FDirectSocketContext()
```

AST · строки 159–162

```
160 Инициализирует — : Context(1) , Acceptor(Context)
162 Пустое тело функции.
```

<a id="sym-971989"></a>

## UE::Trace::FDirectSocketStream::FDirectSocketStream

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 172 · function

```
UE::Trace::FDirectSocketStream::FDirectSocketStream()
```

AST · строки 172–176

```
173 Инициализирует — : ConnectionEvent(FPlatformProcess::GetSynchEventFromPool(false))
175 Записывает в AsioContext значение MakeUnique<FDirectSocketContext>()
```

<a id="sym-971990"></a>

## UE::Trace::FDirectSocketStream::FDirectSocketStream

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 178 · function

```
UE::Trace::FDirectSocketStream::FDirectSocketStream(TUniquePtr<FArchiveFileWriterGeneric> && InFileWriter)
```

AST · строки 178–184

```
179 Инициализирует — : FileWriter(MoveTemp(InFileWriter)), ConnectionEvent(FPlatformProcess::GetSynchEventFromPool(false))
183 Записывает в AsioContext значение MakeUnique<FDirectSocketContext>()
```

<a id="sym-971991"></a>

## UE::Trace::FDirectSocketStream::~FDirectSocketStream

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 186 · function

```
UE::Trace::FDirectSocketStream::~FDirectSocketStream()
```

AST · строки 186–205

```
188 Если (AsioContext)
190   Ветка препроцессора — #if PLATFORM_LINUX
192     Вызывает shutdown(AsioContext->Acceptor.native_handle(), SHUT_RD)
194   Вызывает AsioContext->Acceptor.close()
197 Если (ListeningThread)
199   Вызывает ListeningThread->WaitForCompletion()
200   Вызывает ListeningThread.Reset()
203 Вызывает InternalStream.Reset()
204 Вызывает AsioContext.Reset()
```

<a id="sym-971992"></a>

## UE::Trace::FDirectSocketStream::StartListening

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 207 · function

```
uint16 UE::Trace::FDirectSocketStream::StartListening(uint16 Port)
```

AST · строки 207–231

```
209 Если (Port == 0)
211   Записывает в Port значение DefaultPort
214 Объявляет — int32 Attempts = 0;
215 Цикл с условием — while (!CreateSocket(Port) && Attempts < MaxPortAttempts)
217   Операция — ++Port
218   Операция — ++Attempts
220 Если (Attempts >= MaxPortAttempts)
222   Возвращает 0
227 Записывает в ListeningThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FDirectSocketStreamListener")))
228 Вызывает UE_LOGF(LogTraceData, Log, "Started listening thread for direct trace connection on port %u", Port)
230 Возвращает Port
```

<a id="sym-971993"></a>

## UE::Trace::FDirectSocketStream::CreateSocket

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 233 · function

```
bool UE::Trace::FDirectSocketStream::CreateSocket(uint16 Port)
```

AST · строки 233–276

```
235 Объявляет — using asio::ip::tcp;
237 Объявляет — asio::error_code ErrorCode;
238 Объявляет — tcp::acceptor Acceptor(AsioContext->Context);
240 Ветка препроцессора — #if PLATFORM_WINDOWS
241   Объявляет — DWORD Flags = WSA_FLAG_NO_HANDLE_INHERIT|WSA_FLAG_OVERLAPPED;
242   Объявляет — SOCKET Socket = WSASocketW(AF_INET, SOCK_STREAM, IPPROTO_TCP, nullptr, 0, Flags);
243   Вызывает Acceptor.assign(tcp::v4(), Socket, ErrorCode)
244   Ветка препроцессора — #else
245     Вызывает Acceptor.open(tcp::v4(), ErrorCode)
247 Если (ErrorCode)
249   Вызывает UE_LOGF(LogTraceData, Error, "Failed to open acceptor: '%ls'", ANSI_TO_TCHAR(ErrorCode.message().c_str()))
250   Возвращает false
254 Объявляет — asio::socket_base::reuse_address reuse_option(true);
255 Вызывает Acceptor.set_option(reuse_option)
258 Объявляет — tcp::endpoint Endpoint(tcp::v4(), uint16(Port));
260 Вызывает Acceptor.bind(Endpoint, ErrorCode)
261 Если (ErrorCode)
263   Вызывает UE_LOGF(LogTraceData, Error, "Failed to bind socket on port %u: '%ls'", Port, ANSI_TO_TCHAR(ErrorCode.message().c_str()))
264   Возвращает false
267 Вызывает Acceptor.listen(MaxQueuedConnections, ErrorCode)
268 Если (ErrorCode)
270   Вызывает UE_LOGF(LogTraceData, Error, "Failed to listen on port %u: '%ls'", Port, ANSI_TO_TCHAR(ErrorCode.message().c_str()))
271   Возвращает false
274 Записывает в AsioContext->Acceptor значение MoveTemp(Acceptor)
275 Возвращает true
```

<a id="sym-971994"></a>

## UE::Trace::FDirectSocketStream::Accept

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 278 · function

```
void UE::Trace::FDirectSocketStream::Accept()
```

AST · строки 278–314

```
280 Объявляет — using asio::ip::tcp;
281 Если (!AsioContext.IsValid())
283   Завершает вызов без значения
286 Объявляет — tcp::socket Socket(AsioContext->Context);
287 Объявляет — asio::error_code ErrorCode;
288 Вызывает AsioContext->Acceptor.accept(Socket, ErrorCode)
290 Если (ErrorCode)
292   Если (ErrorCode == asio::error::interrupted)
294     Завершает вызов без значения
296   Вызывает UE_LOGF(LogTraceData, Error, "Failed accept sockets connection, error: %u.", ErrorCode.value())
297   Завершает вызов без значения
300 Ветка препроцессора — #if PLATFORM_WINDOWS
301   Вызывает SetHandleInformation(HANDLE(SOCKET(Socket.native_handle())), HANDLE_FLAG_INHERIT, 0)
305 Объявляет — const auto Address = Socket.remote_endpoint().address();
306 Объявляет — TStringBuilder<16> RemoteAddress;
307 Операция — RemoteAddress << ANSI_TO_TCHAR(Address.to_string().c_str())
308 Вызывает UE_LOGF(LogTraceData, Log, "Accepted direct trace connection from %ls", RemoteAddress.ToString())
311 Вызывает AsioContext->Acceptor.close()
312 Записывает в InternalStream значение MakeUnique<FTraceDataStream>(Socket)
313 Вызывает ConnectionEvent->Trigger()
```

<a id="sym-971995"></a>

## UE::Trace::FDirectSocketStream::BindToExistingConnection

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 316 · function

```
bool UE::Trace::FDirectSocketStream::BindToExistingConnection(FSocket && ExistingConnectedSocket)
```

AST · строки 316–339

```
318 Объявляет — using asio::ip::tcp;
321 Объявляет — UPTRINT NativeSocket = ExistingConnectedSocket.ReleaseNativeSocket();
322 Объявляет — tcp::socket AsioSocket(AsioContext->Context);
325 Объявляет — asio::error_code ErrorCode;
326 Вызывает AsioSocket.assign(tcp::v4(), NativeSocket, ErrorCode)
328 Если (ErrorCode)
330   Вызывает UE_LOGF(LogTraceData, Error, "%s: Failed to bind ASIO socket from FSocket connection, error: %u.", __func__, ErrorCode.value())
331   Возвращает false
335 Записывает в InternalStream значение MakeUnique<FTraceDataStream>(AsioSocket)
336 Вызывает ConnectionEvent->Trigger()
338 Возвращает true
```

<a id="sym-971996"></a>

## UE::Trace::FDirectSocketStream::Run

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 341 · function

```
uint32 UE::Trace::FDirectSocketStream::Run()
```

AST · строки 341–347

```
345 Вызывает Accept()
346 Возвращает 0
```

<a id="sym-971997"></a>

## UE::Trace::FDirectSocketStream::Stop

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 349 · function

```
void UE::Trace::FDirectSocketStream::Stop()
```

AST · строки 349–357

```
351 Если (AsioContext)
355   Вызывает AsioContext->Acceptor.close()
```

<a id="sym-971998"></a>

## UE::Trace::FDirectSocketStream::WaitUntilReady

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 359 · function

```
bool UE::Trace::FDirectSocketStream::WaitUntilReady()
```

Возвращает результат ConnectionEvent->Wait с аргументами 0, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает ConnectionEvent->Wait(0, true)
```

<a id="sym-971999"></a>

## UE::Trace::FDirectSocketStream::Read

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 364 · function

```
int32 UE::Trace::FDirectSocketStream::Read(void * Data,uint32 Size)
```

AST · строки 364–380

```
366 Если (!InternalStream)
369   Возвращает -1
372 Объявляет — const int32 BytesRead = InternalStream->Read(Data, Size);
374 Если (BytesRead > 0 && FileWriter.IsValid() && !FileWriter->IsError())
376   Вызывает FileWriter->Serialize(Data, BytesRead)
379 Возвращает BytesRead
```

<a id="sym-972000"></a>

## UE::Trace::FDirectSocketStream::Close

Source/Developer/TraceAnalysis/Private/DataStream.cpp, строка 382 · function

```
void UE::Trace::FDirectSocketStream::Close()
```

AST · строки 382–394

```
384 Если (InternalStream)
386   Вызывает InternalStream->Close()
389 Если (FileWriter.IsValid())
391   Вызывает FileWriter->Close()
392   Вызывает FileWriter.Reset()
```


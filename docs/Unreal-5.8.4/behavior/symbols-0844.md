# Записи 843001–844000

[По модулям](README.md) · [Предыдущий том](symbols-0843.md) · [Следующий том](symbols-0845.md)

<a id="sym-843001"></a>

## FAvaOutlinerView::CalculateVisibleItemCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 764 · function

```
int32 FAvaOutlinerView::CalculateVisibleItemCount() const
```

AST · строки 764–784

```
766 Объявляет — TArray<FAvaOutlinerItemPtr> RemainingItems = RootVisibleItems;
768 Объявляет — int32 VisibleItemCount = RemainingItems.Num();
770 Цикл с условием — while (RemainingItems.Num() > 0)
772   Объявляет — const FAvaOutlinerItemPtr Item = RemainingItems.Pop();
774   Объявляет — TArray<FAvaOutlinerItemPtr> ChildItems;
775   Вызывает GetChildrenOfItem(Item, ChildItems)
776   Обновляет VisibleItemCount операцией += с ChildItems.Num()
777   Вызывает RemainingItems.Append(MoveTemp(ChildItems))
781 Обновляет VisibleItemCount операцией -= с ReadOnlyItems.Num()
783 Возвращает VisibleItemCount
```

<a id="sym-843002"></a>

## FAvaOutlinerView::SelectItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 786 · function

```
void FAvaOutlinerView::SelectItems(TArray<FAvaOutlinerItemPtr> InItems,EAvaOutlinerItemSelectionFlags InFlags)
```

AST · строки 786–839

```
789 Объявляет — TSet<FAvaOutlinerItemPtr> SeenItems;
790 Вызывает SeenItems.Reserve(InItems.Num())
791 Цикл — for (TArray<FAvaOutlinerItemPtr>::TIterator Iter(InItems); Iter; ++Iter)
793   Если (SeenItems.Contains(*Iter))
795     Вызывает Iter.RemoveCurrent()
797   Иначе
799     Вызывает SeenItems.Add(*Iter)
804 Если (EnumHasAnyFlags(InFlags, EAvaOutlinerItemSelectionFlags::IncludeChildren))
806   Объявляет — TArray<FAvaOutlinerItemPtr> ChildItemsRemaining(InItems);
807   Цикл с условием — while (ChildItemsRemaining.Num() > 0)
809     Если (FAvaOutlinerItemPtr ChildItem = ChildItemsRemaining.Pop())
811       Объявляет — TArray<FAvaOutlinerItemPtr> Children;
812       Вызывает GetChildrenOfItem(ChildItem, Children)
814       Вызывает InItems.Append(Children)
815       Вызывает ChildItemsRemaining.Append(Children)
820 Если (EnumHasAnyFlags(InFlags, EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection))
823   Вызывает SelectedItems.RemoveAll([&SeenItems](const FAvaOutlinerItemPtr& Item) { return SeenItems.Contains(Item); })
827   Объявляет — TArray<FAvaOutlinerItemPtr> Items = MoveTemp(SelectedItems);
828   Вызывает Items.Append(MoveTemp(InItems))
829   Записывает в InItems значение MoveTemp(Items)
832 Если (!InItems.IsEmpty() && EnumHasAnyFlags(InFlags, EAvaOutlinerItemSelectionFlags::ScrollIntoView))
834   Вызывает ScrollItemIntoView(InItems[0])
837 Объявляет — const bool bSignalSelectionChange = EnumHasAnyFlags(InFlags, EAvaOutlinerItemSelectionFlags::SignalSelectionChange);
838 Вызывает SetItemSelectionImpl(MoveTemp(InItems), bSignalSelectionChange)
```

<a id="sym-843003"></a>

## FAvaOutlinerView::SelectItems::__anon53e7f6a90302

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 824 · function

```
FAvaOutlinerView::SelectItems::__anon53e7f6a90302(const FAvaOutlinerItemPtr& Item)
```

Лямбда AST · строки 824–826

```
823 Захват лямбды — [&SeenItems]
825 Возвращает SeenItems.Contains(Item)
```

<a id="sym-843004"></a>

## FAvaOutlinerView::ClearItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 841 · function

```
void FAvaOutlinerView::ClearItemSelection(bool bSignalSelectionChange)
```

Передаёт управление SetItemSelectionImpl с аргументами {}, bSignalSelectionChange. Сам вызов записан как отдельная инструкция.

AST · строки 841–844

```
843 Вызывает SetItemSelectionImpl({}, bSignalSelectionChange)
```

<a id="sym-843005"></a>

## FAvaOutlinerView::SetItemSelectionImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 846 · function

```
void FAvaOutlinerView::SetItemSelectionImpl(TArray<FAvaOutlinerItemPtr> && InItems,bool bSignalSelectionChange)
```

AST · строки 846–870

```
848 Если (ShouldAutoExpandToSelection())
850   Перебор — for (const FAvaOutlinerItemPtr& Item : InItems)
852     Вызывает SetParentItemExpansions(Item, true)
856 Записывает в SelectedItems значение MoveTemp(InItems)
858 Вызывает OutlinerStats->MarkCountTypeDirty(EAvaOutlinerStatCountType::SelectedItemCount)
860 Если (OutlinerWidget.IsValid())
862   Вызывает OutlinerWidget->SetItemSelection(SelectedItems, bSignalSelectionChange)
864 Иначе
864   Если (bSignalSelectionChange)
866     Вызывает NotifyItemSelectionChanged(SelectedItems, nullptr, true)
869 Вызывает Refresh()
```

<a id="sym-843006"></a>

## FAvaOutlinerView::NotifyItemSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 872 · function

```
void FAvaOutlinerView::NotifyItemSelectionChanged(const TArray<FAvaOutlinerItemPtr> & InSelectedItems,const FAvaOutlinerItemPtr & InItem,bool bUpdateModeTools)
```

AST · строки 872–902

```
876 Если (bSyncingItemSelection)
878   Завершает вызов без значения
880 Объявляет — TGuardValue<bool> Guard(bSyncingItemSelection, true);
882 Записывает в SelectedItems значение InSelectedItems
883 Записывает в SortedSelectedItems значение InSelectedItems
884 Записывает в NextSelectedItemIntoView значение -1
886 Вызывает FAvaOutliner::SortItems(SortedSelectedItems)
888 Вызывает OutlinerStats->MarkCountTypeDirty(EAvaOutlinerStatCountType::SelectedItemCount)
891 Если (bRenamingItems && InItem.IsValid() && InItem != CurrentItemRenaming)
893   Записывает в bRequestedRename значение true
896 Объявляет — TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin();
897 Если (bUpdateModeTools && Outliner.IsValid())
899   Вызывает Outliner->SyncModeToolsSelection(SelectedItems)
900   Вызывает Outliner->SelectItems(SelectedItems, EAvaOutlinerItemSelectionFlags::None)
```

<a id="sym-843007"></a>

## FAvaOutlinerView::IsItemReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 904 · function

```
bool FAvaOutlinerView::IsItemReadOnly(const FAvaOutlinerItemPtr & InItem) const
```

AST · строки 904–907

```
906 Возвращает ReadOnlyItems.Contains(InItem)
906 Операция — ;
```

<a id="sym-843008"></a>

## FAvaOutlinerView::CanSelectItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 909 · function

```
bool FAvaOutlinerView::CanSelectItem(const FAvaOutlinerItemPtr & InItem) const
```

AST · строки 909–913

```
911 Объявляет — const bool bIsSelectable = InItem.IsValid() && InItem->IsSelectable();
912 Возвращает bIsSelectable && !IsItemReadOnly(InItem)
```

<a id="sym-843009"></a>

## FAvaOutlinerView::IsItemSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 915 · function

```
bool FAvaOutlinerView::IsItemSelected(const FAvaOutlinerItemPtr & InItem) const
```

Возвращает результат SelectedItems.Contains с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает SelectedItems.Contains(InItem)
```

<a id="sym-843010"></a>

## FAvaOutlinerView::SetParentItemExpansions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 920 · function

```
void FAvaOutlinerView::SetParentItemExpansions(const FAvaOutlinerItemPtr & InItem,bool bIsExpanded)
```

AST · строки 920–945

```
922 Если (!InItem.IsValid())
924   Завершает вызов без значения
927 Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToExpand;
930 Объявляет — FAvaOutlinerItemPtr ParentItem = InItem->GetParent();
931 Цикл с условием — while (ParentItem.IsValid())
933   Если (!ParentItem->CanAutoExpand())
935     Завершает вызов без значения
937   Вызывает ItemsToExpand.Add(ParentItem)
938   Записывает в ParentItem значение ParentItem->GetParent()
941 Перебор — for (const FAvaOutlinerItemPtr& Item : ItemsToExpand)
943   Вызывает SetItemExpansion(Item, bIsExpanded)
```

<a id="sym-843011"></a>

## FAvaOutlinerView::SetItemExpansion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 947 · function

```
void FAvaOutlinerView::SetItemExpansion(const FAvaOutlinerItemPtr & InItem,bool bIsExpanded,bool bInUseFilter)
```

AST · строки 947–965

```
952 Если (!ShouldShowItem(InItem, bInUseFilter, EAvaOutlinerItemViewMode::ItemTree))
954   Завершает вызов без значения
957 Если (OutlinerWidget.IsValid())
959   Вызывает OutlinerWidget->SetItemExpansion(InItem, bIsExpanded)
961 Иначе
963   Вызывает OnItemExpansionChanged(InItem, bIsExpanded)
```

<a id="sym-843012"></a>

## FAvaOutlinerView::SetItemExpansionRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 967 · function

```
void FAvaOutlinerView::SetItemExpansionRecursive(FAvaOutlinerItemPtr InItem,bool bIsExpanded)
```

AST · строки 967–978

```
969 Вызывает SetItemExpansion(InItem, bIsExpanded, false)
971 Перебор — for (const FAvaOutlinerItemPtr& Child : InItem->GetChildren())
973   Если (Child.IsValid())
975     Вызывает SetItemExpansionRecursive(Child, bIsExpanded)
```

<a id="sym-843013"></a>

## FAvaOutlinerView::OnItemExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 980 · function

```
void FAvaOutlinerView::OnItemExpansionChanged(FAvaOutlinerItemPtr InItem,bool bIsExpanded)
```

AST · строки 980–1001

```
982 Объявляет — const EAvaOutlinerItemFlags CurrentFlags = GetViewItemFlags(InItem);
984 Объявляет — EAvaOutlinerItemFlags TargetFlags = CurrentFlags;
986 Если (bIsExpanded)
988   Обновляет TargetFlags операцией |= с EAvaOutlinerItemFlags::Expanded
990 Иначе
992   Обновляет TargetFlags операцией &= с ~EAvaOutlinerItemFlags::Expanded
995 Вызывает SetViewItemFlags(InItem, TargetFlags)
997 Если (CurrentFlags != TargetFlags)
999   Вызывает InItem->OnExpansionChanged().Broadcast(SharedThis(this), bIsExpanded)
```

<a id="sym-843014"></a>

## FAvaOutlinerView::ShouldShowItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1003 · function

```
bool FAvaOutlinerView::ShouldShowItem(const FAvaOutlinerItemPtr & InItem,bool bInUseFilters,EAvaOutlinerItemViewMode InViewMode) const
```

AST · строки 1003–1077

```
1009 Если (!InItem.IsValid() || InItem->IsA<FAvaOutlinerTreeRoot>())
1011   Возвращает false
1014 Если (!InItem->IsAllowedInOutliner() || !InItem->IsViewModeSupported(InViewMode, *this))
1016   Возвращает false
1019 Объявляет — TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin();
1022 Если (!Outliner.IsValid() || Outliner->GetProvider().ShouldHideItem(InItem))
1024   Возвращает false
1027 Если (IsItemTypeHidden(InItem))
1029   Возвращает false
1034 Если (!InItem->IsA<FAvaOutlinerItemProxy>())
1036   Объявляет — FAvaOutlinerItemPtr ItemParent = InItem->GetParent();
1037   Цикл с условием — while (ItemParent.IsValid())
1039     Если (ItemParent->IsA<FAvaOutlinerItemProxy>())
1041       Если (IsItemTypeHidden(ItemParent))
1043         Возвращает false
1046       Выходит из ближайшего цикла или switch — break;
1048     Записывает в ItemParent значение ItemParent->GetParent()
1053 Если (!bInUseFilters)
1055   Возвращает true
1060 Если (!TextFilter->PassesFilter(*InItem))
1062   Возвращает false
1067 Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& ItemFilter : ActiveItemFilters)
1069   Если (ItemFilter.IsValid() && ItemFilter->PassesFilter(*InItem))
1071     Возвращает true
1076 Возвращает ActiveItemFilters.Num() == 0
```

<a id="sym-843015"></a>

## FAvaOutlinerView::GetVisibleChildIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1079 · function

```
int32 FAvaOutlinerView::GetVisibleChildIndex(const FAvaOutlinerItemPtr & InParentItem,const FAvaOutlinerItemPtr & InChildItem) const
```

AST · строки 1079–1088

```
1081 Если (InParentItem.IsValid())
1083   Объявляет — TArray<FAvaOutlinerItemPtr> Children;
1084   Вызывает GetChildrenOfItem(InParentItem, Children)
1085   Возвращает Children.Find(InChildItem)
1087 Возвращает INDEX_NONE
```

<a id="sym-843016"></a>

## FAvaOutlinerView::GetVisibleChildAt

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1090 · function

```
FAvaOutlinerItemPtr FAvaOutlinerView::GetVisibleChildAt(const FAvaOutlinerItemPtr & InParentItem,int32 InChildIndex) const
```

AST · строки 1090–1102

```
1092 Если (InParentItem.IsValid())
1094   Объявляет — TArray<FAvaOutlinerItemPtr> Children;
1095   Вызывает GetChildrenOfItem(InParentItem, Children)
1096   Если (Children.IsValidIndex(InChildIndex))
1098     Возвращает Children[InChildIndex]
1101 Возвращает nullptr
```

<a id="sym-843017"></a>

## FAvaOutlinerView::IsOutlinerLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1104 · function

```
bool FAvaOutlinerView::IsOutlinerLocked() const
```

AST · строки 1104–1107

```
1106 Возвращает OutlinerWeak.IsValid() && OutlinerWeak.Pin()->IsOutlinerLocked()
```

<a id="sym-843018"></a>

## FAvaOutlinerView::EnableItemFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1109 · function

```
void FAvaOutlinerView::EnableItemFilter(const TSharedPtr<IAvaOutlinerItemFilter> & InFilter,const bool bInRefreshOutliner)
```

AST · строки 1109–1117

```
1111 Объявляет — bool bAlreadyInSet = false;
1112 Вызывает ActiveItemFilters.Add(InFilter, &bAlreadyInSet)
1113 Если (bInRefreshOutliner && !bAlreadyInSet)
1115   Вызывает Refresh()
```

<a id="sym-843019"></a>

## FAvaOutlinerView::EnableItemFilterById

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1119 · function

```
void FAvaOutlinerView::EnableItemFilterById(const FName & InFilterId,const bool bInRefreshOutliner)
```

AST · строки 1119–1130

```
1121 Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& CustomItemFilter : GetCustomItemFilters())
1123   Если (CustomItemFilter->GetFilterId() == InFilterId)
1126     Вызывает EnableItemFilter(CustomItemFilter, bInRefreshOutliner)
1127     Завершает вызов без значения
```

<a id="sym-843020"></a>

## FAvaOutlinerView::DisableItemFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1132 · function

```
void FAvaOutlinerView::DisableItemFilter(const TSharedPtr<IAvaOutlinerItemFilter> & InFilter,const bool bInRefreshOutliner)
```

AST · строки 1132–1139

```
1134 Объявляет — const int32 RemoveCount = ActiveItemFilters.Remove(InFilter);
1135 Если (bInRefreshOutliner && RemoveCount > 0)
1137   Вызывает Refresh()
```

<a id="sym-843021"></a>

## FAvaOutlinerView::IsItemFilterEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1141 · function

```
bool FAvaOutlinerView::IsItemFilterEnabled(const TSharedPtr<IAvaOutlinerItemFilter> & InFilter) const
```

Возвращает результат ActiveItemFilters.Contains с аргументами InFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1141–1144

```
1143 Возвращает ActiveItemFilters.Contains(InFilter)
```

<a id="sym-843022"></a>

## FAvaOutlinerView::SetSearchText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1146 · function

```
void FAvaOutlinerView::SetSearchText(const FText & InText)
```

Передаёт управление TextFilter->SetFilterText с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 1146–1149

```
1148 Вызывает TextFilter->SetFilterText(InText)
```

<a id="sym-843023"></a>

## FAvaOutlinerView::GetSearchText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1151 · function

```
FText FAvaOutlinerView::GetSearchText() const
```

AST · строки 1151–1156

```
1153 Возвращает OutlinerWidget.IsValid() ? OutlinerWidget->GetSearchText() : FText::GetEmpty()
```

<a id="sym-843024"></a>

## FAvaOutlinerView::ToggleViewModeSupport

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1158 · function

```
void FAvaOutlinerView::ToggleViewModeSupport(EAvaOutlinerItemViewMode & InOutViewMode,EAvaOutlinerItemViewMode InFlags)
```

AST · строки 1158–1169

```
1160 Если (EnumHasAnyFlags(InOutViewMode, InFlags))
1162   Вызывает EnumRemoveFlags(InOutViewMode, InFlags)
1164 Иначе
1166   Вызывает EnumAddFlags(InOutViewMode, InFlags)
1168 Вызывает RefreshOutliner(false)
```

<a id="sym-843025"></a>

## FAvaOutlinerView::ToggleItemDefaultViewModeSupport

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1171 · function

```
void FAvaOutlinerView::ToggleItemDefaultViewModeSupport(EAvaOutlinerItemViewMode InFlags)
```

Передаёт управление ToggleViewModeSupport с аргументами ItemDefaultViewMode, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1173 Вызывает ToggleViewModeSupport(ItemDefaultViewMode, InFlags)
```

<a id="sym-843026"></a>

## FAvaOutlinerView::ToggleItemProxyViewModeSupport

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1176 · function

```
void FAvaOutlinerView::ToggleItemProxyViewModeSupport(EAvaOutlinerItemViewMode InFlags)
```

Передаёт управление ToggleViewModeSupport с аргументами ItemProxyViewMode, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 1176–1179

```
1178 Вызывает ToggleViewModeSupport(ItemProxyViewMode, InFlags)
```

<a id="sym-843027"></a>

## FAvaOutlinerView::GetViewModeCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1181 · function

```
ECheckBoxState FAvaOutlinerView::GetViewModeCheckState(EAvaOutlinerItemViewMode InViewMode,EAvaOutlinerItemViewMode InFlags) const
```

AST · строки 1181–1196

```
1183 Объявляет — const EAvaOutlinerItemViewMode Result = InViewMode & InFlags;
1185 Если (Result == InFlags)
1187   Возвращает ECheckBoxState::Checked
1190 Если (Result != EAvaOutlinerItemViewMode::None)
1192   Возвращает ECheckBoxState::Undetermined
1195 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-843028"></a>

## FAvaOutlinerView::GetItemDefaultViewModeCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1198 · function

```
ECheckBoxState FAvaOutlinerView::GetItemDefaultViewModeCheckState(EAvaOutlinerItemViewMode InFlags) const
```

Возвращает результат GetViewModeCheckState с аргументами ItemDefaultViewMode, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1201

```
1200 Возвращает GetViewModeCheckState(ItemDefaultViewMode, InFlags)
```

<a id="sym-843029"></a>

## FAvaOutlinerView::GetItemProxyViewModeCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1203 · function

```
ECheckBoxState FAvaOutlinerView::GetItemProxyViewModeCheckState(EAvaOutlinerItemViewMode InFlags) const
```

Возвращает результат GetViewModeCheckState с аргументами ItemProxyViewMode, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает GetViewModeCheckState(ItemProxyViewMode, InFlags)
```

<a id="sym-843030"></a>

## FAvaOutlinerView::ToggleMutedHierarchy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1208 · function

```
void FAvaOutlinerView::ToggleMutedHierarchy()
```

AST · строки 1208–1212

```
1210 Записывает в bUseMutedHierarchy значение !bUseMutedHierarchy
1211 Вызывает Refresh()
```

<a id="sym-843031"></a>

## FAvaOutlinerView::ToggleAutoExpandToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1214 · function

```
void FAvaOutlinerView::ToggleAutoExpandToSelection()
```

AST · строки 1214–1217

```
1216 Записывает в bAutoExpandToSelection значение !bAutoExpandToSelection
```

<a id="sym-843032"></a>

## FAvaOutlinerView::ToggleShowItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1219 · function

```
void FAvaOutlinerView::ToggleShowItemFilters()
```

AST · строки 1219–1223

```
1222 Записывает в bShowItemFilters значение !bShowItemFilters
```

<a id="sym-843033"></a>

## FAvaOutlinerView::SetItemTypeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1225 · function

```
void FAvaOutlinerView::SetItemTypeHidden(FName InItemTypeName,bool bHidden)
```

AST · строки 1225–1239

```
1227 Если (IsItemTypeHidden(InItemTypeName) != bHidden)
1229   Если (bHidden)
1231     Вызывает HiddenItemTypes.Add(InItemTypeName)
1233   Иначе
1235     Вызывает HiddenItemTypes.Remove(InItemTypeName)
1237   Вызывает RequestRefresh()
```

<a id="sym-843034"></a>

## FAvaOutlinerView::ToggleHideItemTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1241 · function

```
void FAvaOutlinerView::ToggleHideItemTypes(FName InItemTypeName)
```

AST · строки 1241–1244

```
1243 Вызывает SetItemTypeHidden(InItemTypeName, !IsItemTypeHidden(InItemTypeName))
```

<a id="sym-843035"></a>

## FAvaOutlinerView::GetToggleHideItemTypesState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1246 · function

```
ECheckBoxState FAvaOutlinerView::GetToggleHideItemTypesState(FName InItemTypeName) const
```

AST · строки 1246–1249

```
1248 Возвращает IsItemTypeHidden(InItemTypeName) ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-843036"></a>

## FAvaOutlinerView::IsItemTypeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1251 · function

```
bool FAvaOutlinerView::IsItemTypeHidden(FName InItemTypeName) const
```

Возвращает результат HiddenItemTypes.Contains с аргументами InItemTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1251–1254

```
1253 Возвращает HiddenItemTypes.Contains(InItemTypeName)
```

<a id="sym-843037"></a>

## FAvaOutlinerView::IsItemTypeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1256 · function

```
bool FAvaOutlinerView::IsItemTypeHidden(const FAvaOutlinerItemPtr & InItem) const
```

AST · строки 1256–1259

```
1258 Возвращает IsItemTypeHidden(InItem->GetTypeId().ToName())
```

<a id="sym-843038"></a>

## FAvaOutlinerView::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1261 · function

```
void FAvaOutlinerView::OnDragEnter(const FDragDropEvent & InDragDropEvent,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 1261–1273

```
1263 Если (!InTargetItem.IsValid() && OutlinerWeak.IsValid())
1265   Объявляет — TSharedRef<FAvaOutlinerItem> TreeRoot = OutlinerWeak.Pin()->GetTreeRoot();
1266   Объявляет — const bool bCanAcceptDrop = TreeRoot->CanAcceptDrop(InDragDropEvent, EItemDropZone::OntoItem).IsSet();
1267   Вызывает SetDragIntoTreeRoot(bCanAcceptDrop)
1269 Иначе
1271   Вызывает SetDragIntoTreeRoot(false)
```

<a id="sym-843039"></a>

## FAvaOutlinerView::OnDragLeave

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1275 · function

```
void FAvaOutlinerView::OnDragLeave(const FDragDropEvent & InDragDropEvent,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 1275–1279

```
1278 Вызывает SetDragIntoTreeRoot(InTargetItem.IsValid())
```

<a id="sym-843040"></a>

## FAvaOutlinerView::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1281 · function

```
FReply FAvaOutlinerView::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 1281–1315

```
1285 Если (!IsOutlinerLocked())
1288   Если (!IsItemSelected(InTargetItem))
1290     Объявляет — const EAvaOutlinerItemSelectionFlags SelectionFlags = InMouseEvent.IsControlDown() ? EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection : EAvaOutlinerItemSelectionFlags::None;
1294     Вызывает SelectItems({ InTargetItem }, SelectionFlags)
1298   Объявляет — TArray<FAvaOutlinerItemPtr> Items = GetViewSelectedItems();
1299   Вызывает Items.RemoveAll([this](FAvaOutlinerItemPtr InItem)->bool { return !CanSelectItem(InItem); })
1304   Если (Items.Num() > 0)
1306     Объявляет — const EAvaOutlinerDragDropActionType ActionType = InMouseEvent.IsAltDown() ? EAvaOutlinerDragDropActionType::Copy : EAvaOutlinerDragDropActionType::Move;
1310     Объявляет — const TSharedRef<FAvaOutlinerItemDragDropOp> DragDropOp = FAvaOutlinerItemDragDropOp::New(Items, SharedThis(this), ActionType);
1311     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
1314 Возвращает FReply::Unhandled()
```

<a id="sym-843041"></a>

## FAvaOutlinerView::OnDragDetected::__anon53e7f6a90402

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1300 · function

```
bool FAvaOutlinerView::OnDragDetected::__anon53e7f6a90402(FAvaOutlinerItemPtr InItem)
```

Лямбда AST · строки 1300–1302

```
1299 Захват лямбды — [this]
1301 Возвращает !CanSelectItem(InItem)
```

<a id="sym-843042"></a>

## FAvaOutlinerView::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1317 · function

```
FReply FAvaOutlinerView::OnDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 1317–1339

```
1319 Вызывает SetDragIntoTreeRoot(false)
1321 Если (InTargetItem.IsValid())
1323   Возвращает InTargetItem->AcceptDrop(InDragDropEvent, InDropZone)
1326 Объявляет — TSharedPtr<FAvaOutlinerItem> TreeRoot;
1328 Если (OutlinerWeak.IsValid())
1330   Записывает в TreeRoot значение OutlinerWeak.Pin()->GetTreeRoot()
1333 Если (TreeRoot.IsValid() && TreeRoot->CanAcceptDrop(InDragDropEvent, EItemDropZone::OntoItem))
1335   Возвращает TreeRoot->AcceptDrop(InDragDropEvent, EItemDropZone::OntoItem)
1338 Возвращает FReply::Unhandled()
```

<a id="sym-843043"></a>

## FAvaOutlinerView::OnCanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1341 · function

```
TOptional<EItemDropZone> FAvaOutlinerView::OnCanDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

AST · строки 1341–1350

```
1345 Если (!IsOutlinerLocked() && InTargetItem.IsValid() && CanSelectItem(InTargetItem))
1347   Возвращает InTargetItem->CanAcceptDrop(InDragDropEvent, InDropZone)
1349 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-843044"></a>

## FAvaOutlinerView::SetDragIntoTreeRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1352 · function

```
void FAvaOutlinerView::SetDragIntoTreeRoot(bool bInIsDraggingIntoTreeRoot)
```

AST · строки 1352–1358

```
1354 Если (OutlinerWidget.IsValid())
1356   Вызывает OutlinerWidget->SetTreeBorderVisibility(bInIsDraggingIntoTreeRoot)
```

<a id="sym-843045"></a>

## FAvaOutlinerView::RenameSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1360 · function

```
void FAvaOutlinerView::RenameSelected()
```

AST · строки 1360–1385

```
1362 Если (TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
1364   Объявляет — TArray<FAvaOutlinerItemPtr> Items = GetViewSelectedItems();
1366   Если (Items.IsEmpty())
1368     Завершает вызов без значения
1372   Вызывает ResetRenaming()
1375   Вызывает Items.RemoveAll([](const FAvaOutlinerItemPtr& InItem) { return !InItem.IsValid() || !InItem->CanRename(); })
1377   Записывает в ItemsRemainingRename значение MoveTemp(Items)
1379   Если (ItemsRemainingRename.Num() > 0)
1381     Вызывает FAvaOutliner::SortItems(ItemsRemainingRename)
1382     Записывает в bRenamingItems значение true
```

<a id="sym-843046"></a>

## FAvaOutlinerView::RenameSelected::__anon53e7f6a90502

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1375 · function

```
FAvaOutlinerView::RenameSelected::__anon53e7f6a90502(const FAvaOutlinerItemPtr& InItem)
```

Лямбда AST · строки 1375–1375

```
1375 Захват лямбды — []
1375 Возвращает !InItem.IsValid() || !InItem->CanRename()
```

<a id="sym-843047"></a>

## FAvaOutlinerView::ResetRenaming

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1387 · function

```
void FAvaOutlinerView::ResetRenaming()
```

AST · строки 1387–1399

```
1389 Если (CurrentItemRenaming.IsValid())
1391   Вызывает CurrentItemRenaming->OnRenameAction().RemoveAll(this)
1392   Вызывает CurrentItemRenaming.Reset()
1395 Если (ItemsRemainingRename.IsEmpty())
1397   Записывает в bRenamingItems значение false
```

<a id="sym-843048"></a>

## FAvaOutlinerView::OnItemRenameAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1401 · function

```
void FAvaOutlinerView::OnItemRenameAction(EAvaOutlinerRenameAction InRenameAction,const TSharedPtr<FAvaOutlinerView> & InOutlinerView)
```

AST · строки 1401–1428

```
1403 Если (InOutlinerView.Get() != this)
1405   Завершает вызов без значения
1408 Выбор ветви — switch (InRenameAction)
1410   Ветка EAvaOutlinerRenameAction::None
1411     Выходит из ближайшего цикла или switch — break;
1413   Ветка EAvaOutlinerRenameAction::Requested
1414     Выходит из ближайшего цикла или switch — break;
1416   Ветка EAvaOutlinerRenameAction::Cancelled
1417     Вызывает ItemsRemainingRename.Reset()
1418     Вызывает ResetRenaming()
1419     Выходит из ближайшего цикла или switch — break;
1421   Ветка EAvaOutlinerRenameAction::Completed
1422     Вызывает ResetRenaming()
1423     Выходит из ближайшего цикла или switch — break;
1425   Ветка default
1426     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-843049"></a>

## FAvaOutlinerView::CanRenameSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1430 · function

```
bool FAvaOutlinerView::CanRenameSelected() const
```

AST · строки 1430–1433

```
1432 Возвращает GetViewSelectedItemCount() > 0
```

<a id="sym-843050"></a>

## FAvaOutlinerView::DeleteSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1435 · function

```
void FAvaOutlinerView::DeleteSelected()
```

AST · строки 1435–1453

```
1437 Если (TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
1439   Объявляет — TArray<FAvaOutlinerItemPtr> Items = GetViewSelectedItems();
1441   Вызывает Items.RemoveAll([](const FAvaOutlinerItemPtr& InItem) { return !InItem.IsValid() || !InItem->CanDelete(); })
1446   Если (Items.IsEmpty())
1448     Завершает вызов без значения
1451   Вызывает Outliner->DeleteItems(Items)
```

<a id="sym-843051"></a>

## FAvaOutlinerView::DeleteSelected::__anon53e7f6a90602

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1442 · function

```
FAvaOutlinerView::DeleteSelected::__anon53e7f6a90602(const FAvaOutlinerItemPtr& InItem)
```

Лямбда AST · строки 1442–1444

```
1441 Захват лямбды — []
1443 Возвращает !InItem.IsValid() || !InItem->CanDelete()
```

<a id="sym-843052"></a>

## FAvaOutlinerView::CanDeleteSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1455 · function

```
bool FAvaOutlinerView::CanDeleteSelected() const
```

AST · строки 1455–1466

```
1457 Перебор — for (const FAvaOutlinerItemPtr& Item : GetViewSelectedItems())
1459   Если (Item && Item->CanDelete())
1461     Возвращает true
1465 Возвращает false
```

<a id="sym-843053"></a>

## FAvaOutlinerView::DuplicateSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1468 · function

```
void FAvaOutlinerView::DuplicateSelected()
```

AST · строки 1468–1474

```
1470 Если (TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
1472   Вызывает Outliner->DuplicateItems(GetViewSelectedItems(), nullptr, TOptional<EItemDropZone>())
```

<a id="sym-843054"></a>

## FAvaOutlinerView::CanDuplicateSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1476 · function

```
bool FAvaOutlinerView::CanDuplicateSelected() const
```

AST · строки 1476–1486

```
1478 Перебор — for (const FAvaOutlinerItemPtr& Item : GetViewSelectedItems())
1480   Если (Item && Item->IsA<FAvaOutlinerActor>())
1482     Возвращает true
1485 Возвращает false
```

<a id="sym-843055"></a>

## FAvaOutlinerView::SelectChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1488 · function

```
void FAvaOutlinerView::SelectChildren(bool bIsRecursive)
```

AST · строки 1488–1510

```
1490 Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToSelect;
1491 Объявляет — TArray<FAvaOutlinerItemPtr> RemainingItems = GetViewSelectedItems();
1493 Цикл с условием — while (RemainingItems.Num() > 0)
1496   Объявляет — const FAvaOutlinerItemPtr ParentItem = RemainingItems.Pop();
1498   Объявляет — TArray<FAvaOutlinerItemPtr> ChildItems;
1499   Вызывает GetChildrenOfItem(ParentItem, ChildItems)
1500   Если (bIsRecursive)
1502     Вызывает RemainingItems.Append(ChildItems)
1504   Вызывает ItemsToSelect.Append(ChildItems)
1507 Вызывает SelectItems(ItemsToSelect , EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection | EAvaOutlinerItemSelectionFlags::SignalSelectionChange)
```

<a id="sym-843056"></a>

## FAvaOutlinerView::CanSelectChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1512 · function

```
bool FAvaOutlinerView::CanSelectChildren() const
```

AST · строки 1512–1515

```
1514 Возвращает GetViewSelectedItemCount() > 0
```

<a id="sym-843057"></a>

## FAvaOutlinerView::SelectParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1517 · function

```
void FAvaOutlinerView::SelectParent()
```

AST · строки 1517–1539

```
1519 Объявляет — TSet<FAvaOutlinerItemPtr> Items(GetViewSelectedItems());
1520 Объявляет — TSet<FAvaOutlinerItemPtr> ParentItemsToSelect;
1521 Вызывает ParentItemsToSelect.Reserve(Items.Num())
1523 Объявляет — FAvaOutlinerItemPtr RootItem = GetRootItem();
1526 Перебор — for (const FAvaOutlinerItemPtr& Item : Items)
1528   Если (Item.IsValid())
1530     Объявляет — FAvaOutlinerItemPtr ParentItem = Item->GetParent();
1531     Если (ParentItem.IsValid() && ParentItem != RootItem && !Items.Contains(ParentItem))
1533       Вызывает ParentItemsToSelect.Add(ParentItem)
1538 Вызывает SortAndSelectItems(ParentItemsToSelect.Array())
```

<a id="sym-843058"></a>

## FAvaOutlinerView::CanSelectParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1541 · function

```
bool FAvaOutlinerView::CanSelectParent() const
```

AST · строки 1541–1544

```
1543 Возвращает GetViewSelectedItemCount() == 1
```

<a id="sym-843059"></a>

## FAvaOutlinerView::SelectFirstChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1546 · function

```
void FAvaOutlinerView::SelectFirstChild()
```

AST · строки 1546–1567

```
1548 Объявляет — TArray<FAvaOutlinerItemPtr> Items = GetViewSelectedItems();
1549 Объявляет — TSet<FAvaOutlinerItemPtr> FirstChildItemsToSelect;
1550 Вызывает FirstChildItemsToSelect.Reserve(Items.Num())
1552 Перебор — for (const FAvaOutlinerItemPtr& Item : Items)
1554   Если (Item.IsValid())
1556     Объявляет — FAvaOutlinerItemPtr FirstChildItem = GetVisibleChildAt(Item, 0);
1559     Если (FirstChildItem.IsValid() && !FirstChildItem->IsA<FAvaOutlinerComponent>())
1561       Вызывает FirstChildItemsToSelect.Add(FirstChildItem)
1566 Вызывает SortAndSelectItems(FirstChildItemsToSelect.Array())
```

<a id="sym-843060"></a>

## FAvaOutlinerView::CanSelectFirstChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1569 · function

```
bool FAvaOutlinerView::CanSelectFirstChild() const
```

AST · строки 1569–1572

```
1571 Возвращает GetViewSelectedItemCount() == 1
```

<a id="sym-843061"></a>

## FAvaOutlinerView::SelectSibling

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1574 · function

```
void FAvaOutlinerView::SelectSibling(int32 InDeltaIndex)
```

AST · строки 1574–1600

```
1576 Объявляет — TArray<FAvaOutlinerItemPtr> Items = GetViewSelectedItems();
1577 Объявляет — TSet<FAvaOutlinerItemPtr> SiblingItemsToSelect;
1578 Вызывает SiblingItemsToSelect.Reserve(Items.Num())
1580 Перебор — for (const FAvaOutlinerItemPtr& Item : Items)
1582   Если (Item.IsValid() && Item->GetParent())
1584     Объявляет — FAvaOutlinerItemPtr ParentItem = Item->GetParent();
1586     Объявляет — const int32 ItemIndex = GetVisibleChildIndex(ParentItem, Item);
1587     Объявляет — const int32 TargetIndex = ItemIndex + InDeltaIndex;
1590     Объявляет — FAvaOutlinerItemPtr SiblingToSelect = GetVisibleChildAt(ParentItem, TargetIndex);
1593     Если (SiblingToSelect.IsValid() && !SiblingToSelect->IsA<FAvaOutlinerComponent>())
1595       Вызывает SiblingItemsToSelect.Add(SiblingToSelect)
1599 Вызывает SortAndSelectItems(SiblingItemsToSelect.Array())
```

<a id="sym-843062"></a>

## FAvaOutlinerView::CanSelectSibling

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1602 · function

```
bool FAvaOutlinerView::CanSelectSibling() const
```

AST · строки 1602–1605

```
1604 Возвращает GetViewSelectedItemCount() == 1
```

<a id="sym-843063"></a>

## FAvaOutlinerView::ExpandAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1607 · function

```
void FAvaOutlinerView::ExpandAll()
```

AST · строки 1607–1613

```
1609 Перебор — for (const FAvaOutlinerItemPtr& Item : RootVisibleItems)
1611   Вызывает SetItemExpansionRecursive(Item, true)
```

<a id="sym-843064"></a>

## FAvaOutlinerView::CanExpandAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1615 · function

```
bool FAvaOutlinerView::CanExpandAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1615–1618

```
1617 Возвращает true
```

<a id="sym-843065"></a>

## FAvaOutlinerView::CollapseAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1620 · function

```
void FAvaOutlinerView::CollapseAll()
```

AST · строки 1620–1626

```
1622 Перебор — for (const FAvaOutlinerItemPtr& Item : RootVisibleItems)
1624   Вызывает SetItemExpansionRecursive(Item, false)
```

<a id="sym-843066"></a>

## FAvaOutlinerView::CanCollapseAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1628 · function

```
bool FAvaOutlinerView::CanCollapseAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1628–1631

```
1630 Возвращает true
```

<a id="sym-843067"></a>

## FAvaOutlinerView::ScrollNextIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1633 · function

```
void FAvaOutlinerView::ScrollNextIntoView()
```

Передаёт управление ScrollDeltaIndexIntoView с аргументами +1. Сам вызов записан как отдельная инструкция.

AST · строки 1633–1636

```
1635 Вызывает ScrollDeltaIndexIntoView(+1)
```

<a id="sym-843068"></a>

## FAvaOutlinerView::ScrollPrevIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1638 · function

```
void FAvaOutlinerView::ScrollPrevIntoView()
```

Передаёт управление ScrollDeltaIndexIntoView с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 1638–1641

```
1640 Вызывает ScrollDeltaIndexIntoView(-1)
```

<a id="sym-843069"></a>

## FAvaOutlinerView::CanScrollNextIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1643 · function

```
bool FAvaOutlinerView::CanScrollNextIntoView() const
```

AST · строки 1643–1646

```
1645 Возвращает GetViewSelectedItemCount() > 0
```

<a id="sym-843070"></a>

## FAvaOutlinerView::ScrollDeltaIndexIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1648 · function

```
void FAvaOutlinerView::ScrollDeltaIndexIntoView(int32 DeltaIndex)
```

AST · строки 1648–1661

```
1650 Объявляет — const int32 SelectedItemCount = SortedSelectedItems.Num();
1651 Если (SortedSelectedItems.Num() > 0)
1653   Объявляет — const int32 TargetIndex = NextSelectedItemIntoView + DeltaIndex;
1654   Записывает в NextSelectedItemIntoView значение TargetIndex % SelectedItemCount
1655   Если (NextSelectedItemIntoView < 0)
1657     Обновляет NextSelectedItemIntoView операцией += с SelectedItemCount
1659   Вызывает ScrollItemIntoView(SortedSelectedItems[NextSelectedItemIntoView])
```

<a id="sym-843071"></a>

## FAvaOutlinerView::ScrollItemIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1663 · function

```
void FAvaOutlinerView::ScrollItemIntoView(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 1663–1674

```
1665 Если (InItem.IsValid())
1667   Вызывает SetParentItemExpansions(InItem, true)
1668   Если (OutlinerWidget.IsValid() && OutlinerWidget->GetTreeView())
1670     Вызывает OutlinerWidget->GetTreeView()->FocusOnItem(InItem)
1671     Вызывает OutlinerWidget->ScrollItemIntoView(InItem)
```

<a id="sym-843072"></a>

## FAvaOutlinerView::SortAndSelectItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1676 · function

```
void FAvaOutlinerView::SortAndSelectItems(TArray<FAvaOutlinerItemPtr> InItemsToSelect)
```

AST · строки 1676–1686

```
1678 Если (!InItemsToSelect.IsEmpty())
1680   Вызывает FAvaOutliner::SortItems(InItemsToSelect)
1682   Вызывает SelectItems(InItemsToSelect , EAvaOutlinerItemSelectionFlags::SignalSelectionChange | EAvaOutlinerItemSelectionFlags::ScrollIntoView)
```

<a id="sym-843073"></a>

## FAvaOutlinerView::PopulateItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1688 · function

```
void FAvaOutlinerView::PopulateItemContextMenu(UToolMenu * InToolMenu)
```

AST · строки 1688–1734

```
1690 Если (!InToolMenu)
1692   Завершает вызов без значения
1695 Объявляет — UAvaOutlinerItemsContext* const ItemsContext = InToolMenu->FindContext<UAvaOutlinerItemsContext>();
1696 Если (!ItemsContext)
1698   Завершает вызов без значения
1703 Объявляет — FToolMenuSection& GenericActionsSection = InToolMenu->AddSection(TEXT("GenericActions"), LOCTEXT("OutlinerGenericActionsHeader", "Generic Actions"));
1705 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
1706 Вызывает GenericActionsSection.AddMenuEntry(GenericCommands.Cut)
1707 Вызывает GenericActionsSection.AddMenuEntry(GenericCommands.Copy)
1708 Вызывает GenericActionsSection.AddMenuEntry(GenericCommands.Paste)
1709 Вызывает GenericActionsSection.AddMenuEntry(GenericCommands.Duplicate)
1710 Вызывает GenericActionsSection.AddMenuEntry(GenericCommands.Delete)
1711 Вызывает GenericActionsSection.AddMenuEntry(GenericCommands.Rename)
1716 Объявляет — FToolMenuSection& OutlinerActionsSection = InToolMenu->AddSection(TEXT("OutlinerActions"), LOCTEXT("OutlinerActionsHeader", "Outliner Actions"));
1718 Объявляет — const FAvaOutlinerCommands& OutlinerCommands = FAvaOutlinerCommands::Get();
1719 Вызывает OutlinerActionsSection.AddMenuEntry(OutlinerCommands.ExpandAll)
1720 Вызывает OutlinerActionsSection.AddMenuEntry(OutlinerCommands.CollapseAll)
1721 Вызывает OutlinerActionsSection.AddMenuEntry(OutlinerCommands.SelectAllChildren)
1722 Вызывает OutlinerActionsSection.AddMenuEntry(OutlinerCommands.SelectImmediateChildren)
1725 Объявляет — const TSharedPtr<IAvaOutliner> Outliner = ItemsContext->GetOutliner();
1726 Если (!Outliner.IsValid())
1728   Завершает вызов без значения
1732 Вызывает Outliner->GetProvider().ExtendOutlinerItemContextMenu(InToolMenu)
1733 Вызывает IAvaOutlinerModule::Get().GetOnExtendOutlinerItemContextMenu().Broadcast(InToolMenu)
```

<a id="sym-843074"></a>

## FAvaOutlinerView::PopulateToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1736 · function

```
void FAvaOutlinerView::PopulateToolBar(UToolMenu * InToolMenu)
```

AST · строки 1736–1787

```
1738 Если (!InToolMenu)
1740   Завершает вызов без значения
1743 Объявляет — UAvaOutlinerViewToolbarContext* const ToolBarContext = InToolMenu->FindContext<UAvaOutlinerViewToolbarContext>();
1744 Если (!ToolBarContext)
1746   Завершает вызов без значения
1749 Если (!ToolBarContext->GetOutlinerView().IsValid())
1751   Завершает вызов без значения
1754 Объявляет — TSharedRef<FAvaOutlinerView> OutlinerView = ToolBarContext->GetOutlinerView().ToSharedRef();
1756 Объявляет — TSharedRef<SWidget> Widget = OutlinerView->GetOutlinerWidget();
1757 Если (Widget == SNullWidget::NullWidget)
1759   Завершает вызов без значения
1762 Объявляет — TSharedRef<SAvaOutliner> OutlinerWidget = StaticCastSharedRef<SAvaOutliner>(Widget);
1764 Объявляет — FToolMenuSection& MainSection = InToolMenu->AddSection(TEXT("Main"));
1767 Объявляет — const FToolMenuEntry ViewOptionsEntry = FToolMenuEntry::InitComboButton("ViewOptions", FUIAction() , FOnGetContent::CreateSP(OutlinerView, &FAvaOutlinerView::CreateOutlinerViewOptionsMenu) , LOCTEXT("ViewOptionsLabel", "View Options") , LOCTEXT("ViewOptionsToolTip", "View Options") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visibility"));
1772 Вызывает MainSection.AddEntry(ViewOptionsEntry)
1775 Объявляет — const FToolMenuEntry SettingsEntry = FToolMenuEntry::InitComboButton("Settings", FUIAction() , FOnGetContent::CreateSP(OutlinerView, &FAvaOutlinerView::CreateOutlinerSettingsMenu) , LOCTEXT("SettingsLabel", "Settings") , LOCTEXT("SettingsToolTip", "Settings") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Settings"));
1780 Вызывает MainSection.AddEntry(SettingsEntry)
1783 Если (TSharedPtr<FAvaOutliner> Outliner = OutlinerView->GetOutliner())
1785   Вызывает Outliner->GetProvider().ExtendOutlinerToolBar(InToolMenu)
```

<a id="sym-843075"></a>

## FAvaOutlinerView::RefreshOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.cpp, строка 1789 · function

```
void FAvaOutlinerView::RefreshOutliner(bool bInImmediateRefresh)
```

AST · строки 1789–1802

```
1791 Если (TSharedPtr<FAvaOutliner> Outliner = GetOutliner())
1793   Если (bInImmediateRefresh)
1795     Вызывает Outliner->Refresh()
1797   Иначе
1799     Вызывает Outliner->RequestRefresh()
```

<a id="sym-843076"></a>

## FAvaOutlinerView::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 36 · prototype

```
FAvaOutlinerView::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-843077"></a>

## FAvaOutlinerView::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 39 · prototype

```
void FAvaOutlinerView::Init(const TSharedRef<FAvaOutliner> & InOutliner,bool bCreateOutlinerWidget)
```

[Разбор связанной реализации](symbols-0843.md#sym-842963)

Комментарий исходника

```
Initializes the Outliner Instance. Only executed once
```

<a id="sym-843078"></a>

## FAvaOutlinerView::CreateColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 42 · prototype

```
void FAvaOutlinerView::CreateColumns()
```

[Разбор связанной реализации](symbols-0843.md#sym-842964)

Комментарий исходника

```
Creates the Base Columns and any other columns gotten via the Module or Provider
```

<a id="sym-843079"></a>

## FAvaOutlinerView::FAvaOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 45 · prototype

```
FAvaOutlinerView::FAvaOutlinerView(FPrivateToken)
```

[Разбор связанной реализации](symbols-0843.md#sym-842959)

<a id="sym-843080"></a>

## FAvaOutlinerView::GetOutlinerToolbarName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 50 · prototype

```
FName FAvaOutlinerView::GetOutlinerToolbarName()
```

[Разбор связанной реализации](symbols-0843.md#sym-842961)

Комментарий исходника

```
Gets the Tool Menu name for the ToolBar in each Outliner View Widget
```

<a id="sym-843081"></a>

## FAvaOutlinerView::GetOutlinerItemContextMenuName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 53 · prototype

```
FName FAvaOutlinerView::GetOutlinerItemContextMenuName()
```

[Разбор связанной реализации](symbols-0843.md#sym-842962)

Комментарий исходника

```
Gets the Tool Menu name for the Item Context Menu
```

<a id="sym-843082"></a>

## FAvaOutlinerView::CreateInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 61 · prototype

```
TSharedRef<FAvaOutlinerView> FAvaOutlinerView::CreateInstance(int32 InOutlinerViewId,const TSharedRef<FAvaOutliner> & InOutliner,bool bCreateOutlinerWidget)
```

[Разбор связанной реализации](symbols-0843.md#sym-842965)

Комментарий исходника

```
Creates an Outliner View Instance and register it to the Outliner
@param InOutlinerViewId the Id assigned to the Instance created
@param InOutliner the Outliner this Instance View belongs to
@param bCreateOutlinerWidget whether to create an SAvaOutliner to this view. Can be false if used for testing
```

<a id="sym-843083"></a>

## FAvaOutlinerView::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 65 · prototype

```
void FAvaOutlinerView::PostLoad()
```

[Разбор связанной реализации](symbols-0843.md#sym-842966)

<a id="sym-843084"></a>

## FAvaOutlinerView::OnOutlinerSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 68 · prototype

```
void FAvaOutlinerView::OnOutlinerSettingsChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0843.md#sym-842967)

Комментарий исходника

```
Called when the UAvaOutlinerSettings has a property change
```

<a id="sym-843085"></a>

## FAvaOutlinerView::UpdateCustomFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 74 · prototype

```
void FAvaOutlinerView::UpdateCustomFilters()
```

[Разбор связанной реализации](symbols-0843.md#sym-842968)

Комментарий исходника

```
Retrieves the latest list of Custom Filters specified in UAvaOutlinerSettings
and recreates the filter instances for these
```

<a id="sym-843086"></a>

## FAvaOutlinerView::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 76 · function

```
FAvaOutlinerView::DECLARE_MULTICAST_DELEGATE(FOnCustomFiltersChanged)
```

Границы Ctags · строки 76–77

```
77 Возвращает OnCustomFiltersChanged
```

<a id="sym-843087"></a>

## FAvaOutlinerView::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 79 · prototype

```
void FAvaOutlinerView::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0843.md#sym-842969)

<a id="sym-843088"></a>

## FAvaOutlinerView::SaveState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 85 · prototype

```
void FAvaOutlinerView::SaveState()
```

[Разбор связанной реализации](symbols-0843.md#sym-842970)

Комментарий исходника

```
Saves the Outliner View Data into the Save State object in FAvaOutliner
@see FAvaOutlinerSaveState::SaveOutlinerViewState
```

<a id="sym-843089"></a>

## FAvaOutlinerView::LoadState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 91 · prototype

```
void FAvaOutlinerView::LoadState()
```

[Разбор связанной реализации](symbols-0843.md#sym-842971)

Комментарий исходника

```
Loads the data found in the FAvaOutliner's SaveState into the respective properties in this View
@see FAvaOutlinerSaveState::LoadOutlinerViewState
```

<a id="sym-843090"></a>

## FAvaOutlinerView::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 93 · prototype

```
void FAvaOutlinerView::BindCommands(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

[Разбор связанной реализации](symbols-0843.md#sym-842972)

<a id="sym-843091"></a>

## FAvaOutlinerView::GetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 95 · prototype

```
TSharedPtr<FUICommandList> FAvaOutlinerView::GetBaseCommandList() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842973)

<a id="sym-843092"></a>

## FAvaOutlinerView::GetViewCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 97 · function

```
TSharedPtr<FUICommandList> FAvaOutlinerView::GetViewCommandList() const
```

AST · строки 97–97

```
97 Возвращает ViewCommandList
```

<a id="sym-843093"></a>

## FAvaOutlinerView::UpdateRecentOutlinerViews

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 100 · prototype

```
void FAvaOutlinerView::UpdateRecentOutlinerViews()
```

[Разбор связанной реализации](symbols-0843.md#sym-842974)

Комментарий исходника

```
Notifies FAvaOutliner so that this view instance becomes the most recent interacted outliner view
```

<a id="sym-843094"></a>

## FAvaOutlinerView::IsMostRecentOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 103 · prototype

```
bool FAvaOutlinerView::IsMostRecentOutlinerView() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842975)

Комментарий исходника

```
Returns whether this view instance is the most recently interacted between the instances in FAvaOutliner
```

<a id="sym-843095"></a>

## FAvaOutlinerView::GetOutlinerViewId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 105 · function

```
int32 FAvaOutlinerView::GetOutlinerViewId() const
```

AST · строки 105–105

```
105 Возвращает OutlinerViewId
```

<a id="sym-843096"></a>

## FAvaOutlinerView::GetOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 107 · function

```
TSharedPtr<FAvaOutliner> FAvaOutlinerView::GetOutliner() const
```

Возвращает результат OutlinerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает OutlinerWeak.Pin()
```

<a id="sym-843097"></a>

## FAvaOutlinerView::GetOutlinerStats

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 109 · function

```
TSharedRef<FAvaOutlinerStats> FAvaOutlinerView::GetOutlinerStats() const
```

AST · строки 109–109

```
109 Возвращает OutlinerStats
```

<a id="sym-843098"></a>

## FAvaOutlinerView::GetOutlinerWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 112 · prototype

```
TSharedRef<SWidget> FAvaOutlinerView::GetOutlinerWidget() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842976)

Комментарий исходника

```
~ Begin IAvaOutlinerView
```

<a id="sym-843099"></a>

## FAvaOutlinerView::GetOwnerOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 113 · prototype

```
TSharedPtr<IAvaOutliner> FAvaOutlinerView::GetOwnerOutliner() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842977)

<a id="sym-843100"></a>

## FAvaOutlinerView::CreateToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 116 · prototype

```
void FAvaOutlinerView::CreateToolbar()
```

[Разбор связанной реализации](symbols-0843.md#sym-842978)

<a id="sym-843101"></a>

## FAvaOutlinerView::CreateItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 118 · prototype

```
TSharedPtr<SWidget> FAvaOutlinerView::CreateItemContextMenu()
```

[Разбор связанной реализации](symbols-0843.md#sym-842979)

<a id="sym-843102"></a>

## FAvaOutlinerView::CreateOutlinerSettingsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 120 · prototype

```
TSharedRef<SWidget> FAvaOutlinerView::CreateOutlinerSettingsMenu()
```

[Разбор связанной реализации](symbols-0843.md#sym-842980)

<a id="sym-843103"></a>

## FAvaOutlinerView::CreateOutlinerViewOptionsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 122 · prototype

```
TSharedRef<SWidget> FAvaOutlinerView::CreateOutlinerViewOptionsMenu()
```

[Разбор связанной реализации](symbols-0843.md#sym-842981)

<a id="sym-843104"></a>

## FAvaOutlinerView::GetColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 125 · function

```
const TMap<FName,TSharedPtr<IAvaOutlinerColumn>> & FAvaOutlinerView::GetColumns() const
```

Границы Ctags · строки 125–125

```
125 Возвращает Columns
```

<a id="sym-843105"></a>

## FAvaOutlinerView::ShouldShowColumnByDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 128 · prototype

```
bool FAvaOutlinerView::ShouldShowColumnByDefault(const TSharedPtr<IAvaOutlinerColumn> & InColumn) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842984)

Комментарий исходника

```
Whether the given column should be shown by default. This is only used at the start when Creating the Columns
```

<a id="sym-843106"></a>

## FAvaOutlinerView::UpdateColumnVisibilityMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 131 · prototype

```
void FAvaOutlinerView::UpdateColumnVisibilityMap()
```

[Разбор связанной реализации](symbols-0843.md#sym-842985)

Комментарий исходника

```
Updates the Cached Column Visibility Map to the latest current state of this View's Widget Columns
```

<a id="sym-843107"></a>

## FAvaOutlinerView::RequestRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 134 · prototype

```
void FAvaOutlinerView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0843.md#sym-842986)

Комментарий исходника

```
Marks the Outliner View to be refreshed on Next Tick
```

<a id="sym-843108"></a>

## FAvaOutlinerView::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 136 · prototype

```
FAvaOutlinerView::DECLARE_MULTICAST_DELEGATE(FOnOutlinerViewRefreshed)
```

Явное объявление · строки 136–136

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOutlinerViewRefreshed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-843109"></a>

## FAvaOutlinerView::GetOnOutlinerViewRefreshed

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 137 · function

```
FOnOutlinerViewRefreshed & FAvaOutlinerView::GetOnOutlinerViewRefreshed()
```

Границы Ctags · строки 137–137

```
137 Возвращает OnOutlinerViewRefreshed
```

<a id="sym-843110"></a>

## FAvaOutlinerView::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 140 · prototype

```
void FAvaOutlinerView::Refresh()
```

[Разбор связанной реализации](symbols-0843.md#sym-842987)

Комментарий исходника

```
Refreshes the Items visible in this View, and refreshes the Outliner Widget if it was created
```

<a id="sym-843111"></a>

## FAvaOutlinerView::SetKeyboardFocus

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 142 · prototype

```
void FAvaOutlinerView::SetKeyboardFocus()
```

[Разбор связанной реализации](symbols-0843.md#sym-842988)

<a id="sym-843112"></a>

## FAvaOutlinerView::UpdateRootVisibleItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 145 · prototype

```
void FAvaOutlinerView::UpdateRootVisibleItems()
```

[Разбор связанной реализации](symbols-0843.md#sym-842989)

Комментарий исходника

```
Refreshes the Items that will be at the Top Level of the Tree (e.g. Actors with no parent item)
```

<a id="sym-843113"></a>

## FAvaOutlinerView::UpdateItemExpansions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 148 · prototype

```
void FAvaOutlinerView::UpdateItemExpansions()
```

[Разбор связанной реализации](symbols-0843.md#sym-842990)

Комментарий исходника

```
Updates the Item Expansions in the Tree Widget based on whether the Items have the Expanded flag or not
```

<a id="sym-843114"></a>

## FAvaOutlinerView::NotifyObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 151 · prototype

```
void FAvaOutlinerView::NotifyObjectsReplaced()
```

[Разбор связанной реализации](symbols-0843.md#sym-842991)

Комментарий исходника

```
Called when Object Replacement has taken place. Used to invalidate the widget for painting
```

<a id="sym-843115"></a>

## FAvaOutlinerView::OnFilterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 154 · prototype

```
void FAvaOutlinerView::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0843.md#sym-842992)

Комментарий исходника

```
Called when the Text Filter has changed and thus needing to refresh to visualize the new filtered items
```

<a id="sym-843116"></a>

## FAvaOutlinerView::GetRootItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 157 · prototype

```
FAvaOutlinerItemPtr FAvaOutlinerView::GetRootItem() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842993)

Комментарий исходника

```
The Root Item of the Tree. Convenience function to get the RootItem from FAvaOutliner
```

<a id="sym-843117"></a>

## FAvaOutlinerView::GetRootVisibleItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 160 · function

```
const TArray<FAvaOutlinerItemPtr> & FAvaOutlinerView::GetRootVisibleItems() const
```

Границы Ctags · строки 160–160

```
160 Возвращает RootVisibleItems
```

<a id="sym-843118"></a>

## FAvaOutlinerView::SetViewItemFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 162 · prototype

```
void FAvaOutlinerView::SetViewItemFlags(const FAvaOutlinerItemPtr & InItem,EAvaOutlinerItemFlags InFlags)
```

[Разбор связанной реализации](symbols-0843.md#sym-842994)

<a id="sym-843119"></a>

## FAvaOutlinerView::GetViewItemFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 164 · prototype

```
EAvaOutlinerItemFlags FAvaOutlinerView::GetViewItemFlags(const FAvaOutlinerItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842995)

<a id="sym-843120"></a>

## FAvaOutlinerView::GetChildrenOfItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 166 · prototype

```
void FAvaOutlinerView::GetChildrenOfItem(FAvaOutlinerItemPtr InItem,TArray<FAvaOutlinerItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842996)

<a id="sym-843121"></a>

## FAvaOutlinerView::GetChildrenOfItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 175 · prototype

```
void FAvaOutlinerView::GetChildrenOfItem(FAvaOutlinerItemPtr InItem,TArray<FAvaOutlinerItemPtr> & OutChildren,EAvaOutlinerItemViewMode InViewMode,const TSet<FAvaOutlinerItemPtr> & InRecursionDisallowedItems) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842997)

Комментарий исходника

```
Gets the Children of a given Item. Can recurse if the immediate child is hidden (the children of these hidden items should still be given the opportunity to show up)
@param InItem the Item to get the children of
@param OutChildren the visible children in the give view mode.
@param InViewMode the view mode(s) that the children should support to be added to OutChildren
@param InRecursionDisallowedItems the items where recursion should not be performed
```

<a id="sym-843122"></a>

## FAvaOutlinerView::GetItemBrushColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 180 · prototype

```
FLinearColor FAvaOutlinerView::GetItemBrushColor(FAvaOutlinerItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0843.md#sym-842998)

<a id="sym-843123"></a>

## FAvaOutlinerView::GetItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 182 · function

```
const TArray<TSharedPtr<IAvaOutlinerItemFilter>> & FAvaOutlinerView::GetItemFilters() const
```

Границы Ctags · строки 182–182

```
182 Возвращает ItemFilters
```

<a id="sym-843124"></a>

## FAvaOutlinerView::GetCustomItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 184 · function

```
const TArray<TSharedPtr<IAvaOutlinerItemFilter>> & FAvaOutlinerView::GetCustomItemFilters() const
```

Границы Ctags · строки 184–184

```
184 Возвращает CustomItemFilters
```

<a id="sym-843125"></a>

## FAvaOutlinerView::GetActiveItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 186 · function

```
const TSet<TSharedPtr<IAvaOutlinerItemFilter>> & FAvaOutlinerView::GetActiveItemFilters() const
```

Границы Ctags · строки 186–186

```
186 Возвращает ActiveItemFilters
```

<a id="sym-843126"></a>

## FAvaOutlinerView::GetTextFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 188 · function

```
TSharedRef<FAvaOutlinerTextFilter> FAvaOutlinerView::GetTextFilter() const
```

AST · строки 188–188

```
188 Возвращает TextFilter
```

<a id="sym-843127"></a>

## FAvaOutlinerView::GetViewSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 191 · prototype

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerView::GetViewSelectedItems() const
```

[Разбор связанной реализации](symbols-0843.md#sym-842999)

Комментарий исходника

```
Gets the Currently Selected Items in the Tree View
```

<a id="sym-843128"></a>

## FAvaOutlinerView::GetViewSelectedItemCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 194 · prototype

```
int32 FAvaOutlinerView::GetViewSelectedItemCount() const
```

[Разбор связанной реализации](symbols-0843.md#sym-843000)

Комментарий исходника

```
Gets the Currently Selected Item Count in the Tree View
```

<a id="sym-843129"></a>

## FAvaOutlinerView::CalculateVisibleItemCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 197 · prototype

```
int32 FAvaOutlinerView::CalculateVisibleItemCount() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843001)

Комментарий исходника

```
Calculates the amount of Items that are visible in this Outliner View
```

<a id="sym-843130"></a>

## FAvaOutlinerView::SelectItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 200 · prototype

```
void FAvaOutlinerView::SelectItems(TArray<FAvaOutlinerItemPtr> InItems,EAvaOutlinerItemSelectionFlags InFlags=EAvaOutlinerItemSelectionFlags::SignalSelectionChange)
```

[Разбор связанной реализации](symbols-0844.md#sym-843002)

Комментарий исходника

```
Selects the Item in this Outliner View
```

<a id="sym-843131"></a>

## FAvaOutlinerView::ClearItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 203 · prototype

```
void FAvaOutlinerView::ClearItemSelection(bool bSignalSelectionChange=true)
```

[Разбор связанной реализации](symbols-0844.md#sym-843004)

Комментарий исходника

```
Clears the currently Selected Items in the Outliner View
```

<a id="sym-843132"></a>

## FAvaOutlinerView::IsSyncingItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 206 · function

```
bool FAvaOutlinerView::IsSyncingItemSelection() const
```

AST · строки 206–206

```
206 Возвращает bSyncingItemSelection
```

<a id="sym-843133"></a>

## FAvaOutlinerView::SetItemSelectionImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 210 · prototype

```
void FAvaOutlinerView::SetItemSelectionImpl(TArray<FAvaOutlinerItemPtr> && InItems,bool bSignalSelectionChange)
```

[Разбор связанной реализации](symbols-0844.md#sym-843005)

Комментарий исходника

```
Sets the Selected Items to be the given Items in this List.
```

<a id="sym-843134"></a>

## FAvaOutlinerView::NotifyItemSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 215 · prototype

```
void FAvaOutlinerView::NotifyItemSelectionChanged(const TArray<FAvaOutlinerItemPtr> & InSelectedItems,const FAvaOutlinerItemPtr & InItem,bool bUpdateModeTools)
```

[Разбор связанной реализации](symbols-0844.md#sym-843006)

Комментарий исходника

```
Called when Item selection has changed. This can be called by the OutlinerWidget or by the View itself if there's no OutlinerWidget
```

<a id="sym-843135"></a>

## FAvaOutlinerView::IsItemReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 220 · prototype

```
bool FAvaOutlinerView::IsItemReadOnly(const FAvaOutlinerItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843007)

Комментарий исходника

```
Whether the given Item is explicitly marked as Read-only in the Outliner
```

<a id="sym-843136"></a>

## FAvaOutlinerView::CanSelectItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 223 · prototype

```
bool FAvaOutlinerView::CanSelectItem(const FAvaOutlinerItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843008)

Комментарий исходника

```
Whether the given Item can be selected in this Outliner View / Widget
```

<a id="sym-843137"></a>

## FAvaOutlinerView::IsItemSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 226 · prototype

```
bool FAvaOutlinerView::IsItemSelected(const FAvaOutlinerItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843009)

Комментарий исходника

```
Whether the current item is selected in this Outliner View / Widget
```

<a id="sym-843138"></a>

## FAvaOutlinerView::SetParentItemExpansions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 229 · prototype

```
void FAvaOutlinerView::SetParentItemExpansions(const FAvaOutlinerItemPtr & InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0844.md#sym-843010)

Комментарий исходника

```
Change the expansion state of the parents (recursively) of the given item
```

<a id="sym-843139"></a>

## FAvaOutlinerView::SetItemExpansion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 232 · prototype

```
void FAvaOutlinerView::SetItemExpansion(const FAvaOutlinerItemPtr & InItem,bool bIsExpanded,bool bInUseFilter=true)
```

[Разбор связанной реализации](symbols-0844.md#sym-843011)

Комментарий исходника

```
Expands / Collapses the given Item
```

<a id="sym-843140"></a>

## FAvaOutlinerView::SetItemExpansionRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 235 · prototype

```
void FAvaOutlinerView::SetItemExpansionRecursive(FAvaOutlinerItemPtr InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0844.md#sym-843012)

Комментарий исходника

```
Expands / Collapses the given Item and its children recursively
```

<a id="sym-843141"></a>

## FAvaOutlinerView::OnItemExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 238 · prototype

```
void FAvaOutlinerView::OnItemExpansionChanged(FAvaOutlinerItemPtr InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0844.md#sym-843013)

Комментарий исходника

```
Called when the given item's expansion state (expanded/collapsed) has changed
```

<a id="sym-843142"></a>

## FAvaOutlinerView::ShouldShowItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 241 · prototype

```
bool FAvaOutlinerView::ShouldShowItem(const FAvaOutlinerItemPtr & InItem,bool bInUseFilters,EAvaOutlinerItemViewMode InViewMode) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843014)

Комментарий исходника

```
Return whether the given item should be visible in this Outliner Instance
```

<a id="sym-843143"></a>

## FAvaOutlinerView::GetVisibleChildIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 244 · prototype

```
int32 FAvaOutlinerView::GetVisibleChildIndex(const FAvaOutlinerItemPtr & InParentItem,const FAvaOutlinerItemPtr & InChildItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843015)

Комментарий исходника

```
Returns the Index of the Child from the Parent's Children Visible List (Visible List can vary between Outliner Instances)
```

<a id="sym-843144"></a>

## FAvaOutlinerView::GetVisibleChildAt

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 247 · prototype

```
FAvaOutlinerItemPtr FAvaOutlinerView::GetVisibleChildAt(const FAvaOutlinerItemPtr & InParentItem,int32 InChildIndex) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843016)

Комментарий исходника

```
Returns the Child from the Parent's Children Visible List at the given Index (Visible List can vary between Outliner Instances)
```

<a id="sym-843145"></a>

## FAvaOutlinerView::IsOutlinerLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 250 · prototype

```
bool FAvaOutlinerView::IsOutlinerLocked() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843017)

Комментарий исходника

```
Returns whether the Outliner is Locked. See FAvaOutliner::IsOutlinerLocked
```

<a id="sym-843146"></a>

## FAvaOutlinerView::EnableItemFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 257 · prototype

```
void FAvaOutlinerView::EnableItemFilter(const TSharedPtr<IAvaOutlinerItemFilter> & InFilter,const bool bInRefreshOutliner=true)
```

[Разбор связанной реализации](symbols-0844.md#sym-843018)

Комментарий исходника

```
Activate the given Item Filter
@param InFilter the filter to activate
@param bInRefreshOutliner whether to refresh this view if the filter was added. false recommended if doing operations in bulk
```

<a id="sym-843147"></a>

## FAvaOutlinerView::EnableItemFilterById

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 264 · prototype

```
void FAvaOutlinerView::EnableItemFilterById(const FName & InFilterId,const bool bInRefreshOutliner=true)
```

[Разбор связанной реализации](symbols-0844.md#sym-843019)

Комментарий исходника

```
Activate the Item Filter with the given ID
@param InFilterId the filter id associated with the Filter to activate
@param bInRefreshOutliner whether to refresh this view if the filter was added. false recommended if doing operations in bulk
```

<a id="sym-843148"></a>

## FAvaOutlinerView::DisableItemFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 271 · prototype

```
void FAvaOutlinerView::DisableItemFilter(const TSharedPtr<IAvaOutlinerItemFilter> & InFilter,const bool bInRefreshOutliner=true)
```

[Разбор связанной реализации](symbols-0844.md#sym-843020)

Комментарий исходника

```
Deactivates the given Item Filter
@param InFilter the filter to remove from the active filter list
@param bInRefreshOutliner whether to refresh this view if the filter was removed. false recommended if doing operations in bulk
```

<a id="sym-843149"></a>

## FAvaOutlinerView::IsItemFilterEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 274 · prototype

```
bool FAvaOutlinerView::IsItemFilterEnabled(const TSharedPtr<IAvaOutlinerItemFilter> & InFilter) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843021)

Комментарий исходника

```
Whether the given Filter is in the Active Filter List
```

<a id="sym-843150"></a>

## FAvaOutlinerView::SetSearchText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 277 · prototype

```
void FAvaOutlinerView::SetSearchText(const FText & InText)
```

[Разбор связанной реализации](symbols-0844.md#sym-843022)

Комментарий исходника

```
Sets the Filter Text
```

<a id="sym-843151"></a>

## FAvaOutlinerView::GetSearchText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 280 · prototype

```
FText FAvaOutlinerView::GetSearchText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843023)

Комментарий исходника

```
Gets the Current Filter Text
```

<a id="sym-843152"></a>

## FAvaOutlinerView::GetItemDefaultViewMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 282 · function

```
EAvaOutlinerItemViewMode FAvaOutlinerView::GetItemDefaultViewMode() const
```

AST · строки 282–282

```
282 Возвращает ItemDefaultViewMode
```

<a id="sym-843153"></a>

## FAvaOutlinerView::GetItemProxyViewMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 283 · function

```
EAvaOutlinerItemViewMode FAvaOutlinerView::GetItemProxyViewMode() const
```

AST · строки 283–283

```
283 Возвращает ItemProxyViewMode
```

<a id="sym-843154"></a>

## FAvaOutlinerView::ToggleViewModeSupport

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 285 · prototype

```
void FAvaOutlinerView::ToggleViewModeSupport(EAvaOutlinerItemViewMode & InOutViewMode,EAvaOutlinerItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0844.md#sym-843024)

<a id="sym-843155"></a>

## FAvaOutlinerView::ToggleItemDefaultViewModeSupport

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 286 · prototype

```
void FAvaOutlinerView::ToggleItemDefaultViewModeSupport(EAvaOutlinerItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0844.md#sym-843025)

<a id="sym-843156"></a>

## FAvaOutlinerView::ToggleItemProxyViewModeSupport

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 287 · prototype

```
void FAvaOutlinerView::ToggleItemProxyViewModeSupport(EAvaOutlinerItemViewMode InFlags)
```

[Разбор связанной реализации](symbols-0844.md#sym-843026)

<a id="sym-843157"></a>

## FAvaOutlinerView::GetViewModeCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 289 · prototype

```
ECheckBoxState FAvaOutlinerView::GetViewModeCheckState(EAvaOutlinerItemViewMode InViewMode,EAvaOutlinerItemViewMode InFlags) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843027)

<a id="sym-843158"></a>

## FAvaOutlinerView::GetItemDefaultViewModeCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 290 · prototype

```
ECheckBoxState FAvaOutlinerView::GetItemDefaultViewModeCheckState(EAvaOutlinerItemViewMode InFlags) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843028)

<a id="sym-843159"></a>

## FAvaOutlinerView::GetItemProxyViewModeCheckState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 291 · prototype

```
ECheckBoxState FAvaOutlinerView::GetItemProxyViewModeCheckState(EAvaOutlinerItemViewMode InFlags) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843029)

<a id="sym-843160"></a>

## FAvaOutlinerView::ToggleMutedHierarchy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 297 · prototype

```
void FAvaOutlinerView::ToggleMutedHierarchy()
```

[Разбор связанной реализации](symbols-0844.md#sym-843030)

Комментарий исходника

```
Action to turn Muted Hierarchy on or off
@see bUseMutedHierarchy
```

<a id="sym-843161"></a>

## FAvaOutlinerView::CanToggleMutedHierarchy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 298 · function

```
bool FAvaOutlinerView::CanToggleMutedHierarchy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 298–298

```
298 Возвращает true
```

<a id="sym-843162"></a>

## FAvaOutlinerView::IsMutedHierarchyActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 299 · function

```
bool FAvaOutlinerView::IsMutedHierarchyActive() const
```

AST · строки 299–299

```
299 Возвращает bUseMutedHierarchy
```

<a id="sym-843163"></a>

## FAvaOutlinerView::ToggleAutoExpandToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 305 · prototype

```
void FAvaOutlinerView::ToggleAutoExpandToSelection()
```

[Разбор связанной реализации](symbols-0844.md#sym-843031)

Комментарий исходника

```
Action to turn Auto Expand to Selection on or off
@see bAutoExpandToSelection
```

<a id="sym-843164"></a>

## FAvaOutlinerView::CanToggleAutoExpandToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 306 · function

```
bool FAvaOutlinerView::CanToggleAutoExpandToSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 306–306

```
306 Возвращает true
```

<a id="sym-843165"></a>

## FAvaOutlinerView::ShouldAutoExpandToSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 307 · function

```
bool FAvaOutlinerView::ShouldAutoExpandToSelection() const
```

AST · строки 307–307

```
307 Возвращает bAutoExpandToSelection
```

<a id="sym-843166"></a>

## FAvaOutlinerView::ToggleShowItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 309 · prototype

```
void FAvaOutlinerView::ToggleShowItemFilters()
```

[Разбор связанной реализации](symbols-0844.md#sym-843032)

<a id="sym-843167"></a>

## FAvaOutlinerView::CanToggleShowItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 310 · function

```
bool FAvaOutlinerView::CanToggleShowItemFilters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 310–310

```
310 Возвращает true
```

<a id="sym-843168"></a>

## FAvaOutlinerView::ShouldShowItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 311 · function

```
bool FAvaOutlinerView::ShouldShowItemFilters() const
```

AST · строки 311–311

```
311 Возвращает bShowItemFilters
```

<a id="sym-843169"></a>

## FAvaOutlinerView::SetItemTypeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 314 · prototype

```
void FAvaOutlinerView::SetItemTypeHidden(FName InItemTypeName,bool bHidden)
```

[Разбор связанной реализации](symbols-0844.md#sym-843033)

Комментарий исходника

```
Sets whether the given item type should be hidden or not
```

<a id="sym-843170"></a>

## FAvaOutlinerView::ToggleHideItemTypes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 317 · prototype

```
void FAvaOutlinerView::ToggleHideItemTypes(FName InItemTypeName)
```

[Разбор связанной реализации](symbols-0844.md#sym-843034)

Комментарий исходника

```
Toggles the given Item Types to Hide/Show
```

<a id="sym-843171"></a>

## FAvaOutlinerView::GetToggleHideItemTypesState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 318 · prototype

```
ECheckBoxState FAvaOutlinerView::GetToggleHideItemTypesState(FName InItemTypeName) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843035)

<a id="sym-843172"></a>

## FAvaOutlinerView::HideItemType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 322 · function

```
void FAvaOutlinerView::HideItemType()
```

AST · строки 322–325

```
324 Вызывает SetItemTypeHidden(TAvaType<InItemType>::GetTypeId().ToName(), true)
```

<a id="sym-843173"></a>

## FAvaOutlinerView::ExposeItemType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 329 · function

```
void FAvaOutlinerView::ExposeItemType()
```

AST · строки 329–332

```
331 Вызывает SetItemTypeHidden(TAvaType<InItemType>::GetTypeId().ToName(), false)
```

<a id="sym-843174"></a>

## FAvaOutlinerView::IsItemTypeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 335 · prototype

```
bool FAvaOutlinerView::IsItemTypeHidden(FName InItemTypeName) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843036)

Комментарий исходника

```
Whether the given Outliner Item Type is currently hidden in this Outliner View
```

<a id="sym-843175"></a>

## FAvaOutlinerView::IsItemTypeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 336 · prototype

```
bool FAvaOutlinerView::IsItemTypeHidden(const FAvaOutlinerItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843037)

<a id="sym-843176"></a>

## FAvaOutlinerView::IsItemTypeHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 339 · function

```
bool FAvaOutlinerView::IsItemTypeHidden() const
```

AST · строки 339–342

```
341 Возвращает IsItemTypeHidden(InItemType::GetStaticTypeName())
```

<a id="sym-843177"></a>

## FAvaOutlinerView::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 345 · prototype

```
void FAvaOutlinerView::OnDragEnter(const FDragDropEvent & InDragDropEvent,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843038)

Комментарий исходника

```
Called when a Drag enters the Outliner Widgets for the given Item (if null, treat as root)
```

<a id="sym-843178"></a>

## FAvaOutlinerView::OnDragLeave

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 348 · prototype

```
void FAvaOutlinerView::OnDragLeave(const FDragDropEvent & InDragDropEvent,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843039)

Комментарий исходника

```
Called when a Drag leaves the Outliner Widgets for the given Item (if null, treat as root)
```

<a id="sym-843179"></a>

## FAvaOutlinerView::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 351 · prototype

```
FReply FAvaOutlinerView::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843040)

Комментарий исходника

```
Called a Drag is attempted for the selected items in view
```

<a id="sym-843180"></a>

## FAvaOutlinerView::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 354 · prototype

```
FReply FAvaOutlinerView::OnDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843042)

Комментарий исходника

```
Processes the Drag and Drop for the given Item if valid, else it will process it for the Root Item
```

<a id="sym-843181"></a>

## FAvaOutlinerView::OnCanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 357 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerView::OnCanDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843043)

Комментарий исходника

```
Determines whether the Drag and Drop can be processed by the given item
```

<a id="sym-843182"></a>

## FAvaOutlinerView::SetDragIntoTreeRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 362 · prototype

```
void FAvaOutlinerView::SetDragIntoTreeRoot(bool bInIsDraggingIntoTreeRoot)
```

[Разбор связанной реализации](symbols-0844.md#sym-843044)

Комментарий исходника

```
Called when there's a Drag being started/ended to the Outliner Widget as a whole (i.e. root) and not an individual item
```

<a id="sym-843183"></a>

## FAvaOutlinerView::RenameSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 364 · prototype

```
void FAvaOutlinerView::RenameSelected()
```

[Разбор связанной реализации](symbols-0844.md#sym-843045)

<a id="sym-843184"></a>

## FAvaOutlinerView::ResetRenaming

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 365 · prototype

```
void FAvaOutlinerView::ResetRenaming()
```

[Разбор связанной реализации](symbols-0844.md#sym-843047)

<a id="sym-843185"></a>

## FAvaOutlinerView::OnItemRenameAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 366 · prototype

```
void FAvaOutlinerView::OnItemRenameAction(EAvaOutlinerRenameAction InRenameAction,const TSharedPtr<FAvaOutlinerView> & InOutlinerView)
```

[Разбор связанной реализации](symbols-0844.md#sym-843048)

<a id="sym-843186"></a>

## FAvaOutlinerView::CanRenameSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 367 · prototype

```
bool FAvaOutlinerView::CanRenameSelected() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843049)

<a id="sym-843187"></a>

## FAvaOutlinerView::DeleteSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 369 · prototype

```
void FAvaOutlinerView::DeleteSelected()
```

[Разбор связанной реализации](symbols-0844.md#sym-843050)

<a id="sym-843188"></a>

## FAvaOutlinerView::CanDeleteSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 370 · prototype

```
bool FAvaOutlinerView::CanDeleteSelected() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843052)

<a id="sym-843189"></a>

## FAvaOutlinerView::DuplicateSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 372 · prototype

```
void FAvaOutlinerView::DuplicateSelected()
```

[Разбор связанной реализации](symbols-0844.md#sym-843053)

<a id="sym-843190"></a>

## FAvaOutlinerView::CanDuplicateSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 373 · prototype

```
bool FAvaOutlinerView::CanDuplicateSelected() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843054)

<a id="sym-843191"></a>

## FAvaOutlinerView::SelectChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 375 · prototype

```
void FAvaOutlinerView::SelectChildren(bool bIsRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843055)

<a id="sym-843192"></a>

## FAvaOutlinerView::CanSelectChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 376 · prototype

```
bool FAvaOutlinerView::CanSelectChildren() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843056)

<a id="sym-843193"></a>

## FAvaOutlinerView::SelectParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 378 · prototype

```
void FAvaOutlinerView::SelectParent()
```

[Разбор связанной реализации](symbols-0844.md#sym-843057)

<a id="sym-843194"></a>

## FAvaOutlinerView::CanSelectParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 379 · prototype

```
bool FAvaOutlinerView::CanSelectParent() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843058)

<a id="sym-843195"></a>

## FAvaOutlinerView::SelectFirstChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 381 · prototype

```
void FAvaOutlinerView::SelectFirstChild()
```

[Разбор связанной реализации](symbols-0844.md#sym-843059)

<a id="sym-843196"></a>

## FAvaOutlinerView::CanSelectFirstChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 382 · prototype

```
bool FAvaOutlinerView::CanSelectFirstChild() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843060)

<a id="sym-843197"></a>

## FAvaOutlinerView::SelectSibling

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 384 · prototype

```
void FAvaOutlinerView::SelectSibling(int32 InDeltaIndex)
```

[Разбор связанной реализации](symbols-0844.md#sym-843061)

<a id="sym-843198"></a>

## FAvaOutlinerView::CanSelectSibling

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 385 · prototype

```
bool FAvaOutlinerView::CanSelectSibling() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843062)

<a id="sym-843199"></a>

## FAvaOutlinerView::ExpandAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 387 · prototype

```
void FAvaOutlinerView::ExpandAll()
```

[Разбор связанной реализации](symbols-0844.md#sym-843063)

<a id="sym-843200"></a>

## FAvaOutlinerView::CanExpandAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 388 · prototype

```
bool FAvaOutlinerView::CanExpandAll() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843064)

<a id="sym-843201"></a>

## FAvaOutlinerView::CollapseAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 390 · prototype

```
void FAvaOutlinerView::CollapseAll()
```

[Разбор связанной реализации](symbols-0844.md#sym-843065)

<a id="sym-843202"></a>

## FAvaOutlinerView::CanCollapseAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 391 · prototype

```
bool FAvaOutlinerView::CanCollapseAll() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843066)

<a id="sym-843203"></a>

## FAvaOutlinerView::ScrollNextIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 393 · prototype

```
void FAvaOutlinerView::ScrollNextIntoView()
```

[Разбор связанной реализации](symbols-0844.md#sym-843067)

<a id="sym-843204"></a>

## FAvaOutlinerView::ScrollPrevIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 394 · prototype

```
void FAvaOutlinerView::ScrollPrevIntoView()
```

[Разбор связанной реализации](symbols-0844.md#sym-843068)

<a id="sym-843205"></a>

## FAvaOutlinerView::CanScrollNextIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 395 · prototype

```
bool FAvaOutlinerView::CanScrollNextIntoView() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843069)

<a id="sym-843206"></a>

## FAvaOutlinerView::ScrollDeltaIndexIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 396 · prototype

```
void FAvaOutlinerView::ScrollDeltaIndexIntoView(int32 DeltaIndex)
```

[Разбор связанной реализации](symbols-0844.md#sym-843070)

<a id="sym-843207"></a>

## FAvaOutlinerView::ScrollItemIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 397 · prototype

```
void FAvaOutlinerView::ScrollItemIntoView(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843071)

<a id="sym-843208"></a>

## FAvaOutlinerView::SortAndSelectItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 400 · prototype

```
void FAvaOutlinerView::SortAndSelectItems(TArray<FAvaOutlinerItemPtr> InItemsToSelect)
```

[Разбор связанной реализации](symbols-0844.md#sym-843072)

Комментарий исходника

```
Sorts the given Items in the user-defined order and selects them, and if the Widget is valid focusing to the item in the Widget
```

<a id="sym-843209"></a>

## FAvaOutlinerView::PopulateItemContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 404 · prototype

```
void FAvaOutlinerView::PopulateItemContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0844.md#sym-843073)

Комментарий исходника

```
Static Function to Populate the Outliner Item Context Menu. The Outliner View and Context Items are gotten via UAvaOutlinerItemsContext
```

<a id="sym-843210"></a>

## FAvaOutlinerView::PopulateToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 407 · prototype

```
void FAvaOutlinerView::PopulateToolBar(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0844.md#sym-843074)

Комментарий исходника

```
Static Function to Populate the Outliner Main Toolbar. The Outliner View is gotten via UAvaOutlinerToolbarContext
```

<a id="sym-843211"></a>

## FAvaOutlinerView::RefreshOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/AvaOutlinerView.h, строка 410 · prototype

```
void FAvaOutlinerView::RefreshOutliner(bool bInImmediateRefresh)
```

[Разбор связанной реализации](symbols-0844.md#sym-843075)

Комментарий исходника

```
Triggers a Refresh on the FAvaOutliner
```

<a id="sym-843212"></a>

## FAvaOutlinerExporter::FAvaOutlinerExporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerExporter.cpp, строка 14 · function

```
FAvaOutlinerExporter::FAvaOutlinerExporter(const TSharedRef<FAvaOutliner> & InAvaOutliner)
```

AST · строки 14–17

```
15 Инициализирует — : AvaOutlinerWeak(InAvaOutliner)
16 Пустое тело функции.
```

<a id="sym-843213"></a>

## FAvaOutlinerExporter::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerExporter.cpp, строка 19 · function

```
void FAvaOutlinerExporter::ExportText(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

AST · строки 19–38

```
21 Объявляет — UAvaOutlinerClipboardData* const ClipboardData = CreateClipboardData(InCopiedActors);
22 Если (!ensureAlways(ClipboardData))
24   Завершает вызов без значения
27 Объявляет — FExportObjectInnerContext ExportContext;
29 Объявляет — constexpr const TCHAR* Filetype = TEXT("copy");
30 Объявляет — constexpr uint32 PortFlags = PPF_DeepCompareInstances | PPF_ExportsNotFullyQualified;
31 Объявляет — constexpr int32 IndentLevel = 0;
33 Объявляет — FStringOutputDevice Ar;
34 Вызывает Ar.Logf(TEXT("%sBegin Outliner\r\n"), FCString::Spc(IndentLevel))
35 Вызывает UExporter::ExportToOutputDevice(&ExportContext, ClipboardData, nullptr, Ar, Filetype, IndentLevel + 3, PortFlags)
36 Вызывает Ar.Logf(TEXT("%sEnd Outliner\r\n"), FCString::Spc(IndentLevel))
37 Обновляет InOutCopiedData операцией += с Ar
```

<a id="sym-843214"></a>

## FAvaOutlinerExporter::CreateClipboardData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerExporter.cpp, строка 40 · function

```
UAvaOutlinerClipboardData * FAvaOutlinerExporter::CreateClipboardData(TConstArrayView<AActor * > InCopiedActors)
```

AST · строки 40–92

```
42 Объявляет — TSharedPtr<FAvaOutliner> AvaOutliner = AvaOutlinerWeak.Pin();
43 Если (!AvaOutliner.IsValid())
45   Возвращает nullptr
48 Объявляет — UAvaOutlinerClipboardData* const ClipboardData = NewObject<UAvaOutlinerClipboardData>(GetTransientPackage());
49 Если (!ClipboardData)
51   Возвращает nullptr
54 Объявляет — TArray<FAvaOutlinerItemPtr> Items;
55 Вызывает Items.Reserve(InCopiedActors.Num())
56 Вызывает ClipboardData->ActorNames.Reserve(InCopiedActors.Num())
58 Перебор — for (AActor* const Actor : InCopiedActors)
60   Если (!Actor)
62     Переходит к следующей итерации — continue;
65   Объявляет — FAvaOutlinerItemPtr ActorItem = AvaOutliner->FindOrAdd<FAvaOutlinerActor>(Actor);
66   Если (ActorItem->IsAllowedInOutliner())
68     Вызывает Items.Add(ActorItem)
72 Вызывает FAvaOutliner::SortItems(Items)
74 Перебор — for (const FAvaOutlinerItemPtr& Item : Items)
76   Объявляет — FAvaOutlinerActor* const ActorItem = Item->CastTo<FAvaOutlinerActor>();
77   Если (!ActorItem)
79     Переходит к следующей итерации — continue;
82   Объявляет — AActor* const Actor = ActorItem->GetActor();
83   Если (!Actor)
85     Переходит к следующей итерации — continue;
88   Вызывает ClipboardData->ActorNames.Add(*Actor->GetPathName(Actor->GetWorld()))
91 Возвращает ClipboardData
```

<a id="sym-843215"></a>

## FAvaOutlinerExporter::FAvaOutlinerExporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerExporter.h, строка 17 · prototype

```
FAvaOutlinerExporter::FAvaOutlinerExporter(const TSharedRef<FAvaOutliner> & InAvaOutliner)
```

[Разбор связанной реализации](symbols-0844.md#sym-843212)

<a id="sym-843216"></a>

## FAvaOutlinerExporter::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerExporter.h, строка 19 · prototype

```
void FAvaOutlinerExporter::ExportText(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

[Разбор связанной реализации](symbols-0844.md#sym-843213)

<a id="sym-843217"></a>

## FAvaOutlinerExporter::CreateClipboardData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerExporter.h, строка 22 · prototype

```
UAvaOutlinerClipboardData * FAvaOutlinerExporter::CreateClipboardData(TConstArrayView<AActor * > InCopiedActors)
```

[Разбор связанной реализации](symbols-0844.md#sym-843214)

<a id="sym-843218"></a>

## FAvaOutlinerImporter::FAvaOutlinerImporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.cpp, строка 9 · function

```
FAvaOutlinerImporter::FAvaOutlinerImporter(const TSharedRef<FAvaOutliner> & InAvaOutliner)
```

AST · строки 9–12

```
10 Инициализирует — : AvaOutlinerWeak(InAvaOutliner)
11 Пустое тело функции.
```

<a id="sym-843219"></a>

## FAvaOutlinerImporter::ImportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.cpp, строка 14 · function

```
void FAvaOutlinerImporter::ImportText(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

AST · строки 14–60

```
16 Если (InPastedActors.IsEmpty())
18   Завершает вызов без значения
21 Объявляет — TSharedPtr<FAvaOutliner> Outliner = AvaOutlinerWeak.Pin();
22 Если (!Outliner.IsValid())
24   Завершает вызов без значения
27 Объявляет — const TCHAR* Buffer = InPastedData.GetData();
29 Объявляет — TArray<FName> ActorNames;
31 Объявляет — FString StringLine;
32 Цикл с условием — while (FParse::Line(&Buffer, StringLine))
34   Объявляет — const TCHAR* Str = *StringLine;
35   Если (!FAvaOutlinerImporter::ParseCommand(&Str, TEXT("Begin")))
37     Переходит к следующей итерации — continue;
40   Объявляет — FString OutlinerData, OutlinerDataLine;
41   Цикл с условием — while (!FAvaOutlinerImporter::ParseCommand(&Buffer, TEXT("End")) && FParse::Line(&Buffer, OutlinerDataLine))
43     Обновляет OutlinerData операцией += с *OutlinerDataLine
44     Обновляет OutlinerData операцией += с TEXT("\r\n")
47   Записывает в ActorNames значение ImportOutlinerData(OutlinerData)
48   Выходит из ближайшего цикла или switch — break;
52 Вызывает Outliner->SetIgnoreNotify(EAvaOutlinerIgnoreNotifyFlags::Spawn, false)
53 Перебор — for (const FName& ActorName : ActorNames)
55   Если (AActor* const * const SpawnedActor = InPastedActors.Find(ActorName))
57     Вызывает Outliner->OnActorSpawned(*SpawnedActor)
```

<a id="sym-843220"></a>

## FAvaOutlinerImporter::ParseCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.cpp, строка 62 · function

```
bool FAvaOutlinerImporter::ParseCommand(const TCHAR ** InStream,const TCHAR * InToken)
```

AST · строки 62–75

```
64 Объявляет — constexpr const TCHAR* const OutlinerToken = TEXT("Outliner");
65 Объявляет — const TCHAR* Original = *InStream;
67 Если (FParse::Command(InStream, InToken) && FParse::Command(InStream, OutlinerToken))
69   Возвращает true
72 Записывает в *InStream значение Original
74 Возвращает false
```

<a id="sym-843221"></a>

## FAvaOutlinerImporter::ImportOutlinerData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.cpp, строка 77 · function

```
TArray<FName> FAvaOutlinerImporter::ImportOutlinerData(const FString & InBuffer)
```

AST · строки 77–108

```
79 Операция — class FAvaOutlinerClipboardDataTextFactory : public FCustomizableTextObjectFactory { public: FAvaOutlinerClipboardDataTextFactory() : FCustomizableTextObjectFactory(GWarn) {} virtual bool CanCreateClass(UClass* InObjectClass, bool& bOutOmitSubObjects) const override { return ActorNames.IsEmpty() && InObjectClass->IsChildOf<UAvaOutlinerClipboardData>(); } virtual void ProcessConstructedObject(UObject* InObject) override { ActorNames = CastChecked<UAvaOutlinerClipboardData>(InObject)->ActorNames; } TArray<FName> ActorNames; }
97 Объявляет — UPackage* const TempPackage = NewObject<UPackage>(nullptr, TEXT("/Temp/MotionDesignOutliner/Import"), RF_Transient);
98 Вызывает TempPackage->AddToRoot()
101 Объявляет — FAvaOutlinerClipboardDataTextFactory Factory;
102 Вызывает Factory.ProcessBuffer(TempPackage, RF_Transactional, InBuffer)
105 Вызывает TempPackage->RemoveFromRoot()
107 Возвращает Factory.ActorNames
```

<a id="sym-843222"></a>

## FAvaOutlinerImporter::ImportOutlinerData::FAvaOutlinerClipboardDataTextFactory::FAvaOutlinerClipboardDataTextFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.cpp, строка 82 · function

```
FAvaOutlinerImporter::ImportOutlinerData::FAvaOutlinerClipboardDataTextFactory::FAvaOutlinerClipboardDataTextFactory()
```

AST · строки 82–82

```
82 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
82 Пустое тело функции.
```

<a id="sym-843223"></a>

## FAvaOutlinerImporter::ImportOutlinerData::FAvaOutlinerClipboardDataTextFactory::CanCreateClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.cpp, строка 84 · function

```
bool FAvaOutlinerImporter::ImportOutlinerData::FAvaOutlinerClipboardDataTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOutOmitSubObjects) const
```

AST · строки 84–87

```
86 Возвращает ActorNames.IsEmpty() && InObjectClass->IsChildOf<UAvaOutlinerClipboardData>()
```

<a id="sym-843224"></a>

## FAvaOutlinerImporter::ImportOutlinerData::FAvaOutlinerClipboardDataTextFactory::ProcessConstructedObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.cpp, строка 89 · function

```
void FAvaOutlinerImporter::ImportOutlinerData::FAvaOutlinerClipboardDataTextFactory::ProcessConstructedObject(UObject * InObject)
```

AST · строки 89–92

```
91 Записывает в ActorNames значение CastChecked<UAvaOutlinerClipboardData>(InObject)->ActorNames
```

<a id="sym-843225"></a>

## FAvaOutlinerImporter::FAvaOutlinerImporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.h, строка 16 · prototype

```
FAvaOutlinerImporter::FAvaOutlinerImporter(const TSharedRef<FAvaOutliner> & InAvaOutliner)
```

[Разбор связанной реализации](symbols-0844.md#sym-843218)

<a id="sym-843226"></a>

## FAvaOutlinerImporter::ImportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.h, строка 18 · prototype

```
void FAvaOutlinerImporter::ImportText(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

[Разбор связанной реализации](symbols-0844.md#sym-843219)

<a id="sym-843227"></a>

## FAvaOutlinerImporter::ParseCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.h, строка 21 · prototype

```
bool FAvaOutlinerImporter::ParseCommand(const TCHAR ** InStream,const TCHAR * InToken)
```

[Разбор связанной реализации](symbols-0844.md#sym-843220)

<a id="sym-843228"></a>

## FAvaOutlinerImporter::ImportOutlinerData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Clipboard/AvaOutlinerImporter.h, строка 23 · prototype

```
TArray<FName> FAvaOutlinerImporter::ImportOutlinerData(const FString & InBuffer)
```

[Разбор связанной реализации](symbols-0844.md#sym-843221)

<a id="sym-843229"></a>

## FAvaOutlinerColorColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColorColumn.cpp, строка 9 · function

```
FText FAvaOutlinerColorColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "ColorColumn", "Color". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("ColorColumn", "Color")
```

<a id="sym-843230"></a>

## FAvaOutlinerColorColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColorColumn.cpp, строка 14 · function

```
SHeaderRow::FColumn::FArguments FAvaOutlinerColorColumn::ConstructHeaderRowColumn()
```

AST · строки 14–25

```
16 Возвращает SHeaderRow::Column(GetColumnId()) .FixedWidth(24.f) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) [ SNew(SBox) ]
```

<a id="sym-843231"></a>

## FAvaOutlinerColorColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColorColumn.cpp, строка 27 · function

```
TSharedRef<SWidget> FAvaOutlinerColorColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

Возвращает результат SNew с аргументами SAvaOutlinerColor, InItem, InOutlinerView, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–32

```
31 Возвращает SNew(SAvaOutlinerColor, InItem, InOutlinerView, InRow)
```

<a id="sym-843232"></a>

## FAvaOutlinerColorColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColorColumn.h, строка 10 · prototype

```
FAvaOutlinerColorColumn::UE_AVA_INHERITS(FAvaOutlinerColorColumn,IAvaOutlinerColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843233"></a>

## FAvaOutlinerColorColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColorColumn.h, строка 14 · prototype

```
FText FAvaOutlinerColorColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843229)

Комментарий исходника

```
~ Begin IAvaOutlinerColumn
```

<a id="sym-843234"></a>

## FAvaOutlinerColorColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColorColumn.h, строка 15 · function

```
bool FAvaOutlinerColorColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-843235"></a>

## FAvaOutlinerColorColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColorColumn.h, строка 16 · prototype

```
SHeaderRow::FColumn::FArguments FAvaOutlinerColorColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0844.md#sym-843230)

<a id="sym-843236"></a>

## FAvaOutlinerColorColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColorColumn.h, строка 17 · prototype

```
TSharedRef<SWidget> FAvaOutlinerColorColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843231)

<a id="sym-843237"></a>

## FAvaOutlinerColumnExtender::AddColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColumnExtender.cpp, строка 6 · function

```
void FAvaOutlinerColumnExtender::AddColumn(FAvaOutlinerColumnPtr InColumn,EAvaOutlinerExtensionPosition InExtensionPosition,FName InReferenceColumnId)
```

AST · строки 6–25

```
11 Объявляет — int32 PlacementIndex = Columns.Num();
13 Если (InReferenceColumnId != NAME_None)
15   Объявляет — const int32 ReferenceColumnIndex = FindColumnIndex(InReferenceColumnId);
16   Если (ReferenceColumnIndex != INDEX_NONE)
18     Записывает в PlacementIndex значение InExtensionPosition == EAvaOutlinerExtensionPosition::Before ? ReferenceColumnIndex : ReferenceColumnIndex + 1
24 Вызывает Columns.EmplaceAt(PlacementIndex, InColumn)
```

<a id="sym-843238"></a>

## FAvaOutlinerColumnExtender::FindColumnIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColumnExtender.cpp, строка 27 · function

```
int32 FAvaOutlinerColumnExtender::FindColumnIndex(FName InColumnId) const
```

AST · строки 27–39

```
29 Объявляет — const FAvaOutlinerColumnPtr* const FoundColumn = Columns.FindByPredicate([InColumnId](const FAvaOutlinerColumnPtr& InColumn) { return InColumn.IsValid() && InColumn->GetColumnId() == InColumnId; });
34 Если (FoundColumn)
36   Возвращает static_cast<int32>(FoundColumn - Columns.GetData())
38 Возвращает INDEX_NONE
```

<a id="sym-843239"></a>

## FAvaOutlinerColumnExtender::FindColumnIndex::__anonc6bbfa8b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColumnExtender.cpp, строка 30 · function

```
FAvaOutlinerColumnExtender::FindColumnIndex::__anonc6bbfa8b0102(const FAvaOutlinerColumnPtr& InColumn)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [InColumnId]
31 Возвращает InColumn.IsValid() && InColumn->GetColumnId() == InColumnId
```

<a id="sym-843240"></a>

## FAvaOutlinerColumnExtender::AddColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColumnExtender.h, строка 28 · function

```
void FAvaOutlinerColumnExtender::AddColumn()
```

AST · строки 28–31

```
30 Вызывает AddColumn(MakeShared<InColumnType>(), InExtensionPosition, InRefColumnType::GetStaticTypeName())
```

<a id="sym-843241"></a>

## FAvaOutlinerColumnExtender::AddColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColumnExtender.h, строка 35 · function

```
void FAvaOutlinerColumnExtender::AddColumn()
```

AST · строки 35–38

```
37 Вызывает AddColumn(MakeShared<InColumnType>(), EAvaOutlinerExtensionPosition::Before, NAME_None)
```

<a id="sym-843242"></a>

## FAvaOutlinerColumnExtender::GetColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColumnExtender.h, строка 40 · function

```
const TArray<FAvaOutlinerColumnPtr> & FAvaOutlinerColumnExtender::GetColumns() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Columns
```

<a id="sym-843243"></a>

## FAvaOutlinerColumnExtender::AddColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColumnExtender.h, строка 43 · prototype

```
void FAvaOutlinerColumnExtender::AddColumn(FAvaOutlinerColumnPtr InColumn,EAvaOutlinerExtensionPosition InExtensionPosition,FName InReferenceColumnId)
```

[Разбор связанной реализации](symbols-0844.md#sym-843237)

<a id="sym-843244"></a>

## FAvaOutlinerColumnExtender::FindColumnIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerColumnExtender.h, строка 47 · prototype

```
int32 FAvaOutlinerColumnExtender::FindColumnIndex(FName InColumnId) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843238)

<a id="sym-843245"></a>

## FAvaOutlinerItemsColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerItemsColumn.cpp, строка 8 · function

```
FText FAvaOutlinerItemsColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Items". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает LOCTEXT("DisplayName", "Items")
```

<a id="sym-843246"></a>

## FAvaOutlinerItemsColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerItemsColumn.cpp, строка 13 · function

```
SHeaderRow::FColumn::FArguments FAvaOutlinerItemsColumn::ConstructHeaderRowColumn()
```

AST · строки 13–18

```
15 Возвращает SHeaderRow::Column(GetColumnId()) .FillWidth(3.0f) .DefaultLabel(GetColumnDisplayNameText())
```

<a id="sym-843247"></a>

## FAvaOutlinerItemsColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerItemsColumn.cpp, строка 20 · function

```
TSharedRef<SWidget> FAvaOutlinerItemsColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

Возвращает результат SNew с аргументами SAvaOutlinerItemList, InItem, InOutlinerView, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–25

```
24 Возвращает SNew(SAvaOutlinerItemList, InItem, InOutlinerView, InRow)
```

<a id="sym-843248"></a>

## FAvaOutlinerItemsColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerItemsColumn.h, строка 13 · prototype

```
FAvaOutlinerItemsColumn::UE_AVA_INHERITS(FAvaOutlinerItemsColumn,IAvaOutlinerColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843249"></a>

## FAvaOutlinerItemsColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerItemsColumn.h, строка 17 · prototype

```
FText FAvaOutlinerItemsColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843245)

Комментарий исходника

```
~ Begin IAvaOutlinerColumn
```

<a id="sym-843250"></a>

## FAvaOutlinerItemsColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerItemsColumn.h, строка 18 · function

```
bool FAvaOutlinerItemsColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-843251"></a>

## FAvaOutlinerItemsColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerItemsColumn.h, строка 19 · prototype

```
SHeaderRow::FColumn::FArguments FAvaOutlinerItemsColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0844.md#sym-843246)

<a id="sym-843252"></a>

## FAvaOutlinerItemsColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerItemsColumn.h, строка 20 · prototype

```
TSharedRef<SWidget> FAvaOutlinerItemsColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843247)

<a id="sym-843253"></a>

## FAvaOutlinerLabelColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLabelColumn.cpp, строка 8 · function

```
FText FAvaOutlinerLabelColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "LabelColumn", "Label". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает LOCTEXT("LabelColumn", "Label")
```

<a id="sym-843254"></a>

## FAvaOutlinerLabelColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLabelColumn.cpp, строка 13 · function

```
SHeaderRow::FColumn::FArguments FAvaOutlinerLabelColumn::ConstructHeaderRowColumn()
```

AST · строки 13–19

```
15 Возвращает SHeaderRow::Column(GetColumnId()) .FillWidth(5.0f) .DefaultLabel(GetColumnDisplayNameText()) .ShouldGenerateWidget(true)
```

<a id="sym-843255"></a>

## FAvaOutlinerLabelColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLabelColumn.cpp, строка 21 · function

```
TSharedRef<SWidget> FAvaOutlinerLabelColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

Возвращает результат InItem->GenerateLabelWidget с аргументами InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–26

```
25 Возвращает InItem->GenerateLabelWidget(InRow)
```

<a id="sym-843256"></a>

## FAvaOutlinerLabelColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLabelColumn.h, строка 10 · prototype

```
FAvaOutlinerLabelColumn::UE_AVA_INHERITS(FAvaOutlinerLabelColumn,IAvaOutlinerColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843257"></a>

## FAvaOutlinerLabelColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLabelColumn.h, строка 14 · prototype

```
FText FAvaOutlinerLabelColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843253)

Комментарий исходника

```
~ Begin IAvaOutlinerColumn
```

<a id="sym-843258"></a>

## FAvaOutlinerLabelColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLabelColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaOutlinerLabelColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0844.md#sym-843254)

<a id="sym-843259"></a>

## FAvaOutlinerLabelColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLabelColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaOutlinerLabelColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843255)

<a id="sym-843260"></a>

## FAvaOutlinerLockColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLockColumn.cpp, строка 10 · function

```
FText FAvaOutlinerLockColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "LockColumn", "Lock". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("LockColumn", "Lock")
```

<a id="sym-843261"></a>

## FAvaOutlinerLockColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLockColumn.cpp, строка 15 · function

```
SHeaderRow::FColumn::FArguments FAvaOutlinerLockColumn::ConstructHeaderRowColumn()
```

AST · строки 15–30

```
17 Возвращает SHeaderRow::Column(GetColumnId()) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Lock")) ]
```

<a id="sym-843262"></a>

## FAvaOutlinerLockColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLockColumn.cpp, строка 32 · function

```
TSharedRef<SWidget> FAvaOutlinerLockColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 32–47

```
36 Если (InItem->CanLock())
38   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SAvaOutlinerLock, InOutlinerView, InItem, InRow) ]
46 Возвращает SNullWidget::NullWidget
```

<a id="sym-843263"></a>

## FAvaOutlinerLockColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLockColumn.h, строка 10 · prototype

```
FAvaOutlinerLockColumn::UE_AVA_INHERITS(FAvaOutlinerLockColumn,IAvaOutlinerColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843264"></a>

## FAvaOutlinerLockColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLockColumn.h, строка 14 · prototype

```
FText FAvaOutlinerLockColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843260)

Комментарий исходника

```
~ Begin IAvaOutlinerColumn
```

<a id="sym-843265"></a>

## FAvaOutlinerLockColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLockColumn.h, строка 15 · function

```
bool FAvaOutlinerLockColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-843266"></a>

## FAvaOutlinerLockColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLockColumn.h, строка 16 · prototype

```
SHeaderRow::FColumn::FArguments FAvaOutlinerLockColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0844.md#sym-843261)

<a id="sym-843267"></a>

## FAvaOutlinerLockColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerLockColumn.h, строка 17 · prototype

```
TSharedRef<SWidget> FAvaOutlinerLockColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843262)

<a id="sym-843268"></a>

## FAvaOutlinerTagColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerTagColumn.cpp, строка 9 · function

```
FText FAvaOutlinerTagColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "TagColumn", "Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("TagColumn", "Tags")
```

<a id="sym-843269"></a>

## FAvaOutlinerTagColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerTagColumn.cpp, строка 14 · function

```
SHeaderRow::FColumn::FArguments FAvaOutlinerTagColumn::ConstructHeaderRowColumn()
```

AST · строки 14–19

```
16 Возвращает SHeaderRow::Column(GetColumnId()) .FillWidth(1.0f) .DefaultLabel(GetColumnDisplayNameText())
```

<a id="sym-843270"></a>

## FAvaOutlinerTagColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerTagColumn.cpp, строка 21 · function

```
TSharedRef<SWidget> FAvaOutlinerTagColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

Возвращает результат SNew с аргументами SAvaOutlinerTag, InItem, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–26

```
25 Возвращает SNew(SAvaOutlinerTag, InItem, InRow)
```

<a id="sym-843271"></a>

## FAvaOutlinerTagColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerTagColumn.h, строка 10 · prototype

```
FAvaOutlinerTagColumn::UE_AVA_INHERITS(FAvaOutlinerTagColumn,IAvaOutlinerColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843272"></a>

## FAvaOutlinerTagColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerTagColumn.h, строка 14 · prototype

```
FText FAvaOutlinerTagColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843268)

Комментарий исходника

```
~ Begin IAvaOutlinerColumn
```

<a id="sym-843273"></a>

## FAvaOutlinerTagColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerTagColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaOutlinerTagColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0844.md#sym-843269)

<a id="sym-843274"></a>

## FAvaOutlinerTagColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerTagColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaOutlinerTagColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843270)

<a id="sym-843275"></a>

## FAvaOutlinerVisibilityCache::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.cpp, строка 14 · function

```
bool FAvaOutlinerVisibilityCache::GetVisibility(EAvaOutlinerVisibilityType Type,const FAvaOutlinerItemPtr & Item) const
```

AST · строки 14–26

```
16 Если (const FVisibilityInfo* const Info = VisibilityInfo.Find(Item))
18   Возвращает Info->GetVisibility(Type)
21 Объявляет — const bool bIsVisible = Item->GetVisibility(Type);
23 Вызывает VisibilityInfo.Add(Item, FVisibilityInfo(Type, bIsVisible))
25 Возвращает bIsVisible
```

<a id="sym-843276"></a>

## FAvaOutlinerVisibilityColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.cpp, строка 28 · function

```
SHeaderRow::FColumn::FArguments FAvaOutlinerVisibilityColumn::ConstructHeaderRowColumn()
```

AST · строки 28–71

```
30 Объявляет — FText VisibilityType;
32 Выбор ветви — switch (GetVisibilityType())
34   Ветка EAvaOutlinerVisibilityType::Editor
34     Записывает в VisibilityType значение LOCTEXT("VisibilityTypeEditor", "E")
35     Выходит из ближайшего цикла или switch — break;
37   Ветка EAvaOutlinerVisibilityType::Runtime
37     Записывает в VisibilityType значение LOCTEXT("VisibilityTypeRuntime", "R")
38     Выходит из ближайшего цикла или switch — break;
41 Возвращает SHeaderRow::Column(GetColumnId()) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnDisplayNameText()) [ SNew(SOverlay) + SOverlay::Slot() .Padding(0.f, 0.f, 3.f, 3.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Level.VisibleIcon16x")) ] + SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SScaleBox) .UserSpecifiedScale(0.75f) .Stretch(EStretch::UserSpecified) [ SNew(STextBlock) .Text(VisibilityType) ] ] ]
```

<a id="sym-843277"></a>

## FAvaOutlinerVisibilityColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.cpp, строка 73 · function

```
TSharedRef<SWidget> FAvaOutlinerVisibilityColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 73–89

```
77 Если (InItem->ShowVisibility(GetVisibilityType()))
79   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SAvaOutlinerVisibility, SharedThis(this), InOutlinerView, InItem, InRow) ]
88 Возвращает SNullWidget::NullWidget
```

<a id="sym-843278"></a>

## FAvaOutlinerVisibilityColumn::IsItemVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.cpp, строка 91 · function

```
bool FAvaOutlinerVisibilityColumn::IsItemVisible(const FAvaOutlinerItemPtr & Item)
```

AST · строки 91–94

```
93 Возвращает VisibilityCache.GetVisibility(GetVisibilityType(), Item)
```

<a id="sym-843279"></a>

## FAvaOutlinerVisibilityColumn::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.cpp, строка 96 · function

```
void FAvaOutlinerVisibilityColumn::Tick(float InDeltaTime)
```

Передаёт управление VisibilityCache.VisibilityInfo.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает VisibilityCache.VisibilityInfo.Empty()
```

<a id="sym-843280"></a>

## FAvaOutlinerVisibilityCache::FVisibilityInfo::FVisibilityInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 12 · function

```
FAvaOutlinerVisibilityCache::FVisibilityInfo::FVisibilityInfo(EAvaOutlinerVisibilityType Type,bool bVisible)
```

AST · строки 12–15

```
14 Записывает в Visibility значение {{Type, bVisible}}
```

<a id="sym-843281"></a>

## FAvaOutlinerVisibilityCache::FVisibilityInfo::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 19 · function

```
bool FAvaOutlinerVisibilityCache::FVisibilityInfo::GetVisibility(EAvaOutlinerVisibilityType Type) const
```

AST · строки 19–26

```
21 Если (const bool* const bVisibility = Visibility.Find(Type))
23   Возвращает *bVisibility
25 Возвращает false
```

<a id="sym-843282"></a>

## FAvaOutlinerVisibilityCache::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 32 · prototype

```
bool FAvaOutlinerVisibilityCache::GetVisibility(EAvaOutlinerVisibilityType Type,const FAvaOutlinerItemPtr & Item) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843275)

<a id="sym-843283"></a>

## FAvaOutlinerVisibilityColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 38 · prototype

```
FAvaOutlinerVisibilityColumn::UE_AVA_INHERITS(FAvaOutlinerVisibilityColumn,IAvaOutlinerColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843284"></a>

## FAvaOutlinerVisibilityColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 41 · prototype

```
SHeaderRow::FColumn::FArguments FAvaOutlinerVisibilityColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0844.md#sym-843276)

Комментарий исходника

```
~ Begin IAvaOutlinerColumn
```

<a id="sym-843285"></a>

## FAvaOutlinerVisibilityColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 42 · function

```
bool FAvaOutlinerVisibilityColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-843286"></a>

## FAvaOutlinerVisibilityColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 43 · prototype

```
TSharedRef<SWidget> FAvaOutlinerVisibilityColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843277)

<a id="sym-843287"></a>

## FAvaOutlinerVisibilityColumn::IsItemVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 48 · prototype

```
bool FAvaOutlinerVisibilityColumn::IsItemVisible(const FAvaOutlinerItemPtr & Item)
```

[Разбор связанной реализации](symbols-0844.md#sym-843278)

<a id="sym-843288"></a>

## FAvaOutlinerVisibilityColumn::GetVisibilityType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 50 · prototype

```
EAvaOutlinerVisibilityType FAvaOutlinerVisibilityColumn::GetVisibilityType() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843289"></a>

## FAvaOutlinerVisibilityColumn::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 52 · prototype

```
void FAvaOutlinerVisibilityColumn::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0844.md#sym-843279)

<a id="sym-843290"></a>

## FAvaOutlinerEditorVisibilityColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 61 · prototype

```
FAvaOutlinerEditorVisibilityColumn::UE_AVA_INHERITS(FAvaOutlinerEditorVisibilityColumn,FAvaOutlinerVisibilityColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843291"></a>

## FAvaOutlinerEditorVisibilityColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 63 · function

```
FText FAvaOutlinerEditorVisibilityColumn::GetColumnDisplayNameText() const
```

Возвращает результат NSLOCTEXT с аргументами "AvaOutlinerVisibilityColumn", "OutlinerEditorVisibilityColumn", "Editor Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает NSLOCTEXT("AvaOutlinerVisibilityColumn", "OutlinerEditorVisibilityColumn", "Editor Visibility")
```

<a id="sym-843292"></a>

## FAvaOutlinerEditorVisibilityColumn::GetVisibilityType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 68 · function

```
EAvaOutlinerVisibilityType FAvaOutlinerEditorVisibilityColumn::GetVisibilityType() const
```

AST · строки 68–71

```
70 Возвращает EAvaOutlinerVisibilityType::Editor
```

<a id="sym-843293"></a>

## FAvaOutlinerRuntimeVisibilityColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 77 · prototype

```
FAvaOutlinerRuntimeVisibilityColumn::UE_AVA_INHERITS(FAvaOutlinerRuntimeVisibilityColumn,FAvaOutlinerVisibilityColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843294"></a>

## FAvaOutlinerRuntimeVisibilityColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 79 · function

```
FText FAvaOutlinerRuntimeVisibilityColumn::GetColumnDisplayNameText() const
```

Возвращает результат NSLOCTEXT с аргументами "AvaOutlinerVisibilityColumn", "OutlinerRuntimeVisibilityColumn", "Runtime Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает NSLOCTEXT("AvaOutlinerVisibilityColumn", "OutlinerRuntimeVisibilityColumn", "Runtime Visibility")
```

<a id="sym-843295"></a>

## FAvaOutlinerRuntimeVisibilityColumn::GetVisibilityType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/AvaOutlinerVisibilityColumn.h, строка 84 · function

```
EAvaOutlinerVisibilityType FAvaOutlinerRuntimeVisibilityColumn::GetVisibilityType() const
```

AST · строки 84–87

```
86 Возвращает EAvaOutlinerVisibilityType::Runtime
```

<a id="sym-843296"></a>

## IAvaOutlinerColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/IAvaOutlinerColumn.h, строка 15 · prototype

```
IAvaOutlinerColumn::UE_AVA_INHERITS(IAvaOutlinerColumn,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843297"></a>

## IAvaOutlinerColumn::GetColumnId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/IAvaOutlinerColumn.h, строка 17 · function

```
FName IAvaOutlinerColumn::GetColumnId() const
```

AST · строки 17–17

```
17 Возвращает GetTypeId().ToName()
```

<a id="sym-843298"></a>

## IAvaOutlinerColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/IAvaOutlinerColumn.h, строка 19 · prototype

```
FText IAvaOutlinerColumn::GetColumnDisplayNameText() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843299"></a>

## IAvaOutlinerColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/IAvaOutlinerColumn.h, строка 21 · prototype

```
SHeaderRow::FColumn::FArguments IAvaOutlinerColumn::ConstructHeaderRowColumn()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843300"></a>

## IAvaOutlinerColumn::ShouldShowColumnByDefault

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/IAvaOutlinerColumn.h, строка 27 · function

```
bool IAvaOutlinerColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-843301"></a>

## IAvaOutlinerColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/IAvaOutlinerColumn.h, строка 29 · prototype

```
TSharedRef<SWidget> IAvaOutlinerColumn::ConstructRowWidget(FAvaOutlinerItemPtr InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843302"></a>

## IAvaOutlinerColumn::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/IAvaOutlinerColumn.h, строка 33 · function

```
void IAvaOutlinerColumn::Tick(float InDeltaTime)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-843303"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnColorEntrySelected,FName EntryName)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnColorEntrySelected,FName EntryName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-843304"></a>

## SAvaOutlinerColorEntry::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 20 · function

```
SAvaOutlinerColorEntry::SLATE_BEGIN_ARGS(SAvaOutlinerColorEntry)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-843305"></a>

## SAvaOutlinerColorEntry::SLATE_EVENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 21 · function

```
SAvaOutlinerColorEntry::SLATE_EVENT(FOnColorEntrySelected,OnColorEntrySelected)
```

Границы Ctags · строки 21–63

```
27 Записывает в ColorEntryName значение InEntryName
28 Записывает в MenuButtonStyle значение &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Menu.Button")
30 Записывает в OnColorEntrySelected значение InArgs._OnColorEntrySelected
32 Операция — ChildSlot [ SNew(SBox) .WidthOverride(120.f) [ SNew(SBorder) .BorderImage(this, &SAvaOutlinerColorEntry::GetBorderImage) .Padding(FMargin(12.f, 1.f, 12.f, 1.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.8f) .Padding(FMargin(0.f, 2.f, 0.f, 0.f)) [ SNew(STextBlock) .Text(FText::FromName(InEntryName)) .ColorAndOpacity(FLinearColor::White) ] + SHorizontalBox::Slot() .FillWidth(0.2f) [ SNew(SBorder) [ SNew(SColorBlock) .Color(InEntryColor) ] ] ] ] ]
```

<a id="sym-843306"></a>

## SAvaOutlinerColorEntry::GetBorderImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 65 · function

```
const FSlateBrush * SAvaOutlinerColorEntry::GetBorderImage() const
```

AST · строки 65–72

```
67 Если (IsHovered())
69   Возвращает &MenuButtonStyle->Hovered
71 Возвращает &MenuButtonStyle->Normal
```

<a id="sym-843307"></a>

## SAvaOutlinerColorEntry::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 74 · function

```
FReply SAvaOutlinerColorEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 74–81

```
76 Если (OnColorEntrySelected.IsBound())
78   Возвращает OnColorEntrySelected.Execute(ColorEntryName)
80 Возвращает FReply::Handled()
```

<a id="sym-843308"></a>

## SAvaOutlinerColorOptions::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 92 · function

```
SAvaOutlinerColorOptions::SLATE_BEGIN_ARGS(SAvaOutlinerColorOptions)
```

AST · строки 92–95

```
93 Инициализирует — : _MenuPlacement(MenuPlacement_MenuRight) , _CollapseMenuOnParentFocus(false)
95 Пустое тело функции.
```

<a id="sym-843309"></a>

## SAvaOutlinerColorOptions::SLATE_NAMED_SLOT

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 97 · function

```
SAvaOutlinerColorOptions::SLATE_NAMED_SLOT(FArguments,ButtonContent)
```

Границы Ctags · строки 97–119

```
108 Вызывает SMenuAnchor::Construct(SMenuAnchor::FArguments() .Placement(InArgs._MenuPlacement) .Method(InArgs._Method) .OnMenuOpenChanged(InArgs._OnMenuOpenChanged) .OnGetMenuContent(InArgs._OnGetMenuContent) .IsCollapsedByParent(InArgs._CollapseMenuOnParentFocus) [ InArgs._ButtonContent.Widget ])
118 Вызывает SetMenuContent(InArgs._MenuContent.Widget)
```

<a id="sym-843310"></a>

## FColorDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 125 · prototype

```
FColorDragDropOp::DRAG_DROP_OPERATOR_TYPE(FColorDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-843311"></a>

## FColorDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 129 · function

```
TSharedPtr<SWidget> FColorDragDropOp::GetDefaultDecorator() const
```

AST · строки 129–132

```
131 Возвращает SNullWidget::NullWidget
```

<a id="sym-843312"></a>

## FColorDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 134 · function

```
TSharedRef<FColorDragDropOp> FColorDragDropOp::New(const FName & Color)
```

AST · строки 134–140

```
136 Объявляет — TSharedRef<FColorDragDropOp> Operation = MakeShared<FColorDragDropOp>();
137 Записывает в Operation->Color значение Color
138 Вызывает Operation->Construct()
139 Возвращает Operation
```

<a id="sym-843313"></a>

## SAvaOutlinerColor::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 143 · function

```
void SAvaOutlinerColor::Construct(const FArguments & InArgs,const FAvaOutlinerItemPtr & InItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 143–174

```
148 Записывает в ItemWeak значение InItem
149 Записывает в RowWeak значение InRow
150 Записывает в OutlinerViewWeak значение InOutlinerView
151 Записывает в OutlinerWeak значение InOutlinerView->GetOutliner()
153 Вызывает SetColorAndOpacity(TAttribute<FLinearColor>(this, &SAvaOutlinerColor::GetStateColorAndOpacity))
155 Операция — ChildSlot [ SAssignNew(ColorOptions, SAvaOutlinerColorOptions) .OnGetMenuContent(this, &SAvaOutlinerColor::GetOutlinerColorOptions) .ButtonContent() [ SNew(SBox) [ SNew(SBorder) .Padding(FMargin(1.f)) .BorderBackgroundColor(this, &SAvaOutlinerColor::GetBorderColor) [ SNew(SColorBlock) .Color(this, &SAvaOutlinerColor::FindItemColor) .Size(FVector2D(12.f, 12.f)) ] ] ] ]
```

<a id="sym-843314"></a>

## SAvaOutlinerColor::FindItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 176 · function

```
FLinearColor SAvaOutlinerColor::FindItemColor() const
```

AST · строки 176–189

```
178 Записывает в ItemColor значение NAME_None
179 Если (const TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
181   Объявляет — TOptional<FAvaOutlinerColorPair> ItemColorPair = Outliner->FindItemColor(ItemWeak.Pin());
182   Если (ItemColorPair.IsSet())
184     Записывает в ItemColor значение ItemColorPair->Key
185     Возвращает ItemColorPair->Value
188 Возвращает FLinearColor::Transparent
```

<a id="sym-843315"></a>

## SAvaOutlinerColor::RemoveItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 191 · function

```
void SAvaOutlinerColor::RemoveItemColor() const
```

AST · строки 191–196

```
193 Объявляет — const TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin();
194 Вызывает check(Outliner.IsValid())
195 Вызывает Outliner->RemoveItemColor(ItemWeak.Pin())
```

<a id="sym-843316"></a>

## SAvaOutlinerColor::GetBorderColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 198 · function

```
FSlateColor SAvaOutlinerColor::GetBorderColor() const
```

AST · строки 198–205

```
200 Если (IsHovered())
202   Возвращает FSlateColor::UseForeground()
204 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-843317"></a>

## SAvaOutlinerColor::GetStateColorAndOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 207 · function

```
FLinearColor SAvaOutlinerColor::GetStateColorAndOpacity() const
```

AST · строки 207–235

```
209 Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
210 Если (!Item.IsValid())
212   Возвращает FLinearColor::White
215 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
216 Если (!OutlinerView.IsValid())
218   Возвращает FLinearColor::White
221 Объявляет — const bool bIsSelected = OutlinerView->IsItemSelected(Item.ToSharedRef());
223 Объявляет — const TSharedPtr<SAvaOutlinerTreeRow> Row = RowWeak.Pin();
225 Объявляет — const bool IsRowNotHovered = Row.IsValid() && !Row->IsHovered();
226 Объявляет — const bool IsColorOptionsClosed = ColorOptions.IsValid() && !ColorOptions->IsOpen();
229 Если (ItemColor == NAME_None && IsRowNotHovered && !bIsSelected && IsColorOptionsClosed)
231   Возвращает FLinearColor::Transparent
234 Возвращает FLinearColor::White
```

<a id="sym-843318"></a>

## SAvaOutlinerColor::GetOutlinerColorOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 237 · function

```
TSharedRef<SWidget> SAvaOutlinerColor::GetOutlinerColorOptions()
```

AST · строки 237–263

```
239 Объявляет — FMenuBuilder Builder(true, nullptr);
241 Если (const TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
244   Если (Outliner->FindItemColor(ItemWeak.Pin(), false).IsSet())
246     Вызывает Builder.AddMenuEntry(LOCTEXT("RemoveColor", "Remove Color") , FText() , FSlateIcon() , FUIAction(FExecuteAction::CreateSP(this, &SAvaOutlinerColor::RemoveItemColor)))
252   Вызывает Builder.BeginSection("Colors", LOCTEXT("Colors", "Colors"))
253   Перебор — for (const FAvaOutlinerColorPair& ColorPair : Outliner->GetColorMap())
255     Объявляет — TSharedRef<SAvaOutlinerColorEntry> ColorEntry = SNew(SAvaOutlinerColorEntry, ColorPair.Key, ColorPair.Value) .OnColorEntrySelected(this, &SAvaOutlinerColor::OnColorEntrySelected);
258     Вызывает Builder.AddWidget(ColorEntry, FText::GetEmpty())
260   Вызывает Builder.EndSection()
262 Возвращает Builder.MakeWidget()
```

<a id="sym-843319"></a>

## SAvaOutlinerColor::OnColorEntrySelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 265 · function

```
FReply SAvaOutlinerColor::OnColorEntrySelected(FName InColorEntry) const
```

AST · строки 265–279

```
267 Если (ColorOptions.IsValid())
269   Вызывает ColorOptions->SetIsOpen(false)
272 Если (const TSharedPtr<FAvaOutliner> Outliner = OutlinerWeak.Pin())
274   Вызывает Outliner->SetItemColor(ItemWeak.Pin(), InColorEntry)
275   Возвращает FReply::Handled()
278 Возвращает FReply::Unhandled()
```

<a id="sym-843320"></a>

## SAvaOutlinerColor::Press

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 281 · function

```
void SAvaOutlinerColor::Press()
```

Выполняет присваивание bIsPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–284

```
283 Записывает в bIsPressed значение true
```

<a id="sym-843321"></a>

## SAvaOutlinerColor::Release

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 286 · function

```
void SAvaOutlinerColor::Release()
```

Выполняет присваивание bIsPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в bIsPressed значение false
```

<a id="sym-843322"></a>

## SAvaOutlinerColor::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 291 · function

```
FReply SAvaOutlinerColor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 291–300

```
293 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
295   Вызывает Press()
296   Объявляет — const TSharedRef<SAvaOutlinerColor> This = SharedThis(this);
297   Возвращает FReply::Handled().CaptureMouse(This).DetectDrag(This, EKeys::LeftMouseButton)
299 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-843323"></a>

## SAvaOutlinerColor::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 302 · function

```
FReply SAvaOutlinerColor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 302–320

```
304 Объявляет — FReply Reply = FReply::Unhandled();
305 Если (bIsPressed && IsHovered() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
307   Вызывает Release()
308   Если (ColorOptions.IsValid())
310     Вызывает ColorOptions->SetIsOpen(true)
312   Записывает в Reply значение FReply::Handled()
315 Если (Reply.GetMouseCaptor().IsValid() == false && HasMouseCapture())
317   Вызывает Reply.ReleaseMouseCapture()
319 Возвращает Reply
```

<a id="sym-843324"></a>

## SAvaOutlinerColor::OnFocusLost

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 322 · function

```
void SAvaOutlinerColor::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 322–326

```
324 Вызывает Release()
325 Вызывает SCompoundWidget::OnFocusLost(InFocusEvent)
```

<a id="sym-843325"></a>

## SAvaOutlinerColor::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 328 · function

```
FReply SAvaOutlinerColor::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 328–335

```
330 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
332   Возвращает FReply::Handled().BeginDragDrop(FColorDragDropOp::New(ItemColor))
334 Возвращает SCompoundWidget::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-843326"></a>

## SAvaOutlinerColor::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.cpp, строка 337 · function

```
void SAvaOutlinerColor::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 337–344

```
339 Если (const TSharedPtr<FColorDragDropOp> ColorOp = DragDropEvent.GetOperationAs<FColorDragDropOp>())
341   Вызывает OnColorEntrySelected(ColorOp->Color)
343 Вызывает SCompoundWidget::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-843327"></a>

## SAvaOutlinerColor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 16 · function

```
SAvaOutlinerColor::SLATE_BEGIN_ARGS(SAvaOutlinerColor)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-843328"></a>

## SAvaOutlinerColor::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 17 · prototype

```
SAvaOutlinerColor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843329"></a>

## SAvaOutlinerColor::FindItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 24 · prototype

```
FLinearColor SAvaOutlinerColor::FindItemColor() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843314)

<a id="sym-843330"></a>

## SAvaOutlinerColor::RemoveItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 25 · prototype

```
void SAvaOutlinerColor::RemoveItemColor() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843315)

<a id="sym-843331"></a>

## SAvaOutlinerColor::GetBorderColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 27 · prototype

```
FSlateColor SAvaOutlinerColor::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843316)

<a id="sym-843332"></a>

## SAvaOutlinerColor::GetStateColorAndOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 28 · prototype

```
FLinearColor SAvaOutlinerColor::GetStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843317)

<a id="sym-843333"></a>

## SAvaOutlinerColor::GetOutlinerColorOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 30 · prototype

```
TSharedRef<SWidget> SAvaOutlinerColor::GetOutlinerColorOptions()
```

[Разбор связанной реализации](symbols-0844.md#sym-843318)

<a id="sym-843334"></a>

## SAvaOutlinerColor::OnColorEntrySelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 32 · prototype

```
FReply SAvaOutlinerColor::OnColorEntrySelected(FName InColorEntry) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843319)

<a id="sym-843335"></a>

## SAvaOutlinerColor::Press

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 34 · prototype

```
void SAvaOutlinerColor::Press()
```

[Разбор связанной реализации](symbols-0844.md#sym-843320)

<a id="sym-843336"></a>

## SAvaOutlinerColor::Release

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 35 · prototype

```
void SAvaOutlinerColor::Release()
```

[Разбор связанной реализации](symbols-0844.md#sym-843321)

<a id="sym-843337"></a>

## SAvaOutlinerColor::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 37 · prototype

```
FReply SAvaOutlinerColor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843322)

<a id="sym-843338"></a>

## SAvaOutlinerColor::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 38 · prototype

```
FReply SAvaOutlinerColor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843323)

<a id="sym-843339"></a>

## SAvaOutlinerColor::OnFocusLost

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 39 · prototype

```
void SAvaOutlinerColor::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843324)

<a id="sym-843340"></a>

## SAvaOutlinerColor::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 41 · prototype

```
FReply SAvaOutlinerColor::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843325)

<a id="sym-843341"></a>

## SAvaOutlinerColor::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerColor.h, строка 42 · prototype

```
void SAvaOutlinerColor::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843326)

<a id="sym-843342"></a>

## SAvaOutlinerItemChip::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 14 · function

```
void SAvaOutlinerItemChip::Construct(const FArguments & InArgs,const TSharedRef<IAvaOutlinerItem> & InItem,const TSharedPtr<FAvaOutlinerView> & InOutlinerView)
```

AST · строки 14–45

```
18 Записывает в ItemWeak значение InItem
19 Записывает в OutlinerViewWeak значение InOutlinerView
20 Записывает в ChipStyle значение InArgs._ChipStyle
21 Записывает в OnItemChipClicked значение InArgs._OnItemChipClicked
22 Записывает в OnValidDragOver значение InArgs._OnValidDragOver
24 Объявляет — constexpr float ChipSize = 14.f;
26 Вызывает SBorder::Construct(SBorder::FArguments() .Padding(2.f, 1.f) .Visibility(EVisibility::Visible) [ SNew(SBox) .WidthOverride(ChipSize) .HeightOverride(ChipSize) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(InItem, &IAvaOutlinerItem::GetIconBrush) ] ] ])
43 Вызывает SetToolTipText(TAttribute<FText>(InItem, &IAvaOutlinerItem::GetDisplayName))
44 Вызывает SetBorderImage(TAttribute<const FSlateBrush*>(this, &SAvaOutlinerItemChip::GetItemBackgroundBrush))
```

<a id="sym-843343"></a>

## SAvaOutlinerItemChip::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 47 · function

```
int32 SAvaOutlinerItemChip::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 47–75

```
51 Записывает в LayerId значение SBorder::OnPaint(InArgs, InAllottedGeometry, InCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
52 Если (ItemDropZone.IsSet())
54   Объявляет — const FSlateBrush* const DropIndicatorBrush = GetDropIndicatorBrush(*ItemDropZone);
57   Объявляет — const FVector2f LocalSize(InAllottedGeometry.GetLocalSize());
58   Объявляет — const FVector2f Pivot(LocalSize * 0.5f);
59   Объявляет — const FVector2f RotatedLocalSize(LocalSize.Y, LocalSize.X);
62   Объявляет — FSlateLayoutTransform RotatedTransform(Pivot - RotatedLocalSize * 0.5f);
64   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements , LayerId++ , InAllottedGeometry.ToPaintGeometry(RotatedLocalSize, RotatedTransform) , DropIndicatorBrush , ESlateDrawEffect::None , -UE_HALF_PI // 90 deg CCW , RotatedLocalSize * 0.5f // Relative center to the flipped , FSlateDrawElement::RelativeToElement , DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint())
74 Возвращает LayerId
```

<a id="sym-843344"></a>

## SAvaOutlinerItemChip::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 77 · function

```
FReply SAvaOutlinerItemChip::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 77–91

```
79 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
81   Вызывает Press()
83   Объявляет — TSharedRef<SAvaOutlinerItemChip> This = SharedThis(this);
85   Возвращает FReply::Handled() .DetectDrag(This, InMouseEvent.GetEffectingButton()) .CaptureMouse(This) .SetUserFocus(This, EFocusCause::Mouse)
90 Возвращает FReply::Unhandled()
```

<a id="sym-843345"></a>

## SAvaOutlinerItemChip::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 93 · function

```
FReply SAvaOutlinerItemChip::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 93–130

```
95 Объявляет — FReply Reply = FReply::Unhandled();
97 Если (IsPressed() && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
99   Вызывает Release()
101   Если (OnItemChipClicked.IsBound())
103     Объявляет — bool bEventOverButton = IsHovered();
104     Если (!bEventOverButton && InMouseEvent.IsTouchEvent())
106       Записывает в bEventOverButton значение InGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition())
109     Если (bEventOverButton && HasMouseCapture())
111       Записывает в Reply значение OnItemChipClicked.Execute(ItemWeak.Pin(), InMouseEvent)
116   Если (!Reply.IsEventHandled())
118     Записывает в Reply значение FReply::Handled()
124 Если (Reply.GetMouseCaptor().IsValid() == false && HasMouseCapture())
126   Вызывает Reply.ReleaseMouseCapture()
129 Возвращает Reply
```

<a id="sym-843346"></a>

## SAvaOutlinerItemChip::OnMouseCaptureLost

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 132 · function

```
void SAvaOutlinerItemChip::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает Release()
```

<a id="sym-843347"></a>

## SAvaOutlinerItemChip::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 137 · function

```
FReply SAvaOutlinerItemChip::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 137–149

```
139 Объявляет — const FAvaOutlinerItemPtr Item = ItemWeak.Pin();
140 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
142 Если (!Item.IsValid() || !OutlinerView.IsValid())
144   Записывает в ItemDropZone значение TOptional<EItemDropZone>()
145   Возвращает FReply::Unhandled()
148 Возвращает OutlinerView->OnDragDetected(InGeometry, InMouseEvent, Item)
```

<a id="sym-843348"></a>

## SAvaOutlinerItemChip::OnDragOver

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 151 · function

```
FReply SAvaOutlinerItemChip::OnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 151–175

```
153 Объявляет — const FAvaOutlinerItemPtr Item = ItemWeak.Pin();
154 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
156 Если (!Item.IsValid() || !OutlinerView.IsValid())
158   Записывает в ItemDropZone значение TOptional<EItemDropZone>()
159   Возвращает FReply::Unhandled()
162 Объявляет — const FVector2f LocalPointerPosition = InGeometry.AbsoluteToLocal(InDragDropEvent.GetScreenSpacePosition());
164 Объявляет — const EItemDropZone ItemHoverZone = SAvaOutlinerItemChip::GetHoverZone(LocalPointerPosition , InGeometry.GetLocalSize());
167 Записывает в ItemDropZone значение OutlinerView->OnCanDrop(InDragDropEvent, ItemHoverZone, Item)
169 Если (ItemDropZone.IsSet() && OnValidDragOver.IsBound())
171   Вызывает OnValidDragOver.Execute(InGeometry, InDragDropEvent)
174 Возвращает FReply::Handled()
```

<a id="sym-843349"></a>

## SAvaOutlinerItemChip::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 177 · function

```
FReply SAvaOutlinerItemChip::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 177–196

```
179 Записывает в ItemDropZone значение TOptional<EItemDropZone>()
181 Объявляет — const FAvaOutlinerItemPtr Item = ItemWeak.Pin();
182 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
184 Если (!Item.IsValid() || !OutlinerView.IsValid())
186   Возвращает FReply::Unhandled()
189 Объявляет — const FVector2f LocalPointerPosition = InGeometry.AbsoluteToLocal(InDragDropEvent.GetScreenSpacePosition());
190 Объявляет — const EItemDropZone DropZone = SAvaOutlinerItemChip::GetHoverZone(LocalPointerPosition, InGeometry.GetLocalSize());
191 Если (OutlinerView->OnCanDrop(InDragDropEvent, DropZone, Item).IsSet())
193   Возвращает OutlinerView->OnDrop(InDragDropEvent, DropZone, Item)
195 Возвращает FReply::Unhandled()
```

<a id="sym-843350"></a>

## SAvaOutlinerItemChip::OnDragLeave

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 198 · function

```
void SAvaOutlinerItemChip::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

AST · строки 198–201

```
200 Записывает в ItemDropZone значение TOptional<EItemDropZone>()
```

<a id="sym-843351"></a>

## SAvaOutlinerItemChip::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 203 · function

```
bool SAvaOutlinerItemChip::IsSelected() const
```

AST · строки 203–210

```
205 Если (OutlinerViewWeak.IsValid() && ItemWeak.IsValid())
207   Возвращает OutlinerViewWeak.Pin()->IsItemSelected(ItemWeak.Pin())
209 Возвращает false
```

<a id="sym-843352"></a>

## SAvaOutlinerItemChip::GetItemBackgroundBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 212 · function

```
const FSlateBrush * SAvaOutlinerItemChip::GetItemBackgroundBrush() const
```

AST · строки 212–221

```
214 Объявляет — using namespace UE::AvaOutliner::Private;
216 Объявляет — const EStyleType StyleType = IsHovered() ? EStyleType::Hovered : EStyleType::Normal;
220 Возвращает &FStyleUtils::GetBrush(StyleType, IsSelected())
```

<a id="sym-843353"></a>

## SAvaOutlinerItemChip::GetDropIndicatorBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 223 · function

```
const FSlateBrush * SAvaOutlinerItemChip::GetDropIndicatorBrush(EItemDropZone InItemDropZone) const
```

AST · строки 223–239

```
225 Выбор ветви — switch (InItemDropZone)
227   Ветка EItemDropZone::AboveItem
228     Возвращает &ChipStyle->DropIndicator_Above
230   Ветка EItemDropZone::OntoItem
231     Возвращает &ChipStyle->DropIndicator_Onto
233   Ветка EItemDropZone::BelowItem
234     Возвращает &ChipStyle->DropIndicator_Below
236   Ветка default
237     Возвращает nullptr
238 Операция — ;
```

<a id="sym-843354"></a>

## SAvaOutlinerItemChip::Press

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 241 · function

```
void SAvaOutlinerItemChip::Press()
```

Выполняет присваивание bIsPressed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 241–244

```
243 Записывает в bIsPressed значение true
```

<a id="sym-843355"></a>

## SAvaOutlinerItemChip::Release

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 246 · function

```
void SAvaOutlinerItemChip::Release()
```

Выполняет присваивание bIsPressed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в bIsPressed значение false
```

<a id="sym-843356"></a>

## SAvaOutlinerItemChip::GetHoverZone

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.cpp, строка 251 · function

```
EItemDropZone SAvaOutlinerItemChip::GetHoverZone(const FVector2f & InLocalPosition,const FVector2f & InLocalSize)
```

AST · строки 251–271

```
255 Объявляет — constexpr float MinEdgeSize = 3.f;
256 Объявляет — constexpr float MaxEdgeSize = 10.f;
258 Объявляет — const float EdgeZoneSize = FMath::Clamp(InLocalSize.X * 0.25f, MinEdgeSize, MaxEdgeSize);
260 Если (InLocalPosition.X < EdgeZoneSize)
262   Возвращает EItemDropZone::AboveItem
265 Если (InLocalPosition.X > InLocalSize.X - EdgeZoneSize)
267   Возвращает EItemDropZone::BelowItem
270 Возвращает EItemDropZone::OntoItem
```

<a id="sym-843357"></a>

## SAvaOutlinerItemChip::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 23 · prototype

```
SAvaOutlinerItemChip::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnItemChipClicked,const FAvaOutlinerItemPtr & InItem,const FPointerEvent & InMouseEvent)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnItemChipClicked,const FAvaOutlinerItemPtr & InItem,const FPointerEvent & InMouseEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-843358"></a>

## SAvaOutlinerItemChip::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 25 · function

```
SAvaOutlinerItemChip::SLATE_BEGIN_ARGS(SAvaOutlinerItemChip)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-843359"></a>

## SAvaOutlinerItemChip::SLATE_EVENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 26 · prototype

```
SAvaOutlinerItemChip::SLATE_EVENT(FOnItemChipClicked,OnItemChipClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-843360"></a>

## SAvaOutlinerItemChip::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 36 · prototype

```
int32 SAvaOutlinerItemChip::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843343)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-843361"></a>

## SAvaOutlinerItemChip::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 39 · prototype

```
FReply SAvaOutlinerItemChip::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843344)

<a id="sym-843362"></a>

## SAvaOutlinerItemChip::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 40 · prototype

```
FReply SAvaOutlinerItemChip::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843345)

<a id="sym-843363"></a>

## SAvaOutlinerItemChip::OnMouseCaptureLost

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 41 · prototype

```
void SAvaOutlinerItemChip::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843346)

<a id="sym-843364"></a>

## SAvaOutlinerItemChip::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 42 · prototype

```
FReply SAvaOutlinerItemChip::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843347)

<a id="sym-843365"></a>

## SAvaOutlinerItemChip::OnDragOver

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 43 · prototype

```
FReply SAvaOutlinerItemChip::OnDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843348)

<a id="sym-843366"></a>

## SAvaOutlinerItemChip::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 44 · prototype

```
FReply SAvaOutlinerItemChip::OnDrop(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843349)

<a id="sym-843367"></a>

## SAvaOutlinerItemChip::OnDragLeave

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 45 · prototype

```
void SAvaOutlinerItemChip::OnDragLeave(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843350)

<a id="sym-843368"></a>

## SAvaOutlinerItemChip::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 48 · prototype

```
bool SAvaOutlinerItemChip::IsSelected() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843351)

<a id="sym-843369"></a>

## SAvaOutlinerItemChip::GetItemBackgroundBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 49 · prototype

```
const FSlateBrush * SAvaOutlinerItemChip::GetItemBackgroundBrush() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843352)

<a id="sym-843370"></a>

## SAvaOutlinerItemChip::GetDropIndicatorBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 50 · prototype

```
const FSlateBrush * SAvaOutlinerItemChip::GetDropIndicatorBrush(EItemDropZone InItemDropZone) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843353)

<a id="sym-843371"></a>

## SAvaOutlinerItemChip::IsPressed

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 53 · function

```
bool SAvaOutlinerItemChip::IsPressed() const
```

AST · строки 53–53

```
53 Возвращает bIsPressed
```

<a id="sym-843372"></a>

## SAvaOutlinerItemChip::Press

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 54 · prototype

```
void SAvaOutlinerItemChip::Press()
```

[Разбор связанной реализации](symbols-0844.md#sym-843354)

<a id="sym-843373"></a>

## SAvaOutlinerItemChip::Release

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 55 · prototype

```
void SAvaOutlinerItemChip::Release()
```

[Разбор связанной реализации](symbols-0844.md#sym-843355)

<a id="sym-843374"></a>

## SAvaOutlinerItemChip::GetHoverZone

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemChip.h, строка 57 · prototype

```
EItemDropZone SAvaOutlinerItemChip::GetHoverZone(const FVector2f & InLocalPosition,const FVector2f & InLocalSize)
```

[Разбор связанной реализации](symbols-0844.md#sym-843356)

<a id="sym-843375"></a>

## SAvaOutlinerItemList::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.cpp, строка 11 · function

```
void SAvaOutlinerItemList::Construct(const FArguments & InArgs,const FAvaOutlinerItemPtr & InParentItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 11–33

```
16 Записывает в TreeRowWeak значение InRow
17 Записывает в ParentItemWeak значение InParentItem
18 Записывает в OutlinerViewWeak значение InOutlinerView
20 Вызывает InOutlinerView->GetOnOutlinerViewRefreshed().AddSP(this, &SAvaOutlinerItemList::Refresh)
21 Вызывает InParentItem->OnExpansionChanged().AddSP(this, &SAvaOutlinerItemList::OnItemExpansionChanged)
23 Операция — ChildSlot .HAlign(EHorizontalAlignment::HAlign_Left) [ SAssignNew(ItemListBox, SScrollBox) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .Orientation(EOrientation::Orient_Horizontal) .ScrollBarThickness(FVector2D(2.f)) ]
32 Вызывает Refresh()
```

<a id="sym-843376"></a>

## SAvaOutlinerItemList::~SAvaOutlinerItemList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.cpp, строка 35 · function

```
SAvaOutlinerItemList::~SAvaOutlinerItemList()
```

AST · строки 35–45

```
37 Если (OutlinerViewWeak.IsValid())
39   Вызывает OutlinerViewWeak.Pin()->GetOnOutlinerViewRefreshed().RemoveAll(this)
41 Если (ParentItemWeak.IsValid())
43   Вызывает ParentItemWeak.Pin()->OnExpansionChanged().RemoveAll(this)
```

<a id="sym-843377"></a>

## SAvaOutlinerItemList::OnItemExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.cpp, строка 47 · function

```
void SAvaOutlinerItemList::OnItemExpansionChanged(const TSharedPtr<FAvaOutlinerView> & InOutlinerView,bool bInIsExpanded)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Refresh()
```

<a id="sym-843378"></a>

## SAvaOutlinerItemList::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.cpp, строка 52 · function

```
void SAvaOutlinerItemList::Refresh()
```

AST · строки 52–133

```
54 Вызывает ItemListBox->ClearChildren()
55 Вызывает ChildItemListWeak.Reset()
57 Объявляет — FAvaOutlinerItemPtr ParentItem = ParentItemWeak.Pin();
58 Объявляет — TSharedPtr<SAvaOutlinerTreeRow> TreeRow = TreeRowWeak.Pin();
59 Объявляет — TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
61 Если (!ParentItem.IsValid() || !OutlinerView.IsValid() || !TreeRow.IsValid())
63   Завершает вызов без значения
66 Объявляет — TSet<FAvaOutlinerItemPtr> DisallowedItems;
68 Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToDisallow;
72 Объявляет — static const TSet<FAvaOutlinerItemPtr> EmptySet;
73 Вызывает OutlinerView->GetChildrenOfItem(ParentItem, ItemsToDisallow, EAvaOutlinerItemViewMode::ItemTree, EmptySet)
77 Если (!EnumHasAllFlags(OutlinerView->GetViewItemFlags(ParentItem), EAvaOutlinerItemFlags::Expanded))
80   Вызывает ItemsToDisallow.RemoveAllSwap([](const FAvaOutlinerItemPtr& Child) { return !Child.IsValid() || !Child->CanBeTopLevel(); } , EAllowShrinking::No)
87 Вызывает DisallowedItems.Append(MoveTemp(ItemsToDisallow))
90 Объявляет — TArray<FAvaOutlinerItemPtr> Children;
91 Вызывает OutlinerView->GetChildrenOfItem(ParentItem, Children, EAvaOutlinerItemViewMode::HorizontalItemList, DisallowedItems)
95 Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToAdd;
97 Объявляет — const FAvaOutlinerView& OutlinerViewConstRef = *OutlinerView;
99 Цикл с условием — while (!Children.IsEmpty())
101   Объявляет — FAvaOutlinerItemPtr Child = Children.Pop();
103   Если (!Child.IsValid() || DisallowedItems.Contains(Child))
105     Переходит к следующей итерации — continue;
108   Если (Child->IsViewModeSupported(EAvaOutlinerItemViewMode::HorizontalItemList, OutlinerViewConstRef))
110     Вызывает ItemsToAdd.Add(Child)
112   Иначе
114     Вызывает OutlinerView->GetChildrenOfItem(Child, Children, EAvaOutlinerItemViewMode::HorizontalItemList, DisallowedItems)
118 Вызывает ChildItemListWeak.Reserve(ItemsToAdd.Num())
120 Цикл — for (int32 ItemIndex = ItemsToAdd.Num() - 1; ItemIndex >= 0; --ItemIndex)
122   Объявляет — const FAvaOutlinerItemPtr& Item = ItemsToAdd[ItemIndex];
123   Вызывает ChildItemListWeak.Add(Item)
124   Операция — ItemListBox->AddSlot() .Padding(0.f, 1.f) [ SNew(SAvaOutlinerItemChip, Item.ToSharedRef(), OutlinerView) .OnItemChipClicked(this, &SAvaOutlinerItemList::OnItemChipSelected) .ChipStyle(TreeRow->GetStyle()) .OnValidDragOver(this, &SAvaOutlinerItemList::OnItemChipValidDragOver) ]
```

<a id="sym-843379"></a>

## SAvaOutlinerItemList::Refresh::__anon3868eb840102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.cpp, строка 81 · function

```
SAvaOutlinerItemList::Refresh::__anon3868eb840102(const FAvaOutlinerItemPtr& Child)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — []
82 Возвращает !Child.IsValid() || !Child->CanBeTopLevel()
```

<a id="sym-843380"></a>

## SAvaOutlinerItemList::OnItemChipSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.cpp, строка 135 · function

```
FReply SAvaOutlinerItemList::OnItemChipSelected(const FAvaOutlinerItemPtr & InItem,const FPointerEvent & InMouseEvent)
```

AST · строки 135–214

```
137 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
138 Объявляет — const FAvaOutlinerItemPtr ParentItem = ParentItemWeak.Pin();
140 Если (!InItem.IsValid() || !OutlinerView.IsValid() || !ParentItem.IsValid())
142   Возвращает FReply::Unhandled()
145 Объявляет — TArray<FAvaOutlinerItemPtr> SelectedItems = OutlinerView->GetViewSelectedItems();
147 Объявляет — EAvaOutlinerItemSelectionFlags SelectionFlags = EAvaOutlinerItemSelectionFlags::SignalSelectionChange;
149 Если (InMouseEvent.IsControlDown())
152   Если (OutlinerView->IsItemSelected(InItem))
154     Вызывает SelectedItems.Remove(InItem)
155     Вызывает OutlinerView->SelectItems(MoveTemp(SelectedItems), SelectionFlags)
156     Возвращает FReply::Handled()
159   Обновляет SelectionFlags операцией |= с EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection
163 Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToSelect { InItem };
165 Если (InMouseEvent.IsShiftDown() && !SelectedItems.IsEmpty())
168   Обновляет SelectionFlags операцией |= с EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection
170   Объявляет — int32 StartIndex = INDEX_NONE;
174   Цикл — for (int32 ItemIndex = SelectedItems.Num() - 1; ItemIndex >= 0; --ItemIndex)
176     Записывает в StartIndex значение ChildItemListWeak.Find(SelectedItems[ItemIndex])
177     Если (StartIndex != INDEX_NONE)
179       Выходит из ближайшего цикла или switch — break;
184   Если (StartIndex != INDEX_NONE)
186     Объявляет — int32 TargetIndex = ChildItemListWeak.Find(InItem);
188     Записывает в StartIndex значение FMath::Clamp(StartIndex, 0, ChildItemListWeak.Num())
189     Записывает в TargetIndex значение FMath::Clamp(TargetIndex, 0, ChildItemListWeak.Num())
192     Если (TargetIndex < StartIndex)
194       Вызывает Swap(StartIndex, TargetIndex)
198     Вызывает ItemsToSelect.Empty(TargetIndex - StartIndex)
200     Цикл — for (int32 ItemIndex = StartIndex; ItemIndex <= TargetIndex; ++ItemIndex)
202       Вызывает ItemsToSelect.Add(ChildItemListWeak[ItemIndex].Pin())
205     Если (TargetIndex < StartIndex)
207       Вызывает Algo::Reverse(ItemsToSelect)
212 Вызывает OutlinerView->SelectItems(MoveTemp(ItemsToSelect), SelectionFlags)
213 Возвращает FReply::Handled()
```

<a id="sym-843381"></a>

## SAvaOutlinerItemList::OnItemChipValidDragOver

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.cpp, строка 216 · function

```
FReply SAvaOutlinerItemList::OnItemChipValidDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 216–229

```
218 Объявляет — TSharedPtr<SAvaOutlinerTreeRow> TreeRow = TreeRowWeak.Pin();
219 Если (!TreeRow.IsValid())
221   Возвращает FReply::Unhandled()
226 Вызывает TreeRow->OnDragLeave(InDragDropEvent)
228 Возвращает FReply::Handled()
```

<a id="sym-843382"></a>

## SAvaOutlinerItemList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.h, строка 16 · function

```
SAvaOutlinerItemList::SLATE_BEGIN_ARGS(SAvaOutlinerItemList)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-843383"></a>

## SAvaOutlinerItemList::~SAvaOutlinerItemList

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.h, строка 19 · prototype

```
SLATE_END_ARGS () SAvaOutlinerItemList::~SAvaOutlinerItemList()
```

Реализация для этой записи пока не установлена.

<a id="sym-843384"></a>

## SAvaOutlinerItemList::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.h, строка 21 · prototype

```
void SAvaOutlinerItemList::Construct(const FArguments & InArgs,const FAvaOutlinerItemPtr & InParentItem,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843375)

<a id="sym-843385"></a>

## SAvaOutlinerItemList::OnItemExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.h, строка 26 · prototype

```
void SAvaOutlinerItemList::OnItemExpansionChanged(const TSharedPtr<FAvaOutlinerView> & InOutlinerView,bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0844.md#sym-843377)

<a id="sym-843386"></a>

## SAvaOutlinerItemList::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.h, строка 28 · prototype

```
void SAvaOutlinerItemList::Refresh()
```

[Разбор связанной реализации](symbols-0844.md#sym-843378)

<a id="sym-843387"></a>

## SAvaOutlinerItemList::OnItemChipSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.h, строка 30 · prototype

```
FReply SAvaOutlinerItemList::OnItemChipSelected(const FAvaOutlinerItemPtr & InItem,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843380)

<a id="sym-843388"></a>

## SAvaOutlinerItemList::OnItemChipValidDragOver

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerItemList.h, строка 32 · prototype

```
FReply SAvaOutlinerItemList::OnItemChipValidDragOver(const FGeometry & InGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843381)

<a id="sym-843389"></a>

## SAvaOutlinerLabelComponent::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelComponent.cpp, строка 12 · function

```
void SAvaOutlinerLabelComponent::Construct(const FArguments & InArgs,const TSharedRef<FAvaOutlinerComponent> & InItem,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 12–17

```
16 Вызывает SAvaOutlinerLabelItem::Construct(SAvaOutlinerLabelItem::FArguments(), InItem, InRow)
```

<a id="sym-843390"></a>

## SAvaOutlinerLabelComponent::GetTextBlockStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelComponent.cpp, строка 19 · function

```
const FInlineEditableTextBlockStyle * SAvaOutlinerLabelComponent::GetTextBlockStyle() const
```

AST · строки 19–29

```
21 Объявляет — static FInlineEditableTextBlockStyle Style = *SAvaOutlinerLabelItem::GetTextBlockStyle();
22 Объявляет — static bool bFontSet = false;
23 Если (!bFontSet)
25   Записывает в Style.TextStyle.Font значение DEFAULT_FONT("Italic", 10)
26   Записывает в bFontSet значение true
28 Возвращает &Style
```

<a id="sym-843391"></a>

## SAvaOutlinerLabelComponent::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelComponent.h, строка 12 · function

```
SAvaOutlinerLabelComponent::SLATE_BEGIN_ARGS(SAvaOutlinerLabelComponent)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-843392"></a>

## SAvaOutlinerLabelComponent::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelComponent.h, строка 13 · prototype

```
SAvaOutlinerLabelComponent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843393"></a>

## SAvaOutlinerLabelComponent::GetTextBlockStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelComponent.h, строка 19 · prototype

```
const FInlineEditableTextBlockStyle * SAvaOutlinerLabelComponent::GetTextBlockStyle() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843390)

<a id="sym-843394"></a>

## SAvaOutlinerLabelItem::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 16 · function

```
void SAvaOutlinerLabelItem::Construct(const FArguments & InArgs,const TSharedRef<IAvaOutlinerItem> & InItem,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 16–82

```
20 Записывает в ItemWeak значение InItem
21 Записывает в HighlightText значение InRow->GetHighlightText()
22 Записывает в OutlinerViewWeak значение InRow->GetOutlinerView()
24 Вызывает InItem->OnRenameAction().AddSP(this, &SAvaOutlinerLabelItem::OnRenameAction)
26 Операция — ChildSlot [ SNew(SBox) .MinDesiredHeight(25) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SAvaOutlinerExpanderArrow, InRow) .ExpanderArrowArgs(SExpanderArrow::FArguments() .IndentAmount(12) .ShouldDrawWires(true)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 1.f, 6.f, 1.f)) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .IsEnabled(this, &SAvaOutlinerLabelItem::IsItemEnabled) .Image(InItem, &IAvaOutlinerItem::GetIconBrush) .ToolTipText(InItem, &IAvaOutlinerItem::GetIconTooltipText) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .IsEnabled(this, &SAvaOutlinerLabelItem::IsItemEnabled) .Text(InItem, &IAvaOutlinerItem::GetDisplayName) .Style(GetTextBlockStyle()) .HighlightText(HighlightText) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .ColorAndOpacity(this, &SAvaOutlinerLabelItem::GetForegroundColor) .OnTextCommitted(this, &SAvaOutlinerLabelItem::OnLabelTextCommitted) .OnVerifyTextChanged(this, &SAvaOutlinerLabelItem::OnVerifyItemLabelChanged) .OnEnterEditingMode(this, &SAvaOutlinerLabelItem::OnEnterEditingMode) .OnExitEditingMode(this, &SAvaOutlinerLabelItem::OnExitEditingMode) .IsSelected(FIsSelected::CreateSP(InRow, &SAvaOutlinerTreeRow::IsSelectedExclusively)) .IsReadOnly(this, &SAvaOutlinerLabelItem::IsReadOnly) ] ] ] ]
```

<a id="sym-843395"></a>

## SAvaOutlinerLabelItem::IsReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 84 · function

```
bool SAvaOutlinerLabelItem::IsReadOnly() const
```

AST · строки 84–92

```
86 Объявляет — const FAvaOutlinerItemPtr Item = ItemWeak.Pin();
88 Возвращает !Item.IsValid() || !Item->CanRename() || !OutlinerViewWeak.IsValid() || OutlinerViewWeak.Pin()->IsItemReadOnly(Item)
```

<a id="sym-843396"></a>

## SAvaOutlinerLabelItem::IsItemEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 94 · function

```
bool SAvaOutlinerLabelItem::IsItemEnabled() const
```

AST · строки 94–101

```
96 Если (ItemWeak.IsValid() && OutlinerViewWeak.IsValid())
98   Возвращает !OutlinerViewWeak.Pin()->IsItemReadOnly(ItemWeak.Pin())
100 Возвращает false
```

<a id="sym-843397"></a>

## SAvaOutlinerLabelItem::OnVerifyItemLabelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 103 · function

```
bool SAvaOutlinerLabelItem::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

Возвращает результат FActorEditorUtils::ValidateActorName с аргументами InLabel, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FActorEditorUtils::ValidateActorName(InLabel, OutErrorMessage)
```

<a id="sym-843398"></a>

## SAvaOutlinerLabelItem::OnLabelTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 108 · function

```
void SAvaOutlinerLabelItem::OnLabelTextCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 108–127

```
110 Если (const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin())
112   Выбор ветви — switch (InCommitInfo)
114     Ветка ETextCommit::OnEnter
115     Ветка ETextCommit::OnUserMovedFocus
116       Вызывает RenameItem(InLabel)
117       Вызывает Item->OnRenameAction().Broadcast(EAvaOutlinerRenameAction::Completed, OutlinerViewWeak.Pin())
118       Выходит из ближайшего цикла или switch — break;
120     Ветка ETextCommit::Default
121     Ветка ETextCommit::OnCleared
122     Ветка default
123       Вызывает Item->OnRenameAction().Broadcast(EAvaOutlinerRenameAction::Cancelled, OutlinerViewWeak.Pin())
124       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-843399"></a>

## SAvaOutlinerLabelItem::RenameItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 129 · function

```
void SAvaOutlinerLabelItem::RenameItem(const FText & InLabel)
```

AST · строки 129–139

```
131 Если (TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin())
133   Объявляет — const bool bRenameSuccessful = Item->Rename(InLabel.ToString());
134   Если (bRenameSuccessful && OutlinerViewWeak.IsValid())
136     Вызывает OutlinerViewWeak.Pin()->SetKeyboardFocus()
```

<a id="sym-843400"></a>

## SAvaOutlinerLabelItem::OnRenameAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 141 · function

```
void SAvaOutlinerLabelItem::OnRenameAction(EAvaOutlinerRenameAction InRenameAction,const TSharedPtr<FAvaOutlinerView> & InOutlinerView) const
```

AST · строки 141–147

```
143 Если (InRenameAction == EAvaOutlinerRenameAction::Requested && InOutlinerView == OutlinerViewWeak)
145   Вызывает InlineTextBlock->EnterEditingMode()
```

<a id="sym-843401"></a>

## SAvaOutlinerLabelItem::OnEnterEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 149 · function

```
void SAvaOutlinerLabelItem::OnEnterEditingMode()
```

Выполняет присваивание bInEditingMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в bInEditingMode значение true
```

<a id="sym-843402"></a>

## SAvaOutlinerLabelItem::OnExitEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 154 · function

```
void SAvaOutlinerLabelItem::OnExitEditingMode()
```

Выполняет присваивание bInEditingMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в bInEditingMode значение false
```

<a id="sym-843403"></a>

## SAvaOutlinerLabelItem::GetTextBlockStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.cpp, строка 159 · function

```
const FInlineEditableTextBlockStyle * SAvaOutlinerLabelItem::GetTextBlockStyle() const
```

AST · строки 159–162

```
161 Возвращает &FCoreStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle")
```

<a id="sym-843404"></a>

## SAvaOutlinerLabelItem::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 19 · function

```
SAvaOutlinerLabelItem::SLATE_BEGIN_ARGS(SAvaOutlinerLabelItem)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-843405"></a>

## SAvaOutlinerLabelItem::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 20 · prototype

```
SAvaOutlinerLabelItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843406"></a>

## SAvaOutlinerLabelItem::IsReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 26 · prototype

```
bool SAvaOutlinerLabelItem::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843395)

<a id="sym-843407"></a>

## SAvaOutlinerLabelItem::IsItemEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 28 · prototype

```
bool SAvaOutlinerLabelItem::IsItemEnabled() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843396)

<a id="sym-843408"></a>

## SAvaOutlinerLabelItem::OnVerifyItemLabelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 30 · prototype

```
bool SAvaOutlinerLabelItem::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0844.md#sym-843397)

<a id="sym-843409"></a>

## SAvaOutlinerLabelItem::OnLabelTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 32 · prototype

```
void SAvaOutlinerLabelItem::OnLabelTextCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0844.md#sym-843398)

<a id="sym-843410"></a>

## SAvaOutlinerLabelItem::RenameItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 33 · prototype

```
void SAvaOutlinerLabelItem::RenameItem(const FText & InLabel)
```

[Разбор связанной реализации](symbols-0844.md#sym-843399)

<a id="sym-843411"></a>

## SAvaOutlinerLabelItem::OnRenameAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 35 · prototype

```
void SAvaOutlinerLabelItem::OnRenameAction(EAvaOutlinerRenameAction InRenameAction,const TSharedPtr<FAvaOutlinerView> & InOutlinerView) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843400)

<a id="sym-843412"></a>

## SAvaOutlinerLabelItem::OnEnterEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 37 · prototype

```
void SAvaOutlinerLabelItem::OnEnterEditingMode()
```

[Разбор связанной реализации](symbols-0844.md#sym-843401)

<a id="sym-843413"></a>

## SAvaOutlinerLabelItem::OnExitEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 38 · prototype

```
void SAvaOutlinerLabelItem::OnExitEditingMode()
```

[Разбор связанной реализации](symbols-0844.md#sym-843402)

<a id="sym-843414"></a>

## SAvaOutlinerLabelItem::GetTextBlockStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLabelItem.h, строка 40 · prototype

```
const FInlineEditableTextBlockStyle * SAvaOutlinerLabelItem::GetTextBlockStyle() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843403)

<a id="sym-843415"></a>

## UE::AvaOutliner::Private::FLockDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 16 · prototype

```
UE::AvaOutliner::Private::FLockDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLockDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-843416"></a>

## UE::AvaOutliner::Private::FLockDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 25 · function

```
TSharedPtr<SWidget> UE::AvaOutliner::Private::FLockDragDropOp::GetDefaultDecorator() const
```

AST · строки 25–28

```
27 Возвращает SNullWidget::NullWidget
```

<a id="sym-843417"></a>

## UE::AvaOutliner::Private::FLockDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 31 · function

```
TSharedRef<FLockDragDropOp> UE::AvaOutliner::Private::FLockDragDropOp::New(bool bShouldLock,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 31–38

```
33 Объявляет — TSharedRef<FLockDragDropOp> Operation = MakeShared<FLockDragDropOp>();
34 Записывает в Operation->bShouldLock значение bShouldLock
35 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
36 Вызывает Operation->Construct()
37 Возвращает Operation
```

<a id="sym-843418"></a>

## UE::AvaOutliner::Private::IsItemLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 41 · function

```
bool UE::AvaOutliner::Private::IsItemLocked(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 41–44

```
43 Возвращает InItem.IsValid() && InItem->IsLocked()
```

<a id="sym-843419"></a>

## UE::AvaOutliner::Private::SetItemLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 46 · function

```
void UE::AvaOutliner::Private::SetItemLocked(const FAvaOutlinerItemPtr & InItem,const bool bInLocked)
```

AST · строки 46–52

```
48 Если (InItem.IsValid() && InItem->IsLocked() != bInLocked)
50   Вызывает InItem->SetLocked(bInLocked)
```

<a id="sym-843420"></a>

## SAvaOutlinerLock::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 55 · function

```
void SAvaOutlinerLock::Construct(const FArguments & InArgs,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const FAvaOutlinerItemPtr & InItem,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 55–69

```
60 Записывает в ItemWeak значение InItem
61 Записывает в RowWeak значение InRow
62 Записывает в OutlinerViewWeak значение InOutlinerView
63 Записывает в LockedBrush значение FAppStyle::GetBrush(TEXT("Icons.Lock"))
64 Записывает в UnlockedBrush значение FAppStyle::GetBrush(TEXT("Icons.Unlock"))
66 Вызывает SImage::Construct(SImage::FArguments() .ColorAndOpacity(this, &SAvaOutlinerLock::GetForegroundColor) .Image(this, &SAvaOutlinerLock::GetBrush))
```

<a id="sym-843421"></a>

## SAvaOutlinerLock::GetForegroundColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 71 · function

```
FSlateColor SAvaOutlinerLock::GetForegroundColor() const
```

AST · строки 71–101

```
73 Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
75 Если (!Item.IsValid())
77   Возвращает FSlateColor::UseForeground()
80 Объявляет — const bool bIsItemSelected = OutlinerViewWeak.IsValid() && OutlinerViewWeak.Pin()->IsItemSelected(Item.ToSharedRef());
83 Объявляет — const bool bIsItemHovered = RowWeak.IsValid() && RowWeak.Pin()->IsHovered();
86 Объявляет — const bool bAlwaysShowLock = UAvaOutlinerSettings::Get()->ShouldAlwaysShowLockState();
90 Если (!bAlwaysShowLock && !IsItemLocked() && !bIsItemSelected && !bIsItemHovered)
92   Возвращает FLinearColor::Transparent
95 Если (IsHovered() && !bIsItemSelected)
97   Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
100 Возвращает FSlateColor::UseForeground()
```

<a id="sym-843422"></a>

## SAvaOutlinerLock::SetItemLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 103 · function

```
void SAvaOutlinerLock::SetItemLocked(bool bInLocked)
```

AST · строки 103–106

```
105 Вызывает UE::AvaOutliner::Private::SetItemLocked(ItemWeak.Pin(), bInLocked)
```

<a id="sym-843423"></a>

## SAvaOutlinerLock::IsItemLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 108 · function

```
bool SAvaOutlinerLock::IsItemLocked() const
```

AST · строки 108–111

```
110 Возвращает UE::AvaOutliner::Private::IsItemLocked(ItemWeak.Pin())
```

<a id="sym-843424"></a>

## SAvaOutlinerLock::GetBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 113 · function

```
const FSlateBrush * SAvaOutlinerLock::GetBrush() const
```

AST · строки 113–116

```
115 Возвращает IsItemLocked() ? LockedBrush : UnlockedBrush
```

<a id="sym-843425"></a>

## SAvaOutlinerLock::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 118 · function

```
FReply SAvaOutlinerLock::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 118–125

```
120 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
122   Возвращает FReply::Handled().BeginDragDrop(UE::AvaOutliner::Private::FLockDragDropOp::New(IsItemLocked(), UndoTransaction))
124 Возвращает FReply::Unhandled()
```

<a id="sym-843426"></a>

## SAvaOutlinerLock::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 127 · function

```
void SAvaOutlinerLock::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 127–134

```
129 Объявляет — using namespace UE::AvaOutliner::Private;
130 Если (const TSharedPtr<FLockDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FLockDragDropOp>())
132   Вызывает SetItemLocked(DragDropOp->bShouldLock)
```

<a id="sym-843427"></a>

## SAvaOutlinerLock::HandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 136 · function

```
FReply SAvaOutlinerLock::HandleClick()
```

AST · строки 136–168

```
138 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
139 Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
141 Если (!OutlinerView.IsValid() || !Item.IsValid())
143   Возвращает FReply::Unhandled()
147 Записывает в UndoTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetOutlinerItemLock", "Set Item Lock"))
149 Объявляет — const bool bLockItem = !IsItemLocked();
152 Если (OutlinerView->IsItemSelected(Item.ToSharedRef()))
154   Перебор — for (TSharedPtr<IAvaOutlinerItem>& SelectedItem : OutlinerView->GetViewSelectedItems())
156     Если (UE::AvaOutliner::Private::IsItemLocked(SelectedItem) != bLockItem)
158       Вызывает UE::AvaOutliner::Private::SetItemLocked(SelectedItem, bLockItem)
162 Иначе
164   Вызывает SetItemLocked(bLockItem)
167 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-843428"></a>

## SAvaOutlinerLock::OnMouseButtonDoubleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 170 · function

```
FReply SAvaOutlinerLock::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает HandleClick()
```

<a id="sym-843429"></a>

## SAvaOutlinerLock::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 175 · function

```
FReply SAvaOutlinerLock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 175–182

```
177 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
179   Возвращает FReply::Unhandled()
181 Возвращает HandleClick()
```

<a id="sym-843430"></a>

## SAvaOutlinerLock::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 184 · function

```
FReply SAvaOutlinerLock::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 184–192

```
186 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
188   Вызывает UndoTransaction.Reset()
189   Возвращает FReply::Handled()
191 Возвращает FReply::Unhandled()
```

<a id="sym-843431"></a>

## SAvaOutlinerLock::OnMouseCaptureLost

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.cpp, строка 194 · function

```
void SAvaOutlinerLock::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает UndoTransaction.Reset()
```

<a id="sym-843432"></a>

## SAvaOutlinerLock::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 22 · function

```
SAvaOutlinerLock::SLATE_BEGIN_ARGS(SAvaOutlinerLock)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-843433"></a>

## SAvaOutlinerLock::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 23 · prototype

```
SAvaOutlinerLock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843434"></a>

## SAvaOutlinerLock::GetForegroundColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 30 · prototype

```
FSlateColor SAvaOutlinerLock::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843421)

<a id="sym-843435"></a>

## SAvaOutlinerLock::SetItemLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 32 · prototype

```
void SAvaOutlinerLock::SetItemLocked(bool bInLocked)
```

[Разбор связанной реализации](symbols-0844.md#sym-843422)

<a id="sym-843436"></a>

## SAvaOutlinerLock::IsItemLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 34 · prototype

```
bool SAvaOutlinerLock::IsItemLocked() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843423)

<a id="sym-843437"></a>

## SAvaOutlinerLock::GetBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 36 · prototype

```
const FSlateBrush * SAvaOutlinerLock::GetBrush() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843424)

<a id="sym-843438"></a>

## SAvaOutlinerLock::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 38 · prototype

```
FReply SAvaOutlinerLock::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843425)

<a id="sym-843439"></a>

## SAvaOutlinerLock::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 41 · prototype

```
void SAvaOutlinerLock::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843426)

Комментарий исходника

```
If a lock drag drop operation has entered this widget, set its item to the new lock state
```

<a id="sym-843440"></a>

## SAvaOutlinerLock::HandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 43 · prototype

```
FReply SAvaOutlinerLock::HandleClick()
```

[Разбор связанной реализации](symbols-0844.md#sym-843427)

<a id="sym-843441"></a>

## SAvaOutlinerLock::OnMouseButtonDoubleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 45 · prototype

```
FReply SAvaOutlinerLock::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843428)

<a id="sym-843442"></a>

## SAvaOutlinerLock::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 47 · prototype

```
FReply SAvaOutlinerLock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843429)

<a id="sym-843443"></a>

## SAvaOutlinerLock::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 49 · prototype

```
FReply SAvaOutlinerLock::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843430)

<a id="sym-843444"></a>

## SAvaOutlinerLock::OnMouseCaptureLost

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerLock.h, строка 51 · prototype

```
void SAvaOutlinerLock::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843431)

<a id="sym-843445"></a>

## SAvaOutlinerTag::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerTag.cpp, строка 9 · function

```
void SAvaOutlinerTag::Construct(const FArguments & InArgs,const FAvaOutlinerItemPtr & InItem,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 9–28

```
13 Записывает в Item значение InItem
14 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaOutlinerTag::GetText) .HighlightText(InRow->GetHighlightText()) .Justification(ETextJustify::Left) ] ]
```

<a id="sym-843446"></a>

## SAvaOutlinerTag::GetText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerTag.cpp, строка 30 · function

```
FText SAvaOutlinerTag::GetText() const
```

AST · строки 30–47

```
32 Если (Item.IsValid())
34   Объявляет — TArray<FName> Tags = Item.Pin()->GetTags();
35   Объявляет — FString Output;
36   Перебор — for (FName T : Tags)
38     Если (!Output.IsEmpty())
40       Обновляет Output операцией += с TEXT(", ")
42     Обновляет Output операцией += с T.ToString()
44   Возвращает FText::FromString(Output)
46 Возвращает FText::GetEmpty()
```

<a id="sym-843447"></a>

## SAvaOutlinerTag::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerTag.h, строка 13 · function

```
SAvaOutlinerTag::SLATE_BEGIN_ARGS(SAvaOutlinerTag)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-843448"></a>

## SAvaOutlinerTag::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerTag.h, строка 14 · prototype

```
SAvaOutlinerTag::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843449"></a>

## SAvaOutlinerTag::GetText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerTag.h, строка 20 · prototype

```
FText SAvaOutlinerTag::GetText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843446)

<a id="sym-843450"></a>

## UE::AvaOutliner::Private::FVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 18 · prototype

```
UE::AvaOutliner::Private::FVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE(FVisibilityDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-843451"></a>

## UE::AvaOutliner::Private::FVisibilityDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 27 · function

```
TSharedPtr<SWidget> UE::AvaOutliner::Private::FVisibilityDragDropOp::GetDefaultDecorator() const
```

AST · строки 27–30

```
29 Возвращает SNullWidget::NullWidget
```

<a id="sym-843452"></a>

## UE::AvaOutliner::Private::FVisibilityDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 33 · function

```
TSharedRef<FVisibilityDragDropOp> UE::AvaOutliner::Private::FVisibilityDragDropOp::New(const bool bHidden,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 33–40

```
35 Объявляет — TSharedRef<FVisibilityDragDropOp> Operation = MakeShared<FVisibilityDragDropOp>();
36 Записывает в Operation->bHidden значение bHidden
37 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
38 Вызывает Operation->Construct()
39 Возвращает Operation
```

<a id="sym-843453"></a>

## UE::AvaOutliner::Private::IsItemVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 44 · function

```
bool UE::AvaOutliner::Private::IsItemVisible(const FAvaOutlinerItemPtr & Item,const TSharedPtr<FAvaOutlinerVisibilityColumn> & Column)
```

AST · строки 44–49

```
46 Возвращает Column.IsValid() && Item.IsValid() ? Column->IsItemVisible(Item) : false
```

<a id="sym-843454"></a>

## SAvaOutlinerVisibility::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 52 · function

```
void SAvaOutlinerVisibility::Construct(const FArguments & InArgs,const TSharedRef<FAvaOutlinerVisibilityColumn> & InColumn,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const FAvaOutlinerItemPtr & InItem,const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 52–72

```
58 Записывает в ItemWeak значение InItem
59 Записывает в RowWeak значение InRow
60 Записывает в ColumnWeak значение InColumn
61 Записывает в OutlinerViewWeak значение InOutlinerView
63 Вызывает SImage::Construct(SImage::FArguments() .IsEnabled(this, &SAvaOutlinerVisibility::IsVisibilityWidgetEnabled) .ColorAndOpacity(this, &SAvaOutlinerVisibility::GetForegroundColor) .Image(this, &SAvaOutlinerVisibility::GetBrush))
68 Записывает в VisibleHoveredBrush значение FAppStyle::GetBrush(TEXT("Level.VisibleHighlightIcon16x"))
69 Записывает в VisibleNotHoveredBrush значение FAppStyle::GetBrush(TEXT("Level.VisibleIcon16x"))
70 Записывает в NotVisibleHoveredBrush значение FAppStyle::GetBrush(TEXT("Level.NotVisibleHighlightIcon16x"))
71 Записывает в NotVisibleNotHoveredBrush значение FAppStyle::GetBrush(TEXT("Level.NotVisibleIcon16x"))
```

<a id="sym-843455"></a>

## SAvaOutlinerVisibility::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 74 · function

```
FReply SAvaOutlinerVisibility::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 74–82

```
76 Объявляет — using namespace UE::AvaOutliner::Private;
77 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
79   Возвращает FReply::Handled().BeginDragDrop(FVisibilityDragDropOp::New(!IsItemVisible(), UndoTransaction))
81 Возвращает FReply::Unhandled()
```

<a id="sym-843456"></a>

## SAvaOutlinerVisibility::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 85 · function

```
void SAvaOutlinerVisibility::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 85–93

```
87 Объявляет — using namespace UE::AvaOutliner::Private;
88 Объявляет — const TSharedPtr<FVisibilityDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FVisibilityDragDropOp>();
89 Если (DragDropOp.IsValid())
91   Вызывает SetIsVisible(!DragDropOp->bHidden)
```

<a id="sym-843457"></a>

## SAvaOutlinerVisibility::HandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 95 · function

```
FReply SAvaOutlinerVisibility::HandleClick()
```

AST · строки 95–134

```
97 Если (!IsVisibilityWidgetEnabled())
99   Возвращает FReply::Unhandled()
102 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
103 Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
104 Объявляет — const TSharedPtr<FAvaOutlinerVisibilityColumn> Column = ColumnWeak.Pin();
106 Если (!OutlinerView.IsValid() || !Item.IsValid() || !Column.IsValid())
108   Возвращает FReply::Unhandled()
112 Записывает в UndoTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetOutlinerItemVisibility", "Set Item Visibility"))
114 Объявляет — const bool bVisible = !IsItemVisible();
117 Если (OutlinerView->IsItemSelected(Item.ToSharedRef()))
119   Перебор — for (TSharedPtr<IAvaOutlinerItem>& SelectedItem : OutlinerView->GetViewSelectedItems())
121     Если (UE::AvaOutliner::Private::IsItemVisible(SelectedItem, Column) != bVisible)
123       Вызывает OnSetItemVisibility(SelectedItem, bVisible)
126   Вызывает GEditor->RedrawAllViewports()
128 Иначе
130   Вызывает SetIsVisible(bVisible)
133 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-843458"></a>

## SAvaOutlinerVisibility::OnMouseButtonDoubleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 136 · function

```
FReply SAvaOutlinerVisibility::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает HandleClick()
```

<a id="sym-843459"></a>

## SAvaOutlinerVisibility::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 142 · function

```
FReply SAvaOutlinerVisibility::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 142–150

```
144 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
146   Возвращает FReply::Unhandled()
149 Возвращает HandleClick()
```

<a id="sym-843460"></a>

## SAvaOutlinerVisibility::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 153 · function

```
FReply SAvaOutlinerVisibility::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 153–162

```
155 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
157   Вызывает UndoTransaction.Reset()
158   Возвращает FReply::Handled()
161 Возвращает FReply::Unhandled()
```

<a id="sym-843461"></a>

## SAvaOutlinerVisibility::OnMouseCaptureLost

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 165 · function

```
void SAvaOutlinerVisibility::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает UndoTransaction.Reset()
```

<a id="sym-843462"></a>

## SAvaOutlinerVisibility::GetVisibilityType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 170 · function

```
EAvaOutlinerVisibilityType SAvaOutlinerVisibility::GetVisibilityType() const
```

AST · строки 170–177

```
172 Если (ColumnWeak.IsValid())
174   Возвращает ColumnWeak.Pin()->GetVisibilityType()
176 Возвращает EAvaOutlinerVisibilityType::None
```

<a id="sym-843463"></a>

## SAvaOutlinerVisibility::GetBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 180 · function

```
const FSlateBrush * SAvaOutlinerVisibility::GetBrush() const
```

AST · строки 180–187

```
182 Если (IsItemVisible())
184   Возвращает IsHovered() ? VisibleHoveredBrush : VisibleNotHoveredBrush
186 Возвращает IsHovered() ? NotVisibleHoveredBrush : NotVisibleNotHoveredBrush
```

<a id="sym-843464"></a>

## SAvaOutlinerVisibility::GetForegroundColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 189 · function

```
FSlateColor SAvaOutlinerVisibility::GetForegroundColor() const
```

AST · строки 189–219

```
191 Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
193 Если (!Item.IsValid())
195   Возвращает FSlateColor::UseForeground()
198 Объявляет — const bool bIsItemSelected = OutlinerViewWeak.IsValid() && OutlinerViewWeak.Pin()->IsItemSelected(Item.ToSharedRef());
201 Объявляет — const bool bIsItemHovered = RowWeak.IsValid() && RowWeak.Pin()->IsHovered();
204 Объявляет — const bool bAlwaysShowVisibility = UAvaOutlinerSettings::Get()->ShouldAlwaysShowVisibilityState();
208 Если (!bAlwaysShowVisibility && IsItemVisible() && !bIsItemSelected && !bIsItemHovered)
210   Возвращает FLinearColor::Transparent
213 Если (IsHovered() && !bIsItemSelected)
215   Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
218 Возвращает FSlateColor::UseForeground()
```

<a id="sym-843465"></a>

## SAvaOutlinerVisibility::IsItemVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 222 · function

```
bool SAvaOutlinerVisibility::IsItemVisible() const
```

AST · строки 222–225

```
224 Возвращает UE::AvaOutliner::Private::IsItemVisible(ItemWeak.Pin(), ColumnWeak.Pin())
```

<a id="sym-843466"></a>

## SAvaOutlinerVisibility::SetIsVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 228 · function

```
void SAvaOutlinerVisibility::SetIsVisible(const bool bVisible)
```

AST · строки 228–239

```
230 Объявляет — const FAvaOutlinerItemPtr Item = ItemWeak.Pin();
232 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
233 Если (Item.IsValid() && OutlinerView.IsValid() && IsItemVisible() != bVisible)
235   Вызывает OnSetItemVisibility(Item, bVisible)
236   Вызывает OutlinerView->Refresh()
237   Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-843467"></a>

## SAvaOutlinerVisibility::OnSetItemVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.cpp, строка 241 · function

```
void SAvaOutlinerVisibility::OnSetItemVisibility(const FAvaOutlinerItemPtr & Item,const bool bNewVisibility)
```

AST · строки 241–252

```
244 Вызывает Item->OnVisibilityChanged(GetVisibilityType(), bNewVisibility)
245 Перебор — for (const FAvaOutlinerItemPtr& Child : Item->GetChildren())
247   Если (Child.IsValid() && Child->CanReceiveParentVisibilityPropagation())
249     Вызывает OnSetItemVisibility(Child, bNewVisibility)
```

<a id="sym-843468"></a>

## SAvaOutlinerVisibility::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 17 · function

```
SAvaOutlinerVisibility::SLATE_BEGIN_ARGS(SAvaOutlinerVisibility)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-843469"></a>

## SAvaOutlinerVisibility::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 18 · prototype

```
SAvaOutlinerVisibility::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843470"></a>

## SAvaOutlinerVisibility::IsVisibilityWidgetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 28 · function

```
bool SAvaOutlinerVisibility::IsVisibilityWidgetEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-843471"></a>

## SAvaOutlinerVisibility::GetVisibilityType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 30 · prototype

```
EAvaOutlinerVisibilityType SAvaOutlinerVisibility::GetVisibilityType() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843462)

<a id="sym-843472"></a>

## SAvaOutlinerVisibility::GetBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 32 · prototype

```
const FSlateBrush * SAvaOutlinerVisibility::GetBrush() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843463)

<a id="sym-843473"></a>

## SAvaOutlinerVisibility::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 34 · prototype

```
FReply SAvaOutlinerVisibility::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843455)

<a id="sym-843474"></a>

## SAvaOutlinerVisibility::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 37 · prototype

```
void SAvaOutlinerVisibility::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843456)

Комментарий исходника

```
If a visibility drag drop operation has entered this widget, set its item to the new visibility state
```

<a id="sym-843475"></a>

## SAvaOutlinerVisibility::HandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 39 · prototype

```
FReply SAvaOutlinerVisibility::HandleClick()
```

[Разбор связанной реализации](symbols-0844.md#sym-843457)

<a id="sym-843476"></a>

## SAvaOutlinerVisibility::OnMouseButtonDoubleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 41 · prototype

```
FReply SAvaOutlinerVisibility::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843458)

<a id="sym-843477"></a>

## SAvaOutlinerVisibility::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 43 · prototype

```
FReply SAvaOutlinerVisibility::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843459)

<a id="sym-843478"></a>

## SAvaOutlinerVisibility::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 45 · prototype

```
FReply SAvaOutlinerVisibility::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843460)

<a id="sym-843479"></a>

## SAvaOutlinerVisibility::OnMouseCaptureLost

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 47 · prototype

```
void SAvaOutlinerVisibility::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843461)

<a id="sym-843480"></a>

## SAvaOutlinerVisibility::OnSetItemVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 50 · prototype

```
void SAvaOutlinerVisibility::OnSetItemVisibility(const FAvaOutlinerItemPtr & Item,const bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0844.md#sym-843467)

Комментарий исходника

```
Called when visibility change happens on an Item.
```

<a id="sym-843481"></a>

## SAvaOutlinerVisibility::GetForegroundColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 52 · prototype

```
FSlateColor SAvaOutlinerVisibility::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843464)

<a id="sym-843482"></a>

## SAvaOutlinerVisibility::IsItemVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 55 · prototype

```
bool SAvaOutlinerVisibility::IsItemVisible() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843465)

Комментарий исходника

```
Check if our wrapped tree item is visible
```

<a id="sym-843483"></a>

## SAvaOutlinerVisibility::SetIsVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Columns/Slate/SAvaOutlinerVisibility.h, строка 58 · prototype

```
void SAvaOutlinerVisibility::SetIsVisible(const bool bVisible)
```

[Разбор связанной реализации](symbols-0844.md#sym-843466)

Комментарий исходника

```
Set the item this widget is responsible for to be hidden or shown
```

<a id="sym-843484"></a>

## FAvaOutlinerViewSaveState::FAvaOutlinerViewSaveState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 18 · function

```
FAvaOutlinerViewSaveState::FAvaOutlinerViewSaveState()
```

AST · строки 18–27

```
20 Объявляет — const UAvaOutlinerSettings* const OutlinerSettings = UAvaOutlinerSettings::Get();
21 Вызывает check(OutlinerSettings)
23 Записывает в bUseMutedHierarchy значение OutlinerSettings->ShouldUseMutedHierarchy()
24 Записывает в bAutoExpandToSelection значение OutlinerSettings->ShouldAutoExpandToSelection()
25 Записывает в ItemDefaultViewMode значение OutlinerSettings->GetItemDefaultViewMode()
26 Записывает в ItemProxyViewMode значение OutlinerSettings->GetItemProxyViewMode()
```

<a id="sym-843485"></a>

## operator <<

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 29 · function

```
void operator <<(FArchive & Ar,FAvaOutlinerViewSaveState & InViewSaveState)
```

AST · строки 29–53

```
31 Операция — Ar << InViewSaveState.ViewItemFlags
32 Операция — Ar << InViewSaveState.ActiveItemFilters
33 Операция — Ar << InViewSaveState.bUseMutedHierarchy
34 Операция — Ar << InViewSaveState.bAutoExpandToSelection
36 Объявляет — const int32 OutlinerVersion = Ar.CustomVer(FAvaOutlinerVersion::GUID);
38 Если (OutlinerVersion >= FAvaOutlinerVersion::HiddenItemTypes)
40   Операция — Ar << InViewSaveState.HiddenItemTypes
43 Если (OutlinerVersion >= FAvaOutlinerVersion::ViewModes)
45   Операция — Ar << InViewSaveState.ItemDefaultViewMode
46   Операция — Ar << InViewSaveState.ItemProxyViewMode
49 Если (OutlinerVersion >= FAvaOutlinerVersion::ColumnVisibility)
51   Операция — Ar << InViewSaveState.ColumnVisibility
```

<a id="sym-843486"></a>

## FAvaOutlinerSaveState::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 55 · function

```
void FAvaOutlinerSaveState::Serialize(FAvaOutliner & InOutliner,FArchive & Ar)
```

AST · строки 55–114

```
57 Объявляет — UObject* const OutlinerWorld = InOutliner.GetWorld();
59 Если (Ar.IsSaving())
61   Вызывает SaveSceneTree(InOutliner, /*bInResetTree*/true)
62   Вызывает InOutliner.ForEachOutlinerView([&InOutliner, this](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { SaveOutlinerViewState(InOutliner, *InOutlinerView); })
67   Объявляет — TArray<FString> ItemIds;
68   Вызывает ItemColoring.GetKeys(ItemIds)
69   Перебор — for (const FString& ItemId : ItemIds)
71     Если (!InOutliner.FindItem(ItemId).IsValid())
73       Вызывает ItemColoring.Remove(ItemId)
77   Вызывает UpdateItemIdContexts(FSoftObjectPath(OutlinerWorld).ToString())
80 Объявляет — const int32 OutlinerVersion = Ar.CustomVer(FAvaOutlinerVersion::GUID);
83 Если (OutlinerVersion < FAvaOutlinerVersion::SceneTree)
85   Операция — Ar << ItemSorting_DEPRECATED
88 Операция — Ar << ItemColoring
89 Операция — Ar << OutlinerViewSaveStates
91 Если (OutlinerVersion >= FAvaOutlinerVersion::ItemIdFullObjectPath)
93   Операция — Ar << ContextPath
96 Если (Ar.IsLoading())
98   Вызывает UpdateItemIdContexts(FSoftObjectPath(OutlinerWorld).ToString())
101   Объявляет — FAvaSceneTree* const SceneTree = (OutlinerVersion >= FAvaOutlinerVersion::SceneTree) ? InOutliner.GetProvider().GetSceneTree() : nullptr;
106   Вызывает ensure(SceneTree || OutlinerVersion < FAvaOutlinerVersion::SceneTree)
107   Вызывает LoadSceneTree(InOutliner.GetTreeRoot(), SceneTree, OutlinerWorld)
109   Вызывает InOutliner.ForEachOutlinerView([&InOutliner, this](const TSharedPtr<FAvaOutlinerView>& InOutlinerView) { LoadOutlinerViewState(InOutliner, *InOutlinerView); })
```

<a id="sym-843487"></a>

## FAvaOutlinerSaveState::Serialize::__anonb4e485670102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 63 · function

```
FAvaOutlinerSaveState::Serialize::__anonb4e485670102(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [&InOutliner, this]
64 Вызывает SaveOutlinerViewState(InOutliner, *InOutlinerView)
```

<a id="sym-843488"></a>

## FAvaOutlinerSaveState::Serialize::__anonb4e485670202

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 110 · function

```
FAvaOutlinerSaveState::Serialize::__anonb4e485670202(const TSharedPtr<FAvaOutlinerView>& InOutlinerView)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [&InOutliner, this]
111 Вызывает LoadOutlinerViewState(InOutliner, *InOutlinerView)
```

<a id="sym-843489"></a>

## FAvaOutlinerSaveState::SaveOutlinerViewState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 116 · function

```
void FAvaOutlinerSaveState::SaveOutlinerViewState(const FAvaOutliner & InOutliner,FAvaOutlinerView & InOutlinerView)
```

AST · строки 116–142

```
119 Объявляет — const int32 OutlinerViewId = InOutlinerView.GetOutlinerViewId();
120 Вызывает EnsureOutlinerViewCount(OutlinerViewId)
121 Объявляет — FAvaOutlinerViewSaveState& SaveState = OutlinerViewSaveStates[OutlinerViewId];
123 Вызывает SaveState.ActiveItemFilters.Empty(InOutlinerView.ActiveItemFilters.Num())
124 Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& ActiveItemFilter : InOutlinerView.ActiveItemFilters)
126   Если (ActiveItemFilter.IsValid())
128     Вызывает SaveState.ActiveItemFilters.Add(ActiveItemFilter->GetFilterId())
132 Вызывает InOutlinerView.UpdateColumnVisibilityMap()
134 Записывает в SaveState.ColumnVisibility значение InOutlinerView.ColumnVisibility
135 Записывает в SaveState.HiddenItemTypes значение InOutlinerView.HiddenItemTypes
136 Записывает в SaveState.bUseMutedHierarchy значение InOutlinerView.bUseMutedHierarchy
137 Записывает в SaveState.bAutoExpandToSelection значение InOutlinerView.bAutoExpandToSelection
138 Записывает в SaveState.ItemDefaultViewMode значение InOutlinerView.ItemDefaultViewMode
139 Записывает в SaveState.ItemProxyViewMode значение InOutlinerView.ItemProxyViewMode
141 Вызывает SaveOutlinerViewItems(InOutliner, InOutlinerView, SaveState)
```

<a id="sym-843490"></a>

## FAvaOutlinerSaveState::LoadOutlinerViewState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 144 · function

```
void FAvaOutlinerSaveState::LoadOutlinerViewState(const FAvaOutliner & InOutliner,FAvaOutlinerView & InOutOutlinerView)
```

AST · строки 144–174

```
147 Объявляет — const int32 OutlinerViewId = InOutOutlinerView.GetOutlinerViewId();
148 Вызывает EnsureOutlinerViewCount(OutlinerViewId)
150 Объявляет — const FAvaOutlinerViewSaveState& SaveState = OutlinerViewSaveStates[OutlinerViewId];
153 Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& ItemFilter : InOutOutlinerView.GetItemFilters())
155   Если (ItemFilter.IsValid() && SaveState.ActiveItemFilters.Contains(ItemFilter->GetFilterId()))
157     Вызывает InOutOutlinerView.ActiveItemFilters.Add(ItemFilter)
161 Если (SaveState.HiddenItemTypes.IsSet())
163   Записывает в InOutOutlinerView.HiddenItemTypes значение *SaveState.HiddenItemTypes
166 Записывает в InOutOutlinerView.ColumnVisibility значение SaveState.ColumnVisibility
167 Записывает в InOutOutlinerView.bUseMutedHierarchy значение SaveState.bUseMutedHierarchy
168 Записывает в InOutOutlinerView.bAutoExpandToSelection значение SaveState.bAutoExpandToSelection
169 Записывает в InOutOutlinerView.ItemDefaultViewMode значение SaveState.ItemDefaultViewMode
170 Записывает в InOutOutlinerView.ItemProxyViewMode значение SaveState.ItemProxyViewMode
172 Вызывает LoadOutlinerViewItems(InOutliner, InOutOutlinerView, SaveState)
173 Вызывает InOutOutlinerView.PostLoad()
```

<a id="sym-843491"></a>

## FAvaOutlinerSaveState::SaveOutlinerViewItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 176 · function

```
void FAvaOutlinerSaveState::SaveOutlinerViewItems(const FAvaOutliner & InOutliner,const FAvaOutlinerView & InOutlinerView,FAvaOutlinerViewSaveState & OutSaveState)
```

AST · строки 176–210

```
180 Объявляет — const TSharedRef<FAvaOutlinerItem> TreeRoot = InOutliner.GetTreeRoot();
182 Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToSave = TreeRoot->GetChildren();
184 Объявляет — const TMap<FAvaOutlinerItemId, EAvaOutlinerItemFlags>& ViewItemFlags = InOutlinerView.ViewItemFlags;
186 Объявляет — TMap<FString, EAvaOutlinerItemFlags>& ItemFlagsToSave = OutSaveState.ViewItemFlags;
188 Вызывает ItemFlagsToSave.Reset()
189 Цикл с условием — while (ItemsToSave.Num() > 0)
191   Объявляет — FAvaOutlinerItemPtr ItemToSave = ItemsToSave.Pop();
192   Если (ItemToSave.IsValid())
195     Вызывает ItemsToSave.Append(ItemToSave->GetChildren())
197     Объявляет — const FAvaOutlinerItemId ItemId = ItemToSave->GetItemId();
200     Если (const EAvaOutlinerItemFlags* const ItemFlags = ViewItemFlags.Find(ItemId))
202       Вызывает ItemFlagsToSave.Add(ItemId.GetStringId(), *ItemFlags)
204     Иначе
206       Вызывает ItemFlagsToSave.Remove(ItemId.GetStringId())
```

<a id="sym-843492"></a>

## FAvaOutlinerSaveState::LoadOutlinerViewItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 212 · function

```
void FAvaOutlinerSaveState::LoadOutlinerViewItems(const FAvaOutliner & InOutliner,FAvaOutlinerView & InOutOutlinerView,const FAvaOutlinerViewSaveState & InSaveState)
```

AST · строки 212–247

```
216 Объявляет — const TSharedRef<FAvaOutlinerItem> TreeRoot = InOutliner.GetTreeRoot();
218 Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToLoad = TreeRoot->GetChildren();
220 Цикл с условием — while (ItemsToLoad.Num() > 0)
222   Объявляет — FAvaOutlinerItemPtr ItemToLoad = ItemsToLoad.Pop();
223   Если (ItemToLoad.IsValid())
226     Вызывает ItemsToLoad.Append(ItemToLoad->GetChildren())
228     Объявляет — const FAvaOutlinerItemId ItemId = ItemToLoad->GetItemId();
232     Объявляет — TMap<FAvaOutlinerItemId, EAvaOutlinerItemFlags>& ViewItemFlags = InOutOutlinerView.ViewItemFlags;
234     Объявляет — const TMap<FString, EAvaOutlinerItemFlags>& SavedItemFlags = InSaveState.ViewItemFlags;
236     Если (const EAvaOutlinerItemFlags* const ItemFlags = SavedItemFlags.Find(ItemId.GetStringId()))
238       Вызывает ViewItemFlags.Add(ItemId, *ItemFlags)
240     Иначе
242       Вызывает ViewItemFlags.Remove(ItemId)
```

<a id="sym-843493"></a>

## FAvaOutlinerSaveState::SaveSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 249 · function

```
void FAvaOutlinerSaveState::SaveSceneTree(const FAvaOutliner & InOutliner,bool bInResetTree)
```

AST · строки 249–261

```
251 Если (FAvaSceneTree* const SceneTree = InOutliner.GetProvider().GetSceneTree())
253   Если (bInResetTree)
255     Вызывает SceneTree->Reset()
257   Вызывает SaveSceneTreeRecursive(InOutliner.GetTreeRoot(), *SceneTree, InOutliner.GetWorld())
258   Вызывает SceneTree->SortItems()
259   Вызывает SceneTree->ResolveObjects(InOutliner.GetWorld())
```

<a id="sym-843494"></a>

## FAvaOutlinerSaveState::SaveSceneTreeRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 263 · function

```
void FAvaOutlinerSaveState::SaveSceneTreeRecursive(const FAvaOutlinerItemPtr & InParentItem,FAvaSceneTree & InSceneTree,UObject * InContext)
```

AST · строки 263–285

```
265 Объявляет — const TArray<FAvaOutlinerItemPtr>& Children = InParentItem->GetChildren();
267 Объявляет — const FAvaSceneItem ParentSceneItem = FAvaOutliner::MakeSceneItemFromOutlinerItem(InParentItem);
269 Цикл — for (int32 Index = 0; Index < Children.Num(); ++Index)
271   Объявляет — const FAvaOutlinerItemPtr& ChildItem = Children[Index];
272   Если (ChildItem.IsValid())
274     Если (ChildItem->IsSortable())
276       Объявляет — const FAvaSceneItem SceneItem = FAvaOutliner::MakeSceneItemFromOutlinerItem(ChildItem);
277       Если (SceneItem.IsValid())
279         Вызывает InSceneTree.GetOrAddTreeNode(SceneItem, ParentSceneItem)
282     Вызывает SaveSceneTreeRecursive(ChildItem, InSceneTree, InContext)
```

<a id="sym-843495"></a>

## FAvaOutlinerSaveState::LoadSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 287 · function

```
void FAvaOutlinerSaveState::LoadSceneTree(const FAvaOutlinerItemPtr & InParentItem,FAvaSceneTree * InSceneTree,UObject * InContext)
```

AST · строки 287–332

```
289 Объявляет — TArray<FAvaOutlinerItemPtr>& Children = InParentItem->GetChildrenMutable();
291 Объявляет — TArray<FAvaOutlinerItemPtr> Sortable;
292 Объявляет — TArray<FAvaOutlinerItemPtr> Unsortable;
293 Вызывает UE::AvaOutliner::SplitItems(Children, Sortable, Unsortable)
297 Если (InSceneTree && ensure(ItemSorting_DEPRECATED.IsEmpty()))
299   Вызывает Sortable.Sort([InSceneTree](const FAvaOutlinerItemPtr& A, const FAvaOutlinerItemPtr& B) { const FAvaSceneTreeNode* const NodeA = InSceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(A)); const FAvaSceneTreeNode* const NodeB = InSceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(B)); return FAvaSceneTree::CompareTreeItemOrder(NodeA, NodeB); })
308 Если (!ItemSorting_DEPRECATED.IsEmpty())
310   Вызывает Sortable.Sort([this](const FAvaOutlinerItemPtr& A, const FAvaOutlinerItemPtr& B) { if (A.IsValid() && B.IsValid()) { const int32* const IndexA = ItemSorting_DEPRECATED.Find(A->GetItemId().GetStringId()); const int32* const IndexB = ItemSorting_DEPRECATED.Find(B->GetItemId().GetStringId()); if (IndexA && IndexB) { return *IndexA < *IndexB; } } return false; })
325 Записывает в Children значение MoveTemp(Unsortable)
326 Вызывает Children.Append(MoveTemp(Sortable))
328 Перебор — for (FAvaOutlinerItemPtr& Child : Children)
330   Вызывает LoadSceneTree(Child, InSceneTree, InContext)
```

<a id="sym-843496"></a>

## FAvaOutlinerSaveState::LoadSceneTree::__anonb4e485670302

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 300 · function

```
FAvaOutlinerSaveState::LoadSceneTree::__anonb4e485670302(const FAvaOutlinerItemPtr& A, const FAvaOutlinerItemPtr& B)
```

Лямбда AST · строки 300–304

```
299 Захват лямбды — [InSceneTree]
301 Объявляет — const FAvaSceneTreeNode* const NodeA = InSceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(A));
302 Объявляет — const FAvaSceneTreeNode* const NodeB = InSceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(B));
303 Возвращает FAvaSceneTree::CompareTreeItemOrder(NodeA, NodeB)
```

<a id="sym-843497"></a>

## FAvaOutlinerSaveState::LoadSceneTree::__anonb4e485670402

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 311 · function

```
FAvaOutlinerSaveState::LoadSceneTree::__anonb4e485670402(const FAvaOutlinerItemPtr& A, const FAvaOutlinerItemPtr& B)
```

Лямбда AST · строки 311–322

```
310 Захват лямбды — [this]
312 Если (A.IsValid() && B.IsValid())
314   Объявляет — const int32* const IndexA = ItemSorting_DEPRECATED.Find(A->GetItemId().GetStringId());
315   Объявляет — const int32* const IndexB = ItemSorting_DEPRECATED.Find(B->GetItemId().GetStringId());
316   Если (IndexA && IndexB)
318     Возвращает *IndexA < *IndexB
321 Возвращает false
```

<a id="sym-843498"></a>

## FAvaOutlinerSaveState::EnsureOutlinerViewCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 334 · function

```
void FAvaOutlinerSaveState::EnsureOutlinerViewCount(int32 InOutlinerViewId)
```

AST · строки 334–343

```
336 Объявляет — const int32 CurrentCount = OutlinerViewSaveStates.Num();
337 Объявляет — const int32 MinOutlinerCount = InOutlinerViewId + 1;
339 Если (CurrentCount < MinOutlinerCount)
341   Вызывает OutlinerViewSaveStates.AddDefaulted(MinOutlinerCount - CurrentCount)
```

<a id="sym-843499"></a>

## FAvaOutlinerSaveState::UpdateItemIdContexts

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.cpp, строка 345 · function

```
void FAvaOutlinerSaveState::UpdateItemIdContexts(FStringView InNewContext)
```

AST с фрагментами · строки 345–390

```
348 Если (ContextPath == InNewContext)
350   Завершает вызов без значения
353 Операция — ON_SCOPE_EXIT { ContextPath = InNewContext; }
358 Объявляет — auto FixItemIdMap = [&ContextPath = ContextPath, InNewContext]<typename InValueType>(TMap<FString, InValueType>& InItemIdMap) { TMap<FString, InValueType> ItemIdMapTemp = InItemIdMap; for (TPair<FString, InValueType>& Pair : ItemIdMapTemp) { FSoftObjectPath ObjectPath; ObjectPath.SetPath(ContextPath); FString AssetPath = ObjectPath.GetAssetPath().ToString(); if (AssetPath.IsEmpty() || Pair.Key.StartsWith(AssetPath)) { InItemIdMap.Remove(Pair.Key); Pair.Key.RemoveFromStart(AssetPath); Pair.Key.RemoveFromStart(TEXT(":")); FSoftObjectPath NewPath; NewPath.SetPath(InNewContext); NewPath.SetSubPathString(Pair.Key); InItemIdMap.Add(NewPath.ToString(), Pair.Value); } } };
383 Вызывает FixItemIdMap(ItemColoring)
384 Вызывает FixItemIdMap(ItemSorting_DEPRECATED)
386 Перебор — for (FAvaOutlinerViewSaveState& ViewState : OutlinerViewSaveStates)
388   Вызывает FixItemIdMap(ViewState.ViewItemFlags)
```

<a id="sym-843500"></a>

## FAvaOutlinerViewSaveState::FAvaOutlinerViewSaveState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 13 · prototype

```
FAvaOutlinerViewSaveState::FAvaOutlinerViewSaveState()
```

[Разбор связанной реализации](symbols-0844.md#sym-843484)

<a id="sym-843501"></a>

## FAvaOutlinerSaveState::FAvaOutlinerSaveState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 38 · prototype

```
FAvaOutlinerSaveState::FAvaOutlinerSaveState()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-843502"></a>

## FAvaOutlinerSaveState::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 40 · prototype

```
void FAvaOutlinerSaveState::Serialize(FAvaOutliner & InOutliner,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0844.md#sym-843486)

<a id="sym-843503"></a>

## FAvaOutlinerSaveState::SaveOutlinerViewState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 43 · prototype

```
void FAvaOutlinerSaveState::SaveOutlinerViewState(const FAvaOutliner & InOutliner,FAvaOutlinerView & InOutlinerView)
```

[Разбор связанной реализации](symbols-0844.md#sym-843489)

Комментарий исходника

```
Save the current state of the Outliner Widget (e.g. Quick Type Filters, Search Text, Scoped Item Flags, etc)
```

<a id="sym-843504"></a>

## FAvaOutlinerSaveState::LoadOutlinerViewState

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 46 · prototype

```
void FAvaOutlinerSaveState::LoadOutlinerViewState(const FAvaOutliner & InOutliner,FAvaOutlinerView & InOutOutlinerView)
```

[Разбор связанной реализации](symbols-0844.md#sym-843490)

Комментарий исходника

```
Load the current state of the Outliner Widget (e.g. Quick Type Filters, Search Text, Scoped Item Flags, etc)
```

<a id="sym-843505"></a>

## FAvaOutlinerSaveState::GetItemColoring

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 48 · function

```
const TMap<FString,FName> & FAvaOutlinerSaveState::GetItemColoring() const
```

Границы Ctags · строки 48–48

```
48 Возвращает ItemColoring
```

<a id="sym-843506"></a>

## FAvaOutlinerSaveState::SaveOutlinerViewItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 52 · prototype

```
void FAvaOutlinerSaveState::SaveOutlinerViewItems(const FAvaOutliner & InOutliner,const FAvaOutlinerView & InOutlinerView,FAvaOutlinerViewSaveState & OutSaveState)
```

[Разбор связанной реализации](symbols-0844.md#sym-843491)

Комментарий исходника

```
Save the Item State in the Outliner Widget (e.g. Item Scoped Flags)
```

<a id="sym-843507"></a>

## FAvaOutlinerSaveState::LoadOutlinerViewItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 57 · prototype

```
void FAvaOutlinerSaveState::LoadOutlinerViewItems(const FAvaOutliner & InOutliner,FAvaOutlinerView & InOutOutlinerView,const FAvaOutlinerViewSaveState & InSaveState)
```

[Разбор связанной реализации](symbols-0844.md#sym-843492)

Комментарий исходника

```
Load the Item State in the Outliner Widget (e.g. Item Scoped Flags)
```

<a id="sym-843508"></a>

## FAvaOutlinerSaveState::SaveSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 62 · prototype

```
void FAvaOutlinerSaveState::SaveSceneTree(const FAvaOutliner & InOutliner,bool bInResetTree)
```

[Разбор связанной реализации](symbols-0844.md#sym-843493)

Комментарий исходника

```
Save the Current Outliner Item
```

<a id="sym-843509"></a>

## FAvaOutlinerSaveState::SaveSceneTreeRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 65 · prototype

```
void FAvaOutlinerSaveState::SaveSceneTreeRecursive(const FAvaOutlinerItemPtr & InParentItem,FAvaSceneTree & InSceneTree,UObject * InContext)
```

[Разбор связанной реализации](symbols-0844.md#sym-843494)

Комментарий исходника

```
Save the Current Outliner Item
```

<a id="sym-843510"></a>

## FAvaOutlinerSaveState::LoadSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 68 · prototype

```
void FAvaOutlinerSaveState::LoadSceneTree(const FAvaOutlinerItemPtr & InParentItem,FAvaSceneTree * InSceneTree,UObject * InContext)
```

[Разбор связанной реализации](symbols-0844.md#sym-843495)

Комментарий исходника

```
Load the Current Outliner Item and the Outliner Widget View for that Item
```

<a id="sym-843511"></a>

## FAvaOutlinerSaveState::EnsureOutlinerViewCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 70 · prototype

```
void FAvaOutlinerSaveState::EnsureOutlinerViewCount(int32 InOutlinerViewId)
```

[Разбор связанной реализации](symbols-0844.md#sym-843498)

<a id="sym-843512"></a>

## FAvaOutlinerSaveState::UpdateItemIdContexts

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerSaveState.h, строка 72 · prototype

```
void FAvaOutlinerSaveState::UpdateItemIdContexts(FStringView InNewContext)
```

[Разбор связанной реализации](symbols-0844.md#sym-843499)

<a id="sym-843513"></a>

## FAvaOutlinerVersion::FAvaOutlinerVersion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Data/AvaOutlinerVersion.h, строка 11 · prototype

```
FAvaOutlinerVersion::FAvaOutlinerVersion()
```

Явное объявление · строки 11–11

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-843514"></a>

## UE::AvaOutliner::Private::GetActionName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/AvaOutlinerItemDragDropOp.cpp, строка 19 · function

```
FText UE::AvaOutliner::Private::GetActionName(EAvaOutlinerDragDropActionType InActionType)
```

AST · строки 19–30

```
21 Выбор ветви — switch (InActionType)
23   Ветка EAvaOutlinerDragDropActionType::Move
24     Возвращает LOCTEXT("MoveAction", "Moving")
26   Ветка EAvaOutlinerDragDropActionType::Copy
27     Возвращает LOCTEXT("CopyAction", "Copying")
29 Возвращает FText::GetEmpty()
```

<a id="sym-843515"></a>

## UE::AvaOutliner::Private::GetItemName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/AvaOutlinerItemDragDropOp.cpp, строка 32 · function

```
FText UE::AvaOutliner::Private::GetItemName(const TArray<FAvaOutlinerItemPtr> & InItems)
```

AST · строки 32–45

```
34 Если (InItems.IsEmpty())
36   Возвращает LOCTEXT("NoItems", "0 Items")
39 Если (InItems.Num() == 1)
41   Возвращает InItems[0]->GetDisplayName()
44 Возвращает FText::Format(LOCTEXT("ManyItems", "{0} and {1} other item(s)"), InItems[0]->GetDisplayName(), InItems.Num() - 1)
```

<a id="sym-843516"></a>

## FAvaOutlinerItemDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/AvaOutlinerItemDragDropOp.cpp, строка 48 · function

```
TSharedRef<FAvaOutlinerItemDragDropOp> FAvaOutlinerItemDragDropOp::New(const TArray<FAvaOutlinerItemPtr> & InItems,const TSharedPtr<FAvaOutlinerView> & InOutlinerView,EAvaOutlinerDragDropActionType InActionType)
```

AST · строки 48–55

```
52 Объявляет — TSharedRef<FAvaOutlinerItemDragDropOp> DragDropOp = MakeShared<FAvaOutlinerItemDragDropOp>();
53 Вызывает DragDropOp->Init(InItems, InOutlinerView, InActionType)
54 Возвращает DragDropOp
```

<a id="sym-843517"></a>

## FAvaOutlinerItemDragDropOp::GetDragDropOpActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/AvaOutlinerItemDragDropOp.cpp, строка 57 · function

```
void FAvaOutlinerItemDragDropOp::GetDragDropOpActors(TArray<TWeakObjectPtr<AActor>> & OutActors) const
```

AST · строки 57–73

```
59 Перебор — for (const FAvaOutlinerItemPtr& Item : Items)
61   Если (!Item.IsValid())
63     Переходит к следующей итерации — continue;
65   Если (FAvaOutlinerActor* const ActorItem = Item->CastTo<FAvaOutlinerActor>())
67     Если (AActor* const UnderlyingActor = ActorItem->GetActor())
69       Вызывает OutActors.Add(UnderlyingActor)
```

<a id="sym-843518"></a>

## FAvaOutlinerItemDragDropOp::OnItemDragDropOpInitialized

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/AvaOutlinerItemDragDropOp.cpp, строка 75 · function

```
FAvaOutlinerItemDragDropOp::FOnItemDragDropOpInitialized & FAvaOutlinerItemDragDropOp::OnItemDragDropOpInitialized()
```

Границы Ctags · строки 75–79

```
77 Объявляет — static FOnItemDragDropOpInitialized Delegate;
78 Возвращает Delegate
```

<a id="sym-843519"></a>

## FAvaOutlinerItemDragDropOp::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/AvaOutlinerItemDragDropOp.cpp, строка 81 · function

```
FReply FAvaOutlinerItemDragDropOp::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 81–106

```
83 Объявляет — FReply Reply = FReply::Unhandled();
85 Объявляет — FScopedTransaction Transaction(LOCTEXT("OutlinerDropItems", "Outliner Drop Items"));
87 Перебор — for (const TSharedRef<FAvaOutlinerItemDropHandler>& DropHandler : DropHandlers)
89   Если (DropHandler->GetItems().IsEmpty())
91     Переходит к следующей итерации — continue;
94   Если (DropHandler->Drop(InDropZone, InTargetItem))
96     Записывает в Reply значение FReply::Handled()
100 Если (!Reply.IsEventHandled())
102   Вызывает Transaction.Cancel()
105 Возвращает Reply
```

<a id="sym-843520"></a>

## FAvaOutlinerItemDragDropOp::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/AvaOutlinerItemDragDropOp.cpp, строка 108 · function

```
TOptional<EItemDropZone> FAvaOutlinerItemDragDropOp::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

AST · строки 108–134

```
110 Объявляет — TSharedPtr<IAvaOutlinerView> OutlinerView = GetOutlinerView();
113 Если (!OutlinerView.IsValid() || InTargetItem->GetOwnerOutliner() != OutlinerView->GetOwnerOutliner())
115   Возвращает TOptional<EItemDropZone>()
118 Перебор — for (const TSharedRef<FAvaOutlinerItemDropHandler>& DropHandler : DropHandlers)
120   Если (DropHandler->GetItems().IsEmpty())
122     Переходит к следующей итерации — continue;
126   Объявляет — const TOptional<EItemDropZone> DropZone = DropHandler->CanDrop(InDropZone, InTargetItem);
127   Если (DropZone.IsSet())
129     Возвращает *DropZone
133 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-843521"></a>

## FAvaOutlinerItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/AvaOutlinerItemDragDropOp.cpp, строка 136 · function

```
void FAvaOutlinerItemDragDropOp::Init(const TArray<FAvaOutlinerItemPtr> & InItems,const TSharedPtr<FAvaOutlinerView> & InOutlinerView,EAvaOutlinerDragDropActionType InActionType)
```

AST · строки 136–162

```
140 Записывает в Items значение InItems
141 Записывает в OutlinerViewWeak значение InOutlinerView
142 Записывает в ActionType значение InActionType
143 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
145 Записывает в CurrentIconBrush значение Items.Num() == 1 ? Items[0]->GetIconBrush() : FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetIcon()
149 Записывает в CurrentHoverText значение FText::Format(LOCTEXT("HoverText", "{0} {1}") , UE::AvaOutliner::Private::GetActionName(InActionType) , UE::AvaOutliner::Private::GetItemName(InItems))
153 Записывает в CurrentIconColorAndOpacity значение FSlateColor::UseForeground()
155 Вызывает SetupDefaults()
156 Вызывает Construct()
159 Вызывает AddDropHandler<FAvaOutlinerActorDropHandler>()
161 Вызывает FAvaOutlinerItemDragDropOp::OnItemDragDropOpInitialized().Broadcast(*this)
```

<a id="sym-843522"></a>

## FAvaOutlinerActorDropHandler::IsDraggedItemSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.cpp, строка 12 · function

```
bool FAvaOutlinerActorDropHandler::IsDraggedItemSupported(const FAvaOutlinerItemPtr & InDraggedItem) const
```

AST · строки 12–15

```
14 Возвращает InDraggedItem->IsA<FAvaOutlinerActor>()
```

<a id="sym-843523"></a>

## FAvaOutlinerActorDropHandler::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.cpp, строка 17 · function

```
TOptional<EItemDropZone> FAvaOutlinerActorDropHandler::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

AST · строки 17–34

```
19 Выбор ветви — switch (ActionType)
21   Ветка EAvaOutlinerDragDropActionType::Move
23     Если (!Items.Contains(InTargetItem))
25       Возвращает InDropZone
27     Выходит из ближайшего цикла или switch — break;
29   Ветка EAvaOutlinerDragDropActionType::Copy
30     Возвращает InDropZone
33 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-843524"></a>

## FAvaOutlinerActorDropHandler::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.cpp, строка 36 · function

```
bool FAvaOutlinerActorDropHandler::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 36–53

```
38 Выбор ветви — switch (ActionType)
40   Ветка EAvaOutlinerDragDropActionType::Move
41     Вызывает MoveItems(InDropZone, InTargetItem)
42     Выходит из ближайшего цикла или switch — break;
44   Ветка EAvaOutlinerDragDropActionType::Copy
45     Вызывает StaticCastSharedRef<FAvaOutliner>(InTargetItem->GetOwnerOutliner())->DuplicateItems(Items, InTargetItem, InDropZone)
46     Выходит из ближайшего цикла или switch — break;
48   Ветка default
49     Возвращает false
52 Возвращает true
```

<a id="sym-843525"></a>

## FAvaOutlinerActorDropHandler::MoveItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.cpp, строка 55 · function

```
void FAvaOutlinerActorDropHandler::MoveItems(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

AST · строки 55–78

```
58 Объявляет — const FAttachmentTransformRules& TransformRules = InTargetItem->GetOwnerOutliner()->GetProvider().GetTransformRule(!FSlateApplication::Get().GetModifierKeys().IsShiftDown());
60 Объявляет — FAvaOutlinerAddItemParams Params;
61 Записывает в Params.RelativeItem значение InTargetItem
62 Записывает в Params.RelativeDropZone значение InDropZone
63 Записывает в Params.Flags значение EAvaOutlinerAddItemFlags::Select | EAvaOutlinerAddItemFlags::Transact
64 Записывает в Params.AttachmentTransformRules значение TransformRules
65 Записывает в Params.SelectionFlags значение EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection
67 Объявляет — const TSet<FAvaOutlinerItemPtr> DraggedItemSet(Items);
70 Вызывает Items.RemoveAll([&DraggedItemSet](const FAvaOutlinerItemPtr& InItem) { return !InItem.IsValid() || !InItem->GetParent().IsValid() || DraggedItemSet.Contains(InItem->GetParent()); })
75 Объявляет — TSharedRef<FAvaOutliner> Outliner = StaticCastSharedRef<FAvaOutliner>(InTargetItem->GetOwnerOutliner());
76 Записывает в Params.Items значение Items
77 Вызывает Outliner->EnqueueItemAction<FAvaOutlinerAddItem>(Params)
```

<a id="sym-843526"></a>

## FAvaOutlinerActorDropHandler::MoveItems::__anon2cb7b0ee0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.cpp, строка 71 · function

```
FAvaOutlinerActorDropHandler::MoveItems::__anon2cb7b0ee0102(const FAvaOutlinerItemPtr& InItem)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [&DraggedItemSet]
72 Возвращает !InItem.IsValid() || !InItem->GetParent().IsValid() || DraggedItemSet.Contains(InItem->GetParent())
```

<a id="sym-843527"></a>

## FAvaOutlinerActorDropHandler::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.h, строка 11 · prototype

```
FAvaOutlinerActorDropHandler::UE_AVA_INHERITS(FAvaOutlinerActorDropHandler,FAvaOutlinerItemDropHandler)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843528"></a>

## FAvaOutlinerActorDropHandler::IsDraggedItemSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.h, строка 15 · prototype

```
bool FAvaOutlinerActorDropHandler::IsDraggedItemSupported(const FAvaOutlinerItemPtr & InDraggedItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843522)

Комментарий исходника

```
~ Begin FAvaOutlinerItemDropHandler
```

<a id="sym-843529"></a>

## FAvaOutlinerActorDropHandler::CanDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.h, строка 16 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerActorDropHandler::CanDrop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843523)

<a id="sym-843530"></a>

## FAvaOutlinerActorDropHandler::Drop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.h, строка 17 · prototype

```
bool FAvaOutlinerActorDropHandler::Drop(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843524)

<a id="sym-843531"></a>

## FAvaOutlinerActorDropHandler::MoveItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerActorDropHandler.h, строка 20 · prototype

```
void FAvaOutlinerActorDropHandler::MoveItems(EItemDropZone InDropZone,FAvaOutlinerItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843525)

<a id="sym-843532"></a>

## FAvaOutlinerItemDropHandler::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerItemDropHandler.cpp, строка 6 · function

```
void FAvaOutlinerItemDropHandler::Initialize(const FAvaOutlinerItemDragDropOp & InDragDropOp)
```

AST · строки 6–13

```
8 Записывает в Items значение InDragDropOp.GetItems()
9 Записывает в ActionType значение InDragDropOp.GetActionType()
12 Вызывает Items.RemoveAll([this](const FAvaOutlinerItemPtr& InItem) { return !InItem.IsValid() || !IsDraggedItemSupported(InItem); })
```

<a id="sym-843533"></a>

## FAvaOutlinerItemDropHandler::Initialize::__anonf35c50240102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/DragDropOps/Handlers/AvaOutlinerItemDropHandler.cpp, строка 12 · function

```
FAvaOutlinerItemDropHandler::Initialize::__anonf35c50240102(const FAvaOutlinerItemPtr& InItem)
```

Лямбда AST · строки 12–12

```
12 Захват лямбды — [this]
12 Возвращает !InItem.IsValid() || !IsDraggedItemSupported(InItem)
```

<a id="sym-843534"></a>

## FAvaOutlinerFilterExpressionContext::SetItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.cpp, строка 10 · function

```
void FAvaOutlinerFilterExpressionContext::SetItem(const IAvaOutlinerItem & InItem)
```

AST · строки 10–23

```
12 Записывает в Item значение &InItem
14 Объявляет — FString NameInfo = Item->GetDisplayName().ToString();
15 Вызывает NameInfo.RemoveSpacesInline()
17 Записывает в ItemName значение FName(NameInfo)
19 Объявляет — FString ClassInfo = Item->GetClassName().ToString();
20 Вызывает ClassInfo.RemoveSpacesInline()
22 Записывает в ItemClass значение FName(ClassInfo)
```

<a id="sym-843535"></a>

## FAvaOutlinerFilterExpressionContext::ClearItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.cpp, строка 25 · function

```
void FAvaOutlinerFilterExpressionContext::ClearItem()
```

AST · строки 25–30

```
27 Записывает в Item значение nullptr
28 Записывает в ItemName значение TEXT("")
29 Записывает в ItemClass значение TEXT("")
```

<a id="sym-843536"></a>

## FAvaOutlinerFilterExpressionContext::TestBasicStringExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.cpp, строка 32 · function

```
bool FAvaOutlinerFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 32–44

```
35 Если (InValue.CompareName(ItemName, InTextComparisonMode))
37   Возвращает true
39 Если (InValue.CompareName(ItemClass, InTextComparisonMode))
41   Возвращает true
43 Возвращает false
```

<a id="sym-843537"></a>

## FAvaOutlinerFilterExpressionContext::TestComplexExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.cpp, строка 46 · function

```
bool FAvaOutlinerFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 46–66

```
51 Объявляет — const FAvaOutlinerModule& OutlinerModule = FAvaOutlinerModule::Get();
53 Если (OutlinerModule.CanFilterSupportComparisonOperation(InKey, InComparisonOperation))
55   Объявляет — FAvaTextFilterArgs FilterArgs;
56   Записывает в FilterArgs.ItemClass значение ItemClass
57   Записывает в FilterArgs.ItemDisplayName значение ItemName
58   Записывает в FilterArgs.ValueToCheck значение InValue.AsName()
59   Записывает в FilterArgs.ComparisonOperation значение InComparisonOperation
60   Записывает в FilterArgs.ComparisonMode значение InTextComparisonMode
62   Возвращает OutlinerModule.FilterExpression(InKey, *Item, FilterArgs)
65 Возвращает false
```

<a id="sym-843538"></a>

## FAvaOutlinerFilterExpressionContext::FAvaOutlinerFilterExpressionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.h, строка 16 · function

```
FAvaOutlinerFilterExpressionContext::FAvaOutlinerFilterExpressionContext()
```

AST · строки 16–17

```
17 Инициализирует — : Item(nullptr)
17 Пустое тело функции.
```

<a id="sym-843539"></a>

## FAvaOutlinerFilterExpressionContext::SetItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.h, строка 19 · prototype

```
void FAvaOutlinerFilterExpressionContext::SetItem(const IAvaOutlinerItem & InItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843534)

<a id="sym-843540"></a>

## FAvaOutlinerFilterExpressionContext::ClearItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.h, строка 21 · prototype

```
void FAvaOutlinerFilterExpressionContext::ClearItem()
```

[Разбор связанной реализации](symbols-0844.md#sym-843535)

<a id="sym-843541"></a>

## FAvaOutlinerFilterExpressionContext::TestBasicStringExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.h, строка 23 · prototype

```
bool FAvaOutlinerFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843536)

<a id="sym-843542"></a>

## FAvaOutlinerFilterExpressionContext::TestComplexExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerFilterExpressionContext.h, строка 26 · prototype

```
bool FAvaOutlinerFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843537)

<a id="sym-843543"></a>

## FAvaOutlinerItemTypeFilterData::FAvaOutlinerItemTypeFilterData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 12 · function

```
FAvaOutlinerItemTypeFilterData::FAvaOutlinerItemTypeFilterData(const TArray<TSubclassOf<UObject>> & InFilterClasses,EAvaOutlinerTypeFilterMode InMode,const FSlateBrush * InIconBrush,const FText & InTooltipText,EClassFlags InRequiredClassFlags,EClassFlags InRestrictedClassFlags)
```

AST · строки 12–26

```
18 Инициализирует — : FilterClasses(InFilterClasses) , FilterMode(InMode) , TooltipText(InTooltipText) , bUseOverrideIcon(false) , IconBrush(InIconBrush) , RequiredClassFlags(InRequiredClassFlags) , RestrictedClassFlags(InRestrictedClassFlags)
25 Пустое тело функции.
```

<a id="sym-843544"></a>

## FAvaOutlinerItemTypeFilterData::HasValidFilterData

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 28 · function

```
bool FAvaOutlinerItemTypeFilterData::HasValidFilterData() const
```

AST · строки 28–31

```
30 Возвращает !FilterClasses.IsEmpty() || !FilterText.IsEmptyOrWhitespace()
```

<a id="sym-843545"></a>

## FAvaOutlinerItemTypeFilterData::GetTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 33 · function

```
FText FAvaOutlinerItemTypeFilterData::GetTooltipText() const
```

AST · строки 33–53

```
35 Если (!TooltipText.IsEmpty())
37   Возвращает TooltipText
40 Объявляет — TArray<FText> SupportedClasses;
41 Вызывает SupportedClasses.Reserve(FilterClasses.Num())
43 Перебор — for (TSubclassOf<UObject> FilterClass : FilterClasses)
45   Если (FilterClass)
47     Вызывает SupportedClasses.Add(FilterClass->GetDisplayNameText())
51 Записывает в const_cast<FAvaOutlinerItemTypeFilterData*>(this)->TooltipText значение FText::Join(LOCTEXT("CommaDelimiter", ", "), SupportedClasses)
52 Возвращает TooltipText
```

<a id="sym-843546"></a>

## FAvaOutlinerItemTypeFilterData::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 55 · function

```
const FSlateBrush * FAvaOutlinerItemTypeFilterData::GetIcon() const
```

AST · строки 55–77

```
57 Если (bUseOverrideIcon)
59   Возвращает &OverrideIcon
62 Если (IconBrush)
64   Возвращает IconBrush
67 Перебор — for (const TSubclassOf<UObject>& FilterClass : FilterClasses)
69   Если (IsValid(FilterClass))
71     Записывает в const_cast<FAvaOutlinerItemTypeFilterData*>(this)->IconBrush значение FSlateIconFinder::FindIconForClass(FilterClass).GetIcon()
72     Возвращает IconBrush
76 Возвращает nullptr
```

<a id="sym-843547"></a>

## FAvaOutlinerItemTypeFilterData::GetFilterMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 79 · function

```
EAvaOutlinerTypeFilterMode FAvaOutlinerItemTypeFilterData::GetFilterMode() const
```

AST · строки 79–82

```
81 Возвращает FilterMode
```

<a id="sym-843548"></a>

## FAvaOutlinerItemTypeFilterData::SetOverrideIconColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 84 · function

```
void FAvaOutlinerItemTypeFilterData::SetOverrideIconColor(FSlateColor InNewIconColor)
```

Выполняет присваивание OverrideIcon.TintColor из InNewIconColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в OverrideIcon.TintColor значение InNewIconColor
```

<a id="sym-843549"></a>

## FAvaOutlinerItemTypeFilterData::IsValidClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 89 · function

```
bool FAvaOutlinerItemTypeFilterData::IsValidClass(const UClass * InClass) const
```

AST · строки 89–108

```
91 Если (!InClass)
93   Возвращает false
96 Если (InClass->HasAllClassFlags(RequiredClassFlags) && !InClass->HasAnyClassFlags(RestrictedClassFlags))
98   Перебор — for (const TSubclassOf<UObject>& FilterClass : FilterClasses)
100     Если (InClass->IsChildOf(FilterClass))
102       Возвращает true
107 Возвращает false
```

<a id="sym-843550"></a>

## FAvaOutlinerItemTypeFilterData::SetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 110 · function

```
void FAvaOutlinerItemTypeFilterData::SetFilterText(const FText & InText)
```

Выполняет присваивание FilterText из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в FilterText значение InText
```

<a id="sym-843551"></a>

## FAvaOutlinerItemTypeFilterData::PassesFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 115 · function

```
bool FAvaOutlinerItemTypeFilterData::PassesFilterText(const FAvaOutlinerObject & InItem) const
```

AST · строки 115–125

```
118 Если (FilterText.IsEmptyOrWhitespace())
120   Возвращает false
122 Объявляет — FAvaOutlinerTextFilter TextFilterTest;
123 Вызывает TextFilterTest.SetFilterText(FilterText)
124 Возвращает TextFilterTest.PassesFilter(InItem)
```

<a id="sym-843552"></a>

## FAvaOutlinerItemTypeFilter::PassesFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 127 · function

```
bool FAvaOutlinerItemTypeFilter::PassesFilter(FAvaOutlinerFilterType InItem) const
```

AST · строки 127–179

```
129 Если (FilterPassDelegate.IsBound())
131   Возвращает FilterPassDelegate.Execute(InItem)
134 Объявляет — auto ItemPassesFilter = [this](FAvaOutlinerFilterType InItem) { if (const FAvaOutlinerObject* ObjectItem = InItem.CastTo<FAvaOutlinerObject>()) { const UObject* const Object = ObjectItem->GetObject(); return Object && (FilterData.IsValidClass(Object->GetClass()) || FilterData.PassesFilterText(*ObjectItem)); } return false; };
144 Объявляет — const EAvaOutlinerTypeFilterMode FilterMode = FilterData.GetFilterMode();
146 Если (EnumHasAnyFlags(FilterMode, EAvaOutlinerTypeFilterMode::MatchesType))
148   Если (ItemPassesFilter(InItem))
150     Возвращает true
154 Если (EnumHasAnyFlags(FilterMode, EAvaOutlinerTypeFilterMode::ContainerOfType))
156   Объявляет — TArray<FAvaOutlinerItemPtr> RemainingItems = InItem.GetChildren();
158   Цикл с условием — while (!RemainingItems.IsEmpty())
160     Объявляет — FAvaOutlinerItemPtr Item = RemainingItems.Pop();
164     Если (!Item.IsValid() || Item->IsA<FAvaOutlinerActor>())
166       Переходит к следующей итерации — continue;
169     Если (ItemPassesFilter(*Item))
171       Возвращает true
174     Вызывает RemainingItems.Append(Item->GetChildren())
178 Возвращает false
```

<a id="sym-843553"></a>

## FAvaOutlinerItemTypeFilter::PassesFilter::__anon8e12fe6d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 135 · function

```
FAvaOutlinerItemTypeFilter::PassesFilter::__anon8e12fe6d0102(FAvaOutlinerFilterType InItem)
```

Лямбда AST · строки 135–142

```
134 Захват лямбды — [this]
136 Если (const FAvaOutlinerObject* ObjectItem = InItem.CastTo<FAvaOutlinerObject>())
138   Объявляет — const UObject* const Object = ObjectItem->GetObject();
139   Возвращает Object && (FilterData.IsValidClass(Object->GetClass()) || FilterData.PassesFilterText(*ObjectItem))
141 Возвращает false
```

<a id="sym-843554"></a>

## FAvaOutlinerItemTypeFilter::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 181 · function

```
const FSlateBrush * FAvaOutlinerItemTypeFilter::GetIconBrush() const
```

Возвращает результат FilterData.GetIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FilterData.GetIcon()
```

<a id="sym-843555"></a>

## FAvaOutlinerItemTypeFilter::GetTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerItemTypeFilter.cpp, строка 186 · function

```
FText FAvaOutlinerItemTypeFilter::GetTooltipText() const
```

Возвращает результат FilterData.GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FilterData.GetTooltipText()
```

<a id="sym-843556"></a>

## FAvaOutlinerTextFilter::FAvaOutlinerTextFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.cpp, строка 6 · function

```
FAvaOutlinerTextFilter::FAvaOutlinerTextFilter()
```

AST · строки 6–10

```
7 Инициализирует — : TextFilterExpressionContext(MakeShared<FAvaOutlinerFilterExpressionContext>()) , TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex)
9 Пустое тело функции.
```

<a id="sym-843557"></a>

## FAvaOutlinerTextFilter::PassesFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.cpp, строка 12 · function

```
bool FAvaOutlinerTextFilter::PassesFilter(FAvaOutlinerFilterType InItem) const
```

AST · строки 12–18

```
14 Вызывает TextFilterExpressionContext->SetItem(InItem)
15 Объявляет — const bool bMatched = TextFilterExpressionEvaluator.TestTextFilter(*TextFilterExpressionContext);
16 Вызывает TextFilterExpressionContext->ClearItem()
17 Возвращает bMatched
```

<a id="sym-843558"></a>

## FAvaOutlinerTextFilter::GetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.cpp, строка 20 · function

```
FText FAvaOutlinerTextFilter::GetFilterText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TextFilterExpressionEvaluator.GetFilterText()
```

<a id="sym-843559"></a>

## FAvaOutlinerTextFilter::SetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.cpp, строка 25 · function

```
void FAvaOutlinerTextFilter::SetFilterText(const FText & InFilterText)
```

AST · строки 25–31

```
27 Если (TextFilterExpressionEvaluator.SetFilterText(InFilterText))
29   Вызывает OnChanged().Broadcast()
```

<a id="sym-843560"></a>

## FAvaOutlinerTextFilter::FAvaOutlinerTextFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.h, строка 17 · prototype

```
FAvaOutlinerTextFilter::FAvaOutlinerTextFilter()
```

[Разбор связанной реализации](symbols-0844.md#sym-843556)

<a id="sym-843561"></a>

## FAvaOutlinerTextFilter::OnChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.h, строка 20 · function

```
FChangedEvent & FAvaOutlinerTextFilter::OnChanged()
```

Границы Ctags · строки 20–20

```
20 Возвращает ChangedEvent
```

<a id="sym-843562"></a>

## FAvaOutlinerTextFilter::PassesFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.h, строка 21 · prototype

```
bool FAvaOutlinerTextFilter::PassesFilter(FAvaOutlinerFilterType InItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843557)

<a id="sym-843563"></a>

## FAvaOutlinerTextFilter::GetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.h, строка 24 · prototype

```
FText FAvaOutlinerTextFilter::GetFilterText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843558)

<a id="sym-843564"></a>

## FAvaOutlinerTextFilter::SetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/AvaOutlinerTextFilter.h, строка 26 · prototype

```
void FAvaOutlinerTextFilter::SetFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0844.md#sym-843559)

<a id="sym-843565"></a>

## FAvaFilterColorExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterColorExpressionFactory.cpp, строка 9 · function

```
FName FAvaFilterColorExpressionFactory::GetFilterIdentifier() const
```

AST · строки 9–12

```
11 Возвращает KeyName
```

<a id="sym-843566"></a>

## FAvaFilterColorExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterColorExpressionFactory.cpp, строка 14 · function

```
bool FAvaFilterColorExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

AST · строки 14–23

```
16 Объявляет — TOptional<FAvaOutlinerColorPair> ItemColorPair = InItem.GetColor();
17 Если (ItemColorPair.IsSet())
19   Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(ItemColorPair->Key, InArgs.ValueToCheck, InArgs.ComparisonMode);
20   Возвращает InArgs.ComparisonOperation == ETextFilterComparisonOperation::Equal ? bIsMatch : !bIsMatch
22 Возвращает false
```

<a id="sym-843567"></a>

## FAvaFilterColorExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterColorExpressionFactory.cpp, строка 25 · function

```
bool FAvaFilterColorExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

AST · строки 25–28

```
27 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-843568"></a>

## FAvaFilterColorExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterColorExpressionFactory.h, строка 13 · prototype

```
FName FAvaFilterColorExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843565)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-843569"></a>

## FAvaFilterColorExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterColorExpressionFactory.h, строка 14 · prototype

```
bool FAvaFilterColorExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843566)

<a id="sym-843570"></a>

## FAvaFilterColorExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterColorExpressionFactory.h, строка 15 · prototype

```
bool FAvaFilterColorExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843567)

<a id="sym-843571"></a>

## UE::AvaOutliner::Private::FilterActorComponentsByName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterNameExpressionFactory.cpp, строка 12 · function

```
bool UE::AvaOutliner::Private::FilterActorComponentsByName(const FAvaOutlinerActor * InActorItem,FName InValueToCheck,ETextFilterComparisonOperation InComparisonOperation,ETextFilterTextComparisonMode InComparisonMode)
```

AST · строки 12–40

```
14 Если (!InActorItem)
16   Возвращает false
19 Объявляет — AActor* const Actor = InActorItem->GetActor();
20 Если (!Actor)
22   Возвращает false
25 Объявляет — TArray<UActorComponent*> Components;
26 Вызывает Actor->GetComponents(Components)
28 Перебор — for (const UActorComponent* Component : Components)
30   Объявляет — FString ComponentName = Component->GetName();
31   Вызывает ComponentName.RemoveSpacesInline()
32   Вызывает ComponentName.ToUpperInline()
33   Объявляет — const bool bIsComponentMatch = TextFilterUtils::TestBasicStringExpression(ComponentName, InValueToCheck, InComparisonMode);
34   Если (InComparisonOperation == ETextFilterComparisonOperation::Equal ? bIsComponentMatch : !bIsComponentMatch)
36     Возвращает true
39 Возвращает false
```

<a id="sym-843572"></a>

## FAvaFilterNameExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterNameExpressionFactory.cpp, строка 45 · function

```
FName FAvaFilterNameExpressionFactory::GetFilterIdentifier() const
```

AST · строки 45–48

```
47 Возвращает KeyName
```

<a id="sym-843573"></a>

## FAvaFilterNameExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterNameExpressionFactory.cpp, строка 50 · function

```
bool FAvaFilterNameExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

AST · строки 50–85

```
53 Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(InArgs.ItemDisplayName, InArgs.ValueToCheck, InArgs.ComparisonMode);
54 Если (InArgs.ComparisonOperation == ETextFilterComparisonOperation::Equal ? bIsMatch : !bIsMatch)
56   Возвращает true
59 Если (const FAvaOutlinerActor* Actor = InItem.CastTo<FAvaOutlinerActor>())
61   Возвращает UE::AvaOutliner::Private::FilterActorComponentsByName(Actor , InArgs.ValueToCheck , InArgs.ComparisonOperation , ETextFilterTextComparisonMode::Exact)
67 Если (InArgs.ItemDisplayName == TEXT("MATERIALS"))
69   Если (const FAvaOutlinerItemProxy* Proxy = InItem.CastTo<FAvaOutlinerItemProxy>())
71     Перебор — for (const FAvaOutlinerItemPtr& ProxyChild : Proxy->GetChildren())
73       Объявляет — FString ItemName = ProxyChild->GetDisplayName().ToString();
74       Вызывает ItemName.RemoveSpacesInline()
75       Вызывает ItemName.ToUpperInline()
76       Объявляет — const bool bIsProxyMatch = TextFilterUtils::TestBasicStringExpression(ItemName, InArgs.ValueToCheck, InArgs.ComparisonMode);
77       Если (InArgs.ComparisonOperation == ETextFilterComparisonOperation::Equal ? bIsProxyMatch : !bIsProxyMatch)
79         Возвращает true
84 Возвращает false
```

<a id="sym-843574"></a>

## FAvaFilterNameExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterNameExpressionFactory.cpp, строка 87 · function

```
bool FAvaFilterNameExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

AST · строки 87–90

```
89 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-843575"></a>

## FAvaFilterNameExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterNameExpressionFactory.h, строка 13 · prototype

```
FName FAvaFilterNameExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843572)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-843576"></a>

## FAvaFilterNameExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterNameExpressionFactory.h, строка 14 · prototype

```
bool FAvaFilterNameExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843573)

<a id="sym-843577"></a>

## FAvaFilterNameExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterNameExpressionFactory.h, строка 15 · prototype

```
bool FAvaFilterNameExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843574)

<a id="sym-843578"></a>

## FAvaFilterTagExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTagExpressionFactory.cpp, строка 12 · function

```
FName FAvaFilterTagExpressionFactory::GetFilterIdentifier() const
```

AST · строки 12–15

```
14 Возвращает KeyName
```

<a id="sym-843579"></a>

## FAvaFilterTagExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTagExpressionFactory.cpp, строка 17 · function

```
bool FAvaFilterTagExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

AST · строки 17–46

```
20 Перебор — for (const FName& Tag : InItem.GetTags())
22   Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(Tag, InArgs.ValueToCheck, InArgs.ComparisonMode);
23   Если (InArgs.ComparisonOperation == ETextFilterComparisonOperation::Equal ? bIsMatch : !bIsMatch)
25     Возвращает true
29 Если (const FAvaOutlinerActor* Actor = InItem.CastTo<FAvaOutlinerActor>())
31   Объявляет — TArray<UActorComponent*> AComponents;
32   Вызывает Actor->GetActor()->GetComponents<UActorComponent>(AComponents)
33   Перебор — for (const UActorComponent* AComponent : AComponents)
35     Перебор — for (const FName& Tag : AComponent->ComponentTags)
37       Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(Tag, InArgs.ValueToCheck, InArgs.ComparisonMode);
38       Если (InArgs.ComparisonOperation == ETextFilterComparisonOperation::Equal ? bIsMatch : !bIsMatch)
40         Возвращает true
45 Возвращает false
```

<a id="sym-843580"></a>

## FAvaFilterTagExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTagExpressionFactory.cpp, строка 48 · function

```
bool FAvaFilterTagExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

AST · строки 48–51

```
50 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-843581"></a>

## FAvaFilterTagExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTagExpressionFactory.h, строка 13 · prototype

```
FName FAvaFilterTagExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843578)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-843582"></a>

## FAvaFilterTagExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTagExpressionFactory.h, строка 14 · prototype

```
bool FAvaFilterTagExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843579)

<a id="sym-843583"></a>

## FAvaFilterTagExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTagExpressionFactory.h, строка 15 · prototype

```
bool FAvaFilterTagExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843580)

<a id="sym-843584"></a>

## UE::AvaOutliner::Private::FilterActorComponentsByType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTypeExpressionFactory.cpp, строка 12 · function

```
bool UE::AvaOutliner::Private::FilterActorComponentsByType(const FAvaOutlinerActor * InActorItem,FName InValueToCheck,ETextFilterComparisonOperation InComparisonOperation,ETextFilterTextComparisonMode InComparisonMode)
```

AST · строки 12–46

```
14 Если (!InActorItem)
16   Возвращает false
19 Объявляет — AActor* const Actor = InActorItem->GetActor();
20 Если (!Actor)
22   Возвращает false
25 Объявляет — TArray<UActorComponent*> Components;
26 Вызывает Actor->GetComponents(Components)
27 Перебор — for (const UActorComponent* Component : Components)
29   Объявляет — UClass* const ComponentClass = Component->GetClass();
30   Если (!ComponentClass)
32     Переходит к следующей итерации — continue;
35   Объявляет — FString ComponentName = ComponentClass->GetName();
36   Вызывает ComponentName.RemoveSpacesInline()
37   Вызывает ComponentName.ToUpperInline()
39   Объявляет — const bool bIsComponentMatch = TextFilterUtils::TestBasicStringExpression(ComponentName, InValueToCheck, InComparisonMode);
40   Если (InComparisonOperation == ETextFilterComparisonOperation::Equal ? bIsComponentMatch : !bIsComponentMatch)
42     Возвращает true
45 Возвращает false
```

<a id="sym-843585"></a>

## FAvaFilterTypeExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTypeExpressionFactory.cpp, строка 51 · function

```
FName FAvaFilterTypeExpressionFactory::GetFilterIdentifier() const
```

AST · строки 51–54

```
53 Возвращает KeyName
```

<a id="sym-843586"></a>

## FAvaFilterTypeExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTypeExpressionFactory.cpp, строка 56 · function

```
bool FAvaFilterTypeExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

AST · строки 56–73

```
59 Объявляет — const bool bIsMatch = TextFilterUtils::TestBasicStringExpression(InArgs.ItemClass, InArgs.ValueToCheck, InArgs.ComparisonMode);
60 Если (InArgs.ComparisonOperation == ETextFilterComparisonOperation::Equal ? bIsMatch : !bIsMatch)
62   Возвращает true
65 Если (const FAvaOutlinerActor* Actor = InItem.CastTo<FAvaOutlinerActor>())
67   Возвращает UE::AvaOutliner::Private::FilterActorComponentsByType(Actor , InArgs.ValueToCheck , InArgs.ComparisonOperation , InArgs.ComparisonMode)
72 Возвращает false
```

<a id="sym-843587"></a>

## FAvaFilterTypeExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTypeExpressionFactory.cpp, строка 75 · function

```
bool FAvaFilterTypeExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

AST · строки 75–78

```
77 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-843588"></a>

## FAvaFilterTypeExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTypeExpressionFactory.h, строка 13 · prototype

```
FName FAvaFilterTypeExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843585)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-843589"></a>

## FAvaFilterTypeExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTypeExpressionFactory.h, строка 14 · prototype

```
bool FAvaFilterTypeExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843586)

<a id="sym-843590"></a>

## FAvaFilterTypeExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Expressions/AvaFilterTypeExpressionFactory.h, строка 15 · prototype

```
bool FAvaFilterTypeExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843587)

<a id="sym-843591"></a>

## IAvaFilterExpressionFactory::~IAvaFilterExpressionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterExpressionFactory.h, строка 34 · function

```
IAvaFilterExpressionFactory::~IAvaFilterExpressionFactory()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-843592"></a>

## IAvaFilterExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterExpressionFactory.h, строка 37 · prototype

```
FName IAvaFilterExpressionFactory::GetFilterIdentifier() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843593"></a>

## IAvaFilterExpressionFactory::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterExpressionFactory.h, строка 47 · function

```
TSharedRef<InFilterExpressionFactoryType> IAvaFilterExpressionFactory::MakeInstance(InArgsType &&...InArgs)
```

AST · строки 47–50

```
49 Возвращает MakeShared<InFilterExpressionFactoryType>(Forward<InArgsType>(InArgs)...)
```

<a id="sym-843594"></a>

## IAvaFilterExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterExpressionFactory.h, строка 58 · prototype

```
bool IAvaFilterExpressionFactory::FilterExpression(const IAvaOutlinerItem & InItem,const FAvaTextFilterArgs & InArgs) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843595"></a>

## IAvaFilterExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterExpressionFactory.h, строка 65 · prototype

```
bool IAvaFilterExpressionFactory::SupportsComparisonOperation(const ETextFilterComparisonOperation & InComparisonOperation) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843596"></a>

## FAvaFilterSuggestionPayload::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterSuggestionFactory.h, строка 26 · function

```
FAvaFilterSuggestionPayload::UE_AVA_INHERITS(FAvaFilterSuggestionPayload,IAvaTypeCastable)
```

Границы Ctags · строки 26–33

```
32 Пустое тело функции.
```

<a id="sym-843597"></a>

## FAvaFilterSuggestionItemPayload::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterSuggestionFactory.h, строка 49 · function

```
FAvaFilterSuggestionItemPayload::UE_AVA_INHERITS(FAvaFilterSuggestionItemPayload,FAvaFilterSuggestionPayload)
```

Границы Ctags · строки 49–59

```
58 Пустое тело функции.
```

<a id="sym-843598"></a>

## IAvaFilterSuggestionFactory::~IAvaFilterSuggestionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterSuggestionFactory.h, строка 72 · function

```
IAvaFilterSuggestionFactory::~IAvaFilterSuggestionFactory()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-843599"></a>

## IAvaFilterSuggestionFactory::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterSuggestionFactory.h, строка 82 · function

```
TSharedRef<InSuggestionFactoryType> IAvaFilterSuggestionFactory::MakeInstance(InArgsType &&...InArgs)
```

AST · строки 82–85

```
84 Возвращает MakeShared<InSuggestionFactoryType>(Forward<InArgsType>(InArgs)...)
```

<a id="sym-843600"></a>

## IAvaFilterSuggestionFactory::GetSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterSuggestionFactory.h, строка 91 · prototype

```
EAvaFilterSuggestionType IAvaFilterSuggestionFactory::GetSuggestionType() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843601"></a>

## IAvaFilterSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterSuggestionFactory.h, строка 94 · prototype

```
FName IAvaFilterSuggestionFactory::GetSuggestionIdentifier() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843602"></a>

## IAvaFilterSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/IAvaFilterSuggestionFactory.h, строка 100 · prototype

```
void IAvaFilterSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843603"></a>

## FAvaFilterColorSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterColorSuggestionFactory.cpp, строка 11 · function

```
void FAvaFilterColorSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

AST · строки 11–31

```
13 Объявляет — TSet<FString> ColorCache;
14 Объявляет — const FText ColorCategoryLabel = LOCTEXT("ColorCategoryLabel", "Ava-Outliner-Colors");
16 Если (const UAvaOutlinerSettings* Settings = UAvaOutlinerSettings::Get())
18   Перебор — for (const TTuple<FName, FLinearColor> ColorPair : Settings->GetColorMap())
20     Объявляет — FString ColorName = ColorPair.Key.ToString();
21     Объявляет — const FText DisplayName = FText::FromString(ColorName);
22     Вызывает ColorName.RemoveSpacesInline()
23     Объявляет — FString ColorSuggestion = FString::Printf(TEXT("Color=%s"), *ColorName);
24     Если ((InPayload->FilterValue.IsEmpty() || ColorSuggestion.Contains(InPayload->FilterValue)) && !ColorCache.Contains(ColorName))
26       Вызывает ColorCache.Add(ColorName)
27       Вызывает InPayload->OutPossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(ColorSuggestion), DisplayName, ColorCategoryLabel})
```

<a id="sym-843604"></a>

## FAvaFilterColorSuggestionFactory::GetSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterColorSuggestionFactory.h, строка 13 · function

```
EAvaFilterSuggestionType FAvaFilterColorSuggestionFactory::GetSuggestionType() const
```

AST · строки 13–13

```
13 Возвращает EAvaFilterSuggestionType::Generic
```

<a id="sym-843605"></a>

## FAvaFilterColorSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterColorSuggestionFactory.h, строка 14 · function

```
FName FAvaFilterColorSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 14–14

```
14 Возвращает KeyName
```

<a id="sym-843606"></a>

## FAvaFilterColorSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterColorSuggestionFactory.h, строка 15 · prototype

```
void FAvaFilterColorSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

[Разбор связанной реализации](symbols-0844.md#sym-843603)

<a id="sym-843607"></a>

## FAvaFilterNameSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterNameSuggestionFactory.cpp, строка 11 · function

```
void FAvaFilterNameSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

AST · строки 11–29

```
13 Если (const FAvaFilterSuggestionItemPayload* FilterPayload = InPayload->CastTo<FAvaFilterSuggestionItemPayload>())
15   Если (FilterPayload->Item)
17     Объявляет — const FText NameCategoryLabel = LOCTEXT("NameCategoryLabel", "Ava-Outliner-Name");
18     Объявляет — FString DisplayName = FilterPayload->Item->GetDisplayName().ToString();
19     Вызывает DisplayName.RemoveSpacesInline()
20     Объявляет — FString NameSuggestion = FString::Printf(TEXT("Name=%s"), *DisplayName);
22     Если ((FilterPayload->FilterValue.IsEmpty() || NameSuggestion.Contains(FilterPayload->FilterValue)) && !FilterPayload->OutFilterCache.Contains(NameSuggestion))
24       Вызывает FilterPayload->OutFilterCache.Add(NameSuggestion)
25       Вызывает FilterPayload->OutPossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(NameSuggestion), FilterPayload->Item->GetDisplayName(), NameCategoryLabel})
```

<a id="sym-843608"></a>

## FAvaFilterNameSuggestionFactory::GetSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterNameSuggestionFactory.h, строка 13 · function

```
EAvaFilterSuggestionType FAvaFilterNameSuggestionFactory::GetSuggestionType() const
```

AST · строки 13–13

```
13 Возвращает EAvaFilterSuggestionType::ItemBased
```

<a id="sym-843609"></a>

## FAvaFilterNameSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterNameSuggestionFactory.h, строка 14 · function

```
FName FAvaFilterNameSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 14–14

```
14 Возвращает KeyName
```

<a id="sym-843610"></a>

## FAvaFilterNameSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterNameSuggestionFactory.h, строка 15 · prototype

```
void FAvaFilterNameSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

[Разбор связанной реализации](symbols-0844.md#sym-843607)

<a id="sym-843611"></a>

## FAvaFilterTagSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterTagSuggestionFactory.cpp, строка 11 · function

```
void FAvaFilterTagSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

AST · строки 11–32

```
13 Если (const FAvaFilterSuggestionItemPayload* FilterPayload = InPayload->CastTo<FAvaFilterSuggestionItemPayload>())
15   Если (FilterPayload->Item)
17     Объявляет — const FText TagCategoryLabel = LOCTEXT("TagCategoryLabel", "Ava-Outliner-Tags");
18     Перебор — for (const FName& ItemTag : FilterPayload->Item->GetTags())
20       Объявляет — FString TagName = ItemTag.ToString();
21       Вызывает TagName.RemoveSpacesInline()
22       Объявляет — const FText NameForDisplayRoot = FText::FromName(ItemTag);
23       Объявляет — FString TagSuggestion = FString::Printf(TEXT("Tag=%s"), *TagName);
24       Если ((FilterPayload->FilterValue.IsEmpty() || TagSuggestion.Contains(FilterPayload->FilterValue)) && !FilterPayload->OutFilterCache.Contains(TagSuggestion))
26         Вызывает FilterPayload->OutFilterCache.Add(TagSuggestion)
27         Вызывает FilterPayload->OutPossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(TagSuggestion), NameForDisplayRoot, TagCategoryLabel})
```

<a id="sym-843612"></a>

## FAvaFilterTagSuggestionFactory::GetSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterTagSuggestionFactory.h, строка 13 · function

```
EAvaFilterSuggestionType FAvaFilterTagSuggestionFactory::GetSuggestionType() const
```

AST · строки 13–13

```
13 Возвращает EAvaFilterSuggestionType::ItemBased
```

<a id="sym-843613"></a>

## FAvaFilterTagSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterTagSuggestionFactory.h, строка 14 · function

```
FName FAvaFilterTagSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 14–14

```
14 Возвращает KeyName
```

<a id="sym-843614"></a>

## FAvaFilterTagSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterTagSuggestionFactory.h, строка 15 · prototype

```
void FAvaFilterTagSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

[Разбор связанной реализации](symbols-0844.md#sym-843611)

<a id="sym-843615"></a>

## FAvaFilterTypeSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterTypeSuggestionFactory.cpp, строка 11 · function

```
void FAvaFilterTypeSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

AST · строки 11–29

```
13 Если (const FAvaFilterSuggestionItemPayload* FilterPayload = InPayload->CastTo<FAvaFilterSuggestionItemPayload>())
15   Если (FilterPayload->Item)
17     Объявляет — const FText TypeCategoryLabel = LOCTEXT("TypeCategoryLabel", "Ava-Outliner-Type");
18     Объявляет — FString ClassName = FilterPayload->Item->GetClassName().ToString();
19     Вызывает ClassName.RemoveSpacesInline()
20     Объявляет — const FText ClassNameWithSpaces = FilterPayload->Item->GetClassName();
21     Объявляет — FString TypeSuggestion = FString::Printf(TEXT("Type=%s"), *ClassName);
22     Если ((FilterPayload->FilterValue.IsEmpty() || TypeSuggestion.Contains(FilterPayload->FilterValue)) && !FilterPayload->OutFilterCache.Contains(TypeSuggestion))
24       Вызывает FilterPayload->OutFilterCache.Add(TypeSuggestion)
25       Вызывает FilterPayload->OutPossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(TypeSuggestion),ClassNameWithSpaces, TypeCategoryLabel})
```

<a id="sym-843616"></a>

## FAvaFilterTypeSuggestionFactory::GetSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterTypeSuggestionFactory.h, строка 13 · function

```
EAvaFilterSuggestionType FAvaFilterTypeSuggestionFactory::GetSuggestionType() const
```

AST · строки 13–13

```
13 Возвращает EAvaFilterSuggestionType::ItemBased
```

<a id="sym-843617"></a>

## FAvaFilterTypeSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterTypeSuggestionFactory.h, строка 14 · function

```
FName FAvaFilterTypeSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 14–14

```
14 Возвращает KeyName
```

<a id="sym-843618"></a>

## FAvaFilterTypeSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Filters/Suggestions/AvaFilterTypeSuggestionFactory.h, строка 15 · prototype

```
void FAvaFilterTypeSuggestionFactory::AddSuggestion(const TSharedRef<FAvaFilterSuggestionPayload> InPayload)
```

[Разбор связанной реализации](symbols-0844.md#sym-843615)

<a id="sym-843619"></a>

## FAvaOutlinerObjectIconCustomization::FAvaOutlinerObjectIconCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Icon/AvaOutlinerObjectIconCustomization.cpp, строка 8 · function

```
FAvaOutlinerObjectIconCustomization::FAvaOutlinerObjectIconCustomization(const UClass * InSupportedClass)
```

AST · строки 8–16

```
10 Записывает в SupportedClassName значение FName(TEXT(""))
12 Если (IsValid(InSupportedClass))
14   Записывает в SupportedClassName значение InSupportedClass->GetFName()
```

<a id="sym-843620"></a>

## FAvaOutlinerObjectIconCustomization::SetOverriddenIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Icon/AvaOutlinerObjectIconCustomization.cpp, строка 18 · function

```
void FAvaOutlinerObjectIconCustomization::SetOverriddenIcon(const FOnGetOverriddenObjectIcon & InOverriddenIcon)
```

Выполняет присваивание OnGetOverriddenIcon из InOverriddenIcon. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в OnGetOverriddenIcon значение InOverriddenIcon
```

<a id="sym-843621"></a>

## FAvaOutlinerObjectIconCustomization::GetOutlinerItemIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Icon/AvaOutlinerObjectIconCustomization.cpp, строка 23 · function

```
FName FAvaOutlinerObjectIconCustomization::GetOutlinerItemIdentifier() const
```

AST · строки 23–26

```
25 Возвращает SupportedClassName
```

<a id="sym-843622"></a>

## FAvaOutlinerObjectIconCustomization::HasOverrideIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Icon/AvaOutlinerObjectIconCustomization.cpp, строка 28 · function

```
bool FAvaOutlinerObjectIconCustomization::HasOverrideIcon(TSharedPtr<const FAvaOutlinerItem> InOutlinerItem) const
```

AST · строки 28–42

```
30 Если (const FAvaOutlinerObject* ObjectItem = InOutlinerItem->CastTo<FAvaOutlinerObject>())
32   Если (const UObject* Object = ObjectItem->GetObject())
34     Если (const UObject* ObjectClass = Object->GetClass())
36       Возвращает ObjectClass->GetFName() == SupportedClassName
41 Возвращает false
```

<a id="sym-843623"></a>

## FAvaOutlinerObjectIconCustomization::GetOverrideIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Icon/AvaOutlinerObjectIconCustomization.cpp, строка 44 · function

```
FSlateIcon FAvaOutlinerObjectIconCustomization::GetOverrideIcon(TSharedPtr<const FAvaOutlinerItem> InOutlinerItem) const
```

AST · строки 44–52

```
46 Если (HasOverrideIcon(InOutlinerItem) && OnGetOverriddenIcon.IsBound())
48   Возвращает OnGetOverriddenIcon.Execute(InOutlinerItem)
51 Возвращает FSlateIcon()
```

<a id="sym-843624"></a>

## FAvaOutlinerActor::FAvaOutlinerActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 20 · function

```
FAvaOutlinerActor::FAvaOutlinerActor(IAvaOutliner & InOutliner,AActor * InActor)
```

AST · строки 20–24

```
21 Инициализирует — : Super(InOutliner, InActor) , Actor(InActor)
23 Пустое тело функции.
```

<a id="sym-843625"></a>

## FAvaOutlinerActor::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 26 · function

```
void FAvaOutlinerActor::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

AST · строки 26–56

```
28 Вызывает Super::FindChildren(OutChildren, bRecursive)
30 Объявляет — AActor* const UnderlyingActor = GetActor();
31 Если (!UnderlyingActor)
33   Завершает вызов без значения
36 Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
37 Объявляет — const TArray<TWeakObjectPtr<AActor>> OutlinerChildren = OutlinerPrivate.GetActorSceneOutlinerChildren(UnderlyingActor);
41 Вызывает OutChildren.Reserve(OutChildren.Num() + OutlinerChildren.Num())
43 Перебор — for (const TWeakObjectPtr<AActor>& ChildWeak : OutlinerChildren)
45   Если (AActor* const Child = ChildWeak.Get())
47     Объявляет — const FAvaOutlinerItemPtr ChildActorItem = Outliner.FindOrAdd<FAvaOutlinerActor>(Child);
48     Объявляет — const FAvaOutlinerItemFlagGuard Guard(ChildActorItem, EAvaOutlinerItemFlags::IgnorePendingKill);
49     Вызывает OutChildren.Add(ChildActorItem)
50     Если (bRecursive)
52       Вызывает ChildActorItem->FindChildren(OutChildren, bRecursive)
```

<a id="sym-843626"></a>

## FAvaOutlinerActor::GetItemProxies

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 58 · function

```
void FAvaOutlinerActor::GetItemProxies(TArray<TSharedPtr<FAvaOutlinerItemProxy>> & OutItemProxies)
```

AST · строки 58–65

```
60 Вызывает Super::GetItemProxies(OutItemProxies)
61 Если (TSharedPtr<FAvaOutlinerItemProxy> ComponentItemProxy = Outliner.GetOrCreateItemProxy<FAvaOutlinerComponentProxy>(SharedThis(this)))
63   Вызывает OutItemProxies.Add(ComponentItemProxy)
```

<a id="sym-843627"></a>

## FAvaOutlinerActor::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 67 · function

```
bool FAvaOutlinerActor::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

AST · строки 67–71

```
70 Возвращает Super::CanAddChild(InChild) && InChild->IsA<FAvaOutlinerActor>()
```

<a id="sym-843628"></a>

## FAvaOutlinerActor::OnChildrenAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 73 · function

```
void FAvaOutlinerActor::OnChildrenAdded(TConstArrayView<FAvaOutlinerItemPtr> InAddedChildren,const FAvaOutlinerAddItemParams & InAddItemParams)
```

AST · строки 73–126

```
75 Вызывает Super::OnChildrenAdded(InAddedChildren, InAddItemParams)
77 Перебор — for (const FAvaOutlinerItemPtr& Item : InAddedChildren)
79   Объявляет — FAvaOutlinerActor* ActorItem = Item->CastTo<FAvaOutlinerActor>();
80   Если (!ActorItem)
82     Переходит к следующей итерации — continue;
85   Если (AActor* const ChildActor = ActorItem->GetActor())
87     Объявляет — AActor* const ParentActor = GetActor();
89     Объявляет — USceneComponent* const ChildRoot = ChildActor->GetRootComponent();
90     Объявляет — USceneComponent* const ParentRoot = ParentActor ? ParentActor->GetDefaultAttachComponent() : nullptr;
95     Если (ChildRoot && ChildRoot->Mobility == EComponentMobility::Static && ParentRoot && ParentRoot->Mobility != EComponentMobility::Static)
98       Вызывает ChildRoot->SetMobility(ParentRoot->Mobility)
101     Объявляет — EAvaOutlinerHierarchyChangeType ChangeType;
103     Если (ParentActor != ChildActor->GetAttachParentActor() && GUnrealEd->CanParentActors(ParentActor, ChildActor))
106       Вызывает ChildActor->Modify()
107       Вызывает ParentActor->Modify(false)
110       Вызывает ChildRoot->AttachToComponent(ParentRoot , InAddItemParams.AttachmentTransformRules.Get(FAttachmentTransformRules::KeepWorldTransform) , NAME_None)
114       Записывает в ChangeType значение EAvaOutlinerHierarchyChangeType::Attached
116     Иначе
118       Записывает в ChangeType значение EAvaOutlinerHierarchyChangeType::Rearranged
121     Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
122     Вызывает OutlinerPrivate.QueueActorHierarchyChange(ChildActor, ParentActor, ChangeType)
```

<a id="sym-843629"></a>

## FAvaOutlinerActor::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 128 · function

```
bool FAvaOutlinerActor::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

AST · строки 128–160

```
131 Если (InRemoveItemParams.Item.IsValid() && Children.Contains(InRemoveItemParams.Item))
133   Если (const FAvaOutlinerActor* const ActorItem = InRemoveItemParams.Item->CastTo<FAvaOutlinerActor>())
135     Объявляет — AActor* const ChildActor = ActorItem->GetActor();
137     Объявляет — const AActor* const ParentActor = GetActor();
139     Если (ChildActor && ParentActor)
141       Объявляет — USceneComponent* const ChildRoot = ChildActor->GetRootComponent();
142       Если (ChildRoot && ChildRoot->GetAttachParent())
144         Объявляет — AActor* OldParentActor = ChildRoot->GetAttachParent()->GetOwner();
146         Если (OldParentActor == ParentActor)
148           Вызывает OldParentActor->Modify(false)
149           Вызывает ChildRoot->DetachFromComponent(InRemoveItemParams.DetachmentTransformRules.Get(FDetachmentTransformRules::KeepWorldTransform))
151           Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
152           Вызывает OutlinerPrivate.QueueActorHierarchyChange(ChildActor, ParentActor, EAvaOutlinerHierarchyChangeType::Detached)
157   Возвращает RemoveChildChecked(InRemoveItemParams.Item)
159 Возвращает false
```

<a id="sym-843630"></a>

## FAvaOutlinerActor::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 162 · function

```
bool FAvaOutlinerActor::IsAllowedInOutliner() const
```

AST · строки 162–166

```
164 Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
165 Возвращает OutlinerPrivate.IsActorAllowedInOutliner(GetActor())
```

<a id="sym-843631"></a>

## FAvaOutlinerActor::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 168 · function

```
EAvaOutlinerItemViewMode FAvaOutlinerActor::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

AST · строки 168–173

```
172 Возвращает EAvaOutlinerItemViewMode::ItemTree | ~EAvaOutlinerItemViewMode::HorizontalItemList
```

<a id="sym-843632"></a>

## FAvaOutlinerActor::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 175 · function

```
bool FAvaOutlinerActor::GetVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

AST · строки 175–192

```
177 Если (const AActor* const UnderlyingActor = GetActor())
179   Выбор ветви — switch (VisibilityType)
181     Ветка EAvaOutlinerVisibilityType::Editor
182       Возвращает !UnderlyingActor->IsTemporarilyHiddenInEditor(true)
184     Ветка EAvaOutlinerVisibilityType::Runtime
185       Возвращает !UnderlyingActor->IsHidden()
187     Ветка default
188       Выходит из ближайшего цикла или switch — break;
191 Возвращает false
```

<a id="sym-843633"></a>

## FAvaOutlinerActor::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 194 · function

```
void FAvaOutlinerActor::OnVisibilityChanged(EAvaOutlinerVisibilityType Visibility,bool bNewVisibility)
```

AST · строки 194–212

```
196 Если (AActor* const UnderlyingActor = GetActor())
198   Выбор ветви — switch (Visibility)
200     Ветка EAvaOutlinerVisibilityType::Editor
200       Вызывает UnderlyingActor->Modify()
201       Вызывает UnderlyingActor->SetIsTemporarilyHiddenInEditor(!bNewVisibility)
202       Выходит из ближайшего цикла или switch — break;
204     Ветка EAvaOutlinerVisibilityType::Runtime
204       Вызывает UnderlyingActor->Modify()
205       Вызывает UnderlyingActor->SetActorHiddenInGame(!bNewVisibility)
206       Выходит из ближайшего цикла или switch — break;
208     Ветка default
209       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-843634"></a>

## FAvaOutlinerActor::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 214 · function

```
bool FAvaOutlinerActor::Rename(const FString & InName)
```

AST · строки 214–231

```
216 Объявляет — AActor* const UnderlyingActor = GetActor();
217 Объявляет — const bool bIsActorLabelEditable = UnderlyingActor && UnderlyingActor->IsActorLabelEditable();
219 Объявляет — bool bRenamed = false;
221 Если (bIsActorLabelEditable && !InName.Equals(UnderlyingActor->GetActorLabel(), ESearchCase::CaseSensitive))
223   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AvaOutlinerRenameActor", "Rename Actor"));
224   Вызывает FActorLabelUtilities::RenameExistingActor(UnderlyingActor, InName)
225   Записывает в bRenamed значение true
228 Вызывает Super::Rename(InName)
230 Возвращает bRenamed
```

<a id="sym-843635"></a>

## FAvaOutlinerActor::SetLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 233 · function

```
void FAvaOutlinerActor::SetLocked(bool bInIsLocked)
```

AST · строки 233–240

```
235 Если (AActor* const UnderlyingActor = GetActor())
237   Вызывает UnderlyingActor->SetLockLocation(bInIsLocked)
239 Вызывает Super::SetLocked(bInIsLocked)
```

<a id="sym-843636"></a>

## FAvaOutlinerActor::IsLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 242 · function

```
bool FAvaOutlinerActor::IsLocked() const
```

AST · строки 242–249

```
244 Если (const AActor* const UnderlyingActor = GetActor())
246   Возвращает UnderlyingActor->IsLockLocation()
248 Возвращает false
```

<a id="sym-843637"></a>

## FAvaOutlinerActor::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 251 · function

```
FText FAvaOutlinerActor::GetDisplayName() const
```

AST · строки 251–258

```
253 Если (const AActor* const UnderlyingActor = GetActor())
255   Возвращает FText::FromString(UnderlyingActor->GetActorLabel())
257 Возвращает FText::GetEmpty()
```

<a id="sym-843638"></a>

## FAvaOutlinerActor::GetTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 260 · function

```
TArray<FName> FAvaOutlinerActor::GetTags() const
```

AST · строки 260–267

```
262 Если (AActor* const UnderlyingActor = GetActor())
264   Возвращает UnderlyingActor->Tags
266 Возвращает Super::GetTags()
```

<a id="sym-843639"></a>

## FAvaOutlinerActor::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 269 · function

```
TOptional<EItemDropZone> FAvaOutlinerActor::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 269–290

```
271 Если (const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
274   Перебор — for (const FAssetData& Asset : AssetDragDropOp->GetAssets())
276     Объявляет — UActorFactory* ActorFactory = AssetDragDropOp->GetActorFactory();
277     Если (!ActorFactory)
279       Записывает в ActorFactory значение FActorFactoryAssetProxy::GetFactoryForAsset(Asset)
281     Если (!ActorFactory || !ActorFactory->CanPlaceElementsFromAssetData(Asset))
283       Возвращает TOptional<EItemDropZone>()
286   Возвращает InDropZone
289 Возвращает Super::CanAcceptDrop(InDragDropEvent, InDropZone)
```

<a id="sym-843640"></a>

## FAvaOutlinerActor::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 292 · function

```
FReply FAvaOutlinerActor::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InDropZone)
```

AST · строки 292–304

```
294 Если (const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>())
296   Если (const AActor* const UnderlyingActor = GetActor())
298     Возвращает CreateItemsFromAssetDrop(AssetDragDropOp, InDropZone, UnderlyingActor->GetLevel())
300   Возвращает FReply::Unhandled()
303 Возвращает Super::AcceptDrop(DragDropEvent, InDropZone)
```

<a id="sym-843641"></a>

## FAvaOutlinerActor::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerActor.cpp, строка 306 · function

```
void FAvaOutlinerActor::SetObject_Impl(UObject * InObject)
```

AST · строки 306–310

```
308 Вызывает Super::SetObject_Impl(InObject)
309 Записывает в Actor значение Cast<AActor>(InObject)
```

<a id="sym-843642"></a>

## FAvaOutlinerComponent::FAvaOutlinerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 17 · function

```
FAvaOutlinerComponent::FAvaOutlinerComponent(IAvaOutliner & InOutliner,USceneComponent * InComponent)
```

AST · строки 17–21

```
18 Инициализирует — : Super(InOutliner, InComponent) , Component(InComponent)
20 Пустое тело функции.
```

<a id="sym-843643"></a>

## FAvaOutlinerComponent::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 23 · function

```
void FAvaOutlinerComponent::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

AST · строки 23–46

```
25 Вызывает Super::FindChildren(OutChildren, bRecursive)
27 Объявляет — const USceneComponent* const UnderlyingComponent = GetComponent();
29 Если (UnderlyingComponent)
31   Перебор — for (USceneComponent* const Comp : UnderlyingComponent->GetAttachChildren())
34     Если (IsValid(Comp) && Comp->GetOwner() == UnderlyingComponent->GetOwner())
36       Объявляет — const FAvaOutlinerItemPtr ChildItem = Outliner.FindOrAdd<FAvaOutlinerComponent>(Comp);
37       Вызывает check(ChildItem.IsValid())
38       Вызывает OutChildren.Add(ChildItem)
39       Если (bRecursive)
41         Вызывает ChildItem->FindChildren(OutChildren, bRecursive)
```

<a id="sym-843644"></a>

## FAvaOutlinerComponent::GetItemProxies

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 48 · function

```
void FAvaOutlinerComponent::GetItemProxies(TArray<TSharedPtr<FAvaOutlinerItemProxy>> & OutItemProxies)
```

AST · строки 48–58

```
50 Вызывает Super::GetItemProxies(OutItemProxies)
51 Если (UPrimitiveComponent* const PrimitiveComponent = Cast<UPrimitiveComponent>(GetComponent()))
53   Если (TSharedPtr<FAvaOutlinerItemProxy> MaterialItemProxy = Outliner.GetOrCreateItemProxy<FAvaOutlinerMaterialProxy>(SharedThis(this)))
55     Вызывает OutItemProxies.Add(MaterialItemProxy)
```

<a id="sym-843645"></a>

## FAvaOutlinerComponent::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 60 · function

```
bool FAvaOutlinerComponent::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

AST · строки 60–64

```
63 Возвращает Super::CanAddChild(InChild) && InChild->IsA<FAvaOutlinerComponent>()
```

<a id="sym-843646"></a>

## FAvaOutlinerComponent::OnChildrenAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 66 · function

```
void FAvaOutlinerComponent::OnChildrenAdded(TConstArrayView<FAvaOutlinerItemPtr> InAddedChildren,const FAvaOutlinerAddItemParams & InAddItemParams)
```

AST · строки 66–100

```
68 Вызывает Super::OnChildrenAdded(InAddedChildren, InAddItemParams)
70 Перебор — for (const FAvaOutlinerItemPtr& Item : InAddedChildren)
72   Объявляет — FAvaOutlinerComponent* ComponentItem = Item->CastTo<FAvaOutlinerComponent>();
73   Если (!ComponentItem)
75     Переходит к следующей итерации — continue;
78   Если (USceneComponent* const ChildComp = ComponentItem->GetComponent())
80     Объявляет — USceneComponent* const UnderlyingComponent = GetComponent();
81     Объявляет — USceneComponent* const AttachParent = ChildComp->GetAttachParent();
84     Если (ChildComp && ChildComp->Mobility == EComponentMobility::Static && AttachParent && AttachParent->Mobility != EComponentMobility::Static)
87       Вызывает ChildComp->SetMobility(AttachParent->Mobility)
90     Если (UnderlyingComponent && AttachParent != UnderlyingComponent)
92       Если (AttachParent)
94         Вызывает AttachParent->Modify()
96       Вызывает ChildComp->AttachToComponent(UnderlyingComponent, FAttachmentTransformRules::KeepRelativeTransform, NAME_None)
```

<a id="sym-843647"></a>

## FAvaOutlinerComponent::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 102 · function

```
bool FAvaOutlinerComponent::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

AST · строки 102–122

```
104 Если (InRemoveItemParams.Item.IsValid())
106   Если (const FAvaOutlinerComponent* const ComponentItem = InRemoveItemParams.Item->CastTo<FAvaOutlinerComponent>())
108     Объявляет — USceneComponent* const UnderlyingComponent = GetComponent();
109     Если (USceneComponent* const ChildComp = ComponentItem->GetComponent())
111       Объявляет — const USceneComponent* const AttachParent = ChildComp->GetAttachParent();
112       Если (UnderlyingComponent && AttachParent == UnderlyingComponent)
114         Вызывает UnderlyingComponent->Modify()
115         Вызывает ChildComp->DetachFromComponent(InRemoveItemParams.DetachmentTransformRules.Get(FDetachmentTransformRules::KeepRelativeTransform))
119   Возвращает RemoveChildChecked(InRemoveItemParams.Item)
121 Возвращает true
```

<a id="sym-843648"></a>

## FAvaOutlinerComponent::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 124 · function

```
EAvaOutlinerItemViewMode FAvaOutlinerComponent::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

AST · строки 124–129

```
128 Возвращает EAvaOutlinerItemViewMode::ItemTree | ~EAvaOutlinerItemViewMode::HorizontalItemList
```

<a id="sym-843649"></a>

## FAvaOutlinerComponent::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 131 · function

```
bool FAvaOutlinerComponent::IsAllowedInOutliner() const
```

AST · строки 131–142

```
133 Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
136 Объявляет — const USceneComponent* const UnderlyingComponent = GetComponent();
137 Если (!UnderlyingComponent || !OutlinerPrivate.IsActorAllowedInOutliner(UnderlyingComponent->GetOwner()))
139   Возвращает false
141 Возвращает OutlinerPrivate.IsComponentAllowedInOutliner(UnderlyingComponent)
```

<a id="sym-843650"></a>

## FAvaOutlinerComponent::GenerateLabelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 144 · function

```
TSharedRef<SWidget> FAvaOutlinerComponent::GenerateLabelWidget(const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 144–147

```
146 Возвращает SNew(SAvaOutlinerLabelComponent, SharedThis(this), InRow)
```

<a id="sym-843651"></a>

## FAvaOutlinerComponent::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 149 · function

```
bool FAvaOutlinerComponent::GetVisibility(EAvaOutlinerVisibilityType VisibilityType) const
```

AST · строки 149–167

```
151 Объявляет — const USceneComponent* const UnderlyingComponent = GetComponent();
152 Если (UnderlyingComponent)
154   Выбор ветви — switch (VisibilityType)
156     Ветка EAvaOutlinerVisibilityType::Editor
157       Возвращает UnderlyingComponent->IsVisibleInEditor()
159     Ветка EAvaOutlinerVisibilityType::Runtime
160       Возвращает !UnderlyingComponent->bHiddenInGame
162     Ветка default
163       Выходит из ближайшего цикла или switch — break;
166 Возвращает false
```

<a id="sym-843652"></a>

## FAvaOutlinerComponent::OnVisibilityChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 169 · function

```
void FAvaOutlinerComponent::OnVisibilityChanged(EAvaOutlinerVisibilityType VisibilityType,bool bNewVisibility)
```

AST · строки 169–187

```
171 Объявляет — USceneComponent* const UnderlyingComponent = GetComponent();
172 Если (UnderlyingComponent)
174   Выбор ветви — switch (VisibilityType)
176     Ветка EAvaOutlinerVisibilityType::Editor
177       Вызывает UnderlyingComponent->SetVisibility(bNewVisibility)
178       Выходит из ближайшего цикла или switch — break;
180     Ветка EAvaOutlinerVisibilityType::Runtime
181       Вызывает UnderlyingComponent->SetHiddenInGame(!bNewVisibility)
182       Выходит из ближайшего цикла или switch — break;
184     Ветка default
184       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-843653"></a>

## FAvaOutlinerComponent::GetItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 189 · function

```
FLinearColor FAvaOutlinerComponent::GetItemColor() const
```

Возвращает результат FLinearColor с аргументами 0.5f, 0.5f, 0.5f, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает FLinearColor(0.5f, 0.5f, 0.5f, 1.f)
```

<a id="sym-843654"></a>

## FAvaOutlinerComponent::GetTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 194 · function

```
TArray<FName> FAvaOutlinerComponent::GetTags() const
```

AST · строки 194–201

```
196 Если (USceneComponent* const UnderlyingComponent = GetComponent())
198   Возвращает UnderlyingComponent->ComponentTags
200 Возвращает Super::GetTags()
```

<a id="sym-843655"></a>

## FAvaOutlinerComponent::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponent.cpp, строка 203 · function

```
void FAvaOutlinerComponent::SetObject_Impl(UObject * InObject)
```

AST · строки 203–207

```
205 Вызывает Super::SetObject_Impl(InObject)
206 Записывает в Component значение Cast<USceneComponent>(InObject)
```

<a id="sym-843656"></a>

## FAvaOutlinerComponentProxy::FAvaOutlinerComponentProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponentProxy.cpp, строка 13 · function

```
FAvaOutlinerComponentProxy::FAvaOutlinerComponentProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 13–16

```
14 Инициализирует — : Super(InOutliner, InParentItem)
15 Пустое тело функции.
```

<a id="sym-843657"></a>

## FAvaOutlinerComponentProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponentProxy.cpp, строка 18 · function

```
FText FAvaOutlinerComponentProxy::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Components". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("DisplayName", "Components")
```

<a id="sym-843658"></a>

## FAvaOutlinerComponentProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponentProxy.cpp, строка 23 · function

```
FSlateIcon FAvaOutlinerComponentProxy::GetIcon() const
```

AST · строки 23–26

```
25 Возвращает FSlateIconFinder::FindIconForClass(USceneComponent::StaticClass())
```

<a id="sym-843659"></a>

## FAvaOutlinerComponentProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponentProxy.cpp, строка 28 · function

```
FText FAvaOutlinerComponentProxy::GetIconTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Shows the Components in an Actor. Visualization, non-editable and UCS Components are excluded". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("Tooltip", "Shows the Components in an Actor. Visualization, non-editable and UCS Components are excluded")
```

<a id="sym-843660"></a>

## FAvaOutlinerComponentProxy::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponentProxy.cpp, строка 33 · function

```
EAvaOutlinerItemViewMode FAvaOutlinerComponentProxy::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

AST · строки 33–38

```
37 Возвращает EAvaOutlinerItemViewMode::ItemTree | ~EAvaOutlinerItemViewMode::HorizontalItemList
```

<a id="sym-843661"></a>

## FAvaOutlinerComponentProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerComponentProxy.cpp, строка 40 · function

```
void FAvaOutlinerComponentProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

AST · строки 40–64

```
42 Если (const FAvaOutlinerActor* const ActorItem = InParent->CastTo<FAvaOutlinerActor>())
44   Объявляет — const AActor* const Actor = ActorItem->GetActor();
46   Если (!Actor)
48     Завершает вызов без значения
51   Если (USceneComponent* const RootComponent = Actor->GetRootComponent())
53     Объявляет — const FAvaOutlinerItemPtr RootItem = Outliner.FindOrAdd<FAvaOutlinerComponent>(RootComponent);
54     Вызывает RootItem->SetParent(SharedThis(this))
56     Вызывает OutChildren.Add(RootItem)
58     Если (bInRecursive)
60       Вызывает RootItem->FindChildren(OutChildren, bInRecursive)
```

<a id="sym-843662"></a>

## UE::AvaOutliner::Private::GetDetachmentRuleFromAttachmentRule

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 28 · function

```
EDetachmentRule UE::AvaOutliner::Private::GetDetachmentRuleFromAttachmentRule(EAttachmentRule AttachmentRule)
```

AST · строки 28–38

```
30 Выбор ветви — switch (AttachmentRule)
32   Ветка EAttachmentRule::KeepRelative
33     Возвращает EDetachmentRule::KeepRelative
35   Ветка default
36     Возвращает EDetachmentRule::KeepWorld
```

<a id="sym-843663"></a>

## UE::AvaOutliner::Private::GetDetachmentRulesFromAttachmentRules

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 40 · function

```
FDetachmentTransformRules UE::AvaOutliner::Private::GetDetachmentRulesFromAttachmentRules(const TOptional<FAttachmentTransformRules> & AttachmentTransformRules)
```

AST · строки 40–53

```
42 Если (AttachmentTransformRules.IsSet())
44   Возвращает FDetachmentTransformRules( GetDetachmentRuleFromAttachmentRule(AttachmentTransformRules->LocationRule), GetDetachmentRuleFromAttachmentRule(AttachmentTransformRules->RotationRule), GetDetachmentRuleFromAttachmentRule(AttachmentTransformRules->ScaleRule), true )
52 Возвращает FDetachmentTransformRules::KeepWorldTransform
```

<a id="sym-843664"></a>

## FAvaOutlinerItem::FAvaOutlinerItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 56 · function

```
FAvaOutlinerItem::FAvaOutlinerItem(IAvaOutliner & InOutliner)
```

AST · строки 56–59

```
57 Инициализирует — : Outliner(InOutliner)
58 Пустое тело функции.
```

<a id="sym-843665"></a>

## FAvaOutlinerItem::~FAvaOutlinerItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 61 · function

```
FAvaOutlinerItem::~FAvaOutlinerItem()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-843666"></a>

## FAvaOutlinerItem::GetOwnerOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 65 · function

```
TSharedRef<IAvaOutliner> FAvaOutlinerItem::GetOwnerOutliner() const
```

Возвращает результат Outliner.AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Outliner.AsShared()
```

<a id="sym-843667"></a>

## FAvaOutlinerItem::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 70 · function

```
bool FAvaOutlinerItem::IsItemValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–73

```
72 Возвращает true
```

<a id="sym-843668"></a>

## FAvaOutlinerItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 75 · function

```
void FAvaOutlinerItem::RefreshChildren()
```

AST · строки 75–141

```
77 Объявляет — TArray<FAvaOutlinerItemPtr> FoundChildren;
78 Вызывает FindValidChildren(FoundChildren, /*bRecursiveFind=*/false)
80 Объявляет — TArray<FAvaOutlinerItemPtr> Sortable;
81 Объявляет — TArray<FAvaOutlinerItemPtr> Unsortable;
82 Вызывает UE::AvaOutliner::SplitItems(FoundChildren, Sortable, Unsortable)
85 Объявляет — TSet<FAvaOutlinerItemPtr> NewSortableChildren(Sortable);
86 Объявляет — TSet<FAvaOutlinerItemPtr> NewUnsortableChildren(Unsortable);
90 Цикл — for (TArray<FAvaOutlinerItemPtr>::TIterator ItemIter(Children); ItemIter; ++ItemIter)
92   Объявляет — FAvaOutlinerItemPtr Item(*ItemIter);
93   Если (!Item.IsValid() || NewUnsortableChildren.Contains(Item))
95     Вызывает ItemIter.RemoveCurrent()
97   Иначе
97     Если (!NewSortableChildren.Contains(Item) || !Item->IsItemValid())
99       Вызывает Item->SetParent(nullptr)
100       Вызывает ItemIter.RemoveCurrent()
103   Вызывает NewSortableChildren.Remove(Item)
104   Вызывает NewUnsortableChildren.Remove(Item)
109 Объявляет — auto FindGrandChildren = [](const TSet<FAvaOutlinerItemPtr>& InChildren) { for (const FAvaOutlinerItemPtr& Child : InChildren) { TArray<FAvaOutlinerItemPtr> GrandChildren; Child->FindValidChildren(GrandChildren, /*bRecursiveFind=*/true); } };
118 Вызывает FindGrandChildren(NewUnsortableChildren)
119 Вызывает FindGrandChildren(NewSortableChildren)
124 Если (Sortable.Num() > Children.Num())
126   Вызывает check(!NewSortableChildren.IsEmpty())
127   Вызывает HandleNewSortableChildren(NewSortableChildren.Array())
132 Вызывает Unsortable.Append(MoveTemp(Children))
133 Записывает в Children значение MoveTemp(Unsortable)
136 Объявляет — const FAvaOutlinerItemPtr This = SharedThis(this);
137 Перебор — for (const FAvaOutlinerItemPtr& Child : Children)
139   Вызывает Child->SetParent(This)
```

<a id="sym-843669"></a>

## FAvaOutlinerItem::RefreshChildren::__anon931a6a3b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 110 · function

```
FAvaOutlinerItem::RefreshChildren::__anon931a6a3b0102(const TSet<FAvaOutlinerItemPtr>& InChildren)
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — []
111 Перебор — for (const FAvaOutlinerItemPtr& Child : InChildren)
113   Объявляет — TArray<FAvaOutlinerItemPtr> GrandChildren;
114   Вызывает Child->FindValidChildren(GrandChildren, /*bRecursiveFind=*/true)
```

<a id="sym-843670"></a>

## FAvaOutlinerItem::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 143 · function

```
void FAvaOutlinerItem::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

AST · строки 143–159

```
145 Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
147 Объявляет — TArray<TSharedPtr<FAvaOutlinerItemProxy>> ItemProxies;
148 Вызывает OutlinerPrivate.GetItemProxiesForItem(SharedThis(this), ItemProxies)
149 Вызывает OutChildren.Reserve(OutChildren.Num() + ItemProxies.Num())
151 Перебор — for (const TSharedPtr<FAvaOutlinerItemProxy>& ItemProxy : ItemProxies)
153   Вызывает OutChildren.Add(ItemProxy)
154   Если (bRecursive)
156     Вызывает ItemProxy->FindChildren(OutChildren, bRecursive)
```

<a id="sym-843671"></a>

## FAvaOutlinerItem::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 161 · function

```
bool FAvaOutlinerItem::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

Возвращает результат InChild.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает InChild.IsValid()
```

<a id="sym-843672"></a>

## FAvaOutlinerItem::AddChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 166 · function

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerItem::AddChildren(const FAvaOutlinerAddItemParams & InAddItemParams)
```

Возвращает результат AddChildrenInternal с аргументами InAddItemParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает AddChildrenInternal(InAddItemParams)
```

<a id="sym-843673"></a>

## FAvaOutlinerItem::RemoveChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 171 · function

```
bool FAvaOutlinerItem::RemoveChild(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

AST · строки 171–178

```
173 Если (InRemoveItemParams.Item.IsValid())
175   Возвращает RemoveChildChecked(InRemoveItemParams)
177 Возвращает false
```

<a id="sym-843674"></a>

## FAvaOutlinerItem::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 180 · function

```
void FAvaOutlinerItem::SetParent(FAvaOutlinerItemPtr InParent)
```

Выполняет присваивание ParentWeak из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–184

```
183 Записывает в ParentWeak значение InParent
```

<a id="sym-843675"></a>

## FAvaOutlinerItem::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 186 · function

```
EAvaOutlinerItemViewMode FAvaOutlinerItem::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

Возвращает результат InOutlinerView.GetItemDefaultViewMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает InOutlinerView.GetItemDefaultViewMode()
```

<a id="sym-843676"></a>

## FAvaOutlinerItem::GetItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 191 · function

```
FAvaOutlinerItemId FAvaOutlinerItem::GetItemId() const
```

AST · строки 191–199

```
193 Если (ItemId.IsValid())
195   Возвращает ItemId
197 Вызывает const_cast<FAvaOutlinerItem*>(this)->RecalculateItemId()
198 Возвращает ItemId
```

<a id="sym-843677"></a>

## FAvaOutlinerItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 201 · function

```
const FSlateBrush * FAvaOutlinerItem::GetIconBrush() const
```

AST · строки 201–210

```
203 Объявляет — const FSlateIcon Icon = FAvaOutlinerModule::Get().FindOverrideIcon(SharedThis(this));
204 Если (Icon.IsSet())
206   Возвращает Icon.GetIcon()
209 Возвращает GetIcon().GetIcon()
```

<a id="sym-843678"></a>

## FAvaOutlinerItem::GenerateLabelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 212 · function

```
TSharedRef<SWidget> FAvaOutlinerItem::GenerateLabelWidget(const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 212–215

```
214 Возвращает SNew(SAvaOutlinerLabelItem, SharedThis(this), InRow)
```

<a id="sym-843679"></a>

## FAvaOutlinerItem::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 217 · function

```
bool FAvaOutlinerItem::Rename(const FString & InName)
```

AST · строки 217–221

```
219 Вызывает Outliner.GetProvider().NotifyOutlinerItemRenamed(SharedThis(this))
220 Возвращает false
```

<a id="sym-843680"></a>

## FAvaOutlinerItem::Delete

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 223 · function

```
bool FAvaOutlinerItem::Delete()
```

AST · строки 223–227

```
225 Вызывает Outliner.GetProvider().NotifyOutlinerItemDeleted(SharedThis(this))
226 Возвращает false
```

<a id="sym-843681"></a>

## FAvaOutlinerItem::SetLocked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 229 · function

```
void FAvaOutlinerItem::SetLocked(bool bInIsLocked)
```

AST · строки 229–232

```
231 Вызывает Outliner.GetProvider().NotifyOutlinerItemLockChanged(SharedThis(this))
```

<a id="sym-843682"></a>

## FAvaOutlinerItem::AddFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 234 · function

```
void FAvaOutlinerItem::AddFlags(EAvaOutlinerItemFlags Flags)
```

Передаёт управление EnumAddFlags с аргументами ItemFlags, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает EnumAddFlags(ItemFlags, Flags)
```

<a id="sym-843683"></a>

## FAvaOutlinerItem::RemoveFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 239 · function

```
void FAvaOutlinerItem::RemoveFlags(EAvaOutlinerItemFlags Flags)
```

Передаёт управление EnumRemoveFlags с аргументами ItemFlags, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает EnumRemoveFlags(ItemFlags, Flags)
```

<a id="sym-843684"></a>

## FAvaOutlinerItem::HasAnyFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 244 · function

```
bool FAvaOutlinerItem::HasAnyFlags(EAvaOutlinerItemFlags Flags) const
```

Возвращает результат EnumHasAnyFlags с аргументами ItemFlags, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает EnumHasAnyFlags(ItemFlags, Flags)
```

<a id="sym-843685"></a>

## FAvaOutlinerItem::HasAllFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 249 · function

```
bool FAvaOutlinerItem::HasAllFlags(EAvaOutlinerItemFlags Flags) const
```

Возвращает результат EnumHasAllFlags с аргументами ItemFlags, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает EnumHasAllFlags(ItemFlags, Flags)
```

<a id="sym-843686"></a>

## FAvaOutlinerItem::GetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 254 · function

```
TOptional<FAvaOutlinerColorPair> FAvaOutlinerItem::GetColor(bool bRecurse) const
```

AST · строки 254–258

```
256 Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
257 Возвращает OutlinerPrivate.FindItemColor(SharedThis(const_cast<FAvaOutlinerItem*>(this)), bRecurse)
```

<a id="sym-843687"></a>

## FAvaOutlinerItem::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 260 · function

```
TOptional<EItemDropZone> FAvaOutlinerItem::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 260–271

```
262 Если (const TSharedPtr<FAvaOutlinerItemDragDropOp> ItemDragDropOp = InDragDropEvent.GetOperationAs<FAvaOutlinerItemDragDropOp>())
264   Объявляет — const TOptional<EItemDropZone> DropZone = ItemDragDropOp->CanDrop(InDropZone, SharedThis(this));
265   Если (DropZone.IsSet())
267     Возвращает *DropZone
270 Возвращает Outliner.GetProvider().OnOutlinerItemCanAcceptDrop(InDragDropEvent, InDropZone, SharedThis(this))
```

<a id="sym-843688"></a>

## FAvaOutlinerItem::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 273 · function

```
FReply FAvaOutlinerItem::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 273–284

```
275 Если (const TSharedPtr<FAvaOutlinerItemDragDropOp> ItemDragDropOp = InDragDropEvent.GetOperationAs<FAvaOutlinerItemDragDropOp>())
277   Объявляет — const FReply Reply = ItemDragDropOp->Drop(InDropZone, SharedThis(this));
278   Если (Reply.IsEventHandled())
280     Возвращает Reply
283 Возвращает Outliner.GetProvider().OnOutlinerItemAcceptDrop(InDragDropEvent, InDropZone, SharedThis(this))
```

<a id="sym-843689"></a>

## FAvaOutlinerItem::GetItemColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 286 · function

```
FLinearColor FAvaOutlinerItem::GetItemColor() const
```

AST · строки 286–289

```
288 Возвращает FLinearColor::White
```

<a id="sym-843690"></a>

## FAvaOutlinerItem::RecalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 291 · function

```
void FAvaOutlinerItem::RecalculateItemId()
```

AST · строки 291–298

```
293 Объявляет — const FAvaOutlinerItemId OldItemId = ItemId;
294 Записывает в ItemId значение CalculateItemId()
296 Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
297 Вызывает OutlinerPrivate.NotifyItemIdChanged(OldItemId, SharedThis(this))
```

<a id="sym-843691"></a>

## FAvaOutlinerItem::AddChildrenInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 300 · function

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerItem::AddChildrenInternal(const FAvaOutlinerAddItemParams & InAddItemParams)
```

AST · строки 300–358

```
303 Объявляет — TArray<FAvaOutlinerItemPtr> ChildrenToAdd(InAddItemParams.Items);
304 Вызывает ChildrenToAdd.RemoveAll( [This=this](const FAvaOutlinerItemPtr& Item) { return !This->CanAddChild(Item); })
310 Перебор — for (const FAvaOutlinerItemPtr& Item : ChildrenToAdd)
312   Если (const FAvaOutlinerItemPtr OldParent = Item->GetParent())
316     Если (OldParent.Get() == this)
318       Вызывает Children.Remove(Item)
320     Иначе
322       Объявляет — FAvaOutlinerRemoveItemParams RemoveParams(Item);
323       Записывает в RemoveParams.DetachmentTransformRules значение UE::AvaOutliner::Private::GetDetachmentRulesFromAttachmentRules(InAddItemParams.AttachmentTransformRules)
324       Вызывает OldParent->RemoveChild(RemoveParams)
329 Если (InAddItemParams.RelativeItem.IsValid() && InAddItemParams.RelativeDropZone.IsSet() && InAddItemParams.RelativeDropZone != EItemDropZone::OntoItem)
331   Объявляет — const int32 RelativeItemIndex = Children.Find(InAddItemParams.RelativeItem);
332   Если (RelativeItemIndex != INDEX_NONE)
334     Объявляет — const int32 TargetIndex = InAddItemParams.RelativeDropZone == EItemDropZone::BelowItem ? RelativeItemIndex + 1 : RelativeItemIndex;
338     Вызывает Children.Insert(ChildrenToAdd, TargetIndex)
340   Иначе
342     Вызывает Children.Append(ChildrenToAdd)
345 Иначе
347   Вызывает Children.Append(ChildrenToAdd)
351 Перебор — for (const FAvaOutlinerItemPtr& Item : ChildrenToAdd)
353   Вызывает Item->SetParent(SharedThis(this))
356 Вызывает OnChildrenAdded(ChildrenToAdd, InAddItemParams)
357 Возвращает ChildrenToAdd
```

<a id="sym-843692"></a>

## FAvaOutlinerItem::AddChildrenInternal::__anon931a6a3b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 306 · function

```
FAvaOutlinerItem::AddChildrenInternal::__anon931a6a3b0202(const FAvaOutlinerItemPtr& Item)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [This=this]
307 Возвращает !This->CanAddChild(Item)
```

<a id="sym-843693"></a>

## FAvaOutlinerItem::RemoveChildChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 360 · function

```
bool FAvaOutlinerItem::RemoveChildChecked(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

AST · строки 360–364

```
362 Вызывает InRemoveItemParams.Item->SetParent(nullptr)
363 Возвращает Children.Remove(InRemoveItemParams.Item) > 0
```

<a id="sym-843694"></a>

## FAvaOutlinerItem::HandleNewSortableChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 366 · function

```
void FAvaOutlinerItem::HandleNewSortableChildren(TArray<FAvaOutlinerItemPtr> InSortableChildren)
```

AST · строки 366–404

```
368 Объявляет — FAvaSceneTree* const SceneTree = Outliner.GetProvider().GetSceneTree();
370 Если (SceneTree)
372   Вызывает InSortableChildren.Sort([SceneTree](const FAvaOutlinerItemPtr& A, const FAvaOutlinerItemPtr& B) { const FAvaSceneTreeNode* const NodeA = SceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(A)); const FAvaSceneTreeNode* const NodeB = SceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(B)); return FAvaSceneTree::CompareTreeItemOrder(NodeA, NodeB); })
380 Объявляет — FAvaOutlinerAddItemParams AddItemParams;
381 Перебор — for (const FAvaOutlinerItemPtr& NewChild : InSortableChildren)
383   Записывает в AddItemParams.Items значение { NewChild }
385   Объявляет — const FAvaSceneTreeNode* const TreeNode = SceneTree ? SceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(NewChild)) : nullptr;
389   Если (TreeNode && Children.IsValidIndex(TreeNode->GetLocalIndex()))
392     Записывает в AddItemParams.RelativeItem значение Children[TreeNode->GetLocalIndex()]
393     Записывает в AddItemParams.RelativeDropZone значение EItemDropZone::AboveItem
395   Иначе
398     Записывает в AddItemParams.RelativeItem значение Children.IsEmpty() ? nullptr : Children.Last()
399     Записывает в AddItemParams.RelativeDropZone значение EItemDropZone::BelowItem
402   Вызывает AddChildren(AddItemParams)
```

<a id="sym-843695"></a>

## FAvaOutlinerItem::HandleNewSortableChildren::__anon931a6a3b0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 373 · function

```
FAvaOutlinerItem::HandleNewSortableChildren::__anon931a6a3b0302(const FAvaOutlinerItemPtr& A, const FAvaOutlinerItemPtr& B)
```

Лямбда AST · строки 373–377

```
372 Захват лямбды — [SceneTree]
374 Объявляет — const FAvaSceneTreeNode* const NodeA = SceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(A));
375 Объявляет — const FAvaSceneTreeNode* const NodeB = SceneTree->FindTreeNode(FAvaOutliner::MakeSceneItemFromOutlinerItem(B));
376 Возвращает FAvaSceneTree::CompareTreeItemOrder(NodeA, NodeB)
```

<a id="sym-843696"></a>

## FAvaOutlinerItem::CreateItemsFromAssetDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItem.cpp, строка 406 · function

```
FReply FAvaOutlinerItem::CreateItemsFromAssetDrop(const TSharedPtr<FAssetDragDropOp> & AssetDragDropOp,EItemDropZone DropZone,ULevel * Level)
```

AST · строки 406–498

```
410 Если (Level && AssetDragDropOp.IsValid())
413   Объявляет — FAvaOutlinerAddItemParams AddChildParams;
414   Записывает в AddChildParams.RelativeItem значение SharedThis(this)
415   Записывает в AddChildParams.RelativeDropZone значение DropZone
416   Записывает в AddChildParams.Flags значение EAvaOutlinerAddItemFlags::Select | EAvaOutlinerAddItemFlags::AddChildren
418   Объявляет — bool bTransacting = false;
419   Объявляет — int32 TransactionIndex = INDEX_NONE;
421   Объявляет — const TArray<FAssetData>& Assets = AssetDragDropOp->GetAssets();
424   Цикл — for (int32 Index = Assets.Num() - 1; Index >= 0; --Index)
426     Объявляет — const FAssetData& Asset = Assets[Index];
427     Если (UActorFactory* ActorFactory = FActorFactoryAssetProxy::GetFactoryForAsset(Asset))
429       Объявляет — const AActor* const ActorTemplate = ActorFactory->GetDefaultActor(Asset);
430       Если (!ActorTemplate)
432         Переходит к следующей итерации — continue;
436       Если (!bTransacting)
438         Записывает в TransactionIndex значение GEditor->BeginTransaction(LOCTEXT("OutlinerSpawnDroppedAsset", "Outliner Spawn Dropped Asset"))
439         Записывает в bTransacting значение true
440         Вызывает Level->Modify()
443       Объявляет — FActorSpawnParameters SpawnParams;
444       Записывает в SpawnParams.ObjectFlags значение RF_Transactional
447       Вызывает Outliner.SetIgnoreNotify(EAvaOutlinerIgnoreNotifyFlags::Spawn, true)
449       Если (AActor* const SpawnedActor = ActorFactory->CreateActor(Asset.GetAsset() , Level , Outliner.GetProvider().GetOutlinerDefaultActorSpawnTransform() , SpawnParams))
454         Вызывает SpawnedActor->InvalidateLightingCache()
455         Вызывает SpawnedActor->PostEditChange()
456         Вызывает SpawnedActor->MarkPackageDirty()
458         Вызывает ULevel::LevelDirtiedEvent.Broadcast()
460         Вызывает AddChildParams.Items.Add(Outliner.FindOrAdd<FAvaOutlinerActor>(SpawnedActor))
461         Если (AddChildParams.Items.Num() > 1)
464           Обновляет AddChildParams.SelectionFlags операцией |= с EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection
468       Вызывает Outliner.SetIgnoreNotify(EAvaOutlinerIgnoreNotifyFlags::Spawn, false)
472   Если (!AddChildParams.Items.IsEmpty())
474     Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
475     Вызывает OutlinerPrivate.EnqueueItemAction<FAvaOutlinerAddItem>(AddChildParams)
478   Если (bTransacting)
481     Если (!AddChildParams.Items.IsEmpty())
484       Вызывает Outliner.Refresh()
485       Вызывает GEditor->EndTransaction()
488     Иначе
488       Если (TransactionIndex != INDEX_NONE)
490         Вызывает GEditor->CancelTransaction(TransactionIndex)
493     Возвращает FReply::Handled()
497 Возвращает FReply::Unhandled()
```

<a id="sym-843697"></a>

## FAvaOutlinerItemProxy::FAvaOutlinerItemProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemProxy.cpp, строка 8 · function

```
FAvaOutlinerItemProxy::FAvaOutlinerItemProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 8–12

```
9 Инициализирует — : FAvaOutlinerItem(InOutliner)
11 Записывает в ParentWeak значение InParentItem
```

<a id="sym-843698"></a>

## FAvaOutlinerItemProxy::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemProxy.cpp, строка 14 · function

```
bool FAvaOutlinerItemProxy::IsItemValid() const
```

AST · строки 14–17

```
16 Возвращает ParentWeak.IsValid() && Outliner.FindItem(ParentWeak.Pin()->GetItemId()).IsValid()
```

<a id="sym-843699"></a>

## FAvaOutlinerItemProxy::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemProxy.cpp, строка 19 · function

```
void FAvaOutlinerItemProxy::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

AST · строки 19–30

```
21 Объявляет — FAvaOutlinerItemPtr Parent = GetParent();
22 Если (!Parent.IsValid() || !Parent->IsAllowedInOutliner())
24   Завершает вызов без значения
27 Вызывает Super::FindChildren(OutChildren, bRecursive)
29 Вызывает GetProxiedItems(Parent.ToSharedRef(), OutChildren, bRecursive)
```

<a id="sym-843700"></a>

## FAvaOutlinerItemProxy::SetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemProxy.cpp, строка 32 · function

```
void FAvaOutlinerItemProxy::SetParent(FAvaOutlinerItemPtr InParent)
```

AST · строки 32–38

```
34 Вызывает Super::SetParent(InParent)
37 Вызывает RecalculateItemId()
```

<a id="sym-843701"></a>

## FAvaOutlinerItemProxy::GetSupportedViewModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemProxy.cpp, строка 40 · function

```
EAvaOutlinerItemViewMode FAvaOutlinerItemProxy::GetSupportedViewModes(const FAvaOutlinerView & InOutlinerView) const
```

AST · строки 40–48

```
43 Если (Children.IsEmpty())
45   Возвращает EAvaOutlinerItemViewMode::None
47 Возвращает InOutlinerView.GetItemProxyViewMode()
```

<a id="sym-843702"></a>

## FAvaOutlinerItemProxy::CanAutoExpand

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemProxy.cpp, строка 50 · function

```
bool FAvaOutlinerItemProxy::CanAutoExpand() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–53

```
52 Возвращает false
```

<a id="sym-843703"></a>

## FAvaOutlinerItemProxy::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemProxy.cpp, строка 55 · function

```
FAvaOutlinerItemId FAvaOutlinerItemProxy::CalculateItemId() const
```

AST · строки 55–62

```
57 Если (ParentWeak.IsValid())
59   Возвращает FAvaOutlinerItemId(ParentWeak.Pin(), *this)
61 Возвращает FAvaOutlinerItemId()
```

<a id="sym-843704"></a>

## UE::AvaOutliner::CompareOutlinerItemOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemUtils.cpp, строка 8 · function

```
bool UE::AvaOutliner::CompareOutlinerItemOrder(const FAvaOutlinerItemPtr & A,const FAvaOutlinerItemPtr & B)
```

Границы Ctags · строки 8–46

```
10 Если (!A.IsValid())
12   Возвращает false
14 Если (!B.IsValid())
16   Возвращает false
18 Если (const FAvaOutlinerItemPtr LowestCommonAncestor = FAvaOutliner::FindLowestCommonAncestor({A, B}))
20   Объявляет — const TArray<FAvaOutlinerItemPtr> PathToA = LowestCommonAncestor->FindPath({A});
21   Объявляет — const TArray<FAvaOutlinerItemPtr> PathToB = LowestCommonAncestor->FindPath({B});
23   Объявляет — int32 Index = 0;
25   Объявляет — int32 PathAIndex = -1;
26   Объявляет — int32 PathBIndex = -1;
28   Цикл с условием — while (PathAIndex == PathBIndex)
30     Если (!PathToA.IsValidIndex(Index))
32       Возвращает true
34     Если (!PathToB.IsValidIndex(Index))
36       Возвращает false
39     Записывает в PathAIndex значение LowestCommonAncestor->GetChildIndex(PathToA[Index])
40     Записывает в PathBIndex значение LowestCommonAncestor->GetChildIndex(PathToB[Index])
41     Операция — ++Index
43   Возвращает PathAIndex < PathBIndex
45 Возвращает false
```

<a id="sym-843705"></a>

## UE::AvaOutliner::SplitItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerItemUtils.cpp, строка 48 · function

```
void UE::AvaOutliner::SplitItems(const TArray<FAvaOutlinerItemPtr> & InItems,TArray<FAvaOutlinerItemPtr> & OutSortable,TArray<FAvaOutlinerItemPtr> & OutUnsortable)
```

Границы Ctags · строки 48–72

```
53 Вызывает OutSortable.Reserve(InItems.Num())
54 Вызывает OutUnsortable.Reserve(InItems.Num())
56 Перебор — for (const FAvaOutlinerItemPtr& Item : InItems)
58   Если (!Item.IsValid())
60     Переходит к следующей итерации — continue;
63   Если (Item->IsSortable())
65     Вызывает OutSortable.Add(Item)
67   Иначе
69     Вызывает OutUnsortable.Add(Item)
```

<a id="sym-843706"></a>

## FAvaOutlinerMaterial::FAvaOutlinerMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterial.cpp, строка 15 · function

```
FAvaOutlinerMaterial::FAvaOutlinerMaterial(IAvaOutliner & InOutliner,UMaterialInterface * InMaterial,const FAvaOutlinerItemPtr & InReferencingItem,int32 InMaterialIndex)
```

AST · строки 15–24

```
19 Инициализирует — : Super(InOutliner, InMaterial, InReferencingItem, TEXT("[Slot ") + FString::FromInt(InMaterialIndex) + TEXT("]")) , Material(InMaterial) , MaterialIndex(InMaterialIndex)
23 Вызывает OnMaterialChanged()
```

<a id="sym-843707"></a>

## FAvaOutlinerMaterial::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterial.cpp, строка 26 · function

```
TOptional<EItemDropZone> FAvaOutlinerMaterial::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 26–46

```
30 Если (UPrimitiveComponent* const ReferencingPrimitive = GetReferencingPrimitive())
32   Если (const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
34     Если (AssetDragDropOp->GetAssets().Num() == 1)
36       Объявляет — UClass* const AssetClass = AssetDragDropOp->GetAssets()[0].GetClass();
37       Если (AssetClass && AssetClass->IsChildOf(UMaterialInterface::StaticClass()))
40         Возвращает EItemDropZone::OntoItem
45 Возвращает Super::CanAcceptDrop(InDragDropEvent, InDropZone)
```

<a id="sym-843708"></a>

## FAvaOutlinerMaterial::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterial.cpp, строка 48 · function

```
FReply FAvaOutlinerMaterial::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 48–85

```
50 Если (UPrimitiveComponent* const ReferencingPrimitive = GetReferencingPrimitive())
52   Объявляет — UMaterialInterface* DraggedMaterial = nullptr;
55   Если (const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
57     Если (AssetDragDropOp->GetAssets().Num() == 1)
59       Записывает в DraggedMaterial значение Cast<UMaterialInterface>(AssetDragDropOp->GetAssets()[0].GetAsset())
63   Если (DraggedMaterial)
65     Объявляет — const UMaterialInterface* const CurrentMaterial = ReferencingPrimitive->GetMaterial(MaterialIndex);
68     Если (CurrentMaterial != DraggedMaterial)
70       Объявляет — FScopedTransaction Transaction(LOCTEXT("SetMaterial", "Set Material"));
72       Вызывает ReferencingPrimitive->Modify()
73       Вызывает ReferencingPrimitive->SetMaterial(MaterialIndex, DraggedMaterial)
76       Вызывает ReferencingPrimitive->MarkRenderStateDirty()
78       Вызывает SetObject(DraggedMaterial)
79       Возвращает FReply::Handled()
84 Возвращает Super::AcceptDrop(InDragDropEvent, InDropZone)
```

<a id="sym-843709"></a>

## FAvaOutlinerMaterial::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterial.cpp, строка 87 · function

```
FSlateIcon FAvaOutlinerMaterial::GetIcon() const
```

AST · строки 87–90

```
89 Возвращает MaterialIcon
```

<a id="sym-843710"></a>

## FAvaOutlinerMaterial::GetReferencingPrimitive

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterial.cpp, строка 92 · function

```
UPrimitiveComponent * FAvaOutlinerMaterial::GetReferencingPrimitive() const
```

AST · строки 92–107

```
94 Объявляет — const FAvaOutlinerItemPtr ReferencingItem = GetReferencingItem();
95 Если (!ReferencingItem.IsValid())
97   Возвращает nullptr
100 Объявляет — const FAvaOutlinerComponent* const ComponentItem = ReferencingItem->CastTo<FAvaOutlinerComponent>();
101 Если (!ComponentItem)
103   Возвращает nullptr
106 Возвращает Cast<UPrimitiveComponent>(ComponentItem->GetComponent())
```

<a id="sym-843711"></a>

## FAvaOutlinerMaterial::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterial.cpp, строка 109 · function

```
void FAvaOutlinerMaterial::OnMaterialChanged()
```

AST · строки 109–118

```
111 Объявляет — static const FSlateIcon ObjectIcon = FSlateIconFinder::FindIconForClass(UObject::StaticClass());
112 Записывает в MaterialIcon значение Super::GetIcon()
114 Если (MaterialIcon == ObjectIcon)
116   Записывает в MaterialIcon значение FSlateIconFinder::FindIconForClass(UMaterial::StaticClass())
```

<a id="sym-843712"></a>

## FAvaOutlinerMaterial::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterial.cpp, строка 120 · function

```
void FAvaOutlinerMaterial::SetObject_Impl(UObject * InObject)
```

AST · строки 120–125

```
122 Вызывает Super::SetObject_Impl(InObject)
123 Записывает в Material значение Cast<UMaterialInterface>(InObject)
124 Вызывает OnMaterialChanged()
```

<a id="sym-843713"></a>

## FAvaOutlinerMaterialProxy::FAvaOutlinerMaterialProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 13 · function

```
FAvaOutlinerMaterialProxy::FAvaOutlinerMaterialProxy(IAvaOutliner & InOutliner,const FAvaOutlinerItemPtr & InParentItem)
```

AST · строки 13–16

```
14 Инициализирует — : FAvaOutlinerItemProxy(InOutliner, InParentItem)
15 Пустое тело функции.
```

<a id="sym-843714"></a>

## FAvaOutlinerMaterialProxy::~FAvaOutlinerMaterialProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 18 · function

```
FAvaOutlinerMaterialProxy::~FAvaOutlinerMaterialProxy()
```

Передаёт управление UnbindDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает UnbindDelegates()
```

<a id="sym-843715"></a>

## FAvaOutlinerMaterialProxy::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 23 · function

```
void FAvaOutlinerMaterialProxy::BindDelegates()
```

AST · строки 23–28

```
25 Вызывает UnbindDelegates()
26 Записывает в OnObjectPropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this , &FAvaOutlinerMaterialProxy::OnObjectPropertyChanged)
```

<a id="sym-843716"></a>

## FAvaOutlinerMaterialProxy::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 30 · function

```
void FAvaOutlinerMaterialProxy::UnbindDelegates()
```

AST · строки 30–34

```
32 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(OnObjectPropertyChangedHandle)
33 Вызывает OnObjectPropertyChangedHandle.Reset()
```

<a id="sym-843717"></a>

## FAvaOutlinerMaterialProxy::OnObjectPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 36 · function

```
void FAvaOutlinerMaterialProxy::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 36–56

```
39 Объявляет — UPrimitiveComponent* const ChangedPrimitive = Cast<UPrimitiveComponent>(InObject);
40 Если (!ChangedPrimitive)
42   Завершает вызов без значения
45 Объявляет — const FAvaOutlinerItemPtr Parent = GetParent();
46 Если (!Parent.IsValid())
48   Завершает вызов без значения
51 Объявляет — const FAvaOutlinerComponent* const ComponentItem = Parent->CastTo<FAvaOutlinerComponent>();
52 Если (ComponentItem && ComponentItem->GetComponent() == ChangedPrimitive)
54   Вызывает RefreshChildren()
```

<a id="sym-843718"></a>

## FAvaOutlinerMaterialProxy::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 58 · function

```
void FAvaOutlinerMaterialProxy::OnItemRegistered()
```

AST · строки 58–62

```
60 Вызывает Super::OnItemRegistered()
61 Вызывает BindDelegates()
```

<a id="sym-843719"></a>

## FAvaOutlinerMaterialProxy::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 64 · function

```
void FAvaOutlinerMaterialProxy::OnItemUnregistered()
```

AST · строки 64–68

```
66 Вызывает Super::OnItemUnregistered()
67 Вызывает UnbindDelegates()
```

<a id="sym-843720"></a>

## FAvaOutlinerMaterialProxy::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 70 · function

```
FText FAvaOutlinerMaterialProxy::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MaterialProxy_Name", "Materials". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает LOCTEXT("MaterialProxy_Name", "Materials")
```

<a id="sym-843721"></a>

## FAvaOutlinerMaterialProxy::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 75 · function

```
FSlateIcon FAvaOutlinerMaterialProxy::GetIcon() const
```

AST · строки 75–78

```
77 Возвращает FSlateIconFinder::FindIconForClass(UMaterial::StaticClass())
```

<a id="sym-843722"></a>

## FAvaOutlinerMaterialProxy::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 80 · function

```
FText FAvaOutlinerMaterialProxy::GetIconTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Shows all the Materials used in a Primitive Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает LOCTEXT("Tooltip", "Shows all the Materials used in a Primitive Component")
```

<a id="sym-843723"></a>

## FAvaOutlinerMaterialProxy::GetProxiedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerMaterialProxy.cpp, строка 85 · function

```
void FAvaOutlinerMaterialProxy::GetProxiedItems(const TSharedRef<IAvaOutlinerItem> & InParent,TArray<FAvaOutlinerItemPtr> & OutChildren,bool bInRecursive)
```

AST · строки 85–116

```
87 Если (const FAvaOutlinerComponent* const ComponentItem = InParent->CastTo<FAvaOutlinerComponent>())
89   Если (UPrimitiveComponent* const PrimitiveComponent = Cast<UPrimitiveComponent>(ComponentItem->GetComponent()))
91     Объявляет — TArray<UMaterialInterface*> Materials;
92     Вызывает PrimitiveComponent->GetUsedMaterials(Materials)
94     Цикл — for (int32 Index = 0; Index < Materials.Num(); ++Index)
96       Объявляет — UMaterialInterface* const Material = Materials[Index];
101       Объявляет — FAvaOutlinerItemPtr MaterialItem = Outliner.FindOrAdd<FAvaOutlinerMaterial>(Material, InParent, Index);
103       Если (MaterialItem->IsExactlyA<FAvaOutlinerMaterial>())
105         Вызывает MaterialItem->SetParent(SharedThis(this))
106         Вызывает OutChildren.Add(MaterialItem)
109       Если (bInRecursive)
111         Вызывает MaterialItem->FindChildren(OutChildren, bInRecursive)
```

<a id="sym-843724"></a>

## FAvaOutlinerObject::FAvaOutlinerObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 11 · function

```
FAvaOutlinerObject::FAvaOutlinerObject(IAvaOutliner & InOutliner,UObject * InObject)
```

AST · строки 11–15

```
12 Инициализирует — : FAvaOutlinerItem(InOutliner) , Object(InObject)
14 Пустое тело функции.
```

<a id="sym-843725"></a>

## FAvaOutlinerObject::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 17 · function

```
bool FAvaOutlinerObject::IsItemValid() const
```

AST · строки 17–20

```
19 Возвращает FAvaOutlinerItem::IsItemValid() && IsValid(Object.Get())
```

<a id="sym-843726"></a>

## FAvaOutlinerObject::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 22 · function

```
void FAvaOutlinerObject::Select(FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 22–25

```
24 Вызывает InSelection.Select(GetObject())
```

<a id="sym-843727"></a>

## FAvaOutlinerObject::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 27 · function

```
bool FAvaOutlinerObject::IsSelected(const FAvaOutlinerScopedSelection & InSelection) const
```

AST · строки 27–30

```
29 Возвращает InSelection.IsSelected(GetObject())
```

<a id="sym-843728"></a>

## FAvaOutlinerObject::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 32 · function

```
FText FAvaOutlinerObject::GetDisplayName() const
```

AST · строки 32–39

```
34 Если (const UObject* const UnderlyingObject = GetObject())
36   Возвращает FText::FromString(UnderlyingObject->GetName())
38 Возвращает FText::GetEmpty()
```

<a id="sym-843729"></a>

## FAvaOutlinerObject::GetClassName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 41 · function

```
FText FAvaOutlinerObject::GetClassName() const
```

AST · строки 41–48

```
43 Если (const UObject* const UnderlyingObject = GetObject())
45   Возвращает UnderlyingObject->GetClass()->GetDisplayNameText()
47 Возвращает FText::GetEmpty()
```

<a id="sym-843730"></a>

## FAvaOutlinerObject::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 50 · function

```
FSlateIcon FAvaOutlinerObject::GetIcon() const
```

AST · строки 50–57

```
52 Если (const UObject* const UnderlyingObject = GetObject())
54   Возвращает FSlateIconFinder::FindIconForClass(UnderlyingObject->GetClass())
56 Возвращает FSlateIcon()
```

<a id="sym-843731"></a>

## FAvaOutlinerObject::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 59 · function

```
FText FAvaOutlinerObject::GetIconTooltipText() const
```

AST · строки 59–66

```
61 Если (const UObject* const UnderlyingObject = GetObject())
63   Возвращает UnderlyingObject->GetClass()->GetDisplayNameText()
65 Возвращает FText::GetEmpty()
```

<a id="sym-843732"></a>

## FAvaOutlinerObject::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 68 · function

```
bool FAvaOutlinerObject::IsAllowedInOutliner() const
```

AST · строки 68–72

```
70 Объявляет — UObject* UnderlyingObject = GetObject();
71 Возвращает !!UnderlyingObject
```

<a id="sym-843733"></a>

## FAvaOutlinerObject::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 74 · function

```
void FAvaOutlinerObject::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

AST · строки 74–85

```
77 Объявляет — const UObject* ObjectPendingKill = Object.Get(true);
78 Если (ObjectPendingKill && InReplacementMap.Contains(ObjectPendingKill))
80   Вызывает SetObject(InReplacementMap[ObjectPendingKill])
84 Вызывает Super::OnObjectsReplaced(InReplacementMap, bRecursive)
```

<a id="sym-843734"></a>

## FAvaOutlinerObject::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 87 · function

```
bool FAvaOutlinerObject::Rename(const FString & InName)
```

Возвращает результат Super::Rename с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Super::Rename(InName)
```

<a id="sym-843735"></a>

## FAvaOutlinerObject::SetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 92 · function

```
void FAvaOutlinerObject::SetObject(UObject * InObject)
```

AST · строки 92–96

```
94 Вызывает SetObject_Impl(InObject)
95 Вызывает RecalculateItemId()
```

<a id="sym-843736"></a>

## FAvaOutlinerObject::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 98 · function

```
FAvaOutlinerItemId FAvaOutlinerObject::CalculateItemId() const
```

AST · строки 98–101

```
100 Возвращает FAvaOutlinerItemId(GetObject())
```

<a id="sym-843737"></a>

## FAvaOutlinerObject::SetObject_Impl

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObject.cpp, строка 103 · function

```
void FAvaOutlinerObject::SetObject_Impl(UObject * InObject)
```

Выполняет присваивание Object из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в Object значение InObject
```

<a id="sym-843738"></a>

## FAvaOutlinerSharedObject::FAvaOutlinerSharedObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 11 · function

```
FAvaOutlinerSharedObject::FAvaOutlinerSharedObject(IAvaOutliner & InOutliner,UObject * InObject)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOutliner, InObject)
13 Пустое тело функции.
```

<a id="sym-843739"></a>

## FAvaOutlinerSharedObject::AddReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 16 · function

```
void FAvaOutlinerSharedObject::AddReference(const TSharedRef<FAvaOutlinerObjectReference> & InObjectReference)
```

Передаёт управление ObjectReferences.Add с аргументами InObjectReference. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает ObjectReferences.Add(InObjectReference)
```

<a id="sym-843740"></a>

## FAvaOutlinerSharedObject::RemoveReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 21 · function

```
void FAvaOutlinerSharedObject::RemoveReference(const TSharedRef<FAvaOutlinerObjectReference> & InObjectReference)
```

AST · строки 21–32

```
23 Вызывает ObjectReferences.Remove(InObjectReference)
24 Вызывает ObjectReferences.RemoveAll([](const TWeakPtr<FAvaOutlinerObjectReference>& InItemWeak){ return !InItemWeak.IsValid(); })
26 Если (ObjectReferences.IsEmpty())
28   Объявляет — FAvaOutlinerRemoveItemParams Params;
29   Записывает в Params.Item значение SharedThis(this)
30   Вызывает Outliner.UnregisterItem(GetItemId())
```

<a id="sym-843741"></a>

## FAvaOutlinerSharedObject::RemoveReference::__anon476a88920102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 24 · function

```
FAvaOutlinerSharedObject::RemoveReference::__anon476a88920102(const TWeakPtr<FAvaOutlinerObjectReference>& InItemWeak)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Возвращает !InItemWeak.IsValid()
```

<a id="sym-843742"></a>

## FAvaOutlinerSharedObject::GetObjectReferences

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 34 · function

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerSharedObject::GetObjectReferences() const
```

AST · строки 34–43

```
36 Объявляет — TArray<FAvaOutlinerItemPtr> OutObjectReferences;
38 Вызывает Algo::TransformIf(ObjectReferences, OutObjectReferences , [](const TWeakPtr<FAvaOutlinerObjectReference>& InItem) { return InItem.IsValid(); } , [](const TWeakPtr<FAvaOutlinerObjectReference>& InItem) { return InItem.Pin(); })
42 Возвращает OutObjectReferences
```

<a id="sym-843743"></a>

## FAvaOutlinerSharedObject::GetObjectReferences::__anon476a88920202

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 39 · function

```
FAvaOutlinerSharedObject::GetObjectReferences::__anon476a88920202(const TWeakPtr<FAvaOutlinerObjectReference>& InItem)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает InItem.IsValid()
```

<a id="sym-843744"></a>

## FAvaOutlinerSharedObject::GetObjectReferences::__anon476a88920302

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 40 · function

```
FAvaOutlinerSharedObject::GetObjectReferences::__anon476a88920302(const TWeakPtr<FAvaOutlinerObjectReference>& InItem)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает InItem.Pin()
```

<a id="sym-843745"></a>

## FAvaOutlinerObjectReference::FAvaOutlinerObjectReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 45 · function

```
FAvaOutlinerObjectReference::FAvaOutlinerObjectReference(IAvaOutliner & InOutliner,UObject * InObject,const FAvaOutlinerItemPtr & InReferencingItem,const FString & InReferenceId)
```

AST · строки 45–53

```
49 Инициализирует — : Super(InOutliner, InObject) , ReferencingItemWeak(InReferencingItem) , ReferenceId(InReferenceId)
52 Пустое тело функции.
```

<a id="sym-843746"></a>

## FAvaOutlinerObjectReference::OnItemRegistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 55 · function

```
void FAvaOutlinerObjectReference::OnItemRegistered()
```

AST · строки 55–62

```
57 Объявляет — FAvaOutlinerItemPtr SharedObject = Outliner.FindOrAdd<FAvaOutlinerSharedObject>(GetObject());
58 Если (FAvaOutlinerSharedObject* const SharedObjectItem = SharedObject->CastTo<FAvaOutlinerSharedObject>())
60   Вызывает SharedObjectItem->AddReference(SharedThis(this))
```

<a id="sym-843747"></a>

## FAvaOutlinerObjectReference::OnItemUnregistered

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 64 · function

```
void FAvaOutlinerObjectReference::OnItemUnregistered()
```

AST · строки 64–71

```
66 Объявляет — FAvaOutlinerItemPtr SharedObject = Outliner.FindOrAdd<FAvaOutlinerSharedObject>(GetObject());
67 Если (FAvaOutlinerSharedObject* const SharedObjectItem = SharedObject->CastTo<FAvaOutlinerSharedObject>())
69   Вызывает SharedObjectItem->RemoveReference(SharedThis(this))
```

<a id="sym-843748"></a>

## FAvaOutlinerObjectReference::IsItemValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 73 · function

```
bool FAvaOutlinerObjectReference::IsItemValid() const
```

AST · строки 73–78

```
75 Возвращает FAvaOutlinerObject::IsItemValid() && ReferencingItemWeak.IsValid() && ReferencingItemWeak.Pin()->IsItemValid()
```

<a id="sym-843749"></a>

## FAvaOutlinerObjectReference::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 80 · function

```
FText FAvaOutlinerObjectReference::GetDisplayName() const
```

AST · строки 80–85

```
82 Возвращает FText::Format(LOCTEXT("DisplayName", "{0} {1}") , FText::FromString(ReferenceId) , FAvaOutlinerObject::GetDisplayName())
```

<a id="sym-843750"></a>

## FAvaOutlinerObjectReference::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerObjectReference.cpp, строка 87 · function

```
FAvaOutlinerItemId FAvaOutlinerObjectReference::CalculateItemId() const
```

AST · строки 87–94

```
89 Если (ReferencingItemWeak.IsValid())
91   Возвращает FAvaOutlinerItemId(GetObject(), ReferencingItemWeak.Pin(), ReferenceId)
93 Возвращает FAvaOutlinerItemId()
```

<a id="sym-843751"></a>

## FAvaOutlinerTreeRoot::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 18 · function

```
void FAvaOutlinerTreeRoot::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

AST · строки 18–48

```
20 Вызывает Super::FindChildren(OutChildren, bRecursive)
22 Объявляет — UWorld* const World = Outliner.GetWorld();
23 Если (!World)
25   Завершает вызов без значения
28 Объявляет — const TArray<ULevel*>& Levels = World->GetLevels();
30 Вызывает OutChildren.Reserve(OutChildren.Num() + Levels.Num())
32 Перебор — for (ULevel* Level : Levels)
34   Если (!Level)
36     Переходит к следующей итерации — continue;
39   Объявляет — const FAvaOutlinerItemPtr LevelItem = Outliner.FindOrAdd<FAvaOutlinerLevel>(Level);
41   Объявляет — const FAvaOutlinerItemFlagGuard Guard(LevelItem, EAvaOutlinerItemFlags::IgnorePendingKill);
42   Вызывает OutChildren.Add(LevelItem)
43   Если (bRecursive)
45     Вызывает LevelItem->FindChildren(OutChildren, bRecursive)
```

<a id="sym-843752"></a>

## FAvaOutlinerTreeRoot::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 50 · function

```
bool FAvaOutlinerTreeRoot::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

AST · строки 50–53

```
52 Возвращает Super::CanAddChild(InChild) && InChild->CanBeTopLevel()
```

<a id="sym-843753"></a>

## FAvaOutlinerTreeRoot::AddChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 55 · function

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerTreeRoot::AddChildren(const FAvaOutlinerAddItemParams & InAddItemParams)
```

AST · строки 55–103

```
58 Объявляет — TMap<FAvaOutlinerItemPtr, EAvaOutlinerHierarchyChangeType> HierarchyChangeTypeMap;
59 Вызывает HierarchyChangeTypeMap.Reserve(InAddItemParams.Items.Num())
62 Перебор — for (const FAvaOutlinerItemPtr& Item : InAddItemParams.Items)
64   Если (!Item.IsValid())
66     Переходит к следующей итерации — continue;
70   Объявляет — const bool bRearranging = Item->GetParent().Get() == this;
73   Объявляет — const bool bSpawning = !Children.Contains(Item);
75   Если (bRearranging || bSpawning)
77     Вызывает HierarchyChangeTypeMap.Add(Item, bSpawning ? EAvaOutlinerHierarchyChangeType::Attached : EAvaOutlinerHierarchyChangeType::Rearranged)
81 Объявляет — const TArray<FAvaOutlinerItemPtr> AddedChildren = FAvaOutlinerItem::AddChildren(InAddItemParams);
83 Объявляет — FAvaOutliner& OutlinerPrivate = static_cast<FAvaOutliner&>(Outliner);
85 Если (UAvaOutlinerSubsystem* const OutlinerSubsystem = OutlinerPrivate.GetOutlinerSubsystem())
87   Перебор — for (const FAvaOutlinerItemPtr& AddedChild : AddedChildren)
89     Если (const EAvaOutlinerHierarchyChangeType* HierarchyChangeType = HierarchyChangeTypeMap.Find(AddedChild))
91       Если (const FAvaOutlinerActor* ActorItem = AddedChild->CastTo<FAvaOutlinerActor>())
93         Если (AActor* const Actor = ActorItem->GetActor())
95           Вызывает OutlinerPrivate.QueueActorHierarchyChange(Actor, /*ParentActor*/nullptr, *HierarchyChangeType)
102 Возвращает AddedChildren
```

<a id="sym-843754"></a>

## FAvaOutlinerTreeRoot::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 105 · function

```
bool FAvaOutlinerTreeRoot::IsAllowedInOutliner() const
```

AST · строки 105–109

```
107 Вызывает checkNoEntry()
108 Возвращает false
```

<a id="sym-843755"></a>

## FAvaOutlinerTreeRoot::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 111 · function

```
FText FAvaOutlinerTreeRoot::GetDisplayName() const
```

AST · строки 111–115

```
113 Вызывает checkNoEntry()
114 Возвращает FText::GetEmpty()
```

<a id="sym-843756"></a>

## FAvaOutlinerTreeRoot::GetClassName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 117 · function

```
FText FAvaOutlinerTreeRoot::GetClassName() const
```

AST · строки 117–121

```
119 Вызывает checkNoEntry()
120 Возвращает FText::GetEmpty()
```

<a id="sym-843757"></a>

## FAvaOutlinerTreeRoot::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 123 · function

```
FText FAvaOutlinerTreeRoot::GetIconTooltipText() const
```

AST · строки 123–127

```
125 Вызывает checkNoEntry()
126 Возвращает FText::GetEmpty()
```

<a id="sym-843758"></a>

## FAvaOutlinerTreeRoot::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 129 · function

```
FSlateIcon FAvaOutlinerTreeRoot::GetIcon() const
```

AST · строки 129–133

```
131 Вызывает checkNoEntry()
132 Возвращает FSlateIcon()
```

<a id="sym-843759"></a>

## FAvaOutlinerTreeRoot::GenerateLabelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 135 · function

```
TSharedRef<SWidget> FAvaOutlinerTreeRoot::GenerateLabelWidget(const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

AST · строки 135–139

```
137 Вызывает checkNoEntry()
138 Возвращает SNullWidget::NullWidget
```

<a id="sym-843760"></a>

## FAvaOutlinerTreeRoot::CanRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 141 · function

```
bool FAvaOutlinerTreeRoot::CanRename() const
```

AST · строки 141–145

```
143 Вызывает checkNoEntry()
144 Возвращает false
```

<a id="sym-843761"></a>

## FAvaOutlinerTreeRoot::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 147 · function

```
bool FAvaOutlinerTreeRoot::Rename(const FString & InName)
```

AST · строки 147–151

```
149 Вызывает checkNoEntry()
150 Возвращает false
```

<a id="sym-843762"></a>

## FAvaOutlinerTreeRoot::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 153 · function

```
TOptional<EItemDropZone> FAvaOutlinerTreeRoot::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 153–174

```
155 Если (const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
158   Перебор — for (const FAssetData& Asset : AssetDragDropOp->GetAssets())
160     Объявляет — UActorFactory* ActorFactory = AssetDragDropOp->GetActorFactory();
161     Если (!ActorFactory)
163       Записывает в ActorFactory значение FActorFactoryAssetProxy::GetFactoryForAsset(Asset)
165     Если (!ActorFactory || !ActorFactory->CanPlaceElementsFromAssetData(Asset))
167       Возвращает TOptional<EItemDropZone>()
170   Возвращает InDropZone
173 Возвращает Super::CanAcceptDrop(InDragDropEvent, InDropZone)
```

<a id="sym-843763"></a>

## FAvaOutlinerTreeRoot::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 176 · function

```
FReply FAvaOutlinerTreeRoot::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 176–189

```
179 Объявляет — const EItemDropZone ForcedDropZone = EItemDropZone::OntoItem;
181 Если (const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
183   Объявляет — const UWorld* const World = Outliner.GetWorld();
184   Вызывает check(World)
185   Возвращает CreateItemsFromAssetDrop(AssetDragDropOp, ForcedDropZone, World->GetCurrentLevel())
188 Возвращает Super::AcceptDrop(InDragDropEvent, ForcedDropZone)
```

<a id="sym-843764"></a>

## FAvaOutlinerTreeRoot::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.cpp, строка 191 · function

```
FAvaOutlinerItemId FAvaOutlinerTreeRoot::CalculateItemId() const
```

AST · строки 191–194

```
193 Возвращает FAvaOutlinerItemId(TEXT("OutlinerRoot"))
```

<a id="sym-843765"></a>

## FAvaOutlinerTreeRoot::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 14 · function

```
FAvaOutlinerTreeRoot::UE_AVA_INHERITS_WITH_SUPER(FAvaOutlinerTreeRoot,FAvaOutlinerItem)
```

Границы Ctags · строки 14–19

```
18 Пустое тело функции.
```

<a id="sym-843766"></a>

## FAvaOutlinerTreeRoot::~FAvaOutlinerTreeRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 21 · prototype

```
FAvaOutlinerTreeRoot::~FAvaOutlinerTreeRoot()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-843767"></a>

## FAvaOutlinerTreeRoot::FindChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 24 · prototype

```
void FAvaOutlinerTreeRoot::FindChildren(TArray<FAvaOutlinerItemPtr> & OutChildren,bool bRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843751)

Комментарий исходника

```
~ Begin IAvaOutlinerItem
```

<a id="sym-843768"></a>

## FAvaOutlinerTreeRoot::CanAddChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 25 · prototype

```
bool FAvaOutlinerTreeRoot::CanAddChild(const FAvaOutlinerItemPtr & InChild) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843752)

<a id="sym-843769"></a>

## FAvaOutlinerTreeRoot::AddChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 26 · prototype

```
TArray<FAvaOutlinerItemPtr> FAvaOutlinerTreeRoot::AddChildren(const FAvaOutlinerAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843753)

<a id="sym-843770"></a>

## FAvaOutlinerTreeRoot::IsAllowedInOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 27 · prototype

```
bool FAvaOutlinerTreeRoot::IsAllowedInOutliner() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843754)

<a id="sym-843771"></a>

## FAvaOutlinerTreeRoot::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 28 · prototype

```
FText FAvaOutlinerTreeRoot::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843755)

<a id="sym-843772"></a>

## FAvaOutlinerTreeRoot::GetClassName

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 29 · prototype

```
FText FAvaOutlinerTreeRoot::GetClassName() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843756)

<a id="sym-843773"></a>

## FAvaOutlinerTreeRoot::GetIconTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 30 · prototype

```
FText FAvaOutlinerTreeRoot::GetIconTooltipText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843757)

<a id="sym-843774"></a>

## FAvaOutlinerTreeRoot::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 31 · prototype

```
FSlateIcon FAvaOutlinerTreeRoot::GetIcon() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843758)

<a id="sym-843775"></a>

## FAvaOutlinerTreeRoot::GenerateLabelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 32 · prototype

```
TSharedRef<SWidget> FAvaOutlinerTreeRoot::GenerateLabelWidget(const TSharedRef<SAvaOutlinerTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0844.md#sym-843759)

<a id="sym-843776"></a>

## FAvaOutlinerTreeRoot::CanRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 33 · prototype

```
bool FAvaOutlinerTreeRoot::CanRename() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843760)

<a id="sym-843777"></a>

## FAvaOutlinerTreeRoot::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 34 · prototype

```
bool FAvaOutlinerTreeRoot::Rename(const FString & InName)
```

[Разбор связанной реализации](symbols-0844.md#sym-843761)

<a id="sym-843778"></a>

## FAvaOutlinerTreeRoot::CanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 35 · prototype

```
TOptional<EItemDropZone> FAvaOutlinerTreeRoot::CanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0844.md#sym-843762)

<a id="sym-843779"></a>

## FAvaOutlinerTreeRoot::AcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 36 · prototype

```
FReply FAvaOutlinerTreeRoot::AcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0844.md#sym-843763)

<a id="sym-843780"></a>

## FAvaOutlinerTreeRoot::CalculateItemId

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Item/AvaOutlinerTreeRoot.h, строка 41 · prototype

```
FAvaOutlinerItemId FAvaOutlinerTreeRoot::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843764)

Комментарий исходника

```
~ Begin FAvaOutlinerItem
```

<a id="sym-843781"></a>

## FAvaOutlinerAddItem::FAvaOutlinerAddItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.cpp, строка 12 · function

```
FAvaOutlinerAddItem::FAvaOutlinerAddItem(const FAvaOutlinerAddItemParams & InAddItemParams)
```

AST · строки 12–15

```
13 Инициализирует — : AddParams(InAddItemParams)
14 Пустое тело функции.
```

<a id="sym-843782"></a>

## FAvaOutlinerAddItem::ShouldTransact

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.cpp, строка 17 · function

```
bool FAvaOutlinerAddItem::ShouldTransact() const
```

Возвращает результат EnumHasAnyFlags с аргументами AddParams.Flags, EAvaOutlinerAddItemFlags::Transact. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает EnumHasAnyFlags(AddParams.Flags, EAvaOutlinerAddItemFlags::Transact)
```

<a id="sym-843783"></a>

## FAvaOutlinerAddItem::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.cpp, строка 22 · function

```
void FAvaOutlinerAddItem::Execute(FAvaOutliner & InOutliner)
```

AST · строки 22–137

```
25 Перебор — for (const FAvaOutlinerItemPtr& ItemToAdd : AddParams.Items)
27   Если (!ItemToAdd.IsValid())
29     Переходит к следующей итерации — continue;
33   Если (EnumHasAnyFlags(AddParams.Flags, EAvaOutlinerAddItemFlags::AddChildren))
35     Объявляет — constexpr bool bRecursiveFind = true;
36     Объявляет — TArray<FAvaOutlinerItemPtr> Children;
37     Вызывает ItemToAdd->FindValidChildren(Children, bRecursiveFind)
40   Объявляет — const FAvaOutlinerItemPtr ParentItem = ItemToAdd->GetParent();
43   Объявляет — TArray<FAvaOutlinerItemPtr> PathToRelativeItem = ItemToAdd->FindPath({AddParams.RelativeItem});
44   Если (!PathToRelativeItem.IsEmpty() && ParentItem.IsValid())
46     Объявляет — FAvaOutlinerAddItemParams CircularSolverParams;
47     Записывает в CircularSolverParams.Items значение { PathToRelativeItem[0] }
48     Записывает в CircularSolverParams.RelativeItem значение ItemToAdd
49     Записывает в CircularSolverParams.RelativeDropZone значение EItemDropZone::AboveItem
50     Записывает в CircularSolverParams.Flags значение AddParams.Flags
51     Записывает в CircularSolverParams.AttachmentTransformRules значение AddParams.AttachmentTransformRules
53     Вызывает ParentItem->AddChildren(CircularSolverParams)
58 Объявляет — TSharedPtr<IAvaOutlinerItem> ItemParent = InOutliner.GetTreeRoot();
60 Если (AddParams.RelativeItem.IsValid())
62   Объявляет — const TSharedPtr<IAvaOutlinerItem> RelativeItemParent = AddParams.RelativeItem->GetParent();
65   Если (!AddParams.RelativeDropZone.IsSet() || AddParams.RelativeDropZone == EItemDropZone::OntoItem)
67     Объявляет — auto IsParentRelativeItem = [&RelativeItem = AddParams.RelativeItem](const FAvaOutlinerItemPtr& InItem) { return InItem.IsValid() && InItem->GetParent() == RelativeItem; };
75     Если (RelativeItemParent && Algo::AllOf(AddParams.Items, IsParentRelativeItem))
77       Записывает в ItemParent значение RelativeItemParent
78       Записывает в AddParams.RelativeDropZone значение EItemDropZone::BelowItem
80     Иначе
82       Записывает в ItemParent значение AddParams.RelativeItem
86   Иначе
86     Если (RelativeItemParent)
88       Записывает в ItemParent значение RelativeItemParent
94 Вызывает check(ItemParent.IsValid())
95 Объявляет — const TArray<FAvaOutlinerItemPtr> AddedChildren = ItemParent->AddChildren(AddParams);
97 Если (AddedChildren.IsEmpty())
99   Завершает вызов без значения
103 Если (const FEditorModeTools* const ModeTools = InOutliner.GetModeTools())
105   Объявляет — const FAvaOutlinerScopedSelection ScopedSelection(*ModeTools, EAvaOutlinerScopedSelectionPurpose::Read);
107   Перебор — for (const FAvaOutlinerItemPtr& AddedChild : AddedChildren)
109     Объявляет — const bool bSelectedInModeTools = AddedChild->IsSelected(ScopedSelection);
110     Объявляет — const bool bSelectedInOutliner = InOutliner.GetSelectedItems().Contains(AddedChild);
113     Если (bSelectedInModeTools != bSelectedInOutliner)
116       Если (bSelectedInModeTools)
119         Обновляет AddParams.Flags операцией |= с EAvaOutlinerAddItemFlags::Select
120         Обновляет AddParams.SelectionFlags операцией &= с ~EAvaOutlinerItemSelectionFlags::SignalSelectionChange
123       Иначе
123         Если (EnumHasAnyFlags(AddParams.Flags, EAvaOutlinerAddItemFlags::Select))
125           Обновляет AddParams.SelectionFlags операцией |= с EAvaOutlinerItemSelectionFlags::SignalSelectionChange
131 Если (EnumHasAnyFlags(AddParams.Flags, EAvaOutlinerAddItemFlags::Select))
133   Вызывает InOutliner.SelectItems(AddedChildren, AddParams.SelectionFlags)
136 Вызывает InOutliner.SetOutlinerModified()
```

<a id="sym-843784"></a>

## FAvaOutlinerAddItem::Execute::__anonea3302150102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.cpp, строка 69 · function

```
FAvaOutlinerAddItem::Execute::__anonea3302150102(const FAvaOutlinerItemPtr& InItem)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [&RelativeItem = AddParams.RelativeItem]
70 Возвращает InItem.IsValid() && InItem->GetParent() == RelativeItem
```

<a id="sym-843785"></a>

## FAvaOutlinerAddItem::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.cpp, строка 139 · function

```
void FAvaOutlinerAddItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

AST · строки 139–152

```
141 Перебор — for (const FAvaOutlinerItemPtr& Item : AddParams.Items)
143   Если (Item.IsValid())
145     Вызывает Item->OnObjectsReplaced(InReplacementMap, bRecursive)
148 Если (AddParams.RelativeItem.IsValid())
150   Вызывает AddParams.RelativeItem->OnObjectsReplaced(InReplacementMap, bRecursive)
```

<a id="sym-843786"></a>

## FAvaOutlinerAddItem::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.h, строка 15 · prototype

```
FAvaOutlinerAddItem::UE_AVA_INHERITS(FAvaOutlinerAddItem,IAvaOutlinerAction)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843787"></a>

## FAvaOutlinerAddItem::FAvaOutlinerAddItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.h, строка 17 · prototype

```
FAvaOutlinerAddItem::FAvaOutlinerAddItem(const FAvaOutlinerAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843781)

<a id="sym-843788"></a>

## FAvaOutlinerAddItem::ShouldTransact

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.h, строка 20 · prototype

```
bool FAvaOutlinerAddItem::ShouldTransact() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843782)

Комментарий исходника

```
~ Begin IAvaOutlinerAction
```

<a id="sym-843789"></a>

## FAvaOutlinerAddItem::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.h, строка 21 · prototype

```
void FAvaOutlinerAddItem::Execute(FAvaOutliner & InOutliner)
```

[Разбор связанной реализации](symbols-0844.md#sym-843783)

<a id="sym-843790"></a>

## FAvaOutlinerAddItem::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerAddItem.h, строка 22 · prototype

```
void FAvaOutlinerAddItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843785)

<a id="sym-843791"></a>

## IAvaOutlinerAction::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerItemAction.h, строка 17 · prototype

```
IAvaOutlinerAction::UE_AVA_INHERITS(IAvaOutlinerAction,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843792"></a>

## IAvaOutlinerAction::ShouldTransact

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerItemAction.h, строка 20 · function

```
bool IAvaOutlinerAction::ShouldTransact() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-843793"></a>

## IAvaOutlinerAction::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerItemAction.h, строка 23 · prototype

```
void IAvaOutlinerAction::Execute(FAvaOutliner & InOutliner)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843794"></a>

## IAvaOutlinerAction::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerItemAction.h, строка 26 · prototype

```
void IAvaOutlinerAction::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-843795"></a>

## FAvaOutlinerRemoveItem::FAvaOutlinerRemoveItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerRemoveItem.cpp, строка 9 · function

```
FAvaOutlinerRemoveItem::FAvaOutlinerRemoveItem(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

AST · строки 9–16

```
10 Инициализирует — : RemoveParams(InRemoveItemParams)
12 Если (RemoveParams.Item.IsValid())
14   Вызывает RemoveParams.Item->AddFlags(EAvaOutlinerItemFlags::PendingRemoval)
```

<a id="sym-843796"></a>

## FAvaOutlinerRemoveItem::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerRemoveItem.cpp, строка 18 · function

```
void FAvaOutlinerRemoveItem::Execute(FAvaOutliner & InOutliner)
```

AST · строки 18–83

```
20 Если (RemoveParams.Item.IsValid())
22   Объявляет — FAvaOutlinerItemFlagGuard Guard(RemoveParams.Item, EAvaOutlinerItemFlags::IgnorePendingKill);
25   Объявляет — TArray<FAvaOutlinerItemPtr> Children = RemoveParams.Item->GetChildren();
27   Объявляет — FAvaOutlinerItemPtr Parent = RemoveParams.Item->GetParent();
28   Объявляет — FAvaOutlinerItemPtr RelativeItem = RemoveParams.Item;
31   Цикл с условием — while (Parent.IsValid() && Parent->HasAnyFlags(EAvaOutlinerItemFlags::PendingRemoval))
33     Записывает в RelativeItem значение Parent
34     Записывает в Parent значение Parent->GetParent()
38   Если (Parent.IsValid())
40     Объявляет — FAvaOutlinerAddItemParams ReparentParams;
41     Записывает в ReparentParams.RelativeItem значение RelativeItem
42     Записывает в ReparentParams.RelativeDropZone значение EItemDropZone::BelowItem
43     Записывает в ReparentParams.Flags значение EAvaOutlinerAddItemFlags::Select
44     Записывает в ReparentParams.AttachmentTransformRules значение FAttachmentTransformRules::KeepWorldTransform
46     Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToReparent;
48     Вызывает ItemsToReparent.Append(Children)
49     Цикл с условием — while (ItemsToReparent.Num() > 0)
51       Записывает в ReparentParams.Items значение { ItemsToReparent.Pop() }
56       Если (Parent->AddChildren(ReparentParams).IsEmpty())
59         Если (ReparentParams.Items[0].IsValid())
61           Вызывает ItemsToReparent.Append(ReparentParams.Items[0]->GetChildren())
67     Если (Parent == RemoveParams.Item->GetParent())
69       Вызывает Parent->RemoveChild(RemoveParams.Item)
72   Иначе
74     Перебор — for (const FAvaOutlinerItemPtr& Child : Children)
76       Вызывает RemoveParams.Item->RemoveChild(Child)
80   Вызывает InOutliner.UnregisterItem(RemoveParams.Item->GetItemId())
81   Вызывает InOutliner.SetOutlinerModified()
```

<a id="sym-843797"></a>

## FAvaOutlinerRemoveItem::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerRemoveItem.cpp, строка 85 · function

```
void FAvaOutlinerRemoveItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

AST · строки 85–91

```
87 Если (RemoveParams.Item.IsValid())
89   Вызывает RemoveParams.Item->OnObjectsReplaced(InReplacementMap, bRecursive)
```

<a id="sym-843798"></a>

## FAvaOutlinerRemoveItem::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerRemoveItem.h, строка 14 · prototype

```
FAvaOutlinerRemoveItem::UE_AVA_INHERITS(FAvaOutlinerRemoveItem,IAvaOutlinerAction)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-843799"></a>

## FAvaOutlinerRemoveItem::FAvaOutlinerRemoveItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerRemoveItem.h, строка 16 · prototype

```
FAvaOutlinerRemoveItem::FAvaOutlinerRemoveItem(const FAvaOutlinerRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0844.md#sym-843795)

<a id="sym-843800"></a>

## FAvaOutlinerRemoveItem::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerRemoveItem.h, строка 19 · prototype

```
void FAvaOutlinerRemoveItem::Execute(FAvaOutliner & InOutliner)
```

[Разбор связанной реализации](symbols-0844.md#sym-843796)

Комментарий исходника

```
~ Begin IAvaOutlinerAction
```

<a id="sym-843801"></a>

## FAvaOutlinerRemoveItem::OnObjectsReplaced

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/ItemActions/AvaOutlinerRemoveItem.h, строка 20 · prototype

```
void FAvaOutlinerRemoveItem::OnObjectsReplaced(const TMap<UObject *,UObject * > & InReplacementMap,bool bRecursive)
```

[Разбор связанной реализации](symbols-0844.md#sym-843797)

<a id="sym-843802"></a>

## UAvaOutlinerViewToolbarContext::UAvaOutlinerViewToolbarContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Menu/AvaOutlinerViewToolbarContext.h, строка 19 · prototype

```
UAvaOutlinerViewToolbarContext::UAvaOutlinerViewToolbarContext()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-843803"></a>

## UAvaOutlinerViewToolbarContext::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Menu/AvaOutlinerViewToolbarContext.h, строка 21 · function

```
TSharedPtr<FAvaOutlinerView> UAvaOutlinerViewToolbarContext::GetOutlinerView() const
```

Возвращает результат OutlinerViewWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает OutlinerViewWeak.Pin()
```

<a id="sym-843804"></a>

## UE::AvaOutliner::Private::GetSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Selection/AvaOutlinerScopedSelection.cpp, строка 11 · function

```
USelection * UE::AvaOutliner::Private::GetSelection(const FEditorModeTools & InEditorModeTools,const UObject * InObject)
```

AST · строки 11–24

```
13 Если (Cast<AActor>(InObject))
15   Возвращает InEditorModeTools.GetSelectedActors()
18 Если (Cast<UActorComponent>(InObject))
20   Возвращает InEditorModeTools.GetSelectedComponents()
23 Возвращает InEditorModeTools.GetSelectedObjects()
```

<a id="sym-843805"></a>

## UE::AvaOutliner::Private::SyncSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Selection/AvaOutlinerScopedSelection.cpp, строка 26 · function

```
void UE::AvaOutliner::Private::SyncSelection(USelection * InSelection,const TArray<UObject * > & InObjects)
```

AST · строки 26–66

```
29 Объявляет — TArray<UObject*> SelectedObjects;
30 Вызывает InSelection->GetSelectedObjects(SelectedObjects)
33 Если (SelectedObjects.Num() == InObjects.Num())
35   Объявляет — TSet<UObject*> SelectedObjectSet = TSet<UObject*>(MoveTemp(SelectedObjects));
38   Объявляет — bool bSelectionUpdateRequired = false;
40   Перебор — for (UObject* const Object : InObjects)
43     Если (!SelectedObjectSet.Contains(Object))
45       Записывает в bSelectionUpdateRequired значение true
46       Выходит из ближайшего цикла или switch — break;
50   Если (!bSelectionUpdateRequired)
52     Завершает вызов без значения
56 Вызывает InSelection->Modify()
57 Вызывает InSelection->BeginBatchSelectOperation()
58 Вызывает InSelection->DeselectAll()
60 Перебор — for (UObject* const Object : InObjects)
62   Вызывает InSelection->Select(Object)
65 Вызывает InSelection->EndBatchSelectOperation()
```

<a id="sym-843806"></a>

## FAvaOutlinerScopedSelection::FAvaOutlinerScopedSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Selection/AvaOutlinerScopedSelection.cpp, строка 69 · function

```
FAvaOutlinerScopedSelection::FAvaOutlinerScopedSelection(const FEditorModeTools & InEditorModeTools,EAvaOutlinerScopedSelectionPurpose InPurpose)
```

AST · строки 69–73

```
70 Инициализирует — : EditorModeTools(InEditorModeTools) , Purpose(InPurpose)
72 Пустое тело функции.
```

<a id="sym-843807"></a>

## FAvaOutlinerScopedSelection::~FAvaOutlinerScopedSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Selection/AvaOutlinerScopedSelection.cpp, строка 75 · function

```
FAvaOutlinerScopedSelection::~FAvaOutlinerScopedSelection()
```

AST · строки 75–81

```
77 Если (Purpose == EAvaOutlinerScopedSelectionPurpose::Sync)
79   Вызывает SyncSelections()
```

<a id="sym-843808"></a>

## FAvaOutlinerScopedSelection::Select

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Selection/AvaOutlinerScopedSelection.cpp, строка 83 · function

```
void FAvaOutlinerScopedSelection::Select(UObject * InObject)
```

AST · строки 83–115

```
85 Если (!ensureMsgf(Purpose == EAvaOutlinerScopedSelectionPurpose::Sync , TEXT("Scope is trying to Select, but it's not a Sync Scope.")))
88   Завершает вызов без значения
91 Если (!InObject)
93   Завершает вызов без значения
96 Объявляет — bool bIsAlreadyInSet = false;
97 Вызывает ObjectsSet.Add(InObject, &bIsAlreadyInSet)
98 Если (bIsAlreadyInSet)
100   Завершает вызов без значения
103 Если (AActor* const Actor = Cast<AActor>(InObject))
105   Вызывает SelectedActors.Add(Actor)
107 Иначе
107   Если (UActorComponent* const Component = Cast<UActorComponent>(InObject))
109     Вызывает SelectedComponents.Add(Component)
111   Иначе
113     Вызывает SelectedObjects.Add(InObject)
```

<a id="sym-843809"></a>

## FAvaOutlinerScopedSelection::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Selection/AvaOutlinerScopedSelection.cpp, строка 117 · function

```
bool FAvaOutlinerScopedSelection::IsSelected(const UObject * InObject) const
```

AST · строки 117–131

```
120 Если (Purpose == EAvaOutlinerScopedSelectionPurpose::Sync && ObjectsSet.Contains(InObject))
122   Возвращает true
125 Объявляет — USelection* const Selection = UE::AvaOutliner::Private::GetSelection(EditorModeTools, InObject);
126 Если (ensure(Selection))
128   Возвращает Selection->IsSelected(InObject)
130 Возвращает false
```

<a id="sym-843810"></a>

## FAvaOutlinerScopedSelection::SyncSelections

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Selection/AvaOutlinerScopedSelection.cpp, строка 133 · function

```
void FAvaOutlinerScopedSelection::SyncSelections()
```

AST · строки 133–138

```
135 Вызывает UE::AvaOutliner::Private::SyncSelection(EditorModeTools.GetSelectedActors(), SelectedActors)
136 Вызывает UE::AvaOutliner::Private::SyncSelection(EditorModeTools.GetSelectedComponents(), SelectedComponents)
137 Вызывает UE::AvaOutliner::Private::SyncSelection(EditorModeTools.GetSelectedObjects(), SelectedObjects)
```

<a id="sym-843811"></a>

## FAvaOutlinerScopedSelection::GetEditorModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Selection/AvaOutlinerScopedSelection.cpp, строка 140 · function

```
const FEditorModeTools & FAvaOutlinerScopedSelection::GetEditorModeTools() const
```

Границы Ctags · строки 140–143

```
142 Возвращает EditorModeTools
```

<a id="sym-843812"></a>

## UE::AvaOutliner::Private::ExtractAssetSearchFilterTerms

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 29 · function

```
void UE::AvaOutliner::Private::ExtractAssetSearchFilterTerms(const FText & SearchText,FString * OutFilterKey,FString * OutFilterValue,int32 * OutSuggestionInsertionIndex)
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

<a id="sym-843813"></a>

## SAvaOutliner::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 117 · function

```
void SAvaOutliner::Construct(const FArguments & InArgs,const TSharedRef<FAvaOutlinerView> & InOutlinerView)
```

AST · строки 117–210

```
119 Записывает в CustomTextFilterWindow значение nullptr
120 Записывает в OutlinerViewWeak значение InOutlinerView
121 Записывает в bIsEnterLastKeyPressed значение false
122 Записывает в HeaderRowWidget значение SNew(SHeaderRow) .Visibility(EVisibility::Visible) .CanSelectGeneratedColumn(true)
126 Вызывает ReconstructColumns()
128 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(4.f, 4.f, 0.f, 4.f) [ SAssignNew(SearchBoxPtr, SAssetSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search...")) .ShowSearchHistory(true) .OnTextChanged(this, &SAvaOutliner::OnSearchTextChanged) .OnTextCommitted(this, &SAvaOutliner::OnSearchTextCommitted) .OnSaveSearchClicked(this, &SAvaOutliner::OnSaveSearchButtonClicked) .OnAssetSearchBoxSuggestionFilter(this, &SAvaOutliner::OnAssetSearchSuggestionFilter) .OnAssetSearchBoxSuggestionChosen(this, &SAvaOutliner::OnAssetSearchSuggestionChosen) .DelayChangeNotificationsWhileTyping(true) .Visibility(EVisibility::Visible) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SAvaOutlinerSearchBox"))) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SAssignNew(ToolBarBox, SBox) ] ] + SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SAvaOutlinerItemFilters, InOutlinerView) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TreeBorder, SBorder) .BorderImage(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>(TEXT("SceneOutliner.TableViewRow")).DropIndicator_Onto) .Visibility(EVisibility::Hidden) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SAssignNew(TreeView, SAvaOutlinerTreeView, InOutlinerView) .TreeViewArgs(STreeView<FAvaOutlinerItemPtr>::FArguments() .HeaderRow(HeaderRowWidget) .TreeItemsSource(&InOutlinerView->GetRootVisibleItems()) .OnGetChildren(InOutlinerView, &FAvaOutlinerView::GetChildrenOfItem) .OnGenerateRow(this, &SAvaOutliner::OnItemGenerateRow) .OnSelectionChanged(this, &SAvaOutliner::OnItemSelectionChanged) .OnExpansionChanged(InOutlinerView, &FAvaOutlinerView::OnItemExpansionChanged) .OnContextMenuOpening(InOutlinerView, &FAvaOutlinerView::CreateItemContextMenu) .OnSetExpansionRecursive(InOutlinerView, &FAvaOutlinerView::SetItemExpansionRecursive) .HighlightParentNodesForSelection(true) .AllowInvisibleItemSelection(true) //To select items that are still collapsed .SelectionMode(ESelectionMode::Multi)) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SAvaOutlinerStats, InOutlinerView) ] ]
209 Вызывает Refresh()
```

<a id="sym-843814"></a>

## SAvaOutliner::~SAvaOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 212 · function

```
SAvaOutliner::~SAvaOutliner()
```

AST · строки 212–218

```
214 Если (OutlinerViewWeak.IsValid())
216   Вызывает OutlinerViewWeak.Pin()->SaveState()
```

<a id="sym-843815"></a>

## SAvaOutliner::SetToolBarWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 220 · function

```
void SAvaOutliner::SetToolBarWidget(TSharedRef<SWidget> InToolBarWidget)
```

Передаёт управление ToolBarBox->SetContent с аргументами InToolBarWidget. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает ToolBarBox->SetContent(InToolBarWidget)
```

<a id="sym-843816"></a>

## SAvaOutliner::ReconstructColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 225 · function

```
void SAvaOutliner::ReconstructColumns()
```

AST · строки 225–247

```
227 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
229 Если (!OutlinerView.IsValid())
231   Завершает вызов без значения
234 Вызывает HeaderRowWidget->ClearColumns()
237 Перебор — for (const TPair<FName, TSharedPtr<IAvaOutlinerColumn>>& Pair : OutlinerView->GetColumns())
239   Объявляет — const TSharedPtr<IAvaOutlinerColumn>& Column = Pair.Value;
241   Если (Column.IsValid())
243     Вызывает HeaderRowWidget->AddColumn(Column->ConstructHeaderRowColumn())
244     Вызывает HeaderRowWidget->SetShowGeneratedColumn(Column->GetColumnId(), OutlinerView->ShouldShowColumnByDefault(Column))
```

<a id="sym-843817"></a>

## SAvaOutliner::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 249 · function

```
void SAvaOutliner::Refresh()
```

AST · строки 249–256

```
251 Объявляет — TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
252 Вызывает check(OutlinerView.IsValid())
254 Вызывает check(TreeView.IsValid())
255 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-843818"></a>

## SAvaOutliner::SetItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 258 · function

```
void SAvaOutliner::SetItemSelection(const TArray<FAvaOutlinerItemPtr> & InItems,bool bSignalSelectionChange)
```

AST · строки 258–278

```
260 Если (bSelectingItems)
262   Завершает вызов без значения
265 Объявляет — TGuardValue<bool> Guard(bSelectingItems, true);
267 Вызывает TreeView->Private_ClearSelection()
269 Если (!InItems.IsEmpty())
271   Вызывает TreeView->SetItemSelection(InItems, true, ESelectInfo::Type::Direct)
274 Если (bSignalSelectionChange)
276   Вызывает TreeView->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
```

<a id="sym-843819"></a>

## SAvaOutliner::OnItemSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 280 · function

```
void SAvaOutliner::OnItemSelectionChanged(FAvaOutlinerItemPtr InItem,ESelectInfo::Type InSelectionType)
```

AST · строки 280–288

```
282 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
284   Объявляет — TArray<FAvaOutlinerItemPtr> SelectedItems = TreeView->GetSelectedItems();
285   Объявляет — const bool bUpdateModeTools = InSelectionType != ESelectInfo::Type::Direct;
286   Вызывает OutlinerView->NotifyItemSelectionChanged(SelectedItems, InItem, bUpdateModeTools)
```

<a id="sym-843820"></a>

## SAvaOutliner::ScrollItemIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 290 · function

```
void SAvaOutliner::ScrollItemIntoView(const FAvaOutlinerItemPtr & InItem) const
```

Передаёт управление TreeView->ScrollItemIntoView с аргументами InItem. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает TreeView->ScrollItemIntoView(InItem)
```

<a id="sym-843821"></a>

## SAvaOutliner::SetItemExpansion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 295 · function

```
void SAvaOutliner::SetItemExpansion(FAvaOutlinerItemPtr Item,bool bShouldExpand) const
```

Передаёт управление TreeView->SetItemExpansion с аргументами Item, bShouldExpand. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает TreeView->SetItemExpansion(Item, bShouldExpand)
```

<a id="sym-843822"></a>

## SAvaOutliner::UpdateItemExpansions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 300 · function

```
void SAvaOutliner::UpdateItemExpansions(FAvaOutlinerItemPtr Item) const
```

Передаёт управление TreeView->UpdateItemExpansions с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает TreeView->UpdateItemExpansions(Item)
```

<a id="sym-843823"></a>

## SAvaOutliner::OnItemGenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 305 · function

```
TSharedRef<ITableRow> SAvaOutliner::OnItemGenerateRow(FAvaOutlinerItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 305–312

```
307 Объявляет — TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
308 Вызывает check(Item.IsValid() && OutlinerView.IsValid())
310 Возвращает SNew(SAvaOutlinerTreeRow, OutlinerView.ToSharedRef(), TreeView, Item) .HighlightText(OutlinerView->GetTextFilter(), &FAvaOutlinerTextFilter::GetFilterText)
```

<a id="sym-843824"></a>

## SAvaOutliner::SetKeyboardFocus

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 314 · function

```
void SAvaOutliner::SetKeyboardFocus() const
```

AST · строки 314–323

```
316 Если (SupportsKeyboardFocus())
318   Объявляет — FWidgetPath OutlinerTreeViewWidgetPath;
320   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(TreeView.ToSharedRef(), OutlinerTreeViewWidgetPath)
321   Вызывает FSlateApplication::Get().SetKeyboardFocus(OutlinerTreeViewWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-843825"></a>

## SAvaOutliner::GetSearchText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 325 · function

```
FText SAvaOutliner::GetSearchText() const
```

AST · строки 325–332

```
327 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
329   Возвращает OutlinerView->GetSearchText()
331 Возвращает FText::GetEmpty()
```

<a id="sym-843826"></a>

## SAvaOutliner::OnSearchTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 334 · function

```
void SAvaOutliner::OnSearchTextChanged(const FText & FilterText) const
```

AST · строки 334–340

```
336 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
338   Вызывает OutlinerView->SetSearchText(FilterText)
```

<a id="sym-843827"></a>

## SAvaOutliner::OnSearchTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 342 · function

```
void SAvaOutliner::OnSearchTextCommitted(const FText & FilterText,ETextCommit::Type CommitType) const
```

AST · строки 342–348

```
344 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
346   Вызывает OutlinerView->SetSearchText(FilterText)
```

<a id="sym-843828"></a>

## SAvaOutliner::OnMouseEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 350 · function

```
void SAvaOutliner::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 350–357

```
352 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
354   Вызывает OutlinerView->UpdateRecentOutlinerViews()
356 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-843829"></a>

## SAvaOutliner::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 359 · function

```
FReply SAvaOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 359–373

```
361 Записывает в bIsEnterLastKeyPressed значение InKeyEvent.GetKey() == EKeys::Enter
362 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
364   Вызывает OutlinerView->UpdateRecentOutlinerViews()
366   Объявляет — TSharedPtr<FUICommandList> CommandList = OutlinerView->GetBaseCommandList();
367   Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
369     Возвращает FReply::Handled()
372 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-843830"></a>

## SAvaOutliner::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 375 · function

```
FReply SAvaOutliner::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 375–385

```
377 Объявляет — TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
379 Если (!OutlinerView.IsValid())
381   Возвращает FReply::Unhandled()
384 Возвращает OutlinerView->OnDrop(DragDropEvent, EItemDropZone::OntoItem, nullptr)
```

<a id="sym-843831"></a>

## SAvaOutliner::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 387 · function

```
void SAvaOutliner::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 387–407

```
389 Если (TSharedPtr<FAvaOutlinerItemDragDropOp> ItemDragDropOp = DragDropEvent.GetOperationAs<FAvaOutlinerItemDragDropOp>())
391   Объявляет — bool bIsDragFromThisOutlinerView = ItemDragDropOp->GetOutlinerView() == OutlinerViewWeak;
392   Объявляет — bool bContainedItemDragDropOp = ItemDragDropOps.Remove(ItemDragDropOp) > 0;
397   Если (bIsDragFromThisOutlinerView && !bContainedItemDragDropOp)
399     Завершает вызов без значения
403 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
405   Вызывает OutlinerView->OnDragEnter(DragDropEvent, nullptr)
```

<a id="sym-843832"></a>

## SAvaOutliner::OnDragLeave

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 409 · function

```
void SAvaOutliner::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 409–420

```
411 Если (TSharedPtr<FAvaOutlinerItemDragDropOp> ItemDragDropOp = DragDropEvent.GetOperationAs<FAvaOutlinerItemDragDropOp>())
413   Вызывает ItemDragDropOps.Add(ItemDragDropOp)
416 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
418   Вызывает OutlinerView->OnDragLeave(DragDropEvent, nullptr)
```

<a id="sym-843833"></a>

## SAvaOutliner::SetTreeBorderVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 422 · function

```
void SAvaOutliner::SetTreeBorderVisibility(bool bVisible)
```

Передаёт управление TreeBorder->SetVisibility с аргументами bVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает TreeBorder->SetVisibility(bVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden)
```

<a id="sym-843834"></a>

## SAvaOutliner::GenerateColumnVisibilityMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 427 · function

```
void SAvaOutliner::GenerateColumnVisibilityMap(TMap<FName,bool> & OutVisibilityMap)
```

AST · строки 427–436

```
429 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = HeaderRowWidget->GetColumns();
430 Вызывает OutVisibilityMap.Empty(Columns.Num())
432 Перебор — for (const SHeaderRow::FColumn& Column : Columns)
434   Вызывает OutVisibilityMap.Add(Column.ColumnId, Column.bIsVisible)
```

<a id="sym-843835"></a>

## SAvaOutliner::OnAssetSearchSuggestionFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 438 · function

```
void SAvaOutliner::OnAssetSearchSuggestionFilter(const FText & InSearchText,TArray<FAssetSearchBoxSuggestion> & OutPossibleSuggestions,FText & OutSuggestionHighlightText) const
```

AST · строки 438–491

```
441 Вызывает check(OutPossibleSuggestions.IsEmpty())
443 Если (bIsEnterLastKeyPressed)
445   Завершает вызов без значения
448 Объявляет — FString FilterKey;
449 Объявляет — FString FilterValue;
450 Вызывает UE::AvaOutliner::Private::ExtractAssetSearchFilterTerms(InSearchText, &FilterKey, &FilterValue, nullptr)
452 Объявляет — const FAvaOutlinerModule& OutlinerModule = FAvaOutlinerModule::Get();
453 Объявляет — const TSharedRef<FAvaFilterSuggestionPayload> GenericPayload(MakeShared<FAvaFilterSuggestionPayload>(OutPossibleSuggestions,FilterValue));
455 Перебор — for (const TSharedPtr<IAvaFilterSuggestionFactory>& GenericSuggestion : OutlinerModule.GetSuggestions(EAvaFilterSuggestionType::Generic))
457   Вызывает GenericSuggestion->AddSuggestion(GenericPayload)
460 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
462   Если (const TSharedPtr<FAvaOutliner> OutlinerPtr = OutlinerView->GetOutliner())
465     Объявляет — TSet<FString> FilterCache;
466     Объявляет — const TSharedRef<FAvaFilterSuggestionItemPayload> ItemBasedPayload(MakeShared<FAvaFilterSuggestionItemPayload>(OutPossibleSuggestions, FilterValue, nullptr, FilterCache));
468     Перебор — for (const FAvaOutlinerItemPtr& RootChildFromRoot : OutlinerPtr->GetTreeRoot()->GetChildren())
470       Перебор — for (const TSharedPtr<IAvaFilterSuggestionFactory>& ItemSuggestion : OutlinerModule.GetSuggestions(EAvaFilterSuggestionType::ItemBased))
472         Записывает в ItemBasedPayload->Item значение RootChildFromRoot
473         Вызывает ItemSuggestion->AddSuggestion(ItemBasedPayload)
476       Объявляет — TArray<FAvaOutlinerItemPtr> Children;
477       Вызывает RootChildFromRoot->FindValidChildren(Children, true)
479       Перебор — for (const FAvaOutlinerItemPtr& Child : Children)
481         Перебор — for (const TSharedPtr<IAvaFilterSuggestionFactory>& ItemSuggestion : OutlinerModule.GetSuggestions(EAvaFilterSuggestionType::ItemBased))
483           Записывает в ItemBasedPayload->Item значение Child
484           Вызывает ItemSuggestion->AddSuggestion(ItemBasedPayload)
490 Записывает в OutSuggestionHighlightText значение FText::FromString(FilterValue)
```

<a id="sym-843836"></a>

## SAvaOutliner::OnAssetSearchSuggestionChosen

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 493 · function

```
FText SAvaOutliner::OnAssetSearchSuggestionChosen(const FText & InSearchText,const FString & InSuggestion) const
```

AST · строки 493–502

```
495 Объявляет — int32 SuggestionInsertionIndex = 0;
496 Вызывает UE::AvaOutliner::Private::ExtractAssetSearchFilterTerms(InSearchText, nullptr, nullptr, &SuggestionInsertionIndex)
498 Объявляет — FString SearchString = InSearchText.ToString();
499 Вызывает SearchString.RemoveAt(SuggestionInsertionIndex, SearchString.Len() - SuggestionInsertionIndex, EAllowShrinking::No)
500 Вызывает SearchString.Append(InSuggestion)
501 Возвращает FText::FromString(SearchString)
```

<a id="sym-843837"></a>

## SAvaOutliner::OnSaveSearchButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 504 · function

```
void SAvaOutliner::OnSaveSearchButtonClicked(const FText & InText)
```

AST · строки 504–510

```
507 Вызывает OnCancelCustomTextFilterDialog()
509 Вызывает CreateCustomTextFilterWindow(InText)
```

<a id="sym-843838"></a>

## SAvaOutliner::OnCreateCustomTextFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 512 · function

```
void SAvaOutliner::OnCreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool ApplyFilter) const
```

AST · строки 512–543

```
514 Если (UAvaOutlinerSettings* OutlinerSettings = UAvaOutlinerSettings::Get())
516   Объявляет — FAvaOutlinerItemTypeFilterData NewFilter = FAvaOutlinerItemTypeFilterData();
517   Вызывает NewFilter.SetFilterText(InFilterData.FilterString)
518   Вызывает NewFilter.SetOverrideIconColor(InFilterData.FilterColor)
520   Объявляет — const FName FilterKey = FName(InFilterData.FilterLabel.ToString() + TEXT("_") + FGuid::NewGuid().ToString());
521   Если (!OutlinerSettings->AddCustomItemTypeFilter(FilterKey, NewFilter))
523     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("InvalidKeyError_Message", "An error has occured when creating the key, try change the Filter Label text and retry"), LOCTEXT("InvalidKeyError_Title", "Invalid Key"))
527   Иначе
529     Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
531       Вызывает OutlinerView->UpdateCustomFilters()
533       Если (ApplyFilter)
535         Вызывает OutlinerView->EnableItemFilterById(FilterKey, true)
538       Вызывает OutlinerSettings->SaveConfig()
539       Вызывает OnCancelCustomTextFilterDialog()
```

<a id="sym-843839"></a>

## SAvaOutliner::OnCancelCustomTextFilterDialog

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 545 · function

```
void SAvaOutliner::OnCancelCustomTextFilterDialog() const
```

AST · строки 545–551

```
547 Если (CustomTextFilterWindow.IsValid())
549   Вызывает CustomTextFilterWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-843840"></a>

## SAvaOutliner::CreateCustomTextFilterWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.cpp, строка 553 · function

```
void SAvaOutliner::CreateCustomTextFilterWindow(const FText & InText)
```

AST · строки 553–578

```
555 Объявляет — FCustomTextFilterData CustomTextFilterData;
556 Записывает в CustomTextFilterData.FilterLabel значение InText
557 Записывает в CustomTextFilterData.FilterString значение InText
559 Объявляет — const TSharedPtr<SWindow> NewTextFilterWindow = SNew(SWindow) .Title(LOCTEXT("CreateCustomTextAvaFilterWindow", "Create Custom Motion Design Filter")) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) .ClientSize(FVector2D(724, 183));
567 Объявляет — const TSharedPtr<SCustomTextFilterDialog> CustomTextFilterDialog = SNew(SCustomTextFilterDialog) .FilterData(CustomTextFilterData) .InEditMode(false) .OnCreateFilter(this, &SAvaOutliner::OnCreateCustomTextFilter) .OnCancelClicked(this, &SAvaOutliner::OnCancelCustomTextFilterDialog);
574 Вызывает NewTextFilterWindow->SetContent(CustomTextFilterDialog.ToSharedRef())
575 Вызывает FSlateApplication::Get().AddWindow(NewTextFilterWindow.ToSharedRef())
577 Записывает в CustomTextFilterWindow значение NewTextFilterWindow
```

<a id="sym-843841"></a>

## SAvaOutliner::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 30 · function

```
SAvaOutliner::SLATE_BEGIN_ARGS(SAvaOutliner)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-843842"></a>

## SAvaOutliner::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 31 · prototype

```
SAvaOutliner::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843843"></a>

## SAvaOutliner::GetTreeView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 37 · function

```
TSharedPtr<SAvaOutlinerTreeView> SAvaOutliner::GetTreeView() const
```

AST · строки 37–37

```
37 Возвращает TreeView
```

<a id="sym-843844"></a>

## SAvaOutliner::SetToolBarWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 39 · prototype

```
void SAvaOutliner::SetToolBarWidget(TSharedRef<SWidget> InToolBarWidget)
```

[Разбор связанной реализации](symbols-0844.md#sym-843815)

<a id="sym-843845"></a>

## SAvaOutliner::ReconstructColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 41 · prototype

```
void SAvaOutliner::ReconstructColumns()
```

[Разбор связанной реализации](symbols-0844.md#sym-843816)

<a id="sym-843846"></a>

## SAvaOutliner::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 43 · prototype

```
void SAvaOutliner::Refresh()
```

[Разбор связанной реализации](symbols-0844.md#sym-843817)

<a id="sym-843847"></a>

## SAvaOutliner::SetItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 45 · prototype

```
void SAvaOutliner::SetItemSelection(const TArray<FAvaOutlinerItemPtr> & InItems,bool bSignalSelectionChange)
```

[Разбор связанной реализации](symbols-0844.md#sym-843818)

<a id="sym-843848"></a>

## SAvaOutliner::OnItemSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 47 · prototype

```
void SAvaOutliner::OnItemSelectionChanged(FAvaOutlinerItemPtr InItem,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0844.md#sym-843819)

<a id="sym-843849"></a>

## SAvaOutliner::ScrollItemIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 49 · prototype

```
void SAvaOutliner::ScrollItemIntoView(const FAvaOutlinerItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843820)

<a id="sym-843850"></a>

## SAvaOutliner::SetItemExpansion

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 51 · prototype

```
void SAvaOutliner::SetItemExpansion(FAvaOutlinerItemPtr Item,bool bShouldExpand) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843821)

<a id="sym-843851"></a>

## SAvaOutliner::UpdateItemExpansions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 53 · prototype

```
void SAvaOutliner::UpdateItemExpansions(FAvaOutlinerItemPtr Item) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843822)

<a id="sym-843852"></a>

## SAvaOutliner::OnItemGenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 55 · prototype

```
TSharedRef<ITableRow> SAvaOutliner::OnItemGenerateRow(FAvaOutlinerItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0844.md#sym-843823)

<a id="sym-843853"></a>

## SAvaOutliner::SetKeyboardFocus

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 57 · prototype

```
void SAvaOutliner::SetKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843824)

<a id="sym-843854"></a>

## SAvaOutliner::GetSearchText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 59 · prototype

```
FText SAvaOutliner::GetSearchText() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843825)

<a id="sym-843855"></a>

## SAvaOutliner::OnSearchTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 60 · prototype

```
void SAvaOutliner::OnSearchTextChanged(const FText & FilterText) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843826)

<a id="sym-843856"></a>

## SAvaOutliner::OnSearchTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 61 · prototype

```
void SAvaOutliner::OnSearchTextCommitted(const FText & FilterText,ETextCommit::Type CommitType) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843827)

<a id="sym-843857"></a>

## SAvaOutliner::OnMouseEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 63 · prototype

```
void SAvaOutliner::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843828)

<a id="sym-843858"></a>

## SAvaOutliner::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 64 · prototype

```
FReply SAvaOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843829)

<a id="sym-843859"></a>

## SAvaOutliner::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 65 · prototype

```
FReply SAvaOutliner::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843830)

<a id="sym-843860"></a>

## SAvaOutliner::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 66 · prototype

```
void SAvaOutliner::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843831)

<a id="sym-843861"></a>

## SAvaOutliner::OnDragLeave

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 67 · prototype

```
void SAvaOutliner::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843832)

<a id="sym-843862"></a>

## SAvaOutliner::SetTreeBorderVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 69 · prototype

```
void SAvaOutliner::SetTreeBorderVisibility(bool bVisible)
```

[Разбор связанной реализации](symbols-0844.md#sym-843833)

<a id="sym-843863"></a>

## SAvaOutliner::GenerateColumnVisibilityMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 71 · prototype

```
void SAvaOutliner::GenerateColumnVisibilityMap(TMap<FName,bool> & OutVisibilityMap)
```

[Разбор связанной реализации](symbols-0844.md#sym-843834)

<a id="sym-843864"></a>

## SAvaOutliner::OnAssetSearchSuggestionFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 73 · prototype

```
void SAvaOutliner::OnAssetSearchSuggestionFilter(const FText & InSearchText,TArray<FAssetSearchBoxSuggestion> & OutPossibleSuggestions,FText & OutSuggestionHighlightText) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843835)

<a id="sym-843865"></a>

## SAvaOutliner::OnAssetSearchSuggestionChosen

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 75 · prototype

```
FText SAvaOutliner::OnAssetSearchSuggestionChosen(const FText & InSearchText,const FString & InSuggestion) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843836)

<a id="sym-843866"></a>

## SAvaOutliner::OnSaveSearchButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 77 · prototype

```
void SAvaOutliner::OnSaveSearchButtonClicked(const FText & InText)
```

[Разбор связанной реализации](symbols-0844.md#sym-843837)

<a id="sym-843867"></a>

## SAvaOutliner::OnCreateCustomTextFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 79 · prototype

```
void SAvaOutliner::OnCreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool ApplyFilter) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843838)

<a id="sym-843868"></a>

## SAvaOutliner::OnCancelCustomTextFilterDialog

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 81 · prototype

```
void SAvaOutliner::OnCancelCustomTextFilterDialog() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843839)

<a id="sym-843869"></a>

## SAvaOutliner::CreateCustomTextFilterWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutliner.h, строка 83 · prototype

```
void SAvaOutliner::CreateCustomTextFilterWindow(const FText & InText)
```

[Разбор связанной реализации](symbols-0844.md#sym-843840)

<a id="sym-843870"></a>

## SAvaOutlinerExpanderArrow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerExpanderArrow.cpp, строка 6 · function

```
void SAvaOutlinerExpanderArrow::Construct(const FArguments & InArgs,const TSharedPtr<ITableRow> & TableRow)
```

AST · строки 6–10

```
8 Записывает в WireTint значение InArgs._WireTint
9 Вызывает SExpanderArrow::Construct(InArgs._ExpanderArrowArgs, TableRow)
```

<a id="sym-843871"></a>

## SAvaOutlinerExpanderArrow::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerExpanderArrow.cpp, строка 12 · function

```
int32 SAvaOutlinerExpanderArrow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 12–121

```
20 Объявляет — static constexpr float WireThickness = 2.0f;
22 Объявляет — static constexpr float HalfWireThickness = WireThickness * 0.5f;
36 Объявляет — static const FName NAME_VerticalBarBrush = TEXT("WhiteBrush");
38 Объявляет — const float Indent = GetIndentAmount();
40 Объявляет — const FSlateBrush* const VerticalBarBrush = StyleSet == nullptr ? nullptr : StyleSet->GetBrush(NAME_VerticalBarBrush);
44 Если (ShouldDrawWires.Get() == true && VerticalBarBrush != nullptr)
46   Объявляет — const FLinearColor WireColor = WireTint.Get(FLinearColor(0.1f, 0.1f, 0.1f, 0.25f));
48   Объявляет — const TSharedPtr<ITableRow> OwnerRow = OwnerRowPtr.Pin();
51   Объявляет — const TBitArray<>& NeedsWireByLevel = OwnerRow->GetWiresNeededByDepth();
53   Объявляет — const int32 NumLevels = NeedsWireByLevel.Num();
55   Цикл — for (int32 Level = 0; Level < NumLevels; ++Level)
57     Объявляет — const float CurrentIndent = Indent * Level;
59     Если (NeedsWireByLevel[Level])
61       Вызывает FSlateDrawElement::MakeBox(OutDrawElements , LayerId , AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, AllottedGeometry.Size.Y) , FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, 0))) , VerticalBarBrush , ESlateDrawEffect::None , WireColor)
71   Объявляет — const float HalfCellHeight = 0.5f * AllottedGeometry.Size.Y;
74   Если (const bool bIsLastChild = OwnerRow->IsLastChild())
76     Объявляет — const float CurrentIndent = Indent * (NumLevels - 1);
78     Вызывает FSlateDrawElement::MakeBox(OutDrawElements , LayerId , AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, HalfCellHeight + HalfWireThickness) , FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, 0))) , VerticalBarBrush , ESlateDrawEffect::None , WireColor)
88   Если (const bool bItemAppearsExpanded = OwnerRow->IsItemExpanded() && OwnerRow->DoesItemHaveChildren())
90     Объявляет — const float CurrentIndent = Indent * NumLevels;
92     Вызывает FSlateDrawElement::MakeBox(OutDrawElements , LayerId , AllottedGeometry.ToPaintGeometry(FVector2D(WireThickness, HalfCellHeight + HalfWireThickness) , FSlateLayoutTransform(FVector2D(CurrentIndent - 3.f, HalfCellHeight - HalfWireThickness))) , VerticalBarBrush , ESlateDrawEffect::None , WireColor)
103   Объявляет — const float LeafDepth = OwnerRow->DoesItemHaveChildren() ? 10.f : 0.0f;
107   Объявляет — const float HorizontalWireStart = (NumLevels - 1) * Indent;
109   Вызывает FSlateDrawElement::MakeBox(OutDrawElements , LayerId , AllottedGeometry.ToPaintGeometry(FVector2D(AllottedGeometry.Size.X - HorizontalWireStart - WireThickness - LeafDepth, WireThickness) , FSlateLayoutTransform(FVector2D(HorizontalWireStart + WireThickness - 3.f, 0.5f * (AllottedGeometry.Size.Y - WireThickness)))) , VerticalBarBrush , ESlateDrawEffect::None , WireColor)
119 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
120 Возвращает LayerId
```

<a id="sym-843872"></a>

## SAvaOutlinerExpanderArrow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerExpanderArrow.h, строка 12 · function

```
SAvaOutlinerExpanderArrow::SLATE_BEGIN_ARGS(SAvaOutlinerExpanderArrow)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-843873"></a>

## SAvaOutlinerExpanderArrow::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerExpanderArrow.h, строка 13 · prototype

```
SAvaOutlinerExpanderArrow::SLATE_ARGUMENT(SExpanderArrow::FArguments,ExpanderArrowArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-843874"></a>

## SAvaOutlinerExpanderArrow::OnPaint

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerExpanderArrow.h, строка 21 · prototype

```
int32 SAvaOutlinerExpanderArrow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843871)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-843875"></a>

## UE::AvaOutliner::Private::GetFilterItemMenuButtonStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 29 · function

```
const FButtonStyle & UE::AvaOutliner::Private::GetFilterItemMenuButtonStyle()
```

Границы Ctags · строки 29–36

```
31 Объявляет — static const FButtonStyle FilterItemMenuButtonStyle = FButtonStyle() .SetNormal(FStyleUtils::GetColorBrush(EStyleType::Normal, true)) .SetHovered(FStyleUtils::GetColorBrush(EStyleType::Hovered, true)) .SetPressed(FStyleUtils::GetColorBrush(EStyleType::Pressed, true));
35 Возвращает FilterItemMenuButtonStyle
```

<a id="sym-843876"></a>

## UE::AvaOutliner::Private::GetItemFilterCheckboxStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 38 · function

```
const FCheckBoxStyle & UE::AvaOutliner::Private::GetItemFilterCheckboxStyle()
```

Границы Ctags · строки 38–48

```
40 Объявляет — static const FCheckBoxStyle ItemFilterCheckboxStyle = FCheckBoxStyle(FStyleUtils::GetSlimToolBarStyle().ToggleButton) .SetPadding(FMargin(8.f, 4.f, 8.f, 4.f)) .SetCheckedImage(FStyleUtils::GetColorBrush(EStyleType::Normal, true)) .SetCheckedHoveredImage(FStyleUtils::GetColorBrush(EStyleType::Hovered, true)) .SetUncheckedHoveredImage(FStyleUtils::GetColorBrush(EStyleType::Hovered, false)) .SetCheckedPressedImage(FStyleUtils::GetColorBrush(EStyleType::Pressed, true)) .SetUncheckedPressedImage(FStyleUtils::GetColorBrush(EStyleType::Pressed, false));
47 Возвращает ItemFilterCheckboxStyle
```

<a id="sym-843877"></a>

## SAvaOutlinerItemFilters::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 51 · function

```
void SAvaOutlinerItemFilters::Construct(const FArguments & InArgs,const TSharedRef<FAvaOutlinerView> & InOutlinerView)
```

AST · строки 51–185

```
53 Объявляет — using namespace UE::AvaOutliner::Private;
55 Записывает в OutlinerViewWeak значение InOutlinerView
57 Объявляет — constexpr float SequenceDuration = 0.125f;
58 Вызывает ExpandFiltersSequence.AddCurve(0.f, SequenceDuration, ECurveEaseFunction::CubicInOut)
60 Если (const TSharedPtr<FAvaOutliner> Outliner = InOutlinerView->GetOutliner())
62   Вызывает Outliner->OnOutlinerLoaded.AddSP(this, &SAvaOutlinerItemFilters::OnOutlinerLoaded)
65 Объявляет — TSharedRef<SVerticalBox> FilterVerticalPanel = SNew(SVerticalBox);
67 Записывает в ItemFilterScrollBox значение SNew(SScrollBox) .Orientation(Orient_Vertical) .ScrollBarVisibility(EVisibility::Collapsed)
71 Операция — FilterVerticalPanel->AddSlot() .AutoHeight() [ SNew(SButton) .ButtonStyle(&GetFilterItemMenuButtonStyle()) .ToolTipText(this, &SAvaOutlinerItemFilters::GetFilterItemMenuButtonToolTip) .OnClicked(this, &SAvaOutlinerItemFilters::ToggleShowItemFilters) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAvaOutlinerStyle::Get().GetBrush(TEXT("AvaOutliner.FilterIcon"))) .DesiredSizeOverride(FVector2D(24.f)) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SAvaOutlinerItemFilters::GetFilterItemMenuButtonIcon) .DesiredSizeOverride(FVector2D(12.f)) .RenderTransform(FSlateRenderTransform(FVector2f(2.f, 0.f))) ] ] ]
100 Операция — FilterVerticalPanel->AddSlot() .AutoHeight() .MaxHeight(3.f) [ SNew(SColorBlock) .Color(FStyleUtils::GetColor(EStyleType::Normal, true).GetSpecifiedColor() * 0.75f) ]
109 Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& Filter : InOutlinerView->GetItemFilters())
111   Вызывает AddItemFilterSlot(Filter, false)
114 Вызывает InOutlinerView->GetOnCustomFiltersChanged().AddSP(this, &SAvaOutlinerItemFilters::UpdateCustomItemFilters)
115 Вызывает UpdateCustomItemFilters()
117 Операция — FilterVerticalPanel->AddSlot() .FillHeight(1.f) [ SAssignNew(ItemFilterBox, SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(4.f) [ SNew(SColorBlock) .Color(FStyleUtils::GetColor(EStyleType::Normal, true).GetSpecifiedColor()) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ ItemFilterScrollBox.ToSharedRef() ] ] ]
138 Операция — FilterVerticalPanel->AddSlot() .AutoHeight() .Padding(1.f, 5.f, 1.f, 5.f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(FStyleUtils::GetSlimToolBarStyle().SeparatorThickness) .SeparatorImage(&FStyleUtils::GetSlimToolBarStyle().SeparatorBrush) ]
148 Объявляет — auto AddShortcut = [&FilterVerticalPanel, this](const FSlateBrush* Brush , FOnClicked&& OnClicked , FText&& Tooltip) { FilterVerticalPanel->AddSlot() .AutoHeight() .Padding(4.f, 2.f, 4.f, 2.f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(MoveTemp(OnClicked)) .ToolTipText(MoveTemp(Tooltip)) [ SNew(SImage) .Image(Brush) .DesiredSizeOverride(FVector2D(16.f)) ] ]; };
170 Вызывает AddShortcut(FAppStyle::GetBrush(TEXT("FoliageEditMode.SelectAll")) , FOnClicked::CreateSP(this, &SAvaOutlinerItemFilters::SelectAll) , LOCTEXT("SelectAll", "Selects All the Quick Type Filters"))
174 Вызывает AddShortcut(FAppStyle::GetBrush(TEXT("FoliageEditMode.DeselectAll")) , FOnClicked::CreateSP(this, &SAvaOutlinerItemFilters::DeselectAll) , LOCTEXT("DeselectAll", "Deselects All the Quick Type Filters"))
178 Операция — ChildSlot .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.f, 2.f, 0.f, 0.f) [ FilterVerticalPanel ]
```

<a id="sym-843878"></a>

## SAvaOutlinerItemFilters::Construct::__anon58548b310102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 151 · function

```
SAvaOutlinerItemFilters::Construct::__anon58548b310102(const FSlateBrush* Brush , FOnClicked&& OnClicked , FText&& Tooltip)
```

Лямбда AST · строки 151–168

```
148 Захват лямбды — [&FilterVerticalPanel, this]
152 Операция — FilterVerticalPanel->AddSlot() .AutoHeight() .Padding(4.f, 2.f, 4.f, 2.f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(MoveTemp(OnClicked)) .ToolTipText(MoveTemp(Tooltip)) [ SNew(SImage) .Image(Brush) .DesiredSizeOverride(FVector2D(16.f)) ] ]
```

<a id="sym-843879"></a>

## SAvaOutlinerItemFilters::~SAvaOutlinerItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 187 · function

```
SAvaOutlinerItemFilters::~SAvaOutlinerItemFilters()
```

AST · строки 187–193

```
189 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
191   Вызывает OutlinerView->GetOnCustomFiltersChanged().RemoveAll(this)
```

<a id="sym-843880"></a>

## SAvaOutlinerItemFilters::AddItemFilterSlot

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 195 · function

```
void SAvaOutlinerItemFilters::AddItemFilterSlot(const TSharedPtr<IAvaOutlinerItemFilter> & InFilter,bool bIsCustomSlot)
```

AST · строки 195–235

```
197 Если (!InFilter.IsValid())
199   Завершает вызов без значения
202 Объявляет — const FName FilterId = InFilter->GetFilterId();
203 Объявляет — TMap<FName, TSharedPtr<SWidget>>& Slots = bIsCustomSlot ? CustomItemFilterSlots : ItemFilterSlots;
205 Если (TSharedPtr<SWidget>* const FoundExistingSlot = Slots.Find(FilterId))
207   Если (FoundExistingSlot->IsValid())
209     Вызывает ItemFilterScrollBox->RemoveSlot(FoundExistingSlot->ToSharedRef())
213 Объявляет — TSharedRef<SWidget> Slot = SNew(SCheckBox) .Style(&UE::AvaOutliner::Private::GetItemFilterCheckboxStyle()) .ToolTipText(InFilter->GetTooltipText()) .OnCheckStateChanged(this, &SAvaOutlinerItemFilters::OnCheckBoxStateChanged, InFilter) .IsChecked(this, &SAvaOutlinerItemFilters::IsChecked, InFilter) [ SNew(SScaleBox) [ SNew(SImage) .Image(InFilter->GetIconBrush()) .DesiredSizeOverride(FVector2D(16.f)) ] ];
227 Операция — ItemFilterScrollBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ Slot ]
234 Вызывает Slots.Add(FilterId, Slot)
```

<a id="sym-843881"></a>

## SAvaOutlinerItemFilters::UpdateCustomItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 237 · function

```
void SAvaOutlinerItemFilters::UpdateCustomItemFilters()
```

AST · строки 237–261

```
239 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
241   Вызывает check(ItemFilterScrollBox.IsValid())
244   Перебор — for (const TPair<FName, TSharedPtr<SWidget>>& Pair : CustomItemFilterSlots)
246     Если (Pair.Value.IsValid())
248       Вызывает ItemFilterScrollBox->RemoveSlot(Pair.Value.ToSharedRef())
252   Объявляет — const TArray<TSharedPtr<IAvaOutlinerItemFilter>>& CustomItemFilters = OutlinerView->GetCustomItemFilters();
253   Вызывает CustomItemFilterSlots.Empty(CustomItemFilters.Num())
256   Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& CustomItemFilter : CustomItemFilters)
258     Вызывает AddItemFilterSlot(CustomItemFilter, true)
```

<a id="sym-843882"></a>

## SAvaOutlinerItemFilters::OnOutlinerLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 263 · function

```
void SAvaOutlinerItemFilters::OnOutlinerLoaded()
```

AST · строки 263–269

```
265 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
267   Вызывает OnShowItemFiltersChanged(*OutlinerView)
```

<a id="sym-843883"></a>

## SAvaOutlinerItemFilters::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 271 · function

```
void SAvaOutlinerItemFilters::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 271–288

```
273 Объявляет — const bool bPlayingSequence = ExpandFiltersSequence.IsPlaying();
275 Если (bPlayingSequence)
277   Объявляет — const float Alpha = GetShowItemFiltersLerp();
278   Вызывает ItemFilterBox->SetRenderOpacity(Alpha)
279   Вызывает ItemFilterBox->SetHeightOverride(Alpha * ItemFilterBoxTargetHeight)
281 Иначе
281   Если (bPlayedSequenceLastTick)
283     Вызывает ItemFilterBox->SetRenderOpacity(static_cast<float>(bShowItemFilters))
284     Вызывает ItemFilterBox->SetHeightOverride(bShowItemFilters ? TAttribute<FOptionalSize>() : 0.f)
287 Записывает в bPlayedSequenceLastTick значение bPlayingSequence
```

<a id="sym-843884"></a>

## SAvaOutlinerItemFilters::GetFilterStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 290 · function

```
FSlateColor SAvaOutlinerItemFilters::GetFilterStateColor(TSharedPtr<IAvaOutlinerItemFilter> Filter) const
```

AST · строки 290–297

```
292 Если (OutlinerViewWeak.IsValid() && OutlinerViewWeak.Pin()->IsItemFilterEnabled(Filter))
294   Возвращает FSlateColor(FLinearColor(0.701f, 0.225f, 0.003f))
296 Возвращает FSlateColor::UseForeground()
```

<a id="sym-843885"></a>

## SAvaOutlinerItemFilters::IsChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 299 · function

```
ECheckBoxState SAvaOutlinerItemFilters::IsChecked(TSharedPtr<IAvaOutlinerItemFilter> Filter) const
```

AST · строки 299–306

```
301 Если (OutlinerViewWeak.IsValid() && OutlinerViewWeak.Pin()->IsItemFilterEnabled(Filter))
303   Возвращает ECheckBoxState::Checked
305 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-843886"></a>

## SAvaOutlinerItemFilters::OnCheckBoxStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 308 · function

```
void SAvaOutlinerItemFilters::OnCheckBoxStateChanged(ECheckBoxState CheckBoxState,TSharedPtr<IAvaOutlinerItemFilter> Filter) const
```

AST · строки 308–321

```
310 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
312   Если (CheckBoxState == ECheckBoxState::Checked)
314     Вызывает OutlinerView->EnableItemFilter(Filter)
316   Иначе
318     Вызывает OutlinerView->DisableItemFilter(Filter)
```

<a id="sym-843887"></a>

## SAvaOutlinerItemFilters::GetShowItemFiltersLerp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 323 · function

```
float SAvaOutlinerItemFilters::GetShowItemFiltersLerp() const
```

AST · строки 323–330

```
325 Если (ExpandFiltersSequence.IsPlaying())
327   Возвращает ExpandFiltersSequence.GetLerp()
329 Возвращает static_cast<float>(bShowItemFilters)
```

<a id="sym-843888"></a>

## SAvaOutlinerItemFilters::OnShowItemFiltersChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 332 · function

```
void SAvaOutlinerItemFilters::OnShowItemFiltersChanged(const FAvaOutlinerView & InOutlinerView)
```

AST · строки 332–335

```
334 Записывает в bShowItemFilters значение InOutlinerView.ShouldShowItemFilters()
```

<a id="sym-843889"></a>

## SAvaOutlinerItemFilters::ToggleShowItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 337 · function

```
FReply SAvaOutlinerItemFilters::ToggleShowItemFilters()
```

AST · строки 337–383

```
339 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
341   Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
343     Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& Filter : OutlinerView->GetItemFilters())
345       Вызывает OutlinerView->DisableItemFilter(Filter, false)
347     Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& Filter : OutlinerView->GetCustomItemFilters())
349       Вызывает OutlinerView->DisableItemFilter(Filter, false)
352     Вызывает OutlinerView->Refresh()
354     Возвращает FReply::Handled()
357   Вызывает OutlinerView->ToggleShowItemFilters()
358   Вызывает OnShowItemFiltersChanged(*OutlinerView)
360   Объявляет — const float ViewFraction = ItemFilterScrollBox->GetViewFraction();
362   Если (ViewFraction > 0.f)
364     Записывает в ItemFilterBoxTargetHeight значение ItemFilterScrollBox->GetDesiredSize().Y / ViewFraction
366   Иначе
368     Записывает в ItemFilterBoxTargetHeight значение 0.f
371   Если (OutlinerView->ShouldShowItemFilters())
373     Вызывает ExpandFiltersSequence.Play(SharedThis(this))
375   Иначе
377     Вызывает ExpandFiltersSequence.PlayReverse(SharedThis(this))
380   Возвращает FReply::Handled()
382 Возвращает FReply::Unhandled()
```

<a id="sym-843890"></a>

## SAvaOutlinerItemFilters::SelectAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 385 · function

```
FReply SAvaOutlinerItemFilters::SelectAll()
```

AST · строки 385–400

```
387 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
389   Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& Filter : OutlinerView->GetItemFilters())
391     Вызывает OutlinerView->EnableItemFilter(Filter)
393   Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& Filter : OutlinerView->GetCustomItemFilters())
395     Вызывает OutlinerView->EnableItemFilter(Filter)
397   Возвращает FReply::Handled()
399 Возвращает FReply::Unhandled()
```

<a id="sym-843891"></a>

## SAvaOutlinerItemFilters::DeselectAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 402 · function

```
FReply SAvaOutlinerItemFilters::DeselectAll()
```

AST · строки 402–417

```
404 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
406   Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& Filter : OutlinerView->GetItemFilters())
408     Вызывает OutlinerView->DisableItemFilter(Filter)
410   Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& Filter : OutlinerView->GetCustomItemFilters())
412     Вызывает OutlinerView->DisableItemFilter(Filter)
414   Возвращает FReply::Handled()
416 Возвращает FReply::Unhandled()
```

<a id="sym-843892"></a>

## SAvaOutlinerItemFilters::GetFilterItemMenuButtonToolTip

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 419 · function

```
FText SAvaOutlinerItemFilters::GetFilterItemMenuButtonToolTip() const
```

AST · строки 419–440

```
421 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
423   Объявляет — FText FilterText;
425   Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& Filter : OutlinerView->GetActiveItemFilters())
427     Если (OutlinerView->IsItemFilterEnabled(Filter))
429       Записывает в FilterText значение FText::Format(LOCTEXT("ItemFilterText", "{0}\n  {1}"), FilterText, Filter->GetTooltipText())
433   Возвращает FilterText.IsEmpty() ? LOCTEXT("NoActiveFiltersTooltip", "No active filters") : FText::Format(LOCTEXT("CustomItemFilterText", "Active Filters:{0}\n\n" "Shift + Click to clear all active filters"), FilterText)
439 Возвращает FText()
```

<a id="sym-843893"></a>

## SAvaOutlinerItemFilters::GetFilterItemMenuButtonIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.cpp, строка 442 · function

```
const FSlateBrush * SAvaOutlinerItemFilters::GetFilterItemMenuButtonIcon() const
```

AST · строки 442–468

```
444 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
446   Объявляет — const TSet<TSharedPtr<IAvaOutlinerItemFilter>>& ActiveFilters = OutlinerView->GetActiveItemFilters();
447   Объявляет — const int32 ActiveFilterCount = ActiveFilters.Num();
449   Объявляет — const FSlateBrush* OutBrush = nullptr;
451   Перебор — for (const TSharedPtr<IAvaOutlinerItemFilter>& ItemFilter : ActiveFilters)
453     Если (OutBrush)
455       Записывает в OutBrush значение FAppStyle::GetBrush(TEXT("MessageLog.Warning"))
456       Выходит из ближайшего цикла или switch — break;
458     Иначе
460       Записывает в OutBrush значение ItemFilter->GetIconBrush()
464   Возвращает OutBrush
467 Возвращает nullptr
```

<a id="sym-843894"></a>

## SAvaOutlinerItemFilters::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 20 · function

```
SAvaOutlinerItemFilters::SLATE_BEGIN_ARGS(SAvaOutlinerItemFilters)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-843895"></a>

## SAvaOutlinerItemFilters::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 21 · prototype

```
SAvaOutlinerItemFilters::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843896"></a>

## SAvaOutlinerItemFilters::AddItemFilterSlot

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 28 · prototype

```
void SAvaOutlinerItemFilters::AddItemFilterSlot(const TSharedPtr<IAvaOutlinerItemFilter> & InFilter,bool bIsCustomSlot)
```

[Разбор связанной реализации](symbols-0844.md#sym-843880)

Комментарий исходника

```
Adds the Filter
```

<a id="sym-843897"></a>

## SAvaOutlinerItemFilters::UpdateCustomItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 30 · prototype

```
void SAvaOutlinerItemFilters::UpdateCustomItemFilters()
```

[Разбор связанной реализации](symbols-0844.md#sym-843881)

<a id="sym-843898"></a>

## SAvaOutlinerItemFilters::OnOutlinerLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 32 · prototype

```
void SAvaOutlinerItemFilters::OnOutlinerLoaded()
```

[Разбор связанной реализации](symbols-0844.md#sym-843882)

<a id="sym-843899"></a>

## SAvaOutlinerItemFilters::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 34 · prototype

```
void SAvaOutlinerItemFilters::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0844.md#sym-843883)

<a id="sym-843900"></a>

## SAvaOutlinerItemFilters::GetFilterStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 35 · prototype

```
FSlateColor SAvaOutlinerItemFilters::GetFilterStateColor(TSharedPtr<IAvaOutlinerItemFilter> Filter) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843884)

<a id="sym-843901"></a>

## SAvaOutlinerItemFilters::IsChecked

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 37 · prototype

```
ECheckBoxState SAvaOutlinerItemFilters::IsChecked(TSharedPtr<IAvaOutlinerItemFilter> Filter) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843885)

<a id="sym-843902"></a>

## SAvaOutlinerItemFilters::OnCheckBoxStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 38 · prototype

```
void SAvaOutlinerItemFilters::OnCheckBoxStateChanged(ECheckBoxState CheckBoxState,TSharedPtr<IAvaOutlinerItemFilter> Filter) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843886)

<a id="sym-843903"></a>

## SAvaOutlinerItemFilters::GetShowItemFiltersLerp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 40 · prototype

```
float SAvaOutlinerItemFilters::GetShowItemFiltersLerp() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843887)

<a id="sym-843904"></a>

## SAvaOutlinerItemFilters::OnShowItemFiltersChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 41 · prototype

```
void SAvaOutlinerItemFilters::OnShowItemFiltersChanged(const FAvaOutlinerView & InOutlinerView)
```

[Разбор связанной реализации](symbols-0844.md#sym-843888)

<a id="sym-843905"></a>

## SAvaOutlinerItemFilters::ToggleShowItemFilters

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 43 · prototype

```
FReply SAvaOutlinerItemFilters::ToggleShowItemFilters()
```

[Разбор связанной реализации](symbols-0844.md#sym-843889)

<a id="sym-843906"></a>

## SAvaOutlinerItemFilters::SelectAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 45 · prototype

```
FReply SAvaOutlinerItemFilters::SelectAll()
```

[Разбор связанной реализации](symbols-0844.md#sym-843890)

<a id="sym-843907"></a>

## SAvaOutlinerItemFilters::DeselectAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 46 · prototype

```
FReply SAvaOutlinerItemFilters::DeselectAll()
```

[Разбор связанной реализации](symbols-0844.md#sym-843891)

<a id="sym-843908"></a>

## SAvaOutlinerItemFilters::GetFilterItemMenuButtonToolTip

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 49 · prototype

```
FText SAvaOutlinerItemFilters::GetFilterItemMenuButtonToolTip() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843892)

<a id="sym-843909"></a>

## SAvaOutlinerItemFilters::GetFilterItemMenuButtonIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerItemFilters.h, строка 50 · prototype

```
const FSlateBrush * SAvaOutlinerItemFilters::GetFilterItemMenuButtonIcon() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843893)

<a id="sym-843910"></a>

## SAvaOutlinerTreeRow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.cpp, строка 13 · function

```
void SAvaOutlinerTreeRow::Construct(const FArguments & InArgs,const TSharedRef<FAvaOutlinerView> & InOutlinerView,const TSharedPtr<SAvaOutlinerTreeView> & InTreeView,const FAvaOutlinerItemPtr & InItem)
```

AST · строки 13–34

```
18 Записывает в OutlinerViewWeak значение InOutlinerView
19 Записывает в TreeViewWeak значение InTreeView
20 Записывает в Item значение InItem
21 Записывает в HighlightText значение InArgs._HighlightText
23 Вызывает SetColorAndOpacity(TAttribute<FLinearColor>::CreateSP(&*InOutlinerView, &FAvaOutlinerView::GetItemBrushColor, Item))
25 Вызывает SMultiColumnTableRow::Construct(FSuperRowType::FArguments() .Style(&FAvaOutlinerStyle::Get().GetWidgetStyle<FTableRowStyle>("AvaOutliner.TableViewRow")) .OnCanAcceptDrop(InOutlinerView, &FAvaOutlinerView::OnCanDrop) .OnDragDetected(InOutlinerView, &FAvaOutlinerView::OnDragDetected, Item) .OnDragEnter(InOutlinerView, &FAvaOutlinerView::OnDragEnter, Item) .OnDragLeave(InOutlinerView, &FAvaOutlinerView::OnDragLeave, Item) .OnAcceptDrop(InOutlinerView, &FAvaOutlinerView::OnDrop) .OnDrop(this, &SAvaOutlinerTreeRow::OnDefaultDrop) , InTreeView.ToSharedRef())
```

<a id="sym-843911"></a>

## SAvaOutlinerTreeRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.cpp, строка 36 · function

```
TSharedRef<SWidget> SAvaOutlinerTreeRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 36–49

```
38 Если (Item.IsValid())
40   Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
41   Вызывает check(OutlinerView.IsValid())
43   Если (const TSharedPtr<IAvaOutlinerColumn> Column = OutlinerView->GetColumns().FindRef(InColumnName))
45     Возвращает Column->ConstructRowWidget(Item.ToSharedRef(), OutlinerView.ToSharedRef(), SharedThis(this))
48 Возвращает SNullWidget::NullWidget
```

<a id="sym-843912"></a>

## SAvaOutlinerTreeRow::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.cpp, строка 51 · function

```
FReply SAvaOutlinerTreeRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–77

```
53 Объявляет — TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
55 Если (!OutlinerView.IsValid())
57   Возвращает FReply::Unhandled()
61 Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
63   Объявляет — EAvaOutlinerItemSelectionFlags Flags = EAvaOutlinerItemSelectionFlags::IncludeChildren | EAvaOutlinerItemSelectionFlags::SignalSelectionChange;
66   Если (MouseEvent.IsControlDown())
68     Обновляет Flags операцией |= с EAvaOutlinerItemSelectionFlags::AppendToCurrentSelection
71   Вызывает OutlinerView->SelectItems({Item}, Flags)
73   Возвращает FReply::Handled()
76 Возвращает SMultiColumnTableRow::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-843913"></a>

## SAvaOutlinerTreeRow::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.cpp, строка 79 · function

```
TSharedPtr<FAvaOutlinerView> SAvaOutlinerTreeRow::GetOutlinerView() const
```

Возвращает результат OutlinerViewWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает OutlinerViewWeak.Pin()
```

<a id="sym-843914"></a>

## SAvaOutlinerTreeRow::OnDefaultDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.cpp, строка 84 · function

```
FReply SAvaOutlinerTreeRow::OnDefaultDrop(const FDragDropEvent & InDragDropEvent) const
```

AST · строки 84–93

```
86 Если (TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
88   Вызывает OutlinerView->SetDragIntoTreeRoot(false)
92 Возвращает FReply::Handled()
```

<a id="sym-843915"></a>

## SAvaOutlinerTreeRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.h, строка 16 · function

```
SAvaOutlinerTreeRow::SLATE_BEGIN_ARGS(SAvaOutlinerTreeRow)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-843916"></a>

## SAvaOutlinerTreeRow::SLATE_ATTRIBUTE

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.h, строка 17 · prototype

```
SAvaOutlinerTreeRow::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-843917"></a>

## SAvaOutlinerTreeRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.h, строка 25 · prototype

```
TSharedRef<SWidget> SAvaOutlinerTreeRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0844.md#sym-843911)

<a id="sym-843918"></a>

## SAvaOutlinerTreeRow::GetHighlightText

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.h, строка 27 · function

```
TAttribute<FText> SAvaOutlinerTreeRow::GetHighlightText() const
```

AST · строки 27–27

```
27 Возвращает HighlightText
```

<a id="sym-843919"></a>

## SAvaOutlinerTreeRow::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.h, строка 29 · prototype

```
FReply SAvaOutlinerTreeRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843912)

<a id="sym-843920"></a>

## SAvaOutlinerTreeRow::GetOutlinerView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.h, строка 31 · prototype

```
TSharedPtr<FAvaOutlinerView> SAvaOutlinerTreeRow::GetOutlinerView() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843913)

<a id="sym-843921"></a>

## SAvaOutlinerTreeRow::GetStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.h, строка 33 · function

```
const FTableRowStyle * SAvaOutlinerTreeRow::GetStyle() const
```

AST · строки 33–33

```
33 Возвращает Style
```

<a id="sym-843922"></a>

## SAvaOutlinerTreeRow::OnDefaultDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeRow.h, строка 36 · prototype

```
FReply SAvaOutlinerTreeRow::OnDefaultDrop(const FDragDropEvent & InDragDropEvent) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843914)

Комментарий исходника

```
The default reply if a row did not handle AcceptDrop
```

<a id="sym-843923"></a>

## SAvaOutlinerTreeView::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 8 · function

```
void SAvaOutlinerTreeView::Construct(const FArguments & InArgs,const TSharedPtr<FAvaOutlinerView> & InOutlinerView)
```

AST · строки 8–12

```
10 Записывает в OutlinerViewWeak значение InOutlinerView
11 Вызывает STreeView::Construct(InArgs._TreeViewArgs)
```

<a id="sym-843924"></a>

## SAvaOutlinerTreeView::GetItemIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 14 · function

```
int32 SAvaOutlinerTreeView::GetItemIndex(FAvaOutlinerItemPtr Item) const
```

AST · строки 14–21

```
16 Если (SListView<FAvaOutlinerItemPtr>::HasValidItemsSource())
18   Возвращает SListView<FAvaOutlinerItemPtr>::GetItems().Find(TListTypeTraits<FAvaOutlinerItemPtr>::NullableItemTypeConvertToItemType(Item))
20 Возвращает INDEX_NONE
```

<a id="sym-843925"></a>

## SAvaOutlinerTreeView::FocusOnItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 23 · function

```
void SAvaOutlinerTreeView::FocusOnItem(const FAvaOutlinerItemPtr & InItem)
```

AST · строки 23–27

```
25 Записывает в SelectorItem значение InItem
26 Записывает в RangeSelectionStart значение InItem
```

<a id="sym-843926"></a>

## SAvaOutlinerTreeView::ScrollItemIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 29 · function

```
void SAvaOutlinerTreeView::ScrollItemIntoView(const FAvaOutlinerItemPtr & InItem)
```

Передаёт управление RequestScrollIntoView с аргументами InItem, 0. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает RequestScrollIntoView(InItem, 0)
```

<a id="sym-843927"></a>

## SAvaOutlinerTreeView::UpdateItemExpansions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 34 · function

```
void SAvaOutlinerTreeView::UpdateItemExpansions(FAvaOutlinerItemPtr InItem)
```

AST · строки 34–76

```
36 Если (InItem.IsValid())
38   Объявляет — const FSparseItemInfo* const SparseItemInfo = SparseItemInfos.Find(InItem);
40   Объявляет — bool bIsExpanded = false;
41   Объявляет — bool bHasExpandedChildren = false;
43   Если (SparseItemInfo)
45     Записывает в bIsExpanded значение SparseItemInfo->bIsExpanded
46     Записывает в bHasExpandedChildren значение SparseItemInfo->bHasExpandedChildren
50   Если (bIsExpanded || bHasExpandedChildren)
52     Завершает вызов без значения
55   Объявляет — TArray<FAvaOutlinerItemPtr> ItemsToCheck = InItem->GetChildren();
56   Цикл с условием — while (ItemsToCheck.Num() > 0)
58     Объявляет — FAvaOutlinerItemPtr ItemToCheck = ItemsToCheck.Pop();
60     Если (ItemToCheck.IsValid())
62       Если (IsItemExpanded(ItemToCheck))
64         Записывает в bHasExpandedChildren значение true
65         Выходит из ближайшего цикла или switch — break;
67       Вызывает ItemsToCheck.Append(ItemToCheck->GetChildren())
71   Если (bIsExpanded || bHasExpandedChildren)
73     Вызывает SparseItemInfos.Add(InItem, FSparseItemInfo(bIsExpanded, bHasExpandedChildren))
```

<a id="sym-843928"></a>

## SAvaOutlinerTreeView::Private_SetItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 78 · function

```
void SAvaOutlinerTreeView::Private_SetItemSelection(FAvaOutlinerItemPtr InItem,bool bShouldBeSelected,bool bWasUserDirected)
```

AST · строки 78–85

```
80 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
81 Если (OutlinerView.IsValid() && !OutlinerView->IsOutlinerLocked() && OutlinerView->CanSelectItem(InItem))
83   Вызывает STreeView::Private_SetItemSelection(InItem, bShouldBeSelected, bWasUserDirected)
```

<a id="sym-843929"></a>

## SAvaOutlinerTreeView::Private_ClearSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 87 · function

```
void SAvaOutlinerTreeView::Private_ClearSelection()
```

AST · строки 87–94

```
89 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
90 Если (OutlinerView.IsValid() && !OutlinerView->IsOutlinerLocked())
92   Вызывает STreeView::Private_ClearSelection()
```

<a id="sym-843930"></a>

## SAvaOutlinerTreeView::Private_SignalSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 96 · function

```
void SAvaOutlinerTreeView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

AST · строки 96–118

```
98 Вызывает STreeView::Private_SignalSelectionChanged(SelectInfo)
100 Объявляет — const TItemSet AddedItems = SelectedItems.Difference(PreviousSelectedItems);
101 Перебор — for (const FAvaOutlinerItemPtr& AddedItem : AddedItems)
103   Если (AddedItem.IsValid())
105     Вызывает AddedItem->OnItemSelectionChanged(true)
109 Объявляет — const TItemSet RemovedItems = PreviousSelectedItems.Difference(SelectedItems);
110 Перебор — for (const FAvaOutlinerItemPtr& RemovedItem : RemovedItems)
112   Если (RemovedItem.IsValid())
114     Вызывает RemovedItem->OnItemSelectionChanged(false)
117 Записывает в PreviousSelectedItems значение SelectedItems
```

<a id="sym-843931"></a>

## SAvaOutlinerTreeView::Private_UpdateParentHighlights

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 120 · function

```
void SAvaOutlinerTreeView::Private_UpdateParentHighlights()
```

AST · строки 120–163

```
122 Вызывает this->Private_ClearHighlightedItems()
123 Цикл — for (TItemSet::TConstIterator SelectedItemIt(this->SelectedItems); SelectedItemIt; ++SelectedItemIt)
125   Объявляет — FAvaOutlinerItemPtr SelectedItem(*SelectedItemIt);
128   Объявляет — const int32 ItemIndex = LinearizedItems.Find(SelectedItem);
129   Если (ItemIndex == INDEX_NONE)
131     Если (SelectedItem.IsValid())
133       Объявляет — FAvaOutlinerItemPtr ParentItem = SelectedItem->GetParent();
134       Цикл с условием — while (ParentItem.IsValid())
136         Если (LinearizedItems.Contains(ParentItem))
138           Вызывает this->SetItemHighlighted(ParentItem, true)
140         Записывает в ParentItem значение ParentItem->GetParent()
143     Переходит к следующей итерации — continue;
146   Если (DenseItemInfos.IsValidIndex(ItemIndex))
148     Объявляет — const FItemInfo& ItemInfo = DenseItemInfos[ItemIndex];
150     Объявляет — int32 ParentIndex = ItemInfo.ParentIndex;
152     Цикл с условием — while (ParentIndex != INDEX_NONE)
154       Объявляет — const FAvaOutlinerItemPtr& ParentItem = this->LinearizedItems[ParentIndex];
155       Вызывает this->Private_SetItemHighlighted(ParentItem, true)
157       Объявляет — const FItemInfo& ParentItemInfo = DenseItemInfos[ParentIndex];
159       Записывает в ParentIndex значение ParentItemInfo.ParentIndex
```

<a id="sym-843932"></a>

## SAvaOutlinerTreeView::OnCursorQuery

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 165 · function

```
FCursorReply SAvaOutlinerTreeView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 165–173

```
167 Если (IsRightClickScrolling() && CursorEvent.IsMouseButtonDown(EKeys::MiddleMouseButton))
170   Возвращает FCursorReply::Cursor(EMouseCursor::None)
172 Возвращает STreeView::OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-843933"></a>

## SAvaOutlinerTreeView::OnMouseMove

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 175 · function

```
FReply SAvaOutlinerTreeView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 175–226

```
177 Если (MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton) && !MouseEvent.IsTouchEvent())
180   Объявляет — FTableViewDimensions CursorDeltaDimensions(Orientation, MouseEvent.GetCursorDelta());
181   Записывает в CursorDeltaDimensions.LineAxis значение 0.f
183   Объявляет — const float ScrollByAmount = CursorDeltaDimensions.ScrollAxis / MyGeometry.Scale;
187   Обновляет AmountScrolledWhileRightMouseDown операцией += с FMath::Abs(ScrollByAmount)
191   Если (IsRightClickScrolling())
194     Если (!bIsScrollingActiveTimerRegistered)
196       Записывает в bIsScrollingActiveTimerRegistered значение true
197       Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SAvaOutlinerTreeView::UpdateInertialScroll))
200     Обновляет TickScrollDelta операцией -= с ScrollByAmount
202     Объявляет — const float AmountScrolled = this->ScrollBy(MyGeometry, -ScrollByAmount, AllowOverscroll);
204     Объявляет — FReply Reply = FReply::Handled();
208     Если (this->HasMouseCapture() == false)
210       Вызывает Reply.CaptureMouse(AsShared()).UseHighPrecisionMouseMovement(AsShared())
211       Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
212       Записывает в bShowSoftwareCursor значение true
216     Если (AmountScrolled != 0)
218       Обновляет SoftwareCursorPosition операцией += с CursorDeltaDimensions.ToVector2D()
221     Возвращает Reply
225 Возвращает STreeView::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-843934"></a>

## SAvaOutlinerTreeView::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 228 · function

```
FReply SAvaOutlinerTreeView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 228–253

```
230 Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
232   Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
233   Записывает в AmountScrolledWhileRightMouseDown значение 0
234   Записывает в bShowSoftwareCursor значение false
237   Если (HasMouseCapture())
239     Объявляет — const FSlateRect ListScreenSpaceRect = MyGeometry.GetLayoutBoundingRect();
240     Объявляет — const FVector2D CursorPosition = MyGeometry.LocalToAbsolute(SoftwareCursorPosition);
242     Объявляет — const FIntPoint BestPositionInList( FMath::RoundToInt(FMath::Clamp(CursorPosition.X, ListScreenSpaceRect.Left, ListScreenSpaceRect.Right)), FMath::RoundToInt(FMath::Clamp(CursorPosition.Y, ListScreenSpaceRect.Top, ListScreenSpaceRect.Bottom)) );
247     Вызывает Reply.SetMousePos(BestPositionInList)
250   Возвращает Reply
252 Возвращает STreeView::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-843935"></a>

## SAvaOutlinerTreeView::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.cpp, строка 255 · function

```
FReply SAvaOutlinerTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 255–268

```
257 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
259   Вызывает OutlinerView->UpdateRecentOutlinerViews()
261   Объявляет — TSharedPtr<FUICommandList> CommandList = OutlinerView->GetViewCommandList();
262   Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
264     Возвращает FReply::Handled()
267 Возвращает STreeView::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-843936"></a>

## SAvaOutlinerTreeView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 13 · function

```
SAvaOutlinerTreeView::SLATE_BEGIN_ARGS(SAvaOutlinerTreeView)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-843937"></a>

## SAvaOutlinerTreeView::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 14 · prototype

```
SAvaOutlinerTreeView::SLATE_ARGUMENT(STreeView<FAvaOutlinerItemPtr>::FArguments,TreeViewArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-843938"></a>

## SAvaOutlinerTreeView::GetItemIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 19 · prototype

```
int32 SAvaOutlinerTreeView::GetItemIndex(FAvaOutlinerItemPtr Item) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843924)

<a id="sym-843939"></a>

## SAvaOutlinerTreeView::FocusOnItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 21 · prototype

```
void SAvaOutlinerTreeView::FocusOnItem(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843925)

<a id="sym-843940"></a>

## SAvaOutlinerTreeView::ScrollItemIntoView

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 23 · prototype

```
void SAvaOutlinerTreeView::ScrollItemIntoView(const FAvaOutlinerItemPtr & InItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843926)

<a id="sym-843941"></a>

## SAvaOutlinerTreeView::UpdateItemExpansions

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 25 · prototype

```
void SAvaOutlinerTreeView::UpdateItemExpansions(FAvaOutlinerItemPtr InItem)
```

[Разбор связанной реализации](symbols-0844.md#sym-843927)

<a id="sym-843942"></a>

## SAvaOutlinerTreeView::Private_UpdateParentHighlights

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 28 · prototype

```
void SAvaOutlinerTreeView::Private_UpdateParentHighlights()
```

[Разбор связанной реализации](symbols-0844.md#sym-843931)

Комментарий исходника

```
~ Begin STreeView
```

<a id="sym-843943"></a>

## SAvaOutlinerTreeView::Private_SetItemSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 32 · prototype

```
void SAvaOutlinerTreeView::Private_SetItemSelection(FAvaOutlinerItemPtr InItem,bool bShouldBeSelected,bool bWasUserDirected=false)
```

[Разбор связанной реализации](symbols-0844.md#sym-843928)

Комментарий исходника

```
~ Begin ITypedTableView
```

<a id="sym-843944"></a>

## SAvaOutlinerTreeView::Private_SignalSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 33 · prototype

```
void SAvaOutlinerTreeView::Private_SignalSelectionChanged(ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0844.md#sym-843930)

<a id="sym-843945"></a>

## SAvaOutlinerTreeView::Private_ClearSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 34 · prototype

```
void SAvaOutlinerTreeView::Private_ClearSelection()
```

[Разбор связанной реализации](symbols-0844.md#sym-843929)

<a id="sym-843946"></a>

## SAvaOutlinerTreeView::OnCursorQuery

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 38 · prototype

```
FCursorReply SAvaOutlinerTreeView::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843932)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-843947"></a>

## SAvaOutlinerTreeView::OnMouseMove

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 39 · prototype

```
FReply SAvaOutlinerTreeView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843933)

<a id="sym-843948"></a>

## SAvaOutlinerTreeView::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 40 · prototype

```
FReply SAvaOutlinerTreeView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843934)

<a id="sym-843949"></a>

## SAvaOutlinerTreeView::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/SAvaOutlinerTreeView.h, строка 41 · prototype

```
FReply SAvaOutlinerTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0844.md#sym-843935)

<a id="sym-843950"></a>

## UE::AvaOutliner::Private::FStyleUtils::GetSlimToolBarStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/Styling/AvaOutlinerStyleUtils.cpp, строка 12 · function

```
const FToolBarStyle & UE::AvaOutliner::Private::FStyleUtils::GetSlimToolBarStyle()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static const FToolBarStyle& SlimToolBarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(TEXT("SlimToolBar"));
15 Возвращает SlimToolBarStyle
```

<a id="sym-843951"></a>

## UE::AvaOutliner::Private::FStyleUtils::GetBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/Styling/AvaOutlinerStyleUtils.cpp, строка 18 · function

```
const FSlateBrush & UE::AvaOutliner::Private::FStyleUtils::GetBrush(EStyleType InStyleType,bool bIsSelected)
```

Границы Ctags · строки 18–39

```
20 Объявляет — const FCheckBoxStyle& Style = GetSlimToolBarStyle().ToggleButton;
22 Выбор ветви — switch (InStyleType)
24   Ветка EStyleType::Normal
25     Возвращает bIsSelected ? Style.CheckedImage : Style.UncheckedImage
27   Ветка EStyleType::Hovered
28     Возвращает bIsSelected ? Style.CheckedHoveredImage : Style.UncheckedHoveredImage
30   Ветка EStyleType::Pressed
31     Возвращает bIsSelected ? Style.CheckedPressedImage : Style.UncheckedPressedImage
33   Ветка default
34     Выходит из ближайшего цикла или switch — break;
37 Объявляет — static const FSlateNoResource NullBrush;
38 Возвращает NullBrush
```

<a id="sym-843952"></a>

## UE::AvaOutliner::Private::FStyleUtils::GetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/Styling/AvaOutlinerStyleUtils.cpp, строка 41 · function

```
FSlateColor UE::AvaOutliner::Private::FStyleUtils::GetColor(EStyleType InStyleType,bool bIsSelected)
```

AST · строки 41–44

```
43 Возвращает GetBrush(InStyleType, bIsSelected).TintColor
```

<a id="sym-843953"></a>

## UE::AvaOutliner::Private::FStyleUtils::GetColorBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/Styling/AvaOutlinerStyleUtils.cpp, строка 46 · function

```
FSlateColorBrush UE::AvaOutliner::Private::FStyleUtils::GetColorBrush(EStyleType InStyleType,bool bIsSelected)
```

AST · строки 46–49

```
48 Возвращает FSlateColorBrush(GetColor(InStyleType, bIsSelected))
```

<a id="sym-843954"></a>

## UE::AvaOutliner::Private::FStyleUtils::GetSlimToolBarStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/Styling/AvaOutlinerStyleUtils.h, строка 23 · prototype

```
const FToolBarStyle & UE::AvaOutliner::Private::FStyleUtils::GetSlimToolBarStyle()
```

[Разбор связанной реализации](symbols-0844.md#sym-843950)

<a id="sym-843955"></a>

## UE::AvaOutliner::Private::FStyleUtils::GetBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/Styling/AvaOutlinerStyleUtils.h, строка 25 · prototype

```
const FSlateBrush & UE::AvaOutliner::Private::FStyleUtils::GetBrush(EStyleType InStyleType,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0844.md#sym-843951)

<a id="sym-843956"></a>

## UE::AvaOutliner::Private::FStyleUtils::GetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/Styling/AvaOutlinerStyleUtils.h, строка 27 · prototype

```
FSlateColor UE::AvaOutliner::Private::FStyleUtils::GetColor(EStyleType InStyleType,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0844.md#sym-843952)

<a id="sym-843957"></a>

## UE::AvaOutliner::Private::FStyleUtils::GetColorBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Slate/Styling/AvaOutlinerStyleUtils.h, строка 29 · prototype

```
FSlateColorBrush UE::AvaOutliner::Private::FStyleUtils::GetColorBrush(EStyleType InStyleType,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0844.md#sym-843953)

<a id="sym-843958"></a>

## FAvaOutlinerStats::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/AvaOutlinerStats.cpp, строка 6 · function

```
void FAvaOutlinerStats::Tick(FAvaOutlinerView & InOutlinerView)
```

AST · строки 6–24

```
8 Если (DirtyStatTypes.Num() > 0)
11   Если (DirtyStatTypes.Contains(EAvaOutlinerStatCountType::SelectedItemCount))
13     Вызывает SetStatCount(EAvaOutlinerStatCountType::SelectedItemCount, InOutlinerView.GetViewSelectedItemCount())
17   Если (DirtyStatTypes.Contains(EAvaOutlinerStatCountType::VisibleItemCount))
19     Вызывает SetStatCount(EAvaOutlinerStatCountType::VisibleItemCount, InOutlinerView.CalculateVisibleItemCount())
22   Вызывает DirtyStatTypes.Reset()
```

<a id="sym-843959"></a>

## FAvaOutlinerStats::MarkCountTypeDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/AvaOutlinerStats.cpp, строка 26 · function

```
void FAvaOutlinerStats::MarkCountTypeDirty(EAvaOutlinerStatCountType CountType)
```

Передаёт управление DirtyStatTypes.Add с аргументами CountType. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает DirtyStatTypes.Add(CountType)
```

<a id="sym-843960"></a>

## FAvaOutlinerStats::SetStatCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/AvaOutlinerStats.cpp, строка 31 · function

```
void FAvaOutlinerStats::SetStatCount(EAvaOutlinerStatCountType CountType,int32 Count)
```

Передаёт управление StatCount.Add с аргументами CountType, Count. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает StatCount.Add(CountType, Count)
```

<a id="sym-843961"></a>

## FAvaOutlinerStats::GetStatCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/AvaOutlinerStats.cpp, строка 36 · function

```
int32 FAvaOutlinerStats::GetStatCount(EAvaOutlinerStatCountType CountType) const
```

AST · строки 36–43

```
38 Если (const int32* const Count = StatCount.Find(CountType))
40   Возвращает *Count
42 Возвращает 0
```

<a id="sym-843962"></a>

## FAvaOutlinerStats::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/AvaOutlinerStats.h, строка 27 · prototype

```
void FAvaOutlinerStats::Tick(FAvaOutlinerView & InOutlinerView)
```

[Разбор связанной реализации](symbols-0844.md#sym-843958)

Комментарий исходника

```
Updates to check whether a given stat type is dirty.
Even though this is Ticked every frame it will only do work for the dirty stats
```

<a id="sym-843963"></a>

## FAvaOutlinerStats::MarkCountTypeDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/AvaOutlinerStats.h, строка 30 · prototype

```
void FAvaOutlinerStats::MarkCountTypeDirty(EAvaOutlinerStatCountType CountType)
```

[Разбор связанной реализации](symbols-0844.md#sym-843959)

Комментарий исходника

```
Dirties a given count type
```

<a id="sym-843964"></a>

## FAvaOutlinerStats::SetStatCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/AvaOutlinerStats.h, строка 33 · prototype

```
void FAvaOutlinerStats::SetStatCount(EAvaOutlinerStatCountType CountType,int32 Count)
```

[Разбор связанной реализации](symbols-0844.md#sym-843960)

Комментарий исходника

```
Sets the count for a given countable stat type
```

<a id="sym-843965"></a>

## FAvaOutlinerStats::GetStatCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/AvaOutlinerStats.h, строка 36 · prototype

```
int32 FAvaOutlinerStats::GetStatCount(EAvaOutlinerStatCountType CountType) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843961)

Комментарий исходника

```
Gets the count for a given countable stat type
```

<a id="sym-843966"></a>

## SAvaOutlinerStats::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.cpp, строка 13 · function

```
void SAvaOutlinerStats::Construct(const FArguments & InArgs,const TSharedRef<FAvaOutlinerView> & InOutlinerView)
```

AST · строки 13–114

```
15 Записывает в OutlinerViewWeak значение InOutlinerView
16 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
18 Объявляет — auto AddStatBlock = [&HorizontalBox, this](const FText& Title, EAvaOutlinerStatCountType CountType) { HorizontalBox->AddSlot() .AutoWidth() .Padding(3.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(STextBlock) .Text(this, &SAvaOutlinerStats::GetStatsCount, CountType) .Justification(ETextJustify::Center) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) [ SNew(STextBlock) .Text(Title) .Justification(ETextJustify::Left) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(1.f) ] ]; };
54 Вызывает AddStatBlock(LOCTEXT("VisibleItemCount", "Visible Items") , EAvaOutlinerStatCountType::VisibleItemCount)
57 Вызывает AddStatBlock(LOCTEXT("SelectedItemCount", "Selected Items") , EAvaOutlinerStatCountType::SelectedItemCount)
60 Операция — HorizontalBox->AddSlot() .FillWidth(1.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .Padding(0.f, 0.f, 2.f, 0.f) [ SNew(SHorizontalBox) .Visibility(this, &SAvaOutlinerStats::GetSelectionNavigationVisibility) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SButton) .Text(LOCTEXT("Previous", "Previous")) .ButtonStyle(FAppStyle::Get(), "RoundButton") .VAlign(VAlign_Center) .ContentPadding(0.f) .OnClicked(this, &SAvaOutlinerStats::ScrollToPreviousSelection) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.f, 0.f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(1.f) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SButton) .Text(LOCTEXT("Next", "Next")) .ButtonStyle(FAppStyle::Get(), "RoundButton") .VAlign(VAlign_Center) .ContentPadding(0.f) .OnClicked(this, &SAvaOutlinerStats::ScrollToNextSelection) ] ]
103 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(2.f) [ HorizontalBox ] ]
```

<a id="sym-843967"></a>

## SAvaOutlinerStats::Construct::__anona3b6f0360102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.cpp, строка 19 · function

```
SAvaOutlinerStats::Construct::__anona3b6f0360102(const FText& Title, EAvaOutlinerStatCountType CountType)
```

Лямбда AST · строки 19–52

```
18 Захват лямбды — [&HorizontalBox, this]
20 Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(3.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(STextBlock) .Text(this, &SAvaOutlinerStats::GetStatsCount, CountType) .Justification(ETextJustify::Center) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) [ SNew(STextBlock) .Text(Title) .Justification(ETextJustify::Left) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(1.f) ] ]
```

<a id="sym-843968"></a>

## SAvaOutlinerStats::GetStatsCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.cpp, строка 116 · function

```
FText SAvaOutlinerStats::GetStatsCount(EAvaOutlinerStatCountType CountType) const
```

AST · строки 116–123

```
118 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
120   Возвращает FText::AsNumber(OutlinerView->GetOutlinerStats()->GetStatCount(CountType))
122 Возвращает FText::AsNumber(0)
```

<a id="sym-843969"></a>

## SAvaOutlinerStats::ScrollToPreviousSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.cpp, строка 125 · function

```
FReply SAvaOutlinerStats::ScrollToPreviousSelection() const
```

AST · строки 125–133

```
127 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
129   Вызывает OutlinerView->ScrollPrevIntoView()
130   Возвращает FReply::Handled()
132 Возвращает FReply::Unhandled()
```

<a id="sym-843970"></a>

## SAvaOutlinerStats::ScrollToNextSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.cpp, строка 135 · function

```
FReply SAvaOutlinerStats::ScrollToNextSelection() const
```

AST · строки 135–143

```
137 Если (const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin())
139   Вызывает OutlinerView->ScrollNextIntoView()
140   Возвращает FReply::Handled()
142 Возвращает FReply::Unhandled()
```

<a id="sym-843971"></a>

## SAvaOutlinerStats::GetSelectionNavigationVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.cpp, строка 145 · function

```
EVisibility SAvaOutlinerStats::GetSelectionNavigationVisibility() const
```

AST · строки 145–153

```
147 Объявляет — const TSharedPtr<FAvaOutlinerView> OutlinerView = OutlinerViewWeak.Pin();
148 Если (OutlinerView.IsValid() && OutlinerView->GetViewSelectedItemCount() > 0)
150   Возвращает EVisibility::SelfHitTestInvisible
152 Возвращает EVisibility::Hidden
```

<a id="sym-843972"></a>

## SAvaOutlinerStats::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.h, строка 13 · function

```
SAvaOutlinerStats::SLATE_BEGIN_ARGS(SAvaOutlinerStats)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-843973"></a>

## SAvaOutlinerStats::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.h, строка 14 · prototype

```
SAvaOutlinerStats::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-843974"></a>

## SAvaOutlinerStats::GetStatsCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.h, строка 18 · prototype

```
FText SAvaOutlinerStats::GetStatsCount(EAvaOutlinerStatCountType CountType) const
```

[Разбор связанной реализации](symbols-0844.md#sym-843968)

<a id="sym-843975"></a>

## SAvaOutlinerStats::ScrollToPreviousSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.h, строка 20 · prototype

```
FReply SAvaOutlinerStats::ScrollToPreviousSelection() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843969)

<a id="sym-843976"></a>

## SAvaOutlinerStats::ScrollToNextSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.h, строка 22 · prototype

```
FReply SAvaOutlinerStats::ScrollToNextSelection() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843970)

<a id="sym-843977"></a>

## SAvaOutlinerStats::GetSelectionNavigationVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Stats/Slate/SAvaOutlinerStats.h, строка 24 · prototype

```
EVisibility SAvaOutlinerStats::GetSelectionNavigationVisibility() const
```

[Разбор связанной реализации](symbols-0844.md#sym-843971)

<a id="sym-843978"></a>

## When

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutliner.spec.cpp, строка 25 · function

```
void When(const FString & InDescription,TFunction<void ()> && DoWork)
```

AST · строки 25–28

```
27 Вызывает Describe("When " + InDescription, MoveTemp(DoWork))
```

<a id="sym-843979"></a>

## When

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutliner.spec.cpp, строка 30 · function

```
void When(EWhenType InWhenType,TFunction<void ()> && DoWork)
```

AST · строки 30–57

```
32 Выбор ветви — switch (InWhenType)
34   Ветка EWhenType::NoItemsSelected
35     Вызывает When("no items are selected", MoveTemp(DoWork))
36     Выходит из ближайшего цикла или switch — break;
38   Ветка EWhenType::ItemsSelected
39     Вызывает When("multiple items are selected", [this, DoWork = MoveTemp(DoWork)]() { BeforeEach([this]() { const bool bAllValid = !TestItems.ContainsByPredicate([](const FAvaOutlinerItemPtr& Item) { return !Item.IsValid(); }); if (TestItems.Num() > 0 && bAllValid) { OutlinerView->SelectItems(TestItems); } }); DoWork(); })
55     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-843980"></a>

## When::__anoncd12a4290102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutliner.spec.cpp, строка 40 · function

```
When::__anoncd12a4290102()
```

Лямбда AST · строки 40–54

```
39 Захват лямбды — [this, DoWork = MoveTemp(DoWork)]
41 Вызывает BeforeEach([this]() { const bool bAllValid = !TestItems.ContainsByPredicate([](const FAvaOutlinerItemPtr& Item) { return !Item.IsValid(); }); if (TestItems.Num() > 0 && bAllValid) { OutlinerView->SelectItems(TestItems); } })
53 Вызывает DoWork()
```

<a id="sym-843981"></a>

## When::__anoncd12a4290102::__anoncd12a4290202

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutliner.spec.cpp, строка 42 · function

```
When::__anoncd12a4290102::__anoncd12a4290202()
```

Лямбда AST · строки 42–52

```
41 Захват лямбды — [this]
43 Объявляет — const bool bAllValid = !TestItems.ContainsByPredicate([](const FAvaOutlinerItemPtr& Item) { return !Item.IsValid(); });
48 Если (TestItems.Num() > 0 && bAllValid)
50   Вызывает OutlinerView->SelectItems(TestItems)
```

<a id="sym-843982"></a>

## When::__anoncd12a4290102::__anoncd12a4290202::__anoncd12a4290302

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutliner.spec.cpp, строка 44 · function

```
When::__anoncd12a4290102::__anoncd12a4290202::__anoncd12a4290302(const FAvaOutlinerItemPtr& Item)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — []
45 Возвращает !Item.IsValid()
```

<a id="sym-843983"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutliner.spec.cpp, строка 64 · function

```
END_DEFINE_SPEC(FAvaOutlinerSpec)
```

Границы Ctags · строки 64–323

```
68 Вызывает BeforeEach([this]() { TestItems.Reset(); OutlinerView.Reset(); Outliner.Reset(); OutlinerProvider.Reset(); OutlinerProvider = MakeShared<UE::AvaOutliner::Private::FAvaOutlinerProviderTest>(); constexpr int32 OutlinerViewId = 0; Outliner = OutlinerProvider->GetOutliner(); check(Outliner.IsValid()); Outliner->RegisterOutlinerView(OutlinerViewId); Outliner->Refresh(); OutlinerView = Outliner->GetMostRecentOutlinerView(); check(OutlinerView.IsValid()); const TArray<UObject*> TestObjects = { OutlinerProvider->GetDirectionalLight(), OutlinerProvider->GetFloor(), OutlinerProvider->GetSkySphere() }; TestItems = OutlinerProvider->GetOutlinerItems(TestObjects); })
96 Ветка препроцессора — #if 0 // DISABLED: Flaky in CI — temporarily disable
97   Вызывает Describe("Spawning an Actor", [this]() { BeforeEach([this]() { OutlinerProvider->TestSpawnActor(); Outliner->Refresh(); }); It("should register an item for the actor", [this]() { const FAvaOutlinerItemPtr Item = Outliner->FindItem(OutlinerProvider->GetTestSpawnActor()); TestNotNull(TEXT("Item found for the actor"), Item.Get()); const TSharedPtr<FAvaOutlinerActor> ActorItem = StaticCastSharedPtr<FAvaOutlinerActor>(Item); TestNotNull(TEXT("Item cast to FAvaOutlinerActor is valid"), ActorItem.Get()); const AActor* Actor = ActorItem->GetActor(); TestTrue(TEXT("Actor item matches the spawned actor"), Actor == OutlinerProvider->GetTestSpawnActor()); }); })
119 Ветка препроцессора — #if 0 // DISABLED: Flaky in CI — temporarily disable
120   Вызывает Describe("Duplicating Selected Items", [this]() { When(EWhenType::NoItemsSelected, [this]() { It("should keep the outliner with no selections", [this]() { OutlinerView->DuplicateSelected(); Outliner->Refresh(); TestEqual(TEXT("Selected Item count is 0"), Outliner->GetSelectedItemCount(), 0); }); }); When(EWhenType::ItemsSelected, [this]() { Describe("When selected objects have duplicated", [this]() { BeforeEach([this]() { OutlinerView->DuplicateSelected(); }); It("should have a matching pending item action count", [this]() { TestEqual(TEXT("Number of items enqueued match the requested number"), Outliner->GetPendingItemActionCount(), TestItems.Num()); }); Describe("When outliner has refreshed", [this]() { BeforeEach([this]() { Outliner->Refresh(); }); It("should have a matching selected item count", [this]() { TestEqual(TEXT("The template item count and the number of copies match"), Outliner->GetSelectedItemCount(), TestItems.Num()); }); It("should have the duplicate copies selected instead of the template", [this]() { const TArray<FAvaOutlinerItemPtr> DuplicateItems = Outliner->GetSelectedItems(); TestFalse(TEXT("The newly selected item count is not zero"), DuplicateItems.IsEmpty()); constexpr int32 Index = 0; FAvaOutliner::SortItems(TestItems); if (DuplicateItems.IsValidIndex(Index) && TestItems.IsValidIndex(Index) && DuplicateItems[Index].IsValid() && TestItems[Index].IsValid()) { TestNotEqual(TEXT("The newly selected items are different from the old selected items"), DuplicateItems[Index], TestItems[Index]); } }); It("should have each duplicate item right below its respective template item", [this]() { constexpr int32 Index = 0; FAvaOutliner::SortItems(TestItems); if (TestItems.IsValidIndex(Index) && TestItems[Index].IsValid()) { const FAvaOutlinerItemPtr TemplateItem = TestItems[Index]; const TArray<FAvaOutlinerItemPtr> SelectedItems = Outliner->GetSelectedItems(); if (SelectedItems.IsValidIndex(Index) && SelectedItems[Index].IsValid()) { const FAvaOutlinerItemPtr DuplicateItem = SelectedItems[Index]; TestEqual(TEXT("The template item and duplicate item share the same parent item"), TemplateItem->GetParent(), DuplicateItem->GetParent()); const FAvaOutlinerItemPtr ParentItem = TemplateItem->GetParent(); if (ParentItem.IsValid()) { const int32 TemplateIdx = ParentItem->GetChildIndex(TemplateItem); const int32 DuplicateIdx = ParentItem->GetChildIndex(DuplicateItem); TestEqual(TEXT("The duplicate item is right below template item"), TemplateIdx + 1, DuplicateIdx); } } } }); }); }); }); })
217 Ветка препроцессора — #if 0 // DISABLED: Flaky in CI — temporarily disable
218   Вызывает Describe("Grouping Selected Items", [this]() { When("grouping with null", [this]() { When(EWhenType::NoItemsSelected, [this]() { It("should keep the outliner with no selections", [this]() { Outliner->GroupSelection(nullptr); Outliner->Refresh(); TestEqual(TEXT("Selected Item count is 0"), Outliner->GetSelectedItemCount(), 0); }); }); When(EWhenType::ItemsSelected, [this]() { It("should keep the outliner with the same selected items", [this]() { const TArray<FAvaOutlinerItemPtr> PrevItems = Outliner->GetSelectedItems(); Outliner->GroupSelection(nullptr); Outliner->Refresh(); const TArray<FAvaOutlinerItemPtr> CurrItems = Outliner->GetSelectedItems(); TestEqual(TEXT("Selected Item count remains the same"), PrevItems.Num(), CurrItems.Num()); if (PrevItems.Num() > 0 && CurrItems.Num() > 0 && PrevItems[0].IsValid() && CurrItems[0].IsValid()) { TestEqual(TEXT("Selected Items remain the same"), PrevItems[0], CurrItems[0]); } }); }); }); When("grouping with an already existing actor", [this]() { When(EWhenType::NoItemsSelected, [this]() { BeforeEach([this]() { AActor* GroupActor = OutlinerProvider->GetVolumeActor(); TestNotNull(TEXT("Grouping actor exists"), GroupActor); Outliner->GroupSelection(GroupActor); Outliner->Refresh(); }); It("should keep the outliner with no selections", [this]() { TestEqual(TEXT("Selected item count is zero"), Outliner->GetSelectedItemCount(), 0); }); }); When(EWhenType::ItemsSelected, [this]() { BeforeEach([this]() { AActor* GroupActor = OutlinerProvider->GetVolumeActor(); TestNotNull(TEXT("Grouping actor exists"), GroupActor); Outliner->GroupSelection(GroupActor); Outliner->Refresh(); }); It("should keep the outliner with the selected items", [this]() { const TArray<FAvaOutlinerItemPtr> Selected = Outliner->GetSelectedItems(); TestEqual(TEXT("Selected item count is consistent"), Selected.Num(), TestItems.Num()); if (Selected.Num() > 0 && TestItems.Num() > 0 && Selected[0].IsValid() && TestItems[0].IsValid()) { TestEqual(TEXT("The selected items are consistent"), TestItems[0], Selected[0]); } }); It("should have placed the selected items under the grouping actor", [this]() { const AActor* GroupActor = OutlinerProvider->GetVolumeActor(); const FAvaOutlinerItemPtr GroupItem = Outliner->FindItem(GroupActor); TestNotNull(TEXT("Grouping item exists in outliner"), GroupItem.Get()); if (TestItems.Num() > 0 && TestItems[0].IsValid()) { const int32 ChildIdx = GroupItem->GetChildIndex(TestItems[0]); TestTrue(TEXT("The selected items are under the grouping item"), ChildIdx != INDEX_NONE); } }); }); }); })
314 Вызывает AfterEach([this]() { TestItems.Reset(); OutlinerView.Reset(); Outliner.Reset(); OutlinerProvider.Reset(); CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS); })
```

<a id="sym-843984"></a>

## END_DEFINE_SPEC::__anoncd12a4290402

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutliner.spec.cpp, строка 69 · function

```
END_DEFINE_SPEC::__anoncd12a4290402()
```

Лямбда AST · строки 69–94

```
68 Захват лямбды — [this]
70 Вызывает TestItems.Reset()
71 Вызывает OutlinerView.Reset()
72 Вызывает Outliner.Reset()
73 Вызывает OutlinerProvider.Reset()
75 Записывает в OutlinerProvider значение MakeShared<UE::AvaOutliner::Private::FAvaOutlinerProviderTest>()
77 Объявляет — constexpr int32 OutlinerViewId = 0;
78 Записывает в Outliner значение OutlinerProvider->GetOutliner()
79 Вызывает check(Outliner.IsValid())
81 Вызывает Outliner->RegisterOutlinerView(OutlinerViewId)
82 Вызывает Outliner->Refresh()
84 Записывает в OutlinerView значение Outliner->GetMostRecentOutlinerView()
85 Вызывает check(OutlinerView.IsValid())
87 Объявляет — const TArray<UObject*> TestObjects = { OutlinerProvider->GetDirectionalLight(), OutlinerProvider->GetFloor(), OutlinerProvider->GetSkySphere() };
93 Записывает в TestItems значение OutlinerProvider->GetOutlinerItems(TestObjects)
```

<a id="sym-843985"></a>

## END_DEFINE_SPEC::__anoncd12a4290502

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutliner.spec.cpp, строка 315 · function

```
END_DEFINE_SPEC::__anoncd12a4290502()
```

Лямбда AST · строки 315–322

```
314 Захват лямбды — [this]
316 Вызывает TestItems.Reset()
317 Вызывает OutlinerView.Reset()
318 Вызывает Outliner.Reset()
319 Вызывает OutlinerProvider.Reset()
321 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-843986"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 19 · function

```
void UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Init(UWorld * InWorld)
```

Границы Ctags · строки 19–40

```
21 Записывает в World значение InWorld
23 Записывает в SelectedElements значение NewObject<UTypedElementSelectionSet>(GetTransientPackage(), NAME_None, RF_Transactional)
24 Вызывает check(SelectedElements)
26 Записывает в ActorSelection значение USelection::CreateActorSelection(GetTransientPackage(), NAME_None, RF_Transactional)
27 Вызывает check(ActorSelection)
28 Вызывает ActorSelection->SetElementSelectionSet(SelectedElements)
29 Вызывает ActorSelection->AddToRoot()
31 Записывает в ComponentSelection значение USelection::CreateComponentSelection(GetTransientPackage(), NAME_None, RF_Transactional)
32 Вызывает check(ComponentSelection)
33 Вызывает ComponentSelection->SetElementSelectionSet(SelectedElements)
34 Вызывает ComponentSelection->AddToRoot()
36 Записывает в ObjectSelection значение USelection::CreateObjectSelection(GetTransientPackage(), NAME_None, RF_Transactional)
37 Вызывает check(ObjectSelection)
38 Вызывает ObjectSelection->SetElementSelectionSet(NewObject<UTypedElementSelectionSet>(ObjectSelection, NAME_None, RF_Transactional))
39 Вызывает ObjectSelection->AddToRoot()
```

<a id="sym-843987"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 42 · function

```
void UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Cleanup()
```

Границы Ctags · строки 42–79

```
44 Если (!UObjectInitialized())
46   Завершает вызов без значения
49 Объявляет — auto CleanupSelection = [](USelection*& InSelection) { if (!InSelection) { return; } if (!InSelection->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed)) { if (UTypedElementSelectionSet* const SelectionSet = InSelection->GetElementSelectionSet()) { SelectionSet->ClearSelection(FTypedElementSelectionOptions()); } } InSelection->RemoveFromRoot(); InSelection = nullptr; };
68 Вызывает CleanupSelection(ActorSelection)
69 Вызывает CleanupSelection(ComponentSelection)
70 Вызывает CleanupSelection(ObjectSelection)
72 Если (SelectedElements)
74   Вызывает SelectedElements->RemoveFromRoot()
75   Записывает в SelectedElements значение nullptr
78 Записывает в World значение nullptr
```

<a id="sym-843988"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Cleanup::__anon883787a10102

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 50 · function

```
UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::Cleanup::__anon883787a10102(USelection*& InSelection)
```

Лямбда AST · строки 50–66

```
49 Захват лямбды — []
51 Если (!InSelection)
53   Завершает вызов без значения
56 Если (!InSelection->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
58   Если (UTypedElementSelectionSet* const SelectionSet = InSelection->GetElementSelectionSet())
60     Вызывает SelectionSet->ClearSelection(FTypedElementSelectionOptions())
64 Вызывает InSelection->RemoveFromRoot()
65 Записывает в InSelection значение nullptr
```

<a id="sym-843989"></a>

## UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::~FAvaOutlinerEditorModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 81 · function

```
UE::AvaOutliner::Private::FAvaOutlinerEditorModeTools::~FAvaOutlinerEditorModeTools()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 81–84

```
83 Вызывает Cleanup()
```

<a id="sym-843990"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::FAvaOutlinerProviderTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 86 · function

```
UE::AvaOutliner::Private::FAvaOutlinerProviderTest::FAvaOutlinerProviderTest()
```

Границы Ctags · строки 86–103

```
90 Объявляет — constexpr EWorldType::Type WorldType = EWorldType::Editor;
91 Записывает в World значение UWorld::CreateWorld(WorldType, false, FName(TEXT("MotionDesignOutlinerTestWorld")))
93 Объявляет — UPackage* const Package = World->GetPackage();
94 Вызывает Package->SetFlags(RF_Transient | RF_Public)
95 Вызывает Package->AddToRoot()
97 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(WorldType);
98 Вызывает WorldContext.SetCurrentWorld(World)
100 Вызывает ModeTools->Init(World)
102 Вызывает FillWorld()
```

<a id="sym-843991"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::~FAvaOutlinerProviderTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 105 · function

```
UE::AvaOutliner::Private::FAvaOutlinerProviderTest::~FAvaOutlinerProviderTest()
```

Передаёт управление CleanupWorld без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 105–108

```
107 Вызывает CleanupWorld()
```

<a id="sym-843992"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::FillWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 110 · function

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::FillWorld()
```

Границы Ctags · строки 110–210

```
112 Если (!World)
114   Завершает вызов без значения
119 Записывает в VolumeActor значение World->SpawnActorDeferred<AVolume>(ATriggerVolume::StaticClass() , FTransform::Identity , nullptr , nullptr , ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
124 Вызывает VolumeActor->FinishSpawning(FTransform::Identity, true)
129 Записывает в DirectionalLight значение World->SpawnActorDeferred<ADirectionalLight>(ADirectionalLight::StaticClass() , FTransform::Identity , nullptr , nullptr , ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
134 Вызывает DirectionalLight->FinishSpawning(FTransform::Identity, true)
139 Записывает в SkyLight значение World->SpawnActorDeferred<ASkyLight>(ASkyLight::StaticClass() , FTransform::Identity , nullptr , nullptr , ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
145 Объявляет — USkyLightComponent* const SkyLightComponent = SkyLight->GetLightComponent();
146 Записывает в SkyLightComponent->bLowerHemisphereIsBlack значение false
147 Записывает в SkyLightComponent->Mobility значение EComponentMobility::Movable
149 Вызывает SkyLight->FinishSpawning(FTransform::Identity)
154 Объявляет — const FTransform SphereTransform(FRotator(0, 0, 0), FVector(0, 0, 0), FVector(2000));
156 Записывает в SkySphere значение World->SpawnActorDeferred<AStaticMeshActor>(AStaticMeshActor::StaticClass() , SphereTransform , nullptr , nullptr , ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
164 Объявляет — UStaticMesh* const SkySphereMesh = LoadObject<UStaticMesh>(nullptr , TEXT("/Engine/EditorMeshes/AssetViewer/Sphere_inversenormals.Sphere_inversenormals"));
167 Вызывает check(SkySphereMesh)
169 Объявляет — UStaticMeshComponent* const MeshComponent = SkySphere->GetStaticMeshComponent();
170 Вызывает check(MeshComponent)
171 Вызывает MeshComponent->SetStaticMesh(SkySphereMesh)
172 Вызывает MeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
174 Вызывает SkySphere->FinishSpawning(SphereTransform, true)
179 Записывает в PostProcessVolume значение World->SpawnActorDeferred<APostProcessVolume>(APostProcessVolume::StaticClass() , FTransform::Identity , nullptr , nullptr , ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
185 Записывает в PostProcessVolume->BlendWeight значение 1.f
186 Записывает в PostProcessVolume->bUnbound значение true
187 Вызывает PostProcessVolume->FinishSpawning(FTransform::Identity, true)
192 Записывает в Floor значение World->SpawnActorDeferred<AStaticMeshActor>(AStaticMeshActor::StaticClass() , FTransform::Identity , nullptr , nullptr , ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
200 Объявляет — UStaticMesh* const FloorMesh = LoadObject<UStaticMesh>(nullptr , TEXT("/Engine/EditorMeshes/AssetViewer/Floor_Mesh.Floor_Mesh"));
203 Вызывает check(FloorMesh)
205 Объявляет — UStaticMeshComponent* const MeshComponent = Floor->GetStaticMeshComponent();
206 Вызывает check(MeshComponent)
207 Вызывает MeshComponent->SetStaticMesh(FloorMesh)
208 Вызывает Floor->FinishSpawning(FTransform::Identity, true)
```

<a id="sym-843993"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::CleanupWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 212 · function

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::CleanupWorld()
```

Границы Ctags · строки 212–235

```
214 Вызывает ModeTools->Cleanup()
216 Если (World)
218   Объявляет — UPackage* const Package = World->GetPackage();
220   Вызывает World->RemoveFromRoot()
221   Вызывает GEngine->DestroyWorldContext(World)
222   Вызывает World->DestroyWorld(false)
223   Вызывает World->MarkAsGarbage()
224   Записывает в World значение nullptr
226   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
228   Если (Package)
230     Вызывает Package->RemoveFromRoot()
231     Объявляет — const TArray<UPackage*> PackagesToUnload { Package };
232     Вызывает UPackageTools::UnloadPackages(PackagesToUnload)
```

<a id="sym-843994"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 237 · function

```
TArray<FAvaOutlinerItemPtr> UE::AvaOutliner::Private::FAvaOutlinerProviderTest::GetOutlinerItems(const TArray<UObject * > & InObjects) const
```

Границы Ctags · строки 237–251

```
239 Объявляет — TArray<FAvaOutlinerItemPtr> OutlinerItems;
240 Вызывает OutlinerItems.Reserve(InObjects.Num())
242 Перебор — for (UObject* Object : InObjects)
244   Если (FAvaOutlinerItemPtr Item = Outliner->FindItem(Object))
246     Вызывает OutlinerItems.Add(Item)
250 Возвращает OutlinerItems
```

<a id="sym-843995"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::TestSpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 253 · function

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::TestSpawnActor()
```

Границы Ctags · строки 253–261

```
255 Записывает в TestSpawnedActor значение World->SpawnActorDeferred<AStaticMeshActor>(AStaticMeshActor::StaticClass() , FTransform::Identity , nullptr , nullptr , ESpawnActorCollisionHandlingMethod::AlwaysSpawn)
260 Вызывает TestSpawnedActor->FinishSpawning(FTransform::Identity, true)
```

<a id="sym-843996"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::CanOutlinerProcessActorSpawn

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 263 · function

```
bool UE::AvaOutliner::Private::FAvaOutlinerProviderTest::CanOutlinerProcessActorSpawn(AActor * InActor) const
```

Возвращает результат применения оператора ! к InActor->bIsEditorPreviewActor.

Границы Ctags · строки 263–266

```
265 Возвращает !InActor->bIsEditorPreviewActor
```

<a id="sym-843997"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDuplicateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 268 · function

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDuplicateActors(const TArray<AActor * > & InTemplateActors)
```

Границы Ctags · строки 268–391

```
270 Объявляет — constexpr EAvaOutlinerIgnoreNotifyFlags NotifiesToIgnore = EAvaOutlinerIgnoreNotifyFlags::Spawn | EAvaOutlinerIgnoreNotifyFlags::Duplication;
274 Вызывает Outliner->SetIgnoreNotify(NotifiesToIgnore, true)
276 Объявляет — TArray<AActor*> TemplateActors(InTemplateActors);
278 Объявляет — TMap<AActor*, AActor*> DuplicateActorMap;
279 Вызывает DuplicateActorMap.Reserve(InTemplateActors.Num())
282 Объявляет — TMap<AActor*, AActor*> TemplateActorMap;
283 Вызывает TemplateActorMap.Reserve(InTemplateActors.Num())
286 Объявляет — TMap<AActor*, FSoftObjectPath> AttachmentInfo;
287 Вызывает AttachmentInfo.Reserve(InTemplateActors.Num())
289 Цикл — for (TArray<AActor*>::TIterator Iter = TemplateActors.CreateIterator(); Iter; ++Iter)
291   Если (!IsValid(*Iter))
293     Вызывает Iter.RemoveCurrent()
295   Вызывает TemplateActorMap.Add(*Iter)
298 Объявляет — FActorSpawnParameters SpawnInfo;
299 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
300 Записывает в SpawnInfo.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
302 Перебор — for (AActor* const TemplateActor : InTemplateActors)
304   Записывает в SpawnInfo.Name значение *TemplateActor->GetFName().GetPlainNameString()
305   Записывает в SpawnInfo.Template значение TemplateActor
307   Объявляет — const FString OriginalLabel = TemplateActor->GetActorLabel();
309   Если (AActor* const DuplicateActor = World->SpawnActor(SpawnInfo.Template->GetClass(), nullptr, nullptr, SpawnInfo))
311     Вызывает FActorLabelUtilities::RenameExistingActor(DuplicateActor, OriginalLabel, true)
313     Вызывает DuplicateActorMap.Add(DuplicateActor, TemplateActor)
314     Записывает в TemplateActorMap[TemplateActor] значение DuplicateActor
316     Если (const AActor* const AttachParent = DuplicateActor->GetAttachParentActor())
318       Вызывает DuplicateActor->SetActorRelativeTransform(SpawnInfo.Template->GetRootComponent()->GetRelativeTransform())
319       Если (TemplateActorMap.Contains(AttachParent))
321         Вызывает AttachmentInfo.Add(DuplicateActor, DuplicateActor->GetRootComponent()->GetAttachParent())
328 Перебор — for (const TPair<AActor*, FSoftObjectPath>& Pair : AttachmentInfo)
330   Объявляет — FString AttachParentName;
332   Объявляет — const FString& SubPathString = Pair.Value.GetSubPathString();
333   Объявляет — const int32 LastDotIndex = SubPathString.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
334   Если (LastDotIndex == INDEX_NONE)
336     Записывает в AttachParentName значение SubPathString
338   Иначе
340     Записывает в AttachParentName значение SubPathString.RightChop(LastDotIndex + 1)
344   Объявляет — const AActor* const DuplicatedParentActor = TemplateActorMap[Pair.Key->GetAttachParentActor()];
345   Объявляет — const FString DuplicatedParentComponentPath = DuplicatedParentActor->GetPathName() + TEXT(".") + AttachParentName;
347   Если (USceneComponent* const DuplicatedParentComponent = FindObject<USceneComponent>(nullptr, *DuplicatedParentComponentPath))
349     Вызывает Pair.Key->AttachToComponent(DuplicatedParentComponent , FAttachmentTransformRules::KeepWorldTransform , Pair.Key->GetAttachParentSocketName())
356 Перебор — for (const TPair<AActor*, AActor*>& Pair : DuplicateActorMap)
358   Объявляет — AActor* const DuplicateActor = Pair.Key;
360   Вызывает DuplicateActor->CheckDefaultSubobjects()
361   Вызывает DuplicateActor->InvalidateLightingCache()
364   Вызывает DuplicateActor->PostEditMove(true)
365   Вызывает DuplicateActor->PostDuplicate(EDuplicateMode::Normal)
366   Вызывает DuplicateActor->CheckDefaultSubobjects()
369   Вызывает DuplicateActor->MarkPackageDirty()
373 Если (DuplicateActorMap.Num() > 0)
375   Объявляет — USelection* const ActorSelection = ModeTools->GetSelectedActors();
376   Вызывает ActorSelection->Modify()
377   Вызывает ActorSelection->BeginBatchSelectOperation()
378   Вызывает ActorSelection->DeselectAll()
380   Перебор — for (const TPair<AActor*, AActor*>& Pair : DuplicateActorMap)
382     Объявляет — AActor* const DuplicateActor = Pair.Key;
383     Вызывает ActorSelection->Select(DuplicateActor)
386   Вызывает ActorSelection->EndBatchSelectOperation(true)
389 Вызывает Outliner->SetIgnoreNotify(NotifiesToIgnore, false)
390 Вызывает Outliner->OnActorsDuplicated(DuplicateActorMap)
```

<a id="sym-843998"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDeleteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 393 · function

```
void UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDeleteActors(const TArray<AActor * > & InDeleteActors)
```

Границы Ctags · строки 393–423

```
395 Если (InDeleteActors.IsEmpty())
397   Завершает вызов без значения
400 Объявляет — auto DestroyActor = [](AActor* InActor) { if (UWorld* ActorWorld = InActor->GetWorld()) { if (GIsEditor && GUnrealEd) { GUnrealEd->DeleteActors({InActor}, ActorWorld, GUnrealEd->GetSelectedActors()->GetElementSelectionSet()); } else { ActorWorld->DestroyActor(InActor); } } };
415 Перебор — for (AActor* Actor : InDeleteActors)
417   Если (Actor)
419     Вызывает Actor->Modify()
420     Вызывает DestroyActor(Actor)
```

<a id="sym-843999"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDeleteActors::__anon883787a10202

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 401 · function

```
UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OutlinerDeleteActors::__anon883787a10202(AActor* InActor)
```

Лямбда AST · строки 401–413

```
400 Захват лямбды — []
402 Если (UWorld* ActorWorld = InActor->GetWorld())
404   Если (GIsEditor && GUnrealEd)
406     Вызывает GUnrealEd->DeleteActors({InActor}, ActorWorld, GUnrealEd->GetSelectedActors()->GetElementSelectionSet())
408   Иначе
410     Вызывает ActorWorld->DestroyActor(InActor)
```

<a id="sym-844000"></a>

## UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OnOutlinerItemCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/Private/Tests/AvaOutlinerTestUtils.cpp, строка 425 · function

```
TOptional<EItemDropZone> UE::AvaOutliner::Private::FAvaOutlinerProviderTest::OnOutlinerItemCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FAvaOutlinerItemPtr TargetItem) const
```

Границы Ctags · строки 425–428

```
427 Возвращает TOptional<EItemDropZone>()
```

